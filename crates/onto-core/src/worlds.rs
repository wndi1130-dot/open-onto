//! Minimal, independently checked repairs. The bit numbering is local to a
//! connected component. No product of independent explanations is formed.
use crate::{
    balance::LawPassport,
    certify::{self, Phase, Row},
    conservation::Analysis,
    model::*,
    quantity::{self, Slot},
    quotient::name_key,
    rat::{BoxQ, Checked, Rat, Stop, unit_scale},
    units,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_SUSPECTS: usize = 24;
pub const MAX_WORLDS: usize = 12;
pub const MAX_CHECKS: usize = 128;
/// `next_check` of a component that no threshold reaches. A page says it once for all of them.
pub(crate) const NO_THRESHOLD: &str = "No decision threshold was supplied.";
/// A row with this group is structural and cannot itself be dropped.
pub const FIXED: usize = usize::MAX;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "detail", rename_all = "snake_case")]
pub enum Suspect {
    Value {
        slot: String,
        value: BoxQ,
        statements: Vec<StatementId>,
    },
    Law {
        title: String,
        passport: Option<LawPassport>,
    },
    Premise(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Sign3 {
    Fails,
    Uncertain,
    Holds,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct World {
    pub removed: u32,
    pub implied: Vec<(usize, BoxQ)>,
    pub excluded_by: Option<String>,
    pub decision: Vec<Sign3>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DecisionClass {
    pub decision: Vec<Sign3>,
    pub members: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Worlds {
    pub suspects: Vec<Suspect>,
    pub worlds: Vec<World>,
    pub complete: bool,
    pub next_check: String,
    pub classes: Vec<DecisionClass>,
    pub thresholds: Vec<String>,
    pub checks: usize,
}

fn bits(mask: u32) -> impl Iterator<Item = usize> {
    (0..32).filter(move |i| mask & (1u32 << i) != 0)
}

/// Berge transversal update. A truncated intermediate antichain can lose
/// solutions, so incompleteness is sticky and no unchecked set is published.
pub fn hitting_sets(conflicts: &[u32], cap: usize) -> (Vec<u32>, bool) {
    if conflicts.contains(&0) {
        return (Vec::new(), true);
    }
    if cap == 0 {
        return (Vec::new(), false);
    }
    let mut acc = vec![0u32];
    let mut complete = true;
    for &edge in conflicts {
        let mut next = Vec::new();
        for h in acc {
            if h & edge != 0 {
                next.push(h);
            } else {
                next.extend(bits(edge).map(|i| h | (1 << i)));
            }
        }
        next.sort_unstable_by_key(|x| (x.count_ones(), *x));
        next.dedup();
        acc = Vec::new();
        for h in next {
            // An accepted subset already meets all the edges.
            if acc.iter().any(|&m| m & !h == 0) {
                continue;
            }
            if acc.len() == cap {
                complete = false;
                break;
            }
            acc.push(h);
        }
    }
    acc.retain(|&h| bits(h).all(|i| conflicts.iter().any(|&edge| edge & h == 1 << i)));
    (acc, complete)
}

#[derive(Clone, Debug)]
pub struct Threshold {
    pub label: String,
    metric: String,
    unit: Option<String>,
    cut: Rat,
    less: bool,
    strict: bool,
}

impl Threshold {
    pub(crate) fn touches(&self, entity: &str, metrics: &[String], dim: &units::Dim) -> bool {
        if let Some(unit) = &self.unit
            && !units::parse_unit(unit).is_ok_and(|u| &u.dim == dim)
        {
            return false;
        }
        let entity = name_key(entity);
        let needle = format!(" {} ", self.metric);
        metrics.iter().any(|metric| {
            format!(" {metric} ").contains(&needle)
                || format!(" {entity} {metric} ").contains(&needle)
        })
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let invalid = || format!("invalid threshold {text:?}, expected metric>=number [unit]");
        let (i, op) = text
            .match_indices(['<', '>', '≥', '≤'])
            .next()
            .ok_or_else(invalid)?;
        let metric = name_key(&text[..i]);
        let tail = text[i + op.len()..].trim_start();
        let strict = matches!(op, ">" | "<") && !tail.starts_with('=');
        let literal = tail.strip_prefix('=').unwrap_or(tail).trim();
        let Ok(CellValue::Measure { unit, lo, hi }) = units::parse_measure(literal) else {
            return Err(invalid());
        };
        if lo != hi || metric.is_empty() || literal.contains(['<', '>', '=', '≤', '≥']) {
            return Err(invalid());
        }
        let cut = BoxQ::literal(literal, unit.as_deref().unwrap_or("1"), false)
            .and_then(BoxQ::mid)
            .map_err(|_| invalid())?;
        Ok(Self {
            label: text.trim().to_owned(),
            metric,
            unit,
            cut,
            less: matches!(op, "<" | "≤"),
            strict,
        })
    }
}

#[derive(Clone)]
struct Test {
    var: usize,
    limit: Option<usize>,
    cut: BoxQ,
    less: bool,
    strict: bool,
    label: String,
}

impl Test {
    fn decision(&self, ranges: &[Option<BoxQ>]) -> Sign3 {
        let Some(value) = ranges[self.var] else {
            return Sign3::Uncertain;
        };
        let Some(cut) = self.limit.map_or(Some(self.cut), |i| ranges[i]) else {
            return Sign3::Uncertain;
        };
        let (a, b) = if self.less {
            (cut, value)
        } else {
            (value, cut)
        };
        if a.lo
            .cmp_checked(b.hi)
            .is_ok_and(|ord| ord.is_gt() || !self.strict && ord.is_eq())
        {
            Sign3::Holds
        } else if a
            .hi
            .cmp_checked(b.lo)
            .is_ok_and(|ord| ord.is_lt() || self.strict && ord.is_eq())
        {
            Sign3::Fails
        } else {
            Sign3::Uncertain
        }
    }
}

#[derive(Clone)]
struct Reading {
    var: usize,
    scale: Rat,
    nonnegative: bool,
}

#[derive(Default)]
struct Problem {
    vars: usize,
    suspects: Vec<Suspect>,
    readings: BTreeMap<usize, Reading>,
    rows: Vec<Row>,
    // Withdrawing any necessary premise invalidates the conditional row.
    conditions: BTreeMap<usize, BTreeSet<usize>>,
    conflicts: Vec<Vec<usize>>,
    tests: Vec<Test>,
}

fn active(group: usize, removed: u32) -> bool {
    group == FIXED || group < 32 && removed & (1 << group) == 0
}

impl Problem {
    fn retained(&self, removed: u32) -> Vec<Row> {
        self.rows
            .iter()
            .filter(|r| {
                active(r.group, removed)
                    && self
                        .conditions
                        .get(&r.group)
                        .is_none_or(|groups| groups.iter().all(|&g| active(g, removed)))
            })
            .cloned()
            .collect()
    }

    /// A successful check returns either a feasible point (None) or a fresh
    /// conflict drawn exclusively from independently replayed dual support.
    fn check(
        &self,
        removed: u32,
        budget: &mut usize,
        cache: &mut BTreeMap<u32, Option<u32>>,
    ) -> Checked<Option<u32>> {
        if let Some(hit) = cache.get(&removed) {
            return Ok(*hit);
        }
        *budget = budget.checked_sub(1).ok_or(Stop::Limit)?;
        let rows = self.retained(removed);
        let answer = match certify::solve_support(self.vars, &rows) {
            Phase::Point(p) if certify::verify_point(self.vars, &rows, &p) => None,
            Phase::Empty(d) if certify::verify_dual(self.vars, &rows, &d) => {
                let mut edge = 0;
                for (j, _) in d.weights {
                    let group = rows[j].group;
                    if group != FIXED {
                        edge |= 1u32 << group;
                    }
                    for &p in self.conditions.get(&group).into_iter().flatten() {
                        edge |= 1u32 << p;
                    }
                }
                Some(edge)
            }
            Phase::Unknown(stop) => return Err(stop),
            _ => return Err(Stop::Invalid),
        };
        cache.insert(removed, answer);
        Ok(answer)
    }

    fn materialize(&self, removed: u32) -> Checked<World> {
        let rows = self.retained(removed);
        let ranges = enclose(self.vars, &rows)?;
        let mut implied = Vec::new();
        let mut excluded_by = None;
        for i in bits(removed) {
            let Some(m) = self.readings.get(&i) else {
                continue;
            };
            if let Some(v) = ranges[m.var] {
                implied.push((i, v.div(BoxQ::point(m.scale))?));
                if m.nonnegative
                    && v.hi.n < 0
                    && let Suspect::Value { slot, .. } = &self.suspects[i]
                {
                    excluded_by = Some(format!("{slot} cannot be negative"));
                }
            }
        }
        Ok(World {
            removed,
            implied,
            excluded_by,
            decision: self.tests.iter().map(|t| t.decision(&ranges)).collect(),
        })
    }

    fn enumerate(self, budget: &mut usize) -> Worlds {
        let start = *budget;
        let mut cache = BTreeMap::new();
        let mut complete = self.suspects.len() <= MAX_SUSPECTS
            && self.vars <= certify::MAX_VARS
            && self
                .rows
                .iter()
                .all(|r| r.group == FIXED || r.group < self.suspects.len());
        let mut edges = Vec::new();
        if complete {
            let all = (1u32 << self.suspects.len()) - 1;
            for edge in &self.conflicts {
                if edge.iter().any(|&i| i >= self.suspects.len()) {
                    complete = false;
                    break;
                }
                // Candidate minimality cannot reveal a missing world. A bad
                // seed could exclude it before the first feasibility check.
                // Replay the seed alone (plus structural rows), keeping only
                // independently verified support within the same check cap.
                let keep = edge.iter().fold(0u32, |mask, &g| mask | (1 << g));
                match self.check(all & !keep, budget, &mut cache) {
                    Ok(Some(support)) if !edges.contains(&support) => edges.push(support),
                    Ok(_) => {}
                    Err(_) => {
                        complete = false;
                        break;
                    }
                }
            }
        }
        let mut worlds = Vec::new();
        if complete {
            'refine: loop {
                let (sets, all) = hitting_sets(&edges, MAX_WORLDS);
                complete &= all;
                for h in sets {
                    if worlds.iter().any(|w: &World| w.removed == h) {
                        continue;
                    }
                    match self.check(h, budget, &mut cache) {
                        Ok(Some(edge)) => {
                            if edge == 0 {
                                break 'refine;
                            }
                            if edges.contains(&edge) {
                                complete = false;
                                break 'refine;
                            }
                            edges.push(edge);
                            continue 'refine;
                        }
                        Ok(None) => {}
                        Err(_) => {
                            complete = false;
                            break 'refine;
                        }
                    }
                    // A removal is irreducible iff restoring each single
                    // suspect makes the retained system infeasible again.
                    for i in bits(h) {
                        if !matches!(self.check(h & !(1 << i), budget, &mut cache), Ok(Some(_))) {
                            complete = false;
                            break 'refine;
                        }
                    }
                    if worlds.len() == MAX_WORLDS {
                        complete = false;
                        break 'refine;
                    }
                    match self.materialize(h) {
                        Ok(w) => worlds.push(w),
                        Err(_) => {
                            complete = false;
                            break 'refine;
                        }
                    }
                }
                break;
            }
        }
        worlds.sort_by_key(|w| (w.removed.count_ones(), w.removed));
        let mut grouped = BTreeMap::<Vec<Sign3>, Vec<usize>>::new();
        for (i, w) in worlds
            .iter()
            .enumerate()
            .filter(|(_, w)| w.excluded_by.is_none())
        {
            grouped.entry(w.decision.clone()).or_default().push(i);
        }
        let classes = grouped
            .into_iter()
            .map(|(decision, members)| DecisionClass { decision, members })
            .collect();
        let mut out = Worlds {
            suspects: self.suspects,
            worlds,
            complete,
            classes,
            next_check: String::new(),
            thresholds: self.tests.into_iter().map(|t| t.label).collect(),
            checks: start - *budget,
        };
        out.next_check = out.minimax();
        out
    }
}

/// Public linear checker. Row groups index suspects, FIXED denotes a hard
/// condition. The supplied conflicts are seeds, not assumed certificates.
pub fn solve(suspects: Vec<Suspect>, vars: usize, rows: Vec<Row>, conflicts: &[u32]) -> Worlds {
    let p = Problem {
        suspects,
        vars,
        rows,
        conflicts: conflicts.iter().map(|&m| bits(m).collect()).collect(),
        ..Default::default()
    };
    p.enumerate(&mut { MAX_CHECKS })
}

/// Outward interval propagation. Unknown bounds stay unknown. A simplex
/// point is never treated as the unique range of a missing observation.
fn enclose(n: usize, rows: &[Row]) -> Checked<Vec<Option<BoxQ>>> {
    let mut limits = vec![[None::<Rat>; 2]; n];
    for _ in 0..=n {
        let mut changed = false;
        for row in rows {
            for (at, &(j, c)) in row.a.iter().enumerate().filter(|(_, (_, c))| c.n != 0) {
                let mut rhs = row.b;
                let mut bounded = true;
                for (k, &(i, b)) in row.a.iter().enumerate() {
                    if k == at || b.n == 0 {
                        continue;
                    }
                    let Some(edge) = limits[i][usize::from(b.n < 0)] else {
                        bounded = false;
                        break;
                    };
                    rhs = rhs.sub(b.mul(edge)?)?;
                }
                if !bounded {
                    continue;
                }
                let value = rhs.div(c)?;
                let edge = &mut limits[j][usize::from(c.n > 0)];
                if edge.is_none_or(|x| {
                    value
                        .cmp_checked(x)
                        .is_ok_and(|o| if c.n > 0 { o.is_lt() } else { o.is_gt() })
                }) {
                    *edge = Some(value);
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    limits
        .into_iter()
        .map(|[lo, hi]| match (lo, hi) {
            (Some(a), Some(b)) => BoxQ::new(a, b).map(Some),
            _ => Ok(None),
        })
        .collect()
}

impl Worlds {
    pub fn viable(&self) -> usize {
        self.worlds
            .iter()
            .filter(|w| w.excluded_by.is_none())
            .count()
    }

    pub fn prediction(&self, w: &World, i: usize) -> Option<BoxQ> {
        let Suspect::Value { value, .. } = self.suspects.get(i)? else {
            return None;
        };
        if active(i, w.removed) {
            Some(*value)
        } else {
            w.implied.iter().find_map(|&(j, v)| (i == j).then_some(v))
        }
    }

    fn minimax(&self) -> String {
        if !self.complete {
            return "Enumeration stopped. No decisive check certified.".into();
        }
        if self.thresholds.is_empty() {
            return NO_THRESHOLD.into();
        }
        if self.classes.is_empty() {
            return "No viable repair was found.".into();
        }
        if self.classes.len() == 1 {
            return if self.classes[0].decision.contains(&Sign3::Uncertain) {
                "The threshold remains unresolved.".into()
            } else {
                "The decision does not depend on this conflict.".into()
            };
        }
        if let Some((i, worst)) = self.minimax_reading()
            && let Suspect::Value { slot, .. } = &self.suspects[i]
        {
            return if worst == 1 {
                format!("Check the {slot} reading. At most one decision class remains.")
            } else {
                format!("Check the {slot} reading. At most {worst} decision classes remain.")
            };
        }
        "No single check settles this.".to_owned()
    }

    /// The view uses the same observable as the minimax recommendation.
    pub(crate) fn minimax_reading(&self) -> Option<(usize, usize)> {
        if !self.complete || self.classes.len() < 2 || self.thresholds.is_empty() {
            return None;
        }
        let mut best = self.classes.len();
        let mut next = None;
        for (i, suspect) in self.suspects.iter().enumerate() {
            let Suspect::Value { .. } = suspect else {
                continue;
            };
            let possibilities: Vec<_> = self
                .worlds
                .iter()
                .filter(|w| w.excluded_by.is_none())
                .map(|w| (self.prediction(w, i), &w.decision))
                .collect();
            // For closed intervals a worst overlap occurs at an endpoint.
            // An unbounded prediction is compatible with every outcome.
            let worst = possibilities
                .iter()
                .filter_map(|(v, _)| *v)
                .flat_map(|v| [v.lo, v.hi])
                .map(|x| {
                    possibilities
                        .iter()
                        .filter(|(v, _)| v.is_none_or(|b| b.contains(x) != Ok(false)))
                        .map(|(_, d)| *d)
                        .collect::<BTreeSet<_>>()
                        .len()
                })
                .max()
                .unwrap_or(self.classes.len());
            if worst < best {
                best = worst;
                next = Some((i, worst));
            }
        }
        next
    }
}

#[derive(Clone)]
struct Field {
    metric: String,
    entity: EntityId,
    unit: String,
    scale: Rat,
}

#[derive(Default)]
struct Assembly {
    problem: Problem,
    groups: BTreeMap<MeasurementId, usize>,
    fields: BTreeMap<usize, Field>,
    results: BTreeSet<usize>,
    premises: BTreeMap<String, usize>,
}

impl Assembly {
    fn variable(&mut self) -> usize {
        let i = self.problem.vars;
        self.problem.vars += 1;
        i
    }
    fn suspect(&mut self, s: Suspect) -> usize {
        let i = self.problem.suspects.len();
        self.problem.suspects.push(s);
        i
    }
    fn amount(
        &mut self,
        s: &State,
        analysis: &Analysis<'_>,
        slot: &Slot,
        ids: &[MeasurementId],
        var: usize,
        bounds: BoxQ,
    ) -> Checked<usize> {
        let measurements = ids.iter().filter_map(|id| s.measurements.get(id));
        let m = measurements.clone().next().ok_or(Stop::Missing)?;
        let unit = analysis.index.quotient.effective_unit(m);
        let scale = unit_scale(unit)?;
        self.fields.entry(var).or_insert_with(|| Field {
            metric: slot.metric.clone(),
            entity: slot.entity.clone(),
            unit: unit.to_owned(),
            scale,
        });
        let statements = measurements
            .map(|x| x.statement.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let group = self.suspect(Suspect::Value {
            slot: format!("{} [{}]", quantity::label(s, slot), unit),
            value: bounds.div(BoxQ::point(scale))?,
            statements,
        });
        self.problem.readings.insert(
            group,
            Reading {
                var,
                scale,
                nonnegative: false,
            },
        );
        self.problem.rows.extend(Row::bounds(var, bounds, group)?);
        for id in ids {
            self.groups.insert(id.clone(), group);
        }
        Ok(group)
    }

    fn collect(s: &State, a: &Analysis<'_>, shared: &BTreeSet<&str>) -> Checked<Self> {
        let mut graph = Self::default();
        let wanted: BTreeSet<_> = a
            .balances
            .findings
            .iter()
            .filter_map(|f| f.proof.as_ref())
            .flat_map(|p| &p.variables)
            .chain(a.gauge.conflicts.iter().flat_map(|c| &c.measurements))
            .chain(a.balances.thresholds.iter().flat_map(|(x, y)| [x, y]))
            .collect();
        let partitions: BTreeMap<_, _> = a
            .slot_pressure
            .iter()
            .flat_map(|p| {
                p.values
                    .iter()
                    .flat_map(move |g| g.measurements.iter().map(move |id| (id, p)))
            })
            .collect();
        for (k, rows) in &a.index.slots {
            let Some(first) = rows.first() else { continue };
            let partition = partitions.get(&first.m.id);
            if !rows.iter().any(|r| wanted.contains(&r.m.id))
                && !partition.is_some_and(|p| p.pressure.tension_items > 0)
            {
                continue;
            }
            let var = graph.variable();
            if let Some(p) = partition {
                let mut suspects = Vec::with_capacity(p.values.len());
                for value in &p.values {
                    let g = graph.amount(s, a, k, &value.measurements, var, value.value)?;
                    suspects.push(g);
                }
                if suspects.len() > MAX_SUSPECTS {
                    // The common variable already connects these readings.
                    // Keep the component visible without allocating a quadratic
                    // list of seeds for an enumeration we cannot start.
                    graph.problem.conflicts.push(suspects);
                } else {
                    for (i, &g) in suspects.iter().enumerate() {
                        for &other in &suspects[..i] {
                            graph.problem.conflicts.push(vec![other, g]);
                        }
                    }
                }
            } else if let Some(value) = first.exact {
                graph.amount(s, a, k, std::slice::from_ref(&first.m.id), var, value)?;
            }
        }
        for f in &a.balances.findings {
            let Some(p) = &f.proof else { continue };
            if !p.verify() {
                return Err(Stop::Invalid);
            }
            let groups = p
                .variables
                .iter()
                .map(|id| graph.groups.get(id).copied().ok_or(Stop::Missing))
                .collect::<Checked<Vec<_>>>()?;
            let vars: Vec<_> = groups
                .iter()
                .map(|g| graph.problem.readings[g].var)
                .collect();
            for &i in &p.nonnegative {
                if let Some(r) = graph.problem.readings.get_mut(&groups[i]) {
                    r.nonnegative = true;
                }
            }
            let mut owners = BTreeMap::new();
            for l in &p.laws {
                graph.results.insert(vars[l.result]);
                if owners.contains_key(&l.group) {
                    continue;
                }
                let group = graph.suspect(Suspect::Law {
                    title: l.title.clone(),
                    passport: l.passport.clone(),
                });
                // Only the same explicit bridge is shared across findings.
                // Identical wording of two local assumptions is not evidence
                // that withdrawing one should also withdraw the other.
                let extra = f
                    .assumptions
                    .iter()
                    .filter(|note| !p.laws.iter().any(|law| law.premise.as_ref() == Some(*note)));
                for premise in l.premise.iter().chain(extra) {
                    let condition = if let Some(&g) = graph.premises.get(premise) {
                        g
                    } else {
                        let g = graph.suspect(Suspect::Premise(premise.clone()));
                        if shared.contains(premise.as_str()) {
                            graph.premises.insert(premise.clone(), g);
                        }
                        g
                    };
                    graph
                        .problem
                        .conditions
                        .entry(group)
                        .or_default()
                        .insert(condition);
                }
                owners.entry(l.group).or_insert(group);
                // Rows are in proof order: bounds first, then one inequality
                // or two opposite directions for each licensed law.
            }
            let mut mapped = Vec::new();
            for (j, row) in p.rows.iter().enumerate() {
                if j < 2 * vars.len() {
                    mapped.push(groups[j / 2]);
                    continue;
                }
                let g = *owners.get(&row.group).ok_or(Stop::Invalid)?;
                mapped.push(g);
                graph.problem.rows.push(Row::new(
                    row.a.iter().map(|&(i, q)| (vars[i], q)).collect(),
                    row.b,
                    g,
                ));
            }
            // Only the exact dual support seeds the search. Other laws in
            // the connected component remain active in all rechecks.
            let mut edge = BTreeSet::new();
            for &(i, _) in &p.iis.dual.weights {
                let group = mapped[i];
                edge.insert(group);
                edge.extend(
                    graph
                        .problem
                        .conditions
                        .get(&group)
                        .into_iter()
                        .flatten()
                        .copied(),
                );
            }
            graph.problem.conflicts.push(edge.into_iter().collect());
        }
        graph.gauges(a)?;
        for (x, y) in &a.balances.thresholds {
            if let (Some(g), Some(h)) = (graph.groups.get(x), graph.groups.get(y)) {
                let var = graph.problem.readings[g].var;
                let limit = graph.problem.readings[h].var;
                graph.problem.tests.push(Test {
                    var,
                    limit: Some(limit),
                    cut: BoxQ::ZERO,
                    less: true,
                    strict: false,
                    label: format!(
                        "{} <= {}",
                        graph.fields[&var].metric, graph.fields[&limit].metric
                    ),
                });
            }
        }
        Ok(graph)
    }

    fn gauges(&mut self, a: &Analysis<'_>) -> Checked<()> {
        let mut vertices = BTreeMap::new();
        for c in &a.gauge.conflicts {
            for (id, &(from, to, _)) in c.measurements.iter().zip(&c.factors) {
                if from == 0
                    && let Some(g) = self.groups.get(id)
                {
                    vertices.insert(to, self.problem.readings[g].var);
                }
            }
        }
        for c in &a.gauge.conflicts {
            if c.factors.iter().all(|e| e.0 == 0) {
                continue;
            }
            let mut edge = BTreeSet::new();
            let mut normalized = true;
            let mut local = BTreeSet::new();
            for (id, &(from, to, factor)) in c.measurements.iter().zip(&c.factors) {
                let g = *self.groups.get(id).ok_or(Stop::Missing)?;
                edge.insert(g);
                if from == 0 {
                    normalized = false;
                    continue;
                }
                let x = *vertices.entry(from).or_insert_with(|| self.variable());
                let y = *vertices.entry(to).or_insert_with(|| self.variable());
                local.extend([x, y]);
                // lo*x <= y <= hi*x. The factor is never recomputed from logs.
                self.problem.rows.push(Row::new(
                    vec![(x, factor.lo), (y, Rat::NEG_ONE)],
                    Rat::ZERO,
                    g,
                ));
                self.problem.rows.push(Row::new(
                    vec![(y, Rat::ONE), (x, factor.hi.neg()?)],
                    Rat::ZERO,
                    g,
                ));
                if let Some(note) = c.assumptions.first() {
                    let p = self.suspect(Suspect::Premise(note.clone()));
                    self.problem.conditions.entry(g).or_default().insert(p);
                    edge.insert(p);
                }
            }
            // For an unanchored homogeneous cycle, zero is not an admissible
            // scale. Fix its arbitrary scale without selecting a reading.
            if normalized && !local.iter().any(|v| self.fields.contains_key(v)) {
                self.problem.rows.push(Row::new(
                    local.into_iter().map(|v| (v, Rat::NEG_ONE)).collect(),
                    Rat::NEG_ONE,
                    FIXED,
                ));
            }
            self.problem.conflicts.push(edge.into_iter().collect());
        }
        Ok(())
    }

    fn threshold(&mut self, t: &Threshold) {
        let eligible = |f: &Field| {
            t.unit.as_ref().is_none_or(|unit|
            matches!((units::parse_unit(unit),units::parse_unit(&f.unit)),(Ok(a),Ok(b)) if a.dim==b.dim))
        };
        let mut matches: Vec<_> = self
            .fields
            .iter()
            .filter(|(_, f)| eligible(f) && f.metric == t.metric)
            .collect();
        if matches.is_empty() {
            matches = self
                .fields
                .iter()
                .filter(|(_, f)| {
                    eligible(f) && format!(" {} ", f.metric).contains(&format!(" {} ", t.metric))
                })
                .collect();
        }
        // A closing series may contain the previous close as its opening.
        // Only the unique result of the witnessed balance is the current close.
        if matches.len() > 1 {
            let results: Vec<_> = matches
                .iter()
                .copied()
                .filter(|(v, _)| self.results.contains(v))
                .collect();
            if results.len() == 1
                && matches.iter().all(|(_, f)| {
                    f.entity == results[0].1.entity && f.metric == results[0].1.metric
                })
            {
                matches = results;
            }
        }
        let [(&var, f)] = matches[..] else { return };
        let Ok(cut) = t.cut.mul(if t.unit.is_some() { Rat::ONE } else { f.scale }) else {
            return;
        };
        self.problem.tests.push(Test {
            var,
            limit: None,
            cut: BoxQ::point(cut),
            less: t.less,
            strict: t.strict,
            label: t.label.clone(),
        });
    }
}

/// Connectivity is over both row variables and suspects. This also keeps
/// unrelated components separate when two thresholds use the same unit.
fn components(p: Problem) -> Vec<Problem> {
    let offset = p.suspects.len();
    let mut parent: Vec<_> = (0..offset + p.vars).collect();
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let mut link = |a: usize, b: usize| {
        let x = root(&mut parent, a);
        let y = root(&mut parent, b);
        parent[x.max(y)] = x.min(y);
    };
    for r in &p.rows {
        if let Some(&(j, _)) = r.a.first() {
            if r.group != FIXED {
                link(r.group, offset + j);
            }
            for &(i, _) in &r.a {
                link(offset + j, offset + i);
            }
        }
    }
    for (&g, conditions) in &p.conditions {
        for &condition in conditions {
            link(g, condition);
        }
    }
    for edge in &p.conflicts {
        if let Some(&first) = edge.first() {
            for &g in edge {
                link(first, g);
            }
        }
    }
    for t in &p.tests {
        if let Some(v) = t.limit {
            link(offset + t.var, offset + v);
        }
    }
    let mut parts = BTreeMap::<usize, Problem>::new();
    let mut local = vec![0usize; parent.len()];
    for (i, suspect) in p.suspects.into_iter().enumerate() {
        let part = parts.entry(root(&mut parent, i)).or_default();
        local[i] = part.suspects.len();
        part.suspects.push(suspect);
    }
    for (i, v) in local.iter_mut().enumerate().skip(offset) {
        let part = parts.entry(root(&mut parent, i)).or_default();
        *v = part.vars;
        part.vars += 1;
    }
    for (group, mut r) in p.readings {
        let part = parts.entry(root(&mut parent, group)).or_default();
        r.var = local[offset + r.var];
        part.readings.insert(local[group], r);
    }
    for mut row in p.rows {
        let id = if row.group == FIXED {
            let Some(&(i, _)) = row.a.first() else {
                continue;
            };
            offset + i
        } else {
            row.group
        };
        let part = parts.entry(root(&mut parent, id)).or_default();
        if row.group != FIXED {
            row.group = local[row.group];
        }
        for (i, _) in &mut row.a {
            *i = local[offset + *i];
        }
        part.rows.push(row);
    }
    for (g, h) in p.conditions {
        parts
            .entry(root(&mut parent, g))
            .or_default()
            .conditions
            .insert(local[g], h.into_iter().map(|j| local[j]).collect());
    }
    for edge in p.conflicts {
        if let Some(&i) = edge.first() {
            parts
                .entry(root(&mut parent, i))
                .or_default()
                .conflicts
                .push(edge.iter().map(|&j| local[j]).collect());
        }
    }
    for mut t in p.tests {
        let part = parts.entry(root(&mut parent, offset + t.var)).or_default();
        t.var = local[offset + t.var];
        t.limit = t.limit.map(|v| local[offset + v]);
        part.tests.push(t);
    }
    parts
        .into_values()
        .filter(|x| !x.conflicts.is_empty())
        .collect()
}

pub(crate) fn from_analysis(
    s: &State,
    a: &Analysis<'_>,
    thresholds: &[Threshold],
) -> Result<Vec<Worlds>, String> {
    with_premises(s, a, thresholds, &BTreeSet::new())
}

pub(crate) fn with_premises(
    s: &State,
    a: &Analysis<'_>,
    thresholds: &[Threshold],
    shared: &BTreeSet<&str>,
) -> Result<Vec<Worlds>, String> {
    let mut assembly = Assembly::collect(s, a, shared)
        .map_err(|e| format!("could not replay the supporting equations ({e:?})"))?;
    for threshold in thresholds {
        assembly.threshold(threshold);
    }
    let comps = components(assembly.problem);
    if comps.is_empty() {
        return Ok(Vec::new());
    }
    // M3: Order-independent equal share per component while enforcing the global MAX_CHECKS ceiling.
    let per_component = (MAX_CHECKS / comps.len()).max(1);
    let mut remaining = MAX_CHECKS;
    Ok(comps
        .into_iter()
        .map(|p| {
            let mut share = per_component.min(remaining);
            let out = p.enumerate(&mut share);
            remaining = remaining.saturating_sub(out.checks);
            out
        })
        .collect())
}

pub fn compute(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
    thresholds: &[Threshold],
) -> Result<Vec<Worlds>, String> {
    let a = crate::gates::analysis(s, scope, texts)?;
    from_analysis(s, &a, thresholds)
}

/// Rows are worlds, columns are actions. Costs and losses use the same units.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ActionModel {
    pub actions: Vec<String>,
    pub loss: Vec<Vec<Rat>>,
    pub epsilon: Rat,
}

impl ActionModel {
    pub fn regrets(&self) -> Checked<Vec<Vec<Rat>>> {
        if self.actions.is_empty()
            || self.actions.len() > 32
            || self.actions.iter().collect::<BTreeSet<_>>().len() != self.actions.len()
        {
            return Err(Stop::Invalid);
        }
        self.loss
            .iter()
            .map(|row| {
                if row.len() != self.actions.len() || row.iter().any(|v| !v.valid()) {
                    return Err(Stop::Invalid);
                }
                let best = row.iter().copied().try_fold(row[0], Rat::min)?;
                row.iter().map(|&v| v.sub(best)).collect()
            })
            .collect()
    }

    pub fn acceptable(&self) -> Checked<Vec<u32>> {
        if !self.epsilon.valid() || self.epsilon.n < 0 {
            return Err(Stop::Invalid);
        }
        self.regrets()?
            .iter()
            .map(|row| {
                row.iter().enumerate().try_fold(0u32, |set, (i, &r)| {
                    Ok(if r.cmp_checked(self.epsilon)?.is_gt() {
                        set
                    } else {
                        set | (1 << i)
                    })
                })
            })
            .collect()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PassiveTest {
    pub id: String,
    pub label: String,
    pub cost: Rat,
    /// Every possible outcome, including a common refusal where applicable.
    pub outcomes_by_world: Vec<BTreeSet<usize>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CutPlan {
    pub minimal_conflicts: Vec<u32>,
    pub selected_tests: Vec<String>,
    pub total_cost: Rat,
    pub baseline_regret: Rat,
    pub post_regret: Rat,
    pub net_value: Rat,
    pub abstain: bool,
}

fn world_mask(n: usize) -> Option<u32> {
    match n {
        1..=32 => Some(u32::MAX >> (32 - n)),
        _ => None,
    }
}

const MAX_DECISION_CONFLICTS: usize = 256;
const MAX_COVER_PLANS: usize = 512;

fn decision_conflicts_bounded(acceptable: &[u32]) -> Option<Vec<u32>> {
    let all = world_mask(acceptable.len())?;
    let actions = acceptable.iter().fold(0, |a, b| a | b);
    if actions == 0 {
        return Some(bits(all).map(|i| 1 << i).collect());
    }
    let rejecting: Vec<_> = bits(actions)
        .map(|j| {
            bits(all)
                .filter(|&i| acceptable[i] & (1 << j) == 0)
                .fold(0, |mask, i| mask | (1 << i))
        })
        .collect();
    let (sets, complete) = hitting_sets(&rejecting, MAX_DECISION_CONFLICTS);
    complete.then_some(sets)
}

/// A world set has no common action iff it hits the rejecting worlds of
/// *each* action. This dualization also handles singleton and higher-order
/// conflicts. World masks, like the repair masks above, have 32 bits.
pub fn decision_conflicts(acceptable: &[u32]) -> Vec<u32> {
    decision_conflicts_bounded(acceptable).unwrap_or_default()
}

fn regret(mask: u32, rows: &[Vec<Rat>]) -> Checked<Rat> {
    let mut best: Option<Rat> = None;
    for (action, _) in rows[0].iter().enumerate() {
        let worst = bits(mask).try_fold(Rat::ZERO, |r, i| r.max(rows[i][action]))?;
        best = Some(best.map_or(Ok(worst), |b| b.min(worst))?);
    }
    best.ok_or(Stop::Invalid)
}

impl PassiveTest {
    fn cells(&self, n: usize) -> Checked<Vec<u32>> {
        if self.outcomes_by_world.len() != n
            || self.outcomes_by_world.iter().any(BTreeSet::is_empty)
            || self.id.is_empty()
            || !self.cost.valid()
            || self.cost.n < 0
        {
            return Err(Stop::Invalid);
        }
        let mut answers = BTreeMap::new();
        for (w, outcomes) in self.outcomes_by_world.iter().enumerate() {
            for &answer in outcomes {
                *answers.entry(answer).or_insert(0) |= 1 << w;
            }
        }
        Ok(answers.into_values().collect())
    }

    /// Worst-case value for this observation alone, including refusal.
    pub fn net_value(&self, regrets: &[Vec<Rat>]) -> Checked<Rat> {
        let all = validate_regrets(regrets)?;
        let worst = self
            .cells(regrets.len())?
            .into_iter()
            .try_fold(Rat::ZERO, |r, cell| r.max(regret(cell, regrets)?))?;
        regret(all, regrets)?.sub(worst)?.sub(self.cost)
    }
}

fn validate_regrets(rows: &[Vec<Rat>]) -> Checked<u32> {
    let all = world_mask(rows.len()).ok_or(Stop::Limit)?;
    if rows[0].is_empty()
        || rows[0].len() > 32
        || rows
            .iter()
            .any(|row| row.len() != rows[0].len() || row.iter().any(|r| !r.valid() || r.n < 0))
    {
        return Err(Stop::Invalid);
    }
    Ok(all)
}

/// Retain maximal answer cells. A subset can have neither more regret
/// nor a conflict absent from its superset, even after further tests.
fn refine(cells: &[u32], outcomes: &[u32]) -> Vec<u32> {
    let mut next: Vec<_> = cells
        .iter()
        .flat_map(|&cell| outcomes.iter().map(move |&o| cell & o).filter(|&v| v != 0))
        .collect();
    next.sort_unstable_by_key(|&v| (std::cmp::Reverse(v.count_ones()), v));
    let mut maximal = Vec::new();
    for cell in next {
        if !maximal.iter().any(|&other| cell & other == cell) {
            maximal.push(cell);
        }
    }
    maximal
}

fn cheaper(a: &(Rat, Vec<String>), b: &(Rat, Vec<String>)) -> Checked<bool> {
    Ok(a.0
        .cmp_checked(b.0)?
        .then(a.1.len().cmp(&b.1.len()))
        .then(a.1.cmp(&b.1))
        .is_lt())
}

fn cover(
    all: u32,
    conflicts: &[u32],
    regrets: &[Vec<Rat>],
    tests: &[PassiveTest],
) -> Checked<Option<(Rat, Vec<String>, Rat)>> {
    let mut order: Vec<_> = tests.iter().collect();
    order.sort_by_key(|t| &t.id);
    if order.windows(2).any(|p| p[0].id == p[1].id) {
        return Err(Stop::Invalid);
    }
    let mut plans = BTreeMap::from([(vec![all], (Rat::ZERO, Vec::new()))]);
    // Dynamic programming over possible families of joint answer cells.
    // Equivalent partitions need only the cheapest prefix. This avoids
    // any bit limit on the number of available questions.
    for test in order {
        let outcomes = test.cells(regrets.len())?;
        let cuts: Vec<_> = conflicts
            .iter()
            .copied()
            .filter(|&c| !outcomes.iter().any(|&o| c & o == c))
            .collect();
        if cuts.is_empty() {
            continue;
        }
        let mut additions = Vec::new();
        for (cells, (cost, chosen)) in &plans {
            if !cuts
                .iter()
                .any(|&c| cells.iter().any(|&cell| c & cell == c))
            {
                continue;
            }
            let mut ids = chosen.clone();
            ids.push(test.id.clone());
            additions.push((refine(cells, &outcomes), (cost.add(test.cost)?, ids)));
        }
        for (key, candidate) in additions {
            if let Some(prev) = plans.get(&key)
                && !cheaper(&candidate, prev)?
            {
                continue;
            }
            plans.insert(key, candidate);
            if plans.len() > MAX_COVER_PLANS {
                return Err(Stop::Limit);
            }
        }
    }
    let mut best: Option<(Rat, Vec<String>, Rat)> = None;
    for (cells, (cost, ids)) in plans {
        if conflicts
            .iter()
            .any(|&c| cells.iter().any(|&cell| c & cell == c))
        {
            continue;
        }
        let post = cells
            .iter()
            .try_fold(Rat::ZERO, |r, &cell| r.max(regret(cell, regrets)?))?;
        if let Some((paid, names, worst)) = &best
            && !cost
                .cmp_checked(*paid)?
                .then(post.cmp_checked(*worst)?)
                .then(ids.len().cmp(&names.len()))
                .then(ids.cmp(names))
                .is_lt()
        {
            continue;
        }
        best = Some((cost, ids, post));
    }
    Ok(best)
}

/// An abstention implements the no-test policy (zero spend and zero net
/// gain). Invalid shapes, arithmetic stops and incomplete covers fail closed.
pub fn plan_decision_cut(
    worlds_count: usize,
    acceptable: &[u32],
    regrets: &[Vec<Rat>],
    tests: &[PassiveTest],
) -> CutPlan {
    let mut plan = CutPlan {
        minimal_conflicts: vec![],
        selected_tests: vec![],
        total_cost: Rat::ZERO,
        baseline_regret: Rat::ZERO,
        post_regret: Rat::ZERO,
        net_value: Rat::ZERO,
        abstain: true,
    };
    let Ok(all) = validate_regrets(regrets) else {
        return plan;
    };
    if worlds_count != acceptable.len()
        || worlds_count != regrets.len()
        || acceptable
            .iter()
            .any(|&row| row & !world_mask(regrets[0].len()).unwrap_or(0) != 0)
    {
        return plan;
    }
    let Ok(baseline) = regret(all, regrets) else {
        return plan;
    };
    plan.baseline_regret = baseline;
    plan.post_regret = baseline;
    let Some(conflicts) = decision_conflicts_bounded(acceptable) else {
        return plan;
    };
    plan.minimal_conflicts = conflicts;
    if !plan.minimal_conflicts.is_empty()
        && let Ok(Some((cost, ids, post))) = cover(all, &plan.minimal_conflicts, regrets, tests)
        && let Ok(net) = baseline.sub(post).and_then(|gain| gain.sub(cost))
        && net.n > 0
    {
        plan.selected_tests = ids;
        plan.total_cost = cost;
        plan.post_regret = post;
        plan.net_value = net;
        plan.abstain = false;
    }
    plan
}
