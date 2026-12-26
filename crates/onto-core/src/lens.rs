//! Lens decisions are presentation-only and never participate in admission or scoring.
use crate::{
    causal, dynamics,
    model::*,
    scale,
    verify::{Severity, VerifyIssue},
};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CheckStatus {
    Pass,
    Fail,
    /// Prerequisite optional data (e.g. measurements, scale anchors, frames) is absent:
    /// emits `Info` only and never fails `--lens-strict`.
    Unknown,
}

pub fn for_inquiry(s: &State, id: &InquiryId) -> Lens {
    s.inquiry_lens.get(id).cloned().unwrap_or_else(|| {
        let name = s
            .inquiries
            .get(id)
            .map(|q| q.lens.as_str())
            .unwrap_or("explore");
        Lens::load_from_dir(None, name).unwrap_or_else(|_| Lens::builtin(name))
    })
}
pub fn filled(s: &State, q: &InquiryId, slot: &str) -> bool {
    s.items.values().any(|it| {
        &it.inquiry == q
            && it.slot == slot
            && s.item_states.get(&it.id) != Some(&ItemState::Dropped)
            && {
                let t = it.text.trim();
                !t.is_empty()
                    && (!t.starts_with("not_applicable")
                        || t.strip_prefix("not_applicable:")
                            .is_some_and(|reason| !reason.trim().is_empty()))
            }
    })
}
pub fn warnings(s: &State, q: &InquiryId, l: &Lens) -> Vec<VerifyIssue> {
    let ids = s.inquiry_statements.get(q).cloned().unwrap_or_default();
    let scoped = |t: &VerdictTarget| match t {
        VerdictTarget::Statement(id) => ids.contains(id),
        VerdictTarget::Item(id) => s.items.get(id).is_some_and(|i| &i.inquiry == q),
    };
    let mut cached_scale: Option<(Vec<scale::AuditFinding>, scale::ConservationCoverage)> = None;
    let mut cached_dyn: Option<Vec<dynamics::CausalAuditFinding>> = None;

    let mut out = Vec::new();
    for rule in &l.check {
        if rule.level == CheckLevel::Off {
            continue;
        }
        let min = rule.min.unwrap_or(1);
        let status = match rule.code.as_str() {
            "slot_filled" => {
                if rule.slot.as_ref().is_some_and(|slot| filled(s, q, slot)) {
                    CheckStatus::Pass
                } else {
                    CheckStatus::Fail
                }
            }
            "min_statements" => {
                if ids
                    .iter()
                    .filter(|id| s.statements.contains_key(*id))
                    .count()
                    >= min
                {
                    CheckStatus::Pass
                } else {
                    CheckStatus::Fail
                }
            }
            "min_clusters" => {
                let map = causal::canonical_sources(s);
                if ids
                    .iter()
                    .filter_map(|id| s.statements.get(id))
                    .flat_map(|st| causal::clusters(st, &map))
                    .collect::<BTreeSet<_>>()
                    .len()
                    >= min
                {
                    CheckStatus::Pass
                } else {
                    CheckStatus::Fail
                }
            }
            "has_counter_search" => {
                if s.receipts.iter().any(|(_, _, r)| {
                    r.intent == SearchIntent::Counter
                        && r.error.is_none()
                        && !r.query.trim().is_empty()
                        && (r.inquiry.as_ref() == Some(q) || r.target.as_ref().is_some_and(scoped))
                }) {
                    CheckStatus::Pass
                } else {
                    CheckStatus::Fail
                }
            }
            "has_forecast" => {
                if s.forecasts.iter().any(|(_, _, f)| scoped(&f.target)) {
                    CheckStatus::Pass
                } else {
                    CheckStatus::Fail
                }
            }
            "has_unit" => {
                if s.criteria.values().any(|c| {
                    c.unit.as_ref().is_some_and(|u| !u.is_empty())
                        && s.items.get(&c.item).is_some_and(|i| &i.inquiry == q)
                }) {
                    CheckStatus::Pass
                } else {
                    CheckStatus::Fail
                }
            }
            // ── v2.0 domain-neutral epistemic checks (`Pass | Fail | Unknown`) ──
            "scale_bridge_valid" => {
                if s.scales.is_empty() {
                    CheckStatus::Unknown
                } else {
                    let (findings, _) =
                        cached_scale.get_or_insert_with(|| scale::audit_vault_covered(s, Some(q)));
                    if findings
                        .iter()
                        .any(|f| f.code == scale::AuditCode::ScaleBridgeMissing)
                    {
                        CheckStatus::Fail
                    } else {
                        CheckStatus::Pass
                    }
                }
            }
            "lag_declared" => {
                let hypers: Vec<&HyperLink> = s
                    .hyperlinks
                    .values()
                    .filter(|h| ids.contains(&h.statement))
                    .collect();
                if hypers.is_empty() {
                    CheckStatus::Unknown
                } else if hypers
                    .iter()
                    .any(|h| h.dynamics.as_ref().and_then(|d| d.lag.as_ref()).is_some())
                {
                    CheckStatus::Pass
                } else {
                    CheckStatus::Fail
                }
            }
            "stock_flow_consistent" => {
                let has_m = s.measurements.values().any(|m| ids.contains(&m.statement));
                if !has_m {
                    CheckStatus::Unknown
                } else {
                    let (findings, coverage) =
                        cached_scale.get_or_insert_with(|| scale::audit_vault_covered(s, Some(q)));
                    if findings.iter().any(|f| {
                        matches!(
                            f.code,
                            scale::AuditCode::StockAddedAcrossTime
                                | scale::AuditCode::IntensiveSummed
                                | scale::AuditCode::FlowWindowMismatch
                                | scale::AuditCode::StockFlowResidual
                        )
                    }) {
                        CheckStatus::Fail
                    } else if coverage.stock_flow_bridges + coverage.chained_bridges > 0 {
                        CheckStatus::Pass
                    } else {
                        // Silence is not agreement: nothing was stated that could be checked.
                        CheckStatus::Unknown
                    }
                }
            }
            "no_double_deduction" => {
                let has_m = s.measurements.values().any(|m| ids.contains(&m.statement));
                let has_f = s
                    .formulas
                    .keys()
                    .any(|(cid, _)| s.items.get(cid).is_some_and(|it| &it.inquiry == q));
                if !has_m && !has_f {
                    CheckStatus::Unknown
                } else {
                    let (findings, _) =
                        cached_scale.get_or_insert_with(|| scale::audit_vault_covered(s, Some(q)));
                    if findings
                        .iter()
                        .any(|f| f.code == scale::AuditCode::DoubleDeduction)
                    {
                        CheckStatus::Fail
                    } else {
                        CheckStatus::Pass
                    }
                }
            }
            "selection_risk_noted" => {
                let framed: Vec<&EpistemicFrame> = s
                    .frames
                    .iter()
                    .filter(|(sid, _)| ids.contains(*sid))
                    .map(|(_, f)| f)
                    .collect();
                if framed.is_empty() {
                    CheckStatus::Unknown
                } else if framed.iter().any(|f| {
                    !f.selection.is_empty()
                        || matches!(
                            f.design,
                            EvidenceDesign::Randomized | EvidenceDesign::Synthesis
                        )
                }) {
                    CheckStatus::Pass
                } else {
                    CheckStatus::Fail
                }
            }
            "rung_matches_claim" => {
                let has_f = s.frames.keys().any(|sid| ids.contains(sid));
                if !has_f {
                    CheckStatus::Unknown
                } else {
                    let findings =
                        cached_dyn.get_or_insert_with(|| dynamics::audit_dynamics(s, Some(q)));
                    if findings
                        .iter()
                        .any(|f| f.kind == dynamics::CausalAuditKind::RungGap)
                    {
                        CheckStatus::Fail
                    } else {
                        CheckStatus::Pass
                    }
                }
            }
            "has_rival_test" => {
                let inq_entities: BTreeSet<String> = s
                    .mentions
                    .iter()
                    .filter(|(sid, _)| ids.contains(sid))
                    .filter_map(|(_, eid)| s.entities.get(eid).map(|e| e.name.to_lowercase()))
                    .collect();
                let has_test = s.items.values().any(|it| {
                    &it.inquiry == q
                        && l.role_of(&it.slot) == SlotRole::Test
                        && s.item_states.get(&it.id) != Some(&ItemState::Dropped)
                }) || s.expects.values().any(|(_, _, ex)| {
                    let head = ex.spec.split('|').next().unwrap_or("").trim();
                    match ex.target_kind {
                        ExpectKind::RankFirst => head == q.as_str(),
                        ExpectKind::StandingBecomes => ids.contains(&StatementId(head.to_owned())),
                        ExpectKind::LinkAppears | ExpectKind::NumericRange => {
                            inq_entities.contains(&head.to_lowercase()) || s.inquiries.len() <= 1
                        }
                        ExpectKind::Human => ex.spec.contains(q.as_str()) || s.inquiries.len() <= 1,
                    }
                });
                if has_test {
                    CheckStatus::Pass
                } else if ids.is_empty() {
                    CheckStatus::Unknown
                } else {
                    CheckStatus::Fail
                }
            }
            _ => CheckStatus::Unknown,
        };
        match status {
            CheckStatus::Pass => {}
            CheckStatus::Unknown => {
                out.push(VerifyIssue {
                    axis: "lens".into(),
                    severity: Severity::Info,
                    code: format!("lens:{}:{}", l.name, rule.code),
                    target: q.to_string(),
                    message: format!(
                        "{} — NOT CHECKED: insufficient recorded fields (unknown; skipped for strict gate)",
                        rule.code
                    ),
                });
            }
            CheckStatus::Fail => {
                let severity = match rule.level {
                    CheckLevel::Gate => Severity::Critical,
                    CheckLevel::Warn => Severity::Warning,
                    CheckLevel::Info | CheckLevel::Off => Severity::Info,
                };
                out.push(VerifyIssue {
                    axis: "lens".into(),
                    severity,
                    code: format!("lens:{}:{}", l.name, rule.code),
                    target: q.to_string(),
                    message: format!(
                        "{} — {}",
                        rule.code,
                        rule.slot.as_deref().unwrap_or(&l.title)
                    ),
                });
            }
        }
    }
    out
}

pub fn brief(s: &State, id: &InquiryId, l: &Lens) -> String {
    let mut lines = vec![
        format!(
            "# {}",
            s.inquiries
                .get(id)
                .map(|q| q.title.as_str())
                .unwrap_or(&l.title)
        ),
        l.description.clone(),
    ];
    for slot in &l.slots {
        let heading = l
            .slot
            .iter()
            .find(|x| x.name == *slot && !x.title.is_empty())
            .map(|x| &x.title)
            .unwrap_or(slot);
        let items = s
            .items
            .values()
            .filter(|i| &i.inquiry == id && i.slot == *slot)
            .take(3)
            .map(|i| i.text.chars().take(120).collect::<String>())
            .collect::<Vec<_>>();
        lines.push(format!(
            "## {heading}\n{}",
            if items.is_empty() {
                "Open".into()
            } else {
                items.join("\n")
            }
        ));
    }
    lines.join("\n\n").chars().take(3200).collect()
}
