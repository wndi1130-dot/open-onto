//! Output conservation: what the packet hands to a writer must come back in the draft.
//!
//! A crux needs all its quotes at once. Half of one is worth nothing, so single quotes have
//! increasing returns and cannot be packed greedily. A [`WitnessBundle`] carries the complete
//! set, which makes the number of separated reading pairs a coverage function, and coverage is
//! submodular. Afterwards [`check_discharge`] balances `compiled = discharged + undischarged`.
use crate::{
    conservation::{self, BalanceAccount, Coverage},
    horizon::{self, normalized},
    model::*,
    quantity::{Index, Slot, label, overlap},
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WitnessBundle {
    pub id: String,
    pub title: String,
    pub sides: Vec<BundleSide>,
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
            sides,
            separator,
            arithmetic,
            flips_if,
            tokens: 0,
            covers,
        };
        out.tokens = estimated_tokens(&out.markdown()).max(1);
        Ok(out)
    }

    pub fn markdown(&self) -> String {
        let mut md = format!("### {} `{}`\n", self.title, self.id);
        for s in &self.sides {
            let _ = writeln!(md, "- [{}] \"{}\"", s.statement, s.quote);
        }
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
    /// `covered_pairs / upper_bound`. At least 0.316 by the greedy-or-best-single argument.
    pub achieved_ratio: f64,
    pub left_out: Vec<LeftOut>,
    /// Bundles beyond the search cap. They are not covered by `upper_bound`.
    pub not_considered: usize,
}

const MAX_BUNDLES: usize = 512;

/// Pick complete bundles under a token budget: greedy by new pairs per token, or the best single
/// bundle when that separates more.
pub fn compile_bundles(bundles: &[WitnessBundle], token_budget: usize) -> BundlePackResult {
    let mut pool: Vec<&WitnessBundle> = bundles.iter().collect();
    pool.sort_by(|a, b| a.id.cmp(&b.id));
    pool.dedup_by(|a, b| a.id == b.id);
    let not_considered = pool.len().saturating_sub(MAX_BUNDLES);
    pool.truncate(MAX_BUNDLES);
    let fits: Vec<&WitnessBundle> = pool
        .iter()
        .copied()
        .filter(|b| b.tokens <= token_budget)
        .collect();

    let mut covered = BTreeSet::<&str>::new();
    let mut open = fits.clone();
    let mut greedy: Vec<&WitnessBundle> = Vec::new();
    let mut used = 0;
    let mut upper = fractional_bound(&open, &covered, token_budget);
    loop {
        let best = open
            .iter()
            .enumerate()
            .filter(|(_, b)| used + b.tokens <= token_budget)
            .map(|(i, b)| (i, gain(b, &covered) as f64 / b.tokens as f64))
            .filter(|(_, density)| *density > 0.0)
            // First in id order wins a tie, so the result does not depend on input order.
            .fold(None, |best: Option<(usize, f64)>, x| match best {
                Some(b) if b.1 >= x.1 => Some(b),
                _ => Some(x),
            });
        let Some((i, _)) = best else { break };
        let b = open.remove(i);
        used += b.tokens;
        covered.extend(b.covers.iter().map(String::as_str));
        greedy.push(b);
        // Every prefix of the greedy run gives a valid bound; keep the tightest.
        upper = upper.min(covered.len() as f64 + fractional_bound(&open, &covered, token_budget));
    }
    let single = fits.iter().copied().fold(None, |best, b| match best {
        Some(x) if gain(x, &BTreeSet::new()) >= gain(b, &BTreeSet::new()) => Some(x),
        _ => Some(b),
    });
    let (chosen, method) = match single {
        Some(b) if b.covers.len() > covered.len() => (vec![b], "best_single_bundle"),
        _ => (greedy, "greedy_by_density"),
    };
    let covered_pairs = separated_pairs(chosen.iter().copied());
    let picked: BTreeSet<&str> = chosen.iter().map(|b| b.id.as_str()).collect();
    BundlePackResult {
        method: method.into(),
        token_budget,
        tokens_used: chosen.iter().map(|b| b.tokens).sum(),
        covered_pairs,
        upper_bound: upper,
        achieved_ratio: if upper > 0.0 {
            covered_pairs as f64 / upper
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
        chosen: chosen.into_iter().cloned().collect(),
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

fn side(s: &State, id: &StatementId, m: Option<&Measurement>) -> Option<BundleSide> {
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
            unit: m.unit.clone(),
        }),
    })
}

/// The first recorded definition field on which two slots differ.
fn separator(a: &Slot, b: &Slot) -> Option<Separator> {
    let list = |x: &Slot| x.net_of.iter().cloned().collect::<Vec<_>>().join(" and ");
    [
        ("net_of", list(a), list(b)),
        ("per", a.per.clone(), b.per.clone()),
        ("basis", a.basis.clone(), b.basis.clone()),
    ]
    .into_iter()
    .find(|(_, x, y)| x != y)
    .map(|(field, x, y)| Separator {
        field: field.into(),
        stated: [x, y].into_iter().filter(|v| !v.is_empty()).collect(),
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

/// Complete bundles for every checkable tension in scope: one quantity under two definitions,
/// value conflicts, contradictory gauge cycles, necessity findings and recorded contradictions.
pub fn vault_bundles(s: &State, scope: Option<&InquiryId>) -> Result<Vec<WitnessBundle>, String> {
    let index = Index::build(s, scope);
    let mut out = BTreeMap::<BTreeSet<String>, WitnessBundle>::new();
    let mut add = |b: Result<WitnessBundle, String>| {
        // Earlier kinds explain more, so the first bundle for a set of pairs stays.
        if let Ok(b) = b {
            out.entry(b.covers.clone()).or_insert(b);
        }
    };

    let mut readings = BTreeMap::<Slot, Vec<&Slot>>::new();
    for slot in index.slots.keys() {
        readings
            .entry(Slot {
                net_of: BTreeSet::new(),
                per: String::new(),
                basis: String::new(),
                ..slot.clone()
            })
            .or_default()
            .push(slot);
    }
    const PAIRS_PER_QUANTITY: usize = 8;
    for slots in readings.values().filter(|v| v.len() > 1) {
        let mut taken = 0;
        for (i, a) in slots.iter().enumerate() {
            for b in &slots[i + 1..] {
                let (Some((va, _)), Some((vb, _))) = (index.agreed(a), index.agreed(b)) else {
                    continue;
                };
                if taken == PAIRS_PER_QUANTITY || overlap(va, vb) {
                    continue;
                }
                let first = |k: &Slot| index.slots.get(k).and_then(|r| r.first()).map(|r| r.m);
                let (Some(ma), Some(mb)) = (first(a), first(b)) else {
                    continue;
                };
                let (Some(sa), Some(sb)) = (
                    side(s, &ma.statement, Some(ma)),
                    side(s, &mb.statement, Some(mb)),
                ) else {
                    continue;
                };
                taken += 1;
                add(WitnessBundle::new(
                    format!("Two definitions of {}", label(s, a)),
                    vec![sa, sb],
                    separator(a, b),
                    format!(
                        "{} is {}, {} is {}",
                        label(s, a),
                        ma.raw,
                        label(s, b),
                        mb.raw
                    ),
                    "both numbers turn out to use the same definition".into(),
                ));
            }
        }
    }

    for c in horizon::numeric_conflicts(s, scope) {
        let measured = |id: &StatementId| {
            s.measurements
                .values()
                .find(|m| &m.statement == id && normalized(&m.metric) == c.metric)
        };
        let sides = [&c.a, &c.b]
            .into_iter()
            .filter_map(|id| side(s, id, measured(id)))
            .collect();
        add(WitnessBundle::new(
            format!("Conflicting values for {} {}", c.entity_name, c.metric),
            sides,
            statement_separator(s, &c.a, &c.b),
            format!("{} versus {}", c.reading_a, c.reading_b),
            "one source is shown to use another period, scope or unit".into(),
        ));
    }

    for c in conservation::audit_gauge_graph(s, scope).conflicts {
        let sides = c
            .measurements
            .iter()
            .filter_map(|id| s.measurements.get(id))
            .filter_map(|m| side(s, &m.statement, Some(m)))
            .collect();
        add(WitnessBundle::new(
            format!("Numbers that cannot all hold: {}", c.quantities.join(", ")),
            sides,
            None,
            c.arithmetic,
            "one of them has a different denominator, period or basis".into(),
        ));
    }

    for f in conservation::necessary_holes(s, scope)?.findings {
        let sides = f
            .statements
            .iter()
            .filter_map(|id| {
                let m = s.measurements.values().find(|m| &m.statement == id);
                side(s, id, m)
            })
            .collect();
        add(WitnessBundle::new(
            f.meaning.to_owned(),
            sides,
            None,
            f.arithmetic,
            f.probe,
        ));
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
            .filter_map(|id| side(s, id, None))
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
    Ok(out.into_values().collect())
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
}

/// Compile a packet for one question. `ranked` is in retrieval order and keeps at least half the
/// budget; bundles compete for the rest, and what they leave goes back to retrieval. A bundle
/// competes only if retrieval returned one of its statements: a draft must never be made to
/// answer for a dispute that has nothing to do with the question.
pub fn compile_packet(
    query: &str,
    ranked: impl IntoIterator<Item = (String, String, String)>,
    bundles: &[WitnessBundle],
    budget: usize,
) -> Packet {
    let reserved = budget.div_ceil(2);
    let ranked: Vec<(String, String, String)> = ranked.into_iter().collect();
    let found: BTreeSet<&str> = ranked.iter().map(|(_, id, _)| id.as_str()).collect();
    let on_topic: Vec<WitnessBundle> = bundles
        .iter()
        .filter(|b| b.sides.iter().any(|x| found.contains(x.statement.as_str())))
        .cloned()
        .collect();
    let off_topic_bundles = bundles.len() - on_topic.len();
    let bundles = compile_bundles(&on_topic, budget - reserved);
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
        md
    }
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
/// every stated side of the separator. Presence is all this proves; it does not judge the
/// reasoning around it.
pub fn check_discharge(
    draft_text: &str,
    chosen_bundles: &[WitnessBundle],
) -> Result<DischargeReport, String> {
    let ids: BTreeSet<&str> = chosen_bundles.iter().map(|b| b.id.as_str()).collect();
    if ids.len() != chosen_bundles.len() {
        return Err("the packet lists one bundle twice".into());
    }
    let paragraphs: Vec<Paragraph> = paragraphs(draft_text);
    let mut discharged = Vec::new();
    let mut undischarged = Vec::new();
    for b in chosen_bundles {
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
            Paragraph { text, numbers }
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
                    self.text.contains(side.statement.as_str()) || self.text.contains(&side.quote)
                }
            };
            if !found {
                out.push(match &side.value {
                    Some(v) => format!("value {} [{}]", v.raw, side.statement),
                    None => format!("claim [{}]", side.statement),
                });
            }
        }
        let words = format!(" {} ", normalized(&self.text));
        for q in b.separator.iter().flat_map(|s| &s.stated) {
            if !words.contains(&format!(" {} ", normalized(q))) {
                out.push(format!("qualifier \"{q}\""));
            }
        }
        out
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
        // The scanner does not see bare counts, so those fall back to the exact literal.
        dim == units::Dim::default()
            && v.unit == "1"
            && crate::extract::contains_bounded_literal(&self.text, &v.raw)
    }
}

/// Second-pass instruction for the writer: only what is still missing.
pub fn revision_request(report: &DischargeReport) -> String {
    let mut out = String::new();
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
