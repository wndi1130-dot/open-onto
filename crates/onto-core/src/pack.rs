//! Output conservation: what the packet hands to a writer must come back in the draft.
//!
//! A crux needs all its quotes at once. Half of one is worth nothing, so single quotes have
//! increasing returns and cannot be packed greedily. A [`WitnessBundle`] carries the complete
//! set, which makes the number of separated reading pairs a coverage function, and coverage is
//! submodular. Afterwards [`check_discharge`] balances `compiled = discharged + undischarged`.
use crate::{
    causal,
    conservation::{self, BalanceAccount, Coverage},
    horizon::{self, normalized},
    model::*,
    period::{self, Cal, Period},
    quantity::{Index, Reading, Slot, agreed, label, overlap},
    quotient::{base_period, name_key},
    units::{self, Interval},
    view::estimated_tokens,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BundleValue {
    pub raw: String,
    pub lo: f64,
    pub hi: f64,
    pub unit: String,
}

/// One reading: a statement, the words it quotes, and the number it stands for if it has one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BundleSide {
    pub statement: StatementId,
    pub quote: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<BundleValue>,
}

/// The field on which the readings differ, with the value each stated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Separator {
    pub field: String,
    pub stated: BTreeSet<String>,
}

/// What a bundle asks of the writer.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum BundleKind<T = std::convert::Infallible> {
    /// Readings that cannot all be right. Any answer that touches one has to face it.
    #[default]
    Tension,
    /// Readings that are all right because they measure different things.
    Distinction,
    // A v3 caller that explicitly accepts the old two-case enum can still
    // match it exhaustively. A v4 witness uses the inhabited extension below.
    #[serde(untagged)]
    Advisory(T),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Advisory {
    Fork,
    Reversal,
}

pub type FindingKind = BundleKind<Advisory>;

impl BundleKind<Advisory> {
    #[allow(non_upper_case_globals)]
    pub const Fork: Self = Self::Advisory(Advisory::Fork);
    #[allow(non_upper_case_globals)]
    pub const Reversal: Self = Self::Advisory(Advisory::Reversal);
    fn is_tension(&self) -> bool {
        *self == Self::Tension
    }
}

fn zero(n: &u8) -> bool {
    *n == 0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WitnessBundle {
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "BundleKind::is_tension")]
    pub kind: FindingKind,
    #[serde(default, skip_serializing_if = "zero")]
    pub assumption_cost: u8,
    // Standalone v3 qualifier audits can explicitly request a distinction.
    // This option never enters a packet or crosses a serialization boundary.
    #[serde(skip)]
    standalone_qualifier: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub assumptions: Vec<String>,
    /// Words by which a question asks for the quantity. Only distinctions need them.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub topic: BTreeSet<String>,
    pub sides: Vec<BundleSide>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub corroborating: Vec<StatementId>,
    /// `None` when no recorded field separates the readings; that itself has to be said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub separator: Option<Separator>,
    pub arithmetic: String,
    pub flips_if: String,
    pub tokens: usize,
    /// Reading pairs this bundle separates.
    pub covers: BTreeSet<String>,
}

impl WitnessBundle {
    /// Build a complete bundle. Its cost is the full rendered text; quotes shared with another
    /// bundle are paid for twice.
    pub fn new(
        title: String,
        sides: Vec<BundleSide>,
        separator: Option<Separator>,
        arithmetic: String,
        flips_if: String,
    ) -> Result<Self, String> {
        let ids: BTreeSet<&str> = sides.iter().map(|s| s.statement.as_str()).collect();
        if ids.len() < 2 {
            return Err("a bundle needs at least two different statements".into());
        }
        let ids: Vec<&str> = ids.into_iter().collect();
        let covers: BTreeSet<String> = ids
            .iter()
            .enumerate()
            .flat_map(|(i, a)| ids[i + 1..].iter().map(move |b| format!("{a}|{b}")))
            .collect();
        let digest = crate::store::sha256_hex(format!("{title}\n{}", ids.join("\n")).as_bytes());
        let mut out = Self {
            id: format!("bnd_{}", &digest[..12]),
            title,
            kind: BundleKind::Tension,
            assumption_cost: 0,
            standalone_qualifier: false,
            assumptions: Vec::new(),
            topic: BTreeSet::new(),
            sides,
            corroborating: Vec::new(),
            separator,
            arithmetic,
            flips_if,
            tokens: 0,
            covers,
        };
        out.tokens = estimated_tokens(&out.markdown()).max(1);
        Ok(out)
    }

    /// Turn a tension into a distinction that a question can ask for by the words of `topic`.
    pub fn into_distinction(mut self, topic: BTreeSet<String>) -> Self {
        self.kind = BundleKind::Distinction;
        self.topic = topic;
        self.tokens = estimated_tokens(&self.markdown()).max(1);
        self
    }

    pub fn into_fork(mut self, assumption: String) -> Self {
        self.kind = BundleKind::Fork;
        self.assumption_cost = 1;
        self.assumptions = vec![assumption];
        self.tokens = estimated_tokens(&self.markdown()).max(1);
        self
    }

    pub fn into_reversal(mut self) -> Self {
        self.kind = BundleKind::Reversal;
        self.tokens = estimated_tokens(&self.markdown()).max(1);
        self
    }

    /// A tension matters once one of its statements was retrieved. A distinction helps only an
    /// answer that has all its numbers and is about this quantity.
    fn on_topic(&self, found: &BTreeSet<&str>, question: &BTreeSet<String>) -> bool {
        let mut sides = self
            .sides
            .iter()
            .map(|x| found.contains(x.statement.as_str()));
        match self.kind {
            BundleKind::Tension => {
                sides.any(|f| f)
                    || self
                        .corroborating
                        .iter()
                        .any(|id| found.contains(id.as_str()))
            }
            BundleKind::Advisory(_) => false,
            BundleKind::Distinction => {
                sides.all(|f| f)
                    && self
                        .topic
                        .iter()
                        .filter_map(|w| topic_word(w))
                        .any(|w| question.contains(w))
            }
        }
    }

    pub fn markdown(&self) -> String {
        let mut md = format!("### {} `{}`\n", self.title, self.id);
        if matches!(self.kind, BundleKind::Advisory(_)) {
            for premise in &self.assumptions {
                let question = if let Some(bases) = premise.strip_prefix("basis: ") {
                    format!(
                        "Does the change in basis affect this comparison? The two readings use {bases}."
                    )
                } else if premise == crate::facet::ROUNDING_ASSUMPTION {
                    "Could coarser rounding of the trailing zeros explain the gap?".into()
                } else {
                    format!("Does this assumption hold? {premise}.")
                };
                let _ = writeln!(md, "- {question}");
            }
            let _ = writeln!(md, "- {}", self.arithmetic);
            self.render_sides(&mut md);
            return md;
        }
        self.render_sides(&mut md);
        match &self.separator {
            Some(sep) => {
                let stated: Vec<&str> = sep.stated.iter().map(String::as_str).collect();
                let _ = writeln!(
                    md,
                    "- They differ in {}: {}",
                    sep.field,
                    stated.join(" vs ")
                );
            }
            None => md.push_str("- No recorded field separates them.\n"),
        }
        let _ = writeln!(md, "- Arithmetic: {}", self.arithmetic);
        let _ = writeln!(md, "- Flips if: {}", self.flips_if);
        md
    }

    fn render_sides(&self, md: &mut String) {
        use crate::certify::MAX_DISPLAY_QUOTES;
        use std::fmt::Write;
        for side in self.sides.iter().take(MAX_DISPLAY_QUOTES) {
            let _ = writeln!(md, "- [{}] \"{}\"", side.statement, side.quote);
        }
        if self.sides.len() > MAX_DISPLAY_QUOTES {
            let _ = writeln!(md, "- and {} more", self.sides.len() - MAX_DISPLAY_QUOTES);
        }
    }
}

/// A word that can show what a question is about, without its plural. Function words cannot.
fn topic_word(w: &str) -> Option<&str> {
    const FUNCTION: [&str; 20] = [
        "", "a", "an", "and", "as", "at", "by", "for", "from", "in", "is", "of", "on", "or", "per",
        "the", "to", "vs", "was", "with",
    ];
    let stem = w
        .strip_suffix('s')
        .filter(|stem| stem.len() > 2 && !stem.ends_with('s'))
        .unwrap_or(w);
    (!FUNCTION.contains(&w)).then_some(stem)
}

/// Objective of the compiler: distinct reading pairs separated by a set of bundles.
pub fn separated_pairs<'a>(bundles: impl IntoIterator<Item = &'a WitnessBundle>) -> usize {
    bundles
        .into_iter()
        .flat_map(|b| &b.covers)
        .collect::<BTreeSet<_>>()
        .len()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LeftOut {
    pub id: String,
    pub title: String,
    pub tokens: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BundlePackResult {
    pub chosen: Vec<WitnessBundle>,
    pub method: String,
    pub token_budget: usize,
    pub tokens_used: usize,
    pub covered_pairs: usize,
    /// No selection within the budget can separate more pairs than this.
    pub upper_bound: f64,
    /// `covered_pairs / upper_bound`. At least 0.316 by the greedy-or-best-single argument when all
    /// bundles are tensions; distinctions wait for tensions and are capped, so no bound holds.
    pub achieved_ratio: f64,
    pub left_out: Vec<LeftOut>,
    /// Bundles beyond the search cap. They are not covered by `upper_bound`.
    pub not_considered: usize,
}

const MAX_BUNDLES: usize = 512;
/// More distinctions than this read as a glossary, not as an answer.
const MAX_DISTINCTIONS: usize = 3;

/// Pick complete bundles under a token budget. Tensions go first: greedy by new pairs per token,
/// or the best single bundle when that separates more. Distinctions share what is left, at most
/// [`MAX_DISTINCTIONS`] of them.
pub fn compile_bundles(bundles: &[WitnessBundle], token_budget: usize) -> BundlePackResult {
    let mut pool: Vec<&WitnessBundle> = bundles
        .iter()
        .filter(|b| !matches!(b.kind, BundleKind::Advisory(_)) && b.assumption_cost == 0)
        .collect();
    pool.sort_by(|a, b| a.id.cmp(&b.id));
    pool.dedup_by(|a, b| a.id == b.id);
    let not_considered = pool.len().saturating_sub(MAX_BUNDLES);
    // Ids are hashes, so cutting in id order would drop tensions at random.
    pool.sort_by_key(|b| (b.kind, std::cmp::Reverse(b.covers.len())));
    pool.truncate(MAX_BUNDLES);
    pool.sort_by(|a, b| (a.kind, &a.id).cmp(&(b.kind, &b.id)));
    let fits: Vec<&WitnessBundle> = pool
        .iter()
        .copied()
        .filter(|b| b.tokens <= token_budget)
        .collect();

    let mut run = Selection::new(fits.clone(), token_budget);
    run.take_all(BundleKind::Tension, usize::MAX);
    let single = fits.iter().copied().filter(|b| b.kind.is_tension()).fold(
        None,
        |best: Option<&WitnessBundle>, b| match best {
            Some(x) if x.covers.len() >= b.covers.len() => Some(x),
            _ => Some(b),
        },
    );
    let mut method = "greedy_by_density";
    if let Some(b) = single
        && b.covers.len() > run.covered.len()
    {
        method = "best_single_bundle";
        let upper = run.upper;
        run = Selection::new(fits, token_budget);
        if let Some(i) = run.open.iter().position(|x| x.id == b.id) {
            run.take(i);
        }
        run.upper = run.upper.min(upper);
    }
    // The best single bundle may leave room, and tensions have the first claim on it.
    run.take_all(BundleKind::Tension, usize::MAX);
    run.take_all(BundleKind::Distinction, MAX_DISTINCTIONS);

    let chosen = run.chosen;
    let covered_pairs = separated_pairs(chosen.iter().copied());
    let picked: BTreeSet<&str> = chosen.iter().map(|b| b.id.as_str()).collect();
    BundlePackResult {
        method: method.into(),
        token_budget,
        tokens_used: run.used,
        covered_pairs,
        upper_bound: run.upper,
        achieved_ratio: if run.upper > 0.0 {
            covered_pairs as f64 / run.upper
        } else {
            1.0
        },
        left_out: pool
            .iter()
            .filter(|b| !picked.contains(b.id.as_str()))
            .map(|b| LeftOut {
                id: b.id.clone(),
                title: b.title.clone(),
                tokens: b.tokens,
            })
            .collect(),
        not_considered,
        chosen: chosen
            .into_iter()
            .cloned()
            .map(|mut b| {
                b.standalone_qualifier = b.kind == BundleKind::Distinction;
                b
            })
            .collect(),
    }
}

/// A growing choice of bundles and the tightest bound its prefixes prove.
struct Selection<'a> {
    open: Vec<&'a WitnessBundle>,
    chosen: Vec<&'a WitnessBundle>,
    covered: BTreeSet<&'a str>,
    budget: usize,
    used: usize,
    upper: f64,
}

impl<'a> Selection<'a> {
    fn new(open: Vec<&'a WitnessBundle>, budget: usize) -> Self {
        let upper = fractional_bound(&open, &BTreeSet::new(), budget);
        Self {
            open,
            chosen: Vec::new(),
            covered: BTreeSet::new(),
            budget,
            used: 0,
            upper,
        }
    }

    fn take(&mut self, i: usize) {
        let b = self.open.remove(i);
        self.used += b.tokens;
        self.covered.extend(b.covers.iter().map(String::as_str));
        self.chosen.push(b);
        // Every prefix gives a valid bound; keep the tightest.
        self.upper = self.upper.min(
            self.covered.len() as f64 + fractional_bound(&self.open, &self.covered, self.budget),
        );
    }

    fn take_all(&mut self, kind: FindingKind, most: usize) {
        for _ in 0..most {
            let best = self
                .open
                .iter()
                .enumerate()
                .filter(|(_, b)| b.kind == kind && self.used + b.tokens <= self.budget)
                .map(|(i, b)| (i, gain(b, &self.covered) as f64 / b.tokens as f64))
                .filter(|(_, density)| *density > 0.0)
                // First in id order wins a tie, so the result does not depend on input order.
                .fold(None, |best: Option<(usize, f64)>, x| match best {
                    Some(b) if b.1 >= x.1 => Some(b),
                    _ => Some(x),
                });
            let Some((i, _)) = best else { break };
            self.take(i);
        }
    }
}

fn gain(b: &WitnessBundle, covered: &BTreeSet<&str>) -> usize {
    b.covers
        .iter()
        .filter(|p| !covered.contains(p.as_str()))
        .count()
}

/// Best fractional packing of the remaining marginal gains. Submodularity makes
/// `f(S) + this` an upper bound on every feasible selection.
fn fractional_bound(open: &[&WitnessBundle], covered: &BTreeSet<&str>, budget: usize) -> f64 {
    let mut gains: Vec<(f64, f64)> = open
        .iter()
        .map(|b| (gain(b, covered) as f64, b.tokens as f64))
        .collect();
    gains.sort_by(|a, b| (b.0 / b.1).total_cmp(&(a.0 / a.1)));
    let mut left = budget as f64;
    let mut total = 0.0;
    for (g, cost) in gains {
        let part = (left / cost).min(1.0);
        total += g * part;
        left -= cost * part;
        if left <= 0.0 {
            break;
        }
    }
    total
}

// ───────────────────────── Bundles from a vault ─────────────────────────

fn side(
    s: &State,
    index: &Index<'_>,
    id: &StatementId,
    m: Option<&Measurement>,
) -> Option<BundleSide> {
    let st = s.statements.get(id)?;
    let quote = st
        .evidence
        .iter()
        .find(|e| e.stance == Stance::Supports && !e.quote.trim().is_empty())
        .map_or(&st.text, |e| &e.quote);
    Some(BundleSide {
        statement: id.clone(),
        quote: quote.split_whitespace().collect::<Vec<_>>().join(" "),
        value: m.map(|m| BundleValue {
            raw: m.raw.clone(),
            lo: m.lo,
            hi: m.hi,
            unit: index.quotient.effective_unit(m).to_owned(),
        }),
    })
}

/// Fields outside the measurement that may explain two readings with the same definition.
fn statement_separator(s: &State, a: &StatementId, b: &StatementId) -> Option<Separator> {
    let (a, b) = (s.statements.get(a)?, s.statements.get(b)?);
    let differs = |field: &str, x: Option<&String>, y: Option<&String>| {
        (x.map(|v| normalized(v)) != y.map(|v| normalized(v))).then(|| Separator {
            field: field.into(),
            stated: [x, y].into_iter().flatten().cloned().collect(),
        })
    };
    let ignored = ["value", "unit", "metric", "attribute", "note"];
    a.qualifiers
        .keys()
        .chain(b.qualifiers.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter(|k| !ignored.contains(&k.as_str()))
        .find_map(|k| differs(k, a.qualifiers.get(k), b.qualifiers.get(k)))
        .or_else(|| differs("speaker", a.speaker.as_ref(), b.speaker.as_ref()))
}

/// Complete bundles for everything in scope that a writer could get wrong. Tensions come first:
/// value conflicts, contradictory gauge cycles, necessity findings and recorded contradictions.
/// Distinctions between definitions come last and never replace a tension about the same
/// statements.
pub fn vault_bundles(s: &State, scope: Option<&InquiryId>) -> Result<Vec<WitnessBundle>, String> {
    let analysis = conservation::Analysis::new(s, scope, &BTreeMap::new())?;
    Ok(bundles_from(s, scope, &analysis))
}

pub(crate) fn balance_bundle(
    s: &State,
    index: &Index<'_>,
    finding: &crate::balance::Finding,
) -> Result<WitnessBundle, String> {
    let sides = finding
        .statements
        .iter()
        .filter_map(|id| {
            let m = finding
                .measurements
                .iter()
                .filter_map(|m| s.measurements.get(m))
                .find(|m| &m.statement == id);
            side(s, index, id, m)
        })
        .collect();
    let mut b = WitnessBundle::new(
        finding.title.clone(),
        sides,
        None,
        finding.arithmetic.clone(),
        "the stated relationship does not apply to these readings".into(),
    )?;
    if let Some(p) = finding.assumptions.first() {
        b = b.into_fork(p.clone());
        b.assumptions.clone_from(&finding.assumptions);
        b.assumption_cost = finding.assumption_cost.max(1);
    } else if finding.assumption_cost > 0 {
        return Err("conditional balance has no named premise".into());
    }
    Ok(b)
}

pub(crate) fn bundles_from(
    s: &State,
    scope: Option<&InquiryId>,
    analysis: &conservation::Analysis<'_>,
) -> Vec<WitnessBundle> {
    use crate::facet::{DOC_ASSUMPTION, ROUNDING_ASSUMPTION, header};
    let index = &analysis.index;
    let mut out = BTreeMap::<BTreeSet<String>, WitnessBundle>::new();
    let mut add = |b: Result<WitnessBundle, String>| {
        // Earlier kinds explain more, so the first bundle for a set of pairs stays.
        if let Ok(b) = b {
            out.entry(b.covers.clone()).or_insert(b);
        }
    };

    let mut records = BTreeMap::<&StatementId, Vec<&Measurement>>::new();
    for m in s.measurements.values() {
        if index
            .placed
            .get(&m.id)
            .is_some_and(|p| p.binding.equality())
        {
            records.entry(&m.statement).or_default().push(m);
        }
    }
    let boxes: BTreeMap<_, _> = index
        .slots
        .values()
        .flatten()
        .map(|r| (&r.m.id, r))
        .collect();
    let mut membership = BTreeMap::new();
    for (i, slot) in analysis
        .slot_pressure
        .iter()
        .enumerate()
        .filter(|(_, x)| x.values.len() > 1)
    {
        for id in slot.values.iter().flat_map(|v| &v.measurements) {
            membership.insert(id, i);
        }
    }
    let mut emitted = BTreeSet::new();
    for c in horizon::numeric_conflicts_in(s, scope, index) {
        let measured = |id: &StatementId| {
            let source = &c.sources[usize::from(id == &c.b)];
            source.as_ref().and_then(|mid| s.measurements.get(mid))
        };
        let mut premise = None;
        if let (Some(a), Some(b)) = (measured(&c.a), measured(&c.b)) {
            if let Some(&i) = membership.get(&a.id)
                && membership.get(&b.id) == Some(&i)
            {
                if emitted.insert(i) {
                    add(value_bundle(s, index, &analysis.slot_pressure[i]));
                }
                continue;
            }
            if header(a) && header(b) {
                premise = Some(DOC_ASSUMPTION);
            }
            if let (Some(a), Some(b)) = (boxes.get(&a.id), boxes.get(&b.id)) {
                if !matches!((a.exact,b.exact),(Some(x),Some(y)) if x.meet(y)==Ok(None)) {
                    continue;
                }
                if !matches!((a.coarse,b.coarse),(Some(x),Some(y)) if x.meet(y)==Ok(None)) {
                    if premise.is_some() {
                        continue;
                    }
                    premise = Some(ROUNDING_ASSUMPTION);
                }
            }
        }
        let sides = [&c.a, &c.b]
            .into_iter()
            .filter_map(|id| side(s, index, id, measured(id)))
            .collect();
        add(WitnessBundle::new(
            format!("Conflicting values for {} {}", c.entity_name, c.metric),
            sides,
            statement_separator(s, &c.a, &c.b),
            format!("{} versus {}", c.reading_a, c.reading_b),
            "one source is shown to use another period, scope or unit".into(),
        )
        .map(|b| {
            if let Some(p) = premise {
                b.into_fork(p.into())
            } else {
                b
            }
        }));
    }

    for check in &analysis.gauge.bounds {
        if check.status != conservation::BoundStatus::Violated {
            continue;
        }
        let Some(actual) = check.actual.as_ref().and_then(|id| s.measurements.get(id)) else {
            continue;
        };
        let Some(limit) = s.measurements.get(&check.limit) else {
            continue;
        };
        let weak = header(actual) && header(limit);
        if weak && !check.robust {
            continue;
        }
        let sides = [actual, limit]
            .into_iter()
            .filter_map(|m| side(s, index, &m.statement, Some(m)))
            .collect();
        add(WitnessBundle::new(
            format!("Stated limit violated for {}", actual.metric),
            sides,
            statement_separator(s, &actual.statement, &limit.statement),
            format!(
                "{} does not satisfy {:?} {}",
                actual.raw, check.operator, limit.raw
            ),
            "the bound applies to another period or quantity".into(),
        )
        .map(|b| {
            if weak {
                b.into_fork(DOC_ASSUMPTION.into())
            } else if !check.robust {
                b.into_fork(ROUNDING_ASSUMPTION.into())
            } else {
                b
            }
        }));
    }
    for c in &analysis.gauge.conflicts {
        if let Some(&i) = c.measurements.first().and_then(|id| membership.get(id))
            && c.measurements
                .iter()
                .all(|id| membership.get(id) == Some(&i))
        {
            if emitted.insert(i) {
                add(value_bundle(s, index, &analysis.slot_pressure[i]));
            }
            continue;
        }
        let sides = c
            .measurements
            .iter()
            .filter_map(|id| s.measurements.get(id))
            .filter_map(|m| side(s, index, &m.statement, Some(m)))
            .collect();
        add(WitnessBundle::new(
            format!("Numbers that cannot all hold: {}", c.quantities.join(", ")),
            sides,
            None,
            c.arithmetic.clone(),
            "one of them has a different denominator, period or basis".into(),
        )
        .map(|b| {
            if let [premise] = c.assumptions.as_slice() {
                b.into_fork(premise.clone())
            } else {
                b
            }
        }));
    }

    for finding in &analysis.balances.findings {
        add(balance_bundle(s, index, finding));
    }
    for f in &analysis.holes.findings {
        // Direction alone is not an inconsistency. Only a fully checked
        // decomposition can become a reversal.
        if f.code == conservation::NecessityCode::DirectionReversal {
            continue;
        }
        let weak = f.statements.iter().all(|id| {
            records
                .get(id)
                .is_some_and(|ms| ms.iter().all(|m| header(m)))
        });
        let sides = f
            .statements
            .iter()
            .filter_map(|id| {
                let m = records.get(id).and_then(|ms| match ms.as_slice() {
                    [m] => Some(*m),
                    _ => None,
                });
                side(s, index, id, m)
            })
            .collect();
        add(WitnessBundle::new(
            f.meaning.to_owned(),
            sides,
            None,
            f.arithmetic.clone(),
            f.probe.clone(),
        )
        .map(|b| {
            if weak {
                b.into_fork(DOC_ASSUMPTION.into())
            } else {
                b
            }
        }));
    }

    for ((a, b), c) in &s.conflicts {
        if c.kind != ConflictKind::Contradicts
            || !horizon::within(s, a, scope)
            || !horizon::within(s, b, scope)
        {
            continue;
        }
        let sides = [a, b]
            .into_iter()
            .filter_map(|id| side(s, index, id, None))
            .collect();
        add(WitnessBundle::new(
            "Recorded contradiction".into(),
            sides,
            statement_separator(s, a, b),
            if c.basis.trim().is_empty() {
                "the two claims exclude each other".into()
            } else {
                c.basis.clone()
            },
            "the two claims turn out to be about different subjects or dates".into(),
        ));
    }
    for d in distinctions(s, index) {
        add(Ok(d));
    }
    let mut extra = Vec::new();
    for reversal in &analysis.contrasts.reversals {
        let sides = reversal
            .measurements
            .iter()
            .filter_map(|id| s.measurements.get(id))
            .filter_map(|m| side(s, index, &m.statement, Some(m)))
            .collect();
        if let Ok(bundle) = WitnessBundle::new(
            format!(
                "Why does the total {} move against every subgroup?",
                reversal.metric
            ),
            sides,
            Some(Separator {
                field: format!("{:?}", reversal.axis).to_lowercase(),
                stated: [reversal.from.clone(), reversal.to.clone()]
                    .into_iter()
                    .collect(),
            }),
            reversal.explanation(),
            "the subgroup mix is held fixed".into(),
        ) {
            extra.push(bundle.into_reversal());
        }
    }
    for fork in &analysis.forks {
        let (Some(a), Some(b)) = (s.measurements.get(&fork.a), s.measurements.get(&fork.b)) else {
            continue;
        };
        let sides = [a, b]
            .into_iter()
            .filter_map(|m| side(s, index, &m.statement, Some(m)))
            .collect();
        let sep = Separator {
            field: "basis".into(),
            stated: fork.basis.iter().cloned().collect(),
        };
        let Ok(proposal) = WitnessBundle::new(
            format!("Do the two readings of {} use the same scope?", a.metric),
            sides,
            Some(sep),
            format!("{} versus {}", a.raw, b.raw),
            "the bases describe different quantities".into(),
        ) else {
            continue;
        };
        // Keep a more informative existing tension or a multi-side scope family.
        if out.values().any(|bundle| {
            if proposal.covers.is_subset(&bundle.covers) && bundle.kind != BundleKind::Distinction {
                return true;
            }
            // A multi-scope comparison already presents the whole family.
            bundle.kind == BundleKind::Distinction
                && bundle.sides.len() > 2
                && bundle.sides.iter().any(|side| {
                    records.get(&side.statement).is_some_and(|ms| {
                        ms.iter().any(|m| {
                            index
                                .placed
                                .get(&m.id)
                                .zip(index.placed.get(&a.id))
                                .is_some_and(|(x, y)| {
                                    x.home.entity == y.home.entity && x.home.metric == y.home.metric
                                })
                        })
                    })
                })
        }) {
            continue;
        }
        if fork.unprinted {
            out.remove(&proposal.covers);
        }
        extra.push(proposal.into_fork(fork.assumptions[0].clone()));
    }
    let mut result: Vec<_> = out.into_values().collect();
    result.extend(extra);
    result.sort_by_key(|b| b.kind);
    result
}

// ───────────────────────── Distinctions ─────────────────────────

/// One reading of a family: a slot, its agreed value and who states it.
struct Scope<'a> {
    slot: &'a Slot,
    readings: &'a [Reading<'a>],
    value: Interval,
    period: Option<Period>,
    sources: BTreeSet<String>,
}

impl<'a> Scope<'a> {
    /// `None` for growth rates, for readings that disagree among themselves, and for slots whose
    /// date stands only in a heading: too weak to tell a writer that two periods differ.
    fn of(s: &State, slot: &'a Slot, readings: &'a [Reading<'a>]) -> Option<Self> {
        let heading = |r: &Reading<'_>| {
            matches!(
                r.m.period_note.as_ref().map(|n| n.via),
                Some(PeriodVia::Heading { .. } | PeriodVia::DocHeader { .. })
            )
        };
        if base_period(&slot.per).is_some() || readings.iter().all(heading) {
            return None;
        }
        let (value, statements) = agreed(readings)?;
        let sources = statements
            .iter()
            .filter_map(|id| s.statements.get(id))
            .flat_map(|st| {
                let known: Vec<String> = st
                    .evidence
                    .iter()
                    .filter(|e| e.stance == Stance::Supports)
                    .map(|e| e.source.0.clone())
                    .collect();
                if known.is_empty() {
                    vec![format!("statement {}", st.id.as_str())]
                } else {
                    known
                }
            })
            .collect();
        Some(Self {
            slot,
            readings,
            value,
            period: period::parse_key(&slot.period).map(|p| p.period),
            sources,
        })
    }

    fn calendar(&self) -> Option<Cal> {
        self.period.map(|p| p.cal())
    }

    /// What this reading states for each field that can tell two readings apart.
    fn fields(&self) -> [(&'static str, String); 4] {
        let net_of: Vec<&str> = self.slot.net_of.iter().map(String::as_str).collect();
        let per = self.readings.first().map(|r| r.shown_per.clone());
        [
            ("net_of", net_of.join(" and ")),
            ("per", per.unwrap_or_default()),
            ("basis", self.slot.basis.clone()),
            ("period", self.slot.period.clone()),
        ]
    }

    /// Does a recorded definition differ? A date alone never counts, only its calendar.
    fn defined_apart(&self, other: &Self) -> bool {
        let (a, b) = (self.slot, other.slot);
        a.net_of != b.net_of
            || a.per != b.per
            || a.basis != b.basis
            || (self.calendar() != other.calendar() && !a.period.is_empty() && !b.period.is_empty())
    }

    /// Can a reader mistake one number for the other? Two instants of one metric are a time
    /// series. `instants`: the family holds a reading at an instant, so `2025` may stand for the
    /// end of the year and FY against CY proves nothing.
    fn rivals(&self, other: &Self, instants: bool) -> bool {
        let (a, b) = (self.slot, other.slot);
        let calendars = self.calendar() != other.calendar();
        let same_time = if a.period == b.period {
            true
        } else if a.period.is_empty() || b.period.is_empty() {
            !a.basis.is_empty() && !b.basis.is_empty() && a.basis != b.basis
        } else {
            let year = |x: &Self| x.period.and_then(|p| p.whole_year());
            calendars && !instants && year(self).is_some() && year(self) == year(other)
        };
        // One document that gives both numbers has already told them apart.
        let told_apart = self.sources.len() == 1 && self.sources == other.sources;
        same_time
            && !overlap(self.value, other.value)
            && self.defined_apart(other)
            && (!told_apart || (calendars && a.period != b.period))
    }
}

/// At most one bundle for each entity, metric and dimension.
fn distinctions(s: &State, index: &Index<'_>) -> Vec<WitnessBundle> {
    type Family<'k> = (&'k EntityId, &'k str, &'k units::Dim);
    let mut families = BTreeMap::<Family<'_>, Vec<Scope<'_>>>::new();
    for (slot, readings) in index.slots.iter().chain(&index.nameplates) {
        if let Some(x) = Scope::of(s, slot, readings) {
            families
                .entry((&slot.entity, &slot.metric, &slot.dim))
                .or_default()
                .push(x);
        }
    }
    families
        .into_values()
        .filter_map(|family| distinction(s, index, family))
        .collect()
}

fn distinction(s: &State, index: &Index<'_>, mut family: Vec<Scope<'_>>) -> Option<WitnessBundle> {
    const MAX_SIDES: usize = 6;
    const MAX_SEEDS: usize = 24;
    let instants = family
        .iter()
        .any(|x| x.period.is_some_and(|p| p.is_instant()));
    // Best attested first, then latest.
    let rank = |x: &Scope<'_>| {
        let begins = x.period.map(|p| p.begins());
        std::cmp::Reverse((x.sources.len(), begins))
    };
    family.sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| a.slot.cmp(b.slot)));
    let mut best: Vec<&Scope<'_>> = Vec::new();
    for seed in family.iter().take(MAX_SEEDS) {
        let mut group = vec![seed];
        for x in &family {
            if group.len() < MAX_SIDES && group.iter().all(|g| g.rivals(x, instants)) {
                group.push(x);
            }
        }
        if group.len() > best.len() {
            best = group;
        }
    }
    if best.len() < 2 {
        return None;
    }
    best.sort_by(|a, b| a.slot.cmp(b.slot));

    let mut used = BTreeSet::new();
    let mut sides = Vec::new();
    for x in &best {
        let r = x
            .readings
            .iter()
            .find(|r| !used.contains(&r.m.statement))
            .or(x.readings.first())?;
        used.insert(r.m.statement.clone());
        sides.push((side(s, index, &r.m.statement, Some(r.m))?, r.m));
    }
    let raws: Vec<&str> = sides.iter().map(|(_, m)| m.raw.as_str()).collect();
    let (title, arithmetic) = match best[..] {
        [a, b] => (
            format!("Two definitions of {}", label(s, a.slot)),
            format!(
                "{} is {}, {} is {}",
                label(s, a.slot),
                raws[0],
                label(s, b.slot),
                raws[1]
            ),
        ),
        _ => (
            format!(
                "Different scopes of {} {}, not a contradiction",
                causal::name(s, &best[0].slot.entity),
                best[0].slot.metric
            ),
            best.iter()
                .zip(&raws)
                .map(|(x, raw)| format!("{raw} ({})", described(x)))
                .collect::<Vec<_>>()
                .join("; "),
        ),
    };
    // Only the packet needs the question vocabulary. Include both the
    // shortened key and the surface label of every selected reading.
    let mut topic = BTreeSet::new();
    for x in &best {
        topic.extend(x.slot.metric.split_whitespace().map(str::to_owned));
        for r in x.readings {
            let label = r.numerator.as_deref().unwrap_or(&r.m.metric);
            topic.extend(name_key(label).split_whitespace().map(str::to_owned));
        }
    }
    WitnessBundle::new(
        title,
        sides.into_iter().map(|(side, _)| side).collect(),
        scope_separator(&best),
        arithmetic,
        "both numbers turn out to use the same definition".into(),
    )
    .ok()
    .map(|b| b.into_distinction(topic))
}

fn described(x: &Scope<'_>) -> String {
    let words: Vec<String> = x
        .fields()
        .into_iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(field, v)| match field {
            "net_of" => format!("net of {v}"),
            "per" => format!("per {v}"),
            _ => v,
        })
        .collect();
    if words.is_empty() {
        "nothing stated".into()
    } else {
        words.join(", ")
    }
}

/// The first field on which all readings differ from each other, or every differing field when no
/// single one tells them all apart.
fn scope_separator(scopes: &[&Scope<'_>]) -> Option<Separator> {
    let stated: Vec<[(&'static str, String); 4]> = scopes.iter().map(|x| x.fields()).collect();
    let calendars: BTreeSet<Option<Cal>> = scopes.iter().map(|x| x.calendar()).collect();
    let undated = scopes.iter().any(|x| x.period.is_none());
    let mut differing = Vec::new();
    for (i, (field, _)) in stated.first()?.iter().enumerate() {
        if *field == "period" && (undated || calendars.len() < 2) {
            continue;
        }
        let values: BTreeSet<String> = stated.iter().map(|f| f[i].1.clone()).collect();
        let complete = values.len() == scopes.len();
        if values.len() < 2 {
            continue;
        }
        let row = (*field, values);
        if complete {
            differing = vec![row];
            break;
        }
        differing.push(row);
    }
    let fields: Vec<&str> = differing.iter().map(|(f, _)| *f).collect();
    (!fields.is_empty()).then(|| Separator {
        field: fields.join(" and "),
        stated: differing
            .iter()
            .flat_map(|(_, v)| v.iter().filter(|v| !v.is_empty()).cloned())
            .collect(),
    })
}

// ───────────────────────── Packet: relevance plus bundles ─────────────────────────

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RelevantPassage {
    pub kind: String,
    pub id: String,
    pub text: String,
    pub tokens: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Packet {
    pub query: String,
    pub budget: usize,
    /// Part of the budget that bundles may never take.
    pub reserved_for_relevance: usize,
    pub tokens_used: usize,
    pub relevant: Vec<RelevantPassage>,
    pub bundles: BundlePackResult,
    /// Bundles about statements that retrieval did not return for this question.
    pub off_topic_bundles: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub expansion: Vec<crate::frontier::Card>,
}

/// Compile a packet for one question. `ranked` is in retrieval order and keeps at least half the
/// budget; bundles compete for the rest, and what they leave goes back to retrieval. A tension
/// competes only if retrieval returned one of its statements, and a distinction only if it returned
/// all of them and the question names the quantity: a draft must never be made to answer for
/// something that has nothing to do with the question.
pub fn compile_packet(
    query: &str,
    ranked: impl IntoIterator<Item = (String, String, String)>,
    bundles: &[WitnessBundle],
    budget: usize,
) -> Packet {
    let reserved = budget.div_ceil(2);
    let ranked: Vec<(String, String, String)> = ranked.into_iter().collect();
    let found: BTreeSet<&str> = ranked.iter().map(|(_, id, _)| id.as_str()).collect();
    let asked = name_key(query);
    let question: BTreeSet<String> = asked
        .split(' ')
        .filter_map(topic_word)
        .map(str::to_owned)
        .collect();
    let on_topic: Vec<WitnessBundle> = bundles
        .iter()
        .filter(|b| b.on_topic(&found, &question))
        .cloned()
        .collect();
    let off_topic_bundles = bundles
        .iter()
        .filter(|b| !matches!(b.kind, BundleKind::Advisory(_)))
        .count()
        - on_topic.len();
    let mut bundles = compile_bundles(&on_topic, budget - reserved);
    for b in &mut bundles.chosen {
        b.standalone_qualifier = false;
    }
    let mut left = budget - bundles.tokens_used;
    let mut relevant = Vec::new();
    for (kind, id, text) in ranked {
        let tokens = estimated_tokens(&format!("- [{id}] {text}\n")).max(1);
        if tokens <= left {
            left -= tokens;
            relevant.push(RelevantPassage {
                kind,
                id,
                text,
                tokens,
            });
        }
    }
    Packet {
        query: query.into(),
        budget,
        reserved_for_relevance: reserved,
        tokens_used: budget - left,
        relevant,
        bundles,
        off_topic_bundles,
        expansion: Vec::new(),
    }
}

impl Packet {
    pub fn markdown(&self) -> String {
        let mut md = format!("## Evidence for: {}\n", self.query);
        for p in &self.relevant {
            let _ = writeln!(md, "- [{}] {}", p.id, p.text);
        }
        if !self.bundles.chosen.is_empty() {
            md.push_str("\n## Cruxes the answer must address\n");
            for b in &self.bundles.chosen {
                md.push_str(&b.markdown());
            }
        }
        md.push_str(&crate::frontier::markdown(&self.expansion));
        md
    }
}

pub(crate) fn covered_by(draft: &str, b: &WitnessBundle) -> bool {
    paragraphs(draft).iter().any(|p| p.missing(b).is_empty())
}

// ───────────────────────── O9: discharge ─────────────────────────

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Undischarged {
    pub id: String,
    pub title: String,
    /// What the closest paragraph still lacks.
    pub missing: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DischargeReport {
    /// `NOT CHECKED` when the packet compiled no bundles.
    pub status: Coverage,
    /// `compiled = discharged + undischarged`.
    pub balance: BalanceAccount,
    pub discharged: Vec<String>,
    pub undischarged: Vec<Undischarged>,
}

/// A bundle is discharged when one paragraph holds every value, matched by amount and unit, and
/// every stated side of the separator. Presence is all this proves: a draft that swaps two labels
/// passes, and the reasoning around the numbers is not judged.
pub trait DischargeInput {
    fn selected(&self) -> &[WitnessBundle];
    /// A caller may still explicitly ask the standalone v3 qualifier checker
    /// to check a slice of distinctions. Packet selections never opt into it.
    fn explicit_qualifiers(&self) -> bool {
        false
    }
}
impl DischargeInput for Vec<WitnessBundle> {
    fn selected(&self) -> &[WitnessBundle] {
        self
    }
    fn explicit_qualifiers(&self) -> bool {
        self.iter().any(|b| b.standalone_qualifier)
    }
}
impl<const N: usize> DischargeInput for [WitnessBundle; N] {
    fn selected(&self) -> &[WitnessBundle] {
        self
    }
}
impl DischargeInput for [WitnessBundle] {
    fn selected(&self) -> &[WitnessBundle] {
        self
    }
    fn explicit_qualifiers(&self) -> bool {
        self.iter().all(|b| b.kind == BundleKind::Distinction)
    }
}
impl DischargeInput for Packet {
    fn selected(&self) -> &[WitnessBundle] {
        &self.bundles.chosen
    }
}

pub fn check_discharge<T: DischargeInput + ?Sized>(
    draft_text: &str,
    input: &T,
) -> Result<DischargeReport, String> {
    let qualifiers = input.explicit_qualifiers();
    let chosen_bundles: Vec<_> = input
        .selected()
        .iter()
        .filter(|b| {
            (b.kind == BundleKind::Tension && b.assumption_cost == 0)
                || (qualifiers && b.kind == BundleKind::Distinction)
        })
        .collect();
    let ids: BTreeSet<&str> = chosen_bundles.iter().map(|b| b.id.as_str()).collect();
    if ids.len() != chosen_bundles.len() {
        return Err("the packet lists one bundle twice".into());
    }
    let paragraphs: Vec<Paragraph> = paragraphs(draft_text);
    let mut discharged = Vec::new();
    let mut undischarged = Vec::new();
    for b in &chosen_bundles {
        let missing = paragraphs
            .iter()
            .map(|p| p.missing(b))
            .min_by_key(Vec::len)
            .unwrap_or_else(|| vec!["the draft is empty".into()]);
        if missing.is_empty() {
            discharged.push(b.id.clone());
        } else {
            undischarged.push(Undischarged {
                id: b.id.clone(),
                title: b.title.clone(),
                missing,
            });
        }
    }
    Ok(DischargeReport {
        status: if chosen_bundles.is_empty() {
            Coverage::NotChecked
        } else {
            Coverage::Checked
        },
        balance: BalanceAccount::new(
            "output account (compiled = discharged + undischarged)",
            chosen_bundles.len(),
            discharged.len(),
            undischarged.len(),
        )?,
        discharged,
        undischarged,
    })
}

struct Paragraph {
    text: String,
    /// Canonical value ranges with their dimension.
    numbers: Vec<(Interval, units::Dim)>,
    dates: Vec<Period>,
}

fn paragraphs(draft: &str) -> Vec<Paragraph> {
    let draft = crate::text::normalize(draft);
    let mut blocks: Vec<Vec<&str>> = vec![Vec::new()];
    for line in draft.lines() {
        if line.trim().is_empty() {
            blocks.push(Vec::new());
        } else if let Some(last) = blocks.last_mut() {
            last.push(line);
        }
    }
    blocks
        .into_iter()
        .filter(|b| !b.is_empty())
        .map(|b| {
            let text = b.join("\n");
            let numbers = units::extract_measures_spanned(&text)
                .into_iter()
                .filter_map(|m| {
                    let u = units::parse_unit(&m.unit).ok()?;
                    let v = units::literal_interval(&m.raw, m.value).ok()?;
                    Some((Interval::new(v.lo * u.scale, v.hi * u.scale).ok()?, u.dim))
                })
                .collect();
            let dates = period::tokens(&text)
                .into_iter()
                .map(|t| t.period)
                .collect();
            Paragraph {
                text,
                numbers,
                dates,
            }
        })
        .collect()
}

impl Paragraph {
    fn missing(&self, b: &WitnessBundle) -> Vec<String> {
        let mut out = Vec::new();
        // Two values need two numbers: one rounded figure cannot stand for both readings.
        let mut used = BTreeSet::new();
        for side in &b.sides {
            let found = match &side.value {
                Some(v) => self.number(v, &mut used),
                None => {
                    cites(&self.text, side.statement.as_str()) || self.text.contains(&side.quote)
                }
            };
            if !found {
                out.push(match &side.value {
                    Some(v) => format!("value {} [{}]", v.raw, side.statement),
                    None => format!("claim [{}]", side.statement),
                });
            }
        }
        out.extend(
            b.separator
                .iter()
                .flat_map(|sep| self.unnamed(&sep.stated, b.kind))
                .map(|q| format!("qualifier \"{q}\"")),
        );
        out
    }

    /// Stated sides that this paragraph does not name. Longer names are matched first and use up
    /// their words, so "Acme Store" does not also count as a mention of "Acme".
    fn unnamed<'a>(&self, stated: &'a BTreeSet<String>, kind: FindingKind) -> Vec<&'a str> {
        let split = |t: &str| -> Vec<String> {
            name_key(t)
                .split(' ')
                .filter(|w| !w.is_empty())
                .map(str::to_owned)
                .collect()
        };
        let mut missing = BTreeSet::new();
        let mut names: Vec<(&str, Vec<String>)> = Vec::new();
        for q in stated {
            // "fiscal 2025" names FY2025, and neither names 2025.
            match period::parse_key(q).filter(|p| p.rest.is_empty()) {
                Some(p) if !self.dates.iter().any(|d| names_period(d, &p.period)) => {
                    missing.insert(q.as_str());
                }
                Some(_) => {}
                None => names.push((q, split(q))),
            }
        }
        let shared: BTreeSet<String> = match (&names[..], kind) {
            ([(_, first), rest @ ..], BundleKind::Distinction) if !rest.is_empty() => first
                .iter()
                .filter(|w| rest.iter().all(|(_, ws)| ws.contains(w)))
                .cloned()
                .collect(),
            _ => BTreeSet::new(),
        };
        names.sort_by(|a, b| (b.1.len(), b.0.len(), a.0).cmp(&(a.1.len(), a.0.len(), b.0)));
        // One side may be named by the shared words alone; then every fuller name must be used up.
        let bare = names
            .iter()
            .any(|(_, ws)| ws.iter().all(|w| shared.contains(w)));
        let mut free = Words::new(split(&self.text));
        for (q, name) in &names {
            let mut found = free.use_phrase(name);
            if kind == BundleKind::Distinction && name.iter().any(|w| !shared.contains(w)) {
                while (!found || bare) && free.use_words(name, &shared) {
                    found = true;
                }
            }
            if !found {
                missing.insert(q);
            }
        }
        missing.into_iter().collect()
    }

    fn number(&self, v: &BundleValue, used: &mut BTreeSet<usize>) -> bool {
        let target = units::parse_unit(&v.unit)
            .and_then(|u| Ok((Interval::new(v.lo * u.scale, v.hi * u.scale)?, u.dim)));
        let Ok((target, dim)) = target else {
            return self.text.contains(&v.raw);
        };
        let hit = self
            .numbers
            .iter()
            .enumerate()
            .filter(|(i, (n, d))| !used.contains(i) && *d == dim && overlap(*n, target))
            .min_by(|(_, (a, _)), (_, (b, _))| (a.hi - a.lo).total_cmp(&(b.hi - b.lo)));
        if let Some((i, _)) = hit {
            used.insert(i);
            return true;
        }
        // The draft may quote the original contextual spelling of the unit.
        // This does not license interpreting unrelated occurrences of MT as tonnes.
        let contextual_mass = v.unit == "t" && v.raw.trim_end().ends_with("MT");
        (contextual_mass || (dim == units::Dim::default() && v.unit == "1"))
            && crate::extract::contains_bounded_literal(&self.text, &v.raw)
    }
}

/// Does the text hold this statement id, rather than a longer id that begins or ends with it?
fn cites(text: &str, id: &str) -> bool {
    let part = |c: char| c.is_alphanumeric() || c == '_';
    !id.is_empty()
        && text
            .match_indices(id)
            .any(|(i, _)| !text[..i].ends_with(part) && !text[i + id.len()..].starts_with(part))
}

/// Does a date in the draft name this period? A month names its year, in its own calendar.
fn names_period(date: &Period, wanted: &Period) -> bool {
    date.key() == wanted.key()
        || wanted
            .whole_year()
            .is_some_and(|y| date.cal() == wanted.cal() && date.touches_year(y))
}

/// Words of a paragraph, each of which can support one name.
struct Words {
    words: Vec<String>,
    free: Vec<bool>,
}

impl Words {
    fn new(words: Vec<String>) -> Self {
        let free = vec![true; words.len()];
        Self { words, free }
    }

    /// Use up every free occurrence of a whole phrase.
    fn use_phrase(&mut self, phrase: &[String]) -> bool {
        let mut found = false;
        if phrase.is_empty() {
            return found;
        }
        for i in 0..self.words.len() {
            let Some(at) = self.words.get(i..i + phrase.len()) else {
                break;
            };
            if at == phrase && self.free[i..i + phrase.len()].iter().all(|f| *f) {
                self.free[i..i + phrase.len()].fill(false);
                found = true;
            }
        }
        found
    }

    /// Use up the distinguishing words of a name: all of them, or two when there are more than
    /// two. A shared word next to them belongs to the same mention ("the Store unit of Acme").
    fn use_words(&mut self, name: &[String], shared: &BTreeSet<String>) -> bool {
        const REACH: usize = 3;
        let own: BTreeSet<&String> = name.iter().filter(|w| !shared.contains(*w)).collect();
        let at: Vec<usize> = own
            .iter()
            .filter_map(|w| (0..self.words.len()).find(|i| self.free[*i] && self.words[*i] == **w))
            .collect();
        if at.is_empty() || at.len() < own.len().min(2) {
            return false;
        }
        for i in &at {
            self.free[*i] = false;
        }
        for w in name.iter().filter(|w| shared.contains(*w)) {
            let near = (0..self.words.len())
                .filter(|i| self.free[*i] && self.words[*i] == *w)
                .map(|i| (at.iter().map(|a| a.abs_diff(i)).min().unwrap_or(0), i))
                .filter(|(distance, _)| *distance <= REACH)
                .min();
            if let Some((_, i)) = near {
                self.free[i] = false;
            }
        }
        true
    }
}

/// Second-pass instruction for the writer: only what is still missing, or nothing at all.
pub fn revision_request(report: &DischargeReport) -> String {
    let mut out = String::new();
    if !report.undischarged.is_empty() {
        out.push_str(
            "Edit in place. Add at most one sentence per item. Do not restate the draft.\n",
        );
    }
    for u in &report.undischarged {
        let _ = writeln!(
            out,
            "- {} (`{}`): add {}",
            u.title,
            u.id,
            u.missing.join(", ")
        );
    }
    out
}

fn value_bundle(
    s: &State,
    index: &Index<'_>,
    slot: &horizon::SlotValues,
) -> Result<WitnessBundle, String> {
    use crate::facet::{DOC_ASSUMPTION, ROUNDING_ASSUMPTION};
    let mut sides = Vec::new();
    let mut labels = Vec::new();
    let mut corroborating = Vec::new();
    for v in &slot.values {
        let m = v
            .measurements
            .iter()
            .find_map(|id| s.measurements.get(id))
            .ok_or("no reading")?;
        let witness = side(s, index, &m.statement, Some(m)).ok_or("no witness")?;
        corroborating.extend(
            v.statements
                .iter()
                .filter(|&id| id != &m.statement)
                .cloned(),
        );
        labels.push(if v.measurements.len() > 1 {
            format!(
                "{} ({} documents, {} origins)",
                m.raw,
                v.documents.len(),
                v.origins.len()
            )
        } else {
            m.raw.clone()
        });
        sides.push(witness);
    }
    let sep = match sides.as_slice() {
        [a, b] => statement_separator(s, &a.statement, &b.statement),
        _ => None,
    };
    let mut bundle = WitnessBundle::new(
        format!("Conflicting values for {}", slot.slot),
        sides,
        sep,
        labels.join(" versus "),
        "one source is shown to use another period, scope or unit".into(),
    )?;
    bundle.corroborating = corroborating;
    if slot.pressure.tension_items == 0 {
        let all_headers = slot.values.iter().all(|v| v.header_only);
        let fragile = slot.values.iter().enumerate().all(|(i, a)| {
            slot.values[i + 1..]
                .iter()
                .all(|b| matches!(a.coarse.meet(b.coarse), Ok(Some(_))))
        });
        if all_headers && fragile {
            return Err("two assumptions".into());
        }
        bundle = bundle.into_fork(
            if all_headers {
                DOC_ASSUMPTION
            } else {
                ROUNDING_ASSUMPTION
            }
            .into(),
        );
    }
    Ok(bundle)
}
