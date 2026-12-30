//! Structural KR/EN quantity slots. The only closed classes are numeral
//! places, scales, rate suffixes, sign glyphs and declaration punctuation.
//! Symbols are opaque document strings. No currency or subject dictionary.
use crate::kernel::{Rat, Stop};
use std::cmp::Ordering;

mod fx;
mod scope;
pub use fx::*;
pub use scope::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseError {
    Arithmetic(Stop),
    TooLong,
    MissingMagnitude,
    SignConflict,
    BadNumber,
    CommaGroup,
    Order,
    CoefficientGap,
    AdjacentQuantities,
    InvalidUnit,
    ScopeConflict,
    RateMismatch,
    AmbiguousFx,
    IncompatibleUnits,
    InvalidCertificate,
}
pub type Parse<T> = Result<T, ParseError>;
impl From<Stop> for ParseError {
    fn from(e: Stop) -> Self {
        Self::Arithmetic(e)
    }
}
impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for ParseError {}

/// Fold full-width ASCII and compose modern Hangul L/V/T sequences. This
/// intentionally does not claim general-purpose Unicode normalization.
fn normalize(input: &str) -> Parse<String> {
    if input.len() > 16_384 {
        return Err(ParseError::TooLong);
    }
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        let cp = ch as u32;
        match cp {
            0x200b | 0x2060 | 0xfeff => continue,
            0x3164 | 0x115f | 0x1160 => return Err(ParseError::InvalidUnit),
            0xff01..=0xff5e => {
                out.push(char::from_u32(cp - 0xfee0).ok_or(ParseError::BadNumber)?);
                continue;
            }
            0x1161..=0x1175 | 0x11a8..=0x11c2 => {
                if let Some(prev) = out.chars().next_back() {
                    let p = prev as u32;
                    let composed =
                        if (0x1100..=0x1112).contains(&p) && (0x1161..=0x1175).contains(&cp) {
                            Some(0xac00 + ((p - 0x1100) * 21 + cp - 0x1161) * 28)
                        } else if (0xac00..=0xd7a3).contains(&p)
                            && (p - 0xac00).is_multiple_of(28)
                            && cp >= 0x11a8
                        {
                            Some(p + cp - 0x11a7)
                        } else {
                            None
                        };
                    if let Some(value) = composed {
                        out.pop();
                        out.push(char::from_u32(value).ok_or(ParseError::BadNumber)?);
                        continue;
                    }
                }
            }
            _ => {}
        }
        out.push(ch);
    }
    Ok(out)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    Implicit,
    Plus,
    Negative(char),
    Parentheses,
}
impl Sign {
    fn apply(self, q: Rat) -> Parse<Rat> {
        match self {
            Self::Negative('-' | '−' | '▲' | '△' | '▼' | '▽') | Self::Parentheses => {
                Ok(q.neg()?)
            }
            Self::Negative(_) => Err(ParseError::SignConflict),
            _ => {
                q.validate()?;
                Ok(q)
            }
        }
    }
}
fn take_sign(s: &str) -> Parse<(Sign, &str)> {
    let s = s.trim();
    let first = s.chars().next().ok_or(ParseError::MissingMagnitude)?;
    let (sign, rest) = match first {
        '+' => (Sign::Plus, &s[1..]),
        '-' | '−' | '▲' | '△' | '▼' | '▽' => {
            (Sign::Negative(first), &s[first.len_utf8()..])
        }
        '(' => (
            Sign::Parentheses,
            s[1..].strip_suffix(')').ok_or(ParseError::SignConflict)?,
        ),
        _ => (Sign::Implicit, s),
    };
    let rest = rest.trim();
    if rest.starts_with(['+', '-', '−', '▲', '△', '▼', '▽', '(']) {
        return Err(ParseError::SignConflict);
    }
    if rest.is_empty() {
        return Err(ParseError::MissingMagnitude);
    }
    Ok((sign, rest))
}
fn number(s: &str) -> Parse<(Rat, &str)> {
    let n = s
        .bytes()
        .take_while(|c| c.is_ascii_digit() || matches!(c, b',' | b'.'))
        .count();
    if n == 0 {
        return Err(ParseError::MissingMagnitude);
    }
    if n > 128 {
        return Err(ParseError::TooLong);
    }
    let (raw, rest) = s.split_at(n);
    // An exponent attached to the digits is numeric syntax. It must not
    // become a unit symbol and silently change the stated magnitude.
    if let Some(tail) = rest.strip_prefix(['e', 'E'])
        && tail
            .strip_prefix(['+', '-'])
            .unwrap_or(tail)
            .starts_with(|c: char| c.is_ascii_digit())
    {
        return Err(ParseError::BadNumber);
    }
    let (whole, fraction) = raw
        .split_once('.')
        .map_or((raw, None), |(a, b)| (a, Some(b)));
    if whole.is_empty()
        || fraction.is_some_and(|f| f.is_empty() || !f.bytes().all(|x| x.is_ascii_digit()))
    {
        return Err(ParseError::BadNumber);
    }
    if whole.contains(',') {
        let mut groups = whole.split(',');
        let head = groups.next().ok_or(ParseError::CommaGroup)?;
        if !(1..=3).contains(&head.len()) || groups.any(|x| x.len() != 3) {
            return Err(ParseError::CommaGroup);
        }
    }
    Ok((raw.replace(',', "").parse()?, rest.trim_start()))
}
fn unit_symbol(s: &str) -> Parse<String> {
    if s.is_empty()
        || s.len() > 128
        || s.starts_with(|c: char| c.is_numeric())
        || !s
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '$' | '€' | '₩' | '¥' | '£' | 'µ'))
    {
        return Err(ParseError::InvalidUnit);
    }
    Ok(s.to_owned())
}
fn power(exp: u8) -> Parse<Rat> {
    Ok(Rat::integer(
        10_i128.checked_pow(exp.into()).ok_or(Stop::Overflow)?,
    ))
}
fn place(c: char) -> Option<u8> {
    match c {
        '경' | '京' => Some(16),
        '조' | '兆' => Some(12),
        '억' | '億' => Some(8),
        '만' | '萬' => Some(4),
        '천' | '千' => Some(3),
        '백' | '百' => Some(2),
        '십' | '十' => Some(1),
        _ => None,
    }
}
fn scale(s: &str) -> (u8, &str) {
    if let Some(c) = s.chars().next()
        && let Some(e) = place(c)
    {
        (e, s[c.len_utf8()..].trim_start())
    } else {
        (0, s)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Term {
    pub coefficient: Rat,
    pub exponent: u8,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boundary {
    Ascent,
    RepeatedPlace,
    CoefficientGap,
    ExplicitUnit,
}
fn boundary(prev: u8, next: Term) -> Parse<Option<Boundary>> {
    Ok(match prev.cmp(&next.exponent) {
        Ordering::Less => Some(Boundary::Ascent),
        Ordering::Equal => Some(Boundary::RepeatedPlace),
        Ordering::Greater
            if next
                .coefficient
                .cmp_checked(power(prev - next.exponent)?)?
                .is_ge() =>
        {
            Some(Boundary::CoefficientGap)
        }
        _ => None,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manjin {
    pub terms: Vec<Term>,
    pub sign: Sign,
    pub value: Rat,
    pub unit: Option<String>,
    pub boundary_before: Option<Boundary>,
}
impl Manjin {
    /// Recheck the signed sum, all strict descents and gap-relative bounds.
    pub fn verify(&self) -> Parse<()> {
        if self.terms.is_empty() {
            return Err(ParseError::MissingMagnitude);
        }
        if let Some(s) = &self.unit {
            unit_symbol(s)?;
        }
        let mut sum = Rat::ZERO;
        let mut prev = None;
        for &t in &self.terms {
            t.coefficient.validate()?;
            if t.coefficient.n < 0 || !matches!(t.exponent, 0..=4 | 8 | 12 | 16) {
                return Err(ParseError::InvalidCertificate);
            }
            if let Some(p) = prev
                && let Some(reason) = boundary(p, t)?
            {
                return Err(if reason == Boundary::CoefficientGap {
                    ParseError::CoefficientGap
                } else {
                    ParseError::Order
                });
            }
            prev = Some(t.exponent);
            sum = sum.add(t.coefficient.mul(power(t.exponent)?)?)?;
        }
        if self.sign.apply(sum)? != self.value {
            return Err(ParseError::InvalidCertificate);
        }
        Ok(())
    }
}

// Look ahead only through strictly descending small places (3, 2, 1, 0).
// Without a large suffix the caller keeps the original place boundaries.
fn coefficient_group(first: Term, mut rest: &str) -> Parse<Option<(Term, &str)>> {
    let mut prev = first.exponent;
    let mut total = first.coefficient.mul(power(prev)?)?;
    loop {
        let (exponent, tail) = scale(rest);
        if exponent >= 4 {
            return Ok(Some((
                Term {
                    coefficient: total,
                    exponent,
                },
                tail,
            )));
        }
        if !rest.starts_with(|c: char| c.is_ascii_digit()) {
            return Ok(None);
        }
        let (coefficient, suffix) = number(rest)?;
        let (place, tail) = scale(suffix);
        let next = Term {
            coefficient,
            exponent: if place >= 4 { 0 } else { place },
        };
        if boundary(prev, next)?.is_some() {
            return Ok(None);
        }
        prev = next.exponent;
        total = total.add(coefficient.mul(power(prev)?)?)?;
        if prev == 0 {
            return Ok((place >= 4).then_some((
                Term {
                    coefficient: total,
                    exponent: place,
                },
                tail,
            )));
        }
        rest = tail;
    }
}

fn term(s: &str) -> Parse<(Term, &str)> {
    let (coefficient, s) = number(s)?;
    let (exponent, rest) = scale(s);
    let first = Term {
        coefficient,
        exponent,
    };
    let (term, rest) = if (1..=3).contains(&exponent) {
        coefficient_group(first, rest)?.unwrap_or((first, rest))
    } else {
        (first, rest)
    };
    if rest.starts_with(|c| place(c).is_some()) {
        return Err(ParseError::Order);
    }
    Ok((term, rest))
}

/// Parse one or more adjacent quantities. A repeated exponent, upward jump
/// or overlap starts a fresh certificate and is never silently added.
pub fn parse_manjin(input: &str) -> Parse<Vec<Manjin>> {
    let text = normalize(input)?;
    let (mut sign, mut rest) = take_sign(&text)?;
    let mut runs = Vec::new();
    let mut terms: Vec<Term> = Vec::new();
    let mut prior = None;
    let mut sum = Rat::ZERO;
    let finish = |terms, sign: Sign, sum, unit, boundary_before| -> Parse<Manjin> {
        let run = Manjin {
            terms,
            sign,
            value: sign.apply(sum)?,
            unit,
            boundary_before,
        };
        run.verify()?;
        Ok(run)
    };
    loop {
        let (next, tail) = term(rest)?;
        if let Some(t) = terms.last()
            && let Some(reason) = boundary(t.exponent, next)?
        {
            runs.push(finish(std::mem::take(&mut terms), sign, sum, None, prior)?);
            sign = Sign::Implicit;
            prior = Some(reason);
            sum = Rat::ZERO;
        }
        sum = sum.add(next.coefficient.mul(power(next.exponent)?)?)?;
        terms.push(next);
        rest = tail;
        if rest.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        let (unit, tail) = if rest.is_empty() {
            (None, "")
        } else {
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            (Some(unit_symbol(&rest[..end])?), rest[end..].trim_start())
        };
        runs.push(finish(std::mem::take(&mut terms), sign, sum, unit, prior)?);
        if tail.is_empty() {
            break;
        }
        (sign, rest) = take_sign(tail)?;
        prior = Some(Boundary::ExplicitUnit);
        sum = Rat::ZERO;
    }
    Ok(runs)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RateKind {
    RelativeRatio,
    PercentagePointDelta,
    BasisPointDelta,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RateDelta {
    RelativeRatio(Rat),
    PercentagePointDelta(Rat),
    BasisPointDelta(Rat),
}
impl RateKind {
    fn suffix(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "%" => Some(Self::RelativeRatio),
            "%p" | "pp" => Some(Self::PercentagePointDelta),
            "bp" | "bps" => Some(Self::BasisPointDelta),
            _ => None,
        }
    }
    fn tag(self, q: Rat) -> RateDelta {
        match self {
            Self::RelativeRatio => RateDelta::RelativeRatio(q),
            Self::PercentagePointDelta => RateDelta::PercentagePointDelta(q),
            Self::BasisPointDelta => RateDelta::BasisPointDelta(q),
        }
    }
    fn printed(self, q: Rat) -> Parse<RateDelta> {
        let d = if self == Self::BasisPointDelta {
            10_000
        } else {
            100
        };
        Ok(self.tag(q.div(Rat::integer(d))?))
    }
}
impl RateDelta {
    pub fn kind(self) -> RateKind {
        match self {
            Self::RelativeRatio(_) => RateKind::RelativeRatio,
            Self::PercentagePointDelta(_) => RateKind::PercentagePointDelta,
            Self::BasisPointDelta(_) => RateKind::BasisPointDelta,
        }
    }
    /// Dimensionless value in units of one, retaining the kind externally.
    pub fn value(self) -> Rat {
        match self {
            Self::RelativeRatio(q) | Self::PercentagePointDelta(q) | Self::BasisPointDelta(q) => q,
        }
    }
    pub fn checked_add(self, rhs: Self) -> Parse<Self> {
        if self.kind() != rhs.kind() {
            return Err(ParseError::RateMismatch);
        }
        Ok(self.kind().tag(self.value().add(rhs.value())?))
    }
    pub fn cmp_checked(self, rhs: Self) -> Parse<Ordering> {
        if self.kind() != rhs.kind() {
            return Err(ParseError::RateMismatch);
        }
        Ok(self.value().cmp_checked(rhs.value())?)
    }
}
pub fn parse_rate(input: &str) -> Parse<RateDelta> {
    let text = normalize(input)?;
    let (sign, s) = take_sign(&text)?;
    let (q, suffix) = number(s)?;
    RateKind::suffix(suffix)
        .ok_or(ParseError::RateMismatch)?
        .printed(sign.apply(q)?)
}

#[cfg(test)]
mod tests;
