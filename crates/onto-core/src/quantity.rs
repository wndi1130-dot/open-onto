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
    pub metric: String,
    /// Exact period key, or empty for an atemporal reading.
    pub period: String,
    pub basis: String,
    pub net_of: BTreeSet<String>,
    pub kind: &'static str,
    pub per: String,
    pub dim: Dim,
}

#[derive(Debug, Clone)]
pub(crate) struct Reading<'a> {
    pub m: &'a Measurement,
    /// Rounding interval in canonical units.
    pub value: Interval,
    /// Denominator as the source writes it; [`Slot::per`] may use an acronym.
    pub shown_per: String,
    pub topic: BTreeSet<String>,
}

#[derive(Debug, Default)]
pub(crate) struct Index<'a> {
    pub slots: BTreeMap<Slot, Vec<Reading<'a>>>,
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

pub(crate) struct Placed {
    pub home: Home,
    pub place: Place,
}

/// Canonical rounding interval and dimension of a record.
fn canonical_value(m: &Measurement) -> Result<(Interval, Dim), units::UnitError> {
    let u = units::parse_unit(&m.unit)?;
    let iv = if m.lo == m.hi {
        units::literal_interval(&m.raw, m.lo)?
    } else {
        Interval::new(m.lo, m.hi)?
    };
    Ok((Interval::new(iv.lo * u.scale, iv.hi * u.scale)?, u.dim))
}

/// The document a statement comes from, if there is exactly one.
pub(crate) fn only_source(st: &Statement) -> Option<&SourceId> {
    let mut ids: BTreeSet<&SourceId> = st
        .evidence
        .iter()
        .filter(|e| e.stance == Stance::Supports)
        .map(|e| &e.source)
        .collect();
    ids.pop_first().filter(|_| ids.is_empty())
}

/// Does the clause of the number say that something moved ("up 8% year over year")? Then it has a
/// period even if none is written. `up to 700 W` is a limit, not a move.
fn moves(m: &Measurement, st: &Statement) -> bool {
    let says = |t: &str| {
        let low = t.split_whitespace().collect::<Vec<_>>().join(" ");
        states_change(&format!(" {low} ").to_lowercase().replace(" up to ", " "))
    };
    let quotes = st.evidence.iter().filter(|e| e.stance == Stance::Supports);
    let texts: Vec<&str> = quotes.map(|e| e.quote.as_str()).collect();
    let own: Vec<&str> = texts
        .iter()
        .flat_map(|q| own_clauses(q, &m.raw).into_iter().map(|c| &q[c]))
        .collect();
    if own.is_empty() {
        texts.into_iter().chain([st.text.as_str()]).any(says)
    } else {
        own.into_iter().any(says)
    }
}

fn place_of(m: &Measurement, st: &Statement, home: &Home) -> Place {
    let info = m.period_info();
    if !m.period_grounded {
        return Place::Skipped;
    }
    match (info.via, info.key) {
        (Some(PeriodVia::Unwritten | PeriodVia::Undated), _) => Place::Skipped,
        // A flow or a growth rate always has a period; not finding one is a gap in the record.
        (Some(PeriodVia::Atemporal), _) => {
            if home.definition.kind == "flow"
                || base_period(&home.definition.per).is_some()
                || moves(m, st)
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
    for m in s.measurements.values() {
        if within(s, &m.statement, None)
            && let Some(st) = s.statements.get(&m.statement)
        {
            let home = q.home(s, m);
            let place = place_of(m, st, &home);
            out.insert(&m.id, Placed { home, place });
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
    );
    let mut undated = BTreeMap::<Key<'_>, Vec<(&Measurement, Interval)>>::new();
    for m in s.measurements.values() {
        let Some(p) = out.get(&m.id) else { continue };
        let Some(st) = s.statements.get(&m.statement) else {
            continue;
        };
        let headed = matches!(m.period_info().via, Some(PeriodVia::Column { .. }));
        let (shared, period) = match &p.place {
            Place::Dated(key) => (headed, key.as_str()),
            Place::Unstated => (!crate::horizon::dates_itself(st), ""),
            // "Up 8%" next to a level is no second row.
            Place::Skipped => (!moves(m, st), ""),
            _ => (true, ""),
        };
        if m.period_grounded
            && shared
            && let Some(source) = only_source(st)
            && let Ok((value, dim)) = canonical_value(m)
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
        let quotient = Quotient::from_state(s);
        let mut placed = place(s, &quotient);
        let mut out = Self {
            quotient,
            ..Self::default()
        };
        for m in s.measurements.values() {
            if !within(s, &m.statement, scope) {
                continue;
            }
            let Some(Placed { home, place }) = placed.remove(&m.id) else {
                continue;
            };
            let (period, nameplate) = match place {
                Place::Dated(key) => (key, false),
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
            let Ok((value, dim)) = canonical_value(m) else {
                out.skipped_unit += usize::from(!nameplate);
                continue;
            };
            let Definition { kind, net_of, per } = home.definition;
            let slots = if nameplate {
                &mut out.nameplates
            } else {
                &mut out.slots
            };
            slots
                .entry(Slot {
                    entity: home.entity,
                    metric: home.metric,
                    period,
                    basis: home.basis,
                    net_of,
                    kind,
                    per,
                    dim,
                })
                .or_default()
                .push(Reading {
                    m,
                    value,
                    shown_per: home.shown_per,
                    topic: home.topic,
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
            entity: entity.clone(),
            metric: String::new(),
            period: String::new(),
            basis: String::new(),
            net_of: BTreeSet::new(),
            kind: "",
            per: String::new(),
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
    pub entity: EntityId,
    pub metric: String,
    pub basis: String,
    pub window: String,
    pub start: i64,
    pub end: i64,
    pub legs: BTreeMap<&'static str, (Interval, Vec<StatementId>)>,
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
fn flow_leg(stock: &str, flow: &str) -> Option<&'static str> {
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

/// Windows where at least one stated flow names a stated stock and the dates line up.
pub(crate) fn bridges(index: &Index<'_>) -> Vec<Bridge> {
    type Series<'k> = (&'k EntityId, &'k str, &'k BTreeSet<String>, &'k Dim);
    let mut stocks = BTreeMap::<Series<'_>, BTreeMap<&str, Vec<(i64, &Slot)>>>::new();
    for slot in index.slots.keys().filter(|k| k.kind == "stock") {
        if let Some(at) = PartialDate(slot.period.clone()).to_end_ts() {
            stocks
                .entry((&slot.entity, &slot.basis, &slot.net_of, &slot.dim))
                .or_default()
                .entry(&slot.metric)
                .or_default()
                .push((at.0, slot));
        }
    }
    let mut out = BTreeMap::<(EntityId, String, String, i64, i64), Bridge>::new();
    for slot in index.slots.keys().filter(|k| k.kind == "flow") {
        let Some(metrics) =
            stocks.get(&(&slot.entity, slot.basis.as_str(), &slot.net_of, &slot.dim))
        else {
            continue;
        };
        let (from, to) = slot
            .period
            .split_once("..")
            .unwrap_or((&slot.period, &slot.period));
        let (Some(start), Some(end)) = (
            PartialDate(from.to_owned()).to_start_ts(),
            PartialDate(to.to_owned()).to_end_ts(),
        ) else {
            continue;
        };
        for (metric, dated) in metrics {
            let Some(leg) = flow_leg(metric, &slot.metric) else {
                continue;
            };
            let Some(value) = index.agreed(slot) else {
                continue;
            };
            let bridge = out
                .entry((
                    slot.entity.clone(),
                    (*metric).to_owned(),
                    slot.basis.clone(),
                    start.0,
                    end.0,
                ))
                .or_insert_with(|| {
                    let mut legs = BTreeMap::new();
                    // An opening balance dated the day before the window or its first day.
                    for (name, target) in [("open", start.0), ("close", end.0)] {
                        if let Some(found) = dated
                            .iter()
                            .find(|(at, _)| (at - target).abs() <= DAY_MS)
                            .and_then(|(_, k)| index.agreed(k))
                        {
                            legs.insert(name, found);
                        }
                    }
                    Bridge {
                        entity: slot.entity.clone(),
                        metric: (*metric).to_owned(),
                        basis: slot.basis.clone(),
                        window: slot.period.clone(),
                        start: start.0,
                        end: end.0,
                        legs,
                    }
                });
            bridge.legs.entry(leg).or_insert(value);
        }
    }
    out.into_values().collect()
}
