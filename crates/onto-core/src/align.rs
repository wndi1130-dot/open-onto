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
/// Proven negatives asked per class when real candidates are scarce.
pub const MIN_HARD_DECOYS: usize = 20;
pub const MAX_HARD_DECOYS: usize = 32;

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
    /// Finite-sample decoy gate for each relation asked about in this vault.
    pub gates: BTreeMap<BridgeRelation, DecoyGate>,
    pub layer0_anchors_count: usize,
}

/// Multiple-decoy knockoff+ estimate of one relation inside one vault. Counts
/// from other vaults never enter it: an easy vault would hide a hard one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct DecoyGate {
    /// Real candidates answered (`M`) and accepted (`R`).
    pub candidates: usize,
    pub accepted: usize,
    /// Hard proven negatives issued and answered (`D`).
    pub decoys_issued: usize,
    pub decoys: usize,
    /// Every wrong acceptance of the class, including the control beside a real candidate (`V`).
    pub false_accepts: usize,
    pub fdp_hat: Option<f64>,
    pub hard_decoy_audit_passed: bool,
    pub decoy_difficulty_median: Option<f64>,
    pub candidate_difficulty_median: Option<f64>,
}

impl DecoyGate {
    pub fn admits(&self, alpha: f64) -> bool {
        self.accepted >= 1
            && self.decoys >= 1
            && self.decoys == self.decoys_issued
            && self.hard_decoy_audit_passed
            && self.fdp_hat.is_some_and(|v| v <= alpha)
    }
}

/// `(V + 1) / (k max(R, 1))` with `k = D / M`. `None` when no decoy or no candidate was answered.
pub fn knockoff_fdp(
    false_accepts: usize,
    accepted: usize,
    decoys: usize,
    candidates: usize,
) -> Option<f64> {
    (decoys > 0 && candidates > 0).then(|| {
        let k = decoys as f64 / candidates as f64;
        (false_accepts as f64 + 1.0) / (k * accepted.max(1) as f64)
    })
}

/// Decoys for `m` real candidates: a whole multiple of `m` that reaches the minimum.
pub fn decoy_quota(m: usize) -> usize {
    if m == 0 {
        0
    } else {
        (m * MIN_HARD_DECOYS.div_ceil(m)).min(MAX_HARD_DECOYS)
    }
}

fn jaccard<T: Ord>(a: &BTreeSet<T>, b: &BTreeSet<T>) -> f64 {
    let shared = a.intersection(b).count();
    let all = a.len() + b.len() - shared;
    if all == 0 {
        0.0
    } else {
        shared as f64 / all as f64
    }
}

/// Mean Jaccard overlap of character trigrams and of words.
pub fn lexical_similarity(a: &str, b: &str) -> f64 {
    let parts = |text: &str| {
        let low = text.to_lowercase();
        let chars: Vec<char> = low.chars().collect();
        let grams: BTreeSet<Vec<char>> = chars.windows(3).map(<[char]>::to_vec).collect();
        let words: BTreeSet<String> = low
            .split(|c: char| !c.is_alphanumeric() && c != '▢')
            .filter(|w| !w.is_empty())
            .map(str::to_owned)
            .collect();
        (grams, words)
    };
    let ((ga, wa), (gb, wb)) = (parts(a), parts(b));
    (jaccard(&ga, &gb) + jaccard(&wa, &wb)) / 2.0
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    let hi = *v.get(v.len() / 2)?;
    let lo = v[(v.len() - 1) / 2];
    Some((lo + hi) / 2.0)
}

fn decoy_gate(
    relation: BridgeRelation,
    tasks: &[Task],
    responses: &[BridgeResponse],
    false_accepts: usize,
) -> DecoyGate {
    let answers: BTreeMap<_, _> = responses.iter().map(|r| (&r.task_id, r)).collect();
    let mut out = DecoyGate {
        false_accepts,
        ..Default::default()
    };
    let (mut hard, mut real_issued) = (Vec::new(), Vec::new());
    for t in tasks.iter().filter(|t| t.prompt.relation == relation) {
        out.decoys_issued += usize::from(t.hard);
        if !t.hard && t.is_real() {
            real_issued.push(t.difficulty);
        }
        let Some(answer) = answers.get(&t.prompt.task_id) else {
            continue;
        };
        if t.hard {
            hard.push(t.difficulty);
        } else if t.is_real() {
            out.accepted += usize::from(
                !answer.retracted
                    && answer
                        .candidate_id
                        .as_ref()
                        .is_some_and(|id| !t.prompt.decoy_ids.contains(id)),
            );
        }
    }
    // Count M over all issued real tasks so omitting real candidates cannot shrink M,
    // inflate k = D / M, lower candidate_difficulty_median, or bypass MAX_HARD_DECOYS.
    (out.decoys, out.candidates) = (hard.len(), real_issued.len());
    out.fdp_hat = knockoff_fdp(false_accepts, out.accepted, out.decoys, out.candidates);
    out.decoy_difficulty_median = median(hard);
    out.candidate_difficulty_median = median(real_issued);
    out.hard_decoy_audit_passed = matches!(
        (out.decoy_difficulty_median, out.candidate_difficulty_median),
        (Some(d), Some(c)) if d >= c
    );
    out
}

struct Task {
    prompt: MaskedPrompt,
    claim: BridgeClaim,
    /// A proven negative that passed the difficulty audit of its class.
    hard: bool,
    /// Similarity of the masked passages the proposer has to tell apart.
    difficulty: f64,
    // A statement may quote several unrelated measurements. Retain the
    // exact witnesses selected for this choice outside the blind input.
    witnesses: BTreeSet<MeasurementId>,
}

impl Task {
    fn is_real(&self) -> bool {
        let p = &self.prompt;
        p.candidates.iter().any(|c| !p.decoy_ids.contains(&c.id))
    }
}

fn ordered(a: &EntityId, b: &EntityId) -> (EntityId, EntityId) {
    (a.min(b).clone(), a.max(b).clone())
}

fn disjoint(a: &Entry<'_>, b: &Entry<'_>) -> bool {
    matches!((a.exact, b.exact), (Some(x), Some(y)) if x.meet(y) == Ok(None))
}

/// Entity pairs that this vault itself shows to be different: recorded as distinct, linked as
/// parent and part, or listed as parts of one whole.
fn distinct_entities(
    s: &State,
    scope: Option<&InquiryId>,
    a: &Analysis<'_>,
) -> BTreeSet<(EntityId, EntityId)> {
    let q = &a.index.quotient;
    let mut out = BTreeSet::new();
    let mut add = |x: &EntityId, y: &EntityId| {
        if x != y {
            out.insert(ordered(x, y));
        }
    };
    for i in s.identities.values() {
        if i.relation == IdentityRelation::DistinctFrom {
            add(q.entity(&i.a), q.entity(&i.b));
        }
    }
    for l in s.links.values() {
        if matches!(
            l.family,
            LinkFamily::PartOf | LinkFamily::IsA | LinkFamily::Contrasts
        ) && crate::horizon::within(s, &l.statement, scope)
        {
            add(q.entity(&l.src), q.entity(&l.dst));
        }
    }
    for parts in quantity::partitions(s, scope, q).values() {
        let parts: Vec<_> = parts.iter().collect();
        for (i, x) in parts.iter().enumerate() {
            for y in &parts[i + 1..] {
                add(x, y);
            }
        }
    }
    // Compare distinct labels printed together only within a full definition.
    // Cross-document disagreement is never a negative label.
    let mut by_origin = BTreeMap::<_, Vec<_>>::new();
    for (slot, readings) in &a.index.slots {
        if slot.period.is_empty() || slot.record.is_some() {
            continue;
        }
        let mut shape = slot.clone();
        shape.entity = EntityId(String::new());
        for reading in readings {
            let Some(doc) = s
                .statements
                .get(&reading.m.statement)
                .and_then(quantity::only_source)
            else {
                continue;
            };
            let (Some(fine), Some(stressed)) = (reading.exact, reading.coarse) else {
                continue;
            };
            by_origin
                .entry((doc, shape.clone()))
                .or_default()
                .push((&slot.entity, fine, stressed));
        }
    }
    for rows in by_origin.values() {
        for (i, &(x, p, r)) in rows.iter().enumerate() {
            for &(y, q, t) in &rows[..i] {
                if p.meet(q) == Ok(None) && r.meet(t) == Ok(None) {
                    add(x, y);
                }
            }
        }
    }
    out.retain(|(x, y)| positive_screen(s, x, y));
    let same: BTreeSet<_> = entity_anchors(s, scope, &a.index)
        .iter()
        .map(|e| ordered(&e.left, &e.right))
        .collect();
    out.retain(|pair| !same.contains(pair));
    out
}

fn entity_decoys<'a>(
    distinct: &BTreeSet<(EntityId, EntityId)>,
    entries: &'a [Entry<'a>],
) -> Vec<Pair<'a>> {
    let mut by_entity = BTreeMap::<&EntityId, Vec<&Entry<'_>>>::new();
    for e in entries {
        by_entity.entry(&e.slot.entity).or_default().push(e);
    }
    distinct
        .iter()
        .filter_map(|(a, b)| {
            let (left, right) = (by_entity.get(a)?, by_entity.get(b)?);
            let (target, other) = left
                .iter()
                .flat_map(|x| right.iter().map(move |y| (*x, *y)))
                .filter(|(x, y)| {
                    x.slot.dim == y.slot.dim
                        && x.slot.period == y.slot.period
                        && x.statement != y.statement
                })
                .min_by_key(|(x, y)| {
                    (
                        x.slot.metric != y.slot.metric,
                        x.slot.period != y.slot.period,
                    )
                })?;
            Some(Pair {
                relation: SameEntity,
                left: a.0.clone(),
                right: b.0.clone(),
                target,
                others: vec![other],
                negative_control: true,
            })
        })
        .collect()
}

/// Two metrics of one entity, period, dimension, kind, and basis printed side by side
/// with disjoint values in one document. Keeping equal dimensions prevents trivial unit-check
/// shortcuts from defeating the decoy difficulty audit.
fn measure_decoys<'a>(entries: &'a [Entry<'a>]) -> Vec<Pair<'a>> {
    let mut groups = BTreeMap::<_, BTreeMap<&str, Vec<&Entry<'_>>>>::new();
    for e in entries.iter().filter(|e| !e.slot.period.is_empty()) {
        groups
            .entry((
                &e.slot.entity,
                &e.slot.period,
                e.slot.kind,
                &e.slot.dim,
                &e.slot.basis,
                &e.slot.net_of,
                &e.slot.per,
            ))
            .or_default()
            .entry(&e.slot.metric)
            .or_default()
            .push(e);
    }
    let mut out = Vec::new();
    for metrics in groups.values() {
        let metrics: Vec<_> = metrics.iter().collect();
        for (i, (left, xs)) in metrics.iter().enumerate() {
            for (right, ys) in &metrics[i + 1..] {
                if left == right {
                    continue;
                }
                let found = xs
                    .iter()
                    .flat_map(|x| ys.iter().map(move |y| (*x, *y)))
                    .find(|(x, y)| {
                        x.statement != y.statement && x.source == y.source && disjoint(x, y)
                    });
                if let Some((target, other)) = found {
                    out.push(Pair {
                        relation: SameMeasure,
                        left: (**left).to_owned(),
                        right: (**right).to_owned(),
                        target,
                        others: vec![other],
                        negative_control: true,
                    });
                }
            }
        }
    }
    out
}

/// The same bridge with one leg taken from an unrelated entity. It keeps the shape and the
/// number of passages of the genuine question.
fn provenance_decoys<'a>(
    s: &State,
    genuine: &[Pair<'a>],
    entries: &'a [Entry<'a>],
) -> Vec<Pair<'a>> {
    let mut out = Vec::new();
    for p in genuine {
        for (at, leg) in p.others.iter().enumerate() {
            for e in entries.iter().filter(|e| {
                e.slot.dim == leg.slot.dim
                    && e.slot.kind == leg.slot.kind
                    && e.slot.entity != p.target.slot.entity
                    && !is_identity_candidate(s, &e.slot.entity, &p.target.slot.entity)
            }) {
                let mut others = p.others.clone();
                others[at] = e;
                out.push(Pair {
                    relation: BasisIsProvenance,
                    left: p.left.clone(),
                    right: p.right.clone(),
                    target: p.target,
                    others,
                    negative_control: true,
                });
            }
        }
    }
    out
}

/// Ask the hardest proven negatives first. A class that cannot supply enough of them, or whose
/// decoys are easier than its real candidates, gets none: padding would lower the estimate.
fn add_hard_decoys(
    relation: BridgeRelation,
    pool: Vec<Pair<'_>>,
    seed: &str,
    entries: &[Entry<'_>],
    out: &mut BTreeMap<String, Task>,
) -> Result<(), String> {
    let real: Vec<f64> = out
        .values()
        .filter(|t| t.prompt.relation == relation && t.is_real())
        .map(|t| t.difficulty)
        .collect();
    let quota = decoy_quota(real.len());
    if quota == 0 || pool.len() < quota {
        return Ok(());
    }
    let mut ranked: Vec<_> = pool
        .iter()
        .map(|p| {
            let text: Vec<_> = p.others.iter().map(|e| e.quote.as_str()).collect();
            (lexical_similarity(&p.target.quote, &text.join("\n")), p)
        })
        .collect();
    ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut chosen = BTreeMap::new();
    for (_, pair) in ranked {
        if chosen.len() == quota {
            break;
        }
        if let Some(mut task) = pair.task(seed, entries)?
            && out.get(&task.prompt.task_id).is_none_or(|t| !t.is_real())
        {
            task.hard = true;
            chosen.insert(task.prompt.task_id.clone(), task);
        }
    }
    let floor = median(real);
    let level = median(chosen.values().map(|t| t.difficulty).collect());
    if chosen.len() == quota && matches!((level, floor), (Some(d), Some(c)) if d >= c) {
        out.extend(chosen);
    }
    Ok(())
}

struct Entry<'a> {
    slot: &'a Slot,
    measurement: &'a MeasurementId,
    statement: &'a StatementId,
    source: &'a SourceId,
    exact: Option<crate::rat::BoxQ>,
    quote: String,
}

pub(crate) fn is_identity_candidate(s: &State, a: &EntityId, b: &EntityId) -> bool {
    if !positive_screen(s, a, b) {
        return false;
    }
    let pair = |l: &EntityId, r: &EntityId| l == a && r == b || l == b && r == a;
    !(s.identities
        .values()
        .any(|i| pair(&i.a, &i.b) && i.relation == IdentityRelation::DistinctFrom)
        || s.links.values().any(|l| {
            pair(&l.src, &l.dst)
                && matches!(
                    l.family,
                    LinkFamily::PartOf | LinkFamily::IsA | LinkFamily::Contrasts
                )
        }))
}

// Freeze lexical eligibility independently of the negative label.
fn positive_screen(s: &State, a: &EntityId, b: &EntityId) -> bool {
    let (Some(x), Some(y)) = (s.entities.get(a), s.entities.get(b)) else {
        return false;
    };
    let known = |v: &str| !matches!(v.trim(), "" | "unknown");
    if known(&x.kind) && known(&y.kind) && !x.kind.eq_ignore_ascii_case(&y.kind) {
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
        let difficulty = lexical_similarity(&self.target.quote, &candidate);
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
            hard: false,
            difficulty,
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
                source: &ev.source,
                exact: row.exact,
                quote,
            });
        }
    }
    let mut out = BTreeMap::new();
    let distinct = distinct_entities(s, scope, a);
    let mut composite = Vec::new();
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
                    negative_control: !is_identity_candidate(s, &entity_a, &entity_b)
                        || distinct.contains(&ordered(&entity_a, &entity_b)),
                }
            }
            _ => continue,
        };
        if let Some(task) = pair.task(&seed, &entries)? {
            out.insert(task.prompt.task_id.clone(), task);
            if pair.relation == BasisIsProvenance {
                composite.push(pair);
            }
        }
    }
    // Near misses only contain plausible identities. A vault with no such
    // prompt can still exercise the blind abstention check. Try one reference
    // per comparable metric, without constructing a grid of unrelated pairs.
    // Both choices are controls, never licenses for a SameEntity claim.
    if !out.values().any(|t| t.prompt.relation == SameEntity) {
        let mut first = BTreeMap::new();
        for other in &entries {
            let slot = other.slot;
            if slot.period.is_empty() {
                continue;
            }
            let target = *first
                .entry((&slot.period, &slot.dim, &slot.metric))
                .or_insert(other);
            let (left, right) = (&target.slot.entity, &slot.entity);
            if left == right
                || target.statement == other.statement
                || target.quote == other.quote
                || is_identity_candidate(s, left, right)
            {
                continue;
            }
            let control = Pair {
                relation: SameEntity,
                left: left.0.clone(),
                right: right.0.clone(),
                target,
                others: vec![other],
                negative_control: true,
            };
            if let Some(task) = control.task(&seed, &entries)? {
                out.insert(task.prompt.task_id.clone(), task);
                break;
            }
        }
    }
    for (relation, pool) in [
        (SameEntity, entity_decoys(&distinct, &entries)),
        (SameMeasure, measure_decoys(&entries)),
        (
            BasisIsProvenance,
            provenance_decoys(s, &composite, &entries),
        ),
    ] {
        add_hard_decoys(relation, pool, &seed, &entries, &mut out)?;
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
        let sample = out.calibration.get(relation);
        out.upper_bounds_95.insert(relation, sample.upper_bound());
        if tasks.iter().any(|t| t.prompt.relation == relation) {
            let gate = decoy_gate(relation, tasks, responses, sample.false_accepts);
            out.gates.insert(relation, gate);
        }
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
    let mut out = audit_tasks(&tasks(s, scope, &a)?, responses)?;
    out.layer0_anchors_count = layer_zero(s, scope, &a).len();
    Ok(out)
}

// ───────────────────────── Layer 0: deterministic anchors ─────────────────────────

/// Identifier tokens such as `ABCD-4` or `12-QX`: letters and digits, at least four characters.
/// Periods, measured amounts and currency amounts identify nothing.
pub fn high_entropy_tokens(name: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for word in name.split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | ',' | ';')) {
        if word.is_empty()
            || crate::period::parse_stated(word).is_some_and(|p| p.rest.is_empty())
            || crate::units::parse_measure(word).is_ok()
        {
            continue;
        }
        type BytePred = fn(&u8) -> bool;
        let b = word.as_bytes();
        let run = |from: usize, accept: BytePred| {
            from + b[from..].iter().take_while(|c| accept(c)).count()
        };
        let mut i = 0;
        while i < b.len() {
            let (first, second): (BytePred, BytePred) = if b[i].is_ascii_alphabetic() {
                (u8::is_ascii_alphabetic, u8::is_ascii_digit)
            } else if b[i].is_ascii_digit() {
                (u8::is_ascii_digit, u8::is_ascii_alphabetic)
            } else {
                i += 1;
                continue;
            };
            let mid = run(i, first);
            let at = mid + usize::from(matches!(b.get(mid), Some(b'-' | b'_')));
            let mut end = run(at, second);
            if end == at {
                i = mid;
                continue;
            }
            // Consume the full trailing alphanumeric/hyphen code so `BR-100A` and `BR-100B`
            // never truncate to the same prefix `br-100`.
            while end < b.len() {
                if b[end].is_ascii_alphanumeric() {
                    end += 1;
                } else if matches!(b[end], b'-' | b'_')
                    && b.get(end + 1).is_some_and(u8::is_ascii_alphanumeric)
                {
                    end += 2;
                } else {
                    break;
                }
            }
            if end - i >= 4 {
                out.insert(word[i..end].to_ascii_lowercase());
            }
            i = end;
        }
    }
    out
}

/// Scope, arm, negation, or geographic modifiers that never auto-merge with a bare identifier.
fn qualifier_word(word: &str) -> bool {
    matches!(
        word,
        "non"
            | "ex"
            | "anti"
            | "pre"
            | "post"
            | "sub"
            | "placebo"
            | "control"
            | "sham"
            | "vehicle"
            | "subsidiary"
            | "parent"
            | "standalone"
            | "consolidated"
            | "europe"
            | "asia"
            | "americas"
            | "america"
            | "usa"
            | "emea"
            | "apac"
            | "latam"
            | "north"
            | "south"
            | "east"
            | "west"
            | "arm"
            | "cohort"
            | "group"
            | "branch"
            | "division"
            | "unit"
            | "site"
            | "phase"
            | "stage"
            | "tier"
    )
}

/// `prefix CORE (group)`. The core runs from the first to the last word with an identifier.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct NameForm {
    prefix: Vec<String>,
    core: Vec<String>,
    group: Vec<String>,
    /// True only when the raw parenthetical is a single all-uppercase 3..=8-letter acronym code
    /// such as `(SEAD)`, never a mixed-case modifier `(Placebo)`/`(Europe)` or 2-letter region `(US)`.
    group_is_acronym: bool,
}

impl NameForm {
    /// `None` when words follow the identifier outside a final bracket: such a word may name an
    /// arm, a region or another part.
    fn parse(name: &str) -> Option<Self> {
        let words = |text: &str| -> Vec<String> {
            text.split_whitespace()
                .map(|w| w.trim_matches([',', ';', ':']).to_lowercase())
                .filter(|w| !w.is_empty())
                .collect()
        };
        let name = name.trim();
        let (head, group, group_is_acronym) = match name.strip_suffix(')') {
            Some(rest) => {
                let (head, raw_group) = rest.split_once('(')?;
                let trimmed = raw_group.trim();
                let acronym = (3..=8).contains(&trimmed.len())
                    && trimmed.bytes().all(|b| b.is_ascii_uppercase());
                (head, words(raw_group), acronym)
            }
            None => (name, Vec::new(), false),
        };
        if head.contains(['(', ')']) || group.iter().any(|w| w.contains(['(', ')'])) {
            return None;
        }
        let mut prefix = words(head);
        let named = |w: &String| !high_entropy_tokens(w).is_empty();
        let first = prefix.iter().position(named)?;
        if prefix.iter().rposition(named) != Some(prefix.len() - 1) {
            return None;
        }
        let core = prefix.split_off(first);
        if prefix.first().is_some_and(|w| w == "the") {
            prefix.remove(0);
        }
        Some(Self {
            prefix,
            core,
            group,
            group_is_acronym,
        })
    }

    /// A number, a single letter, a Roman numeral, or a scope/negation/arm/region modifier
    /// distinguishes siblings and prevents deterministic auto-merging.
    fn designated(&self) -> bool {
        self.prefix.iter().chain(&self.group).any(|w| {
            w.chars().any(char::is_numeric)
                || w.chars().filter(|c| c.is_alphanumeric()).count() < 2
                || w.chars().all(|c| matches!(c, 'i' | 'v' | 'x'))
                || qualifier_word(w)
        })
    }

    fn extends(&self, base: &Self) -> bool {
        self.core == base.core
            && (base.prefix.is_empty() || base.prefix == self.prefix)
            && (base.group == self.group || (base.group.is_empty() && self.group_is_acronym))
    }
}

/// Two comparison classes of entities that carry one identifier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EntityAnchor {
    pub left: EntityId,
    pub right: EntityId,
    pub evidence: Vec<StatementId>,
}

/// Inventory full heads before the letter/digit identifier screen. Keep
/// all endings as alternatives, even ones that cannot license an anchor.
fn suffix_pairs<'a>(s: &'a State, index: &'a Index<'_>) -> Vec<Vec<&'a EntityId>> {
    let mut heads = BTreeMap::<String, Vec<&Entity>>::new();
    let mut endings = BTreeMap::<String, Vec<(&Entity, &str)>>::new();
    for e in s.entities.values() {
        let name = e.name.trim();
        if let Some((head, tail)) = name.strip_suffix(')').and_then(|v| v.rsplit_once('(')) {
            endings
                .entry(head.trim().to_owned())
                .or_default()
                .push((e, tail.trim()));
        } else if !name.contains(['(', ')']) && !name.is_empty() {
            heads.entry(name.to_owned()).or_default().push(e);
        }
    }
    let mut pairs = Vec::new();
    for (name, forms) in endings {
        let Some(bare_list) = heads.get(&name) else {
            continue;
        };
        let codes: BTreeSet<&str> = forms.iter().map(|(_, c)| *c).collect();
        if codes.len() != 1 {
            continue;
        }
        let Some(&code) = codes.iter().next() else {
            continue;
        };
        let letters = code.bytes().all(|b| b.is_ascii_uppercase());
        if !(3..=8).contains(&code.len())
            || !code.bytes().any(|b| b.is_ascii_uppercase())
            || !code
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
            || qualifier_word(&code.to_lowercase())
            || code.bytes().all(|b| matches!(b, b'I' | b'V' | b'X'))
        {
            continue;
        }
        if !letters {
            let direct_witness = bare_list.iter().any(|bare| {
                bare.external_ids.values().any(|v| v.trim() == code)
                    || bare.aliases.iter().any(|a| a.trim() == code)
            });
            let co_printed = !direct_witness && {
                let full_printed = format!("{name} ({code})");
                s.statements.values().any(|st| {
                    let has_full = st.text.contains(&full_printed)
                        || st
                            .evidence
                            .iter()
                            .any(|ev| ev.quote.contains(&full_printed));
                    has_full
                        && s.statements.values().any(|other| {
                            let same_src = other
                                .evidence
                                .iter()
                                .any(|o_ev| st.evidence.iter().any(|ev| ev.source == o_ev.source));
                            same_src
                                && ((other.text.contains(&name)
                                    && !other.text.contains(&full_printed))
                                    || other.evidence.iter().any(|o_ev| {
                                        o_ev.quote.contains(&name)
                                            && !o_ev.quote.contains(&full_printed)
                                    }))
                        })
                })
            };
            if !direct_witness && !co_printed {
                continue;
            }
        }
        let bare_roots: BTreeSet<&EntityId> = bare_list
            .iter()
            .map(|e| index.quotient.entity(&e.id))
            .collect();
        let coded_roots: BTreeSet<&EntityId> = forms
            .iter()
            .map(|(e, _)| index.quotient.entity(&e.id))
            .collect();
        if bare_roots.len() == 1
            && coded_roots.len() == 1
            && let (Some(&a), Some(&b)) = (bare_roots.iter().next(), coded_roots.iter().next())
            && a != b
        {
            pairs.push(vec![a, b]);
        }
    }
    pairs
}

/// Link names only when the vault offers no competing reading. Any objection inside a family of
/// names withdraws the whole family, because links are followed transitively.
pub(crate) fn entity_anchors(
    s: &State,
    scope: Option<&InquiryId>,
    index: &Index<'_>,
) -> Vec<EntityAnchor> {
    let q = &index.quotient;
    let mut families = BTreeMap::<_, BTreeMap<NameForm, BTreeSet<&EntityId>>>::new();
    for e in s.entities.values() {
        let ids = high_entropy_tokens(&e.name);
        if !ids.is_empty()
            && let Some(form) = NameForm::parse(&e.name)
        {
            families
                .entry(ids)
                .or_default()
                .entry(form)
                .or_default()
                .insert(q.entity(&e.id));
        }
    }
    let mut groups = Vec::<Vec<&EntityId>>::new();
    for forms in families.values().filter(|f| f.len() > 1) {
        let variants = |part: fn(&NameForm) -> &Vec<String>| {
            forms
                .keys()
                .map(part)
                .filter(|v| !v.is_empty())
                .collect::<BTreeSet<_>>()
                .len()
        };
        if variants(|f| &f.prefix) > 1
            || variants(|f| &f.group) > 1
            || variants(|f| &f.core) != 1
            || forms.values().any(|roots| roots.len() != 1)
        {
            continue;
        }
        let usable: Vec<_> = forms.iter().filter(|(f, _)| !f.designated()).collect();
        let Some((_, base)) = usable
            .iter()
            .find(|(f, _)| usable.iter().all(|(other, _)| other.extends(f)))
        else {
            continue;
        };
        let mut roots: Vec<&EntityId> = base.iter().copied().collect();
        for id in usable.iter().flat_map(|(_, ids)| ids.iter().copied()) {
            if !roots.contains(&id) {
                roots.push(id);
            }
        }
        if roots.len() > 1 {
            groups.push(roots);
        }
    }
    for pair in suffix_pairs(s, index) {
        if groups.iter().all(|g| g.iter().all(|id| !pair.contains(id))) {
            groups.push(pair);
        }
    }
    if groups.is_empty() {
        return Vec::new();
    }
    let wanted: BTreeSet<&EntityId> = groups.iter().flatten().copied().collect();
    let apart = recorded_apart(s, index, &wanted);
    let evidence = first_statements(s, scope, index, &wanted);
    let mut out = Vec::new();
    for roots in groups {
        let clash = roots.iter().enumerate().any(|(i, a)| {
            roots[i + 1..]
                .iter()
                .any(|b| apart.contains(&ordered(a, b)) || !is_identity_candidate(s, a, b))
        });
        if clash {
            continue;
        }
        let left = roots[0];
        for right in &roots[1..] {
            if let (Some(a), Some(b)) = (evidence.get(left), evidence.get(right)) {
                let mut evidence = vec![(*a).clone(), (*b).clone()];
                evidence.sort();
                evidence.dedup();
                out.push(EntityAnchor {
                    left: left.clone(),
                    right: (*right).clone(),
                    evidence,
                });
            }
        }
    }
    out
}

/// Pairs that the vault keeps apart: links, part-of chains, and entries of one document that
/// stand next to each other for one quantity or in table rows of their own.
fn recorded_apart(
    s: &State,
    index: &Index<'_>,
    wanted: &BTreeSet<&EntityId>,
) -> BTreeSet<(EntityId, EntityId)> {
    let q = &index.quotient;
    let mut out = BTreeSet::new();
    let recorded = s
        .identities
        .values()
        .filter(|i| i.relation == IdentityRelation::DistinctFrom)
        .map(|i| (&i.a, &i.b))
        .chain(
            s.links
                .values()
                .filter(|l| matches!(l.family, LinkFamily::IsA | LinkFamily::Contrasts))
                .map(|l| (&l.src, &l.dst)),
        );
    for (a, b) in recorded {
        out.insert(ordered(q.entity(a), q.entity(b)));
    }
    let parts = quantity::partitions(s, None, q);
    for family in parts.values() {
        let present: Vec<_> = family.iter().filter(|id| wanted.contains(*id)).collect();
        for (i, a) in present.iter().enumerate() {
            for b in &present[..i] {
                out.insert(ordered(a, b));
            }
        }
    }
    for &whole in wanted {
        let mut seen = BTreeSet::new();
        let mut stack = vec![whole];
        while let Some(at) = stack.pop() {
            for part in parts.get(at).into_iter().flatten() {
                if seen.insert(part) {
                    stack.push(part);
                    if wanted.contains(part) {
                        out.insert(ordered(whole, part));
                    }
                }
            }
        }
    }
    let mut entries = BTreeMap::<(&SourceId, String), BTreeSet<&EntityId>>::new();
    for m in s.measurements.values() {
        let Some(p) = index.placed.get(&m.id) else {
            continue;
        };
        let root = &p.home.entity;
        if !wanted.contains(root) {
            continue;
        }
        let Some(st) = s.statements.get(&m.statement) else {
            continue;
        };
        let period = match &p.place {
            quantity::Place::Dated(key) => key.as_str(),
            _ => "",
        };
        let name = s.entities.get(&m.entity).map(|e| name_key(&e.name));
        for ev in st.evidence.iter().filter(|e| e.stance == Stance::Supports) {
            entries
                .entry((&ev.source, format!("{}\n{period}", p.home.metric)))
                .or_default()
                .insert(root);
            let row = ev
                .quote
                .lines()
                .filter_map(crate::grounding::table_cells)
                .any(|cells| cells.first().map(|c| name_key(c)) == name);
            if row {
                entries
                    .entry((&ev.source, String::new()))
                    .or_default()
                    .insert(root);
            }
        }
    }
    for group in entries.values() {
        let group: Vec<_> = group.iter().collect();
        for (i, a) in group.iter().enumerate() {
            for b in &group[i + 1..] {
                out.insert(ordered(a, b));
            }
        }
    }
    out
}

/// One statement in scope that uses each entity. An entity without one is not linked.
fn first_statements<'a>(
    s: &'a State,
    scope: Option<&InquiryId>,
    index: &Index<'_>,
    wanted: &BTreeSet<&EntityId>,
) -> BTreeMap<EntityId, &'a StatementId> {
    let mut out = BTreeMap::<EntityId, &StatementId>::new();
    let used = s
        .measurements
        .values()
        .map(|m| (&m.entity, &m.statement))
        .chain(
            s.links
                .values()
                .flat_map(|l| [(&l.src, &l.statement), (&l.dst, &l.statement)]),
        )
        .chain(s.mentions.iter().map(|(st, e)| (e, st)));
    for (entity, statement) in used {
        let root = index.quotient.entity(entity);
        if wanted.contains(root) && crate::horizon::within(s, statement, scope) {
            let first = out.entry(root.clone()).or_insert(statement);
            *first = statement.min(*first);
        }
    }
    out
}

struct Anchor {
    claim: BridgeClaim,
    witnesses: BTreeSet<MeasurementId>,
}

impl Anchor {
    fn new(
        relation: BridgeRelation,
        left: String,
        right: String,
        entity: Option<EntityId>,
        evidence: BTreeSet<StatementId>,
        witnesses: BTreeSet<MeasurementId>,
    ) -> Self {
        let id = sha256_hex(format!("{relation:?}\0{left}\0{right}\0{entity:?}").as_bytes());
        Self {
            claim: BridgeClaim {
                id: format!("anchor_{id}"),
                relation,
                left,
                right,
                entity,
                evidence_for: evidence.into_iter().collect(),
                evidence_against: vec![],
                proposers: vec!["deterministic".into()],
                masked_input_sha256: String::new(),
                closed_elsewhere: vec![],
                retracted: false,
            },
            witnesses,
        }
    }
}

/// Ordered words of a metric without a regular plural ending. Preserving order prevents
/// merging reciprocals such as `debt to equity` vs `equity to debt`.
fn measure_words(metric: &str) -> Vec<String> {
    name_key(metric)
        .split_whitespace()
        .map(|w| {
            if !w.is_ascii() || w.len() < 4 || w.ends_with("ss") || w.ends_with("us") {
                return w.to_owned();
            }
            if let Some(stem) = w.strip_suffix("ies") {
                return format!("{stem}y");
            }
            if let Some(stem) = w.strip_suffix("es")
                && stem.ends_with(['s', 'x', 'z', 'h'])
            {
                return stem.to_owned();
            }
            match w.strip_suffix('s') {
                Some(stem) if !w.ends_with("is") => stem.to_owned(),
                _ => w.to_owned(),
            }
        })
        .collect()
}

fn measure_anchors(index: &Index<'_>, s: &State, out: &mut Vec<Anchor>) {
    #[derive(Default)]
    struct Uses<'a> {
        docs: BTreeSet<&'a SourceId>,
        statements: BTreeSet<StatementId>,
        measurements: BTreeSet<MeasurementId>,
    }
    let mut groups = BTreeMap::<_, BTreeMap<&str, Uses<'_>>>::new();
    for (k, rows) in &index.slots {
        for r in rows {
            let ratio = !balance::extensive(index.quotient.effective_unit(r.m));
            let uses = groups
                .entry((&k.entity, &k.dim, k.kind, ratio, measure_words(&k.metric)))
                .or_default()
                .entry(&k.metric)
                .or_default();
            uses.statements.insert(r.m.statement.clone());
            uses.measurements.insert(r.m.id.clone());
            if let Some(st) = s.statements.get(&r.m.statement) {
                uses.docs.extend(
                    st.evidence
                        .iter()
                        .filter(|e| e.stance == Stance::Supports)
                        .map(|e| &e.source),
                );
            }
        }
    }
    for ((entity, ..), metrics) in groups {
        let mut seen = BTreeSet::new();
        if metrics.len() < 2
            || !metrics
                .values()
                .flat_map(|u| &u.docs)
                .all(|d| seen.insert(d))
        {
            continue;
        }
        let mut metrics = metrics.into_iter();
        let Some((left, first)) = metrics.next() else {
            continue;
        };
        for (right, other) in metrics {
            out.push(Anchor::new(
                SameMeasure,
                left.into(),
                right.into(),
                Some(entity.clone()),
                first.statements.union(&other.statements).cloned().collect(),
                first
                    .measurements
                    .union(&other.measurements)
                    .cloned()
                    .collect(),
            ));
        }
    }
}

/// A basis that only repeats the title, file name or own printed code of one document says where
/// a number was read. Short labels are left alone, and embedded codes extracted from a title only
/// apply to measurements actually supported by that document (never stripping standards such as
/// `IFRS-16` across unrelated documents).
fn provenance_anchors(
    s: &State,
    scope: Option<&InquiryId>,
    index: &Index<'_>,
    out: &mut Vec<Anchor>,
) {
    let census = crate::conservation::census_sources(s, scope);
    let mut full_labels = BTreeMap::<String, BTreeSet<String>>::new();
    let mut embedded_codes = BTreeMap::<String, BTreeSet<String>>::new();
    for (id, doc) in &census {
        let Some(src) = s.sources.get(id) else {
            continue;
        };
        let file = src.uri.rsplit(['/', '\\']).next().unwrap_or_default();
        let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
        for label in [src.title.as_str(), stem] {
            let k = name_key(label);
            if !k.is_empty() {
                full_labels.entry(k).or_default().insert(doc.clone());
            }
        }
        for code in crate::quotient::printed_identifiers(&src.title) {
            let k = name_key(&code);
            if !k.is_empty() {
                embedded_codes.entry(k).or_default().insert(doc.clone());
            }
        }
    }
    let supported_only_by = |st_id: &StatementId, doc: &str| -> bool {
        let Some(st) = s.statements.get(st_id) else {
            return false;
        };
        let mut saw_any = false;
        for ev in st.evidence.iter().filter(|e| e.stance == Stance::Supports) {
            saw_any = true;
            if census.get(&ev.source).map(String::as_str) != Some(doc) {
                return false;
            }
        }
        saw_any
    };
    type Uses = (BTreeSet<StatementId>, BTreeSet<MeasurementId>);
    let mut found = BTreeMap::<(&EntityId, String, &String), Uses>::new();
    for (k, rows) in &index.slots {
        for r in rows {
            let Some(raw) = r.m.basis.as_deref() else {
                continue;
            };
            let key = name_key(raw);
            let specific = key.chars().any(char::is_numeric) || key.split_whitespace().count() >= 3;
            if !specific
                || k.basis != facet::basis(raw, index.quotient.effective_unit(r.m))
                || crate::period::parse_stated(raw).is_some_and(|p| p.rest.is_empty())
            {
                continue;
            }
            let matched = full_labels
                .get(&key)
                .filter(|docs| docs.len() == 1)
                .and_then(|docs| docs.first())
                .or_else(|| {
                    embedded_codes
                        .get(&key)
                        .filter(|docs| docs.len() == 1)
                        .and_then(|docs| docs.first())
                        .filter(|doc| supported_only_by(&r.m.statement, doc))
                });
            if let Some(doc) = matched {
                let uses = found.entry((&k.entity, key, doc)).or_default();
                uses.0.insert(r.m.statement.clone());
                uses.1.insert(r.m.id.clone());
            }
        }
    }
    for ((entity, label, doc), (statements, measurements)) in found {
        out.push(Anchor::new(
            BasisIsProvenance,
            label,
            doc.clone(),
            Some(entity.clone()),
            statements,
            measurements,
        ));
    }
}

fn layer_zero(s: &State, scope: Option<&InquiryId>, base: &Analysis<'_>) -> Vec<Anchor> {
    let index = &base.index;
    let mut out: Vec<_> = entity_anchors(s, scope, index)
        .into_iter()
        .map(|e| {
            Anchor::new(
                SameEntity,
                e.left.0.clone(),
                e.right.0,
                Some(e.left),
                e.evidence.into_iter().collect(),
                BTreeSet::new(),
            )
        })
        .collect();
    measure_anchors(index, s, &mut out);
    provenance_anchors(s, scope, index, &mut out);
    out.sort_by(|a, b| a.claim.id.cmp(&b.claim.id));
    out
}

/// Links that follow from the names, metrics and source labels of this snapshot without a model.
/// They are applied as named premises of conditional findings and never join the hard set.
pub fn deterministic_anchors(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
) -> Result<Vec<BridgeClaim>, String> {
    let base = crate::gates::analysis(s, scope, texts)?;
    Ok(layer_zero(s, scope, &base)
        .into_iter()
        .map(|a| a.claim)
        .collect())
}

#[derive(Clone, Debug, Serialize)]
pub struct OverlayReport {
    pub status: Coverage,
    pub checked: usize,
    pub findings: Vec<Finding>,
    pub forks: Vec<pack::WitnessBundle>,
    pub worlds: Vec<Worlds>,
    pub provenance_shifts: Vec<ProvenanceShift>,
    /// Admitted model choices. Layer-0 anchors are listed separately.
    pub applied: Vec<String>,
    /// Selection evidence is never included in the independent check count.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub spent_closures: Vec<SpentTicket>,
    pub layer0_anchors_count: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub layer0_anchors: Vec<BridgeClaim>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub gates: BTreeMap<BridgeRelation, DecoyGate>,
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
type Accepted<'a> = (&'a BridgeClaim, &'a BTreeSet<MeasurementId>);

/// A single projection must never choose a winner by claim ordering. A
/// chain of aliases needs its own joint evidence rather than an implicit
/// additional identity. Independent periods and compatible stars commute.
fn conflicting_choices(s: &State, (a, left): Accepted<'_>, (b, right): Accepted<'_>) -> bool {
    if a.relation != b.relation || a.relation == BasisIsProvenance {
        return false;
    }
    if a.relation == SameMeasure && (a.entity != b.entity || left.is_disjoint(right)) {
        return false;
    }
    if a.relation == SameEntity && a.left == b.left && a.right != b.right {
        return !is_identity_candidate(s, &EntityId(a.right.clone()), &EntityId(b.right.clone()));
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
            for &(c, witnesses) in claims {
                let local = c.entity.as_ref() == Some(&key.entity) && witnesses.contains(&row.m.id);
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
    // Bounds never become scalar observations, including on a projection.
    // Move their lookup keys with their subject so a newly applicable
    // inequality can veto the proposed bridge.
    for (mut key, rows) in std::mem::take(&mut index.limits) {
        for &(claim, _) in claims {
            if claim.relation == SameEntity && key.entity.0 == claim.right {
                key.entity = EntityId(claim.left.clone());
                for row in &rows {
                    premises
                        .entry(row.m.id.clone())
                        .or_default()
                        .insert(claim.id.clone());
                }
            }
        }
        index.limits.entry(key).or_default().extend(rows);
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
    spent: &[SpentTicket],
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
    // A selected law may have acquired a different label or leg order.
    // Spend its support, including equivalent replays, before reporting coverage.
    let consumed = r
        .rollups
        .iter()
        .filter(|law| {
            spent.iter().any(|ticket| {
                ticket.measurements == law.measurements || ticket.law.statements == law.statements
            })
        })
        .count();
    (r.checked.saturating_sub(consumed), r.findings)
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
        None,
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
    let mut audit = audit_tasks(&available, responses)?;
    // H2: Leave-one-out calibration prevents a claim from counting as evidence for itself.
    let overlay = overlay(
        s,
        scope,
        texts,
        &base,
        &available,
        &audit.claims,
        &audit.calibration,
        Some(&audit.gates),
        alpha,
    )?;
    audit.layer0_anchors_count = overlay.layer0_anchors_count;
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
    // Gates measured on the same responses. An external table has none.
    gates: Option<&BTreeMap<BridgeRelation, DecoyGate>>,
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
    let mut pooled = BTreeSet::new();
    let mut nominations = Vec::new();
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
        if c.relation == SameEntity && c.id == task.claim.id && task.is_real() {
            nominations.push((c, &task.witnesses));
        }
        // With at least one proven negative per candidate, the multiple-decoy
        // bound decides alone. Fewer decoys fall back to the exact binomial tail.
        if let Some(gate) = gates
            .and_then(|g| g.get(&c.relation))
            .filter(|g| g.decoys > 0 && g.decoys >= g.candidates)
        {
            risk_bounds.insert(c.id.clone(), gate.fdp_hat.unwrap_or(1.0).min(1.0));
            if gate.admits(alpha) {
                pooled.insert(c.relation);
                active.push((c, &task.witnesses));
            } else {
                blocked.insert(c.id.clone(), "decoy gate exceeds alpha".into());
            }
            continue;
        }
        let mut sample = calibration.get(c.relation);
        if gates.is_some() {
            sample.trials = sample.trials.saturating_sub(1);
        }
        let eps = sample.upper_bound();
        risk_bounds.insert(c.id.clone(), eps);
        if sample.trials == 0 || sample.false_accepts > sample.trials || eps > alpha {
            blocked.insert(c.id.clone(), "insufficient calibration".into());
            continue;
        }
        active.push((c, &task.witnesses));
    }
    active.sort_by_key(|(c, _)| &c.id);
    let anchors = layer_zero(s, scope, base);
    for &choice in &active {
        if anchors
            .iter()
            .any(|a| conflicting_choices(s, choice, (&a.claim, &a.witnesses)))
        {
            blocked.insert(
                choice.0.id.clone(),
                "contradicts a deterministic anchor".into(),
            );
        }
    }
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
    let mut charged = BTreeSet::new();
    // A pooled estimate already covers every accepted claim of its class.
    let bounds: Vec<_> = active
        .iter()
        .filter(|(c, _)| !pooled.contains(&c.relation) || charged.insert(c.relation))
        .map(|(c, _)| risk_bounds[&c.id])
        .collect();
    if !within_budget(&bounds, alpha) {
        for (c, _) in active.drain(..) {
            blocked.insert(c.id.clone(), "joint risk exceeds alpha".into());
        }
    }
    let mut applied: Vec<_> = active.iter().map(|(c, _)| c.id.clone()).collect();
    let mut spent_closures = Vec::new();
    if active.is_empty() && !nominations.is_empty() {
        let trial = Trial {
            s,
            scope,
            texts,
            base,
        };
        // Allocate the rank budget before looking at any candidate's value.
        let budget = crate::rat::Rat::decimal(&alpha.to_string())
            .and_then(|a| a.div(crate::rat::Rat::integer(nominations.len() as i128)));
        if let Ok(level) = budget {
            let prior: Vec<_> = anchors.iter().map(|a| (&a.claim, &a.witnesses)).collect();
            let selected: Vec<_> = nominations
                .into_iter()
                .filter(|&choice| prior.iter().all(|&a| !conflicting_choices(s, choice, a)))
                .filter_map(|choice| trial.select(choice, level).map(|ticket| (choice, ticket)))
                .collect();
            if !selected.is_empty() && trial.independent(&selected, &prior) {
                for (choice, ticket) in selected {
                    blocked.remove(&choice.0.id);
                    risk_bounds.remove(&choice.0.id);
                    applied.push(choice.0.id.clone());
                    active.push(choice);
                    spent_closures.push(ticket);
                }
            }
        }
    }
    active.extend(anchors.iter().map(|a| (&a.claim, &a.witnesses)));
    let (checked, findings) = conditional(s, scope, texts, base, &active, &spent_closures);
    let forks = findings
        .iter()
        .map(|f| pack::balance_bundle(s, &base.index, f))
        .collect::<Result<Vec<_>, _>>()?;
    let replay = crate::gates::analysis(s, scope, texts)?;
    let current = pack::bundles_from(s, scope, &replay);
    let after = cost_zero(current.iter().chain(&forks))?;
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
        applied,
        spent_closures,
        layer0_anchors_count: anchors.len(),
        layer0_anchors: anchors.into_iter().map(|a| a.claim).collect(),
        gates: gates.cloned().unwrap_or_default(),
        blocked,
        risk_bounds,
        alpha,
        cost0_identical: before == after,
        cost0_sha256: sha256_hex(&before),
    })
}

/// One selection consumes the whole binding, regardless of leg order or label.
#[derive(Clone, Debug, Serialize)]
pub struct SpentTicket {
    pub bridge_id: String,
    pub premise_cost: usize,
    pub law: balance::RollupAccount,
    pub measurements: BTreeSet<MeasurementId>,
    pub total_measurements: BTreeSet<MeasurementId>,
    pub statements: BTreeSet<StatementId>,
    pub trusted_assumptions: BTreeSet<String>,
    pub partners: usize,
    pub knockoff_closures: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct ClosureReview {
    pub ticket: Option<SpentTicket>,
    pub cost0_sha256: String,
    pub cost0_identical: bool,
}

fn exact_closure(law: &balance::RollupAccount) -> bool {
    law.closed
        && law.expected_legs > 0
        && law.checked_legs == law.expected_legs
        && law.state == balance::RollupState::Balanced
        && law.residual == crate::rat::BoxQ::ZERO
        && law.stressed_residual == Some(crate::rat::BoxQ::ZERO)
        && !law.measurements.is_empty()
        && !law.total_measurements.is_empty()
        && !law.statements.is_empty()
        && !law.closed_under_self_selected_merge
}

fn rank_passes(k: usize, wins: usize, alpha: crate::rat::Rat) -> bool {
    use crate::rat::Rat;
    k > 0
        && wins <= k
        && alpha.n > 0
        && alpha.n < alpha.d
        && Rat::new(wins as i128 + 1, k as i128 + 1)
            .and_then(|p| p.cmp_checked(alpha))
            .is_ok_and(|o| !o.is_gt())
}

// Equality of the projected columns (even if dual-certified) alone is
// evidence of consistency. The independent license must precede the test.
fn structural_identity(s: &State, a: &EntityId, b: &EntityId) -> bool {
    let (Some(x), Some(y)) = (s.entities.get(a), s.entities.get(b)) else {
        return false;
    };
    is_identity_candidate(s, a, b)
        && (x.external_ids.iter().any(|(k, v)| {
            !v.trim().is_empty()
                && y.external_ids
                    .get(k)
                    .is_some_and(|u| u.trim().eq_ignore_ascii_case(v.trim()))
        }) || x.aliases.iter().any(|v| name_key(v) == name_key(&y.name))
            || y.aliases.iter().any(|v| name_key(v) == name_key(&x.name)))
}

struct Trial<'a, 's> {
    s: &'a State,
    scope: Option<&'a InquiryId>,
    texts: &'a BTreeMap<SourceId, String>,
    base: &'a Analysis<'s>,
}

impl Trial<'_, '_> {
    // Match the entire counterpart's shape before inspecting any residual.
    fn partners(&self, left: &EntityId, right: &EntityId) -> Vec<EntityId> {
        let mut shapes = BTreeMap::<_, Vec<_>>::new();
        for (slot, rows) in &self.base.index.slots {
            let mut key = slot.clone();
            key.entity = left.clone();
            let keyed = key.record.take().is_some();
            shapes
                .entry(&slot.entity)
                .or_default()
                .push((key, keyed, rows.len()));
        }
        for shape in shapes.values_mut() {
            shape.sort();
        }
        let Some(target) = shapes.get(right) else {
            return Vec::new();
        };
        let mut partners = Vec::new();
        for (&id, shape) in &shapes {
            if id != right && id != left && shape == target {
                partners.push(id.clone());
            }
        }
        partners
    }

    fn closed(&self, choice: Accepted<'_>) -> Result<Option<balance::RollupAccount>, ()> {
        let (projected, premises) = project(&self.base.index, &[choice]);
        let left = EntityId(choice.0.left.clone());
        let unchanged: BTreeSet<_> = self
            .base
            .index
            .slots
            .iter()
            .filter(|(key, _)| key.entity == left)
            .flat_map(|(_, rows)| rows.iter().map(|r| r.m.id.clone()))
            .collect();
        let moved: BTreeSet<_> = premises.into_keys().collect();
        if unchanged.is_empty() || moved.is_empty() {
            return Err(());
        }
        for rows in projected.slots.values() {
            for a in rows.iter().filter(|r| unchanged.contains(&r.m.id)) {
                for b in rows.iter().filter(|r| moved.contains(&r.m.id)) {
                    for (x, y) in [(a.exact, b.exact), (a.coarse, b.coarse)] {
                        let (Some(x), Some(y)) = (x, y) else {
                            return Err(());
                        };
                        match x.meet(y) {
                            Ok(Some(_)) => {}
                            Ok(None) => return Ok(None),
                            Err(_) => return Err(()),
                        }
                    }
                }
            }
        }

        let (gauge, holes) =
            crate::conservation::reports(self.s, self.scope, &projected).map_err(|_| ())?;
        if gauge.skipped_exact > self.base.gauge.skipped_exact
            || gauge.multi_assumption_suppressed > self.base.gauge.multi_assumption_suppressed
        {
            return Err(());
        }
        if !gauge.conflicts.is_empty()
            || holes
                .findings
                .iter()
                .any(|f| !self.base.holes.findings.contains(f))
            || gauge.bounds.iter().any(|check| {
                check.status == crate::conservation::BoundStatus::Violated
                    && !self.base.gauge.bounds.contains(check)
            })
        {
            return Ok(None);
        }
        let mut stats = facet::AssumptionStats::default();
        let report =
            balance::analyze_subset(self.s, self.scope, &projected, self.texts, &mut stats, None);
        if report.unknown > 0
            || stats.multi_assumption_suppressed > 0
            || report.slots_lost_to_agreement > self.base.balances.slots_lost_to_agreement
        {
            return Err(());
        }
        if !report.findings.is_empty()
            || report.rollups.iter().any(|law| {
                matches!(
                    law.state,
                    balance::RollupState::ViolationExact | balance::RollupState::ViolationOverflow
                )
            })
        {
            return Ok(None);
        }
        Ok(report.rollups.into_iter().find(|law| {
            exact_closure(law)
                && !unchanged.is_disjoint(&law.measurements)
                && !moved.is_disjoint(&law.measurements)
                && !self.base.balances.rollups.iter().any(|prior| {
                    prior.measurements == law.measurements || prior.statements == law.statements
                })
        }))
    }

    // The entire set must survive joint projection. Removing any bridge
    // must remove its witness even when all the other bridges remain.
    fn replay_selection(
        &self,
        selected: &[(Accepted<'_>, SpentTicket)],
        anchors: &[Accepted<'_>],
    ) -> bool {
        for omit in 0..=selected.len() {
            let choices: Vec<_> = selected
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != omit)
                .map(|(_, (choice, _))| *choice)
                .chain(anchors.iter().copied())
                .collect();
            let (projected, _) = project(&self.base.index, &choices);
            let mut stats = facet::AssumptionStats::default();
            let report = balance::analyze_subset(
                self.s, self.scope, &projected, self.texts, &mut stats, None,
            );
            let Ok((gauge, holes)) = crate::conservation::reports(self.s, self.scope, &projected)
            else {
                return false;
            };
            if report.unknown != 0
                || !report.findings.is_empty()
                || stats.multi_assumption_suppressed != 0
                || report.slots_lost_to_agreement > self.base.balances.slots_lost_to_agreement
                || !gauge.conflicts.is_empty()
                || gauge.skipped_exact > self.base.gauge.skipped_exact
                || holes
                    .findings
                    .iter()
                    .any(|f| !self.base.holes.findings.contains(f))
                || gauge.bounds.iter().any(|b| {
                    b.status == crate::conservation::BoundStatus::Violated
                        && !self.base.gauge.bounds.contains(b)
                })
            {
                return false;
            }
            for (i, (_, ticket)) in selected.iter().enumerate() {
                let closes = report.rollups.iter().any(|law| {
                    exact_closure(law)
                        && law.measurements == ticket.measurements
                        && law.total_measurements == ticket.total_measurements
                });
                if closes == (i == omit) {
                    return false;
                }
            }
        }
        true
    }

    fn independent(
        &self,
        selected: &[(Accepted<'_>, SpentTicket)],
        anchors: &[Accepted<'_>],
    ) -> bool {
        let mut used = BTreeSet::new();
        let mut entities = BTreeSet::new();
        for ((claim, _), ticket) in selected {
            if !entities.insert(&claim.left) || !entities.insert(&claim.right) {
                return false;
            }
            let roots: BTreeSet<_> = ticket
                .statements
                .iter()
                .filter_map(|id| self.s.statements.get(id))
                .flat_map(|st| &st.evidence)
                .filter(|e| e.stance == Stance::Supports)
                .filter_map(|e| self.s.sources.get(&e.source))
                .map(|s| &s.text_sha256)
                .collect();
            if roots.is_empty() || !used.is_disjoint(&roots) {
                return false;
            }
            used.extend(roots);
        }
        if selected.len() == 1 && anchors.is_empty() {
            return true;
        }
        self.replay_selection(selected, anchors)
    }

    fn select(&self, choice: Accepted<'_>, alpha: crate::rat::Rat) -> Option<SpentTicket> {
        let (c, witnesses) = choice;
        let (left, right) = (EntityId(c.left.clone()), EntityId(c.right.clone()));
        if c.relation != SameEntity
            || left == right
            || !structural_identity(self.s, &left, &right)
            || recorded_apart(self.s, &self.base.index, &BTreeSet::from([&left, &right]))
                .contains(&ordered(&left, &right))
            || self.base.balances.unknown > 0
            || !self.base.balances.findings.is_empty()
            || !self.base.gauge.conflicts.is_empty()
            || pack::bundles_from(self.s, self.scope, self.base)
                .iter()
                .any(|bundle| {
                    bundle.kind == pack::BundleKind::Tension && bundle.assumption_cost == 0
                })
            || self.base.assumptions.multi_assumption_suppressed > 0
            || self.base.balances.rollups.iter().any(|law| {
                matches!(
                    law.state,
                    balance::RollupState::ViolationExact | balance::RollupState::ViolationOverflow
                )
            })
        {
            return None;
        }
        let partners = self.partners(&left, &right);
        if !rank_passes(partners.len(), 0, alpha) {
            return None;
        }
        let mut law = self.closed(choice).ok()??;
        let mut wins = 0;
        for id in &partners {
            let mut test = c.clone();
            test.right.clone_from(&id.0);
            if self.closed((&test, witnesses)).ok()?.is_some() {
                wins += 1;
            }
        }

        if !rank_passes(partners.len(), wins, alpha) {
            return None;
        }
        law.closed_under_self_selected_merge = true;
        let mut trusted_assumptions: BTreeSet<_> = law.premises.iter().cloned().collect();
        trusted_assumptions.insert(c.id.clone());
        law.premises = trusted_assumptions.iter().cloned().collect();
        let mut statements = law.statements.clone();
        statements.extend(c.evidence_for.iter().cloned());
        Some(SpentTicket {
            bridge_id: c.id.clone(),
            premise_cost: trusted_assumptions.len(),
            measurements: law.measurements.clone(),
            total_measurements: law.total_measurements.clone(),
            statements,
            trusted_assumptions,
            law,
            partners: partners.len(),
            knockoff_closures: wins,
        })
    }
}

/// Verify one frozen masked nomination on a private projection. A selected
/// law is evidence for this bridge only and cannot increment CHECKED.
pub fn verify_by_closure(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
    claim: &BridgeClaim,
    alpha: crate::rat::Rat,
) -> Result<ClosureReview, String> {
    if alpha.n <= 0 || alpha.n >= alpha.d {
        return Err("invalid closure rank level".into());
    }
    let base = crate::gates::analysis(s, scope, texts)?;
    let before = cost_zero(pack::bundles_from(s, scope, &base).iter())?;
    let available = tasks(s, scope, &base)?;
    let ticket = available
        .iter()
        .find(|t| {
            t.is_real()
                && !claim.retracted
                && claim.evidence_against.is_empty()
                && claim.id == t.claim.id
                && t.claim.masked_input_sha256 == claim.masked_input_sha256
                && t.claim.relation == claim.relation
                && t.claim.entity == claim.entity
                && t.claim.left == claim.left
                && t.claim.right == claim.right
                && t.claim.evidence_for == claim.evidence_for
        })
        .and_then(|t| {
            Trial {
                s,
                scope,
                texts,
                base: &base,
            }
            .select((claim, &t.witnesses), alpha)
        });
    let replay = crate::gates::analysis(s, scope, texts)?;
    let after = cost_zero(pack::bundles_from(s, scope, &replay).iter())?;
    if before != after {
        return Err("closure changed hard witnesses".into());
    }
    Ok(ClosureReview {
        ticket,
        cost0_sha256: sha256_hex(&before),
        cost0_identical: true,
    })
}

/// Summary of one candidate's exact 3-arm dyadic-rational supermartingale after
/// synchronous held-out block evaluation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SynchronousCandidateSummary {
    pub candidate_id: u32,
    pub claim_id: String,
    pub e_value: String,
    pub wins: u16,
    pub losses: u16,
    pub ties: u16,
    pub eligible: u16,
    pub selected_ebh: bool,
    pub crossed_anytime_fwer: bool,
}

/// End-to-end report for small-vault synchronous e-value / e-BH alignment.
#[derive(Clone, Debug, Serialize)]
pub struct SynchronousEvalReport {
    pub candidates: Vec<SynchronousCandidateSummary>,
    pub selected_claim_ids: Vec<String>,
    pub checked: usize,
    pub findings: Vec<Finding>,
    pub forks: Vec<pack::WitnessBundle>,
    pub cost0_identical: bool,
    pub cost0_sha256: String,
}

/// Evaluate a frozen set of masked candidate bridge claims on a synchronous
/// family of origin-disjoint held-out blocks using `UnifiedEProcess` + exact
/// `e_bh` (finite-sample FDR <= `design.alpha` under arbitrary cross-candidate
/// dependence). Every candidate claim must match a live number-blind task on
/// the current snapshot; Cost-0 hard tensions are verified byte-identical.
pub fn apply_synchronous_evalue(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
    candidate_claims: &BTreeMap<u32, BridgeClaim>,
    design: crate::kernel::evalue_align::SynchronousDesign,
    steps: &[crate::kernel::evalue_align::SyncBlockStep],
) -> Result<SynchronousEvalReport, String> {
    use crate::kernel::evalue_align::SynchronousFamily;
    let base = crate::gates::analysis(s, scope, texts)?;
    let available = tasks(s, scope, &base)?;
    let before = cost_zero(pack::bundles_from(s, scope, &base).iter())?;

    if candidate_claims.len() != design.candidates.len()
        || !design
            .candidates
            .iter()
            .all(|cid| candidate_claims.contains_key(cid))
    {
        return Err("candidate claims must match frozen synchronous design 1-to-1".into());
    }

    // Verify every candidate claim against a real, number-blind, uncontested task
    // on this snapshot before looking at held-out outcomes.
    let mut verified_map: BTreeMap<u32, (&BridgeClaim, &BTreeSet<MeasurementId>)> = BTreeMap::new();
    let mut seen_hashes = BTreeSet::new();
    for (&cid, claim) in candidate_claims {
        if claim.retracted || !claim.evidence_against.is_empty() || claim.id.trim().is_empty() {
            return Err(format!("invalid or contested bridge claim {}", claim.id));
        }
        let task = available
            .iter()
            .find(|t| {
                t.is_real()
                    && t.claim.relation == claim.relation
                    && t.claim.entity == claim.entity
                    && t.claim.left == claim.left
                    && t.claim.right == claim.right
                    && t.claim.masked_input_sha256 == claim.masked_input_sha256
                    && t.claim.evidence_for == claim.evidence_for
            })
            .ok_or_else(|| format!("unverified masked bridge claim {}", claim.id))?;
        if !seen_hashes.insert(claim.masked_input_sha256.as_str()) {
            return Err(format!(
                "duplicate masked input in synchronous family: {}",
                claim.id
            ));
        }
        verified_map.insert(cid, (claim, &task.witnesses));
    }

    let anchors = layer_zero(s, scope, &base);
    // Reject anchor-conflicting candidates upfront before freezing/running e-BH
    // so post-hoc pruning cannot shrink the denominator below the e-BH threshold.
    for (&cid, &(claim, witnesses)) in &verified_map {
        if anchors
            .iter()
            .any(|a| conflicting_choices(s, (claim, witnesses), (&a.claim, &a.witnesses)))
        {
            return Err(format!(
                "candidate {} ({}) contradicts a deterministic anchor",
                cid, claim.id
            ));
        }
    }

    let design_alpha = design.alpha;
    let m_total = crate::kernel::Rat::integer(
        i128::try_from(design.candidates.len())
            .map_err(|_| "candidate count overflow".to_owned())?,
    );
    let mut family = SynchronousFamily::freeze(design)
        .map_err(|stop| format!("synchronous family rejected: {stop:?}"))?;
    for step in steps {
        family
            .advance_block(step.clone())
            .map_err(|stop| format!("synchronous block rejected: {stop:?}"))?;
    }

    let selected_ids: BTreeSet<u32> = family
        .select_ebh()
        .map_err(|stop| format!("e-BH selection failed: {stop:?}"))?
        .into_iter()
        .collect();
    let fwer_ids: BTreeSet<u32> = family.select_anytime_fwer().into_iter().collect();

    // Resolve mutual conflicts among e-BH selected candidates in descending e-value
    // order (tie-break ascending cid), then run an exact e-BH fixed-point shrink so
    // every surviving candidate satisfies E_i >= m / (alpha * |R*|) (preserving exact
    // finite-sample FDR <= alpha even after conflict pruning).
    let mut ranked_sel: Vec<(u32, crate::kernel::Rat)> = Vec::new();
    for &cid in &selected_ids {
        let ev = family
            .evidence(cid)
            .map_err(|stop| format!("missing evidence: {stop:?}"))?;
        ranked_sel.push((cid, ev.e()));
    }
    ranked_sel.sort_by(|&(ca, ea), &(cb, eb)| {
        eb.cmp_checked(ea)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| ca.cmp(&cb))
    });
    let mut conflict_free: Vec<(u32, crate::kernel::Rat)> = Vec::new();
    for (cid, e_val) in ranked_sel {
        let choice = verified_map[&cid];
        let clashes = conflict_free
            .iter()
            .any(|&(other, _)| conflicting_choices(s, choice, verified_map[&other]));
        if !clashes {
            conflict_free.push((cid, e_val));
        }
    }
    loop {
        let k = conflict_free.len();
        if k == 0 {
            break;
        }
        let cutoff = m_total
            .div(
                design_alpha
                    .mul(crate::kernel::Rat::integer(k as i128))
                    .map_err(|stop| format!("e-BH shrink arithmetic failed: {stop:?}"))?,
            )
            .map_err(|stop| format!("e-BH shrink arithmetic failed: {stop:?}"))?;
        let before_len = conflict_free.len();
        conflict_free.retain(|&(_, e_val)| e_val.cmp_checked(cutoff).is_ok_and(|ord| !ord.is_lt()));
        if conflict_free.len() == before_len {
            break;
        }
    }
    let admitted_ids: BTreeSet<u32> = conflict_free.into_iter().map(|(cid, _)| cid).collect();

    let mut active: Vec<Accepted<'_>> = Vec::new();
    let mut selected_claim_ids = Vec::new();
    let mut candidates = Vec::new();
    for (&cid, &(claim, witnesses)) in &verified_map {
        let ev = family
            .evidence(cid)
            .map_err(|stop| format!("missing evidence: {stop:?}"))?;
        let admitted = admitted_ids.contains(&cid);
        if admitted {
            selected_claim_ids.push(claim.id.clone());
            active.push((claim, witnesses));
        }
        candidates.push(SynchronousCandidateSummary {
            candidate_id: cid,
            claim_id: claim.id.clone(),
            e_value: ev.e().to_string(),
            wins: ev.wins(),
            losses: ev.losses(),
            ties: ev.ties(),
            eligible: ev.eligible(),
            selected_ebh: admitted,
            crossed_anytime_fwer: fwer_ids.contains(&cid),
        });
    }

    active.extend(anchors.iter().map(|a| (&a.claim, &a.witnesses)));
    let (checked, findings) = conditional(s, scope, texts, &base, &active, &[]);
    let forks = findings
        .iter()
        .map(|f| pack::balance_bundle(s, &base.index, f))
        .collect::<Result<Vec<_>, _>>()?;
    let replay = crate::gates::analysis(s, scope, texts)?;
    let current = pack::bundles_from(s, scope, &replay);
    let after = cost_zero(current.iter().chain(&forks))?;
    if before != after
        || forks
            .iter()
            .any(|f| f.kind != pack::BundleKind::Fork || f.assumption_cost == 0)
    {
        return Err("synchronous e-value overlay changed hard tensions".into());
    }
    Ok(SynchronousEvalReport {
        candidates,
        selected_claim_ids,
        checked,
        findings,
        forks,
        cost0_identical: true,
        cost0_sha256: sha256_hex(&before),
    })
}

/// Check a numerical equality certificate on an explicitly feasible system
/// of equalities. This cannot authorize a bridge or produce a SpentTicket.
pub fn verify_column_consistency(
    equalities: &[crate::certify::Row],
    point: &[crate::rat::Rat],
    weights: &[crate::rat::Rat],
    left: usize,
    right: usize,
) -> crate::rat::Checked<bool> {
    use crate::{
        certify,
        rat::{Rat, Stop},
    };
    if left == right
        || left >= point.len()
        || right >= point.len()
        || point.len() > certify::MAX_VARS
        || equalities.len() > certify::MAX_ROWS
        || equalities.len() != weights.len()
        || !weights.iter().all(|w| w.valid())
    {
        return Err(Stop::Invalid);
    }
    let mut coefficients = vec![Rat::ZERO; point.len()];
    let mut rhs = Rat::ZERO;
    for (row, &weight) in equalities.iter().zip(weights) {
        if !certify::verify_point(point.len(), &row.clone().equality()?, point) {
            return Ok(false);
        }
        for &(column, value) in &row.a {
            coefficients[column] = coefficients[column].add(value.mul(weight)?)?;
        }
        rhs = rhs.add(row.b.mul(weight)?)?;
    }
    coefficients[left] = coefficients[left].sub(Rat::ONE)?;
    coefficients[right] = coefficients[right].add(Rat::ONE)?;
    Ok(rhs == Rat::ZERO && coefficients.iter().all(|&v| v == Rat::ZERO))
}

#[cfg(test)]
mod closure_tests {
    use super::*;
    use crate::rat::{BoxQ, Rat};

    #[test]
    fn b06_infeasible_equalities_and_coincident_samples_are_not_proofs() {
        use crate::certify::Row;
        let point = [Rat::ONE, Rat::ONE];
        let rows = [
            Row::new(vec![(0, Rat::ONE)], Rat::ONE, 0),
            Row::new(vec![(1, Rat::ONE)], Rat::ONE, 1),
        ];
        let weights = [Rat::ONE, Rat::NEG_ONE];
        assert_eq!(
            verify_column_consistency(&rows, &point, &weights, 0, 1),
            Ok(true)
        );
        assert_eq!(
            verify_column_consistency(&rows, &point, &point, 0, 1),
            Ok(false)
        );
        assert_eq!(
            verify_column_consistency(&rows, &[Rat::ZERO; 2], &weights, 0, 1),
            Ok(false)
        );
    }

    #[test]
    fn b06_rank_is_exact_and_zero_controls_never_pass() {
        let level = Rat::new(1, 20).unwrap();
        assert!(rank_passes(19, 0, level));
        assert!(!rank_passes(18, 0, level));
        assert!(!rank_passes(19, 1, level));
        assert!(!rank_passes(0, 0, level));
        assert!(!rank_passes(19, 0, Rat::ONE));
    }

    #[test]
    fn x03_interval_overlap_and_spent_evidence_cannot_certify_equality() {
        let total = MeasurementId("total".into());
        let mut law = balance::RollupAccount {
            title: String::new(),
            licence: balance::RollupLicence::RecordKeys,
            state: balance::RollupState::Balanced,
            checked_legs: 2,
            expected_legs: 2,
            closed: true,
            unit: String::new(),
            sum: BoxQ::point(Rat::integer(11)),
            total: BoxQ::point(Rat::integer(11)),
            residual: BoxQ::ZERO,
            premises: Vec::new(),
            record_keys: Vec::new(),
            closed_under_self_selected_merge: false,
            measurements: BTreeSet::from([
                total.clone(),
                MeasurementId("a".into()),
                MeasurementId("b".into()),
            ]),
            total_measurements: BTreeSet::from([total]),
            statements: BTreeSet::from([StatementId("source".into())]),
            legs: Vec::new(),
            stressed_residual: Some(BoxQ::ZERO),
        };
        assert!(exact_closure(&law));
        law.stressed_residual = Some(BoxQ::new(Rat::NEG_ONE, Rat::ONE).unwrap());
        assert!(!exact_closure(&law));
        law.stressed_residual = None;
        assert!(!exact_closure(&law));
        law.stressed_residual = Some(BoxQ::ZERO);
        law.closed_under_self_selected_merge = true;
        assert!(!exact_closure(&law));
        law.closed_under_self_selected_merge = false;
        law.closed = false;
        assert!(!exact_closure(&law));
    }
}
