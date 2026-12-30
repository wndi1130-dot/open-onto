use super::*;

/// A quote converts one unit of base into rate units of quote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FxQuote {
    pub base: String,
    pub quote: String,
    pub rate: Rat,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlashConvention {
    /// An amount per unit, e.g. 12 B/A means 1 A = 12 B.
    UnitsPerBase,
    /// A quoted pair, e.g. A/B at 12 means 1 A = 12 B.
    BaseThenQuote,
}
impl FxQuote {
    fn new(base: String, quote: String, rate: Rat) -> Parse<Self> {
        rate.validate()?;
        if base == quote || rate.n <= 0 {
            return Err(ParseError::IncompatibleUnits);
        }
        Ok(Self { base, quote, rate })
    }
    pub fn slash(pair: &str, rate: Rat, format: SlashConvention) -> Parse<Self> {
        let normalized = normalize(pair)?;
        let (l, r) = normalized.split_once('/').ok_or(ParseError::AmbiguousFx)?;
        let (l, r) = (unit_symbol(l.trim())?, unit_symbol(r.trim())?);
        match format {
            SlashConvention::UnitsPerBase => Self::new(r, l, rate),
            SlashConvention::BaseThenQuote => Self::new(l, r, rate),
        }
    }

    /// Resolve a bare slash using an independent, explicit equality. A rate
    /// of one cannot identify an orientation and therefore remains ambiguous.
    pub fn disambiguate(pair: &str, rate: Rat, anchor: &Self) -> Parse<Self> {
        let mut chosen = None;
        for convention in [
            SlashConvention::UnitsPerBase,
            SlashConvention::BaseThenQuote,
        ] {
            let candidate = Self::slash(pair, rate, convention)?;
            if anchor.convert(&candidate.base, &candidate.quote, Rat::ONE)? == rate
                && chosen.replace(candidate).is_some()
            {
                return Err(ParseError::AmbiguousFx);
            }
        }
        chosen.ok_or(ParseError::IncompatibleUnits)
    }

    pub fn convert(&self, from: &str, to: &str, amount: Rat) -> Parse<Rat> {
        self.rate.validate()?;
        if self.rate.n <= 0 || self.base == self.quote {
            return Err(ParseError::IncompatibleUnits);
        }
        if from == self.base && to == self.quote {
            Ok(amount.mul(self.rate)?)
        } else if from == self.quote && to == self.base {
            Ok(amount.div(self.rate)?)
        } else {
            Err(ParseError::IncompatibleUnits)
        }
    }
}

fn side(s: &str) -> Parse<(Rat, String)> {
    match parse_cell(s)? {
        Quantity::Amount {
            value,
            unit: Some(name),
        } if value.n > 0 => Ok((value, name)),
        _ => Err(ParseError::IncompatibleUnits),
    }
}
/// Accept explicit conversions and suffix dimensions. A bare pair or a
/// prefix pair with an unspecified market convention is not a unit equation.
pub fn parse_fx(input: &str) -> Parse<FxQuote> {
    let normalized = normalize(input)?;
    let s = normalized.trim();
    if let Some((left, right)) = s.split_once('=') {
        if left.contains('/') || right.contains('/') {
            return Err(ParseError::AmbiguousFx);
        }
        let (x, base) = side(left)?;
        let (y, quote) = side(right)?;
        FxQuote::new(base, quote, y.div(x)?)
    } else {
        if !s.starts_with(|c: char| c.is_ascii_digit()) {
            return Err(ParseError::AmbiguousFx);
        }
        let (rate, pair) = number(s)?;
        FxQuote::slash(pair, rate, SlashConvention::UnitsPerBase)
    }
}

/// One-hop conversion only. Period and kind keys are opaque and must match
/// exactly. Competing quotes never silently select a rate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TaggedQuote {
    pub period: u32,
    pub kind: u32,
    pub fx: FxQuote,
}
pub fn convert_at(
    quotes: &[TaggedQuote],
    period: u32,
    kind: u32,
    from: &str,
    to: &str,
    amount: Rat,
) -> Parse<Rat> {
    let mut answer = None;
    for q in quotes {
        if (q.period, q.kind) != (period, kind) {
            continue;
        }
        if !(q.fx.base == from && q.fx.quote == to || q.fx.base == to && q.fx.quote == from) {
            continue;
        }
        let rate = q.fx.convert(from, to, Rat::ONE)?;
        if answer.replace(rate).is_some_and(|r| r != rate) {
            return Err(ParseError::AmbiguousFx);
        }
    }
    Ok(amount.mul(answer.ok_or(ParseError::AmbiguousFx)?)?)
}
