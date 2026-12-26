//! Regime-conditional consistency, opposing-mechanism separation, explicit-relation
//! interval tightening (Tarski meet), and co-occurrence / missing-evidence coverage maps.
//!
//! Design discipline (Fable + Opus consensus):
//! - Opposing causal mechanisms under overlapping regimes are labeled `OpposingMechanisms`
//!   ("net effect requires magnitude measurement"), NEVER falsely called a logical contradiction.
//! - True contradictions are `DirectClash` (1-hop opposite signs, overlapping guards),
//!   `OrderParadox` (Precedes/IsA/PartOf cycle), and empty interval intersections (`IntervalClash`).

use std::collections::{BTreeMap, BTreeSet};

use crate::causal;
use crate::model::*;
use crate::state::{canonical_entities, inactive};
use crate::units;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GuardOverlap {
    Overlaps,
    Disjoint,
    Unknown,
}

/// Three-valued intersection of two `RegimeGuard`s (dates + closed key sets).
pub fn guard_overlap(a: &RegimeGuard, b: &RegimeGuard) -> GuardOverlap {
    if let (Some(af), Some(bt)) = (&a.valid_from, &b.valid_to)
        && let (Some(a_start), Some(b_end)) = (af.to_start_ts(), bt.to_end_ts())
        && a_start > b_end
    {
        return GuardOverlap::Disjoint;
    }
    if let (Some(bf), Some(at)) = (&b.valid_from, &a.valid_to)
        && let (Some(b_start), Some(a_end)) = (bf.to_start_ts(), at.to_end_ts())
        && b_start > a_end
    {
        return GuardOverlap::Disjoint;
    }
    let mut any_unknown = false;
    let keys: BTreeSet<&String> = a.predicates.keys().chain(b.predicates.keys()).collect();
    for k in keys {
        match (a.predicates.get(k), b.predicates.get(k)) {
            (Some(sa), Some(sb)) => {
                if sa.is_disjoint(sb) {
                    return GuardOverlap::Disjoint;
                }
            }
            (Some(_), None) | (None, Some(_)) => {
                any_unknown = true;
            }
            (None, None) => {}
        }
    }
    if any_unknown {
        GuardOverlap::Unknown
    } else {
        GuardOverlap::Overlaps
    }
}

pub fn merge_guards(a: &RegimeGuard, b: &RegimeGuard) -> RegimeGuard {
    let mut predicates = a.predicates.clone();
    for (k, vb) in &b.predicates {
        predicates
            .entry(k.clone())
            .and_modify(|va| {
                let inter: BTreeSet<String> = va.intersection(vb).cloned().collect();
                *va = inter;
            })
            .or_insert_with(|| vb.clone());
    }
    let valid_from = match (&a.valid_from, &b.valid_from) {
        (Some(x), Some(y)) => {
            if x.to_start_ts() >= y.to_start_ts() {
                Some(x.clone())
            } else {
                Some(y.clone())
            }
        }
        (x, y) => x.clone().or_else(|| y.clone()),
    };
    let valid_to = match (&a.valid_to, &b.valid_to) {
        (Some(x), Some(y)) => {
            if x.to_end_ts() <= y.to_end_ts() {
                Some(x.clone())
            } else {
                Some(y.clone())
            }
        }
        (x, y) => x.clone().or_else(|| y.clone()),
    };
    RegimeGuard {
        valid_from,
        valid_to,
        predicates,
    }
}

/// Fast `O(V + E)` spanning-forest parity filter over undirected signed arcs.
/// If a component is balanced, no opposite-sign pair of paths exists inside it.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Balance {
    pub component: Vec<usize>,
    pub balanced: Vec<bool>,
    pub witness: Vec<Option<usize>>,
    pub unsigned: usize,
}

pub fn holonomy(n: usize, arcs: &[(usize, usize, i8)]) -> Balance {
    let mut adj = vec![Vec::new(); n];
    for (k, &(a, b, _)) in arcs.iter().enumerate() {
        if a < n && b < n {
            adj[a].push((b, k));
            adj[b].push((a, k));
        }
    }
    let mut comp = vec![usize::MAX; n];
    let mut sigma = vec![0i8; n];
    let mut balanced = Vec::new();
    let mut witness = Vec::new();
    for root in 0..n {
        if comp[root] != usize::MAX {
            continue;
        }
        let c = balanced.len();
        balanced.push(true);
        witness.push(None);
        comp[root] = c;
        sigma[root] = 1;
        let mut stack = vec![root];
        while let Some(u) = stack.pop() {
            for &(v, k) in &adj[u] {
                let want = sigma[u] * arcs[k].2;
                if comp[v] == usize::MAX {
                    comp[v] = c;
                    sigma[v] = want;
                    stack.push(v);
                } else if sigma[v] != want && balanced[c] {
                    balanced[c] = false;
                    witness[c] = Some(k);
                }
            }
        }
    }
    Balance {
        component: comp,
        balanced,
        witness,
        unsigned: 0,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TensionKind {
    RegimeBoundary,
    DirectClash,
    OpposingMechanisms,
    RegimeUnknown,
    OrderParadox,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct TensionWitness {
    pub kind: TensionKind,
    pub source_entity: String,
    pub target_entity: String,
    pub message: String,
    pub positive_statements: Vec<StatementId>,
    pub negative_statements: Vec<StatementId>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct SheafScan {
    pub signed_arcs: usize,
    pub unsigned_arcs: usize,
    pub unbalanced_components: usize,
    pub tensions: Vec<TensionWitness>,
    pub truncated: bool,
}

struct SignedArc {
    from: EntityId,
    to: EntityId,
    sign: i8,
    guard: RegimeGuard,
    statement: StatementId,
}

fn stmt_guard(st: &Statement) -> RegimeGuard {
    let mut g = RegimeGuard {
        valid_from: st.valid_from.clone(),
        valid_to: st.valid_to.clone(),
        predicates: BTreeMap::new(),
    };
    for (k, v) in &st.qualifiers {
        if let Some(rk) = k.strip_prefix("regime.") {
            g.predicates
                .entry(rk.to_ascii_lowercase())
                .or_default()
                .insert(v.trim().to_ascii_lowercase());
        }
    }
    g
}

/// Scan signed causal links & hyperlinks for regime boundaries, direct clashes,
/// opposing multi-hop mechanisms, and order/containment cycles.
pub fn scan_tensions(s: &State, scope: Option<&InquiryId>) -> SheafScan {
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
    let refined: BTreeSet<&LinkId> = s
        .hyperlinks
        .values()
        .filter(|h| in_scope(&h.statement))
        .filter_map(|h| h.refines.as_ref())
        .collect();

    let mut signed = Vec::<SignedArc>::new();
    let mut unsigned_arcs = 0usize;
    let mut order_edges: BTreeMap<EntityId, Vec<(EntityId, StatementId)>> = BTreeMap::new();

    for l in s.links.values() {
        if !in_scope(&l.statement) {
            continue;
        }
        let a = root(&l.src);
        let b = root(&l.dst);
        if matches!(
            l.family,
            LinkFamily::Precedes | LinkFamily::IsA | LinkFamily::PartOf
        ) {
            order_edges
                .entry(a.clone())
                .or_default()
                .push((b.clone(), l.statement.clone()));
            continue;
        }
        if refined.contains(&l.id)
            || !matches!(l.family, LinkFamily::Causes | LinkFamily::DependsOn)
        {
            continue;
        }
        let Some(st) = s.statements.get(&l.statement) else {
            continue;
        };
        let (from, to) = if l.family == LinkFamily::Causes {
            (a, b)
        } else {
            (b, a)
        };
        match s.link_attrs.get(&l.id).and_then(|x| x.polarity) {
            Some(p) => signed.push(SignedArc {
                from,
                to,
                sign: if p == Polarity::Promotes { 1 } else { -1 },
                guard: stmt_guard(st),
                statement: l.statement.clone(),
            }),
            None => unsigned_arcs += 1,
        }
    }

    for h in s.hyperlinks.values() {
        if !in_scope(&h.statement)
            || !matches!(h.family, LinkFamily::Causes | LinkFamily::DependsOn)
        {
            continue;
        }
        let Some(st) = s.statements.get(&h.statement) else {
            continue;
        };
        let Some(eff) = h.members.iter().find(|m| m.role == HyperRole::Effect) else {
            continue;
        };
        let eff_id = root(&eff.entity);
        let g = merge_guards(&stmt_guard(st), &h.guard);
        for m in &h.members {
            if !matches!(m.role, HyperRole::Cause | HyperRole::Agent) {
                continue;
            }
            match h.polarity {
                Some(p) => signed.push(SignedArc {
                    from: root(&m.entity),
                    to: eff_id.clone(),
                    sign: if p == Polarity::Promotes { 1 } else { -1 },
                    guard: g.clone(),
                    statement: h.statement.clone(),
                }),
                None => unsigned_arcs += 1,
            }
        }
    }

    let mut tensions = Vec::new();
    let mut truncated = false;

    // 1. Order paradoxes (Precedes / IsA / PartOf directed cycles)
    let mut seen_order = BTreeSet::new();
    for start in order_edges.keys() {
        let mut stack: Vec<(EntityId, Vec<EntityId>, Vec<StatementId>)> =
            vec![(start.clone(), vec![start.clone()], Vec::new())];
        let mut visits = 0usize;
        while let Some((cur, path, stmts)) = stack.pop() {
            visits += 1;
            if visits > 2048 || path.len() > 6 {
                continue;
            }
            for (nxt, sid) in order_edges.get(&cur).into_iter().flatten() {
                if nxt == start {
                    let mut sig = path.clone();
                    sig.sort();
                    if seen_order.insert(sig) {
                        let mut s_all = stmts.clone();
                        s_all.push(sid.clone());
                        tensions.push(TensionWitness {
                            kind: TensionKind::OrderParadox,
                            source_entity: causal::name(s, start).into(),
                            target_entity: causal::name(s, start).into(),
                            message: format!(
                                "Order/containment cycle through {} ({} steps)",
                                causal::name(s, start),
                                s_all.len()
                            ),
                            positive_statements: s_all,
                            negative_statements: Vec::new(),
                        });
                    }
                } else if !path.contains(nxt) {
                    let mut p2 = path.clone();
                    p2.push(nxt.clone());
                    let mut s2 = stmts.clone();
                    s2.push(sid.clone());
                    stack.push((nxt.clone(), p2, s2));
                }
            }
        }
    }

    // 2. Fast O(V+E) Z2 spanning-forest filter before bounded 4-hop path enumeration
    let mut ent_ids: Vec<EntityId> = signed
        .iter()
        .flat_map(|a| [a.from.clone(), a.to.clone()])
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    ent_ids.sort();
    let idx_map: BTreeMap<&EntityId, usize> =
        ent_ids.iter().enumerate().map(|(i, e)| (e, i)).collect();
    let raw_arcs: Vec<(usize, usize, i8)> = signed
        .iter()
        .map(|a| (idx_map[&a.from], idx_map[&a.to], a.sign))
        .collect();
    let mut bal = holonomy(ent_ids.len(), &raw_arcs);
    bal.unsigned = unsigned_arcs;
    let unbalanced_components = bal.balanced.iter().filter(|&&b| !b).count();

    if unbalanced_components > 0 {
        let mut by_src: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (k, a) in signed.iter().enumerate() {
            let u = idx_map[&a.from];
            if !bal.balanced[bal.component[u]] {
                by_src.entry(u).or_default().push(k);
            }
        }
        let mut total_visits = 0usize;
        const MAX_VISITS: usize = 32_768;
        const MAX_WITNESSES: usize = 64;
        let mut seen_pairs: BTreeSet<(usize, usize)> = BTreeSet::new();

        'origins: for &origin in by_src.keys() {
            let mut pos_paths: BTreeMap<usize, (usize, RegimeGuard, Vec<StatementId>)> =
                BTreeMap::new();
            let mut neg_paths: BTreeMap<usize, (usize, RegimeGuard, Vec<StatementId>)> =
                BTreeMap::new();
            let mut stack: Vec<(Vec<usize>, i8, RegimeGuard, Vec<StatementId>)> =
                vec![(vec![origin], 1, RegimeGuard::default(), Vec::new())];
            while let Some((visited, cur_sign, cur_guard, cur_stmts)) = stack.pop() {
                let depth = visited.len();
                if depth > 4 {
                    continue;
                }
                let u = visited[depth - 1];
                for &arc_idx in by_src.get(&u).into_iter().flatten() {
                    total_visits += 1;
                    if total_visits > MAX_VISITS || tensions.len() >= MAX_WITNESSES {
                        truncated = true;
                        break 'origins;
                    }
                    let arc = &signed[arc_idx];
                    let v = idx_map[&arc.to];
                    if visited.contains(&v) {
                        continue;
                    }
                    let next_sign = cur_sign * arc.sign;
                    let next_guard = merge_guards(&cur_guard, &arc.guard);
                    let mut next_stmts = cur_stmts.clone();
                    next_stmts.push(arc.statement.clone());
                    let map = if next_sign > 0 {
                        &mut pos_paths
                    } else {
                        &mut neg_paths
                    };
                    map.entry(v)
                        .or_insert_with(|| (depth, next_guard.clone(), next_stmts.clone()));
                    if depth < 4 {
                        let mut v2 = visited.clone();
                        v2.push(v);
                        stack.push((v2, next_sign, next_guard, next_stmts));
                    }
                }
            }
            for (&target, (plen, pguard, pstmts)) in &pos_paths {
                if let Some((nlen, nguard, nstmts)) = neg_paths.get(&target) {
                    if !seen_pairs.insert((origin, target)) {
                        continue;
                    }
                    let ov = guard_overlap(pguard, nguard);
                    let src_name = causal::name(s, &ent_ids[origin]);
                    let dst_name = causal::name(s, &ent_ids[target]);
                    let (kind, msg) = match ov {
                        GuardOverlap::Disjoint => (
                            TensionKind::RegimeBoundary,
                            format!(
                                "Regime boundary ({src_name} -> {dst_name}): opposite signs hold under disjoint conditions"
                            ),
                        ),
                        GuardOverlap::Unknown => (
                            TensionKind::RegimeUnknown,
                            format!(
                                "Unresolved condition ({src_name} -> {dst_name}): one side lacks regime key; defer clash verdict"
                            ),
                        ),
                        GuardOverlap::Overlaps if *plen == 1 && *nlen == 1 => (
                            TensionKind::DirectClash,
                            format!(
                                "Direct opposite causal claims ({src_name} -> {dst_name}) under overlapping conditions"
                            ),
                        ),
                        GuardOverlap::Overlaps => (
                            TensionKind::OpposingMechanisms,
                            format!(
                                "Opposing causal mechanisms ({src_name} -> {dst_name}): both channels can coexist; net sign requires magnitude measurement"
                            ),
                        ),
                    };
                    tensions.push(TensionWitness {
                        kind,
                        source_entity: src_name.into(),
                        target_entity: dst_name.into(),
                        message: msg,
                        positive_statements: pstmts.clone(),
                        negative_statements: nstmts.clone(),
                    });
                }
            }
        }
    }

    SheafScan {
        signed_arcs: signed.len(),
        unsigned_arcs,
        unbalanced_components,
        tensions,
        truncated,
    }
}

// ───────────────────────── Tier B: Explicit-Relation Interval Meet (Tarski) ─────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
#[serde(tag = "k", rename_all = "snake_case")]
pub enum LatticeInterval {
    Empty,
    Range { lo: f64, hi: f64 },
}

impl LatticeInterval {
    pub fn meet(self, other: Self) -> Self {
        match (self, other) {
            (Self::Empty, _) | (_, Self::Empty) => Self::Empty,
            (Self::Range { lo: a0, hi: a1 }, Self::Range { lo: b0, hi: b1 }) => {
                let lo = a0.max(b0);
                let hi = a1.min(b1);
                let slack = 1e-9 * lo.abs().max(hi.abs()).max(1.0);
                if lo > hi + slack {
                    Self::Empty
                } else {
                    Self::Range {
                        lo: lo.min(hi),
                        hi: hi.max(lo),
                    }
                }
            }
        }
    }
    pub fn plus(self, other: Self) -> Self {
        match (self, other) {
            (Self::Range { lo: a0, hi: a1 }, Self::Range { lo: b0, hi: b1 }) => Self::Range {
                lo: a0 + b0,
                hi: a1 + b1,
            },
            _ => Self::Empty,
        }
    }
    pub fn minus(self, other: Self) -> Self {
        match (self, other) {
            (Self::Range { lo: a0, hi: a1 }, Self::Range { lo: b0, hi: b1 }) => Self::Range {
                lo: a0 - b1,
                hi: a1 - b0,
            },
            _ => Self::Empty,
        }
    }
}

#[derive(Debug, Clone)]
pub struct LatticeCell {
    pub label: String,
    pub interval: LatticeInterval,
    pub statement: Option<StatementId>,
}

#[derive(Debug, Clone)]
pub enum LatticeRelation {
    Equal {
        a: usize,
        b: usize,
    },
    Sum {
        total: usize,
        parts: Vec<usize>,
    },
    Bridge {
        open: usize,
        close: usize,
        inflow: usize,
        outflow: usize,
        reval: Option<usize>,
    },
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct IntervalClash {
    pub cell: usize,
    pub label: String,
    pub trail: Vec<StatementId>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct TarskiResult {
    pub cells: Vec<LatticeInterval>,
    pub clashes: Vec<IntervalClash>,
    pub rounds: usize,
    pub converged: bool,
}

/// Monotone interval meet fixed point over explicit relations (`Equal`, `Sum`, `Bridge`).
/// Guaranteed monotone shrinking; stops at convergence or `max_rounds` (default 32 / 8,192 ops).
pub fn tarski_tighten(
    initial: &[LatticeCell],
    relations: &[LatticeRelation],
    max_rounds: usize,
) -> TarskiResult {
    let mut vals: Vec<LatticeInterval> = initial.iter().map(|c| c.interval).collect();
    let mut trails: Vec<BTreeSet<StatementId>> = initial
        .iter()
        .map(|c| c.statement.iter().cloned().collect())
        .collect();
    let mut clashes = Vec::new();
    let mut seen_clash = BTreeSet::new();
    let mut rounds = 0usize;
    let mut converged = false;
    let mut ops = 0usize;
    const MAX_OPS: usize = 8_192;

    let tighten_cell = |idx: usize,
                        bound: LatticeInterval,
                        src_trail: &BTreeSet<StatementId>,
                        vals: &mut [LatticeInterval],
                        trails: &mut [BTreeSet<StatementId>],
                        clashes: &mut Vec<IntervalClash>,
                        seen_clash: &mut BTreeSet<usize>|
     -> bool {
        let before = vals[idx];
        let after = before.meet(bound);
        if after == before {
            return false;
        }
        vals[idx] = after;
        trails[idx].extend(src_trail.iter().cloned());
        if after == LatticeInterval::Empty && seen_clash.insert(idx) {
            clashes.push(IntervalClash {
                cell: idx,
                label: initial[idx].label.clone(),
                trail: trails[idx].iter().cloned().collect(),
            });
        }
        true
    };

    for r in 0..max_rounds.max(1) {
        rounds = r + 1;
        let mut changed = false;
        for rel in relations {
            ops += 1;
            if ops > MAX_OPS {
                return TarskiResult {
                    cells: vals,
                    clashes,
                    rounds,
                    converged: false,
                };
            }
            match rel {
                LatticeRelation::Equal { a, b } => {
                    let ta = trails[*a].clone();
                    let tb = trails[*b].clone();
                    let va = vals[*a];
                    let vb = vals[*b];
                    changed |= tighten_cell(
                        *a,
                        vb,
                        &tb,
                        &mut vals,
                        &mut trails,
                        &mut clashes,
                        &mut seen_clash,
                    );
                    changed |= tighten_cell(
                        *b,
                        va,
                        &ta,
                        &mut vals,
                        &mut trails,
                        &mut clashes,
                        &mut seen_clash,
                    );
                }
                LatticeRelation::Sum { total, parts } => {
                    let mut sum_iv = LatticeInterval::Range { lo: 0.0, hi: 0.0 };
                    let mut sum_trail = BTreeSet::new();
                    for &p in parts {
                        sum_iv = sum_iv.plus(vals[p]);
                        sum_trail.extend(trails[p].iter().cloned());
                    }
                    changed |= tighten_cell(
                        *total,
                        sum_iv,
                        &sum_trail,
                        &mut vals,
                        &mut trails,
                        &mut clashes,
                        &mut seen_clash,
                    );
                    // Back-propagate each part = total - sum(other parts)
                    for &p in parts {
                        let mut others = LatticeInterval::Range { lo: 0.0, hi: 0.0 };
                        let mut tr = trails[*total].clone();
                        for &q in parts {
                            if q != p {
                                others = others.plus(vals[q]);
                                tr.extend(trails[q].iter().cloned());
                            }
                        }
                        let bound = vals[*total].minus(others);
                        changed |= tighten_cell(
                            p,
                            bound,
                            &tr,
                            &mut vals,
                            &mut trails,
                            &mut clashes,
                            &mut seen_clash,
                        );
                    }
                }
                LatticeRelation::Bridge {
                    open,
                    close,
                    inflow,
                    outflow,
                    reval,
                } => {
                    let mut rhs = vals[*open].plus(vals[*inflow]).minus(vals[*outflow]);
                    let mut tr = trails[*open].clone();
                    tr.extend(trails[*inflow].iter().cloned());
                    tr.extend(trails[*outflow].iter().cloned());
                    if let Some(rv) = *reval {
                        rhs = rhs.plus(vals[rv]);
                        tr.extend(trails[rv].iter().cloned());
                    }
                    changed |= tighten_cell(
                        *close,
                        rhs,
                        &tr,
                        &mut vals,
                        &mut trails,
                        &mut clashes,
                        &mut seen_clash,
                    );
                }
            }
        }
        if !changed {
            converged = true;
            break;
        }
    }

    TarskiResult {
        cells: vals,
        clashes,
        rounds,
        converged,
    }
}

// ───────────────────────── Co-Occurrence Gaps & Coverage Map ─────────────────────────

#[derive(Debug, Clone, serde::Serialize)]
pub struct CooccurrenceGap {
    pub entity_a: String,
    pub entity_b: String,
    pub shared_docs: usize,
    pub hint: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct CoverageMap {
    pub total_statements: usize,
    pub total_measurements: usize,
    pub total_links: usize,
    pub signed_links: usize,
    pub total_hyperlinks: usize,
    pub scale_anchored_entities: usize,
    pub framed_statements: usize,
    pub cooccurrence_gaps: Vec<CooccurrenceGap>,
    pub cross_doc_metric_counts: BTreeMap<String, usize>,
}

/// Deterministic coverage & co-occurrence gap finder (replaces noisy beta_1 on sparse graphs).
pub fn coverage_map(s: &State, scope: Option<&InquiryId>) -> CoverageMap {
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

    let mut total_statements = 0usize;
    let mut ent_docs: BTreeMap<EntityId, BTreeSet<SourceId>> = BTreeMap::new();
    let mut linked_pairs: BTreeSet<(EntityId, EntityId)> = BTreeSet::new();
    let mut metric_docs: BTreeMap<String, BTreeSet<SourceId>> = BTreeMap::new();

    for (sid, st) in &s.statements {
        if !in_scope(sid) {
            continue;
        }
        total_statements += 1;
        let srcs: BTreeSet<SourceId> = st.evidence.iter().map(|e| e.source.clone()).collect();
        if let Some(m) = st.qualifiers.get("metric").filter(|v| !v.trim().is_empty()) {
            metric_docs
                .entry(m.to_ascii_lowercase())
                .or_default()
                .extend(srcs.iter().cloned());
        }
        for obs in units::observations(st) {
            metric_docs
                .entry(format!("unit:{}", obs.unit))
                .or_default()
                .extend(srcs.iter().cloned());
        }
    }
    for m in s.measurements.values() {
        if in_scope(&m.statement)
            && let Some(st) = s.statements.get(&m.statement)
        {
            let srcs: BTreeSet<SourceId> = st.evidence.iter().map(|e| e.source.clone()).collect();
            metric_docs
                .entry(m.metric.to_ascii_lowercase())
                .or_default()
                .extend(srcs);
        }
    }
    for (sid, eid) in &s.mentions {
        if !in_scope(sid) {
            continue;
        }
        if let Some(st) = s.statements.get(sid) {
            let r = root(eid);
            for ev in &st.evidence {
                ent_docs
                    .entry(r.clone())
                    .or_default()
                    .insert(ev.source.clone());
            }
        }
    }
    for l in s.links.values() {
        if !in_scope(&l.statement) {
            continue;
        }
        let (a, b) = (root(&l.src), root(&l.dst));
        let pair = if a <= b { (a, b) } else { (b, a) };
        linked_pairs.insert(pair);
    }
    for h in s.hyperlinks.values() {
        if !in_scope(&h.statement) {
            continue;
        }
        let ms: Vec<EntityId> = h.members.iter().map(|m| root(&m.entity)).collect();
        for i in 0..ms.len() {
            for j in (i + 1)..ms.len() {
                let pair = if ms[i] <= ms[j] {
                    (ms[i].clone(), ms[j].clone())
                } else {
                    (ms[j].clone(), ms[i].clone())
                };
                linked_pairs.insert(pair);
            }
        }
    }

    let ent_vec: Vec<(EntityId, BTreeSet<SourceId>)> = ent_docs
        .into_iter()
        .filter(|(_, docs)| docs.len() >= 2)
        .take(80)
        .collect();
    let mut gaps = Vec::new();
    for i in 0..ent_vec.len() {
        for j in (i + 1)..ent_vec.len() {
            let shared = ent_vec[i].1.intersection(&ent_vec[j].1).count();
            if shared >= 2 {
                let (a, b) = (&ent_vec[i].0, &ent_vec[j].0);
                let pair = if a <= b {
                    (a.clone(), b.clone())
                } else {
                    (b.clone(), a.clone())
                };
                if !linked_pairs.contains(&pair) {
                    let na = causal::name(s, a);
                    let nb = causal::name(s, b);
                    gaps.push(CooccurrenceGap {
                        entity_a: na.into(),
                        entity_b: nb.into(),
                        shared_docs: shared,
                        hint: format!("Co-occur in {shared} docs with 0 recorded links — check missing relationship"),
                    });
                }
            }
        }
    }
    gaps.sort_by(|a, b| {
        b.shared_docs
            .cmp(&a.shared_docs)
            .then(a.entity_a.cmp(&b.entity_a))
    });
    gaps.truncate(8);

    let signed_links = s
        .link_attrs
        .values()
        .filter(|a| a.polarity.is_some())
        .count()
        + s.hyperlinks
            .values()
            .filter(|h| h.polarity.is_some())
            .count();

    CoverageMap {
        total_statements,
        total_measurements: s.measurements.len(),
        total_links: s.links.len(),
        signed_links,
        total_hyperlinks: s.hyperlinks.len(),
        scale_anchored_entities: s.scales.len(),
        framed_statements: s.frames.len(),
        cooccurrence_gaps: gaps,
        cross_doc_metric_counts: metric_docs.into_iter().map(|(k, v)| (k, v.len())).collect(),
    }
}
