//! Small, bounded exact linear systems. Variables are free in sign. Each row
//! states a·x ≤ b. Both sides of one quote or equation carry the same group.
//! The checkers consume only the original rows and an explicit witness.
pub use crate::rat::Stop;
use crate::rat::{BoxQ, Checked, Rat};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, VecDeque};

pub const MAX_VARS: usize = 32;
pub const MAX_ROWS: usize = 96;
pub const MAX_PIVOTS: usize = 256;
pub const MAX_PROOF_GROUPS: usize = 32;
pub const MAX_DISPLAY_QUOTES: usize = 5;
const MAX_TREE_SIZE: usize = 65_536;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    pub a: Vec<(usize, Rat)>,
    pub b: Rat,
    pub group: usize,
}

impl Row {
    pub fn new(a: Vec<(usize, Rat)>, b: Rat, group: usize) -> Self {
        Self { a, b, group }
    }
    pub fn bounds(var: usize, v: BoxQ, group: usize) -> Checked<[Self; 2]> {
        if !v.valid() {
            return Err(Stop::Invalid);
        }
        Ok([
            Self::new(vec![(var, Rat::ONE)], v.hi, group),
            Self::new(vec![(var, Rat::NEG_ONE)], v.lo.neg()?, group),
        ])
    }
    pub fn equality(self) -> Checked<[Self; 2]> {
        let opposite = Self {
            a: self
                .a
                .iter()
                .map(|(j, c)| Ok((*j, c.neg()?)))
                .collect::<Checked<_>>()?,
            b: self.b.neg()?,
            group: self.group,
        };
        Ok([self, opposite])
    }
    fn valid(&self, n: usize) -> bool {
        self.b.valid() && self.a.iter().all(|(j, c)| *j < n && c.valid())
    }
    fn satisfied(&self, point: &[Rat]) -> Checked<bool> {
        let lhs = self.a.iter().try_fold(Rat::ZERO, |s, (j, c)| {
            s.add(c.mul(*point.get(*j).ok_or(Stop::Invalid)?)?)
        })?;
        Ok(!lhs.cmp_checked(self.b)?.is_gt())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dual {
    /// Original row indices, each once, with strictly positive weights.
    pub weights: Vec<(usize, Rat)>,
    pub margin: Rat,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Iis {
    pub groups: Vec<usize>,
    pub dual: Dual,
    /// For each omitted group, a feasible point for all remaining groups.
    pub deletions: Vec<(usize, Vec<Rat>)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Point(Vec<Rat>),
    Empty(Dual),
    Unknown(Stop),
}

pub fn verify_point(vars: usize, rows: &[Row], point: &[Rat]) -> bool {
    point.len() == vars
        && point.iter().all(|q| q.valid())
        && rows
            .iter()
            .all(|r| r.valid(vars) && r.satisfied(point) == Ok(true))
}

/// Independent original-coordinate Farkas replay. Recompute both sides, including
/// the strict margin. The artificial basis and reduced costs play no role here.
fn dual_margin(vars: usize, rows: &[Row], weights: &[(usize, Rat)]) -> Checked<Rat> {
    if vars > MAX_TREE_SIZE
        || weights.is_empty()
        || weights.len() > rows.len()
        || !rows.iter().all(|r| r.valid(vars))
    {
        return Err(Stop::Invalid);
    }
    let mut seen = vec![false; rows.len()];
    let mut coeffs = vec![Rat::ZERO; vars];
    let mut rhs = Rat::ZERO;
    for &(i, w) in weights {
        let row = rows.get(i).ok_or(Stop::Invalid)?;
        if !w.valid() || w.n <= 0 || seen[i] {
            return Err(Stop::Invalid);
        }
        seen[i] = true;
        for &(j, a) in &row.a {
            coeffs[j] = coeffs[j].add(w.mul(a)?)?;
        }
        rhs = rhs.add(w.mul(row.b)?)?;
    }
    if rhs.n >= 0 || coeffs.iter().any(|q| q.n != 0) {
        return Err(Stop::Invalid);
    }
    rhs.neg()
}

pub fn verify_dual(vars: usize, rows: &[Row], dual: &Dual) -> bool {
    dual.margin.valid() && dual_margin(vars, rows, &dual.weights) == Ok(dual.margin)
}

pub fn verify_iis(vars: usize, rows: &[Row], proof: &Iis) -> bool {
    let n = proof.groups.len();
    if !(1..=MAX_PROOF_GROUPS).contains(&n)
        || proof.deletions.len() != n
        || !verify_dual(vars, rows, &proof.dual)
    {
        return false;
    }
    let groups: BTreeSet<_> = proof.groups.iter().copied().collect();
    let support: BTreeSet<_> = proof
        .dual
        .weights
        .iter()
        .map(|(i, _)| rows[*i].group)
        .collect();
    if groups.len() != n || groups != support {
        return false;
    }
    let mut seen = BTreeSet::new();
    proof.deletions.iter().all(|(g, point)| {
        groups.contains(g)
            && seen.insert(*g)
            && point.len() == vars
            && point.iter().all(|q| q.valid())
            && rows
                .iter()
                .filter(|r| r.group != *g && groups.contains(&r.group))
                .all(|r| r.satisfied(point) == Ok(true))
    })
}

/// Least-index entering column and least basic index on a ratio tie (Bland).
/// Columns are x+, x−, signed slacks, artificials, RHS. The artificial block
/// remains B⁻¹ after any pivot, including when artificials have left the basis.
pub fn solve_phase1(vars: usize, rows: &[Row]) -> Phase {
    phase(vars, rows).unwrap_or_else(Phase::Unknown)
}

fn phase(n: usize, rows: &[Row]) -> Checked<Phase> {
    let m = rows.len();
    if n > MAX_VARS || m > MAX_ROWS || rows.iter().any(|r| r.a.len() > MAX_ROWS) {
        return Err(Stop::Limit);
    }
    if !rows.iter().all(|r| r.valid(n)) {
        return Err(Stop::Invalid);
    }
    if rows.iter().all(|r| r.b.n >= 0) {
        return Ok(Phase::Point(vec![Rat::ZERO; n]));
    }
    let slack = 2 * n;
    let art = slack + m;
    let rhs = art + m;
    let mut tab = vec![vec![Rat::ZERO; rhs + 1]; m];
    let mut basis: Vec<_> = (art..rhs).collect();
    for (i, r) in rows.iter().enumerate() {
        let sign = if r.b.n < 0 { Rat::NEG_ONE } else { Rat::ONE };
        let row = &mut tab[i];
        for &(j, c) in &r.a {
            row[j] = row[j].add(c.mul(sign)?)?;
            row[n + j] = row[j].neg()?;
        }
        row[slack + i] = sign;
        row[art + i] = Rat::ONE;
        row[rhs] = r.b.abs()?;
    }
    for pivot in 0..=MAX_PIVOTS {
        let mut price = vec![Rat::ZERO; rhs + 1];
        for (&basic, row) in basis.iter().zip(&tab) {
            if row[rhs].n < 0 {
                return Err(Stop::Invalid);
            }
            if basic >= art {
                for (p, &v) in price.iter_mut().zip(row) {
                    if v.n != 0 {
                        *p = p.add(v)?;
                    }
                }
            }
        }
        if price[rhs].n == 0 {
            let mut x = vec![Rat::ZERO; n];
            for (&j, row) in basis.iter().zip(&tab) {
                if j < n {
                    x[j] = x[j].add(row[rhs])?;
                } else if j < slack {
                    x[j - n] = x[j - n].sub(row[rhs])?;
                }
            }
            if !verify_point(n, rows, &x) {
                return Err(Stop::Invalid);
            }
            return Ok(Phase::Point(x));
        }
        let enter = (0..rhs).find(|&j| {
            if j < art {
                price[j].n > 0
            } else {
                price[j].n > price[j].d
            }
        });
        let Some(j) = enter else {
            let mut weights = Vec::new();
            for (i, r) in rows.iter().enumerate() {
                let pi = price[art + i];
                let y = if r.b.n < 0 { pi } else { pi.neg()? };
                if y.n != 0 {
                    weights.push((i, y));
                }
            }
            let dual = Dual {
                weights,
                margin: price[rhs],
            };
            if dual_margin(n, rows, &dual.weights)? != dual.margin {
                return Err(Stop::Invalid);
            }
            return Ok(Phase::Empty(dual));
        };
        if pivot == MAX_PIVOTS {
            return Err(Stop::Limit);
        }
        let mut best: Option<(usize, Rat)> = None;
        for (i, row) in tab.iter().enumerate() {
            if row[j].n <= 0 {
                continue;
            }
            let ratio = row[rhs].div(row[j])?;
            if let Some((k, inc)) = best {
                let order = ratio
                    .cmp_checked(inc)?
                    .then_with(|| basis[i].cmp(&basis[k]));
                if !order.is_lt() {
                    continue;
                }
            }
            best = Some((i, ratio));
        }
        let (leaving, _) = best.ok_or(Stop::Invalid)?;
        let divisor = tab[leaving][j];
        for t in &mut tab[leaving] {
            *t = t.div(divisor)?;
        }
        let pivot_row = tab[leaving].clone();
        for (i, row) in tab.iter_mut().enumerate() {
            let k = row[j];
            if i == leaving || k.n == 0 {
                continue;
            }
            for (t, &a) in row.iter_mut().zip(&pivot_row) {
                if a.n != 0 {
                    *t = t.sub(k.mul(a)?)?;
                }
            }
        }
        basis[leaving] = j;
    }
    Err(Stop::Limit)
}

/// A small certificate may sit inside a much larger aggregation tree.
/// Remove only columns absent from all retained rows. Restore the original
/// coordinates before checking the point or accepting the dual.
pub(crate) fn solve_support(vars: usize, rows: &[Row]) -> Phase {
    if vars <= MAX_VARS {
        return solve_phase1(vars, rows);
    }
    if vars > MAX_TREE_SIZE || rows.len() > MAX_ROWS || rows.iter().any(|r| r.a.len() > MAX_ROWS) {
        return Phase::Unknown(Stop::Limit);
    }
    let mut positions = std::collections::BTreeMap::new();
    let mut projected = rows.to_vec();
    for row in &mut projected {
        for (i, _) in &mut row.a {
            if *i >= vars {
                return Phase::Unknown(Stop::Invalid);
            }
            let next = positions.len();
            *i = *positions.entry(*i).or_insert(next);
            if *i >= MAX_VARS {
                return Phase::Unknown(Stop::Limit);
            }
        }
    }
    match solve_phase1(positions.len(), &projected) {
        Phase::Point(p) => {
            let mut lifted = vec![Rat::ZERO; vars];
            for (original, compact) in positions {
                lifted[original] = p[compact];
            }
            if verify_point(vars, rows, &lifted) {
                Phase::Point(lifted)
            } else {
                Phase::Unknown(Stop::Invalid)
            }
        }
        Phase::Empty(d) if verify_dual(vars, rows, &d) => Phase::Empty(d),
        Phase::Empty(_) => Phase::Unknown(Stop::Invalid),
        Phase::Unknown(reason) => Phase::Unknown(reason),
    }
}

/// Deletion minimization works on quote groups, never individual inequality
/// directions. Returned indices still address the caller's complete row array.
pub fn minimize_iis(vars: usize, rows: &[Row], original: &Dual) -> Checked<Iis> {
    if !verify_dual(vars, rows, original) {
        return Err(Stop::Invalid);
    }
    let mut support: BTreeSet<_> = original
        .weights
        .iter()
        .map(|(i, _)| rows[*i].group)
        .collect();
    let mut dual = original.clone();
    let mut deletions = Vec::new();
    for group in support.clone() {
        let (indices, subset): (Vec<_>, Vec<_>) = rows
            .iter()
            .enumerate()
            .filter(|(_, r)| r.group != group && support.contains(&r.group))
            .map(|(i, r)| (i, r.clone()))
            .unzip();
        match solve_support(vars, &subset) {
            Phase::Point(p) => deletions.push((group, p)),
            Phase::Empty(mut d) => {
                support.remove(&group);
                for (i, _) in &mut d.weights {
                    *i = indices[*i];
                }
                dual = d;
            }
            Phase::Unknown(reason) => return Err(reason),
        }
    }
    if support.len() > MAX_PROOF_GROUPS {
        return Err(Stop::Limit);
    }
    let iis = Iis {
        groups: support.into_iter().collect(),
        dual,
        deletions,
    };
    if !verify_iis(vars, rows, &iis) {
        return Err(Stop::Invalid);
    }
    Ok(iis)
}

/// parent = offset + Σ coefficient × child. A child may occur under one
/// parent only. Coupled components must use phase I instead.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rollup {
    pub parent: usize,
    pub children: Vec<(usize, Rat)>,
    pub offset: Rat,
}

/// Canonical row numbering for independent replay of a tree certificate.
/// Upper/lower box pairs come first, followed by the two sides of each roll-up.
pub fn tree_rows(bounds: &[BoxQ], rollups: &[Rollup]) -> Checked<Vec<Row>> {
    let n = bounds.len();
    if n > MAX_TREE_SIZE || rollups.len() > n {
        return Err(Stop::Limit);
    }
    let mut rows = Vec::with_capacity(2 * (n + rollups.len()));
    for (i, &v) in bounds.iter().enumerate() {
        rows.extend(Row::bounds(i, v, i)?);
    }
    let mut edges = 0usize;
    for (k, r) in rollups.iter().enumerate() {
        edges = edges.checked_add(r.children.len()).ok_or(Stop::Limit)?;
        if edges > n {
            return Err(Stop::Limit);
        }
        if r.parent >= n || r.children.is_empty() || !r.offset.valid() {
            return Err(Stop::Invalid);
        }
        let mut terms = vec![(r.parent, Rat::ONE)];
        for &(child, c) in &r.children {
            if child >= n || !c.valid() || c.n == 0 {
                return Err(Stop::Invalid);
            }
            terms.push((child, c.neg()?));
        }
        rows.extend(Row::new(terms, r.offset, n + k).equality()?);
    }
    Ok(rows)
}

pub fn solve_tree(bounds: &[BoxQ], rollups: &[Rollup]) -> Phase {
    tree(bounds, rollups).unwrap_or_else(Phase::Unknown)
}

fn tree(bounds: &[BoxQ], rollups: &[Rollup]) -> Checked<Phase> {
    let rows = tree_rows(bounds, rollups)?;
    let n = bounds.len();
    let mut parent = vec![None; n];
    let mut rule = vec![None; n];
    let mut pending = vec![0usize; n];
    for (k, r) in rollups.iter().enumerate() {
        if rule[r.parent].replace(k).is_some() {
            return Err(Stop::Ambiguous);
        }
        pending[r.parent] = r.children.len();
        for &(c, _) in &r.children {
            if parent[c].replace(r.parent).is_some() {
                return Err(Stop::Ambiguous);
            }
        }
    }
    let mut queue: VecDeque<_> = (0..n).filter(|&i| pending[i] == 0).collect();
    let mut order = Vec::with_capacity(n);
    while let Some(i) = queue.pop_front() {
        order.push(i);
        if let Some(p) = parent[i] {
            pending[p] -= 1;
            if pending[p] == 0 {
                queue.push_back(p);
            }
        }
    }
    if order.len() != n {
        return Err(Stop::Invalid);
    }
    let mut attained = bounds.to_vec();
    let mut sums = vec![BoxQ::ZERO; rollups.len()];
    // A selected bound stores just one reason bit. Expand pointers once, only
    // if there is a conflict. This keeps a deep unary chain linear in space.
    let mut derived = vec![[false; 2]; n];
    for &i in &order {
        let Some(k) = rule[i] else {
            continue;
        };
        let r = &rollups[k];
        let sum = r
            .children
            .iter()
            .try_fold(BoxQ::point(r.offset), |v, &(ch, c)| {
                v.add(attained[ch].scale(c)?)
            })?;
        sums[k] = sum;
        derived[i] = [
            sum.hi.cmp_checked(bounds[i].hi)?.is_lt(),
            sum.lo.cmp_checked(bounds[i].lo)?.is_gt(),
        ];
        if let Some(meet) = bounds[i].meet(sum)? {
            attained[i] = meet;
        } else {
            let mut reasons = vec![(i, 0usize, Rat::ONE), (i, 1usize, Rat::ONE)];
            let mut weights = Vec::new();
            while let Some((node, side, w)) = reasons.pop() {
                if !derived[node][side] {
                    weights.push((2 * node + side, w));
                    continue;
                }
                let j = rule[node].ok_or(Stop::Invalid)?;
                weights.push((2 * (n + j) + side, w));
                for &(child, c) in &rollups[j].children {
                    reasons.push((child, side ^ usize::from(c.n < 0), w.mul(c.abs()?)?));
                }
            }
            let margin = dual_margin(n, &rows, &weights)?;
            return Ok(Phase::Empty(Dual { weights, margin }));
        }
    }
    let mut point: Vec<_> = attained.iter().map(|b| b.lo).collect();
    for &i in order.iter().rev() {
        let Some(k) = rule[i] else {
            continue;
        };
        let span = sums[k].width()?;
        let t = if span.n == 0 {
            Rat::ZERO
        } else {
            point[i].sub(sums[k].lo)?.div(span)?
        };
        for &(child, c) in &rollups[k].children {
            let v = attained[child];
            let delta = t.mul(v.width()?)?;
            point[child] = if c.n > 0 {
                v.lo.add(delta)?
            } else {
                v.hi.sub(delta)?
            };
        }
    }
    if !verify_point(n, &rows, &point) {
        return Err(Stop::Invalid);
    }
    Ok(Phase::Point(point))
}

/// Verify a directed ratio cycle after its orientation has been chosen.
/// A touching product of exactly one is feasible.
pub fn strict_cycle(highs: impl IntoIterator<Item = Rat>) -> Checked<bool> {
    let mut product = Rat::ONE;
    for h in highs {
        if !h.valid() || h.n <= 0 {
            return Err(Stop::Invalid);
        }
        product = product.mul(h)?;
    }
    Ok(product.cmp_checked(Rat::ONE)?.is_lt())
}
