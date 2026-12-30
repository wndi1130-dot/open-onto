//! Exact difference constraints. Max-plus means `x[to] >= x[from] + weight`,
//! min-plus means <=. Each arc retains its document and input position.
use crate::kernel::{Checked, Rat, Stop, graph_alg::tarjan, lin::Budget, rat::require};

pub mod parametric;
pub use parametric::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Semiring {
    MaxPlus,
    MinPlus,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    /// Minus infinity for max-plus, plus infinity for min-plus.
    Zero,
    Finite(Rat),
}
impl Weight {
    pub const ONE: Self = Self::Finite(Rat::ZERO);
    fn validate(self) -> Checked<()> {
        if let Self::Finite(q) = self {
            q.validate()?;
        }
        Ok(())
    }
}
impl Semiring {
    fn dual(self) -> Self {
        match self {
            Self::MaxPlus => Self::MinPlus,
            Self::MinPlus => Self::MaxPlus,
        }
    }
    fn select(self, a: Rat, b: Rat) -> Checked<Rat> {
        match self {
            Self::MaxPlus => a.max(b),
            Self::MinPlus => a.min(b),
        }
    }
    pub fn plus(self, a: Weight, b: Weight) -> Checked<Weight> {
        a.validate()?;
        b.validate()?;
        Ok(match (a, b) {
            (Weight::Zero, x) | (x, Weight::Zero) => x,
            (Weight::Finite(a), Weight::Finite(b)) => Weight::Finite(self.select(a, b)?),
        })
    }
    pub fn times(self, a: Weight, b: Weight) -> Checked<Weight> {
        a.validate()?;
        b.validate()?;
        Ok(match (a, b) {
            (Weight::Finite(a), Weight::Finite(b)) => Weight::Finite(a.add(b)?),
            _ => Weight::Zero,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arc {
    pub from: usize,
    pub to: usize,
    pub weight: Rat,
    pub document: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TropicalGraph {
    pub vertices: usize,
    pub arcs: Vec<Arc>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Extremum {
    Acyclic {
        order: Vec<usize>,
    },
    Critical {
        mean: Rat,
        total: Rat,
        cycle: Vec<usize>,
        documents: Vec<u32>,
    },
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Analysis {
    pub mode: Semiring,
    pub extremum: Extremum,
    /// Reduced-weight potential. In a feasible instance it also satisfies the
    /// original unshifted inequalities.
    pub potential: Vec<Rat>,
}
impl Analysis {
    pub fn mean(&self) -> Weight {
        match self.extremum {
            Extremum::Acyclic { .. } => Weight::Zero,
            Extremum::Critical { mean, .. } => Weight::Finite(mean),
        }
    }
    pub fn infeasible(&self) -> bool {
        match (self.mode, self.mean()) {
            (Semiring::MaxPlus, Weight::Finite(q)) => q.n > 0,
            (Semiring::MinPlus, Weight::Finite(q)) => q.n < 0,
            (_, Weight::Zero) => false,
        }
    }
    pub fn schedule(&self) -> Option<&[Rat]> {
        (!self.infeasible()).then_some(&self.potential)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Constraint {
    Lower {
        vertex: usize,
        value: Rat,
        document: u32,
    },
    Upper {
        vertex: usize,
        value: Rat,
        document: u32,
    },
}

type LocalEdge = (usize, usize, Rat);
fn advance(
    mode: Semiring,
    edges: &[LocalEdge],
    current: &mut [Rat],
    scratch: &mut [Option<Rat>],
    b: &mut Budget,
) -> Checked<()> {
    b.spend(edges.len().saturating_mul(3))?;
    b.spend(current.len())?;
    scratch.fill(None);
    for &(u, v, w) in edges {
        let candidate = current[u].add(w)?;
        scratch[v] = Some(match scratch[v] {
            None => candidate,
            Some(last) => mode.select(last, candidate)?,
        });
    }
    // Every vertex in a cyclic SCC has an incoming edge in that SCC.
    for (x, y) in current.iter_mut().zip(scratch) {
        *x = y.ok_or(Stop::Invalid)?;
    }
    Ok(())
}

/// Two passes, retaining F_n and one running row. F_0 is zero at every
/// vertex, equivalently a virtual super-source. Min-plus swaps both extrema.
fn karp(mode: Semiring, n: usize, edges: &[LocalEdge], b: &mut Budget) -> Checked<Rat> {
    b.reserve(n, 4)?;
    let mut current = vec![Rat::ZERO; n];
    let mut scratch = vec![None; n];
    for _ in 0..n {
        advance(mode, edges, &mut current, &mut scratch, b)?;
    }
    let terminal = current.clone();
    current.fill(Rat::ZERO);
    let mut ratios: Vec<Option<Rat>> = vec![None; n];
    for k in 0..n {
        let denom = Rat::integer(i128::try_from(n - k).map_err(|_| Stop::Overflow)?);
        b.spend(n.saturating_mul(4))?;
        for j in 0..n {
            let ratio = terminal[j].sub(current[j])?.div(denom)?;
            ratios[j] = Some(match ratios[j] {
                Some(old) => mode.dual().select(old, ratio)?,
                None => ratio,
            });
        }
        if k + 1 < n {
            advance(mode, edges, &mut current, &mut scratch, b)?;
        }
    }
    let mut it = ratios.into_iter().flatten();
    let first = it.next().ok_or(Stop::Invalid)?;
    it.try_fold(first, |x, y| mode.select(x, y))
}

impl TropicalGraph {
    fn validate(&self, b: &mut Budget) -> Checked<()> {
        b.spend(self.vertices)?;
        b.spend(self.arcs.len())?;
        for e in &self.arcs {
            require(e.from < self.vertices && e.to < self.vertices)?;
            e.weight.validate()?;
        }
        Ok(())
    }

    /// Append an origin vertex. Time windows and capacity limits become
    /// ordinary arcs, so a violated path bound has an auditable cycle too.
    /// Subtract the last potential from each schedule entry to set origin=0.
    pub fn with_bounds(
        &self,
        mode: Semiring,
        bounds: &[Constraint],
        b: &mut Budget,
    ) -> Checked<Self> {
        self.validate(b)?;
        let origin = self.vertices;
        let vertices = origin.checked_add(1).ok_or(Stop::Limit)?;
        b.reserve(
            self.arcs
                .len()
                .checked_add(bounds.len())
                .ok_or(Stop::Limit)?,
            1,
        )?;
        let mut arcs = self.arcs.clone();
        for &bound in bounds {
            let (v, q, doc, lower) = match bound {
                Constraint::Lower {
                    vertex,
                    value,
                    document,
                } => (vertex, value, document, true),
                Constraint::Upper {
                    vertex,
                    value,
                    document,
                } => (vertex, value, document, false),
            };
            require(v < origin)?;
            q.validate()?;
            let (from, to, weight) = if lower == (mode == Semiring::MaxPlus) {
                (origin, v, q)
            } else {
                (v, origin, q.neg()?)
            };
            arcs.push(Arc {
                from,
                to,
                weight,
                document: doc,
            });
        }
        Ok(Self { vertices, arcs })
    }

    pub fn analyze(&self, mode: Semiring, b: &mut Budget) -> Checked<Analysis> {
        self.validate(b)?;
        let n = self.vertices;
        b.reserve(n, 5)?;
        b.reserve(self.arcs.len(), 4)?;
        let mut adj = vec![Vec::new(); n];
        let mut outgoing = vec![Vec::new(); n];
        for (i, e) in self.arcs.iter().enumerate() {
            adj[e.from].push(e.to);
            outgoing[e.from].push(i);
        }
        let s = tarjan(&adj, b)?;
        let mut local = vec![0; n];
        for group in &s.groups {
            for (i, &v) in group.iter().enumerate() {
                local[v] = i;
            }
        }
        let mut internal = vec![Vec::new(); s.groups.len()];
        for e in &self.arcs {
            if s.of[e.from] == s.of[e.to] {
                internal[s.of[e.from]].push((local[e.from], local[e.to], e.weight));
            }
        }
        let mut optimum = None;
        for (vertices, edges) in s.groups.iter().zip(&internal) {
            if edges.is_empty() {
                continue;
            }
            let candidate = karp(mode, vertices.len(), edges, b)?;
            optimum = Some(match optimum {
                Some(old) => mode.select(old, candidate)?,
                None => candidate,
            });
        }
        let shift = optimum.unwrap_or(Rat::ZERO);
        let mut potential = vec![Rat::ZERO; n];
        // Relax each SCC after its incoming arcs. Cross-component arcs can
        // affect the potential but never the cycle mean.
        for (id, vertices) in s.groups.iter().enumerate().rev() {
            for _ in 1..vertices.len() {
                let mut changed = false;
                b.spend(internal[id].len().saturating_mul(4))?;
                for &(u, v, w) in &internal[id] {
                    let (u, v) = (vertices[u], vertices[v]);
                    let candidate = potential[u].add(w.sub(shift)?)?;
                    let next = mode.select(potential[v], candidate)?;
                    changed |= next != potential[v];
                    potential[v] = next;
                }
                if !changed {
                    break;
                }
            }
            for &u in vertices {
                b.spend(outgoing[u].len().saturating_mul(4))?;
                for &i in &outgoing[u] {
                    let e = self.arcs[i];
                    if s.of[e.to] != id {
                        let candidate = potential[u].add(e.weight.sub(shift)?)?;
                        potential[e.to] = mode.select(potential[e.to], candidate)?;
                    }
                }
            }
        }
        let extremum = if let Some(mean) = optimum {
            let cycle = self.tight_cycle(mean, &potential, &outgoing, b)?;
            let total = Rat::sum(cycle.iter().map(|&i| self.arcs[i].weight))?;
            let documents = cycle.iter().map(|&i| self.arcs[i].document).collect();
            Extremum::Critical {
                mean,
                total,
                cycle,
                documents,
            }
        } else {
            Extremum::Acyclic {
                order: s.groups.into_iter().rev().flatten().collect(),
            }
        };
        let result = Analysis {
            mode,
            extremum,
            potential,
        };
        self.verify(mode, &result, b)?;
        Ok(result)
    }

    /// Every critical cycle consists of tight reduced edges. Iterative DFS
    /// reconstructs a simple directed cycle from the first gray back edge.
    fn tight_cycle(
        &self,
        mean: Rat,
        p: &[Rat],
        out: &[Vec<usize>],
        b: &mut Budget,
    ) -> Checked<Vec<usize>> {
        b.reserve(self.vertices, 5)?;
        let mut color = vec![0; self.vertices];
        let mut parent: Vec<Option<usize>> = vec![None; self.vertices];
        let mut stack = Vec::new();
        for root in 0..self.vertices {
            if color[root] != 0 {
                continue;
            }
            color[root] = 1;
            stack.push((root, 0usize));
            while let Some((u, pos)) = stack.last_mut() {
                let Some(&i) = out[*u].get(*pos) else {
                    color[*u] = 2;
                    stack.pop();
                    continue;
                };
                *pos += 1;
                b.spend(4)?;
                let e = self.arcs[i];
                if p[e.from].add(e.weight.sub(mean)?)? != p[e.to] {
                    continue;
                }
                match color[e.to] {
                    0 => {
                        color[e.to] = 1;
                        parent[e.to] = Some(i);
                        stack.push((e.to, 0));
                    }
                    1 => {
                        let mut cycle = vec![i];
                        let mut v = e.from;
                        while v != e.to {
                            let j = parent[v].ok_or(Stop::Invalid)?;
                            cycle.push(j);
                            v = self.arcs[j].from;
                        }
                        cycle.reverse();
                        return Ok(cycle);
                    }
                    _ => {}
                }
            }
        }
        Err(Stop::Invalid)
    }

    /// Independent O(V+E) replay. The exhibited cycle proves one inequality,
    /// the potential proves the other for every possible directed cycle.
    pub fn verify(&self, mode: Semiring, proof: &Analysis, b: &mut Budget) -> Checked<()> {
        self.validate(b)?;
        let n = self.vertices;
        require(proof.mode == mode && proof.potential.len() == n)?;
        for q in &proof.potential {
            q.validate()?;
        }
        b.reserve(n, 1)?;
        let shift = match &proof.extremum {
            Extremum::Acyclic { order } => {
                require(order.len() == n)?;
                let mut pos = vec![usize::MAX; n];
                for (i, &v) in order.iter().enumerate() {
                    require(v < n && pos[v] == usize::MAX)?;
                    pos[v] = i;
                }
                for e in &self.arcs {
                    require(pos[e.from] < pos[e.to])?;
                }
                Rat::ZERO
            }
            Extremum::Critical {
                mean,
                total,
                cycle,
                documents,
            } => {
                mean.validate()?;
                require(!cycle.is_empty() && cycle.len() <= n && documents.len() == cycle.len())?;
                let mut visited = vec![false; n];
                let mut sum = Rat::ZERO;
                let mut at = self.arcs.get(cycle[0]).ok_or(Stop::Invalid)?.from;
                let start = at;
                for (&i, &doc) in cycle.iter().zip(documents) {
                    let e = self.arcs.get(i).ok_or(Stop::Invalid)?;
                    require(e.from == at && !visited[at] && e.document == doc)?;
                    visited[at] = true;
                    sum = sum.add(e.weight)?;
                    at = e.to;
                }
                require(
                    at == start
                        && sum == *total
                        && sum.div(Rat::integer(cycle.len() as i128))? == *mean,
                )?;
                *mean
            }
        };
        b.spend(self.arcs.len().saturating_mul(6))?;
        for e in &self.arcs {
            let bound = proof.potential[e.from].add(e.weight.sub(shift)?)?;
            let order = proof.potential[e.to].cmp_checked(bound)?;
            require(match mode {
                Semiring::MaxPlus => order.is_ge(),
                Semiring::MinPlus => order.is_le(),
            })?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
