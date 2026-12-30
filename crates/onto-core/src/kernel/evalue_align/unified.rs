//! Unified 3-arm exact dyadic-rational supermartingale and synchronous
//! multi-candidate family for small-vault anytime/e-BH alignment control.
//!
//! $$E_t^{v6} = \frac{5}{8}\prod_{s \le t}(1+X_s)
//!            + \frac{1}{4}\prod_{s \le t}\!\left(1+\frac{X_s}{2}\right)
//!            + \frac{1}{8}\prod_{s \le t}\!\left(1+\frac{X_s}{4}\right)$$
//!
//! Under any conditional null with $X_s \in \{-1, 0, +1\}$ and
//! $\mathbb{E}[X_s \mid \mathcal{F}_{s-1}] \le 0$, every arm is a nonnegative
//! test supermartingale starting at $1$, ties multiply every arm by $1$, and
//! the convex mixture $(5/8, 1/4, 1/8)$ stays inside `i128` through 40 trials
//! ($8 \cdot 4^{40} = 2^{83} \ll 2^{127} - 1$).
use super::{Calibration, EValue, e_bh};
use crate::kernel::{Checked, Rat, Stop, rat::require};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_SYNC_CANDIDATES: usize = 16;
pub const MAX_SYNC_BLOCKS: usize = 40;
pub const MAX_SYNC_DISCOVERY: usize = 4096;
pub const MAX_SYNC_BLOCK_ORIGINS: usize = 128;

/// Exact 3-arm dyadic-rational test supermartingale over $X_s \in \{-1, 0, +1\}$.
/// All fields are private so external callers cannot forge an `EValue` or corrupt
/// counters; inspect via read-only accessors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnifiedEProcess {
    alpha: Rat,
    /// Exact wealths of the three arms: bets `1`, `1/2`, `1/4`.
    arms: [Rat; 3],
    /// Convex mixture `(5/8) * arms[0] + (1/4) * arms[1] + (1/8) * arms[2]`.
    e: Rat,
    maximum: Rat,
    first_crossing: Option<u16>,
    wins: u16,
    losses: u16,
    ties: u16,
    skipped: u16,
    eligible: u16,
    origin_count: usize,
}

impl UnifiedEProcess {
    pub fn alpha(&self) -> Rat {
        self.alpha
    }
    pub fn arms(&self) -> [Rat; 3] {
        self.arms
    }
    pub fn e(&self) -> Rat {
        self.e
    }
    pub fn maximum(&self) -> Rat {
        self.maximum
    }
    pub fn first_crossing(&self) -> Option<u16> {
        self.first_crossing
    }
    pub fn wins(&self) -> u16 {
        self.wins
    }
    pub fn losses(&self) -> u16 {
        self.losses
    }
    pub fn ties(&self) -> u16 {
        self.ties
    }
    pub fn skipped(&self) -> u16 {
        self.skipped
    }
    pub fn eligible(&self) -> u16 {
        self.eligible
    }
    pub fn origin_count(&self) -> usize {
        self.origin_count
    }

    pub fn initial(alpha: Rat) -> Checked<Self> {
        require(alpha.n >= 0 && alpha.cmp_checked(Rat::ONE)?.is_lt())?;
        Ok(Self {
            alpha,
            arms: [Rat::ONE; 3],
            e: Rat::ONE,
            maximum: Rat::ONE,
            first_crossing: None,
            wins: 0,
            losses: 0,
            ties: 0,
            skipped: 0,
            eligible: 0,
            origin_count: 0,
        })
    }

    /// Update the 3-arm supermartingale with one exact sign outcome `sign in {-1, 0, +1}`.
    pub fn step(&self, ordinal: u16, sign: i8, include: bool, origins_len: usize) -> Checked<Self> {
        require((-1..=1).contains(&sign))?;
        let mut next = self.clone();
        if !include {
            next.skipped = next.skipped.checked_add(1).ok_or(Stop::Overflow)?;
            return Ok(next);
        }
        if usize::from(next.eligible) >= MAX_SYNC_BLOCKS {
            return Err(Stop::Limit);
        }
        let s = i128::from(sign);
        let multipliers = [
            Rat::integer(1 + s), // 1 + X_s in {0, 1, 2}
            Rat::new(2 + s, 2)?, // 1 + X_s/2 in {1/2, 1, 3/2}
            Rat::new(4 + s, 4)?, // 1 + X_s/4 in {3/4, 1, 5/4}
        ];
        for (arm, mult) in next.arms.iter_mut().zip(multipliers) {
            *arm = arm.mul(mult)?;
        }
        let w0 = Rat::new(5, 8)?.mul(next.arms[0])?;
        let w1 = Rat::new(1, 4)?.mul(next.arms[1])?;
        let w2 = Rat::new(1, 8)?.mul(next.arms[2])?;
        next.e = w0.add(w1)?.add(w2)?;
        next.maximum = self.maximum.max(next.e)?;
        if self.alpha.n > 0
            && self.first_crossing.is_none()
            && !next.e.cmp_checked(Rat::ONE.div(self.alpha)?)?.is_lt()
        {
            next.first_crossing = Some(ordinal);
        }
        next.eligible = next.eligible.checked_add(1).ok_or(Stop::Overflow)?;
        match sign {
            1 => next.wins = next.wins.checked_add(1).ok_or(Stop::Overflow)?,
            -1 => next.losses = next.losses.checked_add(1).ok_or(Stop::Overflow)?,
            _ => next.ties = next.ties.checked_add(1).ok_or(Stop::Overflow)?,
        }
        next.origin_count = next
            .origin_count
            .checked_add(origins_len)
            .ok_or(Stop::Overflow)?;
        Ok(next)
    }

    /// Valid marginal e-value at the current look (never the running maximum).
    pub fn e_value(&self) -> EValue {
        EValue(self.e)
    }
}

/// One held-out origin block shared synchronously across all candidates `1..=m`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyncBlock {
    pub block_id: u16,
    pub origins: Vec<u32>,
    pub include: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SynchronousDesign {
    pub family: u32,
    pub definition: [u8; 32],
    pub policy: u32,
    pub calibration: Calibration,
    pub alpha: Rat,
    pub candidates: Vec<u32>,
    pub discovery: BTreeSet<u32>,
    pub blocks: Vec<SyncBlock>,
}

/// One synchronous block reveal providing exact paired scores `[candidate, control]`
/// for every frozen candidate in the family.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyncBlockStep {
    pub block_id: u16,
    pub definition: [u8; 32],
    pub origins: Vec<u32>,
    pub control_origins: Vec<u32>,
    pub scores: BTreeMap<u32, [Rat; 2]>,
    pub post_selected: bool,
}

/// Multi-candidate synchronous family sharing origin-disjoint held-out blocks
/// across candidates `1..=m`. Cross-block and discovery/test origin disjointness
/// is frozen up front; FDR is controlled under arbitrary cross-candidate
/// dependence via exact `e_bh` at the current look.
#[derive(Debug)]
pub struct SynchronousFamily {
    design: SynchronousDesign,
    states: BTreeMap<u32, UnifiedEProcess>,
    history: Vec<SyncBlockStep>,
}

impl SynchronousFamily {
    pub fn freeze(design: SynchronousDesign) -> Checked<Self> {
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
        if design.candidates.len() > MAX_SYNC_CANDIDATES
            || design.blocks.len() > MAX_SYNC_BLOCKS
            || design.discovery.len() > MAX_SYNC_DISCOVERY
        {
            return Err(Stop::Limit);
        }
        require(!design.candidates.is_empty() && !design.blocks.is_empty())?;
        require(design.alpha.n > 0 && design.alpha.cmp_checked(Rat::ONE)?.is_lt())?;

        let m = Rat::integer(i128::try_from(design.candidates.len()).map_err(|_| Stop::Overflow)?);
        let bonf_alpha = design.alpha.div(m)?;
        let mut states = BTreeMap::new();
        for &cid in &design.candidates {
            require(
                states
                    .insert(cid, UnifiedEProcess::initial(bonf_alpha)?)
                    .is_none(),
            )?;
        }

        let mut used = design.discovery.clone();
        for (idx, blk) in design.blocks.iter().enumerate() {
            let expected_id = u16::try_from(idx + 1).map_err(|_| Stop::Limit)?;
            require(blk.block_id == expected_id)?;
            if blk.origins.is_empty() || blk.origins.len() > MAX_SYNC_BLOCK_ORIGINS {
                return Err(if blk.origins.is_empty() {
                    Stop::Invalid
                } else {
                    Stop::Limit
                });
            }
            require(blk.origins.windows(2).all(|w| w[0] < w[1]))?;
            for &origin in &blk.origins {
                if !used.insert(origin) {
                    return Err(Stop::ReusedOrigin);
                }
            }
        }

        Ok(Self {
            states,
            history: Vec::with_capacity(design.blocks.len()),
            design,
        })
    }

    pub fn design(&self) -> &SynchronousDesign {
        &self.design
    }

    pub fn evidence(&self, candidate: u32) -> Checked<&UnifiedEProcess> {
        self.states.get(&candidate).ok_or(Stop::Invalid)
    }

    pub fn prefix(&self) -> &[SyncBlockStep] {
        &self.history
    }

    /// Atomically validate and commit one synchronous block across all candidates.
    /// Any error leaves the family state unchanged.
    pub fn advance_block(&mut self, step: SyncBlockStep) -> Checked<()> {
        if usize::from(step.block_id) <= self.history.len() {
            return Err(Stop::RoundReuse);
        }
        if usize::from(step.block_id) != self.history.len() + 1 {
            return Err(Stop::OutOfOrder);
        }
        let blk = self
            .design
            .blocks
            .get(self.history.len())
            .ok_or(Stop::Limit)?;
        if step.definition != self.design.definition {
            return Err(Stop::Stale);
        }
        if step.post_selected || step.origins != blk.origins || step.origins != step.control_origins
        {
            return Err(Stop::NonExchangeable);
        }
        if step.scores.len() != self.states.len() {
            return Err(Stop::Invalid);
        }

        let mut next_states = BTreeMap::new();
        for (&cid, cur) in &self.states {
            let Some(&[cand, ctrl]) = step.scores.get(&cid) else {
                return Err(Stop::Invalid);
            };
            let sign = match cand.cmp_checked(ctrl)? {
                std::cmp::Ordering::Less => -1,
                std::cmp::Ordering::Equal => 0,
                std::cmp::Ordering::Greater => 1,
            };
            let updated = cur.step(step.block_id, sign, blk.include, step.origins.len())?;
            next_states.insert(cid, updated);
        }
        self.history.push(step);
        self.states = next_states;
        Ok(())
    }

    /// Exact e-BH rejections at the current look under arbitrary cross-candidate
    /// dependence, returning candidate IDs in deterministic ascending order.
    pub fn select_ebh(&self) -> Checked<Vec<u32>> {
        let mut ids = Vec::with_capacity(self.states.len());
        let mut values = Vec::with_capacity(self.states.len());
        for (&cid, st) in &self.states {
            ids.push(cid);
            values.push(st.e_value());
        }
        let picked = e_bh(&values, self.design.alpha)?;
        let mut out: Vec<u32> = picked.into_iter().map(|i| ids[i]).collect();
        out.sort_unstable();
        Ok(out)
    }

    /// Anytime FWER-valid rejections (candidates that crossed `m / alpha` at any
    /// stopping time along the current prefix).
    pub fn select_anytime_fwer(&self) -> Vec<u32> {
        self.states
            .iter()
            .filter_map(|(&cid, st)| st.first_crossing.map(|_| cid))
            .collect()
    }
}
