//! A held-out residual is a conditional prediction, never a hard law.
use crate::{
    balance::{Finding, Report},
    facet,
    model::*,
    period,
    quantity::{Index, Reading, Slot, only_source},
    rat::{BoxQ, Checked, Rat, Stop},
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StagePrediction {
    pub entity: EntityId,
    pub period: String,
    /// First + second = third. This also covers subtraction.
    pub metrics: [String; 3],
    pub training: Vec<StatementId>,
    pub held_out: [MeasurementId; 3],
    pub residual: BoxQ,
    pub stressed: BoxQ,
    pub assumptions: Vec<String>,
    pub assumption_cost: u8,
}

fn origin<'a>(s: &'a State, r: &Reading<'_>) -> Option<&'a str> {
    let id = only_source(s.statements.get(&r.m.statement)?)?;
    let hash = &s.sources.get(id)?.text_sha256;
    (!hash.is_empty()).then_some(hash.as_str())
}

#[derive(Default)]
struct EvidencePair {
    matched: BTreeSet<StatementId>,
    veto: bool,
}

fn evidence(s: &State, index: &Index<'_>, slot: &Slot, other: &str) -> EvidencePair {
    let mut result = EvidencePair::default();
    let mut family = slot.clone();
    for (k, a) in &index.slots {
        if k.entity != slot.entity || k.metric != slot.metric || k.basis != slot.basis {
            continue;
        }
        family.period.clone_from(&k.period);
        if k != &family || k.period.is_empty() {
            continue;
        }
        let mut peer = k.clone();
        peer.basis = other.to_owned();
        let Some(b) = index.slots.get(&peer) else {
            continue;
        };
        for x in a {
            for y in b {
                let source =
                    |r: &Reading<'_>| s.statements.get(&r.m.statement).and_then(only_source);
                if source(x).is_none() || source(x) != source(y) {
                    continue;
                }
                let agrees = |p: Option<BoxQ>, q: Option<BoxQ>| matches!((p, q), (Some(u), Some(v)) if matches!(u.meet(v), Ok(Some(_))));
                if !agrees(x.exact, y.exact) || !agrees(x.coarse, y.coarse) {
                    result.veto = true;
                } else if index.quotient.basis_printed(x.m) && index.quotient.basis_printed(y.m) {
                    result
                        .matched
                        .extend([x.m.statement.clone(), y.m.statement.clone()]);
                }
            }
        }
    }
    result
}

pub(crate) fn stage_veto(s: &State, index: &Index<'_>, slot: &Slot, other: &str) -> bool {
    evidence(s, index, slot, other).veto
}

fn observers(s: &State, index: &Index<'_>, out: &mut Report) {
    let mut groups = BTreeMap::<Slot, Vec<_>>::new();
    for (k, rs) in &index.slots {
        if k.basis.is_empty() || k.period.is_empty() || k.record.is_some() {
            continue;
        }
        let mut key = k.clone();
        key.basis.clear();
        groups.entry(key).or_default().push((k, rs));
    }
    for group in groups.values() {
        for (i, &(a, xs)) in group.iter().enumerate() {
            for &(b, ys) in &group[i + 1..] {
                if facet::reality(&a.basis) != facet::reality(&b.basis) {
                    continue;
                }
                let ([x], [y]) = (xs.as_slice(), ys.as_slice()) else {
                    continue;
                };
                if !matches!((origin(s, x), origin(s, y)), (Some(u), Some(v)) if u != v)
                    || !index.quotient.basis_printed(x.m)
                    || !index.quotient.basis_printed(y.m)
                    || facet::header(x.m)
                    || facet::header(y.m)
                {
                    continue;
                }
                let (Some(p), Some(q), Some(r), Some(t)) = (x.exact, y.exact, x.coarse, y.coarse)
                else {
                    continue;
                };
                if p.meet(q) != Ok(None) || r.meet(t) != Ok(None) {
                    continue;
                }
                let mut e = evidence(s, index, a, &b.basis);
                if e.veto || e.matched.is_empty() {
                    continue;
                }
                e.matched
                    .extend([x.m.statement.clone(), y.m.statement.clone()]);
                out.findings.push(Finding {
                    passport: None,
                    title: format!("ProvenanceParallax: {} {}", a.metric, a.period),
                    arithmetic: format!("{p} vs {q}"),
                    measurements: vec![x.m.id.clone(), y.m.id.clone()],
                    statements: e.matched.into_iter().collect(),
                    assumption_cost: 1,
                    assumptions: vec![format!(
                        "{} and {} observe the same stage and support",
                        a.basis, b.basis
                    )],
                    proof: None,
                });
            }
        }
    }
}

type Point = [Rat; 3];

fn residual([x, y, z]: Point) -> Checked<Rat> {
    x.add(y)?.sub(z)
}

/// Tests the supplied moves only. Observed moves cannot certify unobserved ones.
pub fn move_safe(moves: &[Point]) -> Checked<bool> {
    if moves.is_empty() {
        return Err(Stop::Missing);
    }
    for &d in moves {
        if residual(d)? != Rat::ZERO {
            return Ok(false);
        }
    }
    Ok(true)
}

fn fit(rows: &[Point]) -> Checked<bool> {
    if rows.len() < 3 {
        return Ok(false);
    }
    let mut moves: Vec<Point> = Vec::new();
    let mut independent = false;
    for (i, &row) in rows.iter().enumerate() {
        if row.contains(&Rat::ZERO) || residual(row)? != Rat::ZERO {
            return Ok(false);
        }
        for j in 0..3 {
            let mut mutation = row;
            mutation[j] = row[j].add(Rat::ONE)?;
            if residual(mutation)? == Rat::ZERO {
                return Ok(false);
            }
            // With a frozen exact row, a shuffle can preserve every row
            // only by exchanging equal entries. Reject that degeneracy.
            if rows[..i].iter().any(|prior| prior[j] == row[j]) {
                return Ok(false);
            }
            let mut shuffled = row;
            shuffled[j] = rows[(i + 1) % rows.len()][j];
            if residual(shuffled)? == Rat::ZERO {
                return Ok(false);
            }
        }
        if i > 0 {
            let d = [
                row[0].sub(rows[0][0])?,
                row[1].sub(rows[0][1])?,
                row[2].sub(rows[0][2])?,
            ];
            if let Some(&[a, b, _]) = moves.first() {
                independent |= d[0].mul(b)? != d[1].mul(a)?;
            }
            moves.push(d);
        }
    }
    Ok(independent && move_safe(&moves)?)
}

type Series<'a> = BTreeMap<period::Period, BTreeMap<&'a str, (&'a Slot, &'a [Reading<'a>])>>;

fn forecast(s: &State, series: &Series<'_>, metrics: [&str; 3], out: &mut Report) -> Checked<()> {
    let mut training = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut points = Vec::new();
    for row in series.values() {
        if !metrics.iter().all(|key| row.contains_key(key)) {
            continue;
        }
        let mut sources = BTreeSet::new();
        let mut fine = [BoxQ::ZERO; 3];
        let mut coarse = fine;
        let mut ids = Vec::new();
        let mut statements = Vec::new();
        for (j, metric) in metrics.iter().enumerate() {
            let (_, readings) = row.get(*metric).ok_or(Stop::Missing)?;
            let [reading] = *readings else {
                return Err(Stop::Ambiguous);
            };
            if facet::header(reading.m) {
                return Err(Stop::Unlicensed);
            }
            let src = origin(s, reading).ok_or(Stop::Missing)?;
            if seen.contains(src) {
                return Err(Stop::Ambiguous);
            }
            sources.insert(src);
            fine[j] = reading.exact.ok_or(Stop::Missing)?;
            coarse[j] = reading.coarse.ok_or(Stop::Missing)?;
            ids.push(reading.m.id.clone());
            statements.push(reading.m.statement.clone());
        }
        seen.extend(sources);
        let diff = |v: [BoxQ; 3]| v[0].add(v[1])?.sub(v[2]);
        if points.len() < 3 {
            let centers =
                |v: [BoxQ; 3]| -> Checked<Point> { Ok([v[0].mid()?, v[1].mid()?, v[2].mid()?]) };
            let point = centers(fine)?;
            if point != centers(coarse)? {
                return Err(Stop::Ambiguous);
            }
            // Force each single-leg edit beyond both rounding envelopes.
            for mut v in [fine, coarse] {
                let step = diff(v)?.width()?.add(Rat::ONE)?;
                for j in 0..3 {
                    let saved = v[j];
                    v[j] = saved.add(BoxQ::point(step))?;
                    if diff(v)?.sign() == 0 {
                        return Err(Stop::Ambiguous);
                    }
                    v[j] = saved;
                }
            }
            training.extend(statements);
            points.push(point);
            if points.len() == 3 && !fit(&points)? {
                return Ok(());
            }
            continue;
        }
        let slot = row[metrics[0]].0;
        out.stage_predictions.push(StagePrediction {
            entity: slot.entity.clone(),
            period: slot.period.clone(),
            metrics: metrics.map(str::to_owned),
            training: training.iter().cloned().collect(),
            held_out: ids.try_into().map_err(|_| Stop::Missing)?,
            residual: diff(fine)?,
            stressed: diff(coarse)?,
            assumptions: vec![
                "the observed signed relation persists without additional terms".into(),
            ],
            assumption_cost: 1,
        });
    }
    Ok(())
}

pub(crate) fn analyze(s: &State, index: &Index<'_>, out: &mut Report) {
    observers(s, index, out);
    let mut groups = BTreeMap::<_, Series<'_>>::new();
    for (slot, readings) in &index.slots {
        if slot.record.is_some() || slot.metric.is_empty() {
            continue;
        }
        let Some(p) = period::parse_key(&slot.period) else {
            continue;
        };
        let Some(clock) = crate::gates::cadence(p.period) else {
            continue;
        };
        let mut key = slot.clone();
        key.metric.clear();
        key.period.clear();
        groups
            .entry((key, clock))
            .or_default()
            .entry(p.period)
            .or_default()
            .insert(&slot.metric, (slot, readings));
    }
    for series in groups.values().filter(|g| g.len() >= 4) {
        // The union of sum candidates is an acceleration only. Every
        // candidate must still fit the first three common periods.
        let mut tested = BTreeSet::new();
        for row in series.values() {
            let mut by_value = BTreeMap::new();
            let mut values = Vec::new();
            for (&name, &(_, readings)) in row {
                let [r] = readings else { continue };
                let Some(x) = r.exact.and_then(|v| v.mid().ok()) else {
                    continue;
                };
                by_value
                    .entry((x.n, x.d))
                    .or_insert_with(Vec::new)
                    .push(name);
                values.push((name, x));
            }
            for (i, &(a, x)) in values.iter().enumerate() {
                for &(b, y) in &values[i + 1..] {
                    let Ok(z) = x.add(y) else { continue };
                    for &c in by_value.get(&(z.n, z.d)).into_iter().flatten() {
                        if c != a && c != b && tested.insert([a, b, c]) {
                            let _ = forecast(s, series, [a, b, c], out);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(rows: [[i128; 3]; 3]) -> [Point; 3] {
        rows.map(|row| row.map(Rat::integer))
    }

    #[test]
    fn sensitive_training_does_not_prove_an_unseen_move() {
        let rows = points([[1, 10, 11], [2, 30, 32], [4, 20, 24]]);
        assert_eq!(fit(&rows), Ok(true));
        assert_eq!(move_safe(&[]), Err(Stop::Missing));
        assert_eq!(move_safe(&[[0, 0, -1].map(Rat::integer)]), Ok(false));
        assert_eq!(move_safe(&[[1, 0, 1].map(Rat::integer)]), Ok(true));
        for j in 0..3 {
            let mut changed = rows;
            changed[1][j] = changed[1][j].add(Rat::ONE).unwrap();
            assert_eq!(fit(&changed), Ok(false));
        }
    }

    #[test]
    fn degenerate_rank_and_inadequate_controls_abstain() {
        for rows in [
            [[0; 3]; 3],
            [[1, 2, 3], [2, 4, 6], [3, 6, 9]],
            [[1, 2, 3], [2, 2, 4], [4, 7, 11]],
            [[1, 2, 3], [2, 4, 6], [3, 7, 9]],
        ] {
            assert_eq!(fit(&points(rows)), Ok(false));
        }
        assert_eq!(fit(&[]), Ok(false));
    }
}
