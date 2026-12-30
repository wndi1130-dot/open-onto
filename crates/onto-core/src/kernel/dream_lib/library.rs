//! In-memory publication model. Only a write permit can advance the head.
//! Read views recheck the live primary bindings without changing any state.
use super::{History, Id, Source};
use crate::kernel::{
    Checked, Rat, Stop,
    lin::{self, Budget},
    rat::require,
};
use std::collections::{BTreeMap, BTreeSet};
#[path = "storage/store.rs"]
mod store;
pub use store::{GoldenStore, StoreError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pin {
    pub epoch: u32,
    pub snapshot: [u8; 32],
    pub definitions: [u8; 32],
    pub policy: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Law {
    pub pin: Pin,
    /// Ordered definition IDs and coefficients of a single additive law.
    pub terms: Vec<(u32, Rat)>,
    pub rhs: Rat,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposal {
    pub law: Law,
    pub training: Vec<Vec<Id>>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Mutation {
    Shift {
        holdout: usize,
        slot: usize,
        delta: Rat,
    },
    Substitute {
        coefficients: Vec<Rat>,
        rhs: Rat,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Challenge {
    pub holdouts: Vec<Vec<Id>>,
    pub planted: Vec<Mutation>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Submission {
    pub proposal: Proposal,
    pub challenge: Challenge,
    /// Distinct registered roles are required. Real-world independence is an
    /// external assumption, not something proved by four different numbers.
    pub roles: [u32; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WritePermit {
    base: Pin,
    parent: u64,
    request: u64,
    allowance: u64,
}
impl WritePermit {
    pub fn new(
        commit: bool,
        base: Pin,
        parent: u64,
        request: u64,
        allowance: u64,
    ) -> Checked<Self> {
        if !commit {
            return Err(Stop::ReadOnly);
        }
        if allowance == 0 {
            return Err(Stop::Limit);
        }
        Ok(Self {
            base,
            parent,
            request,
            allowance,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Proposed {
    proposal: Proposal,
    coefficients: Vec<Rat>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Used {
    roots: BTreeMap<Id, Source>,
    origins: BTreeSet<u32>,
    periods: BTreeSet<[i64; 2]>,
    frame: Option<(u32, i8, u32, u32, u32)>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Verified {
    proposed: Proposed,
    used: Used,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Challenged {
    verified: Verified,
    challenge: Challenge,
    killed: Vec<Rat>,
}

impl Proposed {
    fn freeze(proposal: Proposal, base: Pin, b: &mut Budget) -> Checked<Self> {
        let law = &proposal.law;
        if law.pin != base {
            return Err(Stop::Stale);
        }
        if law.terms.len() > 32 || proposal.training.len() > 128 {
            return Err(Stop::Limit);
        }
        if law.terms.len() < 2 || proposal.training.len() < 3 {
            return Err(Stop::Uninhabited);
        }
        law.rhs.validate()?;
        let mut ids = BTreeSet::new();
        let mut coefficients = Vec::new();
        b.reserve(2, law.terms.len())?;
        for &(id, c) in &law.terms {
            c.validate()?;
            require(c.n != 0 && ids.insert(id))?;
            coefficients.push(c);
        }
        Ok(Self {
            proposal,
            coefficients,
        })
    }
    fn verify(self, history: &History, b: &mut Budget) -> Checked<Verified> {
        let mut used = Used::default();
        let mut seen = Vec::new();
        for row in &self.proposal.training {
            let values = used.witness(history, &self, row, b)?;
            b.spend(seen.len() * values.len())?;
            if !seen.contains(&values) {
                seen.push(values);
            }
        }
        if seen.len() < 3 {
            return Err(Stop::Uninhabited);
        }
        Ok(Verified {
            proposed: self,
            used,
        })
    }
}
impl Used {
    fn witness(
        &mut self,
        history: &History,
        p: &Proposed,
        ids: &[Id],
        b: &mut Budget,
    ) -> Checked<Vec<Rat>> {
        let law = &p.proposal.law;
        require(ids.len() == law.terms.len())?;
        b.reserve(2, ids.len())?;
        let mut values = Vec::with_capacity(ids.len());
        let mut period = None;
        for (&id, &(definition, _)) in ids.iter().zip(&law.terms) {
            let source = history.source(id)?;
            b.spend(source.bytes.len() + source.binding.quote.len() + 32)?;
            let fact = &source.fact;
            history.cost_zero(&source.binding, fact)?;
            let frame = (
                fact.dimension,
                fact.orientation,
                fact.entity,
                fact.reality,
                fact.guard,
            );
            require(
                fact.definition == definition
                    && *period.get_or_insert(fact.period) == fact.period
                    && *self.frame.get_or_insert(frame) == frame,
            )?;
            if fact.value.n == 0 || !self.origins.insert(source.binding.version.origin) {
                return Err(Stop::Uninhabited);
            }
            self.roots.insert(id, source.clone());
            values.push(fact.value);
        }
        if !self.periods.insert(period.ok_or(Stop::Invalid)?) {
            return Err(Stop::Uninhabited);
        }
        require(lin::dot(&values, &p.coefficients, b)? == law.rhs)?;
        Ok(values)
    }
}

impl Verified {
    fn challenge(mut self, history: &History, c: Challenge, b: &mut Budget) -> Checked<Challenged> {
        if c.holdouts.len() > 128 || c.planted.len() > 256 {
            return Err(Stop::Limit);
        }
        if c.holdouts.is_empty() {
            return Err(Stop::Uninhabited);
        }
        let mut probes = Vec::new();
        for row in &c.holdouts {
            probes.push(self.used.witness(history, &self.proposed, row, b)?);
        }
        let p = &self.proposed;
        let mut covered = vec![false; p.coefficients.len()];
        let mut killed = Vec::new();
        for mutant in &c.planted {
            let residual = match mutant {
                Mutation::Shift {
                    holdout,
                    slot,
                    delta,
                } => {
                    let mut point = probes.get(*holdout).ok_or(Stop::Invalid)?.clone();
                    let q = point.get_mut(*slot).ok_or(Stop::Invalid)?;
                    *q = q.add(*delta)?;
                    covered[*slot] = true;
                    lin::dot(&point, &p.coefficients, b)?.sub(p.proposal.law.rhs)?
                }
                Mutation::Substitute { coefficients, rhs } => {
                    let mut residual = Rat::ZERO;
                    for point in &probes {
                        residual = lin::dot(point, coefficients, b)?.sub(*rhs)?;
                        if residual.n != 0 {
                            break;
                        }
                    }
                    residual
                }
            };
            if residual.n == 0 {
                return Err(Stop::SurvivingMutation);
            }
            killed.push(residual);
        }
        if !covered.iter().all(|v| *v) {
            return Err(Stop::SurvivingMutation);
        }
        Ok(Challenged {
            verified: self,
            challenge: c,
            killed,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub generation: u64,
    pub request: u64,
    pub debit: u64,
    pub applicable: bool,
}
#[derive(Clone, Debug)]
struct Generation {
    permit: WritePermit,
    roles: [u32; 4],
    record: Challenged,
    receipt: Receipt,
}
impl Generation {
    fn applies(&self, pin: Pin, history: &History) -> bool {
        self.permit.base == pin
            && self
                .record
                .verified
                .used
                .roots
                .iter()
                .all(|(&id, s)| history.source(id) == Ok(s))
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Hypothesis<'a> {
    pub law: &'a Law,
    pub residuals: &'a [Rat],
}
impl Hypothesis<'_> {
    pub fn cost(&self) -> u32 {
        1
    }
}

#[derive(Clone, Debug, Default)]
pub struct Library {
    generations: Vec<Generation>,
}
impl Library {
    pub fn head(&self) -> u64 {
        self.generations.len() as u64
    }
    /// No read-to-write transition. A stale generation is simply absent.
    pub fn view(&self, live: Pin, history: &History) -> Option<Hypothesis<'_>> {
        let g = self.generations.last()?;
        g.applies(live, history).then_some(Hypothesis {
            law: &g.record.verified.proposed.proposal.law,
            residuals: &g.record.killed,
        })
    }
    /// The only mutation is a single append after all checks. The caller
    /// supplies a committed live generation. This models a transaction in RAM.
    pub fn commit(
        &mut self,
        permit: WritePermit,
        live: Pin,
        history: &History,
        input: Submission,
    ) -> Checked<Receipt> {
        if let Some(g) = self
            .generations
            .iter()
            .find(|g| g.permit.request == permit.request)
        {
            require(
                g.permit == permit
                    && g.roles == input.roles
                    && g.record.verified.proposed.proposal == input.proposal
                    && g.record.challenge == input.challenge,
            )?;
            return Ok(Receipt {
                applicable: g.applies(live, history),
                ..g.receipt
            });
        }
        if live != permit.base || self.head() != permit.parent || live.epoch == 0 {
            return Err(Stop::Stale);
        }
        if self.generations.len() >= 256 {
            return Err(Stop::Limit);
        }
        require(BTreeSet::from(input.roles).len() == 4)?;
        let mut b = Budget::new(permit.allowance, 262_144);
        let record = Proposed::freeze(input.proposal, live, &mut b)?
            .verify(history, &mut b)?
            .challenge(history, input.challenge, &mut b)?;
        let receipt = Receipt {
            generation: self.head() + 1,
            request: permit.request,
            debit: permit.allowance - b.steps,
            applicable: true,
        };
        let g = Generation {
            permit,
            roles: input.roles,
            record,
            receipt,
        };
        require(g.applies(live, history))?;
        self.generations.push(g);
        Ok(receipt)
    }
}
