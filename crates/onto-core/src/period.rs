//! Calendar-aware periods.
//!
//! `FY2025` and `2025` are different periods, and nothing here converts one into the other: a
//! fiscal year starts when its owner says so, and a label does not say. Every fiscal key contains
//! `FY` and no civil key does, so two keys are equal only inside one calendar.
//!
//! An expression that cannot be read as one closed period (`FY2028 onward`,
//! `annual`) is `None`. The caller keeps the text and counts it; nobody guesses.
use crate::{model::PartialDate, units};
use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cal {
    Civil,
    Fiscal,
    Delivery,
    Opaque,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    Year,
    Half(u8),
    Quarter(u8),
    Month(u8),
    Day(u8, u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Cell {
    pub cal: Cal,
    pub year: i32,
    pub part: Part,
}

/// The instant a cell ends, or a closed window from the first cell to the last one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Period {
    At(Cell),
    Over(Cell, Cell),
    Range {
        start: Cell,
        end: Cell,
    },
    SplitYear {
        cal: Cal,
        start_year: i32,
        end_year: i32,
    },
    OpaqueLabel(Label),
}

/// Verbatim non-calendar time points have no arithmetic or calendar interpretation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Label {
    Month(u32, bool),
    Day(u32, bool),
    Cycle(u32),
    SteadyState,
}

impl Label {
    fn key(self) -> String {
        let sep = |dash| if dash { "-" } else { " " };
        match self {
            Self::Month(n, dash) => format!("Month{}{n}", sep(dash)),
            Self::Day(n, dash) => format!("Day{}{n}", sep(dash)),
            Self::Cycle(n) => format!("{n}-day cycle"),
            Self::SteadyState => "steady-state".into(),
        }
    }
}

/// A period and the words that qualify it without changing it (`f`, `baseline`, `target`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parsed {
    pub period: Period,
    pub rest: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateToken {
    pub span: Range<usize>,
    pub period: Period,
}

impl Cell {
    fn new(cal: Cal, year: i32, part: Part) -> Self {
        Self { cal, year, part }
    }

    /// First and last month of the cell, counted inside its own calendar.
    fn months(self) -> (u8, u8) {
        match self.part {
            Part::Year => (1, 12),
            Part::Half(h) => (6 * h.max(1) - 5, 6 * h.max(1)),
            Part::Quarter(q) => (3 * q.max(1) - 2, 3 * q.max(1)),
            Part::Month(m) | Part::Day(m, _) => (m, m),
        }
    }

    /// The whole cell as a window. Civil quarters and halves become months, so `Q2 2026` and
    /// `2026-04..2026-06` are one period. A single day has no width and is an instant.
    fn window(self) -> Period {
        match (self.cal, self.part) {
            (_, Part::Day(..)) => Period::At(self),
            (Cal::Civil, Part::Quarter(_) | Part::Half(_)) => {
                let (a, b) = self.months();
                let month = |m| Self::new(self.cal, self.year, Part::Month(m));
                Period::Over(month(a), month(b))
            }
            _ => Period::Over(self, self),
        }
    }

    /// The cell whose end is the end of this one, written one way only.
    fn last(self) -> Self {
        let part = match (self.cal, self.part) {
            (_, Part::Day(..)) => self.part,
            (Cal::Civil, _) => {
                let m = self.months().1;
                Part::Day(m, last_day(self.year, m))
            }
            // The fourth quarter and the second half close the fiscal year itself.
            (Cal::Fiscal, Part::Quarter(4) | Part::Half(2)) => Part::Year,
            (_, p) => p,
        };
        Self { part, ..self }
    }

    fn key(self) -> String {
        let y = self.year;
        let tail = match self.part {
            Part::Year => String::new(),
            Part::Half(h) => format!("-H{h}"),
            Part::Quarter(q) => format!("-Q{q}"),
            Part::Month(m) => format!("-{m:02}"),
            Part::Day(m, d) => format!("-{m:02}-{d:02}"),
        };
        match self.cal {
            Cal::Civil => format!("{y:04}{tail}"),
            Cal::Fiscal => format!("FY{y:04}{tail}"),
            Cal::Delivery => format!("DY{y:04}{tail}"),
            Cal::Opaque => String::new(),
        }
    }
}

fn last_day(year: i32, month: u8) -> u8 {
    (28..=31)
        .rev()
        .find(|d| {
            PartialDate(format!("{year:04}-{month:02}-{d:02}"))
                .to_end_ts()
                .is_some()
        })
        .unwrap_or(28)
}

impl Period {
    /// One text per period, readable back by [`parse_key`]. Civil keys look as they did in v3.0.
    pub fn key(&self) -> String {
        match self {
            Self::At(c) if c.cal == Cal::Civil => c.last().key(),
            Self::At(c) => format!("end-{}", c.last().key()),
            Self::Over(a, b) if a == b => a.key(),
            Self::Over(a, b) | Self::Range { start: a, end: b } => {
                format!("{}..{}", a.key(), b.key())
            }
            Self::SplitYear {
                cal,
                start_year,
                end_year,
            } => {
                let label = match cal {
                    Cal::Fiscal => "FY ",
                    Cal::Delivery => "DY ",
                    _ => "",
                };
                format!("{label}{start_year:04}/{:02}", end_year % 100)
            }
            Self::OpaqueLabel(label) => label.key(),
        }
    }

    /// Four-digit year, or zero for a label. Only calendar periods admit arithmetic.
    pub fn year(&self) -> i32 {
        match self {
            Self::SplitYear { start_year, .. } => *start_year,
            Self::OpaqueLabel(_) => 0,
            Self::At(c) | Self::Over(c, _) | Self::Range { start: c, .. } => c.year,
        }
    }

    /// Does the period begin or end in `year`?
    pub(crate) fn touches_year(&self, year: i32) -> bool {
        match self {
            Self::At(c) => c.year == year,
            Self::Over(a, b) | Self::Range { start: a, end: b } => a.year == year || b.year == year,
            Self::SplitYear { .. } | Self::OpaqueLabel(_) => false,
        }
    }

    pub fn cal(&self) -> Cal {
        match self {
            Self::At(c) | Self::Over(c, _) | Self::Range { start: c, .. } => c.cal,
            Self::SplitYear { cal, .. } => *cal,
            Self::OpaqueLabel(_) => Cal::Opaque,
        }
    }

    pub fn is_calendar(&self) -> bool {
        !matches!(self, Self::SplitYear { .. } | Self::OpaqueLabel(_))
    }

    pub fn is_instant(&self) -> bool {
        matches!(self, Self::At(_))
    }

    /// The year this window covers exactly, if it is one whole year.
    pub fn whole_year(&self) -> Option<i32> {
        match self {
            Self::Over(a, b) if a == b && a.part == Part::Year => Some(a.year),
            _ => None,
        }
    }

    /// The instant a window ends, in its own calendar. An instant has no window to close.
    pub fn closing(&self) -> Option<Self> {
        match self {
            Self::At(_) | Self::SplitYear { .. } | Self::OpaqueLabel(_) => None,
            Self::Over(_, b) | Self::Range { end: b, .. } => Some(Self::At(b.last())),
        }
    }

    /// Order of beginnings. Meaningful only between two periods of one calendar.
    pub(crate) fn begins(&self) -> (i32, u8, u8) {
        let c = match self {
            Self::At(c) | Self::Over(c, _) | Self::Range { start: c, .. } => c,
            Self::SplitYear { .. } | Self::OpaqueLabel(_) => return (0, 0, 0),
        };
        let day = match c.part {
            Part::Day(_, d) => d,
            _ => 1,
        };
        (c.year, c.months().0, day)
    }
}

// ───────────────────────── Scanner ─────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reading {
    Is(Period),
    /// A split or open year such as `2024/25`, `1Q25` or `1990s`: a date, but not one closed period.
    Open,
    /// A quarter or a month without its year.
    Bare,
}

struct Mention {
    span: Range<usize>,
    reading: Reading,
}

const MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

/// Byte cursor over the text being scanned. All methods take a position and return the next one.
struct Scan<'a>(&'a str);

/// Short and long labels of the two calendars; a longer label stands before its own prefix.
const LABELS: [(Cal, &[&str], &[&str]); 2] = [
    (Cal::Fiscal, &["FYE", "FY"], &["fiscal", "financial year"]),
    (Cal::Civil, &["CY"], &["calendar"]),
];

impl Scan<'_> {
    fn rest(&self, i: usize) -> &str {
        self.0.get(i..).unwrap_or_default()
    }
    fn byte(&self, i: usize) -> Option<u8> {
        self.0.as_bytes().get(i).copied()
    }
    fn digit(&self, i: usize) -> bool {
        self.byte(i).is_some_and(|b| b.is_ascii_digit())
    }
    fn alnum(&self, i: usize) -> bool {
        self.byte(i).is_some_and(|b| b.is_ascii_alphanumeric())
    }
    /// `word` at `i`, ASCII case aside.
    fn lit(&self, i: usize, word: &str) -> Option<usize> {
        let end = i + word.len();
        self.0
            .get(i..end)
            .filter(|t| t.eq_ignore_ascii_case(word))
            .map(|_| end)
    }
    fn any(&self, i: usize, words: &[&str]) -> Option<usize> {
        words.iter().find_map(|w| self.lit(i, w))
    }
    /// At most one separator out of `set`.
    fn skip(&self, i: usize, set: &[char]) -> usize {
        let next = self.rest(i).chars().next();
        i + next.filter(|c| set.contains(c)).map_or(0, char::len_utf8)
    }
    /// A run of exactly `n` digits.
    fn number(&self, i: usize, n: usize) -> Option<(u32, usize)> {
        let end = i + n;
        let run = self.0.get(i..end)?;
        (run.bytes().all(|b| b.is_ascii_digit()) && !self.digit(end))
            .then(|| run.parse().ok())
            .flatten()
            .map(|v| (v, end))
    }
    fn year4(&self, i: usize) -> Option<(i32, usize)> {
        let (y, end) = self.number(i, 4)?;
        (1500..=2500).contains(&y).then_some((y as i32, end))
    }
    /// Two digits after a calendar label, with the POSIX pivot (00 to 68 are 20yy).
    fn year2(&self, i: usize) -> Option<(i32, usize)> {
        let (y, end) = self.number(i, 2)?;
        Some((y as i32 + if y <= 68 { 2000 } else { 1900 }, end))
    }

    /// `/25`, `-25`, `/2025` right after a year: a year that is split over two. `2023-2025` in
    /// civil years is a range of two readable years instead.
    fn split_year(&self, cal: Cal, i: usize) -> Option<usize> {
        let at = self.skip(i, &['/', '-', '–', '—']);
        if at == i {
            return None;
        }
        let whole = cal == Cal::Fiscal || self.byte(i) == Some(b'/');
        self.number(at, 2)
            .or_else(|| whole.then(|| self.number(at, 4)).flatten())
            .map(|(_, end)| end)
    }

    /// `Q1` or `H2`, ending at a word boundary.
    fn part(&self, i: usize) -> Option<(Part, usize)> {
        let n = self.byte(i + 1)?;
        let part = match (self.byte(i)?.to_ascii_uppercase(), n) {
            (b'Q', b'1'..=b'4') => Part::Quarter(n - b'0'),
            (b'H', b'1' | b'2') => Part::Half(n - b'0'),
            _ => return None,
        };
        (!self.digit(i + 2)).then_some((part, i + 2))
    }

    /// `FY2025`, `FY25`, `fiscal year 2025`, `CY2025`, `calendar 2025`: calendar, year, and
    /// whether the label itself names the end of the year.
    fn labelled_year(&self, i: usize) -> Option<(Cal, i32, bool, usize)> {
        for (cal, short, long) in LABELS {
            if let Some(tag) = self.any(i, short) {
                let at = self.skip(tag, &[' ', '\u{a0}', '-', '\'', '’']);
                return self
                    .year4(at)
                    .or_else(|| self.year2(at))
                    // `FY 12.5%` and `FY 12 MW` are amounts of some fiscal year.
                    .filter(|(_, end)| {
                        !self.goes_on(*end) && (at == tag || !self.counts_something(*end))
                    })
                    .map(|(y, end)| (cal, y, false, end));
            }
            if let Some(at) = self.any(i, long) {
                let ends = self
                    .any(at, &[" year-end", " year end", "-end", " end"])
                    .filter(|e| !self.alnum(*e));
                let at = ends
                    .or_else(|| {
                        let year = self.any(at, &[" years", " year", "-year"]).unwrap_or(at);
                        self.any(year, &[" ended", " ending"]).or(Some(year))
                    })
                    .unwrap_or(at);
                let at = self.skip(at, &[' ', '\u{a0}']);
                return self.year4(at).map(|(y, end)| (cal, y, ends.is_some(), end));
            }
        }
        None
    }

    /// Does the number ending at `i` continue as a decimal or a percentage?
    fn goes_on(&self, i: usize) -> bool {
        let next = self.rest(i);
        next.starts_with('%') || (next.starts_with(['.', ',']) && self.digit(i + 1))
    }

    /// `Fiscal Q3 2025`: the label governs a quarter that stands between it and the year. `FYE
    /// March 2025` says when a fiscal year ends, which names no period in either calendar.
    fn labelled_part(&self, i: usize) -> Option<(Reading, usize)> {
        for (cal, short, long) in LABELS {
            let Some(tag) = self.any(i, short).or_else(|| self.any(i, long)) else {
                continue;
            };
            let at = self.skip(tag, &[' ', '\u{a0}']);
            if at == tag {
                continue;
            }
            if cal == Cal::Fiscal
                && self.lit(i, "FYE").is_some()
                && let Some((_, end)) = self.month_first(at)
            {
                return Some((Reading::Open, end));
            }
            let (reading, end) = self.quarter_first(at)?;
            let reading = match reading {
                Reading::Is(Period::Over(..)) => {
                    let (part, year) = self.part_and_year(at)?;
                    Reading::Is(Cell::new(cal, year, part).window())
                }
                other => other,
            };
            return Some((reading, end));
        }
        None
    }

    /// What may follow a year: a split year, a quarter, one estimate letter, or a boundary.
    fn finish_year(&self, cal: Cal, year: i32, end: usize) -> Option<(Reading, usize)> {
        if let Some(split) = self.consecutive(cal, year, end) {
            return Some(split);
        }
        if let Some(to) = self.split_year(cal, end) {
            return Some((Reading::Open, to));
        }
        let at = self.skip(end, &[' ', '-', ':']);
        if let Some((part, to)) = self.part(at)
            && !self.alnum(to)
        {
            return Some((Reading::Is(Cell::new(cal, year, part).window()), to));
        }
        self.bounded(end)
            .then(|| (Reading::Is(Cell::new(cal, year, Part::Year).window()), end))
    }

    /// A word ends here, or a single estimate letter does (`2025E`, `FY2026f`).
    fn bounded(&self, i: usize) -> bool {
        let estimate = self
            .byte(i)
            .is_some_and(|b| matches!(b.to_ascii_lowercase(), b'e' | b'f' | b'p' | b'a'));
        !self.alnum(i) || (estimate && !self.alnum(i + 1))
    }

    fn labelled(&self, i: usize) -> Option<(Reading, usize)> {
        let Some((cal, year, ends, end)) = self.labelled_year(i) else {
            return self.labelled_part(i);
        };
        let (reading, to) = self.finish_year(cal, year, end)?;
        Some((if ends { at_end(reading) } else { reading }, to))
    }

    /// Part and civil year of an expression that [`Self::quarter_first`] has already read.
    fn part_and_year(&self, i: usize) -> Option<(Part, i32)> {
        let (part, end) = self.quarter_words(i)?;
        let at = self.skip(end, &[' ', '\u{a0}', '-', '/', '\'', '’']);
        let at = self.any(at, &["of the ", "of "]).unwrap_or(at);
        let year = self.labelled_year(at).map(|(_, y, _, _)| y);
        Some((part, year.or_else(|| self.year4(at).map(|(y, _)| y))?))
    }

    /// `Q1 FY2026`, `Q1 2026`, `1Q25`, `first quarter of 2025`, or a quarter with no year.
    fn quarter_first(&self, i: usize) -> Option<(Reading, usize)> {
        let (part, end) = self.quarter_words(i)?;
        self.quarter_year(part, end)
    }

    fn quarter_words(&self, i: usize) -> Option<(Part, usize)> {
        let worded = ["first", "second", "third", "fourth"]
            .iter()
            .zip(1u8..)
            .find_map(|(w, n)| {
                let at = self.lit(i, w)?;
                let at = self.skip(at, &[' ', '-']);
                let half = (n <= 2).then(|| self.lit(at, "half")).flatten();
                self.lit(at, "quarter")
                    .map(|end| (Part::Quarter(n), end))
                    .or_else(|| half.map(|end| (Part::Half(n), end)))
            });
        let digit_first = || {
            let n = self.byte(i)?;
            let part = match (n, self.byte(i + 1)?.to_ascii_uppercase()) {
                (b'1'..=b'4', b'Q') => Part::Quarter(n - b'0'),
                (b'1' | b'2', b'H') => Part::Half(n - b'0'),
                _ => return None,
            };
            Some((part, i + 2))
        };
        worded.or_else(|| self.part(i)).or_else(digit_first)
    }

    fn quarter_year(&self, part: Part, end: usize) -> Option<(Reading, usize)> {
        let at = self.skip(end, &[' ', '\u{a0}', '-', '/', '\'', '’']);
        let at = self.any(at, &["of the ", "of "]).unwrap_or(at);
        if let Some((cal, year, false, to)) = self.labelled_year(at) {
            return self
                .bounded(to)
                .then(|| (Reading::Is(Cell::new(cal, year, part).window()), to));
        }
        if let Some((year, to)) = self.year4(at)
            && self.bounded(to)
        {
            return Some((Reading::Is(Cell::new(Cal::Civil, year, part).window()), to));
        }
        // `4Q23` does not say which calendar it counts in.
        if let Some((_, to)) = self.number(at, 2)
            && self.bounded(to)
            && at <= end + 1
            && !self.rest(end).starts_with(' ')
        {
            return Some((Reading::Open, to));
        }
        (matches!(part, Part::Quarter(_)) && !self.alnum(end)).then_some((Reading::Bare, end))
    }

    fn month_name(&self, i: usize) -> Option<(u8, usize, bool)> {
        MONTHS.iter().zip(1u8..).find_map(|(name, m)| {
            let (end, full) = self
                .lit(i, name)
                .map(|end| (end, true))
                .or_else(|| {
                    (m == 9)
                        .then(|| self.lit(i, "sept"))
                        .flatten()
                        .map(|e| (e, false))
                })
                .or_else(|| self.lit(i, &name[..3]).map(|end| (end, false)))?;
            (!self.byte(end).is_some_and(|b| b.is_ascii_alphabetic())).then_some((m, end, full))
        })
    }

    /// `December 31, 2025`, `Dec 31, 25`, `Dec. 2025`, or a month with no year.
    fn month_first(&self, i: usize) -> Option<(Reading, usize)> {
        let (month, name_end, full) = self.month_name(i)?;
        let at = self.skip(name_end, &['.', ',', '-']);
        let at = self.skip(at, &[' ', '\u{a0}']);
        if let Some((y, end)) = self.year4(at)
            && self.bounded(end)
        {
            let cell = Cell::new(Cal::Civil, y, Part::Month(month));
            return Some((Reading::Is(cell.window()), end));
        }
        if let Some((d, day_end)) = self.day(at) {
            let comma = self.skip(day_end, &[',']);
            let y_at = self.skip(comma, &[' ', '\u{a0}']);
            let year = self.year4(y_at).or_else(|| {
                (comma > day_end)
                    .then(|| self.year2(y_at))
                    .flatten()
                    .filter(|(_, end)| self.closes_short_date(*end))
            });
            if let Some((y, end)) = year
                && let Some(p) = civil_day(y, month, d)
            {
                return Some((Reading::Is(p), end));
            }
            return Some((Reading::Bare, day_end));
        }
        // `may` and `march` are also verbs, and `May` opens many sentences.
        let named = full && month != 5 && self.byte(i).is_some_and(|b| b.is_ascii_uppercase());
        named.then_some((Reading::Bare, name_end))
    }

    /// `Dec 31, 25` ends a date only when no counted noun follows (`On Dec 31, 25 units ...`).
    fn closes_short_date(&self, end: usize) -> bool {
        let next = self.rest(end);
        let number_goes_on = next.starts_with('%')
            || (next.starts_with(['.', ',']) && self.digit(end + 1))
            || self.alnum(end);
        let word_follows = next
            .strip_prefix(' ')
            .is_some_and(|n| n.starts_with(char::is_alphanumeric));
        !number_goes_on && (!word_follows || self.month_name(end + 1).is_some())
    }

    fn day(&self, i: usize) -> Option<(u8, usize)> {
        let (d, end) = self.number(i, 2).or_else(|| self.number(i, 1))?;
        let end = self.any(end, &["st", "nd", "rd", "th"]).unwrap_or(end);
        ((1..=31).contains(&d) && !self.alnum(end)).then_some((d as u8, end))
    }

    /// `31 December 2025`.
    fn day_first(&self, i: usize) -> Option<(Reading, usize)> {
        let (d, end) = self.day(i)?;
        let at = self.any(end, &[" of ", " ", "-"])?;
        let (month, name_end, _) = self.month_name(at)?;
        let at = self.skip(name_end, &['.', ',', '-']);
        let at = self.skip(at, &[' ', '\u{a0}']);
        let (y, end) = self.year4(at)?;
        civil_day(y, month, d).map(|p| (Reading::Is(p), end))
    }

    /// A date that starts with its four-digit year.
    fn year_first(&self, i: usize) -> Option<(Reading, usize)> {
        let (y, end) = self.year4(i)?;
        if let Some(split) = self.consecutive(Cal::Civil, y, end) {
            return Some(split);
        }
        let civil = |part| Reading::Is(Cell::new(Cal::Civil, y, part).window());
        let fiscal = [
            " fiscal years",
            " fiscal year",
            " financial years",
            " financial year",
            " fiscal",
        ];
        if let Some(to) = self.any(end, &fiscal).filter(|to| !self.alnum(*to)) {
            return Some((
                Reading::Is(Cell::new(Cal::Fiscal, y, Part::Year).window()),
                to,
            ));
        }
        for sep in ['-', '/', '.'] {
            if self.byte(end) != Some(sep as u8) {
                continue;
            }
            let Some((m, month_end)) = self.number(end + 1, 2) else {
                continue;
            };
            if !(1..=12).contains(&m) {
                continue;
            }
            if self.byte(month_end) == Some(sep as u8)
                && let Some((d, day_end)) = self.number(month_end + 1, 2)
                && let Some(p) = civil_day(y, m as u8, d as u8)
            {
                return Some((Reading::Is(p), day_end));
            }
            // `2024.08` is a month in many Asian texts; `2450.08` is a number.
            let plausible = sep != '.' || (1900..=2100).contains(&y);
            if plausible && !self.alnum(month_end) {
                return Some((civil(Part::Month(m as u8)), month_end));
            }
        }
        if let Some(found) = self.cjk(y, end) {
            return Some(found);
        }
        if self.goes_on(end) {
            return None;
        }
        // `1990s` is a decade.
        if self.lit(end, "s").is_some_and(|e| !self.alnum(e)) {
            return Some((Reading::Open, end + 1));
        }
        if self.counts_something(end) {
            return None;
        }
        self.finish_year(Cal::Civil, y, end)
    }

    /// `2000 MW` is an amount. Single letters are left alone: `In 2024 A ...` is a year.
    fn counts_something(&self, end: usize) -> bool {
        let next = self.rest(end);
        if next.starts_with('%') {
            return true;
        }
        let word = next.strip_prefix([' ', '\u{a0}']).unwrap_or_default();
        let len = word
            .find(|c: char| !(c.is_ascii_alphabetic() || c == '/'))
            .unwrap_or(word.len());
        let word = &word[..len];
        len >= 2 && !matches!(word, "year" | "years" | "yr") && units::prose_unit(word)
    }

    /// Korean and Japanese dates: `2025년 3월 5일`, `2025年度`, `2025 회계연도`, `2025년 3분기`.
    fn cjk(&self, y: i32, end: usize) -> Option<(Reading, usize)> {
        let cell = |cal, part| Reading::Is(Cell::new(cal, y, part).window());
        let gap = self.skip(end, &[' ']);
        if let Some(to) = self
            .any(gap, &["회계연도", "회계년도"])
            .or_else(|| self.any(end, &["年度", "년 회계연도"]))
        {
            let year = cell(Cal::Fiscal, Part::Year);
            return Some(self.closed(year, to));
        }
        let at = self.any(end, &["년도", "년", "年"])?;
        let gap = self.skip(at, &[' ']);
        for (word, part) in [("상반기", Part::Half(1)), ("하반기", Part::Half(2))] {
            if let Some(to) = self.lit(gap, word) {
                return Some((cell(Cal::Civil, part), to));
            }
        }
        if let Some((n, to)) = self.number(gap, 2).or_else(|| self.number(gap, 1)) {
            if (1..=4).contains(&n)
                && let Some(to) = self.lit(to, "분기")
            {
                return Some((cell(Cal::Civil, Part::Quarter(n as u8)), to));
            }
            if (1..=12).contains(&n)
                && let Some(to) = self.any(to, &["월", "月"])
            {
                let day_at = self.skip(to, &[' ']);
                if let Some((d, d_end)) = self.number(day_at, 2).or_else(|| self.number(day_at, 1))
                    && let Some(d_end) = self.any(d_end, &["일", "日"])
                    && let Some(p) = civil_day(y, n as u8, d as u8)
                {
                    return Some((Reading::Is(p), d_end));
                }
                return Some(self.closed(cell(Cal::Civil, Part::Month(n as u8)), to));
            }
        }
        Some(self.closed(cell(Cal::Civil, Part::Year), at))
    }

    /// `말` and `末` turn the period just read into its last instant.
    fn closed(&self, reading: Reading, at: usize) -> (Reading, usize) {
        let gap = self.skip(at, &[' ']);
        match self.lit(gap, "말").or_else(|| self.lit(at, "末")) {
            Some(to) => (at_end(reading), to),
            None => (reading, at),
        }
    }

    fn consecutive(&self, cal: Cal, year: i32, end: usize) -> Option<(Reading, usize)> {
        let at = self.skip(end, &['/', '-']);
        if at == end {
            return None;
        }
        let (yy, to) = self.number(at, 2)?;
        if yy as i32 != (year + 1) % 100
            || !self.bounded(to)
            || (self.rest(to).starts_with(['-', '/']) && self.digit(to + 1))
            || self.goes_on(to)
        {
            return None;
        }
        Some((
            Reading::Is(Period::SplitYear {
                cal,
                start_year: year,
                end_year: year + 1,
            }),
            to,
        ))
    }

    fn timepoint(&self, i: usize) -> Option<(Reading, usize)> {
        let found = |label, end| {
            (!self.alnum(end)).then_some((Reading::Is(Period::OpaqueLabel(label)), end))
        };
        if let Some(end) = self.lit(i, "steady-state") {
            return found(Label::SteadyState, end);
        }
        let index = |at| (1..=6).find_map(|size| self.number(at, size));
        if let Some(at) = self.any(i, &["Month", "Day"]) {
            let start = self.skip(at, &[' ', '-']);
            if at == start {
                return None;
            }
            let (n, end) = index(start)?;
            let dash = self.byte(at) == Some(b'-');
            if n >= 1500 || self.goes_on(end) {
                return None;
            }
            return found(
                if at - i == 5 {
                    Label::Month(n, dash)
                } else {
                    Label::Day(n, dash)
                },
                end,
            );
        }
        if self.digit(i) {
            let (n, end) = index(i)?;
            return found(Label::Cycle(n), self.lit(end, "-day cycle")?);
        }
        None
    }

    /// The date expression that starts exactly at `i`.
    fn mention(&self, i: usize) -> Option<(Reading, usize)> {
        if let Some(t) = self.timepoint(i) {
            return Some(t);
        }
        if let Some(tag) = self.lit(i, "DY")
            && let Some((y, end)) = self.year4(self.skip(tag, &[' ']))
        {
            return self
                .consecutive(Cal::Delivery, y, end)
                .or(Some((Reading::Open, end)));
        }
        if let Some(at) = self.any(
            i,
            &[
                "year-end ",
                "end of the ",
                "end of ",
                "end-of-",
                "end-",
                "end ",
            ],
        ) && let Some((reading, to)) = self.plain(at)
            && reading != Reading::Bare
        {
            return Some((at_end(reading), to));
        }
        let (reading, to) = self.plain(i)?;
        if let Some(end) = self.any(to, &["-end", " year-end", " year end"])
            && !self.alnum(end)
        {
            return Some((at_end(reading), end));
        }
        Some((reading, to))
    }

    fn plain(&self, i: usize) -> Option<(Reading, usize)> {
        self.labelled(i)
            .or_else(|| self.quarter_first(i))
            .or_else(|| self.month_first(i))
            .or_else(|| self.day_first(i))
            .or_else(|| self.year_first(i))
    }

    /// Can a date start at `i`, judging by what stands left of it?
    fn opens(&self, i: usize) -> bool {
        let before = &self.0[..i];
        let mut back = before.chars().rev();
        let (prev, far) = (back.next(), back.next());
        let glued = match prev {
            None => false,
            Some(c) if c.is_ascii_alphanumeric() || c == '_' => true,
            Some('.' | ',') => far.is_some_and(|c| c.is_ascii_digit()),
            Some('$' | '€' | '₩' | '¥' | '£') => true,
            // ` -2024` is a negative number, `mid-2024` and `2023-2024` are not.
            Some('-') => self.digit(i) && !far.is_some_and(char::is_alphanumeric),
            _ => false,
        };
        !glued && !(self.digit(i) && units::code_before(self.0, i).is_some())
    }
}

fn at_end(r: Reading) -> Reading {
    match r {
        Reading::Is(p) => Reading::Is(p.closing().unwrap_or(p)),
        other => other,
    }
}

fn civil_day(y: i32, m: u8, d: u8) -> Option<Period> {
    PartialDate(format!("{y:04}-{m:02}-{d:02}"))
        .to_end_ts()
        .map(|_| Period::At(Cell::new(Cal::Civil, y, Part::Day(m, d))))
}

/// `FY2024 and 2025`, `2024 and 2025 fiscal years`: the bare year most likely shares the label of
/// its neighbour, but the text does not say so. It names no period of either calendar.
fn share_label(text: &str, out: &mut [Mention]) {
    let joined = |a: &Mention, b: &Mention| {
        let between = text[a.span.end..b.span.start].trim().to_lowercase();
        let after_comma = between.strip_prefix(',').map(str::trim_start);
        after_comma == Some("")
            || matches!(
                after_comma.unwrap_or(&between),
                "and"
                    | "&"
                    | "or"
                    | "to"
                    | "through"
                    | "vs"
                    | "vs."
                    | "versus"
                    | "-"
                    | "–"
                    | "—"
                    | "및"
                    | "~"
            )
    };
    let bare = |m: &Mention| {
        matches!(m.reading, Reading::Is(p) if p.cal() == Cal::Civil && p.whole_year().is_some())
            && text[m.span.clone()].bytes().all(|b| b.is_ascii_digit())
    };
    let fiscal = |m: &Mention| matches!(m.reading, Reading::Is(p) if p.cal() == Cal::Fiscal);
    let mut carried = false;
    for i in 0..out.len() {
        let linked = carried && i > 0 && joined(&out[i - 1], &out[i]);
        if linked && bare(&out[i]) {
            out[i].reading = Reading::Open;
        } else {
            carried = fiscal(&out[i]);
        }
    }
    for i in (1..out.len()).rev() {
        let trailing = fiscal(&out[i]) && text[out[i].span.clone()].starts_with(char::is_numeric);
        let mut k = i;
        while trailing && k > 0 && bare(&out[k - 1]) && joined(&out[k - 1], &out[k]) {
            k -= 1;
            out[k].reading = Reading::Open;
        }
    }
}

fn scan(text: &str) -> Vec<Mention> {
    let s = Scan(text);
    let mut out = Vec::new();
    let mut next = 0;
    for (i, c) in text.char_indices() {
        if i < next || !c.is_ascii_alphanumeric() || !s.opens(i) {
            continue;
        }
        if let Some((reading, end)) = s.mention(i) {
            next = end;
            out.push(Mention {
                span: i..end,
                reading,
            });
        }
    }
    share_label(text, &mut out);
    out
}

/// Every readable date in `text`, in order. This is the only date scanner of the kernel.
pub fn date_tokens(text: &str) -> Vec<DateToken> {
    // The original prose API leaves compact fiscal slash expressions open.
    // Explicitly stated v5 fields and the grounding scanner can resolve them.
    tokens(text)
        .into_iter()
        .filter(|d| !compact_fiscal(&text[d.span.clone()]))
        .collect()
}

fn compact_fiscal(raw: &str) -> bool {
    raw.get(..2).is_some_and(|p| p.eq_ignore_ascii_case("FY"))
        && raw.as_bytes().get(2).is_some_and(u8::is_ascii_digit)
        && raw.as_bytes().get(6) == Some(&b'/')
}

pub(crate) fn tokens(text: &str) -> Vec<DateToken> {
    scan(text)
        .into_iter()
        .filter_map(|m| match m.reading {
            Reading::Is(period) => Some(DateToken {
                span: m.span,
                period,
            }),
            _ => None,
        })
        .collect()
}

/// Does `text` date itself in any way, including forms that name no single period (`FY2024/25`,
/// `Q3`)? Wider than [`date_tokens`] on purpose: it decides when a period may *not* be borrowed.
pub fn mentions_date(text: &str) -> bool {
    !scan(text).is_empty()
}

/// The readable dates of `text`, and whether it also dates itself in a form that names no single
/// period. A header such as `2025 | Q1` must not lend `2025` to a quarterly number.
pub(crate) fn read_dates(text: &str) -> (Vec<DateToken>, bool) {
    if (text.contains("..") || text.trim().len() == 9)
        && let Some(parsed) = parse_stated(text)
        && matches!(parsed.period, Period::Range { .. })
        && parsed.rest.is_empty()
    {
        let start = text.len() - text.trim_start().len();
        return (
            vec![DateToken {
                span: start..start + text.trim().len(),
                period: parsed.period,
            }],
            false,
        );
    }
    let vague = scan(text)
        .iter()
        .any(|m| !matches!(m.reading, Reading::Is(_)));
    (tokens(text), vague)
}

/// A year that names no single period (`2024/25`, `1Q25`) stands in `text`.
pub(crate) fn names_open_year(text: &str) -> bool {
    scan(text).iter().any(|m| m.reading == Reading::Open)
}

/// `text` as a civil calendar reads it: fiscal and split years are blank, short and worded civil
/// dates are written in ISO form, everything else is untouched.
pub(crate) fn civil_view(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for m in scan(text) {
        let shown = match m.reading {
            Reading::Is(p) if p.cal() == Cal::Civil && p.is_calendar() => p.key(),
            Reading::Is(_) | Reading::Open => " ".into(),
            Reading::Bare => continue,
        };
        out.push_str(&text[at..m.span.start]);
        out.push_str(&shown);
        at = m.span.end;
    }
    out.push_str(&text[at..]);
    out
}

/// Words after a period that leave one of its ends open.
const OPEN_WORDS: [&str; 20] = [
    "onward", "onwards", "forward", "beyond", "later", "after", "before", "since", "until", "till",
    "through", "to", "and", "or", "이후", "이전", "부터", "까지", "以降", "以前",
];

/// Read one period field. `None` when it is not exactly one closed period.
pub fn parse(raw: &str) -> Option<Parsed> {
    // Preserve the v3.1 public parser's abstention on compact fiscal slash labels
    // and bare hyphenated short-year ranges outside the month grammar.
    let trimmed = raw.trim();
    if compact_fiscal(trimmed)
        || (trimmed.len() == 7
            && trimmed.as_bytes()[4] == b'-'
            && trimmed
                .get(5..)
                .is_some_and(|suffix| suffix.parse::<u8>().is_ok_and(|n| n > 12)))
    {
        return None;
    }
    parse_stated(raw)
}

/// Decode our own canonical key. Unlike raw observer text, a civil split
/// year is always slash-separated here. December 2011 keeps the legacy
/// month key 2011-12, even though an observer writing 2011-12 means a split.
pub(crate) fn parse_key(raw: &str) -> Option<Parsed> {
    month_key(raw).or_else(|| parse_stated(raw))
}

fn month_key(raw: &str) -> Option<Parsed> {
    if raw.len() == 7
        && raw.as_bytes()[4] == b'-'
        && let (Ok(year), Ok(month)) = (raw.get(..4)?.parse::<i32>(), raw.get(5..)?.parse::<u8>())
        && raw.get(..4)?.bytes().all(|c| c.is_ascii_digit())
        && (1..=12).contains(&month)
    {
        return Some(Parsed {
            period: Cell::new(Cal::Civil, year, Part::Month(month)).window(),
            rest: String::new(),
        });
    }
    None
}

/// Full v5 grammar for a stated field. It recognizes consecutive split years before months.
pub fn parse_stated(raw: &str) -> Option<Parsed> {
    let raw = raw.trim();
    let raw = ["as of ", "as at "]
        .iter()
        .find_map(|p| Scan(raw).lit(0, p))
        .map_or(raw, |i| raw[i..].trim_start());
    let years = raw.split_once('-').filter(|(a, b)| {
        a.len() == 4 && b.len() == 4 && a.bytes().chain(b.bytes()).all(|c| c.is_ascii_digit())
    });
    if let Some((a, b)) = raw.split_once("..").or(years) {
        // Paired ISO month endpoints are unambiguous, even in the years
        // where an isolated YYYY-MM has exactly the form of a split year.
        let (a, b) = match (month_key(a.trim()), month_key(b.trim())) {
            (Some(start), Some(end)) => (start, end),
            _ => (single(a)?, single(b)?),
        };
        let (Some(from), Some(to)) = (edge(&a.period), edge(&b.period)) else {
            return None;
        };
        let period = Period::Range {
            start: from.0,
            end: to.1,
        };
        let ordered = a.period.begins() <= b.period.begins();
        return (from.0.cal == to.1.cal && ordered && a.rest.is_empty()).then(|| Parsed {
            // `2024-03-05..2024-03-05` is that day.
            period: if from.0 == to.1 { a.period } else { period },
            rest: b.rest,
        });
    }
    single(raw)
}

/// First and last cell of one end of a range. `end-FY2024` is not a place where a window starts.
fn edge(p: &Period) -> Option<(Cell, Cell)> {
    match *p {
        Period::Over(a, b) | Period::Range { start: a, end: b } => Some((a, b)),
        Period::SplitYear { .. } | Period::OpaqueLabel(_) => None,
        Period::At(c) => (c.cal == Cal::Civil).then_some((c, c)),
    }
}

fn single(raw: &str) -> Option<Parsed> {
    let raw = raw.trim();
    let (Reading::Is(period), end) = Scan(raw).mention(0)? else {
        return None;
    };
    let rest = raw[end..].trim();
    if rest.starts_with(['/', '~', '–', '—']) {
        return None;
    }
    let rest = rest
        .trim_start_matches(['-', '(', ',', ':', '_', ' '])
        .trim_end_matches([')', ' ']);
    let words: Vec<String> = rest.split_whitespace().map(str::to_lowercase).collect();
    let closed = !raw[end..].trim().ends_with(['+', '-'])
        && words.len() <= 4
        && !words.iter().any(|w| OPEN_WORDS.contains(&w.as_str()))
        && !mentions_date(rest);
    closed.then(|| Parsed {
        period,
        rest: rest.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(raw: &str) -> Option<String> {
        parse(raw).map(|p| p.period.key())
    }

    #[test]
    fn normal_forms_read_back_from_their_own_key() {
        for (raw, want) in [
            ("2025", "2025"),
            ("CY2025", "2025"),
            ("CY25", "2025"),
            ("calendar year 2025", "2025"),
            ("2025년", "2025"),
            ("2025-03", "2025-03"),
            ("March 2025", "2025-03"),
            ("2025년 3월", "2025-03"),
            ("2026-Q2", "2026-04..2026-06"),
            ("Q2 CY2026", "2026-04..2026-06"),
            ("second quarter of 2026", "2026-04..2026-06"),
            ("2025년 3분기", "2025-07..2025-09"),
            ("H1 2025", "2025-01..2025-06"),
            ("end-CY2025", "2025-12-31"),
            ("end of 2025", "2025-12-31"),
            ("2025년 말", "2025-12-31"),
            ("Dec 31, 25", "2025-12-31"),
            ("31 December 2025", "2025-12-31"),
            ("December 31st, 2025", "2025-12-31"),
            ("2025-12-31", "2025-12-31"),
            ("as of 2025-12-31", "2025-12-31"),
            ("end-February 2024", "2024-02-29"),
            ("FY25", "FY2025"),
            ("FY 2025", "FY2025"),
            ("fiscal 2025", "FY2025"),
            ("fiscal year 2025", "FY2025"),
            ("2025年度", "FY2025"),
            ("2025 회계연도", "FY2025"),
            ("2025회계연도", "FY2025"),
            ("Q1 FY2026", "FY2026-Q1"),
            ("FY26Q1", "FY2026-Q1"),
            ("end-FY25", "end-FY2025"),
            ("fiscal year-end 2025", "end-FY2025"),
            ("2025年度末", "end-FY2025"),
            ("end-Q4 FY2025", "end-FY2025"),
            ("end-FY2026-Q1", "end-FY2026-Q1"),
            ("FY2023..FY2025", "FY2023..FY2025"),
            ("2024-01-01..2024-12-31", "2024-01-01..2024-12-31"),
            ("2024..2024", "2024"),
            ("FY99", "FY1999"),
        ] {
            assert_eq!(key(raw).as_deref(), Some(want), "{raw}");
            assert_eq!(key(want).as_deref(), Some(want), "round trip of {want}");
            assert_eq!(want.contains("FY"), key(raw).unwrap().contains("FY"));
        }
    }

    #[test]
    fn qualifiers_stay_and_open_expressions_are_not_guessed() {
        for (raw, want, rest) in [
            ("FY2026f", "FY2026", "f"),
            ("2025E", "2025", "E"),
            ("FY2026 baseline", "FY2026", "baseline"),
            ("2025 (target)", "2025", "target"),
            ("2025p", "2025", "p"),
        ] {
            let p = parse(raw).unwrap();
            assert_eq!((p.period.key().as_str(), p.rest.as_str()), (want, rest));
        }
        for raw in [
            "FY2024/25",
            "2023-24",
            "FY2028 onward",
            "2028+",
            "2024 to 2026",
            "2026-04..unknown",
            "2025..2024",
            "2025..FY2026",
            "Year-1",
            "24h",
            "annual",
            "Q3",
            "4Q23",
            "1990s",
            "1000",
            "2000 MW",
            "",
        ] {
            assert_eq!(parse(raw), None, "{raw}");
        }
    }

    #[test]
    fn scanner_sees_dates_and_leaves_numbers_alone() {
        let keys =
            |t: &str| -> Vec<String> { date_tokens(t).iter().map(|d| d.period.key()).collect() };
        assert_eq!(
            keys("FY2025 sales beat 2024, and Q1 FY2026 opened on March 5, 2026."),
            ["FY2025", "2024", "FY2026-Q1", "2026-03-05"]
        );
        assert_eq!(
            keys("| end-FY25 (Mar 31, 26) |"),
            ["end-FY2025", "2026-03-31"]
        );
        assert_eq!(keys("from 2023-2025"), ["2023", "2025"]);
        for t in [
            "12024 units",
            "1,999 units",
            "2,025.5",
            "$2024",
            "USD 2024",
            "2000 MW",
            "x2024y",
            "at -2024 V",
            "On 25 units",
        ] {
            assert!(keys(t).is_empty(), "{t}: {:?}", keys(t));
            assert!(!mentions_date(t), "{t}");
        }
        for t in ["Q3 sales", "FY2024/25", "In March it", "4Q23", "Dec 31"] {
            assert!(keys(t).is_empty() && mentions_date(t), "{t}");
        }
        assert!(!mentions_date(
            "It may rise, and they march on. H2 is hydrogen."
        ));
        for t in date_tokens("작년 2025년도 실적, 말 FY25.") {
            assert!(t.span.start < t.span.end);
        }
    }

    #[test]
    fn civil_view_blanks_fiscal_years_and_expands_short_dates() {
        let v = civil_view("FY2025 rose; CY25 fell; by Dec 31, 25; 2024/25 and March 2024.");
        assert!(!v.contains("FY") && !v.contains("2024/25"));
        for t in ["2025 fell", "2025-12-31", "2024-03"] {
            assert!(v.contains(t), "{v}");
        }
    }

    #[test]
    fn windows_close_in_their_own_calendar() {
        let closing = |raw: &str| parse(raw).unwrap().period.closing().map(|p| p.key());
        assert_eq!(closing("2025").as_deref(), Some("2025-12-31"));
        assert_eq!(closing("2025-Q4").as_deref(), Some("2025-12-31"));
        assert_eq!(closing("FY2025").as_deref(), Some("end-FY2025"));
        assert_eq!(closing("Q4 FY2025").as_deref(), Some("end-FY2025"));
        assert_eq!(closing("Q3 FY2025").as_deref(), Some("end-FY2025-Q3"));
        assert_eq!(closing("2025-12-31"), None);
    }
}
