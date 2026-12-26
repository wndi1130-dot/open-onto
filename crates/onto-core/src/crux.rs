//! Competing readings are invitations to discriminate, never verdicts.
use crate::{
    causal,
    discover::{self, Finding},
    horizon,
    model::*,
    sim, state,
};
use std::collections::BTreeSet;

#[derive(Debug, Clone, serde::Serialize)]
pub struct CruxCard {
    pub id: FindingId,
    pub title: String,
    pub reading_a: String,
    pub reading_b: String,
    pub shared_evidence: Vec<StatementId>,
    pub disputed_factor: String,
    pub distinguishing_observation: String,
    pub diagnosticity: f64,
    pub lexical_contrast: f64,
    pub diagnosticity_basis: &'static str,
    pub open_alternative_slot: bool,
}

fn words(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// Lexical contrast heuristic between two readings (L2).
/// Distinct from likelihood-calibrated information gain (`sim::signposts`).
pub fn lexical_contrast(a: &str, b: &str) -> f64 {
    let (left, right) = (words(a), words(b));
    if left == right {
        return 0.;
    }
    let combined = left.union(&right).count().max(1);
    let distinct = left.symmetric_difference(&right).count();
    distinct as f64 / combined as f64
}

/// Compatibility accessor for `lexical_contrast` (L2).
pub fn diagnosticity(a: &str, b: &str) -> f64 {
    lexical_contrast(a, b)
}

fn reading_pair(f: &Finding) -> Option<CruxCard> {
    let (a, b) = f
        .text
        .strip_prefix("Reading A — ")?
        .split_once(" Reading B — ")?;
    let (title, factor) = match f.axis.as_str() {
        "numeric_conflict" => (
            "Conflicting measurements",
            a.split_once(" = ").map_or(a, |v| v.0),
        ),
        "basis_mismatch" => ("Different measurement scopes", f.query.as_str()),
        "constraint_flip" => ("Eligibility at the threshold", a),
        "crux" => ("Support depends on this premise", a),
        _ => return None,
    };
    Some(CruxCard {
        id: f.id.clone(),
        title: format!("{title} · {factor}"),
        reading_a: a.into(),
        reading_b: b.into(),
        shared_evidence: f.evidence.clone(),
        disputed_factor: factor.into(),
        distinguishing_observation: f.query.clone(),
        diagnosticity: lexical_contrast(a, b),
        lexical_contrast: lexical_contrast(a, b),
        diagnosticity_basis: "lexical",
        open_alternative_slot: true,
    })
}

pub fn cards(s: &State, scope: Option<&InquiryId>) -> Vec<CruxCard> {
    from_findings(s, scope, &horizon::horizon(s, scope))
}

pub(crate) fn from_findings(
    s: &State,
    scope: Option<&InquiryId>,
    findings: &[Finding],
) -> Vec<CruxCard> {
    let mut out: Vec<_> = findings.iter().filter_map(reading_pair).collect();
    for ((a, b), conflict) in &s.conflicts {
        if conflict.kind != ConflictKind::Contradicts
            || state::inactive(s, a)
            || state::inactive(s, b)
            || scope.is_some_and(|q| {
                !s.inquiry_statements
                    .get(q)
                    .is_some_and(|set| set.contains(a) || set.contains(b))
            })
        {
            continue;
        }
        let (Some(left), Some(right)) = (s.statements.get(a), s.statements.get(b)) else {
            continue;
        };
        let factor = if conflict.basis.trim().is_empty() {
            "incompatible claims"
        } else {
            conflict.basis.as_str()
        };
        let title = format!("Conflicting claims · {factor}");
        let text = format!("{} | {}", left.text, right.text);
        let mut evidence = vec![a.clone(), b.clone()];
        let common: BTreeSet<_> = left.support_sets.iter().flatten().collect();
        evidence.extend(
            right
                .support_sets
                .iter()
                .flatten()
                .filter(|id| common.contains(id))
                .cloned(),
        );
        evidence.sort();
        evidence.dedup();
        out.push(CruxCard {
            id: discover::finding_id("contradicts", &text),
            title,
            reading_a: left.text.clone(),
            reading_b: right.text.clone(),
            shared_evidence: evidence,
            disputed_factor: factor.into(),
            distinguishing_observation: format!(
                "Check the same subject and time window independently for {factor}"
            ),
            diagnosticity: lexical_contrast(&left.text, &right.text),
            lexical_contrast: lexical_contrast(&left.text, &right.text),
            diagnosticity_basis: "lexical",
            open_alternative_slot: true,
        });
    }
    let edges = causal::edges(s, scope);
    let graph = sim::graph(&edges);
    for &origin in graph.keys() {
        if graph[origin].len() < 2 && !graph.contains_key(&graph[origin][0].to) {
            continue;
        }
        for p in sim::propagate_graph(s, &graph, origin, true)
            .into_iter()
            .filter(|p| p.crux)
        {
            let src = causal::name(s, origin);
            let title = format!("Opposed paths · {src} → {}", p.name);
            let reading_a = format!("Increasing {src} raises {}", p.name);
            let reading_b = format!("Increasing {src} lowers {}", p.name);
            out.push(CruxCard {
                id: discover::finding_id("sign_flip", &title),
                title,
                reading_a,
                reading_b,
                shared_evidence: p.evidence,
                disputed_factor: format!("Sign of {src} → {}", p.name),
                distinguishing_observation: format!(
                    "Measure {} after increasing {src} under matched conditions",
                    p.name
                ),
                diagnosticity: 1.,
                lexical_contrast: 1.,
                diagnosticity_basis: "lexical",
                open_alternative_slot: true,
            });
        }
    }
    out.sort_by(|a, b| {
        let dismissed = |id: &FindingId| {
            s.finding_acks
                .get(id)
                .is_some_and(|(_, v, _)| *v == AckStatus::Dismissed)
        };
        dismissed(&a.id)
            .cmp(&dismissed(&b.id))
            .then(b.diagnosticity.total_cmp(&a.diagnosticity))
            .then(a.id.cmp(&b.id))
    });
    out
}
