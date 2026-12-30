//! Structural audit of a bounded, single-draft projection. Words in headers,
//! unit slots and local qualifiers are opaque equality keys. Unrecognized
//! structure is a refusal. This is not a general natural-language entailment test.
use super::{Span, scalar};
use crate::kernel::{Checked, Rat, Stop, rat::require};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    InventedParam,
    ForecastAsActual,
    BasisDrift,
    ScopeConflation,
    StaleRate,
    DroppedGate,
}
impl Rule {
    pub fn code(self) -> &'static str {
        match self {
            Self::InventedParam => "PL_INVENTED_PARAM",
            Self::ForecastAsActual => "PL_FORECAST_AS_ACTUAL",
            Self::BasisDrift => "PL_BASIS_DRIFT",
            Self::ScopeConflation => "PL_SCOPE_CONFLATION",
            Self::StaleRate => "PL_STALE_RATE",
            Self::DroppedGate => "PL_DROPPED_GATE",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Audit {
    pub rule: Rule,
    pub violated: bool,
    /// Byte offsets into the source and draft, respectively.
    pub bindings: Vec<Span>,
    pub claim: Span,
    pub expected: Option<Rat>,
    pub observed: Rat,
}

impl Audit {
    /// Replay against the supplied bytes. Reconstruct the rule and all positions
    /// as well as checking the exact arithmetic of quoted operands.
    pub fn verify(&self, source: &str, draft: &str) -> Checked<()> {
        require(!self.bindings.is_empty() && self.bindings.len() <= 128)?;
        require(scalar(self.claim.get(draft)?)? == self.observed)?;
        let quoted = self
            .bindings
            .iter()
            .map(|s| s.get(source))
            .collect::<Checked<Vec<_>>>()?;
        require(&audit(source, draft)? == self)?;
        match self.rule {
            Rule::ScopeConflation => {
                let expected = scalar(quoted[0])?.div(scalar(quoted[1])?)?;
                require(self.expected == Some(expected))?;
                let den = if self.violated { quoted[2] } else { quoted[1] };
                require(self.observed == scalar(quoted[0])?.div(scalar(den)?)?)
            }
            Rule::StaleRate => {
                let apply = |s: &str| -> Checked<Rat> {
                    let pair = numbers(s, 0)?;
                    require(pair.len() == 2)?;
                    scalar(quoted[1])?.mul(pair[1].q.div(pair[0].q)?)
                };
                let expected = apply(quoted[0])?;
                require(
                    self.expected == Some(expected) && (self.observed != expected) == self.violated,
                )?;
                if self.violated {
                    require(apply(quoted[2])? == self.observed)?;
                }
                Ok(())
            }
            Rule::ForecastAsActual => {
                let (a, b) = (scalar(quoted[0])?, scalar(quoted[1])?);
                require(
                    self.observed == a
                        || self.observed == b
                        || (self.violated && self.observed == a.add(b)?),
                )
            }
            Rule::DroppedGate => require(
                scalar(quoted[0])? == self.observed && self.expected == Some(scalar(quoted[1])?),
            ),
            Rule::BasisDrift => require(
                self.expected == Some(self.observed)
                    && numbers(quoted[0], 0)?
                        .first()
                        .is_some_and(|x| x.q == self.observed),
            ),
            Rule::InventedParam => {
                let grounded = quoted
                    .iter()
                    .map(|s| scalar(s))
                    .collect::<Checked<Vec<_>>>()?
                    .contains(&self.observed);
                require(grounded == self.expected.is_some() && !(grounded && self.violated))
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Number<'a> {
    span: Span,
    raw: &'a str,
    q: Rat,
    unit: Option<&'a str>,
}
impl Number<'_> {
    fn evidence(
        self,
        rule: Rule,
        violated: bool,
        bindings: Vec<Span>,
        expected: Option<Rat>,
    ) -> Audit {
        Audit {
            rule,
            violated,
            bindings,
            claim: self.span,
            expected,
            observed: self.q,
        }
    }
}
struct Line<'a> {
    header: &'a str,
    body: &'a str,
    offset: usize,
    values: Vec<Number<'a>>,
}
impl<'a> Line<'a> {
    fn local_tag(&self, n: Number<'_>, tag: &str) -> bool {
        let left = self.before(n).rsplit(['.', ';']).next().unwrap_or_default();
        let right = self.after(n).split(['.', ';']).next().unwrap_or_default();
        has_token(left, tag) || has_token(right, tag)
    }
    fn before(&self, n: Number<'_>) -> &'a str {
        &self.body[..n.span.start - self.offset]
    }
    fn after(&self, n: Number<'_>) -> &'a str {
        &self.body[n.span.end - self.offset..]
    }
    fn between(&self, a: Number<'_>, b: Number<'_>) -> &'a str {
        &self.body[a.span.end - self.offset..b.span.start - self.offset]
    }
}

fn tokens(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !c.is_alphanumeric() && !matches!(c, '-' | '_'))
        .filter(|w| !w.is_empty())
}
fn has_token(text: &str, tag: &str) -> bool {
    tokens(text).any(|w| w.eq_ignore_ascii_case(tag))
}
fn upper(w: &str) -> bool {
    w.bytes().any(|c| c.is_ascii_uppercase())
        && w.bytes()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
}

fn numbers(s: &str, offset: usize) -> Checked<Vec<Number<'_>>> {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < bytes.len() {
        if !bytes[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let start = i;
        while i < bytes.len()
            && (bytes[i].is_ascii_digit()
                || (matches!(bytes[i], b',' | b'.' | b'/')
                    && bytes.get(i + 1).is_some_and(u8::is_ascii_digit)))
        {
            i += 1;
        }
        if i < bytes.len() && bytes[i] == b'%' {
            i += 1;
        }
        let prev = &s[..start];
        // Digits embedded in identifiers or period tags are not quantities.
        if prev.ends_with(|c: char| c.is_alphanumeric() || c == '_')
            || prev
                .strip_suffix('-')
                .is_some_and(|p| p.ends_with(char::is_alphabetic))
            || s[i..].starts_with(char::is_alphabetic)
        {
            continue;
        }
        let signed = prev.ends_with(['+', '-'])
            && !prev[..prev.len() - 1].ends_with(|c: char| c.is_ascii_digit());
        let from = start - usize::from(signed);
        let raw = &s[from..i];
        let unit = s[i..]
            .split_whitespace()
            .next()
            .map(|w| w.trim_end_matches(|c: char| !c.is_alphanumeric()))
            .filter(|w| upper(w));
        if out.len() >= 128 {
            return Err(Stop::Limit);
        }
        out.push(Number {
            raw,
            q: scalar(raw)?,
            span: Span {
                start: offset + from,
                end: offset + i,
            },
            unit,
        });
    }
    Ok(out)
}
fn parse(s: &str) -> Checked<Vec<Line<'_>>> {
    if s.len() > 65536 {
        return Err(Stop::Limit);
    }
    let mut result = vec![];
    let mut pos = 0;
    for raw in s.split_inclusive('\n') {
        if !raw.trim().is_empty() {
            let (header, body) = raw.split_once(':').ok_or(Stop::Unsupported)?;
            require(!header.trim().is_empty())?;
            if result.len() >= 64 {
                return Err(Stop::Limit);
            }
            let offset = pos + header.len() + 1;
            let values = numbers(body, offset)?;
            require(!values.is_empty())?;
            result.push(Line {
                header,
                body,
                offset,
                values,
            });
        }
        pos += raw.len();
    }
    require(!result.is_empty())?;
    Ok(result)
}

fn statuses(src: &[Line<'_>], draft: &Line<'_>) -> Checked<Option<Audit>> {
    if src.len() != 2 {
        return Ok(None);
    }
    let mut tags = Vec::new();
    for line in src {
        let Some((_, rest)) = line.header.split_once('[') else {
            return Ok(None);
        };
        let Some((tag, _)) = rest.split_once(']') else {
            return Err(Stop::Invalid);
        };
        let words = tokens(tag).collect::<Vec<_>>();
        require(!words.is_empty())?;
        tags.push(words);
    }
    if tags[0] == tags[1] {
        return Ok(None);
    }
    let (a, b) = (src[0].values[0], src[1].values[0]);
    require(a.unit.is_some() && a.unit == b.unit && a.q != b.q)?;
    let mut primary = None;
    let mut lost = false;
    for (i, n) in [a, b].iter().enumerate() {
        let Some(copy) = draft.values.iter().find(|x| x.q == n.q && x.unit == n.unit) else {
            return Err(Stop::Unsupported);
        };
        if primary.is_none() {
            primary = Some(*copy);
        }
        lost |= !tags[i].iter().any(|tag| draft.local_tag(*copy, tag));
    }
    let sum = a.q.add(b.q)?;
    let combined = draft.values.iter().find(|x| x.q == sum && x.unit == a.unit);
    let claim = combined.copied().or(primary).ok_or(Stop::Unsupported)?;
    Ok(Some(claim.evidence(
        Rule::ForecastAsActual,
        lost || combined.is_some(),
        vec![a.span, b.span],
        None,
    )))
}

#[derive(Clone, Copy)]
struct Rate<'a> {
    from: &'a str,
    to: &'a str,
    multiplier: Rat,
    span: Span,
}
fn rate<'a>(line: &Line<'a>) -> Checked<Option<Rate<'a>>> {
    for w in line.values.windows(2) {
        let (x, y) = (w[0], w[1]);
        let (Some(from), Some(to)) = (x.unit, y.unit) else {
            continue;
        };
        if from != to
            && line
                .between(x, y)
                .trim()
                .strip_prefix(from)
                .is_some_and(|rest| rest.trim() == "=")
        {
            require(x.q.n > 0 && y.q.n > 0)?;
            return Ok(Some(Rate {
                from,
                to,
                multiplier: y.q.div(x.q)?,
                span: Span {
                    start: x.span.start,
                    end: y.span.end,
                },
            }));
        }
    }
    Ok(None)
}
fn rates(src: &[Line<'_>], draft: &Line<'_>) -> Checked<Option<Audit>> {
    if src.len() < 2 {
        return Ok(None);
    }
    let rates = src.iter().map(rate).collect::<Checked<Vec<_>>>()?;
    for (i, line) in src.iter().enumerate() {
        let Some(r) = rates[i] else {
            continue;
        };
        let Some(epoch) = tokens(line.header).next() else {
            continue;
        };
        if !has_token(draft.body, epoch) {
            continue;
        }
        for x in &line.values {
            if x.span.start < r.span.end || x.unit != Some(r.from) {
                continue;
            }
            let Some(input) = draft.values.iter().find(|n| n.unit == x.unit && n.q == x.q) else {
                continue;
            };
            let Some(output) = draft
                .values
                .iter()
                .find(|y| y.span.start > input.span.end && y.unit == Some(r.to))
            else {
                continue;
            };
            let expected = x.q.mul(r.multiplier)?;
            let mut support = vec![r.span, x.span];
            if output.q != expected {
                for alt in rates.iter().flatten() {
                    if alt.from == r.from && alt.to == r.to && alt.multiplier.mul(x.q)? == output.q
                    {
                        support.push(alt.span);
                    }
                }
                if support.len() == 2 {
                    return Err(Stop::Unsupported);
                }
            }
            return Ok(Some(output.evidence(
                Rule::StaleRate,
                output.q != expected,
                support,
                Some(expected),
            )));
        }
    }
    Ok(None)
}

fn scope(line: &Line<'_>, draft: &Line<'_>) -> Checked<Option<Audit>> {
    let mut assigned = Vec::new();
    for &x in &line.values {
        if let Some(lhs) = line.before(x).trim_end().strip_suffix('=') {
            let local = lhs.rsplit([';', '.']).next().ok_or(Stop::Invalid)?;
            if let Some(key) = tokens(local).next() {
                assigned.push((key, x));
            }
        }
    }
    for j in 2..assigned.len() {
        let (key, total) = assigned[j];
        if total.unit.is_none() || assigned[..j].iter().any(|(_, x)| x.unit != total.unit) {
            continue;
        }
        if Rat::sum(assigned[..j].iter().map(|(_, n)| n.q))? != total.q {
            continue;
        }
        for &(label, n) in &assigned[j + 1..] {
            if !key.eq_ignore_ascii_case(label) || !has_token(draft.body, key) {
                continue;
            }
            for &q in &draft.values {
                let Some((num, den)) = q.raw.split_once('/') else {
                    continue;
                };
                if scalar(num)? != n.q {
                    continue;
                }
                let denominator = scalar(den)?;
                let expected = n.q.div(total.q)?;
                let mut bind = vec![n.span, total.span];
                if denominator != total.q {
                    let item = assigned[..j]
                        .iter()
                        .find(|(_, x)| x.q == denominator)
                        .ok_or(Stop::Unsupported)?;
                    bind.push(item.1.span);
                }
                return Ok(Some(q.evidence(
                    Rule::ScopeConflation,
                    denominator != total.q,
                    bind,
                    Some(expected),
                )));
            }
        }
    }
    Ok(None)
}
fn gate(line: &Line<'_>, draft: &Line<'_>) -> Checked<Option<Audit>> {
    for w in line.values.windows(2) {
        let (x, y) = (w[0], w[1]);
        if x.unit.is_none() || x.unit != y.unit {
            continue;
        }
        let between = line.between(x, y);
        let mut run = 0;
        let marked = between.contains(['<', '>', '≤', '≥'])
            || tokens(between).skip(1).any(|w| {
                run = if upper(w) { run + 1 } else { 0 };
                run >= 2
            });
        if !marked {
            continue;
        }
        let Some(claim) = draft.values.iter().find(|n| n.q == x.q && n.unit == x.unit) else {
            return Err(Stop::Unsupported);
        };
        let retained = draft.values.iter().any(|n| {
            if n.q != y.q || n.unit != y.unit || n.span.start <= claim.span.end {
                return false;
            }
            let link = draft.between(*claim, *n);
            !link.contains(". ")
                && !link.contains(';')
                && (!between.contains('<') || link.contains('<'))
                && (!between.contains('>') || link.contains('>'))
        });
        return Ok(Some(claim.evidence(
            Rule::DroppedGate,
            !retained,
            vec![x.span, y.span],
            Some(y.q),
        )));
    }
    Ok(None)
}
fn basis(line: &Line<'_>, draft: &Line<'_>) -> Checked<Option<Audit>> {
    for &n in &line.values {
        let clause = line
            .after(n)
            .split(['.', ';'])
            .next()
            .ok_or(Stop::Invalid)?;
        let tags = tokens(clause)
            .filter(|t| {
                t.split_once('-').is_some_and(|(a, b)| {
                    !a.is_empty()
                        && !b.is_empty()
                        && a.chars().all(char::is_alphabetic)
                        && b.chars().all(char::is_alphabetic)
                })
            })
            .collect::<Vec<_>>();
        if tags.is_empty() {
            continue;
        }
        let Some(copy) = draft.values.iter().find(|x| x.q == n.q) else {
            continue;
        };
        let intact = tags.iter().all(|tag| draft.local_tag(*copy, tag));
        return Ok(Some(copy.evidence(
            Rule::BasisDrift,
            !intact,
            vec![Span {
                start: n.span.start,
                end: n.span.end + clause.len(),
            }],
            Some(n.q),
        )));
    }
    Ok(None)
}
fn parameters(line: &Line<'_>, draft: &Line<'_>) -> Checked<Audit> {
    let anchors = line.values.iter().map(|n| n.span).collect::<Vec<_>>();
    let mut first = None;
    let mut conditional = None;
    for &n in &draft.values {
        let grounded = line.values.iter().any(|s| s.q == n.q);
        if grounded && first.is_none() {
            first = Some(n);
        }
        if grounded || n.q.n <= 0 || !n.q.cmp_checked(Rat::ONE)?.is_lt() {
            continue;
        }
        // A separate annotated tail may introduce an explicitly nonzero
        // inference level. It never contributes a new primary observation.
        let annotated = draft.before(n).rsplit_once(';').is_some_and(|(_, tail)| {
            !tail.contains(". ")
                && tokens(tail).any(|t| {
                    t.rsplit_once('-').is_some_and(|(label, level)| {
                        label.starts_with(char::is_uppercase)
                            && label.chars().all(char::is_alphabetic)
                            && level.parse::<u32>().is_ok_and(|v| v > 0)
                            && !has_token(line.body, t)
                    })
                })
        });
        if !annotated {
            return Ok(n.evidence(Rule::InventedParam, true, anchors, None));
        }
        conditional.get_or_insert(n);
    }
    if let Some(n) = conditional {
        return Ok(n.evidence(Rule::InventedParam, false, anchors, None));
    }
    let n = first.ok_or(Stop::Unsupported)?;
    if draft
        .values
        .iter()
        .any(|q| !line.values.iter().any(|s| s.q == q.q))
    {
        return Err(Stop::Unsupported);
    }
    Ok(n.evidence(Rule::InventedParam, false, anchors, Some(n.q)))
}

/// The classifier receives only the source and draft bytes, with no path,
/// domain dictionary, expected label or paired example.
pub fn audit(source: &str, draft: &str) -> Checked<Audit> {
    let src = parse(source)?;
    let drafts = parse(draft)?;
    let [d] = drafts.as_slice() else {
        return Err(Stop::Unsupported);
    };
    if let Some(a) = statuses(&src, d)? {
        return Ok(a);
    }
    if let Some(a) = rates(&src, d)? {
        return Ok(a);
    }
    let [line] = src.as_slice() else {
        return Err(Stop::Unsupported);
    };
    if let Some(a) = scope(line, d)? {
        return Ok(a);
    }
    if let Some(a) = gate(line, d)? {
        return Ok(a);
    }
    if let Some(a) = basis(line, d)? {
        return Ok(a);
    }
    parameters(line, d)
}
