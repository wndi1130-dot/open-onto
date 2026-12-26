//! Stock/Flow/Intensive conservation audits, `net_of` double-deduction & `surrogate_of`
//! checks, exact midpoint Simpson mix-shift decomposition, engineering laws (Little, USL,
//! Fan-out tail), and zero-key deterministic local folder audit (`audit_local_files`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::causal;
use crate::model::*;
use crate::state::{canonical_entities, inactive};
use crate::units::{self, Interval};
use crate::verify::Severity;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditCode {
    StockAddedAcrossTime,
    IntensiveSummed,
    FlowWindowMismatch,
    StockFlowResidual,
    DoubleDeduction,
    SurrogateLeap,
    MixReversal,
    ScaleBridgeMissing,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct AuditFinding {
    pub code: AuditCode,
    pub level: Severity,
    pub statements: Vec<StatementId>,
    pub arithmetic: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub residual: Option<Interval>,
}

/// Partial Stock-Flow Bridge: checks `close - open - (inflow - outflow) - reval` contains 0.
pub fn audit_stock_flow_bridge(
    open: Interval,
    close: Interval,
    inflow: Interval,
    outflow: Interval,
    reval: Option<Interval>,
    statements: Vec<StatementId>,
) -> Option<AuditFinding> {
    let net_flow = inflow.minus(outflow).ok()?;
    let mut expected_close = open.plus(net_flow).ok()?;
    let has_reval = reval.is_some();
    if let Some(rv) = reval {
        expected_close = expected_close.plus(rv).ok()?;
    }
    let residual = close.minus(expected_close).ok()?;
    let slack = 1e-9 * close.hi.abs().max(open.hi.abs()).max(1.0);
    if residual.lo <= slack && residual.hi >= -slack {
        return None;
    }
    Some(AuditFinding {
        code: AuditCode::StockFlowResidual,
        level: if has_reval {
            Severity::Warning
        } else {
            Severity::Info
        },
        statements,
        arithmetic: format!(
            "close [{:.4}, {:.4}] - (open [{:.4}, {:.4}] + inflow - outflow{}) = [{:.4}, {:.4}] (0 not contained)",
            close.lo,
            close.hi,
            open.lo,
            open.hi,
            if has_reval {
                " + reval"
            } else {
                " (no reval term; check FX/revaluation)"
            },
            residual.lo,
            residual.hi
        ),
        residual: Some(residual),
    })
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct SimpsonSubgroup {
    pub name: String,
    pub share_t0: f64,
    pub rate_t0: f64,
    pub share_t1: f64,
    pub rate_t1: f64,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct SimpsonResult {
    pub total_delta: f64,
    pub rate_effect: f64,
    pub mix_effect: f64,
    pub residual: f64,
    pub reversal: bool,
}

/// Exact midpoint Simpson mix-shift decomposition:
/// `Delta = sum(w_bar_i * delta_r_i) + sum(r_bar_i * delta_w_i)`, residual = 0 up to FP rounding.
pub fn audit_simpson_mix_shift(groups: &[SimpsonSubgroup]) -> Result<SimpsonResult, String> {
    if groups.is_empty() {
        return Err("at least one subgroup required".into());
    }
    let w0_sum: f64 = groups.iter().map(|g| g.share_t0).sum();
    let w1_sum: f64 = groups.iter().map(|g| g.share_t1).sum();
    if (w0_sum - 1.0).abs() > 1e-4 || (w1_sum - 1.0).abs() > 1e-4 {
        return Err(format!(
            "subgroup shares must sum to 1.0 (got t0={w0_sum:.4}, t1={w1_sum:.4})"
        ));
    }
    let agg0: f64 = groups.iter().map(|g| g.share_t0 * g.rate_t0).sum();
    let agg1: f64 = groups.iter().map(|g| g.share_t1 * g.rate_t1).sum();
    let total_delta = agg1 - agg0;
    let mut rate_effect = 0.0;
    let mut mix_effect = 0.0;
    for g in groups {
        let w_bar = 0.5 * (g.share_t0 + g.share_t1);
        let r_bar = 0.5 * (g.rate_t0 + g.rate_t1);
        rate_effect += w_bar * (g.rate_t1 - g.rate_t0);
        mix_effect += r_bar * (g.share_t1 - g.share_t0);
    }
    let residual = total_delta - (rate_effect + mix_effect);
    let all_pos = groups.iter().all(|g| g.rate_t1 > g.rate_t0);
    let all_neg = groups.iter().all(|g| g.rate_t1 < g.rate_t0);
    let reversal = (all_pos && total_delta < 0.0) || (all_neg && total_delta > 0.0);
    Ok(SimpsonResult {
        total_delta,
        rate_effect,
        mix_effect,
        residual,
        reversal,
    })
}

/// Run scale, double-deduction, surrogate-leap, intensive-sum, and scale-bridge audits on a vault.
pub fn audit_vault(s: &State, scope: Option<&InquiryId>) -> Vec<AuditFinding> {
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

    // 1. Check `Measurement` net_of double-deductions & unweighted intensive sums & flow window mismatches
    let mut by_entity_metric: BTreeMap<(EntityId, String), Vec<&Measurement>> = BTreeMap::new();
    for m in s.measurements.values() {
        if !in_scope(&m.statement) {
            continue;
        }
        by_entity_metric
            .entry((root(&m.entity), m.metric.to_ascii_lowercase()))
            .or_default()
            .push(m);
        if let QuantityKind::Intensive { weight: None, .. } = &m.kind
            && let Some(st) = s.statements.get(&m.statement)
            && (st.text.to_ascii_lowercase().contains("average of")
                || st.text.contains("단순 평균")
                || st.text.contains("합산"))
        {
            out.push(AuditFinding {
                code: AuditCode::IntensiveSummed,
                level: Severity::Warning,
                statements: vec![m.statement.clone()],
                arithmetic: format!(
                    "Intensive metric '{}' ({}) combined without explicit weight measurement",
                    m.metric,
                    causal::name(s, &m.entity)
                ),
                residual: None,
            });
        }
    }

    for ((ent, metric), list) in &by_entity_metric {
        // Check flow window mismatches on same entity + metric
        let flows: Vec<(&Measurement, Option<&PartialDate>, Option<&PartialDate>)> = list
            .iter()
            .filter_map(|m| match &m.kind {
                QuantityKind::Flow { from, to } => Some((*m, from.as_ref(), to.as_ref())),
                _ => None,
            })
            .collect();
        for i in 0..flows.len() {
            for j in (i + 1)..flows.len() {
                if let (Some(f0), Some(t0), Some(f1), Some(t1)) =
                    (flows[i].1, flows[i].2, flows[j].1, flows[j].2)
                    && let (Some(a0), Some(a1), Some(b0), Some(b1)) = (
                        f0.to_start_ts(),
                        t0.to_end_ts(),
                        f1.to_start_ts(),
                        t1.to_end_ts(),
                    )
                {
                    let d0 = a1.0.saturating_sub(a0.0);
                    let d1 = b1.0.saturating_sub(b0.0);
                    let ratio = (d0.max(d1) as f64) / (d0.min(d1).max(1) as f64);
                    if ratio > 1.5 {
                        out.push(AuditFinding {
                            code: AuditCode::FlowWindowMismatch,
                            level: Severity::Warning,
                            statements: vec![flows[i].0.statement.clone(), flows[j].0.statement.clone()],
                            arithmetic: format!(
                                "{} '{}' compares different flow windows ({}..{} vs {}..{}) — normalize or annualize first",
                                causal::name(s, ent),
                                metric,
                                f0.0,
                                t0.0,
                                f1.0,
                                t1.0
                            ),
                            residual: None,
                        });
                    }
                }
            }
        }
    }

    // 2. Check Formula double-deduction against `Measurement.net_of`
    for m in s.measurements.values() {
        if !in_scope(&m.statement) || m.net_of.is_empty() {
            continue;
        }
        let m_norm = m.metric.to_ascii_lowercase();
        for f in s.formulas.values() {
            let expr_l = f.expr.to_ascii_lowercase();
            if expr_l.contains(&m_norm)
                && m.net_of
                    .iter()
                    .any(|d| expr_l.contains(&d.to_ascii_lowercase()))
            {
                out.push(AuditFinding {
                    code: AuditCode::DoubleDeduction,
                    level: Severity::Warning,
                    statements: vec![m.statement.clone()],
                    arithmetic: format!(
                        "Formula '{}' references '{}' together with already-deducted {:?}",
                        f.expr, m.metric, m.net_of
                    ),
                    residual: None,
                });
            }
        }
    }

    // 3. Scale-bridge audit: causal link crossing Micro <-> Macro without PartOf bridge
    let mut part_of_edges: BTreeSet<(EntityId, EntityId)> = BTreeSet::new();
    for l in s.links.values() {
        if l.family == LinkFamily::PartOf && in_scope(&l.statement) {
            let (a, b) = (root(&l.src), root(&l.dst));
            part_of_edges.insert((a.clone(), b.clone()));
            part_of_edges.insert((b, a));
        }
    }
    for l in s.links.values() {
        if !in_scope(&l.statement) || l.family != LinkFamily::Causes {
            continue;
        }
        let (a, b) = (root(&l.src), root(&l.dst));
        if let (Some(&sa), Some(&sb)) = (s.scales.get(&a), s.scales.get(&b))
            && sa != sb
            && !part_of_edges.contains(&(a.clone(), b.clone()))
        {
            out.push(AuditFinding {
                code: AuditCode::ScaleBridgeMissing,
                level: Severity::Info,
                statements: vec![l.statement.clone()],
                arithmetic: format!(
                    "Causal link {} ({:?}) -> {} ({:?}) crosses scale strata without PartOf/weighted aggregation bridge",
                    causal::name(s, &a),
                    sa,
                    causal::name(s, &b),
                    sb
                ),
                residual: None,
            });
        }
    }

    out
}

// ───────────────────────── Explicit Engineering Laws (`onto sim law`) ─────────────────────────

#[derive(Debug, Clone, serde::Serialize)]
pub struct LawResult {
    pub law: &'static str,
    pub value: f64,
    pub unit: String,
    pub details: String,
    pub assumptions: &'static str,
}

/// Little's Law: `L = lambda * W`.
pub fn law_little(lambda_per_sec: f64, latency_sec: f64) -> Result<LawResult, String> {
    if !lambda_per_sec.is_finite()
        || !latency_sec.is_finite()
        || lambda_per_sec < 0.0
        || latency_sec < 0.0
    {
        return Err("lambda and W must be finite non-negative numbers".into());
    }
    let l = lambda_per_sec * latency_sec;
    Ok(LawResult {
        law: "little",
        value: l,
        unit: "in_flight_items".into(),
        details: format!("L = {lambda_per_sec} * {latency_sec} = {l:.4}"),
        assumptions: "Requires steady-state system with identical arrival/departure boundary and measurement window.",
    })
}

/// Gunther's Universal Scalability Law: `X(N) = lambda * N / (1 + alpha*(N-1) + beta*N*(N-1))`.
pub fn law_usl(lambda1: f64, alpha: f64, beta: f64, n: f64) -> Result<LawResult, String> {
    if ![lambda1, alpha, beta, n].iter().all(|v| v.is_finite())
        || lambda1 <= 0.0
        || !(0.0..1.0).contains(&alpha)
        || beta < 0.0
        || n < 1.0
    {
        return Err("requires lambda1 > 0, 0 <= alpha < 1, beta >= 0, n >= 1".into());
    }
    let denom = 1.0 + alpha * (n - 1.0) + beta * n * (n - 1.0);
    let x = lambda1 * n / denom;
    let peak = if beta > 0.0 {
        format!("retrograde peak N* = {:.2}", ((1.0 - alpha) / beta).sqrt())
    } else {
        "beta = 0 (no finite retrograde peak; Amdahl asymptote)".into()
    };
    Ok(LawResult {
        law: "usl",
        value: x,
        unit: "throughput".into(),
        details: format!("X({n}) = {x:.4} ({peak})"),
        assumptions: "Assumes constant contention (alpha) and coherency penalty (beta) across concurrency N.",
    })
}

/// Dean & Barroso Tail-at-Scale fan-out probability: `P_tail = 1 - (1 - p)^n`.
pub fn law_fanout_tail(p_tail: f64, fanout_n: u32) -> Result<LawResult, String> {
    if !p_tail.is_finite() || !(0.0..=1.0).contains(&p_tail) || fanout_n == 0 {
        return Err("requires 0 <= p <= 1 and fanout_n >= 1".into());
    }
    let prob = 1.0 - (1.0 - p_tail).powf(f64::from(fanout_n));
    Ok(LawResult {
        law: "fanout_tail",
        value: prob,
        unit: "probability".into(),
        details: format!(
            "1 - (1 - {p_tail})^{fanout_n} = {:.4} ({:.2}%)",
            prob,
            prob * 100.0
        ),
        assumptions: "Assumes independent leaf latencies; shared downstream bottlenecks can amplify or correlate tail latency.",
    })
}

// ───────────────────────── Zero-Key Local Folder Audit (`onto audit <path>`) ─────────────────────────

#[derive(Debug, Clone, serde::Serialize)]
pub struct LocalMeasureRow {
    pub file: String,
    pub line_no: usize,
    pub raw: String,
    pub value: f64,
    pub unit: String,
    pub kind_hint: &'static str,
    pub context: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct LocalUnitSpread {
    pub unit: String,
    pub distinct_files: usize,
    pub count: usize,
    pub min_value: f64,
    pub max_value: f64,
    pub ratio: f64,
    pub samples: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct LocalFolderAudit {
    pub root: String,
    pub files_scanned: usize,
    pub total_measures: usize,
    pub duplicate_content_groups: Vec<Vec<String>>,
    pub unit_spreads: Vec<LocalUnitSpread>,
    pub measures: Vec<LocalMeasureRow>,
    pub fill_note: String,
}

fn infer_kind_hint(line: &str, unit: &str) -> &'static str {
    let l = line.to_ascii_lowercase();
    if unit == "%" || unit == "%p" || unit == "bps" || unit.contains('/') {
        "intensive_or_rate"
    } else if l.contains("as of")
        || l.contains("balance")
        || l.contains("inventory")
        || l.contains("stock")
        || l.contains("잔액")
        || l.contains("잔고")
        || l.contains("시점")
        || l.contains("보유")
    {
        "stock"
    } else if l.contains("annual")
        || l.contains("quarter")
        || l.contains("per year")
        || l.contains("monthly")
        || l.contains("fy2")
        || l.contains("9m")
        || l.contains("연간")
        || l.contains("분기")
        || l.contains("월간")
        || l.contains("기간")
    {
        "flow"
    } else {
        "unclassified"
    }
}

/// Deterministic zero-API-key audit of any local directory of `.txt`/`.md`/`.csv` files (Fable Risk 2 fix).
pub fn audit_local_files(dir: &Path) -> Result<LocalFolderAudit, String> {
    if !dir.exists() {
        return Err(format!("path does not exist: {}", dir.display()));
    }
    let mut files = Vec::new();
    if dir.is_file() {
        files.push(dir.to_path_buf());
    } else {
        let mut stack = vec![dir.to_path_buf()];
        while let Some(d) = stack.pop() {
            let rd = std::fs::read_dir(&d).map_err(|e| e.to_string())?;
            for entry in rd.flatten() {
                if entry.file_type().is_ok_and(|t| t.is_symlink()) {
                    continue;
                }
                let p = entry.path();
                if p.is_dir() {
                    if !p
                        .file_name()
                        .is_some_and(|n| n.to_string_lossy().starts_with('.'))
                    {
                        stack.push(p);
                    }
                } else if p.extension().and_then(|e| e.to_str()).is_some_and(|ext| {
                    matches!(
                        ext.to_ascii_lowercase().as_str(),
                        "txt" | "md" | "csv" | "tsv"
                    )
                }) {
                    files.push(p);
                }
            }
        }
    }
    files.sort();
    let mut hashes: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut measures = Vec::new();
    let mut by_unit: BTreeMap<String, Vec<(String, f64, String)>> = BTreeMap::new();

    for f in &files {
        let Ok(raw) = std::fs::read_to_string(f) else {
            continue;
        };
        let label = f
            .strip_prefix(dir)
            .ok()
            .filter(|rel| !rel.as_os_str().is_empty())
            .map(|rel| rel.to_string_lossy().replace('\\', "/"))
            .or_else(|| f.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_else(|| f.display().to_string());
        let sha = crate::store::sha256_hex(raw.as_bytes());
        hashes.entry(sha).or_default().push(label.clone());

        for (idx, line) in raw.lines().enumerate() {
            for m in units::extract_measures_spanned(line) {
                let ctx: String = line.trim().chars().take(120).collect();
                by_unit.entry(m.unit.clone()).or_default().push((
                    label.clone(),
                    m.value,
                    format!("{}:L{} {}", label, idx + 1, m.raw),
                ));
                measures.push(LocalMeasureRow {
                    file: label.clone(),
                    line_no: idx + 1,
                    raw: m.raw,
                    value: m.value,
                    unit: m.unit.clone(),
                    kind_hint: infer_kind_hint(line, &m.unit),
                    context: ctx,
                });
            }
        }
    }

    let duplicate_content_groups: Vec<Vec<String>> =
        hashes.into_values().filter(|g| g.len() > 1).collect();
    let mut unit_spreads = Vec::new();
    for (unit, rows) in by_unit {
        let files_set: BTreeSet<&str> = rows.iter().map(|(f, _, _)| f.as_str()).collect();
        let min_v = rows
            .iter()
            .map(|(_, v, _)| *v)
            .fold(f64::INFINITY, f64::min);
        let max_v = rows
            .iter()
            .map(|(_, v, _)| *v)
            .fold(f64::NEG_INFINITY, f64::max);
        let ratio = if min_v.abs() > 1e-9 {
            max_v.abs() / min_v.abs()
        } else {
            0.0
        };
        unit_spreads.push(LocalUnitSpread {
            unit,
            distinct_files: files_set.len(),
            count: rows.len(),
            min_value: min_v,
            max_value: max_v,
            ratio,
            samples: rows.into_iter().take(6).map(|(_, _, s)| s).collect(),
        });
    }
    unit_spreads.sort_by(|a, b| b.count.cmp(&a.count).then(a.unit.cmp(&b.unit)));

    let classified = measures
        .iter()
        .filter(|m| m.kind_hint != "unclassified")
        .count();
    let fill_note = format!(
        "Zero-key deterministic scan: {} files, {} normalized measures ({}/{} stock/flow/rate hinted); causal signs=0% (add LLM extraction or CLI links for signed causal graph).",
        files.len(),
        measures.len(),
        classified,
        measures.len()
    );

    Ok(LocalFolderAudit {
        root: dir.display().to_string(),
        files_scanned: files.len(),
        total_measures: measures.len(),
        duplicate_content_groups,
        unit_spreads,
        measures,
        fill_note,
    })
}
