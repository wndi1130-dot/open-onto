//! Search-free certificate paths. Additive linear witnesses, positive scalar
//! products and ordered affine group frames have different proof types.
use super::{Budget, Checked, Linear, Rat, Step, Stop, require};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SparseRow {
    /// Repeated coordinates are additive incidences.
    pub terms: Vec<(usize, Rat)>,
    pub rhs: Rat,
}

/// Check only the stated section or obstruction. No claim about rank, shortest
/// support or uniqueness. O(rows + cols + nnz) time and O(cols) scratch.
pub fn verify_sparse(
    cols: usize,
    rows: &[SparseRow],
    proof: &Linear,
    b: &mut Budget,
) -> Checked<()> {
    let mut residual = match proof {
        Linear::Point(x) => {
            require(x.len() == cols)?;
            b.spend(cols)?;
            for q in x {
                q.validate()?;
            }
            Vec::new()
        }
        Linear::Dual(y) => {
            require(y.len() == rows.len())?;
            b.reserve(1, cols)?;
            vec![Rat::ZERO; cols]
        }
    };
    let mut pairing = Rat::ZERO;
    for (i, row) in rows.iter().enumerate() {
        b.spend(5)?;
        b.spend(row.terms.len().saturating_mul(6))?;
        row.rhs.validate()?;
        let mut sum = Rat::ZERO;
        for &(j, a) in &row.terms {
            require(j < cols)?;
            match proof {
                Linear::Point(x) => sum = sum.add(a.mul(x[j])?)?,
                Linear::Dual(y) => residual[j] = residual[j].add(y[i].mul(a)?)?,
            }
        }
        match proof {
            Linear::Point(_) => require(sum == row.rhs)?,
            Linear::Dual(y) => pairing = pairing.add(y[i].mul(row.rhs)?)?,
        }
    }
    if matches!(proof, Linear::Dual(_)) {
        require(pairing == Rat::ONE && residual.iter().all(|x| *x == Rat::ZERO))?;
    }
    Ok(())
}

/// The non-abelian group of invertible rational maps t -> scale*t + shift.
/// A frame is an entire map. Non-identity holonomy obstructs a consistent
/// frame, but need not rule out a scalar fixed point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AffineGain {
    pub scale: Rat,
    pub shift: Rat,
}
impl AffineGain {
    pub const IDENTITY: Self = Self {
        scale: Rat::ONE,
        shift: Rat::ZERO,
    };
    fn validate(self) -> Checked<()> {
        self.scale.validate()?;
        self.shift.validate()?;
        require(self.scale.n != 0)
    }
    pub fn after(self, before: Self) -> Checked<Self> {
        self.validate()?;
        before.validate()?;
        Ok(Self {
            scale: self.scale.mul(before.scale)?,
            shift: self.scale.mul(before.shift)?.add(self.shift)?,
        })
    }
    pub fn inverse(self) -> Checked<Self> {
        self.validate()?;
        Ok(Self {
            scale: Rat::ONE.div(self.scale)?,
            shift: self.shift.div(self.scale)?.neg()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GainGraph {
    pub vertices: usize,
    pub edges: Vec<(usize, usize, AffineGain)>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GainCertificate {
    Frame(Vec<AffineGain>),
    Holonomy { walk: Vec<Step>, defect: AffineGain },
}
impl GainGraph {
    /// O(V+E) verification in traversal order. No sorting or abelianization.
    pub fn verify(&self, proof: &GainCertificate, b: &mut Budget) -> Checked<()> {
        b.spend(self.edges.len().saturating_mul(10))?;
        for &(u, v, g) in &self.edges {
            require(u < self.vertices && v < self.vertices)?;
            g.validate()?;
        }
        match proof {
            GainCertificate::Frame(values) => {
                require(values.len() == self.vertices)?;
                b.spend(values.len())?;
                for g in values {
                    g.validate()?;
                }
                for &(u, v, g) in &self.edges {
                    require(g.after(values[u])? == values[v])?;
                }
                Ok(())
            }
            GainCertificate::Holonomy { walk, defect } => {
                require(!walk.is_empty() && walk.len() <= self.vertices)?;
                b.reserve(1, self.vertices)?;
                b.spend(walk.len().saturating_mul(16))?;
                let mut seen = vec![false; self.vertices];
                let (mut start, mut end) = (None, None);
                let mut composed = AffineGain::IDENTITY;
                for step in walk {
                    let &(u, v, g) = self.edges.get(step.edge).ok_or(Stop::Invalid)?;
                    let (u, v, g) = if step.forward {
                        (u, v, g)
                    } else {
                        (v, u, g.inverse()?)
                    };
                    require(!seen[u] && end.is_none_or(|prev| prev == u))?;
                    seen[u] = true;
                    start.get_or_insert(u);
                    end = Some(v);
                    composed = g.after(composed)?;
                }
                require(start == end && composed == *defect && composed != AffineGain::IDENTITY)
            }
        }
    }
}
