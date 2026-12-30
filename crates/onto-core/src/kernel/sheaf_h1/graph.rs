//! Signed cycles over the additive group of rationals or positive rational products.
use crate::kernel::{Answer, Checked, Rat, Stop, lin::Budget, rat::require};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Additive,
    Multiplicative,
}
impl Kind {
    pub fn identity(self) -> Rat {
        match self {
            Self::Additive => Rat::ZERO,
            Self::Multiplicative => Rat::ONE,
        }
    }
    fn join(self, a: Rat, b: Rat) -> Checked<Rat> {
        match self {
            Self::Additive => a.add(b),
            Self::Multiplicative => a.mul(b),
        }
    }
    fn difference(self, a: Rat, b: Rat) -> Checked<Rat> {
        match self {
            Self::Additive => a.sub(b),
            Self::Multiplicative => a.div(b),
        }
    }
    fn oriented(self, value: Rat, forward: bool) -> Checked<Rat> {
        if forward {
            Ok(value)
        } else {
            self.difference(self.identity(), value)
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub value: Rat,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Graph {
    pub kind: Kind,
    pub vertices: usize,
    pub edges: Vec<Edge>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphSection {
    pub values: Vec<Rat>,
    pub components: usize,
    pub h1: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub edge: usize,
    pub forward: bool,
}
impl Step {
    fn reverse(self) -> Self {
        Self {
            edge: self.edge,
            forward: !self.forward,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cycle {
    pub steps: Vec<Step>,
    pub obstruction: Rat,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conflict {
    pub cycle: Cycle,
    pub components: usize,
    /// Cycle rank. For identity differences it equals the first Betti number.
    pub h1: usize,
    /// Every single edge whose deletion makes the *entire* graph consistent.
    pub repairs: Vec<usize>,
}
pub type Diagnosis = Answer<GraphSection, Conflict>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edit {
    pub edge: usize,
    pub restored: Rat,
    pub obstruction: Rat,
    pub cost: Rat,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ranking {
    pub options: Vec<Edit>,
    /// A unique *minimum edit*, which need not be the only feasible deletion.
    pub recommended: Option<usize>,
}
type Adjacency = Vec<Vec<Step>>;
struct Forest {
    x: Vec<Rat>,
    parent: Vec<Option<Step>>,
    depth: Vec<usize>,
    component: Vec<usize>,
    count: usize,
}

impl Graph {
    fn index(&self, b: &mut Budget) -> Checked<Adjacency> {
        b.reserve(self.vertices, 2)?;
        b.reserve(self.edges.len(), 5)?;
        let mut adj = vec![vec![]; self.vertices];
        for (i, e) in self.edges.iter().enumerate() {
            require(e.from < self.vertices && e.to < self.vertices)?;
            e.value.validate()?;
            require(self.kind != Kind::Multiplicative || e.value.n > 0)?;
            adj[e.from].push(Step {
                edge: i,
                forward: true,
            });
            adj[e.to].push(Step {
                edge: i,
                forward: false,
            });
        }
        Ok(adj)
    }
    fn ends(&self, s: Step) -> (usize, usize) {
        let e = self.edges[s.edge];
        if s.forward {
            (e.from, e.to)
        } else {
            (e.to, e.from)
        }
    }
    fn advance(&self, x: Rat, s: Step) -> Checked<Rat> {
        let v = self.edges[s.edge].value;
        if s.forward {
            self.kind.join(x, v)
        } else {
            self.kind.difference(x, v)
        }
    }
    fn tree(
        &self,
        adj: &Adjacency,
        skip: &[bool],
        root: Option<usize>,
        b: &mut Budget,
    ) -> Checked<Forest> {
        let n = self.vertices;
        b.reserve(n, 5)?;
        b.spend(self.edges.len().saturating_mul(8).saturating_add(n))?;
        let mut tree = Forest {
            x: vec![self.kind.identity(); n],
            parent: vec![None; n],
            depth: vec![0; n],
            component: vec![usize::MAX; n],
            count: 0,
        };
        let mut q = VecDeque::with_capacity(n);
        for start in root.into_iter().chain(0..n) {
            if tree.component[start] != usize::MAX {
                continue;
            }
            tree.component[start] = tree.count;
            tree.count += 1;
            q.push_back(start);
            while let Some(v) = q.pop_front() {
                for &s in &adj[v] {
                    if skip[s.edge] {
                        continue;
                    }
                    let (_, w) = self.ends(s);
                    if tree.component[w] != usize::MAX {
                        continue;
                    }
                    tree.component[w] = tree.component[v];
                    tree.x[w] = self.advance(tree.x[v], s)?;
                    tree.depth[w] = tree.depth[v] + 1;
                    tree.parent[w] = Some(s.reverse());
                    q.push_back(w);
                }
            }
        }
        Ok(tree)
    }
    fn first_bad(&self, tree: &Forest, skip: &[bool], b: &mut Budget) -> Checked<Option<usize>> {
        for (i, e) in self.edges.iter().enumerate() {
            b.spend(4)?;
            if !skip[i] && self.kind.join(tree.x[e.from], e.value)? != tree.x[e.to] {
                return Ok(Some(i));
            }
        }
        Ok(None)
    }
    fn cycle(&self, tree: &Forest, edge: usize, b: &mut Budget) -> Checked<Cycle> {
        let Edge {
            from: mut v,
            to: mut u,
            ..
        } = self.edges[edge];
        require(tree.component[u] == tree.component[v])?;
        let mut steps = vec![Step {
            edge,
            forward: true,
        }];
        let mut back = Vec::new();
        while u != v {
            b.reserve(1, 2)?;
            b.spend(6)?;
            if tree.depth[u] >= tree.depth[v] {
                let s = tree.parent[u].ok_or(Stop::Invalid)?;
                u = self.ends(s).1;
                steps.push(s);
            } else {
                let s = tree.parent[v].ok_or(Stop::Invalid)?;
                v = self.ends(s).1;
                back.push(s.reverse());
            }
        }
        steps.extend(back.into_iter().rev());
        let obstruction = steps
            .iter()
            .try_fold(self.kind.identity(), |x, &s| self.advance(x, s))?;
        require(obstruction != self.kind.identity())?;
        Ok(Cycle { steps, obstruction })
    }
    fn section(&self, tree: Forest) -> GraphSection {
        GraphSection {
            values: tree.x,
            components: tree.count,
            h1: self.edges.len() - (self.vertices - tree.count),
        }
    }
    /// O(V+E), including reconstruction of a first simple conflicting cycle.
    pub fn forest(&self, b: &mut Budget) -> Answer<GraphSection, Cycle> {
        let mut run = || -> Checked<_> {
            let adj = self.index(b)?;
            let skip = vec![false; self.edges.len()];
            let t = self.tree(&adj, &skip, None, b)?;
            Ok(if let Some(i) = self.first_bad(&t, &skip, b)? {
                Answer::Refuted(self.cycle(&t, i, b)?)
            } else {
                Answer::Proved(self.section(t))
            })
        };
        run().unwrap_or_else(Answer::Unknown)
    }

    /// Remove all edges of one conflicting cycle. A repair must lie on it.
    /// Each remaining component has one free gauge. In traversal order, two
    /// successive visits to it must have equal gauges, except when the deleted
    /// edge falls between them. In that case their difference must be exactly
    /// the full cycle defect. Mark forbidden index ranges in a difference array.
    fn repairs(&self, adj: &Adjacency, c: &Cycle, b: &mut Budget) -> Checked<Vec<usize>> {
        let k = c.steps.len();
        b.reserve(k + 1, 4)?;
        b.reserve(self.edges.len(), 2)?;
        let mut skip = vec![false; self.edges.len()];
        for s in &c.steps {
            skip[s.edge] = true;
        }
        let rest = self.tree(adj, &skip, None, b)?;
        if self.first_bad(&rest, &skip, b)?.is_some() {
            return Ok(vec![]);
        }
        b.reserve(rest.count, 1)?;
        let mut last = vec![None; rest.count];
        let mut diff = vec![0_i64; k + 1];
        let mut prefix = self.kind.identity();
        for (j, &s) in c.steps.iter().enumerate() {
            b.spend(16)?;
            let (u, _) = self.ends(s);
            let gauge = self.kind.difference(prefix, rest.x[u])?;
            if let Some((i, old)) = last[rest.component[u]] {
                let gap = self.kind.difference(gauge, old)?;
                if gap == self.kind.identity() {
                    diff[i] += 1;
                    diff[j] -= 1;
                } else if gap == c.obstruction {
                    diff[0] += 1;
                    diff[i] -= 1;
                    diff[j] += 1;
                    diff[k] -= 1;
                } else {
                    return Ok(vec![]);
                }
            }
            last[rest.component[u]] = Some((j, gauge));
            prefix = self.advance(prefix, s)?;
        }
        let mut forbidden = 0;
        for (i, s) in c.steps.iter().enumerate() {
            forbidden += diff[i];
            skip[s.edge] = forbidden == 0;
        }
        Ok((0..self.edges.len()).filter(|&i| skip[i]).collect())
    }

    /// With a repair, every bad cycle uses it, so one shortest return path
    /// suffices. Otherwise try BFS roots until the metered search is complete.
    /// A root on a shortest bad cycle has some inconsistent chord on it,
    /// whose two BFS paths plus that chord are no longer than the cycle.
    fn shortest(
        &self,
        adj: &Adjacency,
        mut best: Cycle,
        repairs: &[usize],
        b: &mut Budget,
    ) -> Checked<Cycle> {
        b.reserve(self.edges.len(), 1)?;
        let mut skip = vec![false; self.edges.len()];
        if let Some(&i) = repairs.first() {
            skip[i] = true;
            let t = self.tree(adj, &skip, Some(self.edges[i].from), b)?;
            require(self.first_bad(&t, &skip, b)?.is_none())?;
            return self.cycle(&t, i, b);
        }
        for root in 0..self.vertices {
            if best.steps.len() == 1 {
                break;
            }
            let t = self.tree(adj, &skip, Some(root), b)?;
            for (i, e) in self.edges.iter().enumerate() {
                b.spend(6)?;
                if t.component[e.from] != t.component[root]
                    || self.kind.join(t.x[e.from], e.value)? == t.x[e.to]
                {
                    continue;
                }
                let candidate = self.cycle(&t, i, b)?;
                if candidate.steps.len() < best.steps.len() {
                    best = candidate;
                }
            }
        }
        Ok(best)
    }
    pub fn localize(&self, b: &mut Budget) -> Diagnosis {
        self.diagnose(b).unwrap_or_else(Answer::Unknown)
    }
    fn diagnose(&self, b: &mut Budget) -> Checked<Diagnosis> {
        let adj = self.index(b)?;
        let skip = vec![false; self.edges.len()];
        let t = self.tree(&adj, &skip, None, b)?;
        let Some(i) = self.first_bad(&t, &skip, b)? else {
            return Ok(Answer::Proved(self.section(t)));
        };
        let first = self.cycle(&t, i, b)?;
        let repairs = self.repairs(&adj, &first, b)?;
        let cycle = self.shortest(&adj, first, &repairs, b)?;
        Ok(Answer::Refuted(Conflict {
            cycle,
            repairs,
            components: t.count,
            h1: self.edges.len() - (self.vertices - t.count),
        }))
    }

    /// Verify a simple directed traversal in original edge coordinates.
    pub fn verify_cycle(&self, c: &Cycle, b: &mut Budget) -> Checked<()> {
        self.index(b)?;
        require(!c.steps.is_empty() && c.steps.len() <= self.vertices)?;
        let mut seen = vec![false; self.vertices];
        let mut used = vec![false; self.edges.len()];
        let mut last = None;
        let mut total = self.kind.identity();
        for &s in &c.steps {
            b.spend(10)?;
            require(s.edge < used.len() && !used[s.edge])?;
            used[s.edge] = true;
            let (u, v) = self.ends(s);
            require(!seen[u] && last.is_none_or(|prev| prev == u))?;
            seen[u] = true;
            last = Some(v);
            total = self.kind.join(
                total,
                self.kind.oriented(self.edges[s.edge].value, s.forward)?,
            )?;
        }
        require(
            last == Some(self.ends(c.steps[0]).0)
                && total == c.obstruction
                && total != self.kind.identity(),
        )
    }

    pub fn additive_dual(&self, c: &Cycle, b: &mut Budget) -> Checked<Vec<Rat>> {
        require(self.kind == Kind::Additive)?;
        self.verify_cycle(c, b)?;
        b.reserve(self.edges.len(), 1)?;
        let mut y = vec![Rat::ZERO; self.edges.len()];
        for s in &c.steps {
            y[s.edge] = Rat::integer(if s.forward { 1 } else { -1 }).div(c.obstruction)?;
        }
        self.verify_additive_dual(&y, b)?;
        Ok(y)
    }

    /// Scatter a proposed dual along original incidences, without constructing
    /// a dense matrix or consulting the spanning tree.
    pub fn verify_additive_dual(&self, y: &[Rat], b: &mut Budget) -> Checked<()> {
        require(self.kind == Kind::Additive && y.len() == self.edges.len())?;
        b.reserve(1, self.vertices)?;
        b.spend(self.edges.len().saturating_mul(10))?;
        let mut boundary = vec![Rat::ZERO; self.vertices];
        let mut value = Rat::ZERO;
        for (e, &q) in self.edges.iter().zip(y) {
            require(e.from < self.vertices && e.to < self.vertices)?;
            if e.from != e.to {
                boundary[e.from] = boundary[e.from].sub(q)?;
                boundary[e.to] = boundary[e.to].add(q)?;
            }
            value = value.add(q.mul(e.value)?)?;
        }
        require(value == Rat::ONE && boundary.iter().all(|q| q.n == 0))
    }

    /// A decision policy on an already replayed conflict, strictly separate
    /// from the consistency verdict. Additive edits cost |observed-restored|.
    /// For positive rates use |observed-restored| / observed. No index-based
    /// tie break and no claim that this identifies the historical cause.
    pub fn rank_repairs(&self, c: &Conflict, b: &mut Budget) -> Checked<Ranking> {
        self.verify_cycle(&c.cycle, b)?;
        require(
            c.repairs.len() <= c.cycle.steps.len() && c.repairs.windows(2).all(|w| w[0] < w[1]),
        )?;
        b.reserve(self.edges.len(), 1)?;
        b.reserve(c.repairs.len(), 4)?;
        let mut orientation = vec![None; self.edges.len()];
        for s in &c.cycle.steps {
            orientation[s.edge] = Some(s.forward);
        }
        let mut options = Vec::new();
        let mut best: Option<Rat> = None;
        let mut recommended = None;
        for &edge in &c.repairs {
            b.spend(12)?;
            let forward = orientation
                .get(edge)
                .copied()
                .flatten()
                .ok_or(Stop::Invalid)?;
            let obstruction = self.kind.oriented(c.cycle.obstruction, forward)?;
            let observed = self.edges[edge].value;
            let restored = self.kind.difference(observed, obstruction)?;
            let cost = match self.kind {
                Kind::Additive => obstruction.abs()?,
                Kind::Multiplicative => Rat::ONE.sub(restored.div(observed)?)?.abs()?,
            };
            options.push(Edit {
                edge,
                restored,
                obstruction,
                cost,
            });
            if let Some(old) = best {
                if cost == old {
                    recommended = None;
                    continue;
                }
                if cost.cmp_checked(old)?.is_gt() {
                    continue;
                }
            }
            best = Some(cost);
            recommended = Some(edge);
        }
        Ok(Ranking {
            options,
            recommended,
        })
    }

    /// Rotate the traversal to start in the recorded direction of an edge.
    pub fn orient(&self, c: &Cycle, edge: usize, b: &mut Budget) -> Checked<Cycle> {
        self.verify_cycle(c, b)?;
        b.reserve(c.steps.len(), 3)?;
        let forward = c
            .steps
            .iter()
            .find(|s| s.edge == edge)
            .ok_or(Stop::Invalid)?
            .forward;
        let mut steps = if forward {
            c.steps.clone()
        } else {
            c.steps.iter().rev().map(|s| s.reverse()).collect()
        };
        let start = steps
            .iter()
            .position(|s| s.edge == edge)
            .ok_or(Stop::Invalid)?;
        steps.rotate_left(start);
        let out = Cycle {
            steps,
            obstruction: self.kind.oriented(c.obstruction, forward)?,
        };
        self.verify_cycle(&out, b)?;
        Ok(out)
    }

    /// Linear-time decision replay. No call to the forest solver or to a
    /// localization search. Component counting ignores numerical values.
    pub fn verify_forest(
        &self,
        proof: &Answer<GraphSection, Cycle>,
        b: &mut Budget,
    ) -> Checked<()> {
        match proof {
            Answer::Proved(s) => self.verify_section(s, b),
            Answer::Refuted(c) => self.verify_cycle(c, b),
            Answer::Unknown(_) => Err(Stop::Unsupported),
        }
    }
    fn verify_section(&self, s: &GraphSection, b: &mut Budget) -> Checked<()> {
        require(s.values.len() == self.vertices)?;
        let adj = self.index(b)?;
        b.reserve(self.vertices, 2)?;
        b.spend(self.edges.len().saturating_mul(6))?;
        let mut seen = vec![false; self.vertices];
        let mut stack = Vec::new();
        let mut components = 0;
        for (i, q) in s.values.iter().enumerate() {
            q.validate()?;
            require(self.kind != Kind::Multiplicative || q.n > 0)?;
            if seen[i] {
                continue;
            }
            components += 1;
            seen[i] = true;
            stack.push(i);
            while let Some(u) = stack.pop() {
                for &step in &adj[u] {
                    let v = self.ends(step).1;
                    if !seen[v] {
                        seen[v] = true;
                        stack.push(v);
                    }
                }
            }
        }
        for e in &self.edges {
            require(self.kind.difference(s.values[e.to], s.values[e.from])? == e.value)?;
        }
        require(
            s.components == components && s.h1 == self.edges.len() - (self.vertices - components),
        )
    }

    /// Independent check of the localization rule by literal single-edge
    /// exclusions. An edge outside the shown cycle cannot repair that cycle.
    pub fn replay(&self, proof: &Diagnosis, b: &mut Budget) -> Checked<()> {
        match proof {
            Answer::Unknown(_) => Err(Stop::Unsupported),
            Answer::Proved(s) => self.verify_section(s, b),
            Answer::Refuted(c) => {
                let adj = self.index(b)?;
                let mut skip = vec![false; self.edges.len()];
                self.verify_cycle(&c.cycle, b)?;
                b.reserve(self.edges.len(), 1)?;
                let mut works = vec![false; self.edges.len()];
                for s in &c.cycle.steps {
                    skip[s.edge] = true;
                    let e = self.edges[s.edge];
                    let t = self.tree(&adj, &skip, Some(e.from), b)?;
                    // Deleting an edge of the verified cycle cannot disconnect it.
                    require(
                        t.count == c.components
                            && c.h1 == self.edges.len() - (self.vertices - t.count),
                    )?;
                    if self.first_bad(&t, &skip, b)?.is_none() {
                        let predicted = self.kind.difference(t.x[e.to], t.x[e.from])?;
                        let delta = self.kind.difference(e.value, predicted)?;
                        require(self.kind.oriented(delta, s.forward)? == c.cycle.obstruction)?;
                        require(t.depth[e.to] + 1 == c.cycle.steps.len())?;
                        works[s.edge] = true;
                    }
                    skip[s.edge] = false;
                }
                require(
                    (0..works.len())
                        .filter(|&i| works[i])
                        .eq(c.repairs.iter().copied()),
                )?;
                // With no repair the single-deletion checks above give no
                // distance bound. In any shorter bad cycle, BFS from a cycle
                // vertex must have a bad chord whose closed walk is shorter.
                let length = c.cycle.steps.len();
                if c.repairs.is_empty() && length > 1 {
                    for root in 0..self.vertices {
                        let t = self.tree(&adj, &skip, Some(root), b)?;
                        b.spend(self.edges.len().saturating_mul(5))?;
                        for e in &self.edges {
                            if t.depth[e.from] + t.depth[e.to] + 1 < length {
                                require(self.kind.join(t.x[e.from], e.value)? == t.x[e.to])?;
                            }
                        }
                    }
                }
                Ok(())
            }
        }
    }
}
