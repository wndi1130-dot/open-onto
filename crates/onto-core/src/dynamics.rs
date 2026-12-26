//! Explicit-graph Bayes-Ball reachability (DAG-only, with explicit recorded-graph disclaimer),
//! observational-vs-causal rung audit, and balancing-loop delay oscillation detection.

use std::collections::{BTreeMap, BTreeSet};

use crate::causal;
use crate::model::*;
use crate::state::{canonical_entities, inactive};

#[derive(Debug, Clone)]
pub struct Dag {
    pub parents: Vec<Vec<usize>>,
    pub children: Vec<Vec<usize>>,
}

/// Iterative `O(V + E)` Bayes-Ball active-trail reachability from `x` given conditioning set `z`.
/// Always interpreted strictly relative to the recorded DAG (unobserved confounders are invisible).
pub fn active_reach(g: &Dag, x: usize, z: &[bool]) -> Vec<bool> {
    let n = g.parents.len();
    if x >= n || z.len() != n {
        return Vec::new();
    }
    let mut anc = z.to_vec();
    let mut stack: Vec<usize> = (0..n).filter(|&i| z[i]).collect();
    while let Some(v) = stack.pop() {
        for &p in &g.parents[v] {
            if !anc[p] {
                anc[p] = true;
                stack.push(p);
            }
        }
    }
    let mut seen = vec![[false; 2]; n];
    let mut out = vec![false; n];
    let mut queue = vec![(x, 0usize)]; // 0 = moving up from child, 1 = moving down from parent
    while let Some((v, d)) = queue.pop() {
        if std::mem::replace(&mut seen[v][d], true) {
            continue;
        }
        if !z[v] {
            out[v] = true;
        }
        if d == 0 && !z[v] {
            for &p in &g.parents[v] {
                queue.push((p, 0));
            }
            for &c in &g.children[v] {
                queue.push((c, 1));
            }
        } else if d == 1 {
            if !z[v] {
                for &c in &g.children[v] {
                    queue.push((c, 1));
                }
            }
            if anc[v] {
                for &p in &g.parents[v] {
                    queue.push((p, 0));
                }
            }
        }
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CausalAuditKind {
    OpenBackdoor,
    ColliderOpened,
    DescendantAdjusted,
    CyclicUndetermined,
    RungGap,
    DelayOscillation,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct CausalAuditFinding {
    pub kind: CausalAuditKind,
    pub statement: StatementId,
    pub message: String,
    pub disclaimer: &'static str,
}

const RECORDED_GRAPH_DISCLAIMER: &str =
    "Evaluated strictly on the recorded ledger graph; unrecorded confounders cannot be ruled out.";

/// Audit causal claims for observational-to-causal rung leaps, recorded backdoors/colliders,
/// and balancing-loop delay oscillation (`k * tau > 1/e` or `pi/2`).
pub fn audit_dynamics(s: &State, scope: Option<&InquiryId>) -> Vec<CausalAuditFinding> {
    let mut out = Vec::new();
    let canon = canonical_entities(s).0;
    let root = |id: &EntityId| canon.get(id).unwrap_or(id).clone();
    let in_scope = |sid: &StatementId| {
        !inactive(s, sid)
            && scope.is_none_or(|q| {
                s.inquiry_statements
                    .get(q)
                    .is_some_and(|set| set.contains(sid))
            })
    };

    let report = causal::report_for(s, scope);
    let cyclic_nodes: BTreeSet<EntityId> = report
        .cycles
        .iter()
        .flat_map(|c| c.iter().cloned())
        .collect();

    // Build recorded directed graph for DAG-eligible links
    let mut nodes_set: BTreeSet<EntityId> = BTreeSet::new();
    let mut dir_edges: Vec<(EntityId, EntityId, StatementId)> = Vec::new();
    for l in s.links.values() {
        if !in_scope(&l.statement)
            || !matches!(l.family, LinkFamily::Causes | LinkFamily::DependsOn)
        {
            continue;
        }
        let (a, b) = if l.family == LinkFamily::Causes {
            (root(&l.src), root(&l.dst))
        } else {
            (root(&l.dst), root(&l.src))
        };
        nodes_set.insert(a.clone());
        nodes_set.insert(b.clone());
        dir_edges.push((a, b, l.statement.clone()));
    }
    // Also lift causal HyperLink edges (Cause/Agent -> Effect) into the DAG audit.
    for h in s.hyperlinks.values() {
        if !in_scope(&h.statement)
            || !matches!(h.family, LinkFamily::Causes | LinkFamily::DependsOn)
        {
            continue;
        }
        let effects: Vec<EntityId> = h
            .members
            .iter()
            .filter(|m| m.role == HyperRole::Effect)
            .map(|m| root(&m.entity))
            .collect();
        for m in &h.members {
            if matches!(m.role, HyperRole::Cause | HyperRole::Agent) {
                let src = root(&m.entity);
                for dst in &effects {
                    if &src != dst {
                        nodes_set.insert(src.clone());
                        nodes_set.insert(dst.clone());
                        dir_edges.push((src.clone(), dst.clone(), h.statement.clone()));
                    }
                }
            }
        }
    }
    let nodes: Vec<EntityId> = nodes_set.into_iter().collect();
    let idx: BTreeMap<&EntityId, usize> = nodes.iter().enumerate().map(|(i, e)| (e, i)).collect();
    let n = nodes.len();

    for (src, dst, sid) in &dir_edges {
        let frame = s.frames.get(sid);
        let design = frame.map(|f| f.design).unwrap_or(EvidenceDesign::Unknown);

        // 1. Observational -> Causal RungGap
        if design == EvidenceDesign::Observational {
            out.push(CausalAuditFinding {
                kind: CausalAuditKind::RungGap,
                statement: sid.clone(),
                message: format!(
                    "Causal claim {} -> {} relies on Observational evidence (L1); verify identification or adjustment before causal/interventional claims",
                    causal::name(s, src),
                    causal::name(s, dst)
                ),
                disclaimer: RECORDED_GRAPH_DISCLAIMER,
            });
        }

        // 2. Backdoor / Collider check when `adjusted_for` is declared
        if let Some(f) = frame
            && !f.adjusted_for.is_empty()
        {
            if cyclic_nodes.contains(src) || cyclic_nodes.contains(dst) {
                out.push(CausalAuditFinding {
                    kind: CausalAuditKind::CyclicUndetermined,
                    statement: sid.clone(),
                    message: format!(
                        "Cannot run DAG Bayes-Ball on {} -> {} because endpoints belong to a feedback cycle",
                        causal::name(s, src),
                        causal::name(s, dst)
                    ),
                    disclaimer: RECORDED_GRAPH_DISCLAIMER,
                });
                continue;
            }
            let x = idx[src];
            let y = idx[dst];
            let mut z = vec![false; n];
            for adj_e in &f.adjusted_for {
                if let Some(&zi) = idx.get(&root(adj_e)) {
                    z[zi] = true;
                }
            }
            // Build backdoor graph (removing all outgoing edges from x) AND collider-check graph
            // (removing only the direct x -> y edge so X -> Coll <- Y and M-bias colliders stay visible).
            let mut bd_parents = vec![Vec::new(); n];
            let mut bd_children = vec![Vec::new(); n];
            let mut co_parents = vec![Vec::new(); n];
            let mut co_children = vec![Vec::new(); n];
            for (u, v, _) in &dir_edges {
                let (ui, vi) = (idx[u], idx[v]);
                if ui != x {
                    bd_children[ui].push(vi);
                    bd_parents[vi].push(ui);
                }
                if !(ui == x && vi == y) {
                    co_children[ui].push(vi);
                    co_parents[vi].push(ui);
                }
            }
            let bd_dag = Dag {
                parents: bd_parents,
                children: bd_children,
            };
            let co_dag = Dag {
                parents: co_parents,
                children: co_children,
            };
            let co_empty = active_reach(&co_dag, x, &vec![false; n]);
            let co_z = active_reach(&co_dag, x, &z);
            let bd_z = active_reach(&bd_dag, x, &z);
            if !co_empty[y] && co_z[y] {
                out.push(CausalAuditFinding {
                    kind: CausalAuditKind::ColliderOpened,
                    statement: sid.clone(),
                    message: format!(
                        "Conditioning set opens a previously blocked collider path between {} and {}",
                        causal::name(s, src),
                        causal::name(s, dst)
                    ),
                    disclaimer: RECORDED_GRAPH_DISCLAIMER,
                });
            } else if bd_z[y] {
                out.push(CausalAuditFinding {
                    kind: CausalAuditKind::OpenBackdoor,
                    statement: sid.clone(),
                    message: format!(
                        "Recorded backdoor path between {} and {} remains open after conditioning",
                        causal::name(s, src),
                        causal::name(s, dst)
                    ),
                    disclaimer: RECORDED_GRAPH_DISCLAIMER,
                });
            }
        }
    }

    // 3. Delay oscillation check on HyperLinks with both lag and adjustment time (`k * tau > 1/e`)
    for h in s.hyperlinks.values() {
        if !in_scope(&h.statement) || h.polarity != Some(Polarity::Inhibits) {
            continue;
        }
        if let Some(dyn_) = &h.dynamics
            && let (Some(lag), Some(adj)) = (&dyn_.lag, &dyn_.adjustment)
            && adj.hi > 0
        {
            let kt_lo = lag.lo as f64 / adj.hi as f64;
            let kt_hi = lag.hi as f64 / adj.lo.max(1) as f64;
            let osc_thresh = 1.0 / std::f64::consts::E;
            let div_thresh = std::f64::consts::FRAC_PI_2;
            if kt_hi > osc_thresh {
                let band = if kt_lo > div_thresh {
                    "divergent oscillation (k*tau > pi/2)"
                } else if kt_lo > osc_thresh {
                    "damped oscillation (k*tau > 1/e)"
                } else {
                    "straddles oscillation threshold (depends on exact delay within range)"
                };
                out.push(CausalAuditFinding {
                    kind: CausalAuditKind::DelayOscillation,
                    statement: h.statement.clone(),
                    message: format!(
                        "Inhibitory delayed mechanism '{}' has k*tau in [{kt_lo:.2}, {kt_hi:.2}] -> {band} (single-delay linear approximation)",
                        h.label
                    ),
                    disclaimer: "Single-delay linear approximation (dx/dt = -k*x(t-tau)); multi-state systems may differ.",
                });
            }
        }
    }

    out
}
