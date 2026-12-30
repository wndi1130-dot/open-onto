//! Qualitative conditions, provenance and independent coverage counters.
//! All evidence is scoped to active records. A mention never decides polarity.
use crate::{
    causal,
    conservation::{self, Analysis},
    horizon::{ValueGroup, within},
    model::*,
    period::{self, Cal, Part, Period},
    quantity::{self, Slot},
    quotient::name_key,
    text,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Mismatch {
    Document,
    Period,
    Regime,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Gate {
    Open {
        condition: StatementId,
        quote: String,
    },
    Addressed {
        condition: StatementId,
        quote: String,
        by: Vec<(StatementId, String)>,
    },
    OutOfScope {
        law: String,
        mismatches: Vec<Mismatch>,
        witness: String,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct SentenceCensus {
    pub total: usize,
    pub covered: usize,
    pub uncovered: usize,
    pub uncovered_samples: Vec<(SourceId, String)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BreakKind {
    Level,
    Slope,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RegimeBreak {
    pub entity: EntityId,
    pub metric: String,
    pub unit: String,
    /// First period on the changed side of the split.
    pub period: String,
    pub kind: BreakKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StoppedReporting {
    pub entity: EntityId,
    pub metric: String,
    pub last_reported: String,
    pub latest_period: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct SingletonStats {
    pub singletons: usize,
    pub total_metrics: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct RadarCounters {
    pub sentence_census: SentenceCensus,
    pub unpriced_transfers: usize,
    pub regime_breaks: Vec<RegimeBreak>,
    pub flood: usize,
    pub laws_missing_one_leg: usize,
    pub stopped_reporting: Vec<StoppedReporting>,
    pub singleton_metrics: SingletonStats,
    pub slots_lost_to_agreement: usize,
    pub unknown_width: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct GatesReport {
    pub gates: Vec<Gate>,
    /// Representative -> all original condition statements and their extractor families.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub condition_origins: ConditionOrigins,
    pub radar: RadarCounters,
}

/// One-sided 95% upper bound after n independent trials with zero events.
pub fn zero_event_upper_95(n: usize) -> Option<f64> {
    (n > 0).then(|| 1.0 - 0.05_f64.powf(1.0 / n as f64))
}

/// Counts for one distinct reading in a slot. Copies are documents, not votes.
pub fn origin_roots(value: &ValueGroup) -> (usize, usize) {
    (value.documents.len(), value.origins.len())
}

fn quote_key(quote: &str) -> String {
    name_key(quote)
}

struct Roots(Vec<usize>);
impl Roots {
    fn find(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }

    fn join(&mut self, i: usize, j: usize) {
        let (a, b) = (self.find(i), self.find(j));
        self.0[a.max(b)] = a.min(b);
    }
}

// A Jaccard match needs at least ceil(11*n/20) shingles of overlap for
// either set of n shingles. Their first shared shingle must therefore
// be in both prefixes under a common order. Index rare shingles first
// to avoid an all-pairs comparison on a repeated header or footer.
fn merge_similar(quotes: &BTreeMap<String, usize>, roots: &mut Roots) {
    if quotes.len() < 2 {
        return;
    }
    // Intern whole five-word slices once. All subsequent comparisons are
    // between deterministic integer IDs, without hash collisions.
    let mut identifiers = BTreeMap::new();
    let mut frequency = Vec::new();
    let mut sets = Vec::new();
    for (quote, &i) in quotes {
        // The normalized spelling has exactly one space between words.
        let starts: Vec<_> = std::iter::once(0)
            .chain(quote.match_indices(' ').map(|(pos, _)| pos + 1))
            .chain([quote.len() + 1])
            .collect();
        if starts.len() < 6 {
            continue;
        }
        let mut grams: Vec<_> = starts
            .windows(6)
            .map(|w| {
                *identifiers
                    .entry(&quote[w[0]..w[5] - 1])
                    .or_insert_with(|| {
                        frequency.push(0usize);
                        frequency.len() - 1
                    })
            })
            .collect();
        grams.sort_unstable();
        grams.dedup();
        for &g in &grams {
            frequency[g] += 1;
        }
        sets.push((i, grams));
    }
    let mut postings = vec![Vec::<usize>::new(); frequency.len()];
    // With a copy flood the prefix lists themselves can all be long.
    // Once the new quote has joined every preceding root, only index it.
    let mut processed = BTreeSet::new();
    let mut seen = vec![usize::MAX; sets.len()];
    for (idx, &(i, ref grams)) in sets.iter().enumerate() {
        processed.insert(roots.find(i));
        let mut prefix = grams.clone();
        prefix.sort_unstable_by_key(|&g| (frequency[g], g));
        prefix.truncate(grams.len() + 1 - (11 * grams.len()).div_ceil(20));
        for g in prefix {
            let prior = &mut postings[g];
            for &other in prior.iter() {
                if processed.len() == 1 {
                    break;
                }
                if seen[other] == idx {
                    continue;
                }
                seen[other] = idx;
                let (j, ref rhs) = sets[other];
                let (n, m) = (grams.len(), rhs.len());
                if 20 * n.min(m) < 11 * n.max(m) || roots.find(i) == roots.find(j) {
                    continue;
                }
                // 20 * intersection >= 11 * union, with no float rounding.
                let need = (11 * (n + m)).div_ceil(31);
                let (mut a, mut b, mut common) = (0, 0, 0);
                while common + (n - a).min(m - b) >= need {
                    match grams[a].cmp(&rhs[b]) {
                        std::cmp::Ordering::Less => a += 1,
                        std::cmp::Ordering::Greater => b += 1,
                        std::cmp::Ordering::Equal => {
                            common += 1;
                            if common >= need {
                                processed.remove(&roots.find(i).max(roots.find(j)));
                                roots.join(i, j);
                                break;
                            }
                            a += 1;
                            b += 1;
                        }
                    }
                }
            }
            prior.push(idx);
        }
    }
}

/// Called once by the shared slot partition, never across disagreeing values.
pub(crate) fn cluster_origins<'a>(
    s: &'a State,
    group: &ValueGroup,
    canonical: &BTreeMap<SourceId, SourceId>,
    quote_keys: &mut BTreeMap<&'a str, String>,
) -> Vec<Vec<StatementId>> {
    // Every supported statement from one canonical document is already
    // connected by the document rule. Keep all IDs, and skip shingling.
    if group.statements.len() < 2
        || group.documents.first().is_some_and(|first| {
            let root = canonical.get(first).unwrap_or(first);
            group
                .documents
                .iter()
                .all(|d| canonical.get(d).unwrap_or(d) == root)
                && group.statements.iter().all(|id| {
                    s.statements
                        .get(id)
                        .is_some_and(|st| st.evidence.iter().any(|e| e.stance == Stance::Supports))
                })
        })
    {
        return vec![group.statements.clone()];
    }
    let mut roots = Roots((0..group.statements.len()).collect());
    let mut docs = BTreeMap::new();
    let mut speakers = BTreeMap::new();
    let mut quotes = BTreeMap::new();
    for (i, id) in group.statements.iter().enumerate() {
        let Some(st) = s.statements.get(id) else {
            continue;
        };
        if let Some(speaker) = st
            .speaker
            .as_deref()
            .map(name_key)
            .filter(|x| !x.is_empty())
        {
            roots.join(i, *speakers.entry(speaker).or_insert(i));
        }
        for ev in st.evidence.iter().filter(|e| e.stance == Stance::Supports) {
            let root = canonical.get(&ev.source).unwrap_or(&ev.source);
            roots.join(i, *docs.entry(root).or_insert(i));
            let quote = quote_keys
                .entry(ev.quote.as_str())
                .or_insert_with(|| quote_key(&ev.quote));
            if !quote.is_empty() {
                roots.join(i, *quotes.entry(quote.clone()).or_insert(i));
            }
        }
    }
    merge_similar(&quotes, &mut roots);
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for (i, id) in group.statements.iter().enumerate() {
        groups.entry(roots.find(i)).or_default().push(id.clone());
    }
    groups.into_values().collect()
}

// Apply the same eligibility rule before either coverage counter is advanced.
fn prose(body: &str, span: Span, anchored: bool) -> bool {
    let (start, end) = (span.start as usize, span.end as usize);
    let quote = &body[start..end];
    let line_start = body[..start].rfind('\n').map_or(0, |i| i + 1);
    let rest = &body[line_start..];
    let (line, next) = rest.split_once('\n').unwrap_or((rest, ""));
    if crate::grounding::drawn(line)
        || line.split_once(':').is_some_and(|(key, uri)| {
            let uri = uri.trim();
            !key.trim().is_empty()
                && !uri.contains(char::is_whitespace)
                && uri.split_once("://").is_some_and(|(scheme, host)| {
                    !scheme.is_empty()
                        && scheme
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
                        && !host.is_empty()
                })
        })
    {
        return false;
    }
    let numeric = quote.chars().any(char::is_numeric);
    let tabular = line.contains(['|', '\t']) || line.trim().contains("  ");
    if tabular
        && !line.chars().any(char::is_numeric)
        && next.lines().next().is_some_and(crate::grounding::drawn)
    {
        return false;
    }
    let letters = quote.chars().filter(|c| c.is_alphabetic()).take(12).count();
    letters > 0
        && (anchored
            || numeric && (tabular || quote.contains(['<', '>', '≤', '≥']) || letters >= 4)
            || letters >= 12
            || letters >= 4 && quote.chars().any(|c| !c.is_ascii() && c.is_alphabetic())
            || letters >= 6 && quote.starts_with('#')
            || letters >= 8 && quote.ends_with(['.', '!', '?']))
}

fn sentence_census(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
) -> SentenceCensus {
    let mut spans = BTreeMap::<&SourceId, Vec<Span>>::new();
    for st in s.statements.values().filter(|st| within(s, &st.id, scope)) {
        for ev in &st.evidence {
            spans.entry(&ev.source).or_default().push(ev.span);
        }
    }
    // The number is cited by its statement. A table heading can additionally
    // license the date, in a separate, explicitly recorded byte range.
    for m in s
        .measurements
        .values()
        .filter(|m| m.period_grounded && within(s, &m.statement, scope))
    {
        let Some(
            PeriodVia::Heading { start, end }
            | PeriodVia::Column { start, end }
            | PeriodVia::DocHeader { start, end },
        ) = m.period_note.as_ref().map(|n| n.via)
        else {
            continue;
        };
        if let Some(id) = s
            .statements
            .get(&m.statement)
            .and_then(quantity::only_source)
        {
            spans.entry(id).or_default().push(Span { start, end });
        }
    }

    let mut result = SentenceCensus::default();
    let mut prose_samples = Vec::new();
    // The span index already includes every source cited by an active
    // statement. An inquiry may also explicitly attach a text with no spans.
    let attached = scope.and_then(|q| s.inquiry_sources.get(q));
    for (id, body) in texts {
        if !s
            .sources
            .get(id)
            .is_some_and(|src| src.origin.can_be_evidence())
            || (scope.is_some()
                && !spans.contains_key(id)
                && !attached.is_some_and(|ids| ids.contains(id)))
        {
            continue;
        }
        let mut covered = spans.remove(id).unwrap_or_default();
        covered.retain(|r| r.start < r.end && body.get(r.start as usize..r.end as usize).is_some());
        covered.sort_unstable();
        let mut at = 0;
        for sentence in text::sentences(body) {
            // Match the census scan boundary. A unit in the next sentence
            // cannot license an anchor for an otherwise bare number here.
            let quote = &body[sentence.start as usize..sentence.end as usize];
            let anchored = !crate::units::extract_measures_spanned(quote).is_empty();
            if !prose(body, sentence, anchored) {
                continue;
            }
            result.total += 1;
            while at < covered.len() && covered[at].end <= sentence.start {
                at += 1;
            }
            if covered.get(at).is_some_and(|r| r.start < sentence.end) {
                result.covered += 1;
            } else {
                result.uncovered += 1;
                let samples = if anchored {
                    &mut result.uncovered_samples
                } else {
                    &mut prose_samples
                };
                if samples.len() < 5 {
                    samples.push((id.clone(), quote.chars().take(240).collect()));
                }
            }
        }
    }
    result.uncovered_samples.extend(
        prose_samples
            .into_iter()
            .take(5 - result.uncovered_samples.len()),
    );
    result
}

pub(crate) fn condition_targets<'a>(
    s: &'a State,
    scope: Option<&InquiryId>,
) -> BTreeMap<&'a StatementId, BTreeSet<&'a EntityId>> {
    let mut targets = BTreeMap::<_, BTreeSet<_>>::new();
    for link in s
        .hyperlinks
        .values()
        .filter(|h| within(s, &h.statement, scope))
    {
        for member in &link.members {
            if matches!(member.role, HyperRole::Condition | HyperRole::Inhibitor) {
                targets
                    .entry(&link.statement)
                    .or_default()
                    .insert(&member.entity);
            }
        }
    }
    targets
}

fn evidence(st: &Statement) -> impl Iterator<Item = &str> {
    st.evidence
        .iter()
        .filter(|e| e.stance == Stance::Supports && !e.quote.trim().is_empty())
        .map(|e| e.quote.as_str())
}

// Keep multi-word subjects distinct from incidental words in a condition.
// "The regulator's prior consent" and "consent from the regulator" share
// the same subject even when the second statement refuses the consent.
fn terms(label: &str) -> impl Iterator<Item = &str> {
    label.split_whitespace().filter(|w| {
        !matches!(
            *w,
            "the" | "an" | "a" | "of" | "for" | "and" | "to" | "s" | "prior" | "from"
        )
    })
}

pub type ConditionOrigins = BTreeMap<StatementId, BTreeMap<StatementId, BTreeSet<String>>>;

#[derive(Default)]
struct Support<'a> {
    spans: Vec<(&'a SourceId, Span)>,
    quotes: BTreeSet<usize>,
}

impl Support<'_> {
    fn shares(&self, other: &Self) -> bool {
        !self.quotes.is_disjoint(&other.quotes)
            || self.spans.iter().any(|(a, x)| {
                other
                    .spans
                    .iter()
                    .any(|(b, y)| a == b && x.start < y.end && y.start < x.end)
            })
    }
}

// Cluster spellings independently from spans. An unrelated statement citing two
// passages must not bridge two independent conditions in those passages.
fn supports<'a>(
    s: &'a State,
    scope: Option<&InquiryId>,
    canonical: &'a BTreeMap<SourceId, SourceId>,
) -> BTreeMap<&'a StatementId, Support<'a>> {
    let mut out = BTreeMap::new();
    let mut keys = BTreeMap::new();
    let mut interned = BTreeMap::new();
    for st in s.statements.values().filter(|st| within(s, &st.id, scope)) {
        let mut support = Support::default();
        for ev in st.evidence.iter().filter(|e| e.stance == Stance::Supports) {
            support
                .spans
                .push((canonical.get(&ev.source).unwrap_or(&ev.source), ev.span));
            let key = interned.entry(ev.quote.as_str()).or_insert_with(|| {
                let q = quote_key(&ev.quote);
                let index = keys.len();
                (!q.is_empty()).then(|| *keys.entry(q).or_insert(index))
            });
            if let Some(i) = key {
                support.quotes.insert(*i);
            }
        }
        out.insert(&st.id, support);
    }
    let mut roots = Roots((0..keys.len()).collect());
    merge_similar(&keys, &mut roots);
    for support in out.values_mut() {
        support.quotes = support.quotes.iter().map(|&i| roots.find(i)).collect();
    }
    out
}

fn conditions(s: &State, scope: Option<&InquiryId>, origins: &mut ConditionOrigins) -> Vec<Gate> {
    let targets = condition_targets(s, scope);
    if targets.is_empty() {
        return Vec::new();
    }
    let mut labels = BTreeMap::new();
    for &entity in targets.values().flatten() {
        labels.entry(entity).or_insert_with(|| {
            std::iter::once(causal::name(s, entity))
                .chain(
                    s.entities
                        .get(entity)
                        .into_iter()
                        .flat_map(|e| e.aliases.iter().map(String::as_str)),
                )
                .map(name_key)
                .filter(|label| terms(label).next().is_some())
                .collect::<Vec<_>>()
        });
    }
    let mut references = BTreeMap::<&EntityId, BTreeSet<&StatementId>>::new();
    let mentions = s.mentions.iter().map(|(st, entity)| (entity, st));
    let members = s
        .hyperlinks
        .values()
        .flat_map(|h| h.members.iter().map(move |m| (&m.entity, &h.statement)));
    let endpoints = s
        .links
        .values()
        .flat_map(|l| [(&l.src, &l.statement), (&l.dst, &l.statement)]);
    let readings = s.measurements.values().map(|m| (&m.entity, &m.statement));
    for (entity, st) in mentions.chain(members).chain(endpoints).chain(readings) {
        if labels.contains_key(entity) {
            references.entry(entity).or_default().insert(st);
        }
    }
    let mut cites = BTreeMap::<_, BTreeSet<_>>::new();
    let mut words: BTreeMap<_, BTreeSet<&StatementId>> = labels
        .values()
        .flatten()
        .flat_map(|label| terms(label))
        .map(|term| (term, BTreeSet::new()))
        .collect();
    for st in s.statements.values().filter(|st| within(s, &st.id, scope)) {
        for cited in st.support_sets.iter().flatten() {
            cites.entry(cited).or_default().insert(&st.id);
        }
        for phrase in
            std::iter::once(st.text.as_str()).chain(evidence(st).filter(|q| *q != st.text))
        {
            for term in quote_key(phrase).split_whitespace() {
                if let Some(ids) = words.get_mut(term) {
                    ids.insert(&st.id);
                }
            }
        }
    }

    let canonical = causal::canonical_sources(s);
    let support = supports(s, scope, &canonical);
    let ids: Vec<_> = targets
        .keys()
        .copied()
        .filter(|id| support.contains_key(id))
        .collect();
    let mut roots = Roots((0..ids.len()).collect());
    let mut spelling = BTreeMap::new();
    let mut spans = Vec::new();
    for (i, id) in ids.iter().enumerate() {
        for &q in &support[id].quotes {
            roots.join(i, *spelling.entry(q).or_insert(i));
        }
        for &(src, span) in &support[id].spans {
            if span.start < span.end {
                spans.push((src, span.start, span.end, i));
            }
        }
    }
    spans.sort_unstable();
    let mut last = None;
    for (src, start, end, i) in spans {
        if let Some((prev, until, j)) = last
            && src == prev
            && start < until
        {
            roots.join(i, j);
            if end <= until {
                continue;
            }
        }
        last = Some((src, end, i));
    }
    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for (i, id) in ids.into_iter().enumerate() {
        groups.entry(roots.find(i)).or_default().push(id);
    }
    let mut gates = Vec::new();
    for group in groups.into_values() {
        let id = group[0];
        if group.len() > 1 {
            let provenance = origins.entry(id.clone()).or_default();
            for &member in &group {
                provenance
                    .entry(member.clone())
                    .or_default()
                    .extend(s.observations.get(member).map(|b| b.model_family.clone()));
            }
            for m in s.measurements.values() {
                if let Some(families) = provenance.get_mut(&m.statement) {
                    families.extend(m.lineage.clone());
                }
            }
        }
        let entities = group
            .iter()
            .flat_map(|member| targets[member].iter().copied())
            .collect::<BTreeSet<_>>();
        let Some(st) = s.statements.get(id) else {
            continue;
        };
        let mut unmentioned = false;
        let mut by = BTreeMap::new();
        for entity in entities {
            let mut hits = BTreeSet::new();
            hits.extend(references.get(entity).into_iter().flatten().copied());
            for member in &group {
                hits.extend(cites.get(member).into_iter().flatten().copied());
            }
            let names = &labels[entity];
            for label in names {
                if let Some(candidates) =
                    terms(label).map(|t| &words[t]).min_by_key(|ids| ids.len())
                {
                    hits.extend(
                        candidates
                            .iter()
                            .copied()
                            .filter(|other| terms(label).all(|t| words[t].contains(other))),
                    );
                }
            }
            hits.retain(|other| {
                support.get(other).is_some_and(|candidate| {
                    group
                        .iter()
                        .all(|member| member != other && !support[member].shares(candidate))
                })
            });
            unmentioned |= hits.is_empty();
            for other in hits {
                let found = &s.statements[other];
                let quote = evidence(found)
                    .find(|q| {
                        let key = quote_key(q);
                        names
                            .iter()
                            .any(|name| terms(name).all(|t| key.split_whitespace().any(|w| t == w)))
                    })
                    .or_else(|| evidence(found).next())
                    .unwrap_or(&found.text);
                by.insert(other.clone(), quote.to_owned());
            }
        }
        let quote = evidence(st).next().unwrap_or(&st.text).to_owned();
        if unmentioned {
            gates.push(Gate::Open {
                condition: id.clone(),
                quote: quote.clone(),
            });
        }
        if !by.is_empty() {
            gates.push(Gate::Addressed {
                condition: id.clone(),
                quote,
                by: by.into_iter().collect(),
            });
        }
    }
    gates
}

fn scope_gates(s: &State, scope: Option<&InquiryId>, a: &Analysis<'_>) -> Vec<Gate> {
    let mut out = Vec::new();
    if a.balances.passports.is_empty() {
        return out;
    }
    // A passport records document and period. Only explicit, incompatible
    // values of the same regime key can add a third mismatch.
    let mut keys = BTreeSet::from(["regime"]);
    if let Some(tensor) = scope
        .and_then(|q| s.inquiry_lens.get(q))
        .and_then(|l| l.tensor.as_ref())
    {
        keys.extend(tensor.regime_keys.iter().map(String::as_str));
    }
    type Predicates = BTreeMap<String, BTreeSet<String>>;
    let mut guards = BTreeMap::<_, Predicates>::new();
    for h in s.hyperlinks.values() {
        for (key, values) in &h.guard.predicates {
            guards
                .entry(&h.statement)
                .or_default()
                .entry(key.clone())
                .or_default()
                .extend(values.iter().cloned());
        }
    }
    let mut regimes = BTreeMap::<(&SourceId, &str), Predicates>::new();
    for (slot, rows) in &a.index.slots {
        for row in rows {
            let Some(st) = s.statements.get(&row.m.statement) else {
                continue;
            };
            let Some(doc) = quantity::only_source(st) else {
                continue;
            };
            let terms = regimes.entry((doc, slot.period.as_str())).or_default();
            for (key, value) in &st.qualifiers {
                if keys.contains(key.as_str()) && !value.trim().is_empty() {
                    terms
                        .entry(key.clone())
                        .or_default()
                        .insert(name_key(value));
                }
            }
            for (key, values) in guards.get(&st.id).into_iter().flatten() {
                terms
                    .entry(key.clone())
                    .or_default()
                    .extend(values.iter().map(|v| name_key(v)));
            }
        }
    }
    for (law, p) in &a.balances.passports {
        let mut mismatches = Vec::new();
        if p.witnessed_doc != p.applied_doc {
            mismatches.push(Mismatch::Document);
        }
        if p.witnessed_period != p.applied_period {
            mismatches.push(Mismatch::Period);
        }
        let mut witness = format!(
            "[{}] {} -> [{}] {}",
            p.witnessed_doc, p.witnessed_period, p.applied_doc, p.applied_period
        );
        if let (Some(left), Some(right)) = (
            regimes.get(&(&p.witnessed_doc, &p.witnessed_period)),
            regimes.get(&(&p.applied_doc, &p.applied_period)),
        ) {
            for (key, prior) in left {
                if let Some(now) = right.get(key)
                    && !prior.is_empty()
                    && !now.is_empty()
                    && prior.is_disjoint(now)
                {
                    mismatches.push(Mismatch::Regime);
                    let show = |set: &BTreeSet<String>| {
                        set.iter()
                            .map(String::as_str)
                            .collect::<Vec<_>>()
                            .join(", ")
                    };
                    witness.push_str(&format!(" ({key} {} -> {})", show(prior), show(now)));
                    break;
                }
            }
        }
        if !mismatches.is_empty() {
            out.push(Gate::OutOfScope {
                law: law.clone(),
                mismatches,
                witness,
            });
        }
    }
    out
}

fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_unstable_by(f64::total_cmp);
    let mid = sorted.len() / 2;
    sorted[mid].midpoint(sorted[(sorted.len() - 1) / 2])
}

fn center_spread(values: &[f64]) -> (f64, f64) {
    let center = median(values);
    let deviations: Vec<_> = values.iter().map(|&v| (v - center).abs()).collect();
    (center, median(&deviations))
}

/// Robust local two-sided change detector. The window bounds work per split
/// even on a long history. Two adjacent observations on *each* side must
/// clear the midpoint and stay close to their side's median. A spike far
/// beyond the new level cannot count as one of its two observations.
fn step(values: &[f64], guard: f64, noise: f64) -> Option<usize> {
    const WINDOW: usize = 12;
    let mut largest = 0.0;
    let mut found = None;
    for at in 2..values.len().saturating_sub(1) {
        let before = &values[at.saturating_sub(WINDOW)..at];
        let after = &values[at..(at + WINDOW).min(values.len())];
        let (a, left) = center_spread(before);
        let (b, right) = center_spread(after);
        let gap = (a - b).abs();
        let floor = 32.0 * f64::EPSILON * a.abs().max(b.abs());
        if gap <= largest || gap <= guard * left.max(right).max(noise).max(floor) {
            continue;
        }
        let boundary = a.midpoint(b);
        let sign = (b - a).signum();
        if before
            .iter()
            .rev()
            .take(2)
            .all(|&x| (boundary - x) * sign > gap / 4.0 && (x - a).abs() <= gap / 2.0)
            && after
                .iter()
                .take(2)
                .all(|&x| (x - boundary) * sign > gap / 4.0 && (x - b).abs() <= gap / 2.0)
        {
            largest = gap;
            found = Some(at);
        }
    }
    found
}

fn change(values: &[f64], guard: f64) -> Option<(usize, BreakKind)> {
    if values.len() < 4 || values.iter().any(|x| !x.is_finite()) {
        return None;
    }
    let slopes: Vec<_> = values.windows(2).map(|p| p[1] - p[0]).collect();
    // With rounded values both local MADs can be zero despite ordinary
    // period-to-period jitter. Retain that noise floor at every split.
    let (trend, noise) = center_spread(&slopes);
    let residuals: Vec<_> = values
        .iter()
        .enumerate()
        .map(|(i, &v)| v - i as f64 * trend)
        .collect();
    step(&residuals, guard, noise)
        .map(|at| (at, BreakKind::Level))
        .or_else(|| {
            let variation: Vec<_> = slopes.windows(2).map(|p| (p[1] - p[0]).abs()).collect();
            step(&slopes, guard, median(&variation)).map(|at| (at + 1, BreakKind::Slope))
        })
}

/// Compare only like reporting calendars and frequencies. A civil year
/// cannot be the missing next quarter of a fiscal series.
pub(crate) fn cadence(period: Period) -> Option<(Cal, &'static str)> {
    let kind = match period {
        Period::SplitYear { .. } => "split",
        Period::At(_) => "instant",
        Period::Over(a, b) if a == b => match a.part {
            Part::Year => "year",
            Part::Half(_) => "half",
            Part::Quarter(_) => "quarter",
            Part::Month(_) => "month",
            Part::Day(..) => "day",
        },
        // The period parser writes civil quarters and halves as two
        // inclusive month endpoints. Reading that key yields a Range.
        Period::Over(a, b) | Period::Range { start: a, end: b } => {
            let (Part::Month(first), Part::Month(last)) = (a.part, b.part) else {
                return None;
            };
            match (b.year - a.year) * 12 + i32::from(last) - i32::from(first) + 1 {
                3 => "quarter",
                6 => "half",
                12 => "twelve months",
                _ => return None,
            }
        }
        _ => return None,
    };
    Some((period.cal(), kind))
}

#[derive(Default)]
struct Reports<'a> {
    metrics: BTreeMap<&'a str, BTreeSet<Period>>,
    documents: BTreeMap<Period, BTreeSet<&'a SourceId>>,
}

fn series_audit(
    s: &State,
    a: &Analysis<'_>,
    texts: &BTreeMap<SourceId, String>,
    radar: &mut RadarCounters,
) -> Vec<crate::expect::Expectation> {
    let mut metrics = BTreeMap::<_, usize>::new();
    let mut histories = BTreeMap::<_, Reports<'_>>::new();
    let mut series = BTreeMap::<_, BTreeMap<Period, f64>>::new();
    let mut periods = BTreeMap::new();
    for (slot, rows) in &a.index.slots {
        *metrics.entry(&slot.metric).or_default() += rows.len();
        // Stopped reporting needs two earlier slots and another current
        // report. A level change needs at least four distinct periods.
        if a.index.slots.len() < 3 {
            continue;
        }
        let Some(period) = *periods
            .entry(&slot.period)
            .or_insert_with(|| period::parse_key(&slot.period).map(|p| p.period))
        else {
            continue;
        };
        let Some(clock) = cadence(period) else {
            continue;
        };
        let history = histories.entry((&slot.entity, clock)).or_default();
        history
            .metrics
            .entry(&slot.metric)
            .or_default()
            .insert(period);
        let sources = history.documents.entry(period).or_default();
        for row in rows {
            if let Some(st) = s.statements.get(&row.m.statement) {
                sources.extend(
                    st.evidence
                        .iter()
                        .filter(|e| e.stance == Stance::Supports)
                        .map(|e| &e.source),
                );
            }
        }
        // A disagreement is not a change in level. Do not pick a side.
        let Some(first) = rows.first() else { continue };
        let unit = a.index.quotient.effective_unit(first.m);
        if rows
            .iter()
            .any(|r| a.index.quotient.effective_unit(r.m) != unit)
        {
            continue;
        }
        let Some((interval, _)) = quantity::agreed(rows) else {
            continue;
        };
        let key = Slot {
            period: String::new(),
            ..slot.clone()
        };
        series
            .entry((key, unit, clock))
            .or_default()
            .insert(period, quantity::mid(interval));
    }
    radar.singleton_metrics = SingletonStats {
        singletons: metrics.values().filter(|&&n| n == 1).count(),
        total_metrics: metrics.len(),
    };
    // Count the candidate splits for both levels and first differences
    // across all series. Raise the MAD hurdle as the search grows.
    let trials: usize = series
        .values()
        .map(|v| v.len().saturating_sub(3) + v.len().saturating_sub(4))
        .sum();
    let guard = 4.0 + (2.0 * (trials.max(1) as f64).ln()).sqrt();
    for ((slot, unit, _), observations) in series {
        if observations.len() < 4 {
            continue;
        }
        let (dates, values): (Vec<_>, Vec<_>) = observations.into_iter().unzip();
        if let Some((at, kind)) = change(&values, guard) {
            radar.regime_breaks.push(RegimeBreak {
                entity: slot.entity,
                metric: slot.metric,
                unit: unit.into(),
                period: dates[at].key(),
                kind,
            });
        }
    }
    let mut searches = crate::expect::SearchIndex::new(texts);
    let mut precedents = Vec::new();
    for ((entity, _), history) in histories {
        let Some((&latest, docs)) = history.documents.last_key_value() else {
            continue;
        };
        let latest_key = latest.key();
        for (metric, dates) in history.metrics {
            if dates.len() < 2 || dates.contains(&latest) {
                continue;
            }
            let Some(last) = dates.last() else { continue };
            let gap = StoppedReporting {
                entity: entity.clone(),
                metric: metric.into(),
                last_reported: last.key(),
                latest_period: latest_key.clone(),
            };
            let audit = searches.check(s, a, &gap, &dates, docs);
            if audit.outcome == crate::expect::Outcome::Silent {
                radar.stopped_reporting.push(gap);
            }
            precedents.push(audit);
        }
    }
    precedents
}

fn flood(s: &State, a: &Analysis<'_>) -> usize {
    let contested: BTreeSet<_> = a
        .balances
        .findings
        .iter()
        .flat_map(|f| &f.statements)
        .chain(a.gauge.conflicts.iter().flat_map(|f| &f.statements))
        .collect();
    let mut most = 0;
    for slot in &a.slot_pressure {
        if slot.pressure.tension_items == 0
            && !slot
                .values
                .iter()
                .flat_map(|g| &g.statements)
                .any(|id| contested.contains(id))
        {
            continue;
        }
        for value in &slot.values {
            if value.origins.len() == 1 {
                most = most.max(value.documents.len());
                continue;
            }
            for root in &value.origins {
                let docs: BTreeSet<_> = root
                    .iter()
                    .filter_map(|id| s.statements.get(id))
                    .flat_map(|st| &st.evidence)
                    .filter(|e| e.stance == Stance::Supports)
                    .map(|e| &e.source)
                    .collect();
                most = most.max(docs.len());
            }
        }
    }
    most
}

pub(crate) fn from_analysis(
    s: &State,
    scope: Option<&InquiryId>,
    a: &Analysis<'_>,
    texts: &BTreeMap<SourceId, String>,
) -> GatesReport {
    with_precedents(s, scope, a, texts).0
}

pub(crate) fn with_precedents(
    s: &State,
    scope: Option<&InquiryId>,
    a: &Analysis<'_>,
    texts: &BTreeMap<SourceId, String>,
) -> (GatesReport, Vec<crate::expect::Expectation>) {
    let mut condition_origins = ConditionOrigins::new();
    let mut gates = conditions(s, scope, &mut condition_origins);
    gates.extend(scope_gates(s, scope, a));
    let unpriced_transfers = a
        .balances
        .findings
        .iter()
        .map(|f| (f.assumption_cost, &f.assumptions))
        .chain(
            a.gauge
                .conflicts
                .iter()
                .map(|f| (f.assumption_cost, &f.assumptions)),
        )
        .filter(|(cost, names)| {
            names.iter().filter(|v| !v.trim().is_empty()).count() < usize::from(*cost)
        })
        .count();
    let mut radar = RadarCounters {
        sentence_census: sentence_census(s, scope, texts),
        unpriced_transfers,
        flood: flood(s, a),
        laws_missing_one_leg: a.balances.missing.len() + a.holes.identified_legs,
        slots_lost_to_agreement: a.balances.slots_lost_to_agreement,
        unknown_width: a.balances.unknown_width,
        ..Default::default()
    };
    let precedents = series_audit(s, a, texts, &mut radar);
    (
        GatesReport {
            gates,
            radar,
            condition_origins,
        },
        precedents,
    )
}

/// The caller may omit unavailable texts. Never count a corrupted text as
/// coverage or use it to discover a table identity.
pub(crate) fn analysis<'a>(
    s: &'a State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
) -> Result<Analysis<'a>, String> {
    let docs = conservation::census_sources(s, scope);
    let filtered;
    let texts = if texts.keys().all(|id| docs.contains_key(id)) {
        texts
    } else {
        filtered = texts
            .iter()
            .filter(|(id, _)| docs.contains_key(*id))
            .map(|(id, body)| (id.clone(), body.clone()))
            .collect();
        &filtered
    };
    for (id, body) in texts {
        if let Some(src) = s.sources.get(id)
            && crate::store::sha256_hex(body.as_bytes()) != src.text_sha256
        {
            return Err(format!("source hash mismatch: {id}"));
        }
    }
    Analysis::new(s, scope, texts)
}

pub fn compute(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
) -> Result<GatesReport, String> {
    let a = analysis(s, scope, texts)?;
    Ok(from_analysis(s, scope, &a, texts))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quote_normalization_agrees_with_the_shared_name_grammar() {
        for text in [
            "",
            "The",
            " The...annual  Report, 2025.\n",
            "Boreal reported 345.5 MWh (all sites).",
            "ABC_1 / ABC-1 + ABC#",
            "FY2024 ≥ 380",
            ">= 300 MWh",
            "C++ and C#",
            "Yields 12% or -4",
            "The regulator's prior consent",
            "제조업 승인 조건",
            "énergie 440 kWh",
        ] {
            assert_eq!(quote_key(text), name_key(text), "{text}");
        }
    }

    #[test]
    fn indexed_origin_components_match_exhaustive_five_word_sets() {
        let mut quotes = BTreeMap::new();
        for i in 0..80 {
            let words = (0..4 + i % 23)
                .map(|j| match (i + 3 * j) % 13 {
                    0 => format!("edition{i}"),
                    1 => "발표".to_owned(),
                    _ => format!("term{}", (j + i / 20) % 11),
                })
                .collect::<Vec<_>>()
                .join(" ");
            let id = quotes.len();
            quotes.entry(words).or_insert(id);
        }
        let n = quotes.len();
        let mut got = Roots((0..n).collect());
        merge_similar(&quotes, &mut got);
        let grams: Vec<_> = quotes
            .iter()
            .map(|(q, &id)| {
                let words: Vec<_> = q.split_whitespace().collect();
                let set: BTreeSet<_> = words.windows(5).map(|w| w.to_vec()).collect();
                (id, set)
            })
            .collect();
        let mut expected = Roots((0..n).collect());
        for (k, (i, a)) in grams.iter().enumerate() {
            for (j, b) in &grams[..k] {
                let shared = a.intersection(b).count();
                if shared > 0 && 20 * shared >= 11 * a.union(b).count() {
                    expected.join(*i, *j);
                }
            }
        }
        for i in 0..n {
            assert_eq!(got.find(i), expected.find(i), "quote {i}");
        }
    }
}
