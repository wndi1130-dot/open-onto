//! Exact leave-origin-out evidence and an optional, exploratory structural
//! predictor. No score produced here is a conflict or a proof premise.
use crate::{
    conservation::Analysis,
    gates,
    horizon::within,
    model::*,
    program::{self, Leaf, Op, Rule, Var, WorldProgram},
    quantity::Slot,
    rat::{BoxQ, Checked, Rat, Stop},
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Energy {
    pub e_exact: Rat,
    pub parallax: Rat,
    pub degenerate: bool,
    pub gap: Rat,
    pub direction: Option<i8>,
}
pub fn energy(observed: BoxQ, predicted: BoxQ, quantum: Rat) -> Checked<Energy> {
    if !observed.valid() || !predicted.valid() || !quantum.valid() || quantum.n <= 0 {
        return Err(Stop::Invalid);
    }
    let gap = observed
        .lo
        .max(predicted.lo)?
        .sub(observed.hi.min(predicted.hi)?)?
        .max(Rat::ZERO)?;
    let span = observed
        .hi
        .max(predicted.hi)?
        .sub(observed.lo.min(predicted.lo)?)?;
    Ok(Energy {
        gap,
        e_exact: gap.div(quantum)?,
        degenerate: span.n == 0,
        parallax: if span.n == 0 {
            Rat::ZERO
        } else {
            gap.div(span)?
        },
        direction: if gap.n == 0 {
            None
        } else {
            Some(if observed.lo.cmp_checked(predicted.hi)?.is_gt() {
                1
            } else {
                -1
            })
        },
    })
}

#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
pub struct Surprise {
    pub measurement: MeasurementId,
    pub statement: StatementId,
    pub evidence: Vec<StatementId>,
    pub observed: BoxQ,
    pub predicted: BoxQ,
    pub quantum: Rat,
    pub period: String,
    pub other_period: String,
    pub channel: String,
    #[serde(flatten)]
    pub energy: Energy,
}

fn score(x: &Leaf, b: BoxQ, support: &[&Leaf], channel: &str, period: &str) -> Option<Surprise> {
    if x.origins.is_empty()
        || support.is_empty()
        || support
            .iter()
            .any(|y| y.origins.is_empty() || !x.origins.is_disjoint(&y.origins))
    {
        return None;
    }
    let q = x.quantum?;
    let evidence = support
        .iter()
        .map(|l| l.statement.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    Some(Surprise {
        measurement: x.measurement.clone(),
        statement: x.statement.clone(),
        evidence,
        observed: x.bounds,
        predicted: b,
        quantum: q,
        period: x.period.clone(),
        other_period: period.into(),
        channel: channel.into(),
        energy: energy(x.bounds, b, q).ok()?,
    })
}

// Evaluate or invert a single directed relation, expanding only auxiliary
// ports. Other measured ports are independent evidence, never fitted values.
struct Neighborhood<'a> {
    leaves: BTreeMap<Var, &'a Leaf>,
    defs: BTreeMap<Var, (usize, &'a Op)>,
    licenses: BTreeMap<usize, BTreeSet<String>>,
}

impl Neighborhood<'_> {
    fn expand(
        &self,
        v: Var,
        root: Var,
        held: &Leaf,
        used: &mut BTreeSet<Var>,
        depth: usize,
    ) -> Checked<Option<BoxQ>> {
        if depth > 64 {
            return Err(Stop::Limit);
        }
        if v != root
            && let Some(l) = self.leaves.get(&v)
        {
            if v == held.var {
                return Ok(None);
            }
            if l.origins.is_empty() || !l.origins.is_disjoint(&held.origins) {
                return Err(Stop::Unlicensed);
            }
            used.insert(v);
            return Ok(Some(l.bounds));
        }
        let &(i, op) = self.defs.get(&v).ok_or(Stop::Missing)?;
        if self
            .licenses
            .get(&i)
            .is_some_and(|o| !o.is_disjoint(&held.origins))
        {
            return Err(Stop::Unlicensed);
        }
        let mut get = |x| self.expand(x, root, held, used, depth + 1);
        match op {
            Op::Parameter(b) => Ok(Some(*b)),
            Op::Affine(terms, c) => {
                let mut sum = BoxQ::point(*c);
                for &(x, k) in terms {
                    let Some(v) = get(x)? else { return Ok(None) };
                    sum = sum.add(v.scale(k)?)?;
                }
                Ok(Some(sum))
            }
            Op::Product(x, y) | Op::Quotient(x, y) => match (get(*x)?, get(*y)?) {
                (Some(a), Some(b)) => Ok(Some(if matches!(op, Op::Product(..)) {
                    a.mul(b)?
                } else {
                    a.div(b)?
                })),
                _ => Ok(None),
            },
            _ => Err(Stop::Unlicensed),
        }
    }
    fn solve(
        &self,
        v: Var,
        want: BoxQ,
        held: &Leaf,
        used: &mut BTreeSet<Var>,
        depth: usize,
    ) -> Checked<BoxQ> {
        if depth > 64 {
            return Err(Stop::Limit);
        }
        if v == held.var {
            return Ok(want);
        }
        let &(i, op) = self.defs.get(&v).ok_or(Stop::Missing)?;
        if self
            .licenses
            .get(&i)
            .is_some_and(|o| !o.is_disjoint(&held.origins))
        {
            return Err(Stop::Unlicensed);
        }
        let mut get = |x| self.expand(x, v, held, used, depth + 1);
        let (u, needed) = match op {
            Op::Affine(terms, c) => {
                let mut rem = want.sub(BoxQ::point(*c))?;
                let mut missing = None;
                for &(x, k) in terms {
                    if let Some(y) = get(x)? {
                        rem = rem.sub(y.scale(k)?)?
                    } else if missing.replace((x, k)).is_some() {
                        return Err(Stop::Ambiguous);
                    }
                }
                let (x, k) = missing.ok_or(Stop::Missing)?;
                (x, rem.div(BoxQ::point(k))?)
            }
            Op::Product(x, y) => match (get(*x)?, get(*y)?) {
                (None, Some(b)) => (*x, want.div(b)?),
                (Some(a), None) => (*y, want.div(a)?),
                _ => return Err(Stop::Ambiguous),
            },
            Op::Quotient(x, y) => match (get(*x)?, get(*y)?) {
                (None, Some(b)) if !b.contains(Rat::ZERO)? => (*x, want.mul(b)?),
                (Some(a), None) => {
                    let b = a.div(want)?;
                    if b.contains(Rat::ZERO)? {
                        return Err(Stop::ZeroDivisor);
                    }
                    (*y, b)
                }
                _ => return Err(Stop::Ambiguous),
            },
            _ => return Err(Stop::Unlicensed),
        };
        self.solve(u, needed, held, used, depth + 1)
    }
}
fn exact_program(s: &State, p: &WorldProgram, out: &mut Vec<Surprise>) {
    let roots = crate::causal::canonical_sources(s);
    let mut licenses: BTreeMap<_, _> = p
        .licenses
        .iter()
        .map(|(&i, ids)| (i, program::origins(s, &roots, ids)))
        .collect();
    // A directed formula printed with a reading is excluded if the formula
    // itself belongs to the held-out source. Training ancestry is transitive.
    for premise in &p.trusted_assumptions.cost_1_plus {
        licenses
            .entry(premise.rule)
            .or_default()
            .extend(premise.origins.iter().cloned());
    }
    let n = Neighborhood {
        leaves: p
            .trusted_assumptions
            .cost_0
            .iter()
            .map(|l| (l.var, l))
            .collect(),
        defs: p
            .rules
            .iter()
            .enumerate()
            .filter_map(|(i, r)| match r {
                Rule::Defines { to, op, .. } => Some((*to, (i, op))),
                _ => None,
            })
            .collect(),
        licenses,
    };
    for &root in p.observed_outputs.keys() {
        let Some(total) = n.leaves.get(&root) else {
            continue;
        };
        let mut stack = vec![root];
        let mut ports = BTreeSet::new();
        let mut seen = BTreeSet::new();
        while let Some(v) = stack.pop() {
            if !seen.insert(v) {
                continue;
            }
            if n.leaves.contains_key(&v) {
                ports.insert(v);
                if v != root {
                    continue;
                }
            }
            if let Some((_, op)) = n.defs.get(&v) {
                stack.extend(op.inputs());
            }
        }
        for v in ports {
            let held = n.leaves[&v];
            let mut used = BTreeSet::new();
            let implied = if v == root {
                n.expand(root, root, held, &mut used, 0).ok().flatten()
            } else if total.origins.is_disjoint(&held.origins) {
                used.insert(root);
                n.solve(root, total.bounds, held, &mut used, 0).ok()
            } else {
                None
            };
            if let Some(b) = implied
                && let Some(item) = score(
                    held,
                    b,
                    &used.into_iter().map(|v| n.leaves[&v]).collect::<Vec<_>>(),
                    "equation",
                    &held.period,
                )
            {
                out.push(item)
            }
        }
    }
}

// A path is chosen from typed incidence alone, never by the size or sign
// of its residual. A missing vertex is not an absolute-value observation.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Node {
    metric: String,
    period: String,
    net: BTreeSet<String>,
}
struct Edge<'a> {
    from: Option<Node>,
    to: Option<Node>,
    leaf: &'a Leaf,
    growth: bool,
    dim: crate::units::Dim,
}
fn ratio_cycles(rows: &[Edge<'_>], out: &mut Vec<Surprise>) {
    use crate::units::{Dim, dim_inverse, dim_product};
    if rows.len() > 2048 {
        return;
    }
    let mut adjacency = BTreeMap::<_, Vec<_>>::new();
    for (i, e) in rows.iter().enumerate() {
        adjacency.entry(&e.from).or_default().push((i, false));
        adjacency.entry(&e.to).or_default().push((i, true));
    }
    for e in rows {
        let held = e.leaf;
        let mut queue = std::collections::VecDeque::from([(
            &e.from,
            BoxQ::point(Rat::ONE),
            Dim::default(),
            Vec::new(),
        )]);
        let mut seen = BTreeSet::from([&e.from]);
        while let Some((node, value, dim, support)) = queue.pop_front() {
            if node == &e.to {
                if dim == e.dim && support.len() >= 2 {
                    let y = if e.growth {
                        value.sub(BoxQ::point(Rat::ONE)).ok()
                    } else {
                        Some(value)
                    };
                    if let Some(b) = y
                        && let Some(row) = score(held, b, &support, "gauge", &held.period)
                    {
                        out.push(row);
                    }
                }
                break;
            }
            if support.len() >= 32 {
                continue;
            }
            for &(i, back) in &adjacency[node] {
                let f = &rows[i];
                if !held.origins.is_disjoint(&f.leaf.origins) || f.leaf.origins.is_empty() {
                    continue;
                }
                let next = if back { &f.from } else { &f.to };
                if seen.contains(next) {
                    continue;
                }
                let Some(d) = (if back {
                    dim_inverse(&f.dim)
                } else {
                    Some(f.dim.clone())
                })
                .and_then(|d| dim_product(&dim, &d)) else {
                    continue;
                };
                let mut v = f.leaf.bounds;
                if f.growth {
                    let Ok(t) = v.add(BoxQ::point(Rat::ONE)) else {
                        continue;
                    };
                    v = t;
                }
                if v.lo.n <= 0 {
                    continue;
                }
                let Ok(product) = (if back { value.div(v) } else { value.mul(v) }) else {
                    continue;
                };
                let mut path = support.clone();
                path.push(f.leaf);
                seen.insert(next);
                queue.push_back((next, product, d, path));
            }
        }
    }
}

pub(crate) fn tier_a(s: &State, a: &Analysis<'_>, p: &WorldProgram) -> Vec<Surprise> {
    let leaves: BTreeMap<_, _> = p
        .trusted_assumptions
        .cost_0
        .iter()
        .map(|l| (&l.measurement, l))
        .collect();
    let mut out = vec![];
    exact_program(s, p, &mut out);
    let mut groups = BTreeMap::<Slot, Vec<(&Slot, &Leaf)>>::new();
    let mut gauges = BTreeMap::<_, Vec<_>>::new();
    for (k, rs) in &a.index.slots {
        let mut key = k.clone();
        key.period.clear();
        for r in rs {
            let Some(&l) = leaves.get(&r.m.id) else {
                continue;
            };
            groups.entry(key.clone()).or_default().push((k, l));
            if k.period.is_empty() {
                continue;
            }
            let ratio = k.kind == "intensive";
            if ratio
                && (k.per.is_empty() || r.m.denominator().is_some_and(crate::units::names_unit))
            {
                continue;
            }
            let growth = crate::quotient::base_period(&k.per);
            if let Some(base) = &growth
                && (!crate::period::parse_key(&k.period).is_some_and(|d| {
                    base.cal() == d.period.cal() && base.begins() < d.period.begins()
                }) || k.dim != crate::units::Dim::default())
            {
                continue;
            }
            let to = Node {
                metric: k.metric.clone(),
                period: k.period.clone(),
                net: k.net_of.clone(),
            };
            let from = if let Some(t) = &growth {
                Some(Node {
                    period: t.key(),
                    ..to.clone()
                })
            } else if ratio {
                Some(Node {
                    metric: k.per.clone(),
                    period: k.period.clone(),
                    net: BTreeSet::new(),
                })
            } else {
                None
            };
            if from.as_ref() == Some(&to) {
                continue;
            }
            gauges
                .entry((&k.entity, &k.record, &k.basis, &k.arm, &k.cohort))
                .or_default()
                .push(Edge {
                    from,
                    to: Some(to),
                    leaf: l,
                    growth: growth.is_some(),
                    dim: k.dim.clone(),
                });
        }
    }
    for rows in gauges.values() {
        if rows.iter().any(|e| e.from.is_some()) {
            ratio_cycles(rows, &mut out)
        }
    }
    for rows in groups.values() {
        for &(k, x) in rows {
            for &(other, y) in rows {
                if x.var == y.var {
                    continue;
                }
                let channel = if k.period == other.period {
                    "observer"
                } else {
                    "epoch"
                };
                if let Some(item) = score(x, y.bounds, &[y], channel, &other.period) {
                    out.push(item);
                }
            }
        }
    }
    for fork in &a.forks {
        if let (Some(&x), Some(&y)) = (leaves.get(&fork.a), leaves.get(&fork.b)) {
            for (l, r) in [(x, y), (y, x)] {
                if let Some(item) = score(l, r.bounds, &[r], "basis", &r.period) {
                    out.push(item);
                }
            }
        }
    }
    out.sort_by(|a, b| {
        b.energy
            .e_exact
            .cmp_checked(a.energy.e_exact)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.measurement.cmp(&b.measurement))
            .then_with(|| a.evidence.cmp(&b.evidence))
    });
    out.dedup();
    out
}

pub const DIM: usize = 16;
pub type Port = [i128; DIM];
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Example {
    pub origins: BTreeSet<String>,
    pub target: Port,
    pub context: Port,
    /// Coordinates with a shared measurement channel are erased in ablation.
    pub shared: [bool; DIM],
}
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Jepa {
    pub eligible: usize,
    pub reason: Option<String>,
    pub folds: [usize; 4],
    pub r_eff: Option<Rat>,
    pub sse: Option<Rat>,
    pub sst: Option<Rat>,
    pub ablated_sse: Option<Rat>,
    pub held_out_r2: Option<Rat>,
    pub ablated_r2: Option<Rat>,
    pub ablation_delta: Option<Rat>,
    pub epps_pulley: Option<f64>,
    pub hints: Vec<Rat>,
}
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Prediction {
    pub tier_a: Vec<Surprise>,
    pub tier_b: Jepa,
}

pub fn origin_folds(examples: &[Example]) -> Checked<Vec<usize>> {
    let mut owner = BTreeMap::new();
    let mut parents: Vec<_> = (0..examples.len()).collect();
    fn root(p: &mut [usize], mut i: usize) -> usize {
        while p[i] != i {
            p[i] = p[p[i]];
            i = p[i];
        }
        i
    }
    for (i, row) in examples.iter().enumerate() {
        if row.origins.is_empty() {
            return Err(Stop::Missing);
        }
        for o in &row.origins {
            if let Some(&j) = owner.get(o) {
                let a = root(&mut parents, i);
                let b = root(&mut parents, j);
                parents[a.max(b)] = a.min(b);
            } else {
                owner.insert(o, i);
            }
        }
    }
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for i in 0..examples.len() {
        groups.entry(root(&mut parents, i)).or_default().push(i);
    }
    let mut groups: Vec<_> = groups.into_values().collect();
    groups.sort_by_key(|g| std::cmp::Reverse(g.len()));
    let mut folds = vec![0; examples.len()];
    let mut sizes = [0; 4];
    for group in groups {
        let f = (0..4).min_by_key(|&f| sizes[f]).ok_or(Stop::Missing)?;
        sizes[f] += group.len();
        for i in group {
            folds[i] = f;
        }
    }
    Ok(folds)
}

fn add(a: i128, b: i128) -> Checked<i128> {
    a.checked_add(b).ok_or(Stop::Overflow)
}
fn mul(a: i128, b: i128) -> Checked<i128> {
    a.checked_mul(b).ok_or(Stop::Overflow)
}
fn moment(n: i128, xy: i128, x: i128, y: i128) -> Checked<i128> {
    mul(n, xy)?.checked_sub(mul(x, y)?).ok_or(Stop::Overflow)
}
type Matrix = [[Rat; DIM]; DIM];
const ZERO: Matrix = [[Rat::ZERO; DIM]; DIM];
fn covariance(data: &[(Port, Port)]) -> Checked<(Matrix, Matrix, Port, Port)> {
    let mut sx = [0; DIM];
    let mut sy = [0; DIM];
    let mut xx = [[0; DIM]; DIM];
    let mut xy = xx;
    for (x, y) in data {
        for i in 0..DIM {
            sx[i] = add(sx[i], x[i])?;
            sy[i] = add(sy[i], y[i])?;
            for j in 0..DIM {
                xx[i][j] = add(xx[i][j], mul(x[i], x[j])?)?;
                xy[i][j] = add(xy[i][j], mul(x[i], y[j])?)?;
            }
        }
    }
    let n = data.len() as i128;
    let mut a = ZERO;
    let mut b = ZERO;
    for i in 0..DIM {
        for j in 0..DIM {
            a[i][j] = Rat::integer(moment(n, xx[i][j], sx[i], sx[j])?);
            b[i][j] = Rat::integer(moment(n, xy[i][j], sx[i], sy[j])?);
        }
    }
    Ok((a, b, sx, sy))
}

pub fn participation(rows: &[Port]) -> Checked<Rat> {
    let data: Vec<_> = rows.iter().map(|&r| (r, r)).collect();
    let (a, _, _, _) = covariance(&data)?;
    let mut trace = Rat::ZERO;
    let mut norm = Rat::ZERO;
    for (i, row) in a.iter().enumerate() {
        trace = trace.add(row[i])?;
        for &v in row {
            norm = norm.add(v.mul(v)?)?;
        }
    }
    if norm.n == 0 {
        return Ok(Rat::ZERO);
    }
    trace.mul(trace)?.div(norm)
}

// Integer fixed-point features, exact rational lift at each LDLᵀ division.
// The moments are scaled by n to center without rounding. λ is therefore 4n.
#[allow(clippy::needless_range_loop)]
fn ridge(a: &Matrix, b: &Matrix, n: usize, size: usize, prior: &Matrix) -> Checked<Matrix> {
    let lambda = Rat::integer(4 * n as i128);
    let mut l = ZERO;
    let mut d = [Rat::ZERO; DIM];
    for j in 0..size {
        for i in j..size {
            let mut x = a[i][j];
            for k in 0..j {
                x = x.sub(l[i][k].mul(l[j][k])?.mul(d[k])?)?;
            }
            if i == j {
                d[j] = x.add(lambda)?;
                if d[j].n <= 0 {
                    return Err(Stop::Invalid);
                }
                l[j][j] = Rat::ONE;
            } else {
                l[i][j] = x.div(d[j])?;
            }
        }
    }
    let mut w = ZERO;
    for y in 0..DIM {
        let mut z = [Rat::ZERO; DIM];
        for i in 0..size {
            let mut x = b[i][y].add(lambda.mul(prior[i][y])?)?;
            for j in 0..i {
                x = x.sub(l[i][j].mul(z[j])?)?;
            }
            z[i] = x;
        }
        for i in (0..size).rev() {
            let mut x = z[i].div(d[i])?;
            for j in i + 1..size {
                x = x.sub(l[j][i].mul(w[j][y])?)?;
            }
            w[i][y] = x;
        }
    }
    Ok(w)
}

/// Fixed-order empirical characteristic-function diagnostic. It is never
/// consulted by the admission predicate or any arithmetic proof.
fn diagnostic(ports: &[Port]) -> f64 {
    let n = ports.len() as f64;
    let mut sum = 0.;
    for j in 0..16u8 {
        let h = Sha256::digest([j]);
        let values: Vec<_> = ports
            .iter()
            .map(|x| {
                x.iter()
                    .enumerate()
                    .map(|(i, &v)| if h[i] & 1 == 0 { v as f64 } else { -(v as f64) })
                    .sum::<f64>()
            })
            .collect();
        let mean = values.iter().sum::<f64>() / n;
        let scale = (values.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n).sqrt();
        for t in [0.5_f64, 1., 2.] {
            let (mut re, mut im) = (0., 0.);
            for x in &values {
                let z = if scale > 0. {
                    t * (x - mean) / scale
                } else {
                    0.
                };
                re += z.cos();
                im += z.sin();
            }
            sum += (re / n - (-t * t / 2.).exp()).powi(2) + (im / n).powi(2);
        }
    }
    sum / 48.
}

fn fit_cv(rows: &[Example], folds: &[usize], r: &mut Jepa) -> Checked<()> {
    let targets: Vec<_> = rows.iter().map(|x| x.target).collect();
    let rank = participation(&targets)?;
    r.r_eff = Some(rank);
    r.epps_pulley = Some(diagnostic(&targets));
    if rank.cmp_checked(Rat::integer(3))?.is_lt() {
        r.reason = Some("participation rank below 3".into());
        return Ok(());
    }
    let mut sse = [Rat::ZERO; 2];
    let mut sst = Rat::ZERO;
    let mut losses = vec![Rat::ZERO; rows.len()];
    for f in 0..4 {
        let training: Vec<_> = rows
            .iter()
            .zip(folds)
            .filter_map(|(x, &g)| (g != f).then_some(x))
            .collect();
        let n = training.len();
        if n == 0 || n == rows.len() {
            return Err(Stop::Missing);
        }
        // A column copied verbatim from a target is a shared channel even
        // when the caller forgot to mark it. Detect it on training only.
        let copy: [bool; DIM] = std::array::from_fn(|j| {
            (0..DIM).any(|k| training.iter().all(|x| x.context[j] == x.target[k]))
        });
        for (ablation, loss) in sse.iter_mut().enumerate() {
            let context = |row: &Example| {
                std::array::from_fn(|i| {
                    if ablation == 1 && (row.shared[i] || copy[i]) {
                        0
                    } else {
                        row.context[i]
                    }
                })
            };
            let data: Vec<_> = training
                .iter()
                .map(|row| (context(row), row.target))
                .collect();
            let (a, b, sx, sy) = covariance(&data)?;
            let coarse = ridge(&a, &b, n, 4, &ZERO)?;
            let w = ridge(&a, &b, n, DIM, &coarse)?;
            for (i, row) in rows.iter().enumerate().filter(|(i, _)| folds[*i] == f) {
                let x = context(row);
                let mut err = Rat::ZERO;
                for (j, &target) in row.target.iter().enumerate() {
                    let y = Rat::integer(target).sub(Rat::new(sy[j], n as i128)?)?;
                    if ablation == 0 {
                        sst = sst.add(y.mul(y)?)?;
                    }
                    let mut residual = y;
                    for k in 0..DIM {
                        if w[k][j].n != 0 {
                            let centered = Rat::integer(x[k]).sub(Rat::new(sx[k], n as i128)?)?;
                            residual = residual.sub(w[k][j].mul(centered)?)?;
                        }
                    }
                    err = err.add(residual.mul(residual)?)?;
                }
                *loss = loss.add(err)?;
                if ablation == 1 {
                    losses[i] = err;
                }
            }
        }
    }
    r.sse = Some(sse[0]);
    r.ablated_sse = Some(sse[1]);
    r.sst = Some(sst);
    if sst.n <= 0 {
        return Err(Stop::Invalid);
    }
    let full = Rat::ONE.sub(sse[0].div(sst)?)?;
    let masked = Rat::ONE.sub(sse[1].div(sst)?)?;
    r.held_out_r2 = Some(full);
    r.ablated_r2 = Some(masked);
    r.ablation_delta = Some(full.sub(masked)?);
    if full.n <= 0 {
        r.reason = Some("nonpositive held-out R²".into());
    } else if masked.n <= 0 {
        r.reason = Some("nonpositive R² after shared-channel ablation".into());
    } else {
        r.hints = losses;
    }
    Ok(())
}
pub fn jepa(rows: &[Example], enabled: bool) -> Jepa {
    let mut report = Jepa {
        eligible: rows.len(),
        ..Jepa::default()
    };
    if !enabled {
        report.reason = Some("disabled".into());
    } else if rows.len() < 32 {
        report.reason = Some("fewer than 32 eligible rows".into());
    } else if rows.len() > 8192 {
        report.reason = Some("example limit".into());
    } else {
        let result = origin_folds(rows).and_then(|folds| {
            for &f in &folds {
                report.folds[f] += 1;
            }
            if report.folds.contains(&0) {
                return Err(Stop::Missing);
            }
            fit_cv(rows, &folds, &mut report)
        });
        if let Err(e) = result {
            report.reason = Some(format!("origin-isolated fit unavailable ({e:?})"));
            report.hints.clear();
        }
    }
    report
}

fn examples(
    s: &State,
    scope: Option<&InquiryId>,
    a: &Analysis<'_>,
    p: &WorldProgram,
) -> Vec<Example> {
    let roots = crate::causal::canonical_sources(s);
    let mut ports = BTreeMap::<EntityId, Port>::new();
    let mut support = BTreeMap::<EntityId, BTreeSet<String>>::new();
    let mut neighbors = BTreeMap::<EntityId, BTreeSet<EntityId>>::new();
    let mut vars = BTreeMap::new();
    for l in &p.trusted_assumptions.cost_0 {
        let Some(m) = s.measurements.get(&l.measurement) else {
            continue;
        };
        vars.insert(l.var, &l.entity);
        let x = ports.entry(l.entity.clone()).or_default();
        let kind = match m.kind {
            QuantityKind::Stock { .. } => 0,
            QuantityKind::Flow { .. } => 1,
            QuantityKind::Intensive { .. } => 2,
        };
        x[kind] += 1;
        if !l.period.is_empty() {
            x[13] += 1;
        }
        support
            .entry(l.entity.clone())
            .or_default()
            .extend(l.origins.iter().cloned());
    }
    for k in a.index.slots.keys() {
        let rank = k.dim.si.iter().filter(|&&i| i != 0).count() + k.dim.custom.len();
        let x = ports.entry(k.entity.clone()).or_default();
        x[12] = x[12].max(rank as i128);
    }
    for link in s.links.values().filter(|l| within(s, &l.statement, scope)) {
        ports.entry(link.src.clone()).or_default()[5] += 1;
        ports.entry(link.dst.clone()).or_default()[4] += 1;
        for (u, v) in [(&link.src, &link.dst), (&link.dst, &link.src)] {
            neighbors.entry(u.clone()).or_default().insert(v.clone());
            support
                .entry(u.clone())
                .or_default()
                .extend(program::origins(
                    s,
                    &roots,
                    std::slice::from_ref(&link.statement),
                ));
        }
    }
    for h in s
        .hyperlinks
        .values()
        .filter(|h| within(s, &h.statement, scope))
    {
        for m in &h.members {
            let slot = match m.role {
                HyperRole::Inhibitor => 6,
                HyperRole::Effect => 4,
                HyperRole::Condition | HyperRole::Cause | HyperRole::Agent => 7,
                HyperRole::Member => 3,
            };
            ports.entry(m.entity.clone()).or_default()[slot] += 1;
            support
                .entry(m.entity.clone())
                .or_default()
                .extend(program::origins(
                    s,
                    &roots,
                    std::slice::from_ref(&h.statement),
                ));
            for peer in h.members.iter().filter(|peer| peer.entity != m.entity) {
                neighbors
                    .entry(m.entity.clone())
                    .or_default()
                    .insert(peer.entity.clone());
            }
        }
    }
    for (i, r) in p.rules.iter().enumerate() {
        let (kind, inputs) = match r {
            Rule::Defines { to, op, .. } => {
                let k = match op {
                    Op::Affine(..) => 8,
                    Op::Product(..) | Op::Quotient(..) => 9,
                    Op::Lag { .. } => 11,
                    _ => continue,
                };
                let mut vs = op.inputs();
                vs.push(*to);
                (k, vs)
            }
            Rule::AtMost(x, y) | Rule::AtLeast(x, y) => (10, vec![*x, *y]),
            _ => continue,
        };
        let mut ancestry = BTreeSet::new();
        if let Some(ids) = p.licenses.get(&i) {
            ancestry.extend(program::origins(s, &roots, ids));
        }
        ancestry.extend(program::origins(
            s,
            &roots,
            &p.support(inputs.iter().copied()),
        ));
        for entity in inputs
            .iter()
            .filter_map(|x| vars.get(x))
            .copied()
            .collect::<BTreeSet<_>>()
        {
            support
                .entry(entity.clone())
                .or_default()
                .extend(ancestry.iter().cloned());
            let v = ports.entry(entity.clone()).or_default();
            v[kind] += 1;
            if kind != 10 {
                v[15] += 1;
            }
        }
    }
    for (e, x) in &mut ports {
        x[14] = support.get(e).map_or(0, |s| s.len() as i128);
        let n = x[..4].iter().sum::<i128>().max(1);
        let laws = x[8..12].iter().sum::<i128>().max(1);
        for (i, z) in x.iter_mut().enumerate() {
            *z = match i {
                0..=3 | 13 => *z * 16 / n,
                8..=11 | 15 => *z * 16 / laws,
                _ => (*z).min(16),
            };
        }
    }
    let mut rows = vec![];
    for (entity, peers) in &neighbors {
        let (Some(target), Some(ancestry)) = (ports.get(entity), support.get(entity)) else {
            continue;
        };
        let mut context = [0; DIM];
        let mut count = 0;
        let mut all = ancestry.clone();
        for peer in peers {
            if let (Some(other), Some(src)) = (ports.get(peer), support.get(peer)) {
                // Only structural channels travel over a relation. Include
                // *all* contributing origins in the fold component.
                if peer == entity {
                    continue;
                }
                for (x, y) in context.iter_mut().zip(other) {
                    *x += y;
                }
                all.extend(src.iter().cloned());
                count += 1;
            }
        }
        if count == 0 || all.is_empty() {
            continue;
        }
        for x in &mut context {
            *x /= count;
        }
        let mut shared = [false; DIM];
        shared[4..12].fill(true);
        shared[14..].fill(true);
        rows.push(Example {
            origins: all,
            target: *target,
            context,
            shared,
        });
    }
    rows
}

pub(crate) fn from_analysis(
    s: &State,
    scope: Option<&InquiryId>,
    a: &Analysis<'_>,
    p: &WorldProgram,
    enabled: bool,
) -> Prediction {
    let rows = if enabled {
        examples(s, scope, a, p)
    } else {
        vec![]
    };
    Prediction {
        tier_a: tier_a(s, a, p),
        tier_b: jepa(&rows, enabled),
    }
}

pub fn predict(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
    enabled: bool,
) -> Result<Prediction, String> {
    let a = gates::analysis(s, scope, texts)?;
    let report = gates::from_analysis(s, scope, &a, texts);
    let p = program::from_analysis(s, scope, &a, &report);
    Ok(from_analysis(s, scope, &a, &p, enabled))
}
