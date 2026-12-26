//! Domain-agnostic 6-axis epistemic integrity & calibration verifier.
//!
//! Axes: provenance, diversity, temporal, uncertainty, contestation, calibration.
//! All derived, never mutates state; zero domain bias.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::model::{
    Actor, Basis, CellValue, Derived, Direction, InquiryId, ItemId, ItemState, LinkFamily,
    Modality, RankRange, Standing, State, Statement, StatementId, Ts, VerdictTarget,
};
use crate::score::rank;
use crate::state::{canonical_entities, derive};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Warning,
    Critical,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VerifyIssue {
    pub axis: String,
    pub severity: Severity,
    pub code: String,
    pub target: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProvenanceSummary {
    pub total_statements: usize,
    pub span_covered: usize,
    pub soundness_entails: usize,
    pub soundness_partial: usize,
    pub soundness_not_entailed: usize,
    pub unchecked_covered: usize,
    pub agent_text_only: usize,
    pub laundering_overlaps: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DiversitySummary {
    pub distinct_sources: usize,
    pub distinct_hosts: usize,
    pub single_source_clusters: usize,
    pub ungrounded_cycles: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemporalSummary {
    pub causal_links_checked: usize,
    pub hindsight_violations: usize,
    pub model_backdate_clamped: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UncertaintySummary {
    pub unknown_cells: usize,
    pub total_cells: usize,
    pub search_runs: usize,
    pub empty_search_runs: usize,
    pub forecasts_or_opinions: usize,
    pub top_voi_unknowns: Vec<VoiHint>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoiHint {
    pub inquiry: InquiryId,
    pub option: ItemId,
    pub criterion: ItemId,
    pub max_rank_swing: usize,
    pub score_width_impact: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContestationSummary {
    pub supported: usize,
    pub contested: usize,
    pub unsupported: usize,
    pub retracted: usize,
    pub premature_choices: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CalibrationBucket {
    pub key: String,
    pub hits: usize,
    pub misses: usize,
    pub partials: usize,
    pub pending_or_other: usize,
    pub accuracy: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CalibrationSummary {
    pub total_verdicts: usize,
    pub by_actor: Vec<CalibrationBucket>,
    pub by_basis: Vec<CalibrationBucket>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VerificationReport {
    pub scope_inquiry: Option<InquiryId>,
    pub provenance: ProvenanceSummary,
    pub diversity: DiversitySummary,
    pub temporal: TemporalSummary,
    pub uncertainty: UncertaintySummary,
    pub contestation: ContestationSummary,
    pub calibration: CalibrationSummary,
    pub issues: Vec<VerifyIssue>,
}

fn issue(
    issues: &mut Vec<VerifyIssue>,
    axis: &str,
    severity: Severity,
    code: &str,
    target: impl Into<String>,
    message: impl Into<String>,
) {
    issues.push(VerifyIssue {
        axis: axis.to_string(),
        severity,
        code: code.to_string(),
        target: target.into(),
        message: message.into(),
    });
}

/// Normalized host: `http(s)://host/...` -> `host`; local `file:`/`note:`/`agent-text:` URIs
/// keep their full trimmed URI so unrelated local files on the same drive never collapse to one host.
pub fn normalized_host(uri: &str) -> String {
    let u = uri.trim();
    if let Some(rest) = u
        .strip_prefix("https://")
        .or_else(|| u.strip_prefix("http://"))
    {
        let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
        let host = authority.rsplit('@').next().unwrap_or(authority);
        let host = host.split(':').next().unwrap_or(host);
        return host.trim().to_ascii_lowercase();
    }
    u.to_ascii_lowercase()
}

/// Latest check outcome recorded for a statement, if any.
fn latest_check(state: &State, id: &StatementId) -> Option<crate::model::CheckOutcome> {
    crate::state::latest_check(state, id)
}

fn actor_label(a: &Actor) -> String {
    match a {
        Actor::Human => "human".to_string(),
        Actor::Engine => "engine".to_string(),
        Actor::Model { id } => format!("model:{id}"),
        Actor::Agent { name } => format!("agent:{name}"),
    }
}

fn classify_outcome(outcome: Option<&str>) -> u8 {
    // 0 = pending/other, 1 = hit, 2 = miss, 3 = partial
    let Some(s) = outcome else { return 0 };
    match s.trim().to_ascii_lowercase().as_str() {
        "correct" | "true" | "confirmed" | "hit" => 1,
        "wrong" | "false" | "refuted" | "miss" => 2,
        "partial" => 3,
        _ => 0,
    }
}

fn finish_bucket(key: String, b: &mut [usize; 4]) -> CalibrationBucket {
    let hits = b[1];
    let misses = b[2];
    let total = hits + misses;
    CalibrationBucket {
        key,
        hits,
        misses,
        partials: b[3],
        pending_or_other: b[0],
        accuracy: if total > 0 {
            Some(hits as f64 / total as f64)
        } else {
            None
        },
    }
}

fn valid_range(s: &Statement) -> bool {
    match (&s.valid_from, &s.valid_to) {
        (Some(from), Some(to)) => match (from.to_end_ts(), to.to_end_ts()) {
            (Some(f), Some(t)) => f.0 <= t.0,
            _ => true,
        },
        _ => true,
    }
}

fn scoped_statement_ids(state: &State, scope: Option<&InquiryId>) -> BTreeSet<StatementId> {
    match scope {
        None => state.statements.keys().cloned().collect(),
        Some(inq) => {
            let mut set: BTreeSet<StatementId> = state
                .inquiry_statements
                .get(inq)
                .map(|s| s.iter().cloned().collect())
                .unwrap_or_default();
            for it in state.items.values().filter(|i| &i.inquiry == inq) {
                for s in &it.statements {
                    set.insert(s.clone());
                }
            }
            set.retain(|id| state.statements.contains_key(id));
            set
        }
    }
}

fn scoped_inquiries(state: &State, scope: Option<&InquiryId>) -> Vec<InquiryId> {
    match scope {
        Some(inq) => vec![inq.clone()],
        None => state.inquiries.keys().cloned().collect(),
    }
}

fn basis_key(b: Basis) -> String {
    match b {
        Basis::Reported => "reported".to_string(),
        Basis::Inference => "inference".to_string(),
        Basis::Assumption => "assumption".to_string(),
        Basis::Hypothesis => "hypothesis".to_string(),
    }
}

/// Verifies epistemic integrity across the state, optionally scoped to one inquiry.
pub fn verify(state: &State, scope: Option<&InquiryId>) -> VerificationReport {
    let stmt_ids = scoped_statement_ids(state, scope);
    let derived: BTreeMap<StatementId, Derived> = derive(state);
    let inquiries = scoped_inquiries(state, scope);
    let mut issues: Vec<VerifyIssue> = Vec::new();

    // ── Axis 1: Provenance — coverage vs soundness ──
    let mut prov = ProvenanceSummary {
        total_statements: stmt_ids.len(),
        span_covered: 0,
        soundness_entails: 0,
        soundness_partial: 0,
        soundness_not_entailed: 0,
        unchecked_covered: 0,
        agent_text_only: 0,
        laundering_overlaps: 0,
    };

    // Collect normalized agent/auto-block prose corpus to detect copy-paste provenance laundering.
    let mut non_evidence_corpus: Vec<String> = state
        .prose
        .values()
        .map(|p| normalize_overlap_text(&p.markdown))
        .filter(|s| s.chars().count() >= 40)
        .collect();
    non_evidence_corpus.extend(
        state
            .inquiry_lens
            .values()
            .map(|l| normalize_overlap_text(&l.prompt_hint)),
    );
    for q in state.inquiries.values() {
        if !state.inquiry_lens.contains_key(&q.id) {
            let hint = crate::lens::for_inquiry(state, &q.id).prompt_hint;
            non_evidence_corpus.push(normalize_overlap_text(&hint));
        }
    }
    non_evidence_corpus.sort();
    non_evidence_corpus.dedup();
    for st in state.statements.values() {
        let is_agent_origin = st.evidence.iter().any(|ev| {
            state
                .sources
                .get(&ev.source)
                .is_some_and(|src| !src.origin.can_be_evidence())
        });
        if is_agent_origin {
            let norm = normalize_overlap_text(&st.text);
            if norm.chars().count() >= 40 {
                non_evidence_corpus.push(norm);
            }
        }
    }

    let mut supporting_sources: BTreeSet<crate::model::SourceId> = BTreeSet::new();
    let mut supporting_hosts: BTreeSet<String> = BTreeSet::new();

    for sid in &stmt_ids {
        let Some(st) = state.statements.get(sid) else {
            continue;
        };
        let mut real_evidence = false;
        let mut agent_only = false;
        for ev in &st.evidence {
            if let Some(src) = state.sources.get(&ev.source) {
                if src.origin.can_be_evidence() {
                    real_evidence = true;
                } else {
                    agent_only = true;
                }
            }
        }
        if real_evidence && !agent_only {
            prov.span_covered += 1;
        }
        if agent_only {
            prov.agent_text_only += 1;
            issue(
                &mut issues,
                "provenance",
                Severity::Critical,
                "SELF_CERTIFICATION_ATTEMPT",
                sid.to_string(),
                "statement evidence cites agent-authored text; not independent evidence",
            );
        }
        if let Some(outcome) = latest_check(state, sid) {
            match outcome {
                crate::model::CheckOutcome::Entails => prov.soundness_entails += 1,
                crate::model::CheckOutcome::Partial => prov.soundness_partial += 1,
                crate::model::CheckOutcome::NotEntailed => prov.soundness_not_entailed += 1,
            }
        } else if real_evidence {
            prov.unchecked_covered += 1;
            issue(
                &mut issues,
                "provenance",
                Severity::Info,
                "UNCHECKED_COVERAGE",
                sid.to_string(),
                "evidence span present but no entailment check recorded",
            );
        }
        if real_evidence {
            if !non_evidence_corpus.is_empty() {
                let claim_norm = normalize_overlap_text(&st.text);
                let quote_norms: Vec<String> = st
                    .evidence
                    .iter()
                    .map(|e| normalize_overlap_text(&e.quote))
                    .collect();
                let overlapped = non_evidence_corpus.iter().any(|corpus| {
                    shares_substantial_substring(&claim_norm, corpus, 40)
                        || quote_norms
                            .iter()
                            .any(|q| shares_substantial_substring(q, corpus, 40))
                });
                if overlapped {
                    prov.laundering_overlaps += 1;
                    issue(
                        &mut issues,
                        "provenance",
                        Severity::Warning,
                        "PROVENANCE_LAUNDERING_OVERLAP",
                        sid.to_string(),
                        "evidence overlaps >=40 chars with generated prose, lens instructions or agent text",
                    );
                }
            }
            for ev in &st.evidence {
                if let Some(src) = state.sources.get(&ev.source)
                    && src.origin.can_be_evidence()
                {
                    supporting_sources.insert(ev.source.clone());
                    supporting_hosts.insert(normalized_host(&src.uri));
                }
            }
        }
    }

    // ── Axis 2: Diversity / independence ──
    let mut div = DiversitySummary {
        distinct_sources: supporting_sources.len(),
        distinct_hosts: supporting_hosts.len(),
        single_source_clusters: 0,
        ungrounded_cycles: 0,
    };

    for sid in &stmt_ids {
        let Some(st) = state.statements.get(sid) else {
            continue;
        };
        if st.support_sets.is_empty() {
            continue;
        }
        let retracted = state.retractions.get(sid).is_some_and(|v| !v.is_empty());
        if retracted {
            continue;
        }
        let ungrounded = derived.get(sid).and_then(|d| d.knowable_strict).is_none();
        if ungrounded {
            div.ungrounded_cycles += 1;
            issue(
                &mut issues,
                "diversity",
                Severity::Critical,
                "UNGROUNDED_CYCLE",
                sid.to_string(),
                "support_sets exist but no strict knowable time resolves (cycle or missing premises)",
            );
        }
    }

    // Single-source echo per inquiry: >= 3 supported statements backed by <= 1 host/source.
    for inq in &inquiries {
        let mut inq_stmt_ids: BTreeSet<StatementId> = state
            .inquiry_statements
            .get(inq)
            .map(|s| s.iter().cloned().collect())
            .unwrap_or_default();
        for it in state.items.values().filter(|i| &i.inquiry == inq) {
            for s in &it.statements {
                inq_stmt_ids.insert(s.clone());
            }
        }
        let mut supported = 0usize;
        let mut hosts: BTreeSet<String> = BTreeSet::new();
        let mut sources: BTreeSet<crate::model::SourceId> = BTreeSet::new();
        for sid in &inq_stmt_ids {
            let Some(d) = derived.get(sid) else { continue };
            if d.standing != Standing::Supported {
                continue;
            }
            supported += 1;
            if let Some(st) = state.statements.get(sid) {
                for ev in &st.evidence {
                    if let Some(src) = state.sources.get(&ev.source)
                        && src.origin.can_be_evidence()
                    {
                        hosts.insert(normalized_host(&src.uri));
                        sources.insert(ev.source.clone());
                    }
                }
            }
        }
        if supported >= 3 && (hosts.len() <= 1 || sources.len() <= 1) {
            div.single_source_clusters += 1;
            issue(
                &mut issues,
                "diversity",
                Severity::Warning,
                "SINGLE_SOURCE_ECHO",
                inq.to_string(),
                format!(
                    "{supported} supported statements rely on {} host(s) / {} source(s)",
                    hosts.len(),
                    sources.len()
                ),
            );
        }
    }

    // Identity clashes.
    let (_canonical, clashes) = canonical_entities(state);
    for clash in &clashes {
        issue(
            &mut issues,
            "diversity",
            Severity::Critical,
            "IDENTITY_CLASH",
            "identity",
            format!("{clash:?}"),
        );
    }

    // ── Axis 3: Temporal causality hygiene ──
    let mut temp = TemporalSummary {
        causal_links_checked: 0,
        hindsight_violations: 0,
        model_backdate_clamped: 0,
    };

    // invalid validity windows
    for sid in &stmt_ids {
        if let Some(st) = state.statements.get(sid)
            && !valid_range(st)
        {
            temp.hindsight_violations += 1;
            issue(
                &mut issues,
                "temporal",
                Severity::Warning,
                "TEMPORAL_ORDER_INVERSION",
                sid.to_string(),
                "statement valid_from is after valid_to",
            );
        }
    }

    // earliest loose knowable per entity through attached statements
    let mut entity_earliest: BTreeMap<crate::model::EntityId, Ts> = BTreeMap::new();
    for link in state.links.values() {
        let Some(st) = state.statements.get(&link.statement) else {
            continue;
        };
        if let Some(d) = derived.get(&link.statement)
            && let Some(loose) = d.knowable_loose
        {
            for ent in [&link.src, &link.dst] {
                entity_earliest
                    .entry(ent.clone())
                    .and_modify(|e| {
                        if loose < *e {
                            *e = loose;
                        }
                    })
                    .or_insert(loose);
            }
        }
        let _ = st;
    }

    for link in state.links.values() {
        if !matches!(link.family, LinkFamily::Causes | LinkFamily::Precedes) {
            continue;
        }
        if let Some(sc) = scope {
            let visible = state
                .inquiry_statements
                .get(sc)
                .is_some_and(|s| s.contains(&link.statement))
                || state.statements.get(&link.statement).is_some_and(|_| {
                    state
                        .items
                        .values()
                        .any(|it| &it.inquiry == sc && it.statements.contains(&link.statement))
                });
            if !visible {
                continue;
            }
        }
        temp.causal_links_checked += 1;
        if let (Some(src_t), Some(dst_t)) = (
            entity_earliest.get(&link.src),
            entity_earliest.get(&link.dst),
        ) {
            // For Causes/Precedes, src should not be known strictly after dst.
            if src_t > dst_t {
                temp.hindsight_violations += 1;
                issue(
                    &mut issues,
                    "temporal",
                    Severity::Warning,
                    "TEMPORAL_ORDER_INVERSION",
                    link.id.to_string(),
                    "causal/precedence source becomes knowable after destination",
                );
            }
        }
    }

    // model back-date clamping
    for sid in &stmt_ids {
        let Some(st) = state.statements.get(sid) else {
            continue;
        };
        if st.basis == Basis::Reported {
            continue;
        }
        let is_model = matches!(state.statement_actors.get(sid), Some(Actor::Model { .. }));
        if !is_model {
            continue;
        }
        let recorded = state.statement_recorded_at.get(sid).copied();
        let premise_earlier = st.support_sets.iter().flatten().any(|p| {
            derived
                .get(p)
                .and_then(|d| d.knowable_strict)
                .zip(recorded)
                .is_some_and(|(k, r)| k < r)
        });
        if premise_earlier {
            temp.model_backdate_clamped += 1;
        }
    }

    // ── Axis 4: Uncertainty & VOI ──
    let mut unc = UncertaintySummary {
        unknown_cells: 0,
        total_cells: 0,
        search_runs: 0,
        empty_search_runs: 0,
        forecasts_or_opinions: 0,
        top_voi_unknowns: Vec::new(),
    };

    for sid in &stmt_ids {
        if let Some(st) = state.statements.get(sid)
            && matches!(
                st.modality,
                Modality::Forecast | Modality::Opinion | Modality::Unclear
            )
        {
            unc.forecasts_or_opinions += 1;
        }
    }

    for (_, run) in &state.searches {
        if let Some(sc) = scope
            && run.inquiry.as_ref() != Some(sc)
        {
            continue;
        }
        unc.search_runs += 1;
        if run.hits == 0 {
            unc.empty_search_runs += 1;
        }
    }

    unc.total_cells = state.cells.len();

    let mut voi: Vec<VoiHint> = Vec::new();

    for inq in &inquiries {
        let inq_items: Vec<&crate::model::Item> =
            state.items.values().filter(|i| &i.inquiry == inq).collect();
        let has_items = !inq_items.is_empty();
        let has_stmts = state
            .inquiry_statements
            .get(inq)
            .is_some_and(|s| !s.is_empty())
            || inq_items.iter().any(|i| !i.statements.is_empty());
        if (has_items || has_stmts) && unc.search_runs == 0 {
            issue(
                &mut issues,
                "uncertainty",
                Severity::Info,
                "NO_SEARCH_RUN_LOGGED",
                inq.to_string(),
                "inquiry has content but no search run was recorded",
            );
        }

        let options: Vec<ItemId> = inq_items
            .iter()
            .filter(|i| {
                i.slot == "option" && state.item_states.get(&i.id) != Some(&ItemState::Dropped)
            })
            .map(|i| i.id.clone())
            .collect();
        let criteria: Vec<ItemId> = state
            .criteria
            .keys()
            .filter(|c| state.items.get(*c).is_some_and(|it| &it.inquiry == inq))
            .cloned()
            .collect();

        // total weight for width impact
        let total_weight: f64 = criteria
            .iter()
            .filter_map(|c| state.criteria.get(c))
            .map(|c| c.weight.abs())
            .sum();

        let base_ranges: Vec<RankRange> = rank(state, inq, &[]);
        let base_map: BTreeMap<ItemId, &RankRange> =
            base_ranges.iter().map(|r| (r.option.clone(), r)).collect();

        for opt in &options {
            for crit in &criteria {
                let cell = state.cells.get(&(opt.clone(), crit.clone()));
                let is_unknown_or_missing = match cell {
                    Some(c) => matches!(c.value, CellValue::Unknown),
                    None => true,
                };
                if !is_unknown_or_missing {
                    continue;
                }
                if cell.is_some() {
                    unc.unknown_cells += 1;
                }
                let Some(criterion_value) = state.criteria.get(crit) else {
                    continue;
                };
                // Skip hard constraint criteria (AtLeast/AtMost) from numeric VOI ranking swings.
                if !matches!(
                    criterion_value.direction,
                    Direction::HigherBetter | Direction::LowerBetter
                ) || criterion_value.weight <= 0.0
                {
                    continue;
                }

                // Gather observed min/max for this criterion within THIS inquiry's qualified options.
                let mut obs_min = f64::INFINITY;
                let mut obs_max = f64::NEG_INFINITY;
                let mut is_rating_crit = false;
                for o in &options {
                    if let Some(c) = state.cells.get(&(o.clone(), crit.clone())) {
                        match c.value {
                            CellValue::Number { v } => {
                                if v < obs_min {
                                    obs_min = v;
                                }
                                if v > obs_max {
                                    obs_max = v;
                                }
                            }
                            CellValue::Rating { .. } => {
                                is_rating_crit = true;
                            }
                            _ => {}
                        }
                    }
                }

                let use_rating = is_rating_crit && !obs_min.is_finite();
                let (worst, best) = if use_rating {
                    match criterion_value.direction {
                        Direction::HigherBetter => (1.0, 5.0),
                        Direction::LowerBetter => (5.0, 1.0),
                        _ => (0.0, 1.0),
                    }
                } else {
                    match criterion_value.direction {
                        Direction::HigherBetter => {
                            let lo = if obs_min.is_finite() { obs_min } else { 0.0 };
                            let hi = if obs_max.is_finite() { obs_max } else { 1.0 };
                            (lo, hi)
                        }
                        Direction::LowerBetter => {
                            let lo = if obs_min.is_finite() { obs_min } else { 0.0 };
                            let hi = if obs_max.is_finite() { obs_max } else { 1.0 };
                            (hi, lo)
                        }
                        _ => (0.0, 1.0),
                    }
                };

                let opt_worst =
                    override_rank(state, inq, opt, crit, worst, use_rating, &base_map, opt);
                let opt_best =
                    override_rank(state, inq, opt, crit, best, use_rating, &base_map, opt);

                let max_rank_swing = opt_worst.abs_diff(opt_best);
                let score_width_impact = if total_weight > 0.0 {
                    criterion_value.weight.abs() / total_weight
                } else {
                    0.0
                };

                voi.push(VoiHint {
                    inquiry: inq.clone(),
                    option: opt.clone(),
                    criterion: crit.clone(),
                    max_rank_swing,
                    score_width_impact,
                });
            }
        }
    }

    voi.sort_by(|a, b| {
        b.max_rank_swing
            .cmp(&a.max_rank_swing)
            .then_with(|| {
                b.score_width_impact
                    .partial_cmp(&a.score_width_impact)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| a.option.cmp(&b.option))
            .then_with(|| a.criterion.cmp(&b.criterion))
    });
    voi.truncate(5);
    unc.top_voi_unknowns = voi;

    // ── Axis 5: Contestation ──
    let mut cont = ContestationSummary {
        supported: 0,
        contested: 0,
        unsupported: 0,
        retracted: 0,
        premature_choices: 0,
    };
    for sid in &stmt_ids {
        if let Some(d) = derived.get(sid) {
            match d.standing {
                Standing::Supported => cont.supported += 1,
                Standing::Contested => cont.contested += 1,
                Standing::Unsupported => cont.unsupported += 1,
                Standing::Retracted | Standing::Superseded => cont.retracted += 1,
            }
        }
    }

    for inq in &inquiries {
        let ranges = rank(state, inq, &[]);
        let map: BTreeMap<ItemId, &RankRange> =
            ranges.iter().map(|r| (r.option.clone(), r)).collect();
        for (id, state_val) in &state.item_states {
            if *state_val != ItemState::Chosen {
                continue;
            }
            let Some(item) = state.items.get(id) else {
                continue;
            };
            if &item.inquiry != inq || item.slot != "option" {
                continue;
            }
            if let Some(r) = map.get(id)
                && r.worst_rank > 1
            {
                cont.premature_choices += 1;
                issue(
                    &mut issues,
                    "contestation",
                    Severity::Warning,
                    "PREMATURE_CONVERGENCE",
                    id.to_string(),
                    format!(
                        "option marked chosen but worst_rank is {} with overlapping rivals",
                        r.worst_rank
                    ),
                );
            }
        }
    }

    // ── Axis 6: Calibration ──
    let mut by_actor_acc: BTreeMap<String, [usize; 4]> = BTreeMap::new();
    let mut by_basis_acc: BTreeMap<String, [usize; 4]> = BTreeMap::new();
    let mut total_verdicts = 0usize;

    for (_, recorder_actor, verdict) in &state.verdicts {
        total_verdicts += 1;
        let cls = classify_outcome(verdict.outcome.as_deref());
        // Attribute verdict accuracy to the statement's author (not the human recording the verdict!).
        let credited_actor = match &verdict.target {
            VerdictTarget::Statement(sid) => {
                state.statement_actors.get(sid).unwrap_or(recorder_actor)
            }
            VerdictTarget::Item(_) => recorder_actor,
        };
        let alabel = actor_label(credited_actor);
        by_actor_acc.entry(alabel).or_insert([0; 4])[cls as usize] += 1;

        if let VerdictTarget::Statement(sid) = &verdict.target
            && let Some(st) = state.statements.get(sid)
        {
            let bkey = basis_key(st.basis);
            by_basis_acc.entry(bkey).or_insert([0; 4])[cls as usize] += 1;
        }
    }

    let by_actor: Vec<CalibrationBucket> = by_actor_acc
        .into_iter()
        .map(|(k, mut v)| finish_bucket(k, &mut v))
        .collect();
    let by_basis: Vec<CalibrationBucket> = by_basis_acc
        .into_iter()
        .map(|(k, mut v)| finish_bucket(k, &mut v))
        .collect();

    let calibration = CalibrationSummary {
        total_verdicts,
        by_actor,
        by_basis,
    };

    VerificationReport {
        scope_inquiry: scope.cloned(),
        provenance: prov,
        diversity: div,
        temporal: temp,
        uncertainty: unc,
        contestation: cont,
        calibration,
        issues,
    }
}

pub fn overlap(a: &str, b: &str) -> bool {
    shares_substantial_substring(&normalize_overlap_text(a), &normalize_overlap_text(b), 40)
}
fn normalize_overlap_text(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn shares_substantial_substring(a: &str, b: &str, min_chars: usize) -> bool {
    let ac: Vec<char> = a.chars().collect();
    if ac.len() < min_chars || b.chars().count() < min_chars {
        return false;
    }
    if b.contains(a) {
        return true;
    }
    let step = (min_chars / 2).max(1);
    let mut i = 0;
    while i + min_chars <= ac.len() {
        let slice: String = ac[i..i + min_chars].iter().collect();
        if b.contains(&slice) {
            return true;
        }
        i += step;
    }
    false
}

/// Computes the baseline rank of `target` plus post-override rank when the given cell is set to
/// `value`. Returns the resulting rank (1-based) of `target` in the overridden scenario.
#[allow(clippy::too_many_arguments)]
fn override_rank(
    state: &State,
    inq: &InquiryId,
    option: &ItemId,
    criterion: &ItemId,
    value: f64,
    is_rating: bool,
    base_map: &BTreeMap<ItemId, &RankRange>,
    target: &ItemId,
) -> usize {
    // Build a temporary state clone with the overridden cell to reuse rank().
    let mut tmp = state.clone();
    let key = (option.clone(), criterion.clone());
    let statement = tmp.cells.get(&key).and_then(|c| c.statement.clone());
    let cell_val = if is_rating {
        CellValue::Rating {
            v: value.round().clamp(1.0, 5.0) as u8,
        }
    } else {
        CellValue::Number { v: value }
    };
    tmp.cells.insert(
        key,
        crate::model::Cell {
            option: option.clone(),
            criterion: criterion.clone(),
            value: cell_val,
            statement,
        },
    );
    let ranges = rank(&tmp, inq, &[]);
    ranges.iter().find(|r| &r.option == target).map_or_else(
        || base_map.get(target).map_or(1, |r| r.best_rank),
        |r| r.best_rank,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;
    use std::collections::BTreeMap;

    fn empty_state() -> State {
        State::default()
    }

    fn add_source(state: &mut State, id: &str, uri: &str, origin: Origin) {
        state.sources.insert(
            SourceId(id.into()),
            Source {
                id: SourceId(id.into()),
                origin,
                uri: uri.into(),
                title: "t".into(),
                published: None,
                retrieved_at: Ts(1_000),
                raw_sha256: "r".into(),
                text_sha256: "x".into(),
                extractor: "e".into(),
                supersedes: None,
            },
        );
    }

    fn add_evidence_stmt(
        state: &mut State,
        id: &str,
        source: &str,
        support: Vec<Vec<StatementId>>,
    ) {
        state.statements.insert(
            StatementId(id.into()),
            Statement {
                id: StatementId(id.into()),
                basis: Basis::Reported,
                modality: Modality::Asserted,
                text: format!("statement {id}"),
                speaker: None,
                qualifiers: BTreeMap::new(),
                valid_from: None,
                valid_to: None,
                evidence: vec![Evidence {
                    source: SourceId(source.into()),
                    span: Span { start: 0, end: 1 },
                    quote: "q".into(),
                    stance: Stance::Supports,
                }],
                support_sets: support,
            },
        );
    }

    #[test]
    fn unchecked_coverage_is_flagged() {
        let mut state = empty_state();
        add_source(&mut state, "s1", "https://example.org/a", Origin::Web);
        add_evidence_stmt(&mut state, "st1", "s1", vec![]);

        let report = verify(&state, None);
        assert_eq!(report.provenance.span_covered, 1);
        assert_eq!(report.provenance.unchecked_covered, 1);
        assert!(report.issues.iter().any(|i| i.code == "UNCHECKED_COVERAGE"));
    }

    #[test]
    fn agent_text_self_certification_is_critical() {
        let mut state = empty_state();
        add_source(&mut state, "s1", "https://example.org/a", Origin::AgentText);
        add_evidence_stmt(&mut state, "st1", "s1", vec![]);

        let report = verify(&state, None);
        assert_eq!(report.provenance.agent_text_only, 1);
        let issue = report
            .issues
            .iter()
            .find(|i| i.code == "SELF_CERTIFICATION_ATTEMPT")
            .expect("issue exists");
        assert_eq!(issue.severity, Severity::Critical);
    }

    #[test]
    fn circular_support_is_ungrounded() {
        let mut state = empty_state();
        state.statements.insert(
            StatementId("a".into()),
            Statement {
                id: StatementId("a".into()),
                basis: Basis::Inference,
                modality: Modality::Asserted,
                text: "a".into(),
                speaker: None,
                qualifiers: BTreeMap::new(),
                valid_from: None,
                valid_to: None,
                evidence: vec![],
                support_sets: vec![vec![StatementId("b".into())]],
            },
        );
        state.statements.insert(
            StatementId("b".into()),
            Statement {
                id: StatementId("b".into()),
                basis: Basis::Inference,
                modality: Modality::Asserted,
                text: "b".into(),
                speaker: None,
                qualifiers: BTreeMap::new(),
                valid_from: None,
                valid_to: None,
                evidence: vec![],
                support_sets: vec![vec![StatementId("a".into())]],
            },
        );

        let report = verify(&state, None);
        assert!(report.diversity.ungrounded_cycles >= 1);
        assert!(
            report
                .issues
                .iter()
                .any(|i| i.code == "UNGROUNDED_CYCLE" && i.severity == Severity::Critical)
        );
    }

    #[test]
    fn single_source_echo_cluster_flagged() {
        let mut state = empty_state();
        add_source(&mut state, "s1", "https://one.org/x", Origin::Web);
        let inq = InquiryId("inq".into());
        state.inquiries.insert(
            inq.clone(),
            InquiryOpen {
                id: inq.clone(),
                title: "t".into(),
                question: "q".into(),
                lens: "explore".into(),
            },
        );
        for n in 0..3 {
            let sid = StatementId(format!("st{n}"));
            add_evidence_stmt(&mut state, &format!("st{n}"), "s1", vec![]);
            state.checks.insert(
                sid.clone(),
                vec![(Actor::Human, Ts(2_000), CheckOutcome::Entails)],
            );
            state
                .inquiry_statements
                .entry(inq.clone())
                .or_default()
                .insert(sid);
        }

        let report = verify(&state, Some(&inq));
        assert!(report.diversity.single_source_clusters >= 1);
        assert!(report.issues.iter().any(|i| i.code == "SINGLE_SOURCE_ECHO"));
    }

    #[test]
    fn unknown_cell_produces_voi_hint() {
        let mut state = empty_state();
        let inq = InquiryId("inq".into());
        state.inquiries.insert(
            inq.clone(),
            InquiryOpen {
                id: inq.clone(),
                title: "t".into(),
                question: "q".into(),
                lens: "decide".into(),
            },
        );
        let o1 = ItemId("o1".into());
        let o2 = ItemId("o2".into());
        let c1 = ItemId("c1".into());
        for (id, slot) in [(&o1, "option"), (&o2, "option"), (&c1, "criterion")] {
            state.items.insert(
                id.clone(),
                Item {
                    id: id.clone(),
                    inquiry: inq.clone(),
                    slot: slot.into(),
                    text: "x".into(),
                    parent: None,
                    statements: vec![],
                },
            );
        }
        state.criteria.insert(
            c1.clone(),
            Criterion {
                item: c1.clone(),
                weight: 1.0,
                direction: Direction::HigherBetter,
                unit: None,
            },
        );
        state.cells.insert(
            (o1.clone(), c1.clone()),
            Cell {
                option: o1.clone(),
                criterion: c1.clone(),
                value: CellValue::Number { v: 5.0 },
                statement: None,
            },
        );
        // o2 unknown

        let report = verify(&state, Some(&inq));
        assert!(!report.uncertainty.top_voi_unknowns.is_empty());
        let hint = &report.uncertainty.top_voi_unknowns[0];
        assert_eq!(hint.option, o2);
        assert_eq!(hint.criterion, c1);
    }

    #[test]
    fn premature_convergence_flagged() {
        let mut state = empty_state();
        let inq = InquiryId("inq".into());
        state.inquiries.insert(
            inq.clone(),
            InquiryOpen {
                id: inq.clone(),
                title: "t".into(),
                question: "q".into(),
                lens: "decide".into(),
            },
        );
        let o1 = ItemId("o1".into());
        let o2 = ItemId("o2".into());
        let c1 = ItemId("c1".into());
        for (id, slot) in [(&o1, "option"), (&o2, "option"), (&c1, "criterion")] {
            state.items.insert(
                id.clone(),
                Item {
                    id: id.clone(),
                    inquiry: inq.clone(),
                    slot: slot.into(),
                    text: "x".into(),
                    parent: None,
                    statements: vec![],
                },
            );
        }
        state.criteria.insert(
            c1.clone(),
            Criterion {
                item: c1.clone(),
                weight: 1.0,
                direction: Direction::HigherBetter,
                unit: None,
            },
        );
        state.cells.insert(
            (o1.clone(), c1.clone()),
            Cell {
                option: o1.clone(),
                criterion: c1.clone(),
                value: CellValue::Number { v: 5.0 },
                statement: None,
            },
        );
        // o2 unknown -> o1 worst_rank may overlap
        state.item_states.insert(o1.clone(), ItemState::Chosen);

        let report = verify(&state, Some(&inq));
        assert!(report.contestation.premature_choices >= 1);
        assert!(
            report
                .issues
                .iter()
                .any(|i| i.code == "PREMATURE_CONVERGENCE")
        );
    }

    #[test]
    fn calibration_accuracy_by_actor_and_basis() {
        let mut state = empty_state();
        let sid = StatementId("st1".into());
        state.statements.insert(
            sid.clone(),
            Statement {
                id: sid.clone(),
                basis: Basis::Hypothesis,
                modality: Modality::Forecast,
                text: "x".into(),
                speaker: None,
                qualifiers: BTreeMap::new(),
                valid_from: None,
                valid_to: None,
                evidence: vec![],
                support_sets: vec![],
            },
        );
        state.verdicts.push((
            Ts(1),
            Actor::Human,
            Verdict {
                target: VerdictTarget::Statement(sid.clone()),
                prediction: Some("p".into()),
                outcome: Some("Correct".into()),
                note: String::new(),
            },
        ));
        state.verdicts.push((
            Ts(2),
            Actor::Human,
            Verdict {
                target: VerdictTarget::Statement(sid.clone()),
                prediction: Some("p".into()),
                outcome: Some("wrong".into()),
                note: String::new(),
            },
        ));

        let report = verify(&state, None);
        assert_eq!(report.calibration.total_verdicts, 2);
        let human = report
            .calibration
            .by_actor
            .iter()
            .find(|b| b.key == "human")
            .expect("human bucket");
        assert_eq!(human.hits, 1);
        assert_eq!(human.misses, 1);
        assert_eq!(human.accuracy, Some(0.5));
        let hyp = report
            .calibration
            .by_basis
            .iter()
            .find(|b| b.key == "hypothesis")
            .expect("hypothesis bucket");
        assert_eq!(hyp.accuracy, Some(0.5));
    }

    #[test]
    fn clean_math_inquiry_has_no_warnings_or_critical() {
        let mut state = empty_state();
        add_source(&mut state, "s1", "https://math.org/theorem", Origin::Web);
        let inq = InquiryId("inq".into());
        state.inquiries.insert(
            inq.clone(),
            InquiryOpen {
                id: inq.clone(),
                title: "t".into(),
                question: "q".into(),
                lens: "learn".into(),
            },
        );
        let sid = StatementId("st1".into());
        add_evidence_stmt(&mut state, "st1", "s1", vec![]);
        state.checks.insert(
            sid.clone(),
            vec![(Actor::Human, Ts(2_000), CheckOutcome::Entails)],
        );
        state
            .inquiry_statements
            .entry(inq.clone())
            .or_default()
            .insert(sid);

        let report = verify(&state, Some(&inq));
        assert!(report.issues.iter().all(|i| i.severity == Severity::Info));
    }

    #[test]
    fn copied_wiki_prose_triggers_laundering_overlap_warning() {
        let mut state = empty_state();
        let sentence = "Sourdough fermentation slows significantly below fifteen degrees Celsius in home kitchens.";
        state.prose.insert(
            ("bread.md".into(), "summary".into()),
            Prose {
                page: "bread.md".into(),
                block: "summary".into(),
                markdown: sentence.into(),
                cites: vec![],
            },
        );
        add_source(&mut state, "note1", "note://human/1", Origin::HumanNote);
        state.statements.insert(
            StatementId("s_copy".into()),
            Statement {
                id: StatementId("s_copy".into()),
                basis: Basis::Reported,
                modality: Modality::Asserted,
                text: sentence.into(),
                speaker: None,
                qualifiers: BTreeMap::new(),
                valid_from: None,
                valid_to: None,
                evidence: vec![Evidence {
                    source: SourceId("note1".into()),
                    span: Span {
                        start: 0,
                        end: sentence.len() as u32,
                    },
                    quote: sentence.into(),
                    stance: Stance::Supports,
                }],
                support_sets: vec![],
            },
        );
        let report = verify(&state, None);
        assert_eq!(report.provenance.laundering_overlaps, 1);
        assert!(
            report
                .issues
                .iter()
                .any(|i| i.code == "PROVENANCE_LAUNDERING_OVERLAP")
        );
    }

    #[test]
    fn mixed_web_and_agent_text_evidence_still_flags_critical() {
        let mut state = empty_state();
        add_source(&mut state, "web1", "https://example.org/a", Origin::Web);
        add_source(&mut state, "ag1", "agent-text:1", Origin::AgentText);
        state.statements.insert(
            StatementId("s_mix".into()),
            Statement {
                id: StatementId("s_mix".into()),
                basis: Basis::Reported,
                modality: Modality::Asserted,
                text: "Mixed claim".into(),
                speaker: None,
                qualifiers: BTreeMap::new(),
                valid_from: None,
                valid_to: None,
                evidence: vec![
                    Evidence {
                        source: SourceId("web1".into()),
                        span: Span { start: 0, end: 5 },
                        quote: "Mixed".into(),
                        stance: Stance::Supports,
                    },
                    Evidence {
                        source: SourceId("ag1".into()),
                        span: Span { start: 0, end: 5 },
                        quote: "Mixed".into(),
                        stance: Stance::Supports,
                    },
                ],
                support_sets: vec![],
            },
        );
        let report = verify(&state, None);
        assert_eq!(report.provenance.span_covered, 0);
        assert_eq!(report.provenance.agent_text_only, 1);
        assert!(
            report
                .issues
                .iter()
                .any(|i| i.code == "SELF_CERTIFICATION_ATTEMPT" && i.severity == Severity::Critical)
        );
    }
}
