//! Licensed balances over the same placed readings as the gauge graph.
//! No discovery by numerical coincidence or by a search for matching units.
use crate::{
    certify::{self, Iis, Phase, Rollup, Row},
    facet::{self, AssumptionStats},
    horizon::within,
    model::*,
    quantity::{self, Index, Reading, Slot, only_source},
    rat::{BoxQ, Checked, Rat, Stop, unit_scale},
    units::{self, Dim},
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LawPassport {
    pub witnessed_doc: SourceId,
    pub witnessed_period: String,
    pub applied_doc: SourceId,
    pub applied_period: String,
}

impl LawPassport {
    pub fn assumption_cost(&self) -> u8 {
        u8::from(self.witnessed_doc != self.applied_doc)
            + u8::from(self.witnessed_period != self.applied_period)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ProofLaw {
    pub group: usize,
    pub title: String,
    pub result: usize,
    pub passport: Option<LawPassport>,
    pub premise: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LinearProof {
    pub variables: Vec<MeasurementId>,
    /// A value has one proof group even when several sources corroborate it.
    pub witnesses: Vec<Vec<StatementId>>,
    /// Unowned laws have separate groups after the statement groups.
    pub quotes: Vec<StatementId>,
    pub laws: Vec<ProofLaw>,
    pub nonnegative: Vec<usize>,
    pub rows: Vec<Row>,
    pub iis: Iis,
}
impl LinearProof {
    pub fn verify(&self) -> bool {
        self.variables.iter().collect::<BTreeSet<_>>().len() == self.variables.len()
            && self.quotes.iter().collect::<BTreeSet<_>>().len() == self.quotes.len()
            && self.variables.len() == self.witnesses.len()
            && self.witnesses.iter().all(|ids| !ids.is_empty())
            && self.nonnegative.iter().all(|&j| j < self.variables.len())
            && self.laws.iter().all(|l| l.result < self.variables.len())
            && self.rows.iter().all(|r| {
                r.group < self.quotes.len() || self.laws.iter().any(|l| l.group == r.group)
            })
            && certify::verify_iis(self.variables.len(), &self.rows, &self.iis)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Finding {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passport: Option<LawPassport>,
    pub title: String,
    pub arithmetic: String,
    pub measurements: Vec<MeasurementId>,
    pub statements: Vec<StatementId>,
    pub assumption_cost: u8,
    pub assumptions: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proof: Option<LinearProof>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Signal {
    pub question: String,
    pub arithmetic: String,
    pub statements: Vec<StatementId>,
    pub interval: BoxQ,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commitment: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Report {
    #[serde(skip)]
    pub(crate) trace: crate::near::Trace,
    /// Explicit execution status: `NOT CHECKED` whenever `checked == 0`.
    pub status: crate::conservation::Coverage,
    pub checked: usize,
    pub trees: usize,
    pub coupled: usize,
    pub unknown: usize,
    pub unknown_width: usize,
    pub unknown_overflow: usize,
    pub unknown_other: usize,
    pub slots_lost_to_agreement: usize,
    /// S0 near-miss funnel counters (visible even when checked == 0).
    pub near_miss_missing_leg: usize,
    pub near_miss_basis_split: usize,
    pub near_miss_ambiguous_leg: usize,
    pub passports: Vec<(String, LawPassport)>,
    #[serde(skip)]
    pub(crate) thresholds: Vec<(MeasurementId, MeasurementId)>,
    pub findings: Vec<Finding>,
    pub missing: Vec<Signal>,
    pub residuals: Vec<Signal>,
    pub flips: Vec<Signal>,
    pub tables: Vec<crate::table::Identity>,
}

impl Default for Report {
    fn default() -> Self {
        Self {
            trace: crate::near::Trace::default(),
            status: crate::conservation::Coverage::NotChecked,
            checked: 0,
            trees: 0,
            coupled: 0,
            unknown: 0,
            unknown_width: 0,
            unknown_overflow: 0,
            unknown_other: 0,
            slots_lost_to_agreement: 0,
            near_miss_missing_leg: 0,
            near_miss_basis_split: 0,
            near_miss_ambiguous_leg: 0,
            passports: Vec::new(),
            thresholds: Vec::new(),
            findings: Vec::new(),
            missing: Vec::new(),
            residuals: Vec::new(),
            flips: Vec::new(),
            tables: Vec::new(),
        }
    }
}

impl Report {
    fn stopped(&mut self, reason: Stop) {
        self.unknown += 1;
        match reason {
            Stop::Limit => self.unknown_width += 1,
            Stop::Overflow => self.unknown_overflow += 1,
            _ => self.unknown_other += 1,
        }
    }
}

#[derive(Clone, Copy)]
struct Node<'a> {
    k: &'a Slot,
    r: &'a Reading<'a>,
    support: &'a [Reading<'a>],
    fine: BoxQ,
    coarse: BoxQ,
}
impl Node<'_> {
    fn m(&self) -> &Measurement {
        self.r.m
    }
}

/// Each edge carries a license. `owner` names a statement printing an
/// equation, if there is one. Otherwise the result carries its structural rule.
struct Law {
    passport: Option<LawPassport>,
    nonnegative: Vec<usize>,
    title: String,
    result: usize,
    terms: Vec<(usize, i8)>,
    kind: LawKind,
    owner: Option<StatementId>,
    premise: Option<String>,
}
impl Law {
    fn vars(&self) -> impl Iterator<Item = usize> + '_ {
        std::iter::once(self.result).chain(self.terms.iter().map(|&(i, _)| i))
    }
}

struct Frame<'a> {
    nodes: Vec<Node<'a>>,
    ids: BTreeMap<&'a Slot, usize>,
    // Keep ambiguous keys in the lookup. Filtering them out before testing
    // uniqueness can turn an ambiguous license into an apparent singleton.
    by_name: BTreeMap<(&'a EntityId, &'a str, &'a str), Vec<&'a Slot>>,
}

impl<'a> Frame<'a> {
    fn new(index: &'a Index<'a>, report: &mut Report) -> Self {
        let mut nodes = Vec::new();
        let mut ids = BTreeMap::new();
        let mut by_name = BTreeMap::<_, Vec<_>>::new();
        for (k, readings) in &index.slots {
            if k.period.is_empty() {
                continue;
            }
            by_name
                .entry((&k.entity, k.period.as_str(), k.metric.as_str()))
                .or_default()
                .push(k);
            let Some(r) = readings.first() else {
                continue;
            };
            let intersect = |first: Option<BoxQ>, bound: fn(&Reading<'_>) -> Option<BoxQ>| {
                readings[1..]
                    .iter()
                    .try_fold(first?, |v, next| v.meet(bound(next)?).ok().flatten())
            };
            let Some(fine) = intersect(r.exact, |v| v.exact) else {
                continue;
            };
            let Some(coarse) = intersect(r.coarse, |v| v.coarse) else {
                report.slots_lost_to_agreement += usize::from(readings.len() > 1);
                continue;
            };
            ids.insert(k, nodes.len());
            nodes.push(Node {
                k,
                r,
                support: readings,
                fine,
                coarse,
            });
        }
        Self {
            nodes,
            ids,
            by_name,
        }
    }

    fn named<'b>(&'b self, base: &'b Slot, metric: &'b str) -> impl Iterator<Item = &'a Slot> + 'b {
        self.by_name
            .get(&(&base.entity, &base.period, metric))
            .into_iter()
            .flatten()
            .copied()
            .filter(move |k| k.arm == base.arm && k.cohort == base.cohort)
    }

    fn statements(&self, vars: impl IntoIterator<Item = usize>) -> Vec<StatementId> {
        vars.into_iter()
            .flat_map(|i| self.nodes[i].support.iter().map(|r| r.m.statement.clone()))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    fn rollups(
        &self,
        s: &State,
        scope: Option<&InquiryId>,
        index: &Index<'_>,
        laws: &mut Vec<Law>,
        out: &mut Report,
    ) {
        let partitions = quantity::partitions(s, scope, &index.quotient);
        for (i, n) in self.nodes.iter().enumerate() {
            let k = n.k;
            if !matches!(k.kind, "stock" | "flow") || !k.per.is_empty() {
                continue;
            }
            if let Some(parts) = partitions.get(&k.entity)
                && n.fine.lo.n >= 0
            {
                let present: Vec<(EntityId, usize)> = parts
                    .iter()
                    .filter_map(|e| {
                        self.ids
                            .get(&Slot {
                                entity: e.clone(),
                                ..k.clone()
                            })
                            .copied()
                            .map(|id| (e.clone(), id))
                    })
                    .collect();
                // H3: Drop any part that is transitively part_of another listed part (prevents nested double-counting).
                let is_nested = |target: &EntityId, ancestor: &EntityId| -> bool {
                    let mut seen = BTreeSet::new();
                    let mut stack = vec![ancestor];
                    while let Some(cur) = stack.pop() {
                        if let Some(kids) = partitions.get(cur) {
                            for kid in kids {
                                if kid == target {
                                    return true;
                                }
                                if seen.insert(kid) {
                                    stack.push(kid);
                                }
                            }
                        }
                    }
                    false
                };
                let children: Vec<_> = present
                    .iter()
                    .filter(|(e, _)| {
                        !present
                            .iter()
                            .any(|(other, _)| other != e && is_nested(e, other))
                    })
                    .map(|&(_, id)| id)
                    .collect();
                if !children.is_empty() && children.iter().all(|&v| self.nodes[v].fine.lo.n >= 0) {
                    // H3: Price partition AtMost at Cost 1 unless the quantity has a non-currency physical dimension.
                    let unit = index.quotient.effective_unit(n.m());
                    let nonneg_licensed = k.net_of.is_empty()
                        && !units::iso_currency(unit)
                        && !n.k.dim.custom.keys().any(|c| units::iso_currency(c))
                        && n.k.dim != Dim::default();
                    let law = Law {
                        passport: None,
                        nonnegative: std::iter::once(i).chain(children.iter().copied()).collect(),
                        title: format!(
                            "Parts of {} {}",
                            crate::causal::name(s, &k.entity),
                            k.metric
                        ),
                        result: i,
                        terms: children.into_iter().map(|j| (j, 1)).collect(),
                        kind: LawKind::AtMost,
                        owner: None,
                        premise: (!nonneg_licensed)
                            .then(|| "unobserved parts are assumed non-negative".into()),
                    };
                    if let Ok(delta) = self.difference(&law, false)
                        && delta.hi.n < 0
                        && delta
                            .hi
                            .neg()
                            .and_then(|gap| gap.mul(10.into()))
                            .and_then(|x| x.cmp_checked(n.fine.hi))
                            .is_ok_and(|c| c.is_gt())
                        && let Ok(gap) = delta.neg()
                    {
                        let unit = index.quotient.effective_unit(n.m());
                        if let Ok(gap) = unit_scale(unit).and_then(|v| gap.div(BoxQ::point(v))) {
                            out.residuals.push(Signal{
                                question:format!("What else contributes to {}?",quantity::label(s,k)),
                                arithmetic:format!("The stated parts leave {gap} {unit} unexplained, over 10% of the whole."),
                                interval:gap,statements:self.statements(law.vars()),commitment:None,
                            });
                        }
                    }
                    laws.push(law);
                }
            }
            if k.net_of.is_empty() {
                continue;
            }
            let gross = Slot {
                net_of: BTreeSet::new(),
                ..k.clone()
            };
            let Some(&g) = self.ids.get(&gross) else {
                continue;
            };
            let mut terms = vec![(g, 1)];
            let mut signed_deduction = false;
            for name in &k.net_of {
                let key = Slot {
                    metric: index.quotient.key(name),
                    ..gross.clone()
                };
                if let Some(&j) = self.ids.get(&key)
                    && !terms.iter().any(|&(v, _)| v == j)
                {
                    // H4: Accounting parentheses `(1,204)` already carry a negative sign; add instead of double-negating.
                    let sign = if self.nodes[j].fine.hi.n < 0 {
                        signed_deduction = true;
                        1
                    } else {
                        -1
                    };
                    terms.push((j, sign));
                }
            }
            if terms.len() == k.net_of.len() + 1 {
                laws.push(Law {
                    passport: None,
                    nonnegative: Vec::new(),
                    title: format!("Deductions from {}", quantity::label(s, k)),
                    result: i,
                    terms,
                    kind: LawKind::Sum,
                    owner: None,
                    premise: signed_deduction
                        .then(|| "contra deduction was printed with a negative sign".into()),
                });
            }
        }
    }

    fn bridges(
        &self,
        s: &State,
        index: &Index<'_>,
        laws: &mut Vec<Law>,
        stats: &mut AssumptionStats,
        out: &mut Report,
    ) {
        let mut candidates = Vec::new();
        for relax in [false, true] {
            candidates.extend(quantity::trace_bridges(index, relax, |key, leg, one| {
                out.near_miss_ambiguous_leg += 1;
                out.trace.ambiguous(key, leg, one);
            }));
        }
        // The strict projection may be short by a leg already present in
        // the priced projection. Do not ask for the same observation again.
        let covered: BTreeSet<_> = candidates
            .iter()
            .filter(|b| b.missing().is_empty())
            .map(|b| (b.window.clone(), b.series.clone()))
            .collect();
        for b in candidates {
            if !b.missing().is_empty() {
                out.near_miss_missing_leg += 1;
                let mut relaxed = b.series.clone();
                relaxed.basis = crate::facet::reality(&relaxed.basis)
                    .into_iter()
                    .collect::<Vec<_>>()
                    .join(" ");
                if covered.contains(&(b.window.clone(), relaxed)) {
                    continue;
                }
                out.trace.bridge(&b, None);
                continue;
            }
            let lookup = |name: &str| self.ids.get(b.slots.get(name)?).copied();
            let Some(result) = lookup("close") else {
                out.near_miss_missing_leg += 1;
                out.trace.ambiguous(
                    &Slot {
                        period: b.window.clone(),
                        ..b.series.clone()
                    },
                    "close",
                    false,
                );
                continue;
            };
            let outflow_signed = lookup("outflow").is_some_and(|j| self.nodes[j].fine.hi.n < 0);
            let terms: Option<Vec<_>> = b
                .required()
                .iter()
                .copied()
                .filter(|name| *name != "close")
                .chain(b.slots.contains_key("reval").then_some("reval"))
                .map(|name| {
                    let sign = if name == "outflow" && !outflow_signed {
                        -1
                    } else {
                        1
                    };
                    Some((lookup(name)?, sign))
                })
                .collect();
            let Some(terms) = terms else {
                stats.ambiguous += 1;
                out.near_miss_ambiguous_leg += 1;
                for &leg in b.slots.keys().filter(|&&leg| lookup(leg).is_none()) {
                    out.trace.ambiguous(
                        &Slot {
                            period: b.window.clone(),
                            ..b.series.clone()
                        },
                        leg,
                        false,
                    );
                }
                continue;
            };
            if outflow_signed && !b.merged_legs.is_empty() {
                stats.multi_assumption_suppressed += 1;
                continue;
            }
            let premise = if outflow_signed {
                Some("outflow was printed with a negative sign".into())
            } else if !b.merged_legs.is_empty() {
                Some(format!(
                    "multiple synonym {} labels had overlapping values",
                    b.merged_legs.join(", ")
                ))
            } else {
                None
            };
            let mut law = Law {
                passport: None,
                nonnegative: ["inflow", "outflow"]
                    .into_iter()
                    .filter(|&name| !(name == "outflow" && outflow_signed))
                    .filter_map(lookup)
                    .collect(),
                title: format!(
                    "Closing {} for {} ({})",
                    b.metric,
                    crate::causal::name(s, &b.entity),
                    b.window
                ),
                result,
                terms,
                kind: LawKind::Sum,
                owner: None,
                premise,
            };
            let bases: BTreeSet<_> = law.vars().map(|i| self.nodes[i].k.basis.as_str()).collect();
            if bases.len() > 2 || (bases.len() == 2 && law.premise.is_some()) {
                stats.multi_assumption_suppressed += 1;
                out.near_miss_basis_split += 1;
                out.trace
                    .bridge(&b, Some(bases.into_iter().map(str::to_owned).collect()));
                continue;
            }
            if bases.len() == 2 {
                let mut sources = BTreeMap::new();
                let independent = law.vars().all(|i| {
                    let n = self.nodes[i];
                    let Some(source) = s
                        .statements
                        .get(&n.m().statement)
                        .and_then(only_source)
                        .and_then(|id| s.sources.get(id))
                    else {
                        return false;
                    };
                    let basis = n.k.basis.as_str();
                    sources
                        .insert(source.text_sha256.as_str(), basis)
                        .is_none_or(|prior| prior == basis)
                });
                if !independent || sources.len() < 2 {
                    out.trace
                        .bridge(&b, Some(bases.into_iter().map(str::to_owned).collect()));
                    continue;
                }
                let notes: Vec<_> = bases
                    .into_iter()
                    .map(|k| if k.is_empty() { "(unstated)" } else { k })
                    .collect();
                law.premise = Some(format!("basis: {} vs {}", notes[0], notes[1]));
            }
            laws.push(law);
        }
    }

    fn difference(&self, law: &Law, coarse: bool) -> Checked<BoxQ> {
        self.expression(law, coarse, None)?.sub(if coarse {
            self.nodes[law.result].coarse
        } else {
            self.nodes[law.result].fine
        })
    }

    fn expression(
        &self,
        law: &Law,
        coarse: bool,
        substitution: Option<(usize, BoxQ)>,
    ) -> Checked<BoxQ> {
        let value = |i: usize| {
            if let Some((id, replacement)) = substitution
                && id == i
            {
                return replacement;
            }
            if coarse {
                self.nodes[i].coarse
            } else {
                self.nodes[i].fine
            }
        };
        let mut lhs = if law.kind == LawKind::Product {
            BoxQ::point(Rat::ONE)
        } else {
            BoxQ::ZERO
        };
        for &(i, sign) in &law.terms {
            let v = value(i);
            lhs = match (law.kind, sign) {
                (LawKind::Product, 1) => lhs.mul(v)?,
                (LawKind::Product, -1) => lhs.div(v)?,
                (_, 1) => lhs.add(v)?,
                (_, -1) => lhs.sub(v)?,
                _ => return Err(Stop::Invalid),
            };
        }
        Ok(lhs)
    }

    fn printed(
        &self,
        s: &State,
        scope: Option<&InquiryId>,
        index: &Index<'_>,
        laws: &mut Vec<Law>,
        out: &mut Report,
        stats: &mut AssumptionStats,
    ) {
        let mut anchors = BTreeMap::<&StatementId, Vec<&Slot>>::new();
        for n in &self.nodes {
            for r in n.support {
                if s.laws.contains_key(&r.m.statement) {
                    anchors.entry(&r.m.statement).or_default().push(n.k);
                }
            }
        }
        for (owner, printed) in &s.laws {
            if !within(s, owner, scope) {
                continue;
            }
            let Some(st) = s.statements.get(owner) else {
                continue;
            };
            for p in printed.iter().filter(|p| p.licensed_by(st)) {
                let names: Vec<_> = std::iter::once(&p.result)
                    .chain(p.operands.iter().map(|(_, name)| name))
                    .map(|x| index.quotient.key(x))
                    .collect();
                let mut contexts: Vec<_> = anchors
                    .get(owner)
                    .into_iter()
                    .flatten()
                    .copied()
                    .filter(|k| names.contains(&k.metric))
                    .collect();
                // A formula may be printed on its own line. In that case two
                // named amounts in the same source must independently identify
                // one context. Do not import an equation by label alone.
                if contexts.is_empty()
                    && let Some(doc) = only_source(st)
                {
                    let dates: BTreeSet<_> = st
                        .evidence
                        .iter()
                        .filter(|e| e.stance == Stance::Supports)
                        .flat_map(|e| crate::period::tokens(&e.quote))
                        .map(|t| t.period.key())
                        .collect();
                    contexts.extend(
                        self.nodes
                            .iter()
                            .filter(|n| {
                                names.contains(&n.k.metric)
                                    && (dates.is_empty()
                                        || dates.len() == 1 && dates.contains(&n.k.period))
                                    && n.support.iter().any(|r| {
                                        s.statements.get(&r.m.statement).and_then(only_source)
                                            == Some(doc)
                                    })
                            })
                            .map(|n| n.k),
                    );
                    if contexts
                        .iter()
                        .map(|k| &k.metric)
                        .collect::<BTreeSet<_>>()
                        .len()
                        < 2
                    {
                        continue;
                    }
                }
                let Some(&base) = contexts.first() else {
                    continue;
                };
                if contexts.iter().any(|k| {
                    k.entity != base.entity
                        || k.period != base.period
                        || k.basis != base.basis
                        || k.arm != base.arm
                        || k.cohort != base.cohort
                }) {
                    stats.ambiguous += 1;
                    continue;
                }
                let mut vars = Vec::new();
                let mut ambiguous = Vec::new();
                for (at, name) in names.iter().enumerate() {
                    let mut hits = self.named(base, name).filter(|k| k.basis == base.basis);
                    let id = match hits.next() {
                        None => None,
                        Some(k) => {
                            let id = self.ids.get(k).copied();
                            if hits.next().is_some() || id.is_none() {
                                ambiguous.push(at);
                            }
                            id
                        }
                    };
                    vars.push(id);
                }
                let known: Vec<_> = vars.iter().flatten().copied().collect();
                if !ambiguous.is_empty()
                    || known.iter().collect::<BTreeSet<_>>().len() != known.len()
                {
                    stats.ambiguous += 1;
                    for &at in &ambiguous {
                        let one_short = ambiguous.len() == 1
                            && vars.iter().enumerate().all(|(i, v)| i == at || v.is_some())
                            && known.iter().collect::<BTreeSet<_>>().len() == known.len();
                        out.trace.printed(base, p, &names, at, true, one_short);
                    }
                    for (at, v) in vars.iter().enumerate() {
                        if v.is_none() && !ambiguous.contains(&at) {
                            out.trace.printed(base, p, &names, at, false, false);
                        }
                    }
                    continue;
                }
                if p.kind != LawKind::Product
                    && known.iter().any(|&i| {
                        let k = self.nodes[i].k;
                        k.kind != base.kind || k.dim != base.dim || k.per != base.per
                    })
                {
                    continue;
                }
                if known.len() != vars.len() {
                    for (at, v) in vars.iter().enumerate() {
                        if v.is_none() {
                            out.trace.printed(
                                base,
                                p,
                                &names,
                                at,
                                false,
                                known.len() + 1 == vars.len(),
                            );
                        }
                    }
                    if known.len() + 1 == vars.len()
                        && let Some(at) = vars.iter().position(Option::is_none)
                        && p.kind != LawKind::AtMost
                        && let Ok(signal) = self.missing(p, &vars, at, index)
                    {
                        out.missing.push(signal);
                    }
                    continue;
                }
                let terms: Vec<_> = known[1..]
                    .iter()
                    .zip(&p.operands)
                    .map(|(&j, (sign, _))| (j, *sign))
                    .collect();
                if p.kind == LawKind::Product {
                    let dim = terms.iter().try_fold(Dim::default(), |d, (j, sign)| {
                        let factor = &self.nodes[*j].k.dim;
                        if *sign == 1 {
                            units::dim_product(&d, factor)
                        } else {
                            units::dim_product(&d, &units::dim_inverse(factor)?)
                        }
                    });
                    if dim.as_ref() != Some(&self.nodes[known[0]].k.dim) {
                        continue;
                    }
                }
                out.trace.quoted.push((
                    p.clone(),
                    known.iter().map(|&j| self.nodes[j].k.clone()).collect(),
                ));
                let law = Law {
                    passport: None,
                    nonnegative: Vec::new(),
                    title: format!("Printed balance for {} ({})", p.result, base.period),
                    result: known[0],
                    terms,
                    kind: p.kind,
                    owner: Some(owner.clone()),
                    premise: None,
                };
                if law.kind == LawKind::AtMost
                    && let [(input, 1)] = law.terms.as_slice()
                {
                    out.thresholds.push((
                        self.nodes[*input].m().id.clone(),
                        self.nodes[law.result].m().id.clone(),
                    ));
                }
                laws.push(law);
            }
        }
    }

    /// Solve for the sole unknown before any follow-up. A bound with no
    /// finite endpoint on one side cannot be presented as a closed interval.
    fn missing(
        &self,
        p: &PrintedLaw,
        vars: &[Option<usize>],
        at: usize,
        index: &Index<'_>,
    ) -> Checked<Signal> {
        let product = p.kind == LawKind::Product;
        let mut v = if product {
            BoxQ::point(Rat::ONE)
        } else {
            BoxQ::ZERO
        };
        let sign = |j: usize| if j == 0 { -1 } else { p.operands[j - 1].0 };
        for (j, &id) in vars.iter().enumerate() {
            let Some(id) = id else {
                continue;
            };
            let value = self.nodes[id].fine;
            v = match (product, sign(j) == sign(at)) {
                (true, true) => v.div(value)?,
                (true, false) => v.mul(value)?,
                (false, true) => v.sub(value)?,
                (false, false) => v.add(value)?,
            };
        }
        let name = if at == 0 {
            &p.result
        } else {
            &p.operands[at - 1].1
        };
        let unit = if product {
            "in canonical units"
        } else {
            let n = self.nodes[*vars.iter().flatten().next().ok_or(Stop::Invalid)?];
            let unit = index.quotient.effective_unit(n.r.m);
            v = v.div(BoxQ::point(unit_scale(unit)?))?;
            unit
        };
        let mut statements = self.statements(vars.iter().flatten().copied());
        if !statements.contains(&p.statement) {
            statements.push(p.statement.clone());
        }
        let digest = crate::store::sha256_hex(
            format!("onto.balance.v1\0{name}\0{unit}\0{v}\0{statements:?}").as_bytes(),
        );
        Ok(Signal {
            question: format!("What value is missing for {name}?"),
            arithmetic: format!("The printed equation requires {name} in {v} {unit}."),
            interval: v,
            statements,
            commitment: Some(digest),
        })
    }

    /// Only substitute another quoted value of the same variable, with the
    /// same status. Never sweep a hypothetical range to manufacture a flip.
    // A threshold can consume the result of a printed expression. Propagate
    // one changed input through that expression only when the original
    // reading agrees with it, and the threshold contains no other use of
    // its inputs. Structural roll-ups never become decision thresholds.
    fn live_flips(&self, s: &State, laws: &[Law], out: &mut Report) {
        let printed = || {
            laws.iter()
                .filter(|l| l.owner.is_some() && l.premise.is_none())
        };
        let mut definitions = BTreeMap::<usize, Vec<&Law>>::new();
        for law in printed().filter(|l| l.kind != LawKind::AtMost) {
            definitions.entry(law.result).or_default().push(law);
        }
        for threshold in printed().filter(|l| l.kind == LawKind::AtMost) {
            self.flips(s, threshold, None, out);
            for &(result, _) in &threshold.terms {
                let Some([definition]) = definitions.get(&result).map(Vec::as_slice) else {
                    continue;
                };
                if !definition
                    .terms
                    .iter()
                    .any(|(i, _)| threshold.vars().any(|x| x == *i))
                    && self
                        .difference(definition, false)
                        .is_ok_and(|d| d.sign() == 0)
                {
                    self.flips(s, threshold, Some(definition), out);
                }
            }
        }
    }

    fn flips(&self, s: &State, threshold: &Law, definition: Option<&Law>, out: &mut Report) {
        let Ok(before) = self.difference(threshold, false) else {
            return;
        };
        if before.sign() == 0 {
            return;
        }
        let input = definition.unwrap_or(threshold);
        for &(var, _) in &input.terms {
            let n = self.nodes[var];
            for key in self.named(n.k, &n.k.metric) {
                if key.basis == n.k.basis
                    || facet::reality(&key.basis) != facet::reality(&n.k.basis)
                    || *key
                        != (Slot {
                            basis: key.basis.clone(),
                            ..n.k.clone()
                        })
                {
                    continue;
                }
                let Some(&alt) = self.ids.get(key) else {
                    continue;
                };
                let other = self.nodes[alt];
                let printed = |n: Node<'_>| {
                    s.statements.get(&n.m().statement).is_some_and(|st| {
                        st.evidence.iter().any(|e| {
                            e.stance == Stance::Supports
                                && crate::extract::contains_bounded_literal(&e.quote, &n.m().raw)
                        })
                    })
                };
                if !printed(n) || !printed(other) {
                    continue;
                }
                let changed = self
                    .expression(input, false, Some((var, other.fine)))
                    .and_then(|v| match definition {
                        Some(rule) => self.expression(threshold, false, Some((rule.result, v))),
                        None => Ok(v),
                    });
                let Ok(after) = changed.and_then(|v| v.sub(self.nodes[threshold.result].fine))
                else {
                    continue;
                };
                if after.sign() != -before.sign() {
                    continue;
                }
                let mut statements =
                    self.statements(threshold.vars().chain(input.vars()).chain([alt]));
                for owner in [threshold.owner.as_ref(), input.owner.as_ref()]
                    .into_iter()
                    .flatten()
                {
                    if !statements.contains(owner) {
                        statements.push(owner.clone());
                    }
                }
                let (low, high) = if before.sign() < 0 {
                    (n, other)
                } else {
                    (other, n)
                };
                let show = |n: Node<'_>| {
                    format!(
                        "{} ({})",
                        n.m().raw,
                        if n.k.basis.is_empty() {
                            "unspecified basis"
                        } else {
                            &n.k.basis
                        }
                    )
                };
                out.flips.push(Signal {
                    question: format!("Which reading of {} applies?", n.k.metric),
                    arithmetic: format!(
                        "Using {} stays below {}. Using {} exceeds it.",
                        show(low),
                        self.nodes[threshold.result].m().raw,
                        show(high)
                    ),
                    statements,
                    interval: after,
                    commitment: None,
                });
            }
        }
    }

    fn arithmetic(&self, law: &Law, index: &Index<'_>) -> Checked<String> {
        let n = self.nodes[law.result];
        let unit = index.quotient.effective_unit(n.r.m);
        let scale = unit_scale(unit)?;
        let total = n.fine.mid()?.div(scale)?;
        let mut expr = String::new();
        let product = law.kind == LawKind::Product;
        let mut got = if product { Rat::ONE } else { Rat::ZERO };
        for (pos, &(i, sign)) in law.terms.iter().enumerate() {
            let x = self.nodes[i].fine.mid()?;
            let v = if product { x } else { x.div(scale)? };
            let (op, next) = match (product, sign) {
                (true, 1) => (" × ", got.mul(v)?),
                (true, -1) => (" / ", got.div(v)?),
                (false, 1) => (" + ", got.add(v)?),
                _ => (" - ", got.sub(v)?),
            };
            if pos > 0 {
                expr.push_str(op);
            } else if sign < 0 {
                expr.push_str(if product { "1 / " } else { "-" });
            }
            expr.push_str(&v.to_string());
            got = next;
        }
        if product && scale != Rat::ONE {
            expr = format!("({expr}) / {scale}");
            got = got.div(scale)?;
        }
        let cmp = if law.kind == LawKind::AtMost {
            ">"
        } else {
            "!="
        };
        Ok(format!("{expr} = {got} {cmp} {total} {unit}"))
    }

    fn tables(
        &self,
        s: &State,
        tables: &[crate::table::Identity],
        index: &Index<'_>,
        laws: &mut Vec<Law>,
        out: &mut Report,
        stats: &mut AssumptionStats,
    ) {
        let docs = |i: usize| -> BTreeSet<SourceId> {
            self.nodes[i]
                .support
                .iter()
                .filter_map(|r| {
                    s.statements
                        .get(&r.m.statement)
                        .and_then(only_source)
                        .cloned()
                })
                .collect()
        };
        let mut seen = BTreeSet::new();
        for t in tables {
            let summary = index.quotient.key(&t.result);
            let shape = |slot: &Slot| Slot {
                period: String::new(),
                ..slot.clone()
            };
            // A second extraction or a corroborating document cannot erase
            // the original row. Require one unambiguous column in this block.
            let column = |i: usize| -> Option<usize> {
                let n = self.nodes[i];
                let mut columns = BTreeSet::new();
                for r in n.support {
                    let st = s.statements.get(&r.m.statement)?;
                    for e in &st.evidence {
                        if e.stance != Stance::Supports
                            || e.source != t.source
                            || (e.span.start as usize) < t.start
                            || e.span.end as usize > t.end
                        {
                            continue;
                        }
                        for row in e.quote.lines().filter_map(crate::grounding::table_cells) {
                            if index
                                .quotient
                                .key(row[0].trim_matches('*').trim_end_matches(':'))
                                == n.k.metric
                            {
                                columns.extend(row.iter().skip(1).enumerate().filter_map(
                                    |(j, v)| (v.trim_matches('*') == r.m.raw).then_some(j),
                                ));
                            }
                        }
                    }
                }
                (columns.len() == 1)
                    .then(|| columns.first().copied())
                    .flatten()
            };
            let mut anchors = BTreeMap::<Slot, BTreeSet<String>>::new();
            for (i, n) in self
                .nodes
                .iter()
                .enumerate()
                .filter(|(_, n)| n.k.metric == summary)
            {
                if column(i).is_some() {
                    anchors
                        .entry(shape(n.k))
                        .or_default()
                        .insert(n.k.period.clone());
                }
            }
            for (i, n) in self
                .nodes
                .iter()
                .enumerate()
                .filter(|(_, n)| n.k.metric == summary)
            {
                if !matches!(n.k.kind, "stock" | "flow") || !n.k.per.is_empty() {
                    continue;
                }
                let Some(periods) = anchors.get(&shape(n.k)) else {
                    continue;
                };
                let Some(witnessed) = periods.get(&n.k.period).or_else(|| {
                    if periods.len() == 1 {
                        periods.first()
                    } else {
                        None
                    }
                }) else {
                    continue;
                };
                let terms: Option<Vec<_>> = t
                    .parts
                    .iter()
                    .map(|p| {
                        let k = Slot {
                            metric: index.quotient.key(p),
                            ..n.k.clone()
                        };
                        Some((*self.ids.get(&k)?, 1))
                    })
                    .collect();
                let Some(terms) = terms else { continue };
                let ids: Vec<_> = std::iter::once(i)
                    .chain(terms.iter().map(|&(j, _)| j))
                    .collect();
                if ids.iter().collect::<BTreeSet<_>>().len() != ids.len() {
                    continue;
                }
                let mut common = docs(i);
                for &(j, _) in &terms {
                    let support = docs(j);
                    common.retain(|id| support.contains(id));
                }
                let Some(doc) = common.get(&t.source).or_else(|| common.first()) else {
                    continue;
                };
                let passport = LawPassport {
                    witnessed_doc: t.source.clone(),
                    witnessed_period: witnessed.clone(),
                    applied_doc: doc.clone(),
                    applied_period: n.k.period.clone(),
                };
                let price = passport.assumption_cost();
                if price == 0 {
                    let Some(col) = column(i) else { continue };
                    if ids.iter().any(|&j| column(j) != Some(col)) {
                        continue;
                    }
                }
                let title = format!("Table total for {} ({})", t.result, n.k.period);
                if !seen.insert((ids, price)) {
                    continue;
                }
                out.passports.push((title.clone(), passport.clone()));
                if price > 1 {
                    stats.multi_assumption_suppressed += 1;
                    continue;
                }
                let premise = if doc != &t.source {
                    Some(format!(
                        "The table identity for {} in [{}] also applies to [{}]",
                        t.result, t.source, doc
                    ))
                } else if *witnessed != n.k.period {
                    Some(format!(
                        "The table identity for {} in {} also applies in {}",
                        t.result, witnessed, n.k.period
                    ))
                } else {
                    None
                };
                laws.push(Law {
                    title,
                    result: i,
                    terms,
                    kind: LawKind::Sum,
                    owner: None,
                    premise,
                    passport: Some(passport),
                    nonnegative: Vec::new(),
                });
            }
        }
    }

    fn solve(
        &self,
        laws: &[&Law],
        index: &Index<'_>,
        out: &mut Report,
        stats: &mut AssumptionStats,
    ) -> Checked<()> {
        let ids: Vec<_> = laws
            .iter()
            .flat_map(|l| l.vars())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let vars = ids.len();
        let position: BTreeMap<_, _> = ids.iter().enumerate().map(|(i, &v)| (v, i)).collect();
        let quotes: Vec<_> = ids
            .iter()
            .map(|&v| self.nodes[v].m().statement.clone())
            .chain(laws.iter().filter_map(|l| l.owner.clone()))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let group = |id: &StatementId| quotes.binary_search(id).map_err(|_| Stop::Invalid);
        let proof_laws: Vec<_> = laws
            .iter()
            .enumerate()
            .map(|(i, l)| {
                // Structural relationships and transfers have no owning quote.
                // A real quote must never stand in for the relationship itself.
                let group = l
                    .owner
                    .as_ref()
                    .map(&group)
                    .transpose()?
                    .unwrap_or(quotes.len() + i);
                Ok(ProofLaw {
                    group,
                    result: position[&l.result],
                    title: l.title.clone(),
                    passport: l.passport.clone(),
                    premise: l.premise.clone(),
                })
            })
            .collect::<Checked<_>>()?;
        let nonnegative = laws
            .iter()
            .flat_map(|l| &l.nonnegative)
            .map(|i| position[i])
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let rollups: Vec<_> = laws
            .iter()
            .map(|l| Rollup {
                parent: position[&l.result],
                offset: Rat::ZERO,
                children: l
                    .terms
                    .iter()
                    .map(|(i, sign)| (position[i], Rat::integer(*sign as i128)))
                    .collect(),
            })
            .collect();
        // A tree proof uses the same row order as the independent checker.
        // Group ids only track quote ownership and do not enter the algebra.
        let system = |coarse: bool| -> Checked<(Vec<Row>, Vec<BoxQ>)> {
            let bounds: Vec<_> = ids
                .iter()
                .map(|&v| {
                    if coarse {
                        self.nodes[v].coarse
                    } else {
                        self.nodes[v].fine
                    }
                })
                .collect();
            let mut rows = Vec::new();
            for (j, &v) in ids.iter().enumerate() {
                rows.extend(Row::bounds(
                    j,
                    bounds[j],
                    group(&self.nodes[v].m().statement)?,
                )?);
            }
            for ((law, r), meta) in laws.iter().zip(&rollups).zip(&proof_laws) {
                let mut terms = vec![(r.parent, Rat::ONE)];
                for &(j, c) in &r.children {
                    terms.push((j, c.neg()?));
                }
                let pair = Row::new(terms, Rat::ZERO, meta.group).equality()?;
                if law.kind == LawKind::AtMost {
                    rows.push(pair[1].clone());
                } else {
                    rows.extend(pair);
                }
            }
            Ok((rows, bounds))
        };
        let (rows, bounds) = system(false)?;
        let mut phase = Phase::Unknown(Stop::Invalid);
        if laws.iter().all(|l| l.kind == LawKind::Sum) {
            phase = certify::solve_tree(&bounds, &rollups);
        }
        if matches!(
            phase,
            Phase::Unknown(Stop::Invalid | Stop::Limit | Stop::Ambiguous)
        ) {
            if laws.len() > 1 {
                out.coupled += 1;
            }
            phase = certify::solve_phase1(vars, &rows);
        } else {
            out.trees += 1;
        }
        let dual = match phase {
            Phase::Point(point) if certify::verify_point(vars, &rows, &point) => {
                out.checked += 1;
                return Ok(());
            }
            Phase::Empty(d) if certify::verify_dual(vars, &rows, &d) => d,
            Phase::Unknown(reason) => return Err(reason),
            _ => return Err(Stop::Invalid),
        };
        let iis = certify::minimize_iis(vars, &rows, &dual)?;
        if !certify::verify_iis(vars, &rows, &iis) {
            return Err(Stop::Invalid);
        }
        let support: BTreeSet<_> = iis.groups.iter().copied().collect();
        let (stress, _) = system(true)?;
        let stress: Vec<_> = stress
            .into_iter()
            .filter(|r| support.contains(&r.group))
            .collect();
        let fragile = match certify::solve_support(vars, &stress) {
            Phase::Point(_) => true,
            Phase::Empty(d) if certify::verify_dual(vars, &stress, &d) => false,
            Phase::Unknown(reason) => return Err(reason),
            _ => return Err(Stop::Invalid),
        };
        let used: Vec<_> = ids
            .iter()
            .copied()
            .filter(|&i| group(&self.nodes[i].m().statement).is_ok_and(|g| support.contains(&g)))
            .collect();
        let statements: Vec<_> = self
            .statements(used.iter().copied())
            .into_iter()
            .chain(support.iter().filter_map(|&g| quotes.get(g).cloned()))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let witnesses = ids.iter().map(|&v| self.statements([v])).collect();
        let variables = ids.iter().map(|&v| self.nodes[v].m().id.clone()).collect();
        let (title, arithmetic) = if let [l] = laws {
            (l.title.clone(), self.arithmetic(l, index)?)
        } else {
            let names: Vec<_> = laws
                .iter()
                .zip(&proof_laws)
                .filter(|(_, l)| support.contains(&l.group))
                .map(|(l, _)| self.nodes[l.result].k.metric.as_str())
                .collect();
            (
                format!("Linked balances for {}", names.join(", ")),
                format!(
                    "These {} readings and relationships cannot balance together. Each omission restores feasibility.",
                    support.len()
                ),
            )
        };
        let proof = LinearProof {
            variables,
            witnesses,
            laws: proof_laws,
            nonnegative,
            quotes,
            rows,
            iis,
        };
        out.checked += 1;
        self.record(
            Finding {
                passport: laws.iter().find_map(|l| l.passport.clone()),
                title,
                arithmetic,
                measurements: used
                    .iter()
                    .flat_map(|&v| self.nodes[v].support.iter().map(|r| r.m.id.clone()))
                    .collect(),
                statements,
                assumption_cost: 0,
                assumptions: laws.iter().filter_map(|l| l.premise.clone()).collect(),
                proof: Some(proof),
            },
            &used,
            fragile,
            out,
            stats,
        );
        Ok(())
    }

    fn record(
        &self,
        mut f: Finding,
        used: &[usize],
        fragile: bool,
        out: &mut Report,
        stats: &mut AssumptionStats,
    ) {
        if used.is_empty() {
            return;
        }
        if used
            .iter()
            .all(|&i| self.nodes[i].support.iter().all(|r| facet::header(r.m)))
        {
            stats.doc_header_only += 1;
            f.assumptions.push(facet::DOC_ASSUMPTION.into());
        }
        if fragile {
            stats.rounding_dependent += 1;
            f.assumptions.push(facet::ROUNDING_ASSUMPTION.into());
        }
        if f.assumptions.len() > 1 {
            stats.multi_assumption_suppressed += 1;
            return;
        }
        f.assumption_cost = f.assumptions.len() as u8;
        out.findings.push(f);
    }

    fn product(
        &self,
        l: &Law,
        index: &Index<'_>,
        out: &mut Report,
        stats: &mut AssumptionStats,
    ) -> Checked<()> {
        let gap = self.difference(l, false)?;
        let coarse = self.difference(l, true)?;
        out.checked += 1;
        if gap.sign() == 0 {
            return Ok(());
        }
        let mut statements = self.statements(l.vars());
        if let Some(st) = &l.owner
            && !statements.contains(st)
        {
            statements.push(st.clone());
        }
        if l.vars().count() + usize::from(l.owner.is_some()) > certify::MAX_PROOF_GROUPS {
            return Err(Stop::Limit);
        }
        self.record(
            Finding {
                passport: l.passport.clone(),
                title: l.title.clone(),
                arithmetic: self.arithmetic(l, index)?,
                measurements: l
                    .vars()
                    .flat_map(|i| self.nodes[i].support.iter().map(|r| r.m.id.clone()))
                    .collect(),
                statements,
                assumption_cost: 0,
                assumptions: Vec::new(),
                proof: None,
            },
            &l.vars().collect::<Vec<_>>(),
            coarse.sign() == 0,
            out,
            stats,
        );
        Ok(())
    }

    fn run(&self, laws: &[Law], index: &Index<'_>, out: &mut Report, stats: &mut AssumptionStats) {
        let mut incident = BTreeMap::<usize, Vec<usize>>::new();
        let mut pending = BTreeSet::new();
        for (j, l) in laws.iter().enumerate() {
            // A relaxed edge cannot lend its premise to any other edge.
            if l.kind == LawKind::Product {
                if let Err(reason) = self.product(l, index, out, stats) {
                    out.stopped(reason);
                }
            } else if l.premise.is_some() {
                if let Err(reason) = self.solve(&[l], index, out, stats) {
                    out.stopped(reason);
                }
            } else {
                pending.insert(j);
                for v in l.vars() {
                    incident.entry(v).or_default().push(j);
                }
            }
        }
        while let Some(initial) = pending.pop_first() {
            let mut queue = vec![initial];
            let mut component = Vec::new();
            while let Some(i) = queue.pop() {
                component.push(&laws[i]);
                for v in laws[i].vars() {
                    queue.extend(
                        incident
                            .remove(&v)
                            .into_iter()
                            .flatten()
                            .filter(|j| pending.remove(j)),
                    );
                }
            }
            if let Err(reason) = self.solve(&component, index, out, stats) {
                out.stopped(reason);
                // A capped component can still contain a small, independently
                // checkable obstruction. No inference from the cap itself.
                if component.len() > 1 {
                    for l in component {
                        if self.difference(l, false).is_ok_and(|v| v.sign() != 0)
                            && let Err(reason) = self.solve(&[l], index, out, stats)
                        {
                            out.stopped(reason);
                        }
                    }
                }
            }
        }
    }
}

pub(crate) fn analyze(
    s: &State,
    scope: Option<&InquiryId>,
    index: &Index<'_>,
    texts: &BTreeMap<SourceId, String>,
    stats: &mut AssumptionStats,
) -> Report {
    analyze_subset(s, scope, index, texts, stats, None)
}

pub(crate) fn analyze_subset(
    s: &State,
    scope: Option<&InquiryId>,
    index: &Index<'_>,
    texts: &BTreeMap<SourceId, String>,
    stats: &mut AssumptionStats,
    affected: Option<&BTreeSet<MeasurementId>>,
) -> Report {
    let mut out = Report::default();
    let frame = Frame::new(index, &mut out);
    let mut laws = Vec::new();
    frame.rollups(s, scope, index, &mut laws, &mut out);
    frame.bridges(s, index, &mut laws, stats, &mut out);
    frame.printed(s, scope, index, &mut laws, &mut out, stats);
    frame.live_flips(s, &laws, &mut out);
    out.tables = crate::table::discover(texts);
    let tables = std::mem::take(&mut out.tables);
    frame.tables(s, &tables, index, &mut laws, &mut out, stats);
    out.tables = tables;
    if let Some(touched) = affected {
        laws.retain(|law| {
            law.vars().any(|v| {
                frame.nodes[v]
                    .support
                    .iter()
                    .any(|r| touched.contains(&r.m.id))
            })
        });
    }
    out.trace.bound_laws = laws.len();
    frame.run(&laws, index, &mut out, stats);
    out.status = if out.checked > 0 {
        crate::conservation::Coverage::Checked
    } else {
        crate::conservation::Coverage::NotChecked
    };
    out
}
