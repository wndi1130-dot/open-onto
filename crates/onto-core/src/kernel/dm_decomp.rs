//! Dulmage–Mendelsohn decomposition. Matching is a statement about a sparsity
//! pattern. Only checked equations can certify numerical consistency.
use crate::kernel::{
    Checked, Rat, Stop,
    graph_alg::tarjan,
    lin::{self, Budget, Linear},
    rat::require,
};
use std::collections::{BTreeSet, VecDeque};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bipartite {
    variables: usize,
    rows: Vec<Vec<usize>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matching {
    pub eq_to_var: Vec<Option<usize>>,
    pub var_to_eq: Vec<Option<usize>>,
}
impl Matching {
    pub fn size(&self) -> usize {
        self.eq_to_var.iter().flatten().count()
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Block {
    pub equations: Vec<usize>,
    pub variables: Vec<usize>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decomposition {
    pub matching: Matching,
    pub over: Block,
    /// Balanced SCCs, dependencies first. Each multi-row block is simultaneous.
    pub well: Vec<Block>,
    /// (producer, consumer) indices in well, sorted and unique.
    pub dag: Vec<(usize, usize)>,
    pub under: Block,
    pub surplus: usize,
    pub blind_spots: usize,
    /// An optimal structural placement of one coordinate sensor per free column.
    pub sensors: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SensorPlan {
    pub selected: Vec<usize>,
    /// Residual Hall obstruction, empty if all variables can be matched.
    pub remaining: Block,
}

fn reach(
    adj: &[Vec<usize>],
    starts: impl Iterator<Item = usize>,
    b: &mut Budget,
) -> Checked<Vec<bool>> {
    b.reserve(adj.len(), 2)?;
    let mut seen = vec![false; adj.len()];
    let mut stack = Vec::new();
    for i in starts {
        seen[i] = true;
        stack.push(i);
    }
    while let Some(i) = stack.pop() {
        b.spend(adj[i].len())?;
        for &j in &adj[i] {
            if !seen[j] {
                seen[j] = true;
                stack.push(j);
            }
        }
    }
    Ok(seen)
}

impl Bipartite {
    /// Equation and variable coordinates are zero-based. Isolates are kept.
    pub fn new(variables: usize, mut rows: Vec<Vec<usize>>) -> Checked<Self> {
        variables.checked_add(rows.len()).ok_or(Stop::Limit)?;
        for row in &mut rows {
            row.sort_unstable();
            row.dedup();
            require(row.last().is_none_or(|&i| i < variables))?;
        }
        Ok(Self { variables, rows })
    }
    pub fn from_matrix(a: &[Vec<Rat>], variables: usize, b: &mut Budget) -> Checked<Self> {
        lin::validate(a, variables, b)?;
        b.reserve(a.len(), variables.checked_add(1).ok_or(Stop::Limit)?)?;
        let rows = a
            .iter()
            .map(|row| {
                row.iter()
                    .enumerate()
                    .filter_map(|(i, q)| (q.n != 0).then_some(i))
                    .collect()
            })
            .collect();
        Self::new(variables, rows)
    }

    /// Hopcroft–Karp. One BFS per phase and a current edge cursor per row.
    /// DFS uses a stack of rows. The previous matched column is the reverse
    /// edge needed when unwinding a successful alternating path.
    pub fn maximum_matching(&self, b: &mut Budget) -> Checked<Matching> {
        let (m, n) = (self.rows.len(), self.variables);
        b.reserve(m, 5)?;
        b.reserve(n, 1)?;
        let mut matching = Matching {
            eq_to_var: vec![None; m],
            var_to_eq: vec![None; n],
        };
        let mut level = vec![usize::MAX; m];
        let mut next = vec![0; m];
        let mut queue = VecDeque::with_capacity(m);
        let mut stack = Vec::with_capacity(m);
        loop {
            b.spend(m)?;
            for (r, d) in level.iter_mut().enumerate() {
                *d = usize::MAX;
                if matching.eq_to_var[r].is_none() {
                    *d = 0;
                    queue.push_back(r);
                }
            }
            let mut shortest = usize::MAX;
            while let Some(r) = queue.pop_front() {
                if level[r] >= shortest {
                    continue;
                }
                b.spend(self.rows[r].len())?;
                let depth = level[r] + 1;
                for &v in &self.rows[r] {
                    match matching.var_to_eq[v] {
                        None => shortest = shortest.min(depth),
                        Some(s) if level[s] == usize::MAX => {
                            level[s] = depth;
                            queue.push_back(s);
                        }
                        _ => {}
                    }
                }
            }
            if shortest == usize::MAX {
                break;
            }
            next.fill(0);
            let mut augmented = false;
            for root in 0..m {
                if level[root] != 0 || matching.eq_to_var[root].is_some() {
                    continue;
                }
                stack.push(root);
                while let Some(&r) = stack.last() {
                    b.spend(1)?;
                    let Some(&v) = self.rows[r].get(next[r]) else {
                        level[r] = usize::MAX;
                        stack.pop();
                        continue;
                    };
                    next[r] += 1;
                    let depth = level[r] + 1;
                    match matching.var_to_eq[v] {
                        Some(s) if depth < shortest && level[s] == depth => stack.push(s),
                        None if depth == shortest => {
                            let mut col = Some(v);
                            while let Some(i) = stack.pop() {
                                let c = col.ok_or(Stop::Invalid)?;
                                col = matching.eq_to_var[i].replace(c);
                                matching.var_to_eq[c] = Some(i);
                                level[i] = usize::MAX;
                            }
                            require(col.is_none())?;
                            augmented = true;
                        }
                        _ => {}
                    }
                }
            }
            require(augmented)?;
        }
        Ok(matching)
    }

    pub fn decompose(&self, b: &mut Budget) -> Checked<Decomposition> {
        self.partition(self.maximum_matching(b)?, b)
    }

    /// Verify the matching edges and the Kőnig cover, then replay alternating
    /// reachability and SCC membership without finding a new matching.
    pub fn verify(&self, proof: &Decomposition, b: &mut Budget) -> Checked<()> {
        require(
            proof.matching.eq_to_var.len() == self.rows.len()
                && proof.matching.var_to_eq.len() == self.variables,
        )?;
        b.reserve(self.rows.len() + self.variables, 1)?;
        require(self.partition(proof.matching.clone(), b)? == *proof)
    }

    fn partition(&self, matching: Matching, b: &mut Budget) -> Checked<Decomposition> {
        let (m, n) = (self.rows.len(), self.variables);
        b.reserve(m + n, 7)?;
        let mut forward = vec![vec![]; m + n];
        let mut reverse = vec![vec![]; m + n];
        for (r, row) in self.rows.iter().enumerate() {
            b.reserve(row.len(), 2)?;
            if let Some(c) = matching.eq_to_var[r] {
                require(row.binary_search(&c).is_ok() && matching.var_to_eq[c] == Some(r))?;
            }
            for &c in row {
                let (u, v) = if matching.eq_to_var[r] == Some(c) {
                    (m + c, r)
                } else {
                    (r, m + c)
                };
                forward[u].push(v);
                reverse[v].push(u);
            }
        }
        for (c, &r) in matching.var_to_eq.iter().enumerate() {
            if let Some(r) = r {
                require(r < m && matching.eq_to_var[r] == Some(c))?;
            }
        }
        let sensors: Vec<_> = (0..n)
            .filter(|&i| matching.var_to_eq[i].is_none())
            .collect();
        let o = reach(
            &forward,
            (0..m).filter(|&i| matching.eq_to_var[i].is_none()),
            b,
        )?;
        let u = reach(&reverse, sensors.iter().map(|i| m + i), b)?;
        require(!(0..m + n).any(|i| o[i] && u[i]))?;
        let block = |mask: &[bool]| Block {
            equations: (0..m).filter(|&i| mask[i]).collect(),
            variables: (0..n).filter(|&i| mask[m + i]).collect(),
        };
        let over = block(&o);
        let under = block(&u);
        // A matching and a vertex cover of equal size certify optimality.
        let size = matching.size();
        require(m - over.equations.len() + over.variables.len() == size)?;
        require(n - under.variables.len() + under.equations.len() == size)?;
        let balanced: Vec<_> = (0..m).filter(|&i| !o[i] && !u[i]).collect();
        let mut slot = vec![usize::MAX; m];
        for (i, &r) in balanced.iter().enumerate() {
            slot[r] = i;
        }
        let mut adj = vec![vec![]; balanced.len()];
        for (r, row) in self.rows.iter().enumerate() {
            b.spend(row.len())?;
            for &v in row {
                require((!o[r] || o[m + v]) && (!u[m + v] || u[r]))?;
                if slot[r] != usize::MAX && !o[m + v] {
                    let owner = matching.var_to_eq[v].ok_or(Stop::Invalid)?;
                    require(slot[owner] != usize::MAX)?;
                    if owner != r {
                        adj[slot[owner]].push(slot[r]);
                    }
                }
            }
        }
        let (well, dag) = fine_blocks(&balanced, &adj, &matching, b)?;
        Ok(Decomposition {
            matching,
            over,
            well,
            dag,
            under,
            surplus: m - size,
            blind_spots: n - size,
            sensors,
        })
    }

    /// A proposed row raises the matching rank exactly when it touches a
    /// currently under-determined column. Recompute U after each accepted row.
    pub fn place_sensors(&self, candidates: &[Vec<usize>], b: &mut Budget) -> Checked<SensorPlan> {
        for row in candidates {
            b.spend(row.len())?;
            require(row.iter().all(|&v| v < self.variables))?;
        }
        b.reserve(self.rows.len(), 1)?;
        for row in &self.rows {
            b.reserve(row.len(), 1)?;
        }
        let mut graph = self.clone();
        let mut dm = graph.decompose(b)?;
        let mut selected = Vec::new();
        for (i, row) in candidates.iter().enumerate() {
            if dm.blind_spots == 0 {
                break;
            }
            if row
                .iter()
                .any(|v| dm.under.variables.binary_search(v).is_ok())
            {
                b.reserve(row.len() + 1, 1)?;
                let mut row = row.clone();
                row.sort_unstable();
                row.dedup();
                graph.rows.push(row);
                selected.push(i);
                let old = dm.blind_spots;
                dm = graph.decompose(b)?;
                require(dm.blind_spots + 1 == old)?;
            }
        }
        Ok(SensorPlan {
            selected,
            remaining: dm.under,
        })
    }
}

type Dag = Vec<(usize, usize)>;
fn fine_blocks(
    eqs: &[usize],
    adj: &[Vec<usize>],
    matching: &Matching,
    b: &mut Budget,
) -> Checked<(Vec<Block>, Dag)> {
    let s = tarjan(adj, b)?;
    let n = s.groups.len();
    b.reserve(n, 7)?;
    let mut out = vec![BTreeSet::new(); n];
    let mut incoming = vec![0usize; n];
    for (i, row) in adj.iter().enumerate() {
        b.reserve(row.len(), 2)?;
        for &j in row {
            let (a, c) = (s.of[i], s.of[j]);
            if a != c && out[a].insert(c) {
                incoming[c] += 1;
            }
        }
    }
    // Canonical ties use the first equation, independent of the chosen matching.
    let key = |i: usize| (eqs[s.groups[i][0]], i);
    let mut ready: BTreeSet<_> = (0..n).filter(|&i| incoming[i] == 0).map(key).collect();
    let mut order = vec![0; n];
    let mut blocks = Vec::with_capacity(n);
    while let Some((_, i)) = ready.pop_first() {
        order[i] = blocks.len();
        let equations: Vec<_> = s.groups[i].iter().map(|&r| eqs[r]).collect();
        let mut variables = equations
            .iter()
            .map(|&r| matching.eq_to_var[r].ok_or(Stop::Invalid))
            .collect::<Checked<Vec<_>>>()?;
        variables.sort_unstable();
        blocks.push(Block {
            equations,
            variables,
        });
        for &j in &out[i] {
            incoming[j] -= 1;
            if incoming[j] == 0 {
                ready.insert(key(j));
            }
        }
    }
    require(blocks.len() == n)?;
    let mut dag = Vec::new();
    for (i, row) in out.iter().enumerate() {
        for &j in row {
            dag.push((order[i], order[j]));
        }
    }
    dag.sort_unstable();
    Ok((blocks, dag))
}

mod numeric;
pub use numeric::*;
#[cfg(test)]
mod tests;
