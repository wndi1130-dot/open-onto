use super::*;
use std::collections::BTreeMap;

/// Table < {Row, Column} < Cell. Row and Column are incomparable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Scope {
    Table,
    Column,
    Row,
    Cell,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnitSpec {
    Amount {
        symbol: Option<String>,
        exponent: u8,
    },
    Rate(RateKind),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Quantity {
    Amount { value: Rat, unit: Option<String> },
    Rate(RateDelta),
}
impl Quantity {
    pub fn value(&self) -> Rat {
        match self {
            Self::Amount { value, .. } => *value,
            Self::Rate(r) => r.value(),
        }
    }
}

fn english_scale(s: &str) -> Option<u8> {
    match s.to_ascii_lowercase().as_str() {
        "thousand" | "thousands" => Some(3),
        "million" | "millions" => Some(6),
        "billion" | "billions" => Some(9),
        "trillion" | "trillions" => Some(12),
        _ => None,
    }
}
fn unit(text: &str) -> Parse<UnitSpec> {
    if let Some(kind) = RateKind::suffix(text) {
        return Ok(UnitSpec::Rate(kind));
    }
    if text.is_empty() {
        return Err(ParseError::InvalidUnit);
    }
    let mut tokens = text.split_whitespace();
    let first = tokens.next().ok_or(ParseError::InvalidUnit)?;
    if let Some(second) = tokens.next() {
        if tokens.next().is_some() {
            return Err(ParseError::InvalidUnit);
        }
        let (symbol, exponent) = match (english_scale(first), english_scale(second)) {
            (Some(e), None) => (second, e),
            (None, Some(e)) => (first, e),
            _ => return Err(ParseError::InvalidUnit),
        };
        return Ok(UnitSpec::Amount {
            symbol: Some(unit_symbol(symbol)?),
            exponent,
        });
    }
    if let Some(exponent) = english_scale(first) {
        return Ok(UnitSpec::Amount {
            symbol: None,
            exponent,
        });
    }
    let (mut exponent, mut rest) = scale(first);
    let (second, tail) = scale(rest);
    if (1..=3).contains(&exponent) && second >= 4 {
        exponent += second;
        rest = tail;
    }
    if rest.starts_with(|c| place(c).is_some()) {
        return Err(ParseError::Order);
    }
    let symbol = if rest.is_empty() {
        None
    } else {
        Some(unit_symbol(rest)?)
    };
    Ok(UnitSpec::Amount { symbol, exponent })
}

pub fn parse_unit_declaration(input: &str) -> Parse<UnitSpec> {
    let normalized = normalize(input)?;
    let text = normalized.trim();
    let text = text
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(text)
        .trim();
    let body = if let Some((prefix, body)) = text.split_once(':') {
        if prefix.trim() != "단위" && !prefix.trim().eq_ignore_ascii_case("units") {
            return Err(ParseError::InvalidUnit);
        }
        body.trim()
    } else {
        let (prefix, body) = text
            .split_once(char::is_whitespace)
            .ok_or(ParseError::InvalidUnit)?;
        if !prefix.eq_ignore_ascii_case("in") {
            return Err(ParseError::InvalidUnit);
        }
        body.trim()
    };
    unit(body)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TableScope {
    frames: BTreeMap<Scope, UnitSpec>,
}
impl TableScope {
    pub fn declare(&mut self, level: Scope, declaration: &str) -> Parse<()> {
        let spec = parse_unit_declaration(declaration)?;
        if self
            .frames
            .get(&level)
            .is_some_and(|current| *current != spec)
        {
            return Err(ParseError::ScopeConflict);
        }
        self.frames.insert(level, spec);
        Ok(())
    }
    pub fn resolve(&self) -> Parse<Option<&UnitSpec>> {
        if let Some(value) = self.frames.get(&Scope::Cell) {
            return Ok(Some(value));
        }
        match (
            self.frames.get(&Scope::Row),
            self.frames.get(&Scope::Column),
        ) {
            (Some(r), Some(c)) if r != c => Err(ParseError::ScopeConflict),
            (Some(frame), _) | (_, Some(frame)) => Ok(Some(frame)),
            _ => Ok(self.frames.get(&Scope::Table)),
        }
    }
    fn inherited_symbol(&self) -> Parse<Option<String>> {
        match self.resolve()? {
            Some(UnitSpec::Amount { symbol, .. }) => Ok(symbol.clone()),
            Some(UnitSpec::Rate(_)) => Err(ParseError::IncompatibleUnits),
            None => Ok(None),
        }
    }

    // A printed suffix can disambiguate a row/column conflict. Two different
    // dimensions declared at the cell itself have equal authority.
    fn check_cell_dimension(&self, printed: &UnitSpec) -> Parse<()> {
        let Some(cell) = self.frames.get(&Scope::Cell) else {
            return Ok(());
        };
        let compatible = match (cell, printed) {
            (UnitSpec::Rate(a), UnitSpec::Rate(b)) => a == b,
            (UnitSpec::Amount { symbol: a, .. }, UnitSpec::Amount { symbol: b, .. }) => {
                a.is_none() || b.is_none() || a == b
            }
            _ => false,
        };
        if compatible {
            Ok(())
        } else {
            Err(ParseError::ScopeConflict)
        }
    }

    /// Parse one numeric cell. Explicit suffixes replace inherited scale.
    /// A scale with no unit name may inherit a compatible dimension.
    pub fn parse_cell(&self, input: &str) -> Parse<Quantity> {
        let normalized = normalize(input)?;
        let (sign, rest) = take_sign(&normalized)?;
        let (raw, suffix) = number(rest)?;
        let q = sign.apply(raw)?;
        if suffix.starts_with(|c| place(c).is_some()) {
            let mut runs = parse_manjin(&normalized)?;
            if runs.len() != 1 {
                return Err(ParseError::AdjacentQuantities);
            }
            let run = runs.pop().ok_or(ParseError::MissingMagnitude)?;
            self.check_cell_dimension(&UnitSpec::Amount {
                symbol: run.unit.clone(),
                exponent: 0,
            })?;
            let symbol = match run.unit {
                Some(name) => Some(name),
                None => self.inherited_symbol()?,
            };
            return Ok(Quantity::Amount {
                value: run.value,
                unit: symbol,
            });
        }
        let spec = if suffix.is_empty() {
            self.resolve()?.cloned()
        } else {
            let printed = unit(suffix)?;
            self.check_cell_dimension(&printed)?;
            Some(printed)
        };
        match spec {
            None => Ok(Quantity::Amount {
                value: q,
                unit: None,
            }),
            Some(UnitSpec::Rate(kind)) => Ok(Quantity::Rate(kind.printed(q)?)),
            Some(UnitSpec::Amount { symbol, exponent }) => {
                let symbol = if symbol.is_none() && !suffix.is_empty() {
                    self.inherited_symbol()?
                } else {
                    symbol
                };
                Ok(Quantity::Amount {
                    value: q.mul(power(exponent)?)?,
                    unit: symbol,
                })
            }
        }
    }
}
pub fn parse_cell(input: &str) -> Parse<Quantity> {
    TableScope::default().parse_cell(input)
}
