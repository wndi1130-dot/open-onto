//! Account for uncheckable laws at the same binding sites as the solver.
//! A pair sharing a dimension is a candidate, never an equation or an alias.
use crate::{
    conservation::Analysis,
    horizon::within,
    model::*,
    quantity::{Bridge, Place, Slot},
    store::sha256_hex,
    units::Dim,
    worlds::Threshold,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct FunnelCounts {
    pub emitted: usize,
    pub stored: usize,
    pub placed: usize,
    pub bound_laws: usize,
    pub checked: usize,
    pub findings: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum NearMissKind {
    MissingLeg {
        law: String,
        missing_leg: String,
        entity: EntityId,
        metric: String,
        period: String,
    },
    BasisSplit {
        law: String,
        entity: EntityId,
        metric: String,
        period: String,
        distinct_bases: Vec<String>,
    },
    MetricSplit {
        entity: EntityId,
        metric_a: String,
        metric_b: String,
        dim_key: String,
        period: String,
    },
    EntitySplit {
        name_a: String,
        name_b: String,
        entity_a: EntityId,
        entity_b: EntityId,
        shared_dim: String,
    },
    PeriodUngrounded {
        entity: EntityId,
        metric: String,
        raw_period: String,
        statement: StatementId,
    },
    AmbiguousLeg {
        law: String,
        leg: String,
        entity: EntityId,
        metric: String,
    },
}
use NearMissKind::*;

impl NearMissKind {
    fn key(&self) -> &'static str {
        match self {
            MissingLeg { .. } => "missing_leg",
            BasisSplit { .. } => "basis_split",
            MetricSplit { .. } => "metric_split",
            EntitySplit { .. } => "entity_split",
            PeriodUngrounded { .. } => "period_ungrounded",
            AmbiguousLeg { .. } => "ambiguous_leg",
        }
    }

    fn hint(&self, s: &State) -> String {
        let name = |e: &EntityId| crate::causal::name(s, e).to_owned();
        match self {
            MissingLeg {
                entity,
                metric,
                missing_leg,
                period,
                ..
            } => format!(
                "Find {missing_leg} for {} / {metric} ({period}).",
                name(entity)
            ),
            BasisSplit {
                entity,
                metric,
                period,
                ..
            } => format!(
                "Do the notes for {} / {metric} ({period}) change the scope?",
                name(entity)
            ),
            AmbiguousLeg {
                entity,
                metric,
                leg,
                ..
            } => format!("Disambiguate {leg} for {} / {metric}.", name(entity)),
            PeriodUngrounded { entity, metric, .. } => {
                format!("Locate the stated period of {} / {metric}.", name(entity))
            }
            MetricSplit {
                entity,
                metric_a,
                metric_b,
                ..
            } => format!(
                "Does {} use {metric_a} and {metric_b} for the same measure?",
                name(entity)
            ),
            EntitySplit { name_a, name_b, .. } => {
                format!("Check registry evidence for {name_a} and {name_b}.")
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CheckabilityTarget {
    pub target_id: String,
    pub kind: NearMissKind,
    pub laws_unlocked: usize,
    pub decision_relevant: bool,
    pub prompt_hint: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct NearReport {
    pub funnel: FunnelCounts,
    pub blocker_counts: BTreeMap<String, usize>,
    pub items: Vec<NearMissKind>,
    pub ranked_targets: Vec<CheckabilityTarget>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct NearSummary {
    pub funnel: FunnelCounts,
    pub blocker_counts: BTreeMap<String, usize>,
    pub top_target: Option<CheckabilityTarget>,
}

impl NearReport {
    pub fn summary(&self) -> NearSummary {
        NearSummary {
            funnel: self.funnel.clone(),
            blocker_counts: self.blocker_counts.clone(),
            top_target: self
                .ranked_targets
                .iter()
                .find(|t| t.decision_relevant)
                .cloned(),
        }
    }
}

/// A single resolution may close multiple distinct printed equations.
/// Retain the full key (including basis, cohort, deductions and dimension)
/// until after counting. The display labels alone are not join keys.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Gap {
    kind: NearMissKind,
    need: Slot,
    affected: Vec<String>,
    law_id: String,
    one_short: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Trace {
    pub bound_laws: usize,
    pub quoted: Vec<(PrintedLaw, Vec<Slot>)>,
    gaps: Vec<Gap>,
}

impl Trace {
    pub fn printed(
        &mut self,
        base: &Slot,
        law: &PrintedLaw,
        names: &[String],
        at: usize,
        ambiguous: bool,
        one_short: bool,
    ) {
        let id = format!("{} {:?} {:?}", law.statement, law.kind, law.operands);
        let label = format!("Printed balance for {}", law.result);
        let kind = if ambiguous {
            AmbiguousLeg {
                law: label,
                leg: names[at].clone(),
                entity: base.entity.clone(),
                metric: names[0].clone(),
            }
        } else {
            MissingLeg {
                law: label,
                missing_leg: names[at].clone(),
                entity: base.entity.clone(),
                metric: names[0].clone(),
                period: base.period.clone(),
            }
        };
        self.gaps.push(Gap {
            kind,
            need: Slot {
                metric: names[at].clone(),
                ..base.clone()
            },
            affected: names.to_vec(),
            law_id: format!("{id}:{}", law.result),
            one_short,
        });
    }

    pub fn ambiguous(&mut self, key: &Slot, leg: &str, one_short: bool) {
        self.gaps.push(Gap {
            kind: AmbiguousLeg {
                law: format!("Closing {} ({})", key.metric, key.period),
                leg: leg.into(),
                entity: key.entity.clone(),
                metric: key.metric.clone(),
            },
            need: Slot {
                metric: format!("{} {leg}", key.metric),
                ..key.clone()
            },
            affected: vec![key.metric.clone(), format!("closing {}", key.metric)],
            law_id: format!("closing {key:?}"),
            one_short,
        });
    }

    pub fn bridge(&mut self, b: &Bridge, bases: Option<Vec<String>>) {
        let law = format!("Closing {} ({})", b.metric, b.window);
        let key = Slot {
            period: b.window.clone(),
            ..b.series.clone()
        };
        let mut affected: Vec<_> = b.slots.values().map(|k| k.metric.clone()).collect();
        affected.extend([b.metric.clone(), format!("closing {}", b.metric)]);
        let law_id = format!("closing {key:?}");
        if let Some(distinct_bases) = bases {
            self.gaps.push(Gap {
                kind: BasisSplit {
                    law,
                    entity: b.entity.clone(),
                    metric: b.metric.clone(),
                    period: b.window.clone(),
                    distinct_bases,
                },
                need: key,
                affected,
                law_id,
                one_short: true,
            });
            return;
        }
        let missing = b.missing();
        // A relaxed candidate with an unresolved basis split is not one
        // observation away. Its strict candidates are counted separately.
        let one_short = missing.len() == 1 && b.slots.values().all(|slot| slot.basis == key.basis);
        for &leg in &missing {
            let (kind, metric) = match leg {
                "close" => ("stock", format!("closing {}", b.metric)),
                "open" => ("stock", format!("opening {}", b.metric)),
                _ => ("flow", format!("{} {leg}", b.metric)),
            };
            let mut names = affected.clone();
            names.push(metric.clone());
            self.gaps.push(Gap {
                kind: MissingLeg {
                    law: law.clone(),
                    missing_leg: leg.into(),
                    entity: b.entity.clone(),
                    metric: b.metric.clone(),
                    period: b.window.clone(),
                },
                need: Slot {
                    metric,
                    kind,
                    ..key.clone()
                },
                affected: names,
                law_id: law_id.clone(),
                one_short,
            });
        }
    }
}

pub(crate) fn dimension_key(dim: &Dim) -> String {
    format!("{:?}/{:?}", dim.si, dim.custom)
}

fn splits(s: &State, a: &Analysis<'_>, items: &mut BTreeSet<NearMissKind>) {
    // M7: Pair labels without inflating M(M-1)/2 pairs on a clean single document.
    // Emit MetricSplit only when at least one side touches an open gap OR the two labels come
    // from disjoint source documents (cross-document terminology split).
    let gap_metrics: BTreeSet<(&EntityId, &str)> = a
        .balances
        .trace
        .gaps
        .iter()
        .map(|g| (&g.need.entity, g.need.metric.as_str()))
        .collect();
    let mut groups = BTreeMap::<_, BTreeMap<&EntityId, BTreeMap<&str, BTreeSet<&SourceId>>>>::new();
    for (k, rows) in &a.index.slots {
        if k.period.is_empty() {
            continue;
        }
        let docs = groups
            .entry((&k.period, &k.dim))
            .or_default()
            .entry(&k.entity)
            .or_default()
            .entry(&k.metric)
            .or_default();
        for r in rows {
            if let Some(st) = s.statements.get(&r.m.statement) {
                for ev in st.evidence.iter().filter(|e| e.stance == Stance::Supports) {
                    docs.insert(&ev.source);
                }
            }
        }
    }
    // Block on every positive identity signal before running the (more
    // expensive) vetoes. No cross product between unrelated names.
    let mut seen = BTreeSet::new();
    for ((period, dim), entities) in groups {
        if entities.len() == 1 && entities.values().all(|m| m.len() < 2) {
            continue;
        }
        let key = dimension_key(dim);
        let mut blocks = BTreeMap::<_, Vec<_>>::new();
        for &id in entities.keys() {
            let Some(e) = s.entities.get(id) else {
                continue;
            };
            let name = crate::quotient::name_key(&e.name);
            for token in name.split_whitespace().filter(|w| w.chars().count() >= 3) {
                blocks
                    .entry((0, "", token.to_owned()))
                    .or_default()
                    .push(id);
            }
            blocks.entry((1, "", name)).or_default().push(id);
            for alias in &e.aliases {
                blocks
                    .entry((1, "", crate::quotient::name_key(alias)))
                    .or_default()
                    .push(id);
            }
            for (field, value) in &e.external_ids {
                if !value.trim().is_empty() {
                    blocks
                        .entry((2, field.as_str(), value.trim().to_ascii_lowercase()))
                        .or_default()
                        .push(id);
                }
            }
        }
        for (id, metrics) in entities {
            let metrics: Vec<(&str, &BTreeSet<&SourceId>)> =
                metrics.iter().map(|(&m, ds)| (m, ds)).collect();
            for (j, &(metric_a, docs_a)) in metrics.iter().enumerate() {
                for &(metric_b, docs_b) in &metrics[j + 1..] {
                    let in_gap = gap_metrics.contains(&(id, metric_a))
                        || gap_metrics.contains(&(id, metric_b));
                    let cross_doc =
                        !docs_a.is_empty() && !docs_b.is_empty() && docs_a.is_disjoint(docs_b);
                    if in_gap || cross_doc {
                        items.insert(MetricSplit {
                            entity: id.clone(),
                            metric_a: metric_a.into(),
                            metric_b: metric_b.into(),
                            dim_key: key.clone(),
                            period: period.clone(),
                        });
                    }
                }
            }
        }
        for mut ids in blocks.into_values() {
            ids.dedup();
            for (i, &id) in ids.iter().enumerate() {
                for &other in &ids[i + 1..] {
                    if !seen.insert((dim, id, other))
                        || !crate::align::is_identity_candidate(s, id, other)
                    {
                        continue;
                    }
                    items.insert(EntitySplit {
                        name_a: crate::causal::name(s, id).to_owned(),
                        name_b: crate::causal::name(s, other).to_owned(),
                        entity_a: id.clone(),
                        entity_b: other.clone(),
                        shared_dim: key.clone(),
                    });
                }
            }
        }
    }
}

#[derive(Default)]
struct Rank {
    laws: BTreeSet<String>,
    relevant: bool,
}

pub(crate) fn from_analysis(
    s: &State,
    scope: Option<&InquiryId>,
    a: &Analysis<'_>,
    thresholds: &[Threshold],
) -> NearReport {
    let trace = &a.balances.trace;
    let mut items = BTreeSet::new();
    let mut unplaced = BTreeMap::<_, Vec<_>>::new();
    let mut stored = 0usize;
    for m in s
        .measurements
        .values()
        .filter(|m| within(s, &m.statement, scope))
    {
        stored += 1;
        let Some(p) = a.index.placed.get(&m.id) else {
            continue;
        };
        if matches!(p.place, Place::Skipped | Place::Unstated | Place::Nameplate) {
            let kind = PeriodUngrounded {
                entity: p.home.entity.clone(),
                metric: p.home.metric.clone(),
                raw_period: m
                    .period_note
                    .as_ref()
                    .map(|n| n.raw.clone())
                    .or_else(|| m.period_info().key)
                    .unwrap_or_default(),
                statement: m.statement.clone(),
            };
            unplaced
                .entry((&p.home.entity, p.home.metric.as_str()))
                .or_default()
                .push((kind, m));
        }
    }
    let mut rejected = 0usize;
    let docs = scope.map(|_| crate::conservation::census_sources(s, scope));
    for (sources, stats) in &s.ingest {
        if docs
            .as_ref()
            .is_none_or(|docs| sources.iter().any(|id| docs.contains_key(id)))
        {
            rejected = rejected.saturating_add(stats.rejected_m());
        }
    }
    let funnel = FunnelCounts {
        emitted: stored.saturating_add(rejected),
        stored,
        placed: a.index.slots.values().map(Vec::len).sum(),
        bound_laws: trace.bound_laws,
        checked: a.balances.checked,
        findings: a.balances.findings.len(),
    };
    splits(s, a, &mut items);
    let mut ranks = BTreeMap::<String, (NearMissKind, Rank)>::new();
    for gap in &trace.gaps {
        items.insert(gap.kind.clone());
        if !gap.one_short {
            continue;
        }
        let k = &gap.need;
        let relevant = thresholds.is_empty()
            || thresholds
                .iter()
                .any(|t| t.touches(crate::causal::name(s, &k.entity), &gap.affected, &k.dim));
        let mut add = |id: String, kind: &NearMissKind| {
            let (_, rank) = ranks
                .entry(id)
                .or_insert_with(|| (kind.clone(), Rank::default()));
            rank.laws.insert(gap.law_id.clone());
            rank.relevant |= relevant;
        };
        add(format!("{} {k:?}", gap.kind.key()), &gap.kind);
        if matches!(gap.kind, MissingLeg { .. })
            && let Some(rows) = unplaced.get(&(&k.entity, k.metric.as_str()))
        {
            for (kind, m) in rows {
                let home = &a.index.placed[&m.id].home;
                let d = &home.definition;
                if home.basis == k.basis
                    && d.kind == k.kind
                    && d.per == k.per
                    && d.net_of == k.net_of
                    && d.arm == k.arm
                    && d.cohort == k.cohort
                    && crate::units::parse_unit(a.index.quotient.effective_unit(m))
                        .is_ok_and(|u| u.dim == k.dim)
                {
                    add(format!("period {} {}", m.id, k.period), kind);
                }
            }
        }
    }
    items.extend(unplaced.into_values().flatten().map(|(kind, _)| kind));
    let mut ranked_targets: Vec<_> = ranks
        .into_iter()
        .map(|(id, (kind, r))| CheckabilityTarget {
            target_id: sha256_hex(id.as_bytes()),
            prompt_hint: kind.hint(s),
            kind,
            laws_unlocked: r.laws.len(),
            decision_relevant: r.relevant,
        })
        .collect();
    ranked_targets.sort_by(|a, b| {
        b.decision_relevant
            .cmp(&a.decision_relevant)
            .then(b.laws_unlocked.cmp(&a.laws_unlocked))
            .then(a.target_id.cmp(&b.target_id))
    });
    let mut blocker_counts = BTreeMap::new();
    for item in &items {
        *blocker_counts.entry(item.key().into()).or_default() += 1;
    }
    NearReport {
        funnel,
        blocker_counts,
        items: items.into_iter().collect(),
        ranked_targets,
    }
}

pub fn compute(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
    thresholds: &[Threshold],
) -> Result<NearReport, String> {
    let a = crate::gates::analysis(s, scope, texts)?;
    Ok(from_analysis(s, scope, &a, thresholds))
}
