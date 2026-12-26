//! Reproducible, local resolution proposals. Only a human may resolve by
//! judgment alone. Machine outcomes must be independently reproducible.
use crate::{causal, model::*, score, state, units};
use std::collections::{BTreeMap, BTreeSet};

pub fn known_clusters(s: &State) -> Vec<String> {
    causal::canonical_sources(s)
        .into_values()
        .map(|x| x.0)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

struct EvidenceWindow<'a> {
    state: &'a State,
    roots: &'a BTreeMap<SourceId, SourceId>,
    excluded: BTreeSet<String>,
    after: Ts,
    until: Option<Ts>,
}

impl EvidenceWindow<'_> {
    fn fresh(&self, t: Ts) -> bool {
        t > self.after && self.until.is_none_or(|end| t <= end)
    }

    fn independent(&self, id: &StatementId, changed: Option<Ts>) -> BTreeSet<String> {
        let s = self.state;
        let Some(st) = s.statements.get(id) else {
            return BTreeSet::new();
        };
        if state::inactive(s, id) || state::latest_check(s, id) == Some(CheckOutcome::NotEntailed) {
            return BTreeSet::new();
        }
        st.evidence
            .iter()
            .filter(|e| {
                e.stance == Stance::Supports
                    && !e.quote.trim().is_empty()
                    && e.span.start < e.span.end
            })
            .filter_map(|e| {
                let root = self.roots.get(&e.source)?;
                let at = s
                    .evidence_recorded_at
                    .get(&(id.clone(), e.source.clone()))
                    .copied()
                    .or_else(|| s.statement_recorded_at.get(id).copied());
                let latest = at.into_iter().chain(changed).max()?;
                if !self.fresh(latest) || self.excluded.contains(root.as_str()) {
                    return None;
                }
                Some(root.to_string())
            })
            .collect()
    }
}

fn matches_entity(s: &State, id: &EntityId, name: &str) -> bool {
    let token = name.trim();
    if token == id.as_str() {
        return true;
    }
    // A homonym needs an explicit entity id.
    let token = token.to_lowercase();
    let mut matches = s
        .entities
        .values()
        .filter(|e| e.name.trim().to_lowercase() == token);
    matches.next().is_some_and(|e| &e.id == id) && matches.next().is_none()
}

fn normalize(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn link_matches(s: &State, l: &Link, spec: &str) -> bool {
    if spec == l.id.as_str() {
        return true;
    }
    let spec = spec.replace("->", "|").replace('→', "|");
    let terms: Vec<_> = spec.split('|').map(str::trim).collect();
    let (a, b) = match terms.as_slice() {
        [a, b] => (*a, *b),
        [a, family, b]
            if normalize(family) == normalize(&format!("{:?}", l.family))
                || normalize(family) == normalize(&l.label) =>
        {
            (*a, *b)
        }
        _ => return false,
    };
    matches_entity(s, &l.src, a) && matches_entity(s, &l.dst, b)
}

/// Numeric spec: subject | [optional metric |] [lo,hi] unit.
/// A statement id, entity id, or unambiguous name can be the subject.
fn range_parts(spec: &str) -> Option<(&str, Option<&str>, units::Interval, units::Unit)> {
    let (who, range) = spec.rsplit_once('|').or_else(|| {
        spec.split_once(" [")
            .map(|(a, _)| (a, &spec[a.len() + 1..]))
    })?;
    let (subject, metric) = match who.split_once('|') {
        Some((s, m)) => (s.trim(), Some(m.trim())),
        None => (who.trim(), None),
    };
    let range = range.trim();
    let normalized = if let Some((lo, rest)) = range.split_once("..") {
        let (hi, unit) = rest
            .trim()
            .split_once(char::is_whitespace)
            .unwrap_or((rest, ""));
        format!("[{lo},{hi}] {unit}")
    } else {
        range.to_string()
    };
    let CellValue::Measure { lo, hi, unit } = units::parse_measure(&normalized).ok()? else {
        return None;
    };
    Some((
        subject,
        metric,
        units::Interval::new(lo, hi).ok()?,
        units::parse_unit(unit.as_deref().unwrap_or("")).ok()?,
    ))
}

fn evaluate(w: &EvidenceWindow<'_>, expect: &Expect) -> Option<Resolve> {
    let s = w.state;
    let spec = expect.spec.trim();
    let mut positive = BTreeSet::new();
    let mut negative = BTreeSet::new();
    match expect.target_kind {
        ExpectKind::Human => return None,
        ExpectKind::LinkAppears => {
            for l in s.links.values().filter(|l| link_matches(s, l, spec)) {
                positive
                    .extend(w.independent(&l.statement, s.link_recorded_at.get(&l.id).copied()));
            }
        }
        ExpectKind::NumericRange => {
            let (subject, metric, range, target) = range_parts(spec)?;
            for st in s.statements.values() {
                let metric_key = st
                    .qualifiers
                    .get("metric")
                    .or_else(|| st.qualifiers.get("attribute"));
                let relevant = s
                    .links
                    .values()
                    .filter(|l| l.statement == st.id && matches_entity(s, &l.src, subject))
                    .any(|l| {
                        metric.is_none_or(|m| {
                            normalize(m)
                                == normalize(metric_key.map_or(l.label.as_str(), String::as_str))
                        })
                    });
                if !relevant
                    && !((st.id.as_str() == subject
                        || s.mentions
                            .iter()
                            .any(|(id, e)| id == &st.id && matches_entity(s, e, subject)))
                        && metric.is_none_or(|m| {
                            metric_key.is_some_and(|v| normalize(v) == normalize(m))
                        }))
                {
                    continue;
                }
                let proof = w.independent(&st.id, None);
                if proof.is_empty() {
                    continue;
                }
                for obs in units::observations(st) {
                    let Ok(unit) = units::parse_unit(&obs.unit) else {
                        continue;
                    };
                    let Ok(v) = units::convert(
                        units::Interval {
                            lo: obs.value,
                            hi: obs.value,
                        },
                        &unit,
                        &target,
                    ) else {
                        continue;
                    };
                    let dest = if range.lo <= v.lo && v.hi <= range.hi {
                        &mut positive
                    } else {
                        &mut negative
                    };
                    dest.extend(proof.iter().cloned());
                }
            }
        }
        ExpectKind::RankFirst => {
            let (q, option) = spec
                .split_once('|')
                .map_or((None, spec), |(q, o)| (Some(q.trim()), o.trim()));
            let oid = ItemId(option.into());
            let item = s.items.get(&oid)?;
            if q.is_some_and(|id| id != item.inquiry.as_str()) {
                return None;
            }
            let rank = score::rank(s, &item.inquiry, &[])
                .into_iter()
                .find(|r| r.option == oid)?;
            if !rank.disqualified_by.is_empty()
                || rank.worst_rank != 1
                || !rank.unknown_criteria.is_empty()
            {
                return None;
            }
            for cell in s.cells.values().filter(|c| c.option == oid) {
                if let Some(st) = &cell.statement {
                    let changed = s
                        .cell_recorded_at
                        .get(&(oid.clone(), cell.criterion.clone()))
                        .copied();
                    positive.extend(w.independent(st, changed));
                }
            }
            for st in &item.statements {
                positive.extend(w.independent(st, None));
            }
        }
        ExpectKind::StandingBecomes => {
            let (id, expected) = spec
                .split_once('|')
                .or_else(|| spec.split_once(char::is_whitespace))?;
            let id = StatementId(id.trim().into());
            let actual = state::derive(s).get(&id)?.standing;
            if !expected.trim().eq_ignore_ascii_case(&format!("{actual:?}")) {
                return None;
            }
            let changed = s
                .checks
                .get(&id)
                .and_then(|v| v.last())
                .map(|(_, at, _)| *at);
            positive.extend(w.independent(&id, changed));
        }
    }
    // Contradictory measurements remain open for inspection.
    if positive.is_empty() == negative.is_empty() {
        return None;
    }
    let outcome = !positive.is_empty();
    Some(Resolve {
        expect: expect.id.clone(),
        outcome,
        evidence_clusters: positive.into_iter().chain(negative).collect(),
        note: format!("observed {}", expect.spec),
    })
}

/// Return proposals only. This function never writes or calls a model.
pub fn auto_resolve(s: &State) -> Vec<Resolve> {
    let roots = causal::canonical_sources(s);
    let mut labels = BTreeMap::<String, BTreeSet<String>>::new();
    for (id, root) in &roots {
        if let Some(src) = s.sources.get(id) {
            labels
                .entry(causal::source_label(src).to_lowercase())
                .or_default()
                .insert(root.to_string());
        }
    }
    s.expects
        .values()
        .filter(|(_, _, x)| !s.resolutions.contains_key(&x.id))
        .filter_map(|(at, _, x)| {
            // Re-root historical ids after later SameCluster links and copies.
            let mut excluded = BTreeSet::new();
            for id in &x.source_clusters {
                let src = SourceId(id.clone());
                excluded.insert(roots.get(&src).unwrap_or(&src).to_string());
                if let Some(group) = labels.get(&id.to_lowercase()) {
                    excluded.extend(group.iter().cloned());
                }
            }
            let window = EvidenceWindow {
                state: s,
                roots: &roots,
                excluded,
                after: *at,
                until: x.horizon.as_ref().and_then(PartialDate::to_end_ts),
            };
            evaluate(&window, x)
        })
        .collect()
}

/// Structural validation safe for historical replay: NEVER re-runs today's
/// automated matcher so future rule/unit upgrades cannot break old ledgers (L3).
pub(crate) fn validate_resolution_replay(
    s: &State,
    at: Ts,
    _actor: &Actor,
    r: &Resolve,
) -> Result<(), String> {
    let (registered, _, _) = s.expects.get(&r.expect).ok_or("unknown expectation")?;
    if at < *registered || s.resolutions.contains_key(&r.expect) {
        return Err("invalid resolution time or already resolved".into());
    }
    Ok(())
}

/// Write-time validation enforced on new batches under the ledger writer lock.
pub(crate) fn validate_resolution_write(
    s: &State,
    at: Ts,
    actor: &Actor,
    r: &Resolve,
) -> Result<(), String> {
    validate_resolution_replay(s, at, actor, r)?;
    if matches!(actor, Actor::Human) {
        return Ok(());
    }
    if !matches_candidate(s, r) {
        return Err("independent evidence required for automated resolution".into());
    }
    Ok(())
}

pub(crate) fn matches_candidate(s: &State, r: &Resolve) -> bool {
    auto_resolve(s).into_iter().any(|v| {
        v.expect == r.expect
            && v.outcome == r.outcome
            && v.evidence_clusters
                .iter()
                .any(|id| r.evidence_clusters.contains(id))
            && r.evidence_clusters.iter().all(|id| {
                v.evidence_clusters.contains(id)
                    || s.expects
                        .get(&r.expect)
                        .is_some_and(|(_, _, e)| e.source_clusters.contains(id))
            })
    })
}
