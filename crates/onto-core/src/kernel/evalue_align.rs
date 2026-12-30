//! Conditional sequential evidence. The caller must justify the conditional
//! null and supply a complete transcript. These facts cannot be inferred from
//! scores. The API freezes even the comparison schedule before the first look.
use crate::kernel::{Checked, Rat, Stop, rat::require};
use std::collections::{BTreeMap, BTreeSet};
mod calibration;
pub use calibration::*;
mod unified;
pub use unified::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Calibration {
    Descriptive,
    Conditional {
        null_id: u32,
        exchangeable: bool,
        authoritative_prefix: bool,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pair {
    pub candidate: u32,
    pub origins: Vec<u32>,
    pub include: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Design {
    pub family: u32,
    pub definition: [u8; 32],
    pub policy: u32,
    pub calibration: Calibration,
    pub alpha: Rat,
    pub weights: Vec<(u32, Rat)>,
    pub discovery: BTreeSet<u32>,
    pub schedule: Vec<Pair>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trial {
    /// One-based position in the joint transcript.
    pub ordinal: u16,
    pub candidate: u32,
    pub definition: [u8; 32],
    pub origins: Vec<u32>,
    pub control_origins: Vec<u32>,
    pub scores: [Rat; 2],
    pub post_selected: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    pub alpha: Rat,
    /// Exact test martingales for bets 1/2 and 1/4, respectively.
    pub wealth: [Rat; 2],
    pub e: Rat,
    pub maximum: Rat,
    pub first_crossing: Option<u16>,
    pub eligible: u16,
    pub ties: u16,
    pub skipped: u16,
    pub origin_count: usize,
}
impl Evidence {
    fn initial(alpha: Rat) -> Self {
        Self {
            alpha,
            wealth: [Rat::ONE; 2],
            e: Rat::ONE,
            maximum: Rat::ONE,
            first_crossing: None,
            eligible: 0,
            ties: 0,
            skipped: 0,
            origin_count: 0,
        }
    }
    fn update(&self, t: &Trial, include: bool) -> Checked<Self> {
        let mut next = self.clone();
        let sign = match t.scores[0].cmp_checked(t.scores[1])? {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        };
        if !include {
            next.skipped += 1;
            return Ok(next);
        }
        for (w, d) in next.wealth.iter_mut().zip([2, 4]) {
            *w = w.mul(Rat::new(d + sign, d)?)?;
        }
        next.e = next.wealth[0].add(next.wealth[1])?.div(Rat::integer(2))?;
        next.maximum = self.maximum.max(next.e)?;
        if self.alpha.n > 0
            && self.first_crossing.is_none()
            && !next.e.cmp_checked(Rat::ONE.div(self.alpha)?)?.is_lt()
        {
            next.first_crossing = Some(t.ordinal);
        }
        next.eligible += 1;
        next.ties += u16::from(sign == 0);
        next.origin_count += t.origins.len();
        Ok(next)
    }
}

/// State is request-local. There is no implicit reset, data source, or durable
/// spending authority. A new process needs the same authoritative prefix.
#[derive(Debug)]
pub struct Family {
    design: Design,
    states: BTreeMap<u32, Evidence>,
    history: Vec<Trial>,
}
impl Family {
    pub fn freeze(design: Design) -> Checked<Self> {
        match design.calibration {
            Calibration::Descriptive
            | Calibration::Conditional {
                authoritative_prefix: false,
                ..
            } => return Err(Stop::Uncalibrated),
            Calibration::Conditional {
                exchangeable: false,
                ..
            } => return Err(Stop::NonExchangeable),
            Calibration::Conditional { .. } => {}
        }
        if design.weights.len() > 16 || design.schedule.len() > 640 || design.discovery.len() > 4096
        {
            return Err(Stop::Limit);
        }
        require(!design.weights.is_empty() && !design.schedule.is_empty())?;
        require(design.alpha.n > 0 && design.alpha.cmp_checked(Rat::ONE)?.is_lt())?;
        let mut states = BTreeMap::new();
        let mut sum = Rat::ZERO;
        for &(id, w) in &design.weights {
            require(w.n >= 0)?;
            sum = sum.add(w)?;
            let allocation = design.alpha.mul(w)?;
            require(states.insert(id, Evidence::initial(allocation)).is_none())?;
        }
        require(!sum.cmp_checked(Rat::ONE)?.is_gt())?;
        let mut used = design.discovery.clone();
        let mut counts = BTreeMap::new();
        for pair in &design.schedule {
            let count = counts.entry(pair.candidate).or_insert(0usize);
            *count += 1;
            if *count > 40 || pair.origins.len() > 128 {
                return Err(Stop::Limit);
            }
            require(states.contains_key(&pair.candidate) && !pair.origins.is_empty())?;
            for &origin in &pair.origins {
                if !used.insert(origin) {
                    return Err(Stop::ReusedOrigin);
                }
            }
            require(pair.origins.windows(2).all(|w| w[0] < w[1]))?;
        }
        Ok(Self {
            states,
            history: Vec::with_capacity(design.schedule.len()),
            design,
        })
    }
    pub fn design(&self) -> &Design {
        &self.design
    }
    pub fn evidence(&self, candidate: u32) -> Checked<&Evidence> {
        self.states.get(&candidate).ok_or(Stop::Invalid)
    }
    pub fn prefix(&self) -> &[Trial] {
        &self.history
    }
    /// Validate both masks, recompute the sign and all new wealths, then
    /// commit the completed step in memory. Rejected input spends nothing.
    pub fn advance(&mut self, t: Trial) -> Checked<&Evidence> {
        if usize::from(t.ordinal) <= self.history.len() {
            return Err(Stop::RoundReuse);
        }
        if usize::from(t.ordinal) != self.history.len() + 1 {
            return Err(Stop::OutOfOrder);
        }
        let pair = self
            .design
            .schedule
            .get(self.history.len())
            .ok_or(Stop::Limit)?;
        if t.definition != self.design.definition || t.candidate != pair.candidate {
            return Err(Stop::Stale);
        }
        if t.post_selected || pair.origins != t.origins || t.origins != t.control_origins {
            return Err(Stop::NonExchangeable);
        }
        let state = self.states.get_mut(&t.candidate).ok_or(Stop::Invalid)?;
        let next = state.update(&t, pair.include)?;
        self.history.push(t);
        *state = next;
        Ok(state)
    }
    /// Re-reading an identical prefix has no statistical effect. Reject a
    /// changed past. Validate the entire suffix before replacing the state.
    pub fn extend_prefix(&mut self, all: &[Trial]) -> Checked<()> {
        if !all.starts_with(&self.history) {
            return Err(Stop::Stale);
        }
        if all.len() > self.design.schedule.len() {
            return Err(Stop::Limit);
        }
        if all.len() == self.history.len() {
            return Ok(());
        }
        let mut replay = Self::freeze(self.design.clone())?;
        for t in all {
            if t.origins.len() > 128 || t.control_origins.len() > 128 {
                return Err(Stop::Limit);
            }
            replay.advance(t.clone())?;
        }
        *self = replay;
        Ok(())
    }
}

/// An exact fixed-look upper confidence comparison, separate from the stream.
pub fn fixed_upper_at_most(n: u32, k: u32, beta: Rat, alpha: Rat) -> Checked<bool> {
    require(
        k <= n
            && n != 0
            && beta.n > 0
            && beta.cmp_checked(Rat::ONE)?.is_lt()
            && alpha.n > 0
            && alpha.cmp_checked(Rat::ONE)?.is_lt(),
    )?;
    if k == n {
        return Ok(false);
    }
    if n > 4096 {
        return Err(Stop::Limit);
    }
    let complement = Rat::ONE.sub(beta)?;
    let mut term = complement.pow(n as i32)?;
    let mut tail = term;
    for j in 1..=k {
        term = term
            .mul(Rat::new((n + 1 - j).into(), j.into())?)?
            .mul(beta)?
            .div(complement)?;
        tail = tail.add(term)?;
    }
    Ok(!tail.cmp_checked(alpha)?.is_gt())
}

#[cfg(test)]
mod tests;
