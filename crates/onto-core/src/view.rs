//! Local presentations of a single indexed snapshot. Reading or comparing a
//! draft never changes admission, ranking, verification or the truth ledger.
use crate::{
    causal,
    crux::{self, CruxCard},
    discover::{self, EpistemicTag, Finding},
    entail, horizon,
    model::*,
    motif, score, state,
    store::Store,
    units,
};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

#[derive(Debug, Clone, Serialize)]
pub struct Claim {
    pub id: StatementId,
    pub text: String,
    pub tag: EpistemicTag,
    pub modality: Modality,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub basis: Option<String>,
    pub independent_clusters: usize,
    pub cluster_labels: Vec<String>,
}

impl Claim {
    /// Modality- & speaker-preserving tag string (Fable R1/R2: never put `[✓]` on forecasts/opinions).
    pub fn display_badge(&self) -> String {
        let base = match (self.tag, self.modality) {
            (EpistemicTag::Contested, _) => "[⚖️ Contested]",
            (EpistemicTag::Spark, _) => "[⚡ Hypothesis]",
            (EpistemicTag::Grounded, Modality::Forecast) => "[🔎 Quoted·Forecast]",
            (EpistemicTag::Grounded, Modality::Opinion) => "[🔎 Quoted·Opinion]",
            (EpistemicTag::Grounded, Modality::Unclear) => "[🔎 Quoted·Unclear]",
            (EpistemicTag::Grounded, _) => "[✓ Quoted·Fact]",
            (EpistemicTag::Signal, Modality::Forecast) => "[🔎 Signal·Forecast]",
            (EpistemicTag::Signal, Modality::Opinion) => "[🔎 Signal·Opinion]",
            (EpistemicTag::Signal, _) => "[🔎 Signal·Unverified]",
        };
        let mut meta = Vec::new();
        if let Some(sp) = &self.speaker {
            meta.push(sp.clone());
        }
        if let Some(p) = &self.period {
            meta.push(p.clone());
        }
        if let Some(b) = &self.basis {
            meta.push(b.clone());
        }
        if meta.is_empty() {
            base.to_owned()
        } else {
            format!("{base} ({})", meta.join(" · "))
        }
    }
}

#[derive(Debug, Serialize)]
pub struct Situation {
    pub grounded: Vec<Claim>,
    #[serde(default)]
    pub recorded_signals: Vec<Claim>,
    pub independent_clusters: usize,
    pub cluster_labels: Vec<String>,
}
#[derive(Debug, Serialize)]
pub struct Complication {
    pub crux: Vec<CruxCard>,
    pub cycles: Vec<causal::Cycle>,
    pub numeric_conflicts: Vec<Finding>,
    pub contested: Vec<Claim>,
}
#[derive(Debug, Serialize)]
pub struct Dossier {
    pub query: String,
    pub profile: &'static str,
    pub inquiry: Option<InquiryId>,
    pub statements_in_focus: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_statements_in_scope: Option<usize>,
    #[serde(default)]
    pub truncated: bool,
    pub situation: Situation,
    pub complication: Complication,
    pub force_balance: Vec<causal::ForceBalance>,
    pub flip_conditions: Vec<Finding>,
    pub distant_analogies: Vec<Value>,
    pub unknowns_and_gaps: Vec<Finding>,
    pub spark_lane: Vec<Finding>,
    pub questions: Vec<String>,
    pub options: Vec<RankRange>,
    pub falsifiers: Vec<String>,
    pub evidence_overview: Vec<Claim>,
}

pub fn context(
    store: &Store,
    query: &str,
    scope: Option<&InquiryId>,
    ppr: bool,
) -> Result<(State, Vec<SearchResultItem>), String> {
    let hits = store
        .search_ranked(query, 10, false, ppr)
        .map_err(|e| e.to_string())?;
    let s = if query.starts_with("fnd_") {
        store.load_state()
    } else {
        store.expert_focus(&hits, scope)
    }
    .map_err(|e| e.to_string())?;
    if scope.is_some_and(|q| !s.inquiries.contains_key(q)) {
        return Err("unknown inquiry".into());
    }
    Ok((s, hits))
}

fn tokens(t: &str) -> BTreeSet<String> {
    t.split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() > 1)
        .map(str::to_lowercase)
        .collect()
}
fn relevance(query: &BTreeSet<String>, text: &str) -> usize {
    tokens(text).intersection(query).count()
}
fn clip(text: &str, limit: usize) -> String {
    text.chars().take(limit).collect()
}

pub fn expert(
    s: &State,
    query: &str,
    scope: Option<&InquiryId>,
    hits: &[SearchResultItem],
) -> Dossier {
    let map = causal::canonical_sources(s);
    let mut all = BTreeSet::new();
    let mut claims = Vec::new();
    let hit_order: BTreeMap<_, _> = hits
        .iter()
        .enumerate()
        .filter(|(_, h)| h.kind == "statement")
        .map(|(i, h)| (h.id.as_str(), i))
        .collect();
    let terms = tokens(query);
    let mut order = BTreeMap::new();
    for st in s.statements.values() {
        if state::inactive(s, &st.id)
            || scope.is_some_and(|q| {
                !s.inquiry_statements
                    .get(q)
                    .is_some_and(|ids| ids.contains(&st.id))
            })
        {
            continue;
        }
        let groups = causal::clusters(st, &map);
        let tag = discover::tag(s, st);
        let rank = hit_order.get(st.id.as_str()).copied().unwrap_or(usize::MAX);
        order.insert(
            st.id.clone(),
            (rank, std::cmp::Reverse(relevance(&terms, &st.text))),
        );
        let period = match (&st.valid_from, &st.valid_to) {
            (Some(a), Some(b)) if a == b => Some(a.0.clone()),
            (Some(a), Some(b)) => Some(format!("{}..{}", a.0, b.0)),
            (Some(a), None) => Some(format!("{}..", a.0)),
            (None, Some(b)) => Some(format!("..{}", b.0)),
            (None, None) => None,
        };
        let basis = st.qualifiers.get("basis").cloned();
        claims.push(Claim {
            id: st.id.clone(),
            text: st.text.clone(),
            tag,
            modality: st.modality,
            speaker: st.speaker.clone(),
            period,
            basis,
            independent_clusters: groups.len(),
            cluster_labels: causal::cluster_labels(s, &groups),
        });
        all.extend(groups);
    }
    claims.sort_by_key(|c| order[&c.id]);
    let situation = Situation {
        grounded: claims
            .iter()
            .filter(|c| c.tag == EpistemicTag::Grounded)
            .take(10)
            .cloned()
            .collect(),
        recorded_signals: claims
            .iter()
            .filter(|c| c.tag == EpistemicTag::Signal)
            .take(12)
            .cloned()
            .collect(),
        independent_clusters: all.len(),
        cluster_labels: causal::cluster_labels(s, &all),
    };
    let findings = horizon::horizon(s, scope);
    let mut cards = crux::from_findings(s, scope, &findings);
    cards.sort_by_cached_key(|c| {
        let explicit = c.id.as_str() == query;
        let dismissed = s
            .finding_acks
            .get(&c.id)
            .is_some_and(|(_, a, _)| *a == AckStatus::Dismissed);
        let overlap = relevance(
            &terms,
            &format!("{} {} {}", c.title, c.reading_a, c.reading_b),
        );
        let first = c
            .shared_evidence
            .iter()
            .filter_map(|id| order.get(id).map(|o| o.0))
            .min()
            .unwrap_or(usize::MAX);
        (!explicit, dismissed, std::cmp::Reverse(overlap), first)
    });
    let report = causal::report_for(s, scope);
    let force_balance = causal::balance(&report);
    let mut gaps = discover::diagnostics(s, scope, &report);
    gaps.extend(
        findings
            .iter()
            .filter(|x| {
                matches!(
                    x.axis.as_str(),
                    "silence" | "empty_angle" | "echo_hub" | "unknown"
                )
            })
            .cloned(),
    );
    if claims.is_empty() && !gaps.iter().any(|f| f.axis == "silence") {
        gaps.push(Finding::new(
            "silence",
            EpistemicTag::Spark,
            0.5,
            "No indexed claim in focus. Coverage is unknown.".into(),
            query.into(),
        ));
    }
    discover::prioritize(s, &mut gaps);
    let complication = Complication {
        crux: cards,
        cycles: report.cycle_details,
        numeric_conflicts: findings
            .iter()
            .filter(|f| f.axis == "numeric_conflict")
            .cloned()
            .collect(),
        contested: claims
            .iter()
            .filter(|c| c.tag == EpistemicTag::Contested)
            .cloned()
            .collect(),
    };
    let mut flips: Vec<_> = findings
        .iter()
        .filter(|f| matches!(f.axis.as_str(), "constraint_flip" | "unknown" | "crux"))
        .cloned()
        .collect();
    let mut options = Vec::new();
    let mut questions = Vec::new();
    let mut falsifiers = Vec::new();
    for q in s
        .inquiries
        .values()
        .filter(|q| scope.is_none_or(|id| id == &q.id))
    {
        questions.push(q.question.clone());
        for r in score::rank(s, &q.id, &[]) {
            if r.best_rank != r.worst_rank || !r.unknown_criteria.is_empty() {
                let names = r
                    .unknown_criteria
                    .iter()
                    .filter_map(|id| s.items.get(id).map(|i| i.text.as_str()))
                    .collect::<Vec<_>>()
                    .join(", ");
                flips.push(Finding::new(
                    "rank_sensitivity",
                    EpistemicTag::Signal,
                    0.7,
                    format!(
                        "{} ranks {}–{}; unresolved criteria {}",
                        r.option_text, r.best_rank, r.worst_rank, names
                    ),
                    format!("{} {names} measurement", r.option_text),
                ));
            }
            options.push(r);
        }
        for item in s.items.values().filter(|it| {
            it.inquiry == q.id && s.item_states.get(&it.id) != Some(&ItemState::Dropped)
        }) {
            match item.slot.as_str() {
                "question" if s.item_states.get(&item.id) != Some(&ItemState::Done) => {
                    questions.push(item.text.clone())
                }
                "test" => falsifiers.push(item.text.clone()),
                _ => {}
            }
        }
    }
    let distant_analogies = motif::bisociate(s, scope, 8)
        .into_iter()
        .map(|m| {
            let mut v = json!(m);
            v["analogy_limits"] = json!("");
            v
        })
        .collect();
    let mut sparks = Vec::new();
    for p in s.pending_queue.values() {
        if scope.is_some_and(|q| {
            s.proposal_meta
                .get(&p.proposal)
                .and_then(|m| m.inquiry.as_ref())
                != Some(q)
        }) {
            continue;
        }
        if let Event::Statement(st) = &p.event {
            sparks.push(Finding::new(
                st.qualifiers.get("axis").map_or("proposal", String::as_str),
                EpistemicTag::Spark,
                0.5,
                st.text.clone(),
                format!("{} falsifier", st.text),
            ));
        }
    }
    for c in claims.iter().filter(|c| c.tag == EpistemicTag::Spark) {
        sparks.push(
            Finding::new(
                "hypothesis",
                EpistemicTag::Spark,
                0.5,
                c.text.clone(),
                format!("{} falsifier", c.text),
            )
            .with_evidence(vec![c.id.clone()]),
        );
    }
    discover::prioritize(s, &mut sparks);
    discover::prioritize(s, &mut flips);
    Dossier {
        query: query.into(),
        profile: "expert",
        inquiry: scope.cloned(),
        statements_in_focus: claims.len(),
        total_statements_in_scope: None,
        truncated: report.truncated,
        situation,
        complication,
        force_balance,
        flip_conditions: flips,
        distant_analogies,
        unknowns_and_gaps: gaps,
        spark_lane: sparks,
        questions,
        options,
        falsifiers,
        evidence_overview: claims,
    }
}

impl Dossier {
    pub fn episode(&self, id: EpisodeId, latency_us: u64) -> Episode {
        let mut shown: BTreeSet<_> = self
            .complication
            .crux
            .iter()
            .map(|x| x.id.clone())
            .collect();
        shown.extend(
            self.flip_conditions
                .iter()
                .chain(&self.unknowns_and_gaps)
                .chain(&self.spark_lane)
                .chain(&self.complication.numeric_conflicts)
                .map(|f| f.id.clone()),
        );
        Episode {
            id,
            query: self.query.clone(),
            inquiry: self.inquiry.clone(),
            profile: self.profile.into(),
            shown_findings: shown.into_iter().collect(),
            evidence_ids: self
                .evidence_overview
                .iter()
                .filter(|c| c.independent_clusters > 0)
                .map(|c| c.id.clone())
                .collect(),
            source_clusters: self.situation.independent_clusters,
            latency_us,
        }
    }
    pub fn with_coverage(mut self, total: usize) -> Self {
        self.total_statements_in_scope = Some(total);
        if total > self.statements_in_focus {
            self.truncated = true;
        }
        self
    }

    pub fn markdown(&self, scqa: bool) -> String {
        let mut md = String::new();
        let coverage = match self.total_statements_in_scope {
            Some(tot) if tot > self.statements_in_focus => {
                format!(
                    " · coverage {}/{} statements (truncated)",
                    self.statements_in_focus, tot
                )
            }
            Some(tot) => format!(
                " · coverage {}/{} statements",
                self.statements_in_focus, tot
            ),
            None => format!(" · {} statements in focus", self.statements_in_focus),
        };
        let _ = writeln!(
            md,
            "# {}\n\n## Situation\n{} independent clusters · {}{}",
            self.query,
            self.situation.independent_clusters,
            self.situation.cluster_labels.join(", "),
            coverage
        );
        for c in &self.situation.grounded {
            let _ = writeln!(
                md,
                "- {} {} ({})",
                c.display_badge(),
                c.text,
                c.cluster_labels.join(", ")
            );
        }
        if self.situation.grounded.is_empty() && !self.situation.recorded_signals.is_empty() {
            let _ = writeln!(
                md,
                "\n*Recorded signals (entailment check not yet run — preserve hedging/source framing):*"
            );
            for c in &self.situation.recorded_signals {
                let _ = writeln!(
                    md,
                    "- {} {} ({})",
                    c.display_badge(),
                    c.text,
                    c.cluster_labels.join(", ")
                );
            }
        }
        let _ = writeln!(md, "\n## Complication");
        for c in &self.complication.crux {
            let _ = writeln!(
                md,
                "- [⚖️] {} · {}\n  - A · {}\n  - B · {}\n  - Check · {}",
                c.id, c.title, c.reading_a, c.reading_b, c.distinguishing_observation
            );
        }
        for c in &self.complication.contested {
            let _ = writeln!(md, "- {} {}", c.display_badge(), c.text);
        }
        for c in &self.complication.cycles {
            let _ = writeln!(md, "- {:?} · {}", c.kind, c.node_names.join(" → "));
        }
        for f in &self.force_balance {
            let _ = writeln!(
                md,
                "- {} · +{} / −{} paths",
                f.target_name, f.promotes.chains, f.inhibits.chains
            );
        }
        let _ = writeln!(
            md,
            "\n## {}",
            if scqa {
                "Question"
            } else {
                "Open questions and flip conditions"
            }
        );
        for q in &self.questions {
            let _ = writeln!(md, "- {q}");
        }
        for f in self.flip_conditions.iter().chain(&self.unknowns_and_gaps) {
            let _ = writeln!(md, "- {} {}", f.badge, f.text);
        }
        let _ = writeln!(md, "\n## Candidate Theses");
        for r in &self.options {
            let _ = writeln!(
                md,
                "- {} · rank {}–{}",
                r.option_text, r.best_rank, r.worst_rank
            );
        }
        for t in &self.falsifiers {
            let _ = writeln!(md, "- Test · {t}");
        }
        for m in &self.distant_analogies {
            let _ = writeln!(
                md,
                "- [⚡] {} ↔ {} · analogy limits ____",
                m["left_name"].as_str().unwrap_or(""),
                m["right_name"].as_str().unwrap_or("")
            );
        }
        for f in &self.spark_lane {
            let _ = writeln!(md, "- [⚡] {}", f.text);
        }
        md
    }

    /// Dual projection profiles: `rail` (Small LLM, <=2,000 tokens, warnings never dropped)
    /// and `cuboid` (Frontier LLM, <=6,000 tokens, Cross-Doc Numeric Ledger & Coverage Map).
    pub fn markdown_profile(&self, s: &State, profile: &str, scqa: bool) -> String {
        match profile {
            "rail" => self.render_rail(s),
            "cuboid" => self.render_cuboid(s),
            _ => self.markdown(scqa),
        }
    }

    fn render_rail(&self, s: &State) -> String {
        let mut md = String::new();
        let _ = writeln!(md, "# Focus Rail · {}\n", self.query);
        // Warnings & guards FIRST — never dropped under token budget.
        let _ = writeln!(md, "## Calculation & Epistemic Guardrails (Do NOT violate)");
        let active_lens = self
            .inquiry
            .as_ref()
            .map(|q| crate::lens::for_inquiry(s, q));
        let mut guard_count = 0usize;
        if let Some(l) = &active_lens
            && let Some(rel) = &l.relations
        {
            for (metric, deducted) in &rel.net_of {
                let _ = writeln!(
                    md,
                    "- [NET_OF] `{metric}` is ALREADY net of `{}` — never deduct or compare against them again.",
                    deducted.join(", ")
                );
                guard_count += 1;
            }
            for (sur, end) in &rel.surrogate_of {
                let _ = writeln!(
                    md,
                    "- [SURROGATE] `{sur}` is a surrogate for `{end}` — do not equate surrogate movement with final outcome."
                );
                guard_count += 1;
            }
        }
        for m in s.measurements.values() {
            if !m.net_of.is_empty() {
                let _ = writeln!(
                    md,
                    "- [NET_OF] `{}` ({}) is already net of `{}`.",
                    m.metric,
                    causal::name(s, &m.entity),
                    m.net_of.iter().cloned().collect::<Vec<_>>().join(", ")
                );
                guard_count += 1;
            }
        }
        if guard_count == 0 {
            let _ = writeln!(
                md,
                "- Separate Stock (point-in-time) vs Flow (period) vs Intensive (ratio); never add stocks across time or double-count already deducted costs."
            );
        }
        let _ = writeln!(
            md,
            "- Any figure NOT in the Numeric Ledger below MUST carry an explicit estimate tag (e.g. `추정` / `approx`) and its formula.\n"
        );

        // Structured Numeric Ledger Table (deterministic values, preserving speaker/modality/period/basis)
        let _ = writeln!(md, "## Verified / Recorded Numeric Ledger");
        let _ = writeln!(
            md,
            "| Subject / Claim | Value (Normalized) | Period / Basis | Modality · Speaker | Clusters |"
        );
        let _ = writeln!(md, "|---|---|---|---|---|");
        let mut rows = 0usize;
        for m in s.measurements.values().take(24) {
            let st = s.statements.get(&m.statement);
            let mod_sp = st
                .map(|x| {
                    format!(
                        "{:?} · {}",
                        x.modality,
                        x.speaker.as_deref().unwrap_or("unknown")
                    )
                })
                .unwrap_or_default();
            let _ = writeln!(
                md,
                "| {} · {} | {} ({:.4} {}) | {} | {} | {} |",
                causal::name(s, &m.entity),
                m.metric,
                m.raw,
                m.lo,
                m.unit,
                m.basis.as_deref().unwrap_or("-"),
                mod_sp,
                m.statement
            );
            rows += 1;
        }
        if rows < 20 {
            for c in self.evidence_overview.iter().take(24) {
                let Some(st) = s.statements.get(&c.id) else {
                    continue;
                };
                let obs = units::observations(st);
                if obs.is_empty() {
                    continue;
                }
                let vals = obs
                    .iter()
                    .take(3)
                    .map(|o| format!("{} {}", o.value, o.unit))
                    .collect::<Vec<_>>()
                    .join("; ");
                let _ = writeln!(
                    md,
                    "| {} | {} | {} / {} | {:?} · {} | {} |",
                    clip(&c.text, 64),
                    vals,
                    c.period.as_deref().unwrap_or("-"),
                    c.basis.as_deref().unwrap_or("-"),
                    c.modality,
                    c.speaker.as_deref().unwrap_or("unknown"),
                    c.cluster_labels.join(", ")
                );
                rows += 1;
                if rows >= 24 {
                    break;
                }
            }
        }
        if let Some(top_crux) = self.complication.crux.first() {
            let _ = writeln!(
                md,
                "\n## Primary Crux\n- {} · A: {} | B: {}\n- Discriminating check: {}",
                top_crux.title,
                top_crux.reading_a,
                top_crux.reading_b,
                top_crux.distinguishing_observation
            );
        }
        if let Some(f) = self.falsifiers.first() {
            let _ = writeln!(md, "\n## Falsifier\n- {f}");
        }
        md
    }

    fn render_cuboid(&self, s: &State) -> String {
        let mut md = self.markdown(true);
        let _ = writeln!(md, "\n## 5-Axis Cross-Document Matrix & Coverage");
        let total_st = self
            .total_statements_in_scope
            .unwrap_or(self.statements_in_focus);
        let signed_links = s
            .link_attrs
            .values()
            .filter(|a| a.polarity.is_some())
            .count()
            + s.hyperlinks
                .values()
                .filter(|h| h.polarity.is_some())
                .count();
        let total_links = s.links.len() + s.hyperlinks.len();
        let _ = writeln!(
            md,
            "- Coverage: {}/{} statements · {} measurements · {} hyperlinks · {}/{} signed links · {} scale-anchored entities",
            self.statements_in_focus,
            total_st,
            s.measurements.len(),
            s.hyperlinks.len(),
            signed_links,
            total_links,
            s.scales.len()
        );
        // Group observed numeric claims across documents for side-by-side comparison.
        let mut by_unit: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for c in self.evidence_overview.iter().take(48) {
            if let Some(st) = s.statements.get(&c.id) {
                for m in units::observations(st).into_iter().take(2) {
                    by_unit.entry(m.unit.clone()).or_default().push(format!(
                        "{} {} [{} | {:?} | {}]",
                        m.value,
                        m.unit,
                        c.cluster_labels.join(","),
                        c.modality,
                        clip(&c.text, 72)
                    ));
                }
            }
        }
        for (u, entries) in by_unit.iter().take(10) {
            if entries.len() >= 2 {
                let _ = writeln!(
                    md,
                    "\n### Cross-Doc Unit Cluster: `{u}` ({} entries)",
                    entries.len()
                );
                for e in entries.iter().take(6) {
                    let _ = writeln!(md, "- {e}");
                }
            }
        }
        md
    }
}

fn addressed(answer: &str, statement: &str) -> bool {
    let numbers = entail::numbers(statement);
    if !numbers.is_empty() && !numbers.iter().all(|v| entail::numbers(answer).contains(v)) {
        return false;
    }
    let words = tokens(statement);
    !words.is_empty() && relevance(&words, answer) * 2 >= words.len()
}

fn is_stopword_or_numeric(w: &str) -> bool {
    if w.chars().all(|c| c.is_ascii_digit()) {
        return true;
    }
    // Exclude numeric+multiplier/unit tokens such as `815m`, `815b`, `500ms`, `2025`
    if w.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        return true;
    }
    matches!(
        w,
        "the"
            | "and"
            | "for"
            | "with"
            | "from"
            | "that"
            | "this"
            | "was"
            | "were"
            | "are"
            | "has"
            | "have"
            | "had"
            | "not"
            | "but"
            | "its"
            | "into"
            | "over"
            | "per"
            | "usd"
            | "krw"
            | "eur"
            | "gbp"
            | "jpy"
            | "percent"
            | "million"
            | "billion"
            | "trillion"
            | "reached"
            | "total"
            | "about"
            | "approx"
            | "에서"
            | "으로"
            | "이다"
            | "했다"
            | "있다"
            | "였다"
            | "까지"
            | "보다"
            | "대한"
            | "따른"
            | "통한"
    )
}

fn subject_tokens(t: &str) -> BTreeSet<String> {
    t.split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() > 1)
        .map(str::to_lowercase)
        .filter(|w| !is_stopword_or_numeric(w))
        .collect()
}

fn contains_word_ci(haystack: &str, needle: &str) -> bool {
    let mut start = 0usize;
    while let Some(pos) = haystack[start..].find(needle) {
        let abs = start + pos;
        let end = abs + needle.len();
        let left_ok = haystack[..abs]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric() && c != '_');
        let right_ok = haystack[end..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric() && c != '_');
        if left_ok && right_ok {
            return true;
        }
        start = abs + needle.len();
    }
    false
}

fn has_estimate_marker(clause: &str) -> bool {
    let lower = clause.to_ascii_lowercase();
    if lower.contains('~') || lower.contains('≈') {
        return true;
    }
    if [
        "추정",
        "가정",
        "전망",
        "예상",
        "시나리오",
        "임계",
        "목표",
        "계산",
        "환산",
        "estimate",
        "assumed",
        "scenario",
        "roughly",
        "approx",
    ]
    .iter()
    .any(|kw| lower.contains(kw))
    {
        return true;
    }
    // Word-boundary check for short markers so `latest` != `est` and `계약` != `약`.
    ["약", "about", "est", "if", "may"]
        .iter()
        .any(|kw| contains_word_ci(&lower, kw))
}

fn is_sentence_period(bytes: &[u8], i: usize) -> bool {
    if bytes[i] != b'.' {
        return false;
    }
    let prev_digit = i > 0 && bytes[i - 1].is_ascii_digit();
    let next_digit = i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit();
    !(prev_digit && next_digit)
}

fn sentence_containing(text: &str, byte_pos: usize) -> &str {
    let safe_pos = byte_pos.min(text.len());
    let bytes = text.as_bytes();
    let mut start = 0usize;
    for i in (0..safe_pos).rev() {
        if matches!(bytes[i], b'\n' | b'!' | b'?' | b';') || is_sentence_period(bytes, i) {
            start = i + 1;
            break;
        }
    }
    let mut end = text.len();
    for i in safe_pos..bytes.len() {
        if matches!(bytes[i], b'\n' | b'!' | b'?' | b';') || is_sentence_period(bytes, i) {
            end = i + 1;
            break;
        }
    }
    text.get(start..end).unwrap_or(text).trim()
}

fn extract_operand(fragment: &str, take_last: bool) -> Option<(f64, String, String)> {
    let mut cands: Vec<(usize, f64, String, String)> = Vec::new();
    for m in units::extract_measures_spanned(fragment) {
        cands.push((m.start, m.value, m.unit, m.raw));
    }
    // Also scan bare finite numbers (e.g. `10 * 5 = 99`) not covered by unit-tagged spans.
    let bytes = fragment.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit()
            && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_'))
            && let Some((v, len)) = units::number_prefix(&fragment[i..])
        {
            let covered = cands.iter().any(|(s, _, _, r)| i >= *s && i < *s + r.len());
            if !covered {
                cands.push((i, v, "1".into(), fragment[i..i + len].to_owned()));
            }
            i += len;
        } else {
            i += 1;
        }
    }
    cands.sort_by_key(|c| c.0);
    let chosen = if take_last {
        cands.pop()
    } else {
        cands.into_iter().next()
    }?;
    Some((chosen.1, chosen.2, chosen.3))
}

fn check_inline_arithmetic(answer: &str) -> Vec<Value> {
    // Detect explicit `A * B = C` or `A / B = C` inline checks and verify deterministically.
    let mut errors = Vec::new();
    for seg in answer.split(['\n', ';']) {
        for clause in seg.split(". ") {
            let Some((lhs, rhs)) = clause.split_once('=') else {
                continue;
            };
            let lhs_trim = lhs.trim();
            let rhs_trim = rhs.trim();
            let op = if lhs_trim.contains('×') {
                Some(('×', '*'))
            } else if lhs_trim.contains('*') {
                Some(('*', '*'))
            } else if lhs_trim.contains('/') {
                Some(('/', '/'))
            } else {
                None
            };
            let Some((sym, norm_op)) = op else {
                continue;
            };
            let parts: Vec<&str> = lhs_trim.rsplitn(2, sym).collect();
            if parts.len() != 2 {
                continue;
            }
            let a_op = extract_operand(parts[1], true);
            let b_op = extract_operand(parts[0], false);
            let c_op = extract_operand(rhs_trim, false);
            if let (Some((av_raw, au, _)), Some((bv_raw, bu, _)), Some((cv, cu, craw))) =
                (a_op, b_op, c_op)
            {
                let av = if au == "%" { av_raw / 100.0 } else { av_raw };
                let bv = if bu == "%" { bv_raw / 100.0 } else { bv_raw };
                let calc = if norm_op == '*' {
                    av * bv
                } else if bv.abs() > 1e-12 {
                    av / bv
                } else {
                    continue;
                };
                let target = if cu == "%" { cv / 100.0 } else { cv };
                if calc.is_finite() && target.is_finite() && target.abs() > 1e-9 {
                    let rel_err = (calc - target).abs() / target.abs().max(calc.abs()).max(1e-9);
                    let pct_equiv =
                        cu == "%" && (calc * 100.0 - cv).abs() / cv.abs().max(1e-9) <= 0.08;
                    if rel_err > 0.08 && !pct_equiv {
                        errors.push(json!({
                            "line": clip(clause.trim(), 160),
                            "lhs_calc": calc,
                            "rhs_claimed": craw,
                            "relative_diff": (rel_err * 1000.0).round() / 1000.0
                        }));
                    }
                }
            }
        }
    }
    errors
}

/// Compare & audit a draft against both Grounded AND Signal records, checking subject/unit match,
/// unmarked estimates, inline arithmetic, `net_of` double-deduction, and `surrogate_of` leaps (H2).
pub fn compare(s: &State, d: &Dossier, answer: &str) -> Value {
    let lower = answer.to_lowercase();
    let mut mismatches = Vec::new();
    let mut signal_mismatches = Vec::new();
    let mut value_only_matches = Vec::new();
    let mut unmarked_estimates = Vec::new();

    let mut verified_obs = Vec::new();
    let mut signal_obs = Vec::new();
    for c in &d.evidence_overview {
        let Some(st) = s.statements.get(&c.id) else {
            continue;
        };
        let mut ent_words: BTreeSet<String> = subject_tokens(&st.text);
        if let Some(m_key) = st
            .qualifiers
            .get("metric")
            .or_else(|| st.qualifiers.get("attribute"))
        {
            ent_words.extend(subject_tokens(m_key));
        }
        let obs = units::observations(st);
        for m in obs {
            if c.tag == EpistemicTag::Grounded {
                verified_obs.push((st, m, ent_words.clone()));
            } else if matches!(c.tag, EpistemicTag::Signal | EpistemicTag::Contested) {
                signal_obs.push((st, m, ent_words.clone()));
            }
        }
    }

    let mut covered_spans: Vec<(usize, usize)> = Vec::new();
    let mut confirmed_spans: BTreeSet<(usize, usize)> = BTreeSet::new();

    for draft in units::extract_measures_spanned(answer) {
        let Ok(to) = units::parse_unit(&draft.unit) else {
            continue;
        };
        covered_spans.push((draft.start, draft.end));
        let clause = sentence_containing(answer, draft.start);
        let clause_words = subject_tokens(clause);

        let mut verified_alts = Vec::new();
        let mut recorded_alts = Vec::new();
        let mut agrees_verified = false;
        let mut agrees_signal = false;
        let mut agrees_value_only = false;

        for (is_verified, pool) in [(true, &verified_obs), (false, &signal_obs)] {
            for (st, obs, st_words) in pool {
                let Ok(from) = units::parse_unit(&obs.unit) else {
                    continue;
                };
                let Ok(x) = units::convert(
                    units::Interval {
                        lo: obs.value,
                        hi: obs.value,
                    },
                    &from,
                    &to,
                ) else {
                    continue;
                };
                let subject_overlap = clause_words.intersection(st_words).count() >= 1;
                let value_eq =
                    (x.lo - draft.value).abs() <= 1e-6 * x.lo.abs().max(draft.value.abs()).max(1.0);
                if value_eq {
                    if subject_overlap {
                        if is_verified {
                            agrees_verified = true;
                        } else {
                            agrees_signal = true;
                        }
                    } else {
                        agrees_value_only = true;
                    }
                } else if subject_overlap {
                    let alt = json!({
                        "statement": st.id,
                        "status": if is_verified { "verified_grounded" } else { "recorded_unverified_signal" },
                        "value": x.lo,
                        "unit": draft.unit,
                        "text": st.text
                    });
                    if is_verified {
                        verified_alts.push(alt);
                    } else {
                        recorded_alts.push(alt);
                    }
                }
            }
        }

        if agrees_verified || agrees_signal {
            confirmed_spans.insert((draft.start, draft.end));
        } else if agrees_value_only {
            value_only_matches.push(json!({
                "draft": draft.raw,
                "unit": draft.unit,
                "note": "value+unit matched a vault number, but clause subject did not overlap"
            }));
        } else {
            if !verified_alts.is_empty() {
                mismatches.push(json!({
                    "draft": {"value": draft.value, "unit": draft.unit, "raw": draft.raw},
                    "verified_alternatives": verified_alts
                }));
            } else if !recorded_alts.is_empty() {
                signal_mismatches.push(json!({
                    "draft": {"value": draft.value, "unit": draft.unit, "raw": draft.raw},
                    "recorded_alternatives": recorded_alts
                }));
            } else if !has_estimate_marker(clause) {
                unmarked_estimates.push(json!({
                    "raw": draft.raw,
                    "clause": clip(clause, 140),
                    "note": "number not found in vault and clause has no explicit estimate/formula cue"
                }));
            }
        }
    }

    // H2: Check unconfirmed numbers by normalized (value, dim) and span, NOT bare string equality ("5%" != "5").
    let mut vault_bare_numbers = BTreeSet::new();
    for (st, _, _) in verified_obs.iter().chain(signal_obs.iter()) {
        for n in entail::numbers(&st.text) {
            vault_bare_numbers.insert(n);
        }
    }
    let unconfirmed: Vec<String> = units::extract_measures_spanned(answer)
        .into_iter()
        .filter(|m| !confirmed_spans.contains(&(m.start, m.end)))
        .map(|m| m.raw)
        .collect();

    // Post-Draft Accounting & Surrogate Relation Lints (`net_of` & `surrogate_of`).
    let mut double_deduction_warnings = Vec::new();
    let mut surrogate_leap_warnings = Vec::new();
    let mut net_rules: Vec<(String, Vec<String>)> = Vec::new();
    let mut sur_rules: Vec<(String, String)> = Vec::new();
    if let Some(q) = &d.inquiry {
        let l = crate::lens::for_inquiry(s, q);
        if let Some(rel) = l.relations {
            net_rules.extend(rel.net_of);
            sur_rules.extend(rel.surrogate_of);
        }
    }
    for m in s.measurements.values() {
        if !m.net_of.is_empty() {
            net_rules.push((
                m.metric.to_ascii_lowercase(),
                m.net_of.iter().cloned().collect(),
            ));
        }
        if let Some(end) = &m.surrogate_of {
            sur_rules.push((m.metric.to_ascii_lowercase(), end.to_ascii_lowercase()));
        }
    }
    for line in answer.lines() {
        let ll = line.to_ascii_lowercase();
        for (metric, deducted) in &net_rules {
            let m_key = metric.replace('_', " ");
            if (ll.contains(&m_key) || ll.contains(metric.as_str()))
                && deducted.iter().any(|d_item| {
                    ll.contains(&d_item.replace('_', " ")) || ll.contains(d_item.as_str())
                })
                && (ll.contains("차감")
                    || ll.contains("빼")
                    || ll.contains("비교")
                    || ll.contains("허들")
                    || ll.contains("subtract")
                    || ll.contains("minus")
                    || ll.contains("hurdle")
                    || ll.contains('/'))
            {
                double_deduction_warnings.push(json!({
                    "metric": metric,
                    "already_deducted": deducted,
                    "line": clip(line.trim(), 160),
                    "warning": "Check for double-deduction: metric is already net of component."
                }));
            }
        }
        for (sur, end) in &sur_rules {
            let s_key = sur.replace('_', " ");
            let e_key = end.replace('_', " ");
            if (ll.contains(&s_key) || ll.contains(sur.as_str()))
                && (ll.contains(&e_key) || ll.contains(end.as_str()))
                && !has_estimate_marker(line)
                && !ll.contains("구분")
                && !ll.contains("아니다")
                && !ll.contains("not ")
                && !ll.contains("distinct")
            {
                surrogate_leap_warnings.push(json!({
                    "surrogate": sur,
                    "endpoint": end,
                    "line": clip(line.trim(), 160),
                    "warning": "Verify surrogate is not equated with final endpoint without bridge evidence."
                }));
            }
        }
    }
    let inline_arithmetic_errors = check_inline_arithmetic(answer);

    let missed: Vec<_> = d
        .complication
        .crux
        .iter()
        .filter(|c| {
            !answer.contains(c.id.as_str())
                && !(addressed(answer, &c.reading_a) && addressed(answer, &c.reading_b))
        })
        .collect();
    let contested: Vec<_> = d
        .complication
        .contested
        .iter()
        .filter(|c| !addressed(answer, &c.text))
        .collect();
    let clusters: Vec<_> = d
        .situation
        .cluster_labels
        .iter()
        .filter(|label| !lower.contains(&label.to_lowercase()))
        .collect();
    let _ = (covered_spans, vault_bare_numbers);
    json!({
        "query": d.query,
        "numeric_mismatches": mismatches,
        "recorded_signal_mismatches": signal_mismatches,
        "value_only_matches": value_only_matches,
        "unconfirmed_numbers": unconfirmed,
        "unmarked_estimates": unmarked_estimates,
        "inline_arithmetic_errors": inline_arithmetic_errors,
        "double_deduction_warnings": double_deduction_warnings,
        "surrogate_leap_warnings": surrogate_leap_warnings,
        "missed_crux": missed,
        "missed_contested": contested,
        "missed_clusters": clusters,
        "flip_conditions": d.flip_conditions,
        "distant_analogies": d.distant_analogies
    })
}

pub fn estimated_tokens(text: &str) -> usize {
    let ascii = text.bytes().filter(u8::is_ascii).count();
    ascii.div_ceil(4) + text.chars().filter(|c| !c.is_ascii()).count()
}

fn objective(step: &str) -> Result<&'static str, String> {
    match step {
        "pin" => Ok("Pin down one disputed claim or variable."),
        "specify" => Ok("Specify observable values, units, time and scope."),
        "locate" => Ok("Locate primary text and check independent origins."),
        "check" => Ok("Recompute this value and check its span."),
        "challenge" => Ok("Find the observation that separates the readings."),
        "return" => Ok("Return the result and any remaining uncertainty."),
        _ => Err("unknown drill step".into()),
    }
}

pub fn drill(store: &Store, s: &State, d: &Dossier, step: &str) -> Result<Value, String> {
    let objective = objective(step)?;
    let focus = d.complication.crux.first();
    if d.query.starts_with("fnd_") && focus.is_none_or(|c| c.id.as_str() != d.query) {
        return Err("unknown crux id".into());
    }
    let fallback = d.evidence_overview.first();
    let ids: Vec<_> = if let Some(c) = focus {
        c.shared_evidence.iter().take(2).cloned().collect()
    } else {
        fallback.iter().map(|c| c.id.clone()).collect()
    };
    let mut spans = Vec::new();
    let mut scope = Vec::new();
    let mut roots = BTreeSet::new();
    let map = causal::canonical_sources(s);
    for id in &ids {
        let Some(st) = s.statements.get(id) else {
            continue;
        };
        if let Some(ev) = store
            .evidence(id)
            .map_err(|e| e.to_string())?
            .into_iter()
            .next()
        {
            if let Some(root) = map.get(&ev.source) {
                roots.insert(root.clone());
            }
            let source = s
                .sources
                .get(&ev.source)
                .map(causal::source_label)
                .unwrap_or_default();
            spans.push((id, ev, source));
        }
        scope.push(json!({"unit":st.qualifiers.get("unit").map(|u|clip(u,24)).or_else(||units::observations(st).first().map(|m|clip(&m.unit,24))),
            "basis":st.qualifiers.get("basis").map(|u|clip(u,40)),"from":st.valid_from,"to":st.valid_to}));
    }
    let check = focus.map_or(
        "What independent measurement would change this reading?",
        |c| &c.distinguishing_observation,
    );
    for budget in [200, 120, 64, 32, 12, 0] {
        let crux = if let Some(c) = focus {
            json!({"id":c.id,"title":clip(&c.title,budget),"reading_a":clip(&c.reading_a,budget),"reading_b":clip(&c.reading_b,budget),
            "disputed_factor":clip(&c.disputed_factor,budget/2),"open_alternative_slot":true})
        } else {
            json!({"variable":clip(fallback.map_or(d.query.as_str(),|c|c.text.as_str()),budget)})
        };
        let evidence:Vec<_>=spans.iter().take(if budget==0{0}else{2}).map(|(id,ev,source)|{
            let quote=clip(&ev.quote,budget);
            json!({"statement":id,"source":ev.source,"source_name":clip(source,56),"quote":quote,
                "span":{"start":ev.span.start,"end":ev.span.start+quote.len() as u32}})
        }).collect();
        let mut packet = json!({"step":step,"objective":objective,"focus_crux":crux,"direct_verbatim_evidence":evidence,
            "independent_clusters":roots.len(),"units_and_scope":if budget==0{&[][..]}else{&scope[..]},
            "open_checks":[clip(check,budget.min(96))],"allowed_exits":["resolve","unknown","fork","new_hypothesis","free_explore"],
            "estimated_tokens":900});
        let size = estimated_tokens(&packet.to_string());
        if size <= 900 {
            packet["estimated_tokens"] = json!(size);
            return Ok(packet);
        }
    }
    Err("drill packet exceeds budget".into())
}

pub fn branches(d: &Dossier) -> Value {
    let mut choices = Vec::new();
    if let Some(c) = d.complication.crux.first() {
        choices.push(json!({"direction":"crux","objective":c.distinguishing_observation,"diagnosticity":c.diagnosticity,
            "evidence":c.shared_evidence,"cost":"local · 0","finding":c.id}));
    }
    let gap = d
        .unknowns_and_gaps
        .iter()
        .find(|g| {
            matches!(
                g.axis.as_str(),
                "PartitionGap" | "SingleChildBranch" | "MultiParentOverlap"
            )
        })
        .or_else(|| d.unknowns_and_gaps.first());
    choices.push(json!({"direction":"tree_gap","objective":gap.map_or("Map a missing alternative",|g|&g.query),
        "diagnosticity":gap.map_or(0.3,|g|g.score.min(1.)),"evidence":gap.map(|g|&g.evidence).cloned().unwrap_or_default(),"cost":"local · 0"}));
    if let Some(m) = d.distant_analogies.first() {
        choices.push(json!({"direction":"distant_analogy","objective":format!("Test transfer from {} to {}",m["left_name"],m["right_name"]),
            "diagnosticity":m["score"],"evidence":m["examples"],"cost":"local · 0"}));
    }
    choices.push(json!({"direction":"counter_search","objective":format!("{} counterexample or independent replication",d.query),
        "diagnosticity":if d.situation.independent_clusters<2 {0.72}else{0.48},"evidence":d.situation.cluster_labels,"cost":"low · optional external search"}));
    choices.sort_by(|a, b| {
        b["diagnosticity"]
            .as_f64()
            .unwrap_or(0.)
            .total_cmp(&a["diagnosticity"].as_f64().unwrap_or(0.))
    });
    json!({"directions":choices,"recommended":choices[0]["direction"],"question":"어느 방향을 깊게 조사할까요?"})
}
