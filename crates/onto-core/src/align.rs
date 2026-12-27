//! Number-blind, closed-choice alignment. No claim is a ledger event.
//! The audit key stays outside the input hashed for the proposer.
use crate::{
    balance::{self, Finding},
    conservation::{Analysis, Coverage},
    extract::contains_bounded_literal,
    facet,
    model::*,
    near::{self, NearMissKind},
    pack,
    quantity::{self, Index, Slot},
    quotient::name_key,
    store::sha256_hex,
    worlds::{self, Worlds},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const DEFAULT_ALPHA: f64 = 0.10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BridgeRelation {
    SameEntity,
    SameMeasure,
    BasisIsProvenance,
}
use BridgeRelation::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BridgeClaim {
    pub id: String,
    pub relation: BridgeRelation,
    pub left: String,
    pub right: String,
    pub entity: Option<EntityId>,
    pub evidence_for: Vec<StatementId>,
    pub evidence_against: Vec<StatementId>,
    pub proposers: Vec<String>,
    pub masked_input_sha256: String,
    pub closed_elsewhere: Vec<String>,
    pub retracted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaskedCandidate {
    pub id: String,
    pub masked_quote: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaskedPrompt {
    pub task_id: String,
    pub relation: BridgeRelation,
    pub target_masked_quote: String,
    pub candidates: Vec<MaskedCandidate>,
    /// Audit metadata. Exclude this field when presenting the blind question.
    pub decoy_ids: Vec<String>,
    pub masked_input_sha256: String,
}

impl MaskedPrompt {
    /// Exactly the fields seen by the proposer. Identifiers do not encode
    /// a label, a value, a source name or the position of the genuine pair.
    pub fn blind_input(&self) -> serde_json::Value {
        serde_json::json!({"task_id":self.task_id,"relation":self.relation,
            "target_masked_quote":self.target_masked_quote,"candidates":self.candidates})
    }
}

fn is_cjk_numeral(c: char) -> bool {
    matches!(
        c,
        '零' | '〇'
            | '一'
            | '二'
            | '三'
            | '四'
            | '五'
            | '六'
            | '七'
            | '八'
            | '九'
            | '十'
            | '百'
            | '千'
            | '萬'
            | '億'
            | '兆'
    )
}

fn is_ko_numeral_char(c: char) -> bool {
    matches!(
        c,
        '영' | '일'
            | '이'
            | '삼'
            | '사'
            | '오'
            | '육'
            | '칠'
            | '팔'
            | '구'
            | '십'
            | '백'
            | '천'
            | '만'
            | '억'
            | '조'
    )
}

const SPELLED_NUMBERS: &[&str] = &[
    "zero",
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
    "twenty",
    "thirty",
    "forty",
    "fifty",
    "sixty",
    "seventy",
    "eighty",
    "ninety",
    "hundred",
    "thousand",
    "million",
    "billion",
    "trillion",
];

fn is_scale_token(w: &str) -> bool {
    let low = w.to_ascii_lowercase();
    matches!(
        low.as_str(),
        "thousand"
            | "million"
            | "billion"
            | "trillion"
            | "k"
            | "m"
            | "b"
            | "bn"
            | "mn"
            | "mm"
            | "tn"
            | "만"
            | "억"
            | "조"
            | "천"
            | "백"
            | "십"
            | "천억"
            | "백억"
            | "십억"
            | "백만"
            | "천만"
            | "십만"
            | "萬"
            | "億"
            | "兆"
            | "千"
            | "百"
            | "十"
    )
}

fn has_cjk_or_ko_numeral(text: &str) -> bool {
    if text.chars().any(is_cjk_numeral) {
        return true;
    }
    let mut ko_run = 0usize;
    for c in text.chars() {
        if is_ko_numeral_char(c) {
            ko_run += 1;
            if ko_run >= 2 {
                return true;
            }
        } else {
            ko_run = 0;
        }
    }
    false
}

fn mask_spelled_english_numbers(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut word = String::new();
    let flush = |w: &mut String, out: &mut String| {
        if !w.is_empty() {
            if SPELLED_NUMBERS.contains(&w.to_ascii_lowercase().as_str()) {
                out.push('▢');
            } else {
                out.push_str(w);
            }
            w.clear();
        }
    };
    for c in text.chars() {
        if c.is_ascii_alphabetic() {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

fn scrub_mask_clues(s: &str) -> String {
    // 1. First collapse space-separated `▢ ▢ ▢` runs and scrub adjacent scale words
    //    (e.g. `1 234 567` -> `▢`, `▢ billion` -> `▢`, `▢조 ▢천억` -> `▢`).
    let mut collapsed = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(pos) = rest.find('▢') {
        let head = &rest[..pos];
        if collapsed.ends_with('▢') && head.chars().all(char::is_whitespace) {
            // drop intervening spaces and duplicate mask
        } else {
            collapsed.push_str(head);
            collapsed.push('▢');
        }
        rest = &rest[pos + '▢'.len_utf8()..];
        loop {
            let trimmed = rest.trim_start_matches(' ');
            let word_end = trimmed
                .char_indices()
                .take_while(|(_, ch)| ch.is_alphabetic())
                .last()
                .map_or(0, |(idx, ch)| idx + ch.len_utf8());
            if word_end > 0 && is_scale_token(&trimmed[..word_end]) {
                rest = &trimmed[word_end..];
                rest = rest.trim_start_matches(['%', '‰']);
            } else {
                break;
            }
        }
    }
    collapsed.push_str(rest);
    // 2. Now strip currency / sign / percentage / parenthetical clues touching `▢` (including `($▢)`).
    let chars: Vec<char> = collapsed.chars().collect();
    let mut out = String::with_capacity(collapsed.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '(' {
            let mut j = i + 1;
            while j < chars.len()
                && matches!(
                    chars[j],
                    ' ' | '$' | '€' | '£' | '¥' | '₩' | '+' | '-' | '−'
                )
            {
                j += 1;
            }
            if j < chars.len() && chars[j] == '▢' {
                let mut k = j + 1;
                while k < chars.len() && matches!(chars[k], ' ' | '%' | '‰') {
                    k += 1;
                }
                if k < chars.len() && chars[k] == ')' {
                    out.push('▢');
                    i = k + 1;
                    continue;
                }
            }
        }
        if matches!(c, '$' | '€' | '£' | '¥' | '₩')
            && chars
                .get(i + 1)
                .is_some_and(|&n| n == '▢' || (n == ' ' && chars.get(i + 2) == Some(&'▢')))
        {
            i += 1;
            if chars.get(i) == Some(&' ') {
                i += 1;
            }
            continue;
        }
        if matches!(c, '%' | '‰') && out.ends_with('▢') {
            i += 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

/// Erase the literal, including its unit when written verbatim, and every
/// remaining numeric token (dates, identifiers, exponents, Unicode digits),
/// plus touching currency/percent/scale/sign clues and consecutive mask runs.
/// Refuse to release a quote if even one scoped raw or spelled numeral survived.
pub fn mask_numbers(quote: &str, raws: &[&str]) -> Result<String, String> {
    let mut spans: Vec<_> = raws
        .iter()
        .filter(|raw| !raw.is_empty())
        .flat_map(|raw| quote.match_indices(*raw).map(|(i, s)| (i, i + s.len())))
        .collect();
    spans.sort_unstable();
    let mut scrubbed = String::new();
    let mut end = 0;
    for (lo, hi) in spans {
        if lo >= end {
            scrubbed.push_str(&quote[end..lo]);
            scrubbed.push('▢');
        }
        end = end.max(hi);
    }
    scrubbed.push_str(&quote[end..]);
    let mut out = String::new();
    let mut it = scrubbed.chars().peekable();
    // A shorter raw can sit inside a longer number, or in a date. Treat
    // its placeholder as part of the run to conceal the original length.
    let numeric = |c: char| c == '▢' || c.is_numeric();
    while let Some(c) = it.next() {
        let signed = matches!(c, '+' | '-' | '−' | '–' | '－')
            && (it.peek().copied().is_some_and(numeric)
                || matches!(it.peek(), Some('.' | ',')) && it.clone().nth(1).is_some_and(numeric));
        let fraction = matches!(c, '.' | ',') && it.peek().copied().is_some_and(numeric);
        if !numeric(c) && !signed && !fraction {
            out.push(c);
            continue;
        }
        out.push('▢');
        while let Some(&next) = it.peek() {
            if matches!(next, 'e' | 'E')
                && matches!(it.clone().nth(1), Some('+' | '-' | '−'))
                && it.clone().nth(2).is_some_and(numeric)
            {
                it.next();
                it.next();
            } else if numeric(next)
                || matches!(
                    next,
                    '.' | ',' | '_' | '/' | ':' | '-' | '−' | 'e' | 'E' | '+' | '٫' | '٬'
                ) && it.clone().nth(1).is_some_and(numeric)
            {
                it.next();
            } else {
                break;
            }
        }
    }
    let out = scrub_mask_clues(&mask_spelled_english_numbers(&out));
    if out.chars().any(char::is_numeric)
        || has_cjk_or_ko_numeral(&out)
        || raws.iter().any(|raw| contains_bounded_literal(&out, raw))
    {
        return Err("alignment masking failed; no quote released".into());
    }
    Ok(out)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Calibration {
    pub trials: usize,
    pub false_accepts: usize,
}
impl Calibration {
    pub fn upper_bound(&self) -> f64 {
        upper_bound_95(self.trials, self.false_accepts)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalibrationTable {
    pub same_entity: Calibration,
    pub same_measure: Calibration,
    pub basis_is_provenance: Calibration,
}

impl CalibrationTable {
    pub fn get(&self, r: BridgeRelation) -> Calibration {
        match r {
            SameEntity => self.same_entity,
            SameMeasure => self.same_measure,
            BasisIsProvenance => self.basis_is_provenance,
        }
    }
    pub fn record(&mut self, r: BridgeRelation, false_accept: bool) {
        let c = match r {
            SameEntity => &mut self.same_entity,
            SameMeasure => &mut self.same_measure,
            BasisIsProvenance => &mut self.basis_is_provenance,
        };
        c.trials = c.trials.saturating_add(1);
        c.false_accepts = c.false_accepts.saturating_add(usize::from(false_accept));
    }
}

fn log_binomial_cdf(n: usize, k: usize, p: f64) -> f64 {
    let log_q = (-p).ln_1p();
    let mut term = (n as f64) * log_q;
    let mut sum = term;
    for i in 1..=k {
        term += ((n - i + 1) as f64 / i as f64).ln() + p.ln() - log_q;
        // log-sum-exp avoids underflow of (1-p)^n for large samples.
        sum = sum.max(term) + (-(sum - term).abs()).exp().ln_1p();
    }
    sum
}

/// Invert the exact binomial tail. The high end of the bisection is
/// returned so rounding the last interval cannot buy additional budget.
pub fn upper_bound_95(trials: usize, false_accepts: usize) -> f64 {
    if trials == 0 || false_accepts >= trials {
        return 1.0;
    }
    if false_accepts == 0 {
        return -(0.05_f64.ln() / trials as f64).exp_m1();
    }
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..64 {
        let p = (lo + hi) / 2.0;
        if p == lo || p == hi {
            break;
        }
        let below = if false_accepts <= trials / 2 {
            log_binomial_cdf(trials, false_accepts, p) > 0.05_f64.ln()
        } else {
            log_binomial_cdf(trials, trials - false_accepts - 1, 1.0 - p) < 0.95_f64.ln()
        };
        if below {
            lo = p;
        } else {
            hi = p;
        }
    }
    hi
}

pub fn within_budget(risk_bounds: &[f64], alpha: f64) -> bool {
    (0.0..=1.0).contains(&alpha)
        && risk_bounds.iter().all(|v| (0.0..=1.0).contains(v))
        && risk_bounds.iter().sum::<f64>() <= alpha
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ProvenanceShift {
    pub entity: EntityId,
    pub metric: String,
    pub from_period: String,
    pub from_note: String,
    pub to_period: String,
    pub to_note: String,
    pub statements: Vec<StatementId>,
}

/// A change in stated provenance is a clue, not a verdict on either source.
/// Never compare different clocks, protected statuses or conflicted notes.
pub(crate) fn shifts(
    index: &Index<'_>,
    evidence: Option<&BTreeSet<StatementId>>,
) -> Vec<ProvenanceShift> {
    type Notes = BTreeMap<String, BTreeSet<StatementId>>;
    let mut series = BTreeMap::<_, BTreeMap<crate::period::Period, Notes>>::new();
    for (k, rows) in &index.slots {
        if !matches!(k.kind, "stock" | "flow") {
            continue;
        }
        let Some(p) = crate::period::parse_key(&k.period).map(|p| p.period) else {
            continue;
        };
        let Some(clock) = crate::gates::cadence(p) else {
            continue;
        };
        let mut key = k.clone();
        key.period.clear();
        key.basis = facet::reality(&k.basis)
            .into_iter()
            .collect::<Vec<_>>()
            .join(" ");
        if k.kind == "stock" {
            key.metric = quantity::stock_name(&k.metric).0.into();
        }
        let notes = series
            .entry((key, clock))
            .or_default()
            .entry(p)
            .or_default();
        for row in rows {
            let note = row.m.basis.as_deref().unwrap_or("").trim();
            notes
                .entry(note.to_owned())
                .or_default()
                .insert(row.m.statement.clone());
        }
    }
    let mut out = vec![];
    for ((k, _), dates) in series {
        let dates: Vec<_> = dates.into_iter().collect();
        for pair in dates.windows(2) {
            let [(from, a), (to, b)] = pair else { continue };
            if a.len() != 1 || b.len() != 1 {
                continue;
            }
            let Some((old, ids)) = a.first_key_value() else {
                continue;
            };
            let Some((new, next)) = b.first_key_value() else {
                continue;
            };
            if old.is_empty() || new.is_empty() || name_key(old) == name_key(new) {
                continue;
            }
            if let Some(allowed) = evidence
                && (ids.is_disjoint(allowed) || next.is_disjoint(allowed))
            {
                continue;
            }
            out.push(ProvenanceShift {
                entity: k.entity.clone(),
                metric: k.metric.clone(),
                from_period: from.key(),
                from_note: old.clone(),
                to_period: to.key(),
                to_note: new.clone(),
                statements: ids.union(next).cloned().collect(),
            });
        }
    }
    out
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BridgeResponse {
    pub task_id: String,
    pub masked_input_sha256: String,
    /// None means abstention. A decoy choice is a failed trial, never a claim.
    pub candidate_id: Option<String>,
    pub proposer: String,
    #[serde(default)]
    pub retracted: bool,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Audit {
    pub calibration: CalibrationTable,
    /// One-sided bounds, including relations without an accepted claim.
    pub upper_bounds_95: BTreeMap<BridgeRelation, f64>,
    pub claims: Vec<BridgeClaim>,
    pub accepted_decoys: Vec<String>,
    pub abstained: usize,
}

struct Task {
    prompt: MaskedPrompt,
    claim: BridgeClaim,
    // A statement may quote several unrelated measurements. Retain the
    // exact witnesses selected for this choice outside the blind input.
    witnesses: BTreeSet<MeasurementId>,
}

struct Entry<'a> {
    slot: &'a Slot,
    measurement: &'a MeasurementId,
    statement: &'a StatementId,
    quote: String,
}

fn identity_candidate(s: &State, a: &EntityId, b: &EntityId) -> bool {
    let (Some(x), Some(y)) = (s.entities.get(a), s.entities.get(b)) else {
        return false;
    };
    let known = |v: &str| !matches!(v.trim(), "" | "unknown");
    let pair = |l: &EntityId, r: &EntityId| l == a && r == b || l == b && r == a;
    if known(&x.kind) && known(&y.kind) && !x.kind.eq_ignore_ascii_case(&y.kind)
        || s.identities
            .values()
            .any(|i| pair(&i.a, &i.b) && i.relation == IdentityRelation::DistinctFrom)
        || s.links.values().any(|l| {
            pair(&l.src, &l.dst)
                && matches!(
                    l.family,
                    LinkFamily::PartOf | LinkFamily::IsA | LinkFamily::Contrasts
                )
        })
    {
        return false;
    }
    let mut common = false;
    for (key, value) in &x.external_ids {
        if let Some(other) = y.external_ids.get(key)
            && !value.trim().is_empty()
            && !other.trim().is_empty()
        {
            if !value.trim().eq_ignore_ascii_case(other.trim()) {
                return false;
            }
            common = true;
        }
    }
    let left = name_key(&x.name);
    let right = name_key(&y.name);
    common
        || x.aliases.iter().any(|v| name_key(v) == right)
        || y.aliases.iter().any(|v| name_key(v) == left)
        || left
            .split_whitespace()
            .any(|w| w.chars().count() >= 3 && right.split_whitespace().any(|v| w == v))
}

fn digest(parts: impl Serialize) -> Result<String, String> {
    Ok(sha256_hex(
        &serde_json::to_vec(&parts).map_err(|e| e.to_string())?,
    ))
}

struct Pair<'a> {
    relation: BridgeRelation,
    left: String,
    right: String,
    target: &'a Entry<'a>,
    others: Vec<&'a Entry<'a>>,
    negative_control: bool,
}

impl Pair<'_> {
    fn task(&self, seed: &str, entries: &[Entry<'_>]) -> Result<Option<Task>, String> {
        let Some(first) = self.others.first() else {
            return Ok(None);
        };
        let mut evidence_for = vec![self.target.statement.clone()];
        evidence_for.extend(self.others.iter().map(|v| v.statement.clone()));
        evidence_for.sort();
        evidence_for.dedup();
        if evidence_for.len() < 2 {
            return Ok(None);
        }
        let id = digest((seed, self.relation, &self.left, &self.right, &evidence_for))?;
        let candidate = self
            .others
            .iter()
            .map(|v| v.quote.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        // Replace just one witness, so a multi-quote question cannot be
        // answered from the number of passages in a candidate.
        // H1: Every task (including negative controls) must present the same closed choice
        // cardinality (2), and prefer same-entity sibling slots over foreign entities as decoys.
        let mut choices = Vec::new();
        for e in entries {
            if e.slot.dim != first.slot.dim
                || evidence_for.contains(e.statement)
                || e.quote == first.quote
                || e.quote == self.target.quote
            {
                continue;
            }
            let foreign =
                e.slot.entity != first.slot.entity && e.slot.entity != self.target.slot.entity;
            let sibling = e.slot.entity == first.slot.entity
                && e.slot.metric != first.slot.metric
                && e.slot.metric != self.target.slot.metric;
            if !foreign && !(sibling && self.relation != SameEntity) {
                continue;
            }
            choices.push((
                (
                    foreign,
                    e.slot.period != first.slot.period,
                    e.slot.kind != first.slot.kind,
                ),
                e,
            ));
        }
        let Some(best) = choices.iter().map(|(key, _)| *key).min() else {
            return Ok(None);
        };
        choices.retain(|(key, _)| *key == best);
        let n = usize::from_str_radix(&id[..8], 16).map_err(|e| e.to_string())?;
        let other = choices[n % choices.len()].1;
        let alt_decoy = std::iter::once(other.quote.as_str())
            .chain(self.others.iter().skip(1).map(|e| e.quote.as_str()))
            .collect::<Vec<_>>()
            .join("\n");
        if alt_decoy == candidate {
            return Ok(None);
        }
        let masked = |quote: String| -> Result<MaskedCandidate, String> {
            Ok(MaskedCandidate {
                id: digest((&id, &quote))?,
                masked_quote: quote,
            })
        };
        let control = masked(alt_decoy)?;
        let second = masked(candidate)?;
        let mut decoy_ids = vec![control.id.clone()];
        if self.negative_control {
            decoy_ids.push(second.id.clone());
            decoy_ids.sort();
        }
        let mut candidates = vec![control, second];
        candidates.sort_by(|a, b| a.id.cmp(&b.id));
        let mut prompt = MaskedPrompt {
            task_id: id.clone(),
            relation: self.relation,
            target_masked_quote: self.target.quote.clone(),
            candidates,
            decoy_ids,
            masked_input_sha256: String::new(),
        };
        prompt.masked_input_sha256 = digest(prompt.blind_input())?;
        let claim = BridgeClaim {
            id: format!("bridge_{id}"),
            relation: self.relation,
            left: self.left.clone(),
            right: self.right.clone(),
            entity: Some(self.target.slot.entity.clone()),
            evidence_for,
            evidence_against: vec![],
            proposers: vec![],
            masked_input_sha256: prompt.masked_input_sha256.clone(),
            closed_elsewhere: vec![],
            retracted: false,
        };
        let witnesses = std::iter::once(self.target)
            .chain(self.others.iter().copied())
            .map(|e| e.measurement.clone())
            .collect();
        Ok(Some(Task {
            prompt,
            claim,
            witnesses,
        }))
    }
}

fn tasks(s: &State, scope: Option<&InquiryId>, a: &Analysis<'_>) -> Result<Vec<Task>, String> {
    let index = &a.index;
    let report = near::from_analysis(s, scope, a, &[]);
    let raws: Vec<_> = s
        .measurements
        .values()
        .filter(|m| crate::horizon::within(s, &m.statement, scope))
        .map(|m| m.raw.as_str())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let docs = crate::conservation::census_sources(s, scope);
    let seed = digest(
        docs.keys()
            .filter_map(|id| s.sources.get(id).map(|src| (id, &src.text_sha256)))
            .collect::<Vec<_>>(),
    )?;
    let mut entries = Vec::new();
    for (slot, rows) in &index.slots {
        for row in rows {
            let statement = &row.m.statement;
            let Some(st) = s.statements.get(statement) else {
                continue;
            };
            let Some(ev) = st.evidence.iter().find(|e| {
                e.stance == Stance::Supports
                    && docs.contains_key(&e.source)
                    && contains_bounded_literal(&e.quote, &row.m.raw)
            }) else {
                continue;
            };
            let Ok(quote) = mask_numbers(&ev.quote, &raws) else {
                continue;
            };
            entries.push(Entry {
                slot,
                measurement: &row.m.id,
                statement,
                quote,
            });
        }
    }
    let mut out = BTreeMap::new();
    let bridges = quantity::bridge_candidates(index, true);
    for item in report.items {
        let pair = match item {
            NearMissKind::BasisSplit {
                entity,
                metric,
                period,
                ..
            } => {
                let Some(b) = bridges.iter().find(|b| {
                    b.entity == entity
                        && b.metric == metric
                        && b.window == period
                        && b.missing().is_empty()
                }) else {
                    continue;
                };
                let Some(target) = entries
                    .iter()
                    .find(|e| b.slots.get("close") == Some(e.slot))
                else {
                    continue;
                };
                let others: Vec<_> = entries
                    .iter()
                    .filter(|e| {
                        e.measurement != target.measurement && b.slots.values().any(|k| k == e.slot)
                    })
                    .collect();
                if b.slots
                    .values()
                    .any(|slot| slot != target.slot && !others.iter().any(|e| e.slot == slot))
                {
                    continue;
                }
                Pair {
                    relation: BasisIsProvenance,
                    left: metric,
                    right: period,
                    target,
                    others,
                    negative_control: false,
                }
            }
            NearMissKind::MetricSplit {
                entity,
                metric_a,
                metric_b,
                dim_key,
                period,
            } => {
                let same = |e: &Entry<'_>| {
                    e.slot.entity == entity
                        && e.slot.period == period
                        && near::dimension_key(&e.slot.dim) == dim_key
                };
                let Some(target) = entries
                    .iter()
                    .find(|e| same(e) && e.slot.metric == metric_a)
                else {
                    continue;
                };
                let Some(other) = entries.iter().find(|e| {
                    same(e)
                        && e.slot.metric == metric_b
                        && e.slot.kind == target.slot.kind
                        && e.slot.arm == target.slot.arm
                        && e.slot.cohort == target.slot.cohort
                        && e.slot.per == target.slot.per
                        && e.slot.net_of == target.slot.net_of
                        && e.slot.basis == target.slot.basis
                }) else {
                    continue;
                };
                let incompatible = match target.slot.kind {
                    "stock" => matches!((quantity::stock_name(&metric_a).1, quantity::stock_name(&metric_b).1),
                        (Some(left), Some(right)) if left != right),
                    "flow" => index.of_entity(&entity).any(|(k, _)| {
                        if k.kind != "stock" || k.dim != target.slot.dim {
                            return false;
                        }
                        let (stem, _) = quantity::stock_name(&k.metric);
                        matches!((quantity::flow_leg(stem, &metric_a), quantity::flow_leg(stem, &metric_b)),
                            (Some(left), Some(right)) if left != right)
                    }),
                    _ => false,
                };
                Pair {
                    relation: SameMeasure,
                    left: metric_a,
                    right: metric_b,
                    target,
                    others: vec![other],
                    negative_control: incompatible,
                }
            }
            NearMissKind::EntitySplit {
                entity_a,
                entity_b,
                shared_dim,
                ..
            } => {
                let Some((target, other)) = entries
                    .iter()
                    .filter(|e| {
                        e.slot.entity == entity_a && near::dimension_key(&e.slot.dim) == shared_dim
                    })
                    .find_map(|e| {
                        entries
                            .iter()
                            .find(|x| {
                                x.slot.entity == entity_b
                                    && x.slot.period == e.slot.period
                                    && x.slot.dim == e.slot.dim
                            })
                            .map(|other| (e, other))
                    })
                else {
                    continue;
                };
                Pair {
                    relation: SameEntity,
                    left: entity_a.0.clone(),
                    right: entity_b.0.clone(),
                    target,
                    others: vec![other],
                    negative_control: !identity_candidate(s, &entity_a, &entity_b),
                }
            }
            _ => continue,
        };
        if let Some(task) = pair.task(&seed, &entries)? {
            out.insert(task.prompt.task_id.clone(), task);
        }
    }
    Ok(out.into_values().collect())
}

pub fn propose(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
) -> Result<Vec<MaskedPrompt>, String> {
    let a = crate::gates::analysis(s, scope, texts)?;
    Ok(tasks(s, scope, &a)?.into_iter().map(|t| t.prompt).collect())
}

/// Recreate the choices from this snapshot. A caller cannot increase the
/// trial count by replaying a task or supplying its own decoy labels.
fn audit_tasks(tasks: &[Task], responses: &[BridgeResponse]) -> Result<Audit, String> {
    let mut pending: BTreeMap<_, _> = tasks.iter().map(|t| (&t.prompt.task_id, t)).collect();
    let mut out = Audit::default();
    for r in responses {
        let t = pending
            .remove(&r.task_id)
            .ok_or("duplicate or unknown alignment task")?;
        let p = &t.prompt;
        if p.masked_input_sha256 != r.masked_input_sha256 || r.proposer.trim().is_empty() {
            return Err("stale alignment response or missing proposer".into());
        }
        if let Some(id) = &r.candidate_id {
            if !p.candidates.iter().any(|c| &c.id == id) {
                return Err("response is outside its closed choices".into());
            }
            let decoy = p.decoy_ids.contains(id);
            out.calibration.record(p.relation, decoy);
            if decoy {
                out.accepted_decoys.push(p.task_id.clone());
            } else {
                let mut claim = t.claim.clone();
                claim.proposers.push(r.proposer.clone());
                claim.retracted = r.retracted;
                out.claims.push(claim);
            }
        } else {
            // H2: Abstentions never count as acceptance-precision trials in FDR calibration.
            out.abstained += 1;
        }
    }
    for relation in [SameEntity, SameMeasure, BasisIsProvenance] {
        out.upper_bounds_95
            .insert(relation, out.calibration.get(relation).upper_bound());
    }
    Ok(out)
}

pub fn audit(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
    responses: &[BridgeResponse],
) -> Result<Audit, String> {
    let a = crate::gates::analysis(s, scope, texts)?;
    audit_tasks(&tasks(s, scope, &a)?, responses)
}

#[derive(Clone, Debug, Serialize)]
pub struct OverlayReport {
    pub status: Coverage,
    pub checked: usize,
    pub findings: Vec<Finding>,
    pub forks: Vec<pack::WitnessBundle>,
    pub worlds: Vec<Worlds>,
    pub provenance_shifts: Vec<ProvenanceShift>,
    pub applied: Vec<String>,
    pub blocked: BTreeMap<String, String>,
    pub risk_bounds: BTreeMap<String, f64>,
    pub alpha: f64,
    pub cost0_identical: bool,
    pub cost0_sha256: String,
}

fn cost_zero<'a>(
    bundles: impl Iterator<Item = &'a pack::WitnessBundle>,
) -> Result<Vec<u8>, String> {
    let hard: Vec<_> = bundles
        .filter(|b| b.kind == pack::BundleKind::Tension && b.assumption_cost == 0)
        .collect();
    serde_json::to_vec(&hard).map_err(|e| e.to_string())
}

type Premises = BTreeMap<MeasurementId, BTreeSet<String>>;
type Accepted<'a> = (&'a BridgeClaim, &'a Task);

/// A single projection must never choose a winner by claim ordering. A
/// chain of aliases needs its own joint evidence rather than an implicit
/// additional identity. Independent periods and compatible stars commute.
fn conflicting_choices(s: &State, (a, left): Accepted<'_>, (b, right): Accepted<'_>) -> bool {
    if a.relation != b.relation || a.relation == BasisIsProvenance {
        return false;
    }
    if a.relation == SameMeasure
        && (a.entity != b.entity || left.witnesses.is_disjoint(&right.witnesses))
    {
        return false;
    }
    if a.relation == SameEntity && a.left == b.left && a.right != b.right {
        return !identity_candidate(s, &EntityId(a.right.clone()), &EntityId(b.right.clone()));
    }
    a.right == b.left || b.right == a.left || a.right == b.right && a.left != b.left
}

/// Only keys of a private projection change. The measurements and all
/// quoted values still borrow the immutable, unmodified snapshot.
fn project<'a>(base: &Index<'a>, claims: &[Accepted<'_>]) -> (Index<'a>, Premises) {
    let mut index = base.clone();
    let mut premises = Premises::new();
    for (key, rows) in std::mem::take(&mut index.slots) {
        for row in rows {
            let mut dest = key.clone();
            for &(c, task) in claims {
                let local =
                    c.entity.as_ref() == Some(&key.entity) && task.witnesses.contains(&row.m.id);
                let before = dest.clone();
                match c.relation {
                    SameEntity if c.right == key.entity.0 => dest.entity = EntityId(c.left.clone()),
                    SameMeasure if local && key.metric == c.right => {
                        dest.metric.clone_from(&c.left)
                    }
                    BasisIsProvenance if local => {
                        dest.basis = facet::reality(&key.basis)
                            .into_iter()
                            .collect::<Vec<_>>()
                            .join(" ")
                    }
                    _ => {}
                }
                if dest != before {
                    premises
                        .entry(row.m.id.clone())
                        .or_default()
                        .insert(c.id.clone());
                }
            }
            index.slots.entry(dest).or_default().push(row);
        }
    }
    (index, premises)
}

/// When a proposed equivalence unifies disagreeing readings, explicitly
/// license x = y under that premise. Keep separate variables so that
/// withdrawing the premise restores the two independent readings.
fn equality_fork(
    a: &quantity::Reading<'_>,
    b: &quantity::Reading<'_>,
    title: String,
) -> Option<Finding> {
    use crate::certify::{self, Phase, Row};
    use crate::rat::Rat;
    if a.m.statement == b.m.statement || a.coarse?.meet(b.coarse?).ok()?.is_some() {
        return None;
    }
    let mut rows = Vec::new();
    rows.extend(Row::bounds(0, a.exact?, 0).ok()?);
    rows.extend(Row::bounds(1, b.exact?, 1).ok()?);
    rows.extend(
        Row::new(vec![(0, Rat::ONE), (1, Rat::NEG_ONE)], Rat::ZERO, 2)
            .equality()
            .ok()?,
    );
    let Phase::Empty(dual) = certify::solve_support(2, &rows) else {
        return None;
    };
    let iis = certify::minimize_iis(2, &rows, &dual).ok()?;
    let measurements = vec![a.m.id.clone(), b.m.id.clone()];
    let statements = vec![a.m.statement.clone(), b.m.statement.clone()];
    let proof = balance::LinearProof {
        variables: measurements.clone(),
        witnesses: statements.iter().map(|v| vec![v.clone()]).collect(),
        quotes: statements.clone(),
        laws: vec![balance::ProofLaw {
            group: 2,
            title: title.clone(),
            result: 0,
            passport: None,
            premise: None,
        }],
        nonnegative: vec![],
        rows,
        iis,
    };
    if !proof.verify() {
        return None;
    }
    Some(Finding {
        passport: None,
        title,
        arithmetic: format!("{} != {}", a.m.raw, b.m.raw),
        measurements,
        statements,
        assumption_cost: 1,
        assumptions: vec![],
        proof: Some(proof),
    })
}

fn conditional(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
    base: &Analysis<'_>,
    claims: &[Accepted<'_>],
) -> (usize, Vec<Finding>) {
    if claims.is_empty() {
        return (0, Vec::new());
    }
    let (projected, premises) = project(&base.index, claims);
    let affected = premises.keys().cloned().collect();
    let mut r = balance::analyze_subset(
        s,
        scope,
        &projected,
        texts,
        &mut Default::default(),
        Some(&affected),
    );
    let original: BTreeMap<_, _> = base
        .index
        .slots
        .iter()
        .flat_map(|(k, rows)| rows.iter().map(move |r| (&r.m.id, k)))
        .collect();
    for (key, rows) in &projected.slots {
        for (i, a) in rows.iter().enumerate() {
            for b in &rows[..i] {
                if original[&a.m.id] == original[&b.m.id]
                    || a.m.statement == b.m.statement
                    || a.exact.is_none()
                    || b.exact.is_none()
                    || a.coarse.is_none()
                    || b.coarse.is_none()
                {
                    continue;
                }
                r.checked += 1;
                if let Some(f) = equality_fork(a, b, quantity::label(s, key)) {
                    r.findings.push(f);
                }
            }
        }
    }
    r.findings.retain_mut(|f| {
        if base
            .balances
            .findings
            .iter()
            .any(|old| old.measurements == f.measurements && old.arithmetic == f.arithmetic)
        {
            return false;
        }
        let ids: BTreeSet<_> = f
            .measurements
            .iter()
            .filter_map(|id| premises.get(id))
            .flatten()
            .cloned()
            .collect();
        if ids.is_empty() {
            return false;
        }
        f.assumptions.extend(ids);
        f.assumption_cost = u8::try_from(f.assumptions.len()).unwrap_or(u8::MAX);
        true
    });
    (r.checked, r.findings)
}

/// Apply only anchored choices from the current snapshot. The caller owns
/// calibration (e.g. a held-out audit); response files cannot set it.
pub fn apply_overlay(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
    claims: &[BridgeClaim],
    calibration: &CalibrationTable,
    alpha: f64,
) -> Result<OverlayReport, String> {
    let base = crate::gates::analysis(s, scope, texts)?;
    let available = tasks(s, scope, &base)?;
    overlay(
        s,
        scope,
        texts,
        &base,
        &available,
        claims,
        calibration,
        false,
        alpha,
    )
}

#[derive(Debug, Serialize)]
pub struct Application {
    pub audit: Audit,
    pub overlay: OverlayReport,
}

pub fn apply_responses(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
    responses: &[BridgeResponse],
    alpha: f64,
) -> Result<Application, String> {
    let base = crate::gates::analysis(s, scope, texts)?;
    let available = tasks(s, scope, &base)?;
    let audit = audit_tasks(&available, responses)?;
    // H2: Leave-one-out calibration prevents a claim from counting as evidence for itself.
    let overlay = overlay(
        s,
        scope,
        texts,
        &base,
        &available,
        &audit.claims,
        &audit.calibration,
        true,
        alpha,
    )?;
    Ok(Application { audit, overlay })
}

#[allow(clippy::too_many_arguments)]
fn overlay(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
    base: &Analysis<'_>,
    tasks: &[Task],
    claims: &[BridgeClaim],
    calibration: &CalibrationTable,
    exclude_self: bool,
    alpha: f64,
) -> Result<OverlayReport, String> {
    if !(0.0..=1.0).contains(&alpha) {
        return Err("alpha must be between zero and one".into());
    }
    let baseline = pack::bundles_from(s, scope, base);
    let before = cost_zero(baseline.iter())?;
    let mut active = Vec::new();
    let mut blocked = BTreeMap::new();
    let mut risk_bounds = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut inputs = BTreeSet::new();
    for c in claims {
        if c.id.trim().is_empty() || !seen.insert(&c.id) {
            return Err("invalid or duplicate bridge id".into());
        }
        if c.retracted {
            continue;
        }
        let verified = tasks.iter().find(|t| {
            let v = &t.claim;
            t.prompt
                .candidates
                .iter()
                .any(|x| !t.prompt.decoy_ids.contains(&x.id))
                && v.relation == c.relation
                && v.entity == c.entity
                && v.left == c.left
                && v.right == c.right
                && v.masked_input_sha256 == c.masked_input_sha256
                && v.evidence_for == c.evidence_for
        });
        let Some(task) = verified
            .filter(|_| c.evidence_against.is_empty() && inputs.insert(&c.masked_input_sha256))
        else {
            blocked.insert(
                c.id.clone(),
                "unverified, contested or repeated choice".into(),
            );
            continue;
        };
        let mut sample = calibration.get(c.relation);
        if exclude_self {
            sample.trials = sample.trials.saturating_sub(1);
        }
        let eps = sample.upper_bound();
        risk_bounds.insert(c.id.clone(), eps);
        if sample.trials == 0 || sample.false_accepts > sample.trials || eps > alpha {
            blocked.insert(c.id.clone(), "insufficient calibration".into());
            continue;
        }
        active.push((c, task));
    }
    active.sort_by_key(|(c, _)| &c.id);
    for (i, &first) in active.iter().enumerate() {
        for &other in &active[i + 1..] {
            if conflicting_choices(s, first, other) {
                for id in [&first.0.id, &other.0.id] {
                    blocked.insert(id.clone(), "overlapping alias choices".into());
                }
            }
        }
    }
    active.retain(|(c, _)| !blocked.contains_key(&c.id));
    let bounds: Vec<_> = active.iter().map(|(c, _)| risk_bounds[&c.id]).collect();
    if !within_budget(&bounds, alpha) {
        for (c, _) in active.drain(..) {
            blocked.insert(c.id.clone(), "joint risk exceeds alpha".into());
        }
    }
    let (checked, findings) = conditional(s, scope, texts, base, &active);
    let forks = findings
        .iter()
        .map(|f| pack::balance_bundle(s, &base.index, f))
        .collect::<Result<Vec<_>, _>>()?;
    let after = cost_zero(baseline.iter().chain(&forks))?;
    if before != after
        || forks
            .iter()
            .any(|f| f.kind != pack::BundleKind::Fork || f.assumption_cost == 0)
    {
        return Err("conditional overlay changed the hard tension set".into());
    }
    let worlds = if findings.is_empty() {
        Vec::new()
    } else {
        let mut replay = base.clone();
        replay.balances.findings.clone_from(&findings);
        replay.balances.thresholds.clear();
        replay.gauge.conflicts.clear();
        let needed: BTreeSet<_> = findings.iter().flat_map(|f| &f.measurements).collect();
        replay.slot_pressure.retain(|p| {
            p.values
                .iter()
                .flat_map(|v| &v.measurements)
                .any(|id| needed.contains(id))
        });
        let shared = active.iter().map(|(c, _)| c.id.as_str()).collect();
        worlds::with_premises(s, &replay, &[], &shared)?
    };
    let evidence = active
        .iter()
        .filter(|(c, _)| c.relation == BasisIsProvenance)
        .flat_map(|(c, _)| c.evidence_for.iter().cloned())
        .collect();
    Ok(OverlayReport {
        status: if checked == 0 {
            Coverage::NotChecked
        } else {
            Coverage::Checked
        },
        checked,
        findings,
        forks,
        worlds,
        provenance_shifts: shifts(&base.index, Some(&evidence)),
        applied: active.into_iter().map(|(c, _)| c.id.clone()).collect(),
        blocked,
        risk_bounds,
        alpha,
        cost0_identical: before == after,
        cost0_sha256: sha256_hex(&before),
    })
}
