//! A read-only summary of exact repairs. The page can omit detail, but its
//! structured audit trail always retains every component and decision class.
use crate::{
    conservation::{self, Analysis},
    frontier::MAX_TOKENS,
    gates::{self, Gate, GatesReport, RadarCounters},
    model::*,
    predict, program,
    quotient::name_key,
    rat::{BoxQ, Rat, unit_scale},
    text, units,
    view::estimated_tokens,
    worlds::{self, Sign3, Suspect, Threshold, World, Worlds},
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

#[derive(Clone, Copy)]
pub struct VantageRequest<'a> {
    /// Focus controls presentation order only. It never removes evidence.
    pub query: Option<&'a str>,
    pub scope: Option<&'a InquiryId>,
    pub thresholds: &'a [Threshold],
    pub complement: Option<&'a str>,
    pub budget_tokens: usize,
}

impl Default for VantageRequest<'_> {
    fn default() -> Self {
        Self {
            query: None,
            scope: None,
            thresholds: &[],
            complement: None,
            budget_tokens: MAX_TOKENS,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Attribution {
    pub slot: String,
    /// Display midpoint in the slot's printed unit. Decisions use the bounds.
    pub value: String,
    pub bounds: BoxQ,
    pub documents: usize,
    pub origins: usize,
    pub statements: Vec<StatementId>,
    pub derived: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Section {
    pub heading: &'static str,
    pub lines: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DraftFindingKind {
    ValueConflict,
    PeriodShift,
    BasisUpgrade,
    ProvenanceLaundering,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DraftFinding {
    pub kind: DraftFindingKind,
    pub slot: String,
    pub detail: String,
    pub evidence: Vec<StatementId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct VantageReport {
    pub near: crate::near::NearSummary,
    pub expect: crate::expect::ExpectSummary,
    pub worlds: Vec<Worlds>,
    pub gates: Vec<Gate>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub condition_origins: gates::ConditionOrigins,
    pub radar: RadarCounters,
    pub who_says_it: Vec<Attribution>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub draft_audit: Vec<DraftFinding>,
    pub sections: Vec<Section>,
    pub tokens_used: usize,
    pub omitted_as_covered: usize,
    pub omitted_for_budget: usize,
    pub silent: bool,
}

impl VantageReport {
    pub fn markdown(&self) -> String {
        render(self)
    }
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

fn note(n: usize) -> String {
    format!("... {n} item{} omitted.\n", plural(n))
}

pub fn render(report: &VantageReport) -> String {
    if report.silent {
        return String::new();
    }
    let mut out = String::new();
    for section in &report.sections {
        let _ = writeln!(out, "{}", section.heading);
        for line in &section.lines {
            let _ = writeln!(out, "- {line}");
        }
    }
    if report.omitted_for_budget > 0 {
        out.push_str(&note(report.omitted_for_budget));
    }
    out
}

const DECISION: usize = 0;
const NEXT: usize = 1;
const WHO: usize = 2;
const GATES: usize = 3;
const RADAR: usize = 4;
const HEADINGS: [&str; 5] = [
    "DECISION",
    "CHECK NEXT",
    "WHO SAYS IT",
    "OPEN GATES",
    "NOT CHECKED",
];

// Prefer a short terminating decimal, but never round a proof endpoint.
fn number(q: Rat) -> String {
    if q.d == 1 {
        return q.to_string();
    }
    let (n, d) = (q.n.unsigned_abs(), q.d as u128);
    let mut out = format!("{}{}.", if q.n < 0 { "-" } else { "" }, n / d);
    let mut rest = n % d;
    for _ in 0..12 {
        let Some(digits) = rest.checked_mul(10) else {
            break;
        };
        out.push(char::from(b'0' + (digits / d) as u8));
        rest = digits % d;
        if rest == 0 {
            return out;
        }
    }
    q.to_string()
}

fn amount(x: BoxQ) -> String {
    x.mid().map_or_else(|_| x.to_string(), number)
}

// Equivalent unit conversions are already stated by the other witness.
// Never promote a converted spelling into a new derived alternative.
fn reading_key(slot: &str, bounds: BoxQ) -> (&str, Option<units::Dim>, String) {
    if let Some((label, unit)) = slot.rsplit_once(" [")
        && let Some(unit) = unit.strip_suffix(']')
        && let Ok(parsed) = units::parse_unit(unit)
        && let Ok(value) = bounds.mid().and_then(|v| v.mul(unit_scale(unit)?))
    {
        return (label, Some(parsed.dim), value.to_string());
    }
    (slot, None, amount(bounds))
}

fn compact(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn excerpt(s: &str, cap: usize) -> String {
    let s = compact(s);
    if let Some((i, _)) = s.char_indices().nth(cap) {
        format!("{}…", s[..i].trim_end())
    } else {
        s
    }
}

fn subject(slot: &str) -> &str {
    slot.split_once(" (").map_or(slot, |(s, _)| s)
}

struct Draft {
    raw: String,
    words: String,
    numbers: BTreeSet<String>,
}

fn is_currency_prefix(c: char) -> bool {
    matches!(c, '$' | '€' | '£' | '¥' | '₩')
}

fn canonical_number_tokens(s: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let mut cur = i;
        let mut sign_neg = false;
        let mut saw_sign = false;
        let mut saw_currency = false;
        // Consume optional sign and/or currency symbol in either order (`-$345`, `$-345`, `$345`).
        for _ in 0..2 {
            if cur >= bytes.len() {
                break;
            }
            if !saw_sign && (bytes[cur] == b'-' || s[cur..].starts_with('−')) {
                sign_neg = true;
                saw_sign = true;
                cur += if s[cur..].starts_with('−') {
                    '−'.len_utf8()
                } else {
                    1
                };
            } else if !saw_sign && bytes[cur] == b'+' {
                saw_sign = true;
                cur += 1;
            } else if !saw_currency
                && let Some(ch) = s[cur..].chars().next()
                && is_currency_prefix(ch)
            {
                saw_currency = true;
                cur += ch.len_utf8();
            } else {
                break;
            }
        }
        let num_start = cur;
        if num_start >= bytes.len() || !bytes[num_start].is_ascii_digit() {
            i += s[i..].chars().next().map_or(1, char::len_utf8);
            continue;
        }
        // Reject numbers glued to an alphanumeric/identifier prefix (e.g., `VCH-01`, `s12`).
        let glued_before = i > 0
            && s[..i].chars().next_back().is_some_and(|c| {
                c.is_alphanumeric()
                    || matches!(c, '_' | '/' | '-' | '−' | '+')
                    || is_currency_prefix(c)
            });
        let mut end = num_start;
        while end < bytes.len()
            && (bytes[end].is_ascii_digit()
                || (matches!(bytes[end], b',' | b'.')
                    && end + 1 < bytes.len()
                    && bytes[end + 1].is_ascii_digit()))
        {
            end += 1;
        }
        let glued_after = end < bytes.len()
            && s[end..]
                .chars()
                .next()
                .is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '/' | '-' | '−' | '+'));
        if !glued_before && !glued_after {
            let core = &s[num_start..end];
            if core.bytes().filter(|&b| b == b'.').count() <= 1 {
                let (int_raw, frac_raw) = match core.split_once('.') {
                    Some((a, b)) => (a, Some(b)),
                    None => (core, None),
                };
                // Only strip commas when they form strict 3-digit thousands groups (e.g. `1,200`),
                // keeping European decimal commas (`7,80`) distinct from `780`.
                let valid_thousands = !int_raw.contains(',')
                    || (frac_raw.is_none_or(|f| !f.contains(','))
                        && int_raw.split(',').enumerate().all(|(idx, g)| {
                            if idx == 0 {
                                (1..=3).contains(&g.len())
                            } else {
                                g.len() == 3
                            }
                        }));
                let mut norm = if valid_thousands {
                    let int_stripped = int_raw.replace(',', "");
                    let int_clean = int_stripped.trim_start_matches('0');
                    let int_clean = if int_clean.is_empty() { "0" } else { int_clean };
                    if let Some(frac_p) = frac_raw {
                        let frac_clean = frac_p.trim_end_matches('0');
                        if frac_clean.is_empty() {
                            int_clean.to_owned()
                        } else {
                            format!("{int_clean}.{frac_clean}")
                        }
                    } else {
                        int_clean.to_owned()
                    }
                } else {
                    core.to_owned()
                };
                if sign_neg && norm.bytes().any(|b| matches!(b, b'1'..=b'9')) {
                    norm.insert(0, '-');
                }
                out.insert(norm);
            }
        }
        i = end;
    }
    out
}

fn gate_anchors(quote: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut strong = BTreeSet::new();
    for num in canonical_number_tokens(quote) {
        if num.len() >= 2 || num.contains('.') {
            strong.insert(format!("n:{num}"));
        }
    }
    for raw_tok in quote.split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_') {
        let tok = raw_tok.trim_matches(|c: char| c == '-' || c == '_');
        if tok.len() < 2 {
            continue;
        }
        let has_alpha = tok.chars().any(char::is_alphabetic);
        let has_digit = tok.chars().any(|c| c.is_ascii_digit());
        let upper_cnt = tok.chars().filter(|c| c.is_ascii_uppercase()).count();
        if (has_alpha && has_digit) || upper_cnt >= 2 {
            strong.insert(format!("c:{}", name_key(tok)));
        }
    }
    let mut stems = BTreeSet::new();
    for word in name_key(quote).split_whitespace() {
        if word.len() >= 6
            && word.chars().all(char::is_alphabetic)
            && !matches!(
                word,
                "because"
                    | "however"
                    | "without"
                    | "between"
                    | "within"
                    | "through"
                    | "during"
                    | "should"
                    | "would"
                    | "could"
                    | "whether"
                    | "remains"
                    | "remain"
                    | "already"
                    | "pending"
                    | "assuming"
                    | "separate"
                    | "separately"
                    | "require"
                    | "requires"
                    | "requiring"
                    | "against"
                    | "before"
                    | "across"
            )
        {
            stems.insert(word.to_owned());
        }
    }
    (strong, stems)
}

impl Draft {
    fn new(value: Option<&str>) -> Self {
        let raw = text::normalize(value.unwrap_or_default());
        let words = if raw.is_empty() {
            String::new()
        } else {
            format!(" {} ", name_key(&raw))
        };
        let numbers = if raw.is_empty() {
            BTreeSet::new()
        } else {
            canonical_number_tokens(&raw)
        };
        Self {
            raw,
            words,
            numbers,
        }
    }

    fn mentions(&self, phrase: &str) -> bool {
        if self.raw.is_empty() || phrase.is_empty() {
            return false;
        }
        let key = name_key(phrase);
        !key.is_empty() && self.words.contains(&format!(" {key} "))
    }

    fn cites(&self, id: &StatementId) -> bool {
        let word = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
        !id.as_str().is_empty()
            && self.raw.match_indices(id.as_str()).any(|(i, s)| {
                !self.raw[..i].ends_with(word) && !self.raw[i + s.len()..].starts_with(word)
            })
    }

    // An ID suffix, -345, 3450 and 345.1 are not a citation of 345.
    fn value(&self, value: &str) -> bool {
        if self.raw.is_empty() || value.is_empty() {
            return false;
        }
        self.raw.match_indices(value).any(|(i, v)| {
            let before = &self.raw[..i];
            let after = &self.raw[i + v.len()..];
            let word = |c: char| c.is_alphanumeric() || matches!(c, '_' | '/' | '-' | '−' | '+');
            let digit = |c: char| c.is_ascii_digit();
            !before.ends_with(word)
                && !after.starts_with(word)
                && !before
                    .strip_suffix(['.', ','])
                    .is_some_and(|p| p.ends_with(digit))
                && !after
                    .strip_prefix(['.', ','])
                    .is_some_and(|p| p.starts_with(digit))
        })
    }

    /// Canonical numeric match: matches exact `value(raw)` or any canonical numeric
    /// token in `raw` (so `7.80%` matches `7.8%`, `+36.0 %` matches `36%`,
    /// `839,000 kg (839 t)` matches `839 t`), while keeping `-345`, `3450`, and
    /// `345.1` strictly distinct from `345`.
    fn covers_raw(&self, raw: &str) -> bool {
        if self.raw.is_empty() || raw.is_empty() {
            return false;
        }
        if self.value(raw) {
            return true;
        }
        let toks = canonical_number_tokens(raw);
        !toks.is_empty() && toks.iter().any(|t| self.numbers.contains(t))
    }

    /// Deterministic anchor recall for `Gate::Open` in engaged `--complement` mode:
    /// a gate is covered when >= 80% of its distinctive acronyms/codes/numbers
    /// (with >= 2 strong anchors) already appear in the draft, or when a pure-prose
    /// gate with no strong anchors has >= 60% of its distinctive content stems covered.
    fn covers_gate_quote(&self, quote: &str) -> bool {
        if self.raw.is_empty() || quote.is_empty() {
            return false;
        }
        let (strong, stems) = gate_anchors(quote);
        if strong.len() >= 2 {
            let hit = strong
                .iter()
                .filter(|a| {
                    if let Some(num) = a.strip_prefix("n:") {
                        self.numbers.contains(num)
                    } else if let Some(code) = a.strip_prefix("c:") {
                        !code.is_empty() && self.words.contains(&format!(" {code} "))
                    } else {
                        false
                    }
                })
                .count();
            return hit * 5 >= strong.len() * 4;
        }
        if strong.is_empty() && stems.len() >= 4 {
            let hit = stems
                .iter()
                .filter(|w| self.words.contains(&format!(" {w} ")))
                .count();
            return hit * 5 >= stems.len() * 3;
        }
        false
    }
}

struct Item {
    section: usize,
    line: String,
    priority: u8,
    focus: bool,
}

struct Page {
    draft: Draft,
    query: String,
    items: Vec<Item>,
    covered: usize,
}

impl Page {
    fn new(req: VantageRequest<'_>) -> Self {
        Self {
            draft: Draft::new(req.complement),
            query: name_key(req.query.unwrap_or_default()),
            items: Vec::new(),
            covered: 0,
        }
    }

    fn add(&mut self, section: usize, priority: u8, line: String, covered: bool) {
        let line = compact(&line);
        if covered || self.draft.raw.contains(&line) {
            self.covered += 1;
            return;
        }
        if matches!(section, NEXT | RADAR)
            && self
                .items
                .iter()
                .any(|i| i.section == section && i.line == line)
        {
            return;
        }
        let focus = !self.query.is_empty() && name_key(&line).contains(&self.query);
        self.items.push(Item {
            section,
            line,
            priority,
            focus,
        });
    }

    fn finish(self, report: &mut VantageReport, budget: usize) {
        // Keep complete lines, never half a quote, interval or decision.
        // Choose in priority order, then put the selected lines back into
        // stable section order. Counting each newline makes the cap apply
        // to the same bytes the CLI actually writes.
        report.omitted_as_covered = self.covered;
        let cap = budget.min(MAX_TOKENS);
        let mut order: Vec<_> = (0..self.items.len()).collect();
        order.sort_by_key(|&i| (self.items[i].priority, !self.items[i].focus));
        let mut selected = Vec::new();
        let mut counts = [0usize; 5];
        let mut used = 0;
        for i in order {
            let item = &self.items[i];
            let section = item.section;
            let header = if counts[section] == 0 {
                estimated_tokens(&format!("{}\n", HEADINGS[section]))
            } else {
                0
            };
            let cost = header + estimated_tokens(&format!("- {}\n", item.line));
            if used + cost <= cap {
                selected.push((i, cost));
                counts[section] += 1;
                used += cost;
            }
        }
        let mut omitted = self.items.len() - selected.len();
        while omitted > 0 && used + estimated_tokens(&note(omitted)) > cap {
            let Some((_, cost)) = selected.pop() else {
                break;
            };
            used -= cost;
            omitted += 1;
        }
        report.omitted_for_budget = omitted;
        selected.sort_unstable_by_key(|&(i, _)| (self.items[i].section, i));
        let mut actionable = Vec::with_capacity(selected.len());
        for (i, _) in selected {
            actionable.push(self.items[i].priority <= 2);
            let item = &self.items[i];
            let heading = HEADINGS[item.section];
            if report.sections.last().is_none_or(|s| s.heading != heading) {
                report.sections.push(Section {
                    heading,
                    lines: Vec::new(),
                });
            }
            if let Some(section) = report.sections.last_mut() {
                section.lines.push(item.line.clone());
            }
        }
        report.silent = !actionable.contains(&true);
        report.tokens_used = estimated_tokens(&render(report));
        // L5: Enforce the token ceiling in release builds as well as debug builds.
        while report.tokens_used > cap && !report.sections.is_empty() {
            if let Some(sec) = report.sections.last_mut() {
                if sec.lines.pop().is_some() {
                    report.omitted_for_budget += 1;
                }
                if sec.lines.is_empty() {
                    report.sections.pop();
                }
            }
            actionable.pop();
            report.silent = !actionable.contains(&true);
            report.tokens_used = estimated_tokens(&render(report));
        }
        if report.silent {
            report.sections.clear();
            report.tokens_used = 0;
        }
        debug_assert!(report.tokens_used <= cap);
    }
}

fn signs(decision: &[Sign3]) -> String {
    if decision.is_empty() {
        return "No threshold".into();
    }
    decision
        .iter()
        .map(|d| match d {
            Sign3::Fails => "Fails",
            Sign3::Holds => "Holds",
            Sign3::Uncertain => "Uncertain",
        })
        .collect::<Vec<_>>()
        .join(" / ")
}

fn removed(w: &Worlds, repair: &World) -> String {
    w.suspects
        .iter()
        .enumerate()
        .take(32)
        .filter(|(i, _)| repair.removed & (1u32 << i) != 0)
        .map(|(i, s)| match s {
            Suspect::Value { slot, value, .. } => {
                let mut line = format!("{slot} {}", amount(*value));
                if let Some(v) = w.prediction(repair, i) {
                    let _ = write!(line, " -> {}", amount(v));
                }
                line
            }
            Suspect::Law { title, .. } => format!("relation {title}"),
            Suspect::Premise(p) => format!("premise {p}"),
        })
        .collect::<Vec<_>>()
        .join(" and ")
}

fn decisions(page: &mut Page, n: usize, w: &Worlds, check: Option<usize>) {
    let labels = if w.thresholds.is_empty() {
        w.suspects
            .iter()
            .find_map(|s| match s {
                Suspect::Value { slot, .. } => Some(subject(slot).to_owned()),
                _ => None,
            })
            .unwrap_or_else(|| "Conflict".into())
    } else {
        w.thresholds.join(" / ")
    };
    let prefix = if w.complete { "" } else { "at least " };
    let mut headline = format!(
        "[{n}] {labels}. {prefix}{} world{}, {} viable.",
        w.worlds.len(),
        plural(w.worlds.len()),
        w.viable()
    );
    if !w.complete {
        headline.push_str(" Enumeration stopped.");
    } else if w.classes.len() == 1
        && !w.thresholds.is_empty()
        && !w.classes[0].decision.contains(&Sign3::Uncertain)
    {
        headline.push_str(" The decision does not depend on this conflict.");
    }
    let draft = &page.draft;
    let covered = w.complete
        && !draft.raw.is_empty()
        && draft.mentions(&labels)
        && w.suspects.iter().all(|s| match s {
            Suspect::Value {
                value, statements, ..
            } => draft.value(&amount(*value)) || statements.iter().any(|id| draft.cites(id)),
            _ => true,
        })
        && w.worlds
            .iter()
            .flat_map(|r| &r.implied)
            .all(|(_, v)| draft.value(&amount(*v)))
        && w.classes
            .iter()
            .all(|c| c.decision.is_empty() || draft.mentions(&signs(&c.decision)));
    page.add(DECISION, 0, headline, covered);
    for class in &w.classes {
        let ids = class
            .members
            .iter()
            .map(|i| format!("{n}.{}", i + 1))
            .collect::<Vec<_>>()
            .join(",");
        let mut line = format!("{} [w:{ids}]", signs(&class.decision));
        if let Some(i) = check
            && let Suspect::Value { slot, .. } = &w.suspects[i]
        {
            let values: BTreeSet<_> = class
                .members
                .iter()
                .filter_map(|&j| w.prediction(&w.worlds[j], i).map(amount))
                .collect();
            if !values.is_empty() {
                let _ = write!(
                    line,
                    " — {slot} {}",
                    values.into_iter().collect::<Vec<_>>().join(" or ")
                );
            }
        }
        page.add(DECISION, 0, line, covered);
    }
    for (i, repair) in w.worlds.iter().enumerate() {
        let tag = format!("[w:{n}.{}]", i + 1);
        let change = removed(w, repair);
        let (priority, line) = if let Some(reason) = &repair.excluded_by {
            (1, format!("{tag} Excluded — {change}. {reason}."))
        } else {
            (2, format!("{tag} Drop {change}."))
        };
        page.add(DECISION, priority, line, covered);
    }
}

/// One line for each distinct next check, keyed by the first component that asks for it. Advice
/// that repeats names every component it is for; a missing threshold is one remark for the page.
fn next_checks(worlds: &[Worlds], supplied: bool) -> Vec<(usize, String, String)> {
    let mut merged = Vec::<(Vec<usize>, &str)>::new();
    for (i, w) in worlds.iter().enumerate() {
        let text = w.next_check.as_str();
        match merged.iter_mut().find(|(_, t)| *t == text) {
            Some((components, _)) => components.push(i),
            None => merged.push((vec![i], text)),
        }
    }
    merged
        .into_iter()
        .map(|(components, text)| {
            let n = components.len();
            let line = if text != worlds::NO_THRESHOLD {
                let ids: Vec<_> = components.iter().map(|i| (i + 1).to_string()).collect();
                format!("[{}] {text}", ids.join(","))
            } else if supplied {
                format!("No supplied threshold applies to {n} open component{}.", plural(n))
            } else {
                format!(
                    "No decision threshold was supplied; pass --threshold \"metric >= number [unit]\" to test decision sensitivity across {n} open component{}.",
                    plural(n)
                )
            };
            (components[0], line, text.to_owned())
        })
        .collect()
}

fn provenance(
    s: &State,
    a: &Analysis<'_>,
    world_sets: &[Worlds],
    checks: &[Option<usize>],
    page: &mut Page,
) -> Vec<Attribution> {
    let mut index = BTreeMap::new();
    for slot in &a.slot_pressure {
        for group in &slot.values {
            // The suspect and the value partition carry the same sorted
            // statement set. One representative is enough for a lookup.
            if let Some(id) = group.statements.first() {
                index.insert((slot.slot.as_str(), id), gates::origin_roots(group));
            }
        }
    }
    let mut out = Vec::new();
    for (w, &check) in world_sets.iter().zip(checks) {
        let mut printed = BTreeSet::new();
        let mut readings = Vec::new();
        for (i, suspect) in w.suspects.iter().enumerate() {
            let Suspect::Value {
                slot,
                value,
                statements,
            } = suspect
            else {
                continue;
            };
            let label = slot
                .rsplit_once(" [")
                .map_or(slot.as_str(), |(name, _)| name);
            let (documents, origins) = statements
                .first()
                .and_then(|id| index.get(&(label, id)))
                .copied()
                .unwrap_or_else(|| {
                    let docs: BTreeSet<_> = statements
                        .iter()
                        .filter_map(|id| s.statements.get(id))
                        .flat_map(|st| &st.evidence)
                        .filter(|e| e.stance == Stance::Supports)
                        .map(|e| &e.source)
                        .collect();
                    (docs.len(), usize::from(!docs.is_empty()))
                });
            let reading = amount(*value);
            printed.insert(reading_key(slot, *value));
            readings.push((
                i,
                Attribution {
                    slot: slot.clone(),
                    value: reading,
                    bounds: *value,
                    documents,
                    origins,
                    statements: statements.clone(),
                    derived: false,
                },
            ));
        }
        for repair in w.worlds.iter().filter(|world| world.excluded_by.is_none()) {
            for &(i, bounds) in &repair.implied {
                let Suspect::Value { slot, .. } = &w.suspects[i] else {
                    continue;
                };
                let value = amount(bounds);
                if printed.insert(reading_key(slot, bounds)) {
                    readings.push((
                        i,
                        Attribution {
                            slot: slot.clone(),
                            value,
                            bounds,
                            documents: 0,
                            origins: 0,
                            statements: Vec::new(),
                            derived: true,
                        },
                    ));
                }
            }
        }
        readings.sort_by_key(|(i, _)| (Some(*i) != check, *i));
        for (i, r) in readings {
            let citation = r
                .statements
                .first()
                .map(|id| format!(" [{id}]"))
                .unwrap_or_default();
            let detail = if r.derived {
                format!(
                    "derived, not stated by anyone (range {} to {})",
                    number(r.bounds.lo),
                    number(r.bounds.hi)
                )
            } else {
                format!(
                    "{} document{}, {} origin{}{citation}",
                    r.documents,
                    plural(r.documents),
                    r.origins,
                    plural(r.origins)
                )
            };
            let covered = r.statements.iter().any(|id| page.draft.cites(id))
                || (page.draft.value(&r.value)
                    && (page.draft.mentions(subject(&r.slot))
                        || r.slot
                            .rsplit_once(" [")
                            .is_some_and(|(_, u)| page.draft.mentions(u.trim_end_matches(']')))));
            page.add(
                WHO,
                if Some(i) == check { 1 } else { 4 },
                format!("{} = {} — {detail}", r.slot, r.value),
                covered,
            );
            out.push(r);
        }
    }
    out
}

fn gate_lines(
    s: &State,
    scope: Option<&InquiryId>,
    page: &mut Page,
    report: &gates::GatesReport,
    engaged: bool,
) {
    let targets = gates::condition_targets(s, scope);
    for gate in &report.gates {
        match gate {
            Gate::Addressed { .. } => continue,
            Gate::Open { condition, quote } => {
                let originals = report.condition_origins.get(condition);
                let members = || {
                    std::iter::once(condition).chain(
                        originals
                            .into_iter()
                            .flat_map(|m| m.keys())
                            .filter(|id| *id != condition),
                    )
                };
                let entities = members()
                    .filter_map(|id| targets.get(id))
                    .flatten()
                    .copied()
                    .collect::<BTreeSet<_>>();
                let cited = members().any(|id| page.draft.cites(id))
                    || page.draft.mentions(quote)
                    || (!entities.is_empty()
                        && entities
                            .iter()
                            .all(|id| page.draft.mentions(s.display_entity_name(id))))
                    || (engaged && page.draft.covers_gate_quote(quote));
                let source = format!("“{}” [{condition}]", excerpt(quote, 180));
                let missing = if entities.len() > 1 {
                    "At least one condition here has no other mention in scope."
                } else {
                    "No other statement in scope mentions the condition."
                };
                page.add(GATES, 1, format!("Open — {source}. {missing}"), cited);
            }
            Gate::OutOfScope {
                law,
                mismatches,
                witness,
            } => {
                let reasons = mismatches
                    .iter()
                    .map(|m| format!("{m:?}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                page.add(
                    GATES,
                    1,
                    format!("Out of scope — {law} ({reasons}) {witness}"),
                    page.draft.mentions(law) && page.draft.mentions(witness),
                );
            }
        }
    }
}

fn radar_lines(s: &State, page: &mut Page, r: &RadarCounters) {
    let mut line = |prio: u8, item: String| page.add(RADAR, prio, item, false);
    let c = &r.sentence_census;
    if c.uncovered > 0 {
        let sample = c
            .uncovered_samples
            .first()
            .map(|(id, q)| format!(" [{id}] “{}”", excerpt(q, 80)))
            .unwrap_or_default();
        line(
            6,
            format!(
                "Sentences without a record — {} of {}.{sample}",
                c.uncovered, c.total
            ),
        );
    }
    for (n, issue) in [
        (r.unknown_width, "Proofs stopped by a width or check limit"),
        (r.laws_missing_one_leg, "Laws missing one leg"),
        (r.unpriced_transfers, "Transfers without a named assumption"),
        (r.slots_lost_to_agreement, "Slots lost to agreement"),
    ] {
        if n > 0 {
            line(5, format!("{issue} — {n}."));
        }
    }
    for missing in &r.stopped_reporting {
        line(
            5,
            format!(
                "{} stopped reporting {} after {}. Other reports continue in {}.",
                s.display_entity_name(&missing.entity),
                missing.metric,
                missing.last_reported,
                missing.latest_period
            ),
        );
    }
    for change in &r.regime_breaks {
        line(
            5,
            format!(
                "Possible regime break in {} {} [{}] from {} ({:?}).",
                s.display_entity_name(&change.entity),
                change.metric,
                change.unit,
                change.period,
                change.kind
            ),
        );
    }
    if r.flood > 1 {
        line(
            5,
            format!(
                "Copy flood — {} documents share one origin on a disputed value.",
                r.flood
            ),
        );
    }
    let stats = &r.singleton_metrics;
    if stats.singletons > 0 {
        line(
            6,
            format!(
                "Metrics reported only once — {} of {}.",
                stats.singletons, stats.total_metrics
            ),
        );
    }
}

fn ratio_class(unit: &str) -> bool {
    let u = unit.trim().to_ascii_lowercase();
    matches!(
        u.as_str(),
        "%" | "percent" | "pct" | "pp" | "bp" | "bps" | "‰" | "permille" | "ppm" | "ppb"
    )
}

fn same_year_cy_fy(a: &str, b: &str) -> bool {
    fn parse(p: &str) -> Option<(bool, &str)> {
        let up = p.trim();
        let rest = up
            .strip_prefix("FY")
            .or_else(|| up.strip_prefix("fy"))
            .map(|r| (true, r.trim()))
            .or_else(|| {
                up.strip_prefix("CY")
                    .or_else(|| up.strip_prefix("cy"))
                    .map(|r| (false, r.trim()))
            })?;
        (rest.1.len() == 4 && rest.1.bytes().all(|c| c.is_ascii_digit())).then_some(rest)
    }
    matches!((parse(a), parse(b)), (Some((fa, ya)), Some((fb, yb))) if fa != fb && ya == yb)
}

fn is_dimensionless(dim: &units::Dim) -> bool {
    dim.si == [0; 7] && dim.custom.is_empty()
}

fn slot_qualifier(slot: &crate::quantity::Slot) -> String {
    let mut parts = Vec::new();
    if !slot.period.is_empty() {
        parts.push(slot.period.clone());
    }
    if !slot.basis.is_empty() {
        parts.push(slot.basis.clone());
    }
    if !slot.per.is_empty() {
        parts.push(format!("per {}", slot.per));
    }
    if !slot.arm.is_empty() {
        parts.push(format!("arm {}", slot.arm));
    }
    if !slot.cohort.is_empty() {
        parts.push(format!("cohort {}", slot.cohort));
    }
    if parts.is_empty() {
        "unqualified".into()
    } else {
        parts.join(", ")
    }
}

/// Surface uncovered cross-basis / cross-denominator / CY-vs-FY value splits from
/// grounded ledger slots. Domain-agnostic: compares only disjoint intervals sharing
/// `(entity, metric, dim, unit-class)` across differing `basis`/`per`/`arm`/`cohort`
/// or same-year CY/FY windows.
fn basis_and_scope_splits(s: &State, a: &Analysis<'_>, page: &mut Page) {
    struct SlotRep<'a> {
        entity_name: String,
        slot: &'a crate::quantity::Slot,
        interval: units::Interval,
        exact: Option<BoxQ>,
        raw: &'a str,
        raw_norm: String,
        statement: &'a StatementId,
    }

    let mut groups: BTreeMap<(EntityId, String, units::Dim, bool, String), Vec<SlotRep<'_>>> =
        BTreeMap::new();
    for (slot, readings) in &a.index.slots {
        if slot.record.is_some() {
            continue;
        }
        let entity_name = s.display_entity_name(&slot.entity).to_owned();
        let met_key = name_key(&slot.metric);
        if name_key(&entity_name).len() < 2 || met_key.len() < 3 {
            continue;
        }
        let Some(r) = readings.first() else {
            continue;
        };
        let eff_unit = a.index.quotient.effective_unit(r.m);
        let dimless = is_dimensionless(&slot.dim);
        let is_ratio = dimless && ratio_class(eff_unit);
        let count_bucket = if dimless && !is_ratio {
            name_key(eff_unit)
        } else {
            String::new()
        };
        let raw_norm = text::normalize(r.m.raw.trim());
        if raw_norm.is_empty() {
            continue;
        }
        groups
            .entry((
                slot.entity.clone(),
                met_key,
                slot.dim.clone(),
                is_ratio,
                count_bucket,
            ))
            .or_default()
            .push(SlotRep {
                entity_name,
                slot,
                interval: r.value,
                exact: r.exact,
                raw: r.m.raw.as_str(),
                raw_norm,
                statement: &r.m.statement,
            });
    }

    struct SplitCandidate {
        partial_hit: bool,
        spread_bp: u64,
        key: String,
        line: String,
        covered: bool,
    }

    let mut picks: Vec<SplitCandidate> = Vec::new();
    for reps in groups.values() {
        if reps.len() < 2 {
            continue;
        }
        let mut best: Option<SplitCandidate> = None;
        for i in 0..reps.len() {
            for j in (i + 1)..reps.len() {
                let (x, y) = (&reps[i], &reps[j]);
                let disjoint = match (x.exact, y.exact) {
                    (Some(a), Some(b)) => matches!(a.meet(b), Ok(None)),
                    _ => !intervals_overlap(x.interval, y.interval),
                };
                if !disjoint {
                    continue;
                }
                let diff_scope = x.slot.basis != y.slot.basis
                    || x.slot.per != y.slot.per
                    || x.slot.arm != y.slot.arm
                    || x.slot.cohort != y.slot.cohort;
                let same_period = x.slot.period == y.slot.period;
                let cy_fy = same_year_cy_fy(&x.slot.period, &y.slot.period);
                let compat_period =
                    same_period || cy_fy || x.slot.period.is_empty() || y.slot.period.is_empty();
                let both_named_basis = compat_period
                    && !x.slot.basis.is_empty()
                    && !y.slot.basis.is_empty()
                    && x.slot.basis != y.slot.basis;
                if !((same_period && diff_scope) || cy_fy || both_named_basis) {
                    continue;
                }
                let has_x = page.draft.covers_raw(&x.raw_norm) || page.draft.cites(x.statement);
                let has_y = page.draft.covers_raw(&y.raw_norm) || page.draft.cites(y.statement);
                let covered = has_x && has_y;
                let partial_hit = has_x != has_y;
                let mx = (x.interval.lo + x.interval.hi) * 0.5;
                let my = (y.interval.lo + y.interval.hi) * 0.5;
                let denom = mx.abs().max(my.abs());
                let spread_bp = if denom > 0.0 {
                    (((mx - my).abs() / denom) * 10_000.0).min(1e12) as u64
                } else {
                    0
                };
                let line = format!(
                    "Basis/scope split — {} {}: {} ({}) [{}] vs {} ({}) [{}].",
                    x.entity_name,
                    x.slot.metric,
                    x.raw.trim(),
                    slot_qualifier(x.slot),
                    x.statement,
                    y.raw.trim(),
                    slot_qualifier(y.slot),
                    y.statement,
                );
                let cand = SplitCandidate {
                    partial_hit,
                    spread_bp,
                    key: format!(
                        "{} {}|{}|{}",
                        x.entity_name, x.slot.metric, x.statement, y.statement
                    ),
                    line,
                    covered,
                };
                // Choose each group's representative pair independently of the draft so
                // h7 monotonicity holds even when a group has 3+ distinct slots.
                let better = best
                    .as_ref()
                    .is_none_or(|b| (cand.spread_bp, &b.key) > (b.spread_bp, &cand.key));
                if better {
                    best = Some(cand);
                }
            }
        }
        if let Some(cand) = best {
            picks.push(cand);
        }
    }

    picks.sort_by(|a, b| {
        a.covered
            .cmp(&b.covered)
            .then_with(|| b.partial_hit.cmp(&a.partial_hit))
            .then_with(|| b.spread_bp.cmp(&a.spread_bp))
            .then_with(|| a.key.cmp(&b.key))
    });
    for cand in picks.into_iter().take(6) {
        let prio = if cand.partial_hit { 1 } else { 2 };
        page.add(DECISION, prio, cand.line, cand.covered);
    }
}

/// Surface uncovered single-origin copy floods from `a.slot_pressure` even when
/// no balance-law world contradiction exists.
fn copy_flood_lines(
    s: &State,
    a: &Analysis<'_>,
    who_says_it: &[Attribution],
    page: &mut Page,
    engaged: bool,
) {
    let existing: BTreeSet<&str> = who_says_it
        .iter()
        .map(|r| r.slot.rsplit_once(" [").map_or(r.slot.as_str(), |(n, _)| n))
        .collect();
    let acknowledges_single = has_any_phrase(
        &page.draft.words,
        &[
            "single origin",
            "one origin",
            "1 origin",
            "same origin",
            "shared origin",
            "copy flood",
            "not independent",
            "same source",
            "shared source",
            "single source",
            "same table",
            "reprinted",
            "duplicate source",
        ],
    );
    let mut emitted = 0usize;
    for sp in &a.slot_pressure {
        if emitted >= 4 || existing.contains(sp.slot.as_str()) {
            continue;
        }
        for group in &sp.values {
            let (docs, origins) = gates::origin_roots(group);
            if docs >= 2 && origins == 1 {
                let raw_val = group
                    .measurements
                    .first()
                    .and_then(|mid| s.measurements.get(mid))
                    .map(|m| m.raw.trim().to_owned())
                    .unwrap_or_else(|| amount(group.value));
                if engaged
                    && sp.values.len() < 2
                    && !page.draft.covers_raw(&raw_val)
                    && !group.statements.iter().any(|id| page.draft.cites(id))
                {
                    continue;
                }
                let cite = group
                    .statements
                    .first()
                    .map(|id| format!(" [{id}]"))
                    .unwrap_or_default();
                let line = format!(
                    "Copy flood — {} = {} appears in {} documents from only 1 origin{cite}.",
                    sp.slot, raw_val, docs
                );
                page.add(WHO, 1, line, acknowledges_single);
                emitted += 1;
                break;
            }
        }
    }
}

/// Surface uncovered Cost-0 gauge conflicts not already covered by `worlds`.
fn gauge_conflict_lines(a: &Analysis<'_>, worlds: &[Worlds], page: &mut Page) {
    let mut world_stmts: BTreeSet<&StatementId> = BTreeSet::new();
    for w in worlds {
        for suspect in &w.suspects {
            if let Suspect::Value { statements, .. } = suspect {
                world_stmts.extend(statements.iter());
            }
        }
    }
    let mut emitted = 0usize;
    for c in a.gauge.conflicts.iter().filter(|c| c.assumption_cost == 0) {
        if emitted >= 4 {
            break;
        }
        if !c.statements.is_empty() && c.statements.iter().all(|id| world_stmts.contains(id)) {
            continue;
        }
        let stated = amount(c.stated_exact);
        let implied = amount(c.implied_exact);
        let covered = page.draft.value(&stated) && page.draft.value(&implied);
        let label = c
            .quantities
            .first()
            .map_or("Gauge conflict", String::as_str);
        let cite = c
            .statements
            .first()
            .map(|id| format!(" [{id}]"))
            .unwrap_or_default();
        let line = format!(
            "Gauge conflict — {label}: stated {stated} vs implied {implied} ({}){cite}.",
            excerpt(&c.arithmetic, 100)
        );
        page.add(DECISION, 0, line, covered);
        emitted += 1;
    }
}

fn intervals_overlap(a: units::Interval, b: units::Interval) -> bool {
    let scale = a.lo.abs().max(a.hi.abs()).max(b.lo.abs()).max(b.hi.abs());
    let eps = 1e-12 * scale;
    a.lo <= b.hi + eps && b.lo <= a.hi + eps
}

fn canonical_anchor_interval(
    anchor: &conservation::CensusAnchor,
) -> Option<(units::Dim, units::Interval)> {
    let u = units::parse_unit(&anchor.unit).ok()?;
    if !u.scale.is_finite() || u.scale <= 0.0 {
        return None;
    }
    let lit = units::literal_interval(&anchor.raw, anchor.value)
        .or_else(|_| units::Interval::new(anchor.value, anchor.value))
        .ok()?;
    let lo = lit.lo * u.scale;
    let hi = lit.hi * u.scale;
    let iv = units::Interval::new(lo.min(hi), lo.max(hi)).ok()?;
    Some((u.dim, iv))
}

fn canonical_boxq_interval(slot: &str, bounds: BoxQ) -> Option<(units::Dim, units::Interval)> {
    let (_, unit) = slot.rsplit_once(" [")?;
    let unit = unit.strip_suffix(']')?;
    let u = units::parse_unit(unit).ok()?;
    if !u.scale.is_finite() || u.scale <= 0.0 {
        return None;
    }
    let lo = (bounds.lo.n as f64 / bounds.lo.d as f64) * u.scale;
    let hi = (bounds.hi.n as f64 / bounds.hi.d as f64) * u.scale;
    let iv = units::Interval::new(lo.min(hi), lo.max(hi)).ok()?;
    Some((u.dim, iv))
}

fn has_phrase(haystack_padded: &str, needle: &str) -> bool {
    let key = name_key(needle);
    !key.is_empty() && haystack_padded.contains(&format!(" {key} "))
}

fn has_any_phrase(haystack_padded: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| has_phrase(haystack_padded, n))
}

fn clause_has_non_assertive_context(clause: &str, sent_padded: &str, local_prefix: &str) -> bool {
    let lp_lower = local_prefix.to_ascii_lowercase();
    let lp_padded = format!(" {} ", name_key(local_prefix));
    let cl_lower = clause.to_ascii_lowercase();
    // Skip hypothetical/counterfactual sentences.
    if has_any_phrase(
        sent_padded,
        &[
            "what if",
            "suppose",
            "assuming",
            "hypothetical",
            "counterfactual",
            "would be",
            "would drop",
            "would fall",
            "would rise",
            "would reach",
            "would exceed",
            "would breach",
        ],
    ) {
        return true;
    }
    // Skip thresholds/inequalities/deltas immediately preceding the anchor.
    if lp_lower.contains(">=")
        || lp_lower.contains("<=")
        || lp_lower.contains('>')
        || lp_lower.contains('<')
        || lp_lower.contains('±')
        || lp_lower.ends_with('+')
        || lp_lower.ends_with('-')
        || lp_lower.ends_with('−')
        || cl_lower.contains(">=")
        || cl_lower.contains("<=")
    {
        return true;
    }
    has_any_phrase(
        &lp_padded,
        &[
            "by",
            "gap",
            "difference",
            "diff",
            "delta",
            "shortfall",
            "surplus",
            "variance",
            "spread",
            "increase",
            "increased",
            "decrease",
            "decreased",
            "higher",
            "lower",
            "more than",
            "less than",
            "up",
            "down",
            "gain",
            "loss",
            "swing",
            "shift",
            "change",
            "additional",
            "extra",
            "discrepancy",
            "overstate",
            "understate",
            "at least",
            "at most",
            "threshold",
            "floor",
            "ceiling",
            "cap",
            "limit",
            "minimum",
            "maximum",
            "min",
            "max",
            "exceed",
            "exceeds",
            "below",
            "above",
            "under",
            "over",
            "target",
            "breach",
            "trigger",
            "required",
            "requirement",
            "covenant",
            "buffer",
            "between",
            "versus",
            "vs",
            "compared to",
            "rather than",
            "instead of",
        ],
    )
}

fn is_tentative_basis(basis: &str) -> bool {
    let b = format!(" {} ", name_key(basis));
    has_any_phrase(
        &b,
        &[
            "forecast",
            "estimate",
            "estimated",
            "projected",
            "projection",
            "preliminary",
            "unaudited",
            "unverified",
            "target",
            "guidance",
            "budgeted",
            "provisional",
            "indicative",
            "planned",
        ],
    )
}

fn is_confirmed_basis(basis: &str) -> bool {
    let b = format!(" {} ", name_key(basis));
    has_any_phrase(
        &b,
        &[
            "audited",
            "confirmed",
            "actual",
            "verified",
            "finalized",
            "certified",
            "settled",
        ],
    ) && !is_tentative_basis(basis)
}

/// Treat the user's draft as an in-memory 9th document and check four strictly
/// tuple-bound defect classes against the vault ledger without writing to disk.
fn audit_draft(
    s: &State,
    a: &Analysis<'_>,
    worlds: &[Worlds],
    who_says_it: &[Attribution],
    draft_raw: &str,
) -> Vec<DraftFinding> {
    if draft_raw.trim().is_empty() {
        return Vec::new();
    }
    const MAX_FINDINGS: usize = 6;
    let mut findings = Vec::new();
    let mut seen: BTreeSet<(DraftFindingKind, String)> = BTreeSet::new();

    struct Entry<'a> {
        entity_name: String,
        metric: &'a str,
        period: &'a str,
        raw_period: Option<&'a str>,
        basis: &'a str,
        dim: units::Dim,
        interval: units::Interval,
        raw: &'a str,
        unit: &'a str,
        statement: StatementId,
    }

    let period_hit = |e: &Entry<'_>, entries: &[Entry<'_>], padded: &str| -> bool {
        if !e.period.is_empty() && has_phrase(padded, e.period) {
            return true;
        }
        if e.raw_period
            .is_some_and(|rp| !rp.is_empty() && has_phrase(padded, rp))
        {
            return true;
        }
        if e.period.len() >= 4
            && e.period.as_bytes()[..4].iter().all(u8::is_ascii_digit)
            && has_phrase(padded, &e.period[..4])
        {
            let year = &e.period[..4];
            let same_year: BTreeSet<&str> = entries
                .iter()
                .filter(|x| x.period.starts_with(year))
                .map(|x| x.period)
                .collect();
            if same_year.len() == 1 {
                return true;
            }
        }
        false
    };

    // Group typed vault readings by (EntityId, metric_key).
    let mut by_em: BTreeMap<(EntityId, String), Vec<Entry<'_>>> = BTreeMap::new();
    for (slot, readings) in &a.index.slots {
        let entity_name = s.display_entity_name(&slot.entity).to_owned();
        if name_key(&entity_name).len() < 2 || name_key(&slot.metric).len() < 3 {
            continue;
        }
        let key = (slot.entity.clone(), name_key(&slot.metric));
        let bucket = by_em.entry(key).or_default();
        for r in readings {
            bucket.push(Entry {
                entity_name: entity_name.clone(),
                metric: slot.metric.as_str(),
                period: slot.period.as_str(),
                raw_period: r.m.period_note.as_ref().map(|p| p.raw.as_str()),
                basis: slot.basis.as_str(),
                dim: slot.dim.clone(),
                interval: r.value,
                raw: r.m.raw.as_str(),
                unit: r.m.unit.as_str(),
                statement: r.m.statement.clone(),
            });
        }
    }

    // Collect viable world-derived canonical intervals per (subject_key, dim) so
    // quoting a derived alternative (e.g. 295 MWh) is never flagged as a draft error.
    let mut derived_by_subject: BTreeMap<(String, units::Dim), Vec<units::Interval>> =
        BTreeMap::new();
    for w in worlds {
        for repair in w.worlds.iter().filter(|r| r.excluded_by.is_none()) {
            for &(i, bounds) in &repair.implied {
                if let Suspect::Value { slot, .. } = &w.suspects[i]
                    && let Some((dim, iv)) = canonical_boxq_interval(slot, bounds)
                {
                    derived_by_subject
                        .entry((name_key(subject(slot)), dim))
                        .or_default()
                        .push(iv);
                }
            }
        }
    }

    // 1 & 2. Tuple-bound ValueConflict and PeriodShift via in-memory census().
    let anchors = conservation::census("draft", draft_raw);
    for anchor in &anchors {
        if findings.len() >= MAX_FINDINGS {
            break;
        }
        let Some((dim, anchor_iv)) = canonical_anchor_interval(anchor) else {
            continue;
        };
        let anchor_is_ratio = is_dimensionless(&dim) && ratio_class(&anchor.unit);
        let dim_compatible = |e: &Entry<'_>| {
            e.dim == dim && (!is_dimensionless(&dim) || ratio_class(e.unit) == anchor_is_ratio)
        };
        let clause = anchor.clause_text();
        let sent = anchor.sentence_text();
        let cl_padded = format!(" {} ", name_key(clause));
        let sent_padded = format!(" {} ", name_key(sent));
        let rel_start = anchor.start.saturating_sub(anchor.clause.0);
        let local_prefix = clause.get(..rel_start).unwrap_or_default();
        let prefix_tail = local_prefix
            .char_indices()
            .rev()
            .nth(36)
            .map_or(local_prefix, |(idx, _)| &local_prefix[idx..]);
        if clause_has_non_assertive_context(clause, &sent_padded, prefix_tail) {
            continue;
        }

        // Find all (entity, metric) groups bound in this clause (or sentence with entity in clause/sentence).
        let mut matched_groups: Vec<&Vec<Entry<'_>>> = Vec::new();
        for entries in by_em.values() {
            let Some(first) = entries.first() else {
                continue;
            };
            if !entries.iter().any(&dim_compatible) {
                continue;
            }
            let ent_in_sent = has_phrase(&sent_padded, &first.entity_name);
            let met_in_clause = has_phrase(&cl_padded, first.metric);
            let met_in_sent = met_in_clause || has_phrase(&sent_padded, first.metric);
            if ent_in_sent && met_in_sent {
                matched_groups.push(entries);
            }
        }
        if matched_groups.is_empty() {
            continue;
        }
        // Prefer groups whose metric appears directly in the anchor's own clause.
        let clause_groups: Vec<_> = matched_groups
            .iter()
            .copied()
            .filter(|entries| has_phrase(&cl_padded, entries[0].metric))
            .collect();
        let candidates = if !clause_groups.is_empty() {
            clause_groups
        } else {
            matched_groups
        };

        // If ANY candidate group's recorded/derived values match this anchor for a
        // compatible period, this number is grounded (not a value conflict).
        let mut any_exact_match = false;
        for entries in &candidates {
            let periods_in_clause: BTreeSet<&str> = entries
                .iter()
                .filter(|e| !e.period.is_empty() && period_hit(e, entries, &cl_padded))
                .map(|e| e.period)
                .collect();
            let periods_in_sent: BTreeSet<&str> = entries
                .iter()
                .filter(|e| !e.period.is_empty() && period_hit(e, entries, &sent_padded))
                .map(|e| e.period)
                .collect();
            let active_periods = if !periods_in_clause.is_empty() {
                periods_in_clause
            } else {
                periods_in_sent
            };
            let derived_hit = derived_by_subject
                .get(&(
                    name_key(&format!("{} {}", entries[0].entity_name, entries[0].metric)),
                    dim.clone(),
                ))
                .is_some_and(|ivs| ivs.iter().any(|&iv| intervals_overlap(anchor_iv, iv)));
            if derived_hit {
                any_exact_match = true;
                break;
            }
            let same_period_hit = entries.iter().any(|e| {
                dim_compatible(e)
                    && intervals_overlap(anchor_iv, e.interval)
                    && (active_periods.is_empty()
                        || e.period.is_empty()
                        || active_periods.contains(e.period))
            });
            if same_period_hit {
                any_exact_match = true;
                break;
            }
        }
        if any_exact_match {
            continue;
        }
        // Only emit when a single (entity, metric) tuple is unambiguously bound.
        if candidates.len() != 1 {
            continue;
        }
        let entries = candidates[0];
        let ent = &entries[0].entity_name;
        let met = entries[0].metric;
        let distinct_periods: BTreeSet<&str> = entries
            .iter()
            .filter(|e| dim_compatible(e) && !e.period.is_empty())
            .map(|e| e.period)
            .collect();
        let mentioned_periods: BTreeSet<&str> = entries
            .iter()
            .filter(|e| {
                dim_compatible(e) && !e.period.is_empty() && period_hit(e, entries, &cl_padded)
            })
            .map(|e| e.period)
            .collect();
        let mentioned_periods = if !mentioned_periods.is_empty() {
            mentioned_periods
        } else {
            entries
                .iter()
                .filter(|e| {
                    dim_compatible(e)
                        && !e.period.is_empty()
                        && period_hit(e, entries, &sent_padded)
                })
                .map(|e| e.period)
                .collect()
        };

        // Check PeriodShift: clause/sentence names exactly one vault period P_draft,
        // the value does not match P_draft, and it DOES match a different vault period P_other.
        if mentioned_periods.len() == 1 {
            let p_draft = *mentioned_periods.iter().next().unwrap_or(&"");
            if let Some(other) = entries.iter().find(|e| {
                dim_compatible(e)
                    && !e.period.is_empty()
                    && e.period != p_draft
                    && intervals_overlap(anchor_iv, e.interval)
            }) {
                let p_draft_vals: Vec<_> = entries
                    .iter()
                    .filter(|e| dim_compatible(e) && e.period == p_draft)
                    .map(|e| e.raw)
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect();
                let mut evidence: Vec<StatementId> = entries
                    .iter()
                    .filter(|e| {
                        dim_compatible(e) && (e.period == p_draft || e.period == other.period)
                    })
                    .map(|e| e.statement.clone())
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect();
                evidence.truncate(4);
                let slot_label = format!("{ent} {met} ({p_draft})");
                if seen.insert((DraftFindingKind::PeriodShift, slot_label.clone())) {
                    let cite = evidence
                        .first()
                        .map(|id| format!(" [{id}]"))
                        .unwrap_or_default();
                    findings.push(DraftFinding {
                        kind: DraftFindingKind::PeriodShift,
                        slot: slot_label.clone(),
                        detail: format!(
                            "Draft drift — {slot_label} states {} which belongs to {}, while {p_draft} records {}{cite}.",
                            anchor.raw.trim(),
                            other.period,
                            p_draft_vals.join(" / ")
                        ),
                        evidence,
                    });
                }
                continue;
            }
        }

        // Check ValueConflict: require either an unambiguous single mentioned period
        // (matching vault entries) or a single-period vault metric, and no match
        // against any other period of the same metric.
        let target_entries: Vec<&Entry<'_>> = if mentioned_periods.len() == 1 {
            let p = *mentioned_periods.iter().next().unwrap_or(&"");
            entries
                .iter()
                .filter(|e| dim_compatible(e) && e.period == p)
                .collect()
        } else if distinct_periods.len() <= 1 && has_phrase(&cl_padded, met) {
            entries.iter().filter(|e| dim_compatible(e)).collect()
        } else {
            Vec::new()
        };
        if target_entries.is_empty()
            || entries
                .iter()
                .any(|e| dim_compatible(e) && intervals_overlap(anchor_iv, e.interval))
        {
            continue;
        }
        // Require explicit binding token in clause so stray captions/footnotes don't fire.
        let binding_verb = has_any_phrase(
            &cl_padded,
            &[
                "is",
                "was",
                "were",
                "at",
                "of",
                "reported",
                "recorded",
                "stood",
                "totaled",
                "reached",
                "measured",
                "stated",
                "reads",
                "equals",
                "audited",
                "actual",
                "confirmed",
            ],
        ) || clause.contains('=')
            || clause.contains(':');
        if !binding_verb {
            continue;
        }
        let period_tag = target_entries
            .first()
            .map(|e| e.period)
            .filter(|p| !p.is_empty())
            .map(|p| format!(" ({p})"))
            .unwrap_or_default();
        let recorded: Vec<_> = target_entries
            .iter()
            .map(|e| e.raw)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let mut evidence: Vec<StatementId> = target_entries
            .iter()
            .map(|e| e.statement.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        evidence.truncate(4);
        let slot_label = format!("{ent} {met}{period_tag}");
        if seen.insert((DraftFindingKind::ValueConflict, slot_label.clone())) {
            let cite = evidence
                .first()
                .map(|id| format!(" [{id}]"))
                .unwrap_or_default();
            findings.push(DraftFinding {
                kind: DraftFindingKind::ValueConflict,
                slot: slot_label.clone(),
                detail: format!(
                    "Draft conflict — {slot_label} states {}, contradicting ledger {}{cite}.",
                    anchor.raw.trim(),
                    recorded.join(" / ")
                ),
                evidence,
            });
        }
    }

    // 3. Tuple-bound BasisUpgrade: draft promotes a tentative/forecast vault basis to audited/actual/confirmed.
    let draft_sentences = text::sentences(draft_raw);
    let draft_helper = Draft::new(Some(draft_raw));
    for entries in by_em.values() {
        if findings.len() >= MAX_FINDINGS {
            break;
        }
        let tentative: Vec<&Entry<'_>> = entries
            .iter()
            .filter(|e| {
                is_tentative_basis(e.basis)
                    && !entries.iter().any(|other| {
                        other.period == e.period
                            && other.dim == e.dim
                            && intervals_overlap(other.interval, e.interval)
                            && is_confirmed_basis(other.basis)
                    })
            })
            .collect();
        if tentative.is_empty() {
            continue;
        }
        let first = tentative[0];
        if !draft_helper.mentions(&first.entity_name) || !draft_helper.mentions(first.metric) {
            continue;
        }
        for sent in &draft_sentences {
            let sent_text = draft_raw
                .get(sent.start as usize..sent.end as usize)
                .unwrap_or_default();
            let sp = format!(" {} ", name_key(sent_text));
            if !has_phrase(&sp, &first.entity_name) || !has_phrase(&sp, first.metric) {
                continue;
            }
            if !has_any_phrase(
                &sp,
                &["audited", "confirmed", "actual", "verified", "finalized"],
            ) || has_any_phrase(
                &sp,
                &[
                    "unaudited",
                    "unconfirmed",
                    "unverified",
                    "not audited",
                    "not confirmed",
                    "not verified",
                    "forecast",
                    "estimate",
                    "estimated",
                    "projected",
                    "projection",
                    "preliminary",
                    "target",
                    "guidance",
                    "rather than",
                    "instead of",
                    "versus",
                    "vs",
                ],
            ) {
                continue;
            }
            let sent_draft = Draft::new(Some(sent_text));
            let hit = tentative.iter().copied().find(|e| {
                sent_draft.cites(&e.statement)
                    || sent_draft.value(e.raw.split_whitespace().next().unwrap_or(e.raw))
                    || (!e.unit.is_empty() && sent_draft.mentions(e.raw))
            });
            if let Some(e) = hit {
                let period_tag = if e.period.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", e.period)
                };
                let slot_label = format!("{} {}{period_tag}", e.entity_name, e.metric);
                if seen.insert((DraftFindingKind::BasisUpgrade, slot_label.clone())) {
                    findings.push(DraftFinding {
                        kind: DraftFindingKind::BasisUpgrade,
                        slot: slot_label.clone(),
                        detail: format!(
                            "Draft drift — {slot_label} promotes '{}' basis ({}) to confirmed/audited [{}].",
                            e.basis, e.raw, e.statement
                        ),
                        evidence: vec![e.statement.clone()],
                    });
                }
                break;
            }
        }
    }

    // 4. Tuple-bound ProvenanceLaundering: draft claims multi-source independence for a single-origin copy flood.
    // Check both contested attributions (`who_says_it`) and uncontested copy-flood slots (`a.slot_pressure`).
    let mut flood_candidates: Vec<(String, String, usize, Vec<StatementId>)> = Vec::new();
    for r in who_says_it {
        if !r.derived && r.documents >= 2 && r.origins == 1 {
            flood_candidates.push((
                r.slot.clone(),
                r.value.clone(),
                r.documents,
                r.statements.clone(),
            ));
        }
    }
    for sp in &a.slot_pressure {
        for group in &sp.values {
            let (docs, origins) = gates::origin_roots(group);
            if docs >= 2 && origins == 1 {
                let raw_val = group
                    .measurements
                    .first()
                    .and_then(|mid| s.measurements.get(mid))
                    .map(|m| m.raw.split_whitespace().next().unwrap_or(&m.raw).to_owned())
                    .unwrap_or_else(|| amount(group.value));
                flood_candidates.push((sp.slot.clone(), raw_val, docs, group.statements.clone()));
            }
        }
    }
    for (slot_label, val_str, docs, stmts) in flood_candidates {
        if findings.len() >= MAX_FINDINGS {
            break;
        }
        for sent in &draft_sentences {
            let sent_text = draft_raw
                .get(sent.start as usize..sent.end as usize)
                .unwrap_or_default();
            let sp = format!(" {} ", name_key(sent_text));
            let sent_draft = Draft::new(Some(sent_text));
            let bound = sent_draft.value(&val_str) || stmts.iter().any(|id| sent_draft.cites(id));
            if !bound {
                continue;
            }
            let claims_independence = has_any_phrase(
                &sp,
                &[
                    "independent sources",
                    "independently confirmed",
                    "independently corroborated",
                    "multiple independent",
                    "confirmed by multiple",
                    "corroborated by multiple",
                    "multiple sources confirm",
                    "several independent",
                    "separate independent",
                ],
            );
            let acknowledges_single = has_any_phrase(
                &sp,
                &[
                    "single origin",
                    "one origin",
                    "1 origin",
                    "same origin",
                    "not independent",
                    "copy flood",
                    "shared origin",
                ],
            );
            if claims_independence && !acknowledges_single {
                if seen.insert((DraftFindingKind::ProvenanceLaundering, slot_label.clone())) {
                    let cite = stmts
                        .first()
                        .map(|id| format!(" [{id}]"))
                        .unwrap_or_default();
                    findings.push(DraftFinding {
                        kind: DraftFindingKind::ProvenanceLaundering,
                        slot: slot_label.clone(),
                        detail: format!(
                            "Draft provenance — {slot_label} = {val_str} is cited as independent sources, but {docs} documents share 1 origin{cite}."
                        ),
                        evidence: stmts,
                    });
                }
                break;
            }
        }
    }

    findings
}

fn draft_engages_vault(s: &State, a: &Analysis<'_>, page: &Page, has_complement: bool) -> bool {
    if !has_complement || page.draft.raw.is_empty() {
        return false;
    }
    if page.covered > 0 {
        return true;
    }
    for (slot, readings) in &a.index.slots {
        let name = s.display_entity_name(&slot.entity);
        if name_key(name).len() >= 3 && page.draft.mentions(name) {
            return true;
        }
        for r in readings {
            if page.draft.cites(&r.m.statement) || page.draft.covers_raw(r.m.raw.trim()) {
                return true;
            }
        }
    }
    s.statements.keys().any(|id| page.draft.cites(id))
}

fn coupled_kernel_lines(
    s: &State,
    prog: &program::WorldProgram,
    world_stmts: &BTreeSet<StatementId>,
    page: &mut Page,
) {
    let Ok(report) = crate::kernel::bridge::solve_world(s, prog, "") else {
        return;
    };
    let mut emitted = 0usize;
    for comp in &report.components {
        if emitted >= 2 {
            break;
        }
        if comp.farkas.proof_verified
            && matches!(comp.farkas.status.as_str(), "repaired" | "irreparable")
        {
            let origins: Vec<&str> = comp
                .origin_mus
                .as_ref()
                .filter(|m| m.proof_verified)
                .map(|m| m.minimal_origins.iter().map(String::as_str).collect())
                .unwrap_or_default();
            let covered_by_worlds = !comp.farkas.farkas_dual.is_empty()
                && comp.farkas.farkas_dual.iter().all(|d| {
                    !d.origins.is_empty()
                        && d.origins
                            .iter()
                            .all(|o| world_stmts.iter().any(|id| id.as_str() == o))
                });
            if covered_by_worlds {
                continue;
            }
            let vars = comp
                .variables
                .iter()
                .take(3)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ");
            let orig_tag = if origins.is_empty() {
                String::new()
            } else {
                format!(" (minimal origins: {})", origins.join(", "))
            };
            let covered = !comp.variables.is_empty()
                && comp
                    .variables
                    .iter()
                    .take(2)
                    .all(|v| page.draft.mentions(subject(v)))
                && comp
                    .farkas
                    .l1_cost
                    .as_deref()
                    .is_some_and(|c| page.draft.covers_raw(c));
            let line = format!(
                "Coupled conflict — {} across {vars}{orig_tag}.",
                comp.farkas.status
            );
            page.add(DECISION, 1, line, covered);
            emitted += 1;
        } else if let Some(h1) = comp
            .sheaf_h1
            .as_ref()
            .filter(|h| h.proof_verified && h.obstruction.is_some())
        {
            let vars = comp
                .variables
                .iter()
                .take(3)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ");
            let obs = h1.obstruction.as_deref().unwrap_or("cycle mismatch");
            let covered = !comp.variables.is_empty()
                && comp
                    .variables
                    .iter()
                    .take(2)
                    .all(|v| page.draft.mentions(subject(v)))
                && page.draft.covers_raw(obs);
            let line = format!("Ratio-cycle obstruction — {vars}: holonomy {obs}.");
            page.add(DECISION, 1, line, covered);
            emitted += 1;
        }
    }
}

fn assemble(
    s: &State,
    a: &Analysis<'_>,
    req: VantageRequest<'_>,
    worlds: Vec<Worlds>,
    report: GatesReport,
    near: crate::near::NearSummary,
    expect: &crate::expect::ExpectReport,
) -> VantageReport {
    let mut page = Page::new(req);
    let checks: Vec<_> = worlds
        .iter()
        .map(|w| w.minimax_reading().map(|(i, _)| i))
        .collect();
    let next = next_checks(&worlds, !req.thresholds.is_empty());
    for (i, w) in worlds.iter().enumerate() {
        decisions(&mut page, i + 1, w, checks[i]);
        for (_, line, text) in next.iter().filter(|(first, ..)| *first == i) {
            let covered = page.draft.raw.contains(text);
            page.add(NEXT, 0, line.clone(), covered);
        }
    }
    let who_says_it = provenance(s, a, &worlds, &checks, &mut page);
    let engaged = draft_engages_vault(s, a, &page, req.complement.is_some());
    let draft_audit = req
        .complement
        .map(|raw| audit_draft(s, a, &worlds, &who_says_it, raw))
        .unwrap_or_default();
    for finding in &draft_audit {
        page.add(DECISION, 0, finding.detail.clone(), false);
    }
    gauge_conflict_lines(a, &worlds, &mut page);
    basis_and_scope_splits(s, a, &mut page);
    copy_flood_lines(s, a, &who_says_it, &mut page, engaged);
    // Lazy Tier-A exact parallax & WorldProgram tipping points (zero-JEPA, pure exact).
    // Only emit when conflicts or a draft exist (H9: clean balanced vaults add no tension)
    // and skip single-slot vaults without laws so H8 100-doc latency stays untouched.
    if (!worlds.is_empty() || req.complement.is_some())
        && (a.index.slots.len() >= 2 || !s.laws.is_empty())
    {
        let mut world_stmts: BTreeSet<StatementId> = BTreeSet::new();
        for w in &worlds {
            for suspect in &w.suspects {
                if let Suspect::Value { statements, .. } = suspect {
                    world_stmts.extend(statements.iter().cloned());
                }
            }
        }
        let prog = program::from_analysis(s, req.scope, a, &report);
        if engaged && worlds.is_empty() {
            coupled_kernel_lines(s, &prog, &world_stmts, &mut page);
        }
        let pred = predict::from_analysis(s, req.scope, a, &prog, false);
        let mut tier_a: Vec<_> = pred
            .tier_a
            .into_iter()
            .filter(|surp| {
                surp.energy.gap.n > 0
                    && surp.period == surp.other_period
                    && !world_stmts.contains(&surp.statement)
            })
            .collect();
        tier_a.sort_by(|x, y| {
            y.energy
                .parallax
                .cmp_checked(x.energy.parallax)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| x.statement.cmp(&y.statement))
        });
        for surp in tier_a.into_iter().take(3) {
            let obs = amount(surp.observed);
            let exp = amount(surp.predicted);
            let covered = (engaged || page.draft.cites(&surp.statement))
                && page.draft.covers_raw(&obs)
                && page.draft.covers_raw(&exp);
            let line = format!(
                "Parallax — {} ({}): observed {obs} vs exact predicted {exp} via {} [{}].",
                surp.measurement, surp.period, surp.channel, surp.statement
            );
            page.add(DECISION, 2, line, covered);
        }
        if (!engaged || !req.thresholds.is_empty())
            && let Ok(trace) = prog.run(program::Query::Base)
        {
            for tp in trace
                .tipping_points
                .iter()
                .filter(|tp| !tp.statements.iter().any(|id| world_stmts.contains(id)))
                .take(2)
            {
                let name = prog
                    .names
                    .get(&tp.variable)
                    .map_or("variable", String::as_str);
                let unit = prog
                    .trusted_assumptions
                    .cost_0
                    .iter()
                    .find(|l| l.var == tp.variable)
                    .map(|l| l.unit.as_str())
                    .unwrap_or("");
                if engaged && (unit.is_empty() || tp.statements.is_empty()) {
                    continue;
                }
                let unit_suffix = if unit.is_empty() || unit == "1" {
                    String::new()
                } else {
                    format!(" {unit}")
                };
                let cite = tp
                    .statements
                    .first()
                    .map(|id| format!(" [{id}]"))
                    .unwrap_or_default();
                let level = number(tp.level);
                let inc = number(tp.increment);
                let covered = page.draft.mentions(name) && page.draft.covers_raw(&level);
                let line = format!(
                    "Tipping point — {name} crosses constraint at {level}{unit_suffix} (delta {inc}{unit_suffix}){cite}."
                );
                page.add(NEXT, 3, line, covered);
            }
        }
    }
    gate_lines(s, req.scope, &mut page, &report, engaged);
    if !engaged {
        radar_lines(s, &mut page, &report.radar);
        if let Some(target) = &near.top_target {
            page.add(
                NEXT,
                5,
                format!(
                    "{} ({} unchecked laws.)",
                    target.prompt_hint, target.laws_unlocked
                ),
                false,
            );
        }
        for e in &expect.structural_silences {
            if matches!(
                e.outcome,
                crate::expect::Outcome::Denied | crate::expect::Outcome::NotExtracted
            ) {
                page.add(RADAR, 6, format!("{} — {}", e.about, e.detail), false);
            }
        }
    }
    for c in &expect.commitments {
        if c.expectation.outcome == crate::expect::Outcome::Broken {
            page.add(
                DECISION,
                2,
                format!("{} — {}", c.expectation.about, c.expectation.detail),
                false,
            );
        }
    }
    let mut result = VantageReport {
        near,
        expect: expect.summary(),
        worlds,
        gates: report.gates,
        condition_origins: report.condition_origins,
        radar: report.radar,
        who_says_it,
        draft_audit,
        sections: Vec::new(),
        tokens_used: 0,
        omitted_as_covered: 0,
        omitted_for_budget: 0,
        silent: false,
    };
    page.finish(&mut result, req.budget_tokens);
    result
}

/// Build one analysis, shared by repairs, provenance, gates and counters.
pub fn compute(
    s: &State,
    texts: &BTreeMap<SourceId, String>,
    req: VantageRequest<'_>,
) -> Result<VantageReport, String> {
    let a = gates::analysis(s, req.scope, texts)?;
    let worlds = worlds::from_analysis(s, &a, req.thresholds)?;
    let (report, precedents) = gates::with_precedents(s, req.scope, &a, texts);
    let near = crate::near::from_analysis(s, req.scope, &a, req.thresholds);
    let expect = crate::expect::from_analysis(s, &a, &worlds, &near, precedents)?;
    Ok(assemble(
        s,
        &a,
        req,
        worlds,
        report,
        near.summary(),
        &expect,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{extract, horizon, state, store::sha256_hex};
    use std::time::{Duration, Instant};

    #[test]
    fn h8_warm_page_on_one_hundred_documents() {
        let mut s = State::default();
        let mut texts = BTreeMap::new();
        for i in 0..100 {
            let id = format!("report{i}");
            let raw = if i == 0 { 71 } else { 133 };
            let line = format!(
                "In 2025 Alpha reported mass of {raw} kg for the current reference batch of steel in edition {i}."
            );
            let mut body = format!("{line}\nNotes pending.");
            let mut reply = format!(
                "C|1|asserted|unknown|{line}\nM|Alpha|mass|stock|2025|{raw} kg|none|none|none|mass"
            );
            if i == 0 {
                body.push_str("\nTransfer requires regulator consent.");
                reply.push_str("\nC|3|asserted|unknown|Transfer requires regulator consent.\nH|all|transfer|sale|if regulator consent");
            }
            let hash = sha256_hex(body.as_bytes());
            let src = Source {
                id: SourceId(id.clone()),
                origin: Origin::File,
                uri: format!("file:///{id}"),
                title: id.clone(),
                published: None,
                retrieved_at: Ts(1),
                raw_sha256: hash.clone(),
                text_sha256: hash,
                extractor: "fixture".into(),
                supersedes: None,
            };
            let (facts, bad) =
                extract::parse_lines(&reply, &text::sentences(&body), &src, &body, &id);
            assert!(bad.is_empty(), "{bad:?}");
            texts.insert(src.id.clone(), body);
            let mut events = vec![Event::Source(src)];
            events.extend(facts);
            state::apply(
                &mut s,
                &Batch {
                    v: LEDGER_VERSION,
                    id: BatchId(id),
                    at: Ts(1),
                    actor: Actor::Human,
                    events,
                },
            )
            .unwrap();
        }
        let thresholds = [Threshold::parse("mass >= 100 kg").unwrap()];
        let req = VantageRequest {
            thresholds: &thresholds,
            query: Some("Alpha"),
            ..Default::default()
        };
        let expected = compute(&s, &texts, req).unwrap();
        assert!(matches!(expected.worlds.as_slice(), [w] if w.complete && w.classes.len()==2));
        assert_eq!(expected.radar.flood, 99);
        assert_eq!(expected.radar.sentence_census.uncovered, 100);
        assert_eq!(expected.gates.len(), 1);
        let a = Analysis::new(&s, None, &texts).unwrap();
        // The normal suite exercises the same path. Measure the latency gate
        // in isolation so parallel workspace tests do not set the p95.
        let strict = std::env::var_os("ONTO_VANTAGE_BENCH").is_some();
        let rounds: usize = if strict { 40 } else { 1 };
        let mut samples: [Vec<Duration>; 5] = Default::default();
        for _ in 0..rounds {
            let start = Instant::now();
            let groups = horizon::group_values(&s, &a.index);
            samples[0].push(start.elapsed());
            assert_eq!(groups, a.slot_pressure);
            let start = Instant::now();
            let (gates, precedents) = gates::with_precedents(&s, None, &a, &texts);
            samples[1].push(start.elapsed());
            let start = Instant::now();
            let worlds = worlds::from_analysis(&s, &a, &thresholds).unwrap();
            samples[2].push(start.elapsed());
            let start = Instant::now();
            let near = crate::near::from_analysis(&s, None, &a, &thresholds);
            let expect = crate::expect::from_analysis(&s, &a, &worlds, &near, precedents).unwrap();
            let page = assemble(&s, &a, req, worlds, gates, near.summary(), &expect);
            let rendered = page.markdown();
            samples[3].push(start.elapsed());
            assert_eq!(page, expected);
            let start = Instant::now();
            let full = compute(&s, &texts, req).unwrap();
            let text = full.markdown();
            samples[4].push(start.elapsed());
            assert_eq!(text, rendered);
            assert_eq!(full, expected);
        }
        if strict {
            let p95 = samples.map(|mut v| {
                v.sort_unstable();
                v[(95 * rounds).div_ceil(100) - 1]
            });
            eprintln!(
                "H8 warm p95 N=100 ({rounds} runs), origins / gates / worlds / format / total: {p95:?}"
            );
            let [origins, gates, worlds, format, total] = p95;
            assert!(
                origins <= Duration::from_millis(15)
                    && gates <= Duration::from_millis(10)
                    && worlds <= Duration::from_millis(25)
                    && format <= Duration::from_millis(5)
                    && total < Duration::from_millis(250)
            );
        }
    }

    #[test]
    fn intervals_overlap_detects_sub_nanoscale_discrepancies() {
        // BLOCKER 4 counterexample A: 0.2 ug (2e-10 kg) vs 0.9 ug (9e-10 kg)
        let a = units::Interval::new(2e-10, 2e-10).unwrap();
        let b = units::Interval::new(9e-10, 9e-10).unwrap();
        assert!(!intervals_overlap(a, b));
        let zero = units::Interval::new(0.0, 0.0).unwrap();
        assert!(intervals_overlap(zero, zero));
    }
}
