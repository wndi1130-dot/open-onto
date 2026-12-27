//! Interval-safe, descriptive comparisons across exactly one coordinate.
//! A point that reproduces the pooled readings is part of every reversal.
use crate::{
    facet, horizon,
    model::*,
    period,
    quantity::{self, Index, Slot},
    rat::{BoxQ, Checked, Rat, Stop},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Axis {
    Period,
    Arm,
    Cohort,
    Basis,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub rate: BoxQ,
    pub weight: BoxQ,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decomposition {
    pub pooled: [BoxQ; 2],
    pub delta: BoxQ,
    pub rate_effect: BoxQ,
    pub mix_effect: BoxQ,
    /// A jointly attainable point. Interval endpoints are never combined
    /// as if each could be attained independently of all the others.
    pub point_delta: Rat,
    pub point_rate: Rat,
    pub point_mix: Rat,
    pub reversal: bool,
}

pub fn decompose(rows: &[[Cell; 2]], reported: [Option<BoxQ>; 2]) -> Checked<Decomposition> {
    if rows.len() < 2 {
        return Err(Stop::Missing);
    }
    let mut totals = [BoxQ::ZERO; 2];
    let mut weighted = [BoxQ::ZERO; 2];
    let mut center = [Rat::ZERO; 2];
    let mut sign = None;
    for row in rows {
        for (j, c) in row.iter().enumerate() {
            if !c.rate.valid() || !c.weight.valid() || c.weight.lo.n <= 0 {
                return Err(Stop::Invalid);
            }
            totals[j] = totals[j].add(c.weight)?;
            weighted[j] = weighted[j].add(c.rate.mul(c.weight)?)?;
            center[j] = center[j].add(c.rate.mid()?.mul(c.weight.mid()?)?)?;
        }
        let direction = row[1].rate.sub(row[0].rate)?.sign();
        sign = Some(match sign {
            None => direction,
            Some(s) if s == direction => s,
            _ => 0,
        });
    }
    let mut pooled = [BoxQ::ZERO; 2];
    for j in 0..2 {
        pooled[j] = weighted[j].div(totals[j])?;
        center[j] = center[j].div(totals[j].mid()?)?;
        if let Some(value) = reported[j] {
            if !value.valid() || !value.contains(center[j])? {
                return Err(Stop::Ambiguous);
            }
            pooled[j] = pooled[j].meet(value)?.ok_or(Stop::Invalid)?;
        }
    }
    let delta = pooled[1].sub(pooled[0])?;
    let mut rate_effect = BoxQ::ZERO;
    let mut mix_effect = BoxQ::ZERO;
    let mut point_rate = Rat::ZERO;
    let mut point_mix = Rat::ZERO;
    for [a, b] in rows {
        let (wa, wb) = (a.weight.div(totals[0])?, b.weight.div(totals[1])?);
        rate_effect = rate_effect.add(wa.add(wb)?.scale(Rat::HALF)?.mul(b.rate.sub(a.rate)?)?)?;
        mix_effect = mix_effect.add(a.rate.add(b.rate)?.scale(Rat::HALF)?.mul(wb.sub(wa)?)?)?;
        let (ra, rb) = (a.rate.mid()?, b.rate.mid()?);
        let (wa, wb) = (
            a.weight.mid()?.div(totals[0].mid()?)?,
            b.weight.mid()?.div(totals[1].mid()?)?,
        );
        point_rate = point_rate.add(wa.add(wb)?.mul(Rat::HALF)?.mul(rb.sub(ra)?)?)?;
        point_mix = point_mix.add(ra.add(rb)?.mul(Rat::HALF)?.mul(wb.sub(wa)?)?)?;
    }
    let point_delta = center[1].sub(center[0])?;
    if point_rate.add(point_mix)? != point_delta
        || !delta.contains(point_delta)?
        || !rate_effect.contains(point_rate)?
        || !mix_effect.contains(point_mix)?
    {
        return Err(Stop::Invalid);
    }
    Ok(Decomposition {
        pooled,
        delta,
        rate_effect,
        mix_effect,
        point_delta,
        point_rate,
        point_mix,
        reversal: delta.sign() != 0 && sign == Some(-delta.sign()),
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reversal {
    pub axis: Axis,
    pub from: String,
    pub to: String,
    pub entity: EntityId,
    pub metric: String,
    pub measurements: Vec<MeasurementId>,
    pub statements: Vec<StatementId>,
    pub decomposition: Decomposition,
}

impl Reversal {
    pub fn explanation(&self) -> String {
        let d = &self.decomposition;
        format!(
            "From {} to {}, every group moved against the total. At the printed values, changes in rates contribute {} and shifts in group weights contribute {}, giving {}. The total change lies in {}.",
            self.from, self.to, d.point_rate, d.point_mix, d.point_delta, d.delta
        )
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
    pub checked: usize,
    pub unresolved: usize,
    pub reversals: Vec<Reversal>,
}

fn coordinate(k: &Slot, axis: Axis) -> &str {
    match axis {
        Axis::Period => &k.period,
        Axis::Arm => &k.arm,
        Axis::Cohort => &k.cohort,
        Axis::Basis => &k.basis,
    }
}

fn remove_axis(k: &mut Slot, axis: Axis) {
    match axis {
        Axis::Period => k.period.clear(),
        Axis::Arm => k.arm.clear(),
        Axis::Cohort => k.cohort.clear(),
        Axis::Basis => k.basis.clear(),
    }
}

fn exact(index: &Index<'_>, k: &Slot, ids: &mut BTreeSet<MeasurementId>) -> Checked<BoxQ> {
    let readings = index.slots.get(k).ok_or(Stop::Missing)?;
    let mut value: Option<BoxQ> = None;
    for r in readings {
        ids.insert(r.m.id.clone());
        let v = r.exact.ok_or(Stop::Unlicensed)?;
        value = Some(if let Some(prior) = value {
            prior.meet(v)?.ok_or(Stop::Ambiguous)?
        } else {
            v
        });
    }
    value.ok_or(Stop::Missing)
}

fn cell(
    index: &Index<'_>,
    k: &Slot,
    ids: &mut BTreeSet<MeasurementId>,
    population: &mut Option<(String, &'static str, crate::units::Dim)>,
) -> Checked<Cell> {
    let rate = exact(index, k, ids)?;
    let rows = index.slots.get(k).ok_or(Stop::Missing)?;
    let links: BTreeSet<_> = rows
        .iter()
        .filter_map(|r| match &r.m.kind {
            QuantityKind::Intensive { weight, .. } => weight.as_ref(),
            _ => None,
        })
        .collect();
    if links.len() > 1 {
        return Err(Stop::Ambiguous);
    }
    let mut candidates = index.of_entity(&k.entity).filter(|(w, rs)| {
        matches!(w.kind, "stock" | "flow")
            && w.per.is_empty()
            && w.period == k.period
            && w.arm == k.arm
            && w.cohort == k.cohort
            && w.net_of.is_empty()
            && (w.basis == k.basis || w.basis.is_empty() && facet::reality(&k.basis).is_empty())
            && match links.first() {
                Some(id) => rs.iter().any(|r| &r.m.id == *id),
                None => !k.per.is_empty() && k.per == w.metric,
            }
    });
    let (w, _) = candidates.next().ok_or(Stop::Missing)?;
    if candidates.next().is_some() {
        return Err(Stop::Ambiguous);
    }
    // Normalizing weights cannot make unlike populations commensurable.
    // A matching label alone must not mix counts with mass or flows with stocks.
    let family = (w.metric.clone(), w.kind, w.dim.clone());
    if population.as_ref().is_some_and(|prior| prior != &family) {
        return Err(Stop::Unlicensed);
    }
    *population = Some(family);
    Ok(Cell {
        rate,
        weight: exact(index, w, ids)?,
    })
}

fn compare(
    index: &Index<'_>,
    parts: &BTreeSet<EntityId>,
    a: &Slot,
    b: &Slot,
) -> Checked<(Decomposition, BTreeSet<MeasurementId>)> {
    let mut ids = BTreeSet::new();
    let mut rows = Vec::new();
    let mut population = None;
    for part in parts {
        let at = |slot: &Slot| Slot {
            entity: part.clone(),
            ..slot.clone()
        };
        rows.push([
            cell(index, &at(a), &mut ids, &mut population)?,
            cell(index, &at(b), &mut ids, &mut population)?,
        ]);
    }
    let mut reported = [None; 2];
    for (j, k) in [a, b].iter().enumerate() {
        if index.slots.contains_key(*k) {
            reported[j] = Some(exact(index, k, &mut ids)?);
        }
    }
    if reported[0].is_some() != reported[1].is_some() {
        return Err(Stop::Missing);
    }
    Ok((decompose(&rows, reported)?, ids))
}

pub(crate) fn scan(s: &State, scope: Option<&InquiryId>, index: &Index<'_>) -> Report {
    let mut report = Report::default();
    for (whole, parts) in quantity::partitions(s, scope, &index.quotient) {
        if parts.len() < 2 {
            continue;
        }
        let Some(seed) = parts.first() else {
            continue;
        };
        for axis in [Axis::Period, Axis::Arm, Axis::Cohort, Axis::Basis] {
            let mut groups = BTreeMap::<Slot, Vec<&Slot>>::new();
            for (k, _) in index.of_entity(seed) {
                if k.kind != "intensive"
                    || k.per.is_empty()
                    || coordinate(k, axis).is_empty()
                    || k.period.is_empty()
                {
                    continue;
                }
                let mut key = k.clone();
                remove_axis(&mut key, axis);
                if axis == Axis::Period {
                    let Some(p) = period::parse_key(&k.period).filter(|p| p.period.is_calendar())
                    else {
                        continue;
                    };
                    key.period = format!("{:?}", p.period.cal());
                }
                groups.entry(key).or_default().push(k);
            }
            for mut family in groups.into_values() {
                if axis == Axis::Period {
                    family.sort_by_key(|k| period::parse_key(&k.period).map(|p| p.period.begins()));
                }
                // A third arm or an intervening period must not hide a valid
                // contrast. The other coordinates already match in this group.
                for pair in family
                    .iter()
                    .enumerate()
                    .flat_map(|(i, &left)| family[i + 1..].iter().map(move |&right| [left, right]))
                {
                    let total = |k: &Slot| Slot {
                        entity: whole.clone(),
                        ..k.clone()
                    };
                    let (a, b) = (total(pair[0]), total(pair[1]));
                    if facet::reality(&a.basis) != facet::reality(&b.basis) {
                        continue;
                    }
                    let Ok((decomposition, ids)) = compare(index, &parts, &a, &b) else {
                        report.unresolved += 1;
                        continue;
                    };
                    report.checked += 1;
                    if !decomposition.reversal {
                        continue;
                    }
                    let statements: BTreeSet<_> = ids
                        .iter()
                        .filter_map(|id| s.measurements.get(id))
                        .map(|m| m.statement.clone())
                        .filter(|id| horizon::within(s, id, scope))
                        .collect();
                    report.reversals.push(Reversal {
                        axis,
                        from: coordinate(&a, axis).into(),
                        to: coordinate(&b, axis).into(),
                        entity: whole.clone(),
                        metric: a.metric,
                        measurements: ids.into_iter().collect(),
                        statements: statements.into_iter().collect(),
                        decomposition,
                    });
                }
            }
        }
    }
    report
}
