//! Offline conditional proposals, exact quotation bindings, and provenance.
//! Only an explicitly opened GoldenStore provides filesystem operations.
//! The observation projection has no reference to the proposal library.
use crate::kernel::{Checked, Rat, Stop, rat::require};

mod audit;
mod history;
mod library;
mod summary;
pub use audit::*;
pub use history::*;
pub use library::*;
pub use summary::*;

pub type Id = u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub origin: u32,
    pub revision: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}
impl Span {
    pub fn get(self, text: &str) -> Checked<&str> {
        require(self.start < self.end)?;
        text.get(self.start..self.end).ok_or(Stop::Invalid)
    }
    pub fn verbatim(self, text: &str, claim: &str) -> Checked<()> {
        require(self.get(text)?.as_bytes() == claim.as_bytes())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    pub version: Version,
    pub span: Span,
    pub quote: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fact {
    pub value: Rat,
    pub definition: u32,
    pub dimension: u32,
    pub orientation: i8,
    pub period: [i64; 2],
    pub entity: u32,
    pub reality: u32,
    pub guard: u32,
}
impl Fact {
    fn validate(&self) -> Checked<()> {
        self.value.validate()?;
        require(self.orientation.unsigned_abs() == 1 && self.period[0] <= self.period[1])
    }
}

/// Parse one complete exact scalar, with optional grouped thousands or %.
/// Reject partial tokens, arbitrary grouping, and hidden rounding.
fn scalar(raw: &str) -> Checked<Rat> {
    if raw.len() > 128 {
        return Err(Stop::Limit);
    }
    let (part, percent) = raw.strip_suffix('%').map_or((raw, false), |x| (x, true));
    if part.contains(',') {
        let unsigned = part.strip_prefix(['-', '+']).unwrap_or(part);
        let (int, frac) = unsigned.split_once('.').unwrap_or((unsigned, ""));
        let mut groups = int.split(',');
        let first = groups.next().ok_or(Stop::Invalid)?;
        require(
            !first.is_empty()
                && first.len() <= 3
                && first.bytes().all(|c| c.is_ascii_digit())
                && groups.all(|g| g.len() == 3 && g.bytes().all(|c| c.is_ascii_digit()))
                && !frac.contains(','),
        )?;
    }
    let q = part.replace(',', "").parse::<Rat>()?;
    if percent {
        q.div(Rat::integer(100))
    } else {
        Ok(q)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub id: Id,
    pub binding: Binding,
    pub bytes: String,
    pub fact: Fact,
    pub weight: Rat,
}
impl Source {
    /// The source authority supplies the normalized coordinates. A binding
    /// must also name the exact complete occurrence in that version's bytes.
    pub fn validate(&self) -> Checked<()> {
        self.fact.validate()?;
        require(self.weight.n > 0 && !self.weight.cmp_checked(Rat::ONE)?.is_gt())?;
        let Binding { span, quote, .. } = &self.binding;
        span.verbatim(&self.bytes, quote)?;
        let prefix = &self.bytes[..span.start];
        let suffix = &self.bytes[span.end..];
        let attached = |s: char| s.is_alphanumeric() || matches!(s, '/' | '%' | '_');
        require(!prefix.ends_with(attached) && !suffix.starts_with(attached))?;
        require(!prefix.ends_with(['+', '-', '−', '±', '＋', '－', '.', ',']))?;
        if suffix.starts_with(['.', ',']) {
            require(!suffix[1..].starts_with(|c: char| c.is_ascii_digit()))?;
        }
        require(scalar(quote)? == self.fact.value)
    }
}

#[cfg(test)]
mod tests;
