//! Where in the source text the period of one number is written.
//!
//! The order is quote, then the header of the number's own table column, then the nearest section
//! heading, and each step runs only when the one before it holds no date at all. A header never
//! overrides a date in the cited text: under `## FY2024 Results`, "In 2023, ... sales were $5.0B"
//! is not a 2024 figure whatever the observer says.
use crate::{
    extract::{bounded_positions, period_grounded_in},
    model::{Evidence, PeriodVia},
    period::{self, Cal, Parsed, Period},
    units,
};
use std::{collections::BTreeSet, ops::Range};

/// Shape of the record. Only a balance can take an instant in place of the year it closes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    Stock,
    Flow,
    Intensive,
}

/// Longest walk upwards for a table header or a section heading.
const MAX_LINES_UP: usize = 400;
/// Each contiguous table counts as one block. Prose still pays one per non-blank line.
const HEADING_REACH: usize = 4;

// ───────────────────────── Lines and cells ─────────────────────────

fn line_at(text: &str, pos: usize) -> Range<usize> {
    let start = text[..pos].rfind('\n').map_or(0, |i| i + 1);
    let end = text[pos..].find('\n').map_or(text.len(), |i| pos + i);
    start..end
}

/// Lines above the one starting at `start`, nearest first.
fn lines_above(text: &str, start: usize) -> impl Iterator<Item = Range<usize>> {
    let mut at = start;
    std::iter::from_fn(move || {
        let line = line_at(text, at.checked_sub(1)?);
        at = line.start;
        Some(line)
    })
    .take(MAX_LINES_UP)
}

/// `|---|---|`, `------`, `====`: a drawn line without words.
pub(crate) fn drawn(line: &str) -> bool {
    let t = line.trim();
    t.chars()
        .all(|c| matches!(c, '-' | '=' | '+' | ':' | '|' | '─' | '━' | ' ' | '\t'))
        && t.chars()
            .filter(|c| matches!(c, '-' | '=' | '─' | '━'))
            .count()
            >= 3
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ruling {
    Pipe,
    Tab,
    /// Columns made of two or more spaces.
    Gap,
}

/// Cells of a line as byte ranges, blanks trimmed.
fn cells(line: &str) -> (Ruling, Vec<Range<usize>>) {
    let trimmed = |r: Range<usize>| {
        let raw = &line[r.clone()];
        let start = r.start + (raw.len() - raw.trim_start().len());
        start..start + raw.trim().len()
    };
    let split = |sep: char| -> Vec<Range<usize>> {
        let mut out = Vec::new();
        let mut from = 0;
        for (i, _) in line.match_indices(sep) {
            out.push(trimmed(from..i));
            from = i + sep.len_utf8();
        }
        out.push(trimmed(from..line.len()));
        out
    };
    if line.contains('|') {
        let mut out = split('|');
        // The outer bars of `| a | b |` do not open cells of their own.
        if line.trim_start().starts_with('|') {
            out.remove(0);
        }
        if line.trim_end().ends_with('|') && !out.is_empty() {
            out.pop();
        }
        return (Ruling::Pipe, out);
    }
    if line.trim().contains('\t') {
        return (Ruling::Tab, split('\t'));
    }
    let mut out: Vec<Range<usize>> = Vec::new();
    let mut blanks = 2;
    for (i, c) in line.char_indices() {
        if c.is_whitespace() {
            blanks += 1;
            continue;
        }
        let end = i + c.len_utf8();
        match out.last_mut() {
            Some(cell) if blanks < 2 => cell.end = end,
            _ => out.push(i..end),
        }
        blanks = 0;
    }
    (Ruling::Gap, out)
}

fn is_table_row(line: &str) -> bool {
    cells(line).1.len() >= 2
}

pub(crate) fn table_cells(line: &str) -> Option<Vec<&str>> {
    let (ruling, fields) = cells(line);
    if fields.len() < 2 || drawn(line) {
        return None;
    }
    let parts: Vec<_> = fields.iter().map(|r| &line[r.clone()]).collect();
    if ruling == Ruling::Gap
        && (!parts.iter().all(|c| cell_like(c, 4))
            || !parts
                .iter()
                .skip(1)
                .any(|c| units::parse_measure(c).is_ok()))
    {
        return None;
    }
    Some(parts)
}

/// The only header cells a measurement may borrow text from are its own.
pub(crate) fn context<'a>(text: &'a str, cited: &Evidence, lit: &str) -> Vec<&'a str> {
    let mut out = Vec::new();
    let span = cited.span.start as usize..cited.span.end as usize;
    let Some(body) = text.get(span.clone()) else {
        return out;
    };
    let pos = bounded_positions(body, lit);
    let [offset] = pos.as_slice() else {
        return out;
    };
    let at = span.start + offset;
    let row = line_at(text, at);
    let line = &text[row.clone()];
    let place = Place::of(line, at - row.start, lit);
    let mut contiguous = true;
    for (distance, r) in lines_above(text, row.start).enumerate() {
        let above = &text[r.clone()];
        if is_heading(text, &r) {
            if distance < HEADING_REACH && !is_title(text, &r) {
                out.push(above);
            }
            break;
        }
        if distance < HEADING_REACH
            && units::extract_measures_spanned(above).is_empty()
            && above.split('|').any(|part| {
                part.split_once(':').is_some_and(|(k, v)| {
                    let kt = k.trim();
                    !kt.is_empty()
                        && kt.len() <= 24
                        && kt
                            .chars()
                            .all(|c| c.is_ascii_alphabetic() || c == ' ' || c == '-' || c == '_')
                        && !v.trim().is_empty()
                })
            })
        {
            out.push(above);
        }
        contiguous &= !above.trim().is_empty();
        if contiguous
            && let Some(place) = &place
            && let Some(cell) = place.header_cell(above)
            && units::extract_measures_spanned(above).is_empty()
            && cell_like(&above[cell.clone()], 4)
        {
            out.push(&above[cell]);
            break;
        }
        if !contiguous && distance >= HEADING_REACH {
            break;
        }
    }
    out
}

pub(crate) fn currency<'a>(
    text: &str,
    cited: &Evidence,
    lit: &str,
    metric: &'a str,
) -> Option<&'a str> {
    let (_, code) = metric.trim_end().strip_suffix(')')?.rsplit_once('(')?;
    if !units::currency_shape(code) {
        return None;
    }
    let present = |s: &str| !bounded_positions(s, code).is_empty();
    (present(&cited.quote) || context(text, cited, lit).into_iter().any(present)).then_some(code)
}

/// One number on its table row.
struct Place {
    ruling: Ruling,
    count: usize,
    index: usize,
    /// Columns of the cell, counted in characters and as shown on a screen.
    columns: [Range<usize>; 2],
}

/// A way to count the columns that a cell of a line covers.
type Columns = fn(&str, &Range<usize>) -> Range<usize>;

fn char_columns(line: &str, r: &Range<usize>) -> Range<usize> {
    let start = line[..r.start].chars().count();
    start..start + line[r.clone()].chars().count()
}

/// Columns on a screen, where Hangul, kana, Han and full-width forms take two.
fn screen_columns(line: &str, r: &Range<usize>) -> Range<usize> {
    let wide = |c: char| {
        matches!(c as u32,
            0x1100..=0x115F | 0x2E80..=0x303E | 0x3041..=0xA4CF | 0xA960..=0xA97F
            | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF | 0xFE30..=0xFE6F | 0xFF00..=0xFF60
            | 0xFFE0..=0xFFE6 | 0x1F300..=0x1FAFF | 0x20000..=0x3FFFD)
    };
    let width = |t: &str| t.chars().map(|c| 1 + usize::from(wide(c))).sum::<usize>();
    let start = width(&line[..r.start]);
    start..start + width(&line[r.clone()])
}

/// `In 2021 we opened`: a date after a preposition belongs to a sentence, not to a column.
fn tells_when(cell: &str) -> bool {
    period::date_tokens(cell).iter().any(|t| {
        let before = cell[..t.span.start].to_lowercase();
        matches!(
            before.split_whitespace().next_back(),
            Some("in" | "since" | "by" | "during" | "from" | "after" | "before" | "until" | "on")
        )
    })
}

/// Two sentences with a double space between them look like two columns. A cell of a spaced table
/// holds at most a few words and never ends a sentence.
fn cell_like(words: &str, most: usize) -> bool {
    !words.trim_end().ends_with(['.', '!', '?', '。', ';'])
        && !words.contains(". ")
        && words
            .split_whitespace()
            .filter(|w| w.contains(char::is_alphanumeric))
            .count()
            <= most
}

impl Place {
    fn of(line: &str, at: usize, lit: &str) -> Option<Self> {
        const LABEL_WORDS: usize = 2;
        let (ruling, all) = cells(line);
        let index = all.iter().position(|c| c.contains(&at))?;
        let cell = &all[index];
        let around = format!(
            "{} {}",
            &line[cell.start..at],
            line.get(at + lit.len()..cell.end).unwrap_or_default()
        );
        let tabular = ruling != Ruling::Gap || cell_like(&around, LABEL_WORDS);
        (all.len() >= 2 && tabular).then(|| Self {
            ruling,
            count: all.len(),
            index,
            columns: [char_columns(line, cell), screen_columns(line, cell)],
        })
    }

    /// The cell of `line` that heads this column. Ruled rows match by position, because markdown
    /// source need not be aligned. Spaced columns match by overlap, and since nobody knows which
    /// font aligned them, characters and screen columns have to name the same cell.
    fn header_cell(&self, line: &str) -> Option<Range<usize>> {
        let (ruling, all) = cells(line);
        if ruling != self.ruling {
            return None;
        }
        if ruling != Ruling::Gap {
            return (all.len() == self.count).then(|| all[self.index].clone());
        }
        let measures: [Columns; 2] = [char_columns, screen_columns];
        let mut named = measures.iter().zip(&self.columns).map(|(measure, own)| {
            let shared = |c: &Range<usize>| {
                let c = measure(line, c);
                c.end.min(own.end).saturating_sub(c.start.max(own.start))
            };
            let best = all.iter().map(shared).max().filter(|n| *n > 0)?;
            let mut hits = all.iter().filter(|c| shared(c) == best);
            let hit = hits.next()?;
            hits.next().is_none().then_some(hit)
        });
        let (by_chars, by_screen) = (named.next()??, named.next()??);
        (by_chars == by_screen).then(|| by_chars.clone())
    }

    /// Is `line` ruled like this row? Then a date in it dates some column, even if not which.
    fn ruled_alike(&self, line: &str) -> bool {
        let (ruling, all) = cells(line);
        ruling == self.ruling && all.len() >= 2
    }

    /// Do the dates of `line` stand in header cells, and not in running text?
    fn heads(&self, line: &str) -> bool {
        const HEADER_WORDS: usize = 4;
        let (ruling, all) = cells(line);
        self.ruled_alike(line)
            && (ruling != Ruling::Gap
                || all
                    .iter()
                    .map(|c| &line[c.clone()])
                    .filter(|c| period::mentions_date(c))
                    .all(|c| cell_like(&without_dates(c), HEADER_WORDS) && !tells_when(c)))
    }
}

/// `Three months ended March 31, 2025` is a header of three words.
fn without_dates(cell: &str) -> String {
    let mut out = cell.to_owned();
    for t in period::date_tokens(cell).into_iter().rev() {
        out.replace_range(t.span, " ");
    }
    out
}

// ───────────────────────── Column headers ─────────────────────────

type Found = (Range<usize>, Period);

/// Dates printed over a number, joined over every place where the number stands in the quote.
#[derive(Debug, Default)]
struct ColumnDates {
    found: Vec<Found>,
    /// A date is there, but it does not settle the period of this column.
    vague: bool,
    places: usize,
    /// Every place of the number has a dated header.
    complete: bool,
    /// The rows themselves carry no date.
    bare_rows: bool,
    /// The number stands in a table whose header rows hold dates, over whichever column.
    under_dates: bool,
    /// The number stands in a table cell.
    tabular: bool,
}

impl ColumnDates {
    fn periods(&self) -> BTreeSet<Period> {
        self.found.iter().map(|f| f.1).collect()
    }
    fn dated(&self) -> bool {
        self.vague || !self.found.is_empty()
    }

    /// The one period this column can only mean. Instants printed side by side in one header
    /// (`end-FY25 (Mar 31, 26)`) name the same day, and the civil name is kept.
    fn only(&self) -> Option<Found> {
        if self.vague || !self.complete {
            return None;
        }
        let all = self.periods();
        let one = if all.len() == 1 {
            all.first().copied()
        } else if self.places == 1 && all.iter().all(Period::is_instant) {
            let mut civil = all.iter().filter(|p| p.cal() == Cal::Civil);
            civil.next().copied().filter(|_| civil.next().is_none())
        } else {
            None
        }?;
        self.found.iter().find(|f| f.1 == one).cloned()
    }
}

fn dates_in(text: &str, r: Range<usize>) -> (Vec<Found>, bool) {
    let (tokens, vague) = period::read_dates(&text[r.clone()]);
    let found = tokens
        .into_iter()
        .map(|t| (r.start + t.span.start..r.start + t.span.end, t.period))
        .collect();
    (found, vague)
}

/// Dates that head the column of the number `lit` at `at`, and whether they fail to settle it. The
/// last value says that some header of the table is dated.
fn header_dates(text: &str, at: usize, lit: &str) -> Option<(Vec<Found>, bool, bool)> {
    let row = line_at(text, at);
    let place = Place::of(&text[row.clone()], at - row.start, lit)?;
    let above: Vec<Range<usize>> = lines_above(text, row.start)
        .take_while(|l| !text[l.clone()].trim().is_empty())
        .collect();
    let dated = above.iter().any(|l| {
        let line = &text[l.clone()];
        place.heads(line)
            && period::mentions_date(line)
            && units::extract_measures_spanned(line).is_empty()
    });
    let (found, vague) = column_header(text, &place, &above);
    Some((found, vague, dated))
}

fn column_header(text: &str, place: &Place, above: &[Range<usize>]) -> (Vec<Found>, bool) {
    let rule = |i: usize| drawn(&text[above[i].clone()]);
    let cell = |i: usize| -> Option<(Vec<Found>, bool)> {
        let line = &above[i];
        let body = &text[line.clone()];
        let Some(c) = place.header_cell(body).filter(|_| place.heads(body)) else {
            // A dated line whose columns cannot be matched still dates this number somehow.
            let lost = place.ruled_alike(body) && period::mentions_date(body);
            return lost.then_some((Vec::new(), true));
        };
        let (found, vague) = dates_in(text, line.start + c.start..line.start + c.end);
        (vague || !found.is_empty()).then_some((found, vague))
    };
    // A row with amounts is data, even when one of its cells is a date.
    let header = |i: usize| units::extract_measures_spanned(&text[above[i].clone()]).is_empty();
    let join = |rows: &[usize]| {
        let mut out = (Vec::new(), false);
        for (found, vague) in rows.iter().filter_map(|i| cell(*i)) {
            out.0.extend(found);
            out.1 |= vague;
        }
        out
    };
    let rules: Vec<usize> = (0..above.len()).filter(|i| rule(*i)).collect();
    for r in &rules {
        let block: Vec<usize> = (r + 1..above.len())
            .take_while(|i| !rule(*i))
            .take_while(|i| header(*i))
            .collect();
        let out = join(&block);
        if out.1 || !out.0.is_empty() {
            return out;
        }
    }
    let dated: Vec<usize> = (0..above.len()).filter(|i| cell(*i).is_some()).collect();
    let Some(&first) = dated.first() else {
        return (Vec::new(), false);
    };
    if !rules.is_empty() || !header(first) {
        return (Vec::new(), true);
    }
    let block: Vec<usize> = (first..above.len())
        .take_while(|i| dated.contains(i) && header(*i))
        .collect();
    let mut out = join(&block);
    // Without a drawn line, a second dated row further up may be the real header.
    let near: BTreeSet<Period> = out.0.iter().map(|f| f.1).collect();
    out.1 |= dated
        .iter()
        .filter(|i| !block.contains(i))
        .filter_map(|i| cell(*i))
        .any(|(found, vague)| vague || found.iter().any(|f| !near.contains(&f.1)));
    out
}

fn column_dates(text: &str, quote: Range<usize>, lit: &str) -> ColumnDates {
    let mut out = ColumnDates {
        complete: true,
        bare_rows: true,
        ..ColumnDates::default()
    };
    for i in bounded_positions(&text[quote.clone()], lit.trim()) {
        let at = quote.start + i;
        out.places += 1;
        out.bare_rows &= !period::mentions_date(&text[line_at(text, at)]);
        let head = header_dates(text, at, lit.trim());
        out.tabular |= head.is_some();
        let (found, vague, under) = head.unwrap_or_default();
        out.under_dates |= under;
        out.complete &= !found.is_empty();
        out.vague |= vague;
        out.found.extend(found);
    }
    out.complete &= out.places > 0;
    out
}

// ───────────────────────── Section headings ─────────────────────────

/// What surrounds a passage that holds no date itself.
#[derive(Debug, Default)]
struct Section {
    /// The single date of the nearest heading, when nothing in between is dated otherwise.
    heading: Option<Found>,
    /// Some date stands in the nearest heading or earlier on the same line.
    dated: bool,
}

fn is_heading(text: &str, line: &Range<usize>) -> bool {
    let t = text[line.clone()].trim();
    let underlined = || {
        let next = line.end + 1;
        next < text.len() && {
            let below = text[line_at(text, next)].trim();
            below.len() >= 3 && (below.chars().all(|c| c == '-') || below.chars().all(|c| c == '='))
        }
    };
    t.starts_with('#')
        || (!is_table_row(&text[line.clone()]) && (t.ends_with([':', '：']) || underlined()))
}

/// `# Title`, or the first words of the document. A title dates the document, not its numbers.
fn is_title(text: &str, line: &Range<usize>) -> bool {
    let t = text[line.clone()].trim_start();
    (t.starts_with('#') && !t.starts_with("##"))
        || text[..line.start]
            .lines()
            .all(|l| l.trim().is_empty() || drawn(l))
}

/// Words that move a number away from the year of its section. A label such as `Prior year` in a
/// table row is no exception.
fn relative_time(quote: &str) -> bool {
    let low = quote.to_lowercase();
    let words: Vec<&str> = low
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let span = |w: &str| {
        matches!(
            w.strip_suffix('s').unwrap_or(w),
            "year" | "quarter" | "period" | "month"
        )
    };
    words.windows(2).any(|w| match w {
        [
            "prior" | "previous" | "preceding" | "last" | "next" | "following" | "coming",
            unit,
        ] => span(unit),
        [unit, "earlier" | "ago" | "later"] => span(unit),
        _ => false,
    }) || [
        "전년",
        "작년",
        "지난해",
        "전기 대비",
        "전분기",
        "내년",
        "이듬해",
        "前年",
        "昨年",
        "翌年",
    ]
    .iter()
    .any(|w| low.contains(w))
}

/// `- item`, `• item`, `3) item`: a line that cannot continue the sentence above it.
fn list_item(line: &str) -> bool {
    let t = line.trim_start();
    let after_number = t.trim_start_matches(|c: char| c.is_ascii_digit());
    ["- ", "* ", "+ ", "• ", "· ", "– ", "※"]
        .iter()
        .any(|m| t.starts_with(m))
        || (after_number.len() < t.len() && after_number.starts_with([')', '.']) && {
            let rest = &after_number[1..];
            rest.starts_with(' ')
        })
}

/// Text around a passage that runs on without a break: below it, to the end of the paragraph;
/// above it, the lines that do not end a sentence. Rows of a table and items of a list are
/// blocks of their own. `tabular`: the passage itself is such a row.
fn paragraph(text: &str, quote: &Range<usize>, tabular: bool) -> [Range<usize>; 2] {
    let breaks = |line: &Range<usize>| {
        let body = &text[line.clone()];
        body.trim().is_empty()
            || drawn(body)
            || is_heading(text, line)
            || (is_table_row(body) && (tabular || cells(body).0 != Ruling::Gap))
    };
    let mut end = line_at(text, quote.end).end;
    while end < text.len() {
        let next = line_at(text, end + 1);
        if breaks(&next) || list_item(&text[next.clone()]) {
            break;
        }
        end = next.end;
    }
    let mut first = line_at(text, quote.start);
    let mut start = first.start;
    if text[start..quote.start].trim().is_empty() {
        for line in lines_above(text, start) {
            let ended = text[line.clone()]
                .trim_end()
                .ends_with(['.', '!', '?', '。', '！', '？']);
            if ended || breaks(&line) || list_item(&text[first.clone()]) {
                break;
            }
            start = line.start;
            first = line;
        }
    }
    [start..quote.start, quote.end..end.max(quote.end)]
}

fn section(text: &str, quote: &Range<usize>, tabular: bool) -> Section {
    let own = line_at(text, quote.start);
    let (mut between, mut vague) = (Vec::new(), false);
    for part in paragraph(text, quote, tabular) {
        let (found, other) = dates_in(text, part);
        between.extend(found);
        vague |= other;
    }
    let mut out = Section {
        heading: None,
        dated: vague || !between.is_empty(),
    };
    let mut passed = 0;
    let mut previous_row = None;
    for line in lines_above(text, own.start) {
        let body = &text[line.clone()];
        if body.trim().is_empty() {
            previous_row = None;
            continue;
        }
        if drawn(body) {
            continue;
        }
        let (found, other) = dates_in(text, line.clone());
        if is_heading(text, &line) {
            out.dated |= other || !found.is_empty();
            if let [one] = found.as_slice()
                && !other
                && !vague
                && passed < HEADING_REACH
                && !is_title(text, &line)
                && between.iter().all(|f| f.1 == one.1)
            {
                out.heading = Some(one.clone());
            }
            break;
        }
        let row = table_cells(body).map(|c| (cells(body).0, c.len()));
        if row.is_none() || previous_row != row {
            passed += 1;
        }
        previous_row = row;
        if passed < HEADING_REACH {
            between.extend(found);
            vague |= other;
        }
    }
    out
}

/// Locate exactly one reporting field in the preamble. Title dates, issue dates,
/// competing fields, relative labels and an intervening date all veto borrowing.
pub(crate) fn reporting_field(text: &str) -> Option<(Range<usize>, Period)> {
    let mut field = None;
    let mut offset = 0;
    let mut title = true;
    for line in text.split_inclusive('\n').take(16) {
        let start = offset;
        offset += line.len();
        let body = line.trim();
        if body.is_empty() || drawn(body) {
            continue;
        }
        let Some((key, value)) = body.split_once([':', '：']) else {
            if title
                && !body.ends_with(['.', '!', '?'])
                && !is_table_row(body)
                && body.split_whitespace().count() <= 12
                && !period::mentions_date(body)
            {
                title = false;
                continue;
            }
            break;
        };
        title = false;
        if key.contains(['|', '.']) || key.split_whitespace().count() > 4 {
            break;
        }
        let key = key.trim().to_ascii_lowercase();
        let val = value.trim();
        if matches!(
            key.as_str(),
            "period"
                | "reporting period"
                | "reporting year"
                | "accounting period"
                | "fiscal year"
                | "delivery year"
        ) {
            let p = period::parse_stated(val)?;
            if field.is_some()
                || !p.rest.is_empty()
                || p.period.cal() == Cal::Opaque
                || key == "fiscal year" && p.period.cal() != Cal::Fiscal
                || key == "delivery year" && p.period.cal() != Cal::Delivery
            {
                return None;
            }
            let at = start + line.find(val)?;
            field = Some((at..at + val.len(), p.period));
        } else if period::mentions_date(body) || relative_time(body) {
            return None;
        }
    }
    field
}

fn document_date(text: &str, span: &Range<usize>, tabular: bool) -> Option<Found> {
    let (range, period) = reporting_field(text)?;
    let between = text.get(range.end..span.start)?;
    let tail = &text[paragraph(text, span, tabular)[1].clone()];
    if !between.contains('\n')
        || period::mentions_date(between)
        || relative_time(between)
        || period::mentions_date(tail)
        || relative_time(tail)
    {
        return None;
    }
    Some((range, period))
}

// ───────────────────────── Resolution ─────────────────────────

/// The printed period that the stated one stands for. Two corrections, each only when a single
/// printed date allows it: `2025` where the text prints only `FY2025`, and a balance dated by its
/// year where the text prints the end of that year.
fn as_printed(p: Period, shape: Shape, seen: &BTreeSet<Period>) -> Period {
    let Some(year) = p.whole_year() else {
        return p;
    };
    if seen.contains(&p) {
        return p;
    }
    let civil_year_printed = seen
        .iter()
        .any(|t| t.cal() == Cal::Civil && t.touches_year(year));
    let one = |keep: &dyn Fn(&Period) -> bool| {
        let mut hits = seen.iter().filter(|t| keep(t));
        hits.next().copied().filter(|_| hits.next().is_none())
    };
    // A fiscal label may replace a civil one only if the text never names the civil year.
    let reachable =
        |t: &Period| t.cal() == p.cal() || (p.cal() == Cal::Civil && !civil_year_printed);
    if shape == Shape::Stock
        && let Some(end) =
            one(&|t| t.is_instant() && reachable(t) && *t == end_of_year(t.cal(), year))
    {
        return end;
    }
    if p.cal() == Cal::Civil
        && !civil_year_printed
        && let Some(fiscal) = one(&|t| t.cal() == Cal::Fiscal && t.touches_year(year))
        && fiscal.whole_year().is_some()
    {
        return fiscal;
    }
    p
}

fn end_of_year(cal: Cal, year: i32) -> Period {
    let cell = period::Cell {
        cal,
        year,
        part: period::Part::Year,
    };
    let whole = Period::Over(cell, cell);
    whole.closing().unwrap_or(whole)
}

/// Dates in the clause of the number, or in the whole quote when that clause has none.
fn dates_for(quote: &str, lit: &str) -> BTreeSet<Period> {
    let tokens = period::date_tokens(quote);
    let own: BTreeSet<Period> = own_clauses(quote, lit)
        .iter()
        .flat_map(|c| tokens.iter().filter(|t| meets(&t.span, c)))
        .map(|t| t.period)
        .collect();
    if own.is_empty() {
        tokens.iter().map(|t| t.period).collect()
    } else {
        own
    }
}

pub(crate) fn own_clauses(quote: &str, lit: &str) -> Vec<Range<usize>> {
    crate::conservation::clauses(quote)
        .into_iter()
        .filter(|c| crate::extract::contains_bounded_literal(&quote[c.clone()], lit))
        .collect()
}

pub(crate) fn meets(a: &Range<usize>, b: &Range<usize>) -> bool {
    a.start < b.end && b.start < a.end
}

/// Find the period of the number `lit` in the cited passage. `stated` is what the observer wrote,
/// already without fillers such as `unknown`.
pub(crate) fn locate(
    text: &str,
    cited: &Evidence,
    lit: &str,
    stated: Option<&str>,
    shape: Shape,
) -> (Option<Parsed>, PeriodVia) {
    let quote = &cited.quote;
    let span = cited.span.start as usize..cited.span.end as usize;
    let span = if text.get(span.clone()).is_some() {
        span
    } else {
        0..0
    };
    let dated_quote = period::mentions_date(quote);
    let column = column_dates(text, span.clone(), lit);
    let at = |r: &Range<usize>| {
        (
            u32::try_from(r.start).unwrap_or(u32::MAX),
            u32::try_from(r.end).unwrap_or(u32::MAX),
        )
    };
    let Some(raw) = stated else {
        if !dated_quote
            && let Some((r, p)) = column.only()
            && p.cal() != Cal::Opaque
            && !(shape == Shape::Flow && p.is_instant())
        {
            let (start, end) = at(&r);
            let period = Parsed {
                period: p,
                rest: String::new(),
            };
            return (Some(period), PeriodVia::Column { start, end });
        }
        let near = dated_quote
            || column.dated()
            || relative_time(quote)
            || section(text, &span, column.tabular).dated;
        let via = if near {
            PeriodVia::Undated
        } else {
            PeriodVia::Atemporal
        };
        return (None, via);
    };
    let Some(parsed) = period::parse_stated(raw) else {
        return (None, PeriodVia::Unwritten);
    };
    if matches!(parsed.period, Period::OpaqueLabel(_)) {
        let via = if parsed.rest.is_empty()
            && !bounded_positions(quote, raw).is_empty()
            && period_grounded_in(quote, lit, raw)
        {
            PeriodVia::Quote
        } else {
            PeriodVia::Unwritten
        };
        return (Some(parsed), via);
    }
    let settled = |seen: &BTreeSet<Period>| Parsed {
        period: as_printed(parsed.period, shape, seen),
        rest: parsed.rest.clone(),
    };
    if dated_quote {
        // A quote that spans a whole table contains every header year. The number's own column
        // may still refuse one; it never grants one here.
        let headed = column.complete && column.bare_rows && !column.vague;
        // The dates of such a quote stand over other columns, or over nobody knows which.
        if column.under_dates && column.bare_rows && !headed {
            return (Some(parsed), PeriodVia::Unwritten);
        }
        let p = settled(&if headed {
            column.periods()
        } else {
            dates_for(quote, lit)
        });
        let refused = headed && !column.periods().contains(&p.period);
        if !refused && crate::extract::period_matches(quote, lit, raw, Some(p.period)) {
            return (Some(p), PeriodVia::Quote);
        }
    } else if column.dated() {
        let p = settled(&column.periods());
        if !column.vague
            && let Some((r, _)) = column.found.iter().find(|f| f.1 == p.period)
        {
            let (start, end) = at(r);
            return (Some(p), PeriodVia::Column { start, end });
        }
    } else if !relative_time(quote) && !column.under_dates {
        let near = section(text, &span, column.tabular);
        if let Some((r, p)) = near.heading {
            if p == parsed.period {
                let (start, end) = at(&r);
                return (Some(parsed), PeriodVia::Heading { start, end });
            }
        } else if let Some((r, p)) = document_date(text, &span, column.tabular)
            && p == parsed.period
        {
            let (start, end) = at(&r);
            return (Some(parsed), PeriodVia::DocHeader { start, end });
        }
    }
    (Some(parsed), PeriodVia::Unwritten)
}
