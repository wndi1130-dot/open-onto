//! Small deterministic arithmetic and qualitative sign propagation. No eval,
//! external functions, hidden model calls, or probabilistic interpretations.
use crate::{
    causal,
    model::*,
    units::{self, Interval, Quantity, UnitError, convert, parse_unit},
};
use std::collections::{BTreeMap, BTreeSet};

type Math<T> = Result<T, UnitError>;
fn invalid(why: &str) -> UnitError {
    UnitError::Parse(why.into())
}
fn quantity(lo: f64, hi: f64, unit: &str) -> Math<Quantity> {
    Ok(Quantity {
        v: Interval::new(lo, hi)?,
        unit: parse_unit(unit)?,
    })
}
fn in_unit(q: Quantity, unit: &str) -> Math<Quantity> {
    let mut target = parse_unit(unit)?;
    let v = convert(q.v, &q.unit, &target)?;
    target.approx |= q.unit.approx;
    Ok(Quantity { v, unit: target })
}

fn precedence(op: char) -> u8 {
    match op {
        '+' | '-' => 1,
        '*' | '/' => 2,
        '~' => 3,
        _ => 0,
    }
}
fn reduce(values: &mut Vec<Quantity>, op: char) -> Math<()> {
    let right = values.pop().ok_or_else(|| invalid("missing operand"))?;
    if op == '~' {
        values.push(Quantity {
            v: Interval::new(-right.v.hi, -right.v.lo)?,
            unit: right.unit,
        });
    } else {
        let left = values.pop().ok_or_else(|| invalid("missing operand"))?;
        values.push(left.calculate(op, &right)?);
    }
    Ok(())
}

fn unit_start(c: char) -> bool {
    c.is_alphabetic() || matches!(c, '₩' | '€' | '$' | '%' | 'µ')
}
fn unit_prefix(text: &str) -> usize {
    let mut end = 0;
    let mut it = text.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        if unit_start(c)
            || (i > 0 && c.is_ascii_digit())
            || c == '_'
            || (i > 0 && matches!(c, '/' | '·') && it.peek().is_some_and(|(_, n)| unit_start(*n)))
            || (i > 0 && c == '^')
            || (i > 0 && c == '-' && text[..i].ends_with('^'))
        {
            end = i + c.len_utf8();
        } else {
            break;
        }
    }
    end
}

/// Iterative shunting-yard parser. A bracketed reference can contain spaces,
/// punctuation or a hyphen. Outside brackets, '-' always means subtraction.
pub fn evaluate(expr: &str, mut lookup: impl FnMut(&str) -> Math<Quantity>) -> Math<Quantity> {
    if expr.len() > 8192 {
        return Err(invalid("expression too long"));
    }
    let mut rest = expr.trim();
    let mut values = Vec::new();
    let mut ops = Vec::new();
    let mut operand = true;
    while !rest.is_empty() {
        let ch = rest
            .chars()
            .next()
            .ok_or_else(|| invalid("empty expression"))?;
        match ch {
            '(' if operand => {
                ops.push('(');
                rest = &rest[1..];
            }
            ')' if !operand => {
                loop {
                    let op = ops
                        .pop()
                        .ok_or_else(|| invalid("unmatched closing parenthesis"))?;
                    if op == '(' {
                        break;
                    }
                    reduce(&mut values, op)?;
                }
                rest = &rest[1..];
            }
            '+' | '-' if operand => {
                if ch == '-' {
                    ops.push('~');
                }
                rest = &rest[1..];
            }
            '+' | '-' | '*' | '/' if !operand => {
                while let Some(&top) = ops.last() {
                    if precedence(top) < precedence(ch) {
                        break;
                    }
                    ops.pop();
                    reduce(&mut values, top)?;
                }
                ops.push(ch);
                operand = true;
                rest = &rest[1..];
            }
            '0'..='9' | '.' if operand => {
                let (number, n) = units::number_prefix(rest).ok_or(UnitError::NotFinite)?;
                rest = rest[n..].trim_start();
                let u = unit_prefix(rest);
                values.push(quantity(number, number, &rest[..u])?);
                rest = &rest[u..];
                operand = false;
            }
            '[' if operand => {
                let (key, tail) = rest[1..]
                    .split_once(']')
                    .ok_or_else(|| invalid("unclosed reference"))?;
                values.push(lookup(key.trim())?);
                rest = tail;
                operand = false;
            }
            c if operand && (c.is_alphabetic() || c == '_') => {
                let n = rest
                    .find(|x: char| !(x.is_alphanumeric() || x == '_'))
                    .unwrap_or(rest.len());
                let key = &rest[..n];
                if ["nan", "inf", "infinity"]
                    .iter()
                    .any(|x| key.eq_ignore_ascii_case(x))
                {
                    return Err(UnitError::NotFinite);
                }
                values.push(lookup(key)?);
                rest = &rest[n..];
                operand = false;
            }
            _ => return Err(invalid("unexpected character or missing operator")),
        }
        rest = rest.trim_start();
    }
    if operand {
        return Err(invalid("missing operand"));
    }
    while let Some(op) = ops.pop() {
        if op == '(' {
            return Err(invalid("unclosed parenthesis"));
        }
        reduce(&mut values, op)?;
    }
    if values.len() != 1 {
        return Err(invalid("invalid expression"));
    }
    values.pop().ok_or_else(|| invalid("empty expression"))
}

pub fn eval(expr: &str) -> Math<Quantity> {
    evaluate(expr, |key| Err(UnitError::UnknownVar(key.into())))
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct IdentityCheck {
    pub calculated: Quantity,
    pub expected: Option<Quantity>,
    pub difference: Option<Interval>,
    pub error_percent: Option<f64>,
}

pub fn check(expr: &str, against: Option<&str>) -> Math<IdentityCheck> {
    let (lhs, rhs) = if let Some((l, r)) = expr.split_once('=').or_else(|| expr.split_once(" vs "))
    {
        if against.is_some() {
            return Err(invalid("duplicate reference value"));
        }
        (l, Some(r))
    } else {
        (expr, against)
    };
    let mut calculated = eval(lhs)?;
    let expected = rhs.map(eval).transpose()?;
    let mut difference = None;
    let mut error_percent = None;
    if let Some(target) = &expected {
        calculated.v = convert(calculated.v, &calculated.unit, &target.unit)?;
        calculated.unit = target.unit.clone();
        let delta = calculated.v.minus(target.v)?;
        difference = Some(delta);
        if target.v.lo != 0. {
            let pct = (delta.lo / target.v.lo).abs() * 100.;
            if !pct.is_finite() {
                return Err(UnitError::NotFinite);
            }
            error_percent = Some(pct);
        }
    }
    Ok(IdentityCheck {
        calculated,
        expected,
        difference,
        error_percent,
    })
}

type Key = (ItemId, ItemId);
struct Evaluator<'a> {
    state: &'a State,
    overrides: BTreeMap<Key, &'a Cell>,
    stack: BTreeSet<Key>,
    cache: BTreeMap<Key, Math<Quantity>>,
}
impl<'a> Evaluator<'a> {
    fn new(state: &'a State, overrides: &'a [Cell]) -> Self {
        Self {
            state,
            overrides: overrides
                .iter()
                .map(|c| ((c.option.clone(), c.criterion.clone()), c))
                .collect(),
            stack: BTreeSet::new(),
            cache: BTreeMap::new(),
        }
    }
    fn cell(&mut self, option: &ItemId, criterion: &ItemId) -> Math<Quantity> {
        let key = (option.clone(), criterion.clone());
        if let Some(value) = self.cache.get(&key) {
            return value.clone();
        }
        // L5: do NOT cache depth-overflow errors so evaluation order never changes results.
        if self.stack.len() >= 32 {
            return Err(invalid("circular or excessively deep formula"));
        }
        if !self.stack.insert(key.clone()) {
            return Err(invalid("circular or excessively deep formula"));
        }
        let result = self.resolve(&key);
        self.stack.remove(&key);
        // Only cache non-depth results so a node evaluated near depth 32 doesn't poison shallow callers.
        if !matches!(&result, Err(UnitError::Parse(msg)) if msg.contains("excessively deep")) {
            self.cache.insert(key, result.clone());
        }
        result
    }
    fn resolve(&mut self, key: &Key) -> Math<Quantity> {
        let s = self.state;
        let (option, criterion) = key;
        let crit = s
            .criteria
            .get(criterion)
            .ok_or_else(|| UnitError::UnknownVar(criterion.to_string()))?;
        let target = crit.unit.as_deref().unwrap_or("");
        let cell = self
            .overrides
            .get(key)
            .copied()
            .or_else(|| s.cells.get(key));
        let bound = s.formulas.get(&(criterion.clone(), Some(option.clone())));
        let q = if let Some(f) = bound
            && !self.overrides.contains_key(key)
        {
            self.formula(f)?
        } else {
            match &cell
                .ok_or_else(|| UnitError::UnknownVar(criterion.to_string()))?
                .value
            {
                CellValue::Number { v } => quantity(*v, *v, target)?,
                CellValue::Rating { v } => quantity(f64::from(*v), f64::from(*v), target)?,
                CellValue::Measure { lo, hi, unit } => {
                    quantity(*lo, *hi, unit.as_deref().unwrap_or(target))?
                }
                CellValue::Formula { expr } => evaluate(expr, |name| self.reference(option, name))?,
                _ => return Err(UnitError::UnknownVar(criterion.to_string())),
            }
        };
        in_unit(q, target)
    }
    fn reference(&mut self, option: &ItemId, name: &str) -> Math<Quantity> {
        let s = self.state;
        let inquiry = &s
            .items
            .get(option)
            .ok_or_else(|| UnitError::UnknownVar(option.to_string()))?
            .inquiry;
        let mut choices = s
            .items
            .values()
            .filter(|it| &it.inquiry == inquiry && s.criteria.contains_key(&it.id));
        let id = if let Some(item) = choices.clone().find(|it| it.id.as_str() == name) {
            item.id.clone()
        } else {
            let mut matching = choices
                .by_ref()
                .filter(|it| it.text.trim().eq_ignore_ascii_case(name));
            let item = matching
                .next()
                .ok_or_else(|| UnitError::UnknownVar(name.into()))?;
            if matching.next().is_some() {
                return Err(invalid("ambiguous criterion name; use id"));
            }
            item.id.clone()
        };
        self.cell(option, &id)
    }
    fn formula(&mut self, f: &Formula) -> Math<Quantity> {
        let result = evaluate(&f.expr, |key| match f.vars.get(key) {
            Some(VarBinding::Const { lo, hi, unit, .. }) => quantity(*lo, *hi, unit),
            Some(VarBinding::Cell { option, criterion }) => self.cell(option, criterion),
            None => self.reference(
                f.option
                    .as_ref()
                    .ok_or_else(|| UnitError::UnknownVar(key.into()))?,
                key,
            ),
        })?;
        in_unit(result, &f.out_unit)
    }
}
pub fn evaluate_formula(state: &State, formula: &Formula, overrides: &[Cell]) -> Math<Quantity> {
    Evaluator::new(state, overrides).formula(formula)
}
pub fn evaluate_cell(
    state: &State,
    option: &ItemId,
    criterion: &ItemId,
    overrides: &[Cell],
) -> Math<Quantity> {
    Evaluator::new(state, overrides).cell(option, criterion)
}

/// Resolve every computed cell once for this ranking, including what-if edits.
/// An unresolved historic formula keeps the full uncertainty interval.
pub fn resolved_cells(s: &State, overrides: &[Cell]) -> Vec<Cell> {
    let mut ev = Evaluator::new(s, overrides);
    let keys: BTreeSet<_> = s
        .cells
        .values()
        .chain(overrides)
        .filter(|c| matches!(c.value, CellValue::Formula { .. }))
        .map(|c| (c.option.clone(), c.criterion.clone()))
        .chain(
            s.formulas
                .keys()
                .filter_map(|(crit, opt)| Some((opt.clone()?, crit.clone()))),
        )
        .collect();
    keys.into_iter()
        .filter_map(|key| {
            let (option, criterion) = &key;
            let chosen = ev
                .overrides
                .get(&key)
                .copied()
                .or_else(|| s.cells.get(&key));
            if ev
                .overrides
                .get(&key)
                .is_some_and(|c| !matches!(c.value, CellValue::Formula { .. }))
            {
                return None;
            }
            let value = match ev.cell(option, criterion) {
                Ok(q) => CellValue::Measure {
                    lo: q.v.lo,
                    hi: q.v.hi,
                    unit: s.criteria.get(criterion).and_then(|c| c.unit.clone()),
                },
                Err(_) => CellValue::Unknown,
            };
            Some(Cell {
                option: option.clone(),
                criterion: criterion.clone(),
                value,
                statement: chosen.and_then(|c| c.statement.clone()),
            })
        })
        .collect()
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Propagation {
    pub entity: EntityId,
    pub name: String,
    pub direction: &'static str,
    pub hops: usize,
    pub independent_clusters: usize,
    pub cluster_labels: Vec<String>,
    pub crux: bool,
    pub evidence: Vec<StatementId>,
    pub positive_path: Vec<StatementId>,
    pub negative_path: Vec<StatementId>,
}

#[derive(Clone, Default)]
struct Reach {
    clusters: BTreeSet<SourceId>,
    evidence: BTreeSet<StatementId>,
    witness: Vec<StatementId>,
}
impl Reach {
    fn merge(&mut self, other: &Self) {
        self.clusters.extend(other.clusters.iter().cloned());
        self.evidence.extend(other.evidence.iter().cloned());
        if self.witness.is_empty() {
            self.witness.clone_from(&other.witness);
        }
    }
}
pub(crate) type Graph<'a> = BTreeMap<&'a EntityId, Vec<&'a causal::Edge>>;
pub(crate) fn graph(edges: &[causal::Edge]) -> Graph<'_> {
    let mut by_src = Graph::new();
    for e in edges {
        by_src.entry(&e.from).or_default().push(e);
    }
    by_src
}

/// Two simple paths of at most four links from `origin` to `target` whose signs disagree.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct OpposedPair {
    pub origin: EntityId,
    pub target: EntityId,
    pub positive_path: Vec<StatementId>,
    pub negative_path: Vec<StatementId>,
}

/// Up to three representative walk prefixes that end in one `(vertex, sign)` state.
#[derive(Clone, Copy, Default)]
struct Prefixes {
    len: usize,
    /// Interior vertices before the end vertex, then the arcs walked.
    rows: [([usize; 2], [usize; 3]); 3],
}
impl Prefixes {
    fn iter(&self) -> impl Iterator<Item = &([usize; 2], [usize; 3])> {
        self.rows[..self.len].iter()
    }
    fn push(&mut self, row: ([usize; 2], [usize; 3])) {
        if let Some(slot) = self.rows.get_mut(self.len) {
            *slot = row;
            self.len += 1;
        }
    }
    /// Two-link prefixes: three distinct middle vertices are enough, because the rest of a
    /// four-link path rules out at most two of them.
    fn offer_middle(&mut self, a: usize, arcs: [usize; 3]) {
        if !self.iter().any(|(v, _)| v[0] == a) {
            self.push(([a, a], arcs));
        }
    }
    /// Three-link prefixes: one more vertex follows, so a new pair `{a, b}` is useful only if it
    /// avoids some vertex that every stored pair contains. At most three pairs survive.
    fn offer_pair(&mut self, pair: [usize; 2], arcs: [usize; 3]) {
        let useful = self.len == 0
            || self.rows[0].0.iter().any(|v| {
                self.rows[..self.len].iter().all(|(p, _)| p.contains(v)) && !pair.contains(v)
            });
        if useful {
            self.push((pair, arcs));
        }
    }
}

/// Every opposed `(origin, target)` pair, exactly as simple-path enumeration would find them.
///
/// `dp_pos[v]` and `dp_neg[v]` hold the first witness path of each sign. A plain walk DP would
/// report false pairs on balancing loops, so each state keeps the few prefixes needed to decide
/// whether a simple path exists. Work per origin is a constant number of passes over the arcs,
/// O(|V| * |E|) overall, with no expansion budget and therefore no truncation.
pub(crate) fn opposed_pairs(graph: &Graph<'_>) -> Vec<OpposedPair> {
    struct Arc<'a> {
        to: usize,
        sign: usize, // 0 = promotes, 1 = inhibits
        statement: &'a StatementId,
    }
    let ids: Vec<&EntityId> = graph
        .iter()
        .flat_map(|(from, out)| std::iter::once(*from).chain(out.iter().map(|e| &e.to)))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let at: BTreeMap<&EntityId, usize> = ids.iter().enumerate().map(|(i, id)| (*id, i)).collect();
    let mut arcs: Vec<Arc<'_>> = Vec::new();
    let mut adjacent: Vec<Vec<usize>> = vec![Vec::new(); ids.len()];
    for (from, out) in graph {
        let f = at[from];
        let mut seen = BTreeSet::new();
        for e in out {
            let sign = match e.sign {
                Some(Polarity::Promotes) => 0,
                Some(Polarity::Inhibits) => 1,
                None => continue, // an unsigned link can never witness a sign
            };
            let to = at[&e.to];
            if to != f && seen.insert((to, sign)) {
                adjacent[f].push(arcs.len());
                arcs.push(Arc {
                    to,
                    sign,
                    statement: &e.statement,
                });
            }
        }
    }

    let n = ids.len();
    let mut found = Vec::new();
    for origin in 0..n {
        if adjacent[origin].is_empty() {
            continue;
        }
        let mut dp_pos: Vec<Option<([usize; 4], usize)>> = vec![None; n];
        let mut dp_neg: Vec<Option<([usize; 4], usize)>> = vec![None; n];
        let mut open = 2 * (n - 1); // (target, sign) states without a witness
        let mut record = |v: usize, sign: usize, path: [usize; 4], len: usize| {
            let slot = if sign == 0 {
                &mut dp_pos[v]
            } else {
                &mut dp_neg[v]
            };
            if slot.is_none() {
                *slot = Some((path, len));
                open -= 1;
            }
            open == 0
        };
        // The closure returns `true` once every target has both signs; nothing is left to learn.
        let search = |record: &mut dyn FnMut(usize, usize, [usize; 4], usize) -> bool| -> bool {
            for &e1 in &adjacent[origin] {
                if record(arcs[e1].to, arcs[e1].sign, [e1, 0, 0, 0], 1) {
                    return true;
                }
            }
            let mut two = vec![[Prefixes::default(); 2]; n];
            for &e1 in &adjacent[origin] {
                let a = arcs[e1].to;
                for &e2 in &adjacent[a] {
                    let (b, sign) = (arcs[e2].to, arcs[e1].sign ^ arcs[e2].sign);
                    if b == origin {
                        continue;
                    }
                    two[b][sign].offer_middle(a, [e1, e2, 0]);
                    if record(b, sign, [e1, e2, 0, 0], 2) {
                        return true;
                    }
                }
            }
            // Witnesses first: on a dense graph three links settle every target, and the larger
            // table of three-link prefixes is never needed.
            for (b, states) in two.iter().enumerate() {
                for (s2, prefixes) in states.iter().enumerate() {
                    if prefixes.len == 0 {
                        continue;
                    }
                    for &e3 in &adjacent[b] {
                        let Arc { to: c, sign, .. } = arcs[e3];
                        if c == origin {
                            continue;
                        }
                        if let Some((_, [e1, e2, _])) = prefixes.iter().find(|(v, _)| v[0] != c)
                            && record(c, s2 ^ sign, [*e1, *e2, e3, 0], 3)
                        {
                            return true;
                        }
                    }
                }
            }
            let mut three = vec![[Prefixes::default(); 2]; n];
            for (b, states) in two.iter().enumerate() {
                for (s2, prefixes) in states.iter().enumerate() {
                    for &e3 in &adjacent[b] {
                        let Arc { to: c, sign, .. } = arcs[e3];
                        if c == origin {
                            continue;
                        }
                        for (via, [e1, e2, _]) in prefixes.iter().filter(|(v, _)| v[0] != c) {
                            three[c][s2 ^ sign].offer_pair([via[0], b], [*e1, *e2, e3]);
                        }
                    }
                }
            }
            for (c, states) in three.iter().enumerate() {
                for (s3, prefixes) in states.iter().enumerate() {
                    for &e4 in &adjacent[c] {
                        let (t, sign) = (arcs[e4].to, s3 ^ arcs[e4].sign);
                        if t == origin {
                            continue;
                        }
                        if let Some((_, [e1, e2, e3])) =
                            prefixes.iter().find(|(pair, _)| !pair.contains(&t))
                            && record(t, sign, [*e1, *e2, *e3, e4], 4)
                        {
                            return true;
                        }
                    }
                }
            }
            false
        };
        search(&mut record);
        let statements = |(path, len): ([usize; 4], usize)| {
            path[..len]
                .iter()
                .map(|&e| arcs[e].statement.clone())
                .collect::<Vec<_>>()
        };
        for (target, id) in ids.iter().enumerate() {
            if let (Some(p), Some(q)) = (dp_pos[target], dp_neg[target]) {
                found.push(OpposedPair {
                    origin: ids[origin].clone(),
                    target: (*id).clone(),
                    positive_path: statements(p),
                    negative_path: statements(q),
                });
            }
        }
    }
    found
}

/// Opposed causal readings of a vault (see [`OpposedPair`]).
pub fn opposed(s: &State, scope: Option<&InquiryId>) -> Vec<OpposedPair> {
    opposed_pairs(&graph(&causal::edges(s, scope)))
}

pub(crate) fn propagate_graph(
    s: &State,
    graph: &Graph<'_>,
    origin: &EntityId,
    up: bool,
) -> Vec<Propagation> {
    // M6: track simple-path visited nodes per walk (up to 4 hops, bounded expansion budget)
    // so a single balancing cycle never creates a false pair of opposite-sign paths.
    const MAX_EXPANSIONS: usize = 20_000;
    let mut reached = BTreeMap::<EntityId, (usize, BTreeMap<i8, Reach>)>::new();
    let mut stack: Vec<(Vec<EntityId>, i8, Reach)> = vec![(
        vec![origin.clone()],
        if up { 1i8 } else { -1i8 },
        Reach::default(),
    )];
    let mut expansions = 0usize;
    let mut truncated = false;
    while let Some((visited, sign, past)) = stack.pop() {
        let hop = visited.len(); // next hop count (1..=4)
        if hop > 4 {
            continue;
        }
        let Some(node) = visited.last() else {
            continue;
        };
        for edge in graph.get(node).into_iter().flatten() {
            expansions += 1;
            if expansions > MAX_EXPANSIONS {
                truncated = true;
                break;
            }
            if visited.contains(&edge.to) {
                continue;
            }
            let next_sign = match edge.sign {
                Some(Polarity::Promotes) => sign,
                Some(Polarity::Inhibits) => -sign,
                None => 0,
            };
            let mut path = past.clone();
            path.witness.push(edge.statement.clone());
            path.evidence.insert(edge.statement.clone());
            path.clusters.extend(edge.clusters.iter().cloned());
            let entry = reached
                .entry(edge.to.clone())
                .or_insert_with(|| (hop, BTreeMap::new()));
            if hop < entry.0 {
                entry.0 = hop;
            }
            entry.1.entry(next_sign).or_default().merge(&path);
            if hop < 4 {
                let mut next_visited = visited.clone();
                next_visited.push(edge.to.clone());
                stack.push((next_visited, next_sign, path));
            }
        }
        if truncated {
            break;
        }
    }
    let mut result = Vec::new();
    for (entity, (hops, paths)) in reached {
        let pos = paths.get(&1);
        let neg = paths.get(&-1);
        let direction = if truncated || paths.len() != 1 || paths.contains_key(&0) {
            "ambiguous"
        } else if pos.is_some() {
            "+"
        } else {
            "-"
        };
        let mut proof = Reach::default();
        for reach in paths.values() {
            proof.merge(reach);
        }
        result.push(Propagation {
            name: causal::name(s, &entity).into(),
            entity,
            direction,
            hops,
            independent_clusters: proof.clusters.len(),
            cluster_labels: causal::cluster_labels(s, &proof.clusters),
            crux: pos.is_some() && neg.is_some(),
            evidence: proof.evidence.into_iter().collect(),
            positive_path: pos.map(|p| p.witness.clone()).unwrap_or_default(),
            negative_path: neg.map(|p| p.witness.clone()).unwrap_or_default(),
        });
    }
    result.sort_by_key(|p| p.hops);
    result
}

pub fn propagate(s: &State, entity: &str, dir: &str) -> Result<Vec<Propagation>, String> {
    let up = match dir {
        "up" => true,
        "down" => false,
        _ => return Err("expected up or down".into()),
    };
    let arcs = causal::edges(s, None);
    let canon = crate::state::canonical_entities(s).0;
    let id = EntityId(entity.to_owned());
    let origin = if s.entities.contains_key(&id) || arcs.iter().any(|a| a.from == id || a.to == id)
    {
        canon.get(&id).cloned().unwrap_or(id)
    } else {
        let mut matches = s
            .entities
            .values()
            .filter(|e| e.name.trim().to_lowercase() == entity.trim().to_lowercase())
            .map(|e| canon.get(&e.id).unwrap_or(&e.id))
            .collect::<BTreeSet<_>>();
        if matches.len() > 1 {
            return Err("ambiguous entity name; use id".into());
        }
        matches.pop_first().cloned().ok_or("unknown entity")?
    };
    Ok(propagate_graph(s, &graph(&arcs), &origin, up))
}
