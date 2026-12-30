//! Metered row reduction. Replay uses a separate forward pass on the input.
use crate::kernel::{Checked, Rat, Stop, rat::require};

pub type Mat = Vec<Vec<Rat>>;

/// One allowance per request. Search cannot consume the independent proof
/// replay allowance. Scratch counts live temporary storage, not returned data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestMeter {
    pub search_steps_rem: u64,
    pub replay_steps_rem: u64,
    pub live_scratch_bytes: usize,
    pub max_scratch_bytes: usize,
}

impl Default for RequestMeter {
    fn default() -> Self {
        Self {
            search_steps_rem: 16_000_000,
            replay_steps_rem: 8_000_000,
            live_scratch_bytes: 0,
            max_scratch_bytes: 32 * 1024 * 1024,
        }
    }
}

impl RequestMeter {
    pub fn charge_search(&mut self, steps: u64) -> Checked<()> {
        self.search_steps_rem = self
            .search_steps_rem
            .checked_sub(steps)
            .ok_or(Stop::Limit)?;
        Ok(())
    }

    pub fn charge_replay(&mut self, steps: u64) -> Checked<()> {
        self.replay_steps_rem = self
            .replay_steps_rem
            .checked_sub(steps)
            .ok_or(Stop::Limit)?;
        Ok(())
    }

    /// Returns the byte count to pass to `release_scratch`.
    pub fn reserve_scratch(&mut self, bytes: usize) -> Checked<usize> {
        self.live_scratch_bytes = self
            .live_scratch_bytes
            .checked_add(bytes)
            .filter(|&total| total <= self.max_scratch_bytes)
            .ok_or(Stop::Limit)?;
        Ok(bytes)
    }

    pub fn release_scratch(&mut self, bytes: usize) {
        self.live_scratch_bytes = self.live_scratch_bytes.saturating_sub(bytes);
    }

    pub(crate) fn with_scratch<T>(
        &mut self,
        bytes: usize,
        f: impl FnOnce(&mut Self) -> Checked<T>,
    ) -> Checked<T> {
        let reserved = self.reserve_scratch(bytes)?;
        let result = f(self);
        self.release_scratch(reserved);
        result
    }

    /// Lend the remaining allowance to an existing dense kernel. Its cell
    /// reservations are cumulative, so even overlapping blocks fit. Keep the
    /// step charges on error as well as success.
    pub(crate) fn with_budget<T>(
        &mut self,
        replay: bool,
        f: impl FnOnce(&mut Budget) -> Checked<T>,
    ) -> Checked<T> {
        let bytes = self
            .max_scratch_bytes
            .checked_sub(self.live_scratch_bytes)
            .ok_or(Stop::Limit)?;
        let steps = if replay {
            &mut self.replay_steps_rem
        } else {
            &mut self.search_steps_rem
        };
        let mut budget = Budget::new(*steps, bytes / size_of::<Rat>());
        let result = f(&mut budget);
        *steps = budget.steps;
        result
    }
}

pub(crate) fn scratch_bytes<T>(len: usize) -> Checked<usize> {
    std::alloc::Layout::array::<T>(len)
        .map(|layout| layout.size())
        .map_err(|_| Stop::Limit)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    pub steps: u64,
    pub cells: usize,
}
impl Default for Budget {
    fn default() -> Self {
        Self::new(2_000_000, 262_144)
    }
}
impl Budget {
    pub const fn new(steps: u64, cells: usize) -> Self {
        Self { steps, cells }
    }
    pub fn spend(&mut self, n: usize) -> Checked<()> {
        let n = u64::try_from(n).map_err(|_| Stop::Limit)?;
        self.steps = self.steps.checked_sub(n).ok_or(Stop::Limit)?;
        Ok(())
    }
    /// Cumulative allocation allowance, charged before materializing a block.
    pub fn reserve(&mut self, rows: usize, width: usize) -> Checked<()> {
        let count = rows.checked_mul(width).ok_or(Stop::Limit)?;
        // Even a caller-supplied unlimited meter cannot authorize an
        // unrepresentable dense buffer from an adversarial shape.
        std::alloc::Layout::array::<Rat>(count).map_err(|_| Stop::Limit)?;
        self.cells = self.cells.checked_sub(count).ok_or(Stop::Limit)?;
        self.spend(count)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reduced {
    pub r: Mat,
    pub u: Mat,
    pub piv: Vec<usize>,
    pub pivot_cols: usize,
}

pub(crate) fn validate(a: &[Vec<Rat>], width: usize, budget: &mut Budget) -> Checked<()> {
    budget.spend(
        a.len()
            .checked_mul(width.checked_add(1).ok_or(Stop::Limit)?)
            .ok_or(Stop::Limit)?,
    )?;
    for row in a {
        require(row.len() == width)?;
        for &q in row {
            q.validate()?;
        }
    }
    Ok(())
}

pub fn dot(x: &[Rat], y: &[Rat], budget: &mut Budget) -> Checked<Rat> {
    require(x.len() == y.len())?;
    budget.spend(x.len().saturating_mul(4))?;
    x.iter()
        .zip(y)
        .try_fold(Rat::ZERO, |s, (&a, &b)| s.add(a.mul(b)?))
}

pub(crate) fn left(y: &[Rat], a: &[Vec<Rat>], j: usize, budget: &mut Budget) -> Checked<Rat> {
    require(y.len() == a.len())?;
    budget.spend(y.len().saturating_mul(4))?;
    y.iter().zip(a).try_fold(Rat::ZERO, |s, (&q, row)| {
        s.add(q.mul(*row.get(j).ok_or(Stop::Invalid)?)?)
    })
}

fn shape(a: &[Vec<Rat>], cols: usize, budget: &mut Budget) -> Checked<usize> {
    let width = a.first().map_or(cols, Vec::len);
    require(cols <= width)?;
    budget.spend(width)?;
    validate(a, width, budget)?;
    Ok(width)
}

/// Elementary row update shared with Phase I. The caller meters the row length.
pub(crate) fn eliminate(a: &mut [Vec<Rat>], i: usize, pivot: usize, factor: Rat) -> Checked<()> {
    let [target, source] = a.get_disjoint_mut([i, pivot]).map_err(|_| Stop::Invalid)?;
    require(target.len() == source.len())?;
    for (x, q) in target.iter_mut().zip(source) {
        *x = x.sub(factor.mul(*q)?)?;
    }
    Ok(())
}

/// Shared simplex ratio test and basis update. The caller chooses the first
/// improving column. Bland's tie break uses the leaving variable index.
/// False means this entering direction is an unbounded ray.
pub(crate) fn pivot(
    t: &mut [Vec<Rat>],
    basis: &mut [usize],
    col: usize,
    b: &mut Budget,
) -> Checked<bool> {
    let m = basis.len();
    let rhs = t[m].len() - 1;
    let mut best: Option<(usize, Rat)> = None;
    b.spend(m.saturating_mul(7))?;
    for i in 0..m {
        if t[i][col].n <= 0 {
            continue;
        }
        let ratio = t[i][rhs].div(t[i][col])?;
        if let Some((k, old)) = best {
            let ord = ratio.cmp_checked(old)?;
            if ord.is_gt() || (ord.is_eq() && basis[i] >= basis[k]) {
                continue;
            }
        }
        best = Some((i, ratio));
    }
    let Some((p, _)) = best else {
        return Ok(false);
    };
    pivot_at(t, basis, p, col, b)?;
    Ok(true)
}

fn pivot_at(
    t: &mut [Vec<Rat>],
    basis: &mut [usize],
    p: usize,
    col: usize,
    b: &mut Budget,
) -> Checked<()> {
    let m = basis.len();
    let rhs = t[m].len() - 1;
    let pivot = t[p][col];
    b.spend((rhs + 1).saturating_mul(2).saturating_add(m))?;
    for a in &mut t[p] {
        *a = a.div(pivot)?;
    }
    for i in 0..=m {
        let f = t[i][col];
        if i == p || f.n == 0 {
            continue;
        }
        b.spend((rhs + 1).saturating_mul(4))?;
        eliminate(t, i, p, f)?;
    }
    basis[p] = col;
    Ok(())
}

fn optimize_tableau(
    t: &mut [Vec<Rat>],
    basis: &mut [usize],
    cols: usize,
    b: &mut Budget,
) -> Checked<()> {
    loop {
        b.spend(cols.saturating_add(1))?;
        let Some(col) = (0..cols).find(|&j| t[basis.len()][j].n < 0) else {
            return Ok(());
        };
        if !pivot(t, basis, col, b)? {
            return Err(Stop::Unsupported); // Unbounded objective.
        }
    }
}

/// Maximize c.x subject to rows of the form a.x <= h. Split free coordinates
/// into positive and negative parts. A nonnegative dual needs no such split.
/// One artificial column gives a feasible starting basis even for negative
/// right-hand sides. Both phases use the same metered Bland pivot as Farkas.
pub(crate) fn simplex(
    c: &[Rat],
    rows: &[(Vec<Rat>, Rat)],
    free: bool,
    b: &mut Budget,
) -> Checked<(Rat, Vec<Rat>)> {
    let n = c.len();
    let m = rows.len();
    let width = n.checked_mul(if free { 2 } else { 1 }).ok_or(Stop::Limit)?;
    let artificial = width.checked_add(m).ok_or(Stop::Limit)?;
    let cols = artificial.checked_add(2).ok_or(Stop::Limit)?;
    let rhs = cols - 1;
    b.reserve(m + 1, cols)?;
    b.reserve(m + 1, 2)?;
    b.reserve(n, 1)?;
    let mut t = vec![vec![Rat::ZERO; cols]; m + 1];
    let mut basis: Vec<_> = (width..artificial).collect();
    for (i, (row, h)) in rows.iter().enumerate() {
        require(row.len() == n)?;
        h.validate()?;
        for (j, &a) in row.iter().enumerate() {
            a.validate()?;
            t[i][j] = a;
            if free {
                t[i][n + j] = a.neg()?;
            }
        }
        t[i][width + i] = Rat::ONE;
        t[i][artificial] = Rat::integer(-1);
        t[i][rhs] = *h;
    }
    if let Some(p) = (0..m).min_by(|&i, &j| t[i][rhs].cmp_valid(t[j][rhs]))
        && t[p][rhs].n < 0
    {
        t[m][artificial] = Rat::ONE;
        pivot_at(&mut t, &mut basis, p, artificial, b)?;
        optimize_tableau(&mut t, &mut basis, artificial, b)?;
        if t[m][rhs] != Rat::ZERO {
            return Err(Stop::Uninhabited);
        }
        // A zero-valued artificial basic variable may remain in a degenerate
        // optimum. The independent slack columns guarantee a replacement.
        if let Some(p) = basis.iter().position(|&j| j == artificial) {
            let j = (0..artificial)
                .find(|&j| t[p][j].n != 0)
                .ok_or(Stop::Invalid)?;
            pivot_at(&mut t, &mut basis, p, j, b)?;
        }
    }
    t[m].fill(Rat::ZERO);
    for (j, &a) in c.iter().enumerate() {
        t[m][j] = a.neg()?;
        if free {
            t[m][n + j] = a;
        }
    }
    for (i, &j) in basis.iter().enumerate() {
        let factor = t[m][j];
        if factor.n != 0 {
            b.spend(cols.saturating_mul(4))?;
            eliminate(&mut t, m, i, factor)?;
        }
    }
    optimize_tableau(&mut t, &mut basis, artificial, b)?;
    let mut x = vec![Rat::ZERO; n];
    for (i, &j) in basis.iter().enumerate() {
        if j < n {
            x[j] = x[j].add(t[i][rhs])?;
        } else if j < width {
            x[j - n] = x[j - n].sub(t[i][rhs])?;
        }
    }
    Ok((t[m][rhs], x))
}

/// Fixed pivot order, never pivot on columns at or beyond `pivot_cols`.
pub fn reduce(a: &[Vec<Rat>], pivot_cols: usize, budget: &mut Budget) -> Checked<Reduced> {
    let width = shape(a, pivot_cols, budget)?;
    let m = a.len();
    let size = width.checked_add(m).ok_or(Stop::Limit)?;
    budget.reserve(m, size.checked_add(2).ok_or(Stop::Limit)?)?;
    let mut r = a.to_vec();
    let mut u = vec![vec![Rat::ZERO; m]; m];
    for (i, row) in u.iter_mut().enumerate() {
        row[i] = Rat::ONE;
    }
    let mut piv = Vec::with_capacity(m.min(pivot_cols));
    for j in 0..pivot_cols {
        let k = piv.len();
        if k == m {
            break;
        }
        budget.spend(m - k)?;
        let Some(i) = (k..m).find(|&i| r[i][j] != Rat::ZERO) else {
            continue;
        };
        r.swap(i, k);
        u.swap(i, k);
        let p = r[k][j];
        budget.spend(size.saturating_mul(2).saturating_add(m))?;
        for q in r[k].iter_mut().chain(&mut u[k]) {
            *q = q.div(p)?;
        }
        for i in 0..m {
            let f = r[i][j];
            if i == k || f == Rat::ZERO {
                continue;
            }
            budget.spend(size.saturating_mul(4))?;
            eliminate(&mut r, i, k, f)?;
            eliminate(&mut u, i, k, f)?;
        }
        piv.push(j);
    }
    Ok(Reduced {
        r,
        u,
        piv,
        pivot_cols,
    })
}

/// Independent rank calculation. Uses unscaled pivots, eliminates only below
/// the diagonal and never reads a claimed transformation.
pub fn rank(a: &[Vec<Rat>], cols: usize, budget: &mut Budget) -> Checked<usize> {
    Ok(pivot_columns(a, cols, budget)?.len())
}

/// Independent coordinate axes, with storage linear in the original matrix.
pub(crate) fn pivot_columns(
    a: &[Vec<Rat>],
    cols: usize,
    budget: &mut Budget,
) -> Checked<Vec<usize>> {
    shape(a, cols, budget)?;
    budget.reserve(a.len(), cols.checked_add(1).ok_or(Stop::Limit)?)?;
    let mut b: Mat = a.iter().map(|row| row[..cols].to_vec()).collect();
    let mut pivots = Vec::new();
    for j in 0..cols {
        let k = pivots.len();
        if k == b.len() {
            break;
        }
        budget.spend(b.len() - k)?;
        let Some(p) = (k..b.len()).find(|&p| b[p][j].n != 0) else {
            continue;
        };
        b.swap(p, k);
        let (done, rest) = b.split_at_mut(k + 1);
        let pivot = &done[k];
        for row in rest {
            budget.spend(1)?;
            if row[j].n == 0 {
                continue;
            }
            budget.spend((cols - j).saturating_mul(4))?;
            let f = row[j].div(pivot[j])?;
            for c in j + 1..cols {
                row[c] = row[c].sub(pivot[c].mul(f)?)?;
            }
        }
        pivots.push(j);
    }
    Ok(pivots)
}

/// Exact determinant, including the empty determinant 1. Intermediate
/// products are checked even when a later cancellation might be possible.
pub fn determinant(a: &[Vec<Rat>], b: &mut Budget) -> Checked<Rat> {
    let n = a.len();
    validate(a, n, b)?;
    b.reserve(n, n.checked_add(1).ok_or(Stop::Limit)?)?;
    let mut rows = a.to_vec();
    determinant_in_place(&mut rows, b)
}

/// Reuse a checked square work buffer for small minors.
pub(crate) fn determinant_in_place(rows: &mut [Vec<Rat>], b: &mut Budget) -> Checked<Rat> {
    let n = rows.len();
    let mut det = Rat::ONE;
    for j in 0..n {
        b.spend(n - j)?;
        let Some(p) = (j..n).find(|&r| rows[r][j].n != 0) else {
            return Ok(Rat::ZERO);
        };
        if p != j {
            rows.swap(p, j);
            det = det.neg()?;
        }
        let (done, rest) = rows.split_at_mut(j + 1);
        let pivot = &done[j];
        det = det.mul(pivot[j])?;
        for row in rest {
            if row[j].n == 0 {
                continue;
            }
            b.spend((n - j).saturating_mul(4))?;
            let f = row[j].div(pivot[j])?;
            for k in j + 1..n {
                row[k] = row[k].sub(f.mul(pivot[k])?)?;
            }
        }
    }
    Ok(det)
}

pub fn verify_rank(
    a: &[Vec<Rat>],
    cols: usize,
    claimed: usize,
    budget: &mut Budget,
) -> Checked<()> {
    require(rank(a, cols, budget)? == claimed)
}

/// R = U A alone would accept the counterfeit R = U = 0.
pub fn verify_reduction(
    a: &[Vec<Rat>],
    cols: usize,
    result: &Reduced,
    budget: &mut Budget,
) -> Checked<()> {
    let width = shape(a, cols, budget)?;
    let m = a.len();
    require(result.pivot_cols == cols && result.r.len() == m && result.u.len() == m)?;
    validate(&result.r, width, budget)?;
    validate(&result.u, m, budget)?;
    verify_rank(a, cols, result.piv.len(), budget)?;
    verify_rank(&result.u, m, m, budget)?;
    let mut prev = None;
    for (i, &p) in result.piv.iter().enumerate() {
        require(p < cols && prev.is_none_or(|q| p > q))?;
        budget.spend(m + p)?;
        require(result.r[i][..p].iter().all(|q| q.n == 0))?;
        for (k, row) in result.r.iter().enumerate() {
            require(row[p] == Rat::integer(i128::from(i == k)))?;
        }
        prev = Some(p);
    }
    for (i, row) in result.r.iter().enumerate() {
        if i >= result.piv.len() {
            require(row[..cols].iter().all(|q| q.n == 0))?;
        }
        for (j, &q) in row.iter().enumerate() {
            require(left(&result.u[i], a, j, budget)? == q)?;
        }
    }
    Ok(())
}

/// Basis vectors in increasing order of the free columns. For zero rows
/// `cols` still carries the dimension of the ambient space.
pub fn nullspace(a: &[Vec<Rat>], cols: usize, budget: &mut Budget) -> Checked<Mat> {
    validate(a, cols, budget)?;
    let r = reduce(a, cols, budget)?;
    budget.reserve(cols - r.piv.len(), cols.checked_add(1).ok_or(Stop::Limit)?)?;
    let mut basis = Vec::with_capacity(cols - r.piv.len());
    let mut pivots = r.piv.iter().peekable();
    for free in 0..cols {
        if pivots.next_if_eq(&&free).is_some() {
            continue;
        }
        let mut x = vec![Rat::ZERO; cols];
        x[free] = Rat::ONE;
        budget.spend(r.piv.len().saturating_mul(2))?;
        for (i, &p) in r.piv.iter().enumerate() {
            x[p] = r.r[i][free].neg()?;
        }
        for row in a {
            require(dot(row, &x, budget)? == Rat::ZERO)?;
        }
        basis.push(x);
    }
    Ok(basis)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Linear {
    Point(Vec<Rat>),
    /// y^T A = 0, y^T b = 1.
    Dual(Vec<Rat>),
}

pub fn verify_dual(
    a: &[Vec<Rat>],
    cols: usize,
    b: &[Rat],
    y: &[Rat],
    budget: &mut Budget,
) -> Checked<()> {
    validate(a, cols, budget)?;
    require(a.len() == b.len() && y.len() == b.len())?;
    require(dot(y, b, budget)? == Rat::ONE)?;
    for j in 0..cols {
        require(left(y, a, j, budget)? == Rat::ZERO)?;
    }
    Ok(())
}

pub fn solve(
    a: &[Vec<Rat>],
    cols: usize,
    b: &[Rat],
    budget: &mut Budget,
) -> Checked<(usize, Linear)> {
    require(a.len() == b.len())?;
    validate(a, cols, budget)?;
    budget.reserve(a.len(), cols.checked_add(2).ok_or(Stop::Limit)?)?;
    let aug: Mat = a
        .iter()
        .zip(b)
        .map(|(row, q)| {
            let mut v = Vec::with_capacity(cols + 1);
            v.extend_from_slice(row);
            v.push(*q);
            v
        })
        .collect();
    let reduced = reduce(&aug, cols, budget)?;
    let rank = reduced.piv.len();
    for i in rank..a.len() {
        let residual = reduced.r[i][cols];
        if residual.n != 0 {
            budget.reserve(2, b.len())?;
            let y = reduced.u[i]
                .iter()
                .map(|q| q.div(residual))
                .collect::<Checked<Vec<_>>>()?;
            verify_dual(a, cols, b, &y, budget)?;
            return Ok((rank, Linear::Dual(y)));
        }
    }
    budget.reserve(1, cols)?;
    let mut x = vec![Rat::ZERO; cols];
    for (i, &p) in reduced.piv.iter().enumerate() {
        x[p] = reduced.r[i][cols];
    }
    for (row, &q) in a.iter().zip(b) {
        require(dot(row, &x, budget)? == q)?;
    }
    Ok((rank, Linear::Point(x)))
}

#[cfg(test)]
mod tests {
    use super::*;
    const I: fn(i128) -> Rat = Rat::integer;
    #[test]
    fn replay_rejects_fake_rank_and_transform() -> Checked<()> {
        let a = vec![vec![I(1), I(0), I(1)], vec![I(0), I(1), I(1)]];
        let b = &mut Budget::default();
        let mut r = reduce(&a, 3, b)?;
        verify_reduction(&a, 3, &r, b)?;
        assert_eq!(nullspace(&a, 3, b)?, vec![vec![I(-1), I(-1), I(1)]]);
        r.u = vec![vec![I(0); 2]; 2];
        assert!(verify_reduction(&a, 3, &r, b).is_err());
        r.r = vec![vec![I(0); 3]; 2];
        r.piv.clear();
        assert!(verify_reduction(&a, 3, &r, b).is_err());
        assert!(verify_rank(&a, 2, 0, b).is_err());
        Ok(())
    }
    #[test]
    fn no_rhs_pivot_and_tampered_dual() -> Checked<()> {
        let a = vec![vec![I(1), I(1)], vec![I(1), I(1)]];
        let rhs = [I(1), I(2)];
        let b = &mut Budget::default();
        let (rank, Linear::Dual(mut y)) = solve(&a, 2, &rhs, b)? else {
            panic!()
        };
        assert_eq!(rank, 1);
        verify_dual(&a, 2, &rhs, &y, b)?;
        y[0] = I(0);
        assert!(verify_dual(&a, 2, &rhs, &y, b).is_err());
        Ok(())
    }
    #[test]
    fn limits_bad_shape_and_empty_coordinates() -> Checked<()> {
        let b = &mut Budget::default();
        assert_eq!(nullspace(&[], 3, b)?.len(), 3);
        assert_eq!(
            solve(&[vec![]], 0, &[I(2)], b)?.1,
            Linear::Dual(vec![Rat::new(1, 2)?])
        );
        assert_eq!(reduce(&[vec![I(0)], vec![]], 1, b), Err(Stop::Invalid));
        assert!(reduce(&[vec![Rat { n: 0, d: 2 }]], 1, b).is_err());
        assert_eq!(
            reduce(&[vec![I(1)]], 1, &mut Budget::new(100, 0)),
            Err(Stop::Limit)
        );
        assert_eq!(reduce(&[], usize::MAX, b), Err(Stop::Limit));
        Ok(())
    }
}
