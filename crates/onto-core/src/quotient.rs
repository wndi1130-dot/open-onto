//! Read-time comparison of names: which entities, metrics and denominators are the same quantity
//! written differently.
//!
//! Nothing here writes to the ledger or changes [`crate::state::canonical_entities`]. The key of a
//! name is a function of the name and the vault, so equality of keys is an equivalence relation and
//! chains such as "A = B = C but A ≠ C" cannot occur. An alias comes only from a verbatim
//! `Long Form (ABC)` in a cited source, and only while the vault gives `ABC` one meaning.
use crate::{
    causal, conservation, grounding,
    horizon::Definition,
    model::*,
    period::{self, Period},
    state::{canonical_entities, inactive},
    twins, units,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
};

// ───────────────────────── Names ─────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
struct Word {
    key: String,
    /// Written without a leading capital: `of`, `the`, `sales`.
    minor: bool,
}

/// Words of a name. What changes the meaning of a number or a grade stays with it: `C++`, `C#`,
/// `A-`, `<65`, `≥65`, `10%`, `-40`. A hyphen between letters and digits only joins
/// (`Vektor-G900`), unless the vault also writes the same token with a plus: next to `N+1`, the
/// hyphen of `N-1` is an operator.
fn words(name: &str, plus: &BTreeSet<String>) -> Vec<Word> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut left: Option<char> = None;
    for (i, c) in name.char_indices() {
        let before = left.replace(c);
        let after = &name[i + c.len_utf8()..];
        if c.is_alphanumeric() || matches!(c, '+' | '#') {
            cur.push(c);
            continue;
        }
        if c == '%' {
            let number = if cur.is_empty() {
                out.last_mut()
            } else {
                Some(&mut cur)
            };
            if let Some(n) = number.filter(|n| n.ends_with(|c: char| c.is_ascii_digit())) {
                n.push('%');
                continue;
            }
        }
        let arrow = matches!(before, Some('-' | '=' | '−'));
        if let Some(sign) = comparison(c, after).filter(|_| !arrow) {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            cur.push(sign);
            continue;
        }
        // The rest of `>= 65`.
        if matches!(c, '=' | ' ') && matches!(cur.as_str(), "<" | ">" | "≤" | "≥") {
            continue;
        }
        if matches!(c, '-' | '−') {
            let digits = after
                .find(|d: char| !d.is_ascii_digit())
                .unwrap_or(after.len());
            if cur.is_empty() || cur.ends_with(['<', '>', '≤', '≥']) {
                if digits > 0 && !before.is_some_and(char::is_alphanumeric) {
                    cur.push('-');
                }
                continue;
            }
            let grade = cur.len() <= 3
                && cur.chars().all(|c| c.is_ascii_uppercase())
                && !after.starts_with(char::is_alphanumeric);
            if grade
                || (digits > 0
                    && !plus.is_empty()
                    && plus.contains(&format!("{}+{}", cur.to_lowercase(), &after[..digits])))
            {
                cur.push('-');
                continue;
            }
        }
        if !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    if out.len() > 1 && out[0].eq_ignore_ascii_case("the") {
        out.remove(0);
    }
    out.into_iter()
        .map(|mut key| {
            let minor = key.starts_with(char::is_lowercase);
            if key.is_ascii() {
                key.make_ascii_lowercase();
            } else {
                key = key.to_lowercase();
            }
            Word { minor, key }
        })
        .collect()
}

/// The comparison that `c` opens, if a number follows. The arrow of `A -> B` compares nothing.
fn comparison(c: char, after: &str) -> Option<char> {
    if !matches!(c, '<' | '>' | '≤' | '≥' | '≦' | '≧') {
        return None;
    }
    let (or_equal, rest) = match after.strip_prefix('=') {
        Some(rest) => (true, rest),
        None => (false, after),
    };
    let rest = rest.trim_start();
    let rest = rest
        .strip_prefix(['+', '-', '−', '$', '€', '£', '¥', '₩'])
        .unwrap_or(rest);
    if !rest.starts_with(|d: char| d.is_ascii_digit()) {
        return None;
    }
    match (c, or_equal) {
        ('<', false) => Some('<'),
        ('>', false) => Some('>'),
        ('≤' | '≦', _) | ('<', true) => Some('≤'),
        ('≥' | '≧', _) | ('>', true) => Some('≥'),
        _ => None,
    }
}

/// Lower-case comparison key of one name on its own: `Vektor-G900` equals `Vektor G900`, while
/// `C++`, `C#` and `C`, `N-1` and `N+1`, or `<65` and `≥65` stay apart. There is no list of legal
/// suffixes.
pub fn name_key(name: &str) -> String {
    // Vocabulary keys dominate short labels. For plain ASCII words there
    // is no case-dependent grade, signed quantity or Unicode mapping to
    // remember. Keep the full tokenizer for every protected character.
    if let Some(key) = plain_key(name) {
        return key;
    }
    join(&words(name, &BTreeSet::new()))
}

fn plain_key(name: &str) -> Option<String> {
    if !name.is_ascii() || name.contains(['+', '#', '%', '<', '>', '-']) {
        return None;
    }
    let mut key = crate::horizon::normalized(name);
    if key.starts_with("the ") {
        key.drain(..4);
    }
    Some(key)
}

fn join(words: &[Word]) -> String {
    let mut out = String::with_capacity(words.iter().map(|w| w.key.len() + 1).sum());
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(&word.key);
    }
    out
}

/// Key of an acronym as its definition writes it, without a plural: `(JGBs)` defines `JGB`. Names
/// get no such treatment, because `EPS` is not a plural of `EP`.
fn acronym_key(raw: &str) -> String {
    let stem = raw
        .strip_suffix('s')
        .filter(|s| s.chars().all(char::is_uppercase))
        .unwrap_or(raw);
    stem.to_lowercase()
}

/// `Long Form (ABC)` as it stands in a text.
struct Alias {
    acronym: String,
    long: Range<usize>,
    bracket: Range<usize>,
}

/// Aliases that a text defines itself. Every capital of `ABC` has to open a word of the long form,
/// in order; only short lower-case words may be passed over, and the last word is never passed.
/// `sales (EEA)`, `Veridian (VRDN)` and `(restated)` define nothing.
fn aliases_in(text: &str) -> Vec<Alias> {
    let mut out = Vec::new();
    for (open, _) in text.match_indices('(') {
        let Some(len) = text[open..].find(')') else {
            break;
        };
        let raw = text[open + 1..open + len].trim();
        let capitals: Vec<char> = raw.chars().filter(|c| c.is_ascii_uppercase()).collect();
        if !(2..=8).contains(&raw.len())
            || !raw.bytes().all(|b| b.is_ascii_alphabetic())
            || capitals.len() < 2
        {
            continue;
        }
        if let Some(long) = long_form(&text[..open], &capitals) {
            out.push(Alias {
                acronym: acronym_key(raw),
                long,
                bracket: open..open + len + 1,
            });
        }
    }
    out
}

fn long_form(before: &str, capitals: &[char]) -> Option<Range<usize>> {
    const LONGEST_CONNECTOR: usize = 4;
    let mut left = capitals.iter().rev().peekable();
    let mut end = before.len();
    let mut last = None;
    while let Some(want) = left.peek() {
        let head = &before[..end];
        let stop = head.trim_end_matches(|c: char| !c.is_alphanumeric());
        // Only spaces, hyphens and `&` may stand between the words of one name.
        if !head[stop.len()..]
            .chars()
            .all(|c| matches!(c, ' ' | '\u{a0}' | '-' | '&'))
            || stop.is_empty()
        {
            return None;
        }
        let start = stop.rfind(|c: char| !c.is_alphanumeric()).map_or(0, |i| {
            i + stop[i..].chars().next().map_or(1, char::len_utf8)
        });
        let word = &stop[start..];
        let first = word.chars().next()?;
        if first.to_ascii_uppercase() == **want {
            left.next();
        } else if last.is_none() || !first.is_lowercase() || word.len() > LONGEST_CONNECTOR {
            return None;
        }
        let to = last.unwrap_or(stop.len());
        last = Some(to);
        end = start;
    }
    let long = end..last?;
    before[long.clone()]
        .contains([' ', '-', '\u{a0}'])
        .then_some(long)
}

// ───────────────────────── Ratio phrases ─────────────────────────

/// A ratio written as a phrase, taken apart: `gross debt as % of GDP` is gross debt over GDP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decomposed {
    pub numerator: String,
    pub denominator: String,
    /// Words of the phrase that say which part is meant (`Store` in `Store share of sales`).
    pub basis: Option<String>,
}

/// Verbs and particles of change next to [`twins::DIRECTIONS`]. "Rose by 0.5% of GDP" states a
/// change, and reading it as the level 0.5% would contradict a true "2.0% of GDP".
const CHANGE_WORDS: [&str; 41] = [
    "up",
    "down",
    "rise",
    "rises",
    "rising",
    "fall",
    "falls",
    "falling",
    "cut",
    "cuts",
    "grow",
    "grows",
    "growing",
    "gained",
    "added",
    "declined",
    "declines",
    "decline",
    "dropped",
    "drops",
    "drop",
    "climbed",
    "jumped",
    "slipped",
    "widened",
    "narrowed",
    "expanded",
    "shrank",
    "contracted",
    "change",
    "changed",
    "growth",
    "reduced",
    "reduction",
    "improved",
    "improving",
    "worsened",
    "lifted",
    "further",
    "higher",
    "lower",
];

/// Does the text say that something moved, rather than where it stands?
pub fn states_change(text: &str) -> bool {
    let low = text.to_lowercase();
    let words: BTreeSet<&str> = low.split(|c: char| !c.is_alphanumeric()).collect();
    CHANGE_WORDS.iter().any(|w| words.contains(w))
        || twins::DIRECTIONS
            .iter()
            .flat_map(|(a, b)| [a, b])
            .any(|w| words.contains(w) || (!w.is_ascii() && low.contains(w)))
}

/// Numerator and denominator candidates of a ratio phrase, before any veto.
enum Phrase {
    /// `X as a % of Y`
    Portion(String, String),
    /// `X share of Y`
    Share(String, String),
}

fn portion(metric: &str) -> Option<Phrase> {
    let words: Vec<&str> = metric.split_whitespace().collect();
    let low: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
    let is = |i: usize, set: &[&str]| low.get(i).is_some_and(|w| set.contains(&w.as_str()));
    let text = |r: Range<usize>| words.get(r).unwrap_or_default().join(" ");
    const UNITS: [&str; 6] = ["%", "percent", "percentage", "pct", "share", "fraction"];
    for i in 0..words.len() {
        if is(i, &["as"]) {
            let unit = i + 1 + usize::from(is(i + 1, &["a", "the"]));
            if is(unit, &UNITS) && is(unit + 1, &["of"]) && i > 0 && unit + 2 < words.len() {
                return Some(Phrase::Portion(text(0..i), text(unit + 2..words.len())));
            }
        }
        if is(i, &["share"]) && is(i + 1, &["of"]) && i + 2 < words.len() {
            return Some(Phrase::Share(text(0..i), text(i + 2..words.len())));
        }
    }
    None
}

// ───────────────────────── Quotient ─────────────────────────

/// First word of a long form, to the long forms that start with it and their acronyms.
type LongForms = BTreeMap<String, Vec<(Vec<Word>, String)>>;

/// Comparison classes of one vault.
#[derive(Debug, Clone, Default)]
pub struct Quotient {
    /// Rare, printed transaction references. Neither dates nor physical literals join documents.
    pub doc_identifiers: BTreeMap<String, BTreeSet<SourceId>>,
    units: BTreeMap<MeasurementId, String>,
    healed_basis: BTreeMap<MeasurementId, String>,
    unprinted: BTreeSet<MeasurementId>,
    printed_per: BTreeSet<MeasurementId>,
    entity: BTreeMap<EntityId, EntityId>,
    /// Long forms with the acronym that stands for them, longest first. An acronym with two
    /// meanings is not here, nor one whose meaning some document leaves open.
    acronyms: LongForms,
    /// Tokens such as `n+1` that occur in the vault's names.
    plus: BTreeSet<String>,
    /// Key of a name to the classes that carry it.
    named: BTreeMap<String, BTreeSet<EntityId>>,
}

/// Extract only whole reference tokens. Numbers, dates, labelled years and
/// numeric unit literals do not carry transaction identity.
pub fn printed_identifiers(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '-' | '_' | '#'))
        .map(|w| w.trim_matches(['-', '_']))
        .filter(|word| {
            if !(5..=96).contains(&word.len()) {
                return false;
            }
            let hash = word.starts_with('#');
            let raw = word.trim_start_matches('#');
            if raw.contains('#')
                || !raw.bytes().any(|b| b.is_ascii_alphabetic())
                || !hash && !raw.bytes().any(|b| b.is_ascii_digit())
            {
                return false;
            }
            if hash && (raw.len() < 4 || raw.bytes().any(|b| b.is_ascii_lowercase())) {
                return false;
            }
            if period::parse_stated(raw).is_some_and(|p| p.rest.is_empty())
                || units::parse_measure(raw).is_ok()
                || raw.get(..3).is_some_and(units::iso_currency)
                    && raw[3..].bytes().all(|b| b.is_ascii_digit())
            {
                return false;
            }
            true
        })
        .map(str::to_owned)
        .collect()
}

/// Acronyms that may be read as their long form throughout the vault.
///
/// One key has to serve the whole vault, or `GDP` in a document that spells it out would no longer
/// equal `GDP` in one that does not. So an acronym counts only if nobody can mean something else
/// by it: the vault gives it one meaning, and either two independent sources define it or every
/// document that uses it writes the long form as well.
fn acronyms(s: &State, plus: &BTreeSet<String>) -> LongForms {
    let roots = causal::canonical_sources(s);
    let quotes: Vec<&Evidence> = s
        .statements
        .values()
        .filter(|st| !inactive(s, &st.id))
        .flat_map(|st| &st.evidence)
        .filter(|e| e.stance == Stance::Supports)
        .collect();
    // Acronym, long form, words of the long form, sources that define it.
    type Meanings = BTreeMap<String, (Vec<Word>, BTreeSet<SourceId>)>;
    let mut meanings = BTreeMap::<String, Meanings>::new();
    let mut read = BTreeSet::new();
    for e in &quotes {
        if !e.quote.contains('(') || !read.insert((&e.source, e.quote.as_str())) {
            continue;
        }
        let source = roots.get(&e.source).unwrap_or(&e.source);
        for a in aliases_in(&e.quote) {
            let long = words(&e.quote[a.long], plus);
            meanings
                .entry(a.acronym)
                .or_default()
                .entry(join(&long))
                .or_insert_with(|| (long, BTreeSet::new()))
                .1
                .insert(source.clone());
        }
    }
    let mut out = Vec::new();
    let mut open = BTreeMap::<String, Vec<Word>>::new();
    for (acronym, m) in meanings {
        if m.len() != 1 {
            continue;
        }
        for (long, sources) in m.into_values() {
            if sources.len() >= 2 {
                out.push((long, acronym.clone()));
            } else {
                open.insert(acronym.clone(), long);
            }
        }
    }
    if !open.is_empty() {
        // A long form only needs checking in documents actually using
        // that abbreviation as a name. Keep the original source IDs here,
        // since a mirror must also spell out the abbreviation it uses.
        let mut needed = BTreeMap::<&SourceId, BTreeSet<&str>>::new();
        let mut unclear = BTreeSet::<String>::new();
        let mut used = std::collections::HashMap::<&str, Vec<&str>>::new();
        visit_names(s, |id, n| {
            let candidates = used.entry(n).or_insert_with(|| {
                let name = own_name(n);
                let normalized = plain_key(name).unwrap_or_else(|| join(&words(name, plus)));
                normalized
                    .split_whitespace()
                    .filter_map(|w| open.get_key_value(w).map(|(key, _)| key.as_str()))
                    .collect()
            });
            if candidates.is_empty() {
                return;
            }
            let Some(st) = s.statements.get(id).filter(|st| !inactive(s, &st.id)) else {
                return;
            };
            let mut cited = false;
            for e in st.evidence.iter().filter(|e| e.stance == Stance::Supports) {
                cited = true;
                needed
                    .entry(&e.source)
                    .or_default()
                    .extend(candidates.iter().copied());
            }
            if !cited {
                unclear.extend(candidates.iter().map(|k| (*k).to_owned()));
            }
        });
        let forms: BTreeMap<_, _> = open
            .iter()
            .map(|(key, long)| (key.as_str(), format!(" {} ", join(long))))
            .collect();
        let mut normalized = BTreeMap::new();
        for e in &quotes {
            let Some(pending) = needed.get_mut(&e.source).filter(|set| !set.is_empty()) else {
                continue;
            };
            let text = normalized.entry(e.quote.as_str()).or_insert_with(|| {
                let key = plain_key(&e.quote).unwrap_or_else(|| join(&words(&e.quote, plus)));
                format!(" {key} ")
            });
            pending.retain(|key| !text.contains(&forms[key]));
        }
        for key in needed.into_values().flatten() {
            unclear.insert(key.to_owned());
        }
        out.extend(
            open.into_iter()
                .filter(|(acronym, _)| !unclear.contains(acronym))
                .map(|(acronym, long)| (long, acronym)),
        );
    }
    out.sort_by(|a, b| (b.0.len(), join(&a.0), &a.1).cmp(&(a.0.len(), join(&b.0), &b.1)));
    let mut by_word = LongForms::new();
    for (long, acronym) in out {
        if let Some(first) = long.first().map(|w| w.key.clone()) {
            by_word.entry(first).or_default().push((long, acronym));
        }
    }
    by_word
}

/// Visit name occurrences without grouping the entire ledger. Only names
/// containing an unresolved acronym require looking up an active statement.
fn visit_names<'a>(s: &'a State, mut visit: impl FnMut(&'a StatementId, &'a str)) {
    let name = |id: &EntityId| s.entities.get(id).map(|e| e.name.as_str());
    for m in s.measurements.values() {
        let names = [name(&m.entity), Some(m.metric.as_str()), m.denominator()];
        for n in names.into_iter().flatten() {
            visit(&m.statement, n);
        }
    }
    for (statement, entity) in &s.mentions {
        if let Some(n) = name(entity) {
            visit(statement, n);
        }
    }
    for l in s.links.values() {
        for n in [name(&l.src), name(&l.dst)].into_iter().flatten() {
            visit(&l.statement, n);
        }
    }
    for st in s.statements.values() {
        for key in ["metric", "attribute", "per", "denominator"] {
            if let Some(n) = st.qualifiers.get(key) {
                visit(&st.id, n);
            }
        }
    }
}

/// `Bank of Japan (BoJ)` explains itself; the bracket adds no word to the name.
fn own_name(name: &str) -> &str {
    if !name.contains('(') {
        return name;
    }
    aliases_in(name)
        .pop()
        .filter(|a| name[a.bracket.end..].trim().is_empty())
        .map_or(name, |a| &name[..a.bracket.start])
}

/// What one record measures, in comparison terms.
#[derive(Debug, Clone)]
pub(crate) struct Home {
    pub entity: EntityId,
    pub metric: String,
    /// Stated basis, period qualifier (`baseline`) and the part named by a share phrase.
    pub basis: String,
    pub definition: Definition,
    /// The denominator as the source writes it. Keys may shorten names to acronyms; a writer should not
    /// be asked to.
    pub shown_per: String,
    /// Only a decomposed ratio needs a different label when a packet
    /// asks for the original wording of this metric.
    pub numerator: Option<String>,
}

// A clause can be parsed once across observers. Which phrase it licenses
// still depends on the individual measurement's metric and denominator.
#[derive(Default)]
pub(crate) struct PhraseCache<'a> {
    clauses: BTreeMap<(&'a str, &'a str), Vec<&'a str>>,
    allowed: BTreeMap<&'a str, bool>,
    names: BTreeMap<&'a str, Vec<Word>>,
}

impl Quotient {
    pub fn from_state(s: &State) -> Self {
        Self::with_texts(s, &BTreeMap::new())
    }

    pub fn with_texts(s: &State, texts: &BTreeMap<SourceId, String>) -> Self {
        // The naming rules never consult a resolved unit or a table header.
        let (names, evidence) = conservation::together(
            s.entities.len() >= 512 && s.measurements.len() >= 512,
            || Self::names(s),
            || Self::evidence(s, texts),
        );
        Self {
            doc_identifiers: evidence.doc_identifiers,
            units: evidence.units,
            healed_basis: evidence.healed_basis,
            unprinted: evidence.unprinted,
            printed_per: evidence.printed_per,
            ..names
        }
    }

    fn header_basis(body: &str) -> Option<String> {
        let mut found: Option<String> = None;
        for line in body.lines().take(12) {
            for seg in line.split('|') {
                let s = seg.trim();
                let low = s.to_ascii_lowercase();
                let Some(rest) = low.strip_prefix("basis:") else {
                    continue;
                };
                let offset = s.len() - rest.len();
                let raw = s[offset..].split(';').next().unwrap_or("").trim();
                if raw.is_empty()
                    || raw.chars().any(|c| c.is_ascii_digit())
                    || raw.split_whitespace().count() > 6
                {
                    continue;
                }
                let norm = crate::facet::basis(raw, "");
                if norm.is_empty() || matches!(norm.as_str(), "none" | "unknown" | "n a") {
                    continue;
                }
                if let Some(prev) = &found {
                    if prev != &norm {
                        return None;
                    }
                } else {
                    found = Some(norm);
                }
            }
        }
        found
    }

    fn evidence(s: &State, texts: &BTreeMap<SourceId, String>) -> Self {
        let mut out = Self::default();
        let mut mass = units::MassContext::default();
        let mut local = BTreeMap::<SourceId, units::MassContext>::new();
        let needs_mass = s.measurements.values().any(|m| m.unit == "MT");
        let mut identifiers = BTreeMap::new();
        let mut document = BTreeMap::new();
        let mut normalized = BTreeMap::new();
        let mut contexts = BTreeMap::new();
        let mut doc_basis = BTreeMap::<SourceId, String>::new();
        for (id, body) in texts {
            if s.sources
                .get(id)
                .is_some_and(|src| src.origin.can_be_evidence())
                && let Some(hb) = Self::header_basis(body)
            {
                doc_basis.insert(id.clone(), hb);
            }
        }
        let documents = texts.iter().filter(|(id, _)| s.sources.contains_key(*id));
        let quotations = s
            .statements
            .values()
            .filter(|st| !inactive(s, &st.id))
            .flat_map(|st| &st.evidence)
            .filter(|e| e.stance == Stance::Supports && !texts.contains_key(&e.source))
            .map(|e| (&e.source, &e.quote));
        for (id, body) in documents.chain(quotations) {
            if s.sources
                .get(id)
                .is_some_and(|src| !src.origin.can_be_evidence())
            {
                continue;
            }
            if needs_mass {
                mass.observe(body);
                local.entry(id.clone()).or_default().observe(body);
            }
            let (first, keys) = identifiers
                .entry(body.as_str())
                .or_insert_with(|| (id, printed_identifiers(body)));
            if texts.contains_key(id) {
                document.insert(id, *first);
            }
            for key in keys.iter() {
                out.doc_identifiers
                    .entry(key.clone())
                    .or_default()
                    .insert(id.clone());
            }
        }
        out.doc_identifiers
            .retain(|_, docs| (2..=5).contains(&docs.len()));
        for m in s.measurements.values() {
            let Some(st) = s.statements.get(&m.statement) else {
                continue;
            };
            let mut unit = m.unit.as_str();
            let has_header_or_q_basis = st.qualifiers.contains_key("basis")
                || st
                    .evidence
                    .iter()
                    .any(|ev| ev.stance == Stance::Supports && doc_basis.contains_key(&ev.source));
            if m.basis.is_none()
                && !has_header_or_q_basis
                && m.denominator().is_none()
                && !matches!(unit, "1" | "MT")
            {
                continue;
            }
            let support = || {
                st.evidence
                    .iter()
                    .filter(|ev| ev.stance == Stance::Supports)
            };
            for ev in support() {
                if unit == "1"
                    && let Some(code) = grounding::currency(
                        texts.get(&ev.source).map_or("", String::as_str),
                        ev,
                        &m.raw,
                        &m.metric,
                    )
                {
                    unit = code;
                }
                if unit == "MT"
                    && let Some(doc) = local.get(&ev.source)
                {
                    unit = doc.resolve_in(&mass, unit);
                }
            }
            if unit == "1"
                && let Some(q_cur) = st.qualifiers.get("currency")
            {
                let cur = q_cur.trim();
                let raw_t = m.raw.trim();
                if !cur.is_empty()
                    && !raw_t.is_empty()
                    && units::currency_shape(cur)
                    && support().any(|ev| {
                        let pre = format!("{cur} {raw_t}");
                        let post = format!("{raw_t} {cur}");
                        crate::extract::contains_bounded_literal(&ev.quote, &pre)
                            || crate::extract::contains_bounded_literal(&ev.quote, &post)
                    })
                {
                    unit = cur;
                }
            }
            if unit != m.unit {
                out.units.insert(m.id.clone(), unit.to_owned());
            }
            let per = m.denominator().filter(|p| !name_key(p).is_empty());
            let basis = m.basis.as_ref().map(|b| crate::facet::basis(b, unit));
            let is_range_clause = |b: &str| {
                (b.split_whitespace().any(|w| w == "through")
                    && b.chars().any(|c| c.is_ascii_digit()))
                    || b.starts_with("reconciled across")
            };
            let basis_is_range_clause = basis.as_deref().is_some_and(is_range_clause);
            if per.is_none() && basis.is_none() && !has_header_or_q_basis {
                continue;
            }
            // Most bases are in the quote itself. Header and column walks
            // can only add tokens; avoid them once both predicates are true.
            let mut passages: Vec<_> = support().map(|ev| ev.quote.as_str()).collect();
            let mut per_ok = per.is_some_and(|p| {
                crate::facet::printed_cached(p, passages.iter().copied(), &mut normalized)
            });
            let mut basis_ok = !basis_is_range_clause
                && basis.as_ref().is_none_or(|b| {
                    crate::facet::printed_cached(b, passages.iter().copied(), &mut normalized)
                });
            let is_protected_basis = |b: &str| -> bool {
                !crate::facet::reality(b).is_empty()
                    || b.split_whitespace().any(|w| {
                        matches!(
                            w,
                            "fcst"
                                | "est"
                                | "proj"
                                | "adj"
                                | "adjusted"
                                | "gaap"
                                | "ifrs"
                                | "non"
                                | "actual"
                                | "actuals"
                                | "act"
                                | "unaudited"
                                | "restated"
                        )
                    })
            };
            let need_local_q_walk =
                (basis.is_none() || basis_is_range_clause) && st.qualifiers.contains_key("basis");
            if !basis_ok || need_local_q_walk || (per.is_some() && !per_ok) {
                let quoted = passages.len();
                for ev in support() {
                    if let Some(body) = texts.get(&ev.source) {
                        // Share header walks only across byte-identical documents.
                        let doc = document.get(&ev.source).copied().unwrap_or(&ev.source);
                        let key = (doc, ev.span, ev.quote.as_str(), m.raw.as_str());
                        let extra = contexts
                            .entry(key)
                            .or_insert_with(|| grounding::context(body, ev, &m.raw));
                        passages.extend(extra.iter().copied());
                    }
                }
                if passages.len() > quoted {
                    per_ok = per_ok
                        || per.is_some_and(|p| {
                            crate::facet::printed_cached(
                                p,
                                passages.iter().copied(),
                                &mut normalized,
                            )
                        });
                    basis_ok = basis_ok
                        || (!basis_is_range_clause
                            && basis.as_ref().is_some_and(|b| {
                                crate::facet::printed_cached(
                                    b,
                                    passages.iter().copied(),
                                    &mut normalized,
                                )
                            }));
                }
            }
            // Heal missing, range-clause, or unprinted synthetic meta-bases (e.g. "derived"),
            // while NEVER overwriting explicit accounting/reality bases (e.g. "Fcst" under "Actual")
            // and NEVER performing whole-document bleed outside quote/local context/header.
            let healable_basis = has_header_or_q_basis
                && (basis.is_none()
                    || basis_is_range_clause
                    || (!basis_ok && basis.as_deref().is_some_and(|b| !is_protected_basis(b))));
            if healable_basis {
                let mut candidate: Option<String> = None;
                if let Some(raw_q) = st.qualifiers.get("basis") {
                    let q_norm = crate::facet::basis(raw_q, unit);
                    if !q_norm.is_empty()
                        && !matches!(q_norm.as_str(), "none" | "unknown" | "n a")
                        && !q_norm.contains(';')
                        && !is_range_clause(&q_norm)
                        && crate::facet::printed_cached(
                            &q_norm,
                            passages.iter().copied(),
                            &mut normalized,
                        )
                    {
                        candidate = Some(q_norm);
                    }
                }
                if candidate.is_none() {
                    let mut uniq = BTreeSet::new();
                    let mut all_have = false;
                    let mut any_missing = false;
                    for ev in support() {
                        if let Some(hb) = doc_basis.get(&ev.source) {
                            uniq.insert(hb.clone());
                            all_have = true;
                        } else {
                            any_missing = true;
                        }
                    }
                    if all_have && !any_missing && uniq.len() == 1 {
                        candidate = uniq.into_iter().next();
                    }
                }
                if let Some(healed) = candidate {
                    out.healed_basis.insert(m.id.clone(), healed);
                    basis_ok = true;
                }
            }
            if per_ok {
                out.printed_per.insert(m.id.clone());
            }
            if !basis_ok {
                out.unprinted.insert(m.id.clone());
            }
        }
        out
    }

    fn names(s: &State) -> Self {
        let mut out = Self::default();
        let names = s.entities.values().map(|e| e.name.as_str()).chain(
            s.measurements
                .values()
                .flat_map(|m| [Some(m.metric.as_str()), m.denominator()])
                .flatten(),
        );
        for name in names.filter(|n| n.contains('+')) {
            out.plus.extend(
                words(name, &BTreeSet::new())
                    .into_iter()
                    .map(|w| w.key)
                    .filter(|k| {
                        k.split_once('+').is_some_and(|(a, b)| {
                            !a.is_empty() && b.starts_with(|c: char| c.is_ascii_digit())
                        })
                    }),
            );
        }
        out.acronyms = acronyms(s, &out.plus);
        out.join_entities(s);
        out
    }

    pub fn effective_unit<'a>(&'a self, m: &'a Measurement) -> &'a str {
        self.units.get(&m.id).map_or(&m.unit, String::as_str)
    }

    pub fn denominator_printed(&self, m: &Measurement) -> bool {
        self.printed_per.contains(&m.id)
    }

    pub fn basis_printed(&self, m: &Measurement) -> bool {
        !self.unprinted.contains(&m.id)
    }

    /// Join entities with equal keys, then give up every class that the vault itself objects to.
    fn join_entities(&mut self, s: &State) {
        // State keys are in canonical ID order. Union by the smaller index
        // therefore elects the same representative without cloning IDs on
        // every root lookup. Explicit SameAs roots survive a later veto.
        let entities: Vec<_> = s.entities.values().collect();
        let n = entities.len();
        let position: std::collections::HashMap<_, _> = entities
            .iter()
            .enumerate()
            .map(|(i, e)| (&e.id, i))
            .collect();
        let roots: Vec<usize> = if s.identities.is_empty() {
            (0..n).collect()
        } else {
            let canonical = canonical_entities(s).0;
            entities
                .iter()
                .enumerate()
                .map(|(i, e)| {
                    canonical
                        .get(&e.id)
                        .and_then(|root| position.get(root))
                        .copied()
                        .unwrap_or(i)
                })
                .collect()
        };
        fn top(parent: &mut [usize], mut i: usize) -> usize {
            while parent[i] != i {
                parent[i] = parent[parent[i]];
                i = parent[i];
            }
            i
        }
        let mut keys = std::collections::HashMap::new();
        for e in &entities {
            keys.entry(e.name.as_str())
                .or_insert_with(|| self.key(&e.name));
        }
        let mut first = std::collections::HashMap::<&str, usize>::new();
        let mut parent = roots.clone();
        for (i, e) in entities.iter().enumerate() {
            let key = keys[e.name.as_str()].as_str();
            if !key.is_empty() {
                let a = top(&mut parent, i);
                let b = top(&mut parent, *first.entry(key).or_insert(i));
                parent[a.max(b)] = a.min(b);
            }
        }
        let groups: Vec<_> = (0..n).map(|i| top(&mut parent, i)).collect();
        let mut sizes = vec![0; n];
        for &group in &groups {
            sizes[group] += 1;
        }
        let mut vetoed = vec![false; n];
        let mut kinds = BTreeMap::<usize, String>::new();
        let mut ext_ids = BTreeMap::<(usize, String), String>::new();
        let mut contexts = BTreeMap::<usize, Vec<BTreeSet<String>>>::new();
        let ctx_tokens = |raw: &str| -> BTreeSet<String> {
            const STOP: &[&str] = &["the", "and", "for", "with", "from", "that", "this", "into"];
            raw.split(|c: char| !c.is_alphanumeric())
                .map(str::to_lowercase)
                .filter(|w| {
                    let min_len = if w.is_ascii() { 3 } else { 2 };
                    w.chars().count() >= min_len && !STOP.contains(&w.as_str())
                })
                .collect()
        };
        for (e, &group) in entities.iter().zip(&groups) {
            if sizes[group] < 2 || vetoed[group] {
                continue;
            }
            let kind = e.kind.trim().to_lowercase();
            if !matches!(kind.as_str(), "" | "unknown") {
                if kinds.get(&group).is_some_and(|other| other != &kind) {
                    vetoed[group] = true;
                    continue;
                }
                kinds.insert(group, kind);
            }
            for (k, v) in &e.external_ids {
                let norm = v.trim().to_lowercase();
                if !norm.is_empty() {
                    let key = (group, k.trim().to_lowercase());
                    if ext_ids.get(&key).is_some_and(|other| other != &norm) {
                        vetoed[group] = true;
                        break;
                    }
                    ext_ids.insert(key, norm);
                }
            }
            // Every pair of non-empty glosses needs a shared content word.
            if let Some(ctx) = e.context.as_deref() {
                let tokens = ctx_tokens(ctx);
                if !tokens.is_empty() {
                    let previous = contexts.entry(group).or_default();
                    if previous.iter().any(|old| old.is_disjoint(&tokens)) {
                        vetoed[group] = true;
                    } else if !previous.contains(&tokens) {
                        previous.push(tokens);
                    }
                }
            }
        }
        for l in s.links.values() {
            if matches!(
                l.family,
                LinkFamily::PartOf | LinkFamily::IsA | LinkFamily::Contrasts
            ) && let (Some(&a), Some(&b)) = (position.get(&l.src), position.get(&l.dst))
                && roots[a] != roots[b]
                && groups[a] == groups[b]
            {
                vetoed[groups[a]] = true;
            }
        }
        let mut relation = BTreeMap::new();
        for i in s.identities.values() {
            let (Some(&a), Some(&b)) = (position.get(&i.a), position.get(&i.b)) else {
                continue;
            };
            let entry = relation
                .entry((a.min(b), a.max(b)))
                .or_insert((false, i.relation));
            entry.0 |= i.relation == IdentityRelation::DistinctFrom;
            entry.1 = i.relation;
        }
        for ((a, b), (parted, last)) in relation {
            if parted && last != IdentityRelation::Withdrawn && groups[a] == groups[b] {
                vetoed[groups[a]] = true;
            }
        }
        self.entity = entities
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let group = groups[i];
                let rep = &entities[if vetoed[group] { roots[i] } else { group }].id;
                let key = &keys[e.name.as_str()];
                if !key.is_empty() {
                    self.named
                        .entry(key.clone())
                        .or_default()
                        .insert(rep.clone());
                }
                (e.id.clone(), rep.clone())
            })
            .collect();
    }

    /// The entity whose slots hold the numbers of `id`.
    pub fn entity<'a>(&'a self, id: &'a EntityId) -> &'a EntityId {
        self.entity.get(id).unwrap_or(id)
    }

    /// Words of a name, with every long form that has an acronym replaced by it.
    fn shortened(&self, name: &str) -> Vec<Word> {
        let all = words(own_name(name), &self.plus);
        let mut out = Vec::with_capacity(all.len());
        let mut i = 0;
        while i < all.len() {
            let mut starts = self.acronyms.get(&all[i].key).into_iter().flatten();
            let known = starts.find(|(long, _)| {
                all.get(i..i + long.len())
                    .is_some_and(|w| w.iter().zip(long).all(|(a, b)| a.key == b.key))
            });
            match known {
                Some((long, acronym)) => {
                    // A proper name, never an edge word.
                    out.push(Word {
                        key: acronym.clone(),
                        minor: false,
                    });
                    i += long.len();
                }
                None => {
                    out.push(all[i].clone());
                    i += 1;
                }
            }
        }
        out
    }

    /// Comparison key of an entity, metric or denominator name.
    pub fn key(&self, name: &str) -> String {
        if !name.contains('(')
            && let Some(key) = plain_key(name)
            && (self.acronyms.is_empty()
                || !key.split(' ').any(|word| self.acronyms.contains_key(word)))
        {
            return key;
        }
        join(&self.shortened(name))
    }

    /// Take a ratio phrase apart. `clause` is the clause of the number: it may hold no second
    /// number and no word of change. `per` is the denominator the record states, if any.
    pub fn decompose(
        &self,
        metric_raw: &str,
        per: Option<&str>,
        clause: &str,
    ) -> Option<Decomposed> {
        if units::extract_measures_spanned(clause).len() > 1 || states_change(clause) {
            return None;
        }
        self.ratio_phrase(metric_raw, per)
    }

    fn ratio_phrase(&self, metric_raw: &str, per: Option<&str>) -> Option<Decomposed> {
        if states_change(metric_raw) {
            return None;
        }
        let metric = metric_raw.replace('_', " ");
        let agrees = |y: &str| per.is_none_or(|p| self.key(p) == self.key(y));
        // A denominator that is an entity's own name would be read as that whole's population.
        let entity = |y: &str| self.named.contains_key(&self.key(y));
        let guarded = |y: &str| {
            if entity(y) {
                format!("total {y}")
            } else {
                y.to_owned()
            }
        };
        match portion(&metric) {
            Some(Phrase::Portion(x, y)) => {
                return agrees(&y).then(|| Decomposed {
                    denominator: guarded(&y),
                    numerator: x,
                    basis: None,
                });
            }
            // The distinct `total Y` keeps the ratio from dividing Y by itself.
            Some(Phrase::Share(x, y)) => {
                return (agrees(&y) && !entity(&y)).then(|| Decomposed {
                    denominator: format!("total {y}"),
                    numerator: y,
                    basis: (!x.is_empty()).then_some(x),
                });
            }
            None => {}
        }
        per?;
        let trimmed = metric.trim();
        let body = trimmed
            .len()
            .checked_sub("ratio".len())
            .filter(|i| {
                trimmed
                    .get(*i..)
                    .is_some_and(|t| t.eq_ignore_ascii_case("ratio"))
            })
            .map_or(trimmed, |i| trimmed[..i].trim_end());
        let low = body.to_ascii_lowercase();
        [" to ", "-to-", "/"]
            .iter()
            .flat_map(|sep| low.match_indices(sep))
            .map(|(i, sep)| (body[..i].trim(), body[i + sep.len()..].trim()))
            .find(|(x, y)| !x.is_empty() && !y.is_empty() && agrees(y))
            .map(|(x, y)| Decomposed {
                numerator: x.to_owned(),
                denominator: guarded(y),
                basis: None,
            })
    }

    /// `Nominal GDP of Japan | nominal GDP` measures Japan, if the vault knows Japan.
    fn rehomed<'a>(
        &self,
        s: &'a State,
        own: &EntityId,
        metric: &str,
        cache: &mut PhraseCache<'a>,
    ) -> Option<EntityId> {
        let name = &s.entities.get(own)?.name;
        let all = cache
            .names
            .entry(name)
            .or_insert_with(|| self.shortened(name));
        let wanted: Vec<&str> = metric.split(' ').collect();
        let at = all
            .windows(wanted.len())
            .position(|w| w.iter().map(|w| w.key.as_str()).eq(wanted.iter().copied()))?;
        let core = |part: &[Word]| -> String {
            let from = part.iter().position(|w| !w.minor);
            let to = part.iter().rposition(|w| !w.minor);
            match (from, to) {
                (Some(a), Some(b)) => join(&part[a..=b]),
                _ => String::new(),
            }
        };
        let (before, after) = (core(&all[..at]), core(&all[at + wanted.len()..]));
        let rest = match (before.is_empty(), after.is_empty()) {
            (false, true) => before,
            (true, false) => after,
            _ => return None,
        };
        let mut hits = self.named.get(&rest)?.iter();
        let hit = hits.next()?;
        hits.next().is_none().then(|| hit.clone())
    }

    pub(crate) fn home<'a>(
        &self,
        s: &'a State,
        m: &'a Measurement,
        info: &PeriodInfo,
        cache: &mut PhraseCache<'a>,
    ) -> Home {
        let mut definition = Definition::of(m);
        if let Some(st) = s.statements.get(&m.statement) {
            let coord = |key: &str| {
                st.qualifiers
                    .get(key)
                    .map(|v| name_key(v))
                    .filter(|x| !matches!(x.as_str(), "unknown" | "none" | "n a"))
                    .unwrap_or_default()
            };
            definition.arm = coord("arm");
            definition.cohort = coord("cohort");
        }
        let per = m.denominator().map(|p| clean_denominator(p, info.period));
        let mut numerator = None;
        let mut basis: Vec<String> = self
            .healed_basis
            .get(&m.id)
            .cloned()
            .into_iter()
            .chain(
                self.healed_basis
                    .contains_key(&m.id)
                    .then_some(())
                    .map_or_else(
                        || {
                            m.basis
                                .iter()
                                .map(|b| crate::facet::basis(b, self.effective_unit(m)))
                                .collect::<Vec<_>>()
                        },
                        |()| Vec::new(),
                    ),
            )
            .collect();
        let level = matches!(m.kind, QuantityKind::Intensive { .. })
            && units::parse_unit(self.effective_unit(m))
                .is_ok_and(|u| u.dim == units::Dim::default());
        let mut shown_per = if level && let Some(d) = self.phrase(s, m, per.as_deref(), cache) {
            numerator = Some(d.numerator);
            basis.extend(d.basis.map(|b| name_key(&b)));
            d.denominator
        } else {
            per.unwrap_or_default()
        };
        // A base period keeps its own key: `FY2023` is a date, not a metric called "fy2023".
        if let Some(period) = base_period(&shown_per) {
            shown_per = period.key();
            definition.per.clone_from(&shown_per);
        } else {
            definition.per = self.key(&shown_per);
            shown_per = name_key(&shown_per);
        }
        let rest = name_key(&info.rest);
        if !rest.is_empty()
            && !basis
                .iter()
                .any(|b| format!(" {b} ").contains(&format!(" {rest} ")))
        {
            basis.push(rest);
        }
        basis.retain(|b| !b.is_empty());
        let metric = self.key(numerator.as_deref().unwrap_or(&m.metric));
        let entity = self
            .rehomed(s, &m.entity, &metric, cache)
            .unwrap_or_else(|| self.entity(&m.entity).clone());
        Home {
            entity,
            metric,
            basis: basis.join(" "),
            definition,
            shown_per,
            numerator,
        }
    }

    /// Decompose the metric of a record against the clause(s) where its number stands.
    fn phrase<'a>(
        &self,
        s: &'a State,
        m: &'a Measurement,
        per: Option<&str>,
        cache: &mut PhraseCache<'a>,
    ) -> Option<Decomposed> {
        // A number or change in the clause can veto a ratio, but cannot
        // create one. Check the short label before scanning the evidence.
        let candidate = self.ratio_phrase(&m.metric, per)?;
        let st = s.statements.get(&m.statement)?;
        let quotes: Vec<&str> = st
            .evidence
            .iter()
            .filter(|e| e.stance == Stance::Supports)
            .map(|e| e.quote.as_str())
            .collect();
        let quotes = if quotes.is_empty() {
            vec![st.text.as_str()]
        } else {
            quotes
        };
        let mut any = false;
        for q in quotes {
            let parts = cache.clauses.entry((q, &m.raw)).or_insert_with(|| {
                let mut own = grounding::own_clauses(q, &m.raw);
                if own.is_empty() {
                    own = conservation::clauses(q);
                }
                own.into_iter().map(|c| &q[c]).collect()
            });
            for &c in parts.iter() {
                if !*cache.allowed.entry(c).or_insert_with(|| {
                    units::extract_measures_spanned(c).len() <= 1 && !states_change(c)
                }) {
                    return None;
                }
                any = true;
            }
        }
        any.then_some(candidate)
    }
}

/// The period a denominator names, when it names nothing else.
pub(crate) fn base_period(per: &str) -> Option<Period> {
    if per.is_empty() {
        return None;
    }
    period::parse_stated(per)
        .filter(|p| p.rest.is_empty())
        .map(|p| p.period)
}

/// `CY25 GDP` on a 2025 record is GDP, and `billings ($59.9B)` is billings. A date of another
/// period stays, because it says that the denominator is not from the same period.
fn clean_denominator(per: &str, own: Option<Period>) -> String {
    let mut out = per.to_owned();
    if let Some(open) = out.find('(')
        && let Some(len) = out[open..].find(')')
        && units::parse_measure(&out[open + 1..open + len]).is_ok()
    {
        out.replace_range(open..=open + len, " ");
    }
    for t in period::tokens(&out).into_iter().rev() {
        if Some(t.period) == own {
            out.replace_range(t.span, " ");
        }
    }
    if name_key(&out).is_empty() {
        return per.to_owned();
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}
