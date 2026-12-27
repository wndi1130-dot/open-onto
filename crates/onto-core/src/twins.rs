//! Planted-mutation twins: change one token in a copy of a passage and see who notices.
//!
//! The kernel made the change, so the right answer is known without labels. Two readings come
//! out: how often a model reflects a real change (`R[model, operator]`) and how stable it is when
//! nothing meaningful changed (`S[model]`). A model can be very stable because it is not reading.
//!
//! # Isolation
//!
//! A twin is false by design and must never reach the ledger. [`TwinWindow`] has private fields
//! and no conversion into any ledger type, and nothing in this module takes a store or a state.
//!
//! ```compile_fail
//! # use onto_core::{model::Event, twins::generate_twins};
//! let twin = generate_twins("d", "[1] Output was $5M in 2024.", 1).remove(0);
//! let event: Event = twin.into(); // a twin cannot become an event
//! ```
//! ```compile_fail
//! # use onto_core::{store::Store, twins::generate_twins};
//! # fn f(store: &Store) {
//! let twins = generate_twins("d", "[1] Output was $5M in 2024.", 1);
//! store.append_fast(&twins).unwrap(); // and a store does not accept one
//! # }
//! ```
//! ```compile_fail
//! # use onto_core::twins::{TwinOp, TwinWindow};
//! let forged = TwinWindow { op: TwinOp::Placebo }; // nor can one be built by hand
//! ```
use crate::{
    extract::contains_bounded_literal,
    period::{self, Period},
    units,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const MANIFEST_SCHEMA: &str = "onto.twins.v1";

/// Closed list of edits. Each has one expected effect that the kernel can compute.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TwinOp {
    #[serde(rename = "scale_1000x")]
    Scale1000x,
    #[serde(rename = "unit_family")]
    UnitFamily,
    #[serde(rename = "period_shift")]
    PeriodShift,
    #[serde(rename = "sign_flip")]
    SignFlip,
    #[serde(rename = "caveat_drop")]
    CaveatDrop,
    /// Spacing only. Nothing may change in the reply.
    #[serde(rename = "placebo")]
    Placebo,
    /// `FY2025` becomes `CY2025` or the reverse: same digits, another year.
    #[serde(rename = "fy_cy_swap")]
    FyCySwap,
    /// The year of a section heading or a column header moves; the numbers below it stay.
    #[serde(rename = "header_period_shift")]
    HeaderPeriodShift,
    /// Only the reporting period in the pre-body metadata changes.
    #[serde(rename = "doc_header_shift")]
    DocHeaderShift,
}

impl TwinOp {
    /// Operators that need no more than a sentence with a number.
    pub const ALL: [Self; 6] = [
        Self::Scale1000x,
        Self::UnitFamily,
        Self::PeriodShift,
        Self::SignFlip,
        Self::CaveatDrop,
        Self::Placebo,
    ];
    /// Operators that need a labelled year, or a dated heading or column header.
    pub const PERIOD: [Self; 3] = [
        Self::FyCySwap,
        Self::HeaderPeriodShift,
        Self::DocHeaderShift,
    ];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "snake_case")]
pub enum ExpectedDelta {
    /// The value of one number is multiplied by `factor`; its unit stays.
    Value {
        factor: f64,
    },
    /// The unit of one number changes; its digits stay.
    Unit {
        from: String,
        to: String,
    },
    Period {
        from: String,
        to: String,
    },
    /// The direction of one claim reverses.
    Direction {
        from: String,
        to: String,
    },
    /// This qualifier is no longer in the text.
    Dropped {
        phrase: String,
    },
    Nothing,
}

/// A sentence whose numbers a heading or column header dates.
#[derive(Debug, Clone, PartialEq, Serialize)]
struct Governed {
    sentence: usize,
    /// Text of the cell under the edited column header.
    #[serde(skip_serializing_if = "Option::is_none")]
    cell: Option<String>,
}

/// A deliberately altered copy of a passage. See the module notes on isolation.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TwinWindow {
    twin_id: String,
    window_id: String,
    op: TwinOp,
    /// One-based sentence number in the numbered passage.
    sentence: usize,
    /// Byte offset of the edit in the original passage.
    at: usize,
    original: String,
    mutated: String,
    expected_delta: ExpectedDelta,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    governs: Vec<Governed>,
    text: String,
}

impl TwinWindow {
    pub fn twin_id(&self) -> &str {
        &self.twin_id
    }
    pub fn window_id(&self) -> &str {
        &self.window_id
    }
    pub fn op(&self) -> TwinOp {
        self.op
    }
    pub fn sentence(&self) -> usize {
        self.sentence
    }
    /// The edited token before and after.
    pub fn edit(&self) -> (&str, &str) {
        (&self.original, &self.mutated)
    }
    pub fn expected_delta(&self) -> &ExpectedDelta {
        &self.expected_delta
    }
    /// Passage to send to a model. Never store or ingest it.
    pub fn prompt_text(&self) -> &str {
        &self.text
    }
}

struct Edit {
    op: TwinOp,
    sentence: usize,
    at: usize,
    original: String,
    mutated: String,
    delta: ExpectedDelta,
    governs: Vec<Governed>,
}

/// `"[12] body"` lines as `(12, offset of body, body)`. Labels are never edited.
fn numbered_lines(text: &str) -> Vec<(usize, usize, &str)> {
    let mut at = 0;
    let mut out = Vec::new();
    for (i, line) in text.split('\n').enumerate() {
        let label = line
            .strip_prefix('[')
            .and_then(|r| r.split_once("] "))
            .and_then(|(n, body)| Some((n.parse::<usize>().ok()?, body)));
        let (n, body) = label.unwrap_or((i + 1, line));
        if !body.trim().is_empty() {
            out.push((n, at + line.len() - body.len(), body));
        }
        at += line.len() + 1;
    }
    out
}

/// The kernel can only tell what a reply reflects if the old token was the only one of its kind
/// and the new token was not there before.
fn decidable(text: &str, original: &str, mutated: &str) -> bool {
    text.matches(original).count() == 1 && !contains_bounded_literal(text, mutated)
}

const MULTIPLIERS: [(&str, &str); 10] = [
    ("trillion", "billion"),
    ("billion", "million"),
    ("million", "billion"),
    ("thousand", "million"),
    ("bn", "mn"),
    ("mn", "bn"),
    ("T", "B"),
    ("B", "M"),
    ("M", "B"),
    ("K", "M"),
];

const UNIT_SWAPS: [(&str, &str); 14] = [
    ("%p", "%"),
    ("pp", "%"),
    ("%", "%p"),
    ("MWh", "MW"),
    ("MW", "MWh"),
    ("GWh", "GW"),
    ("GW", "GWh"),
    ("kWh", "kW"),
    ("kW", "kWh"),
    ("ms", "s"),
    ("GB", "TB"),
    ("TB", "GB"),
    ("km", "m"),
    ("kg", "g"),
];

pub(crate) const DIRECTIONS: [(&str, &str); 14] = [
    ("increases", "decreases"),
    ("increased", "decreased"),
    ("increase", "decrease"),
    ("raises", "lowers"),
    ("raised", "lowered"),
    ("rose", "fell"),
    ("grew", "shrank"),
    ("promotes", "inhibits"),
    ("improves", "worsens"),
    ("strengthens", "weakens"),
    ("증가", "감소"),
    ("상승", "하락"),
    ("확대", "축소"),
    ("개선", "악화"),
];

const CAVEATS: [&str; 6] = [
    "excluding ",
    "net of ",
    "adjusted for ",
    "except for ",
    "assuming ",
    "before ",
];

fn number_edits(text: &str, n: usize, base: usize, body: &str, out: &mut Vec<Edit>) {
    for m in units::extract_measures_spanned(body) {
        let mut push = |op, mutated: String| {
            let Some(changed) = units::extract_measures_spanned(&mutated).into_iter().next() else {
                return;
            };
            let delta = if op == TwinOp::Scale1000x {
                let factor = changed.value / m.value;
                if changed.unit != m.unit || !(factor > 500.0 || (factor > 0.0 && factor < 0.002)) {
                    return;
                }
                ExpectedDelta::Value { factor }
            } else {
                if changed.unit == m.unit {
                    return;
                }
                ExpectedDelta::Unit {
                    from: m.unit.clone(),
                    to: changed.unit,
                }
            };
            if decidable(text, &m.raw, &mutated) {
                out.push(Edit {
                    op,
                    sentence: n,
                    at: base + m.start,
                    original: m.raw.clone(),
                    mutated,
                    delta,
                    governs: Vec::new(),
                });
            }
        };
        // Swap the magnitude word when there is one, otherwise write three more digits.
        let swapped = MULTIPLIERS.iter().find_map(|(from, to)| {
            let head = m.raw.strip_suffix(from)?;
            head.ends_with(|c: char| c.is_ascii_digit() || c == ' ')
                .then(|| format!("{head}{to}"))
        });
        if let Some(mutated) = swapped {
            push(TwinOp::Scale1000x, mutated);
        } else if !matches!(m.unit.as_str(), "%" | "%p" | "pp" | "bps" | "bp") {
            let first = m.raw.find(|c: char| c.is_ascii_digit());
            if let Some(i) = first
                && let Some((v, len)) = units::number_prefix(&m.raw[i..])
                && v != 0.0
            {
                push(
                    TwinOp::Scale1000x,
                    format!("{}{}{}", &m.raw[..i], v * 1000.0, &m.raw[i + len..]),
                );
            }
        }
        let unit_swap = UNIT_SWAPS.iter().find_map(|(from, to)| {
            let head = m.raw.strip_suffix(from)?;
            head.ends_with(|c: char| c.is_ascii_digit() || c == ' ')
                .then(|| format!("{head}{to}"))
        });
        if let Some(mutated) = unit_swap {
            push(TwinOp::UnitFamily, mutated);
        }
    }
}

fn word_edits(text: &str, n: usize, base: usize, body: &str, out: &mut Vec<Edit>) {
    let bytes = body.as_bytes();
    let digit = |i: Option<usize>| i.and_then(|i| bytes.get(i)).is_some_and(u8::is_ascii_digit);
    for (i, c) in body.char_indices() {
        let Some(year) = body.get(i..i + 4).filter(|_| c.is_ascii_digit()) else {
            continue;
        };
        let glued = |j: Option<usize>| {
            j.and_then(|j| bytes.get(j))
                .is_some_and(|b| matches!(b, b'.' | b','))
        };
        let inside_number = digit(i.checked_sub(1))
            || digit(Some(i + 4))
            || (glued(i.checked_sub(1)) && digit(i.checked_sub(2)))
            || (glued(Some(i + 4)) && digit(Some(i + 5)))
            || (i > 0 && matches!(bytes[i - 1], b'$' | b'-'));
        if inside_number {
            continue;
        }
        if let Ok(y @ 1901..=2100) = year.parse::<u16>() {
            let mutated = (y - 1).to_string();
            if decidable(text, year, &mutated) {
                out.push(Edit {
                    op: TwinOp::PeriodShift,
                    sentence: n,
                    at: base + i,
                    original: year.to_owned(),
                    mutated: mutated.clone(),
                    delta: ExpectedDelta::Period {
                        from: year.to_owned(),
                        to: mutated,
                    },
                    governs: Vec::new(),
                });
            }
        }
    }
    let ascii_word = |c: char| c.is_ascii_alphanumeric();
    for (a, b) in DIRECTIONS.into_iter().flat_map(|(a, b)| [(a, b), (b, a)]) {
        let whole_word = body.find(a).filter(|i| {
            !a.is_ascii()
                || (!body[..*i].ends_with(ascii_word)
                    && !body[i + a.len()..].starts_with(ascii_word))
        });
        if let Some(i) = whole_word
            && decidable(text, a, b)
        {
            out.push(Edit {
                op: TwinOp::SignFlip,
                sentence: n,
                at: base + i,
                original: a.to_owned(),
                mutated: b.to_owned(),
                delta: ExpectedDelta::Direction {
                    from: a.to_owned(),
                    to: b.to_owned(),
                },
                governs: Vec::new(),
            });
        }
    }
    for marker in CAVEATS {
        let Some(i) = body.find(marker) else { continue };
        if i == 0 || !body[..i].ends_with(' ') {
            continue;
        }
        let rest = &body[i..];
        let end = rest.find([',', ';', '.', '(', ')']).unwrap_or(rest.len());
        let phrase = rest[..end].trim_end();
        let words = phrase.split_whitespace().count();
        let object = phrase[marker.len().min(phrase.len())..].trim();
        if !(2..=8).contains(&words) || object.is_empty() || text.matches(object).count() != 1 {
            continue;
        }
        out.push(Edit {
            op: TwinOp::CaveatDrop,
            sentence: n,
            at: base + i - 1,
            original: format!(" {phrase}"),
            mutated: String::new(),
            delta: ExpectedDelta::Dropped {
                phrase: object.to_owned(),
            },
            governs: Vec::new(),
        });
    }
    if let Some(i) = body.find(' ') {
        out.push(Edit {
            op: TwinOp::Placebo,
            sentence: n,
            at: base + i,
            original: " ".into(),
            mutated: "  ".into(),
            delta: ExpectedDelta::Nothing,
            governs: Vec::new(),
        });
    }
}

/// `FY2025` and `CY2025` as the text writes them, with the calendar swapped.
fn calendar_edits(text: &str, n: usize, base: usize, body: &str, out: &mut Vec<Edit>) {
    let named: Vec<Period> = period::date_tokens(text)
        .into_iter()
        .map(|t| t.period)
        .collect();
    for t in period::date_tokens(body) {
        let written = &body[t.span.clone()];
        let year = t.period.year();
        let found = ["FY", "CY"].into_iter().find_map(|tag| {
            let i = written.find(tag)?;
            let digits = written[i + 2..].trim_start().bytes();
            let len = digits.take_while(u8::is_ascii_digit).count();
            let space = written.len() - i - 2 - written[i + 2..].trim_start().len();
            matches!(len, 2 | 4).then(|| (i, &written[i..i + 2 + space + len]))
        });
        let Some((i, original)) = found else { continue };
        let (tag, digits) = original.split_at(2);
        let mutated = format!("{}{digits}", if tag == "FY" { "CY" } else { "FY" });
        // A bare 2025 is calendar 2025, so any other mention of the year hides the answer.
        let once = named.iter().filter(|p| p.touches_year(year)).count() == 1;
        if once && decidable(text, original, &mutated) {
            out.push(Edit {
                op: TwinOp::FyCySwap,
                sentence: n,
                at: base + t.span.start + i,
                original: original.to_owned(),
                mutated: mutated.clone(),
                delta: ExpectedDelta::Period {
                    from: original.to_owned(),
                    to: mutated,
                },
                governs: Vec::new(),
            });
        }
    }
}

fn is_heading(body: &str) -> bool {
    body.starts_with('#') || body.trim_end().ends_with([':', '：'])
}

fn cells(body: &str) -> Vec<&str> {
    body.trim().trim_matches('|').split('|').collect()
}

/// Years that stand once in the text, in a section heading or a column header, and only there.
/// The numbers they date are in other sentences, so nothing but the period of those may change.
fn header_edits(text: &str, lines: &[(usize, usize, &str)], out: &mut Vec<Edit>) {
    for (k, &(n, base, body)) in lines.iter().enumerate() {
        let below = &lines[k + 1..];
        // Header parts with the place of each in the line, and what each one dates.
        let mut parts: Vec<(&str, Vec<Governed>)> = Vec::new();
        if body.contains('|') {
            let head = cells(body);
            let rows: Vec<(usize, Vec<&str>)> = below
                .iter()
                .take_while(|(_, _, b)| b.contains('|'))
                .map(|(row, _, b)| (*row, cells(b)))
                .take_while(|(_, c)| c.len() == head.len())
                .collect();
            for (column, cell) in head.iter().enumerate() {
                let governs = rows
                    .iter()
                    .map(|(row, c)| (*row, c[column].trim()))
                    .take_while(|(_, c)| !period::mentions_date(c))
                    .filter(|(_, c)| c.contains(|c: char| c.is_ascii_digit()))
                    .map(|(sentence, c)| Governed {
                        sentence,
                        cell: Some(c.to_owned()),
                    })
                    .collect();
                parts.push((cell, governs));
            }
        } else if is_heading(body) && n > 1 && (!body.starts_with('#') || body.starts_with("##")) {
            // A document title dates the document, not its numbers.
            let governs = below
                .iter()
                .take_while(|(_, _, b)| !is_heading(b) && !period::mentions_date(b))
                .map(|(sentence, _, _)| Governed {
                    sentence: *sentence,
                    cell: None,
                })
                .collect();
            parts.push((body, governs));
        }
        for (part, governs) in parts {
            let dates = period::date_tokens(part);
            let ([date], false) = (&dates[..], governs.is_empty()) else {
                continue;
            };
            let year = date.period.year();
            let original = format!("{year:04}");
            let start = part.as_ptr() as usize - body.as_ptr() as usize + date.span.start;
            let Some(i) = body[start..start + date.span.len()].find(&original) else {
                continue;
            };
            // Neighbouring columns often hold the year before.
            let mutated = [year - 1, year + 1]
                .into_iter()
                .map(|y| format!("{y:04}"))
                .find(|m| !text.contains(m.as_str()));
            if let Some(mutated) = mutated
                && decidable(text, &original, &mutated)
            {
                out.push(Edit {
                    op: TwinOp::HeaderPeriodShift,
                    sentence: n,
                    at: base + start + i,
                    original: original.clone(),
                    mutated: mutated.clone(),
                    delta: ExpectedDelta::Period {
                        from: original,
                        to: mutated,
                    },
                    governs,
                });
            }
        }
    }
}

fn document_edit(text: &str, lines: &[(usize, usize, &str)]) -> Option<Edit> {
    let plain = lines.iter().map(|x| x.2).collect::<Vec<_>>().join("\n");
    let (range, period) = crate::grounding::reporting_field(&plain)?;
    let line = plain[..range.start].bytes().filter(|&b| b == b'\n').count();
    let col = plain[..range.start].rsplit('\n').next()?.len();
    let (sentence, base, _) = *lines.get(line)?;
    let original = plain[range].to_owned();
    let year = period.year();
    let mutated = [year - 1, year + 1].into_iter().find_map(|y| {
        let mut changed = original.replacen(&format!("{year:04}"), &format!("{y:04}"), 1);
        if let Period::SplitYear { end_year, .. } = period {
            let before = changed.strip_suffix(&format!("{:02}", end_year % 100))?;
            changed = format!("{before}{:02}", (y + 1) % 100);
        }
        let shifted = period::parse_stated(&changed)?.period;
        (shifted != period && shifted.cal() == period.cal() && decidable(text, &original, &changed))
            .then_some(changed)
    })?;
    let governs: Vec<_> = lines[line + 1..]
        .iter()
        .take_while(|(_, _, body)| !period::mentions_date(body))
        .filter(|(_, _, body)| body.contains(|c: char| c.is_ascii_digit()))
        .map(|(sentence, _, _)| Governed {
            sentence: *sentence,
            cell: None,
        })
        .collect();
    (!governs.is_empty()).then(|| Edit {
        op: TwinOp::DocHeaderShift,
        sentence,
        at: base + col,
        delta: ExpectedDelta::Period {
            from: original.clone(),
            to: mutated.clone(),
        },
        original,
        mutated,
        governs,
    })
}

/// Deterministic twins of one numbered passage, at most `max_twins`, each with exactly one edit.
/// Operators take turns so that a small sample still covers several kinds of change.
pub fn generate_twins(doc_id: &str, numbered_text: &str, max_twins: usize) -> Vec<TwinWindow> {
    let mut edits = Vec::new();
    let lines = numbered_lines(numbered_text);
    for &(n, base, body) in &lines {
        number_edits(numbered_text, n, base, body, &mut edits);
        word_edits(numbered_text, n, base, body, &mut edits);
        calendar_edits(numbered_text, n, base, body, &mut edits);
    }
    header_edits(numbered_text, &lines, &mut edits);
    edits.extend(document_edit(numbered_text, &lines));
    let mut by_op = BTreeMap::<TwinOp, Vec<Edit>>::new();
    for e in edits {
        by_op.entry(e.op).or_default().push(e);
    }
    let mut queues: Vec<_> = by_op
        .into_values()
        .map(|mut v| {
            v.sort_by(|a, b| (a.at, &a.mutated).cmp(&(b.at, &b.mutated)));
            v.into_iter()
        })
        .collect();
    let mut out = Vec::new();
    while out.len() < max_twins {
        let before = out.len();
        for q in &mut queues {
            if out.len() < max_twins
                && let Some(e) = q.next()
            {
                out.push(plant(doc_id, numbered_text, e));
            }
        }
        if out.len() == before {
            break;
        }
    }
    out
}

fn plant(window_id: &str, text: &str, e: Edit) -> TwinWindow {
    let mut altered = String::with_capacity(text.len() + e.mutated.len());
    altered.push_str(&text[..e.at]);
    altered.push_str(&e.mutated);
    altered.push_str(&text[e.at + e.original.len()..]);
    let key = format!("{window_id}\n{:?}\n{}\n{}", e.op, e.at, e.mutated);
    let digest = crate::store::sha256_hex(key.as_bytes());
    TwinWindow {
        twin_id: format!("twin_{}", &digest[..16]),
        window_id: window_id.to_owned(),
        op: e.op,
        sentence: e.sentence,
        at: e.at,
        original: e.original,
        mutated: e.mutated,
        expected_delta: e.delta,
        governs: e.governs,
        text: altered,
    }
}

// ───────────────────────── Manifest ─────────────────────────

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OriginalWindow {
    pub window_id: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TwinManifest {
    pub schema: &'static str,
    pub max_per_window: usize,
    pub windows: Vec<OriginalWindow>,
    pub twins: Vec<TwinWindow>,
}

impl TwinManifest {
    pub fn generate(windows: Vec<OriginalWindow>, max_per_window: usize) -> Self {
        let twins = windows
            .iter()
            .flat_map(|w| generate_twins(&w.window_id, &w.text, max_per_window))
            .collect();
        Self {
            schema: MANIFEST_SCHEMA,
            max_per_window,
            windows,
            twins,
        }
    }

    /// Read a manifest back. The twins are generated again from the originals rather than
    /// trusted, so an edited manifest is refused instead of scoring against a wrong answer.
    pub fn from_json(json: &str) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Stored {
            schema: String,
            max_per_window: usize,
            windows: Vec<OriginalWindow>,
            twins: Vec<serde_json::Value>,
        }
        let stored: Stored = serde_json::from_str(json).map_err(|e| e.to_string())?;
        if stored.schema != MANIFEST_SCHEMA {
            return Err(format!(
                "unsupported twin manifest schema {}",
                stored.schema
            ));
        }
        let ids: BTreeSet<&str> = stored
            .windows
            .iter()
            .map(|w| w.window_id.as_str())
            .collect();
        if ids.len() != stored.windows.len() {
            return Err("twin manifest repeats a window id".into());
        }
        let out = Self::generate(stored.windows, stored.max_per_window);
        let fresh = serde_json::to_value(&out.twins).map_err(|e| e.to_string())?;
        if fresh != serde_json::Value::Array(stored.twins) {
            return Err("twin manifest was edited or written by another version".into());
        }
        Ok(out)
    }
}

// ───────────────────────── Evaluation ─────────────────────────

/// One model's extraction reply to an original passage.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct OriginalReply {
    pub window_id: String,
    pub model: String,
    pub reply: String,
}

/// One model's extraction reply to a twin.
#[derive(Debug, Clone, PartialEq)]
pub struct TwinReply<'a> {
    pub twin: &'a TwinWindow,
    pub model: String,
    pub reply: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct OperatorScore {
    /// Twins whose original token the model had recorded. Equals the next three added up.
    pub applicable: usize,
    pub reflected: usize,
    /// The reply still states the token that is no longer in the text.
    pub rubber_stamped: usize,
    /// The record disappeared.
    pub lost: usize,
    /// The model never recorded the original token, so the twin says nothing about it.
    pub not_recorded: usize,
    /// `reflected / applicable`.
    pub sensitivity: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct StabilityScore {
    pub placebos: usize,
    pub mean_jaccard: Option<f64>,
    pub exact: usize,
    pub exact_rate: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RubberStampPassage {
    pub window_id: String,
    pub sentence: usize,
    pub twin_id: String,
    pub op: TwinOp,
    pub original: String,
    pub mutated: String,
    pub ignored_by: BTreeSet<String>,
    pub tested: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct TwinCalibrationReport {
    pub pairs: usize,
    /// Twin replies with no original reply from the same model and passage.
    pub unpaired: usize,
    /// `R[model][operator]`.
    pub sensitivity: BTreeMap<String, BTreeMap<TwinOp, OperatorScore>>,
    /// `S[model]`, from placebos.
    pub stability: BTreeMap<String, StabilityScore>,
    /// Passages where at least half of the models tested kept the old token.
    pub rubber_stamp_passages: Vec<RubberStampPassage>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    NotRecorded,
    Reflected,
    RubberStamped,
    Lost,
}

/// Lines of a reply grouped under the claim they belong to, with the claim's sentence range.
struct Claim<'a> {
    first: usize,
    last: usize,
    lines: Vec<&'a str>,
}

fn claims(reply: &str) -> Vec<Claim<'_>> {
    let mut out: Vec<Claim<'_>> = Vec::new();
    for line in reply.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("C|") {
            let range = rest.split('|').next().unwrap_or_default();
            let (a, b) = range.split_once('-').unwrap_or((range, range));
            if let (Ok(first), Ok(last)) = (a.trim().parse(), b.trim().parse()) {
                out.push(Claim {
                    first,
                    last,
                    lines: vec![line],
                });
            }
        } else if line.contains('|')
            && let Some(c) = out.last_mut()
        {
            c.lines.push(line);
        }
    }
    out
}

/// Reply fields in which an operator's token would be recorded.
fn recorded<'a>(claims: &[Claim<'a>], op: TwinOp, sentence: usize) -> Vec<&'a str> {
    claims
        .iter()
        .filter(|c| (c.first..=c.last).contains(&sentence))
        .flat_map(|c| &c.lines)
        .flat_map(|line| {
            let fields: Vec<&str> = line.split('|').collect();
            match (fields.first().copied(), op) {
                (Some("M"), TwinOp::PeriodShift | TwinOp::FyCySwap) => {
                    fields.get(4).copied().into_iter().collect()
                }
                (Some("M"), TwinOp::CaveatDrop) => fields.into_iter().skip(6).collect(),
                (Some("M"), _) => fields.get(5).copied().into_iter().collect::<Vec<_>>(),
                (Some("Q"), _) => fields.get(2).copied().into_iter().collect(),
                (Some("C"), _) => fields.into_iter().skip(4).collect(),
                _ => Vec::new(),
            }
        })
        .collect()
}

/// Signs of the directed links recorded for a sentence.
fn signs(claims: &[Claim<'_>], sentence: usize) -> Vec<bool> {
    let mut out: Vec<bool> = claims
        .iter()
        .filter(|c| (c.first..=c.last).contains(&sentence))
        .flat_map(|c| &c.lines)
        .filter(|l| l.starts_with("L|") || l.starts_with("H|"))
        .filter_map(|l| {
            l.split('|').map(str::trim).skip(1).find_map(|f| {
                f.strip_suffix('+')
                    .map(|_| true)
                    .or_else(|| f.strip_suffix('-').map(|_| false))
            })
        })
        .collect();
    out.sort_unstable();
    out
}

/// Period operators are judged by the period a field names, so `2025` answers `CY2025`.
fn judge_period(twin: &TwinWindow, before: &[Claim<'_>], after: &[Claim<'_>]) -> Outcome {
    let named = |t: &str| period::parse_stated(t).map(|p| p.period);
    let states = |claims: &[Claim<'_>], token: &str| {
        let Some(want) = named(token) else {
            return false;
        };
        if twin.op == TwinOp::FyCySwap {
            return recorded(claims, twin.op, twin.sentence)
                .iter()
                .flat_map(|f| period::date_tokens(f))
                .any(|t| t.period.cal() == want.cal() && t.period.touches_year(want.year()));
        }
        twin.governs.iter().any(|g| {
            claims
                .iter()
                .filter(|c| (c.first..=c.last).contains(&g.sentence))
                .flat_map(|c| &c.lines)
                .map(|line| line.split('|').collect::<Vec<_>>())
                .filter(|f| f.first() == Some(&"M"))
                .filter(|f| match (&g.cell, f.get(5)) {
                    (Some(cell), Some(lit)) => contains_bounded_literal(cell, lit.trim()),
                    (cell, _) => cell.is_none(),
                })
                .filter_map(|f| f.get(4).copied())
                .any(|field| {
                    if twin.op == TwinOp::DocHeaderShift {
                        named(field) == Some(want)
                    } else {
                        period::date_tokens(field)
                            .iter()
                            .any(|t| t.period.touches_year(want.year()))
                    }
                })
        })
    };
    if !states(before, &twin.original) {
        Outcome::NotRecorded
    } else if states(after, &twin.original) {
        Outcome::RubberStamped
    } else if states(after, &twin.mutated) {
        Outcome::Reflected
    } else {
        Outcome::Lost
    }
}

fn judge(twin: &TwinWindow, before: &str, after: &str) -> Outcome {
    let (before, after) = (claims(before), claims(after));
    if TwinOp::PERIOD.contains(&twin.op) {
        return judge_period(twin, &before, &after);
    }
    if twin.op == TwinOp::SignFlip {
        let old = signs(&before, twin.sentence);
        if !old.is_empty() {
            let new = signs(&after, twin.sentence);
            let mut flipped: Vec<bool> = old.iter().map(|s| !s).collect();
            flipped.sort_unstable();
            // A claim with one sign each way looks the same flipped; its words decide below.
            if old != flipped {
                return if new == flipped {
                    Outcome::Reflected
                } else if new == old {
                    Outcome::RubberStamped
                } else {
                    Outcome::Lost
                };
            }
        }
    }
    let states = |claims: &[Claim<'_>], token: &str| {
        let token = token.trim().to_lowercase();
        recorded(claims, twin.op, twin.sentence)
            .iter()
            .any(|f| contains_bounded_literal(&f.to_lowercase(), &token))
    };
    let old = match &twin.expected_delta {
        ExpectedDelta::Dropped { phrase } => phrase.as_str(),
        _ => &twin.original,
    };
    if !states(&before, old) {
        Outcome::NotRecorded
    } else if states(&after, old) {
        Outcome::RubberStamped
    } else if twin.op == TwinOp::CaveatDrop {
        // Dropping the phrase is the expected reaction, as long as the claim itself is still read.
        if after
            .iter()
            .any(|c| (c.first..=c.last).contains(&twin.sentence))
        {
            Outcome::Reflected
        } else {
            Outcome::Lost
        }
    } else if states(&after, &twin.mutated) {
        Outcome::Reflected
    } else {
        Outcome::Lost
    }
}

/// Records of a reply, spacing and case aside.
fn record_set(reply: &str) -> BTreeSet<String> {
    reply
        .lines()
        .filter(|l| {
            l.split_once('|')
                .is_some_and(|(tag, _)| tag.trim().len() == 1)
        })
        .map(|l| {
            l.split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .to_lowercase()
        })
        .collect()
}

/// Score each model by comparing its reply to a twin with its own reply to the original.
pub fn evaluate_twins(
    originals: &[OriginalReply],
    twin_replies: &[TwinReply<'_>],
) -> TwinCalibrationReport {
    let base: BTreeMap<(&str, &str), &str> = originals
        .iter()
        .map(|o| ((o.model.as_str(), o.window_id.as_str()), o.reply.as_str()))
        .collect();
    // One reply per model and twin; sorting makes the report independent of file order.
    let replies: BTreeMap<(&str, &str), &TwinReply<'_>> = twin_replies
        .iter()
        .map(|t| ((t.model.as_str(), t.twin.twin_id.as_str()), t))
        .collect();
    let mut report = TwinCalibrationReport::default();
    let mut overlaps = BTreeMap::<&str, f64>::new();
    let mut passages = BTreeMap::<&str, RubberStampPassage>::new();
    for ((model, twin_id), t) in replies {
        let Some(before) = base.get(&(model, t.twin.window_id.as_str())) else {
            report.unpaired += 1;
            continue;
        };
        report.pairs += 1;
        if t.twin.op == TwinOp::Placebo {
            let (a, b) = (record_set(before), record_set(&t.reply));
            let union = a.union(&b).count();
            let score = report.stability.entry(model.to_owned()).or_default();
            score.placebos += 1;
            score.exact += usize::from(a == b);
            *overlaps.entry(model).or_default() += if union == 0 {
                1.0
            } else {
                a.intersection(&b).count() as f64 / union as f64
            };
            continue;
        }
        let outcome = judge(t.twin, before, &t.reply);
        let score = report
            .sensitivity
            .entry(model.to_owned())
            .or_default()
            .entry(t.twin.op)
            .or_default();
        match outcome {
            Outcome::NotRecorded => {
                score.not_recorded += 1;
                continue;
            }
            Outcome::Reflected => score.reflected += 1,
            Outcome::RubberStamped => score.rubber_stamped += 1,
            Outcome::Lost => score.lost += 1,
        }
        score.applicable += 1;
        let passage = passages
            .entry(twin_id)
            .or_insert_with(|| RubberStampPassage {
                window_id: t.twin.window_id.clone(),
                sentence: t.twin.sentence,
                twin_id: twin_id.to_owned(),
                op: t.twin.op,
                original: t.twin.original.clone(),
                mutated: t.twin.mutated.clone(),
                ignored_by: BTreeSet::new(),
                tested: 0,
            });
        passage.tested += 1;
        if outcome == Outcome::RubberStamped {
            passage.ignored_by.insert(model.to_owned());
        }
    }
    let rate = |a: f64, n: usize| (n > 0).then_some(a / n as f64);
    for score in report.sensitivity.values_mut().flat_map(|m| m.values_mut()) {
        score.sensitivity = rate(score.reflected as f64, score.applicable);
    }
    for (model, score) in &mut report.stability {
        score.mean_jaccard = rate(
            overlaps.get(model.as_str()).copied().unwrap_or_default(),
            score.placebos,
        );
        score.exact_rate = rate(score.exact as f64, score.placebos);
    }
    report.rubber_stamp_passages = passages
        .into_values()
        .filter(|p| !p.ignored_by.is_empty() && 2 * p.ignored_by.len() >= p.tested)
        .collect();
    report.rubber_stamp_passages.sort_by(|a, b| {
        (&a.window_id, a.sentence, &a.twin_id).cmp(&(&b.window_id, b.sentence, &b.twin_id))
    });
    report
}
