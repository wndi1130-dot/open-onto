//! A ledger of licensed predictions. Silence needs a search receipt;
//! commitments need a replayable primal point or a Farkas certificate.
use crate::{
    align,
    certify::{self, Phase, Row},
    conservation::{Analysis, Coverage},
    gates,
    model::*,
    near::{self, CheckabilityTarget},
    period,
    quantity::Slot,
    quotient::name_key,
    rat::{BoxQ, Checked, Rat, Stop},
    store::sha256_hex,
    worlds::{self, Threshold, Worlds},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "evidence", rename_all = "snake_case")]
pub enum Licence {
    Arithmetic(String),
    Quoted(StatementId),
    Precedent(Vec<StatementId>),
    Attribution(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Outcome {
    Met,
    Broken,
    Silent,
    Denied,
    NotExtracted,
    OutOfReach,
    NotRun,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SearchReceipt {
    pub searched_sources: usize,
    pub query_terms: Vec<String>,
    pub found_in_raw_text: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Expectation {
    pub id: String,
    pub licence: Licence,
    pub about: String,
    pub predicts: String,
    pub premises: Vec<String>,
    pub receipt: Option<SearchReceipt>,
    pub outcome: Outcome,
    pub detail: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Obligation {
    pub id: String,
    pub statement: StatementId,
    pub label: String,
    pub expression: Vec<(String, Rat)>,
    pub rhs: Rat,
    pub less_or_equal: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CommitmentCheck {
    pub expectation: Expectation,
    pub removed: Option<u32>,
    pub variables: Vec<String>,
    pub rows: Vec<Row>,
    pub certificate: Phase,
}

impl CommitmentCheck {
    pub fn verify(&self) -> bool {
        match &self.certificate {
            Phase::Point(p) => {
                self.expectation.outcome == Outcome::Met
                    && certify::verify_point(self.variables.len(), &self.rows, p)
            }
            Phase::Empty(d) => {
                self.expectation.outcome == Outcome::Broken
                    && certify::verify_dual(self.variables.len(), &self.rows, d)
            }
            Phase::Unknown(_) => false,
        }
    }
}

/// Variables absent from the bindings are free decision variables. Positive
/// and negative coefficients are both explicit; no implicit sign constraints.
pub fn check_commitments(
    obligations: &[Obligation],
    bindings: &BTreeMap<String, BoxQ>,
) -> Checked<CommitmentCheck> {
    let first = obligations.first().ok_or(Stop::Missing)?;
    let mut groups = BTreeSet::new();
    let mut names = BTreeSet::new();
    for o in obligations {
        if o.id.trim().is_empty()
            || !groups.insert(&o.id)
            || o.expression.is_empty()
            || !o.rhs.valid()
            || o.statement.as_str().is_empty()
        {
            return Err(Stop::Invalid);
        }
        for (label, c) in &o.expression {
            if label.trim().is_empty() || !c.valid() {
                return Err(Stop::Invalid);
            }
            names.insert(label.clone());
        }
    }
    if bindings.keys().any(|k| !names.contains(k)) {
        return Err(Stop::Missing);
    }
    let variables: Vec<_> = names.into_iter().collect();
    let pos = |label: &String| variables.binary_search(label).map_err(|_| Stop::Missing);
    let mut rows = Vec::new();
    for (g, o) in obligations.iter().enumerate() {
        let sign = if o.less_or_equal {
            Rat::ONE
        } else {
            Rat::NEG_ONE
        };
        let mut terms = BTreeMap::new();
        for (name, coefficient) in &o.expression {
            let c = terms.entry(pos(name)?).or_insert(Rat::ZERO);
            *c = c.add(coefficient.mul(sign)?)?;
        }
        rows.push(Row::new(
            terms.into_iter().filter(|(_, c)| c.n != 0).collect(),
            o.rhs.mul(sign)?,
            g,
        ));
    }
    for (i, (label, value)) in bindings.iter().enumerate() {
        rows.extend(Row::bounds(pos(label)?, *value, obligations.len() + i)?);
    }
    let n = variables.len();
    let certificate = certify::solve_support(n, &rows);
    let (outcome, detail) = match &certificate {
        Phase::Point(p) if certify::verify_point(n, &rows, p) => {
            (Outcome::Met, "Jointly feasible; verified point.".into())
        }
        Phase::Empty(d) if certify::verify_dual(n, &rows, d) => (
            Outcome::Broken,
            format!(
                "No common feasible point. Verified dual margin {}.",
                d.margin
            ),
        ),
        Phase::Unknown(reason) => (Outcome::NotRun, format!("Solver stopped ({reason:?}).")),
        _ => return Err(Stop::Invalid),
    };
    let expectation = Expectation {
        id: sha256_hex(format!("{obligations:?} {bindings:?}").as_bytes()),
        licence: Licence::Quoted(first.statement.clone()),
        about: first.label.clone(),
        predicts: "All quoted bounds admit one common point.".into(),
        premises: obligations
            .iter()
            .map(|o| format!("{} [{}]", o.id, o.statement))
            .collect(),
        outcome,
        receipt: None,
        detail,
    };
    Ok(CommitmentCheck {
        expectation,
        removed: None,
        variables,
        rows,
        certificate,
    })
}

/// Bind a named measured input to a suspect index. Never substitute a stale
/// value for a removed observation with no implied range.
pub fn commitments_in_worlds(
    obligations: &[Obligation],
    worlds: &Worlds,
    bindings: &BTreeMap<String, usize>,
) -> Checked<Vec<CommitmentCheck>> {
    let mut out = Vec::new();
    for w in worlds.worlds.iter().filter(|w| w.excluded_by.is_none()) {
        let values: Option<BTreeMap<_, _>> = bindings
            .iter()
            .map(|(name, &j)| Some((name.clone(), worlds.prediction(w, j)?)))
            .collect();
        let mut check = if let Some(values) = values {
            check_commitments(obligations, &values)?
        } else {
            let mut missing = check_commitments(obligations, &BTreeMap::new())?;
            missing.certificate = Phase::Unknown(Stop::Missing);
            missing.expectation.outcome = Outcome::OutOfReach;
            missing.expectation.detail = "A required value is unbounded in this repair.".into();
            missing
        };
        check.removed = Some(w.removed);
        check.expectation.id.push_str(&format!("_{}", w.removed));
        out.push(check);
    }
    Ok(out)
}

fn valid_pair(before: &[BoxQ], after: &[BoxQ]) -> Checked<()> {
    if before.is_empty()
        || before.len() != after.len()
        || !before.iter().chain(after).all(|v| v.valid())
    {
        return Err(Stop::Invalid);
    }
    Ok(())
}

pub fn shapley_sum_deltas(before: &[BoxQ], after: &[BoxQ]) -> Checked<Vec<BoxQ>> {
    valid_pair(before, after)?;
    before.iter().zip(after).map(|(&a, &b)| b.sub(a)).collect()
}

/// Group permutations by the set of factors preceding i. Each set S
/// occurs |S|! (k-|S|-1)! times. The marginal multiplier is multi-affine
/// in the other endpoints; its exact extrema occur at box vertices. This
/// keeps repeated uses of the same uncertain factor coupled.
pub fn shapley_product_deltas(before: &[BoxQ], after: &[BoxQ]) -> Checked<Vec<BoxQ>> {
    valid_pair(before, after)?;
    let k = before.len();
    if k > 5 {
        return Err(Stop::Limit);
    }
    let fact = [1, 1, 2, 6, 24, 120];
    let mut result = Vec::with_capacity(k);
    for i in 0..k {
        let others: Vec<_> = (0..k).filter(|&j| j != i).collect();
        let endpoints: Vec<_> = others.iter().flat_map(|&j| [before[j], after[j]]).collect();
        let mut points: Vec<_> = endpoints.iter().map(|q| q.lo).collect();
        let varying: Vec<_> = endpoints
            .iter()
            .enumerate()
            .filter_map(|(j, q)| (q.lo != q.hi).then_some(j))
            .collect();
        let mut range: Option<BoxQ> = None;
        for vertex in 0..1usize << varying.len() {
            for (bit, &j) in varying.iter().enumerate() {
                points[j] = if vertex & (1 << bit) == 0 {
                    endpoints[j].lo
                } else {
                    endpoints[j].hi
                };
            }
            let mut total = Rat::ZERO;
            for subset in 0..1usize << others.len() {
                let size = subset.count_ones() as usize;
                let mut product = Rat::new(fact[size] * fact[k - size - 1], fact[k])?;
                for j in 0..others.len() {
                    product = product.mul(points[2 * j + ((subset >> j) & 1)])?;
                }
                total = total.add(product)?;
            }
            range = Some(match range {
                None => BoxQ::point(total),
                Some(r) => BoxQ::new(r.lo.min(total)?, r.hi.max(total)?)?,
            });
        }
        result.push(after[i].sub(before[i])?.mul(range.ok_or(Stop::Missing)?)?);
    }
    Ok(result)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AttributionFork {
    pub factor: usize,
    pub stronger_factor: Option<usize>,
    pub opposite_sign: bool,
    pub assumption_cost: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AttributionAudit {
    pub expectation: Expectation,
    pub deltas: Vec<BoxQ>,
    pub delta_total: BoxQ,
    pub fork: Option<AttributionFork>,
}

fn magnitude(q: BoxQ) -> Checked<BoxQ> {
    let (lo, hi) = (q.lo.abs()?, q.hi.abs()?);
    BoxQ::new(
        if q.sign() == 0 {
            Rat::ZERO
        } else {
            lo.min(hi)?
        },
        lo.max(hi)?,
    )
}

/// Audit a statement of dominance. Overlap is inconclusive, and a factor
/// attribution is always conditional on the stated factorization.
pub fn audit_attribution(
    claim: &str,
    factor: usize,
    deltas: &[BoxQ],
    delta_total: BoxQ,
) -> Checked<AttributionAudit> {
    if !delta_total.valid() || !deltas.iter().all(|v| v.valid()) {
        return Err(Stop::Invalid);
    }
    let chosen = *deltas.get(factor).ok_or(Stop::Missing)?;
    let own = magnitude(chosen)?;
    let opposite_sign = chosen.sign() * delta_total.sign() < 0;
    let mut dominant = chosen.sign() * delta_total.sign() > 0;
    let mut stronger_factor = None;
    for (i, &v) in deltas.iter().enumerate().filter(|(i, _)| *i != factor) {
        let other = magnitude(v)?;
        if own.hi.cmp_checked(other.lo)?.is_lt() {
            stronger_factor = Some(i);
            break;
        }
        dominant &= own.lo.cmp_checked(other.hi)?.is_gt();
    }
    let fork = (opposite_sign || stronger_factor.is_some()).then_some(AttributionFork {
        factor,
        stronger_factor,
        opposite_sign,
        assumption_cost: 1,
    });
    let (outcome, detail) = if fork.is_some() {
        (
            Outcome::Broken,
            "The stated contribution is dominated or points against the total.",
        )
    } else if dominant {
        (
            Outcome::Met,
            "The stated factor dominates the other contributions and agrees with the total.",
        )
    } else {
        (
            Outcome::OutOfReach,
            "The intervals do not establish the claimed ordering.",
        )
    };
    let expectation = Expectation {
        id: sha256_hex(format!("{claim} {factor} {deltas:?} {delta_total}").as_bytes()),
        licence: Licence::Attribution(claim.into()),
        about: claim.into(),
        predicts: format!("Factor {factor} drove the change."),
        premises: vec!["The quoted factorization and the comparison periods apply.".into()],
        receipt: None,
        outcome,
        detail: detail.into(),
    };
    Ok(AttributionAudit {
        expectation,
        deltas: deltas.to_vec(),
        delta_total,
        fork,
    })
}

struct Sentence<'a> {
    body: &'a str,
    key: String,
}

pub(crate) struct SearchIndex<'a> {
    texts: &'a BTreeMap<SourceId, String>,
    documents: BTreeMap<SourceId, Vec<Sentence<'a>>>,
}

impl<'a> SearchIndex<'a> {
    pub fn new(texts: &'a BTreeMap<SourceId, String>) -> Self {
        Self {
            texts,
            documents: BTreeMap::new(),
        }
    }

    /// Only sources with a placed reading for this entity and the latest
    /// period enter the search. A missing file is never negative evidence.
    pub fn check(
        &mut self,
        s: &State,
        a: &Analysis<'_>,
        gap: &gates::StoppedReporting,
        dates: &BTreeSet<period::Period>,
        docs: &BTreeSet<&SourceId>,
    ) -> Expectation {
        let name = crate::causal::name(s, &gap.entity);
        let subject = name_key(name);
        let metric = &gap.metric;
        let ids = a
            .index
            .slots
            .iter()
            .filter(|(k, _)| {
                k.entity == gap.entity
                    && k.metric == *metric
                    && period::parse_key(&k.period).is_some_and(|p| dates.contains(&p.period))
            })
            .flat_map(|(_, rows)| rows.iter().map(|r| r.m.statement.clone()))
            .collect::<BTreeSet<_>>();
        // M3: Include surface metric spellings from prior placed measurements alongside quotient key.
        let mut target_keys = BTreeSet::from([format!(" {metric} ")]);
        let mut terms_seen = BTreeSet::from([name.to_owned()]);
        for w in metric.split_whitespace() {
            terms_seen.insert(w.to_owned());
        }
        for (k, rows) in &a.index.slots {
            if k.entity == gap.entity
                && k.metric == *metric
                && period::parse_key(&k.period).is_some_and(|p| dates.contains(&p.period))
            {
                for r in rows {
                    let surf = name_key(&r.m.metric);
                    if !surf.is_empty() {
                        target_keys.insert(format!(" {surf} "));
                        for w in surf.split_whitespace() {
                            terms_seen.insert(w.to_owned());
                        }
                    }
                }
            }
        }
        let mut receipt = SearchReceipt {
            searched_sources: 0,
            query_terms: terms_seen.into_iter().collect(),
            found_in_raw_text: false,
        };
        let mut numbered = false;
        let mut denied = false;
        let named = format!(" {subject} ");
        for &id in docs {
            let Some(body) = self.texts.get(id).filter(|b| !b.trim().is_empty()) else {
                continue;
            };
            receipt.searched_sources += 1;
            let sentences = self.documents.entry(id.clone()).or_insert_with(|| {
                crate::text::sentences(body)
                    .into_iter()
                    .filter_map(|span| {
                        let raw = body.get(span.start as usize..span.end as usize)?;
                        Some(Sentence {
                            body: raw,
                            key: format!(" {} ", name_key(raw)),
                        })
                    })
                    .collect()
            });
            for sent in sentences.iter() {
                let matched_targets: Vec<&String> = target_keys
                    .iter()
                    .filter(|t| sent.key.contains(t.as_str()))
                    .collect();
                if matched_targets.is_empty() {
                    continue;
                }
                let periods = period::tokens(sent.body);
                if !periods.is_empty()
                    && !periods.iter().any(|p| p.period.key() == gap.latest_period)
                {
                    // M3: Comparative sentences like "Cargo reached 62 kg, up from 51 kg in 2023"
                    // have MORE numeric tokens than other-period tokens; mark OutOfReach instead of Silent.
                    let mut stripped = sent.body.to_owned();
                    for d in periods.iter().rev() {
                        stripped.replace_range(d.span.clone(), " ");
                    }
                    let extra_nums = stripped
                        .split(|c: char| !c.is_alphanumeric() && c != '.' && c != ',')
                        .filter(|w| w.chars().any(char::is_numeric))
                        .count();
                    if extra_nums > periods.len() {
                        receipt.found_in_raw_text = true;
                    }
                    continue;
                }
                // An unlabeled row can inherit its document owner. A row
                // explicitly naming another known entity cannot.
                if !sent.key.contains(&named)
                    && s.entities.values().any(|other| {
                        let label = name_key(&other.name);
                        !label.is_empty()
                            && label != subject
                            && a.index.quotient.entity(&other.id) != &gap.entity
                            && sent.key.contains(&format!(" {label} "))
                    })
                {
                    continue;
                }
                receipt.found_in_raw_text = true;
                let mut raw = sent.body.to_owned();
                for d in periods.iter().rev() {
                    raw.replace_range(d.span.clone(), " ");
                }
                let key = format!(" {} ", name_key(&raw));
                for target in matched_targets {
                    for (at, _) in key.match_indices(target.as_str()) {
                        let context = key[..at]
                            .split_whitespace()
                            .rev()
                            .take(5)
                            .collect::<Vec<_>>();
                        let words = context
                            .into_iter()
                            .rev()
                            .chain(key[at + target.len()..].split_whitespace().take(5))
                            .collect::<Vec<_>>()
                            .join(" ");
                        let window = format!(" {words} ");
                        let denial = [
                            " none ",
                            " discontinued ",
                            " not reported ",
                            " no longer ",
                            " n a ",
                            " n/a ",
                        ]
                        .iter()
                        .any(|cue| window.contains(cue));
                        denied |= denial;
                        numbered |= !denial
                            && words
                                .split_whitespace()
                                .any(|w| w.chars().any(char::is_numeric));
                    }
                }
            }
        }
        let (outcome, detail) = if numbered {
            (
                Outcome::NotExtracted,
                "A current numeric mention is present in the raw source.",
            )
        } else if denied {
            (
                Outcome::Denied,
                "The source explicitly reports an absence or discontinuation.",
            )
        } else if receipt.found_in_raw_text {
            (
                Outcome::OutOfReach,
                "The label is present without an attributable value or denial.",
            )
        } else if docs.is_empty() || receipt.searched_sources != docs.len() {
            (
                Outcome::OutOfReach,
                "Not all current source texts were available.",
            )
        } else {
            (
                Outcome::Silent,
                "No current mention in the searched sources.",
            )
        };
        Expectation {
            id: sha256_hex(format!("precedent {gap:?}").as_bytes()),
            licence: Licence::Precedent(ids.into_iter().collect()),
            about: format!("{name} / {metric}"),
            predicts: format!("Another report in {}.", gap.latest_period),
            premises: vec![format!(
                "Reported in {} previous periods, most recently {}.",
                dates.len(),
                gap.last_reported
            )],
            receipt: Some(receipt),
            outcome,
            detail: detail.into(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct SpeakerSkew {
    pub speaker: String,
    pub higher_count: usize,
    pub lower_count: usize,
    pub statistically_skewed: bool,
}

/// Compare 40 * sum(C(n,i), i <= min(h,l)) to 2^n exactly. The two-sided
/// tail is twice the smaller tail. Little-endian base 2^32 limbs avoid
/// overflow when a series runs beyond the rational kernel's i128 range.
pub fn statistically_skewed(higher: usize, lower: usize) -> bool {
    let Some(n) = higher.checked_add(lower) else {
        return false;
    };
    if n < 6 || higher == lower {
        return false;
    }
    fn multiply_divide(x: &mut Vec<u32>, m: usize, d: usize) {
        let mut carry = 0u128;
        for word in x.iter_mut() {
            let y = u128::from(*word) * m as u128 + carry;
            *word = y as u32;
            carry = y >> 32;
        }
        while carry > 0 {
            x.push(carry as u32);
            carry >>= 32;
        }
        for word in x.iter_mut().rev() {
            let y = (carry << 32) + u128::from(*word);
            *word = (y / d as u128) as u32;
            carry = y % d as u128;
        }
        while x.last() == Some(&0) {
            x.pop();
        }
    }
    let mut term = vec![40];
    let mut sum = vec![40];
    for k in 1..=higher.min(lower) {
        multiply_divide(&mut term, n - k + 1, k);
        sum.resize(sum.len().max(term.len()), 0);
        let mut carry = 0u64;
        for (i, w) in sum.iter_mut().enumerate() {
            let value = u64::from(*w) + u64::from(term.get(i).copied().unwrap_or_default()) + carry;
            *w = value as u32;
            carry = value >> 32;
        }
        if carry > 0 {
            sum.push(carry as u32);
        }
    }
    let limb = n / 32;
    if sum.len() != limb + 1 {
        return sum.len() < limb + 1;
    }
    let top = 1u32 << (n % 32);
    sum[limb] < top || sum[limb] == top && sum[..limb].iter().all(|&w| w == 0)
}

/// One direction per speaker per independent `(entity, metric, counterparty)` series.
/// Repeated years of the same series against the same counterparty are correlated and count once.
fn speaker_skew(s: &State, a: &Analysis<'_>) -> Vec<SpeakerSkew> {
    let canonical = crate::causal::canonical_sources(s);
    type SeriesKey = (EntityId, String, BTreeSet<String>);
    let mut counters =
        BTreeMap::<String, (SpeakerSkew, BTreeSet<SourceId>, BTreeSet<SeriesKey>)>::new();
    for slot in &a.slot_pressure {
        if slot.pressure.tension_items == 0 {
            continue;
        }
        let mut by_speaker =
            BTreeMap::<String, (String, BTreeSet<usize>, BTreeSet<SourceId>)>::new();
        let mut groups = Vec::new();
        let mut value_speakers = Vec::<BTreeSet<String>>::new();
        for (i, value) in slot.values.iter().enumerate() {
            let roots: BTreeSet<_> = value
                .documents
                .iter()
                .map(|id| canonical.get(id).unwrap_or(id))
                .collect();
            groups.push(roots);
            let mut spk_here = BTreeSet::new();
            for id in &value.statements {
                let Some(st) = s.statements.get(id) else {
                    continue;
                };
                let Some(name) = st.speaker.as_deref().filter(|v| !v.trim().is_empty()) else {
                    continue;
                };
                let key = name_key(name);
                if matches!(key.as_str(), "" | "unknown" | "none") {
                    continue;
                }
                spk_here.insert(key.clone());
                let (speaker, values, sources) = by_speaker.entry(key).or_default();
                *speaker = name.to_owned();
                values.insert(i);
                for ev in st.evidence.iter().filter(|e| e.stance == Stance::Supports) {
                    sources.insert(canonical.get(&ev.source).unwrap_or(&ev.source).clone());
                }
            }
            value_speakers.push(spk_here);
        }
        for (key, (speaker, values, mut sources)) in by_speaker {
            if sources.is_empty() || values.len() != 1 {
                continue;
            }
            let Some(&i) = values.first() else { continue };
            let mut directions = BTreeSet::new();
            let mut counterparties = BTreeSet::new();
            for (j, other) in slot.values.iter().enumerate() {
                let own = &slot.values[i];
                if i == j
                    || groups[j].is_empty()
                    || !groups[i].is_disjoint(&groups[j])
                    || own.header_only && other.header_only
                    || own.coarse.meet(other.coarse) != Ok(None)
                {
                    continue;
                }
                directions.insert(i > j);
                // Reusing either side of a comparison does not supply a
                // second independent sign observation.
                sources.extend(groups[j].iter().copied().cloned());
                counterparties.extend(value_speakers[j].iter().cloned());
            }
            if directions.len() != 1 {
                continue;
            }
            let (ent_id, metric_str) = slot.values[i]
                .measurements
                .first()
                .and_then(|mid| a.index.placed.get(mid))
                .map(|p| (p.home.entity.clone(), p.home.metric.clone()))
                .unwrap_or_else(|| {
                    (
                        EntityId(
                            slot.slot
                                .split(" (")
                                .next()
                                .unwrap_or(&slot.slot)
                                .to_owned(),
                        ),
                        String::new(),
                    )
                });
            let series_key = (ent_id, metric_str, counterparties);
            let (count, seen, seen_series) = counters.entry(key).or_default();
            if !seen.is_disjoint(&sources) || !seen_series.insert(series_key) {
                continue;
            }
            seen.extend(sources);
            count.speaker = speaker;
            if directions.contains(&true) {
                count.higher_count += 1;
            } else {
                count.lower_count += 1;
            }
        }
    }
    counters
        .into_values()
        .map(|(mut v, _, _)| {
            v.statistically_skewed = statistically_skewed(v.higher_count, v.lower_count);
            v
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ExpectReport {
    pub arithmetic_status: Coverage,
    pub checked: usize,
    pub ledger: Vec<Expectation>,
    pub structural_silences: Vec<Expectation>,
    pub commitments: Vec<CommitmentCheck>,
    pub attributions: Vec<AttributionAudit>,
    pub provenance_shifts: Vec<align::ProvenanceShift>,
    pub speaker_skew: Vec<SpeakerSkew>,
    pub ranked_targets: Vec<CheckabilityTarget>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ExpectSummary {
    pub arithmetic_status: Coverage,
    pub checked: usize,
    pub broken: usize,
    pub silent: usize,
    pub denied: usize,
    pub not_extracted: usize,
    pub out_of_reach: usize,
    pub not_run: usize,
    pub provenance_shifts: usize,
    pub skewed_speakers: usize,
}

impl ExpectReport {
    pub fn summary(&self) -> ExpectSummary {
        let count = |o| self.ledger.iter().filter(|e| e.outcome == o).count();
        ExpectSummary {
            arithmetic_status: self.arithmetic_status,
            checked: self.checked,
            // Arithmetic coverage and its individual witnesses describe the
            // same failures. Count each broken witness once.
            broken: self
                .ledger
                .iter()
                .filter(|e| e.outcome == Outcome::Broken && e.id != "arithmetic")
                .count(),
            silent: count(Outcome::Silent),
            denied: count(Outcome::Denied),
            not_extracted: count(Outcome::NotExtracted),
            out_of_reach: count(Outcome::OutOfReach),
            not_run: count(Outcome::NotRun),
            provenance_shifts: self.provenance_shifts.len(),
            skewed_speakers: self
                .speaker_skew
                .iter()
                .filter(|v| v.statistically_skewed)
                .count(),
        }
    }
}

fn exact(a: &Analysis<'_>, k: &Slot) -> Option<BoxQ> {
    let rows = a.index.slots.get(k)?;
    rows[1..]
        .iter()
        .try_fold(rows.first()?.exact?, |v, r| v.meet(r.exact?).ok().flatten())
}

fn arithmetic(a: &Analysis<'_>) -> Vec<Expectation> {
    let r = &a.balances;
    let mut ledger = vec![Expectation {
        id: "arithmetic".into(),
        licence: Licence::Arithmetic("bound balances".into()),
        about: "Arithmetic coverage".into(),
        predicts: "The tested equations admit the stated readings.".into(),
        premises: Vec::new(),
        receipt: None,
        outcome: if r.checked == 0 {
            Outcome::NotRun
        } else if r.findings.is_empty() {
            Outcome::Met
        } else {
            Outcome::Broken
        },
        detail: format!(
            "{} — {} checked, {} findings, {} stopped.",
            r.status.as_str(),
            r.checked,
            r.findings.len(),
            r.unknown
        ),
    }];
    for f in &r.findings {
        ledger.push(Expectation {
            id: sha256_hex(format!("{} {:?}", f.title, f.statements).as_bytes()),
            licence: Licence::Arithmetic(f.title.clone()),
            about: f.title.clone(),
            predicts: "The stated balance closes.".into(),
            premises: f.assumptions.clone(),
            receipt: None,
            outcome: Outcome::Broken,
            detail: f.arithmetic.clone(),
        });
    }
    ledger
}

// The quote-licensed binder has already checked entity, calendar,
// dimension, role, cohort and basis. Reuse those exact slots; never infer
// an obligation from a suggestive word or from numerical coincidence.
fn quoted(s: &State, a: &Analysis<'_>, worlds: &[Worlds]) -> Checked<Vec<CommitmentCheck>> {
    let mut families = BTreeMap::<Slot, Vec<_>>::new();
    for (p, keys) in &a.balances.trace.quoted {
        if p.kind == LawKind::AtMost {
            families
                .entry(Slot {
                    metric: String::new(),
                    ..keys[0].clone()
                })
                .or_default()
                .push((p, keys));
        }
    }
    let mut out = Vec::new();
    for laws in families.into_values() {
        let mut obligations = Vec::new();
        let mut inputs = BTreeMap::new();
        for (p, keys) in laws {
            let mut expression = vec![(keys[0].metric.clone(), Rat::NEG_ONE)];
            expression.extend(
                keys[1..]
                    .iter()
                    .zip(&p.operands)
                    .map(|(k, (sign, _))| (k.metric.clone(), Rat::from(i128::from(*sign)))),
            );
            for key in keys {
                inputs.insert(key.metric.clone(), key);
            }
            obligations.push(Obligation {
                id: format!("{}:{}", p.statement, obligations.len()),
                statement: p.statement.clone(),
                label: p.result.clone(),
                expression,
                rhs: Rat::ZERO,
                less_or_equal: true,
            });
        }
        let mut values = BTreeMap::new();
        let mut affected = BTreeMap::<usize, Vec<_>>::new();
        for (name, key) in inputs {
            let rows = &a.index.slots[key];
            let v = exact(a, key).ok_or(Stop::Missing)?;
            values.insert(name.clone(), v);
            let unit = a.index.quotient.effective_unit(rows[0].m);
            let expected_slot = format!("{} [{}]", crate::quantity::label(s, key), unit);
            for (component, world) in worlds.iter().enumerate() {
                for (j, suspect) in world.suspects.iter().enumerate() {
                    if let worlds::Suspect::Value {
                        slot, statements, ..
                    } = suspect
                        && slot == &expected_slot
                        && rows.iter().any(|r| statements.contains(&r.m.statement))
                    {
                        affected.entry(component).or_default().push((
                            name.clone(),
                            j,
                            crate::rat::unit_scale(unit)?,
                        ));
                    }
                }
            }
        }
        if affected.is_empty() {
            out.push(check_commitments(&obligations, &values)?);
            continue;
        }
        if affected.len() > 1 {
            // No cross-product of independent, possibly incomplete repair lists.
            let mut c = check_commitments(&obligations, &values)?;
            c.expectation.outcome = Outcome::OutOfReach;
            c.expectation.detail = "The inputs span independent repair components.".into();
            c.certificate = Phase::Unknown(Stop::Ambiguous);
            out.push(c);
            continue;
        }
        for (component, inputs) in affected {
            let component = &worlds[component];
            if component.viable() == 0 {
                let mut c = check_commitments(&obligations, &values)?;
                c.certificate = Phase::Unknown(Stop::Missing);
                c.expectation.outcome = Outcome::OutOfReach;
                c.expectation.detail = "No viable repair was available.".into();
                out.push(c);
            }
            for repair in component.worlds.iter().filter(|w| w.excluded_by.is_none()) {
                let mut projected = values.clone();
                let mut missing = false;
                for (name, j, scale) in &inputs {
                    if let Some(v) = component.prediction(repair, *j) {
                        projected.insert(name.clone(), v.scale(*scale)?);
                    } else {
                        missing = true;
                    }
                }
                let mut check = check_commitments(&obligations, &projected)?;
                check.removed = Some(repair.removed);
                check
                    .expectation
                    .id
                    .push_str(&format!("_{}", repair.removed));
                if missing {
                    check.certificate = Phase::Unknown(Stop::Missing);
                    check.expectation.outcome = Outcome::OutOfReach;
                    check.expectation.detail =
                        "A required amount is unbounded in this repair.".into();
                }
                out.push(check);
            }
        }
    }
    Ok(out)
}

fn stated_attribution(
    s: &State,
    a: &Analysis<'_>,
    law: &PrintedLaw,
    keys: &[Slot],
) -> Option<AttributionAudit> {
    if law.kind == LawKind::AtMost || law.operands.iter().any(|(sign, _)| *sign != 1) {
        return None;
    }
    let statement = s.statements.get(&law.statement)?;
    let mut claims = BTreeSet::new();
    let negated_before = |prefix: &str| {
        prefix
            .split_whitespace()
            .rev()
            .take(3)
            .any(|w| matches!(w, "not" | "never" | "hardly" | "barely" | "no" | "without"))
    };
    let joined_list = |s: &str| {
        s.split_whitespace()
            .next()
            .is_some_and(|w| matches!(w, "and" | "or" | "plus"))
    };
    for ev in statement
        .evidence
        .iter()
        .filter(|e| e.stance == Stance::Supports)
    {
        let quote = format!(" {} ", name_key(&ev.quote));
        for (i, (_, name)) in law.operands.iter().enumerate() {
            let name = name_key(name);
            let drove = format!(" {name} drove ");
            let driven = format!(" driven by {name} ");
            let match_drove = quote.match_indices(&drove).any(|(pos, _)| {
                let before = &quote[..pos];
                let prev_conj = before
                    .split_whitespace()
                    .next_back()
                    .is_some_and(|w| matches!(w, "and" | "or" | "plus"));
                !negated_before(before) && !prev_conj
            });
            let match_driven = quote.match_indices(&driven).any(|(pos, pat)| {
                let before = &quote[..pos];
                let after = &quote[pos + pat.len()..];
                !negated_before(before) && !joined_list(after)
            });
            if match_drove || match_driven {
                claims.insert(i);
            }
        }
    }
    if claims.len() != 1 {
        return None;
    }
    let base = &keys[0];
    let now = period::parse_key(&base.period)?.period;
    let clock = gates::cadence(now)?;
    let prev = a
        .index
        .of_entity(&base.entity)
        .filter_map(|(k, _)| {
            if k.metric != base.metric
                || *k
                    != (Slot {
                        period: k.period.clone(),
                        ..base.clone()
                    })
            {
                return None;
            }
            let p = period::parse_key(&k.period)?.period;
            (p < now && gates::cadence(p) == Some(clock)).then_some((p, k.period.clone()))
        })
        .max()?
        .1;
    let at = |date: &str| {
        keys.iter()
            .map(|k| {
                exact(
                    a,
                    &Slot {
                        period: date.to_owned(),
                        ..k.clone()
                    },
                )
            })
            .collect::<Option<Vec<_>>>()
    };
    let before = at(&prev)?;
    let after = at(&base.period)?;
    let product = law.kind == LawKind::Product;
    for observation in [&before, &after] {
        let v = observation[1..]
            .iter()
            .copied()
            .try_fold(
                if product {
                    BoxQ::point(Rat::ONE)
                } else {
                    BoxQ::ZERO
                },
                |v, x| if product { v.mul(x) } else { v.add(x) },
            )
            .ok()?;
        v.meet(observation[0]).ok()??;
    }
    let deltas = if product {
        shapley_product_deltas(&before[1..], &after[1..])
    } else {
        shapley_sum_deltas(&before[1..], &after[1..])
    }
    .ok()?;
    audit_attribution(
        law.statement.as_str(),
        *claims.first()?,
        &deltas,
        after[0].sub(before[0]).ok()?,
    )
    .ok()
}

pub(crate) fn from_analysis(
    s: &State,
    a: &Analysis<'_>,
    worlds: &[Worlds],
    near: &near::NearReport,
    structural_silences: Vec<Expectation>,
) -> Result<ExpectReport, String> {
    let commitments =
        quoted(s, a, worlds).map_err(|e| format!("commitment audit failed ({e:?})"))?;
    let attributions: Vec<_> = a
        .balances
        .trace
        .quoted
        .iter()
        .filter_map(|(p, keys)| stated_attribution(s, a, p, keys))
        .collect();
    let mut ledger = arithmetic(a);
    ledger.extend(structural_silences.iter().cloned());
    ledger.extend(commitments.iter().map(|c| c.expectation.clone()));
    ledger.extend(attributions.iter().map(|c| c.expectation.clone()));
    Ok(ExpectReport {
        arithmetic_status: a.balances.status,
        checked: a.balances.checked,
        ledger,
        structural_silences,
        commitments,
        attributions,
        provenance_shifts: align::shifts(&a.index, None),
        speaker_skew: speaker_skew(s, a),
        ranked_targets: near.ranked_targets.clone(),
    })
}

pub fn compute(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
    thresholds: &[Threshold],
) -> Result<ExpectReport, String> {
    let a = gates::analysis(s, scope, texts)?;
    let worlds = worlds::from_analysis(s, &a, thresholds)?;
    let (_, gaps) = gates::with_precedents(s, scope, &a, texts);
    let near = near::from_analysis(s, scope, &a, thresholds);
    from_analysis(s, &a, &worlds, &near, gaps)
}
