//! Typed measurements indexed by what they claim to measure.
//!
//! The conservation checks compare two numbers only when entity, metric, period, basis and
//! deductions are all stated and equal. Anything less is counted and left alone, because a
//! check that guesses a missing field reports conflicts that are not in the documents.
use crate::{
    causal,
    grounding::own_clauses,
    horizon::{Definition, within},
    model::*,
    quotient::{Home, Quotient, base_period, states_change},
    units::{self, Dim, Interval},
};
use std::collections::{BTreeMap, BTreeSet};

/// One comparable quantity. `per` is empty for amounts and for ratios with no stated denominator.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Slot {
    pub entity: EntityId,
    pub record: Option<String>,
    pub metric: String,
    /// Exact period key, or empty for an atemporal reading.
    pub period: String,
    pub basis: String,
    pub net_of: BTreeSet<String>,
    pub kind: &'static str,
    pub per: String,
    pub arm: String,
    pub cohort: String,
    pub dim: Dim,
}

impl Slot {
    /// Coordinates other than entity and dimension, for cross-entity rollups.
    pub(crate) fn same_definition(&self, other: &Self) -> bool {
        self.period == other.period
            && self.metric == other.metric
            && self.basis == other.basis
            && self.net_of == other.net_of
            && self.kind == other.kind
            && self.per == other.per
            && self.arm == other.arm
            && self.cohort == other.cohort
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Reading<'a> {
    pub m: &'a Measurement,
    pub role: crate::role::Role,
    pub exact: Option<crate::rat::BoxQ>,
    pub coarse: Option<crate::rat::BoxQ>,
    /// Rounding interval in canonical units.
    pub value: Interval,
    /// Denominator as the source writes it; [`Slot::per`] may use an acronym.
    pub shown_per: String,
    pub numerator: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Index<'a> {
    pub placed: BTreeMap<&'a MeasurementId, Placed>,
    pub slots: BTreeMap<Slot, Vec<Reading<'a>>>,
    pub limits: BTreeMap<Slot, Vec<Reading<'a>>>,
    /// Undated specifications of a metric that also has dated readings, each with a stated basis.
    /// They are compared with nothing and only show that two bases exist (nameplate, audited).
    pub nameplates: BTreeMap<Slot, Vec<Reading<'a>>>,
    pub quotient: Quotient,
    /// Period missing, or stated but not written in the cited quote.
    pub skipped_period: usize,
    /// Unit or bounds that cannot be put in canonical units.
    pub skipped_unit: usize,
    /// One statement gives two disjoint values for one slot ("rose from 5 to 7").
    pub skipped_ambiguous: usize,
    /// One document gives several values for one key, undated or dated only by the header of a
    /// column, so a row label is missing from the
    /// records. This can hide a document that contradicts itself, which is why it is reported.
    pub skipped_underkeyed: usize,
}

/// Period from the statement's own validity dates, for records without a period note.
fn statement_period(m: &Measurement, st: &Statement) -> Option<String> {
    let fallback = match (&st.valid_from, &st.valid_to) {
        (Some(a), Some(b)) if a == b => a.0.clone(),
        (Some(a), Some(b)) => format!("{}..{}", a.0, b.0),
        // `valid_from = 2025` alone names the year itself.
        (Some(d), None) if d.0.len() <= 7 => d.0.clone(),
        _ => return None,
    };
    st.evidence
        .iter()
        .any(|e| crate::extract::period_grounded_in(&e.quote, &m.raw, &fallback))
        .then_some(fallback)
}

/// Whether and how a record may be compared with others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Place {
    /// Exact period key; fiscal keys contain `FY`.
    Dated(String),
    /// No date anywhere near, in a metric that no document dates.
    Atemporal,
    /// As above, but the metric has dated readings, so this one is outside every check.
    Nameplate,
    /// A date is missing or not written where the record points.
    Skipped,
    /// A v3.0 record that states no period and carries no note about it.
    Unstated,
    Underkeyed,
}

#[derive(Clone, Debug)]
pub(crate) struct Placed {
    pub home: Home,
    pub place: Place,
    pub binding: crate::role::Binding,
}

/// Canonical rounding interval and dimension of a record.
fn canonical_value(m: &Measurement, q: &Quotient) -> Result<(Interval, Dim), units::UnitError> {
    canonical_component(
        m,
        q.effective_unit(m),
        if m.lo == m.hi { component(m) } else { None },
    )
}

fn component(m: &Measurement) -> Option<&str> {
    crate::extract::literal_component(&m.raw, matches!(m.kind, QuantityKind::Intensive { .. }))
        .map(|p| p.0)
}

fn canonical_component(
    m: &Measurement,
    unit: &str,
    literal: Option<&str>,
) -> Result<(Interval, Dim), units::UnitError> {
    let u = units::parse_unit(unit)?;
    let iv = if m.lo == m.hi {
        units::literal_interval(literal.unwrap_or(&m.raw), m.lo)?
    } else {
        Interval::new(m.lo, m.hi)?
    };
    Ok((Interval::new(iv.lo * u.scale, iv.hi * u.scale)?, u.dim))
}

/// The document a statement comes from, if there is exactly one.
pub(crate) fn only_source(st: &Statement) -> Option<&SourceId> {
    let mut ids = st
        .evidence
        .iter()
        .filter(|e| e.stance == Stance::Supports)
        .map(|e| &e.source);
    let first = ids.next()?;
    ids.all(|id| id == first).then_some(first)
}

/// Does the clause of the number say that something moved ("up 8% year over year")? Then it has a
/// period even if none is written. `up to 700 W` is a limit, not a move.
#[derive(Default)]
struct Motion<'a> {
    // None means the literal was absent from this quote. Only when all
    // quotes miss it may the whole statement be used as a fallback.
    own: BTreeMap<(&'a str, &'a str), Option<bool>>,
}

impl<'a> Motion<'a> {
    fn moves(&mut self, m: &'a Measurement, st: &'a Statement) -> bool {
        let says = |t: &str| {
            let low = t.split_whitespace().collect::<Vec<_>>().join(" ");
            states_change(&format!(" {low} ").to_lowercase().replace(" up to ", " "))
        };
        let quotes = || {
            st.evidence
                .iter()
                .filter(|e| e.stance == Stance::Supports)
                .map(|e| e.quote.as_str())
        };
        let mut found = false;
        for q in quotes() {
            if let Some(moving) = *self.own.entry((q, &m.raw)).or_insert_with(|| {
                let own = own_clauses(q, &m.raw);
                (!own.is_empty()).then(|| own.into_iter().any(|c| says(&q[c])))
            }) {
                if moving {
                    return true;
                }
                found = true;
            }
        }
        !found && quotes().chain([st.text.as_str()]).any(says)
    }
}

fn place_of<'a>(
    m: &'a Measurement,
    st: &'a Statement,
    home: &Home,
    info: PeriodInfo,
    motion: &mut Motion<'a>,
) -> Place {
    if !m.period_grounded {
        return Place::Skipped;
    }
    match (info.via, info.key) {
        (Some(PeriodVia::Unwritten | PeriodVia::Undated), _) => Place::Skipped,
        // A flow or a growth rate always has a period; not finding one is a gap in the record.
        (Some(PeriodVia::Atemporal), _) => {
            if home.definition.kind == "flow"
                || base_period(&home.definition.per).is_some()
                || motion.moves(m, st)
            {
                Place::Skipped
            } else {
                Place::Atemporal
            }
        }
        (_, Some(key)) => Place::Dated(key),
        (Some(_), None) => Place::Skipped,
        (None, None) => statement_period(m, st).map_or(Place::Unstated, Place::Dated),
    }
}

/// Place every active record of the vault. The whole vault is looked at even for one inquiry:
/// a single dated reading anywhere proves that a metric changes over time.
pub(crate) fn place<'a>(s: &'a State, q: &Quotient) -> BTreeMap<&'a MeasurementId, Placed> {
    let mut out = BTreeMap::new();
    let mut phrases = crate::quotient::PhraseCache::default();
    let mut motion = Motion::default();
    let digit_parents = crate::role::digit_parent_entities(s);
    for m in s.measurements.values() {
        if within(s, &m.statement, None)
            && let Some(st) = s.statements.get(&m.statement)
        {
            let info = m.period_info();
            let home = q.home(s, m, &info, &mut phrases);
            let place = place_of(m, st, &home, info, &mut motion);
            out.insert(
                &m.id,
                Placed {
                    home,
                    place,
                    binding: crate::role::bind_with_parents(s, st, m, &digit_parents),
                },
            );
        }
    }

    // One document, one key, two values that cannot both be it. This happens where no date tells
    // the values apart, and where one column header dates several rows.
    type Key<'k> = (
        &'k EntityId,
        &'k str,
        Dim,
        &'k str,
        &'k str,
        &'k BTreeSet<String>,
        &'k str,
        &'k SourceId,
        &'k str,
        &'k str,
    );
    let mut undated = BTreeMap::<Key<'_>, Vec<(&Measurement, Interval)>>::new();
    for m in s.measurements.values().filter(|m| m.period_grounded) {
        let Some(p) = out.get(&m.id) else { continue };
        let Some(st) = s.statements.get(&m.statement) else {
            continue;
        };
        let headed = matches!(
            m.period_note.as_ref().map(|n| n.via),
            Some(
                PeriodVia::Column { .. } | PeriodVia::DocHeader { .. } | PeriodVia::Heading { .. }
            )
        );
        let (shared, period) = match &p.place {
            Place::Dated(key) => (headed, key.as_str()),
            Place::Unstated => (!crate::horizon::dates_itself(st), ""),
            // "Up 8%" next to a level is no second row.
            Place::Skipped => (!motion.moves(m, st), ""),
            _ => (true, ""),
        };
        if shared
            && p.binding.equality()
            && p.binding.role.record().is_none()
            && let Some(source) = only_source(st)
            && let Ok((value, dim)) = canonical_value(m, q)
        {
            let h = &p.home;
            undated
                .entry((
                    &h.entity,
                    &h.metric,
                    dim,
                    &h.basis,
                    &h.definition.per,
                    &h.definition.net_of,
                    period,
                    source,
                    &h.definition.arm,
                    &h.definition.cohort,
                ))
                .or_default()
                .push((m, value));
        }
    }
    let mut quarantined = BTreeSet::<&MeasurementId>::new();
    // Only the numbers of that document lost their labels. Other documents still compare.
    for group in undated.values() {
        let clash = group.iter().enumerate().any(|(i, (a, va))| {
            group[i + 1..]
                .iter()
                .any(|(b, vb)| a.statement != b.statement && !overlap(*va, *vb))
        });
        if clash {
            quarantined.extend(group.iter().map(|(m, _)| &m.id));
        }
    }
    let quarantined: BTreeSet<MeasurementId> = quarantined.into_iter().cloned().collect();
    let dated: BTreeSet<(EntityId, String)> = out
        .values()
        .filter(|p| matches!(p.place, Place::Dated(_)))
        .map(|p| (p.home.entity.clone(), p.home.metric.clone()))
        .collect();
    for (id, p) in &mut out {
        if quarantined.contains(*id) {
            p.place = Place::Underkeyed;
        } else if p.place == Place::Atemporal
            && dated.contains(&(p.home.entity.clone(), p.home.metric.clone()))
        {
            p.place = Place::Nameplate;
        }
    }
    out
}

pub(crate) fn overlap(a: Interval, b: Interval) -> bool {
    let slack = 1e-9 * a.hi.abs().max(b.hi.abs()).max(a.lo.abs()).max(b.lo.abs());
    a.lo <= b.hi + slack && b.lo <= a.hi + slack
}

pub(crate) fn mid(v: Interval) -> f64 {
    0.5 * (v.lo + v.hi)
}

impl<'a> Index<'a> {
    pub fn build(s: &'a State, scope: Option<&InquiryId>) -> Self {
        Self::with_texts(s, scope, &BTreeMap::new())
    }

    pub fn with_texts(
        s: &'a State,
        scope: Option<&InquiryId>,
        texts: &BTreeMap<SourceId, String>,
    ) -> Self {
        let quotient = Quotient::with_texts(s, texts);
        let placed = place(s, &quotient);
        let mut out = Self {
            placed,
            quotient,
            ..Self::default()
        };
        // Independent observers often quote exactly the same literal. Its
        // two rational boxes depend on the raw, effective unit, type and
        // stored bounds, never on observer, statement or source identity.
        let mut boxes = BTreeMap::new();
        for m in s.measurements.values() {
            if !within(s, &m.statement, scope) {
                continue;
            }
            let Some(Placed {
                home,
                place,
                binding,
            }) = out.placed.get(&m.id)
            else {
                continue;
            };
            let (period, nameplate) = match place {
                Place::Dated(key) => (key.clone(), false),
                Place::Atemporal => (String::new(), false),
                Place::Nameplate => {
                    out.skipped_period += 1;
                    if home.basis.is_empty() {
                        continue;
                    }
                    (String::new(), true)
                }
                Place::Underkeyed => {
                    out.skipped_underkeyed += 1;
                    continue;
                }
                Place::Skipped | Place::Unstated => {
                    out.skipped_period += 1;
                    continue;
                }
            };
            let Definition {
                kind,
                net_of,
                per,
                arm,
                cohort,
            } = home.definition.clone();
            let unit = out.quotient.effective_unit(m);
            let key = (
                m.raw.as_str(),
                unit,
                m.lo.to_bits(),
                m.hi.to_bits(),
                matches!(m.kind, QuantityKind::Intensive { .. }),
            );
            let cached = boxes.entry(key).or_insert_with(|| {
                let (raw, exact, coarse) = crate::rat::BoxQ::rounding_models(m, unit);
                let (value, dim) = canonical_component(m, unit, raw).ok()?;
                Some((value, dim, exact, coarse))
            });
            let Some((value, dim, exact, coarse)) = cached.clone() else {
                out.skipped_unit += usize::from(!nameplate);
                continue;
            };
            let value = exact.map_or(value, crate::rat::BoxQ::display_interval);
            if binding.role == crate::role::Role::Unresolved {
                out.skipped_ambiguous += 1;
                continue;
            }
            let slots = if !binding.equality() {
                &mut out.limits
            } else if nameplate {
                &mut out.nameplates
            } else {
                &mut out.slots
            };
            slots
                .entry(Slot {
                    record: binding.role.record(),
                    entity: home.entity.clone(),
                    metric: home.metric.clone(),
                    period,
                    basis: home.basis.clone(),
                    net_of,
                    kind,
                    per,
                    arm,
                    cohort,
                    dim,
                })
                .or_default()
                .push(Reading {
                    role: binding.role.clone(),
                    m,
                    exact,
                    coarse,
                    value,
                    shown_per: home.shown_per.clone(),
                    numerator: home.numerator.clone(),
                });
        }
        for readings in out.slots.values_mut() {
            // Per statement: the intersection of its readings, empty when it states a change.
            let mut common = BTreeMap::<&StatementId, Interval>::new();
            for r in readings.iter() {
                common
                    .entry(&r.m.statement)
                    .and_modify(|c| {
                        c.lo = c.lo.max(r.value.lo);
                        c.hi = c.hi.min(r.value.hi);
                    })
                    .or_insert(r.value);
            }
            let before = readings.len();
            readings.retain(|r| common.get(&r.m.statement).is_some_and(|c| c.lo <= c.hi));
            out.skipped_ambiguous += before - readings.len();
        }
        out.slots.retain(|_, r| !r.is_empty());
        out
    }

    /// Slots of one entity, without walking the whole index.
    pub fn of_entity<'s>(
        &'s self,
        entity: &'s EntityId,
    ) -> impl Iterator<Item = (&'s Slot, &'s Vec<Reading<'a>>)> {
        let first = Slot {
            record: None,
            entity: entity.clone(),
            metric: String::new(),
            period: String::new(),
            basis: String::new(),
            net_of: BTreeSet::new(),
            kind: "",
            per: String::new(),
            arm: String::new(),
            cohort: String::new(),
            dim: Dim {
                si: [i8::MIN; 7],
                custom: BTreeMap::new(),
            },
        };
        self.slots
            .range(first..)
            .take_while(move |(k, _)| &k.entity == entity)
    }

    /// The one interval all readings of a slot agree on. Disagreement gives `None`: that is a
    /// value conflict and is reported as such, not silently carried into another check.
    pub fn agreed(&self, slot: &Slot) -> Option<(Interval, Vec<StatementId>)> {
        agreed(self.slots.get(slot)?)
    }
}

pub(crate) fn agreed(readings: &[Reading<'_>]) -> Option<(Interval, Vec<StatementId>)> {
    let lo = readings
        .iter()
        .map(|r| r.value.lo)
        .fold(f64::NEG_INFINITY, f64::max);
    let hi = readings
        .iter()
        .map(|r| r.value.hi)
        .fold(f64::INFINITY, f64::min);
    let value = Interval::new(lo, hi).ok()?;
    let ids: BTreeSet<_> = readings.iter().map(|r| r.m.statement.clone()).collect();
    Some((value, ids.into_iter().collect()))
}

/// `label (period, basis)` for messages.
pub(crate) fn label(s: &State, slot: &Slot) -> String {
    let mut out = format!("{} {}", causal::name(s, &slot.entity), slot.metric);
    if let Some(record) = &slot.record {
        out.push_str(&format!(" [{record}]"));
    }
    if !slot.net_of.is_empty() {
        let items: Vec<&str> = slot.net_of.iter().map(String::as_str).collect();
        out.push_str(&format!(" net of {}", items.join(" and ")));
    }
    let period = if slot.period.is_empty() {
        "undated"
    } else {
        &slot.period
    };
    out.push_str(&format!(" ({period}"));
    if !slot.basis.is_empty() {
        out.push_str(&format!(", {}", slot.basis));
    }
    out.push(')');
    out
}

/// Whole entities and the parts that `part_of` links place under them.
pub(crate) fn partitions(
    s: &State,
    scope: Option<&InquiryId>,
    q: &Quotient,
) -> BTreeMap<EntityId, BTreeSet<EntityId>> {
    let root = |id: &EntityId| q.entity(id).clone();
    let mut out = BTreeMap::<EntityId, BTreeSet<EntityId>>::new();
    for l in s.links.values() {
        if l.family != LinkFamily::PartOf || !within(s, &l.statement, scope) {
            continue;
        }
        let (part, whole) = (root(&l.src), root(&l.dst));
        if part != whole {
            out.entry(whole).or_default().insert(part);
        }
    }
    out
}

/// `close = open + inflow - outflow` over one flow window. A leg nobody stated is `None`.
#[derive(Debug, Clone)]
pub(crate) struct Bridge {
    pub clock: BridgeClock,
    pub entity: EntityId,
    pub metric: String,
    pub window: String,
    pub start: i64,
    pub end: i64,
    pub legs: BTreeMap<&'static str, (Interval, Vec<StatementId>)>,
    pub slots: BTreeMap<&'static str, Slot>,
    pub series: Slot,
    /// Legs where 2+ distinct metric labels had overlapping intervals (requires a Cost-1 premise).
    pub merged_legs: Vec<&'static str>,
}

impl Bridge {
    /// `net` replaces the inflow/outflow pair when only a net change is stated.
    pub fn required(&self) -> &'static [&'static str] {
        if self.legs.contains_key("net") {
            &["open", "net", "close"]
        } else {
            &["open", "inflow", "outflow", "close"]
        }
    }
    pub fn missing(&self) -> Vec<&'static str> {
        self.required()
            .iter()
            .copied()
            .filter(|l| !self.legs.contains_key(l))
            .collect()
    }
    pub fn leg(&self, name: &str) -> Option<Interval> {
        self.legs.get(name).map(|(v, _)| *v)
    }
    pub fn statements(&self) -> Vec<StatementId> {
        let ids: BTreeSet<_> = self
            .legs
            .values()
            .flat_map(|(_, ids)| ids.iter().cloned())
            .collect();
        ids.into_iter().collect()
    }
}

/// Which leg a flow states, judged by the words left after removing the stock's own name.
pub(crate) fn flow_leg(stock: &str, flow: &str) -> Option<&'static str> {
    let own: BTreeSet<&str> = stock.split(' ').collect();
    let words: BTreeSet<&str> = flow.split(' ').collect();
    if own.is_empty() || !own.is_subset(&words) {
        return None;
    }
    let rest: Vec<&str> = words.difference(&own).copied().collect();
    match rest.as_slice() {
        ["inflow" | "inflows" | "additions" | "added" | "increase" | "유입" | "증가"] => {
            Some("inflow")
        }
        [
            "outflow" | "outflows" | "disposals" | "removals" | "removed" | "decrease" | "유출"
            | "감소",
        ] => Some("outflow"),
        ["revaluation" | "remeasurement" | "재평가"] => Some("reval"),
        ["change" | "순증감"] | ["change", "net"] | ["flow", "net"] => Some("net"),
        _ => None,
    }
}

const DAY_MS: i64 = 86_400_000;

/// Instants in different calendars are never compared. For a labeled year
/// we can compare ordinal months, without inventing a Gregorian closing day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum BridgeClock {
    Civil,
    Labelled(crate::period::Cal),
    Split(crate::period::Cal),
}

fn bridge_span(key: &str) -> Option<(BridgeClock, i64, i64)> {
    use crate::period::{Cal, Cell, Part, Period};
    let (from, to) = key.split_once("..").unwrap_or((key, key));
    if let (Some(first), Some(last)) = (
        PartialDate(from.into()).to_start_ts(),
        PartialDate(to.into()).to_end_ts(),
    ) {
        return (first.0 <= last.0).then_some((BridgeClock::Civil, first.0, last.0));
    }
    let month = |c: Cell, end: bool| {
        let (start, width) = match c.part {
            Part::Year => (0, 12),
            Part::Half(h) => ((h - 1) * 6, 6),
            Part::Quarter(q) => ((q - 1) * 3, 3),
            Part::Month(m) => (m - 1, 1),
            Part::Day(..) => return None,
        };
        Some(i64::from(c.year) * 12 + i64::from(start + if end { width - 1 } else { 0 }))
    };
    match crate::period::parse_key(key)?.period {
        Period::SplitYear {
            cal, start_year, ..
        } => Some((
            BridgeClock::Split(cal),
            i64::from(start_year),
            i64::from(start_year),
        )),
        Period::At(c) if c.cal != Cal::Civil => Some((
            BridgeClock::Labelled(c.cal),
            month(c, true)?,
            month(c, true)?,
        )),
        Period::Over(a, b) | Period::Range { start: a, end: b }
            if a.cal != Cal::Civil && a.cal == b.cal =>
        {
            Some((
                BridgeClock::Labelled(a.cal),
                month(a, false)?,
                month(b, true)?,
            ))
        }
        _ => None,
    }
}

/// Opening and closing qualify a balance, not the underlying stock name.
/// Strip one role marker at an edge only, retaining the complete remaining stem.
pub(crate) fn stock_name(metric: &str) -> (&str, Option<&'static str>) {
    for (prefix, suffix, role) in [
        ("opening ", " opening", "open"),
        ("closing ", " closing", "close"),
    ] {
        if let Some(rest) = metric
            .strip_prefix(prefix)
            .or_else(|| metric.strip_suffix(suffix))
            && !rest.is_empty()
        {
            return (rest, Some(role));
        }
    }
    (metric, None)
}

pub(crate) fn bridges(index: &Index<'_>) -> Vec<Bridge> {
    bridge_candidates(index, false)
}

/// Same dimensions, scope and stem in a single window. Relaxation is a
/// separate, explicitly priced search, never used by the ordinary scale audit.
pub(crate) fn bridge_candidates(index: &Index<'_>, relax_basis: bool) -> Vec<Bridge> {
    trace_bridges(index, relax_basis, |_, _, _| {})
}

pub(crate) fn trace_bridges(
    index: &Index<'_>,
    relax_basis: bool,
    mut ambiguous: impl FnMut(&Slot, &'static str, bool),
) -> Vec<Bridge> {
    let series = |k: &Slot| {
        let mut key = k.clone();
        key.metric.clear();
        key.kind = "";
        key.period.clear();
        if relax_basis {
            key.basis = crate::facet::reality(&k.basis)
                .into_iter()
                .collect::<Vec<_>>()
                .join(" ");
        }
        key
    };
    type ByStem<'a> = BTreeMap<&'a str, Vec<(&'a Slot, Option<&'static str>)>>;
    let mut stocks = BTreeMap::<Slot, ByStem<'_>>::new();
    for slot in index
        .slots
        .keys()
        .filter(|k| k.kind == "stock" && !k.period.is_empty())
    {
        let (stem, role) = stock_name(&slot.metric);
        stocks
            .entry(series(slot))
            .or_default()
            .entry(stem)
            .or_default()
            .push((slot, role));
    }
    type Candidates<'a> = BTreeMap<&'static str, BTreeSet<&'a Slot>>;
    let mut groups = BTreeMap::<(Slot, i64, i64), Candidates<'_>>::new();
    for slot in index.slots.keys().filter(|k| k.kind == "flow") {
        let family = series(slot);
        let Some(metrics) = stocks.get(&family) else {
            continue;
        };
        let Some((clock, start, end)) = bridge_span(&slot.period) else {
            continue;
        };
        for (&stem, dated) in metrics {
            let Some(leg) = flow_leg(stem, &slot.metric) else {
                continue;
            };
            let window = Slot {
                metric: stem.into(),
                period: slot.period.clone(),
                ..family.clone()
            };
            let by_leg = groups.entry((window, start, end)).or_default();
            if by_leg.is_empty() {
                for &(stock, role) in dated {
                    let Some((other, _, at)) = bridge_span(&stock.period) else {
                        continue;
                    };
                    if other != clock {
                        continue;
                    }
                    // A previous close (or an opening dated at the prior closing boundary, e.g. 2023-12-31 for 2024)
                    // supplies the opening leg. An explicitly named opening is never used as the closing balance.
                    let prev = at.checked_add(1) == Some(start);
                    let first = clock == BridgeClock::Civil && at >= start && at - start < DAY_MS;
                    let same = stock.period == slot.period;
                    if prev || (first && role != Some("close")) || (same && role == Some("open")) {
                        by_leg.entry("open").or_default().insert(stock);
                    } else if at == end && role != Some("open") {
                        by_leg.entry("close").or_default().insert(stock);
                    }
                }
            }
            by_leg.entry(leg).or_default().insert(slot);
        }
    }
    groups
        .into_iter()
        .filter_map(|((key, start, end), by_leg)| {
            // Do not choose one of several plausible legs or assume a disjoint
            // reading is missing. Either would manufacture a closure.
            let mut slots = BTreeMap::new();
            let mut legs = BTreeMap::new();
            let mut merged_legs = Vec::new();
            let mut blocked = Vec::new();
            let complete = by_leg.contains_key("open")
                && by_leg.contains_key("close")
                && (by_leg.contains_key("net")
                    || by_leg.contains_key("inflow") && by_leg.contains_key("outflow"));
            let mut bases = by_leg.values().flatten().map(|k| &k.basis);
            let distinct =
                !relax_basis || bases.next().is_some_and(|b| bases.any(|other| b != other));
            for (name, candidates) in by_leg {
                let agreed: Vec<(&Slot, (Interval, Vec<StatementId>))> = candidates
                    .iter()
                    .filter_map(|&slot| index.agreed(slot).map(|a| (slot, a)))
                    .collect();
                if agreed.len() != candidates.len() || agreed.is_empty() {
                    blocked.push(name);
                    continue;
                }
                let mut lo = f64::NEG_INFINITY;
                let mut hi = f64::INFINITY;
                let mut stmts = BTreeSet::new();
                for (_, (iv, ss)) in &agreed {
                    lo = lo.max(iv.lo);
                    hi = hi.min(iv.hi);
                    stmts.extend(ss.iter().cloned());
                }
                // F4 + H4: Agreeing synonym legs corroborate conditionally (marked in `merged_legs`
                // so balance.rs prices them at Cost >= 1 rather than Cost-0); disagreeing legs abort.
                if candidates.len() != 1 {
                    if lo > hi {
                        blocked.push(name);
                        continue;
                    }
                    merged_legs.push(name);
                }
                let slot = agreed[0].0;
                legs.insert(name, (Interval { lo, hi }, stmts.into_iter().collect()));
                slots.insert(name, slot.clone());
            }
            if !blocked.is_empty() {
                if distinct {
                    for &leg in &blocked {
                        // Changing a note in addition to disambiguating a
                        // reading would be a second required resolution.
                        ambiguous(&key, leg, !relax_basis && complete && blocked.len() == 1);
                    }
                }
                return None;
            }
            if relax_basis
                && slots
                    .values()
                    .map(|k| &k.basis)
                    .collect::<BTreeSet<_>>()
                    .len()
                    < 2
            {
                return None;
            }
            let mut series = key.clone();
            series.period.clear();
            Some(Bridge {
                clock: bridge_span(&key.period)?.0,
                entity: key.entity,
                metric: key.metric,
                window: key.period,
                start,
                end,
                legs,
                slots,
                series,
                merged_legs,
            })
        })
        .collect()
}
