//! SI dimensional analysis and closed Moore intervals. No implicit exchange rates.
use std::collections::BTreeMap;

#[derive(Debug, Default, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
pub struct Dim {
    pub si: [i8; 7],
    pub custom: BTreeMap<String, i8>,
}
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Unit {
    pub scale: f64,
    pub dim: Dim,
    pub approx: bool,
}
#[derive(Debug, Copy, Clone, PartialEq, serde::Serialize)]
pub struct Interval {
    pub lo: f64,
    pub hi: f64,
}
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Quantity {
    pub v: Interval,
    pub unit: Unit,
}
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum UnitError {
    #[error("unit mismatch")]
    UnitMismatch,
    #[error("division by a zero-containing interval")]
    DivByZeroInterval,
    #[error("not finite or reversed bounds")]
    NotFinite,
    #[error("invalid unit or expression: {0}")]
    Parse(String),
    #[error("undefined variable {0}")]
    UnknownVar(String),
}

impl Interval {
    pub fn new(lo: f64, hi: f64) -> Result<Self, UnitError> {
        if !lo.is_finite() || !hi.is_finite() || lo > hi {
            Err(UnitError::NotFinite)
        } else {
            Ok(Self { lo, hi })
        }
    }
    pub fn plus(self, r: Self) -> Result<Self, UnitError> {
        Self::new(self.lo + r.lo, self.hi + r.hi)
    }
    pub fn minus(self, r: Self) -> Result<Self, UnitError> {
        Self::new(self.lo - r.hi, self.hi - r.lo)
    }
    pub fn times(self, r: Self) -> Result<Self, UnitError> {
        let p = [
            self.lo * r.lo,
            self.lo * r.hi,
            self.hi * r.lo,
            self.hi * r.hi,
        ];
        Self::new(
            p.into_iter().fold(f64::INFINITY, f64::min),
            p.into_iter().fold(f64::NEG_INFINITY, f64::max),
        )
    }
    pub fn divided_by(self, r: Self) -> Result<Self, UnitError> {
        if r.lo <= 0. && r.hi >= 0. {
            return Err(UnitError::DivByZeroInterval);
        }
        self.times(Self::new(1. / r.hi, 1. / r.lo)?)
    }
}

impl Unit {
    fn combine(&mut self, r: &Unit, power: i8) -> Result<(), UnitError> {
        let exponent = |a: i8, b: i8| {
            i8::try_from(i16::from(a) + i16::from(b) * i16::from(power))
                .map_err(|_| UnitError::NotFinite)
        };
        for (a, b) in self.dim.si.iter_mut().zip(r.dim.si) {
            *a = exponent(*a, b)?
        }
        for (k, b) in &r.dim.custom {
            let x = self.dim.custom.entry(k.clone()).or_default();
            *x = exponent(*x, *b)?;
        }
        self.dim.custom.retain(|_, v| *v != 0);
        self.approx |= r.approx;
        self.scale *= r.scale.powi(power.into());
        if self.scale <= 0. || !self.scale.is_finite() {
            return Err(UnitError::NotFinite);
        }
        Ok(())
    }
}

fn atom(name: &str) -> Unit {
    let mut dim = Dim::default();
    let mut approx = false;
    let (scale, si) = match name {
        "" | "1" => (1., [0; 7]),
        "%" | "percent" | "퍼센트" | "프로" => (0.01, [0; 7]),
        "bps" | "bp" => (1e-4, [0; 7]),
        "%p" | "pp" | "퍼센트포인트" => {
            dim.custom.insert("pp".into(), 1);
            (1., [0; 7])
        }
        "만" => (1e4, [0; 7]),
        "억" => (1e8, [0; 7]),
        "조" => (1e12, [0; 7]),
        "m" => (1., [1, 0, 0, 0, 0, 0, 0]),
        "kg" => (1., [0, 1, 0, 0, 0, 0, 0]),
        "t" | "tonne" | "tonnes" => (1000., [0, 1, 0, 0, 0, 0, 0]),
        "g" => (0.001, [0, 1, 0, 0, 0, 0, 0]),
        "s" | "sec" | "secs" | "second" | "seconds" | "초" => (1., [0, 0, 1, 0, 0, 0, 0]),
        "min" | "mins" | "minute" | "minutes" | "분" => (60., [0, 0, 1, 0, 0, 0, 0]),
        "h" | "hr" | "hrs" | "hour" | "hours" | "시간" => (3600., [0, 0, 1, 0, 0, 0, 0]),
        "d" | "day" | "days" | "일" => (86400., [0, 0, 1, 0, 0, 0, 0]),
        "week" | "weeks" | "wk" | "wks" | "주" => (604800., [0, 0, 1, 0, 0, 0, 0]),
        "month" | "months" | "월" => {
            approx = true;
            (2629800., [0, 0, 1, 0, 0, 0, 0])
        }
        "year" | "years" | "yr" | "년" => {
            approx = true;
            (31557600., [0, 0, 1, 0, 0, 0, 0])
        }
        "A" => (1., [0, 0, 0, 1, 0, 0, 0]),
        "K" => (1., [0, 0, 0, 0, 1, 0, 0]),
        "mol" => (1., [0, 0, 0, 0, 0, 1, 0]),
        "cd" => (1., [0, 0, 0, 0, 0, 0, 1]),
        "Hz" => (1., [0, 0, -1, 0, 0, 0, 0]),
        "N" => (1., [1, 1, -2, 0, 0, 0, 0]),
        "Pa" => (1., [-1, 1, -2, 0, 0, 0, 0]),
        "J" => (1., [2, 1, -2, 0, 0, 0, 0]),
        "Wh" => (3600., [2, 1, -2, 0, 0, 0, 0]),
        "W" => (1., [2, 1, -3, 0, 0, 0, 0]),
        "L" | "l" => (0.001, [3, 0, 0, 0, 0, 0, 0]),
        "V" => (1., [2, 1, -3, -1, 0, 0, 0]),
        x => {
            for (prefix, scale) in [
                ("T", 1e12),
                ("G", 1e9),
                ("M", 1e6),
                ("k", 1e3),
                ("c", 1e-2),
                ("m", 1e-3),
                ("u", 1e-6),
                ("µ", 1e-6),
                ("n", 1e-9),
            ] {
                if let Some(base) = x.strip_prefix(prefix)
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
                    let mut u = atom(base);
                    u.scale *= scale;
                    return u;
                }
            }
            let key = match x {
                "원" | "₩" => "KRW",
                "$" | "달러" => "USD",
                "€" | "유로" => "EUR",
                "¥" | "엔" => "JPY",
                "위안" => "CNY",
                // A scale with its own zero: never convertible to kelvin by a factor.
                "C" | "℃" => "°C",
                _ => x,
            };
            dim.custom.insert(key.into(), 1);
            (1., [0; 7])
        }
    };
    dim.si = si;
    Unit { scale, dim, approx }
}

/// Collect the evidence for interpreting an ambiguous upper-case mass symbol.
/// A conflicting convention in the same context vetoes inference from kilograms.
#[derive(Default, Debug, Clone, Copy)]
pub struct MassContext {
    metric: bool,
    kilograms: bool,
    conflicting: bool,
}

impl MassContext {
    pub fn observe(&mut self, text: &str) {
        let mut metric = false;
        for word in text
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| !s.is_empty())
        {
            let low = word.to_ascii_lowercase();
            self.metric |= metric && matches!(low.as_str(), "ton" | "tons" | "tonne" | "tonnes");
            self.kilograms |= word == "kg"
                || word
                    .strip_suffix("kg")
                    .is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()));
            self.conflicting |=
                low.starts_with("mtco2") || low.starts_with("mtco₂") || low.starts_with("megaton");
            metric = low == "metric";
        }
    }

    pub(crate) fn resolve_in<'a>(&self, vault: &Self, raw: &'a str) -> &'a str {
        if raw == "MT" && (self.metric || (!self.conflicting && vault.resolve(raw) == "t")) {
            "t"
        } else {
            raw
        }
    }

    pub fn resolve<'a>(&self, raw: &'a str) -> &'a str {
        if raw == "MT" && (self.metric || self.kilograms && !self.conflicting) {
            "t"
        } else {
            raw
        }
    }
}

pub fn parse_unit(raw: &str) -> Result<Unit, UnitError> {
    let s = raw.trim();
    let mut result = atom("1");
    if s.is_empty() {
        return Ok(result);
    }
    let mut sign = 1i8;
    for term in s.split_inclusive(['*', '/', '·']) {
        let op = term.chars().last().filter(|c| matches!(c, '*' | '/' | '·'));
        let token = term.trim_end_matches(['*', '/', '·']).trim();
        let (name, power) = if let Some((v, p)) = token.split_once('^') {
            (
                v.trim(),
                p.trim()
                    .parse::<i8>()
                    .map_err(|_| UnitError::Parse(token.into()))?,
            )
        } else {
            (token, 1)
        };
        if name.is_empty()
            || name
                .chars()
                .any(|c| c.is_whitespace() || matches!(c, '(' | ')' | '+' | '-' | '^'))
        {
            return Err(UnitError::Parse(s.into()));
        }
        result.combine(
            &atom(name),
            power.checked_mul(sign).ok_or(UnitError::NotFinite)?,
        )?;
        sign = if op == Some('/') { -1 } else { 1 };
    }
    if s.ends_with(['*', '/', '·']) {
        return Err(UnitError::Parse(s.into()));
    }
    Ok(result)
}

pub fn convert(v: Interval, from: &Unit, to: &Unit) -> Result<Interval, UnitError> {
    if from.dim != to.dim {
        return Err(UnitError::UnitMismatch);
    }
    let f = from.scale / to.scale;
    Interval::new(v.lo * f, v.hi * f)
}

pub fn basis_warning(a: Option<&str>, b: Option<&str>) -> Option<&'static str> {
    match (a, b) {
        (Some(a), Some(b)) if !a.trim().eq_ignore_ascii_case(b.trim()) => Some("BASIS_MISMATCH"),
        _ => None,
    }
}

impl Quantity {
    pub fn calculate(&self, op: char, r: &Self) -> Result<Self, UnitError> {
        let mut unit = self.unit.clone();
        let v = match op {
            '+' | '-' => {
                let rhs = convert(r.v, &r.unit, &unit)?;
                unit.approx |= r.unit.approx;
                if op == '+' {
                    self.v.plus(rhs)?
                } else {
                    self.v.minus(rhs)?
                }
            }
            '*' => {
                unit.combine(&r.unit, 1)?;
                self.v.times(r.v)?
            }
            '/' => {
                unit.combine(&r.unit, -1)?;
                self.v.divided_by(r.v)?
            }
            _ => return Err(UnitError::Parse(op.to_string())),
        };
        Ok(Quantity { v, unit })
    }
}

/// Currency multiplier tail parsed only when an explicit currency symbol or word is present (H3).
#[derive(Debug, Clone, PartialEq)]
pub struct MoneyTail<'a> {
    pub multiplier: f64,
    pub currency: &'a str,
    pub per: Option<&'a str>,
    pub used: usize,
}

fn prefix_currency_code(ch: char) -> Option<&'static str> {
    match ch {
        '$' => Some("USD"),
        '€' => Some("EUR"),
        '₩' => Some("KRW"),
        '¥' => Some("JPY"),
        '£' => Some("GBP"),
        _ => None,
    }
}

pub(crate) fn currency_shape(word: &str) -> bool {
    word.len() == 3
        && word.bytes().all(|b| b.is_ascii_uppercase())
        && atom(word).dim.custom.contains_key(word)
}

pub(crate) fn iso_currency(word: &str) -> bool {
    currency_shape(word) && known_currency(word).is_some()
}

fn currency_word_code(word: &str) -> Option<&str> {
    if currency_shape(word) {
        Some(word)
    } else {
        known_currency(word)
    }
}

fn known_currency(word: &str) -> Option<&'static str> {
    match word {
        "원" | "KRW" | "₩" => Some("KRW"),
        "달러" | "USD" | "$" => Some("USD"),
        "유로" | "EUR" | "€" => Some("EUR"),
        "엔" | "JPY" | "¥" => Some("JPY"),
        "위안" | "CNY" => Some("CNY"),
        "GBP" | "£" => Some("GBP"),
        "CAD" => Some("CAD"),
        "AUD" => Some("AUD"),
        "INR" => Some("INR"),
        "CHF" => Some("CHF"),
        "TWD" => Some("TWD"),
        "HKD" => Some("HKD"),
        "SGD" => Some("SGD"),
        _ => None,
    }
}

/// `JPY 5.7T` -> `("JPY", "5.7T")`; a sign may follow the code. `before` is the text left of `s`.
/// Only upper-case ISO codes count, and never the quote currency of a pair (`USD/JPY 157.0`).
fn strip_code_prefix<'a>(before: &str, s: &'a str) -> Option<(&'a str, &'a str)> {
    if before.ends_with(|c: char| c.is_alphanumeric() || matches!(c, '/' | '_')) {
        return None;
    }
    fn iso(w: &str) -> Option<&str> {
        currency_shape(w).then_some(w)
    }
    let code = iso(s.get(..3)?)?;
    // `USD JPY 157.0`, `USD-JPY 157.0`: a rate. `100 USD JPY 5B` lists two amounts.
    if let Some(head) = before.strip_suffix([' ', '\u{a0}', '-'])
        && let Some(at) = head.len().checked_sub(3)
        && head.get(at..).and_then(iso).is_some()
        && !head[..at].ends_with(|c: char| c.is_alphanumeric())
        && !head[..at]
            .trim_end()
            .ends_with(|c: char| c.is_ascii_digit())
    {
        return None;
    }
    let rest = &s[3..];
    // A new code needs a token boundary. In particular an identifier
    // with a hyphen is not a prefixed negative amount.
    if !iso_currency(code) && !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let rest = rest.strip_prefix([' ', '\u{a0}']).unwrap_or(rest);
    let digits = rest.strip_prefix(['+', '-']).unwrap_or(rest);
    digits
        .starts_with(|c: char| c.is_ascii_digit())
        .then_some((code, rest))
}

/// The ISO code written directly before the number at `number`, with the byte where it starts.
pub(crate) fn code_before(text: &str, number: usize) -> Option<(usize, &str)> {
    let head = text.get(..number)?;
    let head = head.strip_suffix([' ', '\u{a0}']).unwrap_or(head);
    let start = head.len().checked_sub(3)?;
    let (code, _) = strip_code_prefix(text.get(..start)?, text.get(start..)?)?;
    Some((start, code))
}

fn currency_multiplier(tok: &str) -> Option<f64> {
    currency_power(tok).map(|e| 10f64.powi(e))
}

fn currency_power(tok: &str) -> Option<i32> {
    match tok {
        "K" | "k" | "thousand" | "천" => Some(3),
        "만" => Some(4),
        "M" | "MM" | "mn" | "mln" | "million" | "백만" => Some(6),
        "억" => Some(8),
        "B" | "bn" | "bln" | "billion" | "십억" => Some(9),
        "T" | "tn" | "trillion" | "조" => Some(12),
        _ => None,
    }
}

/// Recover a decimal token, monetary scale and external sign without dividing
/// two binary floating-point numbers. Compound currency chains need a separate proof.
pub(crate) fn decimal_token(raw: &str) -> Option<(&str, i32, bool)> {
    let mut rest = raw.trim();
    let mut negative = false;
    if let Some(inside) = rest.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
        rest = inside.trim();
        negative = true;
    }
    if let Some(t) = rest.strip_prefix(['+', '-']) {
        negative ^= rest.starts_with('-');
        rest = t.trim_start();
    }
    let mut currency = None;
    if let Some(ch) = rest.chars().next()
        && let Some(c) = prefix_currency_code(ch)
    {
        rest = &rest[ch.len_utf8()..];
        currency = Some(c);
    } else if let Some((c, t)) = strip_code_prefix("", rest) {
        currency = Some(c);
        rest = t;
    }
    let (first_val, end) = number_prefix(rest)?;
    let tail = &rest[end..];
    // One mantissa cannot stand for a range, an integer ratio, or a value rescaled by its denominator.
    if separator(rest, end).is_some()
        || tail
            .trim_start()
            .strip_prefix('/')
            .is_some_and(|r| r.trim_start().starts_with(|c: char| c.is_ascii_digit()))
        || canonical_unit(tail).is_some_and(|(_, d)| d != 1.0)
    {
        return None;
    }
    if korean_compound_currency(first_val, tail).is_some() {
        return None;
    }
    let mut power = 0;
    if let Some(money) = money_tail_in(currency, tail).ok().flatten() {
        if !tail[money.used..].trim().is_empty() {
            return None;
        }
        let head = tail
            .trim_start()
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()?;
        let head = head.strip_suffix('원').unwrap_or(head);
        power = currency_power(head)
            .or_else(|| currency_power(&head.to_ascii_lowercase()))
            .unwrap_or(0);
    }
    Some((&rest[..end], power, negative))
}

/// Parse descending compound Korean currency chains (`3조 2,000억원`, `1억 5,000만원`, `3조 2,000억 5,000만원`).
fn korean_compound_currency(first_val: f64, after: &str) -> Option<(f64, String, usize)> {
    const PLACES: &[(&str, f64)] = &[("조", 1e12), ("억", 1e8), ("만", 1e4)];
    let (tok0, mult0) = PLACES.iter().copied().find(|(p, _)| after.starts_with(p))?;
    // If directly followed by `원` (`조원`/`억원`/`만원`), let standard `money_tail` handle it.
    let mut offset = tok0.len();
    if after[offset..].starts_with("원") {
        return None;
    }
    let mut total = first_val * mult0;
    let mut last_mult = mult0;
    loop {
        let rest = &after[offset..];
        let ws = rest.len() - rest.trim_start().len();
        let (v, vlen) = number_prefix(&rest[ws..])?;
        let tail = &rest[ws + vlen..];
        if let Ok(Some(mt)) = money_tail(None, tail)
            && mt.multiplier < last_mult
        {
            total += v * mt.multiplier;
            let used = offset + ws + vlen + mt.used;
            let unit_str = match mt.per {
                Some(d) => format!("{}/{}", mt.currency, normalize_denom(d)),
                None => mt.currency.to_owned(),
            };
            if total.is_finite() && parse_unit(&unit_str).is_ok() {
                return Some((total, unit_str, used));
            }
            return None;
        }
        if let Some((ptok, pmult)) = PLACES
            .iter()
            .copied()
            .find(|(p, m)| *m < last_mult && tail.starts_with(p))
            && !tail[ptok.len()..].starts_with("원")
        {
            total += v * pmult;
            last_mult = pmult;
            offset += ws + vlen + ptok.len();
            continue;
        }
        return None;
    }
}

/// Parse currency multiplier + optional `/denominator` when currency context is present.
/// Returns `Ok(None)` if there is no currency context (so `16 B` stays bytes and `3조` stays non-money).
pub fn money_tail<'a>(
    prefix_currency: Option<char>,
    rest: &'a str,
) -> Result<Option<MoneyTail<'a>>, UnitError> {
    money_tail_in(prefix_currency.and_then(prefix_currency_code), rest)
}

/// [`money_tail`] for a currency already resolved from a symbol or an ISO code.
fn money_tail_in<'a>(
    pref: Option<&'a str>,
    rest: &'a str,
) -> Result<Option<MoneyTail<'a>>, UnitError> {
    let trimmed_len = rest.len() - rest.trim_start().len();
    let body = &rest[trimmed_len..];
    // Split denominator (e.g. "$12/MWh", "$333.44/MW-day", "$1.2B/yr")
    let token_end = body
        .find(|c: char| {
            !(c.is_alphabetic() || matches!(c, '/' | '·' | '-' | '%' | '₩' | '€' | '$' | '¥' | '£'))
        })
        .unwrap_or(body.len());
    let raw_tok = body[..token_end].trim_end_matches(['/', '-']);
    let (head, per) = match raw_tok.split_once('/') {
        Some((h, d)) if !d.is_empty() => (h, Some(d)),
        _ => (raw_tok, None),
    };

    // Case 1: Prefix currency symbol (`$815B`, `$12/MWh`, `$1.2T`, `€8.32B`)
    if let Some(cur) = pref {
        if head.is_empty() {
            return Ok(Some(MoneyTail {
                multiplier: 1.0,
                currency: cur,
                per,
                used: trimmed_len + raw_tok.len(),
            }));
        }
        if let Some(mult) = currency_multiplier(head) {
            return Ok(Some(MoneyTail {
                multiplier: mult,
                currency: cur,
                per,
                used: trimmed_len + raw_tok.len(),
            }));
        }
        // Check multi-word English multiplier like "$12 million" or "$815 billion"
        let lower = head.to_ascii_lowercase();
        if let Some(mult) = currency_multiplier(&lower) {
            return Ok(Some(MoneyTail {
                multiplier: mult,
                currency: cur,
                per,
                used: trimmed_len + raw_tok.len(),
            }));
        }
        // Unknown attached suffix on currency symbol (e.g. "$10Q") -> reject at input boundary!
        if trimmed_len == 0 {
            return Err(UnitError::Parse(format!(
                "unknown currency multiplier: {head}"
            )));
        }
        return Ok(Some(MoneyTail {
            multiplier: 1.0,
            currency: cur,
            per: None,
            used: 0,
        }));
    }

    // Case 2: Attached Korean multiplier+currency (`조원`, `억원`, `만원`, `천원`, `백만원`),
    // allowing trailing Korean postpositions (`이다`, `과`, `은`, `는`, `을`, `를`, ...).
    for (suf, mult, cur) in [
        ("조원", 1e12, "KRW"),
        ("억원", 1e8, "KRW"),
        ("백만원", 1e6, "KRW"),
        ("만원", 1e4, "KRW"),
        ("천원", 1e3, "KRW"),
    ] {
        if head.starts_with(suf) {
            let consumed_tok = if per.is_some() {
                raw_tok.len()
            } else {
                suf.len()
            };
            return Ok(Some(MoneyTail {
                multiplier: mult,
                currency: cur,
                per,
                used: trimmed_len + consumed_tok,
            }));
        }
    }

    // Case 3: Multiplier word followed by space + currency word (`3.2조 원`, `10억 달러`, `500M USD`, `1.2B EUR`)
    if let Some(mult) =
        currency_multiplier(head).or_else(|| currency_multiplier(&head.to_ascii_lowercase()))
    {
        let after_head = &body[raw_tok.len()..];
        let ws2 = after_head.len() - after_head.trim_start().len();
        let tail2 = &after_head[ws2..];
        let end2 = tail2
            .find(|c: char| {
                !(c.is_alphabetic() || matches!(c, '/' | '·' | '-' | '₩' | '€' | '$' | '¥' | '£'))
            })
            .unwrap_or(tail2.len());
        let raw2 = tail2[..end2].trim_end_matches(['/', '-']);
        let (w2, per2) = match raw2.split_once('/') {
            Some((a, b)) if !b.is_empty() => (a, Some(b)),
            _ => (raw2, None),
        };
        if let Some(cur) = currency_word_code(w2) {
            return Ok(Some(MoneyTail {
                multiplier: mult,
                currency: cur,
                per: per.or(per2),
                used: trimmed_len + raw_tok.len() + ws2 + raw2.len(),
            }));
        }
        return Ok(None);
    }

    // Case 4: Bare trailing currency word (`100 USD`, `5000 원`, `12 EUR/MWh`)
    if let Some(cur) = currency_word_code(head) {
        return Ok(Some(MoneyTail {
            multiplier: 1.0,
            currency: cur,
            per,
            used: trimmed_len + raw_tok.len(),
        }));
    }

    Ok(None)
}

/// Normalize a denominator token like `MW-day` into unit parser syntax `MW*day`.
fn normalize_denom(d: &str) -> String {
    d.replace('-', "*")
}

/// Compute rounding uncertainty interval from raw lexeme (e.g. `"3.2"` -> `[3.15, 3.25]`, `"약 100"` -> `±5%`).
pub fn rounding_interval(raw: &str, value: f64) -> (Interval, &'static str) {
    let t = raw.trim();
    if t.starts_with('~')
        || t.starts_with("약")
        || t.to_ascii_lowercase().starts_with("about")
        || t.to_ascii_lowercase().starts_with("approx")
    {
        let delta = value.abs() * 0.05;
        let iv = Interval::new(value - delta, value + delta).unwrap_or(Interval {
            lo: value,
            hi: value,
        });
        return (iv, "approx_5pct");
    }
    let digits = t
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
        .collect::<String>();
    let half = if let Some((_, frac)) = digits.split_once('.') {
        let places = frac.len().min(9) as i32;
        0.5 * 10f64.powi(-places)
    } else {
        0.5
    };
    let iv = Interval::new(value - half, value + half).unwrap_or(Interval {
        lo: value,
        hi: value,
    });
    (iv, "half_last_digit")
}

/// Every value that would be printed as `raw`: half of the last written digit on each side,
/// carried through the multiplier already contained in `value` (`$3.1M` spans 3.05M to 3.15M).
pub fn literal_interval(raw: &str, value: f64) -> Result<Interval, UnitError> {
    let digits: String = raw
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit() || matches!(c, '.' | ','))
        .collect();
    let base = digits
        .trim_end_matches(['.', ','])
        .replace(',', "")
        .parse::<f64>()
        .ok()
        .filter(|b| *b != 0.0);
    let multiplier = base.map_or(1.0, |b| (value / b).abs());
    let (iv, _) = rounding_interval(raw, value / multiplier);
    Interval::new(iv.lo * multiplier, iv.hi * multiplier)
}

/// Dimension of a product, used to check that `ratio * denominator` gives the numerator.
pub fn dim_product(a: &Dim, b: &Dim) -> Option<Dim> {
    let mut out = a.clone();
    for (x, y) in out.si.iter_mut().zip(b.si) {
        *x = x.checked_add(y)?;
    }
    for (k, v) in &b.custom {
        let x = out.custom.entry(k.clone()).or_default();
        *x = x.checked_add(*v)?;
    }
    out.custom.retain(|_, v| *v != 0);
    Some(out)
}

pub fn parse_measure(raw: &str) -> Result<crate::model::CellValue, UnitError> {
    let trimmed = raw.trim();
    if let Some(inner) = trimmed.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
        let inner = inner.trim();
        if !inner.contains(['(', ')', '+', '-'])
            && let crate::model::CellValue::Measure { lo, hi, unit } = parse_measure(inner)?
            && lo == hi
            && lo >= 0.
            && (unit.as_deref().and_then(currency_word_code).is_some()
                || unit.is_none()
                    && inner.contains(',')
                    && number_prefix(inner).is_some_and(|(_, n)| n == inner.len()))
        {
            return Ok(crate::model::CellValue::Measure {
                lo: -hi,
                hi: -lo,
                unit,
            });
        }
        return Err(UnitError::Parse(raw.into()));
    }
    let parse_num = |s: &str| {
        s.trim()
            .replace(',', "")
            .parse::<f64>()
            .map_err(|_| UnitError::Parse(raw.into()))
    };
    if let Some(bracket) = trimmed.strip_prefix('[') {
        let (range, u) = bracket
            .split_once(']')
            .ok_or_else(|| UnitError::Parse(raw.into()))?;
        let (a, b) = range
            .split_once(',')
            .ok_or_else(|| UnitError::Parse(raw.into()))?;
        let (lo, hi) = (parse_num(a)?, parse_num(b)?);
        let u = u.trim();
        Interval::new(lo, hi)?;
        parse_unit(u)?;
        return Ok(crate::model::CellValue::Measure {
            lo,
            hi,
            unit: (!u.is_empty()).then(|| u.to_owned()),
        });
    }

    let measure = |v: Interval, unit| crate::model::CellValue::Measure {
        lo: v.lo,
        hi: v.hi,
        unit,
    };
    // `~72%`: every value that rounds to the printed digits.
    if let Some(rest) = trimmed.strip_prefix(APPROX) {
        let rest = rest.trim_start();
        let p = parse_point(rest)?;
        if p.compound {
            return Err(UnitError::Parse(raw.into()));
        }
        return Ok(measure(literal_interval(rest, p.value)?, p.unit));
    }
    if let Some((v, unit)) = parse_range(trimmed)? {
        return Ok(measure(v, unit));
    }
    let p = parse_point(trimmed)?;
    Ok(measure(Interval::new(p.value, p.value)?, p.unit))
}

/// Marks in front of a number that is rounded to the digits shown. `<` and `>` are bounds, not
/// approximations, and are never read as one.
pub(crate) const APPROX: [char; 4] = ['~', '≈', '≃', '∼'];

/// One printed number with its multiplier applied.
struct Point {
    value: f64,
    unit: Option<String>,
    /// A chain of amounts (`3조 2,000억원`), whose last digit is not that of one mantissa.
    compound: bool,
}

fn parse_point(raw: &str) -> Result<Point, UnitError> {
    let trimmed = raw.trim();
    // Handle leading currency symbol (e.g. "$815B", "$12/MWh", "-$55.7M")
    let mut sign = 1.0;
    let mut rest = trimmed;
    if let Some(r) = rest.strip_prefix('-') {
        sign = -1.0;
        rest = r.trim_start();
    } else if let Some(r) = rest.strip_prefix('+') {
        rest = r.trim_start();
    }
    let mut pref_cur = None;
    if let Some(ch) = rest.chars().next()
        && let Some(code) = prefix_currency_code(ch)
    {
        pref_cur = Some(code);
        rest = &rest[ch.len_utf8()..];
    } else if let Some((code, r)) = strip_code_prefix("", rest) {
        pref_cur = Some(code);
        rest = r;
    }
    let (base_v, n_len) = number_prefix(rest).ok_or_else(|| UnitError::Parse(raw.into()))?;
    let val = sign * base_v;
    let after = &rest[n_len..];

    // Check compound Korean currency chains (`3조 2,000억원`, `1억 5,000만원`) first.
    if pref_cur.is_none_or(|c| c == "KRW")
        && let Some((total, unit_str, used)) = korean_compound_currency(base_v, after)
        && after[used..].trim().is_empty()
    {
        let scaled = sign * total;
        Interval::new(scaled, scaled)?;
        return Ok(Point {
            value: scaled,
            unit: Some(unit_str),
            compound: true,
        });
    }

    // Check money tail (`$815B`, `$10 mln`, `3.2조원`, `10억 달러`, `$12/MWh`)
    if let Some(mt) = money_tail_in(pref_cur, after)? {
        if after[mt.used..].trim().is_empty() {
            let scaled = val * mt.multiplier;
            let unit_str = match mt.per {
                Some(d) => format!("{}/{}", mt.currency, normalize_denom(d)),
                None => mt.currency.to_owned(),
            };
            Interval::new(scaled, scaled)?;
            parse_unit(&unit_str)?;
            return Ok(Point {
                value: scaled,
                unit: Some(unit_str),
                compound: false,
            });
        }
        if pref_cur.is_some() {
            return Err(UnitError::Parse(raw.into()));
        }
    }

    // Glued OR whitespace-separated unit (`500ms`, `500 ms`, `5%`, `5 percent`, `16 B`).
    // Glued suffixes must be known physical/currency/ratio units so arbitrary strings
    // like `500glorp` or `2024-05-01` are rejected instead of inventing custom units.
    let glued = !after.is_empty() && !after.starts_with(char::is_whitespace);
    let bad = || UnitError::Parse(raw.into());
    // A hyphen may join a quantity to a duration word. Never eat the start
    // of a range, a negative sign, or an arbitrary identifier after a number.
    let duration = after.strip_prefix('-').filter(|t| {
        t.len() >= 2
            && t.chars().all(char::is_alphabetic)
            && atom(&t.to_ascii_lowercase()).dim == atom("s").dim
    });
    let modified_count = if !glued {
        let words: Vec<_> = after.split_whitespace().collect();
        (words.len() == 2
            && words
                .iter()
                .all(|w| !w.is_empty() && w.bytes().all(|b| b.is_ascii_alphabetic()))
            && words[0].bytes().all(|b| b.is_ascii_lowercase())
            && !matches!(
                words[0],
                "per"
                    | "of"
                    | "to"
                    | "vs"
                    | "from"
                    | "in"
                    | "at"
                    | "by"
                    | "for"
                    | "over"
                    | "under"
                    | "times"
                    | "million"
                    | "billion"
                    | "thousand"
            )
            && !matches!(
                words[1],
                "per"
                    | "of"
                    | "to"
                    | "vs"
                    | "from"
                    | "in"
                    | "at"
                    | "by"
                    | "for"
                    | "over"
                    | "under"
                    | "times"
                    | "million"
                    | "billion"
                    | "thousand"
            )
            && !prose_unit(words[0])
            && !scale_word(words[0])
            && words.iter().all(|w| {
                crate::extract::small_integer(w).is_none()
                    && !matches!(
                        *w,
                        "and"
                            | "or"
                            | "not"
                            | "is"
                            | "are"
                            | "was"
                            | "were"
                            | "as"
                            | "with"
                            | "on"
                            | "out"
                            | "than"
                            | "less"
                            | "more"
                            | "about"
                            | "up"
                            | "down"
                            | "total"
                            | "percent"
                            | "percentage"
                            | "only"
                            | "each"
                    )
            })
            && !words[0].eq_ignore_ascii_case("metric")
            && !matches!(words[1].to_ascii_lowercase().as_str(), "unit" | "units")
            && crate::balance::count_noun(words[1]))
        .then(|| words[1].to_ascii_lowercase())
    } else {
        None
    };
    let (unit, divisor) = if let Some(t) = duration {
        (t.to_ascii_lowercase(), 1.)
    } else if !glued && let Some((_, time)) = qualified_duration(after) {
        (time.to_owned(), 1.)
    } else if !glued
        && let Some(den) = after.trim().strip_prefix("per ")
        && den.bytes().all(|b| b.is_ascii_alphabetic())
        && prose_unit(den)
    {
        (format!("1/{den}"), 1.)
    } else if let Some(unit) = modified_count {
        (unit, 1.)
    } else {
        canonical_unit(after).ok_or_else(bad)?
    };
    if glued && !prose_unit(&unit) {
        return Err(bad());
    }
    let value = val / divisor;
    Interval::new(value, value)?;
    parse_unit(&unit)?;
    Ok(Point {
        value,
        unit: (!unit.is_empty()).then_some(unit),
        compound: false,
    })
}

/// An explicit duration with a modifier that does not alter the time scale.
/// Keep the modifier in the measurement's basis. Working days and calendar
/// months do not have a fixed length and cannot use this production.
pub(crate) fn qualified_duration(after: &str) -> Option<(&str, &str)> {
    let (modifier, tail) = after.trim().split_once(char::is_whitespace)?;
    let unit = tail.trim_start();
    match unit {
        "day" | "days" | "week" | "weeks" if modifier.eq_ignore_ascii_case("calendar") => {
            Some((modifier, unit))
        }
        "second" | "seconds" | "minute" | "minutes" | "hour" | "hours" | "day" | "days"
        | "week" | "weeks"
            if modifier.eq_ignore_ascii_case("consecutive") =>
        {
            Some((modifier, unit))
        }
        _ => None,
    }
}

/// The signed number that opens a text, with the currency written before it.
struct Lead<'a> {
    negative: bool,
    /// `$`, or an ISO code with its space.
    currency: &'a str,
    number: &'a str,
    value: f64,
    end: usize,
}

impl Lead<'_> {
    /// Digits only: no grouping, decimals or exponent.
    fn bare(&self) -> bool {
        self.number.bytes().all(|b| b.is_ascii_digit())
    }
    fn whole(&self) -> bool {
        self.number.bytes().all(|b| b.is_ascii_digit() || b == b',')
    }
    /// `03`, as dates and codes write it.
    fn padded(&self) -> bool {
        self.bare() && self.number.len() > 1 && self.number.starts_with('0')
    }
    fn year(&self) -> bool {
        self.currency.is_empty() && calendar_year(self.number)
    }
    fn with(&self, currency: &str, tail: &str) -> String {
        let sign = if self.negative { "-" } else { "" };
        format!("{sign}{currency}{}{tail}", self.number)
    }
}

pub(crate) fn calendar_year(number: &str) -> bool {
    number.len() == 4
        && number
            .parse::<u16>()
            .is_ok_and(|y| (1900..=2100).contains(&y))
}

fn lead(text: &str) -> Option<Lead<'_>> {
    let unsigned = text.strip_prefix(['+', '-']);
    let mut negative = unsigned.is_some() && text.starts_with('-');
    let mut rest = unsigned.map_or(text, str::trim_start);
    let mut currency = "";
    if let Some(c) = rest
        .chars()
        .next()
        .filter(|c| prefix_currency_code(*c).is_some())
    {
        (currency, rest) = rest.split_at(c.len_utf8());
    } else if let Some((_, tail)) = strip_code_prefix("", rest) {
        (currency, rest) = rest.split_at(rest.len() - tail.len());
    }
    let (value, len) = number_prefix(rest)?;
    let mut number = &rest[..len];
    if let Some(digits) = number.strip_prefix(['+', '-']) {
        // Two signs are not one number.
        if unsigned.is_some() {
            return None;
        }
        negative = number.starts_with('-');
        number = digits;
    }
    let value = if negative { -value.abs() } else { value };
    Some(Lead {
        negative,
        currency,
        number,
        value,
        end: text.len() - rest.len() + len,
    })
}

struct Separator {
    start: usize,
    end: usize,
    /// The word `to`, which no date, code or subtraction uses.
    word: bool,
}

/// The first range separator at or after `from`: a dash, `..` or a free-standing `to`, each with a
/// number behind it. The hyphens of `MW-day` and `3-to-5` separate nothing.
fn separator(text: &str, from: usize) -> Option<Separator> {
    let number = |s: &str| lead(s.trim_start()).is_some();
    text.get(from..)?.char_indices().find_map(|(i, c)| {
        let start = from + i;
        let rest = &text[start..];
        let (len, word) = match c {
            '.' if rest.starts_with("..") && !rest[2..].starts_with('.') => (2, false),
            '-' | '–' | '—' => {
                let after = &rest[c.len_utf8()..];
                let spaced = after.starts_with(char::is_whitespace);
                // `10 m^-2` has a negative exponent; `5 -3` may be a negative number, `5 - -3` a subtraction.
                if text[..start].ends_with('^')
                    || spaced != text[..start].ends_with(char::is_whitespace)
                    || after.trim_start().starts_with(['+', '-'])
                {
                    return None;
                }
                (c.len_utf8(), false)
            }
            't' if text[..start].ends_with(char::is_whitespace)
                && rest
                    .strip_prefix("to")
                    .is_some_and(|r| r.starts_with(char::is_whitespace)) =>
            {
                (2, true)
            }
            _ => return None,
        };
        number(&rest[len..]).then_some(Separator {
            start,
            end: start + len,
            word,
        })
    })
}

/// `lo - hi unit`. `Ok(None)` when the text holds no separator; an error when it holds one but is
/// a date, a code, a reversed pair or two different quantities.
fn parse_range(raw: &str) -> Result<Option<(Interval, Option<String>)>, UnitError> {
    let bad = || UnitError::Parse(raw.into());
    let Some(a) = lead(raw) else {
        return Ok(None);
    };
    let Some(sep) = separator(raw, a.end) else {
        return Ok(None);
    };
    let right = raw[sep.end..].trim_start();
    let b = lead(right).ok_or_else(bad)?;
    let (own, tail) = (raw[a.end..sep.start].trim_end(), &right[b.end..]);
    let unitless =
        own.is_empty() && tail.trim().is_empty() && a.currency.is_empty() && b.currency.is_empty();
    let calendar_month = own.is_empty()
        && a.currency.is_empty()
        && b.currency.is_empty()
        && a.whole()
        && b.whole()
        && matches!(
            tail.trim().to_ascii_lowercase().as_str(),
            "jan"
                | "january"
                | "feb"
                | "february"
                | "mar"
                | "march"
                | "apr"
                | "april"
                | "may"
                | "jun"
                | "june"
                | "jul"
                | "july"
                | "aug"
                | "august"
                | "sep"
                | "sept"
                | "september"
                | "oct"
                | "october"
                | "nov"
                | "november"
                | "dec"
                | "december"
        );
    if separator(right, b.end).is_some()
        || a.padded()
        || b.padded()
        || a.year() && b.year()
        || calendar_month
        || unitless && !sep.word && a.whole() && b.whole()
        // `3.5 kg - 5` leaves open what the second number counts.
        || !own.is_empty() && tail.trim().is_empty()
    {
        return Err(bad());
    }
    let first = |x: &'_ str, y: &'_ str| {
        if x.is_empty() {
            y.to_owned()
        } else {
            x.to_owned()
        }
    };
    let hi = parse_point(&b.with(&first(b.currency, a.currency), tail))?;
    // Do not steal a trailing currency/scale multiplier (e.g. `-$500 to $1.2M`) onto a negative
    // unscaled lower bound whose sign or magnitude disagrees with the scaled upper bound.
    if own.is_empty()
        && hi.value.abs() > b.value.abs() * 1.5
        && a.negative
        && (!b.currency.is_empty()
            || a.value.abs() >= 100.0 * b.value.abs()
            || (b.negative && a.value.abs() >= 10.0 * b.value.abs()))
    {
        return Err(bad());
    }
    // What is printed once belongs to both ends. A shared multiplier keeps `$500 - 1.2M` reversed,
    // so it is refused below.
    let lo = parse_point(&if own.is_empty() {
        a.with(&first(a.currency, b.currency), tail)
    } else {
        a.with(a.currency, own)
    })?;
    let from = if lo.unit == hi.unit {
        lo.value
    } else {
        let unit = |p: &Point| parse_unit(p.unit.as_deref().unwrap_or(""));
        convert(Interval::new(lo.value, lo.value)?, &unit(&lo)?, &unit(&hi)?)?.lo
    };
    if from >= hi.value {
        return Err(bad());
    }
    Ok(Some((Interval::new(from, hi.value)?, hi.unit)))
}

/// The printed number that opens a literal, without its multiplier.
pub(crate) fn mantissa(literal: &str) -> Option<f64> {
    let trimmed = literal.trim_start_matches(APPROX).trim();
    if let Some(inner) = trimmed.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
        return lead(inner.trim()).map(|l| -l.value.abs());
    }
    lead(trimmed).map(|l| l.value)
}

fn dispersion_prefix(prefix: &str) -> bool {
    let p = prefix.trim();
    if p.is_empty() {
        return true;
    }
    p.split(|c: char| c.is_whitespace() || matches!(c, ':' | ',' | '=' | '(' | ')' | '[' | ']'))
        .filter(|w| !w.is_empty())
        .all(|w| {
            let low = w.to_ascii_lowercase();
            matches!(
                low.as_str(),
                "ci" | "iqr"
                    | "sd"
                    | "se"
                    | "pi"
                    | "range"
                    | "interquartile"
                    | "confidence"
                    | "interval"
                    | "spread"
                    | "min"
                    | "max"
                    | "min-max"
                    | "q1"
                    | "q3"
                    | "p5"
                    | "p10"
                    | "p90"
                    | "p95"
                    | "bounds"
                    | "bound"
            ) || low
                .strip_suffix('%')
                .is_some_and(|n| number_prefix(n).is_some_and(|(_, end)| end == n.len()))
        })
}

/// Does `text` print a numeric dispersion interval around `(mantissa, scaled, head_unit)`?
/// Dates, code numbers, operating conditions (`PD-L1 1-49%`), age cohorts (`ages 18-65`),
/// and foreign-unit horizons (`1-5 years` on `$3.5M`) are never dispersion intervals.
pub(crate) fn interval_around(text: &str, mantissa: f64, scaled: f64, head_unit: &str) -> bool {
    let joined = |l: &Lead<'_>, s: &str| {
        separator(s, l.end).filter(|sep| {
            let unit = s[l.end..sep.start].trim();
            unit.chars().count() <= 8 && !unit.contains(char::is_whitespace)
        })
    };
    let mut done = 0;
    for (i, c) in text.char_indices() {
        if i < done
            || text[..i].ends_with(|p: char| p.is_alphanumeric() || matches!(p, '.' | ',' | '/'))
        {
            continue;
        }
        let s = &text[i..];
        // A sign opens a number only where no other number stands before it.
        if matches!(c, '+' | '-')
            && !text[..i]
                .trim_end_matches(['(', '['])
                .ends_with(char::is_whitespace)
            && i > 0
        {
            continue;
        }
        let Some(a) = lead(s) else { continue };
        let Some(sep) = joined(&a, s) else {
            done = i + a.end;
            continue;
        };
        let right = s[sep.end..].trim_start();
        let Some(b) = lead(right) else { continue };
        done = text.len() - right.len() + b.end;
        let dated = joined(&b, right).is_some() || a.padded() || b.padded() || a.year() || b.year();
        if dated || !dispersion_prefix(&text[..i]) {
            continue;
        }
        let own = s[a.end..sep.start].trim();
        let after_b = right[b.end..].trim();
        let has_unit_or_cur = !own.is_empty()
            || !after_b.is_empty()
            || !a.currency.is_empty()
            || !b.currency.is_empty();
        if !has_unit_or_cur {
            let head_cur = iso_currency(head_unit.split('/').next().unwrap_or_default());
            let rescaled = (scaled - mantissa).abs() > 1e-6 * scaled.abs().max(1.0);
            if head_cur && rescaled && text[..i].trim().is_empty() {
                continue;
            }
            if a.value < b.value && a.value <= mantissa && mantissa <= b.value {
                return true;
            }
        } else if let Ok(crate::model::CellValue::Measure { lo, hi, unit }) =
            parse_measure(s.trim())
        {
            let hu_str = if head_unit == "1" { "" } else { head_unit };
            if let (Ok(hu), Ok(iu)) = (
                parse_unit(hu_str),
                parse_unit(unit.as_deref().unwrap_or("")),
            ) && hu.dim == iu.dim
                && let Ok(iv) = Interval::new(lo, hi).and_then(|v| convert(v, &iu, &hu))
                && iv.lo < iv.hi
                && iv.lo <= scaled
                && scaled <= iv.hi
            {
                return true;
            }
        }
    }
    false
}

/// A word that multiplies the number before it, in any number or case.
pub(crate) fn scale_word(word: &str) -> bool {
    let low = word.to_ascii_lowercase();
    let extra = matches!(
        low.as_str(),
        "mio" | "mil" | "mrd" | "mia" | "bil" | "trn" | "tsd" | "hundred" | "hundreds"
    );
    extra
        || currency_multiplier(word)
            .or_else(|| currency_multiplier(&low))
            .or_else(|| currency_multiplier(low.strip_suffix('s')?))
            .is_some()
}

/// Rewrite a printed unit into the grammar of [`parse_unit`]: `mg/m2` and `mg/m²` become `mg/m^2`,
/// `ng·h/mL` becomes `ng*h/mL`. The number is what the denominators are counted in, so
/// `days/10 yr` is `days/yr` with 10.
///
/// This runs only on literals. [`parse_unit`] keeps reading stored units letter by letter, because
/// the exact multipliers in `rat` are built from the same spelling.
fn canonical_unit(raw: &str) -> Option<(String, f64)> {
    // A bare "ton" has several meanings. Only the explicit metric spelling
    // licenses a tonne, with the same exact scale as t.
    if let Some((first, last)) = raw.trim().split_once(char::is_whitespace)
        && first.eq_ignore_ascii_case("metric")
        && matches!(
            last.trim_start().to_ascii_lowercase().as_str(),
            "ton" | "tons" | "tonne" | "tonnes"
        )
    {
        return Some(("t".into(), 1.));
    }
    let mut text = String::with_capacity(raw.len());
    for c in raw.trim().chars() {
        match c {
            '-' if text.ends_with('^') => text.push(c),
            '-' | '–' | '·' | '⋅' | '×' => text.push('*'),
            '²' => text.push_str("^2"),
            '³' => text.push_str("^3"),
            // Greek mu for the micro sign that the prefix tables use.
            'μ' => text.push('µ'),
            c => text.push(c),
        }
    }
    let mut out = String::with_capacity(text.len());
    let mut divisor = 1.0;
    if text.is_empty() {
        return Some((out, divisor));
    }
    if text.starts_with('/') {
        text.insert(0, '1');
    }
    let mut below = false;
    for term in text.split_inclusive(['*', '/']) {
        let mut token = term.trim_end_matches(['*', '/']).trim();
        if below && let Some((count, rest)) = counted_denominator(token) {
            divisor *= count;
            token = rest;
        }
        out.push_str(&canonical_atom(token, below)?);
        below = term.ends_with('/');
        if below {
            out.push('/');
        } else if term.ends_with('*') {
            out.push('*');
        }
    }
    Some((out, divisor))
}

/// `10 yr` is ten of a known unit. `28*day cycle` and `640 people` stay what they are.
fn counted_denominator(token: &str) -> Option<(f64, &str)> {
    let l = lead(token).filter(|l| l.whole() && !l.number.starts_with('0'))?;
    let rest = token[l.end..].trim_start();
    (l.currency.is_empty()
        && token.starts_with(|c: char| c.is_ascii_digit())
        && rest.starts_with(char::is_alphabetic)
        && names_unit(rest))
    .then_some((l.value, rest))
}

fn canonical_atom(token: &str, below: bool) -> Option<String> {
    // The digits of `5 100` or of `m*2` are no unit.
    if token.is_empty() || token != "1" && token.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let si = |name: &str| {
        Some(atom(name).dim)
            .filter(|d| d.custom.is_empty())
            .map(|d| d.si)
    };
    const LENGTH: [i8; 7] = [1, 0, 0, 0, 0, 0, 0];
    const TIME: [i8; 7] = [0, 0, 1, 0, 0, 0, 0];
    if token.contains(char::is_whitespace) {
        // `weather year`: a year of some kind, and so not a calendar year.
        let mut words = token.split_whitespace();
        let (kind, unit) = (words.next()?, words.next()?);
        return (below
            && words.next().is_none()
            && kind.chars().count() > 1
            && kind.chars().all(char::is_alphabetic)
            && !prose_unit(kind)
            && si(unit) == Some(TIME))
        .then(|| format!("{kind}_{unit}"));
    }
    if let Some(name) = token.strip_suffix(['2', '3'])
        && (si(name) == Some(LENGTH) || name == "s")
    {
        return Some(format!("{name}^{}", &token[name.len()..]));
    }
    Some(token.to_owned())
}

/// A finite decimal/scientific prefix. Commas are accepted only in
/// thousands groups; punctuation at a sentence boundary stays outside.
pub(crate) fn number_prefix(text: &str) -> Option<(f64, usize)> {
    let bytes = text.as_bytes();
    let mut i = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
    let start = i;
    while bytes.get(i).is_some_and(u8::is_ascii_digit) {
        i += 1;
    }
    let digits = i - start;
    if (1..=3).contains(&digits) {
        while bytes.get(i) == Some(&b',')
            && bytes
                .get(i + 1..i + 4)
                .is_some_and(|t| t.iter().all(u8::is_ascii_digit))
            && !bytes.get(i + 4).is_some_and(u8::is_ascii_digit)
        {
            i += 4;
        }
    }
    if bytes.get(i) == Some(&b'.') && bytes.get(i + 1).is_some_and(u8::is_ascii_digit) {
        i += 1;
        while bytes.get(i).is_some_and(u8::is_ascii_digit) {
            i += 1;
        }
    } else if digits == 0 {
        return None;
    }
    if matches!(bytes.get(i), Some(b'e' | b'E')) {
        let mut j = i + 1;
        if matches!(bytes.get(j), Some(b'+' | b'-')) {
            j += 1;
        }
        let first = j;
        while bytes.get(j).is_some_and(u8::is_ascii_digit) {
            j += 1;
        }
        if first < j {
            i = j;
        }
    }
    let mut value = text[..i].replace(',', "").parse::<f64>().ok()?;
    if let Some(exponent) = text[i..]
        .trim_start()
        .strip_prefix('×')
        .and_then(|tail| tail.trim_start().strip_prefix("10^"))
    {
        if text[..i].contains(['e', 'E']) {
            return None;
        }
        let digits = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
        let rest = digits.trim_start_matches(|c: char| c.is_ascii_digit());
        if rest.len() == digits.len()
            || rest.starts_with(['.', '^']) && rest[1..].starts_with(|c: char| c.is_ascii_digit())
        {
            return None;
        }
        let power = &exponent[..exponent.len() - rest.len()];
        if power.parse::<i32>().ok()?.unsigned_abs() > 36 {
            return None;
        }
        value = format!("{}e{power}", text[..i].replace(',', ""))
            .parse()
            .ok()?;
        i = text.len() - rest.len();
    }
    value.is_finite().then_some((value, i))
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Measure {
    pub value: f64,
    pub unit: String,
}

/// Prefer explicit qualifiers for arbitrary dimensions. Prose extraction is
/// conservative so a date followed by an ordinary word is not a quantity.
pub(crate) fn prose_unit(raw: &str) -> bool {
    !raw.is_empty()
        && raw.split(['/', '*', '·']).all(|word| {
            let name = word.split('^').next().unwrap_or_default();
            !name.is_empty()
                && (atom(name).dim.custom.is_empty()
                    || currency_shape(name)
                    || matches!(
                        name,
                        "$" | "€"
                            | "₩"
                            | "¥"
                            | "£"
                            | "원"
                            | "달러"
                            | "유로"
                            | "USD"
                            | "KRW"
                            | "JPY"
                            | "GBP"
                            | "EUR"
                            | "CNY"
                            | "CAD"
                            | "AUD"
                            | "INR"
                            | "CHF"
                            | "TWD"
                            | "HKD"
                            | "SGD"
                            | "B"
                            | "KB"
                            | "MB"
                            | "GB"
                            | "TB"
                            | "ppm"
                            | "bps"
                            | "bp"
                            | "%p"
                            | "pp"
                            | "퍼센트포인트"
                            | "dB"
                            | "tok"
                            | "TFLOPS"
                            | "PFLOPS"
                            | "°C"
                            | "℃"
                            | "°F"
                    ))
        })
}

/// `m^2`, `kg` and `kW` say what a number is counted in. They name no quantity of the vault.
pub(crate) fn names_unit(raw: &str) -> bool {
    let mut raw = normalize_denom(raw.trim())
        .replace('²', "^2")
        .replace('³', "^3");
    // `m2` and `m3`, as plain text writes them.
    if raw.ends_with(['2', '3']) && !raw.contains('^') {
        raw.insert(raw.len() - 1, '^');
    }
    prose_unit(&raw) && parse_unit(&raw).is_ok_and(|u| u.dim != Dim::default())
}

/// `1 / dim`, or `None` on overflow.
pub(crate) fn dim_inverse(dim: &Dim) -> Option<Dim> {
    let mut out = dim.clone();
    for x in &mut out.si {
        *x = x.checked_neg()?;
    }
    for x in out.custom.values_mut() {
        *x = x.checked_neg()?;
    }
    Some(out)
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct SpannedMeasure {
    pub value: f64,
    pub unit: String,
    pub raw: String,
    pub start: usize,
    pub end: usize,
}

/// Extract measures with exact byte spans and full currency-multiplier normalization (H3).
pub fn extract_measures_spanned(text: &str) -> Vec<SpannedMeasure> {
    let mut out = Vec::new();
    let mut consumed = 0;
    for (start, ch) in text.char_indices() {
        // A parenthesized numeric cell is a single signed amount. Retain its
        // exact span and never scan the inner digits again as a positive.
        if ch == '('
            && start >= consumed
            && text[..start]
                .rsplit(['|', '\t', '\n'])
                .next()
                .is_some_and(|s| s.trim().is_empty())
            && let Some(n) = text[start..].find(')')
            && let Some(raw) = text.get(start..=start + n)
            && text[start + n + 1..]
                .split(['|', '\t', '\n'])
                .next()
                .is_some_and(|s| s.trim().is_empty())
            && let Ok(crate::model::CellValue::Measure { lo, hi, unit }) = parse_measure(raw)
            && lo == hi
            && lo < 0.
        {
            consumed = start + n + 1;
            out.push(SpannedMeasure {
                value: lo,
                unit: unit.unwrap_or_else(|| "1".into()),
                raw: raw.into(),
                start,
                end: consumed,
            });
            continue;
        }
        if start < consumed || !(ch.is_ascii_digit() || matches!(ch, '+' | '-' | '.')) {
            continue;
        }
        let prefix = &text[..start];
        let prev = prefix.chars().next_back();
        // In `100 USD 200 EUR` the code belongs to the amount that has already used it.
        let coded = code_before(text, start).filter(|(at, _)| *at >= consumed);
        if coded.is_none() && prev.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_') {
            continue;
        }
        let Some((mut value, len)) = number_prefix(&text[start..]) else {
            continue;
        };
        let num_end = start + len;
        let after = &text[num_end..];
        // `growth in EUR 5%` names a currency, but the number is a percentage.
        let coded = coded.filter(|_| !after.trim_start().starts_with('%'));
        let symbol = prev.and_then(|c| Some((start - c.len_utf8(), prefix_currency_code(c)?)));
        let (span_start, pref) = match symbol.or(coded) {
            Some((at, code)) => {
                // `-JPY 5.7T`, but not the range `3-JPY 5.7T`.
                let signed = symbol.is_none()
                    && text[..at]
                        .strip_suffix('-')
                        .is_some_and(|h| !h.ends_with(|c: char| c.is_alphanumeric() || c == '-'));
                if signed {
                    value = -value;
                }
                (at - usize::from(signed), Some(code))
            }
            None => (start, None),
        };
        // `In 2024 USD 5.0B`: the code opens the next amount instead of closing a year.
        if pref.is_none()
            && value.fract() == 0.0
            && (1900.0..=2100.0).contains(&value)
            && len == 4
            && let Some(next) = after.strip_prefix([' ', '\u{a0}'])
            && strip_code_prefix("", next).is_some()
        {
            consumed = num_end;
            continue;
        }

        // 1. Handle compound Korean currency chains (`3조 2,000억원`, `1억 5,000만원`, `3조 2,000억 5,000만원`)
        if pref.is_none_or(|c| c == "KRW")
            && let Some((total, unit_str, used)) = korean_compound_currency(value, after)
        {
            let end_byte = num_end + used;
            consumed = end_byte;
            out.push(SpannedMeasure {
                value: total,
                unit: unit_str,
                raw: text[span_start..end_byte].to_owned(),
                start: span_start,
                end: end_byte,
            });
            continue;
        }

        // 2. Standard currency-multiplier tail (`$815B`, `$12/MWh`, `3.2조원`, `10억 달러`, `500M USD`)
        if let Ok(Some(mt)) = money_tail_in(pref, after) {
            let scaled = value * mt.multiplier;
            let end_byte = num_end + mt.used;
            let unit_str = match mt.per {
                Some(d) => format!("{}/{}", mt.currency, normalize_denom(d)),
                None => mt.currency.to_owned(),
            };
            if scaled.is_finite() && parse_unit(&unit_str).is_ok() {
                consumed = end_byte;
                out.push(SpannedMeasure {
                    value: scaled,
                    unit: unit_str,
                    raw: text[span_start..end_byte].to_owned(),
                    start: span_start,
                    end: end_byte,
                });
                continue;
            }
        } else if pref.is_some() {
            // Unknown attached currency suffix (e.g. "$10Q") — skip rather than dropping multiplier
            consumed = num_end;
            continue;
        }

        // 3. Non-currency unit (`5%`, `5 percent`, `16 B`, `500 ms`, `134,478.1 MW`, `2.5 %p`)
        consumed = num_end;
        let ws = after.len() - after.trim_start().len();
        let rest = &after[ws..];
        let end = rest
            .find(|c: char| !(c.is_alphabetic() || matches!(c, '%' | '/' | '₩' | '€' | '$')))
            .unwrap_or(rest.len());
        let suffix = rest[..end].trim_end_matches('/');
        if suffix == "프로" && ws > 0 {
            continue;
        }
        if matches!(suffix, "년" | "year" | "years") && (1000.0..=9999.0).contains(&value) {
            continue;
        }
        if matches!(suffix, "조" | "만" | "억") {
            // Bare Korean multiplier without currency word is not a standalone money unit (H3).
            continue;
        }
        // `75 mg/m2`, `14 ng*h/mL`, `14 ng·h/mL`, and `14 ng×h/mL` go on past the letters.
        if rest[end..].starts_with(|c: char| {
            c.is_ascii_digit() || matches!(c, '²' | '³' | '^' | '*' | '⋅' | '·' | '×')
        }) {
            let stop = rest
                .find(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '|' | '(' | ')'))
                .unwrap_or(rest.len());
            let printed = rest[..stop].trim_end_matches(|c: char| c.is_ascii_punctuation());
            if printed.len() > suffix.len()
                && let Some((unit, divisor)) = canonical_unit(printed)
                && divisor == 1.0
                && prose_unit(&unit)
                && parse_unit(&unit).is_ok()
            {
                let end_byte = num_end + ws + printed.len();
                consumed = end_byte;
                out.push(SpannedMeasure {
                    value,
                    unit,
                    raw: text[start..end_byte].to_owned(),
                    start,
                    end: end_byte,
                });
                continue;
            }
        }
        if prose_unit(suffix) && parse_unit(suffix).is_ok() {
            let end_byte = num_end + ws + suffix.len();
            consumed = end_byte;
            let norm_unit = match suffix {
                "percent" | "퍼센트" | "프로" => "%".to_owned(),
                "퍼센트포인트" => "%p".to_owned(),
                _ => suffix.to_owned(),
            };
            out.push(SpannedMeasure {
                value,
                unit: norm_unit,
                raw: text[start..end_byte].to_owned(),
                start,
                end: end_byte,
            });
        }
    }
    out
}

pub fn extract_measures(text: &str) -> Vec<Measure> {
    extract_measures_spanned(text)
        .into_iter()
        .map(|m| Measure {
            value: m.value,
            unit: m.unit,
        })
        .collect()
}

/// Structured observations win over a repeated rendering in the sentence.
pub fn observations(st: &crate::model::Statement) -> Vec<Measure> {
    observations_from(st, extract_measures(&st.text))
}

// Reuse the text scan across observers. The qualifiers still belong to this statement.
pub(crate) fn observations_from(
    st: &crate::model::Statement,
    parsed: Vec<Measure>,
) -> Vec<Measure> {
    let Some(unit) = st.qualifiers.get("unit").filter(|u| !u.trim().is_empty()) else {
        return parsed;
    };
    let Ok(target) = parse_unit(unit) else {
        return parsed;
    };
    let value = st.qualifiers.get("value").and_then(|v| {
        let t = v.trim();
        let (value, n) = number_prefix(t)?;
        let suffix = t[n..].trim();
        if suffix.is_empty() {
            Some(value)
        } else {
            convert(
                Interval::new(value, value).ok()?,
                &parse_unit(suffix).ok()?,
                &target,
            )
            .ok()
            .map(|v| v.lo)
        }
    });
    if let Some(value) = value {
        return vec![Measure {
            value,
            unit: unit.clone(),
        }];
    }
    let compatible: Vec<_> = parsed
        .iter()
        .filter(|m| parse_unit(&m.unit).is_ok_and(|u| u.dim == target.dim))
        .cloned()
        .collect();
    if !compatible.is_empty() {
        return compatible;
    }
    let nums = crate::entail::numbers(&st.text);
    let mut numbers = nums
        .iter()
        .filter(|v| {
            ![&st.valid_from, &st.valid_to]
                .iter()
                .any(|d| d.as_ref().is_some_and(|date| date.0 == **v))
        })
        .filter_map(|v| v.trim_end_matches('%').parse::<f64>().ok())
        .filter(|n| n.is_finite());
    if parsed.is_empty()
        && let Some(value) = numbers.next()
        && numbers.next().is_none()
    {
        return vec![Measure {
            value,
            unit: unit.clone(),
        }];
    }
    parsed
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn modified_counts_keep_only_the_head() {
        for (value, head) in [
            ("31 filtered items", "items"),
            ("18 active members", "members"),
        ] {
            let crate::model::CellValue::Measure { unit, .. } = parse_measure(value).unwrap()
            else {
                panic!()
            };
            assert_eq!(unit.as_deref(), Some(head));
        }
        for text in [
            "18 active units",
            "30.0 metric units",
            "12 in total",
            "3 of 5",
            "5 percent points",
            "500glorp",
            "3 active kg",
        ] {
            assert!(parse_measure(text).is_err(), "{text}");
        }
    }

    #[test]
    fn dimensions_and_intervals() {
        let i = Interval::new(-2., 3.).unwrap();
        let j = Interval::new(4., 7.).unwrap();
        assert_eq!(i.times(j).unwrap(), Interval { lo: -14., hi: 21. });
        assert_eq!(j.divided_by(i), Err(UnitError::DivByZeroInterval));
        assert_eq!(i.minus(j).unwrap().lo, -9.);
        assert_eq!(i.plus(j).unwrap().hi, 10.);
        assert_eq!(
            parse_unit("kg*m/s^2").unwrap().dim,
            parse_unit("N").unwrap().dim
        );
        assert_eq!(
            parse_unit("kg*m^2/s^2").unwrap().dim,
            parse_unit("J").unwrap().dim
        );
        assert_eq!(
            convert(j, &parse_unit("kWh").unwrap(), &parse_unit("J").unwrap())
                .unwrap()
                .lo,
            14_400_000.
        );
        assert_eq!(
            convert(j, &parse_unit("USD").unwrap(), &parse_unit("KRW").unwrap()),
            Err(UnitError::UnitMismatch)
        );
        assert_eq!(
            parse_unit("req/s*min").unwrap().dim,
            parse_unit("req").unwrap().dim
        );
        assert!(basis_warning(Some("consumption"), Some("generation")).is_some());
    }
}
