//! Domain-agnostic text normalization, sentence splitting, quote location, and search indexing.

use std::collections::BTreeSet;

use unicode_normalization::UnicodeNormalization;

use crate::model::Span;

/// NFC normalization, newline canonicalization, zero-width char stripping. Never NFKC.
pub fn normalize(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.nfc().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                out.push('\n');
            }
            '\n' => out.push('\n'),
            '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{FEFF}' => {}
            c => out.push(c),
        }
    }
    out
}

fn is_cjk(c: char) -> bool {
    matches!(c as u32,
        0x3040..=0x309F | 0x30A0..=0x30FF | 0x31F0..=0x31FF // Kana
        | 0xAC00..=0xD7AF | 0x1100..=0x11FF | 0x3130..=0x318F // Hangul
        | 0x4E00..=0x9FFF | 0x3400..=0x4DBF | 0x20000..=0x2A6DF // Han
    )
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn url_prefix(s: &str, idx: usize) -> bool {
    // Bound lookback to 256 bytes so pathological dot-heavy strings stay O(n).
    let mut win_start = idx.saturating_sub(256);
    while win_start < idx && !s.is_char_boundary(win_start) {
        win_start += 1;
    }
    let slice = &s[win_start..idx];
    let token_start = slice
        .rfind(char::is_whitespace)
        .map_or(win_start, |p| win_start + p + 1);
    let token = &s.as_bytes()[token_start..idx];
    token.windows(7).any(|w| w.eq_ignore_ascii_case(b"http://"))
        || token
            .windows(8)
            .any(|w| w.eq_ignore_ascii_case(b"https://"))
}

/// Deterministic sentence splitter over already-normalized text.
pub fn sentences(text: &str) -> Vec<Span> {
    let bytes = text.as_bytes();
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut spans: Vec<Span> = Vec::new();
    let mut start = 0usize;

    let flush = |start: usize, end: usize, spans: &mut Vec<Span>| {
        let raw = &text[start..end];
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            let lead = raw.len() - raw.trim_start().len();
            let s = start + lead;
            let e = s + trimmed.len();
            let s32 = u32::try_from(s).unwrap_or(u32::MAX);
            let e32 = u32::try_from(e).unwrap_or(u32::MAX);
            if s32 < e32 {
                spans.push(Span {
                    start: s32,
                    end: e32,
                });
            }
        }
    };

    for (ci, &(byte_idx, ch)) in chars.iter().enumerate() {
        let b_len = ch.len_utf8();
        let terminator = match ch {
            '\n' => true,
            '。' | '！' | '？' => true,
            '.' | '!' | '?' => {
                // ASCII terminator: ignore decimals and URL dots.
                if ch == '.' {
                    let prev = ci.checked_sub(1).and_then(|i| chars.get(i)).map(|x| x.1);
                    let next = chars.get(ci + 1).map(|x| x.1);
                    let prev_digit = prev.is_some_and(|c| c.is_ascii_digit());
                    let next_digit = next.is_some_and(|c| c.is_ascii_digit());
                    // v0.1 style: letter/underscore before dot and digit after is not a sentence end.
                    let prev_word = prev.is_some_and(is_word);
                    let is_decimal_like = (prev_digit && next_digit) || (prev_word && next_digit);
                    !is_decimal_like && !url_prefix(text, byte_idx)
                } else {
                    true
                }
            }
            _ => false,
        };
        if terminator {
            let end = byte_idx + b_len;
            flush(start, end, &mut spans);
            start = end;
        }
    }
    if start < bytes.len() {
        flush(start, bytes.len(), &mut spans);
    }
    spans
}

/// Exact occurrences, else whitespace-collapsed fallback mapping back to `text`.
pub fn find_quote(text: &str, quote: &str) -> Vec<Span> {
    let q = normalize(quote);
    if q.trim().is_empty() || text.is_empty() {
        return Vec::new();
    }
    let mut out = non_overlapping(text, &q);
    if !out.is_empty() {
        return out;
    }

    // Whitespace-collapsed fallback.
    let (collapsed, map) = collapse_with_map(text);
    let needle = collapse_str(&q);
    if needle.is_empty() {
        return Vec::new();
    }
    let mut pos = 0usize;
    while let Some(rel) = collapsed[pos..].find(&needle) {
        let c_start = pos + rel;
        let c_end = c_start + needle.len();
        let orig_start = map[c_start];
        let orig_end = map[c_end - 1] + 1;
        let s32 = u32::try_from(orig_start).unwrap_or(u32::MAX);
        let e32 = u32::try_from(orig_end).unwrap_or(u32::MAX);
        if s32 < e32 {
            out.push(Span {
                start: s32,
                end: e32,
            });
        }
        pos = c_end;
    }
    out
}

fn non_overlapping(text: &str, needle: &str) -> Vec<Span> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while let Some(rel) = text[pos..].find(needle) {
        let start = pos + rel;
        let end = start + needle.len();
        let s32 = u32::try_from(start).unwrap_or(u32::MAX);
        let e32 = u32::try_from(end).unwrap_or(u32::MAX);
        if s32 < e32 {
            out.push(Span {
                start: s32,
                end: e32,
            });
        }
        pos = end;
    }
    out
}

fn collapse_str(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Collapsed string plus map from each collapsed byte to original byte offset.
fn collapse_with_map(text: &str) -> (String, Vec<usize>) {
    let mut out = String::new();
    let mut map: Vec<usize> = Vec::new();
    let mut pending_space = false;
    let mut started = false;
    for (idx, ch) in text.char_indices() {
        if ch.is_whitespace() {
            if started {
                pending_space = true;
            }
            continue;
        }
        if pending_space {
            out.push(' ');
            map.push(idx);
            pending_space = false;
        }
        started = true;
        out.push(ch);
        for k in 0..ch.len_utf8() {
            map.push(idx + k);
        }
    }
    (out, map)
}

/// Script-run index: Latin/digit lowercase tokens; CJK overlapping 2-grams + trailing 1-char.
pub fn index_text(text: &str) -> String {
    let norm: String = text
        .nfc()
        .collect::<String>()
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .chars()
        .filter(|c| !matches!(c, '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{FEFF}'))
        .collect();
    let mut tokens: Vec<String> = Vec::new();
    let mut buf = String::new();
    let mut cjk_buf: Vec<char> = Vec::new();

    let flush_word = |buf: &mut String, tokens: &mut Vec<String>| {
        if !buf.is_empty() {
            let low: String = buf.chars().flat_map(char::to_lowercase).collect();
            tokens.push(low);
            buf.clear();
        }
    };
    let flush_cjk = |cjk: &mut Vec<char>, tokens: &mut Vec<String>| {
        if cjk.is_empty() {
            return;
        }
        if cjk.len() == 1 {
            tokens.push(cjk[0].to_string());
        } else {
            for w in cjk.windows(2) {
                let mut s = String::new();
                s.push(w[0]);
                s.push(w[1]);
                tokens.push(s);
            }
            if let Some(last) = cjk.last() {
                tokens.push(last.to_string());
            }
        }
        cjk.clear();
    };

    for ch in norm.chars() {
        if ch == '"' || (ch.is_control() && !ch.is_whitespace()) {
            continue;
        }
        if is_cjk(ch) {
            flush_word(&mut buf, &mut tokens);
            cjk_buf.push(ch);
        } else if is_word(ch) || ch.is_ascii_digit() {
            flush_cjk(&mut cjk_buf, &mut tokens);
            buf.push(ch);
        } else {
            flush_word(&mut buf, &mut tokens);
            flush_cjk(&mut cjk_buf, &mut tokens);
        }
    }
    flush_word(&mut buf, &mut tokens);
    flush_cjk(&mut cjk_buf, &mut tokens);
    tokens.join(" ")
}

/// Build a safe FTS-ish query string from user input; `None` if no terms remain.
pub fn compile_query(user: &str) -> Option<String> {
    let norm = normalize(user);
    let mut groups: Vec<(bool, Vec<char>)> = Vec::new();
    let mut cur: Vec<char> = Vec::new();
    let mut cur_is_cjk: Option<bool> = None;
    for ch in norm.chars() {
        if ch == '"' || (ch.is_control() && !ch.is_whitespace()) {
            continue;
        }
        if is_cjk(ch) {
            if cur_is_cjk == Some(false) && !cur.is_empty() {
                groups.push((false, std::mem::take(&mut cur)));
            }
            cur_is_cjk = Some(true);
            cur.push(ch);
        } else if is_word(ch) || ch.is_ascii_digit() {
            if cur_is_cjk == Some(true) && !cur.is_empty() {
                groups.push((true, std::mem::take(&mut cur)));
            }
            cur_is_cjk = Some(false);
            cur.push(ch);
        } else if !cur.is_empty() {
            groups.push((cur_is_cjk.unwrap_or(false), std::mem::take(&mut cur)));
            cur_is_cjk = None;
        }
    }
    if !cur.is_empty() {
        groups.push((cur_is_cjk.unwrap_or(false), cur));
    }

    let mut terms: Vec<String> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for (all_cjk, g) in groups {
        let cleaned: String = g
            .into_iter()
            .filter(|c| *c != '"' && !c.is_control())
            .collect();
        if cleaned.is_empty() {
            continue;
        }
        if all_cjk {
            let chars: Vec<char> = cleaned.chars().collect();
            if chars.len() == 1 {
                let t = format!("\"{}\"*", chars[0]);
                if seen.insert(t.clone()) {
                    terms.push(t);
                }
            } else if chars.len() == 2 {
                let t = format!("\"{}{}\"", chars[0], chars[1]);
                if seen.insert(t.clone()) {
                    terms.push(t);
                }
            } else {
                let parts: Vec<String> = chars
                    .windows(2)
                    .map(|w| format!("{}{}", w[0], w[1]))
                    .collect();
                let phrase = parts.join(" ");
                let t = format!("\"{phrase}\"");
                if seen.insert(t.clone()) {
                    terms.push(t);
                }
            }
        } else {
            let low: String = cleaned.chars().flat_map(char::to_lowercase).collect();
            let t = format!("\"{low}\"");
            if seen.insert(t.clone()) {
                terms.push(t);
            }
        }
    }
    if terms.is_empty() {
        None
    } else {
        // A quoted operator is literal input, never promote it to syntax.
        terms.truncate(64);
        if user.contains('"')
            && terms
                .iter()
                .any(|s| matches!(s.as_str(), "\"or\"" | "\"and\"" | "\"not\""))
        {
            return Some(terms.join(" "));
        }
        Some(terms.join(" OR "))
    }
}

/// Char-boundary-safe snippet centered around the first matched query token.
pub fn make_snippet(text: &str, query: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars {
        return text.to_string();
    }
    // Build case-folded string alongside a byte->original-char-index map so
    // expanding folds (e.g. Turkish 'İ' -> "i\u{307}") never corrupt char indices.
    let mut lower = String::with_capacity(text.len());
    let mut byte_to_char: Vec<usize> = Vec::with_capacity(text.len());
    for (ci, ch) in chars.iter().enumerate() {
        for lc in ch.to_lowercase() {
            let start_b = lower.len();
            lower.push(lc);
            let added = lower.len() - start_b;
            for _ in 0..added {
                byte_to_char.push(ci);
            }
        }
    }
    let tokens: Vec<String> = query
        .split_whitespace()
        .map(|t| t.trim_matches('"').trim_end_matches('*').to_lowercase())
        .filter(|t| !t.is_empty())
        .collect();

    let mut center = 0usize;
    for tok in &tokens {
        if let Some(byte_idx) = lower.find(tok.as_str()) {
            center = byte_to_char.get(byte_idx).copied().unwrap_or(chars.len());
            break;
        }
    }

    let budget = max_chars.saturating_sub(3);
    if budget == 0 {
        return format!(
            "{}...",
            chars[..max_chars.min(chars.len())]
                .iter()
                .collect::<String>()
        );
    }
    let half = budget / 2;
    let start = center
        .saturating_sub(half)
        .min(chars.len().saturating_sub(budget));
    let end = (start + budget).min(chars.len());
    let body: String = chars[start..end].iter().collect();
    let trimmed = body.trim();
    if trimmed.len() == body.len() {
        format!("{body}...")
    } else {
        // Preserve clean truncation; still char-safe.
        let compact: String = body.trim().to_string();
        format!("{compact}...")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn norm_strips_zero_width_and_crlf() {
        let raw = "a\u{200B}b\r\nc\rd\u{FEFF}e";
        assert_eq!(normalize(raw), "ab\nc\nde");
    }

    #[test]
    fn norm_nfd_hangul_to_nfc() {
        // NFD '가' is U+1100 U+1161; NFC is U+AC00.
        let nfd = "\u{1100}\u{1161}";
        let out = normalize(nfd);
        assert_eq!(out, "가");
    }

    #[test]
    fn norm_no_nfkc() {
        // NFKC would turn full-width 'Ａ' into 'A'. NFC must not.
        assert_eq!(normalize("Ａ"), "Ａ");
    }

    #[test]
    fn sentences_basic_ascii() {
        let t = "Hello world. This is fine! Next?";
        let s = sentences(t);
        assert_eq!(s.len(), 3);
        assert_eq!(&t[s[0].start as usize..s[0].end as usize], "Hello world.");
        assert_eq!(&t[s[1].start as usize..s[1].end as usize], "This is fine!");
        assert_eq!(&t[s[2].start as usize..s[2].end as usize], "Next?");
    }

    #[test]
    fn sentences_decimal_not_split() {
        let t = "Rate is 3.5% today. Next one.";
        let s = sentences(t);
        assert_eq!(s.len(), 2);
        assert_eq!(
            &t[s[0].start as usize..s[0].end as usize],
            "Rate is 3.5% today."
        );
    }

    #[test]
    fn sentences_version_token_not_split() {
        let t = "Model v0.1 works well. Done.";
        let s = sentences(t);
        assert_eq!(s.len(), 2);
        assert!(t[s[0].start as usize..s[0].end as usize].contains("v0.1"));
    }

    #[test]
    fn sentences_url_not_split_on_dot() {
        let t = "See http://example.com now. Next one.";
        let s = sentences(t);
        assert_eq!(s.len(), 2);
        assert!(t[s[0].start as usize..s[0].end as usize].contains("http://example.com"));
    }

    #[test]
    fn sentences_cjk_terminators() {
        let t = "기준금리가 오른다。 다음 문장！ 그리고？";
        let s = sentences(t);
        assert_eq!(s.len(), 3);
    }

    #[test]
    fn sentences_newline_split() {
        let t = "line one\nline two\n\nline three";
        let s = sentences(t);
        assert_eq!(s.len(), 3);
    }

    #[test]
    fn sentences_empty() {
        assert!(sentences("").is_empty());
        assert!(sentences("   \n  ").is_empty());
    }

    #[test]
    fn sentences_utf8_boundaries() {
        let t = "가나다. 라마바.";
        for sp in sentences(t) {
            assert!(t.is_char_boundary(sp.start as usize));
            assert!(t.is_char_boundary(sp.end as usize));
        }
    }

    #[test]
    fn find_quote_exact_and_non_overlapping() {
        let t = "aaa bbb aaa";
        let hits = find_quote(t, "aaa");
        assert_eq!(hits.len(), 2);
        assert_eq!(&t[hits[0].start as usize..hits[0].end as usize], "aaa");
    }

    #[test]
    fn find_quote_whitespace_fallback() {
        let t = "the   quick\n\tbrown  fox jumps";
        let hits = find_quote(t, "quick brown fox");
        assert_eq!(hits.len(), 1);
        let sl = &t[hits[0].start as usize..hits[0].end as usize];
        assert_eq!(sl, "quick\n\tbrown  fox");
    }

    #[test]
    fn find_quote_none() {
        assert!(find_quote("hello world", "zzz").is_empty());
    }

    #[test]
    fn find_quote_empty_quote() {
        assert!(find_quote("hello", "   ").is_empty());
    }

    #[test]
    fn index_korean_bigrams() {
        let idx = index_text("기준금리");
        assert_eq!(idx, "기준 준금 금리 리");
    }

    #[test]
    fn index_two_char_korean() {
        let idx = index_text("금리");
        assert_eq!(idx, "금리 리");
    }

    #[test]
    fn index_single_char_korean() {
        let idx = index_text("돈");
        assert_eq!(idx, "돈");
    }

    #[test]
    fn index_mixed_ai_semiconductor() {
        let idx = index_text("AI반도체");
        assert_eq!(idx, "ai 반도 도체 체");
    }

    #[test]
    fn index_lowercases_latin() {
        assert_eq!(index_text("DeepSeek"), "deepseek");
    }

    #[test]
    fn index_empty() {
        assert_eq!(index_text(""), "");
    }

    #[test]
    fn query_ascii_lowercased_quoted() {
        let q = compile_query("DeepSeek-1214").unwrap();
        assert!(q.contains("\"deepseek\""));
        assert!(q.contains("\"1214\""));
    }

    #[test]
    fn query_handles_ampersand_and_space() {
        let q = compile_query("S&P 500").unwrap();
        assert!(q.contains("\"s\""));
        assert!(q.contains("\"p\""));
        assert!(q.contains("\"500\""));
    }

    #[test]
    fn query_cplusplus_safe() {
        let q = compile_query("C++").unwrap();
        assert_eq!(q, "\"c\"");
    }

    #[test]
    fn query_single_cjk_prefix() {
        let q = compile_query("금").unwrap();
        assert_eq!(q, "\"금\"*");
    }

    #[test]
    fn query_two_cjk_quoted() {
        let q = compile_query("금리").unwrap();
        assert_eq!(q, "\"금리\"");
    }

    #[test]
    fn query_long_cjk_phrase() {
        let q = compile_query("기준금리").unwrap();
        assert_eq!(q, "\"기준 준금 금리\"");
    }

    #[test]
    fn query_strips_injection_quotes() {
        let q = compile_query("a\" OR \"b").unwrap();
        // Quotes stripped; words remain as quoted tokens.
        assert!(!q.contains("OR"));
        assert!(q.contains("\"a\""));
        assert!(q.contains("\"b\""));
    }

    #[test]
    fn query_empty_returns_none() {
        assert!(compile_query("").is_none());
        assert!(compile_query("   ---   ").is_none());
        assert!(compile_query("\"\"\"").is_none());
    }

    #[test]
    fn query_control_chars_stripped() {
        let q = compile_query("ab\u{0007}cd").unwrap();
        assert_eq!(q, "\"abcd\"");
    }

    #[test]
    fn snippet_center_on_match() {
        let text = "lorem ipsum dolor sit amet consectetur adipiscing elit sed do eiusmod tempor";
        let snip = make_snippet(text, "consectetur", 30);
        assert!(snip.chars().count() <= 30);
        assert!(snip.contains("consectetur") || snip.ends_with("..."));
    }

    #[test]
    fn snippet_short_text_unchanged() {
        assert_eq!(make_snippet("short", "sh", 100), "short");
    }

    #[test]
    fn snippet_zero_max() {
        assert_eq!(make_snippet("some text", "text", 0), "");
    }

    #[test]
    fn snippet_char_safe_multibyte() {
        let text = "한국어 문장입니다. 기준금리 결정과 관련된 내용이 여기에 있습니다.";
        let snip = make_snippet(text, "기준금리", 20);
        assert!(snip.chars().count() <= 20);
    }

    #[test]
    fn snippet_no_match_returns_prefix() {
        let text = "abcdefghijklmnopqrstuvwxyz";
        let snip = make_snippet(text, "zzz", 10);
        assert!(snip.chars().count() <= 10);
        assert!(snip.ends_with("..."));
    }

    #[test]
    fn snippet_handles_turkish_expanding_lowercase_safely() {
        let text = "İİİİİİİİİİİİİİİİ target word here at the end of a long Turkish string";
        let snip = make_snippet(text, "target", 24);
        assert!(snip.chars().count() <= 24);
        assert!(snip.contains("target"), "snippet lost match: {snip}");
    }
}
