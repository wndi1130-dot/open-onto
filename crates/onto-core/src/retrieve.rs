//! Deterministic weighted, bipartite retrieval. Node numbers are local to a snapshot.
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Sentence,
    Statement,
    Entity,
}
#[derive(Debug, Clone)]
pub struct PprParams {
    pub reset: f64,
    pub passage_weight: f64,
    pub max_iter: usize,
}
impl Default for PprParams {
    fn default() -> Self {
        Self {
            reset: 0.5,
            passage_weight: 0.05,
            max_iter: 12,
        }
    }
}

#[derive(Debug)]
pub struct Csr {
    pub offsets: Vec<usize>,
    pub targets: Vec<usize>,
    pub weights: Vec<f64>,
    pub alive: Vec<bool>,
    pub root: Vec<usize>,
    pub kinds: Vec<NodeKind>,
}

fn find(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i]
    }
    i
}

impl Csr {
    pub fn new(
        kinds: Vec<NodeKind>,
        edges: &[(usize, usize)],
        mut alive: Vec<bool>,
        same: &[(usize, usize)],
    ) -> Self {
        let n = kinds.len();
        alive.resize(n, false);
        let mut root: Vec<_> = (0..n).collect();
        for &(a, b) in same {
            if a < n && b < n && kinds[a] == NodeKind::Entity && kinds[b] == NodeKind::Entity {
                let (a, b) = (find(&mut root, a), find(&mut root, b));
                root[a.max(b)] = a.min(b);
            }
        }
        for i in 0..n {
            root[i] = find(&mut root, i);
        }
        let mut pairs = Vec::with_capacity(edges.len() * 2);
        for &(a, b) in edges {
            if a >= n || b >= n || !alive[a] || !alive[b] {
                continue;
            }
            let (a, b) = (root[a], root[b]);
            if a != b && alive[a] && alive[b] {
                pairs.extend([(a, b), (b, a)]);
            }
        }
        pairs.sort_unstable();
        pairs.dedup();
        let mut offsets = vec![0; n + 1];
        for &(a, _) in &pairs {
            offsets[a + 1] += 1
        }
        for i in 0..n {
            offsets[i + 1] += offsets[i]
        }
        let targets: Vec<_> = pairs.into_iter().map(|(_, b)| b).collect();
        // Incident statements approximate passage frequency when no quote is available.
        let mut passage_sets = vec![BTreeSet::new(); n];
        for i in 0..n {
            if kinds[i] != NodeKind::Statement {
                continue;
            }
            let slice = &targets[offsets[i]..offsets[i + 1]];
            for &e in slice.iter().filter(|&&j| kinds[j] == NodeKind::Entity) {
                let mut found = false;
                for &s in slice.iter().filter(|&&j| kinds[j] == NodeKind::Sentence) {
                    passage_sets[e].insert(s);
                    found = true;
                }
                if !found {
                    passage_sets[e].insert(i);
                }
            }
        }
        let weights = targets
            .iter()
            .map(|&j| 1.0 / passage_sets[j].len().max(1) as f64)
            .collect();
        Self {
            offsets,
            targets,
            weights,
            alive,
            root,
            kinds,
        }
    }
    pub fn neighbors(&self, i: usize) -> &[usize] {
        &self.targets[self.offsets[i]..self.offsets[i + 1]]
    }
}

pub fn ppr(g: &Csr, seeds: &[(usize, f64)], p: &PprParams) -> Vec<f64> {
    let mut restart = vec![0.; g.kinds.len()];
    for &(i, w) in seeds {
        if i >= restart.len() || !g.alive[i] || !w.is_finite() || w <= 0. {
            continue;
        }
        let node = g.root[i];
        let gain = match g.kinds[node] {
            NodeKind::Sentence => p.passage_weight,
            NodeKind::Entity => 1. / g.neighbors(node).len().max(1) as f64,
            NodeKind::Statement => 1.,
        };
        restart[node] += w * gain;
    }
    let norm: f64 = restart.iter().sum();
    if norm == 0. {
        return restart;
    }
    for r in &mut restart {
        *r /= norm;
    }
    let mut score = restart.clone();
    let mut next = vec![0.; score.len()];
    let sums: Vec<f64> = g
        .offsets
        .windows(2)
        .map(|w| g.weights[w[0]..w[1]].iter().sum())
        .collect();
    for _ in 0..p.max_iter {
        next.fill(0.);
        let mut back = p.reset;
        for (i, &mass) in score.iter().enumerate() {
            let flow = (1. - p.reset) * mass;
            if sums[i] == 0. {
                back += flow;
                continue;
            }
            for k in g.offsets[i]..g.offsets[i + 1] {
                next[g.targets[k]] += flow * g.weights[k] / sums[i];
            }
        }
        for (x, r) in next.iter_mut().zip(&restart) {
            *x += back * r
        }
        std::mem::swap(&mut score, &mut next);
    }
    score
}

pub fn rrf(lists: &[&[usize]], k: f64) -> Vec<(usize, f64)> {
    let mut scores = BTreeMap::new();
    for list in lists {
        for (rank, &node) in list.iter().enumerate() {
            *scores.entry(node).or_insert(0.0) += 1. / (k + (rank + 1) as f64);
        }
    }
    let mut out: Vec<_> = scores.into_iter().collect();
    out.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mass_conserved_with_dangling_and_withdrawn_nodes() {
        use NodeKind::*;
        let g = Csr::new(
            vec![Sentence, Statement, Entity, Entity, Statement, Sentence],
            &[(0, 1), (1, 2), (3, 4)],
            vec![true, true, true, true, false, true],
            &[(2, 3)],
        );
        let x = ppr(&g, &[(0, 1.), (5, 1.)], &PprParams::default());
        assert!((x.iter().sum::<f64>() - 1.).abs() < 1e-10);
        assert!(x[2] > 0. && x[5] > 0.);
        assert_eq!(x[4], 0.);
        assert_eq!(g.root[3], 2);
    }
}
