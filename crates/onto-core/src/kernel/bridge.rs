//! Read-only bridge compiling a checked `WorldProgram` into exact rational
//! `onto_core::kernel` proof solvers (`dm_decomp`, `farkas_repair`,
//! `origin_mus`, `sheaf_h1`, `tropical`). Every emitted proof is replayed
//! through the kernel's own independent verifier before serialization.
use crate::{
    causal,
    kernel::{
        Answer, Checked, Rat, Stop,
        dm_decomp::Bipartite,
        farkas_repair::{Cardinality, Constraint as FarkasConstraint, Optimum, Problem},
        lin::{Budget, RequestMeter},
        origin_mus::{self, Conflict as MusConflict, Relation, Row as MusRow, System, Why},
        sheaf_h1::{Edge as SheafEdge, Graph as SheafGraph, Kind as SheafKind},
        tropical::{Arc as TropArc, Constraint as TropBound, Extremum, Semiring, TropicalGraph},
    },
    model::{SourceId, Stance, State, StatementId},
    program::{Op, Rule, Var, WorldProgram},
    rat::{BoxQ as ProgBox, Rat as ProgRat},
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

mod frontier;
pub use frontier::{AmGmReport, CoprimeReport, DiagnosticOrigin, ParametricTropicalReport};

const MAX_FARKAS_VARS: usize = 128;
const MAX_FARKAS_ROWS: usize = 128;
const MAX_MUS_VARS: usize = 32;
const MAX_MUS_ROWS: usize = 96;
const MAX_MUS_ROOTS: usize = 256;
const CARDINALITY_MAX_NODES: usize = 256;

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct DmSummary {
    pub status: String,
    pub variables: usize,
    pub equalities: usize,
    pub observed_intervals: usize,
    pub inequalities: usize,
    pub matching_size: usize,
    pub surplus: usize,
    pub blind_spots: usize,
    pub over_variables: Vec<String>,
    pub over_equations: usize,
    pub well_blocks: usize,
    pub simultaneous_blocks: usize,
    pub under_variables: Vec<String>,
    pub recommended_sensors: Vec<String>,
    pub proof_verified: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct RepairEdit {
    pub row_index: usize,
    pub rule_index: Option<usize>,
    pub kind: String,
    pub label: String,
    pub delta: String,
    pub dual: String,
    pub origins: Vec<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct DualEntry {
    pub row_index: usize,
    pub rule_index: Option<usize>,
    pub kind: String,
    pub label: String,
    pub multiplier: String,
    pub origins: Vec<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct FarkasReport {
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub l1_cost: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub l1_edits: Vec<RepairEdit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_cardinality: Option<usize>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub min_cardinality_rows: Vec<usize>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub farkas_dual: Vec<DualEntry>,
    pub proof_verified: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct OriginMusReport {
    pub status: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub minimal_origins: Vec<String>,
    pub omission_witnesses_verified: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub dual_rows: Vec<DualEntry>,
    pub proof_verified: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct SheafH1Report {
    pub status: String,
    pub vertices: usize,
    pub edges: usize,
    pub dropped_rows: usize,
    pub components: usize,
    pub h1: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub obstruction: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cycle_edges: Vec<usize>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub single_edge_repairs: Vec<usize>,
    pub proof_verified: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct TropicalReport {
    pub status: String,
    pub arcs: usize,
    pub bounds: usize,
    pub dropped_rows: usize,
    pub infeasible: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub critical_mean: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub critical_total: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cycle_origins: Vec<String>,
    pub proof_verified: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct ComponentReport {
    pub component_id: usize,
    pub variables: Vec<String>,
    pub rows: usize,
    pub equalities: usize,
    pub inequalities: usize,
    pub farkas: FarkasReport,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin_mus: Option<OriginMusReport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sheaf_h1: Option<SheafH1Report>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tropical: Option<TropicalReport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parametric_tropical: Option<ParametricTropicalReport>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct KernelWorldReport {
    pub schema: &'static str,
    pub snapshot: String,
    pub verdict: String,
    pub all_proofs_verified: bool,
    pub dm_decomp: DmSummary,
    pub components: Vec<ComponentReport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amgm: Option<AmGmReport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coprime: Option<CoprimeReport>,
    pub skipped_nonlinear_rules: usize,
    pub skipped_unresolved_guards: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub limitations: Vec<String>,
}

/// The v5.2 name remains the return type of `solve_world`.
pub type WorldSolveReport = KernelWorldReport;

struct LinearRow {
    rule_index: Option<usize>,
    kind: &'static str,
    label: String,
    terms: Vec<(usize, Rat)>,
    relation: Relation,
    rhs: Rat,
    editable: bool,
    /// Flat sorted union of canonical supporting origins for display and tropical attribution.
    origins: Vec<String>,
    /// CNF provenance: logical AND across outer clauses (distinct required statements),
    /// logical OR across inner origins (independent supporting sources corroborating one statement).
    origin_clauses: Vec<Vec<String>>,
}

struct CollectedSystem {
    var_names: Vec<String>,
    rows: Vec<LinearRow>,
    observed_interval_cols: BTreeSet<usize>,
    skipped_nonlinear: usize,
    skipped_unresolved_guards: usize,
}

fn to_krat(r: ProgRat) -> Checked<Rat> {
    Rat::new(r.n, r.d)
}

fn fmt_rat(r: Rat) -> String {
    if r.d == 1 {
        r.n.to_string()
    } else {
        format!("{}/{}", r.n, r.d)
    }
}

fn var_label(program: &WorldProgram, var: Var) -> String {
    program
        .names
        .get(&var)
        .cloned()
        .unwrap_or_else(|| format!("v{var}"))
}

fn canonicalize_origin(canon: &BTreeMap<SourceId, SourceId>, raw: &str) -> String {
    let key = SourceId(raw.into());
    canon.get(&key).map_or_else(|| raw.into(), |r| r.0.clone())
}

fn flatten_clauses(clauses: &[Vec<String>]) -> Vec<String> {
    let mut flat = BTreeSet::new();
    for cl in clauses {
        for o in cl {
            flat.insert(o.clone());
        }
    }
    flat.into_iter().collect()
}

fn clauses_for_statements(
    state: &State,
    canon: &BTreeMap<SourceId, SourceId>,
    stmts: &[StatementId],
) -> Vec<Vec<String>> {
    let mut clauses = Vec::new();
    for st in stmts {
        if let Some(rec) = state.statements.get(st) {
            let mut disj = BTreeSet::new();
            for ev in &rec.evidence {
                if ev.stance != Stance::Supports {
                    continue;
                }
                let root = canon.get(&ev.source).unwrap_or(&ev.source);
                disj.insert(root.0.clone());
            }
            if !disj.is_empty() {
                clauses.push(disj.into_iter().collect());
            }
        }
    }
    clauses.sort();
    clauses.dedup();
    clauses
}

fn clauses_for_leaf(
    state: &State,
    canon: &BTreeMap<SourceId, SourceId>,
    leaf: &crate::program::Leaf,
) -> Vec<Vec<String>> {
    let mut disj = BTreeSet::new();
    for raw in &leaf.origins {
        disj.insert(canonicalize_origin(canon, raw));
    }
    if disj.is_empty() {
        return clauses_for_statements(state, canon, std::slice::from_ref(&leaf.statement));
    }
    vec![disj.into_iter().collect()]
}

fn clauses_for_observe(
    state: &State,
    canon: &BTreeMap<SourceId, SourceId>,
    program: &WorldProgram,
    var: Var,
    obs_id: Option<&str>,
    bounds: ProgBox,
    rule_idx: Option<usize>,
) -> Vec<Vec<String>> {
    // 1. Prefer exact measurement ID match (prevents cross-observation contamination).
    if let Some(oid) = obs_id
        && let Some(leaf) = program
            .trusted_assumptions
            .cost_0
            .iter()
            .find(|l| l.var == var && l.measurement.0 == oid)
    {
        let c = clauses_for_leaf(state, canon, leaf);
        if !c.is_empty() {
            return c;
        }
    }
    // 2. Fallback to rule-level licenses if present.
    if let Some(ridx) = rule_idx {
        let c = clauses_for_rule(state, canon, program, ridx);
        if !c.is_empty() {
            return c;
        }
    }
    // 3. Fallback to exact (var, bounds) leaf match (disjunctive across corroborating leaves).
    let mut disj = BTreeSet::new();
    for leaf in &program.trusted_assumptions.cost_0 {
        if leaf.var == var && leaf.bounds == bounds {
            for cl in clauses_for_leaf(state, canon, leaf) {
                disj.extend(cl);
            }
        }
    }
    if disj.is_empty() {
        Vec::new()
    } else {
        vec![disj.into_iter().collect()]
    }
}

fn clauses_for_rule(
    state: &State,
    canon: &BTreeMap<SourceId, SourceId>,
    program: &WorldProgram,
    rule_idx: usize,
) -> Vec<Vec<String>> {
    let mut clauses = Vec::new();
    if let Some(stmts) = program.licenses.get(&rule_idx) {
        clauses.extend(clauses_for_statements(state, canon, stmts));
    }
    for prem in &program.trusted_assumptions.cost_1_plus {
        if prem.rule == rule_idx {
            let st_clauses = clauses_for_statements(state, canon, &prem.statements);
            if !st_clauses.is_empty() {
                clauses.extend(st_clauses);
            } else if !prem.origins.is_empty() {
                let disj: Vec<String> = prem
                    .origins
                    .iter()
                    .map(|raw| canonicalize_origin(canon, raw))
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect();
                if !disj.is_empty() {
                    clauses.push(disj);
                }
            }
        }
    }
    clauses.sort();
    clauses.dedup();
    clauses
}

fn push_box_rows(
    rows: &mut Vec<LinearRow>,
    rule_index: Option<usize>,
    kind: &'static str,
    label: &str,
    col: usize,
    bounds: ProgBox,
    origin_clauses: Vec<Vec<String>>,
) -> Result<bool, String> {
    let lo_k = to_krat(bounds.lo).map_err(|e| format!("rational conversion failed: {e}"))?;
    let hi_k = to_krat(bounds.hi).map_err(|e| format!("rational conversion failed: {e}"))?;
    let origins = flatten_clauses(&origin_clauses);
    if lo_k == hi_k {
        rows.push(LinearRow {
            rule_index,
            kind,
            label: format!("{label} = {}", fmt_rat(lo_k)),
            terms: vec![(col, Rat::ONE)],
            relation: Relation::Equal,
            rhs: lo_k,
            editable: true,
            origins,
            origin_clauses,
        });
        Ok(false)
    } else {
        rows.push(LinearRow {
            rule_index,
            kind,
            label: format!("{label} <= {}", fmt_rat(hi_k)),
            terms: vec![(col, Rat::ONE)],
            relation: Relation::AtMost,
            rhs: hi_k,
            editable: true,
            origins: origins.clone(),
            origin_clauses: origin_clauses.clone(),
        });
        let neg_lo = lo_k.neg().map_err(|e| format!("rational overflow: {e}"))?;
        rows.push(LinearRow {
            rule_index,
            kind,
            label: format!("{label} >= {}", fmt_rat(lo_k)),
            terms: vec![(col, Rat::integer(-1))],
            relation: Relation::AtMost,
            rhs: neg_lo,
            editable: true,
            origins,
            origin_clauses,
        });
        Ok(true)
    }
}

fn collect_linear_system(state: &State, program: &WorldProgram) -> Result<CollectedSystem, String> {
    let canon = causal::canonical_sources(state);
    let mut var_set = BTreeSet::<Var>::new();
    for rule in &program.rules {
        match rule {
            Rule::Defines { to, op, .. } => match op {
                Op::Observe(..) | Op::Parameter(_) => {
                    var_set.insert(*to);
                }
                Op::Affine(terms, _) => {
                    var_set.insert(*to);
                    for &(v, _) in terms {
                        var_set.insert(v);
                    }
                }
                Op::Select { guard, yes, no } => {
                    if let Some(&val) = program.guard_values.get(guard) {
                        var_set.insert(*to);
                        var_set.insert(if val { *yes } else { *no });
                    }
                }
                Op::Product(..) | Op::Quotient(..) | Op::Lag { .. } => {}
            },
            Rule::Equals(a, b) | Rule::AtMost(a, b) | Rule::AtLeast(a, b) => {
                var_set.insert(*a);
                var_set.insert(*b);
            }
            Rule::Needs(..) | Rule::SignOnly { .. } => {}
        }
    }
    for &v in program.observed_outputs.keys() {
        var_set.insert(v);
    }

    let var_ids: Vec<Var> = var_set.into_iter().collect();
    let var_index: BTreeMap<Var, usize> =
        var_ids.iter().enumerate().map(|(i, &v)| (v, i)).collect();
    let var_names: Vec<String> = var_ids.iter().map(|&v| var_label(program, v)).collect();

    let mut rows = Vec::new();
    let mut observed_interval_cols = BTreeSet::new();
    let mut skipped_nonlinear = 0usize;
    let mut skipped_unresolved_guards = 0usize;

    for (rule_idx, rule) in program.rules.iter().enumerate() {
        match rule {
            Rule::Defines { to, op, .. } => match op {
                Op::Observe(obs_id, boxq) => {
                    let col = var_index[to];
                    let clauses = clauses_for_observe(
                        state,
                        &canon,
                        program,
                        *to,
                        Some(obs_id.as_str()),
                        *boxq,
                        Some(rule_idx),
                    );
                    if push_box_rows(
                        &mut rows,
                        Some(rule_idx),
                        "observe",
                        &var_names[col],
                        col,
                        *boxq,
                        clauses,
                    )? {
                        observed_interval_cols.insert(col);
                    }
                }
                Op::Parameter(boxq) => {
                    let col = var_index[to];
                    let clauses = clauses_for_rule(state, &canon, program, rule_idx);
                    if push_box_rows(
                        &mut rows,
                        Some(rule_idx),
                        "parameter",
                        &var_names[col],
                        col,
                        *boxq,
                        clauses,
                    )? {
                        observed_interval_cols.insert(col);
                    }
                }
                Op::Affine(terms, bias) => {
                    let mut coeffs = BTreeMap::<usize, Rat>::new();
                    coeffs.insert(var_index[to], Rat::ONE);
                    for &(v, c) in terms {
                        let ck = to_krat(c).map_err(|e| format!("rational conversion: {e}"))?;
                        let col = var_index[&v];
                        let prev = coeffs.get(&col).copied().unwrap_or(Rat::ZERO);
                        let next = prev
                            .sub(ck)
                            .map_err(|e| format!("rational overflow: {e}"))?;
                        if next.n == 0 {
                            coeffs.remove(&col);
                        } else {
                            coeffs.insert(col, next);
                        }
                    }
                    let rhs = to_krat(*bias).map_err(|e| format!("rational conversion: {e}"))?;
                    if coeffs.is_empty() && rhs.n == 0 {
                        continue;
                    }
                    let clauses = clauses_for_rule(state, &canon, program, rule_idx);
                    let origins = flatten_clauses(&clauses);
                    rows.push(LinearRow {
                        rule_index: Some(rule_idx),
                        kind: "affine_law",
                        label: format!("law({})", var_names[var_index[to]]),
                        terms: coeffs.into_iter().collect(),
                        relation: Relation::Equal,
                        rhs,
                        editable: false,
                        origins,
                        origin_clauses: clauses,
                    });
                }
                Op::Select { guard, yes, no } => {
                    let Some(&val) = program.guard_values.get(guard) else {
                        skipped_unresolved_guards += 1;
                        continue;
                    };
                    let chosen = if val { *yes } else { *no };
                    if *to == chosen {
                        continue;
                    }
                    let c_to = var_index[to];
                    let c_ch = var_index[&chosen];
                    let clauses = clauses_for_rule(state, &canon, program, rule_idx);
                    let origins = flatten_clauses(&clauses);
                    rows.push(LinearRow {
                        rule_index: Some(rule_idx),
                        kind: "select_law",
                        label: format!("{} = {}", var_names[c_to], var_names[c_ch]),
                        terms: vec![(c_to, Rat::ONE), (c_ch, Rat::integer(-1))],
                        relation: Relation::Equal,
                        rhs: Rat::ZERO,
                        editable: false,
                        origins,
                        origin_clauses: clauses,
                    });
                }
                Op::Product(..) | Op::Quotient(..) | Op::Lag { .. } => {
                    skipped_nonlinear += 1;
                }
            },
            Rule::Equals(a, b) => {
                if a == b {
                    continue;
                }
                let (ca, cb) = (var_index[a], var_index[b]);
                let clauses = clauses_for_rule(state, &canon, program, rule_idx);
                let origins = flatten_clauses(&clauses);
                rows.push(LinearRow {
                    rule_index: Some(rule_idx),
                    kind: "equals",
                    label: format!("{} = {}", var_names[ca], var_names[cb]),
                    terms: vec![(ca, Rat::ONE), (cb, Rat::integer(-1))],
                    relation: Relation::Equal,
                    rhs: Rat::ZERO,
                    editable: false,
                    origins,
                    origin_clauses: clauses,
                });
            }
            Rule::AtMost(a, b) => {
                if a == b {
                    continue;
                }
                let (ca, cb) = (var_index[a], var_index[b]);
                let clauses = clauses_for_rule(state, &canon, program, rule_idx);
                let origins = flatten_clauses(&clauses);
                rows.push(LinearRow {
                    rule_index: Some(rule_idx),
                    kind: "at_most",
                    label: format!("{} <= {}", var_names[ca], var_names[cb]),
                    terms: vec![(ca, Rat::ONE), (cb, Rat::integer(-1))],
                    relation: Relation::AtMost,
                    rhs: Rat::ZERO,
                    editable: false,
                    origins,
                    origin_clauses: clauses,
                });
            }
            Rule::AtLeast(a, b) => {
                if a == b {
                    continue;
                }
                let (ca, cb) = (var_index[a], var_index[b]);
                let clauses = clauses_for_rule(state, &canon, program, rule_idx);
                let origins = flatten_clauses(&clauses);
                rows.push(LinearRow {
                    rule_index: Some(rule_idx),
                    kind: "at_least",
                    label: format!("{} >= {}", var_names[ca], var_names[cb]),
                    terms: vec![(cb, Rat::ONE), (ca, Rat::integer(-1))],
                    relation: Relation::AtMost,
                    rhs: Rat::ZERO,
                    editable: false,
                    origins,
                    origin_clauses: clauses,
                });
            }
            Rule::Needs(..) | Rule::SignOnly { .. } => {}
        }
    }

    for (&var, boxq) in &program.observed_outputs {
        let col = var_index[&var];
        let clauses = clauses_for_observe(state, &canon, program, var, None, *boxq, None);
        if push_box_rows(
            &mut rows,
            None,
            "observed_output",
            &var_names[col],
            col,
            *boxq,
            clauses,
        )? {
            observed_interval_cols.insert(col);
        }
    }

    Ok(CollectedSystem {
        var_names,
        rows,
        observed_interval_cols,
        skipped_nonlinear,
        skipped_unresolved_guards,
    })
}

/// Preserve the old per-pass cap while also accounting for the work in
/// the shared request. A refused pass still pays for its completed steps.
fn legacy_pass<T>(
    meter: &mut RequestMeter,
    replay: bool,
    run: impl FnOnce(&mut Budget) -> Checked<T>,
) -> Checked<T> {
    meter.with_budget(replay, |remaining| {
        let cap = Budget::default();
        let initial = remaining.steps.min(cap.steps);
        let mut pass = Budget::new(initial, remaining.cells.min(cap.cells));
        let result = run(&mut pass);
        remaining.steps -= initial - pass.steps;
        result
    })
}

fn run_dm(
    var_names: &[String],
    rows: &[LinearRow],
    observed_interval_cols: &BTreeSet<usize>,
    meter: &mut RequestMeter,
) -> Result<DmSummary, String> {
    let mut patterns: Vec<Vec<usize>> = rows
        .iter()
        .filter(|r| r.relation == Relation::Equal)
        .map(|r| r.terms.iter().map(|&(c, _)| c).collect())
        .collect();
    let eq_count = patterns.len();
    let ineq_count = rows.len() - eq_count;
    // Include interval-observed variables as structural sensor pins so `blind_spots` and
    // `recommended_sensors` identify genuinely unmeasured variables rather than rounding intervals.
    for &col in observed_interval_cols {
        patterns.push(vec![col]);
    }
    let obs_iv_count = observed_interval_cols.len();
    let bip = Bipartite::new(var_names.len(), patterns)
        .map_err(|e| format!("dm_decomp build failed: {e}"))?;
    let dm = match legacy_pass(meter, false, |b| bip.decompose(b)) {
        Ok(d) => d,
        Err(Stop::Limit | Stop::Overflow) => {
            return Ok(DmSummary {
                status: "limit_exceeded".into(),
                variables: var_names.len(),
                equalities: eq_count,
                observed_intervals: obs_iv_count,
                inequalities: ineq_count,
                matching_size: 0,
                surplus: 0,
                blind_spots: 0,
                over_variables: Vec::new(),
                over_equations: 0,
                well_blocks: 0,
                simultaneous_blocks: 0,
                under_variables: Vec::new(),
                recommended_sensors: Vec::new(),
                proof_verified: false,
            });
        }
        Err(e) => return Err(format!("dm_decomp solve failed: {e}")),
    };
    legacy_pass(meter, true, |b| bip.verify(&dm, b))
        .map_err(|e| format!("dm_decomp verification failed: {e}"))?;

    let simultaneous_blocks = dm.well.iter().filter(|blk| blk.equations.len() > 1).count();
    let names =
        |cols: &[usize]| -> Vec<String> { cols.iter().map(|&c| var_names[c].clone()).collect() };
    Ok(DmSummary {
        status: "verified".into(),
        variables: var_names.len(),
        equalities: eq_count,
        observed_intervals: obs_iv_count,
        inequalities: ineq_count,
        matching_size: dm.matching.size(),
        surplus: dm.surplus,
        blind_spots: dm.blind_spots,
        over_variables: names(&dm.over.variables),
        over_equations: dm.over.equations.len(),
        well_blocks: dm.well.len(),
        simultaneous_blocks,
        under_variables: names(&dm.under.variables),
        recommended_sensors: names(&dm.sensors),
        proof_verified: true,
    })
}

fn connected_components(n_vars: usize, rows: &[LinearRow]) -> Vec<(Vec<usize>, Vec<usize>)> {
    let mut var_to_rows = vec![Vec::<usize>::new(); n_vars];
    let mut empty_var_rows = Vec::new();
    for (ri, row) in rows.iter().enumerate() {
        if row.terms.is_empty() {
            empty_var_rows.push(ri);
        } else {
            for &(v, _) in &row.terms {
                var_to_rows[v].push(ri);
            }
        }
    }
    let mut seen_var = vec![false; n_vars];
    let mut seen_row = vec![false; rows.len()];
    let mut comps = Vec::new();
    for start_v in 0..n_vars {
        if seen_var[start_v] || var_to_rows[start_v].is_empty() {
            continue;
        }
        let mut q = vec![start_v];
        seen_var[start_v] = true;
        let mut c_vars = Vec::new();
        let mut c_rows = Vec::new();
        while let Some(v) = q.pop() {
            c_vars.push(v);
            for &ri in &var_to_rows[v] {
                if seen_row[ri] {
                    continue;
                }
                seen_row[ri] = true;
                c_rows.push(ri);
                for &(nv, _) in &rows[ri].terms {
                    if !seen_var[nv] {
                        seen_var[nv] = true;
                        q.push(nv);
                    }
                }
            }
        }
        c_vars.sort_unstable();
        c_rows.sort_unstable();
        comps.push((c_vars, c_rows));
    }
    for ri in empty_var_rows {
        comps.push((Vec::new(), vec![ri]));
    }
    comps
}

/// Exact O(m) checked witness fast-path for consistent 1-variable components.
/// Falls back to full simplex on any conflict, overflow, or multi-variable component.
fn try_singleton_consistent(c_vars: &[usize], c_rows: &[usize], all_rows: &[LinearRow]) -> bool {
    if c_vars.len() != 1 || c_rows.is_empty() {
        return false;
    }
    let mut lo: Option<Rat> = None;
    let mut hi: Option<Rat> = None;
    for &ri in c_rows {
        let r = &all_rows[ri];
        let [(_, c)] = r.terms.as_slice() else {
            return false;
        };
        if c.n == 0 {
            return false;
        }
        let Ok(bound) = r.rhs.div(*c) else {
            return false;
        };
        match r.relation {
            Relation::Equal => {
                lo = Some(match lo {
                    Some(prev) => match prev.max(bound) {
                        Ok(m) => m,
                        Err(_) => return false,
                    },
                    None => bound,
                });
                hi = Some(match hi {
                    Some(prev) => match prev.min(bound) {
                        Ok(m) => m,
                        Err(_) => return false,
                    },
                    None => bound,
                });
            }
            Relation::AtMost if c.n > 0 => {
                hi = Some(match hi {
                    Some(prev) => match prev.min(bound) {
                        Ok(m) => m,
                        Err(_) => return false,
                    },
                    None => bound,
                });
            }
            Relation::AtMost => {
                lo = Some(match lo {
                    Some(prev) => match prev.max(bound) {
                        Ok(m) => m,
                        Err(_) => return false,
                    },
                    None => bound,
                });
            }
        }
    }
    let witness = match (lo, hi) {
        (Some(l), Some(h)) => match l.cmp_checked(h) {
            Ok(ord) if ord.is_le() => l,
            _ => return false,
        },
        (Some(l), None) => l,
        (None, Some(h)) => h,
        (None, None) => Rat::ZERO,
    };
    // Independent forward verification of the candidate point against every row.
    for &ri in c_rows {
        let r = &all_rows[ri];
        let [(_, c)] = r.terms.as_slice() else {
            return false;
        };
        let Ok(lhs) = c.mul(witness) else {
            return false;
        };
        let ok = match r.relation {
            Relation::Equal => lhs == r.rhs,
            Relation::AtMost => lhs.cmp_checked(r.rhs).is_ok_and(|o| o.is_le()),
        };
        if !ok {
            return false;
        }
    }
    true
}

fn solve_component_farkas(
    c_vars: &[usize],
    c_rows: &[usize],
    all_rows: &[LinearRow],
    local_col: &BTreeMap<usize, usize>,
    meter: &mut RequestMeter,
) -> Result<(FarkasReport, bool), String> {
    if c_vars.len() == 1
        && meter.charge_search(c_rows.len() as u64).is_ok()
        && try_singleton_consistent(c_vars, c_rows, all_rows)
    {
        meter
            .charge_replay(c_rows.len() as u64)
            .map_err(|e| format!("singleton witness verification failed: {e}"))?;
        return Ok((
            FarkasReport {
                status: "consistent".into(),
                l1_cost: Some("0".into()),
                l1_edits: Vec::new(),
                min_cardinality: Some(0),
                min_cardinality_rows: Vec::new(),
                farkas_dual: Vec::new(),
                proof_verified: true,
            },
            false,
        ));
    }
    if c_vars.len() > MAX_FARKAS_VARS || c_rows.len() > MAX_FARKAS_ROWS {
        return Ok((
            FarkasReport {
                status: "limit_exceeded".into(),
                l1_cost: None,
                l1_edits: Vec::new(),
                min_cardinality: None,
                min_cardinality_rows: Vec::new(),
                farkas_dual: Vec::new(),
                proof_verified: false,
            },
            false,
        ));
    }
    let nv = c_vars.len();
    let f_rows: Vec<FarkasConstraint> = c_rows
        .iter()
        .map(|&ri| {
            let r = &all_rows[ri];
            let mut a = vec![Rat::ZERO; nv];
            for &(gv, q) in &r.terms {
                a[local_col[&gv]] = q;
            }
            FarkasConstraint {
                a,
                relation: r.relation,
                rhs: r.rhs,
                price: r.editable.then_some(Rat::ONE),
            }
        })
        .collect();
    let prob = Problem {
        variables: nv,
        rows: f_rows,
    };
    let opt = match legacy_pass(meter, false, |b| prob.minimum_l1(b)) {
        Ok(o) => o,
        Err(Stop::Limit | Stop::Overflow) => {
            return Ok((
                FarkasReport {
                    status: "limit_exceeded".into(),
                    l1_cost: None,
                    l1_edits: Vec::new(),
                    min_cardinality: None,
                    min_cardinality_rows: Vec::new(),
                    farkas_dual: Vec::new(),
                    proof_verified: false,
                },
                false,
            ));
        }
        Err(e) => return Err(format!("farkas_repair solve failed: {e}")),
    };
    legacy_pass(meter, true, |b| prob.verify_l1(&opt, b))
        .map_err(|e| format!("farkas_repair verification failed: {e}"))?;

    match opt {
        Optimum::Repaired(rep) => {
            if rep.cost == Rat::ZERO {
                return Ok((
                    FarkasReport {
                        status: "consistent".into(),
                        l1_cost: Some("0".into()),
                        l1_edits: Vec::new(),
                        min_cardinality: Some(0),
                        min_cardinality_rows: Vec::new(),
                        farkas_dual: Vec::new(),
                        proof_verified: true,
                    },
                    false,
                ));
            }
            let l1_edits: Vec<RepairEdit> = rep
                .delta
                .iter()
                .enumerate()
                .filter(|(_, d)| d.n != 0)
                .map(|(li, d)| {
                    let ri = c_rows[li];
                    let r = &all_rows[ri];
                    RepairEdit {
                        row_index: ri,
                        rule_index: r.rule_index,
                        kind: r.kind.into(),
                        label: r.label.clone(),
                        delta: fmt_rat(*d),
                        dual: fmt_rat(rep.dual[li]),
                        origins: r.origins.clone(),
                    }
                })
                .collect();

            let (min_card, min_card_rows) = match legacy_pass(meter, false, |b| {
                prob.minimum_cardinality(CARDINALITY_MAX_NODES, b)
            }) {
                Ok(card) => {
                    legacy_pass(meter, true, |b| prob.verify_cardinality(&card, b))
                        .map_err(|e| format!("cardinality verification failed: {e}"))?;
                    match card {
                        Cardinality::Minimum(ms) => (
                            Some(ms.rows.len()),
                            ms.rows.iter().map(|&li| c_rows[li]).collect(),
                        ),
                        Cardinality::Irreparable(_) => {
                            return Err(
                                    "internal solver contradiction: repaired system reported irreparable by cardinality"
                                        .into(),
                                );
                        }
                    }
                }
                Err(Stop::Limit | Stop::Overflow) => (None, Vec::new()),
                Err(e) => return Err(format!("cardinality solve failed: {e}")),
            };

            Ok((
                FarkasReport {
                    status: "repaired".into(),
                    l1_cost: Some(fmt_rat(rep.cost)),
                    l1_edits,
                    min_cardinality: min_card,
                    min_cardinality_rows: min_card_rows,
                    farkas_dual: Vec::new(),
                    proof_verified: true,
                },
                true,
            ))
        }
        Optimum::Irreparable(farkas) => {
            let dual = farkas
                .y
                .iter()
                .enumerate()
                .filter(|(_, q)| q.n != 0)
                .map(|(li, q)| {
                    let ri = c_rows[li];
                    let r = &all_rows[ri];
                    DualEntry {
                        row_index: ri,
                        rule_index: r.rule_index,
                        kind: r.kind.into(),
                        label: r.label.clone(),
                        multiplier: fmt_rat(*q),
                        origins: r.origins.clone(),
                    }
                })
                .collect();
            Ok((
                FarkasReport {
                    status: "irreparable".into(),
                    l1_cost: None,
                    l1_edits: Vec::new(),
                    min_cardinality: None,
                    min_cardinality_rows: Vec::new(),
                    farkas_dual: dual,
                    proof_verified: true,
                },
                true,
            ))
        }
    }
}

fn solve_component_mus(
    c_vars: &[usize],
    c_rows: &[usize],
    all_rows: &[LinearRow],
    local_col: &BTreeMap<usize, usize>,
    meter: &mut RequestMeter,
) -> Result<OriginMusReport, String> {
    if c_vars.len() > MAX_MUS_VARS || c_rows.len() > MAX_MUS_ROWS {
        return Ok(OriginMusReport {
            status: "limit_exceeded".into(),
            minimal_origins: Vec::new(),
            omission_witnesses_verified: 0,
            dual_rows: Vec::new(),
            proof_verified: false,
        });
    }
    let mut origin_names = BTreeSet::<String>::new();
    for &ri in c_rows {
        for cl in &all_rows[ri].origin_clauses {
            for o in cl {
                origin_names.insert(o.clone());
            }
        }
    }
    let origin_vec: Vec<String> = origin_names.into_iter().collect();
    if origin_vec.len() > MAX_MUS_ROOTS {
        return Ok(OriginMusReport {
            status: "limit_exceeded".into(),
            minimal_origins: Vec::new(),
            omission_witnesses_verified: 0,
            dual_rows: Vec::new(),
            proof_verified: false,
        });
    }
    let origin_to_idx: BTreeMap<&str, usize> = origin_vec
        .iter()
        .enumerate()
        .map(|(i, s)| (s.as_str(), i))
        .collect();
    let roots: Vec<origin_mus::Root> = (1..=origin_vec.len() as u32).collect();
    let mut why: Vec<Why> = roots.iter().copied().map(Why::Seed).collect();

    let nv = c_vars.len();
    let mut mus_rows = Vec::with_capacity(c_rows.len());
    for &ri in c_rows {
        let r = &all_rows[ri];
        let mut a = vec![Rat::ZERO; nv];
        for &(gv, q) in &r.terms {
            a[local_col[&gv]] = q;
        }
        // CNF lowering: each inner clause is disjunctive corroboration (Why::Any),
        // and outer clauses are conjunctive required statements (Why::All).
        let when = if r.origin_clauses.is_empty() {
            None
        } else {
            let mut clause_nodes = Vec::with_capacity(r.origin_clauses.len());
            for cl in &r.origin_clauses {
                if cl.len() == 1 {
                    clause_nodes.push(origin_to_idx[cl[0].as_str()]);
                } else {
                    let seeds: Vec<usize> = cl.iter().map(|o| origin_to_idx[o.as_str()]).collect();
                    let idx = why.len();
                    why.push(Why::Any(seeds));
                    clause_nodes.push(idx);
                }
            }
            if clause_nodes.len() == 1 {
                Some(clause_nodes[0])
            } else {
                let idx = why.len();
                why.push(Why::All(clause_nodes));
                Some(idx)
            }
        };
        mus_rows.push(MusRow {
            a,
            relation: r.relation,
            b: r.rhs,
            when,
        });
    }
    let sys = System {
        vars: nv,
        roots,
        why,
        rows: mus_rows,
    };
    let ans = legacy_pass(meter, false, |b| Ok(sys.core(b))).unwrap_or_else(Answer::Unknown);
    if let Answer::Unknown(stop) = ans {
        return Ok(OriginMusReport {
            status: format!("unknown:{stop:?}"),
            minimal_origins: Vec::new(),
            omission_witnesses_verified: 0,
            dual_rows: Vec::new(),
            proof_verified: false,
        });
    }
    legacy_pass(meter, true, |b| sys.verify(&ans, b))
        .map_err(|e| format!("origin_mus verification failed: {e}"))?;

    let map_dual = |dual: &origin_mus::Dual| -> Vec<DualEntry> {
        dual.row_ids
            .iter()
            .zip(&dual.y)
            .filter(|(_, q)| q.n != 0)
            .map(|(&li, q)| {
                let ri = c_rows[li];
                let r = &all_rows[ri];
                DualEntry {
                    row_index: ri,
                    rule_index: r.rule_index,
                    kind: r.kind.into(),
                    label: r.label.clone(),
                    multiplier: fmt_rat(*q),
                    origins: r.origins.clone(),
                }
            })
            .collect()
    };

    Ok(match ans {
        Answer::Proved(_) => OriginMusReport {
            status: "consistent".into(),
            minimal_origins: Vec::new(),
            omission_witnesses_verified: 0,
            dual_rows: Vec::new(),
            proof_verified: true,
        },
        Answer::Refuted(MusConflict::BackgroundConflict(dual)) => OriginMusReport {
            status: "background_conflict".into(),
            minimal_origins: Vec::new(),
            omission_witnesses_verified: 0,
            dual_rows: map_dual(&dual),
            proof_verified: true,
        },
        Answer::Refuted(MusConflict::Core(core)) => OriginMusReport {
            status: "core_found".into(),
            minimal_origins: core
                .keep
                .iter()
                .map(|&r| origin_vec[(r - 1) as usize].clone())
                .collect(),
            omission_witnesses_verified: core.without.len(),
            dual_rows: map_dual(&core.dual),
            proof_verified: true,
        },
        Answer::Unknown(_) => unreachable!(),
    })
}

fn solve_component_sheaf(
    c_vars: &[usize],
    c_rows: &[usize],
    all_rows: &[LinearRow],
    local_col: &BTreeMap<usize, usize>,
    meter: &mut RequestMeter,
) -> Result<Option<(SheafH1Report, bool)>, String> {
    let mut edges = Vec::new();
    let mut edge_row_ids = Vec::new();
    let mut dropped_rows = 0usize;
    let ground = c_vars.len();
    let mut uses_ground = false;

    for &ri in c_rows {
        let r = &all_rows[ri];
        if r.relation != Relation::Equal {
            dropped_rows += 1;
            continue;
        }
        match *r.terms.as_slice() {
            // c0 * x = rhs  ->  x - ground = rhs / c0
            [(v0, c0)] if c0.n != 0 => {
                if let Ok(val) = r.rhs.div(c0) {
                    uses_ground = true;
                    edges.push(SheafEdge {
                        from: ground,
                        to: local_col[&v0],
                        value: val,
                    });
                    edge_row_ids.push(ri);
                } else {
                    dropped_rows += 1;
                }
            }
            // c0 * x + c1 * y = rhs with c0 + c1 == 0 (scaled difference)
            [(v0, c0), (v1, c1)] if c0.n != 0 && c0.add(c1).is_ok_and(|s| s.n == 0) => {
                let (from, to, pos_c) = if c0.n > 0 {
                    (local_col[&v1], local_col[&v0], c0)
                } else {
                    (local_col[&v0], local_col[&v1], c1)
                };
                let Ok(val) = r.rhs.div(pos_c) else {
                    dropped_rows += 1;
                    continue;
                };
                edges.push(SheafEdge {
                    from,
                    to,
                    value: val,
                });
                edge_row_ids.push(ri);
            }
            _ => {
                dropped_rows += 1;
            }
        }
    }
    // Require at least one genuine two-variable difference edge and >= 2 edges total.
    let diff_edges = edges
        .iter()
        .filter(|e| e.from != ground && e.to != ground)
        .count();
    if diff_edges == 0 || edges.len() < 2 {
        return Ok(None);
    }
    let vertices = if uses_ground {
        c_vars.len() + 1
    } else {
        c_vars.len()
    };
    let graph = SheafGraph {
        kind: SheafKind::Additive,
        vertices,
        edges,
    };
    match legacy_pass(meter, false, |b| Ok(graph.localize(b))).unwrap_or_else(Answer::Unknown) {
        Answer::Proved(sec) => {
            meter
                .charge_replay(graph.edges.len() as u64)
                .map_err(|e| format!("sheaf section verification failed: {e}"))?;
            if sec.values.len() != graph.vertices {
                return Err("sheaf section length mismatch".into());
            }
            for e in &graph.edges {
                let lhs = sec.values[e.from]
                    .add(e.value)
                    .map_err(|err| format!("sheaf section check failed: {err}"))?;
                if lhs != sec.values[e.to] {
                    return Err("sheaf section verification mismatch".into());
                }
            }
            let status = if dropped_rows > 0 {
                "subset_consistent"
            } else {
                "consistent"
            };
            Ok(Some((
                SheafH1Report {
                    status: status.into(),
                    vertices: graph.vertices,
                    edges: graph.edges.len(),
                    dropped_rows,
                    components: sec.components,
                    h1: sec.h1,
                    obstruction: None,
                    cycle_edges: Vec::new(),
                    single_edge_repairs: Vec::new(),
                    proof_verified: true,
                },
                false,
            )))
        }
        Answer::Refuted(conf) => {
            legacy_pass(meter, true, |b| graph.verify_cycle(&conf.cycle, b))
                .map_err(|e| format!("sheaf cycle verification failed: {e}"))?;
            legacy_pass(meter, true, |b| graph.additive_dual(&conf.cycle, b))
                .map_err(|e| format!("sheaf dual verification failed: {e}"))?;
            let cycle_edges: Vec<usize> = conf
                .cycle
                .steps
                .iter()
                .map(|s| {
                    edge_row_ids
                        .get(s.edge)
                        .copied()
                        .ok_or_else(|| "sheaf cycle edge out of bounds".to_string())
                })
                .collect::<Result<_, _>>()?;
            let single_edge_repairs: Vec<usize> = conf
                .repairs
                .iter()
                .map(|&ei| {
                    edge_row_ids
                        .get(ei)
                        .copied()
                        .ok_or_else(|| "sheaf repair edge out of bounds".to_string())
                })
                .collect::<Result<_, _>>()?;
            let all_cycle_non_editable = cycle_edges.iter().all(|&ri| !all_rows[ri].editable);
            Ok(Some((
                SheafH1Report {
                    status: "obstructed".into(),
                    vertices: graph.vertices,
                    edges: graph.edges.len(),
                    dropped_rows,
                    components: conf.components,
                    h1: conf.h1,
                    obstruction: Some(fmt_rat(conf.cycle.obstruction)),
                    cycle_edges,
                    single_edge_repairs,
                    proof_verified: true,
                },
                all_cycle_non_editable,
            )))
        }
        Answer::Unknown(stop) => Ok(Some((
            SheafH1Report {
                status: format!("unknown:{stop:?}"),
                vertices: graph.vertices,
                edges: graph.edges.len(),
                dropped_rows,
                components: 0,
                h1: 0,
                obstruction: None,
                cycle_edges: Vec::new(),
                single_edge_repairs: Vec::new(),
                proof_verified: false,
            },
            false,
        ))),
    }
}

fn solve_component_tropical(
    c_vars: &[usize],
    c_rows: &[usize],
    all_rows: &[LinearRow],
    local_col: &BTreeMap<usize, usize>,
    singleton_consistent: bool,
    meter: &mut RequestMeter,
    inspect_projection: impl FnOnce(&TropicalGraph, &[usize], usize, &mut RequestMeter),
) -> Result<Option<TropicalReport>, String> {
    let has_ineq = c_rows
        .iter()
        .any(|&ri| all_rows[ri].relation == Relation::AtMost);
    if !has_ineq || c_vars.is_empty() {
        return Ok(None);
    }
    // Skip singleton intervals already proved consistent in `solve_component_farkas`.
    if singleton_consistent {
        return Ok(None);
    }
    if meter.charge_search(c_rows.len() as u64).is_err() {
        return Ok(Some(TropicalReport {
            status: "limit_exceeded".into(),
            arcs: 0,
            bounds: 0,
            dropped_rows: c_rows.len(),
            infeasible: false,
            critical_mean: None,
            critical_total: None,
            cycle_origins: Vec::new(),
            proof_verified: false,
        }));
    }

    let mut doc_table = Vec::<Vec<String>>::new();
    let mut doc_map = BTreeMap::<Vec<String>, u32>::new();
    let mut doc_id = |origins: &[String]| -> u32 {
        if let Some(&id) = doc_map.get(origins) {
            id
        } else {
            let id = doc_table.len() as u32;
            let key = origins.to_vec();
            doc_table.push(key.clone());
            doc_map.insert(key, id);
            id
        }
    };

    let mut arcs = Vec::new();
    let mut bounds = Vec::new();
    let mut arc_rows = Vec::new();
    let mut bound_rows = Vec::new();
    let mut dropped_rows = 0usize;

    for &ri in c_rows {
        let r = &all_rows[ri];
        let doc = doc_id(&r.origins);
        let old_arcs = arcs.len();
        let old_bounds = bounds.len();
        match (r.relation, r.terms.as_slice()) {
            // c0 * x + c1 * y <= rhs with c0 + c1 == 0, c0 != 0
            (Relation::AtMost, &[(v0, c0), (v1, c1)])
                if c0.n != 0 && c0.add(c1).is_ok_and(|s| s.n == 0) =>
            {
                let Ok(abs_c) = c0.abs() else {
                    dropped_rows += 1;
                    continue;
                };
                let Ok(weight) = r.rhs.div(abs_c) else {
                    dropped_rows += 1;
                    continue;
                };
                let (from, to) = if c0.n > 0 {
                    (local_col[&v1], local_col[&v0])
                } else {
                    (local_col[&v0], local_col[&v1])
                };
                arcs.push(TropArc {
                    from,
                    to,
                    weight,
                    document: doc,
                });
            }
            // c0 * x <= rhs  (c0 > 0 -> Upper(rhs/c0), c0 < 0 -> Lower(rhs/c0))
            (Relation::AtMost, &[(v0, c0)]) if c0.n != 0 => {
                let Ok(val) = r.rhs.div(c0) else {
                    dropped_rows += 1;
                    continue;
                };
                if c0.n > 0 {
                    bounds.push(TropBound::Upper {
                        vertex: local_col[&v0],
                        value: val,
                        document: doc,
                    });
                } else {
                    bounds.push(TropBound::Lower {
                        vertex: local_col[&v0],
                        value: val,
                        document: doc,
                    });
                }
            }
            // c0 * x = rhs  (c0 != 0) -> Lower & Upper
            (Relation::Equal, &[(v0, c0)]) if c0.n != 0 => {
                let Ok(val) = r.rhs.div(c0) else {
                    dropped_rows += 1;
                    continue;
                };
                bounds.push(TropBound::Lower {
                    vertex: local_col[&v0],
                    value: val,
                    document: doc,
                });
                bounds.push(TropBound::Upper {
                    vertex: local_col[&v0],
                    value: val,
                    document: doc,
                });
            }
            // c0 * x + c1 * y = rhs with c0 + c1 == 0, c0 != 0 -> both arcs
            (Relation::Equal, &[(v0, c0), (v1, c1)])
                if c0.n != 0 && c0.add(c1).is_ok_and(|s| s.n == 0) =>
            {
                let Ok(val) = r.rhs.div(c0) else {
                    dropped_rows += 1;
                    continue;
                };
                let Ok(neg_val) = val.neg() else {
                    dropped_rows += 1;
                    continue;
                };
                arcs.push(TropArc {
                    from: local_col[&v1],
                    to: local_col[&v0],
                    weight: val,
                    document: doc,
                });
                arcs.push(TropArc {
                    from: local_col[&v0],
                    to: local_col[&v1],
                    weight: neg_val,
                    document: doc,
                });
            }
            _ => {
                dropped_rows += 1;
            }
        }
        arc_rows.extend(std::iter::repeat_n(ri, arcs.len() - old_arcs));
        bound_rows.extend(std::iter::repeat_n(ri, bounds.len() - old_bounds));
    }
    if arcs.is_empty() && bounds.len() < 2 {
        return Ok(None);
    }
    let raw_arcs = arcs.len();
    let raw_bounds = bounds.len();
    let base = TropicalGraph {
        vertices: c_vars.len(),
        arcs,
    };
    let lifted = match legacy_pass(meter, false, |b| {
        base.with_bounds(Semiring::MinPlus, &bounds, b)
    }) {
        Ok(g) => g,
        Err(Stop::Limit | Stop::Overflow) => {
            return Ok(Some(TropicalReport {
                status: "limit_exceeded".into(),
                arcs: raw_arcs,
                bounds: raw_bounds,
                dropped_rows,
                infeasible: false,
                critical_mean: None,
                critical_total: None,
                cycle_origins: Vec::new(),
                proof_verified: false,
            }));
        }
        Err(e) => return Err(format!("tropical lift failed: {e}")),
    };
    let analysis = match legacy_pass(meter, false, |b| lifted.analyze(Semiring::MinPlus, b)) {
        Ok(a) => a,
        Err(Stop::Limit | Stop::Overflow) => {
            return Ok(Some(TropicalReport {
                status: "limit_exceeded".into(),
                arcs: raw_arcs,
                bounds: raw_bounds,
                dropped_rows,
                infeasible: false,
                critical_mean: None,
                critical_total: None,
                cycle_origins: Vec::new(),
                proof_verified: false,
            }));
        }
        Err(e) => return Err(format!("tropical solve failed: {e}")),
    };
    legacy_pass(meter, true, |b| {
        lifted.verify(Semiring::MinPlus, &analysis, b)
    })
    .map_err(|e| format!("tropical verification failed: {e}"))?;

    // with_bounds appends the lifted bounds after the original arcs. Keep
    // the exact source row even when different rules share a document.
    arc_rows.extend(bound_rows);
    inspect_projection(&lifted, &arc_rows, dropped_rows, meter);

    let infeasible = analysis.infeasible();
    let (critical_mean, critical_total, cycle_origins) = match &analysis.extremum {
        Extremum::Acyclic { .. } => (None, None, Vec::new()),
        Extremum::Critical {
            mean,
            total,
            documents,
            ..
        } => {
            let mut uniq = BTreeSet::new();
            for &d in documents {
                if let Some(names) = doc_table.get(d as usize) {
                    for name in names {
                        uniq.insert(name.clone());
                    }
                }
            }
            (
                Some(fmt_rat(*mean)),
                Some(fmt_rat(*total)),
                uniq.into_iter().collect(),
            )
        }
    };
    let status = if infeasible {
        "infeasible"
    } else if dropped_rows > 0 {
        "subset_feasible"
    } else {
        "feasible"
    };
    Ok(Some(TropicalReport {
        status: status.into(),
        arcs: raw_arcs,
        bounds: raw_bounds,
        dropped_rows,
        infeasible,
        critical_mean,
        critical_total,
        cycle_origins,
        proof_verified: true,
    }))
}

fn diagnostic<T>(
    name: &str,
    result: Checked<Option<T>>,
    limitations: &mut Vec<String>,
) -> Option<T> {
    match result {
        Ok(value) => value,
        Err(e) => {
            limitations.push(format!("{name} diagnostic unavailable ({e})"));
            None
        }
    }
}

pub fn solve_world(
    state: &State,
    program: &WorldProgram,
    snapshot: &str,
) -> Result<KernelWorldReport, String> {
    solve_world_metered(state, program, snapshot, &mut RequestMeter::default())
}

/// All coupled searches and replays share the caller's remaining allowance.
/// Exhaustion cannot turn a partial linear solve into a proof.
pub fn solve_world_metered(
    state: &State,
    program: &WorldProgram,
    snapshot: &str,
    meter: &mut RequestMeter,
) -> Result<KernelWorldReport, String> {
    let CollectedSystem {
        var_names,
        rows,
        observed_interval_cols,
        skipped_nonlinear,
        skipped_unresolved_guards,
    } = collect_linear_system(state, program)?;
    let dm = run_dm(&var_names, &rows, &observed_interval_cols, meter)?;
    let comps = connected_components(var_names.len(), &rows);
    let mut limitations = program.limitations.clone();

    let mut comp_reports = Vec::with_capacity(comps.len());
    let mut has_irreparable = false;
    let mut has_conflict = false;
    let mut has_partial = !dm.proof_verified;
    let mut all_verified = dm.proof_verified;

    for (cid, (c_vars, c_rows)) in comps.into_iter().enumerate() {
        let local_col: BTreeMap<usize, usize> = c_vars
            .iter()
            .enumerate()
            .map(|(li, &gv)| (gv, li))
            .collect();
        let eqs = c_rows
            .iter()
            .filter(|&&ri| rows[ri].relation == Relation::Equal)
            .count();
        let ineqs = c_rows.len() - eqs;

        let (farkas, conflict_detected) =
            solve_component_farkas(&c_vars, &c_rows, &rows, &local_col, meter)?;
        if !farkas.proof_verified {
            all_verified = false;
            has_partial = true;
        }
        if farkas.status == "irreparable" {
            has_irreparable = true;
        } else if conflict_detected {
            has_conflict = true;
        }

        let origin_mus = if conflict_detected {
            let mus = solve_component_mus(&c_vars, &c_rows, &rows, &local_col, meter)?;
            if !mus.proof_verified {
                all_verified = false;
                has_partial = true;
            }
            Some(mus)
        } else {
            None
        };

        let sheaf_h1 = match solve_component_sheaf(&c_vars, &c_rows, &rows, &local_col, meter)? {
            Some((sh, non_editable_obstruction)) => {
                if !sh.proof_verified {
                    all_verified = false;
                    has_partial = true;
                }
                if sh.status == "obstructed" {
                    if non_editable_obstruction && farkas.status != "repaired" {
                        has_irreparable = true;
                    } else {
                        has_conflict = true;
                    }
                }
                Some(sh)
            }
            None => None,
        };

        let mut parametric_tropical = None;
        let singleton_consistent =
            c_vars.len() == 1 && farkas.status == "consistent" && farkas.proof_verified;
        let tropical = solve_component_tropical(
            &c_vars,
            &c_rows,
            &rows,
            &local_col,
            singleton_consistent,
            meter,
            |graph, row_ids, dropped, meter| {
                parametric_tropical = diagnostic(
                    "parametric_tropical",
                    frontier::parametric(graph, row_ids, &rows, dropped, program, meter),
                    &mut limitations,
                );
            },
        )?;
        if let Some(tr) = &tropical {
            if !tr.proof_verified {
                all_verified = false;
                has_partial = true;
            }
            if tr.infeasible {
                has_conflict = true;
            }
        }

        comp_reports.push(ComponentReport {
            component_id: cid,
            variables: c_vars.iter().map(|&v| var_names[v].clone()).collect(),
            rows: c_rows.len(),
            equalities: eqs,
            inequalities: ineqs,
            farkas,
            origin_mus,
            sheaf_h1,
            tropical,
            parametric_tropical,
        });
    }

    // Product and quotient rules may connect distinct linear components.
    // Their verified cuts therefore belong to the world, not one component.
    let (amgm, coprime) = if skipped_nonlinear > 0 {
        (
            diagnostic("amgm", frontier::amgm(program, meter), &mut limitations),
            diagnostic(
                "coprime",
                frontier::coprime(program, meter),
                &mut limitations,
            ),
        )
    } else {
        (None, None)
    };
    if skipped_nonlinear > 0 {
        has_partial = true;
        limitations.push(format!(
            "{skipped_nonlinear} nonlinear or lagged rule(s) excluded from exact linear kernel solve"
        ));
    }
    if skipped_unresolved_guards > 0 {
        has_partial = true;
        limitations.push(format!(
            "{skipped_unresolved_guards} select rule(s) with unresolved guard excluded from exact linear kernel solve"
        ));
    }

    let verdict = if has_irreparable {
        "irreparable_conflict"
    } else if has_conflict {
        "coupled_conflict"
    } else if has_partial {
        "partial"
    } else if comp_reports.is_empty() {
        "empty"
    } else {
        "consistent"
    }
    .into();

    Ok(KernelWorldReport {
        schema: "onto.kernel.world_solve.v1",
        snapshot: snapshot.into(),
        verdict,
        all_proofs_verified: all_verified,
        dm_decomp: dm,
        components: comp_reports,
        amgm,
        coprime,
        skipped_nonlinear_rules: skipped_nonlinear,
        skipped_unresolved_guards,
        limitations,
    })
}

pub fn format_human(r: &KernelWorldReport) -> String {
    let mut lines = vec![format!(
        "world-solve {}: {} vars, {} eq, {} obs_iv, {} ineq | DM over={} well={} (scc={}) under={} sensors={} | verified={}",
        r.verdict,
        r.dm_decomp.variables,
        r.dm_decomp.equalities,
        r.dm_decomp.observed_intervals,
        r.dm_decomp.inequalities,
        r.dm_decomp.over_variables.len(),
        r.dm_decomp.well_blocks,
        r.dm_decomp.simultaneous_blocks,
        r.dm_decomp.under_variables.len(),
        r.dm_decomp.recommended_sensors.len(),
        r.all_proofs_verified,
    )];
    if !r.dm_decomp.recommended_sensors.is_empty() {
        let preview: Vec<&str> = r
            .dm_decomp
            .recommended_sensors
            .iter()
            .take(6)
            .map(String::as_str)
            .collect();
        lines.push(format!("sensors (blind spots): {}", preview.join(", ")));
    }
    for c in &r.components {
        let interesting = c.farkas.status != "consistent"
            || c.sheaf_h1
                .as_ref()
                .is_some_and(|s| s.status == "obstructed" || !s.proof_verified)
            || c.tropical
                .as_ref()
                .is_some_and(|t| t.infeasible || !t.proof_verified);
        if !interesting {
            continue;
        }
        let mut detail = format!(
            "! component #{}: farkas={}",
            c.component_id, c.farkas.status
        );
        if let Some(cost) = &c.farkas.l1_cost {
            detail.push_str(&format!(" l1_cost={cost}"));
        }
        if let Some(mc) = c.farkas.min_cardinality {
            detail.push_str(&format!(" min_edits={mc}"));
        }
        if let Some(mus) = &c.origin_mus {
            if !mus.minimal_origins.is_empty() {
                detail.push_str(&format!(
                    " mus_origins=[{}]",
                    mus.minimal_origins.join(", ")
                ));
            } else {
                detail.push_str(&format!(" mus={}", mus.status));
            }
        }
        if let Some(sh) = &c.sheaf_h1
            && let Some(obs) = &sh.obstruction
        {
            detail.push_str(&format!(" sheaf_h1_obstruction={obs}"));
        }
        if let Some(tr) = &c.tropical {
            if tr.infeasible
                && let Some(mean) = &tr.critical_mean
            {
                detail.push_str(&format!(" tropical_cycle_mean={mean}"));
            } else if !tr.proof_verified {
                detail.push_str(&format!(" tropical={}", tr.status));
            }
        }
        lines.push(detail);
    }
    for lim in &r.limitations {
        lines.push(format!("note: {lim}"));
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        model::*,
        program::{Leaf, Op, Rule, WorldProgram},
        rat::{BoxQ, Rat as PRat},
    };

    fn point(n: i128) -> BoxQ {
        BoxQ::point(PRat::integer(n))
    }

    fn test_state_with_sources(names: &[&str]) -> (State, Vec<StatementId>) {
        let mut s = State::default();
        let mut stmts = Vec::new();
        for (idx, &name) in names.iter().enumerate() {
            let sid = SourceId(name.into());
            let hash = format!("{:064x}", idx + 1);
            s.sources.insert(
                sid.clone(),
                Source {
                    id: sid.clone(),
                    origin: Origin::File,
                    uri: format!("file:///{name}"),
                    title: name.into(),
                    published: None,
                    retrieved_at: Ts(0),
                    raw_sha256: hash.clone(),
                    text_sha256: hash,
                    extractor: "test".into(),
                    supersedes: None,
                },
            );
            let st = StatementId(format!("st_{name}"));
            s.statements.insert(
                st.clone(),
                Statement {
                    id: st.clone(),
                    basis: Basis::Reported,
                    modality: Modality::Asserted,
                    text: "x".into(),
                    speaker: None,
                    qualifiers: BTreeMap::new(),
                    valid_from: None,
                    valid_to: None,
                    evidence: vec![Evidence {
                        source: sid,
                        span: Span { start: 0, end: 1 },
                        quote: "x".into(),
                        stance: Stance::Supports,
                    }],
                    support_sets: Vec::new(),
                },
            );
            stmts.push(st);
        }
        (s, stmts)
    }

    fn make_leaf(var: Var, meas_id: &str, st: &StatementId, origin: &str, val: i128) -> Leaf {
        Leaf {
            var,
            measurement: MeasurementId(meas_id.into()),
            statement: st.clone(),
            entity: EntityId("e1".into()),
            metric: format!("m{var}"),
            label: format!("v{var}"),
            period: "2026".into(),
            unit: "u".into(),
            raw: format!("{val}"),
            bounds: point(val),
            quantum: None,
            evidence: Vec::new(),
            origins: [origin.to_string()].into_iter().collect(),
        }
    }

    #[test]
    fn consistent_world_certifies_dm_and_farkas() {
        let (state, stmts) = test_state_with_sources(&["src_a", "src_b"]);
        let mut p = WorldProgram::default();
        p.names.insert(0, "x".into());
        p.names.insert(1, "y".into());
        p.names.insert(2, "z".into());
        p.define(0, Op::Observe("o0".into(), point(10)), "obs");
        p.define(1, Op::Observe("o1".into(), point(4)), "obs");
        p.define(
            2,
            Op::Affine(
                vec![(0, PRat::integer(1)), (1, PRat::integer(-1))],
                PRat::ZERO,
            ),
            "law",
        );
        p.observed_outputs.insert(2, point(6));
        p.trusted_assumptions
            .cost_0
            .push(make_leaf(0, "o0", &stmts[0], "src_a", 10));
        p.trusted_assumptions
            .cost_0
            .push(make_leaf(1, "o1", &stmts[0], "src_a", 4));
        p.trusted_assumptions
            .cost_0
            .push(make_leaf(2, "o2", &stmts[1], "src_b", 6));

        let rep = solve_world(&state, &p, "snap0").unwrap();
        assert_eq!(rep.verdict, "consistent");
        assert!(rep.all_proofs_verified);
        assert_eq!(rep.dm_decomp.surplus, 1);
        assert_eq!(rep.dm_decomp.blind_spots, 0);
        assert_eq!(rep.components.len(), 1);
        assert_eq!(rep.components[0].farkas.status, "consistent");
        assert_eq!(rep.components[0].farkas.l1_cost.as_deref(), Some("0"));
        assert!(rep.components[0].origin_mus.is_none());
    }

    #[test]
    fn coupled_conflict_emits_verified_repair_and_origin_mus() {
        let (state, stmts) = test_state_with_sources(&["doc_a", "doc_b", "doc_c"]);
        let mut p = WorldProgram::default();
        p.names.insert(0, "a".into());
        p.names.insert(1, "b".into());
        p.names.insert(2, "total".into());
        p.define(0, Op::Observe("o0".into(), point(10)), "obs");
        p.define(1, Op::Observe("o1".into(), point(5)), "obs");
        p.define(
            2,
            Op::Affine(
                vec![(0, PRat::integer(1)), (1, PRat::integer(1))],
                PRat::ZERO,
            ),
            "sum_law",
        );
        p.observed_outputs.insert(2, point(18));
        p.trusted_assumptions
            .cost_0
            .push(make_leaf(0, "o0", &stmts[0], "doc_a", 10));
        p.trusted_assumptions
            .cost_0
            .push(make_leaf(1, "o1", &stmts[1], "doc_b", 5));
        p.trusted_assumptions
            .cost_0
            .push(make_leaf(2, "o2", &stmts[2], "doc_c", 18));

        let rep = solve_world(&state, &p, "snap1").unwrap();
        assert_eq!(rep.verdict, "coupled_conflict");
        assert!(rep.all_proofs_verified);
        let c = &rep.components[0];
        assert_eq!(c.farkas.status, "repaired");
        assert_eq!(c.farkas.l1_cost.as_deref(), Some("3"));
        assert_eq!(c.farkas.min_cardinality, Some(1));
        let mus = c.origin_mus.as_ref().unwrap();
        assert_eq!(mus.status, "core_found");
        assert!(mus.proof_verified);
        assert_eq!(mus.minimal_origins, vec!["doc_a", "doc_b", "doc_c"]);
        assert_eq!(mus.omission_witnesses_verified, 3);
    }

    #[test]
    fn irreparable_laws_emit_verified_farkas_and_sheaf_h1_obstruction() {
        let (state, stmts) = test_state_with_sources(&["d1", "d2", "d3"]);
        let mut p = WorldProgram::default();
        p.names.insert(0, "p0".into());
        p.names.insert(1, "p1".into());
        p.names.insert(2, "p2".into());
        p.define(
            1,
            Op::Affine(vec![(0, PRat::integer(1))], PRat::integer(2)),
            "l1",
        );
        p.licenses.insert(0, vec![stmts[0].clone()]);
        p.define(
            2,
            Op::Affine(vec![(1, PRat::integer(1))], PRat::integer(3)),
            "l2",
        );
        p.licenses.insert(1, vec![stmts[1].clone()]);
        p.define(
            0,
            Op::Affine(vec![(2, PRat::integer(1))], PRat::integer(-1)),
            "l3",
        );
        p.licenses.insert(2, vec![stmts[2].clone()]);

        let rep = solve_world(&state, &p, "snap2").unwrap();
        assert_eq!(rep.verdict, "irreparable_conflict");
        assert!(rep.all_proofs_verified);
        let c = &rep.components[0];
        assert_eq!(c.farkas.status, "irreparable");
        assert!(!c.farkas.farkas_dual.is_empty());
        let sh = c.sheaf_h1.as_ref().unwrap();
        assert_eq!(sh.status, "obstructed");
        assert!(sh.proof_verified);
        assert_eq!(sh.obstruction.as_deref(), Some("4"));
        assert_eq!(sh.single_edge_repairs.len(), 3);
    }

    #[test]
    fn blocker1_nonlinear_rule_prevents_false_consistent_or_empty() {
        let (state, _) = test_state_with_sources(&["d1"]);
        let mut p = WorldProgram::default();
        p.names.insert(0, "x".into());
        p.names.insert(1, "y".into());
        p.names.insert(2, "z".into());
        p.define(0, Op::Observe("o0".into(), point(2)), "obs");
        p.define(1, Op::Observe("o1".into(), point(3)), "obs");
        p.define(2, Op::Product(0, 1), "prod");
        p.observed_outputs.insert(2, point(999));

        let rep = solve_world(&state, &p, "snap_b1").unwrap();
        assert_eq!(rep.verdict, "partial");
        assert_eq!(rep.skipped_nonlinear_rules, 1);

        // Pure nonlinear world must emit "partial", never "empty".
        let mut p_only = WorldProgram::default();
        p_only.define(2, Op::Product(0, 1), "prod");
        let rep2 = solve_world(&state, &p_only, "snap_b1b").unwrap();
        assert_eq!(rep2.verdict, "partial");
    }

    #[test]
    fn blocker2_corroborated_statement_is_disjunctive_in_origin_mus() {
        let (state, stmts) = test_state_with_sources(&["doc_a", "doc_b", "doc_c"]);
        let mut p = WorldProgram::default();
        p.names.insert(0, "x".into());
        p.names.insert(1, "y".into());
        p.define(0, Op::Observe("o0".into(), point(10)), "obs");
        p.define(1, Op::Observe("o1".into(), point(20)), "obs");
        p.rules.push(Rule::Equals(0, 1));
        let mut corroborated = make_leaf(0, "o0", &stmts[0], "doc_a", 10);
        corroborated.origins.insert("doc_b".into());
        p.trusted_assumptions.cost_0.push(corroborated);
        p.trusted_assumptions
            .cost_0
            .push(make_leaf(1, "o1", &stmts[2], "doc_c", 20));

        let rep = solve_world(&state, &p, "snap_b2").unwrap();
        let mus = rep.components[0].origin_mus.as_ref().unwrap();
        assert_eq!(mus.status, "core_found");
        assert!(mus.proof_verified);
        // True minimal core has size 2 ({doc_a, doc_c} or {doc_b, doc_c}), NOT size 3.
        assert_eq!(mus.minimal_origins.len(), 2, "{mus:?}");
        assert!(mus.minimal_origins.contains(&"doc_c".to_string()));
        assert_eq!(mus.omission_witnesses_verified, 2);
    }

    #[test]
    fn blocker3_challenges_evidence_never_blamed_as_supporting_origin() {
        let (mut state, stmts) =
            test_state_with_sources(&["doc_author", "doc_critic", "doc_other"]);
        // Add a Challenges evidence entry on stmts[0].
        state
            .statements
            .get_mut(&stmts[0])
            .unwrap()
            .evidence
            .push(Evidence {
                source: SourceId("doc_critic".into()),
                span: Span { start: 0, end: 1 },
                quote: "disputed".into(),
                stance: Stance::Challenges,
            });
        let mut p = WorldProgram::default();
        p.names.insert(0, "x".into());
        p.names.insert(1, "y".into());
        p.define(0, Op::Observe("o0".into(), point(10)), "obs");
        p.licenses.insert(0, vec![stmts[0].clone()]);
        p.define(1, Op::Observe("o1".into(), point(20)), "obs");
        p.licenses.insert(1, vec![stmts[2].clone()]);
        p.rules.push(Rule::Equals(0, 1));

        let rep = solve_world(&state, &p, "snap_b3").unwrap();
        let c = &rep.components[0];
        let mus = c.origin_mus.as_ref().unwrap();
        assert!(!mus.minimal_origins.contains(&"doc_critic".to_string()));
        assert_eq!(mus.minimal_origins, vec!["doc_author", "doc_other"]);
        for edit in &c.farkas.l1_edits {
            assert!(!edit.origins.contains(&"doc_critic".to_string()));
        }
    }

    #[test]
    fn blocker4_tropical_preserves_all_origins_and_never_fabricates_background() {
        let (state, stmts) = test_state_with_sources(&["doc_a", "doc_b", "doc_c"]);
        let mut p = WorldProgram::default();
        p.names.insert(0, "low".into());
        p.names.insert(1, "high".into());
        p.define(
            0,
            Op::Observe(
                "o0".into(),
                BoxQ::new(PRat::integer(10), PRat::integer(20)).unwrap(),
            ),
            "obs",
        );
        p.define(
            1,
            Op::Observe(
                "o1".into(),
                BoxQ::new(PRat::integer(0), PRat::integer(5)).unwrap(),
            ),
            "obs",
        );
        // Background inequality (no origins)
        p.rules.push(Rule::AtMost(0, 1));
        let mut leaf0 = make_leaf(0, "o0", &stmts[0], "doc_a", 10);
        leaf0.bounds = BoxQ::new(PRat::integer(10), PRat::integer(20)).unwrap();
        leaf0.origins.insert("doc_b".into());
        p.trusted_assumptions.cost_0.push(leaf0);
        let mut leaf1 = make_leaf(1, "o1", &stmts[2], "doc_c", 5);
        leaf1.bounds = BoxQ::new(PRat::integer(0), PRat::integer(5)).unwrap();
        p.trusted_assumptions.cost_0.push(leaf1);

        let rep = solve_world(&state, &p, "snap_b4").unwrap();
        let tr = rep.components[0].tropical.as_ref().unwrap();
        assert!(tr.infeasible);
        assert!(tr.proof_verified);
        assert_eq!(tr.cycle_origins, vec!["doc_a", "doc_b", "doc_c"]);
        assert!(!tr.cycle_origins.contains(&"background".to_string()));
    }

    #[test]
    fn blocker5_dropped_3term_law_marks_tropical_subset_feasible_and_sheaf_anchored() {
        let (state, stmts) = test_state_with_sources(&["d1", "d2", "d3"]);
        let mut p = WorldProgram::default();
        p.names.insert(0, "a".into());
        p.names.insert(1, "b".into());
        p.names.insert(2, "c".into());
        p.define(
            0,
            Op::Observe(
                "o0".into(),
                BoxQ::new(PRat::integer(9), PRat::integer(11)).unwrap(),
            ),
            "obs",
        );
        p.define(
            1,
            Op::Observe(
                "o1".into(),
                BoxQ::new(PRat::integer(9), PRat::integer(11)).unwrap(),
            ),
            "obs",
        );
        p.define(
            2,
            Op::Affine(
                vec![(0, PRat::integer(1)), (1, PRat::integer(1))],
                PRat::ZERO,
            ),
            "sum_law",
        );
        p.observed_outputs
            .insert(2, BoxQ::new(PRat::integer(99), PRat::integer(101)).unwrap());
        p.trusted_assumptions
            .cost_0
            .push(make_leaf(0, "o0", &stmts[0], "d1", 10));
        p.trusted_assumptions
            .cost_0
            .push(make_leaf(1, "o1", &stmts[1], "d2", 10));
        p.trusted_assumptions
            .cost_0
            .push(make_leaf(2, "o2", &stmts[2], "d3", 100));

        let rep = solve_world(&state, &p, "snap_b5").unwrap();
        assert_eq!(rep.verdict, "coupled_conflict");
        let tr = rep.components[0].tropical.as_ref().unwrap();
        // 3-term affine law was dropped from tropical, so it MUST NOT emit unqualified "feasible".
        assert_eq!(tr.status, "subset_feasible");
        assert_eq!(tr.dropped_rows, 1);

        // Anchored sheaf contradiction: p1 - p0 = 2, p0 = 10, p1 = 99 -> caught as obstructed!
        let mut ps = WorldProgram::default();
        ps.names.insert(0, "p0".into());
        ps.names.insert(1, "p1".into());
        ps.define(0, Op::Observe("o0".into(), point(10)), "obs");
        ps.define(
            1,
            Op::Affine(vec![(0, PRat::integer(1))], PRat::integer(2)),
            "diff",
        );
        ps.observed_outputs.insert(1, point(99));
        let reps = solve_world(&state, &ps, "snap_b5b").unwrap();
        let sh = reps.components[0].sheaf_h1.as_ref().unwrap();
        assert_eq!(sh.status, "obstructed");
        assert!(sh.proof_verified);
    }
}
