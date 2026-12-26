//! Ownership-flipped wiki pages: *the tool only owns content inside explicit auto blocks*.
//!
//! ```text
//! <!-- onto:auto:begin id=<block_id> sha=<sha16> -->
//! ...generated markdown...
//! <!-- onto:auto:end -->
//! ```
//!
//! Everything outside those markers belongs 100% to the human and is preserved
//! byte-for-byte. Marker detection is code-fence aware: lines inside triple backticks
//! or triple tildes are never treated as auto block markers.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write as _;
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::model::*;

// ───────────────────────── Errors ─────────────────────────

#[derive(Debug, thiserror::Error)]
pub enum PageError {
    #[error("broken auto block markers: {0}")]
    BrokenMarkers(String),
    #[error("duplicate auto block id: {0}")]
    DuplicateBlock(String),
    #[error("concurrent modification detected on {0}")]
    ConcurrentEdit(String),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

// ───────────────────────── Page ─────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub onto_id: Option<String>,
    /// Whole page text with every auto block body replaced by `{{onto:<id>}}\n`.
    pub skeleton: String,
    /// Auto block bodies keyed by id (raw, as found on disk).
    pub auto_blocks: BTreeMap<String, String>,
    /// Stored `sha=` value from each block's begin marker.
    pub auto_hashes: BTreeMap<String, String>,
}

// ───────────────────────── Hashing ─────────────────────────

const HEX: &[u8; 16] = b"0123456789abcdef";

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    let digest = h.finalize();
    hex_encode(digest.as_slice())
}

fn normalize_crlf(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            out.push('\n');
        } else {
            out.push(c);
        }
    }
    out
}

/// Normalization used for block hashing: CRLF→LF, trailing whitespace trimmed per line,
/// leading/trailing blank lines removed.
fn normalize_body(body: &str) -> String {
    let text = normalize_crlf(body);
    let lines: Vec<String> = text.split('\n').map(|l| l.trim_end().to_string()).collect();
    let start = lines
        .iter()
        .position(|l| !l.is_empty())
        .unwrap_or(lines.len());
    let end = lines
        .iter()
        .rposition(|l| !l.is_empty())
        .map_or(start, |i| i + 1);
    lines[start..end].join("\n")
}

fn block_sha16(body: &str) -> String {
    let norm = normalize_body(body);
    let full = sha256_hex(norm.as_bytes());
    full[..16].to_string()
}

fn title_hash6(title: &str) -> String {
    let full = sha256_hex(title.as_bytes());
    full[..6].to_string()
}

// ───────────────────────── Filenames ─────────────────────────

const RESERVED_STEMS: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

fn truncate_chars(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

fn trim_stem_edges(s: &str) -> String {
    s.trim_end_matches([' ', '.']).to_string()
}

/// Sanitize a page title into a filename that is safe on Windows *and* POSIX.
///
/// - `/\:*?"<>|` and control characters become `_`
/// - trailing `.` and spaces are trimmed
/// - Windows reserved stems (`CON`, `NUL`, `COM1`, …) are prefixed with `_`
/// - the stem is limited to 64 characters
/// - a `_<6 hex of sha256(original title)>.md` suffix guarantees uniqueness,
///   including for titles that only differ by case
pub fn safe_filename(title: &str) -> String {
    let original = title;
    let mut sanitized = String::with_capacity(title.len());
    for ch in title.chars() {
        let bad =
            ch.is_control() || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|');
        sanitized.push(if bad { '_' } else { ch });
    }

    let mut stem = sanitized
        .trim_matches(|c: char| c == ' ' || c == '.')
        .to_string();

    let head = stem
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    if RESERVED_STEMS.contains(&head.as_str()) {
        stem.insert(0, '_');
    }

    if stem.is_empty() {
        stem.push_str("untitled");
    }

    let stem = truncate_chars(&stem, 64);
    let stem = trim_stem_edges(&stem);
    let stem = if stem.is_empty() {
        "untitled".to_string()
    } else {
        stem
    };

    format!("{stem}_{}.md", title_hash6(original))
}

// ───────────────────────── Marker / fence parsing ─────────────────────────

#[derive(Debug, Clone, Copy)]
struct Fence {
    ch: char,
    len: usize,
}

fn leading_spaces(line: &str) -> usize {
    line.bytes().take_while(|b| *b == b' ').count()
}

fn fence_open(line: &str) -> Option<Fence> {
    if leading_spaces(line) > 3 {
        return None;
    }
    let t = line.trim();
    let ch = t.chars().next()?;
    if ch != '`' && ch != '~' {
        return None;
    }
    let len = t.chars().take_while(|c| *c == ch).count();
    if len < 3 {
        return None;
    }
    // CommonMark: a backtick fence info string may not contain a backtick.
    if ch == '`' && t[len..].contains('`') {
        return None;
    }
    Some(Fence { ch, len })
}

fn fence_close(line: &str, f: &Fence) -> bool {
    if leading_spaces(line) > 3 {
        return false;
    }
    let t = line.trim();
    let n = t.chars().take_while(|c| *c == f.ch).count();
    n >= f.len && t[n..].trim().is_empty()
}

fn marker_inner(trimmed: &str) -> Option<&str> {
    let inner = trimmed.strip_prefix("<!--")?.strip_suffix("-->")?;
    Some(inner.trim())
}

fn parse_begin_marker(trimmed: &str) -> Option<(String, String)> {
    let inner = marker_inner(trimmed)?;
    let rest = inner.strip_prefix("onto:auto:begin")?;
    if let Some(c) = rest.chars().next()
        && !c.is_whitespace()
    {
        return None;
    }
    let mut id: Option<String> = None;
    let mut sha = String::new();
    for tok in rest.split_whitespace() {
        if let Some(v) = tok.strip_prefix("id=") {
            id = Some(v.to_string());
        } else if let Some(v) = tok.strip_prefix("sha=") {
            sha = v.to_string();
        }
    }
    let id = id?;
    if id.is_empty() {
        return None;
    }
    Some((id, sha))
}

fn is_end_marker(trimmed: &str) -> bool {
    marker_inner(trimmed).is_some_and(|i| i == "onto:auto:end")
}

fn placeholder_id(trimmed: &str) -> Option<String> {
    let rest = trimmed.strip_prefix("{{onto:")?;
    let id = rest.strip_suffix("}}")?;
    if id.is_empty() || id.contains('{') || id.contains('}') {
        return None;
    }
    Some(id.to_string())
}

fn frontmatter_end(text: &str) -> Option<usize> {
    let mut it = text.split_inclusive('\n');
    let first = it.next()?;
    if first.trim_end_matches('\n').trim_end() != "---" {
        return None;
    }
    let mut offset = first.len();
    for line in it {
        let is_end = line.trim_end_matches('\n').trim_end() == "---";
        offset += line.len();
        if is_end {
            return Some(offset);
        }
    }
    None
}

fn parse_onto_id(frontmatter: &str) -> Option<String> {
    for line in frontmatter.lines() {
        let t = line.trim();
        if t == "---" {
            continue;
        }
        if let Some(rest) = t.strip_prefix("onto_id:") {
            let v = rest
                .trim()
                .trim_matches('"')
                .trim_matches('\'')
                .trim()
                .to_string();
            if !v.is_empty() {
                return Some(v);
            }
        }
    }
    None
}

fn push_line(raw: &str, skeleton: &mut String, open: &mut Option<(String, String, String)>) {
    if let Some((_, _, body)) = open.as_mut() {
        body.push_str(raw);
    } else {
        skeleton.push_str(raw);
    }
}

// ───────────────────────── Reading ─────────────────────────

/// Parse a page from disk. Everything outside auto blocks becomes `skeleton`
/// (with `{{onto:<id>}}` placeholders where auto blocks were).
pub fn read_page(disk: &str) -> Result<Page, PageError> {
    let text = normalize_crlf(disk);
    let fm_end = frontmatter_end(&text);
    let onto_id = fm_end.and_then(|e| parse_onto_id(&text[..e]));

    let mut skeleton = String::new();
    if let Some(e) = fm_end {
        skeleton.push_str(&text[..e]);
    }
    let body = match fm_end {
        Some(e) => &text[e..],
        None => &text[..],
    };

    let mut auto_blocks: BTreeMap<String, String> = BTreeMap::new();
    let mut auto_hashes: BTreeMap<String, String> = BTreeMap::new();
    let mut fence: Option<Fence> = None;
    let mut open: Option<(String, String, String)> = None;

    for raw_line in body.split_inclusive('\n') {
        let line = raw_line.strip_suffix('\n').unwrap_or(raw_line);

        let closing = fence.as_ref().is_some_and(|f| fence_close(line, f));
        if fence.is_some() {
            push_line(raw_line, &mut skeleton, &mut open);
            if closing {
                fence = None;
            }
            continue;
        }
        if let Some(f) = fence_open(line) {
            fence = Some(f);
            push_line(raw_line, &mut skeleton, &mut open);
            continue;
        }

        let trimmed = line.trim();

        // CommonMark indented code blocks (>= 4 leading spaces) are never auto-block markers.
        if leading_spaces(line) <= 3 {
            if let Some((id, sha)) = parse_begin_marker(trimmed) {
                if open.is_some() {
                    return Err(PageError::BrokenMarkers(format!(
                        "nested auto block begin for `{id}`"
                    )));
                }
                if auto_blocks.contains_key(&id) {
                    return Err(PageError::DuplicateBlock(id));
                }
                open = Some((id, sha, String::new()));
                continue;
            }

            if is_end_marker(trimmed) {
                let Some((id, sha, blk)) = open.take() else {
                    return Err(PageError::BrokenMarkers(
                        "stray auto block end marker without a begin marker".to_string(),
                    ));
                };
                auto_blocks.insert(id.clone(), blk);
                auto_hashes.insert(id.clone(), sha);
                skeleton.push_str("{{onto:");
                skeleton.push_str(&id);
                skeleton.push_str("}}\n");
                continue;
            }
        }

        push_line(raw_line, &mut skeleton, &mut open);
    }

    if fence.is_some() {
        return Err(PageError::BrokenMarkers(
            "unterminated code fence; auto block detection is unsafe".to_string(),
        ));
    }
    if let Some((id, _, _)) = open {
        return Err(PageError::BrokenMarkers(format!(
            "unclosed auto block `{id}`"
        )));
    }

    Ok(Page {
        onto_id,
        skeleton,
        auto_blocks,
        auto_hashes,
    })
}

// ───────────────────────── Rendering ─────────────────────────

fn emit_block(out: &mut String, id: &str, raw_body: &str) {
    let body = normalize_body(raw_body);
    let sha = block_sha16(&body);
    out.push_str(&format!("<!-- onto:auto:begin id={id} sha={sha} -->\n"));
    out.push_str(&body);
    out.push('\n');
    out.push_str("<!-- onto:auto:end -->\n");
}

fn standing_of(state: &State, id: &StatementId) -> Standing {
    crate::state::derive(state)
        .get(id)
        .map_or(Standing::Unsupported, |d| d.standing)
}

fn standing_word(s: Standing) -> &'static str {
    match s {
        Standing::Supported => "supported",
        Standing::Contested => "contested",
        Standing::Unsupported => "unsupported",
        Standing::Retracted => "retracted",
        Standing::Superseded => "superseded",
    }
}

fn basis_str(b: Basis) -> &'static str {
    match b {
        Basis::Reported => "reported",
        Basis::Inference => "inference",
        Basis::Assumption => "assumption",
        Basis::Hypothesis => "hypothesis",
    }
}

fn modality_str(m: Modality) -> &'static str {
    match m {
        Modality::Asserted => "asserted",
        Modality::Definition => "definition",
        Modality::Opinion => "opinion",
        Modality::Forecast => "forecast",
        Modality::Unclear => "unclear",
    }
}

fn origin_str(o: Origin) -> &'static str {
    match o {
        Origin::Web => "web",
        Origin::File => "file",
        Origin::HumanNote => "human_note",
        Origin::AgentText => "agent_text",
    }
}

fn dir_str(d: &Direction) -> String {
    match d {
        Direction::HigherBetter => "higher_better".to_string(),
        Direction::LowerBetter => "lower_better".to_string(),
        Direction::AtLeast { limit } => format!("at_least {}", fmt_num(*limit)),
        Direction::AtMost { limit } => format!("at_most {}", fmt_num(*limit)),
    }
}

fn cell_value_str(v: &CellValue) -> String {
    match v {
        CellValue::Number { v } => fmt_num(*v),
        CellValue::Rating { v } => v.to_string(),
        CellValue::Text { v } => one_line(v),
        CellValue::Unknown => "Unknown".to_string(),
        CellValue::Formula { expr } => format!("={}", one_line(expr)),
        CellValue::Measure { lo, hi, unit } => {
            format!("[{lo}, {hi}] {}", unit.as_deref().unwrap_or(""))
        }
    }
}

fn one_line(s: &str) -> String {
    let flattened: String = s
        .chars()
        .map(|c| {
            if c == '\n' || c == '\r' || c == '\t' {
                ' '
            } else {
                c
            }
        })
        .collect();
    flattened.trim().to_string()
}

fn esc_cell(s: &str) -> String {
    s.replace('|', "\\|").replace('\n', " ")
}

fn fmt_num(v: f64) -> String {
    if !v.is_finite() {
        return "n/a".to_string();
    }
    let s = format!("{v:.3}");
    let s = s.trim_end_matches('0');
    let s = s.trim_end_matches('.');
    if s.is_empty() || s == "-" || s == "-0" {
        "0".to_string()
    } else {
        s.to_string()
    }
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = y + if m <= 2 { 1 } else { 0 };
    (y, m, d)
}

fn fmt_ts(ts: Ts) -> String {
    let days = ts.0.div_euclid(86_400_000);
    let (y, m, d) = civil_from_days(days);
    format!("{y:04}-{m:02}-{d:02}")
}

fn inquiry_statement_ids(state: &State, inquiry: &InquiryId) -> BTreeSet<StatementId> {
    state
        .inquiry_statements
        .get(inquiry)
        .cloned()
        .unwrap_or_default()
}

fn collect_source_ids(state: &State, start: &BTreeSet<StatementId>) -> BTreeSet<SourceId> {
    let mut seen: BTreeSet<StatementId> = BTreeSet::new();
    let mut stack: Vec<StatementId> = start.iter().cloned().collect();
    let mut sources: BTreeSet<SourceId> = BTreeSet::new();
    while let Some(id) = stack.pop() {
        if !seen.insert(id.clone()) {
            continue;
        }
        let Some(st) = state.statements.get(&id) else {
            continue;
        };
        for ev in &st.evidence {
            sources.insert(ev.source.clone());
        }
        for set in &st.support_sets {
            for p in set {
                if !seen.contains(p) {
                    stack.push(p.clone());
                }
            }
        }
    }
    sources
}

fn statement_line(state: &State, s: &Statement) -> String {
    let mut tags: Vec<String> = Vec::new();
    tags.push(basis_str(s.basis).to_string());
    tags.push(modality_str(s.modality).to_string());
    if let Some(sp) = &s.speaker {
        tags.push(format!("speaker: {}", one_line(sp)));
    }
    if !s.qualifiers.is_empty() {
        let qs: Vec<String> = s
            .qualifiers
            .iter()
            .map(|(k, v)| format!("{k}={}", one_line(v)))
            .collect();
        tags.push(qs.join(", "));
    }
    if !s.evidence.is_empty() {
        tags.push(format!("evidence: {}", s.evidence.len()));
    }
    if let Some(vf) = &s.valid_from {
        tags.push(format!("from {}", vf.0));
    }
    if let Some(vt) = &s.valid_to {
        tags.push(format!("to {}", vt.0));
    }
    let id = s.id.as_str();
    let text = one_line(&s.text);
    let mut line = format!("- {text} `{id}`");
    if !tags.is_empty() {
        line.push_str(" — ");
        line.push_str(&tags.join(" · "));
    }
    let _ = state;
    line
}

fn block_summary(state: &State, inquiry: &InquiryId) -> String {
    let ids = inquiry_statement_ids(state, inquiry);
    let mut supported = 0usize;
    let mut contested = 0usize;
    let mut unsupported = 0usize;
    let mut retracted = 0usize;
    for id in &ids {
        match standing_of(state, id) {
            Standing::Supported => supported += 1,
            Standing::Contested => contested += 1,
            Standing::Unsupported => unsupported += 1,
            Standing::Retracted | Standing::Superseded => retracted += 1,
        }
    }

    let inq = state.inquiries.get(inquiry);
    let lens = inq
        .map(|i| i.lens.clone())
        .unwrap_or_else(|| "explore".to_string());
    let lens_meta = crate::lens::for_inquiry(state, inquiry);
    let lens_line = if lens_meta.name == lens {
        format!("`{lens}` — {}", lens_meta.title)
    } else {
        format!("`{lens}`")
    };
    let question = inq.map(|i| one_line(&i.question)).unwrap_or_default();
    let question = if question.is_empty() {
        "_(none)_".to_string()
    } else {
        question
    };
    let item_count = state
        .items
        .values()
        .filter(|i| &i.inquiry == inquiry)
        .count();
    let source_count = collect_source_ids(state, &ids).len();

    let mut out = String::new();
    out.push_str(&format!("- **Lens:** {lens_line}\n"));
    out.push_str(&format!("- **Question:** {question}\n"));
    out.push_str(&format!(
        "- **Statements:** {} (supported {}, contested {}, unsupported {}, retracted {})\n",
        ids.len(),
        supported,
        contested,
        unsupported,
        retracted
    ));
    out.push_str(&format!("- **Items:** {item_count}\n"));
    out.push_str(&format!("- **Sources:** {source_count}\n"));
    out
}

fn statements_block(state: &State, inquiry: &InquiryId, want: Standing, empty_msg: &str) -> String {
    let ids = inquiry_statement_ids(state, inquiry);
    let mut rows: Vec<String> = Vec::new();
    for id in &ids {
        if standing_of(state, id) == want
            && let Some(s) = state.statements.get(id)
        {
            rows.push(statement_line(state, s));
        }
    }
    if rows.is_empty() {
        empty_msg.to_string()
    } else {
        rows.join("\n")
    }
}

fn block_known(state: &State, inquiry: &InquiryId) -> String {
    statements_block(
        state,
        inquiry,
        Standing::Supported,
        "_No supported statements yet._",
    )
}

fn block_contested(state: &State, inquiry: &InquiryId) -> String {
    let ids = inquiry_statement_ids(state, inquiry);
    let mut contested: Vec<String> = Vec::new();
    let mut unsupported: Vec<String> = Vec::new();
    let mut retracted: Vec<String> = Vec::new();
    for id in &ids {
        let Some(s) = state.statements.get(id) else {
            continue;
        };
        match standing_of(state, id) {
            Standing::Contested => contested.push(statement_line(state, s)),
            Standing::Unsupported => unsupported.push(statement_line(state, s)),
            Standing::Retracted | Standing::Superseded => retracted.push(statement_line(state, s)),
            Standing::Supported => {}
        }
    }
    if contested.is_empty() && unsupported.is_empty() && retracted.is_empty() {
        return "_Nothing contested._".to_string();
    }
    let mut sections: Vec<String> = Vec::new();
    if !contested.is_empty() {
        sections.push(contested.join("\n"));
    }
    if !unsupported.is_empty() {
        sections.push(format!("#### Unsupported\n\n{}", unsupported.join("\n")));
    }
    if !retracted.is_empty() {
        sections.push(format!("#### Retracted\n\n{}", retracted.join("\n")));
    }
    sections.join("\n\n")
}

fn block_items(state: &State, inquiry: &InquiryId) -> String {
    let mut by_slot: BTreeMap<String, Vec<&Item>> = BTreeMap::new();
    for item in state.items.values() {
        if &item.inquiry == inquiry {
            by_slot.entry(item.slot.clone()).or_default().push(item);
        }
    }
    if by_slot.is_empty() {
        return "_No items yet._".to_string();
    }

    let mut out = String::new();
    for (slot, mut items) in by_slot {
        items.sort_by(|a, b| a.id.cmp(&b.id));
        out.push_str(&format!("#### {slot}\n\n"));
        for it in items {
            let st = state
                .item_states
                .get(&it.id)
                .copied()
                .unwrap_or(ItemState::Open);
            let mark = match st {
                ItemState::Open => ' ',
                ItemState::Done => 'x',
                ItemState::Dropped => '-',
                ItemState::Chosen => '>',
            };
            let text = one_line(&it.text);
            let id = it.id.as_str();
            out.push_str(&format!("- [{mark}] {text} `{id}`"));
            if !it.statements.is_empty() {
                let ss: Vec<String> = it
                    .statements
                    .iter()
                    .map(|sid| {
                        format!(
                            "`{}` ({})",
                            sid.as_str(),
                            standing_word(standing_of(state, sid))
                        )
                    })
                    .collect();
                out.push_str(&format!(" — statements: {}", ss.join(", ")));
            }
            out.push('\n');
            if let Some(parent) = &it.parent {
                out.push_str(&format!("  - parent: `{}`\n", parent.as_str()));
            }
        }
        out.push('\n');
    }
    out.trim_end().to_string()
}

fn block_matrix(state: &State, inquiry: &InquiryId) -> Option<String> {
    let inquiry_items: BTreeSet<ItemId> = state
        .items
        .values()
        .filter(|i| &i.inquiry == inquiry)
        .map(|i| i.id.clone())
        .collect();

    let mut crit: Vec<&Criterion> = state
        .criteria
        .iter()
        .filter(|(id, _)| inquiry_items.contains(*id))
        .map(|(_, c)| c)
        .collect();
    crit.sort_by(|a, b| a.item.cmp(&b.item));
    if crit.is_empty() {
        return None;
    }

    let crit_ids: BTreeSet<ItemId> = crit.iter().map(|c| c.item.clone()).collect();
    let mut opt_ids: BTreeSet<ItemId> = BTreeSet::new();
    for (opt, cid) in state.cells.keys() {
        if crit_ids.contains(cid) {
            opt_ids.insert(opt.clone());
        }
    }
    if opt_ids.is_empty() {
        return None;
    }

    let label = |id: &ItemId| -> String {
        state
            .items
            .get(id)
            .map(|i| one_line(&i.text))
            .unwrap_or_else(|| id.as_str().to_string())
    };

    let mut out = String::new();
    out.push_str("#### Comparison\n\n");

    out.push_str("| option |");
    for c in &crit {
        let name = label(&c.item);
        out.push_str(&format!(
            " {} |",
            esc_cell(&format!(
                "{name} ({}, w={})",
                dir_str(&c.direction),
                fmt_num(c.weight)
            ))
        ));
    }
    out.push('\n');
    out.push_str("| --- |");
    for _ in &crit {
        out.push_str(" --- |");
    }
    out.push('\n');

    for opt in &opt_ids {
        out.push_str(&format!("| {} |", esc_cell(&label(opt))));
        for c in &crit {
            let txt = match state.cells.get(&(opt.clone(), c.item.clone())) {
                Some(cell) => cell_value_str(&cell.value),
                None => "Unknown".to_string(),
            };
            out.push_str(&format!(" {} |", esc_cell(&txt)));
        }
        out.push('\n');
    }

    let ranks = crate::score::rank(state, inquiry, &[]);
    if !ranks.is_empty() {
        out.push_str("\n#### Interval ranks\n\n");
        out.push_str(
            "| option | min | max | best | worst | disqualified by | unknown criteria |\n",
        );
        out.push_str("| --- | --- | --- | --- | --- | --- | --- |\n");
        for r in &ranks {
            let dq = if r.disqualified_by.is_empty() {
                "—".to_string()
            } else {
                r.disqualified_by
                    .iter()
                    .map(|i| format!("`{}`", i.as_str()))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let unk = if r.unknown_criteria.is_empty() {
                "—".to_string()
            } else {
                r.unknown_criteria
                    .iter()
                    .map(|i| format!("`{}`", i.as_str()))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let name = if r.option_text.trim().is_empty() {
                r.option.as_str().to_string()
            } else {
                one_line(&r.option_text)
            };
            out.push_str(&format!(
                "| {} | {} | {} | {} | {} | {} | {} |\n",
                esc_cell(&name),
                fmt_num(r.min_score),
                fmt_num(r.max_score),
                r.best_rank,
                r.worst_rank,
                esc_cell(&dq),
                esc_cell(&unk),
            ));
        }
    }

    out.pop();
    Some(out)
}

fn block_sources(state: &State, inquiry: &InquiryId) -> String {
    let ids = inquiry_statement_ids(state, inquiry);
    let srcs = collect_source_ids(state, &ids);
    if srcs.is_empty() {
        return "_No sources cited yet._".to_string();
    }
    let mut out = String::new();
    for sid in srcs {
        let Some(src) = state.sources.get(&sid) else {
            out.push_str(&format!("- `{}` (missing source record)\n", sid.as_str()));
            continue;
        };
        let title = one_line(&src.title);
        let uri = src.uri.trim();
        let mut meta: Vec<String> = Vec::new();
        let mut origin = origin_str(src.origin).to_string();
        if !src.origin.can_be_evidence() {
            origin.push_str(" (not evidence)");
        }
        meta.push(origin);
        if let Some(p) = &src.published {
            meta.push(format!("published {}", p.0));
        }
        meta.push(format!("retrieved {}", fmt_ts(src.retrieved_at)));
        if !src.extractor.trim().is_empty() {
            meta.push(format!("extractor {}", one_line(&src.extractor)));
        }
        out.push_str(&format!("- **{title}** — {uri} · {}\n", meta.join(" · ")));
    }
    out.trim_end().to_string()
}

fn build_blocks(state: &State, inquiry: &InquiryId) -> Vec<(String, String)> {
    let mut out = vec![
        ("summary".to_string(), block_summary(state, inquiry)),
        ("known".to_string(), block_known(state, inquiry)),
        ("contested".to_string(), block_contested(state, inquiry)),
        ("items".to_string(), block_items(state, inquiry)),
    ];
    if let Some(m) = block_matrix(state, inquiry) {
        out.push(("matrix".to_string(), m));
    }
    out.push(("sources".to_string(), block_sources(state, inquiry)));
    out
}

fn default_page(title: &str, onto_id: &str, blocks: &[(String, String)]) -> String {
    let mut out = String::new();
    out.push_str("---\n");
    out.push_str(&format!("onto_id: {onto_id}\n"));
    out.push_str("onto_generated: true\n");
    out.push_str("---\n\n");
    out.push_str(&format!("# {}\n\n", one_line(title)));
    out.push_str("## My Notes\n\n");
    out.push_str("<!-- Everything outside onto auto blocks is yours. -->\n\n");
    for (id, body) in blocks {
        emit_block(&mut out, id, body);
        out.push('\n');
    }
    out
}

fn render_from_skeleton(
    ordered: &[(String, String)],
    blocks: &BTreeMap<String, String>,
    page: &Page,
    warnings: &mut Vec<String>,
) -> String {
    let mut out = String::new();
    let mut fence: Option<Fence> = None;
    let mut emitted: BTreeSet<String> = BTreeSet::new();

    for raw_line in page.skeleton.split_inclusive('\n') {
        let line = raw_line.strip_suffix('\n').unwrap_or(raw_line);
        let closing = fence.as_ref().is_some_and(|f| fence_close(line, f));
        if fence.is_some() {
            out.push_str(raw_line);
            if closing {
                fence = None;
            }
            continue;
        }
        if let Some(f) = fence_open(line) {
            fence = Some(f);
            out.push_str(raw_line);
            continue;
        }
        if leading_spaces(line) > 3 {
            out.push_str(raw_line);
            continue;
        }
        let trimmed = line.trim();
        let Some(id) = placeholder_id(trimmed) else {
            out.push_str(raw_line);
            continue;
        };
        if !emitted.insert(id.clone()) {
            out.push_str(raw_line);
            continue;
        }

        let disk_body = page.auto_blocks.get(&id);
        let disk_sha = page.auto_hashes.get(&id);

        if let (Some(db), Some(ds)) = (disk_body, disk_sha) {
            let computed = block_sha16(db);
            if ds.as_str() != computed.as_str() {
                out.push_str(&format!(
                    "> [!note] Preserved manual edit from auto block `{id}`\n"
                ));
                for l in db.lines() {
                    let t = l.trim_end();
                    if t.trim().is_empty() {
                        out.push_str(">\n");
                    } else {
                        out.push_str("> ");
                        out.push_str(t);
                        out.push('\n');
                    }
                }
                out.push('\n');
                warnings.push(format!(
                    "auto block `{id}` was edited by hand; content preserved above the regenerated block"
                ));
            }
        }

        match blocks.get(&id) {
            Some(body) => emit_block(&mut out, &id, body),
            None => {
                if let Some(db) = disk_body {
                    emit_block(&mut out, &id, db);
                } else {
                    out.push_str(raw_line);
                }
            }
        }
    }
    // Append any newly materialized auto blocks (e.g. `matrix`) absent from the existing page.
    for (id, body) in ordered {
        if !emitted.contains(id) {
            if !out.ends_with('\n') && !out.is_empty() {
                out.push('\n');
            }
            if !out.ends_with("\n\n") && !out.is_empty() {
                out.push('\n');
            }
            emit_block(&mut out, id, body);
        }
    }
    out
}

/// Render the wiki page for `inquiry`.
///
/// * `disk == None` → fresh Obsidian Markdown page with `onto_id` frontmatter,
///   an open `## My Notes` human area, then all generated auto blocks.
/// * `disk == Some(page)` → all human text in `page.skeleton` is preserved
///   byte-for-byte; auto blocks are regenerated; hand-edited auto blocks are
///   preserved just above their block as a callout and reported as warnings.
///
/// Rendering is idempotent: rendering, writing and re-rendering yields a
/// byte-identical string.
pub fn render_inquiry(
    state: &State,
    inquiry: &InquiryId,
    disk: Option<&Page>,
) -> Result<(String, Vec<String>), PageError> {
    if let Some(page) = disk
        && let Some(existing) = &page.onto_id
        && existing != inquiry.as_str()
    {
        return Err(PageError::ConcurrentEdit(format!(
            "page on disk belongs to `{existing}`, not `{}`",
            inquiry.as_str()
        )));
    }

    let ordered = build_blocks(state, inquiry);
    let map: BTreeMap<String, String> = ordered.iter().cloned().collect();
    let mut warnings: Vec<String> = Vec::new();

    let rendered = match disk {
        None => {
            let title = state
                .inquiries
                .get(inquiry)
                .map(|i| one_line(&i.title))
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| inquiry.as_str().to_string());
            default_page(&title, inquiry.as_str(), &ordered)
        }
        Some(page) => render_from_skeleton(&ordered, &map, page, &mut warnings),
    };

    Ok((rendered, warnings))
}

// ───────────────────────── Writing ─────────────────────────

fn is_retryable(e: &std::io::Error) -> bool {
    if e.kind() == std::io::ErrorKind::PermissionDenied {
        return true;
    }
    matches!(e.raw_os_error(), Some(5) | Some(32))
}

static TMP_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Write `content` to `path` atomically: a unique temp file in the *same* directory is
/// written, `sync_all`ed and then renamed over the target. On Windows a sharing
/// violation / access denied is retried up to 5 times, sleeping 25ms.
pub fn write_atomic_windows_safe(path: &Path, content: &str) -> Result<(), PageError> {
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    std::fs::create_dir_all(parent)?;

    let file_name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "page.md".to_string());
    let seq = TMP_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = parent.join(format!(".{file_name}.{}.{seq}.tmp", std::process::id()));

    let write_res = (|| -> std::io::Result<()> {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(content.as_bytes())?;
        f.sync_all()
    })();
    if let Err(e) = write_res {
        let _ = std::fs::remove_file(&tmp);
        return Err(PageError::Io(e));
    }

    let mut attempt = 0u32;
    loop {
        match std::fs::rename(&tmp, path) {
            Ok(()) => return Ok(()),
            Err(e) => {
                attempt += 1;
                if attempt > 5 || !is_retryable(&e) {
                    let _ = std::fs::remove_file(&tmp);
                    return Err(PageError::Io(e));
                }
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
        }
    }
}

// ───────────────────────── Linting ─────────────────────────

fn extract_wikilinks(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut fence: Option<Fence> = None;
    for raw_line in text.split_inclusive('\n') {
        let line = raw_line.strip_suffix('\n').unwrap_or(raw_line);
        let closing = fence.as_ref().is_some_and(|f| fence_close(line, f));
        if fence.is_some() {
            if closing {
                fence = None;
            }
            continue;
        }
        if let Some(f) = fence_open(line) {
            fence = Some(f);
            continue;
        }
        let mut rest = line;
        while let Some(start) = rest.find("[[") {
            let after = &rest[start + 2..];
            let Some(end) = after.find("]]") else {
                break;
            };
            let inner = &after[..end];
            let target = inner
                .split('|')
                .next()
                .unwrap_or("")
                .split('#')
                .next()
                .unwrap_or("")
                .trim();
            if !target.is_empty() {
                out.push(target.to_string());
            }
            rest = &after[end + 2..];
        }
    }
    out
}

fn normalize_link_target(raw: &str) -> String {
    let base = raw
        .split('|')
        .next()
        .unwrap_or("")
        .split('#')
        .next()
        .unwrap_or("")
        .trim();
    let lower = base.replace('\\', "/").to_ascii_lowercase();
    let last = lower.rsplit('/').next().unwrap_or(&lower);
    last.strip_suffix(".md").unwrap_or(last).to_string()
}

/// Lint a wiki directory: unreadable/unparseable pages, broken `[[wikilinks]]`,
/// orphan `.md` files, and contested statement counts.
pub fn lint_wiki(state: &State, wiki_dir: &Path) -> Vec<LintFinding> {
    let mut findings: Vec<LintFinding> = Vec::new();

    let mut files: Vec<std::path::PathBuf> = Vec::new();
    match std::fs::read_dir(wiki_dir) {
        Ok(rd) => {
            for entry in rd.flatten() {
                let p = entry.path();
                let is_md = p
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("md"));
                if is_md {
                    files.push(p);
                }
            }
        }
        Err(e) => {
            findings.push(LintFinding {
                code: "WIKI_DIR".to_string(),
                target: wiki_dir.to_string_lossy().into_owned(),
                message: format!("cannot read wiki directory: {e}"),
                is_error: true,
            });
            return findings;
        }
    }
    files.sort();

    let mut pages: Vec<(std::path::PathBuf, Page)> = Vec::new();
    for p in &files {
        let raw = match std::fs::read_to_string(p) {
            Ok(t) => t,
            Err(e) => {
                findings.push(LintFinding {
                    code: "WIKI_READ".to_string(),
                    target: p.display().to_string(),
                    message: format!("cannot read page: {e}"),
                    is_error: true,
                });
                continue;
            }
        };
        match read_page(&raw) {
            Ok(page) => pages.push((p.clone(), page)),
            Err(e) => findings.push(LintFinding {
                code: "WIKI_PARSE".to_string(),
                target: p.display().to_string(),
                message: e.to_string(),
                is_error: true,
            }),
        }
    }

    let known: BTreeSet<String> = pages
        .iter()
        .filter_map(|(p, _)| {
            p.file_stem()
                .and_then(|s| s.to_str())
                .map(|s| s.to_ascii_lowercase())
        })
        .collect();

    let mut referenced: BTreeSet<String> = BTreeSet::new();
    for (p, page) in &pages {
        for raw_target in extract_wikilinks(&page.skeleton) {
            let target = normalize_link_target(&raw_target);
            if target.is_empty() {
                continue;
            }
            if known.contains(&target) {
                referenced.insert(target);
            } else {
                findings.push(LintFinding {
                    code: "WIKI_BROKEN_LINK".to_string(),
                    target: p.display().to_string(),
                    message: format!("wikilink target not found: [[{raw_target}]]"),
                    is_error: false,
                });
            }
        }
    }

    for (p, page) in &pages {
        let stem = p
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if page.onto_id.is_none() && !referenced.contains(&stem) {
            findings.push(LintFinding {
                code: "WIKI_ORPHAN".to_string(),
                target: p.display().to_string(),
                message: "page is not linked from anywhere and has no onto_id".to_string(),
                is_error: false,
            });
        }
    }

    let contested = state
        .statements
        .keys()
        .filter(|id| standing_of(state, id) == Standing::Contested)
        .count();
    if contested > 0 {
        findings.push(LintFinding {
            code: "WIKI_CONTESTED".to_string(),
            target: "wiki".to_string(),
            message: format!("{contested} contested statement(s) still need resolution"),
            is_error: false,
        });
    }

    findings
}

// ───────────────────────── Tests ─────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &str) -> String {
        v.to_string()
    }

    fn ts(days: i64) -> Ts {
        Ts(days * 86_400_000)
    }

    fn src(id: &str, origin: Origin) -> Source {
        Source {
            id: SourceId(s(id)),
            origin,
            uri: format!("https://example.org/{id}"),
            title: format!("Source {id}"),
            published: Some(PartialDate("2021-04-05".into())),
            retrieved_at: ts(20_000),
            raw_sha256: "aa".repeat(32),
            text_sha256: "bb".repeat(32),
            extractor: "html".into(),
            supersedes: None,
        }
    }

    fn ev(source: &str, stance: Stance) -> Evidence {
        Evidence {
            source: SourceId(s(source)),
            span: Span { start: 0, end: 5 },
            quote: "quote".into(),
            stance,
        }
    }

    fn stmt(id: &str, text: &str, evidence: Vec<Evidence>) -> Statement {
        Statement {
            id: StatementId(s(id)),
            basis: Basis::Reported,
            modality: Modality::Asserted,
            text: s(text),
            speaker: Some("Someone".into()),
            qualifiers: BTreeMap::new(),
            valid_from: Some(PartialDate("2020".into())),
            valid_to: None,
            evidence,
            support_sets: Vec::new(),
        }
    }

    fn demo_state() -> State {
        let mut st = State::default();
        st.sources
            .insert(SourceId(s("src1")), src("src1", Origin::Web));
        st.statements.insert(
            StatementId(s("S1")),
            stmt(
                "S1",
                "Water boils at 100C at sea level.",
                vec![ev("src1", Stance::Supports)],
            ),
        );
        st.statements.insert(
            StatementId(s("S2")),
            stmt(
                "S2",
                "Sourdough starter doubles in four hours.",
                vec![ev("src1", Stance::Supports), ev("src1", Stance::Challenges)],
            ),
        );
        st.statements.insert(
            StatementId(s("S3")),
            stmt("S3", "The moon is made of cheese.", Vec::new()),
        );

        let inq = InquiryId(s("Q1"));
        st.inquiries.insert(
            inq.clone(),
            InquiryOpen {
                id: inq.clone(),
                title: "Kitchen Questions".into(),
                question: "What makes bread rise?".into(),
                lens: "explore".into(),
            },
        );
        let set = st.inquiry_statements.entry(inq.clone()).or_default();
        for id in ["S1", "S2", "S3"] {
            set.insert(StatementId(s(id)));
        }
        st.items.insert(
            ItemId(s("I1")),
            Item {
                id: ItemId(s("I1")),
                inquiry: inq.clone(),
                slot: "group".into(),
                text: "Fermentation".into(),
                parent: None,
                statements: vec![StatementId(s("S1"))],
            },
        );
        st
    }

    fn matrix_state() -> State {
        let mut st = State::default();
        let inq = InquiryId(s("Q2"));
        st.inquiries.insert(
            inq.clone(),
            InquiryOpen {
                id: inq.clone(),
                title: "Choose an oven".into(),
                question: "Which oven suits a home bakery?".into(),
                lens: "decide".into(),
            },
        );
        let mk_item = |id: &str, slot: &str, text: &str| Item {
            id: ItemId(s(id)),
            inquiry: inq.clone(),
            slot: s(slot),
            text: s(text),
            parent: None,
            statements: Vec::new(),
        };
        st.items
            .insert(ItemId(s("O1")), mk_item("O1", "option", "Deck oven"));
        st.items
            .insert(ItemId(s("O2")), mk_item("O2", "option", "Convection oven"));
        st.items.insert(
            ItemId(s("C1")),
            mk_item("C1", "criterion", "Max temperature"),
        );
        st.items
            .insert(ItemId(s("C2")), mk_item("C2", "criterion", "Price"));
        st.criteria.insert(
            ItemId(s("C1")),
            Criterion {
                item: ItemId(s("C1")),
                weight: 2.0,
                direction: Direction::HigherBetter,
                unit: Some(s("C")),
            },
        );
        st.criteria.insert(
            ItemId(s("C2")),
            Criterion {
                item: ItemId(s("C2")),
                weight: 1.0,
                direction: Direction::LowerBetter,
                unit: Some(s("USD")),
            },
        );
        st.cells.insert(
            (ItemId(s("O1")), ItemId(s("C1"))),
            Cell {
                option: ItemId(s("O1")),
                criterion: ItemId(s("C1")),
                value: CellValue::Number { v: 300.0 },
                statement: None,
            },
        );
        st.cells.insert(
            (ItemId(s("O1")), ItemId(s("C2"))),
            Cell {
                option: ItemId(s("O1")),
                criterion: ItemId(s("C2")),
                value: CellValue::Unknown,
                statement: None,
            },
        );
        st.cells.insert(
            (ItemId(s("O2")), ItemId(s("C1"))),
            Cell {
                option: ItemId(s("O2")),
                criterion: ItemId(s("C1")),
                value: CellValue::Number { v: 250.0 },
                statement: None,
            },
        );
        st.cells.insert(
            (ItemId(s("O2")), ItemId(s("C2"))),
            Cell {
                option: ItemId(s("O2")),
                criterion: ItemId(s("C2")),
                value: CellValue::Number { v: 1200.0 },
                statement: None,
            },
        );
        st
    }

    fn tmp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "onto_wiki_{tag}_{}_{}",
            std::process::id(),
            title_hash6(tag)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    // ── hashing / normalization ──

    #[test]
    fn block_sha16_is_stable_and_normalizing() {
        let a = block_sha16("hello\nworld\n");
        let b = block_sha16("\r\n\r\nhello   \r\nworld\t\r\n\r\n");
        assert_eq!(a, b);
        assert_eq!(a.len(), 16);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, block_sha16("hello\nworld!"));
        assert_eq!(block_sha16(""), block_sha16("\n\n   \n"));
    }

    #[test]
    fn fmt_num_and_ts_behave() {
        assert_eq!(fmt_num(300.0), "300");
        assert_eq!(fmt_num(0.5), "0.5");
        assert_eq!(fmt_num(-0.0), "0");
        assert_eq!(fmt_num(f64::NAN), "n/a");
        assert_eq!(fmt_ts(Ts(0)), "1970-01-01");
        assert_eq!(fmt_ts(Ts(-86_400_000)), "1969-12-31");
    }

    // ── filenames ──

    #[test]
    fn safe_filename_sanitizes_windows_and_posix() {
        let con = safe_filename("CON");
        assert!(con.starts_with("_CON_"), "{con}");
        assert!(con.ends_with(".md"));

        let lower_con = safe_filename("con");
        assert!(lower_con.starts_with("_con_"), "{lower_con}");

        let nul = safe_filename("nul.notes");
        assert!(nul.starts_with("_nul.notes_"), "{nul}");

        let ai = safe_filename("AI/ML");
        assert!(ai.starts_with("AI_ML_"), "{ai}");
        assert!(!ai.contains('/'));

        let weird = safe_filename("a\u{0007}b\u{0000}c:d*e?f\"g<h>i|j\\k");
        assert!(!weird.chars().any(|c| c.is_control()));
        for bad in ['/', '\\', ':', '*', '?', '"', '<', '>', '|'] {
            assert!(!weird.contains(bad), "{weird} still has {bad}");
        }
        assert!(weird.starts_with("a_b_c_d_e_f_g_h_i_j_k_"), "{weird}");

        let dotted = safe_filename("  trailing dots . . ");
        assert!(dotted.ends_with(".md"));
        assert!(!dotted.trim_end_matches(".md").ends_with(' '));
        assert!(!dotted.trim_end_matches(".md").ends_with('.'));

        assert!(safe_filename("").starts_with("untitled_"));
        assert!(safe_filename("   ").starts_with("untitled_"));
    }

    #[test]
    fn safe_filename_hash_disambiguates_and_bounds_length() {
        assert_eq!(
            safe_filename("hello world"),
            safe_filename("hello world"),
            "deterministic"
        );
        assert_ne!(
            safe_filename("Readme"),
            safe_filename("readme"),
            "case collisions must not collide on disk"
        );
        assert_ne!(safe_filename("A"), safe_filename("a"));

        let long = "x".repeat(300);
        let f = safe_filename(&long);
        let stem = f.strip_suffix(".md").expect("md suffix");
        let (body, hash) = stem.rsplit_once('_').expect("hash separator");
        assert!(body.chars().count() <= 64, "stem too long: {}", body.len());
        assert_eq!(hash.len(), 6);
        assert!(hash.chars().all(|c| c.is_ascii_hexdigit()));
    }

    // ── parsing ──

    #[test]
    fn frontmatter_and_blocks_round_trip() {
        let disk = "---\nonto_id: Q1\nonto_generated: true\n---\n\n# Title\n\n## My Notes\n\nhuman\n\n<!-- onto:auto:begin id=summary sha=abc123 -->\n- a\n- b\n<!-- onto:auto:end -->\n\ntail\n";
        let page = read_page(disk).expect("parse");
        assert_eq!(page.onto_id.as_deref(), Some("Q1"));
        assert_eq!(
            page.auto_blocks.get("summary").map(String::as_str),
            Some("- a\n- b\n")
        );
        assert_eq!(
            page.auto_hashes.get("summary").map(String::as_str),
            Some("abc123")
        );
        assert!(page.skeleton.contains("{{onto:summary}}\n"));
        assert!(page.skeleton.contains("human\n"));
        assert!(page.skeleton.contains("tail\n"));
        assert_eq!(page.skeleton.matches("{{onto:summary}}").count(), 1);
        assert!(!page.skeleton.contains("onto:auto:begin"));
    }

    #[test]
    fn crlf_is_normalized() {
        let disk = "---\r\nonto_id: Q1\r\n---\r\n<!-- onto:auto:begin id=a sha=1 -->\r\nx\r\n<!-- onto:auto:end -->\r\n";
        let page = read_page(disk).expect("parse");
        assert_eq!(page.onto_id.as_deref(), Some("Q1"));
        assert_eq!(page.auto_blocks.get("a").map(String::as_str), Some("x\n"));
        assert!(!page.skeleton.contains('\r'));
    }

    #[test]
    fn code_fences_hide_markers() {
        let disk = concat!(
            "---\nonto_id: Q1\n---\n\n## My Notes\n\n",
            "```markdown\n",
            "<!-- onto:auto:begin id=fake sha=deadbeefdeadbeef -->\n",
            "body\n",
            "<!-- onto:auto:end -->\n",
            "```\n\n",
            "~~~\n",
            "<!-- onto:auto:begin id=fake2 sha=0000000000000000 -->\n",
            "<!-- onto:auto:end -->\n",
            "~~~\n\n",
            "<!-- onto:auto:begin id=real sha=abc -->\n",
            "hello\n",
            "<!-- onto:auto:end -->\n",
        );
        let page = read_page(disk).expect("parse");
        assert!(page.auto_blocks.contains_key("real"));
        assert!(!page.auto_blocks.contains_key("fake"));
        assert!(!page.auto_blocks.contains_key("fake2"));
        assert_eq!(
            page.auto_blocks.get("real").map(String::as_str),
            Some("hello\n")
        );
        assert!(page.skeleton.contains("```markdown"));
        assert!(page.skeleton.contains("{{onto:real}}\n"));
    }

    #[test]
    fn broken_markers_error_cleanly() {
        let nested = "<!-- onto:auto:begin id=a sha=1 -->\n<!-- onto:auto:begin id=b sha=2 -->\nx\n<!-- onto:auto:end -->\n";
        assert!(matches!(
            read_page(nested).expect_err("nested"),
            PageError::BrokenMarkers(_)
        ));

        let stray = "hello\n<!-- onto:auto:end -->\n";
        assert!(matches!(
            read_page(stray).expect_err("stray"),
            PageError::BrokenMarkers(_)
        ));

        let unclosed = "<!-- onto:auto:begin id=a sha=1 -->\nx\n";
        assert!(matches!(
            read_page(unclosed).expect_err("unclosed"),
            PageError::BrokenMarkers(_)
        ));

        let dup = "<!-- onto:auto:begin id=a sha=1 -->\nx\n<!-- onto:auto:end -->\n<!-- onto:auto:begin id=a sha=1 -->\ny\n<!-- onto:auto:end -->\n";
        assert!(matches!(
            read_page(dup).expect_err("dup"),
            PageError::DuplicateBlock(id) if id == "a"
        ));

        let open_fence = "```\nnever closed\n";
        assert!(matches!(
            read_page(open_fence).expect_err("fence"),
            PageError::BrokenMarkers(_)
        ));
    }

    // ── rendering ──

    #[test]
    fn default_page_layout() {
        let st = demo_state();
        let inq = InquiryId(s("Q1"));
        let (page, warns) = render_inquiry(&st, &inq, None).expect("render");
        assert!(warns.is_empty());
        assert!(page.starts_with("---\nonto_id: Q1\nonto_generated: true\n---\n"));
        assert!(page.contains("## My Notes"));
        assert!(page.contains("<!-- onto:auto:begin id=summary sha="));
        assert!(page.contains("<!-- onto:auto:begin id=known sha="));
        assert!(page.contains("<!-- onto:auto:begin id=contested sha="));
        assert!(page.contains("<!-- onto:auto:begin id=items sha="));
        assert!(page.contains("<!-- onto:auto:begin id=sources sha="));
        assert!(page.contains("<!-- onto:auto:end -->"));
        // No matrix: no criteria/options in this state.
        assert!(!page.contains("id=matrix sha="));

        let parsed = read_page(&page).expect("parse");
        assert_eq!(parsed.onto_id.as_deref(), Some("Q1"));
        for id in ["summary", "known", "contested", "items", "sources"] {
            assert!(parsed.auto_blocks.contains_key(id), "missing {id}");
        }
        // Every statement shows up somewhere in the page.
        for text in [
            "Water boils at 100C at sea level.",
            "Sourdough starter doubles in four hours.",
            "The moon is made of cheese.",
        ] {
            assert!(page.contains(text), "missing statement text: {text}");
        }
        assert!(page.contains("Fermentation"));
        assert!(page.contains("Source src1"));
    }

    #[test]
    fn matrix_renders_unknown_cells_explicitly() {
        let st = matrix_state();
        let inq = InquiryId(s("Q2"));
        let (page, _) = render_inquiry(&st, &inq, None).expect("render");
        assert!(page.contains("id=matrix sha="), "matrix block missing");
        assert!(page.contains("Deck oven"));
        assert!(page.contains("Convection oven"));
        assert!(page.contains("300"), "value missing");
        assert!(page.contains("1200"), "value missing");
        assert!(page.contains("Unknown"), "unknown cell must be explicit");
        assert!(page.contains("higher_better"));
        assert!(page.contains("lower_better"));

        let parsed = read_page(&page).expect("parse");
        let matrix = parsed.auto_blocks.get("matrix").expect("matrix body");
        assert!(matrix.contains("| option |"));
        assert!(matrix.contains("Max temperature"));
    }

    #[test]
    fn double_render_is_byte_identical() {
        let st = demo_state();
        let inq = InquiryId(s("Q1"));

        let (first, w1) = render_inquiry(&st, &inq, None).expect("r1");
        assert!(w1.is_empty());
        let p1 = read_page(&first).expect("parse1");
        let (second, w2) = render_inquiry(&st, &inq, Some(&p1)).expect("r2");
        assert!(w2.is_empty(), "unexpected warnings: {w2:?}");
        assert_eq!(first, second, "second render drifted");

        let p2 = read_page(&second).expect("parse2");
        let (third, w3) = render_inquiry(&st, &inq, Some(&p2)).expect("r3");
        assert!(w3.is_empty());
        assert_eq!(second, third, "third render drifted");
    }

    #[test]
    fn matrix_page_is_also_idempotent() {
        let st = matrix_state();
        let inq = InquiryId(s("Q2"));
        let (first, _) = render_inquiry(&st, &inq, None).expect("r1");
        let p1 = read_page(&first).expect("parse1");
        let (second, warns) = render_inquiry(&st, &inq, Some(&p1)).expect("r2");
        assert!(warns.is_empty());
        assert_eq!(first, second);
    }

    #[test]
    fn human_text_outside_blocks_is_preserved_byte_for_byte() {
        let st = demo_state();
        let inq = InquiryId(s("Q1"));
        let (first, _) = render_inquiry(&st, &inq, None).expect("r1");

        let human = "## My Notes\n\nHand written line with trailing spaces   \n\tindented note\n\n\nMy second paragraph.\n";
        let edited = first.replace("## My Notes\n\n", human);
        assert_ne!(first, edited);

        let page = read_page(&edited).expect("parse");
        let (second, warns) = render_inquiry(&st, &inq, Some(&page)).expect("r2");
        assert!(warns.is_empty(), "unexpected warnings: {warns:?}");
        assert!(
            second.contains("Hand written line with trailing spaces   \n\tindented note\n\n\nMy second paragraph.\n"),
            "human text was altered"
        );
        assert!(second.starts_with("---\nonto_id: Q1\nonto_generated: true\n---\n"));
    }

    #[test]
    fn manual_edit_inside_auto_block_is_preserved_above_and_warned() {
        let st = demo_state();
        let inq = InquiryId(s("Q1"));
        let (first, _) = render_inquiry(&st, &inq, None).expect("r1");
        let p0 = read_page(&first).expect("parse0");
        let body = p0.auto_blocks.get("known").expect("known").clone();
        let edited_body = format!("{body}my private addition\n");
        let edited = first.replace(&body, &edited_body);

        let page = read_page(&edited).expect("parse edited");
        let (second, warns) = render_inquiry(&st, &inq, Some(&page)).expect("r2");
        assert_eq!(warns.len(), 1, "expected exactly one warning: {warns:?}");
        assert!(warns[0].contains("known"));
        assert!(second.contains("> [!note] Preserved manual edit from auto block `known`"));
        assert!(second.contains("> my private addition"));

        // The regenerated block body matches the pristine render.
        let p2 = read_page(&second).expect("parse2");
        assert_eq!(p2.auto_blocks.get("known"), Some(&body));

        // Converges: another render is stable and warning-free.
        let (third, warns3) = render_inquiry(&st, &inq, Some(&p2)).expect("r3");
        assert!(warns3.is_empty());
        assert_eq!(second, third);
    }

    #[test]
    fn blocks_missing_from_state_are_preserved() {
        let st = demo_state();
        let inq = InquiryId(s("Q1"));
        let (first, _) = render_inquiry(&st, &inq, None).expect("r1");
        let extra = format!(
            "{first}\n<!-- onto:auto:begin id=custom sha={} -->\nhand rolled block\n<!-- onto:auto:end -->\n",
            block_sha16("hand rolled block")
        );
        let page = read_page(&extra).expect("parse");
        let (second, warns) = render_inquiry(&st, &inq, Some(&page)).expect("r2");
        assert!(warns.is_empty());
        assert!(second.contains("hand rolled block"));
        let p2 = read_page(&second).expect("parse2");
        assert_eq!(
            p2.auto_blocks.get("custom").map(String::as_str),
            Some("hand rolled block\n")
        );
    }

    #[test]
    fn concurrent_edit_is_detected() {
        let st = demo_state();
        let page = Page {
            onto_id: Some("OTHER".to_string()),
            skeleton: String::new(),
            auto_blocks: BTreeMap::new(),
            auto_hashes: BTreeMap::new(),
        };
        let err = render_inquiry(&st, &InquiryId(s("Q1")), Some(&page)).expect_err("must fail");
        assert!(matches!(err, PageError::ConcurrentEdit(_)));
    }

    #[test]
    fn unknown_inquiry_still_renders() {
        let st = demo_state();
        let (page, warns) = render_inquiry(&st, &InquiryId(s("NOPE")), None).expect("render");
        assert!(warns.is_empty());
        assert!(page.starts_with("---\nonto_id: NOPE\n"));
        assert!(page.contains("id=summary sha="));
        assert!(page.contains("_No supported statements yet._"));
    }

    // ── writing ──

    #[test]
    fn atomic_write_and_readback() {
        let dir = tmp_dir("atomic");
        let path = dir.join(safe_filename("Kitchen Questions"));
        let content = "# hello\n\nbody line\n";

        write_atomic_windows_safe(&path, content).expect("write");
        assert_eq!(std::fs::read_to_string(&path).expect("read"), content);

        write_atomic_windows_safe(&path, "second version\n").expect("overwrite");
        assert_eq!(
            std::fs::read_to_string(&path).expect("read2"),
            "second version\n"
        );

        let leftovers: Vec<String> = std::fs::read_dir(&dir)
            .expect("ls")
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "temp files left: {leftovers:?}");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn write_creates_missing_parent_directory() {
        let dir = tmp_dir("mkdir");
        let nested = dir.join("a").join("b").join("page.md");
        write_atomic_windows_safe(&nested, "x\n").expect("write nested");
        assert_eq!(std::fs::read_to_string(&nested).expect("read"), "x\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ── linting ──

    #[test]
    fn lint_reports_parse_errors_broken_links_and_orphans() {
        let dir = tmp_dir("lint");
        std::fs::write(
            dir.join("Good.md"),
            "---\nonto_id: A\n---\n\n[[Missing]]\n\n[[Good]]\n",
        )
        .expect("write Good");
        std::fs::write(dir.join("Bad.md"), "<!-- onto:auto:begin id=x sha=1 -->\n")
            .expect("write Bad");
        std::fs::write(dir.join("Orphan.md"), "just notes\n").expect("write Orphan");

        let st = State::default();
        let findings = lint_wiki(&st, &dir);

        assert!(
            findings
                .iter()
                .any(|f| f.code == "WIKI_PARSE" && f.target.contains("Bad.md") && f.is_error),
            "missing parse finding: {findings:?}"
        );
        assert!(
            findings
                .iter()
                .any(|f| f.code == "WIKI_BROKEN_LINK" && f.message.contains("Missing")),
            "missing broken link finding: {findings:?}"
        );
        assert!(
            findings
                .iter()
                .any(|f| f.code == "WIKI_ORPHAN" && f.target.contains("Orphan.md")),
            "missing orphan finding: {findings:?}"
        );
        assert!(
            !findings
                .iter()
                .any(|f| f.code == "WIKI_ORPHAN" && f.target.contains("Good.md")),
            "Good.md must not be an orphan"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn lint_missing_directory_is_an_error_finding() {
        let dir = std::env::temp_dir().join("onto_wiki_definitely_missing_dir_xyz");
        let findings = lint_wiki(&State::default(), &dir);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].code, "WIKI_DIR");
        assert!(findings[0].is_error);
    }

    #[test]
    fn lint_ignores_wikilinks_inside_code_fences() {
        let dir = tmp_dir("lintfence");
        std::fs::write(
            dir.join("Fenced.md"),
            "---\nonto_id: A\n---\n\n```\n[[NotARealLink]]\n```\n\n[[Fenced]]\n",
        )
        .expect("write");
        let findings = lint_wiki(&State::default(), &dir);
        assert!(
            !findings.iter().any(|f| f.code == "WIKI_BROKEN_LINK"),
            "fenced link should be ignored: {findings:?}"
        );
        assert!(!findings.iter().any(|f| f.code == "WIKI_ORPHAN"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn wikilink_targets_normalize_aliases_and_anchors() {
        assert_eq!(normalize_link_target("Notes/Page.md"), "page");
        assert_eq!(normalize_link_target("Page"), "page");
        assert_eq!(normalize_link_target("Page#Heading"), "page");
        let links = extract_wikilinks("see [[Alpha|the first]] and [[Beta#sec]] and [[#local]]\n");
        assert_eq!(links, vec!["Alpha".to_string(), "Beta".to_string()]);
    }

    #[test]
    fn indented_markers_and_fenced_placeholders_stay_inert_and_idempotent() {
        let st = demo_state();
        let inq = InquiryId(s("Q1"));
        let (base, _) = render_inquiry(&st, &inq, None).expect("base render");
        let augmented = base.replace(
            "## My Notes\n",
            "## My Notes\n\n    <!-- onto:auto:begin id=fake sha=0 -->\n    indented code\n    <!-- onto:auto:end -->\n\n```\n{{onto:summary}}\n```\n",
        );
        let parsed = read_page(&augmented).expect("parse augmented");
        assert!(!parsed.auto_blocks.contains_key("fake"));
        let (r1, w1) = render_inquiry(&st, &inq, Some(&parsed)).expect("render 1");
        assert!(w1.is_empty());
        assert!(r1.contains("    <!-- onto:auto:begin id=fake sha=0 -->"));
        assert!(r1.contains("```\n{{onto:summary}}\n```"));
        let parsed2 = read_page(&r1).expect("re-parse must succeed without DuplicateBlock");
        let (r2, w2) = render_inquiry(&st, &inq, Some(&parsed2)).expect("render 2");
        assert!(w2.is_empty());
        assert_eq!(r1, r2);
    }
}
