//! Typed measurements indexed by what they claim to measure.
//!
//! The conservation checks compare two numbers only when entity, metric, period, basis and
//! deductions are all stated and equal. Anything less is counted and left alone, because a
//! check that guesses a missing field reports conflicts that are not in the documents.
use crate::{
    causal,
    horizon::{Definition, normalized, within},
    model::*,
    state::canonical_entities,
    units::{self, Dim, Interval},
};
use std::collections::{BTreeMap, BTreeSet};

/// One comparable quantity. `per` is empty for amounts and for ratios with no stated denominator.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Slot {
    pub entity: EntityId,
    pub metric: String,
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
}

#[derive(Debug, Default)]
pub(crate) struct Index<'a> {
    pub slots: BTreeMap<Slot, Vec<Reading<'a>>>,
    /// Period missing, or stated but not written in the cited quote.
    pub skipped_period: usize,
    /// Unit or bounds that cannot be put in canonical units.
    pub skipped_unit: usize,
    /// One statement gives two disjoint values for one slot ("rose from 5 to 7").
    pub skipped_ambiguous: usize,
}

/// Period as one exact key: `2025`, `2025-03`, or `start..end`.
fn period_key(m: &Measurement, st: &Statement) -> Option<String> {
    if !m.period_grounded {
        return None;
    }
    let join = |a: Option<&PartialDate>, b: Option<&PartialDate>| match (a, b) {
        (Some(a), Some(b)) if a == b => Some(a.0.clone()),
        (Some(a), Some(b)) => Some(format!("{}..{}", a.0, b.0)),
        _ => None,
    };
    let own = match &m.kind {
        QuantityKind::Stock { at } | QuantityKind::Intensive { at, .. } => {
            at.as_ref().map(|d| d.0.clone())
        }
        QuantityKind::Flow { from, to } => join(from.as_ref(), to.as_ref()),
    };
    if own.is_some() {
        return own;
    }
    let fallback = join(st.valid_from.as_ref(), st.valid_to.as_ref()).or_else(|| {
        // `valid_from = 2025` alone names the year itself.
        st.valid_from
            .as_ref()
            .filter(|d| st.valid_to.is_none() && d.0.len() <= 7)
            .map(|d| d.0.clone())
    })?;
    st.evidence
        .iter()
        .any(|e| crate::extract::period_grounded_in(&e.quote, &m.raw, &fallback))
        .then_some(fallback)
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
        let canonical = canonical_entities(s).0;
        let mut out = Self::default();
        for m in s.measurements.values() {
            if !within(s, &m.statement, scope) {
                continue;
            }
            let Some(st) = s.statements.get(&m.statement) else {
                continue;
            };
            let Some(period) = period_key(m, st) else {
                out.skipped_period += 1;
                continue;
            };
            let value = units::parse_unit(&m.unit).and_then(|u| {
                let iv = if m.lo == m.hi {
                    units::literal_interval(&m.raw, m.lo)?
                } else {
                    Interval::new(m.lo, m.hi)?
                };
                Ok((Interval::new(iv.lo * u.scale, iv.hi * u.scale)?, u.dim))
            });
            let Ok((value, dim)) = value else {
                out.skipped_unit += 1;
                continue;
            };
            let Definition { kind, net_of, per } = Definition::of(m);
            out.slots
                .entry(Slot {
                    entity: canonical.get(&m.entity).unwrap_or(&m.entity).clone(),
                    metric: normalized(&m.metric),
                    period,
                    basis: m.basis.as_deref().map(normalized).unwrap_or_default(),
                    net_of,
                    kind,
                    per,
                    dim,
                })
                .or_default()
                .push(Reading { m, value });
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
    out.push_str(&format!(" ({}", slot.period));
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
) -> BTreeMap<EntityId, BTreeSet<EntityId>> {
    let canonical = canonical_entities(s).0;
    let root = |id: &EntityId| canonical.get(id).unwrap_or(id).clone();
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
