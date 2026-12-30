//! Fixed p-to-e calibration and a separately typed fresh-knockoff stream.
//! The data provider remains responsible for the conditional null, authentic
//! realization identifiers and fixing the law before looking at outcomes.
use super::{BTreeSet, Calibration, Checked, Design, Evidence, Family, Rat, Stop, Trial, require};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Calibrator {
    Threshold(Rat),
    Reciprocal,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrozenCalibrator(Rat);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EValue(pub(super) Rat);

impl Calibrator {
    pub fn freeze(self) -> Checked<FrozenCalibrator> {
        let Self::Threshold(tau) = self else {
            return Err(Stop::Uncalibrated);
        };
        require(tau.n > 0 && tau.cmp_checked(Rat::ONE)?.is_le())?;
        Ok(FrozenCalibrator(tau))
    }
}
impl FrozenCalibrator {
    /// E[1{p <= tau} / tau | past] <= 1 for a conditionally super-uniform p.
    pub fn reveal(self, p: Rat) -> Checked<EValue> {
        require(p.n >= 0 && p.cmp_checked(Rat::ONE)?.is_le())?;
        Ok(EValue(if p.cmp_checked(self.0)?.is_le() {
            Rat::ONE.div(self.0)?
        } else {
            Rat::ZERO
        }))
    }
}
impl EValue {
    pub fn value(self) -> Rat {
        self.0
    }
}

/// e-BH at a fixed look under arbitrary dependence. Inputs must be valid
/// marginal e-values, never a maximum selected after observing the scores.
pub fn e_bh(values: &[EValue], alpha: Rat) -> Checked<Vec<usize>> {
    require(alpha.n > 0 && alpha.cmp_checked(Rat::ONE)?.is_lt())?;
    let m = Rat::integer(i128::try_from(values.len()).map_err(|_| Stop::Overflow)?);
    let mut order: Vec<_> = (0..values.len()).collect();
    order.sort_by(|&a, &b| values[b].0.cmp_valid(values[a].0));
    for k in (1..=values.len()).rev() {
        let cutoff = m.div(alpha.mul(Rat::integer(k as i128))?)?;
        if values[order[k - 1]].0.cmp_checked(cutoff)?.is_ge() {
            order.truncate(k);
            return Ok(order);
        }
    }
    Ok(Vec::new())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnockoffLaw {
    ConditionalFresh { null_id: u32, law_id: [u8; 32] },
    StaticRealization,
}
/// A draw is moved into the stream. Supplying a second value carrying an
/// earlier realization ID also fails, even under a different round number.
#[derive(Debug)]
pub struct KnockoffDraw {
    pub law_id: [u8; 32],
    pub realization: [u8; 32],
    pub round: u64,
    pub trial: Trial,
}
#[derive(Debug)]
pub struct KnockoffProcess {
    family: Family,
    law_id: [u8; 32],
    round: u64,
    seen: BTreeSet<[u8; 32]>,
}
impl KnockoffProcess {
    pub fn freeze(design: Design, law: KnockoffLaw) -> Checked<Self> {
        let KnockoffLaw::ConditionalFresh { null_id, law_id } = law else {
            return Err(Stop::NonExchangeable);
        };
        if !matches!(design.calibration,Calibration::Conditional {null_id: id,..} if id==null_id) {
            return Err(Stop::Uncalibrated);
        }
        Ok(Self {
            family: Family::freeze(design)?,
            law_id,
            round: 0,
            seen: BTreeSet::new(),
        })
    }
    pub fn round(&self) -> u64 {
        self.round
    }
    pub fn evidence(&self, candidate: u32) -> Checked<&Evidence> {
        self.family.evidence(candidate)
    }
    pub fn advance(&mut self, draw: KnockoffDraw) -> Checked<&Evidence> {
        if draw.round <= self.round {
            return Err(Stop::RoundReuse);
        }
        if draw.law_id != self.law_id {
            return Err(Stop::Stale);
        }
        if self.seen.contains(&draw.realization) {
            return Err(Stop::ReusedRealization);
        }
        let evidence = self.family.advance(draw.trial)?;
        self.seen.insert(draw.realization);
        self.round = draw.round;
        Ok(evidence)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn t9_reject_reciprocal_fourfold_inflation_and_check_calibration() -> Checked<()> {
        assert_eq!(Calibrator::Reciprocal.freeze(), Err(Stop::Uncalibrated));
        // Two independent uniform grids, nominal alpha=1/20. The exact
        // rejection fraction of 1/(p1*p2) approaches 0.20, not 0.05.
        let n = 10_000_i128;
        let rejected: i128 = (1..=n).map(|i| n * n / (20 * i)).map(|k| k.min(n)).sum();
        let inflation = Rat::new(20 * rejected, n * n)?;
        assert!(inflation.cmp_checked(Rat::new(399, 100)?)?.is_gt());
        assert!(inflation.cmp_checked(Rat::integer(4))?.is_lt());
        let fixed = Calibrator::Threshold(Rat::new(1, 20)?).freeze()?;
        let mut sum = Rat::ZERO;
        for i in 1..=n {
            sum = sum.add(fixed.reveal(Rat::new(i, n)?)?.value())?;
        }
        assert_eq!(sum, Rat::integer(n));
        assert!(fixed.reveal(Rat::integer(2)).is_err());
        Ok(())
    }
    #[test]
    fn dependent_and_post_selected_tests_do_not_multiply() -> Checked<()> {
        let a = Rat::new(1, 20)?;
        let ten = Calibrator::Threshold(Rat::new(1, 10)?)
            .freeze()?
            .reveal(a)?;
        assert_eq!(ten.value().pow(2)?, Rat::integer(100));
        assert!(e_bh(&[ten, ten], a)?.is_empty());
        let test = Calibrator::Threshold(a).freeze()?;
        let mut values = [test.reveal(Rat::ONE)?; 10];
        values[3] = test.reveal(a)?;
        assert!(e_bh(&values, a)?.is_empty());
        assert_eq!(e_bh(&[test.reveal(a)?; 10], a)?.len(), 10);
        Ok(())
    }
}
