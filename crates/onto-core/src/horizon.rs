//! Search coverage, anomalous observations and decision-sensitive counterfactuals.
use crate::{
    causal,
    discover::{EpistemicTag, Finding},
    lens,
    model::*,
    period::{self, Cal},
    quantity::{self, Place, Placed},
    quotient::name_key,
    score,
    state::inactive,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum Coverage {
    Unsearched,
    SearchedEmpty,
    Observed,
}
pub fn coverage(s: &State, q: &InquiryId) -> Coverage {
    let mut empty = false;
    for (_, _, r) in &s.receipts {
        if r.inquiry.as_ref() != Some(q) || r.error.is_some() || r.query.trim().is_empty() {
            continue;
        }
        if !r.hits.is_empty() {
            return Coverage::Observed;
        }
        empty = true;
    }
    for (_, r) in &s.searches {
        if r.inquiry.as_ref() != Some(q) || r.error.is_some() {
            continue;
        }
        if r.hits > 0 {
            return Coverage::Observed;
        }
        empty = true;
    }
    if empty {
        Coverage::SearchedEmpty
    } else {
        Coverage::Unsearched
    }
}

pub fn blast_radius(s: &State, loss: &StatementId) -> BTreeSet<StatementId> {
    let mut reverse = BTreeMap::<&StatementId, Vec<&StatementId>>::new();
    for st in s.statements.values() {
        for p in st.support_sets.iter().flatten() {
            reverse.entry(p).or_default().push(&st.id)
        }
    }
    let mut lost = BTreeSet::from([loss.clone()]);
    let mut todo = VecDeque::from([loss.clone()]);
    while let Some(id) = todo.pop_front() {
        for &child in reverse.get(&id).into_iter().flatten() {
            if lost.contains(child) || inactive(s, child) {
                continue;
            }
            let st = &s.statements[child];
            let direct = st.evidence.iter().any(|e| {
                e.stance == Stance::Supports
                    && s.sources
                        .get(&e.source)
                        .is_some_and(|src| src.origin.can_be_evidence())
            });
            let alt = st.support_sets.iter().any(|set| {
                !set.is_empty()
                    && set.iter().all(|p| {
                        s.statements.contains_key(p) && !lost.contains(p) && !inactive(s, p)
                    })
            });
            if !direct && !alt {
                lost.insert(child.clone());
                todo.push_back(child.clone());
            }
        }
    }
    lost.remove(loss);
    lost
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct NumericConflict {
    #[serde(skip)]
    pub(crate) sources: [Option<MeasurementId>; 2],
    pub entity: EntityId,
    pub entity_name: String,
    pub metric: String,
    pub unit: String,
    pub a: StatementId,
    pub b: StatementId,
    pub reading_a: String,
    pub reading_b: String,
    pub cross_cluster: bool,
}

pub(crate) fn normalized(s: &str) -> String {
    if s.is_ascii() {
        let mut key = String::with_capacity(s.len());
        let mut space = false;
        for b in s.bytes() {
            if b.is_ascii_alphanumeric() {
                if space {
                    key.push(' ');
                    space = false;
                }
                key.push(char::from(b.to_ascii_lowercase()));
            } else {
                space = !key.is_empty();
            }
        }
        return key;
    }
    s.trim()
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
/// When an observation holds: a civil range, or a class that no civil range may meet.
#[derive(Debug, Clone, PartialEq, Eq)]
struct When {
    range: (i64, i64),
    /// Empty for civil dates, the exact key for fiscal periods, `atemporal` for specifications.
    class: String,
}

impl When {
    fn class(class: String) -> Self {
        Self {
            range: (i64::MIN, i64::MAX),
            class,
        }
    }
    fn meets(&self, other: &Self) -> bool {
        self.class == other.class && self.range.0 <= other.range.1 && self.range.1 >= other.range.0
    }
}

/// Dates outside the text: validity dates and date qualifiers.
fn stated_dates(st: &Statement) -> (Option<PartialDate>, Option<PartialDate>) {
    let qualifier = |key: &str| st.qualifiers.get(key).cloned().map(PartialDate);
    (
        st.valid_from
            .clone()
            .or_else(|| qualifier("valid_from"))
            .or_else(|| qualifier("year")),
        st.valid_to.clone().or_else(|| qualifier("valid_to")),
    )
}

pub(crate) fn dates_itself(st: &Statement) -> bool {
    let (start, end) = stated_dates(st);
    start.is_some() || end.is_some()
}

/// A stated date as this module can compare it: a civil date, or the class of anything else that
/// dates the statement (`FY2025`, `FY2024/25`).
fn civil(d: Option<PartialDate>, classes: &mut BTreeSet<String>) -> Option<PartialDate> {
    let d = d?;
    if d.to_start_ts().is_some() {
        return Some(d);
    }
    match period::parse_stated(&d.0).map(|p| p.period) {
        Some(p) if p.cal() == Cal::Civil && p.is_calendar() => Some(PartialDate(p.key())),
        Some(p) => {
            classes.insert(p.key());
            None
        }
        None => {
            if period::mentions_date(&d.0) {
                classes.insert(normalized(&d.0));
            }
            None
        }
    }
}

type DateCache<'a> = BTreeMap<&'a str, Vec<period::DateToken>>;

fn period<'a>(st: &'a Statement, dates: &mut DateCache<'a>) -> When {
    let (start, end) = stated_dates(st);
    let mut classes = BTreeSet::new();
    let mut start = civil(start, &mut classes);
    let mut end = civil(end, &mut classes)
        .map(|d| PartialDate(d.0.rsplit("..").next().unwrap_or(&d.0).to_owned()));
    if !classes.is_empty() {
        return When::class(classes.into_iter().collect::<Vec<_>>().join(" "));
    }
    // `CY2025-Q1` is a window with both of its ends in one field.
    if let Some((from, to)) = start.as_ref().and_then(|d| d.0.split_once("..")) {
        let (from, to) = (PartialDate(from.into()), PartialDate(to.into()));
        end = end.or(Some(to));
        start = Some(from);
    }
    if start.is_none() && end.is_none() {
        // An unambiguous year in prose is useful when no date qualifier survived. `FY2025` names
        // a fiscal year, which starts in another month at every company.
        let dates = dates
            .entry(st.text.as_str())
            .or_insert_with(|| period::date_tokens(&st.text));
        let fiscal: BTreeSet<String> = dates
            .iter()
            .filter(|t| t.period.cal() == Cal::Fiscal)
            .map(|t| t.period.key())
            .collect();
        if !fiscal.is_empty() {
            return When::class(fiscal.into_iter().collect::<Vec<_>>().join(" "));
        }
        let years: BTreeSet<i32> = dates
            .iter()
            .flat_map(|t| {
                let last = t.period.closing().unwrap_or(t.period);
                [t.period.year(), last.year()]
            })
            .collect();
        if years.len() == 1 {
            start = years.first().map(|y| PartialDate(format!("{y:04}")));
        }
    }
    if end.is_none()
        && start
            .as_ref()
            .is_some_and(|d| d.0.trim_start_matches('-').len() <= 7)
    {
        end = start.clone();
    }
    When {
        range: (
            start
                .and_then(|d| d.to_start_ts())
                .map_or(i64::MIN, |t| t.0),
            end.and_then(|d| d.to_end_ts()).map_or(i64::MAX, |t| t.0),
        ),
        class: String::new(),
    }
}

/// What makes two readings of one metric comparable besides unit and basis: stock/flow/ratio,
/// items already deducted, and the denominator. An empty string or set means "not stated".
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Definition {
    pub arm: String,
    pub cohort: String,
    pub kind: &'static str,
    pub net_of: BTreeSet<String>,
    pub per: String,
}

impl Definition {
    pub fn of(m: &Measurement) -> Self {
        Self {
            arm: String::new(),
            cohort: String::new(),
            kind: match m.kind {
                QuantityKind::Stock { .. } => "stock",
                QuantityKind::Flow { .. } => "flow",
                QuantityKind::Intensive { .. } => "intensive",
            },
            net_of: m
                .net_of
                .iter()
                .map(|n| normalized(n))
                .filter(|n| !n.is_empty())
                .collect(),
            per: m.denominator().map(normalized).unwrap_or_default(),
        }
    }
    /// An untyped statement can only state these through qualifiers; it never states `kind`.
    fn from_qualifiers(st: &Statement) -> Self {
        let q = |key: &str| {
            st.qualifiers
                .get(key)
                .map(|v| normalized(v))
                .filter(|v| !matches!(v.as_str(), "" | "none" | "unknown" | "n a"))
        };
        Self {
            kind: "",
            arm: q("arm").unwrap_or_default(),
            cohort: q("cohort").unwrap_or_default(),
            net_of: st
                .qualifiers
                .get("net_of")
                .into_iter()
                .flat_map(|v| v.split(';'))
                .map(normalized)
                .filter(|v| !matches!(v.as_str(), "" | "none" | "unknown" | "n a"))
                .collect(),
            per: q("per").or_else(|| q("denominator")).unwrap_or_default(),
        }
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct MeasureKey {
    record: Option<String>,
    entity: EntityId,
    metric: String,
    dim: crate::units::Dim,
    basis: String,
    definition: Definition,
    /// See [`When::class`]. Fiscal, civil and undated numbers of one metric never meet.
    period_class: String,
}
struct Observation<'a> {
    measurement: Option<&'a MeasurementId>,
    st: &'a Statement,
    period: (i64, i64),
    lo: f64,
    hi: f64,
    display: String,
    unit: String,
}

fn obs_bounds(raw: Option<&str>, value: f64, scale: f64) -> (f64, f64) {
    if let Some(r) = raw
        && r.contains('.')
    {
        // Infer any currency/magnitude multiplier already baked into `value` (e.g. "$3.1B" -> value=3.1e9, base=3.1 -> mult=1e9).
        let digits: String = r
            .chars()
            .skip_while(|c| !c.is_ascii_digit())
            .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
            .collect();
        let base_num = digits.replace(',', "").parse::<f64>().ok();
        let mult = match base_num {
            Some(b) if b.abs() > 1e-12 && (value / b).abs() > 1.5 => (value / b).abs(),
            _ => 1.0,
        };
        let (iv, _) = crate::units::rounding_interval(r, value / mult);
        // Shrink by 0.2% of half-ULP so adjacent boundaries (3.1 vs 3.2) stay disjoint,
        // while 3.1B covers 3.14B and 3.1% covers 3.14%.
        let mid = 0.5 * (iv.lo + iv.hi) * mult;
        let half = 0.5 * (iv.hi - iv.lo) * mult * 0.998;
        let a = (mid - half) * scale;
        let b = (mid + half) * scale;
        return (a.min(b), a.max(b));
    }
    let v = value * scale;
    (v, v)
}

fn measurement_period<'a>(
    kind: &QuantityKind,
    st: &'a Statement,
    dates: &mut DateCache<'a>,
) -> When {
    let (from, to) = match kind {
        QuantityKind::Stock { at } | QuantityKind::Intensive { at, .. } => (at, at),
        QuantityKind::Flow { from, to } => (from, to),
    };
    if from.is_none() && to.is_none() {
        return period(st, dates);
    }
    When {
        range: (
            from.as_ref()
                .and_then(PartialDate::to_start_ts)
                .map_or(i64::MIN, |t| t.0),
            to.as_ref()
                .or(from.as_ref())
                .and_then(PartialDate::to_end_ts)
                .map_or(i64::MAX, |t| t.0),
        ),
        class: String::new(),
    }
}

/// When a typed record holds, or `None` when it may not be compared at all.
fn record_when<'a>(
    m: &Measurement,
    st: &'a Statement,
    place: &Place,
    dates: &mut DateCache<'a>,
) -> Option<When> {
    match place {
        Place::Dated(key) => Some(match period::parse_key(key) {
            Some(p) if p.period.cal() != Cal::Civil || !p.period.is_calendar() => {
                When::class(key.clone())
            }
            _ if m.period_note.is_some() => {
                let (from, to) = key.split_once("..").unwrap_or((key, key));
                let at = |d: &str| PartialDate(d.to_owned());
                When {
                    range: (
                        at(from).to_start_ts().map_or(i64::MIN, |t| t.0),
                        at(to).to_end_ts().map_or(i64::MAX, |t| t.0),
                    ),
                    class: String::new(),
                }
            }
            _ => measurement_period(&m.kind, st, dates),
        }),
        Place::Atemporal => Some(When::class("atemporal".into())),
        // A v3.0 record without any date, read as v3.0 read it.
        Place::Unstated => Some(measurement_period(&m.kind, st, dates)),
        Place::Nameplate | Place::Skipped | Place::Underkeyed => None,
    }
}

/// If the same product is written twice with different inputs, its explicit
/// remaining factors identify a common calculation even without an L record.
/// Return the end of the first factor to distinguish it from a repeat in prose.
fn product_input(st: &Statement, m: &crate::units::Measure) -> Option<(EntityId, String, usize)> {
    let (lhs, _) = st.text.split_once('=')?;
    let (prefix, factors) = lhs.split_once(['*', '×'])?;
    if factors.trim().is_empty() {
        return None;
    }
    let first = crate::units::extract_measures(prefix).pop()?;
    if first.value != m.value || first.unit != m.unit {
        return None;
    }
    let name = prefix
        .split(|c: char| !c.is_alphanumeric())
        .rev()
        .find(|x| x != &m.unit && x.len() > 1 && x.chars().all(|c| c.is_uppercase()))?;
    Some((
        EntityId(format!("{name} input")),
        format!(
            "× {}",
            factors.split_whitespace().collect::<Vec<_>>().join(" ")
        ),
        prefix.trim_end().len(),
    ))
}

pub(crate) fn within(s: &State, id: &StatementId, scope: Option<&InquiryId>) -> bool {
    !inactive(s, id)
        && scope.is_none_or(|q| {
            s.inquiry_statements
                .get(q)
                .is_some_and(|set| set.contains(id))
        })
}

pub fn numeric_conflicts(s: &State, scope: Option<&InquiryId>) -> Vec<NumericConflict> {
    let index = quantity::Index::build(s, scope);
    let mut pairs = numeric_conflicts_in(s, scope, &index);
    let headers: BTreeSet<_> = index
        .slots
        .values()
        .flatten()
        .filter(|r| crate::facet::header(r.m))
        .map(|r| &r.m.statement)
        .collect();
    pairs.retain(|c| !headers.contains(&c.a) || !headers.contains(&c.b));
    pairs
}

pub(crate) fn numeric_conflicts_in(
    s: &State,
    scope: Option<&InquiryId>,
    index: &quantity::Index<'_>,
) -> Vec<NumericConflict> {
    use crate::units;
    let roots = causal::canonical_sources(s);
    let q = &index.quotient;
    let placed = &index.placed;
    let mut dates = DateCache::new();
    let mut scans = BTreeMap::new();
    let mut grouped = BTreeMap::<MeasureKey, Vec<Observation<'_>>>::new();
    // Typed records carry the definition of a number. A sentence that repeats the same number
    // must land in the same bucket, so index them by statement and by comparable quantity.
    let mut typed_by_statement = BTreeMap::<&StatementId, Vec<(&Measurement, &Placed)>>::new();
    type Comparable = (EntityId, String, units::Dim, String);
    let mut typed_kinds = BTreeMap::<Comparable, BTreeSet<Definition>>::new();
    for m in s.measurements.values() {
        if !within(s, &m.statement, scope) {
            continue;
        }
        let Some(p) = placed.get(&m.id) else {
            continue;
        };
        typed_by_statement
            .entry(&m.statement)
            .or_default()
            .push((m, p));
        if let Ok(u) = units::parse_unit(q.effective_unit(m)) {
            typed_kinds
                .entry((
                    p.home.entity.clone(),
                    p.home.metric.clone(),
                    u.dim,
                    p.home.basis.clone(),
                ))
                .or_default()
                .insert(p.home.definition.clone());
        }
    }
    let mut associations = BTreeMap::<&StatementId, BTreeSet<(&EntityId, &str)>>::new();
    for l in s.links.values() {
        associations
            .entry(&l.statement)
            .or_default()
            .insert((&l.src, &l.label));
    }
    for (id, entity) in &s.mentions {
        if !associations.contains_key(id)
            || s.statements.get(id).is_some_and(|st| {
                st.qualifiers.contains_key("metric") || st.qualifiers.contains_key("attribute")
            })
        {
            associations
                .entry(id)
                .or_default()
                .insert((entity, "measurement"));
        }
    }
    for (id, st) in &s.statements {
        if !within(s, id, scope) {
            continue;
        }
        let mut subjects = associations.remove(id).unwrap_or_default();
        if subjects.is_empty()
            && !st.text.contains(['*', '×'])
            && !(st.qualifiers.contains_key("metric") || st.qualifiers.contains_key("attribute"))
        {
            continue;
        }
        let spanned = scans
            .entry(st.text.as_str())
            .or_insert_with(|| units::extract_measures_spanned(&st.text));
        let obs = units::observations_from(
            st,
            spanned
                .iter()
                .map(|m| units::Measure {
                    value: m.value,
                    unit: m.unit.clone(),
                })
                .collect(),
        );
        if obs.is_empty() {
            continue;
        }
        let when = period(st, &mut dates);
        let attr = st
            .qualifiers
            .get("metric")
            .or_else(|| st.qualifiers.get("attribute"))
            .filter(|m| !m.trim().is_empty());
        let basis = st
            .qualifiers
            .get("basis")
            .map(|b| name_key(b))
            .unwrap_or_default();
        let product = (subjects.is_empty() && obs.len() == 1)
            .then(|| product_input(st, &obs[0]))
            .flatten();
        if let Some((id, label, _)) = &product {
            subjects.insert((id, label));
        }
        if subjects.is_empty() && attr.is_some() {
            let text = format!(" {} ", normalized(&st.text));
            let found: BTreeSet<_> = s
                .entities
                .values()
                .filter(|e| {
                    !e.name.is_empty() && text.contains(&format!(" {} ", normalized(&e.name)))
                })
                .map(|e| q.entity(&e.id))
                .collect();
            if found.len() == 1
                && let Some(&id) = found.first()
            {
                subjects.insert((id, "measurement"));
            }
        }
        let mut seen = BTreeSet::new();
        for (entity, label) in subjects {
            let entity = q.entity(entity);
            let metric = q.key(attr.map_or(label, String::as_str));
            if !seen.insert((entity, metric.clone())) {
                continue;
            }
            for m in &obs {
                let Ok(u) = units::parse_unit(&m.unit) else {
                    continue;
                };
                let value = m.value * u.scale;
                if !value.is_finite() {
                    continue;
                }
                let mut candidates = spanned.iter().filter(|sp| {
                    sp.unit == m.unit && (sp.value - m.value).abs() <= 1e-9 * m.value.abs().max(1.0)
                });
                let classify = |sp: &units::SpannedMeasure| {
                    crate::role::classify(
                        &st.text,
                        sp.start,
                        &sp.raw,
                        &[causal::name(s, entity), &metric],
                        entity,
                    )
                };
                let occurrence = candidates.next();
                let raw_match = occurrence.map(|sp| sp.raw.as_str());
                let repeat = candidates.next();
                // The only permitted repeat is the same literal as the first factor.
                if let Some(sp) = repeat
                    && (product.as_ref().is_none_or(|(_, _, end)| sp.end != *end)
                        || raw_match != Some(sp.raw.as_str())
                        || candidates.next().is_some())
                {
                    continue;
                }
                let (lo, hi) = obs_bounds(raw_match, m.value, u.scale);
                let names_it =
                    |t: &Measurement| q.entity(&t.entity) == entity && q.key(&t.metric) == metric;
                let own = typed_by_statement.get(id).and_then(|list| {
                    list.iter()
                        .filter(|(t, _)| {
                            units::parse_unit(q.effective_unit(t)).is_ok_and(|tu| {
                                let close = |x: f64| {
                                    (x * tu.scale - value).abs() <= 1e-9 * value.abs().max(1.0)
                                };
                                tu.dim == u.dim && (close(t.lo) || close(t.hi))
                            })
                        })
                        .min_by_key(|(t, _)| !names_it(t))
                });
                let binding = if let Some((_, p)) = own {
                    p.binding.clone()
                } else if let Some(sp) = occurrence {
                    classify(sp)
                } else {
                    crate::role::Binding {
                        role: crate::role::Role::Scalar,
                        op: crate::role::Comparison::Eq,
                        span: None,
                    }
                };
                if !binding.equality() {
                    continue;
                }
                if let Some(sp) = repeat {
                    // Both spans must independently assert the same scalar equality.
                    let factor = classify(sp);
                    if own.is_some()
                        || binding.role != crate::role::Role::Scalar
                        || !factor.equality()
                        || factor.role != binding.role
                    {
                        continue;
                    }
                }
                let mut key = MeasureKey {
                    record: binding.role.record(),
                    entity: entity.clone(),
                    metric: metric.clone(),
                    dim: u.dim,
                    basis: basis.clone(),
                    definition: Definition::default(),
                    period_class: when.class.clone(),
                };
                let mut range = when.range;
                if let Some((t, p)) = own {
                    key.definition = p.home.definition.clone();
                    if names_it(t) {
                        // The sentence and its record state one number of one quantity.
                        key.entity = p.home.entity.clone();
                        key.metric = p.home.metric.clone();
                        if !p.home.basis.is_empty() {
                            key.basis = p.home.basis.clone();
                        }
                    }
                    if t.period_note.is_some() {
                        // What the record may not be compared with, its sentence may not either.
                        let Some(own) = record_when(t, st, &p.place, &mut dates) else {
                            continue;
                        };
                        (range, key.period_class) = (own.range, own.class);
                    } else if p.place == Place::Underkeyed {
                        continue;
                    }
                } else {
                    // No typed record for this number: borrow `kind` only when every typed
                    // record of the same quantity with equal net_of and per agrees on it.
                    let mut d = Definition::from_qualifiers(st);
                    let comparable = (
                        entity.clone(),
                        metric.clone(),
                        key.dim.clone(),
                        basis.clone(),
                    );
                    let kinds: BTreeSet<&'static str> = typed_kinds
                        .get(&comparable)
                        .into_iter()
                        .flatten()
                        .filter(|t| t.net_of == d.net_of && t.per == d.per)
                        .map(|t| t.kind)
                        .collect();
                    if kinds.len() == 1 {
                        d.kind = kinds.first().copied().unwrap_or_default();
                    }
                    key.definition = d;
                }
                let display = format!(
                    "{} {} = {} {}",
                    causal::name(s, entity),
                    metric,
                    m.value,
                    m.unit
                );
                grouped.entry(key).or_default().push(Observation {
                    measurement: own.filter(|(t, _)| names_it(t)).map(|(t, _)| &t.id),
                    st,
                    period: range,
                    lo,
                    hi,
                    display,
                    unit: m.unit.clone(),
                });
            }
        }
    }
    // Also incorporate explicit v2.0 typed `Measurement` records (H3/M3).
    for m in s.measurements.values() {
        if !m.period_grounded || !within(s, &m.statement, scope) {
            continue;
        }
        let (Some(st), Some(p)) = (s.statements.get(&m.statement), placed.get(&m.id)) else {
            continue;
        };
        let Some(when) = record_when(m, st, &p.place, &mut dates) else {
            continue;
        };
        let Ok(u) = units::parse_unit(q.effective_unit(m)) else {
            continue;
        };
        let mid = 0.5 * (m.lo + m.hi) * u.scale;
        if !mid.is_finite() {
            continue;
        }
        if !p.binding.equality() {
            continue;
        }
        let key = MeasureKey {
            record: p.binding.role.record(),
            entity: p.home.entity.clone(),
            metric: p.home.metric.clone(),
            dim: u.dim,
            basis: p.home.basis.clone(),
            definition: p.home.definition.clone(),
            period_class: when.class,
        };
        let display = format!(
            "{} {} = {} ({})",
            causal::name(s, &key.entity),
            key.metric,
            m.raw,
            m.unit
        );
        let (lo, hi) = if let Ok(v) = crate::rat::BoxQ::measurement(m, q.effective_unit(m), false) {
            let v = v.display_interval();
            (v.lo, v.hi)
        } else if (m.hi - m.lo).abs() <= 1e-12 {
            obs_bounds(Some(&m.raw), m.lo, u.scale)
        } else {
            let a = m.lo * u.scale;
            let b = m.hi * u.scale;
            (a.min(b), a.max(b))
        };
        grouped.entry(key).or_default().push(Observation {
            measurement: Some(&m.id),
            st,
            period: when.range,
            lo,
            hi,
            display,
            unit: m.unit.clone(),
        });
    }

    let mut out = Vec::new();
    for (key, mut group) in grouped {
        group.sort_by_key(|x| x.period.0);
        // M3: group values per statement first so two statements stating the exact same
        // transition/set (e.g. "{3.0%, 3.5%}" in both docs) produce ZERO false conflicts.
        let mut by_stmt: BTreeMap<&StatementId, Vec<&Observation<'_>>> = BTreeMap::new();
        for obs in &group {
            by_stmt.entry(&obs.st.id).or_default().push(obs);
        }
        let stmt_groups: Vec<(&StatementId, Vec<&Observation<'_>>)> = by_stmt.into_iter().collect();
        let intervals_overlap = |oa: &Observation<'_>, ob: &Observation<'_>| {
            let mag = oa
                .lo
                .abs()
                .max(oa.hi.abs())
                .max(ob.lo.abs())
                .max(ob.hi.abs())
                .max(1.0);
            let slack = 1e-6 * mag;
            oa.lo <= ob.hi + slack && ob.lo <= oa.hi + slack
        };
        // Emit at most 2 representative disjoint pairs per `(entity, metric, dim, basis)` bucket
        // (1st cross-cluster conflict if any, plus the widest extreme spread) so large vaults
        // stay O(k) instead of O(k^2) while surfacing the most diagnostic discrepancies.
        let mut best_any: Option<(f64, &Observation<'_>, &Observation<'_>, bool)> = None;
        let mut best_cross: Option<(f64, &Observation<'_>, &Observation<'_>)> = None;
        // Fast representative selection when bucket has many statements: compare against min/max anchors
        let anchor_limit = 24usize;
        if stmt_groups.len() > anchor_limit {
            let mut indexed: Vec<(f64, usize)> = stmt_groups
                .iter()
                .enumerate()
                .map(|(idx, (_, g))| {
                    let lo = g.iter().map(|o| o.lo).fold(f64::INFINITY, f64::min);
                    (lo, idx)
                })
                .collect();
            indexed.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut picks: Vec<usize> = indexed.iter().take(12).map(|&(_, i)| i).collect();
            for &(_, i) in indexed.iter().rev().take(12) {
                if !picks.contains(&i) {
                    picks.push(i);
                }
            }
            for (pi, &i) in picks.iter().enumerate() {
                for &j in picks.iter().skip(pi + 1) {
                    let (_, ga) = &stmt_groups[i];
                    let (_, gb) = &stmt_groups[j];
                    let (a0, b0) = (ga[0], gb[0]);
                    if a0.period.0 > b0.period.1 || b0.period.0 > a0.period.1 {
                        continue;
                    }
                    if ga
                        .iter()
                        .any(|oa| gb.iter().any(|ob| intervals_overlap(oa, ob)))
                    {
                        continue;
                    }
                    let spread = (a0.lo - b0.lo).abs();
                    let left = causal::clusters(a0.st, &roots);
                    let right = causal::clusters(b0.st, &roots);
                    let cross = !left.is_empty() && !right.is_empty() && left.is_disjoint(&right);
                    if best_any.as_ref().is_none_or(|b| spread > b.0) {
                        best_any = Some((spread, a0, b0, cross));
                    }
                    if cross && best_cross.as_ref().is_none_or(|b| spread > b.0) {
                        best_cross = Some((spread, a0, b0));
                    }
                }
            }
            let mut emitted_pairs = BTreeSet::new();
            if let Some((_, a0, b0)) = best_cross {
                emitted_pairs.insert((a0.st.id.clone(), b0.st.id.clone()));
                out.push(NumericConflict {
                    sources: [a0.measurement.cloned(), b0.measurement.cloned()],
                    entity: key.entity.clone(),
                    entity_name: causal::name(s, &key.entity).into(),
                    metric: key.metric.clone(),
                    unit: a0.unit.clone(),
                    a: a0.st.id.clone(),
                    b: b0.st.id.clone(),
                    reading_a: a0.display.clone(),
                    reading_b: b0.display.clone(),
                    cross_cluster: true,
                });
            }
            if let Some((_, a0, b0, cross)) = best_any
                && !emitted_pairs.contains(&(a0.st.id.clone(), b0.st.id.clone()))
            {
                out.push(NumericConflict {
                    sources: [a0.measurement.cloned(), b0.measurement.cloned()],
                    entity: key.entity.clone(),
                    entity_name: causal::name(s, &key.entity).into(),
                    metric: key.metric.clone(),
                    unit: a0.unit.clone(),
                    a: a0.st.id.clone(),
                    b: b0.st.id.clone(),
                    reading_a: a0.display.clone(),
                    reading_b: b0.display.clone(),
                    cross_cluster: cross,
                });
            }
            continue;
        }
        for (i, (_, ga)) in stmt_groups.iter().enumerate() {
            for (_, gb) in stmt_groups.iter().skip(i + 1) {
                let a0 = ga[0];
                let b0 = gb[0];
                if a0.period.0 > b0.period.1 || b0.period.0 > a0.period.1 {
                    continue;
                }
                // Check if the two value sets overlap (including rounding intervals); if so, no conflict.
                let any_overlap = ga
                    .iter()
                    .any(|oa| gb.iter().any(|ob| intervals_overlap(oa, ob)));
                if any_overlap {
                    continue;
                }
                let left = causal::clusters(a0.st, &roots);
                let right = causal::clusters(b0.st, &roots);
                out.push(NumericConflict {
                    sources: [a0.measurement.cloned(), b0.measurement.cloned()],
                    entity: key.entity.clone(),
                    entity_name: causal::name(s, &key.entity).into(),
                    metric: key.metric.clone(),
                    unit: a0.unit.clone(),
                    a: a0.st.id.clone(),
                    b: b0.st.id.clone(),
                    reading_a: a0.display.clone(),
                    reading_b: b0.display.clone(),
                    cross_cluster: !left.is_empty()
                        && !right.is_empty()
                        && left.is_disjoint(&right),
                });
            }
        }
    }
    // Retain one public conflict per typed slot. The complete source and
    // value partition is carried by group_values, not by Cartesian pairs.
    let mut memberships = BTreeMap::<_, BTreeSet<usize>>::new();
    for (i, (k, rows)) in index
        .slots
        .iter()
        .enumerate()
        .filter(|(_, (_, rs))| rs.len() > 1)
    {
        for r in rows {
            memberships
                .entry((&r.m.statement, &k.entity, k.metric.as_str()))
                .or_default()
                .insert(i);
        }
    }
    let mut seen = BTreeSet::new();
    out.retain(|c| {
        let keys = |id| memberships.get(&(id, &c.entity, c.metric.as_str()));
        match (keys(&c.a), keys(&c.b)) {
            (Some(a), Some(b)) => a.intersection(b).next().is_none_or(|&i| seen.insert(i)),
            _ => true,
        }
    });
    out
}

/// Different definitions are a scope question, not a numeric contradiction.
/// Only use an unambiguous multiword subject explicitly present in both texts.
fn scope_contrasts(s: &State, scope: Option<&InquiryId>) -> Vec<Finding> {
    let mut groups = BTreeMap::new();
    let mut out = Vec::new();
    let mut dates = DateCache::new();
    let mut phrases = BTreeMap::<String, Vec<&Entity>>::new();
    for e in s.entities.values() {
        let key = normalized(&e.name);
        if key.split_whitespace().count() >= 3 {
            phrases.entry(key).or_default().push(e);
        }
    }
    for (id, st) in &s.statements {
        let Some(basis) = st.qualifiers.get("basis").filter(|v| !v.trim().is_empty()) else {
            continue;
        };
        if !within(s, id, scope) {
            continue;
        }
        let measures = crate::units::observations(st);
        let [m] = measures.as_slice() else {
            continue;
        };
        let Ok(unit) = crate::units::parse_unit(&m.unit) else {
            continue;
        };
        let text = format!(" {} ", normalized(&st.text));
        let Some((_, entities)) = phrases
            .iter()
            .filter(|(name, ents)| ents.len() == 1 && text.contains(&format!(" {name} ")))
            .max_by_key(|(name, _)| name.len())
        else {
            continue;
        };
        let ent = entities[0];
        let present = period(st, &mut dates);
        let metric = st
            .qualifiers
            .get("metric")
            .or_else(|| st.qualifiers.get("attribute"))
            .map(|v| normalized(v));
        let key = (&ent.id, unit.dim, metric);
        let reading = format!("{} {} ({basis})", m.value, m.unit);
        if let Some((old, old_basis, old_period, previous)) =
            groups.insert(key, (id, basis, present.clone(), reading.clone()))
            && normalized(old_basis) != normalized(basis)
            && present.meets(&old_period)
        {
            out.push(
                Finding::new(
                    "basis_mismatch",
                    EpistemicTag::Contested,
                    0.94,
                    format!(
                        "Reading A — {} {previous}. Reading B — {} {reading}.",
                        ent.name, ent.name
                    ),
                    format!("{} compare definitions and included stages", ent.name),
                )
                .with_evidence(vec![old.clone(), id.clone()]),
            );
        }
    }
    out
}

pub fn horizon(s: &State, scope: Option<&InquiryId>) -> Vec<Finding> {
    use EpistemicTag::*;
    let visible = |id: &StatementId| {
        scope.is_none_or(|q| {
            s.inquiry_statements
                .get(q)
                .is_some_and(|ids| ids.contains(id))
        })
    };
    let mut out = Vec::new();
    for q in s
        .inquiries
        .values()
        .filter(|q| scope.is_none_or(|id| *id == q.id))
    {
        let cov = coverage(s, &q.id);
        if cov != Coverage::Observed {
            out.push(Finding::new(
                "silence",
                Spark,
                0.65,
                format!("{} {cov:?}. Absence remains uncertain.", q.title),
                format!("{} alternative explanation", q.question),
            ));
        }
        let l = lens::for_inquiry(s, &q.id);
        for slot in &l.slots {
            if !lens::filled(s, &q.id, slot) {
                out.push(Finding::new(
                    "empty_angle",
                    Spark,
                    0.25,
                    format!("{} has no {slot}", q.title),
                    format!("{} {slot}", q.question),
                ));
            }
        }
        let ranks = score::rank(s, &q.id, &[]);
        for r in &ranks {
            for cid in &r.unknown_criteria {
                if let Some(c) = s.criteria.get(cid) {
                    let boundary = match c.direction {
                        Direction::AtLeast { limit } => Some(("at least", limit)),
                        Direction::AtMost { limit } => Some(("at most", limit)),
                        _ => None,
                    };
                    let query = format!(
                        "{} {} measured range",
                        r.option_text,
                        s.items.get(cid).map(|i| i.text.as_str()).unwrap_or(&cid.0)
                    );
                    let swing = r.worst_rank.saturating_sub(r.best_rank);
                    if let Some((rule, x)) = boundary {
                        let criterion =
                            s.items.get(cid).map_or(cid.as_str(), |it| it.text.as_str());
                        let unit = c.unit.as_deref().unwrap_or("");
                        let evidence = s
                            .cells
                            .get(&(r.option.clone(), cid.clone()))
                            .and_then(|cell| cell.statement.clone())
                            .into_iter()
                            .collect();
                        out.push(Finding::new("constraint_flip",Contested,1.+swing as f64,format!("Reading A — {} meets {criterion} {rule} {x} {unit}. Reading B — it fails and is disqualified. Rank {}–{}.",r.option_text,r.best_rank,r.worst_rank),query).with_evidence(evidence));
                    } else {
                        out.push(Finding::new(
                            "unknown",
                            Spark,
                            c.weight * (swing + 1) as f64,
                            format!(
                                "{} lacks {}",
                                r.option_text,
                                s.items.get(cid).map_or(cid.as_str(), |x| x.text.as_str())
                            ),
                            query,
                        ))
                    }
                }
            }
        }
    }
    let mut counts = BTreeMap::<&EntityId, (usize, usize)>::new();
    for l in s
        .links
        .values()
        .filter(|l| visible(&l.statement) && !inactive(s, &l.statement))
    {
        for e in [&l.src, &l.dst] {
            let v = counts.entry(e).or_default();
            v.0 += 1;
            v.1 += usize::from(l.family == LinkFamily::Contrasts);
        }
        if l.family == LinkFamily::Contrasts {
            out.push(
                Finding::new(
                    "contrast",
                    Contested,
                    0.8,
                    format!(
                        "{} contrasts with {}",
                        causal::name(s, &l.src),
                        causal::name(s, &l.dst)
                    ),
                    format!(
                        "{} {} difference",
                        causal::name(s, &l.src),
                        causal::name(s, &l.dst)
                    ),
                )
                .with_evidence(vec![l.statement.clone()]),
            )
        }
    }
    out.extend(scope_contrasts(s, scope));
    for pair in numeric_conflicts(s, scope) {
        let text = format!(
            "Reading A — {}. Reading B — {}.",
            pair.reading_a, pair.reading_b
        );
        let query = format!(
            "{} {} {} reference measurement",
            pair.entity_name, pair.metric, pair.unit
        );
        let ids = vec![pair.a, pair.b];
        out.push(
            Finding::new(
                "numeric_conflict",
                Contested,
                1.3,
                text.clone(),
                query.clone(),
            )
            .with_evidence(ids.clone()),
        );
        if pair.cross_cluster {
            out.push(
                Finding::new(
                    "cross_cluster_shift",
                    Contested,
                    1.1,
                    format!("Independent reports differ. {text}"),
                    query,
                )
                .with_evidence(ids),
            );
        }
    }
    for (e, (degree, contrasts)) in counts {
        if degree >= 3 && contrasts == 0 {
            let e = causal::name(s, e);
            out.push(Finding::new(
                "echo_hub",
                Signal,
                0.6,
                format!("{e} has {degree} links and no contrasts"),
                format!("{e} exception"),
            ))
        }
    }
    let mut assumptions = BTreeSet::new();
    for st in s
        .statements
        .values()
        .filter(|x| visible(&x.id) && !inactive(s, &x.id))
    {
        if st.evidence.iter().any(|e| e.stance == Stance::Challenges)
            || crate::state::latest_check(s, &st.id) == Some(CheckOutcome::NotEntailed)
        {
            out.push(
                Finding::new(
                    "challenge",
                    Contested,
                    1.0,
                    format!("Counter-evidence for {}", st.text),
                    format!("{} replication", st.text),
                )
                .with_evidence(vec![st.id.clone()]),
            );
        }
        assumptions.extend(st.support_sets.iter().flatten().cloned());
    }
    for id in assumptions {
        let lost = blast_radius(s, &id);
        if lost.is_empty() {
            continue;
        }
        let weight: f64 = s
            .cells
            .values()
            .filter(|c| {
                c.statement
                    .as_ref()
                    .is_some_and(|p| lost.contains(p) || *p == id)
            })
            .filter_map(|c| s.criteria.get(&c.criterion))
            .map(|c| c.weight)
            .sum();
        let example = lost
            .iter()
            .take(3)
            .filter_map(|i| s.statements.get(i).map(|st| st.text.clone()))
            .collect::<Vec<_>>()
            .join(", ");
        let premise = s
            .statements
            .get(&id)
            .map_or("unidentified premise", |st| st.text.as_str());
        out.push(Finding::new("crux",Contested,lost.len() as f64+weight,format!("Reading A — retain {premise}. Reading B — remove it and {} conclusions lose support ({example}).",lost.len()),format!("{premise} falsifying evidence")).with_evidence(vec![id]));
    }
    out.sort_by(|a, b| b.score.total_cmp(&a.score));
    crate::discover::prioritize(s, &mut out);
    out
}

/// Repetition contributes provenance, never additional votes.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct SlotPressure {
    pub readings: usize,
    pub distinct_values: usize,
    pub origin_roots: usize,
    pub tension_items: usize,
    pub flood: usize,
}
impl SlotPressure {
    pub fn flood(&self) -> usize {
        self.tension_items / self.distinct_values.saturating_sub(1).max(1)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct ValueGroup {
    pub value: crate::rat::BoxQ,
    pub coarse: crate::rat::BoxQ,
    pub statements: Vec<StatementId>,
    pub measurements: Vec<MeasurementId>,
    pub documents: BTreeSet<SourceId>,
    pub origins: Vec<Vec<StatementId>>,
    pub header_only: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct SlotValues {
    pub slot: String,
    pub metric: String,
    pub period: String,
    pub values: Vec<ValueGroup>,
    pub pressure: SlotPressure,
}

pub(crate) fn group_values(s: &State, index: &quantity::Index<'_>) -> Vec<SlotValues> {
    let roots = causal::canonical_sources(s);
    let mut quote_keys = BTreeMap::new();
    let mut out = Vec::new();
    for (slot, rows) in &index.slots {
        if rows.len() < 2 {
            continue;
        }
        let mut readings: Vec<_> = rows
            .iter()
            .filter_map(|r| Some((r.exact?, r.coarse?, r.m)))
            .collect();
        if readings.len() != rows.len() {
            continue;
        }
        readings.sort_by(|a, b| {
            a.0.lo
                .cmp_checked(b.0.lo)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.2.id.cmp(&b.2.id))
        });
        let mut values = Vec::<ValueGroup>::new();
        for (v, coarse, m) in readings {
            let meet = values
                .last()
                .and_then(|g| Some((g.value.meet(v).ok()??, g.coarse.meet(coarse).ok()??)));
            if let (Some(g), Some((x, y))) = (values.last_mut(), meet) {
                g.value = x;
                g.coarse = y;
            } else {
                values.push(ValueGroup {
                    value: v,
                    coarse,
                    statements: Vec::new(),
                    measurements: Vec::new(),
                    documents: BTreeSet::new(),
                    origins: Vec::new(),
                    header_only: true,
                });
            }
            let Some(g) = values.last_mut() else { continue };
            g.header_only &= crate::facet::header(m);
            g.measurements.push(m.id.clone());
            g.statements.push(m.statement.clone());
            if let Some(st) = s.statements.get(&m.statement) {
                g.documents.extend(
                    st.evidence
                        .iter()
                        .filter(|e| e.stance == Stance::Supports)
                        .map(|e| e.source.clone()),
                );
            }
        }
        for g in &mut values {
            g.statements.sort();
            g.statements.dedup();
            g.measurements
                .sort_by_key(|id| s.measurements.get(id).is_some_and(crate::facet::header));
            g.origins = crate::gates::cluster_origins(s, g, &roots, &mut quote_keys);
        }
        let mandatory = values.iter().enumerate().any(|(i, a)| {
            values[i + 1..]
                .iter()
                .any(|b| !(a.header_only && b.header_only) && a.coarse.meet(b.coarse) == Ok(None))
        });
        let mut pressure = SlotPressure {
            readings: rows.len(),
            distinct_values: values.len(),
            origin_roots: values.iter().map(|v| v.origins.len()).sum(),
            tension_items: usize::from(mandatory),
            flood: 0,
        };
        pressure.flood = pressure.flood();
        out.push(SlotValues {
            slot: quantity::label(s, slot),
            metric: slot.metric.clone(),
            period: slot.period.clone(),
            values,
            pressure,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_product_input_requires_two_scalar_equalities() {
        for (prose, factor, expected) in [
            ("", "", 1),
            ("at least ", "", 0),
            ("", "at most ", 0),
            ("total ", "", 0),
            ("", "U-03 ", 0),
        ] {
            let mut s = State::default();
            for n in ["40", "70"] {
                let st = Statement {
                    id: StatementId(n.into()),
                    basis: Basis::Reported,
                    modality: Modality::Asserted,
                    text: format!("ABCD of {prose}{n} kg, {factor}{n} kg * 2 = 100 kg"),
                    speaker: None,
                    qualifiers: BTreeMap::from([
                        ("value".into(), n.into()),
                        ("unit".into(), "kg".into()),
                    ]),
                    valid_from: None,
                    valid_to: None,
                    evidence: vec![],
                    support_sets: vec![],
                };
                s.statements.insert(st.id.clone(), st);
            }
            let pairs = numeric_conflicts(&s, None);
            assert_eq!(pairs.len(), expected, "{prose:?} {factor:?}");
        }
    }
}
