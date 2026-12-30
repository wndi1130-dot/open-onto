//! Checked RHS repair for unrestricted rational variables. Upper bounds relax
//! only upward. An equality has one signed edit, even inside the simplex.
//! Positive prices are per unit of the supplied row. None marks a fixed law.
pub use crate::kernel::origin_mus::Relation;
use crate::kernel::{
    Checked, Rat, Stop,
    lin::{self, Budget},
    rat::require,
};
use std::collections::{BTreeMap, BTreeSet};

const MAX_ROWS: usize = 128;
const MAX_VARIABLES: usize = 128;
const MAX_PIVOTS: usize = 4096;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Constraint {
    pub a: Vec<Rat>,
    pub relation: Relation,
    pub rhs: Rat,
    pub price: Option<Rat>,
}
impl Constraint {
    pub fn at_most(a: Vec<Rat>, rhs: Rat) -> Self {
        Self {
            a,
            relation: Relation::AtMost,
            rhs,
            price: Some(Rat::ONE),
        }
    }
    pub fn equal(a: Vec<Rat>, rhs: Rat) -> Self {
        Self {
            a,
            relation: Relation::Equal,
            rhs,
            price: Some(Rat::ONE),
        }
    }
    /// `x[to] - x[from] <= bound`. A loop produces a zero left hand side.
    pub fn difference(variables: usize, from: usize, to: usize, bound: Rat) -> Checked<Self> {
        if variables > MAX_VARIABLES {
            return Err(Stop::Limit);
        }
        require(from < variables && to < variables)?;
        bound.validate()?;
        let mut a = vec![Rat::ZERO; variables];
        a[from] = Rat::integer(-1);
        a[to] = a[to].add(Rat::ONE)?;
        Ok(Self::at_most(a, bound))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub variables: usize,
    pub rows: Vec<Constraint>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repair {
    pub point: Vec<Rat>,
    pub delta: Vec<Rat>,
    pub cost: Rat,
    pub dual: Vec<Rat>,
}
impl Repair {
    pub fn support(&self) -> Vec<usize> {
        self.delta
            .iter()
            .enumerate()
            .filter_map(|(i, q)| (q.n != 0).then_some(i))
            .collect()
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Farkas {
    /// y^T A = 0, y^T b = -1, y_i >= 0 for upper bounds.
    pub y: Vec<Rat>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Optimum {
    Repaired(Repair),
    Irreparable(Farkas),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SingleRow {
    /// Unweighted magnitude t_j, plus signed edit and weighted optimum.
    Finite {
        t: Rat,
        repair: Repair,
    },
    InfeasibleSingleRow(Farkas),
    Immutable,
}

impl Problem {
    fn validate(&self, b: &mut Budget) -> Checked<u128> {
        if self.variables > MAX_VARIABLES || self.rows.len() > MAX_ROWS {
            return Err(Stop::Limit);
        }
        b.spend(self.rows.len() * (self.variables + 2))?;
        let mut editable = 0;
        for (i, row) in self.rows.iter().enumerate() {
            require(row.a.len() == self.variables)?;
            for q in &row.a {
                q.validate()?;
            }
            row.rhs.validate()?;
            if let Some(price) = row.price {
                price.validate()?;
                require(price.n > 0)?;
                editable |= 1u128 << i;
            }
        }
        Ok(editable)
    }

    /// y^T A, sign, and objective checked in original (unsplit) coordinates.
    fn dual_value(&self, y: &[Rat], b: &mut Budget) -> Checked<Rat> {
        require(y.len() == self.rows.len())?;
        b.reserve(1, self.variables)?;
        b.spend(y.len() * (self.variables + 1) * 4)?;
        let mut sum = vec![Rat::ZERO; self.variables];
        let mut value = Rat::ZERO;
        for (r, &q) in self.rows.iter().zip(y) {
            q.validate()?;
            require(r.relation == Relation::Equal || q.n >= 0)?;
            for (s, &a) in sum.iter_mut().zip(&r.a) {
                *s = s.add(q.mul(a)?)?;
            }
            value = value.sub(q.mul(r.rhs)?)?;
        }
        require(sum.iter().all(|q| q.n == 0))?;
        Ok(value)
    }
    fn residuals(&self, point: &[Rat], b: &mut Budget) -> Checked<Vec<Rat>> {
        require(point.len() == self.variables)?;
        for q in point {
            q.validate()?;
        }
        b.reserve(1, self.rows.len())?;
        self.rows
            .iter()
            .map(|row| {
                let gap = lin::dot(&row.a, point, b)?.sub(row.rhs)?;
                match row.relation {
                    Relation::Equal => Ok(gap),
                    Relation::AtMost => gap.max(Rat::ZERO),
                }
            })
            .collect()
    }
    fn verify_repair(&self, edits: u128, r: &Repair, b: &mut Budget) -> Checked<()> {
        require(self.residuals(&r.point, b)? == r.delta)?;
        let optimum = self.dual_value(&r.dual, b)?;
        let mut cost = Rat::ZERO;
        for (i, (&d, &y)) in r.delta.iter().zip(&r.dual).enumerate() {
            if edits & (1u128 << i) == 0 {
                require(d.n == 0)?;
                continue;
            }
            let price = self.rows[i].price.ok_or(Stop::Invalid)?;
            require(y.abs()?.cmp_checked(price)?.is_le())?;
            if d.n != 0 {
                require(y.abs()? == price && d.n.signum() == y.n.signum())?;
            }
            cost = cost.add(d.abs()?.mul(price)?)?;
        }
        require(r.cost == cost && optimum == cost)
    }

    /// The normalised support is disjoint from the editable rows at this
    /// node. Rank |support|-1 proves minimality of the dependence: removing
    /// any supported row leaves independent, hence jointly solvable, rows.
    fn verify_iis(&self, edits: u128, cert: &Farkas, b: &mut Budget) -> Checked<u128> {
        require(self.dual_value(&cert.y, b)? == Rat::ONE)?;
        let mut support = 0;
        let mut matrix = Vec::new();
        for (i, q) in cert.y.iter().enumerate() {
            if q.n != 0 {
                support |= 1u128 << i;
                b.reserve(1, self.variables + 1)?;
                matrix.push(self.rows[i].a.clone());
            }
        }
        require(
            support & edits == 0 && lin::rank(&matrix, self.variables, b)? + 1 == matrix.len(),
        )?;
        Ok(support)
    }

    pub fn minimum_l1(&self, b: &mut Budget) -> Checked<Optimum> {
        let edits = self.validate(b)?;
        self.optimize(edits, b)
    }
    pub fn verify_l1(&self, result: &Optimum, b: &mut Budget) -> Checked<()> {
        let edits = self.validate(b)?;
        match result {
            Optimum::Repaired(r) => self.verify_repair(edits, r, b),
            Optimum::Irreparable(f) => self.verify_iis(edits, f, b).map(|_| ()),
        }
    }
    pub fn single_row(&self, j: usize, b: &mut Budget) -> Checked<SingleRow> {
        let editable = self.validate(b)?;
        require(j < self.rows.len())?;
        if editable & (1u128 << j) == 0 {
            return Ok(SingleRow::Immutable);
        }
        Ok(match self.optimize(1u128 << j, b)? {
            Optimum::Repaired(r) => SingleRow::Finite {
                t: r.delta[j].abs()?,
                repair: r,
            },
            Optimum::Irreparable(f) => SingleRow::InfeasibleSingleRow(f),
        })
    }
    pub fn single_rows(&self, b: &mut Budget) -> Checked<Vec<SingleRow>> {
        self.validate(b)?;
        (0..self.rows.len())
            .map(|j| self.single_row(j, b))
            .collect()
    }
    pub fn verify_single(&self, j: usize, result: &SingleRow, b: &mut Budget) -> Checked<()> {
        let editable = self.validate(b)?;
        require(j < self.rows.len())?;
        let mask = 1u128 << j;
        if editable & mask == 0 {
            return require(*result == SingleRow::Immutable);
        }
        match result {
            SingleRow::Finite { t, repair } => {
                self.verify_repair(mask, repair, b)?;
                require(repair.delta[j].abs()? == *t)
            }
            SingleRow::InfeasibleSingleRow(ray) => self.verify_iis(mask, ray, b).map(|_| ()),
            SingleRow::Immutable => Err(Stop::Invalid),
        }
    }

    /// Solve the *dual* by primal simplex, starting at y=0. Encode A^T y=0
    /// by two inequalities per column. Split only signed equality multipliers.
    /// Cap the corresponding variables only for currently editable rows.
    fn optimize(&self, edits: u128, b: &mut Budget) -> Checked<Optimum> {
        let n = self.variables;
        b.reserve(self.rows.len(), 3)?;
        let mut columns = Vec::new();
        for (i, r) in self.rows.iter().enumerate() {
            columns.push((i, Rat::ONE));
            if r.relation == Relation::Equal {
                columns.push((i, Rat::integer(-1)));
            }
        }
        let capped = |i: usize| edits & (1u128 << i) != 0;
        let width = columns.len();
        let m = 2 * n + columns.iter().filter(|&&(i, _)| capped(i)).count();
        let rhs = width + m;
        b.reserve(m + 1, rhs + 1)?;
        b.reserve(1, m + width + n)?;
        let mut t = vec![vec![Rat::ZERO; rhs + 1]; m + 1];
        let mut basis = (width..rhs).collect::<Vec<_>>();
        let mut cap_row = 2 * n;
        for (j, &(i, sign)) in columns.iter().enumerate() {
            let row = &self.rows[i];
            for (k, &a) in row.a.iter().enumerate() {
                t[k][j] = a.mul(sign)?;
                t[n + k][j] = t[k][j].neg()?;
            }
            if capped(i) {
                t[cap_row][j] = Rat::ONE;
                t[cap_row][rhs] = row.price.ok_or(Stop::Invalid)?;
                cap_row += 1;
            }
            t[m][j] = row.rhs.mul(sign)?;
        }
        for (i, &j) in basis.iter().enumerate() {
            t[i][j] = Rat::ONE;
        }
        let collapse = |v: &[Rat]| -> Checked<Vec<Rat>> {
            let mut y = vec![Rat::ZERO; self.rows.len()];
            for (&(i, sign), &q) in columns.iter().zip(v) {
                y[i] = y[i].add(sign.mul(q)?)?;
            }
            Ok(y)
        };
        for step in 0..=MAX_PIVOTS {
            b.spend(rhs + 1)?;
            let Some(col) = (0..rhs).find(|&j| t[m][j].n < 0) else {
                let mut x_dual = vec![Rat::ZERO; width];
                for (i, &j) in basis.iter().enumerate() {
                    if j < width {
                        x_dual[j] = t[i][rhs];
                    }
                }
                // Slack reduced costs are shadow prices. Opposite equality
                // rows recover a free primal coordinate by subtraction.
                let point = (0..n)
                    .map(|j| t[m][width + n + j].sub(t[m][width + j]))
                    .collect::<Checked<Vec<_>>>()?;
                let delta = self.residuals(&point, b)?;
                let r = Repair {
                    point,
                    delta,
                    cost: t[m][rhs],
                    dual: collapse(&x_dual)?,
                };
                self.verify_repair(edits, &r, b)?;
                return Ok(Optimum::Repaired(r));
            };
            if step == MAX_PIVOTS {
                return Err(Stop::Limit);
            }
            if !lin::pivot(&mut t, &mut basis, col, b)? {
                // A basic recession direction is an extreme Farkas ray.
                // Its signed support is independently checked before use.
                let mut direction = vec![Rat::ZERO; width];
                if col < width {
                    direction[col] = Rat::ONE;
                }
                for (i, &j) in basis.iter().enumerate() {
                    if j < width {
                        direction[j] = t[i][col].neg()?;
                    }
                }
                let mut y = collapse(&direction)?;
                let scale = self.dual_value(&y, b)?;
                require(scale.n > 0)?;
                for q in &mut y {
                    *q = q.div(scale)?;
                }
                let cert = Farkas { y };
                self.verify_iis(edits, &cert, b)?;
                return Ok(Optimum::Irreparable(cert));
            }
        }
        Err(Stop::Limit)
    }
}

mod cardinality;
pub use cardinality::*;
#[cfg(test)]
mod tests;
