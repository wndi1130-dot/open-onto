//! Shared iterative Tarjan SCC. Components are emitted in reverse topological
//! order. Vertex IDs are in ascending order within a component.
use crate::kernel::{Checked, Stop, lin::Budget, rat::require};

pub(crate) struct Components {
    pub of: Vec<usize>,
    pub groups: Vec<Vec<usize>>,
}

pub(crate) fn tarjan(adj: &[Vec<usize>], b: &mut Budget) -> Checked<Components> {
    let n = adj.len();
    b.reserve(n, 9)?;
    let mut index = vec![usize::MAX; n];
    let mut low = vec![0; n];
    let mut of = vec![usize::MAX; n];
    let mut stack = Vec::with_capacity(n);
    let mut dfs = Vec::with_capacity(n);
    let mut counter = 0;
    let mut count = 0;
    for root in 0..n {
        if index[root] != usize::MAX {
            continue;
        }
        dfs.push((root, 0usize));
        while let Some((u, next)) = dfs.last_mut() {
            let u = *u;
            if index[u] == usize::MAX {
                index[u] = counter;
                low[u] = counter;
                counter += 1;
                stack.push(u);
                b.spend(adj[u].len())?;
            }
            if let Some(&v) = adj[u].get(*next) {
                *next += 1;
                require(v < n)?;
                if index[v] == usize::MAX {
                    dfs.push((v, 0));
                } else if of[v] == usize::MAX {
                    low[u] = low[u].min(index[v]);
                }
                continue;
            }
            dfs.pop();
            if low[u] == index[u] {
                loop {
                    let v = stack.pop().ok_or(Stop::Invalid)?;
                    of[v] = count;
                    if v == u {
                        break;
                    }
                }
                count += 1;
            }
            if let Some(&(p, _)) = dfs.last() {
                low[p] = low[p].min(low[u]);
            }
        }
    }
    let mut groups = vec![vec![]; count];
    for (i, &component) in of.iter().enumerate() {
        groups[component].push(i);
    }
    Ok(Components { of, groups })
}

#[test]
fn tarjan_matches_mutual_reachability_on_all_three_vertex_digraphs() -> Checked<()> {
    for mask in 0..512 {
        let mut graph = vec![vec![]; 3];
        let mut reach = [[false; 3]; 3];
        for (i, row) in reach.iter_mut().enumerate() {
            for (j, entry) in row.iter_mut().enumerate() {
                if mask & (1 << (i * 3 + j)) != 0 {
                    graph[i].push(j);
                    *entry = true;
                }
            }
            row[i] = true;
        }
        for k in 0..3 {
            for i in 0..3 {
                for j in 0..3 {
                    reach[i][j] |= reach[i][k] && reach[k][j];
                }
            }
        }
        let s = tarjan(&graph, &mut Budget::default())?;
        for (i, row) in reach.iter().enumerate() {
            for (j, &entry) in row.iter().enumerate() {
                assert_eq!(s.of[i] == s.of[j], entry && reach[j][i]);
                if entry {
                    assert!(s.of[i] >= s.of[j]);
                }
            }
        }
    }
    Ok(())
}
