//! Rational cellular cochains and an independent checker for sections and obstructions.
use crate::kernel::{
    Answer, BoxQ, Checked, Rat, Stop,
    lin::{self, Budget, Linear, Mat},
    rat::require,
};
mod certificate;
pub mod coprime;
mod graph;
pub use certificate::*;
pub use coprime::*;
pub use graph::*;

/// The dimensions are explicit even when a block has zero rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OffsetBlock {
    pub dims: [usize; 3],
    pub d: Mat,
    pub faces: Mat,
    pub b: Vec<Rat>,
}

#[derive(Clone, Debug)]
pub struct Restriction {
    pub vertex: usize,
    pub map: Mat,
}
#[derive(Clone, Debug)]
pub struct Overlap {
    pub tail: Restriction,
    pub head: Restriction,
    pub offset: Vec<Rat>,
    pub source: u32,
    pub license: u32,
}
#[derive(Clone, Debug)]
pub struct Face {
    pub width: usize,
    /// Signed edge-to-face maps, indexed by the overlap's slot.
    pub incident: Vec<(usize, Mat)>,
}
#[derive(Clone, Debug)]
pub struct Complex {
    pub stalks: Vec<usize>,
    pub overlaps: Vec<Overlap>,
    pub faces: Vec<Face>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Grant {
    pub source: u32,
    pub license: u32,
}

/// Owner bindings in overlap order, including repeated origins. The caller's
/// frozen authority table decides which source / license pairs are live.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LicensedProof {
    pub grants: Vec<Grant>,
    pub conclusion: Gluing,
}

fn starts(widths: impl Iterator<Item = usize>, b: &mut Budget) -> Checked<Vec<usize>> {
    let mut v = vec![0usize];
    let mut end = 0usize;
    for w in widths {
        b.reserve(1, 1)?;
        end = end.checked_add(w).ok_or(Stop::Limit)?;
        v.push(end);
    }
    Ok(v)
}

impl Complex {
    fn grants(
        &self,
        active: &std::collections::BTreeSet<Grant>,
        b: &mut Budget,
    ) -> Checked<Vec<Grant>> {
        b.reserve(self.overlaps.len(), 2)?;
        b.spend(
            self.overlaps
                .len()
                .saturating_mul(1 + active.len().checked_ilog2().unwrap_or(0) as usize),
        )?;
        self.overlaps
            .iter()
            .map(|e| {
                let grant = Grant {
                    source: e.source,
                    license: e.license,
                };
                active.contains(&grant).then_some(grant).ok_or(Stop::Stale)
            })
            .collect()
    }

    pub fn prove_licensed(
        &self,
        active: &std::collections::BTreeSet<Grant>,
        b: &mut Budget,
    ) -> Checked<LicensedProof> {
        let grants = self.grants(active, b)?;
        let conclusion = diagnose(&self.lower(b)?, b)?;
        Ok(LicensedProof { grants, conclusion })
    }

    pub fn replay_licensed(
        &self,
        active: &std::collections::BTreeSet<Grant>,
        proof: &LicensedProof,
        b: &mut Budget,
    ) -> Checked<()> {
        require(self.grants(active, b)? == proof.grants)?;
        self.replay(&proof.conclusion, b)
    }

    /// A caller supplies licensed maps. Opposite incidences on a loop
    /// accumulate into the same columns.
    pub fn lower(&self, budget: &mut Budget) -> Checked<OffsetBlock> {
        let v = starts(self.stalks.iter().copied(), budget)?;
        let e = starts(self.overlaps.iter().map(|x| x.offset.len()), budget)?;
        let f = starts(self.faces.iter().map(|x| x.width), budget)?;
        let (n, m, k) = (
            v[self.stalks.len()],
            e[self.overlaps.len()],
            f[self.faces.len()],
        );
        budget.spend(n)?;
        budget.reserve(m, n.checked_add(2).ok_or(Stop::Limit)?)?;
        budget.reserve(k, m.checked_add(1).ok_or(Stop::Limit)?)?;
        let mut d = (0..m).map(|_| vec![Rat::ZERO; n]).collect::<Mat>();
        let mut faces = (0..k).map(|_| vec![Rat::ZERO; m]).collect::<Mat>();
        let mut rhs = Vec::with_capacity(m);
        for (i, edge) in self.overlaps.iter().enumerate() {
            for (side, sign) in [(&edge.tail, -1), (&edge.head, 1)] {
                let width = *self.stalks.get(side.vertex).ok_or(Stop::Invalid)?;
                require(side.map.len() == edge.offset.len())?;
                lin::validate(&side.map, width, budget)?;
                for (r, row) in side.map.iter().enumerate() {
                    budget.spend(width.saturating_mul(3))?;
                    for (c, q) in row.iter().enumerate() {
                        let entry = &mut d[e[i] + r][v[side.vertex] + c];
                        *entry = entry.add(q.mul(Rat::integer(sign))?)?;
                    }
                }
            }
            rhs.extend_from_slice(&edge.offset);
        }
        for (i, face) in self.faces.iter().enumerate() {
            for (slot, map) in &face.incident {
                let width = self.overlaps.get(*slot).ok_or(Stop::Invalid)?.offset.len();
                require(map.len() == face.width)?;
                lin::validate(map, width, budget)?;
                for (r, row) in map.iter().enumerate() {
                    budget.spend(width.saturating_mul(2))?;
                    for (c, q) in row.iter().enumerate() {
                        let entry = &mut faces[f[i] + r][e[*slot] + c];
                        *entry = entry.add(*q)?;
                    }
                }
            }
        }
        let block = OffsetBlock {
            dims: [n, m, k],
            d,
            faces,
            b: rhs,
        };
        block.validate(budget)?;
        Ok(block)
    }

    pub fn replay(&self, result: &Gluing, budget: &mut Budget) -> Checked<()> {
        verify(&self.lower(budget)?, result, budget)
    }
}

impl OffsetBlock {
    /// BD = 0 is a well-formedness condition, never evidence of a conflict.
    pub fn validate(&self, budget: &mut Budget) -> Checked<()> {
        let [n, m, k] = self.dims;
        require(self.d.len() == m && self.faces.len() == k && self.b.len() == m)?;
        budget.spend(n)?;
        lin::validate(&self.d, n, budget)?;
        lin::validate(&self.faces, m, budget)?;
        for q in &self.b {
            q.validate()?;
        }
        for row in &self.faces {
            budget.spend(n)?;
            for j in 0..n {
                require(lin::left(row, &self.d, j, budget)? == Rat::ZERO)?;
            }
        }
        Ok(())
    }

    fn dimensions(&self, rank_d: usize, budget: &mut Budget) -> Checked<(usize, usize)> {
        let [n, m, _] = self.dims;
        let rank_b = lin::rank(&self.faces, m, budget)?;
        let h0 = n.checked_sub(rank_d).ok_or(Stop::Invalid)?;
        let h1 = m
            .checked_sub(rank_d)
            .and_then(|x| x.checked_sub(rank_b))
            .ok_or(Stop::Invalid)?;
        Ok((h0, h1))
    }

    fn face_defect(&self, budget: &mut Budget) -> Checked<Option<(usize, Rat)>> {
        for (i, row) in self.faces.iter().enumerate() {
            let q = lin::dot(row, &self.b, budget)?;
            if q.n != 0 {
                return Ok(Some((i, q)));
            }
        }
        Ok(None)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    pub x: Vec<Rat>,
    pub h0: usize,
    pub h1: usize,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Obstruction {
    Face {
        face: usize,
        defect: Rat,
        y: Vec<Rat>,
        h0: usize,
        h1: usize,
    },
    Global {
        y: Vec<Rat>,
        pairing: Rat,
        h0: usize,
        h1: usize,
    },
}
pub type Gluing = Answer<Section, Obstruction>;

pub fn check(block: &OffsetBlock, budget: &mut Budget) -> Gluing {
    diagnose(block, budget).unwrap_or_else(Answer::Unknown)
}

fn diagnose(block: &OffsetBlock, budget: &mut Budget) -> Checked<Gluing> {
    block.validate(budget)?;
    let [n, m, _] = block.dims;
    if let Some((face, defect)) = block.face_defect(budget)? {
        let (h0, h1) = block.dimensions(lin::rank(&block.d, n, budget)?, budget)?;
        budget.reserve(2, m)?;
        let y = block.faces[face]
            .iter()
            .map(|q| q.div(defect))
            .collect::<Checked<_>>()?;
        return Ok(Answer::Refuted(Obstruction::Face {
            face,
            defect,
            y,
            h0,
            h1,
        }));
    }
    let (rank, result) = lin::solve(&block.d, n, &block.b, budget)?;
    let (h0, h1) = block.dimensions(rank, budget)?;
    Ok(match result {
        Linear::Point(x) => Answer::Proved(Section { x, h0, h1 }),
        Linear::Dual(y) => Answer::Refuted(Obstruction::Global {
            y,
            pairing: Rat::ONE,
            h0,
            h1,
        }),
    })
}

/// Recheck original incidences, ranks and pairings without using solver state.
pub fn verify(block: &OffsetBlock, proof: &Gluing, budget: &mut Budget) -> Checked<()> {
    block.validate(budget)?;
    let n = block.dims[0];
    let dims = block.dimensions(lin::rank(&block.d, n, budget)?, budget)?;
    let defect = block.face_defect(budget)?;
    match proof {
        Answer::Unknown(_) => Err(Stop::Unsupported),
        Answer::Proved(Section { x, h0, h1 }) => {
            require((*h0, *h1) == dims && x.len() == n && defect.is_none())?;
            for q in x {
                q.validate()?;
            }
            for (row, &rhs) in block.d.iter().zip(&block.b) {
                require(lin::dot(row, x, budget)? == rhs)?;
            }
            Ok(())
        }
        Answer::Refuted(Obstruction::Face {
            face,
            defect: delta,
            y,
            h0,
            h1,
        }) => {
            require((*h0, *h1) == dims && defect == Some((*face, *delta)))?;
            lin::verify_dual(&block.d, n, &block.b, y, budget)?;
            for (&q, &v) in y.iter().zip(&block.faces[*face]) {
                require(q.mul(*delta)? == v)?;
            }
            Ok(())
        }
        Answer::Refuted(Obstruction::Global { y, pairing, h0, h1 }) => {
            require(defect.is_none() && (*h0, *h1) == dims && *h1 > 0 && *pairing == Rat::ONE)?;
            lin::verify_dual(&block.d, n, &block.b, y, budget)
        }
    }
}

/// Outer pairing. Containing zero is inconclusive.
pub fn interval_pairing(
    block: &OffsetBlock,
    boxes: &[BoxQ],
    y: &[Rat],
    budget: &mut Budget,
) -> Checked<BoxQ> {
    block.validate(budget)?;
    require(boxes.len() == block.dims[1] && y.len() == boxes.len())?;
    for j in 0..block.dims[0] {
        require(lin::left(y, &block.d, j, budget)? == Rat::ZERO)?;
    }
    budget.spend(y.len().saturating_mul(20))?;
    boxes
        .iter()
        .zip(y)
        .try_fold(BoxQ::point(Rat::ZERO), |s, (&a, &q)| {
            s.add(a.mul(BoxQ::point(q))?)
        })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pinned {
    Conflict {
        dual: Vec<Rat>,
    },
    Restricted {
        base: Vec<Rat>,
        basis: Mat,
        block: OffsetBlock,
    },
}

pub fn pin(
    block: &OffsetBlock,
    p: &[Vec<Rat>],
    rhs: &[Rat],
    budget: &mut Budget,
) -> Checked<Pinned> {
    block.validate(budget)?;
    let [n, m, k] = block.dims;
    let base = match lin::solve(p, n, rhs, budget)?.1 {
        Linear::Dual(dual) => return Ok(Pinned::Conflict { dual }),
        Linear::Point(x) => x,
    };
    let basis = lin::nullspace(p, n, budget)?;
    budget.reserve(m, basis.len() + 2)?;
    budget.reserve(k, m + 1)?;
    let mut d = Vec::with_capacity(m);
    let mut b = Vec::with_capacity(m);
    for (row, q) in block.d.iter().zip(&block.b) {
        d.push(
            basis
                .iter()
                .map(|v| lin::dot(row, v, budget))
                .collect::<Checked<_>>()?,
        );
        b.push(q.sub(lin::dot(row, &base, budget)?)?);
    }
    let restricted = OffsetBlock {
        dims: [basis.len(), m, k],
        d,
        b,
        faces: block.faces.clone(),
    };
    restricted.validate(budget)?;
    Ok(Pinned::Restricted {
        base,
        basis,
        block: restricted,
    })
}

#[cfg(test)]
mod tests;
