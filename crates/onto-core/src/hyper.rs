//! Dual-incidence HyperCsr and 2-phase soft-conjunctive Higher-Order PPR (HO-PPR).
//! Pure deterministic Rust, zero external graph crates, no clique expansion.

use std::collections::{BTreeMap, BTreeSet};

use crate::model::*;
use crate::state::{canonical_entities, inactive};

#[derive(Debug, Clone, serde::Serialize)]
pub struct HoParams {
    pub reset: f64,
    pub rounds: usize,
    pub gate_rounds: usize,
    pub floor: f64,
    pub active: f64,
    pub tol: f64,
}

impl Default for HoParams {
    fn default() -> Self {
        Self {
            reset: 0.5,
            rounds: 16,
            gate_rounds: 4,
            floor: 0.15,
            active: 1e-3,
            tol: 1e-9,
        }
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct HoRank {
    pub vertex: Vec<f64>,
    pub edge: Vec<f64>,
    pub residual: f64,
    pub rounds: usize,
}

/// Compact dual-incidence representation over entities (vertices) and links/hyperlinks (edges).
#[derive(Debug, Clone, Default)]
pub struct HyperCsr {
    pub entities: Vec<EntityId>,
    pub entity_index: BTreeMap<EntityId, usize>,
    pub edge_ids: Vec<String>,
    pub edge_statements: Vec<StatementId>,
    pub e_off: Vec<usize>,
    pub e_vtx: Vec<usize>,
    pub e_w: Vec<f64>,
    pub e_input: Vec<bool>,
    pub v_off: Vec<usize>,
    pub v_edge: Vec<usize>,
    pub v_w: Vec<f64>,
    /// Required active inputs for soft-conjunctive gating (`None` = ungated / AnyOf).
    pub gate: Vec<Option<u32>>,
    pub alive_e: Vec<bool>,
}

impl HyperCsr {
    /// Build a deterministic `HyperCsr` from active `Link` and `HyperLink` records.
    /// Binary links superseded by `HyperLink.refines` are omitted to prevent double counting.
    pub fn build(s: &State, scope: Option<&InquiryId>) -> Self {
        let canon = canonical_entities(s).0;
        let root = |id: &EntityId| canon.get(id).unwrap_or(id).clone();
        let refined: BTreeSet<&LinkId> = s
            .hyperlinks
            .values()
            .filter(|h| !inactive(s, &h.statement))
            .filter_map(|h| h.refines.as_ref())
            .collect();
        let in_scope = |sid: &StatementId| {
            !inactive(s, sid)
                && scope.is_none_or(|q| {
                    s.inquiry_statements
                        .get(q)
                        .is_some_and(|set| set.contains(sid))
                })
        };

        let mut ent_set: BTreeSet<EntityId> = BTreeSet::new();
        struct BuiltEdge {
            id: String,
            stmt: StatementId,
            members: Vec<(EntityId, f64, bool)>,
            gate: Option<u32>,
        }
        let mut built_edges: Vec<BuiltEdge> = Vec::new();

        for l in s.links.values() {
            if refined.contains(&l.id) || !in_scope(&l.statement) {
                continue;
            }
            let a = root(&l.src);
            let b = root(&l.dst);
            ent_set.insert(a.clone());
            ent_set.insert(b.clone());
            let mut members = vec![(a, 1.0, true)];
            if b != members[0].0 {
                members.push((b, 1.0, false));
            }
            built_edges.push(BuiltEdge {
                id: l.id.0.clone(),
                stmt: l.statement.clone(),
                members,
                gate: None,
            });
        }

        for h in s.hyperlinks.values() {
            if !in_scope(&h.statement) || h.members.is_empty() || h.members.len() > 16 {
                continue;
            }
            let mut members = Vec::with_capacity(h.members.len());
            let mut input_count = 0u32;
            let mut cond_count = 0u32;
            for m in &h.members {
                let e = root(&m.entity);
                ent_set.insert(e.clone());
                let (w, is_in) = match m.role {
                    HyperRole::Cause | HyperRole::Agent => {
                        input_count += 1;
                        (1.0, true)
                    }
                    HyperRole::Condition => {
                        cond_count += 1;
                        (0.85, true)
                    }
                    HyperRole::Inhibitor => (0.85, false),
                    HyperRole::Effect => (1.25, false),
                    HyperRole::Member => (1.0, false),
                };
                members.push((e, w, is_in));
            }
            let gate = match h.combinator {
                HyperCombinator::AllOf => {
                    let req = input_count + cond_count;
                    (req >= 2).then_some(req)
                }
                HyperCombinator::AnyOf => (cond_count >= 1).then_some(1 + cond_count),
                HyperCombinator::AtLeast { min_active } => Some(u32::from(min_active) + cond_count),
            };
            built_edges.push(BuiltEdge {
                id: h.id.0.clone(),
                stmt: h.statement.clone(),
                members,
                gate,
            });
        }

        let entities: Vec<EntityId> = ent_set.into_iter().collect();
        let entity_index: BTreeMap<EntityId, usize> = entities
            .iter()
            .enumerate()
            .map(|(i, id)| (id.clone(), i))
            .collect();

        let n_v = entities.len();
        let mut e_off = Vec::with_capacity(built_edges.len() + 1);
        let mut e_vtx = Vec::new();
        let mut e_w = Vec::new();
        let mut e_input = Vec::new();
        let mut edge_ids = Vec::with_capacity(built_edges.len());
        let mut edge_statements = Vec::with_capacity(built_edges.len());
        let mut gate = Vec::with_capacity(built_edges.len());
        let mut alive_e = Vec::with_capacity(built_edges.len());
        let mut v_adj: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n_v];

        for (e_idx, re) in built_edges.into_iter().enumerate() {
            e_off.push(e_vtx.len());
            edge_ids.push(re.id);
            edge_statements.push(re.stmt);
            gate.push(re.gate);
            alive_e.push(true);
            for (ent, w, is_in) in re.members {
                if let Some(&v) = entity_index.get(&ent) {
                    e_vtx.push(v);
                    e_w.push(w);
                    e_input.push(is_in);
                    v_adj[v].push((e_idx, w));
                }
            }
        }
        e_off.push(e_vtx.len());

        let mut v_off = Vec::with_capacity(n_v + 1);
        let mut v_edge = Vec::new();
        let mut v_w = Vec::new();
        for adj in v_adj {
            v_off.push(v_edge.len());
            for (e_idx, w) in adj {
                v_edge.push(e_idx);
                v_w.push(w);
            }
        }
        v_off.push(v_edge.len());

        Self {
            entities,
            entity_index,
            edge_ids,
            edge_statements,
            e_off,
            e_vtx,
            e_w,
            e_input,
            v_off,
            v_edge,
            v_w,
            gate,
            alive_e,
        }
    }

    pub fn vertex_count(&self) -> usize {
        self.entities.len()
    }
    pub fn edge_count(&self) -> usize {
        self.edge_ids.len()
    }
}

/// 2-phase soft-conjunctive Higher-Order Personalized PageRank.
/// Gates update during the first `p.gate_rounds` passes, then freeze so the remaining
/// passes converge geometrically (`residual < p.tol`).
pub fn ho_ppr(
    g: &HyperCsr,
    seed_v: &[(usize, f64)],
    seed_e: &[(usize, f64)],
    p: &HoParams,
) -> HoRank {
    let nv = g.vertex_count();
    let ne = g.edge_count();
    if nv == 0 && ne == 0 {
        return HoRank {
            vertex: Vec::new(),
            edge: Vec::new(),
            residual: 0.0,
            rounds: 0,
        };
    }

    let mut rv = vec![0.0f64; nv];
    let mut re = vec![0.0f64; ne];
    let mut seed_sum = 0.0;
    for &(i, w) in seed_v {
        if i < nv && w.is_finite() && w > 0.0 {
            rv[i] += w;
            seed_sum += w;
        }
    }
    for &(i, w) in seed_e {
        if i < ne && w.is_finite() && w > 0.0 {
            re[i] += w;
            seed_sum += w;
        }
    }
    if seed_sum > 0.0 {
        for x in &mut rv {
            *x /= seed_sum;
        }
        for x in &mut re {
            *x /= seed_sum;
        }
    } else if nv > 0 {
        let u = 1.0 / nv as f64;
        rv.fill(u);
    }

    let v_deg: Vec<f64> = (0..nv)
        .map(|v| {
            let s: f64 = g.v_w[g.v_off[v]..g.v_off[v + 1]].iter().sum();
            if s > 0.0 { s } else { 1.0 }
        })
        .collect();
    let e_deg: Vec<f64> = (0..ne)
        .map(|e| {
            let s: f64 = g.e_w[g.e_off[e]..g.e_off[e + 1]].iter().sum();
            if s > 0.0 { s } else { 1.0 }
        })
        .collect();

    let mut sv = rv.clone();
    let mut xe = re.clone();
    let mut gates = vec![1.0f64; ne];
    let alpha = p.reset.clamp(0.05, 0.95);
    let mut residual = 0.0;
    let mut rounds_done = 0usize;

    for r in 0..p.rounds {
        rounds_done = r + 1;
        // Phase 1: V -> E
        let mut next_e = vec![0.0f64; ne];
        for e in 0..ne {
            next_e[e] = alpha * re[e];
        }
        for v in 0..nv {
            let mass = (1.0 - alpha) * sv[v] / v_deg[v];
            if mass == 0.0 {
                continue;
            }
            for idx in g.v_off[v]..g.v_off[v + 1] {
                let e = g.v_edge[idx];
                if g.alive_e[e] {
                    next_e[e] += mass * g.v_w[idx];
                }
            }
        }

        // Update soft-conjunctive gates only during gate_rounds; freeze afterwards for guaranteed convergence.
        if r < p.gate_rounds {
            let max_s = sv.iter().copied().fold(0.0f64, f64::max);
            let thresh = p.active * max_s;
            for (e, gate) in gates.iter_mut().enumerate() {
                if let Some(req) = g.gate[e]
                    && req > 0
                {
                    let mut active_in = 0u32;
                    for idx in g.e_off[e]..g.e_off[e + 1] {
                        if g.e_input[idx] && sv[g.e_vtx[idx]] > thresh {
                            active_in += 1;
                        }
                    }
                    let ratio = (f64::from(active_in) / f64::from(req)).min(1.0);
                    *gate = p.floor + (1.0 - p.floor) * ratio * ratio;
                } else {
                    *gate = 1.0;
                }
            }
        }

        // Phase 2: E -> V (gate applies to input -> output propagation; reverse retrieval stays open)
        let mut next_v = vec![0.0f64; nv];
        for v in 0..nv {
            next_v[v] = alpha * rv[v];
        }
        for e in 0..ne {
            if !g.alive_e[e] || next_e[e] == 0.0 {
                continue;
            }
            let base = (1.0 - alpha) * next_e[e] / e_deg[e];
            for idx in g.e_off[e]..g.e_off[e + 1] {
                let v = g.e_vtx[idx];
                let mult = if g.e_input[idx] { 1.0 } else { gates[e] };
                next_v[v] += base * mult * g.e_w[idx];
            }
        }

        // Normalize total mass across vertices (and edges separately) so ranking is scale-invariant.
        let sum_v: f64 = next_v.iter().sum();
        if sum_v > 0.0 {
            for x in &mut next_v {
                *x /= sum_v;
            }
        }
        let sum_e: f64 = next_e.iter().sum();
        if sum_e > 0.0 {
            for x in &mut next_e {
                *x /= sum_e;
            }
        }

        residual = sv
            .iter()
            .zip(&next_v)
            .map(|(a, b)| (a - b).abs())
            .sum::<f64>();
        sv = next_v;
        xe = next_e;
        if r >= p.gate_rounds && residual < p.tol {
            break;
        }
    }

    HoRank {
        vertex: sv,
        edge: xe,
        residual,
        rounds: rounds_done,
    }
}

/// Rank statements reachable from seed entities via `ho_ppr`.
pub fn rank_statements(
    s: &State,
    scope: Option<&InquiryId>,
    seed_entities: &[EntityId],
    params: &HoParams,
) -> Vec<(StatementId, f64)> {
    let csr = HyperCsr::build(s, scope);
    let canon = canonical_entities(s).0;
    let mut seeds = Vec::new();
    for eid in seed_entities {
        let r = canon.get(eid).unwrap_or(eid);
        if let Some(&idx) = csr.entity_index.get(r) {
            seeds.push((idx, 1.0));
        }
    }
    if seeds.is_empty() {
        return Vec::new();
    }
    let rank = ho_ppr(&csr, &seeds, &[], params);
    let mut stmt_scores: BTreeMap<StatementId, f64> = BTreeMap::new();
    for (e_idx, &score) in rank.edge.iter().enumerate() {
        let entry = stmt_scores
            .entry(csr.edge_statements[e_idx].clone())
            .or_insert(0.0);
        if score > *entry {
            *entry = score;
        }
    }
    let mut out: Vec<(StatementId, f64)> = stmt_scores.into_iter().collect();
    out.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    out
}
