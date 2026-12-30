//! Canonical exact arithmetic. Reduction and sign handling also cover i128::MIN.
use std::{cmp::Ordering, fmt, str::FromStr};

pub type Checked<T> = Result<T, Stop>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Invalid,
    Overflow,
    ZeroDivisor,
    EmptyMeet,
    Limit,
    Uncalibrated,
    NonExchangeable,
    ReusedOrigin,
    ReusedRealization,
    RoundReuse,
    OutOfOrder,
    Stale,
    Unsupported,
    Uninhabited,
    SurvivingMutation,
    ReadOnly,
}

impl fmt::Display for Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Stop {}

pub(crate) fn require(ok: bool) -> Checked<()> {
    ok.then_some(()).ok_or(Stop::Invalid)
}

pub(crate) fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn signed(mag: u128, negative: bool) -> Checked<i128> {
    if negative && mag == i128::MIN.unsigned_abs() {
        return Ok(i128::MIN);
    }
    let value = i128::try_from(mag).map_err(|_| Stop::Overflow)?;
    Ok(if negative { -value } else { value })
}

/// Compare unsigned fractions by the Euclidean algorithm if a product would overflow.
fn compare(mut a: u128, mut b: u128, mut c: u128, mut d: u128) -> Ordering {
    if let (Some(x), Some(y)) = (a.checked_mul(d), c.checked_mul(b)) {
        return x.cmp(&y);
    }
    let mut reversed = false;
    loop {
        let mut ord = (a / b).cmp(&(c / d));
        if ord.is_eq() {
            ord = a.is_multiple_of(b).cmp(&c.is_multiple_of(d)).reverse();
        }
        if !ord.is_eq() || a.is_multiple_of(b) {
            return if reversed { ord.reverse() } else { ord };
        }
        (a, b, c, d) = (b, a % b, d, c % d);
        reversed = !reversed;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rat {
    pub n: i128,
    pub d: i128,
}

impl Default for Rat {
    fn default() -> Self {
        Self::ZERO
    }
}

impl fmt::Display for Rat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.n, self.d)
    }
}

impl FromStr for Rat {
    type Err = Stop;
    fn from_str(s: &str) -> Checked<Self> {
        let int = |raw: &str| {
            raw.parse::<i128>().map_err(|e| match e.kind() {
                std::num::IntErrorKind::PosOverflow | std::num::IntErrorKind::NegOverflow => {
                    Stop::Overflow
                }
                _ => Stop::Invalid,
            })
        };
        if let Some((a, b)) = s.split_once('/') {
            return Self::new(int(a)?, int(b)?);
        }
        if let Some((a, b)) = s.split_once('.') {
            require(!b.is_empty() && b.bytes().all(|x| x.is_ascii_digit()))?;
            int(a)?;
            let places = u32::try_from(b.len()).map_err(|_| Stop::Overflow)?;
            let scale = 10_i128.checked_pow(places).ok_or(Stop::Overflow)?;
            return Self::new(int(&format!("{a}{b}"))?, scale);
        }
        Ok(Self::integer(int(s)?))
    }
}

// Named checked operations deliberately return Result, as required by the proof API.
#[allow(clippy::should_implement_trait)]
impl Rat {
    pub const ZERO: Self = Self::integer(0);
    pub const ONE: Self = Self::integer(1);
    pub const fn integer(n: i128) -> Self {
        Self { n, d: 1 }
    }
    pub fn new(n: i128, d: i128) -> Checked<Self> {
        if d == 0 {
            return Err(Stop::ZeroDivisor);
        }
        let g = gcd(n.unsigned_abs(), d.unsigned_abs());
        Ok(Self {
            n: signed(n.unsigned_abs() / g, (n < 0) ^ (d < 0))?,
            d: signed(d.unsigned_abs() / g, false)?,
        })
    }
    pub fn validate(self) -> Checked<()> {
        require(self.d > 0 && (self.d == 1 || gcd(self.n.unsigned_abs(), self.d as u128) == 1))
    }
    pub fn neg(self) -> Checked<Self> {
        self.validate()?;
        Ok(Self {
            n: self.n.checked_neg().ok_or(Stop::Overflow)?,
            d: self.d,
        })
    }
    pub fn abs(self) -> Checked<Self> {
        if self.n < 0 {
            self.neg()
        } else {
            self.validate()?;
            Ok(self)
        }
    }
    fn combine(self, other: Self, subtract: bool) -> Checked<Self> {
        self.validate()?;
        other.validate()?;
        let g = gcd(self.d as u128, other.d as u128) as i128;
        let a = self.n.checked_mul(other.d / g).ok_or(Stop::Overflow)?;
        let b = other.n.checked_mul(self.d / g).ok_or(Stop::Overflow)?;
        let n = if subtract {
            a.checked_sub(b)
        } else {
            a.checked_add(b)
        }
        .ok_or(Stop::Overflow)?;
        let h = gcd(n.unsigned_abs(), g as u128) as i128;
        let d = (self.d / g)
            .checked_mul(other.d / h)
            .ok_or(Stop::Overflow)?;
        Ok(Self { n: n / h, d })
    }
    pub fn add(self, rhs: Self) -> Checked<Self> {
        self.combine(rhs, false)
    }
    pub fn sub(self, rhs: Self) -> Checked<Self> {
        self.combine(rhs, true)
    }
    fn product(self, rhs: Self, divide: bool) -> Checked<Self> {
        self.validate()?;
        rhs.validate()?;
        if divide && rhs.n == 0 {
            return Err(Stop::ZeroDivisor);
        }
        let (a, b) = (self.n.unsigned_abs(), self.d as u128);
        let (c, d) = if divide {
            (rhs.d as u128, rhs.n.unsigned_abs())
        } else {
            (rhs.n.unsigned_abs(), rhs.d as u128)
        };
        let g = gcd(a, d);
        let h = gcd(c, b);
        let n = (a / g).checked_mul(c / h).ok_or(Stop::Overflow)?;
        let den = (b / h).checked_mul(d / g).ok_or(Stop::Overflow)?;
        Ok(Self {
            n: signed(n, (self.n < 0) ^ (rhs.n < 0))?,
            d: signed(den, false)?,
        })
    }
    pub fn mul(self, rhs: Self) -> Checked<Self> {
        self.product(rhs, false)
    }
    pub fn div(self, rhs: Self) -> Checked<Self> {
        self.product(rhs, true)
    }
    pub fn pow(self, exp: i32) -> Checked<Self> {
        self.validate()?;
        let mut base = if exp < 0 { Self::ONE.div(self)? } else { self };
        let mut k = exp.unsigned_abs();
        let mut result = Self::ONE;
        while k > 0 {
            if k & 1 == 1 {
                result = result.mul(base)?;
            }
            k >>= 1;
            if k != 0 {
                base = base.mul(base)?;
            }
        }
        Ok(result)
    }
    pub fn cmp_checked(self, rhs: Self) -> Checked<Ordering> {
        self.validate()?;
        rhs.validate()?;
        Ok(self.cmp_valid(rhs))
    }
    /// For infallible sort comparators over already validated rationals.
    pub(crate) fn cmp_valid(self, rhs: Self) -> Ordering {
        let ord = self.n.signum().cmp(&rhs.n.signum());
        if !ord.is_eq() {
            return ord;
        }
        let cmp = compare(
            self.n.unsigned_abs(),
            self.d as u128,
            rhs.n.unsigned_abs(),
            rhs.d as u128,
        );
        if self.n < 0 { cmp.reverse() } else { cmp }
    }
    pub fn min(self, rhs: Self) -> Checked<Self> {
        Ok(if self.cmp_checked(rhs)?.is_gt() {
            rhs
        } else {
            self
        })
    }
    pub fn max(self, rhs: Self) -> Checked<Self> {
        Ok(if self.cmp_checked(rhs)?.is_lt() {
            rhs
        } else {
            self
        })
    }
    pub fn sum(values: impl IntoIterator<Item = Self>) -> Checked<Self> {
        values.into_iter().try_fold(Self::ZERO, Self::add)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoxQ {
    pub lo: Rat,
    pub hi: Rat,
}

#[allow(clippy::should_implement_trait)]
impl BoxQ {
    pub fn new(lo: Rat, hi: Rat) -> Checked<Self> {
        require(!lo.cmp_checked(hi)?.is_gt())?;
        Ok(Self { lo, hi })
    }
    pub const fn point(q: Rat) -> Self {
        Self { lo: q, hi: q }
    }
    pub fn validate(self) -> Checked<()> {
        Self::new(self.lo, self.hi).map(|_| ())
    }
    pub fn contains(self, q: Rat) -> Checked<bool> {
        self.validate()?;
        Ok(!self.lo.cmp_checked(q)?.is_gt() && !self.hi.cmp_checked(q)?.is_lt())
    }
    pub fn meet(self, b: Self) -> Checked<Self> {
        self.validate()?;
        b.validate()?;
        let lo = self.lo.max(b.lo)?;
        let hi = self.hi.min(b.hi)?;
        if lo.cmp_checked(hi)?.is_gt() {
            return Err(Stop::EmptyMeet);
        }
        Self::new(lo, hi)
    }
    pub fn add(self, b: Self) -> Checked<Self> {
        self.validate()?;
        b.validate()?;
        Self::new(self.lo.add(b.lo)?, self.hi.add(b.hi)?)
    }
    pub fn sub(self, b: Self) -> Checked<Self> {
        self.validate()?;
        b.validate()?;
        Self::new(self.lo.sub(b.hi)?, self.hi.sub(b.lo)?)
    }
    pub fn mul(self, b: Self) -> Checked<Self> {
        self.validate()?;
        b.validate()?;
        let p = self.lo.mul(b.lo)?;
        let (mut lo, mut hi) = (p, p);
        for q in [self.lo.mul(b.hi)?, self.hi.mul(b.lo)?, self.hi.mul(b.hi)?] {
            lo = lo.min(q)?;
            hi = hi.max(q)?;
        }
        Self::new(lo, hi)
    }
    pub fn inverse(self) -> Checked<Self> {
        if self.contains(Rat::ZERO)? {
            return Err(Stop::ZeroDivisor);
        }
        Self::new(Rat::ONE.div(self.hi)?, Rat::ONE.div(self.lo)?)
    }
    pub fn div(self, b: Self) -> Checked<Self> {
        self.mul(b.inverse()?)
    }
    pub fn pow(self, k: i32) -> Checked<Self> {
        self.validate()?;
        if k < 0 && self.contains(Rat::ZERO)? {
            return Err(Stop::ZeroDivisor);
        }
        let (l, h) = (self.lo.pow(k)?, self.hi.pow(k)?);
        let low = if k > 0 && k % 2 == 0 && self.contains(Rat::ZERO)? {
            Rat::ZERO
        } else {
            l.min(h)?
        };
        Self::new(low, l.max(h)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const I: fn(i128) -> Rat = Rat::integer;

    #[test]
    fn signed_extrema() -> Checked<()> {
        let (m, n) = (i128::MAX, i128::MIN);
        assert_eq!(Rat::new(n, n)?, Rat::ONE);
        assert_eq!(Rat::new(0, n)?, Rat::ZERO);
        assert_eq!(Rat::new(1, n), Err(Stop::Overflow));
        assert_eq!(I(n).div(I(n))?, Rat::ONE);
        assert_eq!(I(n).sub(I(n))?, Rat::ZERO);
        assert_eq!(I(n).neg(), Err(Stop::Overflow));
        assert_eq!(I(m).add(Rat::new(-m, 2)?), Err(Stop::Overflow));
        assert_eq!(Rat::new(m, 2)?.mul(Rat::new(2, m)?)?, Rat::ONE);
        assert!(
            Rat::new(m - 1, m)?
                .cmp_checked(Rat::new(m - 2, m - 1)?)?
                .is_gt()
        );
        assert!(
            Rat::new(-m + 1, m)?
                .cmp_checked(Rat::new(-m + 2, m - 1)?)?
                .is_lt()
        );
        assert!(Rat { n: 2, d: 2 }.pow(0).is_err());
        assert_eq!(I(1).pow(i32::MIN)?, Rat::ONE);
        Ok(())
    }

    #[test]
    fn reduced_arithmetic_exhaustive_small() -> Checked<()> {
        for a in -9..=9 {
            for b in 1..=8 {
                for c in -8..=8 {
                    for d in 1..=7 {
                        let (x, y) = (Rat::new(a, b)?, Rat::new(c, d)?);
                        assert_eq!(x.add(y)?, Rat::new(a * d + c * b, b * d)?);
                        assert_eq!(x.sub(y)?, Rat::new(a * d - c * b, b * d)?);
                        assert_eq!(x.mul(y)?, Rat::new(a * c, b * d)?);
                        assert_eq!(x.cmp_checked(y)?, (a * d).cmp(&(c * b)));
                        if c != 0 {
                            assert_eq!(x.div(y)?, Rat::new(a * d, b * c)?);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn literals_and_closed_boxes() -> Checked<()> {
        assert_eq!("-0.025".parse::<Rat>()?, Rat::new(-1, 40)?);
        assert_eq!("2/-6".parse::<Rat>()?, Rat::new(-1, 3)?);
        for bad in ["", ".5", "1.", "2.0.1", "1/", "1/0", "1e9"] {
            assert!(bad.parse::<Rat>().is_err());
        }
        let x = BoxQ::new(I(-3), I(2))?;
        assert_eq!(x.inverse(), Err(Stop::ZeroDivisor));
        assert_eq!(x.pow(2)?, BoxQ::new(I(0), I(9))?);
        assert_eq!(x.meet(BoxQ::new(I(2), I(4))?)?, BoxQ::point(I(2)));
        assert_eq!(x.meet(BoxQ::point(I(3))), Err(Stop::EmptyMeet));
        Ok(())
    }
}
