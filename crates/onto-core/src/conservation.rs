//! Active Evidence Conservation: what the documents contain must equal what was recorded plus
//! what is reported missing.
//!
//! Three accounts are balanced, and an account that does not balance is an error:
//! 1. text: `census = typed + untyped` (operators O1 to O4),
//! 2. relations: `legs = filled + holes` (T2 gauge graph, N1 to N3),
//! 3. output: `compiled = discharged + undischarged` (see [`crate::pack`]).
//!
//! `NOT CHECKED` never means `PASS`, and `Held` never means true: it means one value has a cue
//! tied to one number and nothing equally strong opposes it. No verdict here counts votes.
use crate::{
    causal,
    horizon::{normalized, within},
    model::*,
    period::{self, Cal, Period},
    quantity::{self, Index, Slot, label, mid, overlap},
    quotient, text,
    units::{self, Dim, Interval, UnitError},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
    sync::Arc,
};

// ───────────────────────── Balance accounts ─────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BalanceAccount {
    pub total: usize,
    pub accounted: usize,
    pub residual: usize,
}

impl BalanceAccount {
    /// The three numbers must be counted separately; this refuses an account that does not add up.
    pub fn new(
        account: &str,
        total: usize,
        accounted: usize,
        residual: usize,
    ) -> Result<Self, String> {
        let out = Self {
            total,
            accounted,
            residual,
        };
        out.check(account)?;
        Ok(out)
    }
    pub fn check(&self, account: &str) -> Result<(), String> {
        if self.accounted.checked_add(self.residual) == Some(self.total) {
            Ok(())
        } else {
            Err(format!(
                "{account} does not balance: {} != {} + {}",
                self.total, self.accounted, self.residual
            ))
        }
    }
}

/// Whether a check had anything to run on. Absence of findings is only good news when `Checked`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Coverage {
    #[serde(rename = "CHECKED")]
    Checked,
    #[serde(rename = "NOT CHECKED")]
    NotChecked,
}
impl Coverage {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Checked => "CHECKED",
            Self::NotChecked => "NOT CHECKED",
        }
    }
    fn from_count(n: usize) -> Self {
        if n > 0 {
            Self::Checked
        } else {
            Self::NotChecked
        }
    }
}

// ───────────────────────── O1: census ─────────────────────────

/// Clause ranges of `text`: sentences split at `,` `;` `|`, never at a comma inside a number.
pub fn clauses(text: &str) -> Vec<Range<usize>> {
    text::sentences(text)
        .into_iter()
        .flat_map(|sp| split_clauses(text, sp.start as usize..sp.end as usize))
        .collect()
}

fn split_clauses(text: &str, sentence: Range<usize>) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut start = sentence.start;
    let bytes = text.as_bytes();
    for (i, ch) in text[sentence.clone()].char_indices() {
        let at = sentence.start + i;
        let digit = |j: Option<usize>| j.and_then(|j| bytes.get(j)).is_some_and(u8::is_ascii_digit);
        let cut = match ch {
            ';' | '|' | '，' | '；' => true,
            ',' => !(digit(at.checked_sub(1)) && digit(Some(at + 1))),
            _ => false,
        };
        if cut {
            if start < at {
                out.push(start..at);
            }
            start = at + ch.len_utf8();
        }
    }
    if start < sentence.end {
        out.push(start..sentence.end);
    }
    out
}

/// Lowercase with single spaces, so a cue matches across line wraps and capitals.
fn fold(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// `needle` occurs in `hay` without cutting an ASCII word or number in half. Hangul particles
/// and CJK text have no word boundary to respect, so only ASCII edges are tested.
fn bounded(hay: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    let word = |c: char| c.is_ascii_alphanumeric();
    let (head, tail) = (needle.chars().next(), needle.chars().next_back());
    hay.match_indices(needle).any(|(i, _)| {
        let left = !head.is_some_and(word) || !hay[..i].chars().next_back().is_some_and(word);
        let right =
            !tail.is_some_and(word) || !hay[i + needle.len()..].chars().next().is_some_and(word);
        left && right
    })
}

#[derive(Debug, PartialEq, Eq)]
struct DocText {
    text: String,
    folded: String,
}

/// One number in a document, found without any model. Its position is the shared coordinate
/// that lets several observers be compared.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CensusAnchor {
    pub doc_id: String,
    pub start: usize,
    pub end: usize,
    pub raw: String,
    pub value: f64,
    pub unit: String,
    pub sentence_id: usize,
    pub clause_id: usize,
    pub sentence: (usize, usize),
    pub clause: (usize, usize),
    pub nums_in_clause: usize,
    pub nums_in_sent: usize,
    #[serde(skip)]
    doc: Arc<DocText>,
}

impl CensusAnchor {
    pub fn clause_text(&self) -> &str {
        self.doc
            .text
            .get(self.clause.0..self.clause.1)
            .unwrap_or_default()
    }
    pub fn sentence_text(&self) -> &str {
        self.doc
            .text
            .get(self.sentence.0..self.sentence.1)
            .unwrap_or_default()
    }
}

/// Every unit-bearing number the deterministic scanner sees in `text`, in document order.
pub fn census(doc_id: &str, text: &str) -> Vec<CensusAnchor> {
    let doc = Arc::new(DocText {
        text: text.to_owned(),
        folded: fold(text),
    });
    let mut out: Vec<CensusAnchor> = Vec::new();
    let mut clause_base = 0;
    for (sentence_id, sp) in text::sentences(text).into_iter().enumerate() {
        let sentence = (sp.start as usize, sp.end as usize);
        let parts = split_clauses(text, sentence.0..sentence.1);
        let first = out.len();
        for m in units::extract_measures_spanned(&text[sentence.0..sentence.1]) {
            let start = sentence.0 + m.start;
            let Some(local) = parts.iter().position(|c| c.contains(&start)) else {
                continue;
            };
            out.push(CensusAnchor {
                doc_id: doc_id.to_owned(),
                start,
                end: sentence.0 + m.end,
                raw: m.raw,
                value: m.value,
                unit: m.unit,
                sentence_id,
                clause_id: clause_base + local,
                sentence,
                clause: (parts[local].start, parts[local].end),
                nums_in_clause: 0,
                nums_in_sent: 0,
                doc: Arc::clone(&doc),
            });
        }
        clause_base += parts.len();
        let mut per_clause = BTreeMap::<usize, usize>::new();
        for a in &out[first..] {
            *per_clause.entry(a.clause_id).or_default() += 1;
        }
        let in_sentence = out.len() - first;
        for a in &mut out[first..] {
            a.nums_in_sent = in_sentence;
            a.nums_in_clause = per_clause.get(&a.clause_id).copied().unwrap_or(1);
        }
    }
    out
}

// ───────────────────────── O2: grade and fuse ─────────────────────────

/// Fields a typed measurement can bind to a number.
pub const WITNESS_FIELDS: [&str; 5] = ["basis", "metric", "net_of", "per", "period"];

/// One observer's claim that `field` of census anchor `anchor` has `value`, licensed by `cue`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Witness {
    /// Position in the anchor slice passed along with the witnesses.
    pub anchor: usize,
    pub field: String,
    pub value: String,
    pub cue: String,
    pub lineage: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WitnessGrade {
    /// The cue is nowhere in the document, or it only repeats the number itself.
    Absent,
    /// The cue is in the document but outside the number's clause.
    Remote,
    /// The cue is in the clause, which holds other numbers too.
    Local,
    /// The cue is in the clause and this is its only number.
    Discriminating,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Attribution {
    Silent,
    Held,
    Contested,
    Quarantined,
}

pub fn grade(anchor: &CensusAnchor, cue: &str) -> WitnessGrade {
    let cue = fold(cue);
    if cue.is_empty() || fold(&anchor.raw).contains(&cue) {
        WitnessGrade::Absent
    } else if bounded(&fold(anchor.clause_text()), &cue) {
        if anchor.nums_in_clause <= 1 {
            WitnessGrade::Discriminating
        } else {
            WitnessGrade::Local
        }
    } else if bounded(&anchor.doc.folded, &cue) {
        WitnessGrade::Remote
    } else {
        WitnessGrade::Absent
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct GradedWitness {
    pub grade: WitnessGrade,
    pub value: String,
    pub cue: String,
    pub lineage: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FusedCell {
    pub anchor: usize,
    pub field: String,
    pub attribution: Attribution,
    /// Highest grade present; it alone decides the attribution.
    pub grade: WitnessGrade,
    /// Held on a clause that also holds other numbers. Weaker than a discriminating cue.
    pub provisional: bool,
    pub values: BTreeSet<String>,
    /// Different values backed only by a lower grade. Shown, never decisive.
    pub weaker_dissent: BTreeSet<String>,
    pub witnesses: BTreeSet<GradedWitness>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FusionReport {
    /// Every `(anchor, field)` with a witness. A pair that is not listed is `Silent`.
    pub cells: Vec<FusedCell>,
    pub held: usize,
    pub held_provisional: usize,
    pub contested: usize,
    pub quarantined: usize,
    pub silent: usize,
    pub grades: BTreeMap<WitnessGrade, usize>,
    /// `census = typed + untyped`, counted in anchors.
    pub balance: BalanceAccount,
}

impl FusionReport {
    pub fn cell(&self, anchor: usize, field: &str) -> Option<&FusedCell> {
        self.cells
            .binary_search_by(|c| (c.anchor, c.field.as_str()).cmp(&(anchor, field)))
            .ok()
            .map(|i| &self.cells[i])
    }
    pub fn attribution(&self, anchor: usize, field: &str) -> Attribution {
        self.cell(anchor, field)
            .map_or(Attribution::Silent, |c| c.attribution)
    }
}

/// Two values can both be right: equal text, or one date that only refines the other.
fn compatible(field: &str, a: &str, b: &str) -> bool {
    a == b
        || (field == "period"
            && !a.contains("..")
            && !b.contains("..")
            && (a.starts_with(&format!("{b}-")) || b.starts_with(&format!("{a}-"))))
}

fn canonical_value(field: &str, value: &str) -> String {
    if field == "period" {
        value.trim().to_lowercase()
    } else {
        normalized(value)
    }
}

/// Fuse witnesses by set union, then read each cell off the highest grade present.
///
/// The result depends only on the set of witnesses, so arrival order and repeats change nothing.
/// Lineages are listed but never counted: two equally strong incompatible values stay `Contested`.
pub fn grade_and_fuse(
    anchors: &[CensusAnchor],
    witnesses: &[Witness],
) -> Result<FusionReport, String> {
    let mut cells = BTreeMap::<(usize, &str), BTreeSet<GradedWitness>>::new();
    let mut fields: BTreeSet<&str> = WITNESS_FIELDS.into_iter().collect();
    for w in witnesses {
        let anchor = anchors
            .get(w.anchor)
            .ok_or_else(|| format!("witness names unknown anchor {}", w.anchor))?;
        let value = canonical_value(&w.field, &w.value);
        if w.field.trim().is_empty() || value.is_empty() {
            return Err("witness needs a field and a value; leave unknown fields out".into());
        }
        fields.insert(&w.field);
        cells
            .entry((w.anchor, &w.field))
            .or_default()
            .insert(GradedWitness {
                grade: grade(anchor, &w.cue),
                value,
                cue: w.cue.clone(),
                lineage: w.lineage.clone(),
            });
    }
    let mut report = FusionReport {
        cells: Vec::with_capacity(cells.len()),
        held: 0,
        held_provisional: 0,
        contested: 0,
        quarantined: 0,
        silent: 0,
        grades: BTreeMap::new(),
        balance: BalanceAccount {
            total: 0,
            accounted: 0,
            residual: 0,
        },
    };
    let mut typed = vec![false; anchors.len()];
    for ((anchor, field), witnesses) in cells {
        typed[anchor] = true;
        for w in &witnesses {
            *report.grades.entry(w.grade).or_default() += 1;
        }
        let top = witnesses
            .iter()
            .map(|w| w.grade)
            .max()
            .unwrap_or(WitnessGrade::Absent);
        let values: BTreeSet<String> = witnesses
            .iter()
            .filter(|w| w.grade == top)
            .map(|w| w.value.clone())
            .collect();
        let agree = values
            .iter()
            .all(|a| values.iter().all(|b| compatible(field, a, b)));
        let attribution = match (top >= WitnessGrade::Local, agree) {
            (false, _) => Attribution::Quarantined,
            (true, true) => Attribution::Held,
            (true, false) => Attribution::Contested,
        };
        let provisional = attribution == Attribution::Held && top == WitnessGrade::Local;
        match attribution {
            Attribution::Held => {
                report.held += 1;
                report.held_provisional += usize::from(provisional);
            }
            Attribution::Contested => report.contested += 1,
            Attribution::Quarantined => report.quarantined += 1,
            Attribution::Silent => {}
        }
        let weaker_dissent = witnesses
            .iter()
            .filter(|w| w.grade < top && !values.iter().any(|v| compatible(field, v, &w.value)))
            .map(|w| w.value.clone())
            .collect();
        report.cells.push(FusedCell {
            anchor,
            field: field.to_owned(),
            attribution,
            grade: top,
            provisional,
            values,
            weaker_dissent,
            witnesses,
        });
    }
    report.silent = anchors.len() * fields.len() - report.cells.len();
    report.balance = BalanceAccount::new(
        "text account (census = typed + untyped)",
        anchors.len(),
        typed.iter().filter(|t| **t).count(),
        typed.iter().filter(|t| !**t).count(),
    )?;
    Ok(report)
}

// ───────────────────────── O3: target-decoy calibration ─────────────────────────

/// How often the grader accepts a cue on a number it does not belong to, per field.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DecoyStats {
    pub field: String,
    /// Distinct witnesses proposed, and those graded `Local` or better.
    pub proposed: usize,
    pub accepted: usize,
    pub tried_doc: usize,
    pub passed_doc: usize,
    pub tried_sent: usize,
    pub passed_sent: usize,
    /// `(1 + passed) / tried`, or `None` when no decoy could be built.
    pub alpha_doc: Option<f64>,
    pub alpha_sent: Option<f64>,
    /// `max(alpha) * proposed / accepted`, capped at 1. An estimate that assumes wrong bindings
    /// pass as often as decoys do, not a guarantee.
    pub estimated_false_share: Option<f64>,
}

/// Move every witness to a number it was not claimed for and grade it again. No labels needed.
/// Decoys: half a document further on, and the next number in the same sentence.
pub fn decoy_calibrate(anchors: &[CensusAnchor], witnesses: &[Witness]) -> Vec<DecoyStats> {
    let mut docs = BTreeMap::<&str, Vec<usize>>::new();
    let mut sentences = BTreeMap::<(&str, usize), Vec<usize>>::new();
    for (i, a) in anchors.iter().enumerate() {
        docs.entry(&a.doc_id).or_default().push(i);
        sentences
            .entry((&a.doc_id, a.sentence_id))
            .or_default()
            .push(i);
    }
    let shifted = |group: Option<&Vec<usize>>, i: usize, by: usize| -> Option<usize> {
        let group = group?;
        let at = group.binary_search(&i).ok()?;
        let j = *group.get((at + by) % group.len())?;
        (j != i).then_some(j)
    };
    let mut out = BTreeMap::<&str, DecoyStats>::new();
    for w in witnesses.iter().collect::<BTreeSet<_>>() {
        let Some(a) = anchors.get(w.anchor) else {
            continue;
        };
        let row = out.entry(&w.field).or_insert_with(|| DecoyStats {
            field: w.field.clone(),
            proposed: 0,
            accepted: 0,
            tried_doc: 0,
            passed_doc: 0,
            tried_sent: 0,
            passed_sent: 0,
            alpha_doc: None,
            alpha_sent: None,
            estimated_false_share: None,
        });
        row.proposed += 1;
        row.accepted += usize::from(grade(a, &w.cue) >= WitnessGrade::Local);
        let doc = docs.get(a.doc_id.as_str());
        let half = doc.map_or(0, |d| d.len() / 2);
        if let Some(j) = shifted(doc, w.anchor, half) {
            row.tried_doc += 1;
            row.passed_doc += usize::from(grade(&anchors[j], &w.cue) >= WitnessGrade::Local);
        }
        let sentence = sentences.get(&(a.doc_id.as_str(), a.sentence_id));
        if let Some(j) = shifted(sentence, w.anchor, 1) {
            row.tried_sent += 1;
            row.passed_sent += usize::from(grade(&anchors[j], &w.cue) >= WitnessGrade::Local);
        }
    }
    out.into_values()
        .map(|mut row| {
            let alpha = |passed: usize, tried: usize| {
                (tried > 0).then(|| ((1 + passed) as f64 / tried as f64).min(1.0))
            };
            row.alpha_doc = alpha(row.passed_doc, row.tried_doc);
            row.alpha_sent = alpha(row.passed_sent, row.tried_sent);
            let worst = match (row.alpha_doc, row.alpha_sent) {
                (Some(a), Some(b)) => Some(a.max(b)),
                (a, b) => a.or(b),
            };
            row.estimated_false_share = worst
                .filter(|_| row.accepted > 0)
                .map(|a| (a * row.proposed as f64 / row.accepted as f64).min(1.0));
            row
        })
        .collect()
}

// ───────────────────────── O4: residue ─────────────────────────

/// A rule needs this many documents behind it before it may accuse a number of missing a field.
pub const MIN_RULE_DOCS: usize = 3;
/// Below this fill rate the observers effectively never state the field.
pub const NEAR_ZERO_FILL: f64 = 0.01;

/// A number whose sentence contains words that elsewhere came with `field`, yet nobody filled it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Omission {
    pub anchor: usize,
    pub field: String,
    pub token: String,
    pub score: f64,
    pub seen: usize,
    pub filled: usize,
    pub docs: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FieldFill {
    pub field: String,
    pub filled: usize,
    pub docs: usize,
    pub fill_rate: f64,
    pub rules: usize,
    /// `CHECKED`, `NOT CHECKED` (too few documents for a rule) or `NOT OBSERVABLE`.
    pub status: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ResidueReport {
    pub omissions: Vec<Omission>,
    pub rules_learned: usize,
    pub fields: Vec<FieldFill>,
    /// Fields no observer states. "No omissions" must never be read as good news for these.
    pub not_observable_fields: Vec<String>,
}

/// Lower end of the 95% Wilson score interval for `hits / n`.
pub fn wilson_lower(hits: usize, n: usize) -> f64 {
    if n == 0 {
        return 0.0;
    }
    let z = 1.96f64;
    let n = n as f64;
    let p = hits as f64 / n;
    let z2 = z * z;
    let spread = z * (p * (1.0 - p) / n + z2 / (4.0 * n * n)).sqrt();
    ((p + z2 / (2.0 * n) - spread) / (1.0 + z2 / n)).max(0.0)
}

/// Words and adjacent word pairs of a sentence.
fn context(sentence: &str) -> BTreeSet<String> {
    let low = sentence.to_lowercase();
    let words: Vec<&str> = low
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    words
        .windows(2)
        .map(|w| format!("{} {}", w[0], w[1]))
        .chain(words.iter().map(|w| (*w).to_owned()))
        .collect()
}

/// Omissions the corpus itself predicts. The vocabulary comes only from numbers whose fields
/// were filled; there is no built-in word list.
pub fn residue(anchors: &[CensusAnchor], fused: &FusionReport) -> ResidueReport {
    let fields: Vec<&str> = fused
        .cells
        .iter()
        .map(|c| c.field.as_str())
        .chain(WITNESS_FIELDS)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let f_count = fields.len();
    let mut filled = vec![false; anchors.len() * f_count];
    for c in &fused.cells {
        if matches!(c.attribution, Attribution::Held | Attribution::Contested)
            && let Ok(f) = fields.binary_search(&c.field.as_str())
            && let Some(slot) = filled.get_mut(c.anchor * f_count + f)
        {
            *slot = true;
        }
    }

    // Numbers in one sentence share its context, so tokenize each sentence once.
    let mut vocabulary = BTreeMap::<String, usize>::new();
    let mut contexts = BTreeMap::<(&str, usize), Vec<usize>>::new();
    for a in anchors {
        contexts
            .entry((&a.doc_id, a.sentence_id))
            .or_insert_with(|| {
                context(a.sentence_text())
                    .into_iter()
                    .map(|t| {
                        let next = vocabulary.len();
                        *vocabulary.entry(t).or_insert(next)
                    })
                    .collect()
            });
    }
    let mut by_doc: Vec<usize> = (0..anchors.len()).collect();
    by_doc.sort_by(|a, b| (&anchors[*a].doc_id, *a).cmp(&(&anchors[*b].doc_id, *b)));
    let tokens = vocabulary.len();
    let mut seen = vec![0usize; tokens];
    let mut hits = vec![0usize; tokens * f_count];
    let mut docs = vec![0usize; tokens * f_count];
    let mut last_doc = vec![usize::MAX; tokens * f_count];
    let mut field_hits = vec![0usize; f_count];
    let mut field_docs = vec![BTreeSet::new(); f_count];
    let mut doc_no = 0;
    let mut previous: Option<&str> = None;
    for &i in &by_doc {
        let a = &anchors[i];
        if previous.is_some_and(|p| p != a.doc_id) {
            doc_no += 1;
        }
        previous = Some(&a.doc_id);
        for f in 0..f_count {
            if filled[i * f_count + f] {
                field_hits[f] += 1;
                field_docs[f].insert(doc_no);
            }
        }
        for &t in contexts
            .get(&(a.doc_id.as_str(), a.sentence_id))
            .into_iter()
            .flatten()
        {
            seen[t] += 1;
            for f in 0..f_count {
                let k = t * f_count + f;
                if filled[i * f_count + f] {
                    hits[k] += 1;
                    if last_doc[k] != doc_no {
                        last_doc[k] = doc_no;
                        docs[k] += 1;
                    }
                }
            }
        }
    }

    let total = anchors.len().max(1) as f64;
    let base: Vec<f64> = field_hits.iter().map(|h| *h as f64 / total).collect();
    let mut rules = vec![0usize; f_count];
    let mut lift = vec![0.0f64; tokens * f_count];
    for (t, uses) in seen.iter().enumerate() {
        for f in 0..f_count {
            let k = t * f_count + f;
            if docs[k] >= MIN_RULE_DOCS {
                let score = wilson_lower(hits[k], *uses) - base[f];
                if score > 0.0 {
                    lift[k] = score;
                    rules[f] += 1;
                }
            }
        }
    }
    let names: BTreeMap<usize, &str> = vocabulary.iter().map(|(t, i)| (*i, t.as_str())).collect();
    let mut omissions = Vec::new();
    for (i, a) in anchors.iter().enumerate() {
        let Some(ctx) = contexts.get(&(a.doc_id.as_str(), a.sentence_id)) else {
            continue;
        };
        for f in 0..f_count {
            if filled[i * f_count + f] {
                continue;
            }
            // Ties go to the alphabetically first token, which is the context order.
            let mut best: Option<(f64, usize)> = None;
            for &t in ctx {
                let score = lift[t * f_count + f];
                if score > 0.0 && best.is_none_or(|(b, _)| score > b) {
                    best = Some((score, t));
                }
            }
            if let Some((score, t)) = best {
                let k = t * f_count + f;
                omissions.push(Omission {
                    anchor: i,
                    field: fields[f].to_owned(),
                    token: names.get(&t).copied().unwrap_or_default().to_owned(),
                    score,
                    seen: seen[t],
                    filled: hits[k],
                    docs: docs[k],
                });
            }
        }
    }
    omissions.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then_with(|| (a.anchor, &a.field).cmp(&(b.anchor, &b.field)))
    });
    let fields: Vec<FieldFill> = fields
        .iter()
        .enumerate()
        .map(|(f, name)| FieldFill {
            field: (*name).to_owned(),
            filled: field_hits[f],
            docs: field_docs[f].len(),
            fill_rate: base[f],
            rules: rules[f],
            status: if base[f] < NEAR_ZERO_FILL {
                "NOT OBSERVABLE"
            } else if rules[f] == 0 {
                "NOT CHECKED"
            } else {
                "CHECKED"
            },
        })
        .collect();
    ResidueReport {
        omissions,
        rules_learned: rules.iter().sum(),
        not_observable_fields: fields
            .iter()
            .filter(|f| f.status == "NOT OBSERVABLE")
            .map(|f| f.field.clone())
            .collect(),
        fields,
    }
}

// ───────────────────────── T2: gauge graph ─────────────────────────

/// `lo <= ln(x_to / x_from) <= hi`, stated by the record at index `statement`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct GaugeEdge {
    pub from: usize,
    pub to: usize,
    pub lo: f64,
    pub hi: f64,
    pub statement: usize,
}

/// `Ok(None)`: some assignment of positive values satisfies every edge. `Ok(Some(c))`: the
/// records in `c` form one cycle that no assignment satisfies. The cycle is simple, so dropping
/// any one of its records removes that contradiction.
///
/// Bellman-Ford over difference constraints. The predecessor graph is inspected every round
/// because a cycle there is already a proof, which avoids the full `n` rounds.
pub fn gauge_conflict(n: usize, edges: &[GaugeEdge]) -> Result<Option<Vec<usize>>, String> {
    const EPS: f64 = 1e-9;
    if edges
        .iter()
        .any(|e| e.from >= n || e.to >= n || !e.lo.is_finite() || !e.hi.is_finite() || e.lo > e.hi)
    {
        return Err("gauge edge has an unknown vertex or an invalid interval".into());
    }
    let arcs: Vec<(usize, usize, f64, usize)> = edges
        .iter()
        .enumerate()
        .flat_map(|(k, e)| [(e.from, e.to, e.hi, k), (e.to, e.from, -e.lo, k)])
        .collect();
    let mut dist = vec![0.0f64; n];
    let mut pred: Vec<Option<usize>> = vec![None; n];
    for _ in 0..=n {
        let mut changed = false;
        for (k, &(u, v, w, _)) in arcs.iter().enumerate() {
            if dist[u] + w < dist[v] - EPS {
                dist[v] = dist[u] + w;
                pred[v] = Some(k);
                changed = true;
            }
        }
        if !changed {
            return Ok(None);
        }
        if let Some(cycle) = predecessor_cycle(&pred, &arcs) {
            return Ok(Some(
                cycle
                    .into_iter()
                    .map(|k| edges[arcs[k].3].statement)
                    .collect(),
            ));
        }
    }
    Err("gauge constraints did not settle".into())
}

fn predecessor_cycle(
    pred: &[Option<usize>],
    arcs: &[(usize, usize, f64, usize)],
) -> Option<Vec<usize>> {
    let mut mark = vec![0usize; pred.len()];
    for start in 0..pred.len() {
        let stamp = start + 1;
        let mut v = start;
        while mark[v] == 0 {
            mark[v] = stamp;
            match pred[v] {
                Some(k) => v = arcs[k].0,
                None => break,
            }
        }
        if mark[v] != stamp || pred[v].is_none() {
            continue;
        }
        let head = v;
        let mut cycle = Vec::new();
        while let Some(k) = pred[v] {
            cycle.push(k);
            v = arcs[k].0;
            if v == head {
                cycle.reverse();
                return Some(cycle);
            }
        }
    }
    None
}

/// `|E| - |V| + c`: how many edges join vertices that were already connected.
pub fn betti1(n: usize, edges: impl IntoIterator<Item = (usize, usize)>) -> usize {
    let mut parent: Vec<usize> = (0..n).collect();
    let mut independent = 0;
    for (a, b) in edges {
        let (a, b) = (find(&mut parent, a), find(&mut parent, b));
        if a == b {
            independent += 1;
        } else {
            parent[a.max(b)] = a.min(b);
        }
    }
    independent
}

fn find(parent: &mut [usize], mut v: usize) -> usize {
    while parent[v] != v {
        parent[v] = parent[parent[v]];
        v = parent[v];
    }
    v
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationKind {
    Value,
    Ratio,
    Growth,
}

/// Quantities that different records relate to each other.
struct RelationGraph {
    /// Vertex 0 is the reference `1`; an absolute value is an edge from it.
    labels: Vec<String>,
    slots: Vec<Option<Slot>>,
    edges: Vec<GaugeEdge>,
    facts: Vec<EdgeFact>,
    dims: Dimensions,
    skipped_nonpositive: usize,
    skipped_dimension: usize,
    skipped_ambiguous: usize,
}

/// Does this slot relate two quantities? `1,450 kg/m^2` recorded with `per = m^2` repeats its unit,
/// and a stock or a flow is an amount whatever stands in that field.
fn divides(slot: &Slot, readings: &[quantity::Reading<'_>]) -> bool {
    slot.kind == "intensive"
        && !slot.per.is_empty()
        && !readings
            .iter()
            .filter_map(|r| r.m.denominator())
            .any(units::names_unit)
}

/// Dimensions of all vertices relative to each other: a union-find whose links carry
/// `dim(vertex) / dim(parent)`. Amounts that nobody stated have no dimension of their own, but two
/// ratios over one such amount still fix each other, so no cycle can mix mass and force.
struct Dimensions {
    parent: Vec<(usize, Dim)>,
    size: Vec<usize>,
}

impl Default for Dimensions {
    fn default() -> Self {
        Self {
            parent: vec![(0, Dim::default())],
            size: vec![1],
        }
    }
}

impl Dimensions {
    fn add(&mut self) {
        self.parent.push((self.parent.len(), Dim::default()));
        self.size.push(1);
    }

    /// Root of `v` and `dim(v) / dim(root)`. Union by size keeps this walk short.
    fn root(&self, mut v: usize) -> Option<(usize, Dim)> {
        let mut dim = Dim::default();
        while self.parent[v].0 != v {
            let (up, link) = &self.parent[v];
            dim = units::dim_product(&dim, link)?;
            v = *up;
        }
        Some((v, dim))
    }

    /// Record `dim(to) = ratio * dim(from)`. `false`, and no change, when that contradicts what is
    /// known or cannot be expressed.
    fn relate(&mut self, from: usize, to: usize, ratio: &Dim) -> bool {
        self.try_relate(from, to, ratio).unwrap_or(false)
    }

    fn try_relate(&mut self, from: usize, to: usize, ratio: &Dim) -> Option<bool> {
        let ((a, from), (b, to)) = (self.root(from)?, self.root(to)?);
        let want = units::dim_product(ratio, &from)?;
        if a == b {
            return Some(want == to);
        }
        // dim(b) / dim(a)
        let link = units::dim_product(&want, &units::dim_inverse(&to)?)?;
        let (child, root, link) = if self.size[b] <= self.size[a] {
            (b, a, link)
        } else {
            (a, b, units::dim_inverse(&link)?)
        };
        self.parent[child] = (root, link);
        self.size[root] += self.size[child];
        Some(true)
    }
}

struct EdgeFact {
    kind: RelationKind,
    statement: StatementId,
    measurement: MeasurementId,
    raw: String,
    /// Factor from `from` to `to`, in canonical units.
    value: Interval,
}

/// Entity, metric, period, basis, deductions and lane (see [`lanes`]).
type AmountKey = (EntityId, String, String, String, BTreeSet<String>, String);

impl RelationGraph {
    fn vertex(&mut self, s: &State, slot: Slot) -> usize {
        self.labels.push(label(s, &slot));
        let v = self.labels.len() - 1;
        self.dims.add();
        if !slot.kind.is_empty() {
            // Vertex 0 is the number 1, so this fixes the dimension of a stated amount.
            self.dims.relate(0, v, &slot.dim);
        }
        self.slots.push(Some(slot));
        v
    }
    fn link(&mut self, from: usize, to: usize, fact: EdgeFact) {
        if fact.value.lo <= 0.0 {
            self.skipped_nonpositive += 1;
            return;
        }
        self.edges.push(GaugeEdge {
            from,
            to,
            lo: fact.value.lo.ln(),
            hi: fact.value.hi.ln(),
            statement: self.facts.len(),
        });
        self.facts.push(fact);
    }

    fn build(s: &State, index: &Index<'_>) -> Self {
        let mut g = Self {
            labels: vec!["reference".into()],
            slots: vec![None],
            edges: Vec::new(),
            facts: Vec::new(),
            dims: Dimensions::default(),
            skipped_nonpositive: 0,
            skipped_dimension: 0,
            skipped_ambiguous: 0,
        };
        let mut amounts = Amounts::default();
        let (ratios, plain): (Vec<_>, Vec<_>) =
            index.slots.iter().partition(|(k, r)| divides(k, r));
        for (slot, _) in plain {
            for (lane, stated) in lanes(s, index, slot) {
                let v = g.vertex(s, slot.clone());
                // A ratio without a denominator stays on its own vertex and can check nothing.
                if slot.kind != "intensive" && slot.per.is_empty() {
                    amounts
                        .stated
                        .entry(amount_key(slot, &lane))
                        .or_default()
                        .push(v);
                }
                for r in stated {
                    g.link(0, v, r.fact(RelationKind::Value));
                }
            }
        }
        for (slot, _) in ratios {
            for (lane, stated) in lanes(s, index, slot) {
                g.relate(s, slot, &lane, stated, &mut amounts);
            }
        }
        g
    }

    /// Add the edges of one ratio or growth rate.
    fn relate(
        &mut self,
        s: &State,
        slot: &Slot,
        lane: &str,
        stated: Vec<Stated>,
        amounts: &mut Amounts,
    ) {
        let base = Base::of(slot);
        let amount = |metric: &str, period: &str, net_of: BTreeSet<String>| Slot {
            metric: metric.to_owned(),
            period: period.to_owned(),
            net_of,
            kind: "",
            per: String::new(),
            dim: Dim::default(),
            ..slot.clone()
        };
        let to = amount(&slot.metric, &slot.period, slot.net_of.clone());
        let from = match &base {
            Base::Growth(p) => amount(&slot.metric, p, slot.net_of.clone()),
            Base::Amount => amount(&slot.per, &slot.period, BTreeSet::new()),
            // "12% vs 2025" on a 2025 record: the base is a date, never a quantity of that name.
            Base::Unusable => {
                self.skipped_ambiguous += stated.len();
                return;
            }
        };
        if amount_key(&from, lane) == amount_key(&to, lane) {
            self.skipped_ambiguous += stated.len();
            return;
        }
        let ratio = base == Base::Amount;
        let mut ends = Vec::new();
        for (end, denominator) in [(from, true), (to, false)] {
            let found = amounts.bind(&self.slots, &end, lane, ratio, ratio && denominator);
            let v = match found {
                Bound::To(v) => v,
                Bound::Ambiguous => {
                    self.skipped_ambiguous += stated.len();
                    return;
                }
                Bound::Nothing => {
                    let key = amount_key(&end, lane);
                    let v = self.vertex(s, end);
                    amounts.implied.insert(key, v);
                    v
                }
            };
            ends.push(v);
        }
        let [from, to] = ends[..] else {
            return;
        };
        if !self.dims.relate(from, to, &slot.dim) {
            self.skipped_dimension += stated.len();
            return;
        }
        for mut r in stated {
            if ratio {
                self.link(from, to, r.fact(RelationKind::Ratio));
            } else if r.value.hi.abs() < 1.0 && r.value.lo.abs() < 1.0 {
                // "up 12%" multiplies the base by 1.12.
                r.value = Interval {
                    lo: 1.0 + r.value.lo,
                    hi: 1.0 + r.value.hi,
                };
                self.link(from, to, r.fact(RelationKind::Growth));
            } else {
                // "150% of last year" and "up 150%" read the same here, so take neither.
                self.skipped_ambiguous += 1;
            }
        }
    }

    /// Ratios and growth rates between dated quantities. An undated specification states no
    /// quantity that a source could be asked for, so it forces no hole.
    fn relations(&self) -> impl Iterator<Item = (&GaugeEdge, &EdgeFact)> {
        self.edges.iter().zip(&self.facts).filter(|(e, f)| {
            f.kind != RelationKind::Value
                && self.slots[e.to]
                    .as_ref()
                    .is_some_and(|k| !k.period.is_empty())
        })
    }

    /// Agreed absolute value of each vertex, with the statements that give it.
    fn absolutes(&self, index: &Index<'_>) -> Vec<Option<(Interval, Vec<StatementId>)>> {
        self.slots
            .iter()
            .map(|slot| {
                slot.as_ref()
                    .filter(|k| !k.kind.is_empty())
                    .and_then(|k| index.agreed(k))
            })
            .collect()
    }

    /// What the rest of a cycle implies for the factor of `closing`.
    fn implied(&self, cycle: &[usize], closing: usize) -> Option<Interval> {
        let end = &self.edges[closing];
        let mut left: Vec<usize> = cycle.iter().copied().filter(|e| *e != closing).collect();
        let (mut at, mut lo, mut hi) = (end.from, 0.0, 0.0);
        while !left.is_empty() {
            let i = left
                .iter()
                .position(|e| self.edges[*e].from == at || self.edges[*e].to == at)?;
            let e = &self.edges[left.swap_remove(i)];
            if e.from == at {
                (lo, hi, at) = (lo + e.lo, hi + e.hi, e.to);
            } else {
                (lo, hi, at) = (lo - e.hi, hi - e.lo, e.from);
            }
        }
        (at == end.to).then(|| Interval::new(f64::exp(lo), f64::exp(hi)).ok())?
    }
}

fn amount_key(slot: &Slot, lane: &str) -> AmountKey {
    (
        slot.entity.clone(),
        slot.metric.clone(),
        slot.period.clone(),
        slot.basis.clone(),
        slot.net_of.clone(),
        lane.to_owned(),
    )
}

/// What one statement says about one slot.
struct Stated {
    statement: StatementId,
    measurement: MeasurementId,
    raw: String,
    value: Interval,
}

impl Stated {
    fn fact(self, kind: RelationKind) -> EdgeFact {
        EdgeFact {
            kind,
            statement: self.statement,
            measurement: self.measurement,
            raw: self.raw,
            value: self.value,
        }
    }
}

/// One entry per statement, because a statement repeating itself is not a second witness. All
/// dated numbers share the lane `""`. Without a date nothing shows that two documents mean the
/// same quantity, so each document is a lane of its own and no cycle can leave it.
fn lanes(s: &State, index: &Index<'_>, slot: &Slot) -> BTreeMap<String, Vec<Stated>> {
    let mut by_statement = BTreeMap::<&StatementId, Vec<quantity::Reading<'_>>>::new();
    for r in index.slots.get(slot).into_iter().flatten() {
        by_statement
            .entry(&r.m.statement)
            .or_default()
            .push(r.clone());
    }
    let mut out = BTreeMap::<String, Vec<Stated>>::new();
    for (statement, readings) in by_statement {
        let (Some((value, _)), Some(first)) = (quantity::agreed(&readings), readings.first())
        else {
            continue;
        };
        let lane = if slot.period.is_empty() {
            s.statements
                .get(statement)
                .and_then(quantity::only_source)
                .map_or_else(
                    || format!("statement {}", statement.as_str()),
                    |d| d.0.clone(),
                )
        } else {
            String::new()
        };
        out.entry(lane).or_default().push(Stated {
            statement: statement.clone(),
            measurement: first.m.id.clone(),
            raw: first.m.raw.clone(),
            value,
        });
    }
    out
}

/// What the denominator of a relative number names.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Base {
    /// A quantity: `per = GDP`.
    Amount,
    /// An earlier period of the same calendar: `per = FY2023` on an FY2024 record is growth.
    Growth(String),
    /// A period that cannot be the base of this number.
    Unusable,
}

impl Base {
    fn of(slot: &Slot) -> Self {
        let Some(base) = quotient::base_period(&slot.per) else {
            return Self::Amount;
        };
        match period::parse(&slot.period) {
            Some(now)
                if slot.dim == Dim::default()
                    && now.period.cal() == base.cal()
                    && base.begins() < now.period.begins() =>
            {
                Self::Growth(base.key())
            }
            _ => Self::Unusable,
        }
    }
}

enum Bound {
    To(usize),
    Ambiguous,
    Nothing,
}

/// Vertices that a ratio may bind to.
#[derive(Default)]
struct Amounts {
    stated: BTreeMap<AmountKey, Vec<usize>>,
    /// Amounts that only relations mention.
    implied: BTreeMap<AmountKey, usize>,
}

impl Amounts {
    /// Exact basis and period first. A ratio at an instant may then take the flow whose window
    /// closes at that instant (debt at end-2025 over the GDP of 2025), and a denominator may be
    /// stated without the basis of the ratio ("net debt as % of GDP" names no net GDP).
    fn bind(
        &self,
        slots: &[Option<Slot>],
        end: &Slot,
        lane: &str,
        closing: bool,
        plain: bool,
    ) -> Bound {
        let bare = Slot {
            basis: String::new(),
            ..end.clone()
        };
        for want in [Some(end), plain.then_some(&bare)].into_iter().flatten() {
            let exact = self.stated.get(&amount_key(want, lane));
            let found = match exact {
                Some(v) => v.clone(),
                None if closing => self.closing_flows(slots, want, lane),
                None => Vec::new(),
            };
            match found[..] {
                [] => {}
                [v] => return Bound::To(v),
                // A stock and a flow of one name, or a year and its last quarter.
                _ => return Bound::Ambiguous,
            }
        }
        self.implied
            .get(&amount_key(end, lane))
            .map_or(Bound::Nothing, |v| Bound::To(*v))
    }

    fn closing_flows(&self, slots: &[Option<Slot>], want: &Slot, lane: &str) -> Vec<usize> {
        let at = period::parse(&want.period).map(|p| p.period);
        let Some(at) = at.filter(Period::is_instant) else {
            return Vec::new();
        };
        let first = Slot {
            period: String::new(),
            basis: String::new(),
            net_of: BTreeSet::new(),
            ..want.clone()
        };
        self.stated
            .range(amount_key(&first, "")..)
            .take_while(|(k, _)| k.0 == want.entity && k.1 == want.metric)
            .filter(|(k, _)| k.3 == want.basis && k.4 == want.net_of && k.5 == lane)
            .filter(|(k, _)| {
                period::parse(&k.2)
                    .and_then(|p| p.period.closing())
                    .is_some_and(|end| end.key() == at.key())
            })
            .flat_map(|(_, v)| v)
            .copied()
            .filter(|v| slots[*v].as_ref().is_some_and(|k| k.kind == "flow"))
            .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GaugeConflict {
    pub statements: Vec<StatementId>,
    pub measurements: Vec<MeasurementId>,
    pub quantities: Vec<String>,
    pub stated: Interval,
    pub implied: Interval,
    pub arithmetic: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GaugeReport {
    /// `NOT CHECKED` when no cycle exists: a forest of relations is consistent by construction.
    pub status: Coverage,
    pub vertices: usize,
    pub edges: usize,
    pub ratio_edges: usize,
    pub growth_edges: usize,
    /// Independent checks available from absolute values alone, and with ratios included.
    pub betti1_abs_only: usize,
    pub betti1_full: usize,
    pub delta_betti1: usize,
    pub skipped_nonpositive: usize,
    pub skipped_dimension: usize,
    pub skipped_ambiguous: usize,
    pub skipped_unbound_period: usize,
    pub skipped_unit: usize,
    /// Records of undated tables that lost a row label. One document contradicting itself in such
    /// a table is not reported as a conflict, so this must be shown.
    pub skipped_underkeyed: usize,
    /// Edge-disjoint contradictions, each a simple cycle.
    pub conflicts: Vec<GaugeConflict>,
    pub conflicts_truncated: bool,
    /// Set only if the solver refused its input; the graph is then `NOT CHECKED`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Do the stated values, ratios and growth rates have any common solution?
pub fn audit_gauge_graph(s: &State, scope: Option<&InquiryId>) -> GaugeReport {
    let index = Index::build(s, scope);
    gauge_report(&index, &RelationGraph::build(s, &index))
}

fn gauge_report(index: &Index<'_>, g: &RelationGraph) -> GaugeReport {
    const MAX_CONFLICTS: usize = 32;
    let n = g.labels.len();
    let count = |k: RelationKind| g.facts.iter().filter(|f| f.kind == k).count();
    let pairs = |all: bool| {
        g.edges
            .iter()
            .zip(&g.facts)
            .filter(move |(_, f)| all || f.kind == RelationKind::Value)
            .map(|(e, _)| (e.from, e.to))
    };
    let (abs_only, full) = (betti1(n, pairs(false)), betti1(n, pairs(true)));
    let mut report = GaugeReport {
        status: Coverage::from_count(full),
        vertices: n - 1,
        edges: g.edges.len(),
        ratio_edges: count(RelationKind::Ratio),
        growth_edges: count(RelationKind::Growth),
        betti1_abs_only: abs_only,
        betti1_full: full,
        delta_betti1: full - abs_only,
        skipped_nonpositive: g.skipped_nonpositive,
        skipped_dimension: g.skipped_dimension,
        skipped_ambiguous: g.skipped_ambiguous + index.skipped_ambiguous,
        skipped_unbound_period: index.skipped_period,
        skipped_unit: index.skipped_unit,
        skipped_underkeyed: index.skipped_underkeyed,
        conflicts: Vec::new(),
        conflicts_truncated: false,
        error: None,
    };
    let mut live = g.edges.clone();
    loop {
        match gauge_conflict(n, &live) {
            Ok(None) => break,
            Ok(Some(_)) if report.conflicts.len() == MAX_CONFLICTS => {
                report.conflicts_truncated = true;
                break;
            }
            Ok(Some(cycle)) => {
                live.retain(|e| !cycle.contains(&e.statement));
                report.conflicts.push(describe(g, &cycle));
            }
            Err(e) => {
                report.status = Coverage::NotChecked;
                report.error = Some(e);
                break;
            }
        }
    }
    report
}

fn describe(g: &RelationGraph, cycle: &[usize]) -> GaugeConflict {
    // A stated ratio is the easiest side to check by hand, so close the cycle on it.
    let closing = cycle
        .iter()
        .copied()
        .find(|e| g.facts[*e].kind != RelationKind::Value)
        .or_else(|| cycle.last().copied())
        .unwrap_or_default();
    let (edge, fact) = (&g.edges[closing], &g.facts[closing]);
    let stated = fact.value;
    let implied = g.implied(cycle, closing).unwrap_or(stated);
    let mut statements: Vec<StatementId> = cycle
        .iter()
        .map(|e| g.facts[*e].statement.clone())
        .collect();
    statements.sort();
    statements.dedup();
    let quantities: BTreeSet<&str> = cycle
        .iter()
        .flat_map(|e| [g.edges[*e].from, g.edges[*e].to])
        .filter(|v| *v != 0)
        .map(|v| g.labels[v].as_str())
        .collect();
    let what = match fact.kind {
        RelationKind::Value => g.labels[edge.to].clone(),
        RelationKind::Ratio | RelationKind::Growth => {
            format!("{} / {}", g.labels[edge.to], g.labels[edge.from])
        }
    };
    let others: Vec<String> = cycle
        .iter()
        .filter(|e| **e != closing)
        .map(|e| format!("{} = {}", g.labels[g.edges[*e].to], g.facts[*e].raw))
        .collect();
    GaugeConflict {
        arithmetic: format!(
            "{what}: stated {} gives [{:.6}, {:.6}], but {} imply [{:.6}, {:.6}]",
            fact.raw,
            stated.lo,
            stated.hi,
            others.join(" and "),
            implied.lo,
            implied.hi
        ),
        statements,
        measurements: cycle
            .iter()
            .map(|e| g.facts[*e].measurement.clone())
            .collect(),
        quantities: quantities.into_iter().map(str::to_owned).collect(),
        stated,
        implied,
    }
}

// ───────────────────────── N1 to N3: necessary holes ─────────────────────────

/// Rate in the rest of a population, given the whole rate, one part's share and its rate.
/// Exact on interval inputs: the expression is monotone in each argument, so the extremes are
/// at the corners. A result outside `[0, 1]` proves the numbers describe different populations.
pub fn complement_rate(
    whole: Interval,
    share: Interval,
    part: Interval,
) -> Result<Interval, UnitError> {
    if !(share.lo >= 0.0 && share.hi < 1.0) {
        return Err(UnitError::Parse("share must lie in [0, 1)".into()));
    }
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for r in [whole.lo, whole.hi] {
        for w in [share.lo, share.hi] {
            for p in [part.lo, part.hi] {
                let x = (r - w * p) / (1.0 - w);
                lo = lo.min(x);
                hi = hi.max(x);
            }
        }
    }
    Interval::new(lo, hi)
}

/// A proportion that cannot exist: the whole interval lies outside `[0, 1]`.
pub fn impossible_proportion(v: Interval) -> bool {
    const EPS: f64 = 1e-9;
    v.hi < -EPS || v.lo > 1.0 + EPS
}

/// N2. The whole's rate is a weighted average of its parts, so it lies between them. `true`
/// means a part is unreported, parts overlap, or the definitions differ.
pub fn outside_hull(whole: Interval, parts: &[Interval]) -> bool {
    if parts.len() < 2 {
        return false;
    }
    let lo = parts.iter().map(|p| p.lo).fold(f64::INFINITY, f64::min);
    let hi = parts.iter().map(|p| p.hi).fold(f64::NEG_INFINITY, f64::max);
    let eps = 1e-9 * lo.abs().max(hi.abs()).max(1e-12);
    whole.hi < lo - eps || whole.lo > hi + eps
}

/// `+1` or `-1` when rounding cannot explain the move, otherwise 0.
fn direction(before: Interval, after: Interval) -> i8 {
    if overlap(before, after) {
        0
    } else if after.lo > before.hi {
        1
    } else {
        -1
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HoleKind {
    /// A ratio and one of its two amounts are stated.
    RatioLeg,
    /// All but one leg of `close = open + inflow - outflow` are stated.
    BridgeLeg,
    /// The rate of everyone outside a stated subgroup.
    Complement,
}

/// A value the recorded numbers force, that nobody recorded. The interval is fixed before any
/// follow-up question is asked, so an answer can be judged but cannot move the target.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NecessaryHole {
    pub kind: HoleKind,
    pub missing: String,
    pub feasible: Interval,
    pub unit: String,
    pub licensed_by: Vec<StatementId>,
    pub arithmetic: String,
    /// Filling it adds an independent check to the gauge graph.
    pub closes_cycle: bool,
    /// SHA-256 over the hole and its interval, taken before probing.
    pub commitment: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProbeOutcome {
    Closed,
    /// The answer contradicts the committed interval: another population, basis or definition.
    Mismatch,
}

impl NecessaryHole {
    fn new(
        kind: HoleKind,
        missing: String,
        feasible: Interval,
        unit: String,
        licensed_by: Vec<StatementId>,
        arithmetic: String,
    ) -> Self {
        let mut hole = Self {
            kind,
            missing,
            feasible,
            unit,
            licensed_by,
            arithmetic,
            closes_cycle: kind == HoleKind::RatioLeg,
            commitment: String::new(),
        };
        hole.commitment = hole.digest();
        hole
    }
    fn digest(&self) -> String {
        let mut bytes = b"onto.hole.v1\0".to_vec();
        let ids: Vec<&str> = self.licensed_by.iter().map(StatementId::as_str).collect();
        for part in [
            format!("{:?}", self.kind).as_str(),
            &self.missing,
            &self.unit,
            &ids.join("\n"),
        ] {
            bytes.extend((part.len() as u64).to_be_bytes());
            bytes.extend(part.as_bytes());
        }
        bytes.extend(self.feasible.lo.to_bits().to_be_bytes());
        bytes.extend(self.feasible.hi.to_bits().to_be_bytes());
        crate::store::sha256_hex(&bytes)
    }
    /// Judge a probe answer (canonical units) against the committed interval.
    pub fn judge(&self, found: Interval) -> Result<ProbeOutcome, String> {
        if self.commitment != self.digest() {
            return Err("hole was changed after it was committed".into());
        }
        Ok(if overlap(self.feasible, found) {
            ProbeOutcome::Closed
        } else {
            ProbeOutcome::Mismatch
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NecessityCode {
    ConvexHullViolation,
    DirectionReversal,
    PopulationMismatch,
}

/// Something that must be missing or mismatched if the recorded numbers are right.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NecessityFinding {
    pub code: NecessityCode,
    pub statements: Vec<StatementId>,
    pub arithmetic: String,
    pub meaning: &'static str,
    pub probe: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HolesReport {
    pub status: Coverage,
    /// Stated relations: ratios, growth rates, stock-flow windows, whole/part rates.
    pub relations: usize,
    /// `legs = filled + holes`. `holes` includes legs that cannot be computed yet.
    pub balance: BalanceAccount,
    pub identified_legs: usize,
    /// Two or more legs of one relation are missing, so no value follows. Counted, not alarmed.
    pub unidentified_legs: usize,
    /// Ratios with no stated denominator. They cannot take part in any check.
    pub unbound_denominators: usize,
    pub hull_checks: usize,
    pub direction_checks: usize,
    /// Sorted by whether filling the hole adds a check, then by how narrow the interval is.
    pub holes: Vec<NecessaryHole>,
    pub findings: Vec<NecessityFinding>,
}

/// Readable canonical unit of a dimension, e.g. `USD`, `m^2`, `1`.
fn unit_name(dim: &Dim) -> String {
    let si = ["m", "kg", "s", "A", "K", "mol", "cd"];
    let parts: Vec<String> = si
        .iter()
        .zip(dim.si)
        .map(|(n, p)| ((*n).to_owned(), p))
        .chain(dim.custom.iter().map(|(n, p)| (n.clone(), *p)))
        .filter(|(_, p)| *p != 0)
        .map(|(n, p)| if p == 1 { n } else { format!("{n}^{p}") })
        .collect();
    if parts.is_empty() {
        "1".into()
    } else {
        parts.join("*")
    }
}

fn show(v: Interval) -> String {
    format!("[{:.6}, {:.6}]", v.lo, v.hi)
}

#[derive(Default)]
struct Legs {
    relations: usize,
    total: usize,
    filled: usize,
    identified: usize,
    unidentified: usize,
}
impl Legs {
    fn add(&mut self, total: usize, filled: usize, solvable: bool) {
        self.relations += 1;
        self.total += total;
        self.filled += filled;
        let open = total.saturating_sub(filled);
        if solvable {
            self.identified += open;
        } else {
            self.unidentified += open;
        }
    }
}

/// Report only what the recorded numbers force to exist. Mere absence never fires.
pub fn necessary_holes(s: &State, scope: Option<&InquiryId>) -> Result<HolesReport, String> {
    let index = Index::build(s, scope);
    holes_report(s, scope, &index, &RelationGraph::build(s, &index))
}

fn holes_report(
    s: &State,
    scope: Option<&InquiryId>,
    index: &Index<'_>,
    g: &RelationGraph,
) -> Result<HolesReport, String> {
    let mut legs = Legs::default();
    let mut holes = ratio_holes(index, g, &mut legs);
    bridge_holes(s, index, &mut legs, &mut holes);
    let parts = subgroup_checks(s, scope, index, &mut legs, &mut holes);
    holes.sort_by(|a, b| {
        let width = |h: &NecessaryHole| {
            (h.feasible.hi - h.feasible.lo) / mid(h.feasible).abs().max(f64::MIN_POSITIVE)
        };
        b.closes_cycle
            .cmp(&a.closes_cycle)
            .then(width(a).total_cmp(&width(b)))
            .then_with(|| a.commitment.cmp(&b.commitment))
    });
    let unbound_denominators = index
        .slots
        .iter()
        .filter(|(k, _)| k.kind == "intensive" && k.per.is_empty())
        .map(|(_, r)| r.len())
        .sum();
    Ok(HolesReport {
        status: Coverage::from_count(legs.relations + parts.hull + parts.direction),
        relations: legs.relations,
        balance: BalanceAccount::new(
            "relation account (legs = filled + holes)",
            legs.total,
            legs.filled,
            legs.identified + legs.unidentified,
        )?,
        identified_legs: legs.identified,
        unidentified_legs: legs.unidentified,
        unbound_denominators,
        hull_checks: parts.hull,
        direction_checks: parts.direction,
        holes,
        findings: parts.findings,
    })
}

/// N1 on `ratio = numerator / denominator` and on growth rates.
fn ratio_holes(index: &Index<'_>, g: &RelationGraph, legs: &mut Legs) -> Vec<NecessaryHole> {
    let known = g.absolutes(index);
    struct Open {
        feasible: Interval,
        unit: String,
        ids: BTreeSet<StatementId>,
        sums: Vec<String>,
    }
    let mut open = BTreeMap::<usize, Option<Open>>::new();
    for (e, f) in g.relations() {
        let (from, to) = (&known[e.from], &known[e.to]);
        let filled = 1 + usize::from(from.is_some()) + usize::from(to.is_some());
        let (vertex, other, implied) = match (from, to) {
            (None, Some(num)) => (e.from, num, num.0.divided_by(f.value)),
            (Some(den), None) => (e.to, den, den.0.times(f.value)),
            _ => {
                legs.add(3, filled, false);
                continue;
            }
        };
        let Ok(implied) = implied else {
            legs.add(3, filled, false);
            continue;
        };
        legs.add(3, filled, true);
        let sum = if vertex == e.from {
            format!("{} / {} = {}", g.labels[e.to], f.raw, show(implied))
        } else {
            format!("{} * {} = {}", g.labels[e.from], f.raw, show(implied))
        };
        // The other amount's unit carries over only when the ratio has none of its own.
        let unit = g.slots[if vertex == e.from { e.to } else { e.from }]
            .as_ref()
            .map_or_else(|| "1".into(), |k| unit_name(&k.dim));
        let ids = other.1.iter().cloned().chain([f.statement.clone()]);
        match open.get_mut(&vertex) {
            None => {
                open.insert(
                    vertex,
                    Some(Open {
                        feasible: implied,
                        unit,
                        ids: ids.collect(),
                        sums: vec![sum],
                    }),
                );
            }
            Some(slot) => {
                *slot = slot.take().and_then(|mut o| {
                    // Two implied ranges that do not meet are a gauge conflict, not a hole.
                    let (lo, hi) = (o.feasible.lo.max(implied.lo), o.feasible.hi.min(implied.hi));
                    o.feasible = Interval::new(lo, hi).ok()?;
                    o.ids.extend(ids);
                    o.sums.push(sum);
                    Some(o)
                });
            }
        }
    }
    open.into_iter()
        .filter_map(|(v, o)| {
            let o = o?;
            Some(NecessaryHole::new(
                HoleKind::RatioLeg,
                g.labels[v].clone(),
                o.feasible,
                o.unit,
                o.ids.into_iter().collect(),
                o.sums.join("; "),
            ))
        })
        .collect()
}

/// N1 on `close = open + inflow - outflow`.
fn bridge_holes(s: &State, index: &Index<'_>, legs: &mut Legs, holes: &mut Vec<NecessaryHole>) {
    for b in quantity::bridges(index) {
        let missing = b.missing();
        let total = b.required().len();
        let filled = total - missing.len();
        let zero = Interval { lo: 0.0, hi: 0.0 };
        let leg = |name: &str| b.leg(name).unwrap_or(zero);
        let has_net = b.legs.contains_key("net");
        let eff_in = if has_net { leg("net") } else { leg("inflow") };
        let eff_out = if has_net { zero } else { leg("outflow") };
        let implied = match missing.as_slice() {
            [one] => {
                let grown = || leg("open").plus(eff_in)?.plus(leg("reval"));
                let value = match *one {
                    "close" => grown().and_then(|v| v.minus(eff_out)),
                    "outflow" => grown().and_then(|v| v.minus(leg("close"))),
                    // open, inflow and net: the close, plus what left, minus what is known.
                    _ => leg("close").plus(eff_out).and_then(|v| v.minus(grown()?)),
                };
                value.ok().map(|v| (*one, v))
            }
            _ => None,
        };
        legs.add(total, filled, implied.is_some());
        if let Some((name, value)) = implied {
            let dim = index
                .of_entity(&b.entity)
                .find(|(k, _)| k.metric == b.metric && k.kind == "stock")
                .map_or_else(|| "1".into(), |(k, _)| unit_name(&k.dim));
            let eq = if has_net {
                "close = open + net"
            } else {
                "close = open + inflow - outflow"
            };
            holes.push(NecessaryHole::new(
                HoleKind::BridgeLeg,
                format!(
                    "{} {} {name} ({})",
                    causal::name(s, &b.entity),
                    b.metric,
                    b.window
                ),
                value,
                dim,
                b.statements(),
                format!(
                    "{eq}{} leaves {name} = {}",
                    if b.legs.contains_key("reval") {
                        " + revaluation"
                    } else {
                        " (no revaluation stated)"
                    },
                    show(value)
                ),
            ));
        }
    }
}

#[derive(Default)]
struct Subgroups {
    hull: usize,
    direction: usize,
    findings: Vec<NecessityFinding>,
}

/// A percentile or median of a whole is not an average of its parts' percentiles.
fn averages(metric: &str) -> bool {
    !metric.split(' ').any(|w| {
        matches!(w, "median" | "percentile" | "quantile" | "중앙값")
            || w.strip_prefix('p')
                .is_some_and(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit()))
    })
}

/// N2, N3 and the complement leg, on wholes whose parts are declared by `part_of` links.
fn subgroup_checks(
    s: &State,
    scope: Option<&InquiryId>,
    index: &Index<'_>,
    legs: &mut Legs,
    holes: &mut Vec<NecessaryHole>,
) -> Subgroups {
    let mut out = Subgroups::default();
    let mut rates = BTreeMap::<&EntityId, Vec<&Slot>>::new();
    for k in index.slots.keys() {
        if k.kind == "intensive"
            && averages(&k.metric)
            && !k.period.is_empty()
            && Base::of(k) == Base::Amount
        {
            rates.entry(&k.entity).or_default().push(k);
        }
    }
    for (whole, parts) in quantity::partitions(s, scope, &index.quotient) {
        let mut history = BTreeMap::<Slot, Vec<((i32, u8, u8), &Slot)>>::new();
        for &slot in rates.get(&whole).into_iter().flatten() {
            let Some((r, r_ids)) = index.agreed(slot) else {
                continue;
            };
            let at = |part: &EntityId| Slot {
                entity: part.clone(),
                ..slot.clone()
            };
            let reported: Vec<(&EntityId, Interval, Vec<StatementId>)> = parts
                .iter()
                .filter_map(|p| index.agreed(&at(p)).map(|(v, ids)| (p, v, ids)))
                .collect();
            if let Some(p) = period::parse(&slot.period)
                && !slot.period.contains("..")
            {
                let calendar = match p.period.cal() {
                    Cal::Civil => "",
                    Cal::Fiscal => "FY",
                };
                history
                    .entry(Slot {
                        period: calendar.into(),
                        ..slot.clone()
                    })
                    .or_default()
                    .push((p.period.begins(), slot));
            }
            if reported.len() >= 2 {
                out.hull += 1;
                let values: Vec<Interval> = reported.iter().map(|x| x.1).collect();
                if outside_hull(r, &values) {
                    let listed: Vec<String> = reported
                        .iter()
                        .map(|(p, v, _)| format!("{} {}", causal::name(s, p), show(*v)))
                        .collect();
                    out.findings.push(NecessityFinding {
                        code: NecessityCode::ConvexHullViolation,
                        statements: union(&r_ids, reported.iter().map(|x| &x.2)),
                        arithmetic: format!(
                            "{} = {} lies outside its reported parts: {}",
                            label(s, slot),
                            show(r),
                            listed.join(", ")
                        ),
                        meaning: "An average cannot leave the range of its parts. A part is unreported, parts overlap, or the definitions differ.",
                        probe: format!(
                            "Which other subgroup of {} has its own {}?",
                            causal::name(s, &whole),
                            slot.metric
                        ),
                    });
                }
            }
            complement_checks(
                s,
                index,
                slot,
                (r, &r_ids),
                &reported,
                legs,
                holes,
                &mut out,
            );
        }
        for mut series in history.into_values() {
            series.sort();
            for pair in series.windows(2) {
                direction_check(s, index, &parts, pair[0].1, pair[1].1, &mut out);
            }
        }
    }
    out
}

fn union<'a>(
    first: &'a [StatementId],
    rest: impl IntoIterator<Item = &'a Vec<StatementId>>,
) -> Vec<StatementId> {
    let ids: BTreeSet<StatementId> = first
        .iter()
        .chain(rest.into_iter().flatten())
        .cloned()
        .collect();
    ids.into_iter().collect()
}

/// N3. Every reported part moved one way and the whole moved the other way.
fn direction_check(
    s: &State,
    index: &Index<'_>,
    parts: &BTreeSet<EntityId>,
    before: &Slot,
    after: &Slot,
    out: &mut Subgroups,
) {
    let (Some((r0, ids0)), Some((r1, ids1))) = (index.agreed(before), index.agreed(after)) else {
        return;
    };
    let mut moves = Vec::new();
    let mut ids = vec![ids1];
    for p in parts {
        let on = |slot: &Slot| {
            index.agreed(&Slot {
                entity: p.clone(),
                ..slot.clone()
            })
        };
        if let (Some((a, ia)), Some((b, ib))) = (on(before), on(after)) {
            moves.push(direction(a, b));
            ids.extend([ia, ib]);
        }
    }
    if moves.len() < 2 {
        return;
    }
    out.direction += 1;
    let whole = direction(r0, r1);
    if whole != 0 && moves.iter().all(|m| *m == -whole) {
        out.findings.push(NecessityFinding {
            code: NecessityCode::DirectionReversal,
            statements: union(&ids0, ids.iter()),
            arithmetic: format!(
                "{} went {} to {} while all {} reported parts moved the other way",
                label(s, after),
                show(r0),
                show(r1),
                moves.len()
            ),
            meaning: "Only a shift in the mix, or an unreported part, can turn the whole against every part.",
            probe: format!(
                "What share of {} did each subgroup have in {} and in {}?",
                causal::name(s, &after.entity),
                before.period,
                after.period
            ),
        });
    }
}

/// N1 on `whole = share * part + (1 - share) * rest`.
#[allow(clippy::too_many_arguments)] // one call site; the arguments are the loop's own state
fn complement_checks(
    s: &State,
    index: &Index<'_>,
    slot: &Slot,
    whole: (Interval, &[StatementId]),
    reported: &[(&EntityId, Interval, Vec<StatementId>)],
    legs: &mut Legs,
    holes: &mut Vec<NecessaryHole>,
    out: &mut Subgroups,
) {
    let unit_range = |v: Interval| v.lo >= 0.0 && v.hi <= 1.0;
    if slot.dim != Dim::default() || !unit_range(whole.0) {
        return;
    }
    let shares: Vec<Option<(Interval, Vec<StatementId>)>> = reported
        .iter()
        .map(|(part, _, _)| share_of(s, index, slot, part))
        .collect();
    let mut emitted_pair_mismatch = false;
    for (i, (part, rate, ids)) in reported.iter().enumerate() {
        if !unit_range(*rate) {
            continue;
        }
        let Some((share, share_ids)) = &shares[i] else {
            legs.add(4, 2, false);
            continue;
        };
        let Ok(rest) = complement_rate(whole.0, *share, *rate) else {
            legs.add(4, 3, false);
            continue;
        };
        let basis = union(whole.1, [ids, share_ids]);
        let sum = format!(
            "({} - {} * {}) / (1 - {}) = {}",
            show(whole.0),
            show(*share),
            show(*rate),
            show(*share),
            show(rest)
        );
        // With exactly two parts whose shares add up to one, the other part is the rest.
        let other = match reported {
            [a, b] => {
                let j = 1 - i;
                shares[j]
                    .as_ref()
                    .filter(|(w, _)| share.lo + w.lo <= 1.0 && share.hi + w.hi >= 1.0)
                    .map(|_| if j == 0 { a } else { b })
            }
            _ => None,
        };
        let mismatch = impossible_proportion(rest)
            || other.is_some_and(|(_, stated, _)| !overlap(rest, *stated));
        legs.add(4, 3 + usize::from(other.is_some()), !mismatch);
        if mismatch {
            if other.is_some() {
                if emitted_pair_mismatch {
                    continue;
                }
                emitted_pair_mismatch = true;
            }
            out.findings.push(NecessityFinding {
                code: NecessityCode::PopulationMismatch,
                statements: other.map_or_else(|| basis.clone(), |(_, _, o)| union(&basis, [o])),
                arithmetic: format!(
                    "{}: everyone except {} would be {sum}",
                    label(s, slot),
                    causal::name(s, part)
                ),
                meaning: "The whole, the share and the part cannot describe one population.",
                probe: format!(
                    "Which population is {} measured on, and which one gives the share of {}?",
                    label(s, slot),
                    causal::name(s, part)
                ),
            });
        } else if other.is_none() {
            holes.push(NecessaryHole::new(
                HoleKind::Complement,
                format!(
                    "{} except {} {} ({})",
                    causal::name(s, &slot.entity),
                    causal::name(s, part),
                    slot.metric,
                    slot.period
                ),
                rest,
                "1".into(),
                basis,
                sum,
            ));
        }
    }
}

/// Share of `part` in the whole: a stated share, or the two counts of the rate's denominator.
fn share_of(
    s: &State,
    index: &Index<'_>,
    slot: &Slot,
    part: &EntityId,
) -> Option<(Interval, Vec<StatementId>)> {
    let whole_name = index.quotient.key(causal::name(s, &slot.entity));
    let in_range = |v: &Interval| v.lo >= 0.0 && v.hi < 1.0;
    let stated = index
        .of_entity(part)
        .filter(|(k, _)| {
            k.kind == "intensive"
                && k.period == slot.period
                && k.dim == Dim::default()
                && k.per == whole_name
                && k.metric != slot.metric
        })
        .filter_map(|(_, r)| quantity::agreed(r))
        .find(|(v, _)| in_range(v));
    if stated.is_some() || slot.per.is_empty() {
        return stated;
    }
    let count = |entity: &EntityId| {
        let mut found = index.of_entity(entity).filter(|(k, _)| {
            k.kind != "intensive" && k.metric == slot.per && k.period == slot.period
        });
        let (_, readings) = found.next()?;
        found.next().is_none().then(|| quantity::agreed(readings))?
    };
    let (n, mut ids) = count(part)?;
    let (d, more) = count(&slot.entity)?;
    ids.extend(more);
    let share = n.divided_by(d).ok()?;
    in_range(&share).then_some((share, ids))
}

// ───────────────────────── Vault report ─────────────────────────

/// Long lists are cut at this many rows; the totals next to them are always complete.
const LIST_CAP: usize = 100;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LedgerWitnesses {
    pub witnesses: Vec<Witness>,
    pub measurements: usize,
    /// Measurements whose number is not a census anchor in the cited span.
    pub unanchored: usize,
    /// The cited span holds the same number more than once and the cue does not settle which.
    pub ambiguous: usize,
    pub ungrounded_periods: usize,
}

/// Re-read recorded measurements as witnesses about census anchors.
///
/// `doc_of` maps a source to the `doc_id` its text was counted under. A recorded cue licenses a
/// field only when it shares a word with that field's value; otherwise the value's own words
/// have to be in the document.
pub fn ledger_witnesses(
    s: &State,
    scope: Option<&InquiryId>,
    anchors: &[CensusAnchor],
    doc_of: &BTreeMap<SourceId, String>,
) -> LedgerWitnesses {
    let mut by_doc = BTreeMap::<&str, Vec<usize>>::new();
    for (i, a) in anchors.iter().enumerate() {
        by_doc.entry(&a.doc_id).or_default().push(i);
    }
    let mut out = LedgerWitnesses::default();
    for m in s.measurements.values() {
        if !within(s, &m.statement, scope) {
            continue;
        }
        out.measurements += 1;
        out.ungrounded_periods += usize::from(!m.period_grounded);
        let Some(st) = s.statements.get(&m.statement) else {
            out.unanchored += 1;
            continue;
        };
        let raw = fold(&m.raw);
        let mut found: Vec<usize> = st
            .evidence
            .iter()
            .filter(|e| e.stance == Stance::Supports)
            .filter_map(|e| Some((e, by_doc.get(doc_of.get(&e.source)?.as_str())?)))
            .flat_map(|(e, ids)| {
                let (from, to) = (e.span.start as usize, e.span.end as usize);
                let first = ids.partition_point(|i| anchors[*i].start < from);
                ids[first..]
                    .iter()
                    .copied()
                    .take_while(move |i| anchors[*i].end <= to)
            })
            .filter(|i| {
                let a = &anchors[*i];
                let written = fold(&a.raw);
                written == raw
                    || ((raw.contains(&written) || written.contains(&raw))
                        && a.value == m.lo
                        && a.unit == m.unit)
            })
            .collect();
        if found.len() > 1
            && let Some(cue) = &m.cue
        {
            let near: Vec<usize> = found
                .iter()
                .copied()
                .filter(|i| grade(&anchors[*i], cue) >= WitnessGrade::Local)
                .collect();
            if !near.is_empty() {
                found = near;
            }
        }
        out.ambiguous += usize::from(found.len() > 1);
        let Some(&anchor) = found.first() else {
            out.unanchored += 1;
            continue;
        };
        let lineage = m
            .lineage
            .clone()
            .or_else(|| {
                s.observations
                    .get(&m.statement)
                    .filter(|b| b.measurements.contains(&m.id))
                    .map(|b| b.model_family.clone())
            })
            .unwrap_or_else(|| "unattributed".into());
        let mut push = |field: &str, value: String, cue: String| {
            if !canonical_value(field, &value).is_empty() {
                out.witnesses.push(Witness {
                    anchor,
                    field: field.to_owned(),
                    value,
                    cue,
                    lineage: lineage.clone(),
                });
            }
        };
        let a = &anchors[anchor];
        let row_cue = m.cue.as_deref().unwrap_or_default();
        push("metric", m.metric.clone(), best_cue(a, &m.metric, row_cue));
        if let Some(b) = &m.basis {
            push("basis", b.clone(), best_cue(a, b, row_cue));
        }
        if let Some(per) = m.denominator() {
            push("per", per.to_owned(), best_cue(a, per, row_cue));
        }
        if !m.net_of.is_empty() {
            // One witness for the whole set, as strong as its weakest item.
            let items: Vec<&str> = m.net_of.iter().map(String::as_str).collect();
            let cue = items
                .iter()
                .map(|i| best_cue(a, i, row_cue))
                .min_by_key(|c| grade(a, c))
                .unwrap_or_default();
            push("net_of", items.join("; "), cue);
        }
        if let Some(p) = stated_period(m) {
            let cue = period_cue(a, m, &p);
            push("period", p, cue);
        }
    }
    out
}

/// Period of a record as text. A flow with one known end is described by that end.
fn stated_period(m: &Measurement) -> Option<String> {
    m.period_info().key.or_else(|| match &m.kind {
        QuantityKind::Flow { from, to } => from.as_ref().or(to.as_ref()).map(|d| d.0.clone()),
        _ => None,
    })
}

/// The best-placed way of writing the period of `m`: its key, a date of the clause that names it,
/// its four-digit year, or the header the record was grounded in.
fn period_cue(a: &CensusAnchor, m: &Measurement, key: &str) -> String {
    let info = m.period_info();
    let mut cues = vec![key.to_owned()];
    if let Some(p) = info.period {
        let year = format!("{:04}", p.year());
        let clause = a.clause_text();
        let (own, other): (Vec<_>, Vec<_>) = period::date_tokens(clause)
            .into_iter()
            .partition(|t| t.period.cal() == p.cal());
        // "fiscal 2025" contains the characters 2025 but does not name the calendar year.
        let foreign = other
            .iter()
            .any(|t| bounded(&fold(&clause[t.span.clone()]), &year));
        let own: Vec<String> = own
            .into_iter()
            .filter(|t| t.period == p || t.period.touches_year(p.year()))
            .map(|t| clause[t.span].to_owned())
            .collect();
        if foreign && own.is_empty() {
            let calendar = match p.cal() {
                Cal::Civil => "CY",
                Cal::Fiscal => "FY",
            };
            cues = vec![format!("{calendar}{year}")];
        } else {
            cues.push(year);
        }
        cues.extend(own);
        if let Some(PeriodVia::Column { start, end } | PeriodVia::Heading { start, end }) = info.via
        {
            let header = a.doc.text.get(start as usize..end as usize);
            cues.extend(header.map(str::to_owned));
        }
    } else if let Some(year) = key.get(..4) {
        cues.push(year.to_owned());
    }
    let mut best = cues.swap_remove(0);
    for cue in cues {
        if grade(a, &cue) > grade(a, &best) {
            best = cue;
        }
    }
    best
}

fn best_cue(a: &CensusAnchor, value: &str, row_cue: &str) -> String {
    let words =
        |t: &str| -> BTreeSet<String> { normalized(t).split(' ').map(str::to_owned).collect() };
    let related = !row_cue.is_empty() && !words(value).is_disjoint(&words(row_cue));
    if related && grade(a, row_cue) > grade(a, value) {
        row_cue.to_owned()
    } else {
        value.to_owned()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AnchorView {
    pub doc_id: String,
    pub start: usize,
    pub end: usize,
    pub raw: String,
    pub sentence: String,
}
impl AnchorView {
    fn of(a: &CensusAnchor) -> Self {
        Self {
            doc_id: a.doc_id.clone(),
            start: a.start,
            end: a.end,
            raw: a.raw.clone(),
            sentence: a.sentence_text().chars().take(240).collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CellView {
    #[serde(flatten)]
    pub cell: FusedCell,
    pub at: AnchorView,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OmissionView {
    #[serde(flatten)]
    pub omission: Omission,
    pub at: AnchorView,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TextAccount {
    /// `NOT CHECKED` when no source text was available to count.
    pub status: Coverage,
    pub documents: usize,
    pub documents_without_text: usize,
    /// `census = typed + untyped`.
    pub balance: BalanceAccount,
    pub measurements: usize,
    pub unanchored_measurements: usize,
    pub ambiguous_bindings: usize,
    pub ungrounded_periods: usize,
    pub held: usize,
    pub held_provisional: usize,
    pub contested: usize,
    pub quarantined: usize,
    pub silent: usize,
    pub grades: BTreeMap<WitnessGrade, usize>,
    pub contested_cells: Vec<CellView>,
    pub quarantined_cells: Vec<CellView>,
    pub untyped_anchors: Vec<AnchorView>,
    pub decoys: Vec<DecoyStats>,
    pub rules_learned: usize,
    pub not_observable_fields: Vec<String>,
    pub fields: Vec<FieldFill>,
    pub omissions_total: usize,
    pub omissions: Vec<OmissionView>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ConservationReport {
    pub inquiry: Option<InquiryId>,
    pub text: TextAccount,
    pub gauge: GaugeReport,
    pub holes: HolesReport,
    pub limits: [&'static str; 3],
}

/// Sources whose text belongs to the scope, and which document each one is counted under.
/// Identical copies share one document, so a mirror cannot supply a rule's third document.
pub fn census_sources(s: &State, scope: Option<&InquiryId>) -> BTreeMap<SourceId, String> {
    let mut wanted: BTreeSet<&SourceId> = s
        .statements
        .iter()
        .filter(|(id, _)| within(s, id, scope))
        .flat_map(|(_, st)| st.evidence.iter().map(|e| &e.source))
        .collect();
    match scope {
        Some(q) => wanted.extend(s.inquiry_sources.get(q).into_iter().flatten()),
        None => wanted.extend(s.sources.keys()),
    }
    let mut first = BTreeMap::<&str, &SourceId>::new();
    wanted
        .into_iter()
        .filter_map(|id| s.sources.get(id))
        .filter(|src| src.origin.can_be_evidence())
        .map(|src| {
            let doc = *first.entry(&src.text_sha256).or_insert(&src.id);
            (src.id.clone(), doc.0.clone())
        })
        .collect()
}

/// Run every conservation check. `texts` holds the normalized source texts; a source without
/// text is counted and its numbers are not assumed to be fine.
pub fn conserve(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
) -> Result<ConservationReport, String> {
    let doc_of = census_sources(s, scope);
    let docs: BTreeSet<&String> = doc_of.values().collect();
    let mut anchors = Vec::new();
    let mut without_text = 0;
    for doc in &docs {
        // Any copy will do: copies were grouped by text hash.
        match doc_of
            .iter()
            .filter(|(_, d)| d == doc)
            .find_map(|(id, _)| texts.get(id))
        {
            Some(text) => anchors.extend(census(doc, text)),
            None => without_text += 1,
        }
    }
    let bound = ledger_witnesses(s, scope, &anchors, &doc_of);
    let fused = grade_and_fuse(&anchors, &bound.witnesses)?;
    let residue = residue(&anchors, &fused);
    let typed: BTreeSet<usize> = fused.cells.iter().map(|c| c.anchor).collect();
    let cells = |want: Attribution| {
        fused
            .cells
            .iter()
            .filter(|c| c.attribution == want)
            .take(LIST_CAP)
            .map(|c| CellView {
                cell: c.clone(),
                at: AnchorView::of(&anchors[c.anchor]),
            })
            .collect::<Vec<_>>()
    };
    let text = TextAccount {
        status: Coverage::from_count(docs.len() - without_text),
        documents: docs.len(),
        documents_without_text: without_text,
        balance: fused.balance,
        measurements: bound.measurements,
        unanchored_measurements: bound.unanchored,
        ambiguous_bindings: bound.ambiguous,
        ungrounded_periods: bound.ungrounded_periods,
        held: fused.held,
        held_provisional: fused.held_provisional,
        contested: fused.contested,
        quarantined: fused.quarantined,
        silent: fused.silent,
        contested_cells: cells(Attribution::Contested),
        quarantined_cells: cells(Attribution::Quarantined),
        grades: fused.grades.clone(),
        untyped_anchors: anchors
            .iter()
            .enumerate()
            .filter(|(i, _)| !typed.contains(i))
            .take(LIST_CAP)
            .map(|(_, a)| AnchorView::of(a))
            .collect(),
        decoys: decoy_calibrate(&anchors, &bound.witnesses),
        rules_learned: residue.rules_learned,
        not_observable_fields: residue.not_observable_fields,
        fields: residue.fields,
        omissions_total: residue.omissions.len(),
        omissions: residue
            .omissions
            .into_iter()
            .take(LIST_CAP)
            .map(|o| OmissionView {
                at: AnchorView::of(&anchors[o.anchor]),
                omission: o,
            })
            .collect(),
    };
    let index = Index::build(s, scope);
    let graph = RelationGraph::build(s, &index);
    let report = ConservationReport {
        inquiry: scope.cloned(),
        gauge: gauge_report(&index, &graph),
        holes: holes_report(s, scope, &index, &graph)?,
        text,
        limits: [
            "Held does not mean true. A right cue with a wrong meaning passes every check here.",
            "The census sees numbers with a unit. Bare counts and years are outside it.",
            "NOT CHECKED and NOT OBSERVABLE are not PASS.",
        ],
    };
    report.text.balance.check("text account")?;
    report.holes.balance.check("relation account")?;
    Ok(report)
}
