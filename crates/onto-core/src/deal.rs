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
    rat::Rat,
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
    DerivedCounterfactual,
}

impl Stratum {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Friction => "friction",
            Self::RemoteCluster => "remote_cluster",
            Self::RareMotif => "rare_motif",
            Self::DerivedCounterfactual => "derived_counterfactual",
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

/// Only prose is serialized. The opaque lookup label stays in memory.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BlindCard {
    #[serde(skip)]
    pub card_id: String,
    pub text: String,
}

/// One generator-facing hand of blind cards.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BlindHand {
    #[serde(skip)]
    pub hand: usize,
    pub cards: Vec<BlindCard>,
}

/// Generator-facing blind output. Contains ZERO stratum labels, source titles, entity IDs,
/// statement IDs, or numerical scores.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BlindDeck {
    #[serde(skip)]
    pub hands_requested: usize,
    #[serde(skip)]
    pub per_hand_requested: usize,
    #[serde(skip)]
    pub dealt_total: usize,
    #[serde(skip)]
    pub shortfall: usize,
    #[serde(skip)]
    pub disjoint: bool,
    #[serde(skip)]
    pub equalized: bool,
    pub hands: Vec<BlindHand>,
}

impl BlindDeck {
    /// Render clean prompt-ready blind hands with zero ledger metadata.
    pub fn render_plain(&self) -> String {
        let mut out = String::new();
        for hand in &self.hands {
            for card in &hand.cards {
                let _ = writeln!(out, "{}", card.text);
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
    pub packet: Option<usize>,
    pub kind: String,
    pub evidence: Vec<StatementId>,
    pub score: Option<Rat>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandDose {
    pub hand: usize,
    pub raw: usize,
    pub delivered: usize,
    pub hinge_cards: usize,
    pub hinge_dose: Option<Rat>,
    pub shortfall: usize,
}

/// Full audit trail mapping opaque card IDs back to ledger statements and strata.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DealKey {
    pub seed: String,
    pub equalized: bool,
    pub pool_sizes: StratumCounts,
    pub entries: Vec<KeyEntry>,
    pub raw: usize,
    pub delivered: usize,
    pub shortfall: usize,
    pub hinge_cards: usize,
    pub hinge_dose: Option<Rat>,
    pub hands: Vec<HandDose>,
    pub policy: String,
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
    _priority: u64,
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
    let content_key = content_norm(&equalize_quote(&rendered_text));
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
    // The first anchor is already ranked by corpus rarity.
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

#[derive(Clone, Copy, Debug, Default)]
pub struct DealOptions {
    pub include_derived: bool,
    pub no_jepa: bool,
}

#[derive(Clone)]
struct Packet {
    ids: [StatementId; 2],
    evidence: Vec<StatementId>,
    kind: &'static str,
    score: Rat,
    tie: String,
}
struct Pool<'a> {
    seed: &'a str,
    cards: BTreeMap<StatementId, Candidate>,
    frequency: BTreeMap<String, usize>,
    packets: Vec<Packet>,
    endpoints: BTreeSet<String>,
    derived: Vec<(Vec<StatementId>, String)>,
}
impl Pool<'_> {
    fn pair(&mut self, kind: &'static str, ids: &[StatementId], strength: Rat) {
        if ids.len() < 2 || ids.iter().any(|id| !self.cards.contains_key(id)) {
            return;
        }
        let mut endpoints: Vec<_> = ids.iter().collect();
        endpoints.sort_by_key(|id| &self.cards[*id].content_sha256);
        endpoints.dedup_by_key(|id| &self.cards[*id].content_key);
        // Retain full provenance even when only two quotes fit.
        let mut best: Option<Packet> = None;
        for (i, &a) in endpoints.iter().enumerate() {
            for &b in &endpoints[..i] {
                let (x, y) = (&self.cards[a], &self.cards[b]);
                if x.content_key == y.content_key {
                    continue;
                }
                let atom = |card: &Candidate| -> i128 {
                    let sum: usize = card.tokens.iter().map(|w| self.frequency[w]).sum();
                    (sum.max(1) as i128) * 16 / card.tokens.len().max(1) as i128 + 1
                };
                let cross = if x.cluster != y.cluster { 2 } else { 1 };
                let Ok(score) = Rat::new(cross, atom(x) + atom(y)).and_then(|r| r.mul(strength))
                else {
                    continue;
                };
                let tie = sha256_hex(
                    format!("{}|{}|{}", self.seed, x.content_sha256, y.content_sha256).as_bytes(),
                );
                let p = Packet {
                    ids: [a.clone(), b.clone()],
                    evidence: ids.to_vec(),
                    kind,
                    score,
                    tie,
                };
                if best.as_ref().is_none_or(|v| packet_order(&p, v).is_lt()) {
                    best = Some(p);
                }
            }
        }
        if let Some(p) = best {
            for id in &p.ids {
                self.endpoints.insert(self.cards[id].content_key.clone());
            }
            self.packets.push(p);
        }
    }
}
fn packet_order(a: &Packet, b: &Packet) -> std::cmp::Ordering {
    b.score
        .cmp_checked(a.score)
        .unwrap_or(std::cmp::Ordering::Equal)
        .then_with(|| a.tie.cmp(&b.tie))
        .then_with(|| a.kind.cmp(b.kind))
}

fn clean(text: &str) -> bool {
    !text
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .any(|w| {
            let w = w.to_ascii_lowercase();
            [
                "st_",
                "src_",
                "ent_",
                "meas_",
                "stmt_",
                "hyp_",
                "lnk_",
                "ms_",
                "source_id",
                "statement_id",
                "derived_counterfactual",
                "remote_cluster",
                "rare_motif",
            ]
            .iter()
            .any(|p| w.starts_with(p))
        })
}

fn motif_vertices(s: &State, scope: Option<&InquiryId>) -> usize {
    let mut ids = BTreeSet::new();
    let mut refined = BTreeSet::new();
    for h in s
        .hyperlinks
        .values()
        .filter(|h| within(s, &h.statement, scope) && !inactive(s, &h.statement))
    {
        ids.extend(h.members.iter().map(|m| &m.entity));
        if let Some(l) = &h.refines {
            refined.insert(l);
        }
    }
    for l in s.links.values().filter(|l| {
        within(s, &l.statement, scope) && !inactive(s, &l.statement) && !refined.contains(&l.id)
    }) {
        ids.extend([&l.src, &l.dst]);
    }
    ids.len()
}
fn dose(n: usize, total: usize) -> Option<Rat> {
    Rat::new(n as i128, total as i128).ok()
}

pub fn deal(
    s: &State,
    texts: &BTreeMap<SourceId, String>,
    req: DealRequest<'_>,
) -> Result<DealOutcome, String> {
    deal_with_options(s, texts, req, DealOptions::default())
}

/// Packet selection is atomic. Unpaired context, if available, is ranked by
/// source diversity and rarity, never counted as a hinge or sampled uniformly.
pub fn deal_with_options(
    s: &State,
    texts: &BTreeMap<SourceId, String>,
    req: DealRequest<'_>,
    options: DealOptions,
) -> Result<DealOutcome, String> {
    if !(1..=MAX_HANDS).contains(&req.hands) || !(1..=MAX_PER_HAND).contains(&req.per_hand) {
        return Err("hands and per_hand must be between 1 and 1024".into());
    }
    let target = req.hands * req.per_hand;
    let clusters = causal::canonical_sources(s);
    let a = gates::analysis(s, req.scope, texts)?;
    let (report, precedents) = gates::with_precedents(s, req.scope, &a, texts);
    let near = crate::near::from_analysis(s, req.scope, &a, &[]);
    let worlds = worlds::from_analysis(s, &a, &[])?;
    let expected = expect::from_analysis(s, &a, &worlds, &near, precedents)?;
    let p = crate::program::from_analysis(s, req.scope, &a, &report);
    let pred = crate::predict::from_analysis(s, req.scope, &a, &p, !options.no_jepa);
    let mut pool = Pool {
        seed: req.seed,
        cards: BTreeMap::new(),
        frequency: BTreeMap::new(),
        packets: vec![],
        endpoints: BTreeSet::new(),
        derived: vec![],
    };
    for id in s.statements.keys().filter(|id| within(s, id, req.scope)) {
        if let Some(c) = extract_candidate(
            s,
            id,
            Stratum::RemoteCluster,
            &clusters,
            req.equalize_format,
            0,
        ) && clean(&c.rendered_text)
        {
            for w in &c.tokens {
                *pool.frequency.entry(w.clone()).or_default() += 1;
            }
            pool.cards.insert(id.clone(), c);
        }
    }
    let mut singles = BTreeSet::new();
    for g in &report.gates {
        if let Gate::Open { condition, .. } = g {
            singles.insert(condition.clone());
            for link in s.hyperlinks.values().filter(|h| h.statement == *condition) {
                for m in link
                    .members
                    .iter()
                    .filter(|m| !matches!(m.role, HyperRole::Condition | HyperRole::Inhibitor))
                {
                    let related = s
                        .mentions
                        .iter()
                        .filter_map(|(st, e)| (e == &m.entity).then_some(st))
                        .chain(
                            s.measurements
                                .values()
                                .filter_map(|r| (r.entity == m.entity).then_some(&r.statement)),
                        );
                    for st in related.filter(|id| *id != condition) {
                        pool.pair(
                            "open_gate",
                            &[condition.clone(), st.clone()],
                            Rat::integer(2),
                        );
                    }
                }
            }
        }
    }
    for c in &a.gauge.conflicts {
        pool.pair("gauge", &c.statements, Rat::integer(4));
    }
    for f in &a.balances.findings {
        pool.pair("balance", &f.statements, Rat::integer(4));
    }
    for x in &a.balances.residuals {
        pool.pair("residual", &x.statements, Rat::integer(3));
        pool.derived.push((
            x.statements.clone(),
            format!("The stated parts leave a remainder in {}.", x.interval),
        ));
    }
    for x in &a.balances.rollups {
        if x.residual.sign() != 0 {
            let ids: Vec<_> = x.statements.iter().cloned().collect();
            pool.pair("control_volume", &ids, Rat::integer(3));
            pool.derived.push((
                ids,
                format!(
                    "The total minus the stated parts is in {} {}.",
                    x.residual, x.unit
                ),
            ));
        }
    }
    for x in &a.forks {
        if let (Some(u), Some(v)) = (s.measurements.get(&x.a), s.measurements.get(&x.b)) {
            pool.pair(
                "basis_fork",
                &[u.statement.clone(), v.statement.clone()],
                Rat::integer(3),
            );
        }
    }
    for x in &expected.provenance_shifts {
        pool.pair("provenance", &x.statements, Rat::integer(3));
    }
    for item in &near.items {
        if let crate::near::NearMissKind::MetricSplit {
            entity,
            metric_a,
            metric_b,
            period,
            dim_key,
        } = item
        {
            let rows = |metric: &str| {
                a.index
                    .slots
                    .iter()
                    .filter(|(k, _)| {
                        &k.entity == entity
                            && k.metric == metric
                            && &k.period == period
                            && crate::near::dimension_key(&k.dim) == *dim_key
                    })
                    .flat_map(|(_, rs)| rs.iter().map(|r| &r.m.statement))
                    .collect::<Vec<_>>()
            };
            let right = rows(metric_b);
            for x in rows(metric_a) {
                for &y in &right {
                    if matches!((pool.cards.get(x),pool.cards.get(y)),(Some(l),Some(r)) if l.cluster!=r.cluster)
                    {
                        pool.pair("metric_split", &[x.clone(), y.clone()], Rat::integer(2));
                    }
                }
            }
        }
    }
    for h in &a.holes.holes {
        if h.kind == crate::conservation::HoleKind::RatioLeg {
            pool.pair("ratio_hole", &h.licensed_by, Rat::integer(2));
        }
        // Only use the precommitted arithmetic, with every licensing quote present.
        if h.closes_cycle && !h.arithmetic.is_empty() {
            pool.derived
                .push((h.licensed_by.clone(), h.arithmetic.clone()));
        }
    }
    for x in &pred.tier_a {
        if x.energy.gap.n == 0 {
            continue;
        }
        let mut ids = vec![x.statement.clone()];
        ids.extend(x.evidence.iter().cloned());
        let strength = x
            .energy
            .e_exact
            .add(Rat::ONE)
            .and_then(|v| v.mul(Rat::ONE.add(x.energy.parallax)?))
            .unwrap_or(Rat::ONE);
        pool.pair("exact_surprise", &ids, strength);
        if let Some(m) = s.measurements.get(&x.measurement) {
            pool.derived.push((
                ids,
                format!(
                    "The two ranges for {} are separated by {} in canonical units.",
                    m.metric, x.energy.gap
                ),
            ));
        }
    }
    if let Ok(trace) = p.run(crate::program::Query::Base) {
        for t in trace.tipping_points {
            let Some(l) = p
                .trusted_assumptions
                .cost_0
                .iter()
                .find(|l| l.var == t.variable)
            else {
                continue;
            };
            for &r in &t.binding {
                let Some(rule) = p.rules.get(r) else { continue };
                let bound = match rule {
                    crate::program::Rule::AtLeast(_, b) | crate::program::Rule::AtMost(_, b) => *b,
                    _ => continue,
                };
                let Some(other) = p.trusted_assumptions.cost_0.iter().find(|l| l.var == bound)
                else {
                    continue;
                };
                let before = pool.packets.len();
                pool.pair(
                    "threshold",
                    &[l.statement.clone(), other.statement.clone()],
                    Rat::integer(4),
                );
                if let Some(packet) = pool.packets.get_mut(before) {
                    packet.evidence = t.statements.clone();
                }
            }
            pool.derived.push((
                t.statements,
                format!(
                    "Increasing {} by {} in canonical units reaches the stated boundary at {}.",
                    l.metric, t.increment, t.level
                ),
            ));
        }
    }
    if motif_vertices(s, req.scope) >= 32 {
        for b in motif::bisociate(s, req.scope, 32) {
            if b.tag == crate::discover::EpistemicTag::Signal
                && Rat::decimal(&b.estimated_fdr.to_string())
                    .and_then(|q| q.mul(Rat::integer(5)))
                    .and_then(|q| q.cmp_checked(Rat::ONE))
                    .is_ok_and(|o| !o.is_gt())
            {
                pool.pair("motif", &b.examples, Rat::integer(2));
            }
        }
    }
    pool.packets.sort_by(packet_order);
    let mut used = BTreeSet::new();
    let mut hands: Vec<Vec<Candidate>> = vec![vec![]; req.hands];
    let mut hinge_counts = vec![0; req.hands];
    let mut private = BTreeMap::new();
    let mut selected = 0;
    let start = (motif::hash(req.seed.as_bytes()) % req.hands as u64) as usize;
    let mut cursor = start;
    let mut friction = BTreeSet::new();
    let mut motifs = BTreeSet::new();
    for packet in &pool.packets {
        let [x, y] = packet.ids.each_ref().map(|id| &pool.cards[id]);
        let stratum = if packet.kind == "motif" {
            Stratum::RareMotif
        } else {
            Stratum::Friction
        };
        let set = if stratum == Stratum::RareMotif {
            &mut motifs
        } else {
            &mut friction
        };
        set.extend([x.content_key.clone(), y.content_key.clone()]);
        if used.contains(&x.content_key) || used.contains(&y.content_key) {
            continue;
        }
        let Some(h) = (0..req.hands)
            .map(|j| (cursor + j) % req.hands)
            .find(|&j| hands[j].len() + 2 <= req.per_hand)
        else {
            continue;
        };
        selected += 1;
        for mut c in [x.clone(), y.clone()] {
            c.stratum = stratum;
            used.insert(c.content_key.clone());
            private.insert(
                c.content_key.clone(),
                (
                    Some(selected),
                    packet.kind,
                    packet.evidence.clone(),
                    Some(packet.score),
                ),
            );
            hands[h].push(c);
        }
        hinge_counts[h] += 2;
        cursor = (h + 1) % req.hands;
    }
    let mut other = vec![];
    let mut open = vec![];
    let mut seen = pool.endpoints.clone();
    for (id, card) in &pool.cards {
        if !seen.insert(card.content_key.clone()) {
            continue;
        }
        if singles.contains(id) {
            friction.insert(card.content_key.clone());
            let mut c = card.clone();
            c.stratum = Stratum::Friction;
            open.push(c);
        } else if !card.tokens.is_empty() {
            other.push(card.clone());
        }
    }
    // Context is explicitly non-hinge, chosen by scarcity and lexical
    // separation. Every endpoint of an unplaced packet stays unavailable.
    let pool_sizes = StratumCounts {
        friction: friction.len(),
        rare_motif: motifs.difference(&friction).count(),
        remote_cluster: other.len(),
    };
    let rank = |c: &Candidate| {
        let frequency: usize = c.tokens.iter().map(|w| pool.frequency[w]).sum();
        (
            frequency * 1024 / c.tokens.len().max(1),
            seeded_key(req.seed, c.stratum, &c.content_sha256),
        )
    };
    open.sort_by_cached_key(rank);
    other.sort_by_cached_key(rank);
    let mut other = order_remote_clusters(other, req.seed, target).into_iter();
    let mut open = open.into_iter();
    for pos in 0..req.per_hand {
        for j in 0..req.hands {
            let h = (j + start) % req.hands;
            if hands[h].len() > pos {
                continue;
            }
            let next = if pos % 2 == 0 {
                open.next().or_else(|| other.next())
            } else {
                other.next().or_else(|| open.next())
            };
            if let Some(card) = next {
                used.insert(card.content_key.clone());
                hands[h].push(card);
            }
        }
    }
    let raw = hands.iter().map(Vec::len).sum::<usize>();
    let mut audit = vec![];
    let mut entries = vec![];
    let mut blind = vec![];
    for (idx, mut cards) in hands.into_iter().enumerate() {
        let hand = idx + 1;
        let base = cards.len();
        if options.include_derived {
            let ids: BTreeSet<_> = cards.iter().map(|c| &c.statement_id).collect();
            if let Some((support, body)) = pool.derived.iter().find(|(support, body)| {
                !support.is_empty()
                    && support.iter().all(|st| ids.contains(st))
                    && clean(body)
                    && !used.contains(&content_norm(body))
            }) {
                let mut derived = pool.cards[&support[0]].clone();
                derived.rendered_text = equalize_quote(body);
                derived.content_key = content_norm(&derived.rendered_text);
                derived.content_sha256 = sha256_hex(derived.content_key.as_bytes());
                derived.stratum = Stratum::DerivedCounterfactual;
                derived.source_id = None;
                derived.source_title = None;
                derived.verbatim_quote.clear();
                if used.insert(derived.content_key.clone()) {
                    private.insert(
                        derived.content_key.clone(),
                        (None, "derived_counterfactual", support.clone(), None),
                    );
                    cards.push(derived);
                }
            }
        }
        audit.push(HandDose {
            hand,
            raw: base,
            delivered: cards.len(),
            hinge_cards: hinge_counts[idx],
            hinge_dose: dose(hinge_counts[idx], cards.len()),
            shortfall: req.per_hand - base,
        });
        cards.sort_by_cached_key(|c| {
            sha256_hex(format!("{}|hand{hand}|{}", req.seed, c.content_sha256).as_bytes())
        });
        let mut rendered = vec![];
        for (index, c) in cards.into_iter().enumerate() {
            let card_id = format!("H{hand}-C{}", index + 1);
            let (packet, kind, evidence, score) = private
                .remove(&c.content_key)
                .unwrap_or_else(|| (None, "ranked_context", vec![c.statement_id.clone()], None));
            entries.push(KeyEntry {
                hand,
                card_id: card_id.clone(),
                stratum: c.stratum,
                statement_id: c.statement_id,
                source_id: c.source_id,
                source_title: c.source_title,
                verbatim_quote: c.verbatim_quote,
                content_sha256: c.content_sha256,
                packet,
                kind: kind.to_owned(),
                evidence,
                score,
            });
            rendered.push(BlindCard {
                card_id,
                text: c.rendered_text,
            });
        }
        blind.push(BlindHand {
            hand,
            cards: rendered,
        });
    }
    let delivered = entries.len();
    let deck = BlindDeck {
        hands_requested: req.hands,
        per_hand_requested: req.per_hand,
        dealt_total: delivered,
        shortfall: target - raw,
        disjoint: true,
        equalized: req.equalize_format,
        hands: blind,
    };
    let key = DealKey {
        seed: req.seed.into(),
        equalized: req.equalize_format,
        pool_sizes,
        entries,
        shortfall: target - raw,
        raw,
        delivered,
        hinge_cards: 2 * selected,
        hinge_dose: dose(2 * selected, delivered),
        hands: audit,
        policy: "ranked disjoint greedy pairs, then ranked non-hinge context".into(),
    };
    Ok(DealOutcome { deck, key })
}
