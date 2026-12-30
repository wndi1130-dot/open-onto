//! Line-oriented, domain-agnostic claim and entity extraction from LLM replies.
//!
//! The model never authors quotes: it selects 1-based sentence indices and Rust
//! slices the exact byte span from the normalized source text.

use std::collections::{BTreeMap, BTreeSet};

use crate::grounding::{self, Shape};
use crate::model::{
    BadLine, Basis, Entity, EntityId, EpistemicFrame, Event, Evidence, EvidenceDesign,
    HyperCombinator, HyperLink, HyperLinkId, HyperMember, HyperRole, Incentive, Link, LinkAttr,
    LinkFamily, LinkId, Measurement, MeasurementId, Modality, PartialDate, PeriodNote, PeriodVia,
    Polarity, QuantityKind, RegimeGuard, Source, Span, Stance, State, Statement, StatementId,
};
use crate::model::{IngestStats, LawKind, PrintedLaw};
use crate::period::{self, Cal};

/// Maximum number of consecutive sentences a single claim may cite.
const MAX_SPAN_SENTENCES: usize = 5;

const DUMMY_SPEAKERS: &[&str] = &["", "-", "n/a", "none", "unknown"];
const DUMMY_VALUES: &[&str] = &["", "-", "n/a", "none", "null", "unknown"];

/// Byte-identical system prefix for extraction calls (KV-cache friendly).
pub const EXTRACTION_SYSTEM_PROMPT: &str = "\
You extract structured, atomic claims from numbered source sentences. Reply with ONLY record lines; no prose and no markdown fences.

Record grammar (pipe-delimited, one record per line):
C|<sent_range>|<modality>|<speaker>|<decontextualized claim text>
Q|<key>|<value>
E|<name>|<kind>|<optional_context>
L|<src_entity_name>|<family[+|-]>|<label>|<dst_entity_name>
H|<all|any|k2>|<effect_entity[+|-]>|<input1;input2>[|if <cond1;cond2>][|unless <inhib1>]
M|<entity>|<metric>|<stock|flow|intensive>|<period>|<verbatim_raw_number_and_unit>|<basis_or_unknown>|<per_denominator_or_none>|<net_of_or_none>|<verbatim_cue_from_same_clause>
R|<sum|product|at_most>|<result>|<+a;+b;-c>

Rules:
- <sent_range> is one 1-based sentence number (e.g. 12) or an inclusive range of at most 5 consecutive sentences (e.g. 12-13) taken from the numbered list in the user message.
- NEVER invent wording: every claim must be supported by the cited sentences. Copy their wording, adding only the minimal noun phrase needed to make the claim stand alone.
- Decontextualize. Replace pronouns, \"this table\", \"above\", \"the company\" with the concrete referent. For a markdown table, fold the column header into each claim (\"<header> of <row> is <value>\"). For a bullet list, fold in the parent term.
- <modality> is one of: asserted, definition, opinion, forecast, unclear.
- <speaker> is the person or organization making the claim, or unknown.
- <claim text> is exactly one self-contained sentence. Skip boilerplate, navigation, and pure questions. Abstain when a sentence is ambiguous or unresolvable.
- Q attaches a qualifier to the preceding C. Use short snake_case keys (metric, basis, net_of, valid_from, valid_to, unit, place, currency, ...). Dates use YYYY, YYYY-MM, or YYYY-MM-DD. Write unknown when the value is unclear.
- E declares one entity named by the preceding C: surface name, short lowercase kind (person, org, place, concept, work, event, product, ...), optional context to disambiguate homonyms.
- L declares a relation between two entities named by the preceding C. <family> is one of: is_a, part_of, causes, depends_on, precedes, contrasts, analogous, related. For causes/depends_on, attach + or - only when directional sign is explicitly stated (e.g. causes+, causes-).
- Short links are also valid: L|Graphiti|part_of|Zep or L|InterestRate|causes-|HousingDemand
- H (optional) declares a multi-input causal hyperedge when 2+ causes/conditions jointly drive an effect.
- M (optional) declares a typed quantitative measurement; copy the verbatim numeric literal and unit exactly as written in the sentence (do NOT compute multipliers yourself).
- R (optional) records only an equation explicitly stated by the preceding C. Copy every label, including the result, verbatim. Use signed terms for a sum, factors and divisors for a product, or a sum bounded above by the result for at_most.
- In M always write all 9 fields. <period> is the date stated for THIS number: YYYY, YYYY-MM, YYYY-MM-DD, 2026-Q2, start..end, or as printed for a fiscal year (FY2025, Q1 FY2026) and for a balance at the end of a year (end-CY2025, end-FY2025). FY2025 is not 2025: never drop FY. For a table, use the date in the header of the number's own column. Write unknown when none is stated, never guess it. <per_denominator_or_none> is what a ratio or rate is divided by, or the base period (YYYY) of a growth rate. <net_of_or_none> lists items already deducted, separated by ';'. <verbatim_cue_from_same_clause> is a short exact copy of the words next to the number that justify basis, per, or net_of.
- Claimify: if the subject, scope, or referent cannot be disambiguated from this passage, abstain. Never complete missing facts.";

/// Render sentences as `[1] ...\n[2] ...\n` for the extraction prompt.
pub fn format_numbered_sentences(text: &str, sents: &[Span]) -> String {
    let mut out = String::new();
    for (i, sp) in sents.iter().enumerate() {
        let raw = text.get(sp.start as usize..sp.end as usize).unwrap_or("");
        let mut collapsed = String::with_capacity(raw.len());
        let mut prev_ws = false;
        for ch in raw.chars() {
            if ch.is_whitespace() {
                if !prev_ws {
                    collapsed.push(' ');
                }
                prev_ws = true;
            } else {
                collapsed.push(ch);
                prev_ws = false;
            }
        }
        out.push_str(&format!("[{}] {}\n", i + 1, collapsed.trim()));
    }
    out
}

/// Parse an LLM extraction reply into ledger events, collecting every invalid
/// line into `BadLine` without aborting the remaining lines.
pub fn parse_lines(
    reply: &str,
    sents: &[Span],
    src: &Source,
    text: &str,
    id_prefix: &str,
) -> (Vec<Event>, Vec<BadLine>) {
    let (events, bad, _) = parse_lines_with_stats(reply, sents, src, text, id_prefix);
    (events, bad)
}

pub fn parse_lines_with_stats(
    reply: &str,
    sents: &[Span],
    src: &Source,
    text: &str,
    id_prefix: &str,
) -> (Vec<Event>, Vec<BadLine>, IngestStats) {
    let mut parser = Parser::new(sents, src, text, id_prefix);
    // Collect declarations first without moving claims or their qualifiers.
    let mut declarations = Parser::new(sents, src, text, id_prefix);
    for (i, line) in reply.lines().enumerate() {
        if let Some((tag, rest)) = line.split_once('|')
            && tag.trim().eq_ignore_ascii_case("E")
        {
            declarations.handle_entity(i + 1, line, rest);
        }
    }
    for ev in declarations.events {
        if let Event::Entity(e) = ev {
            parser
                .declared
                .entry(e.name.to_lowercase())
                .or_default()
                .push(e);
        }
    }
    for (i, line) in reply.lines().enumerate() {
        parser.feed(i + 1, line);
    }
    (parser.events, parser.bad, parser.ingest)
}

fn normalize_speaker(raw: &str) -> Option<String> {
    let t = raw.trim();
    if t.is_empty() || DUMMY_SPEAKERS.contains(&t.to_ascii_lowercase().as_str()) {
        None
    } else {
        Some(t.to_string())
    }
}

fn is_dummy(raw: &str) -> bool {
    let t = raw.trim().to_ascii_lowercase();
    DUMMY_VALUES.contains(&t.as_str())
}

fn parse_modality(raw: &str) -> Option<Modality> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "asserted" => Some(Modality::Asserted),
        "definition" => Some(Modality::Definition),
        "opinion" => Some(Modality::Opinion),
        "forecast" => Some(Modality::Forecast),
        "unclear" => Some(Modality::Unclear),
        _ => None,
    }
}

fn parse_family(raw: &str) -> Option<LinkFamily> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "is_a" => Some(LinkFamily::IsA),
        "part_of" => Some(LinkFamily::PartOf),
        "causes" => Some(LinkFamily::Causes),
        "depends_on" => Some(LinkFamily::DependsOn),
        "precedes" => Some(LinkFamily::Precedes),
        "contrasts" => Some(LinkFamily::Contrasts),
        "analogous" => Some(LinkFamily::Analogous),
        "related" => Some(LinkFamily::Related),
        _ => None,
    }
}

fn parse_signed_family(raw: &str) -> Option<(LinkFamily, Option<Polarity>)> {
    let t = raw.trim();
    let (name, sign) = match t.chars().last() {
        Some('+') => (&t[..t.len() - 1], Some(Polarity::Promotes)),
        Some('-') => (&t[..t.len() - 1], Some(Polarity::Inhibits)),
        _ => (t, None),
    };
    let family = parse_family(name)?;
    (sign.is_none() || matches!(family, LinkFamily::Causes | LinkFamily::DependsOn))
        .then_some((family, sign))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KindMatch {
    Same,
    Refinable,
    Different,
}

fn kind_match(a: &str, b: &str) -> KindMatch {
    let a = a.trim().to_ascii_lowercase();
    let b = b.trim().to_ascii_lowercase();
    if a == b {
        KindMatch::Same
    } else if a == "unknown" || b == "unknown" {
        KindMatch::Refinable
    } else {
        KindMatch::Different
    }
}

fn contains_whole_word(haystack: &str, needle: &str) -> bool {
    let mut start = 0usize;
    while let Some(pos) = haystack[start..].find(needle) {
        let abs = start + pos;
        let end = abs + needle.len();
        let left_ok = haystack[..abs]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric() && c != '-' && c != '_');
        let right_ok = haystack[end..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric() && c != '-' && c != '_');
        if left_ok && right_ok {
            return true;
        }
        start = abs + needle.len();
    }
    false
}

/// Check if `lit` occurs verbatim in `quote` with numeric/word boundaries so `5%` cannot match `15%`.
/// Only typography is folded: kinds of spaces, dashes, multiplication signs and micro signs.
pub fn contains_bounded_literal(quote: &str, lit: &str) -> bool {
    find_literal(quote, lit).is_some()
}

/// The part of `quote` that prints `lit`, in the spelling of the quote.
fn printed_literal<'q>(quote: &'q str, lit: &str) -> Option<&'q str> {
    let (from, to) = find_literal(quote, lit)?;
    let start = surface(quote).nth(from)?.0;
    let (last, _, c) = surface(quote).nth(to.checked_sub(1)?)?;
    quote.get(start..last + c.len_utf8())
}

/// Characters of `s` with typography folded: byte offset, folded and original character. A run of
/// whitespace is one space, and there is none at the ends.
fn surface(s: &str) -> impl Iterator<Item = (usize, char, char)> + '_ {
    let mut blank = true;
    s.trim_end().char_indices().filter_map(move |(i, c)| {
        let space = c.is_whitespace();
        let repeated = space && blank;
        blank = space;
        let folded = match c {
            _ if space => ' ',
            '–' | '—' | '−' => '-',
            '×' | '·' | '⋅' => '*',
            'µ' => 'μ',
            c => c,
        };
        (!repeated).then_some((i, folded, c))
    })
}

/// First and one-past-last character of `lit` in the folded `quote`.
fn find_literal(quote: &str, lit: &str) -> Option<(usize, usize)> {
    let numeric = lit.chars().any(char::is_numeric);
    if numeric && !quote.chars().any(char::is_numeric) {
        return None;
    }
    let mut q = String::with_capacity(quote.len());
    // An em dash after a word ends a clause; every other dash before a number belongs to it.
    // An em dash itself cannot fabricate a leading minus sign (`Target: —500M` != `-500M`).
    let mut clause_dash = BTreeSet::new();
    let mut em_dash = BTreeSet::new();
    for (_, folded, c) in surface(quote) {
        if c == '—' {
            em_dash.insert(q.len());
            if q.ends_with(char::is_alphabetic) {
                clause_dash.insert(q.len());
            }
        }
        q.push(folded);
    }
    let l: String = surface(lit).map(|x| x.1).collect();
    let joined = |at: usize| {
        if l.starts_with('-') && em_dash.contains(&at) {
            return true;
        }
        let comma_in_num = q[..at]
            .strip_suffix(',')
            .is_some_and(|pre| pre.ends_with(|c: char| c.is_ascii_digit()));
        let left = (q[..at].ends_with(['.', '+', '-']) || comma_in_num)
            && !at.checked_sub(1).is_some_and(|i| clause_dash.contains(&i));
        let rest = &q[at + l.len()..];
        let pct_slash_num = l.ends_with('%')
            && rest
                .strip_prefix('/')
                .is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit()));
        // `5` of `5%`, `25` of `25℃`, `5` of `5‰`, `75 mg` of `75 mg/m2` and `14 ng` of `14 ng*h`
        // are other quantities. A closing `*` is markup.
        left || (!pct_slash_num && rest.starts_with(['%', '‰', '/', '^', '°', '℃', '℉', '²', '³']))
            || (pct_slash_num && rest.starts_with(['%', '‰', '^', '°', '℃', '℉', '²', '³']))
            || rest
                .strip_prefix('*')
                .is_some_and(|r| r.starts_with(char::is_alphanumeric))
    };
    let at = bounded_positions(&q, &l)
        .into_iter()
        .find(|at| !numeric || !joined(*at))?;
    let from = q[..at].chars().count();
    Some((from, from + l.chars().count()))
}

/// Byte offsets where `l` stands in `q` as a whole number or word, spacing taken literally.
pub(crate) fn bounded_positions(q: &str, l: &str) -> Vec<usize> {
    let mut out = Vec::new();
    if l.is_empty() {
        return out;
    }
    let word = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '$');
    // `.` and `,` continue a number only with a digit on their far side; otherwise they end a
    // clause, and "was 25%." quotes `25%`.
    let touches = |mut outward: std::iter::Take<&mut dyn Iterator<Item = char>>| match (
        outward.next(),
        outward.next(),
    ) {
        (Some('.' | ','), far) => far.is_some_and(|c| c.is_ascii_digit()),
        (Some(c), _) => word(c),
        (None, _) => false,
    };
    let mut start = 0usize;
    while let Some(pos) = q[start..].find(l) {
        let abs = start + pos;
        let end = abs + l.len();
        let left: &mut dyn Iterator<Item = char> = &mut q[..abs].chars().rev();
        let right: &mut dyn Iterator<Item = char> = &mut q[end..].chars();
        if !touches(left.take(2)) && !touches(right.take(2)) {
            out.push(abs);
        }
        start = abs + 1;
        while start < q.len() && !q.is_char_boundary(start) {
            start += 1;
        }
    }
    out
}

const MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

/// Does `needle` occur in `hay` without touching another digit (so `2024` is not found in `12024`)?
fn has_digit_token(hay: &str, needle: &str) -> bool {
    hay.match_indices(needle).any(|(i, _)| {
        !hay[..i].ends_with(|c: char| c.is_ascii_digit())
            && !hay[i + needle.len()..].starts_with(|c: char| c.is_ascii_digit())
    })
}

/// One date (`YYYY`, `YYYY-MM`, `YYYY-MM-DD`) is written in `text`, in ISO form or with a month name.
fn date_written(text: &str, date: &str) -> bool {
    let low = text.to_lowercase();
    if has_digit_token(&low, &date.to_lowercase()) {
        return true;
    }
    let mut parts = date.split('-');
    let (Some(year), month, day) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    if year.len() != 4 || !has_digit_token(&low, year) {
        return false;
    }
    let Some(month) = month else {
        return true;
    };
    let Some((m, name)) = month
        .parse::<usize>()
        .ok()
        .and_then(|m| Some((m, *MONTHS.get(m.checked_sub(1)?)?)))
    else {
        return false;
    };
    let month_ok = contains_whole_word(&low, name)
        || contains_whole_word(&low, &name[..3])
        || has_digit_token(&low, &format!("{m}월"))
        || has_digit_token(&low, &format!("{m}月"))
        || ['.', '/']
            .iter()
            .any(|sep| has_digit_token(&low, &format!("{year}{sep}{month}")));
    month_ok
        && day.is_none_or(|d| {
            has_digit_token(&low, d) || has_digit_token(&low, d.trim_start_matches('0'))
        })
}

/// Conservative period check. Every stated boundary must be written in the cited quote, and when
/// the clause holding the number names its own year(s), the period must agree with one of them.
/// The second rule catches a period borrowed from a neighbouring clause.
///
/// Both rules stay inside one calendar: `FY2025` in the text never vouches for `2025`, and a
/// fiscal period is matched only against fiscal dates.
pub fn period_grounded_in(quote: &str, raw_lit: &str, period: &str) -> bool {
    let parsed = crate::period::parse_stated(period).map(|p| p.period);
    period_matches(quote, raw_lit, period, parsed)
}

/// A normalized month key such as 2011-12 is ambiguous as raw observer
/// input. When a caller has already read a typed period, do not parse it twice.
pub(crate) fn period_matches(
    quote: &str,
    raw_lit: &str,
    period: &str,
    parsed: Option<crate::period::Period>,
) -> bool {
    use crate::period::{Cal, Period, mentions_date};
    let tokens = crate::period::tokens(quote);
    // Dates of the number's own clause. `None` when it has none; empty when it has only a form
    // that names no single period, which then agrees with nothing.
    let own: Option<Vec<Period>> = {
        let clauses = grounding::own_clauses(quote, raw_lit);
        let near: Vec<Period> = tokens
            .iter()
            .filter(|t| clauses.iter().any(|c| grounding::meets(&t.span, c)))
            .map(|t| t.period)
            .collect();
        let split = clauses
            .iter()
            .any(|c| crate::period::names_open_year(&quote[c.clone()]));
        (split || !near.is_empty()).then_some(near)
    };
    if let Some(p) = parsed.filter(|p| !p.is_calendar()) {
        return tokens.iter().any(|t| t.period == p) && own.is_none_or(|near| near.contains(&p));
    }
    if let Some(p) = parsed.filter(|p| p.cal() == Cal::Fiscal) {
        let ends = match p {
            Period::Over(a, b) | Period::Range { start: a, end: b } if a != b => {
                vec![Period::Over(a, a), Period::Over(b, b)]
            }
            _ => vec![p],
        };
        let printed = |w: &Period| tokens.iter().any(|t| t.period == *w);
        return (printed(&p) || ends.iter().all(printed))
            && own.is_none_or(|o| o.iter().any(|t| *t == p || ends.contains(t)));
    }
    let key = parsed.map_or_else(|| period.trim().to_owned(), |p| p.key());
    let bounds: Vec<&str> = key
        .split("..")
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    // Only a dated text can differ between the two calendars.
    let view = if mentions_date(quote) {
        crate::period::civil_view(quote)
    } else {
        quote.to_owned()
    };
    if bounds.is_empty() || !bounds.iter().all(|b| date_written(&view, b)) {
        return false;
    }
    own.is_none_or(|o| {
        o.iter().any(|t| {
            t.cal() == Cal::Civil
                && bounds.iter().any(|b| {
                    b.get(..4)
                        .and_then(|y| y.parse().ok())
                        .is_some_and(|y| t.touches_year(y))
                })
        })
    })
}

/// Period fields of one 9-field record: the text for `at`/`from`/`to`, the note that keeps what
/// those cannot hold, and whether the period is written where the record points.
fn record_period(
    text: &str,
    cited: &Evidence,
    lit: &str,
    stated: Option<&str>,
    shape: Shape,
) -> (Option<String>, Option<PeriodNote>, bool) {
    let (found, via) = grounding::locate(text, cited, lit, stated, shape);
    let given = stated.unwrap_or_default();
    let Some(p) = found else {
        // Ancient years are plain ISO dates outside the scanner's range; v3.0 read them.
        let iso = PartialDate(given.to_owned()).to_end_ts().is_some();
        if iso && period_grounded_in(&cited.quote, lit, given) {
            return (Some(given.to_owned()), None, true);
        }
        let note = PeriodNote {
            raw: given.to_owned(),
            via,
        };
        let dates = stated.map(str::to_owned);
        return (dates, Some(note), via != PeriodVia::Unwritten);
    };
    let key = p.period.key();
    let civil = p.period.cal() == Cal::Civil && p.period.is_calendar();
    let fits = civil && (shape == Shape::Flow || !key.contains(".."));
    let same = stated
        .and_then(period::parse_stated)
        .is_some_and(|s| s.period == p.period);
    let raw = if same {
        given.to_owned()
    } else {
        format!("{key} {}", p.rest).trim_end().to_owned()
    };
    let note =
        (via != PeriodVia::Quote || !fits || !p.rest.is_empty()).then_some(PeriodNote { raw, via });
    (civil.then_some(key), note, via != PeriodVia::Unwritten)
}

fn infer_frame(src: &Source, quote: &str, stmt_id: &StatementId) -> Option<EpistemicFrame> {
    let q = quote.to_ascii_lowercase();
    let title = src.title.to_ascii_lowercase();
    let design = if (!q.contains("non-randomized")
        && !q.contains("unrandomized")
        && contains_whole_word(&q, "randomized"))
        || contains_whole_word(&q, "double-blind")
        || contains_whole_word(&q, "placebo-controlled")
    {
        EvidenceDesign::Randomized
    } else if contains_whole_word(&q, "meta-analysis")
        || contains_whole_word(&q, "systematic review")
    {
        EvidenceDesign::Synthesis
    } else if contains_whole_word(&q, "quasi-experimental")
        || contains_whole_word(&q, "difference-in-differences")
        || contains_whole_word(&q, "instrumental variable")
    {
        EvidenceDesign::QuasiExperimental
    } else if contains_whole_word(&q, "observational")
        || contains_whole_word(&q, "cohort")
        || contains_whole_word(&q, "retrospective")
        || contains_whole_word(&q, "survey")
    {
        EvidenceDesign::Observational
    } else {
        EvidenceDesign::Unknown
    };
    // Domain-neutral structural document cues only (zero hardcoded domain host literals).
    let incentive = if title.contains("form 10-k")
        || title.contains("form 10-q")
        || title.contains("form 20-f")
        || title.contains("independent audit")
        || title.contains("independent market monitor")
        || q.contains("audited consolidated")
        || q.contains("form 10-k")
    {
        Incentive::Disinterested
    } else if title.contains("press release")
        || q.contains("press release")
        || q.contains("investor presentation")
        || contains_whole_word(&q, "sponsor")
    {
        Incentive::FavorsClaim
    } else {
        Incentive::Unknown
    };
    if design == EvidenceDesign::Unknown && incentive == Incentive::Unknown {
        return None;
    }
    Some(EpistemicFrame {
        statement: stmt_id.clone(),
        design,
        incentive,
        selection: BTreeSet::new(),
        adjusted_for: BTreeSet::new(),
    })
}

fn parse_range(raw: &str, sent_count: usize) -> Option<(usize, usize)> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    let (a, b) = match s.split_once('-') {
        Some((a, b)) => (a.trim(), b.trim()),
        None => (s, s),
    };
    let a: usize = a.parse().ok()?;
    let b: usize = b.parse().ok()?;
    if a == 0 || b < a || b > sent_count {
        return None;
    }
    if b - a + 1 > MAX_SPAN_SENTENCES {
        return None;
    }
    Some((a, b))
}

fn finite_measure(literal: &str) -> Option<(f64, f64, String)> {
    if let Ok(crate::model::CellValue::Measure { lo, hi, unit }) =
        crate::units::parse_measure(literal)
    {
        return Some((lo, hi, unit.unwrap_or_else(|| "1".into())));
    }
    let spans = crate::units::extract_measures_spanned(literal);
    match spans.as_slice() {
        [s] if s.start == 0 && s.end == literal.len() && s.value.is_finite() => {
            Some((s.value, s.value, s.unit.clone()))
        }
        _ => None,
    }
}

fn count(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_digit() || b == b',')
        && crate::units::number_prefix(s).is_some_and(|(_, end)| end == s.len())
}

/// What a literal says once its notes are taken off.
struct Component<'a> {
    /// Slice that holds the number, from which the rounding quantum is replayed.
    literal: &'a str,
    per: Option<&'a str>,
    /// Bounds and unit of `literal`.
    measure: (f64, f64, String),
    /// Printed notes that say what was counted or under which conditions. They belong to the basis.
    scope: Vec<String>,
}

/// Interpret the entire, already verified spelling. Return a slice of it so the
/// rounding quantum can be replayed from the selected component, including zeros.
pub(crate) fn literal_component(raw: &str, intensive: bool) -> Option<(&str, Option<&str>)> {
    component(raw, intensive, 0)
        .or_else(|| extended(raw, intensive, None))
        .or_else(|| scanner_component(raw, raw))
        .map(|c| (c.literal, c.per))
}

/// Only cardinal numbers. Ordinals, compounds and approximate words are not counts.
pub(crate) fn small_integer(s: &str) -> Option<i128> {
    const WORDS: [&str; 21] = [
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
    ];
    WORDS
        .iter()
        .position(|w| s.eq_ignore_ascii_case(w))
        .map(|i| i as i128)
}

// A plural word in an arbitrary metric cannot turn an adjective into a count.
// Require either a count label or a counted noun in the immediately following prose.
fn count_context(raw: &str, tail: &str, metric: &str, quote: &str) -> bool {
    let positions = bounded_positions(quote, raw);
    let [at] = positions.as_slice() else {
        return false;
    };
    let before = &quote[..*at];
    let after = &quote[*at + raw.len()..];
    if before.ends_with(['-', '–', '−', '+', '~'])
        || after.starts_with(['-', '–', '/', '%'])
        || before.split_whitespace().next_back().is_some_and(|w| {
            matches!(
                w.to_ascii_lowercase().as_str(),
                "minus" | "negative" | "about" | "over" | "under"
            )
        })
    {
        return false;
    }
    let words = after
        .trim_start()
        .split([',', '.', ';', ':', '\n'])
        .next()
        .unwrap_or_default();
    if tail.is_empty()
        && words.split_whitespace().next().is_some_and(|w| {
            measure_word(w) || small_integer(w).is_some() || w.eq_ignore_ascii_case("to")
        })
    {
        return false;
    }
    let noun = |w: &str| {
        let word = w.to_ascii_lowercase();
        word.ends_with('s') && !word.ends_with("ss") && crate::balance::count_noun(&word)
    };
    tail.split_whitespace().next_back().is_some_and(noun)
        || metric.eq_ignore_ascii_case("n")
        || metric.split(|c: char| !c.is_alphabetic()).any(|w| {
            matches!(
                w.to_ascii_lowercase().as_str(),
                "count" | "number" | "qty" | "quantity"
            ) || noun(w)
                && words
                    .split_whitespace()
                    .take(6)
                    .any(|n| n.eq_ignore_ascii_case(w))
        })
}

fn qualifier(note: &str) -> bool {
    !note.is_empty()
        && note.split_whitespace().count() <= 3
        && note.split_whitespace().all(|w| {
            (2..=16).contains(&w.len())
                && w.chars().all(char::is_alphabetic)
                && !operator_word(w)
                && !measure_word(w)
                && small_integer(w).is_none()
                && !matches!(
                    w.to_ascii_lowercase().as_str(),
                    "point"
                        | "points"
                        | "pts"
                        | "pt"
                        | "pp"
                        | "less"
                        | "more"
                        | "under"
                        | "over"
                        | "from"
                        | "than"
                )
        })
}

/// One fully contained scanner reading, agreeing byte-for-byte with the prefix.
/// Only a short printed qualifier can remain. In particular no leading label,
/// scale, sign, arithmetic, parenthesis, percentage point or second value is discarded.
fn scanner_component<'a>(raw: &'a str, quote: &str) -> Option<Component<'a>> {
    use crate::units;
    if raw.len() > 1024 || raw.is_empty() {
        return None;
    }
    let mut positions = quote.match_indices(raw);
    let (at, _) = positions.next()?;
    if positions.next().is_some() || !contains_bounded_literal(quote, raw) {
        return None;
    }
    let end = at + raw.len();
    let spans = units::extract_measures_spanned(quote);
    let mut matches = spans.iter().filter(|x| x.start < end && at < x.end);
    let hit = matches.next()?;
    if matches.next().is_some() || hit.start != at || hit.end > end {
        return None;
    }
    let (literal, rest) = raw.split_at(hit.end - at);
    if hit.raw != literal || !hit.value.is_finite() {
        return None;
    }
    let measure = finite_measure(literal)?;
    if measure.0 != hit.value || measure.1 != hit.value || measure.2 != hit.unit {
        return None;
    }
    let mut scope = Vec::new();
    if !rest.is_empty() {
        let tail = rest.trim();
        if !rest.starts_with(char::is_whitespace)
            || !qualifier(tail)
            || !units::names_unit(&hit.unit)
            || !tail
                .split_whitespace()
                .any(|w| w.chars().all(|c| c.is_ascii_uppercase()))
        {
            return None;
        }
        scope.push(spaced(tail));
    }
    Some(Component {
        literal,
        per: None,
        measure,
        scope,
    })
}

/// A printed product is checked in canonical units. The displayed RHS retains
/// its own precision, never the inferred precision of the two factors.
fn product(raw: &str) -> Option<Component<'_>> {
    use crate::{
        rat::{BoxQ, Rat},
        units,
    };
    let (left, right) = raw.split_once('=')?;
    let (a, b) = left.split_once(" x ").or_else(|| left.split_once('×'))?;
    let operand = |literal: &str| {
        let literal = literal.trim();
        let (lo, hi, unit) = finite_measure(literal)?;
        if lo != hi {
            return None;
        }
        // An apparent-power unit is a product of volts and amperes. This
        // dimension check does not equate apparent and real power in the ledger.
        let expanded = if let Some(volts) = unit
            .strip_suffix('A')
            .filter(|s| s.ends_with('V') && units::names_unit(s))
        {
            format!("{volts}*A")
        } else {
            if unit != "1" && !units::names_unit(&unit) && unit != "%" {
                return None;
            }
            unit
        };
        let dim = units::parse_unit(&expanded).ok()?.dim;
        Some((
            BoxQ::literal(literal, &expanded, false).ok()?.mid().ok()?,
            dim,
        ))
    };
    let (x, dx) = operand(a)?;
    let (y, dy) = operand(b)?;
    let rhs = right.trim();
    let c = scanner_component(rhs, rhs).or_else(|| {
        Some(Component {
            literal: rhs,
            per: None,
            measure: finite_measure(rhs)?,
            scope: Vec::new(),
        })
    })?;
    let unit = &c.measure.2;
    if c.measure.0 != c.measure.1
        || !units::names_unit(unit)
        || units::dim_product(&dx, &dy)? != units::parse_unit(unit).ok()?.dim
    {
        return None;
    }
    let value: Rat = x.mul(y).ok()?;
    BoxQ::literal(c.literal, unit, false)
        .ok()?
        .contains(value)
        .ok()?
        .then_some(c)
}

/// Additional full-consumption productions. None of these can license an
/// arbitrary substring of a refused literal.
fn extended<'a>(
    raw: &'a str,
    intensive: bool,
    context: Option<(&str, &str)>,
) -> Option<Component<'a>> {
    if raw.len() > 1024 || raw.split_whitespace().take(129).count() > 128 {
        return None;
    }
    if raw.contains('=') {
        return product(raw);
    }
    if let Some(head) = raw.strip_suffix("-fold").or_else(|| raw.strip_suffix('x'))
        && crate::units::number_prefix(head).is_some_and(|(n, end)| n >= 0. && end == head.len())
    {
        return Some(Component {
            literal: head,
            per: None,
            measure: finite_measure(head)?,
            scope: vec!["fold".into()],
        });
    }
    if let Some((head, tail)) = raw.strip_suffix(']').and_then(|s| s.split_once('['))
        && let Some((literal, per)) = share_parts(head, tail, intensive)
    {
        return Some(Component {
            literal,
            per,
            measure: finite_measure(literal)?,
            scope: Vec::new(),
        });
    }
    if let Some((left, den)) = raw.split_once(" per ") {
        let (amount, word) = left.rsplit_once(char::is_whitespace)?;
        let measure = finite_measure(amount)?;
        if crate::units::currency_shape(&measure.2)
            && qualifier(word)
            && den.split_whitespace().count() <= 3
            && qualifier(den)
        {
            return Some(Component {
                literal: amount,
                per: Some(den),
                measure,
                scope: vec![word.to_owned()],
            });
        }
        return None;
    }
    if intensive {
        return None;
    }
    let (head, tail) = raw.split_once(char::is_whitespace).unwrap_or((raw, ""));
    let n = small_integer(head)?;
    if (!tail.is_empty() && !qualifier(tail))
        || context.is_some_and(|(metric, quote)| !count_context(raw, tail, metric, quote))
    {
        return None;
    }
    Some(Component {
        literal: head,
        per: None,
        measure: (n as f64, n as f64, "1".into()),
        scope: (!tail.is_empty())
            .then(|| spaced(tail))
            .into_iter()
            .collect(),
    })
}

/// Notes that one literal may carry behind each other.
const MAX_NOTES: usize = 4;

/// In order: a negative in parentheses, a counted variable, a note in parentheses, a plain
/// quantity, a quantity with trailing words.
fn component(raw: &str, intensive: bool, notes: usize) -> Option<Component<'_>> {
    let raw = raw.trim();
    if notes > MAX_NOTES {
        return None;
    }
    if let Some((variable, rest)) = variable(raw) {
        return sample_count(variable, rest, intensive);
    }
    if raw.ends_with(')') {
        let open = opening_paren(raw)?;
        if open == 0 {
            return Some(Component {
                literal: raw,
                per: component(&raw[1..raw.len() - 1], intensive, notes + 1).and_then(|c| c.per),
                measure: finite_measure(raw)?,
                scope: Vec::new(),
            });
        }
        if let Some((literal, per)) = count_and_share(raw, intensive) {
            return Some(Component {
                literal,
                per,
                measure: finite_measure(literal)?,
                scope: Vec::new(),
            });
        }
        return with_note(
            &raw[..open],
            &raw[open + 1..raw.len() - 1],
            intensive,
            notes,
        );
    }
    if let Some((literal, per)) = quantity(raw)
        && let Some(measure) = finite_measure(literal)
    {
        let mut scope = Vec::new();
        if let Some((_, tail)) = literal.split_once(char::is_whitespace)
            && let Some((modifier, _)) = crate::units::qualified_duration(tail)
        {
            scope.push(modifier.to_owned());
        }
        return Some(Component {
            literal,
            per,
            measure,
            scope,
        });
    }
    with_trailing_words(raw, intensive, notes)
}

/// Byte of the `(` that the final `)` closes.
fn opening_paren(raw: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (i, c) in raw.char_indices().rev() {
        match c {
            ')' => depth += 1,
            '(' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// `N = ...` and `n = ...`. The two letters name different samples.
fn variable(raw: &str) -> Option<(char, &str)> {
    let name = raw.chars().next().filter(|c| matches!(c, 'N' | 'n'))?;
    let rest = raw[1..].trim_start().strip_prefix('=')?;
    Some((name, rest.trim()))
}

/// `640`, `640 randomized`, `512 / 640` or `512 (80%)` behind a variable name.
fn sample_count(name: char, rest: &str, intensive: bool) -> Option<Component<'_>> {
    // Names are compared without case, so the capital has to be spelled out to stay apart.
    let mut scope = vec![if name == 'N' { "N [upper]" } else { "n" }.to_owned()];
    if let Some((literal, per)) = count_and_share(rest, intensive) {
        return Some(Component {
            literal,
            per,
            measure: finite_measure(literal)?,
            scope,
        });
    }
    let leading = |s: &str| crate::units::number_prefix(s).filter(|(_, end)| count(&s[..*end]));
    let (num, end) = leading(rest)?;
    let mut tail = &rest[end..];
    let mut literal = &rest[..end];
    let mut measure = (num, num, "1".to_owned());
    let mut per = None;
    if let Some(den) = tail.trim_start().strip_prefix('/').map(str::trim_start) {
        let (total, len) = leading(den).filter(|(total, _)| *total > 0.)?;
        if crate::units::calendar_year(literal) && crate::units::calendar_year(&den[..len]) {
            return None;
        }
        per = Some(&den[..len]);
        tail = &den[len..];
        if intensive {
            literal = &rest[..rest.len() - tail.len()];
            measure = (num / total, num / total, "1".to_owned());
        }
    }
    let note = tail.trim();
    if !note.is_empty() {
        let inner = match opening_paren(note) {
            Some(0) if note.ends_with(')') => &note[1..note.len() - 1],
            _ => note,
        };
        if !tail.starts_with(char::is_whitespace) || !describes_count(inner) {
            return None;
        }
        scope.push(spaced(inner));
    }
    Some(Component {
        literal,
        per,
        measure,
        scope,
    })
}

/// Do these words say what was counted, without changing the count? `640 million`, `640 kg`,
/// `640 to 700` and `640 of 700` are other numbers.
fn describes_count(note: &str) -> bool {
    let words: Vec<&str> = note
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| matches!(c, ',' | ';' | '.' | '(' | ')')))
        .filter(|w| !w.is_empty())
        .collect();
    let Some(first) = words.first() else {
        return false;
    };
    first.starts_with(char::is_alphabetic)
        && !operator_word(first)
        && !measure_word(first)
        && words.iter().all(|w| {
            (matches!(*w, "/" | "-") || w.starts_with(char::is_alphabetic))
                && !(w.len() > 1 && crate::units::scale_word(w))
        })
}

fn spaced(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Words that join two numbers or give one a bound.
fn operator_word(word: &str) -> bool {
    matches!(
        word.to_ascii_lowercase().as_str(),
        "to" | "of" | "or" | "and" | "per" | "vs" | "versus" | "x" | "plus" | "minus" | "times"
    )
}

/// A unit, a currency or a multiplier, which would change the number it follows.
fn measure_word(word: &str) -> bool {
    crate::units::names_unit(word)
        || crate::units::prose_unit(word)
        || crate::units::iso_currency(word)
        || crate::units::scale_word(word)
}

/// `512 (80%)` and `80% (512/640)`: one share printed both ways.
fn count_and_share(raw: &str, intensive: bool) -> Option<(&str, Option<&str>)> {
    let (left, right) = raw.strip_suffix(')')?.split_once('(')?;
    share_parts(left, right, intensive)
}

fn share_parts<'a>(
    left: &'a str,
    right: &'a str,
    intensive: bool,
) -> Option<(&'a str, Option<&'a str>)> {
    if left.trim().is_empty() {
        return None;
    }
    let (left, right) = (left.trim(), right.trim());
    let (pct, counts) = if left.ends_with('%') {
        (left, right)
    } else {
        (right, left)
    };
    let numeric = pct.strip_suffix('%')?.trim_end();
    let (_, end) = crate::units::number_prefix(numeric)?;
    if end != numeric.len() {
        return None;
    }
    let (num, den) = match counts.split_once('/') {
        Some((num, den)) if count(den.trim()) && den.chars().any(|c| matches!(c, '1'..='9')) => {
            (num.trim(), Some(den.trim()))
        }
        None if pct == right => (counts, None),
        _ => return None,
    };
    count(num).then_some((if intensive { pct } else { num }, den))
}

/// `head (note)`: the note either spreads the number, or says which number it is.
fn with_note<'a>(
    head: &'a str,
    note: &str,
    intensive: bool,
    notes: usize,
) -> Option<Component<'a>> {
    let (body, note) = (head.trim_end(), note.trim());
    if body.len() == head.len()
        || note.is_empty()
        || body.ends_with(['+', '-', '*', '/', '=', '<', '>', '^', '×', '·', '±', '−'])
        || multiplies(note)
    {
        return None;
    }
    let mut c = component(body, intensive, notes + 1)?;
    let unitless = c.measure.2 == "1";
    let value = crate::units::mantissa(c.literal)?;
    let parts = note_parts(note);
    let (spread, rest): (Vec<&str>, Vec<&str>) = parts
        .iter()
        .copied()
        .partition(|p| dispersion(p, value, c.measure.0, &c.measure.2));
    // Without a unit the note may be the unit.
    if unitless && spread.is_empty() && !parts.iter().any(|p| printed_ratio(p)) {
        return None;
    }
    if spread.is_empty() {
        // `15% (5%)`: two values and nothing that tells which is meant.
        let unit = |u: &str| crate::units::parse_unit(if u == "1" { "" } else { u }).ok();
        if let Some((_, _, other)) = finite_measure(note)
            && unit(&other) == unit(&c.measure.2)
        {
            return None;
        }
    }
    let money = crate::units::currency_shape(c.measure.2.split('/').next().unwrap_or_default());
    let zeros_group = |tok: &str| {
        let stripped = tok
            .trim_start_matches(['\'', ','])
            .trim_end_matches(['s', 'S']);
        stripped.len() >= 3 && stripped.bytes().all(|b| b == b'0')
    };
    let rescales = |p: &&str| {
        p.split_whitespace().any(|raw_tok| {
            let trimmed = raw_tok
                .trim_matches(|c: char| matches!(c, ',' | ';' | '.' | '(' | ')' | '[' | ']' | ':'));
            let had_cur = trimmed.starts_with(['$', '€', '₩', '¥', '£']);
            let tok = trimmed.trim_start_matches(['$', '€', '₩', '¥', '£']);
            zeros_group(tok)
                || (crate::units::scale_word(tok)
                    && (money || unitless || had_cur || tok.chars().count() > 1))
                || (unitless && (had_cur || measure_word(tok)))
        })
    };
    if rest.iter().any(rescales) {
        return None;
    }
    if spread.is_empty() {
        c.scope.push(spaced(note));
    } else {
        c.scope.extend(rest.into_iter().map(spaced));
    }
    Some(c)
}

/// Does the note continue the arithmetic of the number (`x 10^3`, `/day`, `e6`)?
fn multiplies(note: &str) -> bool {
    let exponent = |s: &str| {
        s.strip_prefix(['+', '-'])
            .unwrap_or(s)
            .starts_with(|c: char| c.is_ascii_digit())
    };
    note.starts_with(['*', '×', '⋅', '·', '^', '/', '÷'])
        || note.strip_prefix("10").is_some_and(|r| {
            r.trim_start().starts_with(['^', '*', '⁻', '¹', '²', '³'])
                || r.starts_with(|c: char| ('⁰'..='⁹').contains(&c))
        })
        || note.strip_prefix(['e', 'E']).is_some_and(exponent)
        || note
            .strip_prefix(['x', 'X'])
            .is_some_and(|r| exponent(r.trim_start()))
}

/// Parts of a note, split at `;` and at a comma with a space, outside inner parentheses.
fn note_parts(note: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut start) = (0usize, 0usize);
    for (i, c) in note.char_indices() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = depth.saturating_sub(1),
            ';' | ','
                if depth == 0 && (c == ';' || note[i + 1..].starts_with(char::is_whitespace)) =>
            {
                out.push(note[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(note[start..].trim());
    out.retain(|p| !p.is_empty());
    out
}

/// A part of a note that says how far the number spreads and not what it measures: `±`, an
/// interval around the value, `CV 34%`, or a fraction worked out.
fn dispersion(part: &str, value: f64, scaled: f64, head_unit: &str) -> bool {
    part.contains('±')
        || part.contains("+/-")
        || crate::units::interval_around(part, value, scaled, head_unit)
        || labelled_percent(part)
        || worked_ratio(part)
}

/// `CV 34%`, `CV=34%`, `95% CI`. Only explicit statistical dispersion abbreviations count;
/// operating conditions like `RH 50%`, `CF 40%`, or `US 40%` stay in `basis`.
fn labelled_percent(part: &str) -> bool {
    let text = part.replace(['=', ':'], " ");
    let words: Vec<&str> = text.split_whitespace().collect();
    let label = |w: &str| matches!(w, "CV" | "SD" | "SE" | "CI" | "PI" | "IQR" | "RSD");
    let percent = |w: &str| {
        w.strip_suffix('%')
            .is_some_and(|n| crate::units::number_prefix(n).is_some_and(|(_, end)| end == n.len()))
    };
    matches!(words.as_slice(), [a, b] if label(a) && percent(b) || percent(a) && label(b))
}

/// `512/640 = 0.8`.
fn worked_ratio(part: &str) -> bool {
    let number = |s: &str| {
        let s = s.trim();
        let s = s.strip_suffix('%').unwrap_or(s);
        crate::units::number_prefix(s).is_some_and(|(_, end)| end == s.len())
    };
    part.split_once('=').is_some_and(|(ratio, value)| {
        number(value)
            && ratio
                .split_once('/')
                .is_some_and(|(a, b)| number(a) && number(b))
    })
}

/// A single `num/num`. `3/15/2025` and `2025/2026` are dates.
fn printed_ratio(part: &str) -> bool {
    let mut sides = part.split('/');
    let (Some(a), Some(b), None) = (sides.next(), sides.next(), sides.next()) else {
        return false;
    };
    let digits = |c: char| c.is_ascii_digit();
    let (a, b) = (a.trim_end(), b.trim_start());
    let a = &a[a.trim_end_matches(digits).len()..];
    let b = &b[..b.len() - b.trim_start_matches(digits).len()];
    !a.is_empty()
        && !b.is_empty()
        && !(crate::units::calendar_year(a) && crate::units::calendar_year(b))
}

/// `75 mg/m2 Q3W`: up to three short words behind a compound or symbolic unit are a condition of
/// the measurement. Behind a plain unit they could be anything, and the literal stays unread.
fn with_trailing_words(raw: &str, intensive: bool, notes: usize) -> Option<Component<'_>> {
    let mut head = raw;
    for _ in 0..3 {
        let (rest, word) = head.rsplit_once(char::is_whitespace)?;
        head = rest.trim_end();
        let plain = word.chars().count() <= 12
            && word.starts_with(char::is_alphabetic)
            && word.chars().all(|c| c.is_alphanumeric() || c == '-');
        if !plain || operator_word(word) || measure_word(word) {
            return None;
        }
        // Words of a longer tail belong to one note, so the head must be complete without them.
        let found = if head.ends_with(')') {
            component(head, intensive, notes + 1)
        } else {
            quantity(head).and_then(|(literal, per)| {
                Some(Component {
                    literal,
                    per,
                    measure: finite_measure(literal)?,
                    scope: Vec::new(),
                })
            })
        };
        if let Some(mut c) = found {
            let unit = c.measure.2.as_str();
            let pct_unit = unit == "%" || matches!(unit, "percent" | "퍼센트" | "프로");
            let symbolic = unit.contains(['%', '/', '*', '^', '·'])
                || matches!(unit, "percent" | "퍼센트" | "프로")
                || crate::units::currency_shape(unit);
            if !symbolic {
                return None;
            }
            let tail = spaced(&raw[head.len()..]);
            // `5 percent points` / `5% points` is percentage points, never a level percentage.
            if pct_unit
                && tail.split_whitespace().any(|w| {
                    matches!(
                        w.to_ascii_lowercase().as_str(),
                        "point" | "points" | "pt" | "pts" | "pp"
                    )
                })
            {
                return None;
            }
            c.scope.push(tail);
            return Some(c);
        }
    }
    None
}

/// The basis of the record with the notes of the literal that it does not already hold.
fn joined_basis(stated: Option<&str>, scope: &[String]) -> Option<String> {
    let mut out = stated.unwrap_or_default().to_owned();
    for note in scope {
        let held = format!(" {} ", crate::quotient::name_key(&out));
        let key = crate::quotient::name_key(note);
        if key.is_empty() || held.contains(&format!(" {key} ")) {
            continue;
        }
        if !out.is_empty() {
            out.push_str("; ");
        }
        out.push_str(note);
    }
    (!out.is_empty()).then_some(out)
}

/// A number with its unit and, where one is printed, its denominator.
fn quantity(raw: &str) -> Option<(&str, Option<&str>)> {
    let mut pair = None;
    let mut slash = false;
    for (i, _) in raw.match_indices(char::is_whitespace) {
        let rest = raw[i..].trim_start();
        if let Some((mark, tail)) = rest.split_once(char::is_whitespace)
            && (mark.eq_ignore_ascii_case("of") || mark.eq_ignore_ascii_case("per"))
        {
            pair = Some((
                raw[..i].trim_end(),
                tail.trim(),
                mark.eq_ignore_ascii_case("per"),
            ));
            break;
        }
    }
    if pair.is_none()
        && let Some((head, tail)) = raw.split_once('/')
    {
        let den = tail.trim();
        // A physical denominator is part of the dimension, including m^2.
        if crate::units::names_unit(den) && crate::units::parse_measure(raw).is_ok() {
            return Some((raw, Some(den)));
        }
        // `1.0 days/10 yr` is counted per year once the value is divided by ten.
        let unit = den
            .trim_start_matches(|c: char| c.is_ascii_digit() || c == ',')
            .trim_start();
        if den.starts_with(|c: char| c.is_ascii_digit())
            && crate::units::names_unit(unit)
            && crate::units::parse_measure(raw).is_ok()
        {
            return Some((raw, Some(unit)));
        }
        pair = Some((head.trim_end(), den, true));
        slash = true;
    }
    let Some((head, tail, per)) = pair else {
        return Some((raw, None));
    };
    if head.is_empty() || tail.is_empty() || tail.contains(['%', '$', '+', '=', ';', '|', '(', ')'])
    {
        return None;
    }
    // The only other number allowed is the quantity within a denominator
    // such as "28-day cycle" or "80 mg tablet". "of 300" is another reading.
    let mut words = tail;
    if let Some((amount, n)) = crate::units::number_prefix(tail) {
        let rest = &tail[n..];
        if !per || amount <= 0. || !rest.starts_with(|c: char| c == '-' || c.is_whitespace()) {
            return None;
        }
        words = rest.trim_start_matches('-').trim_start();
        let unit = words.split_whitespace().next()?;
        if !crate::units::names_unit(unit) {
            return None;
        }
    }
    if !words.chars().any(char::is_alphabetic)
        || !words.chars().all(|c| {
            c.is_alphabetic() || c.is_whitespace() || matches!(c, '-' | '_' | '·' | '²' | '³')
        })
        || words
            .split_whitespace()
            .any(|w| w.eq_ignore_ascii_case("per") || w.eq_ignore_ascii_case("of"))
    {
        return None;
    }
    let spans = crate::units::extract_measures_spanned(head);
    if !matches!(spans.as_slice(), [s] if s.start == 0 && s.end == head.len())
        && !crate::units::number_prefix(head).is_some_and(|(_, end)| end == head.len())
    {
        // `~72% of patients`, `5 to 10 mg per day`.
        if finite_measure(head).is_some_and(|(lo, hi, _)| lo < hi) {
            return Some((head, Some(tail)));
        }
        // `tablets/cycle` and `draws/weather year` count things that no table of units lists.
        return (slash && crate::units::parse_measure(raw).is_ok()).then_some((raw, Some(tail)));
    }
    Some((head, Some(tail)))
}

struct Parser<'a> {
    sents: &'a [Span],
    src: &'a Source,
    text: &'a str,
    id_prefix: &'a str,
    events: Vec<Event>,
    bad: Vec<BadLine>,
    cur_stmt_idx: Option<usize>,
    cur_stmt_id: Option<StatementId>,
    declared: BTreeMap<String, Vec<Entity>>,
    entity_keys: BTreeSet<(String, String, Option<String>)>,
    entity_ids: BTreeMap<String, Vec<EntityId>>,
    stmt_count: usize,
    entity_count: usize,
    link_count: usize,
    hyper_count: usize,
    ingest: IngestStats,
}

impl<'a> Parser<'a> {
    fn new(sents: &'a [Span], src: &'a Source, text: &'a str, id_prefix: &'a str) -> Self {
        Self {
            sents,
            src,
            text,
            id_prefix,
            events: Vec::new(),
            bad: Vec::new(),
            cur_stmt_idx: None,
            cur_stmt_id: None,
            declared: BTreeMap::new(),
            entity_keys: BTreeSet::new(),
            entity_ids: BTreeMap::new(),
            stmt_count: 0,
            entity_count: 0,
            link_count: 0,
            hyper_count: 0,
            ingest: IngestStats::default(),
        }
    }

    fn bad_line(&mut self, line_no: usize, raw: &str, reason: &str) {
        self.bad.push(BadLine {
            line_no,
            raw: raw.to_string(),
            reason: reason.to_string(),
        });
    }

    fn feed(&mut self, line_no: usize, raw: &str) {
        let line = raw.trim();
        if line.is_empty() || line.starts_with("```") {
            return;
        }
        let Some((tag, rest)) = line.split_once('|') else {
            self.bad_line(line_no, raw, "missing pipe-delimited record tag");
            return;
        };
        match tag.trim().to_ascii_uppercase().as_str() {
            "C" => self.handle_claim(line_no, raw, rest),
            "Q" => self.handle_qualifier(line_no, raw, rest),
            "E" => self.handle_entity(line_no, raw, rest),
            "L" => self.handle_link(line_no, raw, rest),
            "H" => self.handle_hyper(line_no, raw, rest),
            "M" => {
                self.ingest.emitted_m += 1;
                self.handle_measure(line_no, raw, rest);
            }
            "R" => {
                let law = self
                    .cur_stmt_idx
                    .and_then(|i| self.events.get(i))
                    .and_then(|e| {
                        let Event::Statement(st) = e else { return None };
                        let mut fields = rest.split('|').map(str::trim);
                        let kind = match fields.next()? {
                            "sum" => LawKind::Sum,
                            "product" => LawKind::Product,
                            "at_most" => LawKind::AtMost,
                            _ => return None,
                        };
                        let result = fields.next()?.to_owned();
                        let operands = fields
                            .next()?
                            .split(';')
                            .map(|term| {
                                let term = term.trim();
                                let sign = match term.as_bytes().first()? {
                                    b'+' => 1,
                                    b'-' => -1,
                                    _ => return None,
                                };
                                Some((sign, term[1..].trim().to_owned()))
                            })
                            .collect::<Option<Vec<_>>>()?;
                        let law = PrintedLaw {
                            statement: st.id.clone(),
                            kind,
                            result,
                            operands,
                        };
                        (fields.next().is_none() && law.licensed_by(st)).then_some(law)
                    });
                if let Some(law) = law {
                    self.events.push(Event::Law(law));
                } else {
                    self.bad_line(
                        line_no,
                        raw,
                        "R needs signed terms and verbatim labels in its C quote",
                    );
                }
            }
            _ => self.bad_line(line_no, raw, "unknown record tag"),
        }
    }

    fn handle_claim(&mut self, line_no: usize, raw: &str, rest: &str) {
        self.cur_stmt_idx = None;
        self.cur_stmt_id = None;
        let parts: Vec<&str> = rest.splitn(4, '|').collect();
        if parts.len() < 4 {
            self.bad_line(line_no, raw, "C expects 5 pipe-delimited fields");
            return;
        }
        let range_raw = parts[0];
        let modality_raw = parts[1];
        let speaker_raw = parts[2];
        let claim = parts[3].trim();
        if claim.is_empty() {
            self.bad_line(line_no, raw, "C has empty claim text");
            return;
        }
        let Some(modality) = parse_modality(modality_raw) else {
            self.bad_line(line_no, raw, "unknown modality");
            return;
        };
        let Some((a, b)) = parse_range(range_raw, self.sents.len()) else {
            self.bad_line(line_no, raw, "sentence range out of bounds or too wide");
            return;
        };
        let start = self.sents[a - 1].start;
        let end = self.sents[b - 1].end;
        if start >= end {
            self.bad_line(line_no, raw, "empty sentence span");
            return;
        }
        let text: &'a str = self.text;
        let Some(quote) = text.get(start as usize..end as usize) else {
            self.bad_line(line_no, raw, "sentence span out of range");
            return;
        };
        let source_id = self.src.id.clone();

        self.stmt_count += 1;
        let id = StatementId(format!("{}_s{}", self.id_prefix, self.stmt_count));
        let stmt = Statement {
            id: id.clone(),
            basis: Basis::Reported,
            modality,
            text: claim.to_string(),
            speaker: normalize_speaker(speaker_raw),
            qualifiers: BTreeMap::new(),
            valid_from: None,
            valid_to: None,
            evidence: vec![Evidence {
                source: source_id,
                span: Span { start, end },
                quote: quote.to_string(),
                stance: Stance::Supports,
            }],
            support_sets: Vec::new(),
        };
        self.events.push(Event::Statement(stmt));
        self.cur_stmt_idx = Some(self.events.len() - 1);
        self.cur_stmt_id = Some(id.clone());
        if let Some(frame) = infer_frame(self.src, quote, &id) {
            self.events.push(Event::Frame(frame));
        }
    }

    fn handle_qualifier(&mut self, line_no: usize, raw: &str, rest: &str) {
        let Some((key_raw, value_raw)) = rest.split_once('|') else {
            self.bad_line(line_no, raw, "Q expects 3 pipe-delimited fields");
            return;
        };
        let key = key_raw.trim();
        let value = value_raw.trim();
        if key.is_empty() {
            self.bad_line(line_no, raw, "Q has empty key");
            return;
        }
        let Some(idx) = self.cur_stmt_idx else {
            self.bad_line(line_no, raw, "Q before any C");
            return;
        };
        if is_dummy(value) {
            return;
        }
        let Some(Event::Statement(s)) = self.events.get_mut(idx) else {
            self.bad_line(line_no, raw, "Q has no target statement");
            return;
        };
        s.qualifiers.insert(key.to_string(), value.to_string());
        if matches!(key, "valid_from" | "valid_to") {
            let date = PartialDate(value.to_string());
            if date.to_end_ts().is_some() {
                if key == "valid_from" {
                    s.valid_from = Some(date);
                } else {
                    s.valid_to = Some(date);
                }
            }
        }
    }

    fn handle_entity(&mut self, line_no: usize, raw: &str, rest: &str) {
        let parts: Vec<&str> = rest.splitn(3, '|').collect();
        if parts.len() < 2 {
            self.bad_line(line_no, raw, "E expects 3 or 4 pipe-delimited fields");
            return;
        }
        let name = parts[0].trim();
        let kind = parts[1].trim();
        if name.is_empty() || kind.is_empty() {
            self.bad_line(line_no, raw, "E requires name and kind");
            return;
        }
        let context = parts
            .get(2)
            .map(|c| c.trim())
            .filter(|c| {
                let c = c.trim();
                !c.is_empty() && !is_dummy(c)
            })
            .map(str::to_string);
        self.ensure_entity(name, kind, context);
    }

    fn handle_link(&mut self, line_no: usize, raw: &str, rest: &str) {
        let fields: Vec<_> = rest.split('|').map(str::trim).collect();
        let (src_name, family_raw, label, dst_name, trail_sign) = match fields.as_slice() {
            [a, f, b] => (*a, *f, f.trim_end_matches(['+', '-']), *b, None),
            [a, f, l, b] => (*a, *f, *l, *b, None),
            [a, f, l, b, s] => {
                let pol = match *s {
                    "+" => Some(Polarity::Promotes),
                    "-" => Some(Polarity::Inhibits),
                    "?" | "unknown" | "" => None,
                    _ => {
                        self.bad_line(line_no, raw, "L polarity must be +, -, or ?");
                        return;
                    }
                };
                (*a, *f, *l, *b, pol)
            }
            _ => {
                self.bad_line(line_no, raw, "L expects 4, 5, or 6 fields");
                return;
            }
        };
        if src_name.is_empty() || dst_name.is_empty() || label.is_empty() {
            self.bad_line(line_no, raw, "L requires endpoints and a label");
            return;
        }
        let Some((family, fam_sign)) = parse_signed_family(family_raw) else {
            self.bad_line(
                line_no,
                raw,
                "unknown link family or sign on non-causal family",
            );
            return;
        };
        let polarity = fam_sign.or(trail_sign);
        if polarity.is_some() && !matches!(family, LinkFamily::Causes | LinkFamily::DependsOn) {
            self.bad_line(
                line_no,
                raw,
                "polarity is only allowed on causes or depends_on",
            );
            return;
        }
        let Some(stmt_id) = self.cur_stmt_id.clone() else {
            self.bad_line(line_no, raw, "L before any C");
            return;
        };
        let Some(a) = self.resolve_endpoint(src_name) else {
            self.bad_line(line_no, raw, "ambiguous endpoint");
            return;
        };
        let Some(b) = self.resolve_endpoint(dst_name) else {
            self.bad_line(line_no, raw, "ambiguous endpoint");
            return;
        };
        self.link_count += 1;
        let id = LinkId(format!("{}_l{}", self.id_prefix, self.link_count));
        self.events.push(Event::Link(Link {
            id: id.clone(),
            src: a,
            dst: b,
            family,
            label: label.to_string(),
            statement: stmt_id,
        }));
        if let Some(pol) = polarity {
            self.events.push(Event::LinkAttr(LinkAttr {
                link: id,
                polarity: Some(pol),
                note: None,
            }));
        }
    }

    fn handle_hyper(&mut self, line_no: usize, raw: &str, rest: &str) {
        let Some(stmt_id) = self.cur_stmt_id.clone() else {
            self.bad_line(line_no, raw, "H before any C");
            return;
        };
        let fields: Vec<&str> = rest.split('|').map(str::trim).collect();
        if fields.len() < 3 {
            self.bad_line(line_no, raw, "H expects at least 4 pipe-delimited fields");
            return;
        }
        let comb = match fields[0].to_ascii_lowercase().as_str() {
            "all" | "and" => HyperCombinator::AllOf,
            "any" | "or" => HyperCombinator::AnyOf,
            s if s.starts_with('k') => {
                let Ok(k) = s[1..].parse::<u16>() else {
                    self.bad_line(line_no, raw, "invalid H k-of-n combinator");
                    return;
                };
                HyperCombinator::AtLeast { min_active: k }
            }
            s if s.ends_with("of") => {
                let Ok(k) = s[..s.len() - 2].parse::<u16>() else {
                    self.bad_line(line_no, raw, "invalid H k-of-n combinator");
                    return;
                };
                HyperCombinator::AtLeast { min_active: k }
            }
            _ => {
                self.bad_line(line_no, raw, "unknown H combinator (expected all, any, k2)");
                return;
            }
        };
        let eff_raw = fields[1];
        let (eff_name, polarity) = match eff_raw.chars().last() {
            Some('+') => (&eff_raw[..eff_raw.len() - 1], Some(Polarity::Promotes)),
            Some('-') => (&eff_raw[..eff_raw.len() - 1], Some(Polarity::Inhibits)),
            _ => (eff_raw, None),
        };
        let eff_name = eff_name.trim();
        if eff_name.is_empty() {
            self.bad_line(line_no, raw, "H requires effect entity");
            return;
        }
        let Some(eff_id) = self.resolve_endpoint(eff_name) else {
            self.bad_line(line_no, raw, "ambiguous H effect endpoint");
            return;
        };
        let mut members = BTreeSet::new();
        members.insert(HyperMember {
            role: HyperRole::Effect,
            entity: eff_id.clone(),
        });
        let mut input_count = 0usize;
        for part in fields[2]
            .split(';')
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let Some(eid) = self.resolve_endpoint(part) else {
                self.bad_line(line_no, raw, "ambiguous H input endpoint");
                return;
            };
            if eid != eff_id
                && members.insert(HyperMember {
                    role: HyperRole::Cause,
                    entity: eid,
                })
            {
                input_count += 1;
            }
        }
        if input_count == 0 {
            self.bad_line(line_no, raw, "H requires >= 1 input distinct from effect");
            return;
        }
        let mut guard = RegimeGuard::default();
        for extra in &fields[3..] {
            if extra.is_empty() {
                continue;
            }
            if let Some(conds) = extra
                .strip_prefix("if ")
                .or_else(|| extra.strip_prefix("IF "))
                .or_else(|| extra.strip_prefix("If "))
            {
                let mut any_cond = false;
                for c in conds.split(';').map(str::trim).filter(|s| !s.is_empty()) {
                    any_cond = true;
                    if let Some((k, v)) = c.split_once('=') {
                        let kk = k.trim().to_ascii_lowercase();
                        let vv = v.trim().to_ascii_lowercase();
                        if kk.is_empty() || vv.is_empty() {
                            self.bad_line(line_no, raw, "malformed H if-guard predicate");
                            return;
                        }
                        guard.predicates.entry(kk).or_default().insert(vv);
                    } else if let Some(cid) = self.resolve_endpoint(c) {
                        if cid == eff_id {
                            self.bad_line(line_no, raw, "H condition cannot equal effect");
                            return;
                        }
                        members.insert(HyperMember {
                            role: HyperRole::Condition,
                            entity: cid,
                        });
                    } else {
                        self.bad_line(line_no, raw, "ambiguous H condition endpoint");
                        return;
                    }
                }
                if !any_cond {
                    self.bad_line(line_no, raw, "empty H if-clause");
                    return;
                }
            } else if let Some(inhs) = extra
                .strip_prefix("unless ")
                .or_else(|| extra.strip_prefix("UNLESS "))
                .or_else(|| extra.strip_prefix("Unless "))
            {
                let mut any_inh = false;
                for inh in inhs.split(';').map(str::trim).filter(|s| !s.is_empty()) {
                    any_inh = true;
                    if let Some(iid) = self.resolve_endpoint(inh) {
                        if iid == eff_id {
                            self.bad_line(line_no, raw, "H inhibitor cannot equal effect");
                            return;
                        }
                        members.insert(HyperMember {
                            role: HyperRole::Inhibitor,
                            entity: iid,
                        });
                    } else {
                        self.bad_line(line_no, raw, "ambiguous H inhibitor endpoint");
                        return;
                    }
                }
                if !any_inh {
                    self.bad_line(line_no, raw, "empty H unless-clause");
                    return;
                }
            } else {
                self.bad_line(line_no, raw, "unrecognized H clause (expected if/unless)");
                return;
            }
        }
        if let HyperCombinator::AtLeast { min_active } = comb
            && (usize::from(min_active) < 2 || usize::from(min_active) >= input_count)
        {
            self.bad_line(line_no, raw, "H AtLeast min_active out of range");
            return;
        }
        if members.len() > 16 {
            self.bad_line(line_no, raw, "H arity exceeds 16");
            return;
        }
        self.hyper_count += 1;
        let id = HyperLinkId(format!("{}_h{}", self.id_prefix, self.hyper_count));
        self.events.push(Event::HyperLink(HyperLink {
            id,
            family: LinkFamily::Causes,
            combinator: comb,
            members,
            polarity,
            guard,
            dynamics: None,
            refines: None,
            label: "causes".into(),
            statement: stmt_id,
        }));
    }

    fn handle_measure(&mut self, line_no: usize, raw: &str, rest: &str) {
        let Some(stmt_idx) = self.cur_stmt_idx else {
            self.ingest.rejected_malformed += 1;
            self.bad_line(line_no, raw, "M before any C");
            return;
        };
        let Some(stmt_id) = self.cur_stmt_id.clone() else {
            self.ingest.rejected_malformed += 1;
            self.bad_line(line_no, raw, "M before any C");
            return;
        };
        let fields: Vec<&str> = rest.split('|').map(str::trim).collect();
        if fields.len() < 5 {
            self.ingest.rejected_malformed += 1;
            self.bad_line(
                line_no,
                raw,
                "M expects entity|metric|kind|period|raw_literal",
            );
            return;
        }
        let (ent_name, metric, kind_raw, period_raw, raw_lit) =
            (fields[0], fields[1], fields[2], fields[3], fields[4]);
        if ent_name.is_empty() || metric.is_empty() || raw_lit.is_empty() {
            self.ingest.rejected_malformed += 1;
            self.bad_line(line_no, raw, "M requires non-empty entity, metric, literal");
            return;
        }
        // H2: Verify raw_lit appears verbatim WITH token boundaries ONLY in the cited source quote
        // (never trusting LLM-authored claim text alone, and blocking `5%` matching `15%`).
        // Also accept an exact two-token `<amount> <ISO>` <-> `<ISO> <amount>` currency reorder
        // when the reordered string appears verbatim with boundaries in the cited quote.
        let mut grounded_lit = raw_lit.to_owned();
        let quote_ok = if let Some(Event::Statement(st)) = self.events.get(stmt_idx) {
            if st
                .evidence
                .iter()
                .any(|e| contains_bounded_literal(&e.quote, raw_lit))
            {
                true
            } else {
                let parts: Vec<&str> = raw_lit.split_whitespace().collect();
                if parts.len() == 2
                    && ((crate::units::iso_currency(parts[0])
                        && parts[1].bytes().any(|b| b.is_ascii_digit()))
                        || (crate::units::iso_currency(parts[1])
                            && parts[0].bytes().any(|b| b.is_ascii_digit())))
                {
                    let swapped = format!("{} {}", parts[1], parts[0]);
                    if st
                        .evidence
                        .iter()
                        .any(|e| contains_bounded_literal(&e.quote, &swapped))
                    {
                        grounded_lit = swapped;
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            }
        } else {
            false
        };
        if !quote_ok {
            self.ingest.rejected_not_verbatim += 1;
            self.bad_line(
                line_no,
                raw,
                "M literal not found verbatim with boundaries in cited quote",
            );
            return;
        }
        let raw_lit = grounded_lit.as_str();
        let trimmed_lit = raw_lit.trim();
        let stated = |i: usize| fields.get(i).copied().filter(|s| !is_dummy(s) && *s != "?");
        // v3.0 rows carry `per` and `net_of` in separate fields plus a cue. Rows with 5-7
        // fields keep the v2.0 meaning, where field 6 is `per` for ratios and `net_of` otherwise.
        let explicit_layout = fields.len() >= 8;
        let period_opt = (!is_dummy(period_raw) && period_raw != "?").then_some(period_raw);
        let shape = match kind_raw.to_ascii_lowercase().as_str() {
            "s" | "stock" => Shape::Stock,
            "f" | "flow" => Shape::Flow,
            "i" | "intensive" | "ratio" => Shape::Intensive,
            _ => {
                self.ingest.rejected_bad_kind += 1;
                self.bad_line(line_no, raw, "M kind must be stock, flow, or intensive");
                return;
            }
        };
        let Some(Component {
            literal,
            per: inferred_per,
            measure: (lo, hi, mut unit),
            scope,
        }) = component(trimmed_lit, shape == Shape::Intensive, 0).or_else(|| {
            let Event::Statement(st) = self.events.get(stmt_idx)? else {
                return None;
            };
            let mut quotes = st.evidence.iter().filter(|e| {
                e.stance == Stance::Supports
                    && e.quote.contains(trimmed_lit)
                    && contains_bounded_literal(&e.quote, trimmed_lit)
            });
            let e = quotes.next()?;
            if quotes.next().is_some() {
                return None;
            }
            extended(
                trimmed_lit,
                shape == Shape::Intensive,
                Some((metric, &e.quote)),
            )
            .or_else(|| scanner_component(trimmed_lit, &e.quote))
        })
        else {
            self.ingest.rejected_raw_unparseable += 1;
            self.bad_line(
                line_no,
                raw,
                "M literal could not be parsed cleanly as a full finite measure",
            );
            return;
        };
        // A percentage is a ratio whatever the observer called it. `pp` and `bps` are not touched:
        // they also measure changes.
        let percent = matches!(unit.as_str(), "%" | "percent" | "퍼센트" | "프로");
        let shape = if explicit_layout && percent {
            Shape::Intensive
        } else {
            shape
        };
        let cited = match self.events.get(stmt_idx) {
            Some(Event::Statement(st)) => st.evidence.first(),
            _ => None,
        };
        let (dates, period_note, period_grounded) = match cited {
            Some(e) if explicit_layout => {
                // Dates are looked up around the number, in the typography of the source.
                let printed = printed_literal(&e.quote, trimmed_lit)
                    .filter(|p| !p.contains('\n'))
                    .unwrap_or(trimmed_lit);
                record_period(self.text, e, printed, period_opt, shape)
            }
            _ => (
                period_opt.map(str::to_owned),
                None,
                period_opt.is_none_or(|p| {
                    cited.is_some_and(|e| period_grounded_in(&e.quote, raw_lit, p))
                }),
            ),
        };
        if unit == "1"
            && small_integer(literal).is_none()
            && !trimmed_lit.ends_with("-fold")
            && let Some(e) = cited
            && let Some(currency) = grounding::currency(self.text, e, literal, metric)
        {
            unit = currency.to_owned();
        }
        let parse_pd = |s: &str| {
            let pd = PartialDate(s.trim().to_owned());
            pd.to_end_ts().map(|_| pd)
        };
        let dates = dates.as_deref();
        let kind = match shape {
            Shape::Stock => QuantityKind::Stock {
                at: dates.and_then(parse_pd),
            },
            Shape::Flow => {
                let (from, to) = match dates.and_then(|p| p.split_once("..")) {
                    Some((a, b)) => (parse_pd(a), parse_pd(b)),
                    None => (dates.and_then(parse_pd), dates.and_then(parse_pd)),
                };
                QuantityKind::Flow { from, to }
            }
            Shape::Intensive => QuantityKind::Intensive {
                per: stated(6).or(inferred_per).unwrap_or("unit").to_owned(),
                at: dates.and_then(parse_pd),
                weight: None,
            },
        };
        let Some(entity) = self.resolve_endpoint(ent_name) else {
            self.ingest.rejected_ambiguous_entity += 1;
            self.bad_line(line_no, raw, "ambiguous M entity");
            return;
        };
        let basis = joined_basis(stated(5), &scope);
        let net_raw = if explicit_layout {
            stated(7)
        } else {
            stated(6).filter(|_| !matches!(kind, QuantityKind::Intensive { .. }))
        };
        let per_denominator = explicit_layout
            .then(|| stated(6))
            .flatten()
            .or(inferred_per)
            .map(str::to_owned);
        // A cue may itself contain `|` (table rows), so it takes everything that is left.
        let cue = rest
            .splitn(9, '|')
            .nth(8)
            .map(str::trim)
            .filter(|c| !is_dummy(c) && *c != "?")
            .map(str::to_owned);
        let mut net_of = BTreeSet::new();
        if let Some(nof) = net_raw {
            for item in nof.split(';').map(str::trim).filter(|s| !s.is_empty()) {
                net_of.insert(item.to_ascii_lowercase());
            }
        }
        self.ingest.stored_m += 1;
        let id = MeasurementId(format!("{}_m{}", self.id_prefix, self.ingest.stored_m));
        self.events.push(Event::Measurement(Measurement {
            id,
            statement: stmt_id,
            entity,
            metric: metric.to_owned(),
            kind,
            raw: raw_lit.to_owned(),
            lo,
            hi,
            unit,
            basis,
            net_of,
            surrogate_of: None,
            per_denominator,
            cue,
            lineage: None,
            period_grounded,
            period_note,
        }));
    }

    /// Resolve a link/hyperedge endpoint; returns None if the name is ambiguous across distinct kinds (H4).
    fn resolve_endpoint(&mut self, name: &str) -> Option<EntityId> {
        let key = name.to_lowercase();
        if !self.entity_ids.contains_key(&key) {
            if let Some(decls) = self.declared.get(&key).cloned() {
                if decls.len() > 1 {
                    let distinct_kinds: BTreeSet<String> = decls
                        .iter()
                        .map(|e| e.kind.to_ascii_lowercase())
                        .filter(|k| k != "unknown")
                        .collect();
                    if distinct_kinds.len() > 1 {
                        return None;
                    }
                }
                if let Some(e) = decls.into_iter().next() {
                    self.ensure_entity(&e.name, &e.kind, e.context);
                }
            } else {
                self.ensure_entity(name, "unknown", None);
            }
        }
        let ids = self.entity_ids.get(&key)?;
        if ids.len() > 1 {
            // Preserve H4: refuse ambiguity across distinct entity kinds, but allow
            // repeated declarations of the exact same (name, kind) with differing context wording.
            let distinct_kinds: BTreeSet<String> = self
                .events
                .iter()
                .filter_map(|ev| match ev {
                    Event::Entity(e) if ids.contains(&e.id) => {
                        let k = e.kind.trim().to_ascii_lowercase();
                        (k != "unknown").then_some(k)
                    }
                    _ => None,
                })
                .collect();
            if distinct_kinds.len() > 1 {
                return None;
            }
        }
        ids.first().cloned()
    }

    /// Deduplicate by `(name.to_lowercase(), kind, context)` so different kinds never silently merge (H4).
    fn ensure_entity(&mut self, name: &str, kind: &str, context: Option<String>) {
        let key = name.to_lowercase();
        let norm_kind = kind.trim().to_ascii_lowercase();
        // If an existing unknown-kind entity with same name+context exists, refine it in place.
        if norm_kind != "unknown"
            && self
                .entity_keys
                .contains(&(key.clone(), "unknown".into(), context.clone()))
        {
            for ev in &mut self.events {
                if let Event::Entity(e) = ev
                    && e.name.to_lowercase() == key
                    && e.kind.eq_ignore_ascii_case("unknown")
                    && e.context == context
                {
                    e.kind = kind.to_string();
                    self.entity_keys
                        .remove(&(key.clone(), "unknown".into(), context.clone()));
                    self.entity_keys.insert((key, norm_kind, context));
                    return;
                }
            }
        }
        // If an existing entity with the exact same (name, kind) already exists uniquely and
        // one side omits context (`None`), refine/reuse it instead of spawning a duplicate homonym.
        if context.is_none() {
            let same_kind_count = self
                .entity_keys
                .iter()
                .filter(|(k, nk, _)| k == &key && nk == &norm_kind)
                .count();
            if same_kind_count == 1 {
                return;
            }
        } else if self
            .entity_keys
            .contains(&(key.clone(), norm_kind.clone(), None))
            && self
                .entity_keys
                .iter()
                .filter(|(k, nk, _)| k == &key && nk == &norm_kind)
                .count()
                == 1
        {
            for ev in &mut self.events {
                if let Event::Entity(e) = ev
                    && e.name.to_lowercase() == key
                    && e.kind.eq_ignore_ascii_case(&norm_kind)
                    && e.context.is_none()
                {
                    e.context = context.clone();
                    self.entity_keys
                        .remove(&(key.clone(), norm_kind.clone(), None));
                    self.entity_keys.insert((key, norm_kind, context));
                    return;
                }
            }
        }
        if !self
            .entity_keys
            .insert((key.clone(), norm_kind, context.clone()))
        {
            return;
        }
        self.entity_count += 1;
        let id = EntityId(format!("{}_e{}", self.id_prefix, self.entity_count));
        self.events.push(Event::Entity(Entity {
            id: id.clone(),
            name: name.to_string(),
            kind: kind.to_string(),
            context,
            aliases: Vec::new(),
            external_ids: BTreeMap::new(),
        }));
        self.entity_ids.entry(key).or_default().push(id);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Window {
    pub first: usize,
    pub last: usize,
    pub own_last: usize,
}

/// One-based windows. Every sentence start belongs to exactly one window.
pub fn windows(n: usize, size: usize, overlap: usize) -> Vec<Window> {
    let size = size.max(1);
    let step = size - overlap.min(size - 1);
    let mut first = 1;
    let mut out = Vec::new();
    while first <= n {
        let last = first.saturating_add(size - 1).min(n);
        let own_last = if last == n { n } else { first + step - 1 };
        out.push(Window {
            first,
            last,
            own_last,
        });
        if last == n {
            break;
        }
        first += step;
    }
    out
}

/// Give dense passages smaller windows while preserving overlapping context.
pub fn adaptive_windows(spans: &[Span]) -> Vec<Window> {
    let mut out = Vec::new();
    let mut first = 1;
    while first <= spans.len() {
        let mut last = (first + 17).min(spans.len());
        while last > first + 2 && spans[last - 1].end.saturating_sub(spans[first - 1].start) > 12000
        {
            last -= 1;
        }
        let own_last = if last == spans.len() { last } else { last - 2 };
        out.push(Window {
            first,
            last,
            own_last,
        });
        first = own_last + 1;
    }
    out
}

pub fn parse_window(
    reply: &str,
    spans: &[Span],
    src: &Source,
    text: &str,
    prefix: &str,
    w: Window,
) -> (Vec<Event>, Vec<BadLine>) {
    let (events, bad, _) = parse_window_with_stats(reply, spans, src, text, prefix, w);
    (events, bad)
}

pub fn parse_window_with_stats(
    reply: &str,
    spans: &[Span],
    src: &Source,
    text: &str,
    prefix: &str,
    w: Window,
) -> (Vec<Event>, Vec<BadLine>, IngestStats) {
    let local = &spans[w.first - 1..w.last];
    let (mut events, bad, mut stats) = parse_lines_with_stats(reply, local, src, text, prefix);
    let end = spans[w.own_last - 1].end;
    let mut owned = BTreeSet::new();
    let mut owned_links = BTreeSet::new();
    events.retain(|ev| match ev {
        Event::Statement(s) => {
            s.evidence.first().is_some_and(|e| e.span.start < end) && owned.insert(s.id.clone())
        }
        Event::Link(l) => owned.contains(&l.statement) && owned_links.insert(l.id.clone()),
        Event::LinkAttr(a) => owned_links.contains(&a.link),
        Event::HyperLink(h) => owned.contains(&h.statement),
        Event::Measurement(m) => {
            let keep = owned.contains(&m.statement);
            // Overlap is context owned by the next window, not a second observation.
            if !keep {
                stats.rejected_outside_window += 1;
                stats.stored_m -= 1;
            }
            keep
        }
        Event::Law(l) => owned.contains(&l.statement),
        Event::Frame(f) => owned.contains(&f.statement),
        _ => true,
    });
    (events, bad, stats)
}

/// Canonical IDs are chosen in input order, independent of worker completion order.
/// Homonyms retain their contexts and distinct kinds NEVER silently merge (H4).
pub fn merge_chunks(chunks: Vec<Vec<Event>>) -> Vec<Event> {
    let mut declared = BTreeMap::<String, BTreeSet<(String, Option<String>)>>::new();
    for ev in chunks.iter().flatten() {
        if let Event::Entity(e) = ev
            && !e.kind.eq_ignore_ascii_case("unknown")
        {
            declared
                .entry(e.name.to_lowercase())
                .or_default()
                .insert((e.kind.to_ascii_lowercase(), e.context.clone()));
        }
    }
    let mut reps = BTreeMap::<(String, String, Option<String>), Entity>::new();
    let mut ids = BTreeMap::new();
    let mut rest = Vec::new();
    for ev in chunks.into_iter().flatten() {
        if let Event::Entity(mut e) = ev {
            let name = e.name.to_lowercase();
            let norm_kind = e.kind.to_ascii_lowercase();
            if norm_kind == "unknown"
                && let Some(cands) = declared.get(&name)
                && cands.len() == 1
                && let Some((k, ctx)) = cands.first()
            {
                e.kind = k.clone();
                if e.context.is_none() {
                    e.context = ctx.clone();
                }
            }
            let key_kind = e.kind.to_ascii_lowercase();
            let entry = reps
                .entry((name, key_kind, e.context.clone()))
                .or_insert_with(|| e.clone());
            ids.insert(e.id.clone(), entry.id.clone());
        } else {
            rest.push(ev)
        }
    }
    remap_entities(&mut rest, &ids);
    reps.into_values().map(Event::Entity).chain(rest).collect()
}

fn remap_entities(events: &mut [Event], ids: &BTreeMap<EntityId, EntityId>) {
    let rewrite = |id: &mut EntityId| {
        if let Some(new) = ids.get(id) {
            id.clone_from(new);
        }
    };
    for ev in events {
        match ev {
            Event::Link(l) => {
                rewrite(&mut l.src);
                rewrite(&mut l.dst);
            }
            Event::Mention { entity, .. } => rewrite(entity),
            Event::HyperLink(h) => {
                let updated: BTreeSet<HyperMember> = h
                    .members
                    .iter()
                    .map(|m| HyperMember {
                        role: m.role,
                        entity: ids
                            .get(&m.entity)
                            .cloned()
                            .unwrap_or_else(|| m.entity.clone()),
                    })
                    .collect();
                h.members = updated;
            }
            Event::Measurement(m) => rewrite(&mut m.entity),
            Event::ScaleAnchor(a) => rewrite(&mut a.entity),
            Event::Frame(f) => {
                f.adjusted_for = f
                    .adjusted_for
                    .iter()
                    .map(|e| ids.get(e).cloned().unwrap_or_else(|| e.clone()))
                    .collect();
            }
            _ => {}
        }
    }
}

/// Connect a new document to unambiguous existing names with compatible kinds.
/// Distinct kinds (e.g. `Jordan|person` vs `Jordan|place`) NEVER auto-merge (H4).
pub fn link_existing_entities(state: &State, events: &mut Vec<Event>) {
    let mut existing = BTreeMap::<String, Vec<&Entity>>::new();
    for e in state.entities.values() {
        existing
            .entry(e.name.trim().to_lowercase())
            .or_default()
            .push(e);
    }
    let mut contexts = BTreeMap::<String, BTreeSet<&str>>::new();
    for event in events.iter() {
        if let Event::Entity(e) = event
            && let Some(ctx) = &e.context
        {
            contexts
                .entry(e.name.trim().to_lowercase())
                .or_default()
                .insert(ctx);
        }
    }
    let ambiguous: BTreeSet<_> = contexts
        .into_iter()
        .filter_map(|(name, set)| (set.len() > 1).then_some(name))
        .collect();
    let mut ids = BTreeMap::new();
    events.retain_mut(|event| {
        let Event::Entity(e) = event else { return true };
        let name = e.name.trim().to_lowercase();
        let Some(candidates) = existing.get(&name) else {
            return true;
        };
        let compatible: Vec<&Entity> = candidates
            .iter()
            .copied()
            .filter(|old| kind_match(&old.kind, &e.kind) != KindMatch::Different)
            .collect();
        if compatible.is_empty() {
            return true;
        }
        let mut exact = compatible
            .iter()
            .copied()
            .filter(|old| old.context == e.context);
        let old = if let Some(first) = exact.next() {
            if exact.next().is_some() {
                return true;
            }
            first
        } else if candidates.len() == 1
            && compatible.len() == 1
            && (e.context.is_none() || compatible[0].context.is_none())
            && !ambiguous.contains(&name)
        {
            compatible[0]
        } else {
            return true;
        };
        ids.insert(e.id.clone(), old.id.clone());
        let needs_ctx = old.context.is_none() && e.context.is_some();
        let needs_kind =
            old.kind.eq_ignore_ascii_case("unknown") && !e.kind.eq_ignore_ascii_case("unknown");
        if needs_ctx || needs_kind {
            let new_ctx = if needs_ctx {
                e.context.take()
            } else {
                old.context.clone()
            };
            let new_kind = if needs_kind {
                e.kind.clone()
            } else {
                old.kind.clone()
            };
            e.clone_from(old);
            e.context = new_ctx;
            e.kind = new_kind;
            true
        } else {
            false
        }
    });
    remap_entities(events, &ids);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{LinkId, Origin, SourceId, Ts};

    fn source() -> Source {
        Source {
            id: SourceId("src1".into()),
            origin: Origin::Web,
            uri: "https://example.org/a".into(),
            title: "Example".into(),
            published: None,
            retrieved_at: Ts(1_700_000_000_000),
            raw_sha256: "0".repeat(64),
            text_sha256: "0".repeat(64),
            extractor: "test".into(),
            supersedes: None,
        }
    }

    fn spans_for(text: &str, parts: &[&str]) -> Vec<Span> {
        let mut out = Vec::new();
        let mut cursor = 0usize;
        for p in parts {
            let rel = text[cursor..].find(p).expect("sentence present");
            let start = cursor + rel;
            let end = start + p.len();
            out.push(Span {
                start: start as u32,
                end: end as u32,
            });
            cursor = end;
        }
        out
    }

    fn statement(ev: &Event) -> &Statement {
        match ev {
            Event::Statement(s) => s,
            other => panic!("expected statement, got {other:?}"),
        }
    }

    fn entity(ev: &Event) -> &Entity {
        match ev {
            Event::Entity(e) => e,
            other => panic!("expected entity, got {other:?}"),
        }
    }

    fn link(ev: &Event) -> &Link {
        match ev {
            Event::Link(l) => l,
            other => panic!("expected link, got {other:?}"),
        }
    }

    #[test]
    fn prompt_mentions_grammar() {
        assert!(EXTRACTION_SYSTEM_PROMPT.contains("C|<sent_range>"));
        assert!(EXTRACTION_SYSTEM_PROMPT.contains("Q|<key>"));
        assert!(EXTRACTION_SYSTEM_PROMPT.contains("E|<name>"));
        assert!(EXTRACTION_SYSTEM_PROMPT.contains("L|<src_entity_name>"));
        assert!(EXTRACTION_SYSTEM_PROMPT.contains("is_a"));
    }

    #[test]
    fn formats_numbered_sentences() {
        let text = "Hello world.\nSecond line.";
        let sents = vec![Span { start: 0, end: 12 }, Span { start: 13, end: 25 }];
        assert_eq!(
            format_numbered_sentences(text, &sents),
            "[1] Hello world.\n[2] Second line.\n"
        );
    }

    #[test]
    fn collapses_whitespace_and_tolerates_bad_spans() {
        let text = "a  b\nc";
        let sents = vec![
            Span { start: 0, end: 6 },
            Span {
                start: 100,
                end: 200,
            },
        ];
        assert_eq!(format_numbered_sentences(text, &sents), "[1] a b c\n[2] \n");
    }

    #[test]
    fn english_c_q_e_l_pipeline() {
        let text =
            "Alpha Corp reported output of 10 million in 2023. Beta LLC was founded in 1999.";
        let sents = spans_for(
            text,
            &[
                "Alpha Corp reported output of 10 million in 2023.",
                "Beta LLC was founded in 1999.",
            ],
        );
        let reply = "\
```text
C|1|asserted|Alpha Corp|Alpha Corp reported output of 10 million in 2023.
Q|valid_from|2023
Q|unit|millions
Q|note|none
E|Alpha Corp|org|
E|alpha corp|org|
L|Alpha Corp|related|operates in|Widget Market
```
";
        let (events, bad) = parse_lines(reply, &sents, &source(), text, "p");
        assert!(bad.is_empty(), "unexpected bad lines: {bad:?}");
        assert_eq!(events.len(), 4);

        let st = statement(&events[0]);
        assert_eq!(st.id.as_str(), "p_s1");
        assert_eq!(st.basis, Basis::Reported);
        assert_eq!(st.modality, Modality::Asserted);
        assert_eq!(st.speaker.as_deref(), Some("Alpha Corp"));
        assert_eq!(
            st.qualifiers.get("unit").map(String::as_str),
            Some("millions")
        );
        assert!(!st.qualifiers.contains_key("note"));
        assert_eq!(st.valid_from, Some(PartialDate("2023".into())));
        assert_eq!(st.valid_to, None);
        assert_eq!(st.evidence.len(), 1);
        assert_eq!(
            st.evidence[0].quote,
            "Alpha Corp reported output of 10 million in 2023."
        );
        assert_eq!(st.evidence[0].span, sents[0]);
        assert_eq!(st.evidence[0].stance, Stance::Supports);

        let alpha = entity(&events[1]);
        assert_eq!(alpha.id.as_str(), "p_e1");
        assert_eq!(alpha.name, "Alpha Corp");
        assert_eq!(alpha.kind, "org");
        assert_eq!(alpha.context, None);

        // Deduplicated by lowercase name + context, and auto-created from the link.
        let widget = entity(&events[2]);
        assert_eq!(widget.id.as_str(), "p_e2");
        assert_eq!(widget.name, "Widget Market");
        assert_eq!(widget.kind, "unknown");

        let l = link(&events[3]);
        assert_eq!(l.src, alpha.id);
        assert_eq!(l.dst, widget.id);
        assert_eq!(l.family, LinkFamily::Related);
        assert_eq!(l.label, "operates in");
        assert_eq!(l.statement.as_str(), "p_s1");
        assert_eq!(l.id, LinkId("p_l1".into()));
    }

    #[test]
    fn korean_and_chinese_sentences_slice_by_byte_span() {
        let text = "한국은행은 기준금리를 3.5%로 동결했다.该公司成立于2010年。";
        let sents = spans_for(
            text,
            &[
                "한국은행은 기준금리를 3.5%로 동결했다.",
                "该公司成立于2010年。",
            ],
        );
        let reply = "\
C|1|asserted|한국은행|한국은행은 기준금리를 3.5%로 동결했다.
C|2|asserted|unknown|该公司成立于2010年。
Q|valid_from|2010
";
        let (events, bad) = parse_lines(reply, &sents, &source(), text, "k");
        assert!(bad.is_empty(), "unexpected bad lines: {bad:?}");
        assert_eq!(events.len(), 2);

        let first = statement(&events[0]);
        assert_eq!(first.speaker.as_deref(), Some("한국은행"));
        assert_eq!(
            first.evidence[0].quote,
            "한국은행은 기준금리를 3.5%로 동결했다."
        );

        let second = statement(&events[1]);
        assert_eq!(second.speaker, None);
        assert_eq!(second.id.as_str(), "k_s2");
        assert_eq!(second.evidence[0].quote, "该公司成立于2010年。");
        assert_eq!(second.valid_from, Some(PartialDate("2010".into())));
    }

    #[test]
    fn qualifiers_attach_to_preceding_claim() {
        let text = "One. Two.";
        let sents = spans_for(text, &["One.", "Two."]);
        let reply = "\
C|1|asserted|A|One.
Q|unit|x
C|2|opinion|B|Two.
Q|unit|y
";
        let (events, bad) = parse_lines(reply, &sents, &source(), text, "q");
        assert!(bad.is_empty(), "unexpected bad lines: {bad:?}");
        assert_eq!(events.len(), 2);
        let a = statement(&events[0]);
        let b = statement(&events[1]);
        assert_eq!(a.qualifiers.get("unit").map(String::as_str), Some("x"));
        assert_eq!(b.qualifiers.get("unit").map(String::as_str), Some("y"));
        assert_eq!(b.modality, Modality::Opinion);
    }

    #[test]
    fn merged_range_span_and_wide_range_rejected() {
        let text = "One. Two. Three. Four. Five. Six.";
        let sents = spans_for(text, &["One.", "Two.", "Three.", "Four.", "Five.", "Six."]);
        let reply = "\
C|2-3|asserted|spk|Two. Three.
C|1-6|asserted|spk|too wide
";
        let (events, bad) = parse_lines(reply, &sents, &source(), text, "r");
        assert_eq!(events.len(), 1);
        let st = statement(&events[0]);
        assert_eq!(st.evidence[0].quote, "Two. Three.");
        assert_eq!(
            st.evidence[0].span,
            Span {
                start: sents[1].start,
                end: sents[2].end
            }
        );
        assert_eq!(bad.len(), 1);
        assert_eq!(bad[0].line_no, 2);
    }

    #[test]
    fn malformed_lines_are_collected_without_aborting() {
        let text = "Claim text.";
        let sents = spans_for(text, &["Claim text."]);
        let reply = "
C|1|asserted|spk
Q|k|v
L|a|bad_family|l|b
C|9|asserted|spk|claim
E||org|
garbage
C|1|nope|spk|claim
C|1|asserted|-|Claim text.
";
        let (events, bad) = parse_lines(reply, &sents, &source(), text, "m");
        assert_eq!(bad.len(), 7, "bad: {bad:?}");
        assert_eq!(
            bad.iter().map(|b| b.line_no).collect::<Vec<_>>(),
            vec![2, 3, 4, 5, 6, 7, 8]
        );
        assert_eq!(events.len(), 1);
        let st = statement(&events[0]);
        assert_eq!(st.speaker, None);
        assert_eq!(st.text, "Claim text.");
    }

    #[test]
    fn link_without_claim_and_unknown_family_are_bad() {
        let text = "Claim text.";
        let sents = spans_for(text, &["Claim text."]);
        let reply = "\
L|A|related|rel|B
C|1|asserted|spk|Claim text.
L|A|mystery|rel|B
L|A|part_of|rel|B
";
        let (events, bad) = parse_lines(reply, &sents, &source(), text, "x");
        assert_eq!(bad.len(), 2);
        // Statement + entity A + entity B + link.
        assert_eq!(events.len(), 4);
        assert!(matches!(events[0], Event::Statement(_)));
        assert!(matches!(events[3], Event::Link(_)));
        assert_eq!(link(&events[3]).family, LinkFamily::PartOf);
    }

    #[test]
    fn entity_context_distinguishes_homonyms() {
        let text = "RL means reinforcement learning. RL also means reverse logistics.";
        let sents = spans_for(
            text,
            &[
                "RL means reinforcement learning.",
                "RL also means reverse logistics.",
            ],
        );
        let reply = "\
C|1|definition|spk|RL means reinforcement learning.
E|RL|concept|reinforcement learning
C|2|definition|spk|RL also means reverse logistics.
E|RL|concept|reverse logistics
E|RL|concept|reverse logistics
";
        let (events, bad) = parse_lines(reply, &sents, &source(), text, "h");
        assert!(bad.is_empty(), "unexpected bad lines: {bad:?}");
        let entities: Vec<&Entity> = events
            .iter()
            .filter_map(|e| match e {
                Event::Entity(x) => Some(x),
                _ => None,
            })
            .collect();
        assert_eq!(entities.len(), 2);
        assert_eq!(
            entities[0].context.as_deref(),
            Some("reinforcement learning")
        );
        assert_eq!(entities[1].context.as_deref(), Some("reverse logistics"));
        assert_eq!(entities[0].id.as_str(), "h_e1");
        assert_eq!(entities[1].id.as_str(), "h_e2");
    }

    #[test]
    fn invalid_dates_stay_qualifiers_only() {
        let text = "Something happened.";
        let sents = spans_for(text, &["Something happened."]);
        let reply = "\
C|1|asserted|spk|Something happened.
Q|valid_to|2023-13
Q|valid_from|2023-06-15
";
        let (events, bad) = parse_lines(reply, &sents, &source(), text, "d");
        assert!(bad.is_empty(), "unexpected bad lines: {bad:?}");
        let st = statement(&events[0]);
        assert_eq!(st.valid_to, None);
        assert_eq!(
            st.qualifiers.get("valid_to").map(String::as_str),
            Some("2023-13")
        );
        assert_eq!(st.valid_from, Some(PartialDate("2023-06-15".into())));
    }
}
