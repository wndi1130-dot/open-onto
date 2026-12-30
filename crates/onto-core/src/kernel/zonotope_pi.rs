//! Correlated affine enclosures and scale-free monomials.
use crate::kernel::{
    BoxQ, Checked, Rat, Stop,
    lin::{self, Budget},
    rat::{gcd, require},
};
use std::{collections::BTreeMap, rc::Rc};

pub const MAX_SYMBOLS: usize = 32;
pub mod sensor_dual;
mod volume;
pub use sensor_dual::*;
pub use volume::*;
const TWO: Rat = Rat::integer(2);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AForm {
    pub x0: Rat,
    pub c: Vec<(u32, Rat)>,
}

/// Use one allocator for the entire expression DAG, including interventions.
/// A repeated occurrence shares its bound by reference. A replacement calls
/// `source` again. Independently evaluated nonlinear nodes never share an ID.
#[derive(Debug, Default)]
pub struct Symbols {
    next: u64,
    scope: Rc<()>,
}
impl Symbols {
    /// Register all external symbol IDs before combining low-level forms.
    /// This includes inputs that appear only after a nonlinear node.
    pub fn for_inputs<'a>(inputs: impl IntoIterator<Item = &'a AForm>) -> Checked<Self> {
        let mut s = Self::default();
        for x in inputs {
            x.validate()?;
            s.observe(x);
        }
        Ok(s)
    }
    pub fn starting_at(id: u32) -> Self {
        Self {
            next: id.into(),
            scope: Rc::new(()),
        }
    }
    fn observe(&mut self, x: &AForm) {
        if let Some(&(id, _)) = x.c.last() {
            self.next = self.next.max(u64::from(id) + 1);
        }
    }
    fn fresh(&mut self) -> Checked<u32> {
        let id = u32::try_from(self.next).map_err(|_| Stop::Limit)?;
        self.next += 1;
        Ok(id)
    }
    pub fn source(&mut self, range: BoxQ) -> Checked<Bound> {
        range.validate()?;
        if range.lo == range.hi {
            return Bound::constant(range.lo);
        }
        match self.affine_source(range) {
            Err(Stop::Overflow) => Bound::interval(range),
            other => other,
        }
    }
    fn affine_source(&mut self, range: BoxQ) -> Checked<Bound> {
        let x0 = range.lo.add(range.hi)?.div(TWO)?;
        let radius = range.hi.sub(range.lo)?.div(TWO)?;
        let c = if radius.n == 0 {
            vec![]
        } else {
            vec![(self.fresh()?, radius)]
        };
        Bound::hybrid(range, Some(AForm { x0, c }), Quality::Affine)?.bind(self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    Affine,
    Relaxed,
    IntervalOnly,
}

impl AForm {
    pub fn validate(&self) -> Checked<()> {
        if self.c.len() > MAX_SYMBOLS {
            return Err(Stop::Limit);
        }
        self.x0.validate()?;
        require(self.c.windows(2).all(|w| w[0].0 < w[1].0))?;
        for (_, q) in &self.c {
            q.validate()?;
            require(q.n != 0)?;
        }
        Ok(())
    }
    pub fn radius(&self) -> Checked<Rat> {
        self.validate()?;
        self.c
            .iter()
            .try_fold(Rat::ZERO, |s, (_, q)| s.add(q.abs()?))
    }
    pub fn range(&self) -> Checked<BoxQ> {
        let r = self.radius()?;
        BoxQ::new(self.x0.sub(r)?, self.x0.add(r)?)
    }
    pub fn neg(&self) -> Checked<Self> {
        self.validate()?;
        Ok(Self {
            x0: self.x0.neg()?,
            c: self
                .c
                .iter()
                .map(|&(i, q)| Ok((i, q.neg()?)))
                .collect::<Checked<_>>()?,
        })
    }
    fn finish(x0: Rat, mut terms: Vec<(u32, Rat)>, s: &mut Symbols) -> Checked<Self> {
        terms.retain(|(_, q)| q.n != 0);
        if terms.len() > MAX_SYMBOLS {
            // Only compress above the high-water mark. Keep the strongest
            // 31, with immutable ID breaking ties, and enclose the tail once.
            let mut ranked: Vec<(u32, Rat, Rat)> = Vec::with_capacity(terms.len());
            for (id, q) in terms {
                let magnitude = q.abs()?;
                let mut pos = ranked.len();
                while pos > 0 && magnitude.cmp_checked(ranked[pos - 1].2)?.is_gt() {
                    pos -= 1;
                }
                ranked.insert(pos, (id, q, magnitude));
            }
            let radius = Rat::sum(ranked[MAX_SYMBOLS - 1..].iter().map(|x| x.2))?;
            terms = ranked
                .into_iter()
                .take(MAX_SYMBOLS - 1)
                .map(|(i, q, _)| (i, q))
                .collect();
            terms.sort_unstable_by_key(|t| t.0);
            terms.push((s.fresh()?, radius));
        }
        let form = Self { x0, c: terms };
        form.validate()?;
        Ok(form)
    }
    fn aligned(&self, other: &Self, s: &mut Symbols) -> Checked<Vec<(u32, Rat, Rat)>> {
        self.validate()?;
        other.validate()?;
        s.observe(self);
        s.observe(other);
        let (mut i, mut j) = (0, 0);
        let mut terms = Vec::with_capacity(self.c.len() + other.c.len());
        while i < self.c.len() || j < other.c.len() {
            let left = self.c.get(i);
            let right = other.c.get(j);
            match (left, right) {
                (Some(&(a, x)), Some(&(b, y))) if a == b => {
                    terms.push((a, x, y));
                    i += 1;
                    j += 1;
                }
                (Some(&(a, x)), _) if right.is_none_or(|t| a < t.0) => {
                    terms.push((a, x, Rat::ZERO));
                    i += 1;
                }
                (_, Some(&(a, y))) => {
                    terms.push((a, Rat::ZERO, y));
                    j += 1;
                }
                _ => return Err(Stop::Invalid),
            }
        }
        Ok(terms)
    }
    pub fn add(&self, other: &Self, s: &mut Symbols) -> Checked<Self> {
        let terms = self
            .aligned(other, s)?
            .into_iter()
            .map(|(id, x, y)| Ok((id, x.add(y)?)))
            .collect::<Checked<_>>()?;
        Self::finish(self.x0.add(other.x0)?, terms, s)
    }
    pub fn sub(&self, other: &Self, s: &mut Symbols) -> Checked<Self> {
        self.add(&other.neg()?, s)
    }
    pub fn mul(&self, other: &Self, s: &mut Symbols) -> Checked<Self> {
        let (mut l, mut u) = (Rat::ZERO, Rat::ZERO);
        let mut cross = self.radius()?.mul(other.radius()?)?;
        let mut terms = Vec::new();
        for (id, a, b) in self.aligned(other, s)? {
            let d = a.mul(b)?;
            if d.n < 0 {
                l = l.add(d)?;
            } else {
                u = u.add(d)?;
            }
            cross = cross.sub(d.abs()?)?;
            terms.push((id, self.x0.mul(b)?.add(other.x0.mul(a)?)?));
        }
        let x0 = self.x0.mul(other.x0)?.add(l.add(u)?.div(TWO)?)?;
        let radius = u.sub(l)?.div(TWO)?.add(cross)?;
        require(radius.n >= 0)?;
        if radius.n != 0 {
            terms.push((s.fresh()?, radius));
        }
        Self::finish(x0, terms, s)
    }
    pub fn inverse(&self, s: &mut Symbols) -> Checked<Self> {
        let r = self.radius()?;
        if self.x0.n < 0 {
            return self.neg()?.inverse(s)?.neg();
        }
        if !self.x0.cmp_checked(r)?.is_gt() {
            return Err(Stop::ZeroDivisor);
        }
        s.observe(self);
        let square = self.x0.mul(self.x0)?;
        let half = r.mul(r)?.div(square.mul(self.x0.sub(r)?)?)?.div(TWO)?;
        let x0 = Rat::ONE.div(self.x0)?.add(half)?;
        let mut terms = Vec::with_capacity(self.c.len() + 1);
        for &(id, q) in &self.c {
            terms.push((id, q.neg()?.div(square)?));
        }
        if half.n != 0 {
            terms.push((s.fresh()?, half));
        }
        Self::finish(x0, terms, s)
    }
}

/// Keep the unmodified affine form and its scalar intersection separately.
#[derive(Clone, Debug)]
pub struct Bound {
    range: BoxQ,
    form: Option<AForm>,
    quality: Quality,
    scope: Option<Rc<()>>,
}
impl PartialEq for Bound {
    fn eq(&self, other: &Self) -> bool {
        self.range == other.range
            && self.form == other.form
            && self.quality == other.quality
            && match (&self.scope, &other.scope) {
                (None, None) => true,
                (Some(x), Some(y)) => Rc::ptr_eq(x, y),
                _ => false,
            }
    }
}
impl Eq for Bound {}
impl Bound {
    fn bind(mut self, s: &Symbols) -> Checked<Self> {
        if self.form.as_ref().is_some_and(|x| !x.c.is_empty()) {
            self.scope = Some(Rc::clone(&s.scope));
        }
        Ok(self)
    }
    fn check_scope(&self, s: &Symbols) -> Checked<()> {
        require(self.scope.as_ref().is_none_or(|p| Rc::ptr_eq(p, &s.scope)))
    }
    // Shared noise IDs (including fresh nonlinear remainders) identify
    // copies of an expression. Equal intervals alone carry no such evidence.
    fn same_expression(&self, other: &Self) -> bool {
        std::ptr::eq(self, other) || (self.form.is_some() && self == other)
    }
    pub fn interval(range: BoxQ) -> Checked<Self> {
        Self::hybrid(range, None, Quality::IntervalOnly)
    }
    pub fn constant(q: Rat) -> Checked<Self> {
        Self::hybrid(
            BoxQ::point(q),
            Some(AForm { x0: q, c: vec![] }),
            Quality::Affine,
        )
    }
    pub fn range(&self) -> BoxQ {
        self.range
    }
    pub fn form(&self) -> Option<&AForm> {
        self.form.as_ref()
    }
    pub fn quality(&self) -> Quality {
        self.quality
    }
    fn hybrid(ia: BoxQ, form: Option<AForm>, quality: Quality) -> Checked<Self> {
        ia.validate()?;
        if let Some(x) = form {
            let range = ia.meet(x.range()?)?;
            Ok(Self {
                range,
                form: Some(x),
                quality,
                scope: None,
            })
        } else {
            Ok(Self {
                range: ia,
                form: None,
                quality: Quality::IntervalOnly,
                scope: None,
            })
        }
    }
    fn combine(&self, y: &Self, s: &mut Symbols, op: Operation) -> Checked<Self> {
        self.check_scope(s)?;
        y.check_scope(s)?;
        let ia = match op {
            Operation::Add => self.range.add(y.range)?,
            Operation::Subtract if self.same_expression(y) => return Self::constant(Rat::ZERO),
            Operation::Subtract => self.range.sub(y.range)?,
            Operation::Multiply if self.same_expression(y) => {
                let lo2 = self.range.lo.mul(self.range.lo)?;
                let hi2 = self.range.hi.mul(self.range.hi)?;
                let lo = if self.range.contains(Rat::ZERO)? {
                    Rat::ZERO
                } else {
                    lo2.min(hi2)?
                };
                BoxQ::new(lo, lo2.max(hi2)?)?
            }
            Operation::Multiply => self.range.mul(y.range)?,
        };
        let (Some(x), Some(y_form)) = (&self.form, &y.form) else {
            return Self::interval(ia);
        };
        let before = s.next;
        let form = match op {
            Operation::Add => x.add(y_form, s),
            Operation::Subtract => x.sub(y_form, s),
            Operation::Multiply => x.mul(y_form, s),
        };
        let quality = if self.quality == Quality::Affine
            && y.quality == Quality::Affine
            && before == s.next
        {
            Quality::Affine
        } else {
            Quality::Relaxed
        };
        Self::fallback(ia, form, quality)?.bind(s)
    }
    fn fallback(ia: BoxQ, form: Checked<AForm>, quality: Quality) -> Checked<Self> {
        match form.and_then(|x| Self::hybrid(ia, Some(x), quality)) {
            Err(Stop::Overflow | Stop::Limit) => Self::interval(ia),
            other => other,
        }
    }
    pub fn add(&self, y: &Self, s: &mut Symbols) -> Checked<Self> {
        self.combine(y, s, Operation::Add)
    }
    pub fn sub(&self, y: &Self, s: &mut Symbols) -> Checked<Self> {
        self.combine(y, s, Operation::Subtract)
    }
    pub fn mul(&self, y: &Self, s: &mut Symbols) -> Checked<Self> {
        self.combine(y, s, Operation::Multiply)
    }
    pub fn inverse(&self, s: &mut Symbols) -> Checked<Self> {
        self.check_scope(s)?;
        let ia = self.range.inverse()?;
        let Some(form) = &self.form else {
            return Self::interval(ia);
        };
        if form.range()?.contains(Rat::ZERO)? {
            return Self::interval(ia);
        }
        let q = if form.c.is_empty() {
            self.quality
        } else {
            Quality::Relaxed
        };
        Self::fallback(ia, form.inverse(s), q)?.bind(s)
    }
    pub fn div(&self, y: &Self, s: &mut Symbols) -> Checked<Self> {
        self.check_scope(s)?;
        y.check_scope(s)?;
        if y.range.contains(Rat::ZERO)? {
            return Err(Stop::ZeroDivisor);
        }
        if self.same_expression(y) {
            return Self::constant(Rat::ONE);
        }
        self.mul(&y.inverse(s)?, s)
    }
}
#[derive(Clone, Copy)]
enum Operation {
    Add,
    Subtract,
    Multiply,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pi {
    pub powers: Vec<i32>,
}
impl Pi {
    fn validate(&self, n: usize) -> Checked<()> {
        require(
            self.powers.len() == n
                && n <= 32
                && self.powers.iter().any(|&p| p != 0)
                && self.powers.iter().all(|p| p.unsigned_abs() <= 32),
        )
    }
    pub fn eval(&self, x: &[Rat]) -> Checked<Rat> {
        self.validate(x.len())?;
        x.iter()
            .zip(&self.powers)
            .try_fold(Rat::ONE, |s, (&q, &k)| {
                require(q.n > 0)?;
                s.mul(q.pow(k)?)
            })
    }
    pub fn enclosure(&self, x: &[BoxQ]) -> Checked<BoxQ> {
        self.validate(x.len())?;
        x.iter()
            .zip(&self.powers)
            .try_fold(BoxQ::point(Rat::ONE), |s, (&q, &k)| {
                require(q.lo.n > 0)?;
                s.mul(q.pow(k)?)
            })
    }
}

/// Primitive integer directions spanning the *rational* kernel. No assertion
/// of a saturated integer lattice is made.
pub fn pi_basis(d: &[Vec<Rat>]) -> Checked<Vec<Pi>> {
    pi_basis_with(d, d.first().map_or(0, Vec::len), &mut Budget::default())
}
pub fn pi_basis_with(d: &[Vec<Rat>], n: usize, b: &mut Budget) -> Checked<Vec<Pi>> {
    // Compatibility API for declarations in integral base dimensions.
    lin::validate(d, n, b)?;
    require(d.iter().flatten().all(|q| q.d == 1))?;
    pi_basis_rational_with(d, n, b)
}

/// Exact Buckingham Pi for rational dimension matrices, including fractional
/// base exponents. The output uses the same primitive integer directions.
pub fn pi_basis_rational(d: &[Vec<Rat>]) -> Checked<Vec<Pi>> {
    pi_basis_rational_with(d, d.first().map_or(0, Vec::len), &mut Budget::default())
}
pub fn pi_basis_rational_with(d: &[Vec<Rat>], n: usize, b: &mut Budget) -> Checked<Vec<Pi>> {
    if d.len() > 16 || n > 32 {
        return Err(Stop::Limit);
    }
    lin::validate(d, n, b)?;
    let kernel = lin::nullspace(d, n, b)?;
    b.reserve(kernel.len(), 2 * n + 1)?;
    let mut basis = Vec::new();
    let mut integer = Vec::new();
    for vector in kernel {
        b.spend(14 * n)?;
        let scale = vector.iter().try_fold(1_i128, |m, q| {
            let g = gcd(m as u128, q.d as u128) as i128;
            (m / g).checked_mul(q.d).ok_or(Stop::Overflow)
        })?;
        let raw = vector
            .iter()
            .map(|q| q.n.checked_mul(scale / q.d).ok_or(Stop::Overflow))
            .collect::<Checked<Vec<_>>>()?;
        let g = raw.iter().fold(0_u128, |g, q| gcd(g, q.unsigned_abs()));
        let g = i128::try_from(g).map_err(|_| Stop::Overflow)?;
        let flip = *raw.iter().find(|&&q| q != 0).ok_or(Stop::Invalid)? < 0;
        let powers = raw
            .iter()
            .map(|q| {
                let p = q / g;
                if p.unsigned_abs() > 32 {
                    return Err(Stop::Limit);
                }
                Ok(if flip { -(p as i32) } else { p as i32 })
            })
            .collect::<Checked<Vec<_>>>()?;
        let v = powers
            .iter()
            .map(|&p| Rat::integer(p.into()))
            .collect::<Vec<_>>();
        for row in d {
            require(lin::dot(row, &v, b)? == Rat::ZERO)?;
        }
        integer.push(v);
        basis.push(Pi { powers });
    }
    lin::verify_rank(&integer, n, basis.len(), b)?;
    lin::verify_rank(d, n, n - basis.len(), b)?;
    Ok(basis)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Constancy {
    pub law: u32,
    pub scope: u32,
    pub monomial: Pi,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drift {
    Unlicensed,
    Inconclusive,
    Disjoint { law: u32, before: BoxQ, after: BoxQ },
}

pub fn drift(
    pi: &Pi,
    scope: u32,
    license: Option<&Constancy>,
    x: &[BoxQ],
    y: &[BoxQ],
) -> Checked<Drift> {
    let Some(l) = license else {
        return Ok(Drift::Unlicensed);
    };
    require(l.scope == scope && &l.monomial == pi)?;
    let (before, after) = (pi.enclosure(x)?, pi.enclosure(y)?);
    match before.meet(after) {
        Ok(_) => Ok(Drift::Inconclusive),
        Err(Stop::EmptyMeet) => Ok(Drift::Disjoint {
            law: l.law,
            before,
            after,
        }),
        Err(e) => Err(e),
    }
}

/// Exact first boundary of one already validated affine face.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Boundary {
    NoFiniteBoundary,
    Finite {
        time: Rat,
        increment: Rat,
        level: Rat,
        first_grid_failure: Rat,
        binding: Vec<usize>,
    },
}
pub fn boundary(slacks: &[(Rat, Rat)], base: Rat, direction: Rat, grid: Rat) -> Checked<Boundary> {
    require(!slacks.is_empty() && direction.n > 0 && grid.n > 0)?;
    base.validate()?;
    direction.validate()?;
    grid.validate()?;
    let mut candidates = BTreeMap::new();
    let mut time: Option<Rat> = None;
    for (i, &(a, b)) in slacks.iter().enumerate() {
        a.validate()?;
        b.validate()?;
        require(a.n >= 0)?;
        if b.n > 0 {
            let t = a.div(b)?;
            time = Some(if let Some(old) = time { old.min(t)? } else { t });
            candidates.insert(i, t);
        }
    }
    let Some(time) = time else {
        return Ok(Boundary::NoFiniteBoundary);
    };
    let binding = candidates
        .into_iter()
        .filter_map(|(i, t)| (time == t).then_some(i))
        .collect();
    let increment = direction.mul(time)?;
    let level = base.add(increment)?;
    let q = time.div(grid)?;
    let first = Rat::integer(q.n / q.d).add(Rat::ONE)?.mul(grid)?;
    let first_grid_failure = base.add(direction.mul(first)?)?;
    Ok(Boundary::Finite {
        time,
        increment,
        level,
        first_grid_failure,
        binding,
    })
}

#[cfg(test)]
mod tests;
