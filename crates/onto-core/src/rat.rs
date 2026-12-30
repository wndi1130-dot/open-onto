//! Checked rationals for proofs. Floating point is confined to the legacy display boundary.
//! Denominators are positive. There is one representation for each value, including zero.
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::{cmp::Ordering, fmt};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stop {
    Ambiguous,
    Unlicensed,
    Missing,
    ZeroDivisor,
    Overflow,
    Limit,
    Invalid,
}

pub type Checked<T> = Result<T, Stop>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rat {
    pub n: i128,
    pub d: i128,
}

impl Serialize for Rat {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        [self.n.to_string(), self.d.to_string()].serialize(s)
    }
}

impl<'de> Deserialize<'de> for Rat {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let [n, d] = <[String; 2]>::deserialize(d)?;
        let q = Self {
            n: n.parse().map_err(D::Error::custom)?,
            d: d.parse().map_err(D::Error::custom)?,
        };
        if !q.valid() || n != q.n.to_string() || d != q.d.to_string() {
            return Err(D::Error::custom("noncanonical rational"));
        }
        Ok(q)
    }
}

impl fmt::Display for Rat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.d == 1 {
            write!(f, "{}", self.n)
        } else {
            write!(f, "{}/{}", self.n, self.d)
        }
    }
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl From<i128> for Rat {
    fn from(n: i128) -> Self {
        Self::integer(n)
    }
}

// The fallible operations deliberately return Checked, including comparison.
#[allow(clippy::should_implement_trait)]
impl Rat {
    pub const ZERO: Self = Self::integer(0);
    pub const ONE: Self = Self::integer(1);
    pub const NEG_ONE: Self = Self::integer(-1);
    pub const HALF: Self = Self { n: 1, d: 2 };

    pub const fn integer(n: i128) -> Self {
        Self { n, d: 1 }
    }

    pub fn new(n: i128, d: i128) -> Checked<Self> {
        if d == 0 {
            return Err(Stop::ZeroDivisor);
        }
        let (a, b) = (n.unsigned_abs(), d.unsigned_abs());
        let g = gcd(a, b);
        Self::signed(a / g, b / g, (n < 0) != (d < 0))
    }

    fn signed(n: u128, d: u128, negative: bool) -> Checked<Self> {
        if d == 0 {
            return Err(Stop::ZeroDivisor);
        }
        let num = if negative && n == i128::MIN.unsigned_abs() {
            i128::MIN
        } else {
            let v = i128::try_from(n).map_err(|_| Stop::Overflow)?;
            if negative { -v } else { v }
        };
        Ok(Self {
            n: num,
            d: i128::try_from(d).map_err(|_| Stop::Overflow)?,
        })
    }

    pub fn valid(self) -> bool {
        self.d > 0 && (self.d == 1 || gcd(self.n.unsigned_abs(), self.d as u128) == 1)
    }
    fn check(self) -> Checked<()> {
        if self.d > 0 {
            Ok(())
        } else {
            Err(Stop::Invalid)
        }
    }
    pub fn neg(self) -> Checked<Self> {
        self.check()?;
        Ok(Self {
            n: self.n.checked_neg().ok_or(Stop::Overflow)?,
            d: self.d,
        })
    }
    pub fn abs(self) -> Checked<Self> {
        if self.n < 0 {
            self.neg()
        } else {
            self.check()?;
            Ok(self)
        }
    }
    pub fn add(self, r: Self) -> Checked<Self> {
        self.combine(r, false)
    }
    pub fn sub(self, r: Self) -> Checked<Self> {
        self.combine(r, true)
    }
    fn combine(self, r: Self, minus: bool) -> Checked<Self> {
        self.check()?;
        r.check()?;
        let g = gcd(self.d as u128, r.d as u128) as i128;
        let a = self.n.checked_mul(r.d / g).ok_or(Stop::Overflow)?;
        let b = r.n.checked_mul(self.d / g).ok_or(Stop::Overflow)?;
        let n = if minus {
            a.checked_sub(b)
        } else {
            a.checked_add(b)
        }
        .ok_or(Stop::Overflow)?;
        let reduce = gcd(n.unsigned_abs(), g as u128) as i128;
        let d = (self.d / g)
            .checked_mul(r.d / reduce)
            .ok_or(Stop::Overflow)?;
        Self::new(n / reduce, d)
    }
    pub fn mul(self, r: Self) -> Checked<Self> {
        self.product(r, false)
    }
    pub fn div(self, r: Self) -> Checked<Self> {
        self.product(r, true)
    }
    fn product(self, r: Self, invert: bool) -> Checked<Self> {
        self.check()?;
        r.check()?;
        if invert && r.n == 0 {
            return Err(Stop::ZeroDivisor);
        }
        if self.n == 0 || r.n == 0 {
            return Ok(Self::ZERO);
        }
        let (a, b) = (self.n.unsigned_abs(), self.d as u128);
        let (mut c, mut d) = (r.n.unsigned_abs(), r.d as u128);
        if invert {
            std::mem::swap(&mut c, &mut d);
        }
        let (g, h) = (gcd(a, d), gcd(b, c));
        let n = (a / g).checked_mul(c / h).ok_or(Stop::Overflow)?;
        let d = (b / h).checked_mul(d / g).ok_or(Stop::Overflow)?;
        let common = gcd(n, d);
        Self::signed(n / common, d / common, (self.n < 0) != (r.n < 0))
    }

    /// Euclidean comparison avoids both overflowing cross products and negating MIN.
    pub fn cmp_checked(self, r: Self) -> Checked<Ordering> {
        self.check()?;
        r.check()?;
        if self.n.signum() != r.n.signum() {
            return Ok(self.n.cmp(&r.n));
        }
        if self.d == r.d {
            return Ok(self.n.cmp(&r.n));
        }
        let (mut a, mut b, mut c, mut d) = (
            self.n.unsigned_abs(),
            self.d as u128,
            r.n.unsigned_abs(),
            r.d as u128,
        );
        let mut reverse = self.n < 0;
        loop {
            let ord = (a / b).cmp(&(c / d));
            let (u, v) = (a % b, c % d);
            if !ord.is_eq() || u == 0 || v == 0 {
                let ord = ord.then_with(|| u.cmp(&v));
                return Ok(if reverse { ord.reverse() } else { ord });
            }
            (a, b, c, d) = (b, u, d, v);
            reverse = !reverse;
        }
    }
    pub fn min(self, r: Self) -> Checked<Self> {
        Ok(if self.cmp_checked(r)?.is_gt() {
            r
        } else {
            self
        })
    }
    pub fn max(self, r: Self) -> Checked<Self> {
        Ok(if self.cmp_checked(r)?.is_lt() {
            r
        } else {
            self
        })
    }

    pub fn pow(self, power: i32) -> Checked<Self> {
        self.check()?;
        let mut v = if power < 0 {
            Self::ONE.div(self)?
        } else {
            self
        };
        let mut k = power.unsigned_abs();
        let mut acc = Self::ONE;
        while k > 0 {
            if k & 1 == 1 {
                acc = acc.mul(v)?;
            }
            k >>= 1;
            if k > 0 {
                v = v.mul(v)?;
            }
        }
        Ok(acc)
    }

    pub fn decimal(s: &str) -> Checked<Self> {
        let (m, q, _) = mantissa(s.trim())?;
        Self::integer(m).mul(q)
    }
}

/// Decimal significand, quantum, and number of visibly trailing zero digits.
fn mantissa(s: &str) -> Checked<(i128, Rat, u32)> {
    let (number, exponent) = if let Some((num, tail)) = s.split_once('×') {
        let power = tail.trim_start().strip_prefix("10^").ok_or(Stop::Invalid)?;
        (
            num.trim_end(),
            power.parse::<i32>().map_err(|_| Stop::Invalid)?,
        )
    } else {
        match s.split_once(['e', 'E']) {
            Some((n, e)) => (n, e.parse::<i32>().map_err(|_| Stop::Invalid)?),
            None => (s, 0),
        }
    };
    let digits = number.strip_prefix(['-', '+']).unwrap_or(number);
    let (whole, frac) = digits.split_once('.').unwrap_or((digits, ""));
    if whole.is_empty() && frac.is_empty()
        || !frac.bytes().all(|b| b.is_ascii_digit())
        || digits.ends_with('.')
    {
        return Err(Stop::Invalid);
    }
    let mut groups = whole.split(',');
    let first = groups.next().ok_or(Stop::Invalid)?;
    if !first.bytes().all(|b| b.is_ascii_digit())
        || whole.contains(',') && !(1..=3).contains(&first.len())
        || groups.any(|g| g.len() != 3 || !g.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err(Stop::Invalid);
    }
    let mut m = 0i128;
    let mut zeros = 0u32;
    for b in digits.bytes().filter(u8::is_ascii_digit) {
        let value = i128::from(b - b'0');
        m = m
            .checked_mul(10)
            .and_then(|x| x.checked_sub(value))
            .ok_or(Stop::Overflow)?;
        zeros = if value == 0 {
            zeros.checked_add(1).ok_or(Stop::Overflow)?
        } else {
            0
        };
    }
    if !number.starts_with('-') {
        m = m.checked_neg().ok_or(Stop::Overflow)?;
    }
    let places = i32::try_from(frac.len()).map_err(|_| Stop::Overflow)?;
    let exponent = exponent.checked_sub(places).ok_or(Stop::Overflow)?;
    Ok((
        m,
        Rat::integer(10).pow(exponent)?,
        if m == 0 || !frac.is_empty() { 0 } else { zeros },
    ))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoxQ {
    pub lo: Rat,
    pub hi: Rat,
}

impl fmt::Display for BoxQ {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}, {}]", self.lo, self.hi)
    }
}

#[allow(clippy::should_implement_trait)]
impl BoxQ {
    pub const ZERO: Self = Self::point(Rat::ZERO);
    pub const fn point(v: Rat) -> Self {
        Self { lo: v, hi: v }
    }
    pub fn new(lo: Rat, hi: Rat) -> Checked<Self> {
        if lo.cmp_checked(hi)?.is_gt() {
            return Err(Stop::Invalid);
        }
        Ok(Self { lo, hi })
    }
    pub fn valid(self) -> bool {
        self.lo.valid() && self.hi.valid() && Self::new(self.lo, self.hi).is_ok()
    }
    pub fn printed(decimal: &str, scale: Rat, coarse: bool) -> Checked<Self> {
        if scale.n <= 0 {
            return Err(Stop::Invalid);
        }
        let (m, q, zeros) = mantissa(decimal.trim())?;
        let q = q.mul(scale)?;
        let center = Rat::integer(m).mul(q)?;
        let stress = if coarse {
            Rat::integer(10).pow(i32::try_from(zeros).map_err(|_| Stop::Overflow)?)?
        } else {
            Rat::ONE
        };
        let radius = q.mul(Rat::HALF)?.mul(stress)?;
        Self::new(center.sub(radius)?, center.add(radius)?)
    }
    pub fn mid(self) -> Checked<Rat> {
        self.lo.add(self.hi)?.mul(Rat::HALF)
    }
    pub fn width(self) -> Checked<Rat> {
        self.hi.sub(self.lo)
    }
    pub fn add(self, r: Self) -> Checked<Self> {
        Self::new(self.lo.add(r.lo)?, self.hi.add(r.hi)?)
    }
    pub fn sub(self, r: Self) -> Checked<Self> {
        Self::new(self.lo.sub(r.hi)?, self.hi.sub(r.lo)?)
    }
    pub fn neg(self) -> Checked<Self> {
        Self::new(self.hi.neg()?, self.lo.neg()?)
    }
    pub fn mul(self, r: Self) -> Checked<Self> {
        let a = self.lo.mul(r.lo)?;
        let (mut lo, mut hi) = (a, a);
        for b in [self.lo.mul(r.hi)?, self.hi.mul(r.lo)?, self.hi.mul(r.hi)?] {
            lo = lo.min(b)?;
            hi = hi.max(b)?;
        }
        Self::new(lo, hi)
    }
    pub fn div(self, r: Self) -> Checked<Self> {
        if r.lo.n <= 0 && r.hi.n >= 0 {
            return Err(Stop::ZeroDivisor);
        }
        self.mul(Self::new(Rat::ONE.div(r.hi)?, Rat::ONE.div(r.lo)?)?)
    }
    pub fn scale(self, k: Rat) -> Checked<Self> {
        let (a, b) = (self.lo.mul(k)?, self.hi.mul(k)?);
        if k.n >= 0 {
            Self::new(a, b)
        } else {
            Self::new(b, a)
        }
    }
    pub fn meet(self, r: Self) -> Checked<Option<Self>> {
        let (lo, hi) = (self.lo.max(r.lo)?, self.hi.min(r.hi)?);
        Ok((!lo.cmp_checked(hi)?.is_gt()).then_some(Self { lo, hi }))
    }
    pub fn contains(self, x: Rat) -> Checked<bool> {
        Ok(!self.lo.cmp_checked(x)?.is_gt() && !self.hi.cmp_checked(x)?.is_lt())
    }
    pub fn sign(self) -> i8 {
        if self.lo.n > 0 {
            1
        } else if self.hi.n < 0 {
            -1
        } else {
            0
        }
    }
}

/// A disagreement survives exact printed precision but not the coarser convention.
pub fn rounding_dependent(fine: BoxQ, coarse: BoxQ) -> bool {
    fine.sign() != 0 && coarse.sign() == 0
}

/// Exact unit multipliers. Calendar averages never license a certificate.
pub fn unit_scale(raw: &str) -> Checked<Rat> {
    use crate::units::parse_unit;
    if parse_unit(raw).map_err(|_| Stop::Invalid)?.approx {
        return Err(Stop::Unlicensed);
    }
    if raw.trim().is_empty() {
        return Ok(Rat::ONE);
    }
    fn atom(name: &str) -> Checked<Rat> {
        let ten = Rat::integer(10);
        let value = match name {
            "%" | "percent" | "퍼센트" | "프로" => ten.pow(-2)?,
            "bps" | "bp" => ten.pow(-4)?,
            "만" => ten.pow(4)?,
            "억" => ten.pow(8)?,
            "조" => ten.pow(12)?,
            "t" | "tonne" | "tonnes" => Rat::integer(1000),
            "g" | "L" | "l" => ten.pow(-3)?,
            "min" | "mins" | "minute" | "minutes" | "분" => Rat::integer(60),
            "h" | "hr" | "hrs" | "hour" | "hours" | "시간" | "Wh" => Rat::integer(3600),
            "d" | "day" | "days" | "일" => Rat::integer(86400),
            "week" | "weeks" | "wk" | "wks" | "주" => Rat::integer(604800),
            _ => {
                for (prefix, e) in [
                    ("T", 12),
                    ("G", 9),
                    ("M", 6),
                    ("k", 3),
                    ("c", -2),
                    ("m", -3),
                    ("u", -6),
                    ("µ", -6),
                    ("n", -9),
                ] {
                    if let Some(base) = name.strip_prefix(prefix)
                        && matches!(
                            base,
                            "m" | "g"
                                | "s"
                                | "Hz"
                                | "W"
                                | "Wh"
                                | "J"
                                | "L"
                                | "l"
                                | "A"
                                | "V"
                                | "Pa"
                                | "N"
                                | "mol"
                        )
                    {
                        return ten.pow(e)?.mul(atom(base)?);
                    }
                }
                Rat::ONE
            }
        };
        Ok(value)
    }
    let mut scale = Rat::ONE;
    let mut sign = 1i32;
    for term in raw.trim().split_inclusive(['*', '/', '·']) {
        let token = term.trim_end_matches(['*', '/', '·']).trim();
        let (name, k) = if let Some((name, power)) = token.split_once('^') {
            (
                name.trim(),
                power.trim().parse::<i8>().map_err(|_| Stop::Invalid)?,
            )
        } else {
            (token, 1)
        };
        scale = scale.mul(atom(name)?.pow(sign * i32::from(k))?)?;
        sign = if term.ends_with('/') { -1 } else { 1 };
    }
    Ok(scale)
}

impl BoxQ {
    /// Parse a single previously selected numeric component in a resolved unit.
    pub fn literal(raw: &str, unit: &str, coarse: bool) -> Checked<Self> {
        use crate::units;
        let raw = raw.trim();
        let scale = unit_scale(unit)?;
        if let Some(bounds) = raw.strip_prefix('[') {
            let (span, _) = bounds.split_once(']').ok_or(Stop::Invalid)?;
            let (low, high) = span.split_once(',').ok_or(Stop::Invalid)?;
            return Self::new(Rat::decimal(low)?, Rat::decimal(high)?)?.scale(scale);
        }
        let parsed = units::parse_measure(raw).map_err(|_| Stop::Invalid)?;
        let (decimal, power, negative) = units::decimal_token(raw).ok_or(Stop::Unlicensed)?;
        let pow_scale = Rat::integer(10).pow(power)?;
        let scale = scale.mul(pow_scale)?;
        // A printed currency denomination fixes the reporting quantum:
        // $30M is reported in millions, $5.0B in tenths of a billion.
        // Do not infer another, unprinted multiplier from these mantissas.
        // Unabbreviated amounts still get the trailing-zero stress test.
        let explicit_precision = power != 0 && units::currency_shape(unit);
        let unscaled = Self::printed(decimal, pow_scale, coarse && !explicit_precision)?;
        let unscaled = if negative { unscaled.neg()? } else { unscaled };
        if let crate::model::CellValue::Measure { lo, hi, .. } = parsed {
            let u_lo = unscaled.lo.n as f64 / unscaled.lo.d as f64;
            let u_hi = unscaled.hi.n as f64 / unscaled.hi.d as f64;
            let tol = 1e-9 * u_lo.abs().max(u_hi.abs()).max(1.0);
            if lo < u_lo - tol || hi > u_hi + tol {
                return Err(Stop::Unlicensed);
            }
        }
        if scale == pow_scale {
            return Ok(unscaled);
        }
        let v = Self::printed(decimal, scale, coarse && !explicit_precision)?;
        if negative { v.neg() } else { Ok(v) }
    }

    pub fn measurement(m: &crate::model::Measurement, unit: &str, coarse: bool) -> Checked<Self> {
        let intensive = matches!(m.kind, crate::model::QuantityKind::Intensive { .. });
        let (raw, _) = crate::extract::literal_component(&m.raw, intensive).ok_or(Stop::Invalid)?;
        Self::validate_component(m, unit, raw)?;
        Self::from_component(raw, unit, coarse)
    }

    // The selected component, bounds and unit evidence are the same in
    // both rounding models. A stress-test overflow still remains local.
    pub(crate) fn rounding_models<'a>(
        m: &'a crate::model::Measurement,
        unit: &str,
    ) -> (Option<&'a str>, Option<Self>, Option<Self>) {
        let intensive = matches!(m.kind, crate::model::QuantityKind::Intensive { .. });
        let Some((raw, _)) = crate::extract::literal_component(&m.raw, intensive) else {
            return (None, None, None);
        };
        if Self::validate_component(m, unit, raw).is_err() {
            return (Some(raw), None, None);
        }
        (
            Some(raw),
            Self::from_component(raw, unit, false).ok(),
            Self::from_component(raw, unit, true).ok(),
        )
    }

    fn from_component(raw: &str, unit: &str, coarse: bool) -> Checked<Self> {
        if let Some(n) = crate::extract::small_integer(raw) {
            return Ok(Self::point(Rat::integer(n)));
        }
        Self::literal(raw, unit, coarse)
    }

    fn validate_component(m: &crate::model::Measurement, unit: &str, raw: &str) -> Checked<()> {
        use crate::model::{CellValue, QuantityKind};
        if let Some(n) = crate::extract::small_integer(raw) {
            if matches!(m.kind, QuantityKind::Intensive { .. })
                || unit != "1"
                || m.lo != n as f64
                || m.hi != m.lo
            {
                return Err(Stop::Invalid);
            }
            return Ok(());
        }
        // The stored bounds are a consistency guard, never an input to the proof.
        let Ok(CellValue::Measure {
            lo,
            hi,
            unit: written,
        }) = crate::units::parse_measure(raw)
        else {
            return Err(Stop::Invalid);
        };
        if lo != m.lo || hi != m.hi {
            return Err(Stop::Invalid);
        }
        if let Some(written) = written
            && written != unit
            && !(written == "MT" && unit == "t")
        {
            let dimension = |u: &str| {
                crate::units::parse_unit(u)
                    .map(|u| u.dim)
                    .map_err(|_| Stop::Invalid)
            };
            if dimension(&written)? != dimension(unit)?
                || unit_scale(&written)? != unit_scale(unit)?
            {
                return Err(Stop::Unlicensed);
            }
        }
        Ok(())
    }

    /// Presentation only. No decision in the proof checker consumes this conversion.
    pub fn display_interval(self) -> crate::units::Interval {
        crate::units::Interval {
            lo: self.lo.n as f64 / self.lo.d as f64,
            hi: self.hi.n as f64 / self.hi.d as f64,
        }
    }
}
