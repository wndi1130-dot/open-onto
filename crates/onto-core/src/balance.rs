//! Licensed balances over the same placed readings as the gauge graph.
//! No discovery by numerical coincidence or by a search for matching units.
use crate::{
    certify::{self, Iis, Phase, Rollup, Row},
    facet::{self, AssumptionStats},
    horizon::within,
    model::*,
    quantity::{self, Index, Reading, Slot, only_source},
    rat::{BoxQ, Checked, Rat, Stop, unit_scale},
    units::{self, Dim},
};
#[path = "ledger.rs"]
mod ledger;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LawPassport {
    pub witnessed_doc: SourceId,
    pub witnessed_period: String,
    pub applied_doc: SourceId,
    pub applied_period: String,
}

impl LawPassport {
    pub fn assumption_cost(&self) -> u8 {
        u8::from(self.witnessed_doc != self.applied_doc)
            + u8::from(self.witnessed_period != self.applied_period)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ProofLaw {
    pub group: usize,
    pub title: String,
    pub result: usize,
    pub passport: Option<LawPassport>,
    pub premise: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LinearProof {
    pub variables: Vec<MeasurementId>,
    /// A value has one proof group even when several sources corroborate it.
    pub witnesses: Vec<Vec<StatementId>>,
    /// Unowned laws have separate groups after the statement groups.
    pub quotes: Vec<StatementId>,
    pub laws: Vec<ProofLaw>,
    pub nonnegative: Vec<usize>,
    pub rows: Vec<Row>,
    pub iis: Iis,
}
impl LinearProof {
    pub fn verify(&self) -> bool {
        self.variables.iter().collect::<BTreeSet<_>>().len() == self.variables.len()
            && self.quotes.iter().collect::<BTreeSet<_>>().len() == self.quotes.len()
            && self.variables.len() == self.witnesses.len()
            && self.witnesses.iter().all(|ids| !ids.is_empty())
            && self.nonnegative.iter().all(|&j| j < self.variables.len())
            && self.laws.iter().all(|l| l.result < self.variables.len())
            && self.rows.iter().all(|r| {
                r.group < self.quotes.len() || self.laws.iter().any(|l| l.group == r.group)
            })
            && certify::verify_iis(self.variables.len(), &self.rows, &self.iis)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Finding {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passport: Option<LawPassport>,
    pub title: String,
    pub arithmetic: String,
    pub measurements: Vec<MeasurementId>,
    pub statements: Vec<StatementId>,
    pub assumption_cost: u8,
    pub assumptions: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proof: Option<LinearProof>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Signal {
    pub question: String,
    pub arithmetic: String,
    pub statements: Vec<StatementId>,
    pub interval: BoxQ,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commitment: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Report {
    #[serde(skip)]
    pub(crate) trace: crate::near::Trace,
    /// Explicit execution status: `NOT CHECKED` whenever `checked == 0`.
    pub status: crate::conservation::Coverage,
    pub checked: usize,
    pub trees: usize,
    pub coupled: usize,
    pub unknown: usize,
    pub unknown_width: usize,
    pub unknown_overflow: usize,
    pub unknown_other: usize,
    pub slots_lost_to_agreement: usize,
    /// S0 near-miss funnel counters (visible even when checked == 0).
    pub near_miss_missing_leg: usize,
    pub near_miss_basis_split: usize,
    pub near_miss_ambiguous_leg: usize,
    /// Parts with a usable value, and parts the vault knows of, over all accounts in `rollups`.
    pub checked_legs: usize,
    pub expected_legs: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rollups: Vec<RollupAccount>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stage_predictions: Vec<crate::induced::StagePrediction>,
    pub passports: Vec<(String, LawPassport)>,
    #[serde(skip)]
    pub(crate) thresholds: Vec<(MeasurementId, MeasurementId)>,
    pub findings: Vec<Finding>,
    pub missing: Vec<Signal>,
    pub residuals: Vec<Signal>,
    pub flips: Vec<Signal>,
    pub tables: Vec<crate::table::Identity>,
}

impl Default for Report {
    fn default() -> Self {
        Self {
            trace: crate::near::Trace::default(),
            status: crate::conservation::Coverage::NotChecked,
            checked: 0,
            trees: 0,
            coupled: 0,
            unknown: 0,
            unknown_width: 0,
            unknown_overflow: 0,
            unknown_other: 0,
            slots_lost_to_agreement: 0,
            near_miss_missing_leg: 0,
            near_miss_basis_split: 0,
            near_miss_ambiguous_leg: 0,
            checked_legs: 0,
            expected_legs: 0,
            rollups: Vec::new(),
            stage_predictions: Vec::new(),
            passports: Vec::new(),
            thresholds: Vec::new(),
            findings: Vec::new(),
            missing: Vec::new(),
            residuals: Vec::new(),
            flips: Vec::new(),
            tables: Vec::new(),
        }
    }
}

impl Report {
    fn stopped(&mut self, reason: Stop) {
        self.unknown += 1;
        match reason {
            Stop::Limit => self.unknown_width += 1,
            Stop::Overflow => self.unknown_overflow += 1,
            _ => self.unknown_other += 1,
        }
    }
}

/// Outcome of adding up stated parts. Unlisted parts may exist unless the account is closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RollupState {
    Balanced,
    /// Non-negative parts already exceed the whole. More parts cannot repair that.
    ViolationOverflow,
    /// Every expected part is present and the sum differs.
    ViolationExact,
    /// The parts stay below the whole and the remainder is unexplained, not wrong.
    PartialBoundOk,
}

/// `None` when the readings decide nothing, for example when an unlisted part could be negative.
pub fn rollup_state(
    sum: BoxQ,
    total: BoxQ,
    nonnegative: bool,
    closed: bool,
) -> Checked<Option<RollupState>> {
    Ok(match sum.sub(total)?.sign() {
        0 => Some(RollupState::Balanced),
        1 if nonnegative => Some(RollupState::ViolationOverflow),
        _ if closed => Some(RollupState::ViolationExact),
        -1 if nonnegative => Some(RollupState::PartialBoundOk),
        _ => None,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RollupLicence {
    /// Quoted part-of links.
    PartOf,
    /// One record key per document next to a separate summary document.
    RecordKeys,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RollupLeg {
    pub measurement: MeasurementId,
    pub record_key: Option<String>,
    pub deducted: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RollupAccount {
    pub title: String,
    pub licence: RollupLicence,
    pub state: RollupState,
    pub checked_legs: usize,
    pub expected_legs: usize,
    pub closed: bool,
    pub unit: String,
    pub sum: BoxQ,
    pub total: BoxQ,
    /// Whole minus parts.
    pub residual: BoxQ,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub premises: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub record_keys: Vec<String>,
    pub closed_under_self_selected_merge: bool,
    #[serde(skip)]
    pub(crate) measurements: BTreeSet<MeasurementId>,
    #[serde(skip)]
    pub(crate) total_measurements: BTreeSet<MeasurementId>,
    #[serde(skip)]
    pub(crate) statements: BTreeSet<StatementId>,
    #[serde(skip)]
    pub(crate) legs: Vec<RollupLeg>,
    #[serde(skip)]
    pub(crate) stressed_residual: Option<BoxQ>,
}

/// May values in this unit be added? Ratios and rates may not.
pub fn extensive(unit: &str) -> bool {
    let low = unit.trim().to_lowercase();
    !low.contains(['/', '%', '‰'])
        && !low.contains("^-")
        && !matches!(
            low.as_str(),
            "bp" | "bps"
                | "pp"
                | "pu"
                | "p.u."
                | "ppm"
                | "ppb"
                | "percent"
                | "퍼센트"
                | "프로"
                | "퍼센트포인트"
        )
}

/// Measures and scores that the unit parser keeps as opaque words. They are not things to count.
const NOT_COUNTED: &[&str] = &[
    "acre",
    "acres",
    "ah",
    "amp",
    "ampere",
    "amperes",
    "amps",
    "atm",
    "bar",
    "barrel",
    "barrels",
    "bbl",
    "bboe",
    "boe",
    "btu",
    "cal",
    "calorie",
    "calories",
    "celsius",
    "cent",
    "cents",
    "day",
    "days",
    "db",
    "dbm",
    "decade",
    "decades",
    "degree",
    "degrees",
    "dollar",
    "dollars",
    "dozen",
    "dozens",
    "euro",
    "euros",
    "ev",
    "fahrenheit",
    "feet",
    "fold",
    "foot",
    "ft",
    "gal",
    "gallon",
    "gallons",
    "gram",
    "grams",
    "ha",
    "hectare",
    "hectares",
    "hertz",
    "hour",
    "hours",
    "hundred",
    "hundreds",
    "in",
    "inch",
    "inches",
    "index",
    "joule",
    "joules",
    "kcal",
    "kelvin",
    "kilogram",
    "kilograms",
    "kilometer",
    "kilometers",
    "kilometre",
    "kilometres",
    "knot",
    "knots",
    "kt",
    "kva",
    "kvar",
    "lb",
    "lbs",
    "liter",
    "liters",
    "litre",
    "litres",
    "mah",
    "mboe",
    "meter",
    "meters",
    "metre",
    "metres",
    "mi",
    "mile",
    "miles",
    "minute",
    "minutes",
    "mmbtu",
    "mmhg",
    "mole",
    "moles",
    "month",
    "months",
    "mt",
    "mva",
    "mwe",
    "mwp",
    "mwth",
    "ohm",
    "ohms",
    "ounce",
    "ounces",
    "oz",
    "point",
    "points",
    "pound",
    "pounds",
    "psi",
    "quarter",
    "quarters",
    "ratio",
    "score",
    "scores",
    "second",
    "seconds",
    "times",
    "ton",
    "tons",
    "torr",
    "volt",
    "volts",
    "watt",
    "watts",
    "week",
    "weeks",
    "won",
    "x",
    "yard",
    "yards",
    "yd",
    "year",
    "years",
    "yen",
];

/// An opaque lowercase plain word of at least 3 letters that can only name counted things.
/// Rejecting uppercase/mixed-case symbols structurally excludes continuous engineering units
/// (`MWp`, `kVA`, `mAh`, `MMBtu`, `Nm`, `dBi`) and currency codes (`USD`, `SEK`) without a
/// brittle unbounded denylist.
pub fn count_noun(unit: &str) -> bool {
    let u = unit.trim();
    u.len() >= 3
        && u.starts_with(|c: char| c.is_ascii_lowercase())
        && u.bytes()
            .all(|b| b.is_ascii_lowercase() || matches!(b, b'_' | b'-'))
        && extensive(u)
        && !units::prose_unit(u)
        && !units::scale_word(u)
        && !NOT_COUNTED.contains(&u)
        && units::parse_unit(u).is_ok_and(|x| x.dim.si == [0; 7] && x.dim.custom.len() == 1)
}

fn bare_count(unit: &str) -> bool {
    matches!(unit.trim(), "" | "1")
}

/// The noun shared by a bare count and a named count, if all values are whole numbers. Two
/// different nouns never unify, not even through a bare count between them.
pub fn unify_counts<'a>(
    units: impl IntoIterator<Item = &'a str>,
    values: impl IntoIterator<Item = f64>,
) -> Option<&'a str> {
    let mut noun = None;
    let mut bare = false;
    for unit in units {
        if bare_count(unit) {
            bare = true;
        } else if !count_noun(unit) || noun.is_some_and(|n| n != unit) {
            return None;
        } else {
            noun = Some(unit);
        }
    }
    let whole = values
        .into_iter()
        .all(|v| v.is_finite() && v.fract().abs() < 1e-9);
    noun.filter(|_| bare && whole)
}

const AGGREGATE_WORDS: &[&str] = &[
    "aggregate",
    "aggregated",
    "combined",
    "consolidated",
    "overall",
    "subtotal",
    "sum",
    "total",
    "totals",
    "소계",
    "총계",
    "합계",
];

pub(crate) fn aggregate(text: &str) -> bool {
    text.split(|c: char| !c.is_alphanumeric())
        .any(|w| AGGREGATE_WORDS.contains(&w.to_lowercase().as_str()))
}

/// Strip row labels only in the record lane. Keep the original slots for transport.
fn summed_metric(metric: &str, raw: &str) -> String {
    let mut label = format!(" {metric} ");
    for id in crate::role::keys(raw, &[]) {
        label = label.replace(&format!(" {} ", crate::horizon::normalized(&id)), " ");
    }
    let mut words: Vec<_> = label
        .split_whitespace()
        .filter(|w| {
            !AGGREGATE_WORDS.contains(w)
                && !matches!(
                    *w,
                    "domestic"
                        | "foreign"
                        | "audited"
                        | "verified"
                        | "invoice"
                        | "voucher"
                        | "credit"
                        | "note"
                        | "adjustment"
                        | "deduction"
                        | "from"
                )
        })
        .collect();
    // A printed contraction can join the beginnings of two words.
    if let [first, second, short] = words.as_slice()
        && raw.trim_end().ends_with(')')
        && raw.rsplit_once('(').is_some_and(|(_, t)| {
            t.trim_end()
                .trim_end_matches(')')
                .eq_ignore_ascii_case(short)
        })
        && short
            .char_indices()
            .skip(1)
            .any(|(i, _)| first.starts_with(&short[..i]) && second.starts_with(&short[i..]))
    {
        words.swap(0, 2);
        words.pop();
    }
    if words.is_empty() {
        metric.to_owned()
    } else {
        words.join(" ")
    }
}

/// Keys such as `ABC-1010` printed in a text. Revision marks and leading zeros on the trailing
/// numeric segment (`INV-001` vs `INV-1`) normalize to one canonical record key.
fn record_keys(text: &str) -> BTreeSet<String> {
    let mut keys: BTreeSet<_> = crate::role::keys(text, &[])
        .into_iter()
        .map(|id| crate::role::canonical_key(&id))
        .collect();
    for range in record_ranges(text) {
        keys.remove(&crate::role::canonical_key(&format!(
            "{}-{}",
            range.left, range.right
        )));
        keys.extend((range.first..=range.last).map(|n| format!("{}{n}", range.prefix)));
    }
    keys
}

struct RecordRange<'a> {
    left: &'a str,
    right: &'a str,
    prefix: String,
    first: u64,
    last: u64,
}

fn record_ranges(text: &str) -> Vec<RecordRange<'_>> {
    let words: Vec<_> = text
        .split(|c: char| c.is_whitespace() || ",;:.()[]".contains(c))
        .filter(|w| !w.is_empty())
        .collect();
    let spaced = words.windows(3).filter_map(|w| {
        matches!(
            w[1].to_ascii_lowercase().as_str(),
            "through" | "to" | "–" | "-"
        )
        .then_some((w[0], w[2]))
    });
    let compact = words.iter().flat_map(|&word| {
        word.match_indices(['-', '–']).filter_map(move |(i, sep)| {
            word[..i]
                .ends_with(|c: char| c.is_ascii_digit())
                .then_some((&word[..i], &word[i + sep.len()..]))
        })
    });
    spaced
        .chain(compact)
        .filter_map(|(left, right)| {
            let (prefix, start) = left.rsplit_once('-')?;
            let (other, end) = right.rsplit_once('-')?;
            if !prefix.eq_ignore_ascii_case(other)
                || !prefix.contains(|c: char| c.is_ascii_alphabetic())
                || !prefix
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
            {
                return None;
            }
            let first = start.parse::<u64>().ok()?;
            let last = end.parse::<u64>().ok()?;
            (last > first && last - first <= 100).then(|| RecordRange {
                left,
                right,
                prefix: format!("{}-", prefix.to_ascii_lowercase()),
                first,
                last,
            })
        })
        .collect()
}

/// A named record list or a finite range binds its family. Examples stay open.
fn record_listing(text: &str, bounded: &mut BTreeSet<String>, deductions: &mut BTreeSet<String>) {
    let text = text.replace("e.g.", "example").replace("E.g.", "example");
    for clause in text.split(['.', ';', '\n']) {
        let lower = clause.to_ascii_lowercase();
        if [
            "among others",
            "including",
            "included",
            "example",
            "such as",
            "partial",
        ]
        .iter()
        .any(|cue| lower.contains(cue))
        {
            continue;
        }
        for range in record_ranges(clause) {
            bounded.insert(range.prefix);
        }
        let words: Vec<_> = clause
            .split(|c: char| c.is_whitespace() || ",:()[]".contains(c))
            .filter(|w| !w.is_empty())
            .collect();
        for (i, word) in words.iter().enumerate() {
            if !word.ends_with(|c: char| c.is_ascii_digit()) || !word.contains('-') {
                continue;
            }
            let key = crate::role::canonical_key(word);
            let prior = words[..i]
                .iter()
                .rev()
                .take(2)
                .map(|s| s.to_ascii_lowercase())
                .collect::<Vec<_>>();
            if prior
                .first()
                .is_some_and(|w| matches!(w.as_str(), "vouchers" | "records" | "invoices"))
                && words.get(i + 1).is_some_and(|w| {
                    !matches!(
                        w.to_ascii_lowercase().as_str(),
                        "through" | "to" | "-" | "–"
                    )
                })
                && words[i + 1..]
                    .iter()
                    .any(|w| key_family(&crate::role::canonical_key(w)) == key_family(&key))
            {
                bounded.insert(key_family(&key).to_owned());
            }
            if prior
                .first()
                .is_some_and(|w| matches!(w.as_str(), "less" | "minus" | "deduct"))
                || matches!(prior.as_slice(), [note, credit, ..] if note == "note" && credit == "credit")
            {
                deductions.insert(key);
            }
        }
    }
}

/// Bind the equation to this amount,
/// require one identifier per operand, and retain subtractions explicitly.
fn record_expression(s: &State, r: &Reading<'_>) -> Option<BTreeMap<String, bool>> {
    let st = s.statements.get(&r.m.statement)?;
    let mut result = None;
    for ev in st.evidence.iter().filter(|e| e.stance == Stance::Supports) {
        let Some((_, tail)) = ev.quote.split_once(&r.m.raw) else {
            continue;
        };
        let Some(rhs) = tail.trim_start().strip_prefix('=') else {
            continue;
        };
        let mut terms = BTreeMap::new();
        let mut subtract = false;
        for (i, word) in rhs
            .trim_end_matches(['.', ' '])
            .split_whitespace()
            .enumerate()
        {
            if i % 2 == 1 {
                subtract = match word {
                    "+" => false,
                    "-" | "−" => true,
                    _ => return None,
                };
                continue;
            }
            let key = crate::role::canonical_key(word);
            if !word.ends_with(|c: char| c.is_ascii_digit())
                || !word.contains(|c: char| c.is_ascii_alphabetic())
                || terms.insert(key, subtract).is_some()
            {
                return None;
            }
        }
        if terms.len() < 2
            || rhs.split_whitespace().count() != terms.len() * 2 - 1
            || result.as_ref().is_some_and(|prior| *prior != terms)
        {
            return None;
        }
        result = Some(terms);
    }
    result
}

fn key_family(key: &str) -> &str {
    key.trim_end_matches(|c: char| c.is_ascii_digit())
}

/// Comparison classes after the deterministic identifier anchors.
struct Links<'a> {
    s: &'a State,
    /// Every anchored class to the class that represents it.
    root: BTreeMap<EntityId, EntityId>,
    aliases: BTreeMap<EntityId, Vec<EntityId>>,
}

impl<'a> Links<'a> {
    fn new(s: &'a State, scope: Option<&InquiryId>, index: &Index<'_>) -> Self {
        let root: BTreeMap<_, _> = crate::align::entity_anchors(s, scope, index)
            .into_iter()
            .map(|a| (a.right, a.left))
            .collect();
        Self::from_roots(s, root)
    }

    fn from_roots(s: &'a State, root: BTreeMap<EntityId, EntityId>) -> Self {
        let mut aliases = BTreeMap::<_, Vec<_>>::new();
        for (member, representative) in &root {
            aliases
                .entry(representative.clone())
                .or_default()
                .push(member.clone());
        }
        Self { s, root, aliases }
    }

    fn of<'b>(&'b self, id: &'b EntityId) -> &'b EntityId {
        self.root.get(id).unwrap_or(id)
    }

    fn members<'b>(&'b self, root: &'b EntityId) -> impl Iterator<Item = &'b EntityId> {
        std::iter::once(root).chain(self.aliases.get(root).into_iter().flatten())
    }

    /// One premise for the one naming rule, listing every use of it.
    fn premise(&self, used: &BTreeSet<EntityId>) -> Option<String> {
        let name = |id: &EntityId| crate::causal::name(self.s, id).to_owned();
        let pairs: Vec<_> = used
            .iter()
            .filter_map(|id| Some(format!("{} = {}", name(id), name(self.root.get(id)?))))
            .collect();
        (!pairs.is_empty()).then(|| format!("the shared identifier means {}", pairs.join(", ")))
    }
}

type Parts = BTreeMap<EntityId, BTreeSet<EntityId>>;

/// Is `target` below `ancestor` in the part-of links?
fn nested(parts: &Parts, target: &EntityId, ancestor: &EntityId) -> bool {
    let mut seen = BTreeSet::new();
    let mut stack = vec![ancestor];
    while let Some(cur) = stack.pop() {
        for kid in parts.get(cur).into_iter().flatten() {
            if kid == target {
                return true;
            }
            if seen.insert(kid) {
                stack.push(kid);
            }
        }
    }
    false
}

/// Expand the selected siblings independently. Reaching any vertex twice
/// proves overlap (or a cycle); a repeated subtotal also repeats its leaves.
fn disjoint(parts: &Parts, whole: &EntityId) -> bool {
    let Some(children) = parts.get(whole) else {
        return true;
    };
    let mut seen = BTreeSet::from([whole]);
    let mut pending: Vec<_> = children
        .iter()
        .filter(|kid| {
            !children
                .iter()
                .any(|other| other != *kid && nested(parts, kid, other))
        })
        .collect();
    if pending.is_empty() {
        return false;
    }
    while let Some(node) = pending.pop() {
        if !seen.insert(node) {
            return false;
        }
        pending.extend(parts.get(node).into_iter().flatten());
    }
    true
}

fn can_parent(node: &Node<'_>, parts: &Parts, whole: &EntityId, s: &State) -> bool {
    use crate::role::Role;
    if node.k.record.is_some()
        || !disjoint(parts, whole)
        || node.support.iter().any(|r| ledger::unsafe_part(s, r))
        || parts.get(whole).is_some_and(|kids| {
            kids.iter()
                .any(|kid| ledger::excluded(crate::causal::name(s, kid)))
        })
    {
        return false;
    }
    node.support.iter().all(|r| match &r.role {
        Role::Scalar => true,
        Role::Aggregate(keys) if keys.is_empty() => true,
        Role::Aggregate(keys) => parts.get(whole).is_some_and(|kids| {
            let names: BTreeSet<_> = kids
                .iter()
                .map(|id| crate::role::canonical_key(crate::causal::name(s, id)))
                .collect();
            *keys == names
        }),
        Role::Record(_) | Role::Unresolved => false,
    })
}

#[derive(Clone)]
struct Leg {
    disjoint_copies: bool,
    fine: BoxQ,
    coarse: BoxQ,
    measurements: Vec<MeasurementId>,
    statements: BTreeSet<StatementId>,
    header: bool,
    record_key: Option<String>,
    deducted: bool,
}

impl Leg {
    /// Several readings of one part. The hull keeps a revised copy from counting twice and from
    /// being chosen by its value.
    fn hull(readings: &[&Reading<'_>]) -> Checked<Self> {
        let first = readings.first().ok_or(Stop::Missing)?;
        let mut out = Self {
            disjoint_copies: false,
            fine: first.exact.ok_or(Stop::Missing)?,
            coarse: first.coarse.ok_or(Stop::Missing)?,
            measurements: readings.iter().map(|r| r.m.id.clone()).collect(),
            statements: readings.iter().map(|r| r.m.statement.clone()).collect(),
            header: readings.iter().all(|r| facet::header(r.m)),
            record_key: None,
            deducted: false,
        };
        let join = |a: BoxQ, b: BoxQ| BoxQ::new(a.lo.min(b.lo)?, a.hi.max(b.hi)?);
        let mut common = Some(out.fine);
        for r in &readings[1..] {
            let fine = r.exact.ok_or(Stop::Missing)?;
            common = match common {
                Some(v) => v.meet(fine)?,
                None => None,
            };
            out.disjoint_copies |= common.is_none();
            out.fine = join(out.fine, r.exact.ok_or(Stop::Missing)?)?;
            out.coarse = join(out.coarse, r.coarse.ok_or(Stop::Missing)?)?;
        }
        Ok(out)
    }

    fn transport(
        &mut self,
        s: &State,
        index: &Index<'_>,
        src: &Slot,
        dst: &Slot,
        cited: bool,
        premises: &mut BTreeSet<String>,
    ) -> Checked<Option<String>> {
        premises.extend(crate::transport::refinement(s, index, src, dst, cited)?);
        if src.dim != dst.dim {
            let rate = crate::transport::rate(s, index, src, dst)?;
            self.fine = self.fine.mul(rate.fine)?;
            self.coarse = self.coarse.mul(rate.coarse)?;
            let direction = if rate.inverse { " (reciprocal)" } else { "" };
            let label = rate
                .measurement
                .as_ref()
                .map_or(rate.statement.0.as_str(), |m| m.0.as_str());
            let detail = format!("transported via stated rate {label}{direction}");
            if let Some(mid) = rate.measurement {
                self.measurements.push(mid);
            }
            self.statements.insert(rate.statement);
            return Ok(Some(detail));
        }
        Ok(None)
    }

    fn node(n: &Node<'_>) -> Self {
        Self {
            disjoint_copies: false,
            fine: n.fine,
            coarse: n.coarse,
            measurements: n.support.iter().map(|r| r.m.id.clone()).collect(),
            statements: n.support.iter().map(|r| r.m.statement.clone()).collect(),
            header: n.support.iter().all(|r| facet::header(r.m)),
            record_key: None,
            deducted: false,
        }
    }
}

/// A licensed sum that is settled by interval arithmetic alone.
struct Plan {
    title: String,
    licence: RollupLicence,
    total: Leg,
    legs: Vec<Leg>,
    expected: usize,
    closed: bool,
    signed: bool,
    /// Whole numbers of counted things carry no rounding error of their own.
    exact: bool,
    unit: String,
    premises: Vec<String>,
    record_keys: Vec<String>,
    /// The equation solver reports the outcome. Only the account is added here.
    solved: bool,
    /// Every part has a reading of its own, so a small certificate can be built.
    certify: bool,
}

impl Plan {
    fn touches(&self, ids: &BTreeSet<MeasurementId>) -> bool {
        self.legs
            .iter()
            .chain([&self.total])
            .flat_map(|l| &l.measurements)
            .any(|id| ids.contains(id))
    }

    fn value(&self, leg: &Leg, coarse: bool) -> Checked<BoxQ> {
        if self.exact && leg.fine.width()? == Rat::ONE && leg.fine.mid()?.d == 1 {
            Ok(BoxQ::point(leg.fine.mid()?))
        } else if coarse {
            Ok(leg.coarse)
        } else {
            Ok(leg.fine)
        }
    }

    fn sum(&self, coarse: bool) -> Checked<BoxQ> {
        self.legs
            .iter()
            .try_fold(BoxQ::ZERO, |sum, leg| sum.add(self.value(leg, coarse)?))
    }

    fn settle(&self, out: &mut Report, stats: &mut AssumptionStats) -> Checked<()> {
        let sum = self.sum(false)?;
        let total = self.value(&self.total, false)?;
        let mut nonnegative = !self.signed && total.lo.n >= 0;
        for leg in &self.legs {
            nonnegative &= self.value(leg, false)?.lo.n >= 0;
        }
        let Some(state) = rollup_state(sum, total, nonnegative, self.closed)? else {
            return Ok(());
        };
        if state == RollupState::Balanced && self.legs.iter().any(|leg| leg.disjoint_copies) {
            return Err(Stop::Ambiguous);
        }
        let scale = BoxQ::point(unit_scale(&self.unit)?);
        let stress = self
            .value(&self.total, true)?
            .sub(self.sum(true)?)?
            .div(scale)?;
        let mut premises = self.premises.clone();
        if self.legs.iter().chain([&self.total]).all(|l| l.header) {
            premises.push(facet::DOC_ASSUMPTION.into());
        }
        if matches!(
            state,
            RollupState::ViolationExact | RollupState::ViolationOverflow
        ) && stress.sign() == 0
        {
            premises.push(facet::ROUNDING_ASSUMPTION.into());
        }
        let account = RollupAccount {
            title: self.title.clone(),
            licence: self.licence,
            state,
            checked_legs: self.legs.len(),
            expected_legs: self.expected,
            closed: self.closed,
            unit: self.unit.clone(),
            sum: sum.div(scale)?,
            total: total.div(scale)?,
            residual: total.sub(sum)?.div(scale)?,
            premises,
            record_keys: self.record_keys.clone(),
            closed_under_self_selected_merge: false,
            measurements: self
                .legs
                .iter()
                .chain([&self.total])
                .flat_map(|l| l.measurements.iter().cloned())
                .collect(),
            total_measurements: self.total.measurements.iter().cloned().collect(),
            statements: self.statements().into_iter().collect(),
            legs: self
                .legs
                .iter()
                .filter_map(|l| {
                    Some(RollupLeg {
                        measurement: l.measurements.first()?.clone(),
                        record_key: l.record_key.clone(),
                        deducted: l.deducted,
                    })
                })
                .collect(),
            stressed_residual: Some(stress),
        };
        if !self.solved {
            match state {
                RollupState::Balanced => out.checked += 1,
                RollupState::PartialBoundOk => {
                    out.checked += 1;
                    out.residuals.push(Signal {
                        question: format!("What else contributes to {}?", self.title),
                        arithmetic: format!(
                            "{}/{} known parts are stated and leave {} {} unexplained.",
                            self.legs.len(),
                            self.expected,
                            account.residual,
                            self.unit
                        ),
                        statements: self.statements(),
                        interval: account.residual,
                        commitment: None,
                    });
                }
                RollupState::ViolationOverflow | RollupState::ViolationExact => {
                    self.report(&account, out, stats)?;
                }
            }
        }
        out.checked_legs += account.checked_legs;
        out.expected_legs += account.expected_legs;
        out.rollups.push(account);
        Ok(())
    }

    fn statements(&self) -> Vec<StatementId> {
        let ids: BTreeSet<_> = self
            .legs
            .iter()
            .chain([&self.total])
            .flat_map(|l| l.statements.iter().cloned())
            .collect();
        ids.into_iter().collect()
    }

    /// The kernel lets one premise reach a writer. An outcome that needs more stays in the
    /// account and is not counted as checked.
    fn report(
        &self,
        account: &RollupAccount,
        out: &mut Report,
        stats: &mut AssumptionStats,
    ) -> Checked<()> {
        let assumptions = account.premises.clone();
        stats.doc_header_only +=
            usize::from(assumptions.iter().any(|p| p == facet::DOC_ASSUMPTION));
        stats.rounding_dependent +=
            usize::from(assumptions.iter().any(|p| p == facet::ROUNDING_ASSUMPTION));
        if assumptions.len() > 1 {
            stats.multi_assumption_suppressed += 1;
            return Ok(());
        }
        const SHOWN: usize = 8;
        let sum = account.sum.mid()?;
        let left = if self.legs.len() <= SHOWN {
            let scale = unit_scale(&self.unit)?;
            let terms = self
                .legs
                .iter()
                .map(|l| Ok(l.fine.mid()?.div(scale)?.to_string()))
                .collect::<Checked<Vec<_>>>()?;
            format!("{} = {sum}", terms.join(" + "))
        } else {
            format!("sum of {} parts = {sum}", self.legs.len())
        };
        let cmp = if account.state == RollupState::ViolationOverflow {
            ">"
        } else {
            "!="
        };
        out.checked += 1;
        out.findings.push(Finding {
            passport: None,
            title: self.title.clone(),
            arithmetic: format!("{left} {cmp} {} {}", account.total.mid()?, self.unit),
            measurements: self
                .legs
                .iter()
                .chain([&self.total])
                .flat_map(|l| l.measurements.iter().cloned())
                .collect(),
            statements: self.statements(),
            assumption_cost: u8::from(!assumptions.is_empty()),
            proof: self.certificate(assumptions.first()),
            assumptions,
        });
        Ok(())
    }

    /// A replayable certificate over the printed boxes, when it fits the proof limits. Without
    /// one the finding rests on the interval sum shown in its arithmetic.
    fn certificate(&self, premise: Option<&String>) -> Option<LinearProof> {
        let vars = self.legs.len() + 1;
        if !self.certify || self.closed || vars >= certify::MAX_PROOF_GROUPS {
            return None;
        }
        let legs: Vec<&Leg> = std::iter::once(&self.total).chain(&self.legs).collect();
        let quotes: BTreeSet<_> = legs.iter().filter_map(|l| l.statements.first()).collect();
        let quotes: Vec<_> = quotes.into_iter().cloned().collect();
        let mut rows = Vec::new();
        let mut terms = Vec::new();
        for (j, leg) in legs.iter().enumerate() {
            let group = quotes.binary_search(leg.statements.first()?).ok()?;
            rows.extend(Row::bounds(j, leg.fine, group).ok()?);
            terms.push((j, if j == 0 { Rat::NEG_ONE } else { Rat::ONE }));
        }
        rows.push(Row::new(terms, Rat::ZERO, quotes.len()));
        let Phase::Empty(dual) = certify::solve_support(vars, &rows) else {
            return None;
        };
        let iis = certify::minimize_iis(vars, &rows, &dual).ok()?;
        let proof = LinearProof {
            variables: legs
                .iter()
                .map(|l| l.measurements.first().cloned())
                .collect::<Option<_>>()?,
            witnesses: legs
                .iter()
                .map(|l| l.statements.iter().cloned().collect())
                .collect(),
            laws: vec![ProofLaw {
                group: quotes.len(),
                title: self.title.clone(),
                result: 0,
                passport: None,
                premise: premise.cloned(),
            }],
            nonnegative: (0..vars).collect(),
            quotes,
            rows,
            iis,
        };
        proof.verify().then_some(proof)
    }
}

/// One document's readings of a quantity and the record keys printed near them.
#[derive(Default)]
struct RecordDoc<'a> {
    readings: Vec<&'a Reading<'a>>,
    entities: BTreeSet<&'a EntityId>,
    /// Keys in the passages that state the amount.
    quoted: BTreeSet<String>,
    /// Keys in the title, the file name or the first line.
    heading: BTreeSet<String>,
    all: BTreeSet<String>,
    bounded: BTreeSet<String>,
    deductions: BTreeSet<String>,
    summary: bool,
}

impl RecordDoc<'_> {
    /// The only key of a family, and whether it stands next to the amount.
    fn key(&self, family: &str) -> Option<(&String, bool)> {
        let only = |keys: &'_ BTreeSet<String>| -> Option<String> {
            let mut hits = keys.iter().filter(|k| key_family(k) == family);
            let first = hits.next()?;
            hits.next().is_none().then(|| first.clone())
        };
        let near = self.quoted.iter().any(|k| key_family(k) == family);
        let keys = if near { &self.quoted } else { &self.heading };
        let key = only(keys)?;
        keys.get(&key).map(|k| (k, near))
    }
}

/// Sums of single records against a separate summary. The licence comes from record keys and
/// document roles. Values are never consulted to grant it; they can only withdraw it, when a
/// supposed record repeats the total or all loosely keyed documents repeat one figure.
fn record_plans(
    s: &State,
    scope: Option<&InquiryId>,
    index: &Index<'_>,
    texts: &BTreeMap<SourceId, String>,
    links: &Links<'_>,
) -> Vec<Plan> {
    let docs = crate::conservation::census_sources(s, scope);
    let mut groups = BTreeMap::<Slot, BTreeMap<String, RecordDoc<'_>>>::new();
    let mut headings = BTreeMap::<&SourceId, (BTreeSet<String>, BTreeSet<String>)>::new();
    let mut heading = |id: &SourceId| -> (BTreeSet<String>, BTreeSet<String>) {
        let Some((id, src)) = s.sources.get_key_value(id) else {
            return Default::default();
        };
        headings
            .entry(id)
            .or_insert_with(|| {
                let text = texts.get(id).map_or("", String::as_str);
                let first = text.lines().find(|l| !l.trim().is_empty());
                let file = src.uri.rsplit(['/', '\\']).next().unwrap_or_default();
                let head = format!("{}\n{file}\n{}", src.title, first.unwrap_or_default());
                (record_keys(&head), record_keys(text))
            })
            .clone()
    };
    let mut coordinates = BTreeMap::new();
    for (k, readings) in &index.slots {
        if k.period.is_empty()
            || !matches!(k.kind, "stock" | "flow")
            || !k.per.is_empty()
            || !k.net_of.is_empty()
        {
            continue;
        }
        for r in readings {
            let shared = Slot {
                record: None,
                kind: "",
                dim: Dim::default(),
                basis: String::new(),
                entity: links.of(&k.entity).clone(),
                metric: summed_metric(&k.metric, &r.m.metric),
                ..k.clone()
            };
            let summary = aggregate(&k.metric);
            let group = groups.entry(shared).or_default();
            let Some(source) = s.statements.get(&r.m.statement).and_then(only_source) else {
                continue;
            };
            let Some(doc) = docs.get(source) else {
                continue;
            };
            if !extensive(index.quotient.effective_unit(r.m))
                || r.exact.is_none()
                || r.coarse.is_none()
            {
                continue;
            }
            coordinates.insert(&r.m.id, k);
            // The role parser excludes keys in the metric itself. Keep those rows
            // separate when a single source prints several labelled amounts.
            let row = k.record.clone().or_else(|| {
                if summary {
                    return None;
                }
                let ids = crate::role::keys(&r.m.metric, &[]);
                if ids.len() == 1 {
                    ids.into_iter().next()
                } else {
                    None
                }
            });
            let entry = group.entry(format!("{doc:?}/{row:?}")).or_default();
            entry.readings.push(r);
            entry.entities.insert(&k.entity);
            entry.summary |= matches!(r.role, crate::role::Role::Aggregate(_))
                || (summary && k.record.is_none());
        }
    }
    let mut out = Vec::new();
    for (slot, mut docs_here) in groups {
        if docs_here.len() < 3 {
            continue;
        }
        // An identifier of the subject itself is not a record key.
        let own: BTreeSet<_> = links
            .members(&slot.entity)
            .flat_map(|id| record_keys(crate::causal::name(s, id)))
            .collect();
        // A record plan requires a total and at least two distinct records.
        // Inspect passages and headings only once that structural condition holds.
        for d in docs_here.values_mut() {
            let mut sources = BTreeSet::new();
            for r in &d.readings {
                let st = &s.statements[&r.m.statement];
                if d.summary
                    && let Some(terms) = record_expression(s, r)
                {
                    d.deductions.extend(
                        terms
                            .into_iter()
                            .filter_map(|(key, minus)| minus.then_some(key)),
                    );
                }
                for ev in st.evidence.iter().filter(|e| e.stance == Stance::Supports) {
                    match &r.role {
                        crate::role::Role::Record(key) => {
                            d.quoted.insert(key.canonical.clone());
                        }
                        crate::role::Role::Aggregate(keys) => {
                            d.quoted.extend(keys.iter().cloned());
                            d.quoted.extend(record_keys(&ev.quote));
                        }
                        crate::role::Role::Scalar => {
                            let ids = record_keys(&r.m.metric);
                            let quoted = record_keys(&ev.quote);
                            if ids.len() == 1 && ids.is_subset(&quoted) {
                                d.quoted.extend(ids);
                            } else {
                                d.quoted.extend(quoted);
                            }
                        }
                        crate::role::Role::Unresolved => continue,
                    }
                    if sources.insert(&ev.source) {
                        let (head, all) = heading(&ev.source);
                        d.heading.extend(head);
                        d.all.extend(all);
                        if d.summary {
                            record_listing(
                                texts
                                    .get(&ev.source)
                                    .map_or(st.text.as_str(), String::as_str),
                                &mut d.bounded,
                                &mut d.deductions,
                            );
                        }
                    }
                }
            }
            for keys in [&mut d.quoted, &mut d.heading, &mut d.all] {
                keys.retain(|k| !own.contains(k));
            }
        }
        if let Some(plan) = record_plan(
            s,
            index,
            links,
            &slot,
            &docs_here,
            &coordinates,
            &mut heading,
        ) {
            out.push(plan);
        }
    }
    out
}

fn record_plan(
    s: &State,
    index: &Index<'_>,
    links: &Links<'_>,
    slot: &Slot,
    docs: &BTreeMap<String, RecordDoc<'_>>,
    coordinates: &BTreeMap<&MeasurementId, &Slot>,
    heading: &mut impl FnMut(&SourceId) -> (BTreeSet<String>, BTreeSet<String>),
) -> Option<Plan> {
    let families: BTreeSet<&str> = docs
        .values()
        .flat_map(|d| d.quoted.iter().chain(&d.heading))
        .map(|k| key_family(k))
        .collect();
    // The family that gives the most documents a key of their own.
    let mut best: Option<(usize, &str, BTreeSet<&str>)> = None;
    let mut tied = false;
    for family in families {
        let keyed: BTreeMap<&str, (&String, bool)> = docs
            .iter()
            .filter(|(_, d)| !d.summary)
            .filter_map(|(id, d)| Some((id.as_str(), d.key(family)?)))
            .collect();
        let mut summary_listed = BTreeSet::new();
        let mut has_summary = false;
        for (id, d) in docs {
            if keyed.contains_key(id.as_str()) {
                continue;
            }
            let keys: BTreeSet<&String> = d
                .all
                .iter()
                .chain(&d.quoted)
                .filter(|k| key_family(k) == family)
                .collect();
            if d.summary || keys.len() >= 2 {
                has_summary = true;
                summary_listed.extend(keys);
            }
        }
        if !has_summary {
            continue;
        }
        let all_near_fam = keyed.values().all(|(_, near)| *near);
        let keyed_keys: BTreeSet<&String> = keyed.values().map(|(k, _)| *k).collect();
        // Skip filename-only families (`doc000..doc002`) unless the summary explicitly names
        // every member key, so bare file names never shadow genuine quoted record keys.
        if !all_near_fam && (summary_listed.is_empty() || !keyed_keys.is_subset(&summary_listed)) {
            continue;
        }
        let distinct = keyed_keys.len();
        let members: BTreeSet<&str> = keyed.into_keys().collect();
        match &best {
            Some((n, _, _)) if *n > distinct => {}
            Some((n, _, old)) if *n == distinct => tied |= *old != members,
            _ => {
                best = Some((distinct, family, members));
                tied = false;
            }
        }
    }
    let (count, family, _) = best?;
    if tied || count < 2 {
        return None;
    }
    let deductions: BTreeSet<_> = docs
        .values()
        .flat_map(|d| d.deductions.iter().cloned())
        .collect();
    let mut records = BTreeMap::<&String, Vec<&Reading<'_>>>::new();
    let mut all_near = true;
    let mut summaries = Vec::new();
    let mut listed = deductions.clone();
    for d in docs.values() {
        // Check `d.summary` BEFORE `d.key(family)` so keyed subtotals (`Subtotal (VCH-03)`)
        // never enter `records` and double-count their components.
        if !d.summary
            && let Some((key, near)) = d.key(family)
        {
            records.entry(key).or_default().extend(&d.readings);
            all_near &= near;
            continue;
        }
        if !d.summary {
            let mut secondary = d.quoted.intersection(&deductions);
            if let Some(key) = secondary.next() {
                if secondary.next().is_some() {
                    return None;
                }
                records.entry(key).or_default().extend(&d.readings);
                continue;
            }
        }
        let keys: BTreeSet<_> = d
            .all
            .iter()
            .chain(&d.quoted)
            .filter(|k| key_family(k) == family)
            .cloned()
            .collect();
        if d.summary || keys.len() >= 2 {
            summaries.extend(&d.readings);
            listed.extend(keys);
        }
    }
    if records
        .values()
        .flatten()
        .chain(&summaries)
        .any(|r| ledger::unsafe_part(s, r))
    {
        return None;
    }
    let total = Leg::hull(&summaries).ok()?;
    let agree = summaries
        .iter()
        .try_fold(summaries.first()?.exact?, |v, r| v.meet(r.exact?).ok()?)
        .is_some();
    if !agree {
        return None;
    }
    let dst = *coordinates.get(&summaries.first()?.m.id)?;
    if summaries.iter().any(|r| {
        coordinates
            .get(&r.m.id)
            .is_none_or(|k| k.basis != dst.basis || k.dim != dst.dim || k.kind != dst.kind)
    }) {
        return None;
    }
    let expression = record_expression(s, summaries.first()?).filter(|terms| {
        terms.keys().eq(records.keys().copied())
            && summaries
                .iter()
                .all(|r| record_expression(s, r).as_ref() == Some(terms))
    });
    let mut extras = BTreeSet::new();
    let mut quoted = BTreeSet::new();
    let mut legs = Vec::new();
    for (name, copies) in &records {
        let src = *coordinates.get(&copies.first()?.m.id)?;
        let mut namespaces = BTreeSet::new();
        for r in copies {
            let k = *coordinates.get(&r.m.id)?;
            if k.dim != src.dim || k.basis != src.basis || k.kind != src.kind {
                return None;
            }
            if let crate::role::Role::Record(key) = &r.role {
                // Issuer IDs are document-local. Keep the printed namespace case-sensitive.
                namespaces.insert((index.quotient.entity(&key.issuer), &key.namespace));
            }
        }
        if namespaces.len() > 1 {
            return None;
        }
        let mut leg = Leg::hull(copies).ok()?;
        leg.record_key = Some((*name).clone());
        if expression.as_ref().map_or_else(
            || deductions.contains(*name),
            |terms| terms.get(*name) == Some(&true),
        ) {
            if leg.fine.lo.n >= 0 {
                if copies.iter().any(|r| r.m.raw.trim_start().starts_with('+')) {
                    return None;
                }
                leg.fine = leg.fine.neg().ok()?;
                leg.coarse = leg.coarse.neg().ok()?;
            } else if leg.fine.hi.n > 0 {
                return None;
            }
            leg.deducted = true;
            quoted.insert(format!("{name} is deducted in the stated expression"));
        }
        let cited = (expression.is_some() || listed.contains(*name))
            && copies.iter().all(|r| index.quotient.basis_printed(r.m))
            && (dst.basis.is_empty()
                || summaries.iter().all(|r| index.quotient.basis_printed(r.m)));
        quoted.extend(leg.transport(s, index, src, dst, cited, &mut extras).ok()?);
        legs.push(leg);
    }
    let repeats_total = legs
        .iter()
        .any(|l| l.fine.meet(total.fine).ok().flatten().is_some());
    let one_figure = legs
        .iter()
        .try_fold(legs.first()?.fine, |v, l| v.meet(l.fine).ok()?)
        .is_some();
    let checked: BTreeSet<String> = records.keys().map(|k| (*k).clone()).collect();
    // Never form a RecordKeys rollup solely from bare file names unless the summary explicitly
    // references the record keys; also block identical-figure restatements when unlisted.
    if (!all_near && (listed.is_empty() || !checked.is_subset(&listed)))
        || repeats_total
        || (one_figure && listed.is_empty())
    {
        return None;
    }
    // Records that name this quantity but have no usable period are expected and unchecked.
    let mut expected = checked.clone();
    for (id, p) in &index.placed {
        if matches!(p.place, quantity::Place::Dated(_))
            || links.of(&p.home.entity) != &slot.entity
            || s.measurements
                .get(*id)
                .is_none_or(|m| summed_metric(&p.home.metric, &m.metric) != slot.metric)
        {
            continue;
        }
        let Some(source) = s
            .measurements
            .get(*id)
            .and_then(|m| s.statements.get(&m.statement))
            .and_then(only_source)
        else {
            continue;
        };
        let mut keys = heading(source).0;
        keys.retain(|k| key_family(k) == family);
        if keys.len() == 1 {
            expected.extend(keys);
        }
    }
    let source = only_source(&s.statements[&summaries.first()?.m.statement])?;
    let self_contained = records
        .values()
        .flatten()
        .chain(&summaries)
        .all(|r| only_source(&s.statements[&r.m.statement]) == Some(source));
    let bounded = docs.values().any(|d| d.bounded.contains(family));
    let closed = expected == checked
        && (((expression.is_some() || bounded) && !listed.is_empty() && listed == checked)
            || (self_contained && listed.is_subset(&checked)));
    expected.extend(listed);
    let unit = index
        .quotient
        .effective_unit(summaries.first()?.m)
        .to_owned();
    let used: BTreeSet<EntityId> = docs
        .values()
        .flat_map(|d| d.entities.iter().map(|id| (*id).clone()))
        .collect();
    let signed =
        units::currency_shape(&unit) || total.fine.hi.n < 0 || legs.iter().any(|l| l.fine.lo.n < 0);
    let direction = if signed { "signed" } else { "non-negative" };
    let membership = format!(
        "the records {} are separate {direction} parts of the stated total",
        checked.iter().cloned().collect::<Vec<_>>().join(", ")
    );
    let mut premises: Vec<_> = links.premise(&used).into_iter().chain(extras).collect();
    if closed && (bounded || self_contained) {
        // Membership, signs, and a unique printed rate are documented here.
        // Keep each inferred basis or alias link as a separate premise.
        let detail = std::iter::once(membership)
            .chain(quoted)
            .collect::<Vec<_>>()
            .join(". ");
        if let Some(first) = premises.first_mut() {
            *first = format!("{detail}. {first}");
        } else {
            premises.push(detail);
        }
    } else {
        premises.insert(0, membership);
        premises.extend(quoted);
    }
    let whole = records.values().flatten().chain(&summaries).all(|r| {
        (r.m.lo - r.m.hi).abs() < 1e-12
            && r.m.lo.fract().abs() < 1e-9
            && r.m.hi.fract().abs() < 1e-9
    });
    Some(Plan {
        title: format!("Records of {}", quantity::label(s, slot)),
        licence: RollupLicence::RecordKeys,
        total,
        legs,
        expected: expected.len(),
        closed,
        signed,
        exact: whole && (bare_count(&unit) || count_noun(&unit)),
        unit,
        premises,
        record_keys: checked.into_iter().collect(),
        solved: false,
        certify: false,
    })
}

#[derive(Clone, Copy)]
struct Node<'a> {
    k: &'a Slot,
    r: &'a Reading<'a>,
    support: &'a [Reading<'a>],
    fine: BoxQ,
    coarse: BoxQ,
}
impl Node<'_> {
    fn m(&self) -> &Measurement {
        self.r.m
    }
}

/// Each edge carries a license. `owner` names a statement printing an
/// equation, if there is one. Otherwise the result carries its structural rule.
struct Law {
    passport: Option<LawPassport>,
    nonnegative: Vec<usize>,
    title: String,
    result: usize,
    terms: Vec<(usize, i8)>,
    kind: LawKind,
    owner: Option<StatementId>,
    premise: Option<String>,
}
impl Law {
    fn vars(&self) -> impl Iterator<Item = usize> + '_ {
        std::iter::once(self.result).chain(self.terms.iter().map(|&(i, _)| i))
    }
}

struct Frame<'a> {
    nodes: Vec<Node<'a>>,
    ids: BTreeMap<&'a Slot, usize>,
    // Keep ambiguous keys in the lookup. Filtering them out before testing
    // uniqueness can turn an ambiguous license into an apparent singleton.
    by_name: BTreeMap<(&'a EntityId, &'a str, &'a str), Vec<&'a Slot>>,
}

impl<'a> Frame<'a> {
    fn new(index: &'a Index<'a>, report: &mut Report) -> Self {
        let mut nodes = Vec::new();
        let mut ids = BTreeMap::new();
        let mut by_name = BTreeMap::<_, Vec<_>>::new();
        for (k, readings) in &index.slots {
            if k.period.is_empty() {
                continue;
            }
            by_name
                .entry((&k.entity, k.period.as_str(), k.metric.as_str()))
                .or_default()
                .push(k);
            let Some(r) = readings.first() else {
                continue;
            };
            let intersect = |first: Option<BoxQ>, bound: fn(&Reading<'_>) -> Option<BoxQ>| {
                readings[1..]
                    .iter()
                    .try_fold(first?, |v, next| v.meet(bound(next)?).ok().flatten())
            };
            let Some(fine) = intersect(r.exact, |v| v.exact) else {
                continue;
            };
            let Some(coarse) = intersect(r.coarse, |v| v.coarse) else {
                report.slots_lost_to_agreement += usize::from(readings.len() > 1);
                continue;
            };
            ids.insert(k, nodes.len());
            nodes.push(Node {
                k,
                r,
                support: readings,
                fine,
                coarse,
            });
        }
        Self {
            nodes,
            ids,
            by_name,
        }
    }

    fn named<'b>(&'b self, base: &'b Slot, metric: &'b str) -> impl Iterator<Item = &'a Slot> + 'b {
        self.by_name
            .get(&(&base.entity, &base.period, metric))
            .into_iter()
            .flatten()
            .copied()
            .filter(move |k| k.arm == base.arm && k.cohort == base.cohort)
    }

    fn equivalent(&self, base: &Slot, entity: &EntityId) -> Option<usize> {
        self.by_name
            .get(&(entity, base.period.as_str(), base.metric.as_str()))?
            .iter()
            .find(|k| k.record == base.record && k.dim == base.dim && k.same_definition(base))
            .and_then(|k| self.ids.get(*k).copied())
    }

    fn statements(&self, vars: impl IntoIterator<Item = usize>) -> Vec<StatementId> {
        vars.into_iter()
            .flat_map(|i| self.nodes[i].support.iter().map(|r| r.m.statement.clone()))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    fn whole_counts(&self, index: &Index<'_>, parts: &BTreeSet<usize>, total: usize) -> bool {
        parts.iter().chain([&total]).all(|&j| {
            self.nodes[j].support.iter().all(|r| {
                let unit = index.quotient.effective_unit(r.m);
                (bare_count(unit) || count_noun(unit))
                    && (r.m.lo - r.m.hi).abs() < 1e-12
                    && r.m.lo.fract().abs() < 1e-9
                    && r.m.hi.fract().abs() < 1e-9
            })
        })
    }

    /// The rollup of one whole after identifier anchors and bare counts are read with it.
    #[allow(clippy::too_many_arguments)]
    fn linked_rollup(
        &self,
        s: &State,
        scope: Option<&InquiryId>,
        total: usize,
        index: &Index<'_>,
        links: &Links<'_>,
        linked: &Parts,
        expected: usize,
    ) -> Option<(Plan, BTreeSet<usize>)> {
        let n = &self.nodes[total];
        let k = n.k;
        let unit_of = |j: usize| index.quotient.effective_unit(self.nodes[j].m());
        let unit = unit_of(total);
        let parts = linked.get(links.of(&k.entity))?;
        if !extensive(unit) {
            return None;
        }
        // One node per part. Aliases that disagree leave the part unchecked.
        let pick = |hits: Vec<usize>| -> Option<usize> {
            let first = *hits.first()?;
            hits.iter()
                .try_fold(self.nodes[first].fine, |v, &j| {
                    v.meet(self.nodes[j].fine).ok().flatten()
                })
                .map(|_| first)
        };
        let mut found = BTreeMap::<&EntityId, usize>::new();
        let mut other_unit = BTreeMap::<&EntityId, usize>::new();
        let mut transported = BTreeMap::new();
        let mut extras = BTreeSet::new();
        let countable = bare_count(unit) || count_noun(unit);
        let listed_parts: BTreeSet<_> = parts
            .iter()
            .filter(|part| {
                links.members(part).any(|id| {
                    let name = crate::causal::name(s, id).to_lowercase();
                    !name.is_empty()
                        && n.support.iter().any(|r| {
                            s.statements.get(&r.m.statement).is_some_and(|st| {
                                let mentions = |text: &str| {
                                    crate::extract::contains_bounded_literal(
                                        &text.to_lowercase(),
                                        &name,
                                    )
                                };
                                mentions(&st.text)
                                    || st
                                        .evidence
                                        .iter()
                                        .any(|e| e.stance == Stance::Supports && mentions(&e.quote))
                            })
                        })
                })
            })
            .collect();
        for part in parts {
            let same = links
                .members(part)
                .filter_map(|e| self.equivalent(k, e))
                .collect::<Vec<_>>();
            if !same.is_empty() {
                found.extend(pick(same).map(|j| (part, j)));
                continue;
            }
            let hits: Vec<_> = links
                .members(part)
                .flat_map(|e| index.of_entity(e))
                .filter(|(o, _)| {
                    o.period == k.period
                        && o.metric == k.metric
                        && o.kind == k.kind
                        && o.net_of == k.net_of
                        && o.per == k.per
                        && o.arm == k.arm
                        && o.cohort == k.cohort
                        && o.record.is_none()
                        && (o.basis != k.basis || o.dim != k.dim)
                        && (!countable || o.dim == k.dim)
                })
                .collect();
            if !hits.is_empty() {
                let [(src, _)] = hits.as_slice() else {
                    return None;
                };
                let j = *self.ids.get(*src)?;
                let mut leg = Leg::node(&self.nodes[j]);
                let cited = (listed_parts.contains(part)
                    || n.support.iter().any(|r| {
                        matches!(&r.role, crate::role::Role::Aggregate(keys) if keys.contains(
                        &crate::role::canonical_key(crate::causal::name(s, part))))
                    }))
                    && self.nodes[j]
                        .support
                        .iter()
                        .all(|r| index.quotient.basis_printed(r.m))
                    && (k.basis.is_empty()
                        || n.support.iter().all(|r| index.quotient.basis_printed(r.m)));
                let rate = leg.transport(s, index, src, k, cited, &mut extras).ok()?;
                extras.extend(rate);
                transported.insert(j, leg);
                found.insert(part, j);
                continue;
            }
            if !countable {
                continue;
            }
            let hits = links
                .members(part)
                .flat_map(|e| index.of_entity(e))
                .filter(|(o, _)| o.dim != k.dim && o.same_definition(k))
                .filter_map(|(o, _)| self.ids.get(o).copied())
                .filter(|&j| {
                    bare_count(unit_of(j)) != bare_count(unit) && {
                        bare_count(unit_of(j)) || count_noun(unit_of(j))
                    }
                })
                .collect::<Vec<_>>();
            other_unit.extend(pick(hits).map(|j| (part, j)));
        }
        let noun = if other_unit.is_empty() {
            None
        } else {
            let all: Vec<usize> = found
                .values()
                .chain(other_unit.values())
                .copied()
                .chain([total])
                .collect();
            unify_counts(
                all.iter().flat_map(|&j| {
                    self.nodes[j]
                        .support
                        .iter()
                        .map(|r| index.quotient.effective_unit(r.m))
                }),
                all.iter()
                    .flat_map(|&j| self.nodes[j].support.iter().flat_map(|r| [r.m.lo, r.m.hi])),
            )
        };
        if noun.is_some() {
            found.extend(other_unit);
        }
        let ids: BTreeSet<usize> = found
            .iter()
            .filter(|(e, _)| !found.keys().any(|o| o != *e && nested(linked, e, o)))
            .map(|(_, &j)| j)
            .collect();
        if ids.is_empty() {
            return None;
        }
        let exact = (countable || transported.is_empty()) && self.whole_counts(index, &ids, total);
        let signed = !k.net_of.is_empty()
            || units::currency_shape(unit)
            || n.fine.hi.n < 0
            || ids.iter().any(|&j| self.nodes[j].fine.hi.n < 0);
        let mut premises: Vec<_> = extras.into_iter().collect();
        if signed {
            premises.push("the stated parts are signed contributions".into());
        }
        let part_entities: BTreeMap<&EntityId, &EntityId> = ids
            .iter()
            .map(|&j| (links.of(&self.nodes[j].k.entity), &self.nodes[j].k.entity))
            .collect();
        let used = ids
            .iter()
            .chain([&total])
            .map(|&j| self.nodes[j].k.entity.clone())
            .chain(self.link_ends(s, scope, index, links, k, &part_entities))
            .collect();
        premises.extend(links.premise(&used));
        if let Some(noun) = noun {
            premises.push(format!("the counts without a unit are {noun}"));
        }
        let counted = noun.is_some() || count_noun(unit);
        let currency = |u: &str| units::currency_shape(u);
        if !counted
            && !signed
            && (!k.net_of.is_empty()
                || currency(unit)
                || k.dim.custom.keys().any(|c| currency(c))
                || k.dim == Dim::default())
        {
            premises.push("unobserved parts are assumed non-negative".into());
        }
        let names: BTreeSet<_> = part_entities
            .keys()
            .map(|id| crate::causal::name(s, id))
            .collect();
        let listed = countable
            && listed_parts.len() == found.len()
            && found.keys().all(|id| listed_parts.contains(id));
        let closed = ids.len() == expected
            && names.len() == ids.len()
            && (listed
                || n.support.iter().all(|r| {
                    s.statements.get(&r.m.statement).is_some_and(|st| {
                        st.evidence
                            .iter()
                            .filter(|e| e.stance == Stance::Supports)
                            .any(|e| {
                                let Some(rhs) = e
                                    .quote
                                    .split_once(&r.m.raw)
                                    .and_then(|(_, tail)| tail.trim_start().strip_prefix('='))
                                else {
                                    return false;
                                };
                                let operands =
                                    rhs.trim_end_matches(['.', ' ']).split('+').map(str::trim);
                                operands.clone().count() == names.len()
                                    && operands.collect::<BTreeSet<_>>() == names
                            })
                    })
                }));
        let plan = Plan {
            title: format!(
                "Parts of {} {}",
                crate::causal::name(s, &k.entity),
                k.metric
            ),
            licence: RollupLicence::PartOf,
            total: Leg::node(n),
            legs: ids
                .iter()
                .map(|&j| {
                    transported
                        .get(&j)
                        .cloned()
                        .unwrap_or_else(|| Leg::node(&self.nodes[j]))
                })
                .collect(),
            expected: expected.max(ids.len()),
            closed,
            signed,
            exact,
            unit: noun.unwrap_or(unit).to_owned(),
            premises,
            record_keys: Vec::new(),
            solved: false,
            certify: transported.is_empty() && !signed,
        };
        Some((plan, ids))
    }

    /// Entities under which the part-of links of this whole (both `dst` and `src`) were written,
    /// so every Layer-0 HEIT merge feeding a rollup carries an explicit premise (I1).
    fn link_ends(
        &self,
        s: &State,
        scope: Option<&InquiryId>,
        index: &Index<'_>,
        links: &Links<'_>,
        k: &Slot,
        part_entities: &BTreeMap<&EntityId, &EntityId>,
    ) -> Vec<EntityId> {
        let whole = links.of(&k.entity);
        let mut out = Vec::new();
        for l in s.links.values().filter(|l| {
            l.family == LinkFamily::PartOf
                && !crate::state::inactive(s, &l.statement)
                && crate::horizon::within(s, &l.statement, scope)
        }) {
            let dst = index.quotient.entity(&l.dst);
            if links.of(dst) != whole {
                continue;
            }
            if *dst != k.entity {
                out.push(dst.clone());
            }
            let src = index.quotient.entity(&l.src);
            if let Some(chosen) = part_entities.get(links.of(src))
                && *src != **chosen
            {
                out.push(src.clone());
            }
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn rollups(
        &self,
        s: &State,
        scope: Option<&InquiryId>,
        index: &Index<'_>,
        links: &Links<'_>,
        laws: &mut Vec<Law>,
        plans: &mut Vec<Plan>,
        out: &mut Report,
    ) {
        let partitions = quantity::partitions(s, scope, &index.quotient);
        let mut linked = Parts::new();
        for (whole, parts) in &partitions {
            let whole = links.of(whole);
            for part in parts.iter().map(|p| links.of(p)).filter(|p| *p != whole) {
                linked
                    .entry(whole.clone())
                    .or_default()
                    .insert(part.clone());
            }
        }
        for (i, n) in self.nodes.iter().enumerate() {
            let k = n.k;
            if !matches!(k.kind, "stock" | "flow") || !k.per.is_empty() {
                continue;
            }
            let whole = links.of(&k.entity);
            let expected = linked.get(whole).map_or(0, |parts| {
                parts
                    .iter()
                    .filter(|e| !parts.iter().any(|o| o != *e && nested(&linked, e, o)))
                    .count()
            });
            let mut direct = BTreeSet::new();
            if linked.get(whole).is_some_and(|kids| {
                kids.iter().any(|id| {
                    links
                        .members(id)
                        .flat_map(|e| index.of_entity(e))
                        .any(|(child, rs)| {
                            child.period == k.period
                                && child.metric == k.metric
                                && rs.iter().any(|r| ledger::unsafe_part(s, r))
                        })
                })
            }) {
                continue;
            }
            let wider = if linked.contains_key(whole) && can_parent(n, &linked, whole, s) {
                self.linked_rollup(s, scope, i, index, links, &linked, expected)
            } else {
                None
            };
            if extensive(index.quotient.effective_unit(n.m()))
                && let Some(parts) = partitions.get(&k.entity)
                && can_parent(n, &partitions, &k.entity, s)
                && !units::currency_shape(index.quotient.effective_unit(n.m()))
                && k.net_of.is_empty()
                && n.fine.lo.n >= 0
            {
                let present: Vec<(EntityId, usize)> = parts
                    .iter()
                    .filter_map(|e| self.equivalent(k, e).map(|id| (e.clone(), id)))
                    .collect();
                // H3: Drop any part that is transitively part_of another listed part (prevents nested double-counting).
                let children: Vec<_> = present
                    .iter()
                    .filter(|(e, _)| {
                        !present
                            .iter()
                            .any(|(other, _)| other != e && nested(&partitions, e, other))
                    })
                    .map(|&(_, id)| id)
                    .collect();
                if !children.is_empty() && children.iter().all(|&v| self.nodes[v].fine.lo.n >= 0) {
                    // H3: Price partition AtMost at Cost 1 unless the quantity has a non-currency physical dimension.
                    let unit = index.quotient.effective_unit(n.m());
                    let nonneg_licensed = k.net_of.is_empty()
                        && !units::currency_shape(unit)
                        && !n.k.dim.custom.keys().any(|c| units::currency_shape(c))
                        && n.k.dim != Dim::default();
                    let law = Law {
                        passport: None,
                        nonnegative: std::iter::once(i).chain(children.iter().copied()).collect(),
                        title: format!(
                            "Parts of {} {}",
                            crate::causal::name(s, &k.entity),
                            k.metric
                        ),
                        result: i,
                        terms: children.into_iter().map(|j| (j, 1)).collect(),
                        kind: LawKind::AtMost,
                        owner: None,
                        premise: (!nonneg_licensed)
                            .then(|| "unobserved parts are assumed non-negative".into()),
                    };
                    direct = law.terms.iter().map(|&(j, _)| j).collect();
                    let covered = wider
                        .as_ref()
                        .is_some_and(|(plan, ids)| *ids != direct || plan.closed);
                    if !covered
                        && let Ok(delta) = self.difference(&law, false)
                        && delta.hi.n < 0
                        && delta
                            .hi
                            .neg()
                            .and_then(|gap| gap.mul(10.into()))
                            .and_then(|x| x.cmp_checked(n.fine.hi))
                            .is_ok_and(|c| c.is_gt())
                        && let Ok(gap) = delta.neg()
                    {
                        let unit = index.quotient.effective_unit(n.m());
                        if let Ok(gap) = unit_scale(unit).and_then(|v| gap.div(BoxQ::point(v))) {
                            out.residuals.push(Signal{
                                question:format!("What else contributes to {}?",quantity::label(s,k)),
                                arithmetic:format!("The stated parts leave {gap} {unit} unexplained, over 10% of the whole."),
                                interval:gap,statements:self.statements(law.vars()),commitment:None,
                            });
                        }
                    }
                    // The simplex cannot hold a wide sum, but its interval sum is exact.
                    let wide = direct.len() + 1 > certify::MAX_VARS;
                    if !covered {
                        plans.push(Plan {
                            title: law.title.clone(),
                            licence: RollupLicence::PartOf,
                            total: Leg::node(n),
                            legs: direct.iter().map(|&j| Leg::node(&self.nodes[j])).collect(),
                            expected: expected.max(direct.len()),
                            closed: false,
                            signed: false,
                            exact: wide && self.whole_counts(index, &direct, i),
                            unit: unit.to_owned(),
                            premises: law.premise.iter().cloned().collect(),
                            record_keys: Vec::new(),
                            solved: !wide,
                            certify: false,
                        });
                    }
                    if !wide
                        && !wider
                            .as_ref()
                            .is_some_and(|(plan, ids)| plan.closed && *ids == direct)
                    {
                        laws.push(law);
                    }
                }
            }
            if let Some((plan, ids)) = wider
                && (plan.closed || ids != direct)
            {
                plans.push(plan);
            }
            if k.net_of.is_empty() {
                continue;
            }
            let gross = Slot {
                net_of: BTreeSet::new(),
                ..k.clone()
            };
            let Some(&g) = self.ids.get(&gross) else {
                continue;
            };
            let mut terms = vec![(g, 1)];
            let mut signed_deduction = false;
            for name in &k.net_of {
                let key = Slot {
                    metric: index.quotient.key(name),
                    ..gross.clone()
                };
                if let Some(&j) = self.ids.get(&key)
                    && !terms.iter().any(|&(v, _)| v == j)
                {
                    // H4: Accounting parentheses `(1,204)` already carry a negative sign; add instead of double-negating.
                    let sign = if self.nodes[j].fine.hi.n < 0 {
                        signed_deduction = true;
                        1
                    } else {
                        -1
                    };
                    terms.push((j, sign));
                }
            }
            if terms.len() == k.net_of.len() + 1 {
                laws.push(Law {
                    passport: None,
                    nonnegative: Vec::new(),
                    title: format!("Deductions from {}", quantity::label(s, k)),
                    result: i,
                    terms,
                    kind: LawKind::Sum,
                    owner: None,
                    premise: signed_deduction
                        .then(|| "contra deduction was printed with a negative sign".into()),
                });
            }
        }
    }

    fn bridges(
        &self,
        s: &State,
        index: &Index<'_>,
        laws: &mut Vec<Law>,
        stats: &mut AssumptionStats,
        out: &mut Report,
    ) {
        let mut candidates = Vec::new();
        for relax in [false, true] {
            candidates.extend(quantity::trace_bridges(index, relax, |key, leg, one| {
                out.near_miss_ambiguous_leg += 1;
                out.trace.ambiguous(key, leg, one);
            }));
        }
        // The strict projection may be short by a leg already present in
        // the priced projection. Do not ask for the same observation again.
        let covered: BTreeSet<_> = candidates
            .iter()
            .filter(|b| b.missing().is_empty())
            .map(|b| (b.window.clone(), b.series.clone()))
            .collect();
        for b in candidates {
            if !b.missing().is_empty() {
                out.near_miss_missing_leg += 1;
                let mut relaxed = b.series.clone();
                relaxed.basis = crate::facet::reality(&relaxed.basis)
                    .into_iter()
                    .collect::<Vec<_>>()
                    .join(" ");
                if covered.contains(&(b.window.clone(), relaxed)) {
                    continue;
                }
                out.trace.bridge(&b, None);
                continue;
            }
            let lookup = |name: &str| self.ids.get(b.slots.get(name)?).copied();
            let Some(result) = lookup("close") else {
                out.near_miss_missing_leg += 1;
                out.trace.ambiguous(
                    &Slot {
                        period: b.window.clone(),
                        ..b.series.clone()
                    },
                    "close",
                    false,
                );
                continue;
            };
            let outflow_signed = lookup("outflow").is_some_and(|j| self.nodes[j].fine.hi.n < 0);
            let terms: Option<Vec<_>> = b
                .required()
                .iter()
                .copied()
                .filter(|name| *name != "close")
                .chain(b.slots.contains_key("reval").then_some("reval"))
                .map(|name| {
                    let sign = if name == "outflow" && !outflow_signed {
                        -1
                    } else {
                        1
                    };
                    Some((lookup(name)?, sign))
                })
                .collect();
            let Some(terms) = terms else {
                stats.ambiguous += 1;
                out.near_miss_ambiguous_leg += 1;
                for &leg in b.slots.keys().filter(|&&leg| lookup(leg).is_none()) {
                    out.trace.ambiguous(
                        &Slot {
                            period: b.window.clone(),
                            ..b.series.clone()
                        },
                        leg,
                        false,
                    );
                }
                continue;
            };
            if outflow_signed && !b.merged_legs.is_empty() {
                stats.multi_assumption_suppressed += 1;
                continue;
            }
            let premise = if outflow_signed {
                Some("outflow was printed with a negative sign".into())
            } else if !b.merged_legs.is_empty() {
                Some(format!(
                    "multiple synonym {} labels had overlapping values",
                    b.merged_legs.join(", ")
                ))
            } else {
                None
            };
            let mut law = Law {
                passport: None,
                nonnegative: ["inflow", "outflow"]
                    .into_iter()
                    .filter(|&name| !(name == "outflow" && outflow_signed))
                    .filter_map(lookup)
                    .collect(),
                title: format!(
                    "Closing {} for {} ({})",
                    b.metric,
                    crate::causal::name(s, &b.entity),
                    b.window
                ),
                result,
                terms,
                kind: LawKind::Sum,
                owner: None,
                premise,
            };
            let bases: BTreeSet<_> = law.vars().map(|i| self.nodes[i].k.basis.as_str()).collect();
            if bases.len() > 2 || (bases.len() == 2 && law.premise.is_some()) {
                stats.multi_assumption_suppressed += 1;
                out.near_miss_basis_split += 1;
                out.trace
                    .bridge(&b, Some(bases.into_iter().map(str::to_owned).collect()));
                continue;
            }
            if bases.len() == 2 {
                let mut sources = BTreeMap::new();
                let independent = law.vars().all(|i| {
                    let n = self.nodes[i];
                    let Some(source) = s
                        .statements
                        .get(&n.m().statement)
                        .and_then(only_source)
                        .and_then(|id| s.sources.get(id))
                    else {
                        return false;
                    };
                    let basis = n.k.basis.as_str();
                    sources
                        .insert(source.text_sha256.as_str(), basis)
                        .is_none_or(|prior| prior == basis)
                });
                if !independent || sources.len() < 2 {
                    out.trace
                        .bridge(&b, Some(bases.into_iter().map(str::to_owned).collect()));
                    continue;
                }
                let notes: Vec<_> = bases
                    .into_iter()
                    .map(|k| if k.is_empty() { "(unstated)" } else { k })
                    .collect();
                law.premise = Some(format!("basis: {} vs {}", notes[0], notes[1]));
            }
            laws.push(law);
        }
    }

    fn difference(&self, law: &Law, coarse: bool) -> Checked<BoxQ> {
        self.expression(law, coarse, None)?.sub(if coarse {
            self.nodes[law.result].coarse
        } else {
            self.nodes[law.result].fine
        })
    }

    fn expression(
        &self,
        law: &Law,
        coarse: bool,
        substitution: Option<(usize, BoxQ)>,
    ) -> Checked<BoxQ> {
        let value = |i: usize| {
            if let Some((id, replacement)) = substitution
                && id == i
            {
                return replacement;
            }
            if coarse {
                self.nodes[i].coarse
            } else {
                self.nodes[i].fine
            }
        };
        let mut lhs = if law.kind == LawKind::Product {
            BoxQ::point(Rat::ONE)
        } else {
            BoxQ::ZERO
        };
        for &(i, sign) in &law.terms {
            let v = value(i);
            lhs = match (law.kind, sign) {
                (LawKind::Product, 1) => lhs.mul(v)?,
                (LawKind::Product, -1) => lhs.div(v)?,
                (_, 1) => lhs.add(v)?,
                (_, -1) => lhs.sub(v)?,
                _ => return Err(Stop::Invalid),
            };
        }
        Ok(lhs)
    }

    #[allow(clippy::too_many_arguments)]
    fn printed(
        &self,
        s: &State,
        owners: &ledger::Owners<'_>,
        scope: Option<&InquiryId>,
        index: &Index<'_>,
        laws: &mut Vec<Law>,
        out: &mut Report,
        stats: &mut AssumptionStats,
    ) {
        let mut anchors = BTreeMap::<&StatementId, Vec<&Slot>>::new();
        for n in &self.nodes {
            for r in n.support {
                if s.laws.contains_key(&r.m.statement) {
                    anchors.entry(&r.m.statement).or_default().push(n.k);
                }
            }
        }
        for (owner, printed) in &s.laws {
            if !within(s, owner, scope) {
                continue;
            }
            let Some(st) = s.statements.get(owner) else {
                continue;
            };
            for p in printed.iter().filter(|p| p.licensed_by(st)) {
                let names: Vec<_> = std::iter::once(&p.result)
                    .chain(p.operands.iter().map(|(_, name)| name))
                    .map(|x| index.quotient.key(x))
                    .collect();
                let mut contexts: Vec<_> = anchors
                    .get(owner)
                    .into_iter()
                    .flatten()
                    .copied()
                    .filter(|k| names.contains(&k.metric))
                    .collect();
                // A formula may be printed on its own line. In that case two
                // named amounts in the same source must independently identify
                // one context. Do not import an equation by label alone.
                if contexts.is_empty()
                    && let Some(doc) = only_source(st)
                {
                    let dates: BTreeSet<_> = st
                        .evidence
                        .iter()
                        .filter(|e| e.stance == Stance::Supports)
                        .flat_map(|e| crate::period::tokens(&e.quote))
                        .map(|t| t.period.key())
                        .collect();
                    contexts.extend(
                        self.nodes
                            .iter()
                            .filter(|n| {
                                names.contains(&n.k.metric)
                                    && (dates.is_empty()
                                        || dates.len() == 1 && dates.contains(&n.k.period))
                                    && n.support.iter().any(|r| {
                                        s.statements.get(&r.m.statement).and_then(only_source)
                                            == Some(doc)
                                    })
                            })
                            .map(|n| n.k),
                    );
                    let keyed = p.kind == LawKind::Sum
                        && p.operands
                            .iter()
                            .all(|(_, op)| !crate::role::keys(op, &[]).is_empty());
                    if keyed {
                        contexts.retain(|k| {
                            k.metric == names[0]
                                && k.record.is_none()
                                && p.operands.iter().all(|(_, op)| {
                                    self.nodes
                                        .iter()
                                        .any(|n| owners.operand(n, k, &names[0], op))
                                })
                        });
                    }
                    if !keyed
                        && contexts
                            .iter()
                            .map(|k| &k.metric)
                            .collect::<BTreeSet<_>>()
                            .len()
                            < 2
                    {
                        continue;
                    }
                }
                if p.kind == LawKind::Sum
                    && contexts
                        .iter()
                        .any(|k| k.metric == names[0] && k.record.is_none())
                {
                    contexts.retain(|k| k.metric == names[0] && k.record.is_none());
                }
                let Some(&base) = contexts.first() else {
                    continue;
                };
                if contexts.iter().any(|k| {
                    k.entity != base.entity
                        || k.period != base.period
                        || k.basis != base.basis
                        || k.arm != base.arm
                        || k.cohort != base.cohort
                }) {
                    stats.ambiguous += 1;
                    continue;
                }
                let mut vars = Vec::new();
                let mut ambiguous = Vec::new();
                for (at, name) in names.iter().enumerate() {
                    let mut hits = self
                        .named(base, name)
                        .filter(|k| k.basis == base.basis && (at != 0 || k.record.is_none()));
                    let id = match hits.next() {
                        None if at > 0 && p.kind == LawKind::Sum => {
                            let op = &p.operands[at - 1].1;
                            let mut candidates = self.nodes.iter().enumerate().filter(|(_, n)| {
                                owners.operand(n, base, &names[0], op)
                                    || (n.k.entity == base.entity
                                        && n.k.period == base.period
                                        && n.k.metric == *name
                                        && n.k.record.is_none()
                                        && n.k.arm == base.arm
                                        && n.k.cohort == base.cohort
                                        && n.k.net_of == base.net_of
                                        && n.k.basis != base.basis
                                        && !n.k.basis.is_empty()
                                        && !base.basis.is_empty()
                                        && facet::reality(&n.k.basis).is_empty()
                                        && facet::reality(&base.basis).is_empty())
                            });
                            let first = candidates.next().map(|(i, _)| i);
                            if candidates.next().is_some() {
                                ambiguous.push(at);
                            }
                            first
                        }
                        None => None,
                        Some(k) => {
                            let id = self.ids.get(k).copied();
                            if hits.next().is_some() || id.is_none() {
                                ambiguous.push(at);
                            }
                            id
                        }
                    };
                    vars.push(id);
                }
                let known: Vec<_> = vars.iter().flatten().copied().collect();
                if !ambiguous.is_empty()
                    || known.iter().collect::<BTreeSet<_>>().len() != known.len()
                {
                    stats.ambiguous += 1;
                    for &at in &ambiguous {
                        let one_short = ambiguous.len() == 1
                            && vars.iter().enumerate().all(|(i, v)| i == at || v.is_some())
                            && known.iter().collect::<BTreeSet<_>>().len() == known.len();
                        out.trace.printed(base, p, &names, at, true, one_short);
                    }
                    for (at, v) in vars.iter().enumerate() {
                        if v.is_none() && !ambiguous.contains(&at) {
                            out.trace.printed(base, p, &names, at, false, false);
                        }
                    }
                    continue;
                }
                if p.kind != LawKind::Product
                    && known.iter().any(|&i| {
                        let k = self.nodes[i].k;
                        k.dim != base.dim
                            || k.per != base.per
                            || (k.kind != base.kind
                                && !(p.kind == LawKind::Sum
                                    && matches!(k.kind, "stock" | "flow")
                                    && matches!(base.kind, "stock" | "flow")
                                    && extensive(index.quotient.effective_unit(self.nodes[i].m()))
                                    && known.iter().all(|&j| {
                                        extensive(index.quotient.effective_unit(self.nodes[j].m()))
                                    })))
                    })
                {
                    continue;
                }
                let foreign: BTreeSet<_> = known
                    .iter()
                    .map(|&i| &self.nodes[i].k.basis)
                    .filter(|b| **b != base.basis)
                    .collect();
                if !foreign.is_empty()
                    && (foreign.len() != 1
                        || known.len() != vars.len()
                        || known.iter().any(|&i| {
                            let n = self.nodes[i];
                            n.support.iter().any(|r| !index.quotient.basis_printed(r.m))
                                || (n.k.basis != base.basis
                                    && (crate::induced::stage_veto(s, index, n.k, &base.basis)
                                        || crate::induced::stage_veto(s, index, base, &n.k.basis)))
                        }))
                {
                    continue;
                }
                if known.len() != vars.len() {
                    for (at, v) in vars.iter().enumerate() {
                        if v.is_none() {
                            out.trace.printed(
                                base,
                                p,
                                &names,
                                at,
                                false,
                                known.len() + 1 == vars.len(),
                            );
                        }
                    }
                    if known.len() + 1 == vars.len()
                        && let Some(at) = vars.iter().position(Option::is_none)
                        && p.kind != LawKind::AtMost
                        && let Ok(signal) = self.missing(p, &vars, at, index)
                    {
                        out.missing.push(signal);
                    }
                    continue;
                }
                let terms: Vec<_> = known[1..]
                    .iter()
                    .zip(&p.operands)
                    .map(|(&j, (sign, _))| (j, *sign))
                    .collect();
                if p.kind == LawKind::Product {
                    let dim = terms.iter().try_fold(Dim::default(), |d, (j, sign)| {
                        let factor = &self.nodes[*j].k.dim;
                        if *sign == 1 {
                            units::dim_product(&d, factor)
                        } else {
                            units::dim_product(&d, &units::dim_inverse(factor)?)
                        }
                    });
                    if dim.as_ref() != Some(&self.nodes[known[0]].k.dim) {
                        continue;
                    }
                }
                // A non-refining channel can only witness an exact identity.
                // It cannot flag its own mismatch or supply a missing value.
                let premise = if let Some(&basis) = foreign.first() {
                    let refinement = base
                        .basis
                        .split_whitespace()
                        .all(|w| basis.split_whitespace().any(|v| v == w));
                    if !refinement {
                        let sum = terms.iter().try_fold(Rat::ZERO, |acc, &(i, sign)| {
                            let value = self.nodes[i].fine.mid()?;
                            if sign == 1 {
                                acc.add(value)
                            } else {
                                acc.sub(value)
                            }
                        });
                        if terms.len() < 2
                            || terms.iter().any(|&(i, _)| self.nodes[i].k.basis != *basis)
                            || !sum.is_ok_and(|v| self.nodes[known[0]].fine.mid() == Ok(v))
                        {
                            continue;
                        }
                    }
                    Some(format!("printed basis: {basis} vs {}", base.basis))
                } else {
                    None
                };
                out.trace.quoted.push((
                    p.clone(),
                    known.iter().map(|&j| self.nodes[j].k.clone()).collect(),
                ));
                let law = Law {
                    passport: None,
                    nonnegative: Vec::new(),
                    title: format!("Printed balance for {} ({})", p.result, base.period),
                    result: known[0],
                    terms,
                    kind: p.kind,
                    owner: Some(owner.clone()),
                    premise,
                };
                if law.kind == LawKind::AtMost
                    && let [(input, 1)] = law.terms.as_slice()
                {
                    out.thresholds.push((
                        self.nodes[*input].m().id.clone(),
                        self.nodes[law.result].m().id.clone(),
                    ));
                }
                laws.push(law);
            }
        }
    }

    /// Solve for the sole unknown before any follow-up. A bound with no
    /// finite endpoint on one side cannot be presented as a closed interval.
    fn missing(
        &self,
        p: &PrintedLaw,
        vars: &[Option<usize>],
        at: usize,
        index: &Index<'_>,
    ) -> Checked<Signal> {
        let product = p.kind == LawKind::Product;
        let mut v = if product {
            BoxQ::point(Rat::ONE)
        } else {
            BoxQ::ZERO
        };
        let sign = |j: usize| if j == 0 { -1 } else { p.operands[j - 1].0 };
        for (j, &id) in vars.iter().enumerate() {
            let Some(id) = id else {
                continue;
            };
            let value = self.nodes[id].fine;
            v = match (product, sign(j) == sign(at)) {
                (true, true) => v.div(value)?,
                (true, false) => v.mul(value)?,
                (false, true) => v.sub(value)?,
                (false, false) => v.add(value)?,
            };
        }
        let name = if at == 0 {
            &p.result
        } else {
            &p.operands[at - 1].1
        };
        let unit = if product {
            "in canonical units"
        } else {
            let n = self.nodes[*vars.iter().flatten().next().ok_or(Stop::Invalid)?];
            let unit = index.quotient.effective_unit(n.r.m);
            v = v.div(BoxQ::point(unit_scale(unit)?))?;
            unit
        };
        let mut statements = self.statements(vars.iter().flatten().copied());
        if !statements.contains(&p.statement) {
            statements.push(p.statement.clone());
        }
        let digest = crate::store::sha256_hex(
            format!("onto.balance.v1\0{name}\0{unit}\0{v}\0{statements:?}").as_bytes(),
        );
        Ok(Signal {
            question: format!("What value is missing for {name}?"),
            arithmetic: format!("The printed equation requires {name} in {v} {unit}."),
            interval: v,
            statements,
            commitment: Some(digest),
        })
    }

    /// Only substitute another quoted value of the same variable, with the
    /// same status. Never sweep a hypothetical range to manufacture a flip.
    // A threshold can consume the result of a printed expression. Propagate
    // one changed input through that expression only when the original
    // reading agrees with it, and the threshold contains no other use of
    // its inputs. Structural roll-ups never become decision thresholds.
    fn live_flips(&self, s: &State, laws: &[Law], out: &mut Report) {
        let printed = || {
            laws.iter()
                .filter(|l| l.owner.is_some() && l.premise.is_none())
        };
        let mut definitions = BTreeMap::<usize, Vec<&Law>>::new();
        for law in printed().filter(|l| l.kind != LawKind::AtMost) {
            definitions.entry(law.result).or_default().push(law);
        }
        for threshold in printed().filter(|l| l.kind == LawKind::AtMost) {
            self.flips(s, threshold, None, out);
            for &(result, _) in &threshold.terms {
                let Some([definition]) = definitions.get(&result).map(Vec::as_slice) else {
                    continue;
                };
                if !definition
                    .terms
                    .iter()
                    .any(|(i, _)| threshold.vars().any(|x| x == *i))
                    && self
                        .difference(definition, false)
                        .is_ok_and(|d| d.sign() == 0)
                {
                    self.flips(s, threshold, Some(definition), out);
                }
            }
        }
    }

    fn flips(&self, s: &State, threshold: &Law, definition: Option<&Law>, out: &mut Report) {
        let Ok(before) = self.difference(threshold, false) else {
            return;
        };
        if before.sign() == 0 {
            return;
        }
        let input = definition.unwrap_or(threshold);
        for &(var, _) in &input.terms {
            let n = self.nodes[var];
            for key in self.named(n.k, &n.k.metric) {
                if key.basis == n.k.basis
                    || facet::reality(&key.basis) != facet::reality(&n.k.basis)
                    || *key
                        != (Slot {
                            basis: key.basis.clone(),
                            ..n.k.clone()
                        })
                {
                    continue;
                }
                let Some(&alt) = self.ids.get(key) else {
                    continue;
                };
                let other = self.nodes[alt];
                let printed = |n: Node<'_>| {
                    s.statements.get(&n.m().statement).is_some_and(|st| {
                        st.evidence.iter().any(|e| {
                            e.stance == Stance::Supports
                                && crate::extract::contains_bounded_literal(&e.quote, &n.m().raw)
                        })
                    })
                };
                if !printed(n) || !printed(other) {
                    continue;
                }
                let changed = self
                    .expression(input, false, Some((var, other.fine)))
                    .and_then(|v| match definition {
                        Some(rule) => self.expression(threshold, false, Some((rule.result, v))),
                        None => Ok(v),
                    });
                let Ok(after) = changed.and_then(|v| v.sub(self.nodes[threshold.result].fine))
                else {
                    continue;
                };
                if after.sign() != -before.sign() {
                    continue;
                }
                let mut statements =
                    self.statements(threshold.vars().chain(input.vars()).chain([alt]));
                for owner in [threshold.owner.as_ref(), input.owner.as_ref()]
                    .into_iter()
                    .flatten()
                {
                    if !statements.contains(owner) {
                        statements.push(owner.clone());
                    }
                }
                let (low, high) = if before.sign() < 0 {
                    (n, other)
                } else {
                    (other, n)
                };
                let show = |n: Node<'_>| {
                    format!(
                        "{} ({})",
                        n.m().raw,
                        if n.k.basis.is_empty() {
                            "unspecified basis"
                        } else {
                            &n.k.basis
                        }
                    )
                };
                out.flips.push(Signal {
                    question: format!("Which reading of {} applies?", n.k.metric),
                    arithmetic: format!(
                        "Using {} stays below {}. Using {} exceeds it.",
                        show(low),
                        self.nodes[threshold.result].m().raw,
                        show(high)
                    ),
                    statements,
                    interval: after,
                    commitment: None,
                });
            }
        }
    }

    fn arithmetic(&self, law: &Law, index: &Index<'_>) -> Checked<String> {
        let n = self.nodes[law.result];
        let unit = index.quotient.effective_unit(n.r.m);
        let scale = unit_scale(unit)?;
        let total = n.fine.mid()?.div(scale)?;
        let mut expr = String::new();
        let product = law.kind == LawKind::Product;
        let mut got = if product { Rat::ONE } else { Rat::ZERO };
        for (pos, &(i, sign)) in law.terms.iter().enumerate() {
            let x = self.nodes[i].fine.mid()?;
            let v = if product { x } else { x.div(scale)? };
            let (op, next) = match (product, sign) {
                (true, 1) => (" × ", got.mul(v)?),
                (true, -1) => (" / ", got.div(v)?),
                (false, 1) => (" + ", got.add(v)?),
                _ => (" - ", got.sub(v)?),
            };
            if pos > 0 {
                expr.push_str(op);
            } else if sign < 0 {
                expr.push_str(if product { "1 / " } else { "-" });
            }
            expr.push_str(&v.to_string());
            got = next;
        }
        if product && scale != Rat::ONE {
            expr = format!("({expr}) / {scale}");
            got = got.div(scale)?;
        }
        let cmp = if law.kind == LawKind::AtMost {
            ">"
        } else {
            "!="
        };
        Ok(format!("{expr} = {got} {cmp} {total} {unit}"))
    }

    fn tables(
        &self,
        s: &State,
        tables: &[crate::table::Identity],
        index: &Index<'_>,
        laws: &mut Vec<Law>,
        out: &mut Report,
        stats: &mut AssumptionStats,
    ) {
        let docs = |i: usize| -> BTreeSet<SourceId> {
            self.nodes[i]
                .support
                .iter()
                .filter_map(|r| {
                    s.statements
                        .get(&r.m.statement)
                        .and_then(only_source)
                        .cloned()
                })
                .collect()
        };
        let mut seen = BTreeSet::new();
        for t in tables {
            let summary = index.quotient.key(&t.result);
            let shape = |slot: &Slot| Slot {
                period: String::new(),
                ..slot.clone()
            };
            // A second extraction or a corroborating document cannot erase
            // the original row. Require one unambiguous column in this block.
            let column = |i: usize| -> Option<usize> {
                let n = self.nodes[i];
                let mut columns = BTreeSet::new();
                for r in n.support {
                    let st = s.statements.get(&r.m.statement)?;
                    for e in &st.evidence {
                        if e.stance != Stance::Supports
                            || e.source != t.source
                            || (e.span.start as usize) < t.start
                            || e.span.end as usize > t.end
                        {
                            continue;
                        }
                        for row in e.quote.lines().filter_map(crate::grounding::table_cells) {
                            if index
                                .quotient
                                .key(row[0].trim_matches('*').trim_end_matches(':'))
                                == n.k.metric
                            {
                                columns.extend(row.iter().skip(1).enumerate().filter_map(
                                    |(j, v)| (v.trim_matches('*') == r.m.raw).then_some(j),
                                ));
                            }
                        }
                    }
                }
                (columns.len() == 1)
                    .then(|| columns.first().copied())
                    .flatten()
            };
            let mut anchors = BTreeMap::<Slot, BTreeSet<String>>::new();
            for (i, n) in self
                .nodes
                .iter()
                .enumerate()
                .filter(|(_, n)| n.k.metric == summary)
            {
                if column(i).is_some() {
                    anchors
                        .entry(shape(n.k))
                        .or_default()
                        .insert(n.k.period.clone());
                }
            }
            for (i, n) in self
                .nodes
                .iter()
                .enumerate()
                .filter(|(_, n)| n.k.metric == summary)
            {
                if !matches!(n.k.kind, "stock" | "flow") || !n.k.per.is_empty() {
                    continue;
                }
                let Some(periods) = anchors.get(&shape(n.k)) else {
                    continue;
                };
                let Some(witnessed) = periods.get(&n.k.period).or_else(|| {
                    if periods.len() == 1 {
                        periods.first()
                    } else {
                        None
                    }
                }) else {
                    continue;
                };
                let terms: Option<Vec<_>> = t
                    .parts
                    .iter()
                    .map(|p| {
                        let k = Slot {
                            metric: index.quotient.key(p),
                            ..n.k.clone()
                        };
                        Some((*self.ids.get(&k)?, 1))
                    })
                    .collect();
                let Some(terms) = terms else { continue };
                let ids: Vec<_> = std::iter::once(i)
                    .chain(terms.iter().map(|&(j, _)| j))
                    .collect();
                if ids.iter().collect::<BTreeSet<_>>().len() != ids.len() {
                    continue;
                }
                let mut common = docs(i);
                for &(j, _) in &terms {
                    let support = docs(j);
                    common.retain(|id| support.contains(id));
                }
                let Some(doc) = common.get(&t.source).or_else(|| common.first()) else {
                    continue;
                };
                let passport = LawPassport {
                    witnessed_doc: t.source.clone(),
                    witnessed_period: witnessed.clone(),
                    applied_doc: doc.clone(),
                    applied_period: n.k.period.clone(),
                };
                let price = passport.assumption_cost();
                if price == 0 {
                    let Some(col) = column(i) else { continue };
                    if ids.iter().any(|&j| column(j) != Some(col)) {
                        continue;
                    }
                }
                let title = format!("Table total for {} ({})", t.result, n.k.period);
                if !seen.insert((ids, price)) {
                    continue;
                }
                out.passports.push((title.clone(), passport.clone()));
                if price > 1 {
                    stats.multi_assumption_suppressed += 1;
                    continue;
                }
                let premise = if doc != &t.source {
                    Some(format!(
                        "The table identity for {} in [{}] also applies to [{}]",
                        t.result, t.source, doc
                    ))
                } else if *witnessed != n.k.period {
                    Some(format!(
                        "The table identity for {} in {} also applies in {}",
                        t.result, witnessed, n.k.period
                    ))
                } else {
                    None
                };
                laws.push(Law {
                    title,
                    result: i,
                    terms,
                    kind: LawKind::Sum,
                    owner: None,
                    premise,
                    passport: Some(passport),
                    nonnegative: Vec::new(),
                });
            }
        }
    }

    fn solve(
        &self,
        laws: &[&Law],
        index: &Index<'_>,
        out: &mut Report,
        stats: &mut AssumptionStats,
    ) -> Checked<()> {
        let ids: Vec<_> = laws
            .iter()
            .flat_map(|l| l.vars())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let vars = ids.len();
        let position: BTreeMap<_, _> = ids.iter().enumerate().map(|(i, &v)| (v, i)).collect();
        let quotes: Vec<_> = ids
            .iter()
            .map(|&v| self.nodes[v].m().statement.clone())
            .chain(laws.iter().filter_map(|l| l.owner.clone()))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let group = |id: &StatementId| quotes.binary_search(id).map_err(|_| Stop::Invalid);
        let proof_laws: Vec<_> = laws
            .iter()
            .enumerate()
            .map(|(i, l)| {
                // Structural relationships and transfers have no owning quote.
                // A real quote must never stand in for the relationship itself.
                let group = l
                    .owner
                    .as_ref()
                    .map(group)
                    .transpose()?
                    .unwrap_or(quotes.len() + i);
                Ok(ProofLaw {
                    group,
                    result: position[&l.result],
                    title: l.title.clone(),
                    passport: l.passport.clone(),
                    premise: l.premise.clone(),
                })
            })
            .collect::<Checked<_>>()?;
        let nonnegative = laws
            .iter()
            .flat_map(|l| &l.nonnegative)
            .map(|i| position[i])
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let rollups: Vec<_> = laws
            .iter()
            .map(|l| Rollup {
                parent: position[&l.result],
                offset: Rat::ZERO,
                children: l
                    .terms
                    .iter()
                    .map(|(i, sign)| (position[i], Rat::integer(*sign as i128)))
                    .collect(),
            })
            .collect();
        // A tree proof uses the same row order as the independent checker.
        // Group ids only track quote ownership and do not enter the algebra.
        let system = |coarse: bool| -> Checked<(Vec<Row>, Vec<BoxQ>)> {
            let bounds: Vec<_> = ids
                .iter()
                .map(|&v| {
                    if coarse {
                        self.nodes[v].coarse
                    } else {
                        self.nodes[v].fine
                    }
                })
                .collect();
            let mut rows = Vec::new();
            for (j, &v) in ids.iter().enumerate() {
                rows.extend(Row::bounds(
                    j,
                    bounds[j],
                    group(&self.nodes[v].m().statement)?,
                )?);
            }
            for ((law, r), meta) in laws.iter().zip(&rollups).zip(&proof_laws) {
                let mut terms = vec![(r.parent, Rat::ONE)];
                for &(j, c) in &r.children {
                    terms.push((j, c.neg()?));
                }
                let pair = Row::new(terms, Rat::ZERO, meta.group).equality()?;
                if law.kind == LawKind::AtMost {
                    rows.push(pair[1].clone());
                } else {
                    rows.extend(pair);
                }
            }
            Ok((rows, bounds))
        };
        let (rows, bounds) = system(false)?;
        let mut phase = Phase::Unknown(Stop::Invalid);
        if laws.iter().all(|l| l.kind == LawKind::Sum) {
            phase = certify::solve_tree(&bounds, &rollups);
        }
        if matches!(
            phase,
            Phase::Unknown(Stop::Invalid | Stop::Limit | Stop::Ambiguous)
        ) {
            if laws.len() > 1 {
                out.coupled += 1;
            }
            phase = certify::solve_phase1(vars, &rows);
        } else {
            out.trees += 1;
        }
        let dual = match phase {
            Phase::Point(point) if certify::verify_point(vars, &rows, &point) => {
                out.checked += 1;
                return Ok(());
            }
            Phase::Empty(d) if certify::verify_dual(vars, &rows, &d) => d,
            Phase::Unknown(reason) => return Err(reason),
            _ => return Err(Stop::Invalid),
        };
        let iis = certify::minimize_iis(vars, &rows, &dual)?;
        if !certify::verify_iis(vars, &rows, &iis) {
            return Err(Stop::Invalid);
        }
        let support: BTreeSet<_> = iis.groups.iter().copied().collect();
        let (stress, _) = system(true)?;
        let stress: Vec<_> = stress
            .into_iter()
            .filter(|r| support.contains(&r.group))
            .collect();
        let fragile = match certify::solve_support(vars, &stress) {
            Phase::Point(_) => true,
            Phase::Empty(d) if certify::verify_dual(vars, &stress, &d) => false,
            Phase::Unknown(reason) => return Err(reason),
            _ => return Err(Stop::Invalid),
        };
        let used: Vec<_> = ids
            .iter()
            .copied()
            .filter(|&i| group(&self.nodes[i].m().statement).is_ok_and(|g| support.contains(&g)))
            .collect();
        let statements: Vec<_> = self
            .statements(used.iter().copied())
            .into_iter()
            .chain(support.iter().filter_map(|&g| quotes.get(g).cloned()))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let witnesses = ids.iter().map(|&v| self.statements([v])).collect();
        let variables = ids.iter().map(|&v| self.nodes[v].m().id.clone()).collect();
        let (title, arithmetic) = if let [l] = laws {
            (l.title.clone(), self.arithmetic(l, index)?)
        } else {
            let names: Vec<_> = laws
                .iter()
                .zip(&proof_laws)
                .filter(|(_, l)| support.contains(&l.group))
                .map(|(l, _)| self.nodes[l.result].k.metric.as_str())
                .collect();
            (
                format!("Linked balances for {}", names.join(", ")),
                format!(
                    "These {} readings and relationships cannot balance together. Each omission restores feasibility.",
                    support.len()
                ),
            )
        };
        let proof = LinearProof {
            variables,
            witnesses,
            laws: proof_laws,
            nonnegative,
            quotes,
            rows,
            iis,
        };
        out.checked += 1;
        self.record(
            Finding {
                passport: laws.iter().find_map(|l| l.passport.clone()),
                title,
                arithmetic,
                measurements: used
                    .iter()
                    .flat_map(|&v| self.nodes[v].support.iter().map(|r| r.m.id.clone()))
                    .collect(),
                statements,
                assumption_cost: 0,
                assumptions: laws.iter().filter_map(|l| l.premise.clone()).collect(),
                proof: Some(proof),
            },
            &used,
            fragile,
            out,
            stats,
        );
        Ok(())
    }

    fn record(
        &self,
        mut f: Finding,
        used: &[usize],
        fragile: bool,
        out: &mut Report,
        stats: &mut AssumptionStats,
    ) {
        if used.is_empty() {
            return;
        }
        if used
            .iter()
            .all(|&i| self.nodes[i].support.iter().all(|r| facet::header(r.m)))
        {
            stats.doc_header_only += 1;
            f.assumptions.push(facet::DOC_ASSUMPTION.into());
        }
        if fragile {
            stats.rounding_dependent += 1;
            f.assumptions.push(facet::ROUNDING_ASSUMPTION.into());
        }
        if f.assumptions.len() > 1 {
            stats.multi_assumption_suppressed += 1;
            return;
        }
        f.assumption_cost = f.assumptions.len() as u8;
        out.findings.push(f);
    }

    fn product(
        &self,
        l: &Law,
        index: &Index<'_>,
        out: &mut Report,
        stats: &mut AssumptionStats,
    ) -> Checked<()> {
        let gap = self.difference(l, false)?;
        let coarse = self.difference(l, true)?;
        out.checked += 1;
        if gap.sign() == 0 {
            return Ok(());
        }
        let mut statements = self.statements(l.vars());
        if let Some(st) = &l.owner
            && !statements.contains(st)
        {
            statements.push(st.clone());
        }
        if l.vars().count() + usize::from(l.owner.is_some()) > certify::MAX_PROOF_GROUPS {
            return Err(Stop::Limit);
        }
        self.record(
            Finding {
                passport: l.passport.clone(),
                title: l.title.clone(),
                arithmetic: self.arithmetic(l, index)?,
                measurements: l
                    .vars()
                    .flat_map(|i| self.nodes[i].support.iter().map(|r| r.m.id.clone()))
                    .collect(),
                statements,
                assumption_cost: 0,
                assumptions: Vec::new(),
                proof: None,
            },
            &l.vars().collect::<Vec<_>>(),
            coarse.sign() == 0,
            out,
            stats,
        );
        Ok(())
    }

    fn run(&self, laws: &[Law], index: &Index<'_>, out: &mut Report, stats: &mut AssumptionStats) {
        let mut incident = BTreeMap::<usize, Vec<usize>>::new();
        let mut pending = BTreeSet::new();
        for (j, l) in laws.iter().enumerate() {
            // A relaxed edge cannot lend its premise to any other edge.
            if l.kind == LawKind::Product {
                if let Err(reason) = self.product(l, index, out, stats) {
                    out.stopped(reason);
                }
            } else if l.premise.is_some() {
                if let Err(reason) = self.solve(&[l], index, out, stats) {
                    out.stopped(reason);
                }
            } else {
                pending.insert(j);
                for v in l.vars() {
                    incident.entry(v).or_default().push(j);
                }
            }
        }
        while let Some(initial) = pending.pop_first() {
            let mut queue = vec![initial];
            let mut component = Vec::new();
            while let Some(i) = queue.pop() {
                component.push(&laws[i]);
                for v in laws[i].vars() {
                    queue.extend(
                        incident
                            .remove(&v)
                            .into_iter()
                            .flatten()
                            .filter(|j| pending.remove(j)),
                    );
                }
            }
            if let Err(reason) = self.solve(&component, index, out, stats) {
                out.stopped(reason);
                // A capped component can still contain a small, independently
                // checkable obstruction. No inference from the cap itself.
                if component.len() > 1 {
                    for l in component {
                        if self.difference(l, false).is_ok_and(|v| v.sign() != 0)
                            && let Err(reason) = self.solve(&[l], index, out, stats)
                        {
                            out.stopped(reason);
                        }
                    }
                }
            }
        }
    }
}

pub(crate) fn analyze(
    s: &State,
    scope: Option<&InquiryId>,
    index: &Index<'_>,
    texts: &BTreeMap<SourceId, String>,
    stats: &mut AssumptionStats,
) -> Report {
    analyze_subset(s, scope, index, texts, stats, None)
}

pub(crate) fn analyze_subset(
    s: &State,
    scope: Option<&InquiryId>,
    index: &Index<'_>,
    texts: &BTreeMap<SourceId, String>,
    stats: &mut AssumptionStats,
    affected: Option<&BTreeSet<MeasurementId>>,
) -> Report {
    let mut out = Report::default();
    let frame = Frame::new(index, &mut out);
    let mut laws = Vec::new();
    let links = Links::new(s, scope, index);
    let mut plans = Vec::new();
    frame.rollups(s, scope, index, &links, &mut laws, &mut plans, &mut out);
    plans.extend(record_plans(s, scope, index, texts, &links));
    let owners = ledger::Owners::new(s, scope, index, texts);
    ledger::extend(&owners, index, &frame, &mut plans);
    frame.bridges(s, index, &mut laws, stats, &mut out);
    frame.printed(s, &owners, scope, index, &mut laws, &mut out, stats);
    frame.live_flips(s, &laws, &mut out);
    out.tables = crate::table::discover(texts);
    let tables = std::mem::take(&mut out.tables);
    frame.tables(s, &tables, index, &mut laws, &mut out, stats);
    out.tables = tables;
    if let Some(touched) = affected {
        laws.retain(|law| {
            law.vars().any(|v| {
                frame.nodes[v]
                    .support
                    .iter()
                    .any(|r| touched.contains(&r.m.id))
            })
        });
        plans.retain(|p| p.touches(touched));
    }
    out.trace.bound_laws = laws.len() + plans.iter().filter(|p| !p.solved).count();
    frame.run(&laws, index, &mut out, stats);
    for plan in &plans {
        if let Err(reason) = plan.settle(&mut out, stats)
            && !plan.solved
        {
            out.stopped(reason);
        }
    }
    ledger::cross_check(&owners, index, &frame, &plans, &laws, &mut out);
    if affected.is_none() {
        crate::induced::analyze(s, index, &mut out);
    }
    out.status = if out.checked > 0 {
        crate::conservation::Coverage::Checked
    } else {
        crate::conservation::Coverage::NotChecked
    };
    out
}

#[cfg(test)]
mod wave_a_tests {
    use super::*;

    #[test]
    fn printed_ranges_require_matching_prefixes_and_a_bounded_span() {
        for sep in [" through ", " to ", "–", "-", " - "] {
            let keys = record_keys(&format!("AB-01{sep}ab-04"));
            assert!(keys.contains("ab-2") && keys.contains("ab-3"));
        }
        assert!(!record_keys("AB-01 through CD-04").contains("ab-2"));
        assert!(!record_keys("AB-01 through AB-102").contains("ab-2"));
        assert!(record_keys("AB-01 through AB-101").contains("ab-100"));
    }

    #[test]
    fn record_wrapper_and_printed_contraction_share_a_stem() {
        let stem = |raw: &str| summed_metric(&crate::horizon::normalized(raw), raw);
        for label in [
            "Total audited albe beta",
            "Invoice AB-02 albe beta",
            "alpha beta (albe)",
            "credit note CD-01 adjustment (deduction from albe beta)",
        ] {
            assert_eq!(stem(label), "albe beta", "{label}");
        }
        assert_eq!(
            stem("Domestic voucher V-01 flux"),
            stem("Consolidated flux total")
        );
    }

    #[test]
    fn reverse_alias_membership_is_sorted_and_scoped_to_its_class() {
        let s = State::default();
        let id = |x: &str| EntityId(x.into());
        let links = Links::from_roots(
            &s,
            BTreeMap::from([(id("y"), id("b")), (id("d"), id("a")), (id("c"), id("a"))]),
        );
        assert_eq!(
            links.members(&id("a")).cloned().collect::<Vec<_>>(),
            [id("a"), id("c"), id("d")]
        );
        assert_eq!(
            links.members(&id("z")).cloned().collect::<Vec<_>>(),
            [id("z")]
        );
        assert_eq!(links.of(&id("y")), &id("b"));
    }

    #[test]
    fn borrowed_slot_lookup_requires_the_complete_definition_and_dimension() {
        let base = Slot {
            record: None,
            entity: EntityId("left".into()),
            metric: "mass".into(),
            period: "2025".into(),
            basis: "reported".into(),
            net_of: BTreeSet::from(["fees".into()]),
            kind: "stock",
            per: String::new(),
            arm: "a".into(),
            cohort: "first".into(),
            dim: crate::units::parse_unit("kg").unwrap().dim,
        };
        let dest = Slot {
            entity: EntityId("right".into()),
            ..base.clone()
        };
        let frame = Frame {
            nodes: Vec::new(),
            ids: BTreeMap::from([(&dest, 7)]),
            by_name: BTreeMap::from([(
                (&dest.entity, dest.period.as_str(), dest.metric.as_str()),
                vec![&dest],
            )]),
        };
        assert_eq!(frame.equivalent(&base, &dest.entity), Some(7));
        for other in [
            Slot {
                dim: crate::units::parse_unit("m").unwrap().dim,
                ..base.clone()
            },
            Slot {
                basis: String::new(),
                ..base.clone()
            },
            Slot {
                net_of: BTreeSet::new(),
                ..base.clone()
            },
            Slot {
                kind: "flow",
                ..base.clone()
            },
            Slot {
                per: "hour".into(),
                ..base.clone()
            },
            Slot {
                arm: String::new(),
                ..base.clone()
            },
            Slot {
                cohort: String::new(),
                ..base.clone()
            },
        ] {
            assert_eq!(frame.equivalent(&other, &dest.entity), None);
        }
    }
}
