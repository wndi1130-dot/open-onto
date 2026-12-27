//! Equalizing-Lens disjoint raw-quote dealer.
//!
//! The ledger selects across three empirically live strata (friction, remote source clusters,
//! and rare structural motifs), while each generator receives ONLY uniform plain-prose raw
//! quotes in disjoint hands. All provenance, stratum labels, and ledger IDs remain strictly
//! in the separate [`DealKey`] audit artifact.
use crate::{
    causal, diverge, expect,
    gates::{self, Gate},
    horizon::within,
    model::*,
    motif,
    state::inactive,
    store::sha256_hex,
    worlds,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

/// Selection stratum recorded ONLY in [`DealKey`], never in [`BlindDeck`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stratum {
    Friction,
    RemoteCluster,
    RareMotif,
}

impl Stratum {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Friction => "friction",
            Self::RemoteCluster => "remote_cluster",
            Self::RareMotif => "rare_motif",
        }
    }
}

/// Configuration for [`deal`].
#[derive(Clone, Debug)]
pub struct DealRequest<'a> {
    pub scope: Option<&'a InquiryId>,
    pub hands: usize,
    pub per_hand: usize,
    pub seed: &'a str,
    /// Strip markdown tables, headings, and list bullets into uniform plain prose so structured
    /// tables and buried field-note asides arrive with identical visual salience.
    pub equalize_format: bool,
}

impl Default for DealRequest<'_> {
    fn default() -> Self {
        Self {
            scope: None,
            hands: 4,
            per_hand: 6,
            seed: "default",
            equalize_format: true,
        }
    }
}

/// Counts of unique deduplicated candidate quotes available per stratum before dealing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StratumCounts {
    pub friction: usize,
    pub remote_cluster: usize,
    pub rare_motif: usize,
}

impl StratumCounts {
    pub fn total(self) -> usize {
        self.friction + self.remote_cluster + self.rare_motif
    }
}

/// One generator-facing blind card: opaque label + plain text ONLY.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlindCard {
    pub card_id: String,
    pub text: String,
}

/// One generator-facing hand of blind cards.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlindHand {
    pub hand: usize,
    pub cards: Vec<BlindCard>,
}

/// Generator-facing blind output. Contains ZERO stratum labels, source titles, entity IDs,
/// statement IDs, or numerical scores.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlindDeck {
    pub seed: String,
    pub hands_requested: usize,
    pub per_hand_requested: usize,
    pub dealt_total: usize,
    pub shortfall: usize,
    pub disjoint: bool,
    pub equalized: bool,
    pub hands: Vec<BlindHand>,
}

impl BlindDeck {
    /// Render clean prompt-ready blind hands with zero ledger metadata.
    pub fn render_plain(&self) -> String {
        let mut out = String::new();
        for hand in &self.hands {
            let _ = writeln!(out, "=== HAND {} ===", hand.hand);
            for card in &hand.cards {
                let _ = writeln!(out, "[{}] {}", card.card_id, card.text);
            }
            out.push('\n');
        }
        out
    }
}

/// Audit entry kept strictly in [`DealKey`] (written only to `--key-file`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyEntry {
    pub hand: usize,
    pub card_id: String,
    pub stratum: Stratum,
    pub statement_id: StatementId,
    pub source_id: Option<SourceId>,
    pub source_title: Option<String>,
    pub verbatim_quote: String,
    pub content_sha256: String,
}

/// Full audit trail mapping opaque card IDs back to ledger statements and strata.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DealKey {
    pub seed: String,
    pub equalized: bool,
    pub pool_sizes: StratumCounts,
    pub entries: Vec<KeyEntry>,
}

/// Combined output returned by [`deal`]. Callers MUST keep `key` separate from `deck`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DealOutcome {
    pub deck: BlindDeck,
    pub key: DealKey,
}

#[derive(Clone)]
struct Candidate {
    stratum: Stratum,
    statement_id: StatementId,
    source_id: Option<SourceId>,
    source_title: Option<String>,
    cluster: Option<SourceId>,
    verbatim_quote: String,
    rendered_text: String,
    content_key: String,
    content_sha256: String,
    tokens: BTreeSet<String>,
    simhash: u64,
    priority: u64,
}

/// Flatten markdown table rows, heading prefixes, bold/italic wrappers, and list bullets into
/// uniform plain prose without dropping factual numbers, comparison operators, or words.
pub fn equalize_quote(raw: &str) -> String {
    let mut parts = Vec::new();
    for line in raw.replace("\r\n", "\n").lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        // Drop pure markdown table divider lines such as `| --- | ---: |`.
        if is_table_separator(trimmed) {
            continue;
        }
        // Only split markdown table rows, never inline notation such as `P(A|B)`.
        let is_table_row =
            trimmed.starts_with('|') || trimmed.ends_with('|') || trimmed.matches('|').count() >= 2;
        if is_table_row {
            let cells: Vec<&str> = trimmed
                .trim_matches('|')
                .split('|')
                .map(str::trim)
                .filter(|c| !c.is_empty())
                .collect();
            if !cells.is_empty() {
                parts.push(cells.join(" — "));
                continue;
            }
        }
        let stripped = strip_markdown_prefix(trimmed);
        if !stripped.is_empty() {
            parts.push(stripped.to_owned());
        }
    }
    let joined = parts.join(" ").replace("**", "").replace("__", "");
    joined.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_table_separator(line: &str) -> bool {
    let mut has_dash = false;
    for ch in line.chars() {
        match ch {
            '-' => has_dash = true,
            '|' | ':' | ' ' | '\t' => {}
            _ => return false,
        }
    }
    has_dash && line.contains('|')
}

fn strip_markdown_prefix(line: &str) -> &str {
    let mut s = line.trim_start();
    // Leading heading hashes (`### Title`).
    if s.starts_with('#') {
        let rest = s.trim_start_matches('#');
        if rest.starts_with(char::is_whitespace) {
            s = rest.trim_start();
        }
    }
    // Leading blockquote (`> text`), preserving numeric comparisons like `> 90%`, `>= 50`, or `> -2.1`.
    while let Some(rest) = s.strip_prefix('>') {
        let after = rest.trim_start();
        let signed_num = after.strip_prefix(['-', '+']).is_some_and(|r| {
            r.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '$' | '€' | '£' | '¥' | '₩'))
        });
        if signed_num
            || after.starts_with(|c: char| {
                c.is_ascii_digit() || matches!(c, '=' | '$' | '€' | '£' | '¥' | '₩')
            })
        {
            break;
        }
        s = after;
    }
    // Leading unordered bullet (`- `, `* `, `• `), preserving negative numbers like `- 2.1 pp`.
    for prefix in ["- ", "* ", "+ ", "• ", "▪ "] {
        if let Some(rest) = s.strip_prefix(prefix) {
            let after = rest.trim_start();
            if matches!(prefix, "- " | "+ ")
                && after.starts_with(|c: char| {
                    c.is_ascii_digit() || matches!(c, '$' | '€' | '£' | '¥' | '₩')
                })
            {
                break;
            }
            s = after;
            break;
        }
    }
    s.trim()
}

fn tokenize(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 2)
        .map(str::to_lowercase)
        .collect()
}

fn content_norm(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn lexical_distance(a: &Candidate, b: &Candidate) -> f64 {
    let inter = a.tokens.intersection(&b.tokens).count();
    let union = a.tokens.len() + b.tokens.len() - inter;
    let jaccard_dist = if union == 0 {
        1.0
    } else {
        1.0 - (inter as f64 / union as f64)
    };
    let hamming = (a.simhash ^ b.simhash).count_ones() as f64 / 64.0;
    0.7 * jaccard_dist + 0.3 * hamming
}

fn extract_candidate(
    s: &State,
    st_id: &StatementId,
    stratum: Stratum,
    clusters: &BTreeMap<SourceId, SourceId>,
    equalize: bool,
    priority: u64,
) -> Option<Candidate> {
    if inactive(s, st_id) {
        return None;
    }
    let st = s.statements.get(st_id)?;
    let mut best_ev: Option<&Evidence> = None;
    for ev in &st.evidence {
        let Some(src) = s.sources.get(&ev.source) else {
            continue;
        };
        if !src.origin.can_be_evidence() || ev.quote.trim().is_empty() {
            continue;
        }
        let better = best_ev.is_none_or(|prev| {
            (ev.stance == Stance::Supports && prev.stance != Stance::Supports)
                || (ev.stance == prev.stance && ev.quote.len() > prev.quote.len())
        });
        if better {
            best_ev = Some(ev);
        }
    }
    let ev = best_ev?;
    let src = s.sources.get(&ev.source)?;
    let cluster = clusters
        .get(&ev.source)
        .cloned()
        .unwrap_or_else(|| ev.source.clone());
    let (verbatim_quote, source_id, source_title, cluster) = (
        ev.quote.trim().to_owned(),
        Some(ev.source.clone()),
        Some(src.title.clone()),
        Some(cluster),
    );
    let rendered_text = if equalize {
        equalize_quote(&verbatim_quote)
    } else {
        verbatim_quote.clone()
    };
    if rendered_text.trim().is_empty() {
        return None;
    }
    let content_key = content_norm(&rendered_text);
    let content_sha256 = sha256_hex(content_key.as_bytes());
    let tokens = tokenize(&rendered_text);
    let simhash = diverge::simhash(&rendered_text);
    Some(Candidate {
        stratum,
        statement_id: st_id.clone(),
        source_id,
        source_title,
        cluster,
        verbatim_quote,
        rendered_text,
        content_key,
        content_sha256,
        tokens,
        simhash,
        priority,
    })
}

fn seeded_key(seed: &str, stratum: Stratum, content_sha256: &str) -> String {
    sha256_hex(format!("{seed}|{}|{content_sha256}", stratum.as_str()).as_bytes())
}

fn order_remote_clusters(
    mut items: Vec<Candidate>,
    seed: &str,
    max_picks: usize,
) -> Vec<Candidate> {
    if items.len() <= 1 {
        return items;
    }
    // Sort deterministically by content-addressed seed hash first (zero ID-order dependence).
    items.sort_by_cached_key(|c| seeded_key(seed, Stratum::RemoteCluster, &c.content_sha256));
    let mut ordered = Vec::with_capacity(items.len());
    ordered.push(items.remove(0));
    while !items.is_empty() && ordered.len() < max_picks {
        let mut best_idx = 0usize;
        let mut best_dist = -1.0f64;
        let mut best_tie = String::new();
        for (idx, cand) in items.iter().enumerate() {
            let min_dist = ordered
                .iter()
                .map(|chosen| lexical_distance(cand, chosen))
                .fold(f64::INFINITY, f64::min);
            let tie = seeded_key(seed, Stratum::RemoteCluster, &cand.content_sha256);
            let better = (min_dist - best_dist).abs() > 1e-12 && min_dist > best_dist
                || (min_dist - best_dist).abs() <= 1e-12 && tie < best_tie;
            if best_dist < 0.0 || better {
                best_idx = idx;
                best_dist = min_dist;
                best_tie = tie;
            }
        }
        ordered.push(items.remove(best_idx));
    }
    ordered.extend(items);
    ordered
}

const MAX_HANDS: usize = 1024;
const MAX_PER_HAND: usize = 1024;

/// Deal disjoint equalized plain-prose hands across Friction, RemoteCluster, and RareMotif.
pub fn deal(
    s: &State,
    texts: &BTreeMap<SourceId, String>,
    req: DealRequest<'_>,
) -> Result<DealOutcome, String> {
    if req.hands == 0 || req.per_hand == 0 {
        return Err("hands and per_hand must be at least 1".into());
    }
    if req.hands > MAX_HANDS || req.per_hand > MAX_PER_HAND {
        return Err(format!(
            "hands ({}) and per_hand ({}) must be at most {}",
            req.hands, req.per_hand, MAX_HANDS
        ));
    }
    let target_total = req
        .hands
        .checked_mul(req.per_hand)
        .ok_or_else(|| "hands * per_hand overflow".to_owned())?;
    let clusters = causal::canonical_sources(s);

    // 1. Collect Friction stratum from live conservation, gates, and expectations.
    let analysis = gates::analysis(s, req.scope, texts)?;
    let worlds = worlds::from_analysis(s, &analysis, &[])?;
    let (gate_report, precedents) = gates::with_precedents(s, req.scope, &analysis, texts);
    let near = crate::near::from_analysis(s, req.scope, &analysis, &[]);
    let expect_report = expect::from_analysis(s, &analysis, &worlds, &near, precedents)?;

    let mut friction_ids = BTreeSet::<StatementId>::new();
    for g in &gate_report.gates {
        if let Gate::Open { condition, .. } = g {
            friction_ids.insert(condition.clone());
        }
    }
    for c in &analysis.gauge.conflicts {
        friction_ids.extend(c.statements.iter().cloned());
    }
    for f in &analysis.balances.findings {
        friction_ids.extend(f.statements.iter().cloned());
    }
    for sig in &analysis.balances.residuals {
        friction_ids.extend(sig.statements.iter().cloned());
    }
    for shift in &expect_report.provenance_shifts {
        friction_ids.extend(shift.statements.iter().cloned());
    }
    for exp in expect_report
        .ledger
        .iter()
        .chain(&expect_report.structural_silences)
    {
        if matches!(
            exp.outcome,
            expect::Outcome::Broken | expect::Outcome::Silent
        ) && let expect::Licence::Quoted(st_id) = &exp.licence
        {
            friction_ids.insert(st_id.clone());
        }
    }

    // 2. Collect RareMotif stratum from repaired rarity/FDR motif bridges.
    let mut bridges = motif::bisociate(s, req.scope, 32);
    bridges.sort_by(|a, b| {
        let a_ok = a.estimated_fdr <= motif::MAX_FDR;
        let b_ok = b.estimated_fdr <= motif::MAX_FDR;
        b_ok.cmp(&a_ok)
            .then_with(|| b.rarity_bits.total_cmp(&a.rarity_bits))
            .then_with(|| b.score.total_cmp(&a.score))
    });
    let mut motif_ids = Vec::<(StatementId, u64)>::new();
    let mut seen_motif_st = BTreeSet::new();
    for (rank, br) in bridges.iter().enumerate() {
        for st_id in &br.examples {
            if seen_motif_st.insert(st_id.clone()) {
                motif_ids.push((st_id.clone(), rank as u64));
            }
        }
    }

    // Build deduplicated pools (precedence: Friction > RareMotif > RemoteCluster).
    let mut claimed_content = BTreeSet::<String>::new();

    let mut friction_pool = Vec::new();
    for st_id in &friction_ids {
        if !within(s, st_id, req.scope) {
            continue;
        }
        if let Some(c) = extract_candidate(
            s,
            st_id,
            Stratum::Friction,
            &clusters,
            req.equalize_format,
            0,
        ) && claimed_content.insert(c.content_key.clone())
        {
            friction_pool.push(c);
        }
    }
    friction_pool
        .sort_by_cached_key(|c| seeded_key(req.seed, Stratum::Friction, &c.content_sha256));

    let mut motif_pool = Vec::new();
    for (st_id, rank) in motif_ids {
        if !within(s, &st_id, req.scope) {
            continue;
        }
        if let Some(c) = extract_candidate(
            s,
            &st_id,
            Stratum::RareMotif,
            &clusters,
            req.equalize_format,
            rank,
        ) && claimed_content.insert(c.content_key.clone())
        {
            motif_pool.push(c);
        }
    }
    motif_pool.sort_by(|a, b| {
        a.priority.cmp(&b.priority).then_with(|| {
            seeded_key(req.seed, Stratum::RareMotif, &a.content_sha256).cmp(&seeded_key(
                req.seed,
                Stratum::RareMotif,
                &b.content_sha256,
            ))
        })
    });

    // 3. Collect RemoteCluster stratum: best quote per canonical source cluster (plus spillover).
    let mut by_cluster = BTreeMap::<SourceId, Vec<Candidate>>::new();
    for st_id in s.statements.keys() {
        if !within(s, st_id, req.scope) {
            continue;
        }
        let Some(c) = extract_candidate(
            s,
            st_id,
            Stratum::RemoteCluster,
            &clusters,
            req.equalize_format,
            0,
        ) else {
            continue;
        };
        if claimed_content.contains(&c.content_key) {
            continue;
        }
        let Some(cluster) = c.cluster.clone() else {
            continue;
        };
        by_cluster.entry(cluster).or_default().push(c);
    }

    let mut primary_remote = Vec::new();
    let mut secondary_remote = Vec::new();
    for mut list in by_cluster.into_values() {
        // Deduplicate within cluster by content_key deterministically (content-hash, never ID).
        list.sort_by(|a, b| {
            b.tokens.len().cmp(&a.tokens.len()).then_with(|| {
                seeded_key(req.seed, Stratum::RemoteCluster, &a.content_sha256).cmp(&seeded_key(
                    req.seed,
                    Stratum::RemoteCluster,
                    &b.content_sha256,
                ))
            })
        });
        let mut first = true;
        for cand in list {
            if !claimed_content.insert(cand.content_key.clone()) {
                continue;
            }
            if first {
                primary_remote.push(cand);
                first = false;
            } else {
                secondary_remote.push(cand);
            }
        }
    }
    let mut remote_pool = order_remote_clusters(primary_remote, req.seed, target_total);
    secondary_remote
        .sort_by_cached_key(|c| seeded_key(req.seed, Stratum::RemoteCluster, &c.content_sha256));
    remote_pool.extend(secondary_remote);

    let pool_sizes = StratumCounts {
        friction: friction_pool.len(),
        remote_cluster: remote_pool.len(),
        rare_motif: motif_pool.len(),
    };

    // Deal strictly without replacement across hands using an independent per-hand stratum
    // cursor so every hand cycles evenly through all populated strata regardless of `hands % k`.
    let mut strata: [std::collections::VecDeque<Candidate>; 3] =
        [friction_pool.into(), remote_pool.into(), motif_pool.into()];
    let mut hands_raw: Vec<Vec<Candidate>> = (0..req.hands).map(|_| Vec::new()).collect();
    let mut cursors: Vec<usize> = (0..req.hands).map(|h| h % 3).collect();
    let mut dealt = 0usize;

    for slot in 0..req.per_hand {
        for (h_idx, hand) in hands_raw.iter_mut().enumerate() {
            let mut picked = None;
            for offset in 0..3 {
                let s_idx = (cursors[h_idx] + offset) % 3;
                if let Some(c) = strata[s_idx].pop_front() {
                    picked = Some(c);
                    cursors[h_idx] = (s_idx + 1) % 3;
                    break;
                }
            }
            if let Some(card) = picked {
                hand.push(card);
                dealt += 1;
            } else {
                break;
            }
        }
        if dealt < (slot + 1) * req.hands {
            break;
        }
    }

    // Shuffle card order inside each hand by content-addressed seed hash so position never leaks stratum!
    let mut blind_hands = Vec::with_capacity(req.hands);
    let mut key_entries = Vec::with_capacity(dealt);
    for (idx, mut cards) in hands_raw.into_iter().enumerate() {
        let hand_num = idx + 1;
        cards.sort_by_cached_key(|c| {
            sha256_hex(format!("{}|hand{hand_num}|{}", req.seed, c.content_sha256).as_bytes())
        });
        let mut blind_cards = Vec::with_capacity(cards.len());
        for (c_idx, card) in cards.into_iter().enumerate() {
            let card_id = format!("H{hand_num}-C{}", c_idx + 1);
            blind_cards.push(BlindCard {
                card_id: card_id.clone(),
                text: card.rendered_text,
            });
            key_entries.push(KeyEntry {
                hand: hand_num,
                card_id,
                stratum: card.stratum,
                statement_id: card.statement_id,
                source_id: card.source_id,
                source_title: card.source_title,
                verbatim_quote: card.verbatim_quote,
                content_sha256: card.content_sha256,
            });
        }
        blind_hands.push(BlindHand {
            hand: hand_num,
            cards: blind_cards,
        });
    }

    let deck = BlindDeck {
        seed: req.seed.to_owned(),
        hands_requested: req.hands,
        per_hand_requested: req.per_hand,
        dealt_total: dealt,
        shortfall: target_total.saturating_sub(dealt),
        disjoint: true,
        equalized: req.equalize_format,
        hands: blind_hands,
    };
    let key = DealKey {
        seed: req.seed.to_owned(),
        equalized: req.equalize_format,
        pool_sizes,
        entries: key_entries,
    };
    Ok(DealOutcome { deck, key })
}
