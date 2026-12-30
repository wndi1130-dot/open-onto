//! Finite witnessed complexes over F2. A factor with four ports is not
//! evidence for a three-dimensional cell. Only an explicit facet is.
use crate::{
    horizon::within,
    model::*,
    rat::{Checked, Stop},
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

const MAX_CELLS: usize = 4096;
type Bits = Vec<u64>;
type Matrix = Vec<Bits>;
type Cell = Vec<u32>;

fn zero(n: usize) -> Bits {
    vec![0; n.div_ceil(64)]
}
fn toggle(a: &mut [u64], i: usize) {
    a[i / 64] ^= 1 << (i % 64);
}
fn bit(a: &[u64], i: usize) -> bool {
    a[i / 64] & (1 << (i % 64)) != 0
}
fn xor(a: &mut [u64], b: &[u64]) {
    for (x, y) in a.iter_mut().zip(b) {
        *x ^= y;
    }
}
fn pivot(a: &[u64]) -> Option<usize> {
    a.iter()
        .enumerate()
        .rev()
        .find(|(_, w)| **w != 0)
        .map(|(i, w)| 64 * i + 63 - w.leading_zeros() as usize)
}
fn dot(a: &[u64], b: &[u64]) -> bool {
    a.iter()
        .zip(b)
        .fold(0, |s, (x, y)| s ^ (x & y))
        .count_ones()
        % 2
        == 1
}
fn indices(a: &[u64], n: usize) -> Vec<usize> {
    (0..n).filter(|&i| bit(a, i)).collect()
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Witness {
    pub dimension: usize,
    pub cycle: Vec<usize>,
    pub cochain: Vec<usize>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Homology {
    pub cells: [usize; 4],
    /// Ranks of B1, B2 and B3, respectively.
    pub ranks: [usize; 3],
    pub beta1: usize,
    pub beta2: usize,
    pub witnesses: Vec<Witness>,
}

#[derive(Debug)]
pub struct Complex {
    cells: [Vec<Cell>; 4],
    boundary: [Matrix; 4],
}

fn faces(cell: &[u32]) -> impl Iterator<Item = Cell> + '_ {
    (0..cell.len()).map(|i| {
        let mut f = cell.to_vec();
        f.remove(i);
        f
    })
}

fn checked_cell(input: &[u32]) -> Checked<Cell> {
    if !(1..=4).contains(&input.len()) {
        return Err(Stop::Invalid);
    }
    let mut c = input.to_vec();
    c.sort_unstable();
    if c.windows(2).any(|w| w[0] == w[1]) {
        return Err(Stop::Invalid);
    }
    Ok(c)
}

// Reduce columns while carrying the same operations on an identity
// matrix. A zero column then supplies a cycle in the original coordinates.
fn reduce(cols: &Matrix) -> (usize, Matrix) {
    let mut basis = BTreeMap::<usize, (Bits, Bits)>::new();
    let mut kernel = Vec::new();
    for (i, c) in cols.iter().enumerate() {
        let mut col = c.clone();
        let mut z = zero(cols.len());
        toggle(&mut z, i);
        loop {
            let Some(p) = pivot(&col) else {
                kernel.push(z);
                break;
            };
            if let Some((a, b)) = basis.get(&p) {
                xor(&mut col, a);
                xor(&mut z, b);
            } else {
                basis.insert(p, (col, z));
                break;
            }
        }
    }
    (basis.len(), kernel)
}

fn insert(basis: &mut BTreeMap<usize, Bits>, mut v: Bits) -> Option<usize> {
    while let Some(p) = pivot(&v) {
        if let Some(b) = basis.get(&p) {
            xor(&mut v, b);
        } else {
            basis.insert(p, v);
            return Some(p);
        }
    }
    None
}

impl Complex {
    /// Validate an explicitly enumerated downward-closed set, including vertices.
    pub fn new(cells: &[Cell]) -> Checked<Self> {
        if cells.len() > MAX_CELLS {
            return Err(Stop::Limit);
        }
        let mut by_dim: [Vec<Cell>; 4] = Default::default();
        for input in cells {
            let c = checked_cell(input)?;
            by_dim[c.len() - 1].push(c);
        }
        for level in &mut by_dim {
            level.sort_unstable();
            if level.windows(2).any(|p| p[0] == p[1]) {
                return Err(Stop::Invalid);
            }
        }
        let mut boundary: [Matrix; 4] = Default::default();
        for d in 1..=3 {
            let rows = &by_dim[d - 1];
            for cell in &by_dim[d] {
                let mut col = zero(rows.len());
                for face in faces(cell) {
                    toggle(
                        &mut col,
                        rows.binary_search(&face).map_err(|_| Stop::Missing)?,
                    );
                }
                boundary[d].push(col);
            }
        }
        Ok(Self {
            cells: by_dim,
            boundary,
        })
    }

    /// A joint witness for a simplex licenses its faces, never its cofaces.
    pub fn from_facets(facets: &[Cell]) -> Checked<Self> {
        if facets.len() > MAX_CELLS {
            return Err(Stop::Limit);
        }
        let mut all = BTreeSet::new();
        for facet in facets {
            let c = checked_cell(facet)?;
            for mask in 1..1 << c.len() {
                all.insert(
                    c.iter()
                        .enumerate()
                        .filter_map(|(i, &v)| (mask & (1 << i) != 0).then_some(v))
                        .collect::<Cell>(),
                );
                if all.len() > MAX_CELLS {
                    return Err(Stop::Limit);
                }
            }
        }
        Self::new(&all.into_iter().collect::<Vec<_>>())
    }

    pub fn cells(&self, d: usize) -> Option<&[Cell]> {
        self.cells.get(d).map(Vec::as_slice)
    }

    pub fn verify(&self, w: &Witness) -> bool {
        let d = w.dimension;
        if !(1..=2).contains(&d) {
            return false;
        }
        let n = self.cells[d].len();
        let mut z = zero(n);
        let mut dual = zero(n);
        for (list, v) in [(&w.cycle, &mut z), (&w.cochain, &mut dual)] {
            if list.len() > n {
                return false;
            }
            for &i in list {
                if i >= n || bit(v, i) {
                    return false;
                }
                toggle(v, i);
            }
        }
        let mut boundary = zero(self.cells[d - 1].len());
        for &i in &w.cycle {
            xor(&mut boundary, &self.boundary[d][i]);
        }
        pivot(&boundary).is_none()
            && dot(&z, &dual)
            && self.boundary[d + 1].iter().all(|b| !dot(b, &dual))
    }

    pub fn homology(&self) -> Checked<Homology> {
        let cells = self.cells.each_ref().map(Vec::len);
        let [(r1, k1), (r2, k2), (r3, _)] = [1, 2, 3].map(|d| reduce(&self.boundary[d]));
        let beta1 = k1.len().checked_sub(r2).ok_or(Stop::Invalid)?;
        let beta2 = k2.len().checked_sub(r3).ok_or(Stop::Invalid)?;
        let mut witnesses = Vec::new();
        for (d, cycles) in [(1, k1), (2, k2)] {
            let mut basis = BTreeMap::new();
            for b in &self.boundary[d + 1] {
                insert(&mut basis, b.clone());
            }
            for z in cycles {
                let Some(owner) = insert(&mut basis, z.clone()) else {
                    continue;
                };
                // Solve the triangular system in ascending pivot order.
                // All previous boundaries and representatives have pairing zero.
                let mut dual = zero(cells[d]);
                for (&p, b) in &basis {
                    if dot(b, &dual) != (owner == p) {
                        toggle(&mut dual, p);
                    }
                }
                let w = Witness {
                    dimension: d,
                    cycle: indices(&z, cells[d]),
                    cochain: indices(&dual, cells[d]),
                };
                if !self.verify(&w) {
                    return Err(Stop::Invalid);
                }
                witnesses.push(w);
            }
        }
        if witnesses.len() != beta1 + beta2 {
            return Err(Stop::Invalid);
        }
        Ok(Homology {
            cells,
            ranks: [r1, r2, r3],
            beta1,
            beta2,
            witnesses,
        })
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Cavity {
    pub missing: Vec<EntityId>,
    pub witnesses: Vec<StatementId>,
}
#[derive(Clone, Debug, Serialize)]
pub struct Topology {
    pub homology: Homology,
    pub vertices: Vec<EntityId>,
    pub facets: Vec<Cell>,
    pub missing_closures: Vec<Cavity>,
}

/// Incidences stay attached to their actual factors. Three jointly stated
/// faces may identify a missing fourth face, but never add it to the complex.
pub fn analyze(s: &State, scope: Option<&InquiryId>) -> Checked<Topology> {
    let mut vertices = Vec::new();
    let mut ids = BTreeMap::new();
    let mut factors = BTreeMap::<Cell, BTreeSet<StatementId>>::new();
    for h in s
        .hyperlinks
        .values()
        .filter(|h| within(s, &h.statement, scope))
    {
        let mut c = BTreeSet::new();
        for m in &h.members {
            let i = *ids.entry(&m.entity).or_insert_with(|| {
                vertices.push(m.entity.clone());
                vertices.len() - 1
            });
            if i >= MAX_CELLS {
                return Err(Stop::Limit);
            }
            c.insert(i as u32);
        }
        if matches!(h.combinator, HyperCombinator::AllOf) && (2..=3).contains(&c.len()) {
            factors
                .entry(c.into_iter().collect())
                .or_default()
                .insert(h.statement.clone());
        }
        if factors.len() > MAX_CELLS {
            return Err(Stop::Limit);
        }
    }
    let facets: Vec<_> = factors.keys().cloned().collect();
    let complex = Complex::from_facets(&facets)?;
    let mut incidence = BTreeMap::<Cell, Vec<&Cell>>::new();
    for c in &facets {
        for f in faces(c) {
            incidence.entry(f).or_default().push(c);
        }
    }
    let mut missing = BTreeMap::<Cell, BTreeSet<StatementId>>::new();
    let mut probes = 0;
    for group in incidence.values() {
        for (i, a) in group.iter().enumerate() {
            for b in &group[..i] {
                probes += 1;
                if probes > 65536 {
                    return Err(Stop::Limit);
                }
                let union: Vec<_> = a
                    .iter()
                    .chain(*b)
                    .copied()
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect();
                let mut absent = Vec::new();
                let mut support = BTreeSet::new();
                for f in faces(&union) {
                    if let Some(st) = factors.get(&f) {
                        support.extend(st.iter().cloned())
                    } else {
                        absent.push(f)
                    }
                }
                if absent.len() == 1 && support.len() >= a.len() {
                    missing.entry(absent.remove(0)).or_default().extend(support);
                }
            }
        }
    }
    let missing_closures = missing
        .into_iter()
        .map(|(k, v)| Cavity {
            missing: k.iter().map(|&i| vertices[i as usize].clone()).collect(),
            witnesses: v.into_iter().collect(),
        })
        .collect();
    Ok(Topology {
        homology: complex.homology()?,
        vertices,
        facets,
        missing_closures,
    })
}
