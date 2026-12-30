//! Exact minimax sensor sets of cardinality at most two. With no polytope,
//! inputs are already projected into generator coordinates (G^T c, H G).
//! With a polytope the same vectors are in the original world coordinates.
use super::{MAX_SYMBOLS, TWO};
use crate::kernel::{
    Checked, Rat, Stop,
    lin::{self, Budget, RequestMeter},
    rat::require,
};

const MAX_CANDIDATES: usize = 16;
type Plane = (Vec<Rat>, Rat);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SensorRow {
    pub id: u32,
    pub coeffs: Vec<Rat>,
    pub noise: Rat,
    pub cost: Rat,
}

/// Each row is (coefficients, right-hand side). Coordinates are free unless
/// explicitly bounded. In particular there is no implicit unit box here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SensorPolytope {
    pub equalities: Vec<Plane>,
    pub inequalities: Vec<Plane>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SensorRadiusCertificate {
    pub sensor_ids: Vec<u32>,
    pub radius: Rat,
    pub dual_lambda: Vec<Rat>,
    pub counterworld_pos: Vec<Rat>,
    pub counterworld_neg: Vec<Rat>,
    /// Present exactly when the target values strictly straddle the query.
    pub straddles_threshold: Option<Rat>,
}

fn validate(
    target: &[Rat],
    candidates: &[SensorRow],
    poly: Option<&SensorPolytope>,
    threshold: Option<Rat>,
    b: &mut Budget,
) -> Checked<()> {
    if candidates.len() > MAX_CANDIDATES || (poly.is_none() && target.len() > MAX_SYMBOLS) {
        return Err(Stop::Limit);
    }
    if let Some(t) = threshold {
        t.validate()?;
    }
    let mut vector = |v: &[Rat]| -> Checked<()> {
        require(v.len() == target.len())?;
        b.spend(v.len().saturating_add(1))?;
        for x in v {
            x.validate()?;
        }
        Ok(())
    };
    vector(target)?;
    for (i, s) in candidates.iter().enumerate() {
        vector(&s.coeffs)?;
        s.cost.validate()?;
        s.noise.validate()?;
        require(s.cost.n >= 0 && s.noise.n >= 0 && candidates[..i].iter().all(|r| r.id != s.id))?;
    }
    if let Some(p) = poly {
        for (a, rhs) in p.equalities.iter().chain(&p.inequalities) {
            vector(a)?;
            rhs.validate()?;
        }
    }
    Ok(())
}

fn negated(v: &[Rat]) -> Checked<Vec<Rat>> {
    v.iter().map(|x| x.neg()).collect()
}

fn sign(x: Rat) -> Rat {
    Rat::integer(x.n.signum())
}

fn residual(g: Rat, i: usize, sensors: &[&SensorRow], lambda: &[Rat]) -> Checked<Rat> {
    sensors
        .iter()
        .zip(lambda)
        .try_fold(g, |r, (s, &l)| r.sub(s.coeffs[i].mul(l)?))
}

fn dual_value(
    target: &[Rat],
    sensors: &[&SensorRow],
    lambda: &[Rat],
    b: &mut Budget,
) -> Checked<Rat> {
    b.spend((target.len() + 1).saturating_mul(2 * sensors.len() + 2))?;
    let mut value = Rat::ZERO;
    for (i, &g) in target.iter().enumerate() {
        value = value.add(residual(g, i, sensors, lambda)?.abs()?)?;
    }
    for (s, &l) in sensors.iter().zip(lambda) {
        value = value.add(s.noise.mul(l.abs()?)?)?;
    }
    Ok(value)
}

/// On the line the objective is constant plus a weighted sum of absolute
/// distances. Sweep sorted breakpoints until the left slope changes sign.
fn one_sensor(target: &[Rat], s: &SensorRow, b: &mut Budget) -> Checked<Rat> {
    b.reserve(target.len() + 1, 2)?;
    b.spend((target.len() + 1) * 12)?;
    let mut points = Vec::with_capacity(target.len() + 1);
    points.push((Rat::ZERO, s.noise));
    for (&g, &a) in target.iter().zip(&s.coeffs) {
        if a.n != 0 {
            points.push((g.div(a)?, a.abs()?));
        }
    }
    points.sort_unstable_by(|a, b| a.0.cmp_valid(b.0));
    let half = Rat::sum(points.iter().map(|p| p.1))?.div(TWO)?;
    let mut left = Rat::ZERO;
    for (lambda, w) in points {
        left = left.add(w)?;
        if !left.cmp_valid(half).is_lt() {
            return Ok(lambda);
        }
    }
    Err(Stop::Invalid)
}

#[derive(Clone, Copy)]
struct Line {
    a: Rat,
    b: Rat,
    rhs: Rat,
    weight: Rat,
}

#[derive(Clone, Copy)]
struct Cut {
    point: [Rat; 2],
    weight: Rat,
}

fn intersect(x: Line, y: Line) -> Checked<Option<([Rat; 2], Rat)>> {
    let det = x.a.mul(y.b)?.sub(x.b.mul(y.a)?)?;
    if det.n == 0 {
        return Ok(None);
    }
    let u = x.rhs.mul(y.b)?.sub(x.b.mul(y.rhs)?)?.div(det)?;
    let v = x.a.mul(y.rhs)?.sub(x.rhs.mul(y.a)?)?.div(det)?;
    Ok(Some(([u, v], det.abs()?)))
}

/// Linear selection on each line, rather than evaluating all d residuals
/// at each of the O(d^2) intersections. A median by count halves the number
/// of remaining cuts even for highly unequal weights.
fn line_minimum(mut cuts: &mut [Cut], axis: usize, b: &mut Budget) -> Checked<[Rat; 2]> {
    let mut need = Rat::sum(cuts.iter().map(|c| c.weight))?.div(TWO)?;
    while !cuts.is_empty() {
        b.spend(cuts.len() * 4)?;
        let (left, pivot, right) = cuts.select_nth_unstable_by(cuts.len() / 2, |x, y| {
            x.point[axis].cmp_valid(y.point[axis])
        });
        let before = Rat::sum(left.iter().map(|c| c.weight))?;
        if need.cmp_valid(before).is_lt() {
            cuts = left;
        } else {
            let through = before.add(pivot.weight)?;
            if !need.cmp_valid(through).is_gt() {
                return Ok(pivot.point);
            }
            need = need.sub(through)?;
            cuts = right;
        }
    }
    Err(Stop::Invalid)
}

fn two_sensors(target: &[Rat], s: &[&SensorRow], b: &mut Budget) -> Checked<[Rat; 2]> {
    let n = target.len() + 2;
    b.reserve(n, 5 + 3 * n)?;
    let mut lines = Vec::with_capacity(n);
    for (i, &rhs) in target.iter().enumerate() {
        lines.push(Line {
            a: s[0].coeffs[i],
            b: s[1].coeffs[i],
            rhs,
            weight: Rat::ONE,
        });
    }
    lines.push(Line {
        a: Rat::ONE,
        b: Rat::ZERO,
        rhs: Rat::ZERO,
        weight: s[0].noise,
    });
    lines.push(Line {
        a: Rat::ZERO,
        b: Rat::ONE,
        rhs: Rat::ZERO,
        weight: s[1].noise,
    });
    let mut cuts: Vec<_> = (0..n).map(|_| Vec::with_capacity(n - 1)).collect();
    // Each unordered intersection is solved once. Along line i the slope
    // magnitude contributed by j is weight_j * |det(i,j)| in direction
    // (b_i,-a_i). Constant and parallel terms create no breakpoint.
    for (i, &x) in lines.iter().enumerate() {
        for (j, &y) in lines.iter().enumerate().skip(i + 1) {
            b.spend(14)?;
            if let Some((point, det)) = intersect(x, y)? {
                cuts[i].push(Cut {
                    point,
                    weight: det.mul(y.weight)?,
                });
                cuts[j].push(Cut {
                    point,
                    weight: det.mul(x.weight)?,
                });
            }
        }
    }
    let mut best: Option<(Rat, [Rat; 2])> = None;
    for (line, points) in lines.iter().zip(&mut cuts) {
        if points.is_empty() {
            continue;
        }
        let lambda = line_minimum(points, usize::from(line.b.n == 0), b)?;
        let value = dual_value(target, s, &lambda, b)?;
        if best.is_none_or(|(v, _)| value.cmp_valid(v).is_lt()) {
            best = Some((value, lambda));
        }
    }
    best.map(|(_, lambda)| lambda).ok_or(Stop::Invalid)
}

fn clamp(x: Rat, bound: Rat) -> Checked<Rat> {
    x.max(bound.neg()?)?.min(bound)
}

fn fill_active(
    d: &mut [Rat],
    active: &[usize],
    s: &[&SensorRow],
    lambda: &[Rat],
    b: &mut Budget,
) -> Checked<()> {
    if active.is_empty() {
        return Ok(());
    }
    let mut fixed = [Rat::ZERO; 2];
    let mut gap = [Rat::ZERO; 2];
    for (j, sensor) in s.iter().enumerate() {
        fixed[j] = lin::dot(&sensor.coeffs, d, b)?;
        let target = if lambda[j].n == 0 {
            clamp(fixed[j], sensor.noise)?
        } else {
            sign(lambda[j]).mul(sensor.noise)?
        };
        gap[j] = target.sub(fixed[j])?;
    }
    if s.len() == 1 {
        // Interpolate as many tied coordinates as necessary, including
        // negative coefficients. The attainable sum is an interval.
        for &i in active {
            let a = s[0].coeffs[i];
            d[i] = clamp(gap[0].div(a)?, Rat::ONE)?;
            gap[0] = gap[0].sub(a.mul(d[i])?)?;
        }
        return require(gap[0].n == 0);
    }
    if let [i, j] = *active {
        let line = |k: usize| Line {
            a: s[k].coeffs[i],
            b: s[k].coeffs[j],
            rhs: gap[k],
            weight: Rat::ONE,
        };
        if let Some(([x, y], _)) = intersect(line(0), line(1))?
            && x.abs()?.cmp_valid(Rat::ONE).is_le()
            && y.abs()?.cmp_valid(Rat::ONE).is_le()
        {
            d[i] = x;
            d[j] = y;
            return Ok(());
        }
    }
    // Only zero-residual coordinates are free. A zero dual multiplier
    // leaves an interval, not an equality. This also covers collinear rows.
    let n = active.len();
    b.reserve(2 * n + 5, n + 2)?;
    let mut rows = Vec::with_capacity(2 * n + 4);
    for j in 0..n {
        let mut a = vec![Rat::ZERO; n];
        a[j] = Rat::ONE;
        rows.push((negated(&a)?, Rat::ONE));
        rows.push((a, Rat::ONE));
    }
    for (j, sensor) in s.iter().enumerate() {
        let a: Vec<_> = active.iter().map(|&k| sensor.coeffs[k]).collect();
        let (hi, neg_lo) = if lambda[j].n == 0 {
            (sensor.noise.sub(fixed[j])?, sensor.noise.add(fixed[j])?)
        } else {
            (gap[j], gap[j].neg()?)
        };
        rows.push((negated(&a)?, neg_lo));
        rows.push((a, hi));
    }
    let (_, free) = lin::simplex(&vec![Rat::ZERO; n], &rows, true, b)?;
    for (&i, x) in active.iter().zip(free) {
        d[i] = x;
    }
    Ok(())
}

/// Return a dual minimizer and its complementary primal direction.
fn zonotope(target: &[Rat], s: &[&SensorRow], b: &mut Budget) -> Checked<(Vec<Rat>, Vec<Rat>)> {
    b.reserve(4, target.len() + 1)?;
    let lambda = match s {
        [] => vec![],
        [row] => vec![one_sensor(target, row, b)?],
        [_, _] => two_sensors(target, s, b)?.to_vec(),
        _ => return Err(Stop::Invalid),
    };
    let mut d = Vec::with_capacity(target.len());
    let mut active = Vec::with_capacity(target.len());
    for (i, &g) in target.iter().enumerate() {
        let r = residual(g, i, s, &lambda)?;
        d.push(sign(r));
        if r.n == 0 && s.iter().any(|row| row.coeffs[i].n != 0) {
            active.push(i);
        }
    }
    fill_active(&mut d, &active, s, &lambda, b)?;
    Ok((lambda, d))
}

/// Build the complete two-copy program, retaining both sides of every
/// equality. A shared noisy measurement permits a difference of 2 eta.
fn two_copy(
    target: &[Rat],
    s: &[&SensorRow],
    p: &SensorPolytope,
    b: &mut Budget,
) -> Checked<(Vec<Rat>, Vec<Plane>)> {
    let d = target.len();
    let n = d.checked_mul(2).ok_or(Stop::Limit)?;
    let count = p
        .equalities
        .len()
        .saturating_mul(4)
        .saturating_add(p.inequalities.len().saturating_mul(2))
        .saturating_add(2 * s.len());
    b.reserve(count.saturating_add(2), n.saturating_add(2))?;
    let mut rows = Vec::with_capacity(count);
    for (planes, equal) in [(&p.equalities, true), (&p.inequalities, false)] {
        for (a, rhs) in planes {
            for offset in [0, d] {
                let mut v = vec![Rat::ZERO; n];
                v[offset..offset + d].copy_from_slice(a);
                if equal {
                    rows.push((negated(&v)?, rhs.neg()?));
                }
                rows.push((v, *rhs));
            }
        }
    }
    let difference = |a: &[Rat]| -> Checked<Vec<Rat>> {
        let mut v = Vec::with_capacity(n);
        v.extend_from_slice(a);
        for x in a {
            v.push(x.neg()?);
        }
        Ok(v)
    };
    for sensor in s {
        let a = difference(&sensor.coeffs)?;
        let bound = sensor.noise.mul(TWO)?;
        rows.push((negated(&a)?, bound));
        rows.push((a, bound));
    }
    Ok((difference(target)?, rows))
}

fn straddles(lo: Rat, hi: Rat, threshold: Option<Rat>) -> Option<Rat> {
    threshold.filter(|&t| lo.cmp_valid(t).is_lt() && hi.cmp_valid(t).is_gt())
}

fn solve_set(
    target: &[Rat],
    s: &[&SensorRow],
    poly: Option<&SensorPolytope>,
    threshold: Option<Rat>,
    meter: &mut RequestMeter,
) -> Checked<SensorRadiusCertificate> {
    let cert = meter.with_budget(false, |b| {
        let (radius, dual_lambda, pos, neg) = if let Some(p) = poly {
            let (objective, rows) = two_copy(target, s, p, b)?;
            let (diameter, mut worlds) = lin::simplex(&objective, &rows, true, b)?;
            let neg = worlds.split_off(target.len());
            (diameter.div(TWO)?, Vec::new(), worlds, neg)
        } else {
            let (lambda, d) = zonotope(target, s, b)?;
            let radius = dual_value(target, s, &lambda, b)?;
            let neg = negated(&d)?;
            (radius, lambda, d, neg)
        };
        let lo = lin::dot(target, &neg, b)?;
        let hi = lin::dot(target, &pos, b)?;
        Ok(SensorRadiusCertificate {
            sensor_ids: s.iter().map(|row| row.id).collect(),
            radius,
            dual_lambda,
            counterworld_pos: pos,
            counterworld_neg: neg,
            straddles_threshold: straddles(lo, hi, threshold),
        })
    })?;
    meter.with_budget(true, |b| replay(target, s, poly, threshold, &cert, b))?;
    Ok(cert)
}

pub fn solve_sensor_radius(
    target: &[Rat],
    sensors: &[SensorRow],
    poly: Option<&SensorPolytope>,
    threshold: Option<Rat>,
    meter: &mut RequestMeter,
) -> Checked<SensorRadiusCertificate> {
    require(sensors.len() <= 2)?;
    meter.with_budget(false, |b| validate(target, sensors, poly, threshold, b))?;
    let mut s: Vec<_> = sensors.iter().collect();
    s.sort_unstable_by_key(|row| row.id);
    solve_set(target, &s, poly, threshold, meter)
}

/// In constrained mode no dual is serialized. Recover a supporting normal
/// independently: the objective must be a nonnegative combination of tight
/// planes. Check the combination itself, even after the feasibility solve.
/// This rejects feasible but suboptimal pairs, including identical worlds.
fn verify_polytope_bound(
    target: &[Rat],
    s: &[&SensorRow],
    p: &SensorPolytope,
    c: &SensorRadiusCertificate,
    b: &mut Budget,
) -> Checked<()> {
    let (objective, rows) = two_copy(target, s, p, b)?;
    b.reserve(1, rows.len() + objective.len())?;
    let mut worlds = c.counterworld_pos.clone();
    worlds.extend_from_slice(&c.counterworld_neg);
    let mut tight = Vec::with_capacity(rows.len());
    for (a, h) in &rows {
        if lin::dot(a, &worlds, b)? == *h {
            tight.push(a);
        }
    }
    let k = tight.len();
    b.reserve(2 * objective.len() + 1, k + 2)?;
    let mut constraints = Vec::with_capacity(2 * objective.len());
    for (i, &coeff) in objective.iter().enumerate() {
        let column: Vec<_> = tight.iter().map(|a| a[i]).collect();
        constraints.push((negated(&column)?, coeff.neg()?));
        constraints.push((column, coeff));
    }
    let (_, y) = lin::simplex(&vec![Rat::ZERO; k], &constraints, false, b)?;
    require(y.iter().all(|q| q.n >= 0))?;
    for (a, h) in constraints.iter().step_by(2) {
        require(lin::dot(a, &y, b)? == *h)?;
    }
    Ok(())
}

fn replay(
    target: &[Rat],
    s: &[&SensorRow],
    poly: Option<&SensorPolytope>,
    threshold: Option<Rat>,
    c: &SensorRadiusCertificate,
    b: &mut Budget,
) -> Checked<()> {
    c.radius.validate()?;
    require(c.radius.n >= 0 && c.sensor_ids.iter().copied().eq(s.iter().map(|row| row.id)))?;
    let (pos, neg) = (&c.counterworld_pos, &c.counterworld_neg);
    for world in [pos, neg] {
        require(world.len() == target.len())?;
        b.spend(world.len())?;
        for x in world {
            x.validate()?;
            if poly.is_none() {
                require(x.abs()?.cmp_valid(Rat::ONE).is_le())?;
            }
        }
        if let Some(p) = poly {
            for (a, h) in &p.equalities {
                require(lin::dot(a, world, b)? == *h)?;
            }
            for (a, h) in &p.inequalities {
                require(lin::dot(a, world, b)?.cmp_valid(*h).is_le())?;
            }
        }
    }
    for row in s {
        let gap = lin::dot(&row.coeffs, pos, b)?
            .sub(lin::dot(&row.coeffs, neg, b)?)?
            .abs()?;
        require(gap.cmp_valid(row.noise.mul(TWO)?).is_le())?;
    }
    let lo = lin::dot(target, neg, b)?;
    let hi = lin::dot(target, pos, b)?;
    require(hi.sub(lo)?.div(TWO)? == c.radius)?;
    require(straddles(lo, hi, threshold) == c.straddles_threshold)?;
    if let Some(p) = poly {
        require(c.dual_lambda.is_empty())?;
        verify_polytope_bound(target, s, p, c, b)
    } else {
        require(c.dual_lambda.len() == s.len())?;
        for l in &c.dual_lambda {
            l.validate()?;
        }
        // Recompute the upper bound directly from the input columns.
        b.spend((target.len() + 1) * (2 * s.len() + 2))?;
        let mut upper = Rat::ZERO;
        for (i, &g) in target.iter().enumerate() {
            let mut predicted = Rat::ZERO;
            for (row, &lambda) in s.iter().zip(&c.dual_lambda) {
                predicted = predicted.add(row.coeffs[i].mul(lambda)?)?;
            }
            upper = upper.add(g.sub(predicted)?.abs()?)?;
        }
        for (row, &lambda) in s.iter().zip(&c.dual_lambda) {
            upper = upper.add(row.noise.mul(lambda.abs()?)?)?;
        }
        require(upper == c.radius)
    }
}

/// Candidates may be the whole catalogue. IDs in a certificate must identify
/// a canonical subset, with dual coordinates in the same order.
pub fn verify_sensor_certificate(
    target: &[Rat],
    candidates: &[SensorRow],
    poly: Option<&SensorPolytope>,
    threshold: Option<Rat>,
    cert: &SensorRadiusCertificate,
    meter: &mut RequestMeter,
) -> Checked<()> {
    meter.with_budget(true, |b| {
        validate(target, candidates, poly, threshold, b)?;
        require(cert.sensor_ids.len() <= 2 && cert.sensor_ids.windows(2).all(|w| w[0] < w[1]))?;
        let sensors = cert
            .sensor_ids
            .iter()
            .map(|id| candidates.iter().find(|r| r.id == *id).ok_or(Stop::Invalid))
            .collect::<Checked<Vec<_>>>()?;
        replay(target, &sensors, poly, threshold, cert, b)
    })
}

/// Include the empty baseline and every singleton and unordered pair.
/// Lower radius, then total cost, then lexicographic sensor ID order.
pub fn rank_sensor_sets(
    target: &[Rat],
    candidates: &[SensorRow],
    poly: Option<&SensorPolytope>,
    threshold: Option<Rat>,
    meter: &mut RequestMeter,
) -> Checked<Vec<SensorRadiusCertificate>> {
    meter.with_budget(false, |b| validate(target, candidates, poly, threshold, b))?;
    let mut sorted: Vec<_> = candidates.iter().collect();
    sorted.sort_unstable_by_key(|row| row.id);
    let mut results = Vec::with_capacity(1 + sorted.len() * (sorted.len() + 1) / 2);
    let mut add = |set: &[&SensorRow]| -> Checked<()> {
        let cost = Rat::sum(set.iter().map(|s| s.cost))?;
        let c = solve_set(target, set, poly, threshold, meter)?;
        results.push((c, cost));
        Ok(())
    };
    add(&[])?;
    for (i, &x) in sorted.iter().enumerate() {
        add(&[x])?;
        for &y in &sorted[i + 1..] {
            add(&[x, y])?;
        }
    }
    meter.charge_search((results.len() * 10) as u64)?;
    results.sort_unstable_by(|(a, ca), (b, cb)| {
        a.radius
            .cmp_valid(b.radius)
            .then_with(|| ca.cmp_valid(*cb))
            .then_with(|| a.sensor_ids.cmp(&b.sensor_ids))
    });
    Ok(results.into_iter().map(|(c, _)| c).collect())
}
