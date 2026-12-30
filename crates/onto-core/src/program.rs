//! Checked, finite execution of the licensed equations in one pinned ledger.
//! Observations of an output constrain the base, never an intervention on it.
use crate::{
    balance,
    conservation::{Analysis, Comparison},
    gates::{self, Gate},
    horizon::within,
    model::*,
    quantity::{self, Slot},
    rat::{BoxQ, Checked, Rat, Stop},
    store::sha256_hex,
    units,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

pub type Var = u32;
pub type GuardId = String;
pub type GateId = String;
pub type LeafId = String;
pub const MAX_CERTIFICATE_BYTES: usize = 16 * 1024 * 1024;
const MAX_RULES: usize = 16384;
const MAX_SYMBOLS: usize = 32;
const MAX_REGIMES: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Op {
    Observe(LeafId, BoxQ),
    Parameter(BoxQ),
    Affine(Vec<(Var, Rat)>, Rat),
    Product(Var, Var),
    Quotient(Var, Var),
    Lag { previous: Var, ticks: u16 },
    Select { guard: GuardId, yes: Var, no: Var },
}

impl Op {
    pub fn inputs(&self) -> Vec<Var> {
        match self {
            Self::Observe(..) | Self::Parameter(_) => vec![],
            Self::Affine(xs, _) => xs.iter().map(|t| t.0).collect(),
            Self::Product(a, b) | Self::Quotient(a, b) => vec![*a, *b],
            Self::Lag { previous, .. } => vec![*previous],
            Self::Select { yes, no, .. } => vec![*yes, *no],
        }
    }
    fn same(&self, guards: &BTreeMap<GuardId, bool>) -> Vec<Var> {
        match self {
            Self::Lag { .. } => vec![],
            Self::Select { guard, yes, no } => vec![if guards.get(guard) == Some(&true) {
                *yes
            } else {
                *no
            }],
            _ => self.inputs(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Rule {
    Defines { to: Var, op: Op, license: String },
    Equals(Var, Var),
    AtMost(Var, Var),
    AtLeast(Var, Var),
    Needs(GateId, Vec<Var>),
    SignOnly { from: Var, to: Var, sign: i8 },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Query {
    #[default]
    Base,
    Do(Var, BoxQ),
    Shift(Var, BoxQ),
    Regime(GuardId, bool),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Leaf {
    pub var: Var,
    pub measurement: MeasurementId,
    pub statement: StatementId,
    pub entity: EntityId,
    pub metric: String,
    pub label: String,
    pub period: String,
    pub unit: String,
    pub raw: String,
    pub bounds: BoxQ,
    pub quantum: Option<Rat>,
    pub evidence: Vec<Evidence>,
    pub origins: BTreeSet<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Premise {
    pub rule: usize,
    pub cost: u8,
    pub reason: String,
    pub statements: Vec<StatementId>,
    pub origins: BTreeSet<String>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct TrustedAssumptions {
    pub cost_0: Vec<Leaf>,
    pub cost_1_plus: Vec<Premise>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct WorldProgram {
    pub rules: Vec<Rule>,
    pub names: BTreeMap<Var, String>,
    pub trusted_assumptions: TrustedAssumptions,
    /// Base observations displaced by a directed definition.
    pub observed_outputs: BTreeMap<Var, BoxQ>,
    pub strict: BTreeSet<usize>,
    pub guard_values: BTreeMap<GuardId, bool>,
    pub limitations: Vec<String>,
    pub licenses: BTreeMap<usize, Vec<StatementId>>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Contact {
    pub increment: Rat,
    pub binding: Vec<usize>,
    pub active: Vec<usize>,
}

/// Exact first contact on a fixed affine face. Each row is a - b*t >= 0.
pub fn tip(rows: &[(Rat, Rat)]) -> Checked<Option<Contact>> {
    if rows.is_empty() {
        return Err(Stop::Missing);
    }
    let mut best: Option<Rat> = None;
    for &(a, b) in rows {
        if !a.valid() || !b.valid() || a.n < 0 {
            return Err(Stop::Invalid);
        }
        if b.n > 0 {
            let t = a.div(b)?;
            best = Some(if let Some(x) = best { x.min(t)? } else { t });
        }
    }
    let Some(t) = best else { return Ok(None) };
    let mut active = vec![];
    let mut binding = vec![];
    for (i, &(a, b)) in rows.iter().enumerate() {
        let slack = a.sub(b.mul(t)?)?;
        if slack.n < 0 {
            return Err(Stop::Invalid);
        }
        if slack.n == 0 {
            active.push(i);
            if b.n > 0 {
                binding.push(i);
            }
        }
    }
    Ok(Some(Contact {
        increment: t,
        binding,
        active,
    }))
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct TippingPoint {
    pub variable: Var,
    pub level: Rat,
    pub increment: Rat,
    pub binding: Vec<usize>,
    pub active: Vec<usize>,
    pub holds_at_contact: bool,
    /// A conditional calculation on explicit printed scalar levels only.
    pub reported_levels: bool,
    pub guards: BTreeMap<GuardId, bool>,
    pub statements: Vec<StatementId>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Constraint {
    pub rule: usize,
    pub slack: BoxQ,
    pub holds: Option<bool>,
    pub strict: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Default)]
pub struct Execution {
    pub guards: BTreeMap<GuardId, bool>,
    pub base: BTreeMap<Var, BoxQ>,
    pub values: BTreeMap<Var, BoxQ>,
    pub deltas: BTreeMap<Var, BoxQ>,
    pub recomputed: Vec<Var>,
    pub stops: BTreeMap<Var, Stop>,
    pub base_constraints: Vec<Constraint>,
    pub constraints: Vec<Constraint>,
    pub crossed_thresholds: Vec<usize>,
    pub open_gates: Vec<GateId>,
    pub base_conflicts: Vec<Var>,
    pub complete: bool,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Vacuity {
    pub rule: usize,
    pub reason: String,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Trace {
    pub executions: Vec<Execution>,
    pub tipping_points: Vec<TippingPoint>,
    pub reported_scenario: Option<Execution>,
    pub vacuous_rules: Vec<Vacuity>,
    pub surviving_models: usize,
    pub complete: bool,
    pub shared_invariants: Vec<usize>,
    pub disagreement_axes: BTreeMap<Var, Vec<BoxQ>>,
    pub checked: bool,
}

// Symbol numbers are local to an execution. A replacement has a fresh
// symbol, whereas an additive shift keeps the old symbol and its coefficient.
#[derive(Clone, Debug)]
struct Form {
    constant: Rat,
    coeff: BTreeMap<u64, Rat>,
}
impl Form {
    fn constant(q: Rat) -> Self {
        Self {
            constant: q,
            coeff: BTreeMap::new(),
        }
    }
    fn accumulate(&mut self, other: &Self, k: Rat) -> Checked<()> {
        self.constant = self.constant.add(other.constant.mul(k)?)?;
        for (&i, &x) in &other.coeff {
            let c = self
                .coeff
                .get(&i)
                .copied()
                .unwrap_or(Rat::ZERO)
                .add(x.mul(k)?)?;
            if c.n == 0 {
                self.coeff.remove(&i);
            } else {
                self.coeff.insert(i, c);
            }
            if self.coeff.len() > MAX_SYMBOLS {
                return Err(Stop::Limit);
            }
        }
        Ok(())
    }
    fn bounds(&self, symbols: &BTreeMap<u64, BoxQ>) -> Checked<BoxQ> {
        self.coeff
            .iter()
            .try_fold(BoxQ::point(self.constant), |v, (i, &c)| {
                v.add(symbols.get(i).ok_or(Stop::Missing)?.scale(c)?)
            })
    }
}
#[derive(Clone, Debug)]
struct Value {
    bounds: BoxQ,
    form: Option<Form>,
}
impl Value {
    fn leaf(symbol: u64, bounds: BoxQ, symbols: &mut BTreeMap<u64, BoxQ>) -> Checked<Self> {
        if !bounds.valid() {
            return Err(Stop::Invalid);
        }
        let form = if bounds.lo == bounds.hi {
            Form::constant(bounds.lo)
        } else {
            symbols.insert(symbol, bounds);
            Form {
                constant: Rat::ZERO,
                coeff: BTreeMap::from([(symbol, Rat::ONE)]),
            }
        };
        Ok(Self {
            bounds,
            form: Some(form),
        })
    }
    fn linear<'a>(
        terms: impl IntoIterator<Item = (&'a Self, Rat)>,
        c: Rat,
        symbols: &BTreeMap<u64, BoxQ>,
    ) -> Checked<Self> {
        if !c.valid() {
            return Err(Stop::Invalid);
        }
        let mut form = Some(Form::constant(c));
        let mut outer = Ok(BoxQ::point(c));
        for (x, k) in terms {
            if !k.valid() {
                return Err(Stop::Invalid);
            }
            outer = outer.and_then(|a| a.add(x.bounds.scale(k)?));
            if let (Some(acc), Some(f)) = (&mut form, &x.form) {
                if acc.accumulate(f, k).is_err() {
                    form = None;
                }
            } else {
                form = None;
            }
        }
        if let Some(f) = &form
            && let Ok(bounds) = f.bounds(symbols)
        {
            return Ok(Self { bounds, form });
        }
        Ok(Self {
            bounds: outer?,
            form: None,
        })
    }
}

type Guards = BTreeMap<GuardId, bool>;
type Definitions<'a> = BTreeMap<Var, &'a Op>;
pub type History = BTreeMap<(u32, Var), BoxQ>;

// Tarjan with explicit DFS frames. Edges point to dependencies, so the
// completed components already have evaluation order. Lag is never Same.
fn components(defs: &Definitions<'_>, guards: &Guards) -> Vec<Vec<Var>> {
    let edges: BTreeMap<_, _> = defs.iter().map(|(&v, op)| (v, op.same(guards))).collect();
    let mut indices = BTreeMap::<Var, usize>::new();
    let mut low = BTreeMap::new();
    let mut stack = Vec::new();
    let mut live = BTreeSet::new();
    let mut out = Vec::new();
    for &start in defs.keys() {
        if indices.contains_key(&start) {
            continue;
        }
        let mut dfs = vec![(start, 0usize)];
        while let Some((v, i)) = dfs.pop() {
            if i == 0 {
                let n = indices.len();
                indices.insert(v, n);
                low.insert(v, n);
                stack.push(v);
                live.insert(v);
            }
            if let Some(&w) = edges[&v].get(i) {
                dfs.push((v, i + 1));
                if !defs.contains_key(&w) {
                    continue;
                }
                if !indices.contains_key(&w) {
                    dfs.push((w, 0));
                } else if live.contains(&w) {
                    low.insert(v, low[&v].min(indices[&w]));
                }
                continue;
            }
            if low[&v] == indices[&v] {
                let mut group = vec![];
                while let Some(w) = stack.pop() {
                    live.remove(&w);
                    group.push(w);
                    if w == v {
                        break;
                    }
                }
                out.push(group);
            }
            if let Some(&(p, _)) = dfs.last() {
                low.insert(p, low[&p].min(low[&v]));
            }
        }
    }
    out
}

#[derive(Clone, Default)]
struct Pass {
    values: BTreeMap<Var, Value>,
    symbols: BTreeMap<u64, BoxQ>,
    stops: BTreeMap<Var, Stop>,
    dirty: BTreeSet<Var>,
}
impl Pass {
    fn get(&self, v: Var) -> Checked<&Value> {
        self.values
            .get(&v)
            .ok_or_else(|| self.stops.get(&v).copied().unwrap_or(Stop::Missing))
    }
    fn eval(
        &mut self,
        to: Var,
        op: &Op,
        g: &Guards,
        tick: u32,
        history: &History,
    ) -> Checked<Value> {
        match op {
            Op::Parameter(b) | Op::Observe(_, b) => Value::leaf(to as u64, *b, &mut self.symbols),
            Op::Lag { previous, ticks } => {
                if *ticks == 0 {
                    return Err(Stop::Invalid);
                }
                let prior = tick.checked_sub(u32::from(*ticks)).ok_or(Stop::Missing)?;
                let b = *history.get(&(prior, *previous)).ok_or(Stop::Missing)?;
                Value::leaf(
                    (1 << 63) | (u64::from(prior) << 32) | u64::from(*previous),
                    b,
                    &mut self.symbols,
                )
            }
            Op::Select { guard, yes, no } => self
                .get(if *g.get(guard).ok_or(Stop::Missing)? {
                    *yes
                } else {
                    *no
                })
                .cloned(),
            Op::Affine(terms, c) => {
                let values = terms
                    .iter()
                    .map(|&(v, k)| Ok((self.get(v)?, k)))
                    .collect::<Checked<Vec<_>>>()?;
                Value::linear(values, *c, &self.symbols)
            }
            Op::Product(a, b) | Op::Quotient(a, b) => {
                let (x, y) = (self.get(*a)?, self.get(*b)?);
                let div = matches!(op, Op::Quotient(..));
                // Validate the divisor before *any* simplification.
                let bounds = if div {
                    x.bounds.div(y.bounds)?
                } else {
                    x.bounds.mul(y.bounds)?
                };
                if y.bounds.lo == y.bounds.hi {
                    let k = if div {
                        Rat::ONE.div(y.bounds.lo)?
                    } else {
                        y.bounds.lo
                    };
                    return Value::linear([(x, k)], Rat::ZERO, &self.symbols);
                }
                if !div && x.bounds.lo == x.bounds.hi {
                    return Value::linear([(y, x.bounds.lo)], Rat::ZERO, &self.symbols);
                }
                Ok(Value { bounds, form: None })
            }
        }
    }
    fn run(
        &mut self,
        defs: &Definitions<'_>,
        guards: &Guards,
        query: &Query,
        tick: u32,
        history: &History,
    ) -> Checked<()> {
        let base = matches!(query, Query::Base);
        self.dirty.clear();
        for component in components(defs, guards) {
            let v = component[0];
            let op = defs[&v];
            let changed = matches!(query,Query::Do(x,_)|Query::Shift(x,_) if *x==v);
            if !base
                && !changed
                && !component.iter().any(|w| {
                    let op = defs[w];
                    matches!((op,query),(Op::Select{guard,..},Query::Regime(id,_)) if id==guard)
                        || op.same(guards).iter().any(|x| self.dirty.contains(x))
                })
            {
                continue;
            }
            if component.len() > 1 || op.same(guards).contains(&v) {
                for x in component {
                    self.dirty.insert(x);
                    self.values.remove(&x);
                    self.stops.insert(x, Stop::Unlicensed);
                }
                continue;
            }
            self.dirty.insert(v);
            let res = match query {
                Query::Do(x, b) if *x == v => Value::leaf(1 << 62, *b, &mut self.symbols),
                Query::Shift(x, b) if *x == v => {
                    let delta = Value::leaf(1 << 62, *b, &mut self.symbols)?;
                    self.get(v).and_then(|old| {
                        Value::linear(
                            [(old, Rat::ONE), (&delta, Rat::ONE)],
                            Rat::ZERO,
                            &self.symbols,
                        )
                    })
                }
                _ => self.eval(v, op, guards, tick, history),
            };
            match res {
                Ok(x) => {
                    self.stops.remove(&v);
                    self.values.insert(v, x);
                }
                Err(e) => {
                    self.values.remove(&v);
                    self.stops.insert(v, e);
                }
            }
        }
        Ok(())
    }
    fn boxes(&self) -> BTreeMap<Var, BoxQ> {
        self.values.iter().map(|(&v, x)| (v, x.bounds)).collect()
    }
}

fn sides(rule: &Rule) -> Option<(Var, Var)> {
    match rule {
        Rule::Equals(a, b) | Rule::AtLeast(a, b) => Some((*a, *b)),
        Rule::AtMost(a, b) => Some((*b, *a)),
        _ => None,
    }
}
fn constraint(i: usize, r: &Rule, strict: bool, p: &Pass) -> Checked<Constraint> {
    let (a, b) = sides(r).ok_or(Stop::Invalid)?;
    let slack = Value::linear(
        [(p.get(a)?, Rat::ONE), (p.get(b)?, Rat::NEG_ONE)],
        Rat::ZERO,
        &p.symbols,
    )?
    .bounds;
    let holds = if matches!(r, Rule::Equals(..)) {
        if slack == BoxQ::ZERO {
            Some(true)
        } else if slack.sign() != 0 {
            Some(false)
        } else {
            None
        }
    } else if slack.lo.n > 0 || (!strict && slack.lo.n == 0) {
        Some(true)
    } else if slack.hi.n < 0 || (strict && slack.hi.n == 0) {
        Some(false)
    } else {
        None
    };
    Ok(Constraint {
        rule: i,
        slack,
        holds,
        strict,
    })
}

impl WorldProgram {
    pub fn new(rules: Vec<Rule>) -> Self {
        Self {
            rules,
            ..Self::default()
        }
    }
    pub fn define(&mut self, to: Var, op: Op, license: impl Into<String>) {
        self.rules.push(Rule::Defines {
            to,
            op,
            license: license.into(),
        });
    }
    fn definitions(&self) -> Checked<Definitions<'_>> {
        if self.rules.len() > MAX_RULES {
            return Err(Stop::Limit);
        }
        let mut defs = BTreeMap::new();
        for r in &self.rules {
            if let Rule::Defines { to, op, license } = r {
                if license.trim().is_empty() || defs.insert(*to, op).is_some() {
                    return Err(Stop::Invalid);
                }
                if matches!(op,Op::Affine(terms,_) if terms.len()>MAX_RULES) {
                    return Err(Stop::Limit);
                }
            }
        }
        Ok(defs)
    }
    pub fn resolve(&self, key: &str) -> Result<Var, String> {
        if let Ok(v) = key.parse::<Var>()
            && self.definitions().is_ok_and(|d| d.contains_key(&v))
        {
            return Ok(v);
        }
        let candidates: BTreeSet<_> = self
            .trusted_assumptions
            .cost_0
            .iter()
            .filter(|l| {
                l.measurement.as_str() == key
                    || l.metric.eq_ignore_ascii_case(key)
                    || l.label.eq_ignore_ascii_case(key)
            })
            .map(|l| l.var)
            .chain(
                self.names
                    .iter()
                    .filter_map(|(&v, n)| n.eq_ignore_ascii_case(key).then_some(v)),
            )
            .collect();
        if candidates.len() != 1 {
            return Err(format!(
                "unknown or ambiguous variable {key}, use its numeric variable or measurement ID"
            ));
        }
        candidates
            .first()
            .copied()
            .ok_or_else(|| "missing variable".to_string())
    }
    pub fn parse_query(&self, kind: &str, arg: &str) -> Result<Query, String> {
        let (name, raw) = arg.split_once('=').ok_or("expected NAME=VALUE")?;
        let (name, raw) = (name.trim(), raw.trim());
        if kind == "regime" {
            let on = match raw {
                "on" => true,
                "off" => false,
                _ => return Err("expected on or off".into()),
            };
            return Ok(Query::Regime(name.to_owned(), on));
        }
        let v = self.resolve(name)?;
        let parse = |s: &str| -> Checked<Rat> {
            if let Some((a, b)) = s.split_once('/') {
                Rat::decimal(a.trim())?.div(Rat::decimal(b.trim())?)
            } else {
                Rat::decimal(s.trim())
            }
        };
        let value = if let Some((a, b)) = raw
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .and_then(|s| s.split_once(','))
        {
            parse(a).and_then(|x| BoxQ::new(x, parse(b)?))
        } else {
            parse(raw).map(BoxQ::point)
        }
        .map_err(|e| format!("invalid rational input {e:?}"))?;
        match kind {
            "do" => Ok(Query::Do(v, value)),
            "shift" => Ok(Query::Shift(v, value)),
            _ => Err("unknown intervention".into()),
        }
    }
    fn guards(&self) -> BTreeSet<GuardId> {
        self.rules
            .iter()
            .filter_map(|r| match r {
                Rule::Defines {
                    op: Op::Select { guard, .. },
                    ..
                }
                | Rule::Needs(guard, _) => Some(guard.clone()),
                _ => None,
            })
            .collect()
    }
    fn constraints(&self, p: &Pass) -> (Vec<Constraint>, bool) {
        let mut complete = true;
        let rows = self
            .rules
            .iter()
            .enumerate()
            .filter(|(_, r)| sides(r).is_some())
            .filter_map(|(i, r)| {
                let c = constraint(i, r, self.strict.contains(&i), p);
                if !matches!(&c,Ok(row) if row.holds.is_some()) {
                    complete = false
                }
                c.ok()
            })
            .collect();
        (rows, complete)
    }

    pub fn execute(&self, query: Query) -> Checked<Execution> {
        self.execute_at(query, 0, &History::new())
    }
    pub fn execute_at(&self, query: Query, tick: u32, history: &History) -> Checked<Execution> {
        let defs = self.definitions()?;
        self.validate(&defs, &query)?;
        self.one(&defs, &self.guard_values, &query, tick, history)
            .map(|x| x.0)
    }
    fn validate(&self, defs: &Definitions<'_>, q: &Query) -> Checked<()> {
        match q {
            Query::Do(v, b) | Query::Shift(v, b) if !defs.contains_key(v) || !b.valid() => {
                Err(Stop::Invalid)
            }
            Query::Regime(g, _) if !self.guards().contains(g) => Err(Stop::Invalid),
            _ => Ok(()),
        }
    }
    fn one(
        &self,
        defs: &Definitions<'_>,
        guards: &Guards,
        q: &Query,
        tick: u32,
        history: &History,
    ) -> Checked<(Execution, Pass)> {
        let mut base = Pass::default();
        base.run(defs, guards, &Query::Base, tick, history)?;
        let (base_constraints, mut complete) = self.constraints(&base);
        let mut base_conflicts = vec![];
        for (&v, &b) in &self.observed_outputs {
            if !b.valid() {
                return Err(Stop::Invalid);
            }
            match base.get(v).and_then(|x| x.bounds.meet(b)) {
                Ok(None) => base_conflicts.push(v),
                Err(_) => complete = false,
                Ok(Some(_)) => {
                    // Overlap alone does not establish a simultaneous assignment.
                    if base.get(v)?.bounds != b && base.get(v)?.bounds.width()?.n != 0 {
                        complete = false;
                    }
                }
            }
        }
        let mut g = guards.clone();
        let mut after = base.clone();
        if let Query::Regime(id, on) = q {
            g.insert(id.clone(), *on);
        }
        if *q != Query::Base {
            after.run(defs, &g, q, tick, history)?;
        }
        let (constraints, known) = self.constraints(&after);
        complete &= known && base.stops.is_empty() && after.stops.is_empty();
        let mut deltas = BTreeMap::new();
        let mut stops = base.stops.clone();
        stops.extend(&after.stops);
        for (&v, x) in &after.values {
            if let Ok(y) = base.get(v) {
                let delta = if !after.dirty.contains(&v) || *q == Query::Base {
                    Ok(BoxQ::ZERO)
                } else {
                    Value::linear(
                        [(x, Rat::ONE), (y, Rat::NEG_ONE)],
                        Rat::ZERO,
                        &after.symbols,
                    )
                    .map(|z| z.bounds)
                };
                match delta {
                    Ok(b) => {
                        deltas.insert(v, b);
                    }
                    Err(e) => {
                        stops.insert(v, e);
                        complete = false;
                    }
                }
            }
        }
        let mut open_gates = vec![];
        for r in &self.rules {
            if let Rule::Needs(id, vs) = r {
                if vs.iter().any(|v| !after.values.contains_key(v)) {
                    complete = false;
                }
                if g.get(id) != Some(&true) {
                    open_gates.push(id.clone());
                    complete = false;
                }
            }
        }
        let crossed_thresholds = constraints
            .iter()
            .filter(|c| {
                !matches!(self.rules[c.rule], Rule::Equals(..))
                    && c.holds == Some(false)
                    && base_constraints
                        .iter()
                        .any(|b| b.rule == c.rule && b.holds == Some(true))
            })
            .map(|c| c.rule)
            .collect();
        let execution = Execution {
            guards: g,
            base: base.boxes(),
            values: after.boxes(),
            deltas,
            recomputed: after.dirty.into_iter().collect(),
            stops,
            base_constraints,
            constraints,
            crossed_thresholds,
            open_gates,
            base_conflicts,
            complete,
        };
        Ok((execution, base))
    }

    /// Enumerate only unresolved selectors. Gates are missing evidence,
    /// never free binary hypotheses that could be voted closed.
    pub fn run(&self, query: Query) -> Checked<Trace> {
        let defs = self.definitions()?;
        self.validate(&defs, &query)?;
        let unresolved: BTreeSet<_> = defs
            .values()
            .filter_map(|op| match op {
                Op::Select { guard, .. } if !self.guard_values.contains_key(guard) => Some(guard),
                _ => None,
            })
            .collect();
        let count = 1usize
            .checked_shl(unresolved.len() as u32)
            .ok_or(Stop::Limit)?;
        if count > MAX_REGIMES || count.saturating_mul(defs.len()) > 131072 {
            return Err(Stop::Limit);
        }
        let mut trace = Trace {
            complete: self.limitations.is_empty(),
            ..Trace::default()
        };
        let mut survivors = vec![];
        for mask in 0..count {
            let mut g = self.guard_values.clone();
            for (bit, id) in unresolved.iter().enumerate() {
                g.insert((*id).clone(), mask & (1 << bit) != 0);
            }
            let (execution, base) = self.one(&defs, &g, &query, 0, &History::new())?;
            let excluded = !execution.base_conflicts.is_empty()
                || execution
                    .base_constraints
                    .iter()
                    .any(|c| c.holds == Some(false));
            if !excluded {
                trace.complete &= execution.complete;
                survivors.push(mask);
                if base.stops.is_empty()
                    && execution
                        .base_constraints
                        .iter()
                        .all(|c| c.holds == Some(true))
                {
                    match self.tips(&defs, &g, &base, &execution.base_constraints) {
                        Ok(t) => trace.tipping_points.extend(t),
                        Err(_) => trace.complete = false,
                    }
                }
            }
            if mask == 0 || !excluded {
                for fail in self.referee(&defs, &base, &g) {
                    if !trace.vacuous_rules.contains(&fail) {
                        trace.vacuous_rules.push(fail);
                    }
                }
            }
            trace.executions.push(execution);
        }
        // A separate conditional scenario can use the written scalar levels.
        // It never replaces an enclosure or contributes to universal claims.
        if survivors.len() == 1
            && unresolved.is_empty()
            && trace.tipping_points.is_empty()
            && self
                .rules
                .iter()
                .any(|r| matches!(r, Rule::AtMost(..) | Rule::AtLeast(..)))
            && let Some(reported) = self.reported_levels()
            && let Ok(d) = reported.definitions()
            && let Ok((scenario, base)) =
                reported.one(&d, &reported.guard_values, &query, 0, &History::new())
            && scenario.base_conflicts.is_empty()
            && scenario.stops.is_empty()
            && scenario
                .base_constraints
                .iter()
                .all(|c| c.holds == Some(true))
            && let Ok(mut tips) = reported.tips(
                &d,
                &reported.guard_values,
                &base,
                &scenario.base_constraints,
            )
        {
            for t in &mut tips {
                t.reported_levels = true;
            }
            trace.tipping_points = tips;
            trace.reported_scenario = Some(scenario);
        }
        // When global base conflicts exist only in disconnected components (e.g.
        // disagreeing forecasts in another period), still compute exact tipping points
        // for any inequality whose OWN dependency cone is completely consistent.
        if unresolved.is_empty()
            && trace.tipping_points.is_empty()
            && self
                .rules
                .iter()
                .any(|r| matches!(r, Rule::AtMost(..) | Rule::AtLeast(..)))
            && let Ok((exec0, base0)) =
                self.one(&defs, &self.guard_values, &query, 0, &History::new())
        {
            let clean_limits = |prog: &Self,
                                d: &Definitions<'_>,
                                base: &Pass,
                                exec: &Execution|
             -> Vec<Constraint> {
                let conflict_vars: BTreeSet<Var> = exec.base_conflicts.iter().copied().collect();
                let constraint_cones: Vec<(bool, BTreeSet<Var>)> = exec
                    .base_constraints
                    .iter()
                    .filter_map(|other| {
                        let (oa, ob) = sides(&prog.rules[other.rule])?;
                        let oc = Self::dependencies(d, &prog.guard_values, [oa, ob]);
                        Some((other.holds == Some(true), oc))
                    })
                    .collect();
                exec.base_constraints
                    .iter()
                    .filter(|c| {
                        !matches!(prog.rules[c.rule], Rule::Equals(..)) && c.holds == Some(true)
                    })
                    .filter(|c| {
                        let Some((a, b)) = sides(&prog.rules[c.rule]) else {
                            return false;
                        };
                        // Close over the full undirected connected component of constraints
                        // sharing any variable in their dependency cones so an indirect
                        // violated equation on a shared variable cannot leak a clean tip.
                        let mut comp = Self::dependencies(d, &prog.guard_values, [a, b]);
                        let mut changed = true;
                        while changed {
                            changed = false;
                            for (_, oc) in &constraint_cones {
                                if !oc.is_disjoint(&comp) {
                                    for &v in oc {
                                        if comp.insert(v) {
                                            changed = true;
                                        }
                                    }
                                }
                            }
                        }
                        if comp
                            .iter()
                            .any(|v| base.stops.contains_key(v) || conflict_vars.contains(v))
                        {
                            return false;
                        }
                        constraint_cones
                            .iter()
                            .all(|(holds, oc)| oc.is_disjoint(&comp) || *holds)
                    })
                    .cloned()
                    .collect()
            };
            let local_limits = clean_limits(self, &defs, &base0, &exec0);
            if !local_limits.is_empty()
                && let Ok(t) = self.tips(&defs, &self.guard_values, &base0, &local_limits)
                && !t.is_empty()
            {
                trace.tipping_points = t;
            } else if let Some(reported) = self.reported_levels()
                && let Ok(d) = reported.definitions()
                && let Ok((scenario, base)) =
                    reported.one(&d, &reported.guard_values, &query, 0, &History::new())
            {
                let rep_limits = clean_limits(&reported, &d, &base, &scenario);
                if !rep_limits.is_empty()
                    && let Ok(mut tips) =
                        reported.tips(&d, &reported.guard_values, &base, &rep_limits)
                    && !tips.is_empty()
                {
                    for t in &mut tips {
                        t.reported_levels = true;
                    }
                    trace.tipping_points = tips;
                    if trace.reported_scenario.is_none() {
                        trace.reported_scenario = Some(scenario);
                    }
                }
            }
        }
        trace.surviving_models = survivors.len();
        trace.complete &= !survivors.is_empty();
        if trace.complete {
            let cases: Vec<_> = survivors.iter().map(|&i| &trace.executions[i]).collect();
            for row in &cases[0].constraints {
                if cases.iter().all(|e| {
                    e.constraints
                        .iter()
                        .any(|c| c.rule == row.rule && c.holds == Some(true))
                }) {
                    trace.shared_invariants.push(row.rule);
                }
            }
            for &v in defs.keys() {
                let values: Vec<_> = cases
                    .iter()
                    .filter_map(|e| e.values.get(&v).copied())
                    .collect();
                if values.len() == cases.len() && values.windows(2).any(|w| w[0] != w[1]) {
                    trace.disagreement_axes.insert(v, values);
                }
            }
        }
        trace.checked = trace.complete
            && trace.vacuous_rules.is_empty()
            && self.rules.iter().any(|r| {
                !matches!(
                    r,
                    Rule::Defines {
                        op: Op::Observe(..) | Op::Parameter(_),
                        ..
                    }
                )
            });
        Ok(trace)
    }

    fn reported_levels(&self) -> Option<Self> {
        let mut point = self.clone();
        let mut changed = false;
        for r in &mut point.rules {
            match r {
                Rule::Defines {
                    op: Op::Parameter(b),
                    ..
                } => {
                    if b.lo != b.hi
                        && let Ok(m) = b.mid()
                    {
                        *b = BoxQ::point(m);
                        changed = true;
                    }
                }
                Rule::Defines {
                    to,
                    op: Op::Observe(_, b),
                    ..
                } => {
                    let Some(leaf) = self
                        .trusted_assumptions
                        .cost_0
                        .iter()
                        .find(|l| l.var == *to)
                    else {
                        continue;
                    };
                    if leaf.quantum.is_none() || leaf.raw.contains(['[', ']', '±']) {
                        continue;
                    }
                    let Some((token, power, negative)) = units::decimal_token(&leaf.raw) else {
                        continue;
                    };
                    let mut printed = Rat::decimal(token)
                        .and_then(|x| x.mul(Rat::integer(10).pow(power)?))
                        .and_then(|x| x.mul(crate::rat::unit_scale(&leaf.unit)?))
                        .ok()?;
                    if negative {
                        printed = printed.neg().ok()?;
                    }
                    if b.mid().ok() == Some(printed) {
                        *b = BoxQ::point(printed);
                        changed = true;
                    }
                }
                _ => {}
            }
        }
        changed.then_some(point)
    }

    fn dependencies(
        defs: &Definitions<'_>,
        g: &Guards,
        roots: impl IntoIterator<Item = Var>,
    ) -> BTreeSet<Var> {
        let mut todo: Vec<_> = roots.into_iter().collect();
        let mut seen = BTreeSet::new();
        while let Some(v) = todo.pop() {
            if seen.insert(v)
                && let Some(op) = defs.get(&v)
            {
                todo.extend(op.same(g));
            }
        }
        seen
    }
    pub fn support(&self, vars: impl IntoIterator<Item = Var>) -> Vec<StatementId> {
        let Ok(defs) = self.definitions() else {
            return vec![];
        };
        let mut todo: Vec<_> = vars.into_iter().collect();
        let mut seen = BTreeSet::new();
        while let Some(v) = todo.pop() {
            if seen.insert(v)
                && let Some(op) = defs.get(&v)
            {
                todo.extend(op.inputs());
            }
        }
        let mut out: BTreeSet<_> = self
            .trusted_assumptions
            .cost_0
            .iter()
            .filter(|l| seen.contains(&l.var))
            .map(|l| l.statement.clone())
            .collect();
        for (i, r) in self.rules.iter().enumerate() {
            if matches!(r,Rule::Defines{to,..} if seen.contains(to))
                && let Some(ids) = self.licenses.get(&i)
            {
                out.extend(ids.iter().cloned());
            }
        }
        out.into_iter().collect()
    }

    // Probe independent sources, never individual occurrences of an operand.
    // A crossing is checked by actually replacing the source and replaying the
    // affected cone. Large margins receive a boundary-directed probe as well.
    fn referee(&self, defs: &Definitions<'_>, p: &Pass, g: &Guards) -> Vec<Vacuity> {
        let mut failures = vec![];
        let mut probes = 0;
        for (i, r) in self.rules.iter().enumerate() {
            let (roots, out) = match r {
                Rule::Defines {
                    op: Op::Observe(..) | Op::Parameter(_),
                    ..
                } => continue,
                Rule::Defines { to, op, .. } => (op.same(g), Some(*to)),
                Rule::AtLeast(a, b) | Rule::AtMost(a, b) | Rule::Equals(a, b) => {
                    (vec![*a, *b], None)
                }
                Rule::Needs(_, vs) => {
                    if vs.is_empty() {
                        failures.push(Vacuity {
                            rule: i,
                            reason: "unbound gate".into(),
                        })
                    }
                    continue;
                }
                Rule::SignOnly { from, to, .. } => {
                    if p.get(*from).is_err() || p.get(*to).is_err() {
                        failures.push(Vacuity {
                            rule: i,
                            reason: "unbound sign".into(),
                        })
                    }
                    continue;
                }
            };
            let leaves: Vec<_> = Self::dependencies(defs, g, roots)
                .into_iter()
                .filter(|v| matches!(defs.get(v), Some(Op::Observe(..) | Op::Parameter(_))))
                .collect();
            let mut reason = if leaves.is_empty() {
                Some("no inhabited binding")
            } else {
                None
            };
            for v in leaves {
                let Ok(x) = p.get(v) else {
                    reason = Some("unreachable");
                    break;
                };
                let row = constraint(i, r, self.strict.contains(&i), p).ok();
                let mut steps = vec![Rat::ONE, Rat::NEG_ONE];
                if let Some(c) = &row {
                    for q in [c.slack.lo, c.slack.hi] {
                        if let Ok(d) = q.abs().and_then(|q| q.add(Rat::ONE))
                            && let Ok(n) = d.neg()
                        {
                            steps.extend([d, n]);
                        }
                    }
                }
                let mut changes = false;
                for step in steps {
                    probes += 1;
                    if probes > 4096 {
                        reason = Some("probe limit");
                        break;
                    }
                    let mut changed = p.clone();
                    if changed
                        .run(
                            defs,
                            g,
                            &Query::Shift(v, BoxQ::point(step)),
                            0,
                            &History::new(),
                        )
                        .is_err()
                        || changed.get(v).is_err()
                        || changed.get(v).is_ok_and(|y| x.bounds == y.bounds)
                    {
                        continue;
                    }
                    let discriminates = if let Some(to) = out {
                        match (p.get(to), changed.get(to)) {
                            (Ok(a), Ok(b)) => a.bounds != b.bounds,
                            _ => false,
                        }
                    } else {
                        matches!((&row,constraint(i,r,self.strict.contains(&i),&changed)),(Some(a),Ok(b)) if a.holds.is_some() && b.holds.is_some() && a.holds!=b.holds)
                    };
                    if discriminates
                        && self
                            .rules
                            .iter()
                            .enumerate()
                            .filter(|(j, s)| *j != i && sides(s).is_some())
                            .all(|(j, s)| {
                                constraint(j, s, self.strict.contains(&j), &changed)
                                    .is_ok_and(|c| c.holds == Some(true))
                            })
                    {
                        changes = true;
                        break;
                    }
                }
                if !changes {
                    reason = reason.or(Some("non-discriminating source mutation"));
                    break;
                }
            }
            if let Some(why) = reason {
                failures.push(Vacuity {
                    rule: i,
                    reason: why.to_owned(),
                });
            }
        }
        failures
    }

    fn tips(
        &self,
        defs: &Definitions<'_>,
        g: &Guards,
        p: &Pass,
        constraints: &[Constraint],
    ) -> Checked<Vec<TippingPoint>> {
        let mut result = vec![];
        let limits: Vec<_> = constraints
            .iter()
            .filter(|c| !matches!(self.rules[c.rule], Rule::Equals(..)))
            .collect();
        if limits.is_empty() {
            return Ok(result);
        }
        let roots = limits
            .iter()
            .filter_map(|c| sides(&self.rules[c.rule]))
            .flat_map(|(a, b)| [a, b]);
        let deps = Self::dependencies(defs, g, roots);
        let order = components(defs, g);
        for &var in deps
            .iter()
            .filter(|v| matches!(defs.get(v), Some(Op::Parameter(_) | Op::Observe(..))))
        {
            let x = p.get(var)?.bounds;
            if x.lo != x.hi {
                continue;
            }
            let mut slope = BTreeMap::<Var, Option<Rat>>::new();
            for comp in &order {
                let v = comp[0];
                if !deps.contains(&v) {
                    continue;
                }
                let d = |u: &Var| slope.get(u).copied().flatten().ok_or(Stop::Unlicensed);
                let point = |u: Var| -> Checked<Rat> {
                    let b = p.get(u)?.bounds;
                    if b.lo == b.hi {
                        Ok(b.lo)
                    } else {
                        Err(Stop::Ambiguous)
                    }
                };
                let derivative = (|| -> Checked<Rat> {
                    if v == var {
                        return Ok(Rat::ONE);
                    }
                    match defs[&v] {
                        Op::Observe(..) | Op::Parameter(_) | Op::Lag { .. } => Ok(Rat::ZERO),
                        Op::Affine(terms, _) => terms
                            .iter()
                            .try_fold(Rat::ZERO, |a, (w, k)| a.add(d(w)?.mul(*k)?)),
                        Op::Select { guard, yes, no } => d(if g[guard] { yes } else { no }),
                        Op::Product(a, b) if d(a)?.n == 0 && d(b)?.n == 0 => Ok(Rat::ZERO),
                        Op::Product(a, b) if d(a)?.n == 0 => d(b)?.mul(point(*a)?),
                        Op::Product(a, b) if d(b)?.n == 0 => d(a)?.mul(point(*b)?),
                        Op::Quotient(a, b) if d(b)?.n == 0 => d(a)?.div(point(*b)?),
                        _ => Err(Stop::Unlicensed),
                    }
                })();
                slope.insert(v, derivative.ok());
            }
            let mut rows = vec![];
            for c in &limits {
                let (a, b) = sides(&self.rules[c.rule]).ok_or(Stop::Invalid)?;
                let (Some(Some(da)), Some(Some(db))) = (slope.get(&a), slope.get(&b)) else {
                    break;
                };
                if c.slack.lo != c.slack.hi {
                    break;
                }
                rows.push((c.slack.lo, db.sub(*da)?));
            }
            if rows.len() != limits.len() {
                continue;
            }
            let Some(contact) = tip(&rows)? else { continue };
            let mut face = p.clone();
            face.run(
                defs,
                g,
                &Query::Shift(var, BoxQ::point(contact.increment)),
                0,
                &History::new(),
            )?;
            for (c, &(a, b)) in limits.iter().zip(&rows) {
                let actual = constraint(c.rule, &self.rules[c.rule], c.strict, &face)?;
                if actual.slack != BoxQ::point(a.sub(b.mul(contact.increment)?)?) {
                    return Err(Stop::Invalid);
                }
            }
            let binding: Vec<_> = contact.binding.iter().map(|&j| limits[j].rule).collect();
            let active: Vec<_> = contact.active.iter().map(|&j| limits[j].rule).collect();
            let holds_at_contact = active.iter().all(|i| !self.strict.contains(i));
            let mut statements = BTreeSet::new();
            for &i in &binding {
                if let Some((a, b)) = sides(&self.rules[i]) {
                    statements.extend(self.support([a, b]));
                }
                if let Some(st) = self.licenses.get(&i) {
                    statements.extend(st.iter().cloned());
                }
            }
            result.push(TippingPoint {
                variable: var,
                level: x.lo.add(contact.increment)?,
                increment: contact.increment,
                binding,
                active,
                holds_at_contact,
                reported_levels: false,
                guards: g.clone(),
                statements: statements.into_iter().collect(),
            });
        }
        Ok(result)
    }
}

/// Traverse every support alternative conservatively. Copies, mirrored
/// sources and a derivative sharing even one ancestor stay in the same fold.
pub(crate) fn origins(
    s: &State,
    roots: &BTreeMap<SourceId, SourceId>,
    ids: &[StatementId],
) -> BTreeSet<String> {
    let mut pending: Vec<_> = ids.iter().collect();
    let mut seen = BTreeSet::new();
    let mut out = BTreeSet::new();
    while let Some(id) = pending.pop() {
        if !seen.insert(id) {
            continue;
        }
        if let Some(st) = s.statements.get(id) {
            for ev in &st.evidence {
                out.insert(roots.get(&ev.source).unwrap_or(&ev.source).0.clone());
            }
            pending.extend(st.support_sets.iter().flatten());
        }
    }
    out
}

#[derive(Debug, PartialEq, Eq)]
enum BoundParse {
    None,
    Ambiguous,
    Found(Comparison, String, String),
}

fn has_waiver_clause(low: &str) -> bool {
    [
        "except ",
        "subject to",
        "waived",
        "waiver",
        "carve-out",
        "unless ",
        "단,",
        "예외적",
        "면제",
    ]
    .iter()
    .any(|w| low.contains(w))
}

fn has_breach_phrase(low: &str) -> bool {
    [
        "event of default",
        "constitutes a default",
        "constitutes default",
        "default occurs",
        "default if",
        "triggers a default",
        "triggers default",
        "is a default",
        "breach occurs",
        "breach if",
        "constitutes a breach",
        "constitutes breach",
        "triggers a breach",
        "triggers breach",
        "violates if",
        "violation occurs",
        "기한이익",
        "위반할 경우",
        "채무불이행",
    ]
    .iter()
    .any(|w| low.contains(w))
}

fn local_clause_bounds(low: &str, pos: usize, end_pos: usize) -> (usize, usize) {
    let bytes = low.as_bytes();
    let mut start = 0usize;
    let mut i = pos;
    while i > 0 {
        i -= 1;
        if matches!(bytes[i], b';' | b'\n')
            || (bytes[i] == b'.' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_whitespace())
        {
            start = i + 1;
            break;
        }
    }
    let mut end = low.len();
    let mut j = end_pos;
    while j < bytes.len() {
        if matches!(bytes[j], b';' | b'\n')
            || (bytes[j] == b'.' && (j + 1 == bytes.len() || bytes[j + 1].is_ascii_whitespace()))
        {
            end = j;
            break;
        }
        j += 1;
    }
    (start, end)
}

fn find_word_pos(s: &str, word: &str) -> Option<usize> {
    let mut off = 0usize;
    while let Some(rel) = s[off..].find(word) {
        let p = off + rel;
        let q = p + word.len();
        let left_ok = s[..p]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric());
        let right_ok = s[q..].chars().next().is_none_or(|c| !c.is_alphanumeric());
        if left_ok && right_ok {
            return Some(p);
        }
        off = p + 1;
    }
    None
}

/// Parse one explicit comparative bound (`>= 801 t`, `<= 50 ms`, `must not fall below 100 kg`)
/// from a verbatim supporting quote. Returns `BoundParse::Ambiguous` (fail-closed) on waivers,
/// uncalibrated negations, bare conditionals without a breach trigger, multi-bound sentences,
/// or scaled/rate units (`50 USD million`, `50 USD per ton`).
fn parse_statement_bound(text: &str) -> BoundParse {
    let low = text.to_ascii_lowercase();
    if has_waiver_clause(&low) {
        return BoundParse::Ambiguous;
    }
    // Longest-first markers; `explicit_negated = true` marks phrases whose negation is
    // already resolved into the comparator polarity.
    let markers: &[(&str, Comparison, bool)] = &[
        ("must not fall below", Comparison::Ge, true),
        ("shall not fall below", Comparison::Ge, true),
        ("must not drop below", Comparison::Ge, true),
        ("shall not drop below", Comparison::Ge, true),
        ("cannot fall below", Comparison::Ge, true),
        ("never falls below", Comparison::Ge, true),
        ("not fall below", Comparison::Ge, true),
        ("must not exceed", Comparison::Le, true),
        ("shall not exceed", Comparison::Le, true),
        ("cannot exceed", Comparison::Le, true),
        ("never exceeds", Comparison::Le, true),
        ("no less than", Comparison::Ge, true),
        ("no more than", Comparison::Le, true),
        ("not less than", Comparison::Ge, true),
        ("not more than", Comparison::Le, true),
        ("at least", Comparison::Ge, false),
        ("at most", Comparison::Le, false),
        ("falls below", Comparison::Lt, false),
        ("drops below", Comparison::Lt, false),
        ("below", Comparison::Lt, false),
        (">=", Comparison::Ge, false),
        ("<=", Comparison::Le, false),
        ("≥", Comparison::Ge, false),
        ("≤", Comparison::Le, false),
        (">", Comparison::Gt, false),
        ("<", Comparison::Lt, false),
    ];
    let mut claimed: Vec<(usize, usize)> = Vec::new();
    let mut found: Option<(Comparison, String, String)> = None;
    for &(mark, raw_op, explicit_negated) in markers {
        let mut start = 0usize;
        while let Some(rel) = low[start..].find(mark) {
            let pos = start + rel;
            let end_pos = pos + mark.len();
            start = end_pos;
            if claimed.iter().any(|&(s, e)| pos < e && s < end_pos) {
                continue;
            }
            if (mark == ">" && low[pos..].starts_with(">="))
                || (mark == "<" && low[pos..].starts_with("<="))
            {
                continue;
            }
            if mark.chars().all(|c| c.is_ascii_alphabetic() || c == ' ') {
                let left_bad = low[..pos]
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_alphanumeric());
                let right_bad = low[end_pos..]
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_alphanumeric());
                if left_bad || right_bad {
                    continue;
                }
            }
            let after = text[end_pos..].trim_start();
            let mut parts = after.split_whitespace();
            let Some(raw_num) = parts.next() else {
                continue;
            };
            let clean_num = raw_num.trim_end_matches([',', ';', '.', ')']);
            if clean_num.is_empty()
                || !clean_num.bytes().any(|b| b.is_ascii_digit())
                || !clean_num
                    .bytes()
                    .all(|b| b.is_ascii_digit() || matches!(b, b'.' | b',' | b'-'))
            {
                continue;
            }
            let Some(raw_unit) = parts.next() else {
                continue;
            };
            let unit_ends_clause = raw_unit.ends_with([',', ';', '.', ')', ':']);
            let clean_unit = raw_unit.trim_end_matches([',', ';', '.', ')', ':']);
            if clean_unit.is_empty() {
                continue;
            }
            claimed.push((pos, end_pos));

            // Reject magnitude multipliers (`50 USD million`) or rate connectors (`50 USD per ton`).
            if !unit_ends_clause && let Some(next_raw) = parts.next() {
                let nt = next_raw
                    .trim_end_matches([',', ';', '.', ')', ':'])
                    .to_ascii_lowercase();
                if matches!(
                    nt.as_str(),
                    "thousand"
                        | "million"
                        | "billion"
                        | "trillion"
                        | "k"
                        | "m"
                        | "mm"
                        | "mn"
                        | "bn"
                        | "tn"
                        | "per"
                        | "/"
                        | "만"
                        | "억"
                        | "조"
                ) || nt.starts_with('/')
                {
                    return BoundParse::Ambiguous;
                }
            }

            let (clause_start, clause_end) = local_clause_bounds(&low, pos, end_pos);
            let local_before = &low[clause_start..pos];
            let local_after = &low[end_pos..clause_end];

            // Reject negated comparatives unless handled by an explicit negated-bound phrase.
            if !explicit_negated {
                let sub_start = local_before.rfind(',').map_or(0, |k| k + 1);
                let sub_before = local_before[sub_start..].trim_end();
                let has_neg = sub_before.ends_with('!')
                    || sub_before
                        .split(|c: char| !c.is_alphanumeric() && c != '\'')
                        .any(|w| {
                            matches!(
                                w,
                                "not"
                                    | "never"
                                    | "cannot"
                                    | "can't"
                                    | "no"
                                    | "without"
                                    | "neither"
                                    | "nor"
                                    | "isn't"
                                    | "aren't"
                                    | "doesn't"
                                    | "don't"
                                    | "won't"
                                    | "mustn't"
                                    | "shouldn't"
                            )
                        });
                if has_neg {
                    return BoundParse::Ambiguous;
                }
            }

            // Conditional / breach-trigger polarity resolution within the local clause.
            let cond_pos = ["if", "when", "whenever", "should"]
                .iter()
                .filter_map(|w| find_word_pos(local_before, w))
                .min();
            let ko_cond = local_after.contains("경우");
            let invert = if let Some(cp) = cond_pos {
                let before_cond = &local_before[..cp];
                let pre_breach = [
                    "default",
                    "breach",
                    "violat",
                    "기한이익",
                    "위반",
                    "채무불이행",
                ]
                .iter()
                .any(|w| before_cond.contains(w));
                let post_breach = has_breach_phrase(local_after);
                if pre_breach || post_breach {
                    true
                } else {
                    // Bare conditional (`If cash falls below 100 USD, dividends are suspended`)
                    // is NOT an asserted bound; fail closed.
                    return BoundParse::Ambiguous;
                }
            } else if ko_cond {
                if has_breach_phrase(local_before) || has_breach_phrase(local_after) {
                    true
                } else {
                    return BoundParse::Ambiguous;
                }
            } else {
                !explicit_negated
                    && matches!(raw_op, Comparison::Lt | Comparison::Gt)
                    && has_breach_phrase(local_before)
            };

            let op = if invert {
                match raw_op {
                    Comparison::Lt => Comparison::Ge,
                    Comparison::Le => Comparison::Gt,
                    Comparison::Gt => Comparison::Le,
                    Comparison::Ge => Comparison::Lt,
                    Comparison::Eq => Comparison::Eq,
                }
            } else {
                raw_op
            };

            let cand = (op, clean_num.to_owned(), clean_unit.to_owned());
            if let Some(prev) = &found {
                if *prev != cand {
                    return BoundParse::Ambiguous;
                }
            } else {
                found = Some(cand);
            }
        }
    }
    match found {
        Some((op, num, unit)) => BoundParse::Found(op, num, unit),
        None => BoundParse::None,
    }
}

struct Compiler<'a> {
    s: &'a State,
    roots: BTreeMap<SourceId, SourceId>,
    p: WorldProgram,
    vars: BTreeMap<MeasurementId, Var>,
    slots: BTreeMap<Slot, Var>,
    def: BTreeMap<Var, usize>,
    next: Var,
}

impl Compiler<'_> {
    fn fresh(&mut self, name: &str, op: Op) -> Var {
        let v = self.next;
        self.next += 1;
        self.p.names.insert(v, name.into());
        self.def.insert(v, self.p.rules.len());
        self.p.define(v, op, name);
        v
    }
    fn license(&mut self, i: usize, statements: &[StatementId], reasons: &[String]) {
        self.p
            .licenses
            .entry(i)
            .or_default()
            .extend_from_slice(statements);
        for reason in reasons {
            self.p.trusted_assumptions.cost_1_plus.push(Premise {
                rule: i,
                cost: 1,
                reason: reason.clone(),
                statements: statements.to_vec(),
                origins: origins(self.s, &self.roots, statements),
            });
        }
    }
    fn bind(&mut self, to: Var, op: Op, why: &str, st: &[StatementId], reasons: &[String]) {
        let i = self.def[&to];
        if let Rule::Defines {
            op: Op::Observe(_, b),
            ..
        } = self.p.rules[i]
        {
            self.p.observed_outputs.insert(to, b);
            self.p.rules[i] = Rule::Defines {
                to,
                op,
                license: why.into(),
            };
            self.license(i, st, reasons);
        } else {
            let check = self.fresh(why, op);
            self.license(self.def[&check], st, reasons);
            self.p.rules.push(Rule::Equals(to, check));
        }
    }
    fn add_readings(&mut self, a: &Analysis<'_>) {
        for (slot, rows) in a.index.slots.iter().chain(&a.index.limits) {
            let mut bound = vec![];
            for r in rows {
                let Some(bounds) = r.exact else {
                    self.p
                        .limitations
                        .push(format!("unavailable exact reading {}", r.m.id));
                    continue;
                };
                let m = r.m;
                let label = quantity::label(self.s, slot);
                let v = self.fresh(&label, Op::Observe(m.id.0.clone(), bounds));
                let evidence = self
                    .s
                    .statements
                    .get(&m.statement)
                    .map(|st| st.evidence.clone())
                    .unwrap_or_default();
                let support = origins(self.s, &self.roots, std::slice::from_ref(&m.statement));
                let quantum = if m.raw.trim_start().starts_with('[') {
                    None
                } else {
                    bounds.width().ok().filter(|q| q.n > 0)
                };
                self.p.trusted_assumptions.cost_0.push(Leaf {
                    var: v,
                    measurement: m.id.clone(),
                    statement: m.statement.clone(),
                    entity: slot.entity.clone(),
                    label,
                    metric: m.metric.clone(),
                    period: slot.period.clone(),
                    unit: a.index.quotient.effective_unit(m).to_owned(),
                    bounds,
                    raw: m.raw.clone(),
                    quantum,
                    evidence,
                    origins: support,
                });
                self.vars.insert(m.id.clone(), v);
                if a.index.placed[&m.id].binding.equality() {
                    bound.push((v, bounds));
                }
            }
            if let Some(&(first, b)) = bound.first() {
                if bound.iter().all(|(_, x)| *x == b) {
                    self.slots.insert(slot.clone(), first);
                }
                // Multiple atemporal quantities do not share a time lane.
                if !slot.period.is_empty() {
                    for &(other, x) in &bound[1..] {
                        if b != x {
                            self.p.rules.push(Rule::Equals(first, other));
                        }
                    }
                }
            }
        }
    }
    fn printed(&mut self, a: &Analysis<'_>) {
        // Reuse Wave B's actual scoped, dimension-checked, unique bindings.
        for (law, slots) in &a.balances.trace.quoted {
            let Some(ids) = slots
                .iter()
                .map(|k| self.slots.get(k).copied())
                .collect::<Option<Vec<_>>>()
            else {
                self.p
                    .limitations
                    .push(format!("ambiguous printed binding {}", law.statement));
                continue;
            };
            let terms: Vec<_> = ids[1..]
                .iter()
                .zip(&law.operands)
                .map(|(&v, (s, _))| (v, Rat::integer(i128::from(*s))))
                .collect();
            let source = std::slice::from_ref(&law.statement);
            match law.kind {
                LawKind::Sum => self.bind(
                    ids[0],
                    Op::Affine(terms, Rat::ZERO),
                    "printed sum",
                    source,
                    &[],
                ),
                LawKind::AtMost => {
                    let lhs = match terms.as_slice() {
                        [(v, Rat::ONE)] => *v,
                        _ => self.fresh("printed bound input", Op::Affine(terms, Rat::ZERO)),
                    };
                    self.license(self.p.rules.len(), source, &[]);
                    self.p.rules.push(Rule::AtMost(lhs, ids[0]));
                }
                LawKind::Product => {
                    let mut prev = self.fresh(
                        "multiplicative identity",
                        Op::Parameter(BoxQ::point(Rat::ONE)),
                    );
                    for (i, &(v, k)) in terms.iter().enumerate() {
                        let op = if k.n < 0 {
                            Op::Quotient(prev, v)
                        } else {
                            Op::Product(prev, v)
                        };
                        if i + 1 == terms.len() {
                            self.bind(ids[0], op, "printed product", source, &[]);
                        } else {
                            prev = self.fresh("printed factor", op);
                            self.license(self.def[&prev], source, &[]);
                        }
                    }
                }
            }
        }
        for b in &a.gauge.bounds {
            let (Some(&x), Some(&y)) = (
                b.actual.as_ref().and_then(|v| self.vars.get(v)),
                self.vars.get(&b.limit),
            ) else {
                self.p
                    .limitations
                    .push(format!("unbound limit {}", b.limit));
                continue;
            };
            let rule = match b.operator {
                Comparison::Ge | Comparison::Gt => Rule::AtLeast(x, y),
                Comparison::Le | Comparison::Lt => Rule::AtMost(x, y),
                Comparison::Eq => continue,
            };
            let i = self.p.rules.len();
            if matches!(b.operator, Comparison::Gt | Comparison::Lt) {
                self.p.strict.insert(i);
            }
            self.p.rules.push(rule);
            if let Some(m) = self.s.measurements.get(&b.limit) {
                self.license(i, std::slice::from_ref(&m.statement), &[]);
            }
        }
        self.statement_bounds(a);
    }

    /// Lift verbatim comparative bounds (`>= 801 t`, `<= 50 ms`, `at least ...`) from
    /// active statements that lack an extracted limit `M|` measurement, strictly when
    /// entity, metric, and dimension resolve to a unique non-forecast slot.
    fn statement_bounds(&mut self, a: &Analysis<'_>) {
        let covered: BTreeSet<&StatementId> = a
            .gauge
            .bounds
            .iter()
            .filter_map(|b| self.s.measurements.get(&b.limit).map(|m| &m.statement))
            .collect();
        let active_sources: BTreeSet<&SourceId> = self
            .p
            .trusted_assumptions
            .cost_0
            .iter()
            .filter_map(|l| self.s.statements.get(&l.statement))
            .flat_map(|st| {
                st.evidence
                    .iter()
                    .filter(|e| e.stance == Stance::Supports)
                    .map(|e| &e.source)
            })
            .collect();
        for st in self.s.statements.values() {
            if crate::state::inactive(self.s, &st.id) || covered.contains(&st.id) {
                continue;
            }
            if !st
                .evidence
                .iter()
                .any(|e| e.stance == Stance::Supports && active_sources.contains(&e.source))
            {
                continue;
            }
            // H2: check waivers on both `st.text` and all supporting quotes, and parse
            // bounds strictly from verbatim supporting `e.quote` passages (never ungrounded `st.text`).
            if has_waiver_clause(&st.text.to_ascii_lowercase()) {
                continue;
            }
            let mut parsed: Option<(Comparison, String, String, &str)> = None;
            let mut ambiguous = false;
            for ev in st
                .evidence
                .iter()
                .filter(|e| e.stance == Stance::Supports && active_sources.contains(&e.source))
            {
                match parse_statement_bound(&ev.quote) {
                    BoundParse::None => {}
                    BoundParse::Ambiguous => {
                        ambiguous = true;
                        break;
                    }
                    BoundParse::Found(op, num_str, unit_str) => {
                        if let Some((po, pn, pu, _)) = &parsed {
                            if *po != op || *pn != num_str || *pu != unit_str {
                                ambiguous = true;
                                break;
                            }
                        } else {
                            parsed = Some((op, num_str, unit_str, ev.quote.as_str()));
                        }
                    }
                }
            }
            if ambiguous {
                continue;
            }
            let Some((op, num_str, unit_str, matched_quote)) = parsed else {
                continue;
            };
            let Ok(parsed_u) = units::parse_unit(&unit_str) else {
                continue;
            };
            let Ok(limit_box) = BoxQ::literal(&num_str, &unit_str, false) else {
                continue;
            };
            let norm_text = format!(" {} ", crate::horizon::normalized(matched_quote));
            let q_metric = st.qualifiers.get("metric").map(|m| a.index.quotient.key(m));
            let st_period = st
                .qualifiers
                .get("valid_from")
                .or_else(|| st.qualifiers.get("period"))
                .and_then(|p| crate::period::parse_key(p))
                .map(|p| p.period.key());

            let mut matches = Vec::new();
            for (slot, &var) in &self.slots {
                if slot.dim != parsed_u.dim
                    || slot.record.is_some()
                    || !slot.per.is_empty()
                    || !matches!(slot.kind, "stock" | "flow")
                    || !crate::facet::reality(&slot.basis).is_empty()
                {
                    continue;
                }
                // Never constrain a limit/threshold slot emitted by this same statement.
                let from_self = self
                    .p
                    .trusted_assumptions
                    .cost_0
                    .iter()
                    .any(|l| l.var == var && l.statement == st.id);
                if from_self {
                    continue;
                }
                if let Some(ref sp) = st_period
                    && slot.period != *sp
                {
                    continue;
                }
                let ent_norm =
                    crate::horizon::normalized(crate::causal::name(self.s, &slot.entity));
                if ent_norm.len() < 3 || !norm_text.contains(&format!(" {ent_norm} ")) {
                    continue;
                }
                let metric_ok = if let Some(ref qm) = q_metric {
                    slot.metric == *qm
                } else {
                    !slot.metric.is_empty() && norm_text.contains(&format!(" {} ", slot.metric))
                };
                if metric_ok {
                    matches.push(var);
                }
            }
            matches.sort_unstable();
            matches.dedup();
            if matches.len() != 1 {
                continue;
            }
            let x = matches[0];
            let label = format!("stated limit {num_str} {unit_str}");
            let y = self.fresh(&label, Op::Parameter(limit_box));
            self.license(self.def[&y], std::slice::from_ref(&st.id), &[]);
            let rule = match op {
                Comparison::Ge | Comparison::Gt => Rule::AtLeast(x, y),
                Comparison::Le | Comparison::Lt => Rule::AtMost(x, y),
                Comparison::Eq => continue,
            };
            let i = self.p.rules.len();
            if matches!(op, Comparison::Gt | Comparison::Lt) {
                self.p.strict.insert(i);
            }
            self.p.rules.push(rule);
            self.license(i, std::slice::from_ref(&st.id), &[]);
        }
    }
    fn structural(&mut self, a: &Analysis<'_>) {
        for stage in &a.balances.stage_predictions {
            let [x, y, z] = stage.held_out.each_ref().map(|m| self.vars.get(m).copied());
            if let (Some(x), Some(y), Some(z)) = (x, y, z) {
                self.bind(
                    z,
                    Op::Affine(vec![(x, Rat::ONE), (y, Rat::ONE)], Rat::ZERO),
                    "held-out stage law",
                    &stage.training,
                    &stage.assumptions,
                );
            }
        }
        for slot in a.index.slots.keys().filter(|k| !k.net_of.is_empty()) {
            let gross = Slot {
                net_of: BTreeSet::new(),
                ..slot.clone()
            };
            let (Some(&to), Some(&from)) = (self.slots.get(slot), self.slots.get(&gross)) else {
                continue;
            };
            let mut terms = vec![(from, Rat::ONE)];
            for name in &slot.net_of {
                let k = Slot {
                    metric: a.index.quotient.key(name),
                    ..gross.clone()
                };
                if let Some(&v) = self.slots.get(&k)
                    && !terms.iter().any(|t| t.0 == v)
                {
                    let signed = a.index.slots[&k]
                        .iter()
                        .all(|r| r.exact.is_some_and(|x| x.hi.n < 0));
                    terms.push((v, if signed { Rat::ONE } else { Rat::NEG_ONE }));
                }
            }
            if terms.len() == slot.net_of.len() + 1 {
                let ids = self.p.support(terms.iter().map(|x| x.0).chain([to]));
                self.bind(
                    to,
                    Op::Affine(terms, Rat::ZERO),
                    "net of stated deductions",
                    &ids,
                    &["each stated deduction applies once".into()],
                );
            }
        }
        let mut bridges = BTreeSet::new();
        for relax in [false, true] {
            for b in quantity::bridge_candidates(&a.index, relax) {
                if !b.missing().is_empty() {
                    continue;
                }
                let lookup = |n: &str| self.slots.get(b.slots.get(n)?).copied();
                let Some(to) = lookup("close") else { continue };
                let mut terms = vec![];
                for &n in b.required().iter().filter(|&&n| n != "close") {
                    if let Some(v) = lookup(n) {
                        let negative = a.index.slots.get(&b.slots[n]).is_some_and(|rs| {
                            rs.iter().all(|r| r.exact.is_some_and(|x| x.hi.n < 0))
                        });
                        terms.push((
                            v,
                            if n == "outflow" && !negative {
                                Rat::NEG_ONE
                            } else {
                                Rat::ONE
                            },
                        ));
                    }
                }
                if terms.len() + 1 != b.required().len()
                    || !bridges.insert((to, terms.iter().map(|x| x.0).collect::<Vec<_>>()))
                {
                    continue;
                }
                let mut assumptions = vec!["stock change consists of the stated flows".into()];
                if relax {
                    assumptions.push("compatible stated bases across the bridge".into());
                }
                if !b.merged_legs.is_empty() {
                    assumptions.push(format!("merged legs {:?}", b.merged_legs));
                }
                self.bind(
                    to,
                    Op::Affine(terms, Rat::ZERO),
                    "stock-flow bridge",
                    &b.statements(),
                    &assumptions,
                );
            }
        }
        let coords: BTreeMap<_, _> = a
            .index
            .slots
            .iter()
            .flat_map(|(k, rs)| rs.iter().map(move |r| (&r.m.id, k)))
            .collect();
        for account in &a.balances.rollups {
            if account.closed_under_self_selected_merge {
                continue;
            }
            if let Err(e) = self.rollup(a, account, &coords) {
                self.p.limitations.push(format!("{} {e:?}", account.title));
            }
        }
    }
    fn rollup(
        &mut self,
        a: &Analysis<'_>,
        account: &balance::RollupAccount,
        coords: &BTreeMap<&MeasurementId, &Slot>,
    ) -> Checked<()> {
        let total = account.total_measurements.first().ok_or(Stop::Missing)?;
        let dst = *coords.get(total).ok_or(Stop::Missing)?;
        let to = *self.vars.get(total).ok_or(Stop::Missing)?;
        let ids: Vec<_> = account.statements.iter().cloned().collect();
        let mut terms = vec![];
        let mut seen = BTreeSet::new();
        let mut check = BoxQ::ZERO;
        let mut inputs = vec![];
        if !account.legs.is_empty() {
            for leg in &account.legs {
                let id = &leg.measurement;
                let src = *coords.get(id).ok_or(Stop::Missing)?;
                let v = *self.vars.get(id).ok_or(Stop::Missing)?;
                let mut x = self.p.trusted_assumptions.cost_0[v as usize].bounds;
                let negative = x.lo.n >= 0 && leg.deducted;
                let mut transport = None;
                if src.dim != dst.dim {
                    let rate = crate::transport::rate(self.s, &a.index, src, dst)?;
                    let r = if let Some(mid) = &rate.measurement {
                        if !account.measurements.contains(mid) {
                            return Err(Stop::Unlicensed);
                        }
                        *self.vars.get(mid).ok_or(Stop::Missing)?
                    } else {
                        if !account.statements.contains(&rate.statement) {
                            return Err(Stop::Unlicensed);
                        }
                        let rv = self.fresh("stated rate", Op::Parameter(rate.raw_fine));
                        self.license(self.def[&rv], std::slice::from_ref(&rate.statement), &[]);
                        rv
                    };
                    transport = Some(if rate.inverse {
                        Op::Quotient(v, r)
                    } else {
                        Op::Product(v, r)
                    });
                    x = x.mul(rate.fine)?;
                }
                let sign = if negative { Rat::NEG_ONE } else { Rat::ONE };
                if balance::count_noun(&account.unit) && x.width()? == Rat::ONE && x.mid()?.d == 1 {
                    x = BoxQ::point(x.mid()?);
                }
                check = check.add(x.scale(sign)?)?;
                inputs.push((v, sign, transport));
            }
        } else {
            for id in account.measurements.difference(&account.total_measurements) {
                if account.premises.iter().any(|p| {
                    p.strip_prefix("transported via stated rate ")
                        .and_then(|t| t.split_whitespace().next())
                        == Some(id.as_str())
                }) {
                    continue;
                }
                let src = *coords.get(id).ok_or(Stop::Missing)?;
                let m = self.s.measurements.get(id).ok_or(Stop::Missing)?;
                let st = self.s.statements.get(&m.statement).ok_or(Stop::Missing)?;
                let v = *self.vars.get(id).ok_or(Stop::Missing)?;
                let key = account.record_keys.iter().find(|key| {
                    let k = crate::role::canonical_key(key);
                    src.record
                        .as_ref()
                        .is_some_and(|r| crate::role::canonical_key(r) == k)
                        || st.evidence.iter().any(|ev| {
                            ev.quote
                                .split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_')
                                .any(|t| crate::role::canonical_key(t) == k)
                                || self
                                    .s
                                    .sources
                                    .get(&ev.source)
                                    .is_some_and(|s| crate::role::canonical_key(&s.title) == k)
                        })
                });
                let identity = key.cloned().unwrap_or_else(|| format!("{src:?}"));
                if !seen.insert(identity) {
                    continue;
                }
                let mut x = self.p.trusted_assumptions.cost_0[v as usize].bounds;
                let negative = x.lo.n >= 0
                    && key.is_some_and(|k| {
                        account
                            .premises
                            .contains(&format!("{k} is deducted in the stated expression"))
                    });
                let mut transport = None;
                if src.dim != dst.dim {
                    let rate = crate::transport::rate(self.s, &a.index, src, dst)?;
                    let r = if let Some(mid) = &rate.measurement {
                        if !account.measurements.contains(mid) {
                            return Err(Stop::Unlicensed);
                        }
                        *self.vars.get(mid).ok_or(Stop::Missing)?
                    } else {
                        if !account.statements.contains(&rate.statement) {
                            return Err(Stop::Unlicensed);
                        }
                        let rv = self.fresh("stated rate", Op::Parameter(rate.raw_fine));
                        self.license(self.def[&rv], std::slice::from_ref(&rate.statement), &[]);
                        rv
                    };
                    transport = Some(if rate.inverse {
                        Op::Quotient(v, r)
                    } else {
                        Op::Product(v, r)
                    });
                    x = x.mul(rate.fine)?;
                }
                let sign = if negative { Rat::NEG_ONE } else { Rat::ONE };
                if balance::count_noun(&account.unit) && x.width()? == Rat::ONE && x.mid()?.d == 1 {
                    x = BoxQ::point(x.mid()?);
                }
                check = check.add(x.scale(sign)?)?;
                inputs.push((v, sign, transport.take()));
            }
        }
        if inputs.len() != account.checked_legs
            || check != account.sum.scale(crate::rat::unit_scale(&account.unit)?)?
        {
            return Err(Stop::Ambiguous);
        }
        for (mut v, sign, op) in inputs {
            if let Some(op) = op {
                v = self.fresh("typed transport", op);
                self.license(self.def[&v], &ids, &account.premises);
            }
            terms.push((v, sign));
        }
        let op = Op::Affine(terms, Rat::ZERO);
        if account.closed {
            self.bind(to, op, "closed control volume", &ids, &account.premises);
        } else {
            let known = self.fresh("known control-volume legs", op);
            self.license(self.def[&known], &ids, &account.premises);
            if !account.premises.iter().any(|p| p.contains("signed")) && check.lo.n >= 0 {
                self.license(self.p.rules.len(), &ids, &account.premises);
                self.p.rules.push(Rule::AtMost(known, to));
            }
        }
        Ok(())
    }
    fn gauges(&mut self, a: &Analysis<'_>) {
        for (k, rs) in &a.index.slots {
            if k.kind != "intensive" || k.per.is_empty() || k.period.is_empty() {
                continue;
            }
            let growth = crate::quotient::base_period(&k.per);
            let period = growth
                .as_ref()
                .map_or_else(|| k.period.clone(), |p| p.key());
            if let Some(base) = &growth
                && !crate::period::parse_key(&k.period).is_some_and(|now| {
                    base.is_calendar()
                        && now.period.is_calendar()
                        && base.cal() == now.period.cal()
                        && base.begins() < now.period.begins()
                })
            {
                continue;
            }
            if growth.is_none()
                && rs
                    .iter()
                    .any(|r| r.m.denominator().is_some_and(units::names_unit))
            {
                continue;
            }
            let amount = |name: &str, when: &str, den: bool| {
                let mut hits = self.slots.iter().filter(|(x, _)| {
                    x.entity == k.entity
                        && x.record == k.record
                        && x.metric == name
                        && x.period == when
                        && x.basis == k.basis
                        && x.arm == k.arm
                        && x.cohort == k.cohort
                        && x.kind != "intensive"
                        && x.per.is_empty()
                        && if den {
                            x.net_of.is_empty()
                        } else {
                            x.net_of == k.net_of
                        }
                });
                let (key, &v) = hits.next()?;
                hits.next().is_none().then_some((key.clone(), v))
            };
            let Some((num, n)) = amount(&k.metric, &k.period, false) else {
                continue;
            };
            let Some((den, d)) = amount(
                if growth.is_some() { &k.metric } else { &k.per },
                &period,
                growth.is_none(),
            ) else {
                continue;
            };
            if n == d || units::dim_product(&k.dim, &den.dim).as_ref() != Some(&num.dim) {
                continue;
            }
            let Some(&ratio) = self.slots.get(k) else {
                continue;
            };
            let sources = self.p.support([ratio]);
            let mut factor = ratio;
            if growth.is_some() {
                if !rs.iter().all(|r| {
                    r.exact.is_some_and(|v| {
                        v.lo.cmp_checked(Rat::NEG_ONE).is_ok_and(|o| o.is_gt())
                            && v.hi.cmp_checked(Rat::ONE).is_ok_and(|o| o.is_lt())
                    })
                }) {
                    continue;
                }
                factor = self.fresh(
                    "growth factor",
                    Op::Affine(vec![(ratio, Rat::ONE)], Rat::ONE),
                );
            }
            self.bind(
                n,
                Op::Product(d, factor),
                "gauge ratio",
                &sources,
                &["the stated denominator binds this quantity and period".into()],
            );
        }
    }
}

pub(crate) fn from_analysis(
    s: &State,
    scope: Option<&InquiryId>,
    a: &Analysis<'_>,
    report: &gates::GatesReport,
) -> WorldProgram {
    let mut c = Compiler {
        s,
        roots: crate::causal::canonical_sources(s),
        p: WorldProgram::default(),
        vars: BTreeMap::new(),
        slots: BTreeMap::new(),
        def: BTreeMap::new(),
        next: 0,
    };
    c.add_readings(a);
    c.printed(a);
    c.structural(a);
    c.gauges(a);
    for g in &report.gates {
        if let Gate::Open { condition, .. } = g {
            let entities: BTreeSet<_> = s
                .hyperlinks
                .values()
                .filter(|h| h.statement == *condition)
                .flat_map(|h| h.members.iter().map(|m| &m.entity))
                .collect();
            let vars =
                c.p.trusted_assumptions
                    .cost_0
                    .iter()
                    .filter(|l| entities.contains(&l.entity) || l.statement == *condition)
                    .map(|l| l.var)
                    .collect();
            c.license(c.p.rules.len(), std::slice::from_ref(condition), &[]);
            c.p.rules.push(Rule::Needs(condition.0.clone(), vars));
        }
    }
    for l in s.links.values().filter(|l| within(s, &l.statement, scope)) {
        let Some(polarity) = s.link_attrs.get(&l.id).and_then(|a| a.polarity) else {
            continue;
        };
        let unique = |e: &EntityId| {
            let mut xs = c
                .slots
                .iter()
                .filter_map(|(k, &v)| (&k.entity == e).then_some(v));
            let v = xs.next()?;
            xs.next().is_none().then_some(v)
        };
        if let (Some(from), Some(to)) = (unique(&l.src), unique(&l.dst)) {
            c.license(c.p.rules.len(), std::slice::from_ref(&l.statement), &[]);
            c.p.rules.push(Rule::SignOnly {
                from,
                to,
                sign: if polarity == Polarity::Promotes {
                    1
                } else {
                    -1
                },
            });
        }
    }
    if let Some(i) =
        c.p.rules
            .iter()
            .position(|r| matches!(r, Rule::AtMost(..) | Rule::AtLeast(..)))
        && c.p.reported_levels().is_some()
    {
        let ids: Vec<_> =
            c.p.trusted_assumptions
                .cost_0
                .iter()
                .filter(|l| l.quantum.is_some())
                .map(|l| l.statement.clone())
                .collect();
        c.p.trusted_assumptions.cost_1_plus.push(Premise{rule:i,cost:1,reason:"Reported-level scenario only: printed scalar levels are taken as exact; interval verdicts are unchanged".into(),origins:origins(s,&c.roots,&ids),statements:ids});
    }
    c.p
}

pub fn compile(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
) -> Result<WorldProgram, String> {
    let a = gates::analysis(s, scope, texts)?;
    let report = gates::from_analysis(s, scope, &a, texts);
    Ok(from_analysis(s, scope, &a, &report))
}

/// Read one immutable ledger prefix, without opening an index, cache or lock.
/// The digest and fold use the very same bytes, including event chronology.
pub fn pinned(root: &std::path::Path) -> Result<(State, String), String> {
    use sha2::{Digest, Sha256};
    use std::io::{BufRead, BufReader, Read};
    let f = std::fs::File::open(root.join("ledger/events.jsonl")).map_err(|e| e.to_string())?;
    let len = f.metadata().map_err(|e| e.to_string())?.len();
    let mut reader = BufReader::new(f.take(len));
    let mut state = State::default();
    let mut hash = Sha256::new();
    let mut read = 0u64;
    let mut line = Vec::new();
    while read < len {
        line.clear();
        let n = reader
            .by_ref()
            .take(64 * 1024 * 1024)
            .read_until(b'\n', &mut line)
            .map_err(|e| e.to_string())?;
        if n == 0 || !line.ends_with(b"\n") {
            return Err("incomplete or oversized ledger batch".into());
        }
        read += n as u64;
        hash.update(&line);
        if line.len() > 1 {
            let batch = crate::store::decode_batch(&line).map_err(|e| e.to_string())?;
            crate::state::apply(&mut state, &batch).map_err(|e| e.to_string())?;
        }
    }
    Ok((state, format!("{:x}", hash.finalize())))
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct OriginChange {
    pub origin: String,
    pub before: String,
    pub after: String,
    pub changed: bool,
}
#[derive(Clone, Debug, Serialize, PartialEq, Eq, Default)]
pub struct Sensitivity {
    pub origins: usize,
    pub tested: Vec<OriginChange>,
}

fn verdict(t: &Trace) -> String {
    if t.executions.iter().all(|e| {
        !e.base_conflicts.is_empty() || e.base_constraints.iter().any(|c| c.holds == Some(false))
    }) && !t.executions.is_empty()
    {
        "base conflict"
    } else if !t.complete {
        "incomplete"
    } else if t
        .executions
        .iter()
        .any(|e| !e.crossed_thresholds.is_empty())
    {
        "crossed"
    } else if t.checked {
        "checked"
    } else {
        "unbound"
    }
    .into()
}

fn sensitivity(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
    program: &WorldProgram,
    query: &Query,
    trace: &Trace,
) -> Sensitivity {
    let roots = crate::causal::canonical_sources(s);
    let mut counts = BTreeMap::<String, usize>::new();
    for leaf in &program.trusted_assumptions.cost_0 {
        for origin in &leaf.origins {
            *counts.entry(origin.clone()).or_default() += 1;
        }
    }
    for ids in program.licenses.values() {
        for origin in origins(s, &roots, ids) {
            *counts.entry(origin).or_default() += 1;
        }
    }
    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    let mut out = Sensitivity {
        origins: sorted.len(),
        tested: vec![],
    };
    let before = verdict(trace);
    for (origin, _) in sorted.into_iter().take(8) {
        let mut masked = s.clone();
        let drop: BTreeSet<_> = s
            .statements
            .keys()
            .filter(|id| origins(s, &roots, std::slice::from_ref(*id)).contains(&origin))
            .cloned()
            .collect();
        masked.statements.retain(|id, _| !drop.contains(id));
        masked.laws.retain(|id, _| !drop.contains(id));
        masked
            .measurements
            .retain(|_, m| !drop.contains(&m.statement));
        masked.links.retain(|_, m| !drop.contains(&m.statement));
        masked
            .hyperlinks
            .retain(|_, m| !drop.contains(&m.statement));
        masked.mentions.retain(|(st, _)| !drop.contains(st));
        masked.observations.retain(|id, _| !drop.contains(id));
        masked
            .sources
            .retain(|id, _| roots.get(id).unwrap_or(id).as_str() != origin);
        let remaining = texts
            .iter()
            .filter(|(k, _)| masked.sources.contains_key(k))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let replay = || -> Option<String> {
            let p = compile(&masked, scope, &remaining).ok()?;
            let rebind = |v: &Var| {
                let id = &program
                    .trusted_assumptions
                    .cost_0
                    .iter()
                    .find(|l| l.var == *v)?
                    .measurement;
                p.trusted_assumptions
                    .cost_0
                    .iter()
                    .find(|l| l.measurement == *id)
                    .map(|l| l.var)
            };
            let q = match query {
                Query::Do(v, b) => Query::Do(rebind(v)?, *b),
                Query::Shift(v, b) => Query::Shift(rebind(v)?, *b),
                q => q.clone(),
            };
            Some(verdict(&p.run(q).ok()?))
        };
        let after = replay().unwrap_or_else(|| "unavailable".into());
        out.tested.push(OriginChange {
            origin,
            changed: before != after,
            before: before.clone(),
            after,
        });
    }
    out
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Certificate {
    pub schema: String,
    pub snapshot: String,
    pub scope: Option<InquiryId>,
    pub query: Query,
    pub program: WorldProgram,
    pub program_sha256: String,
    pub trusted_assumptions: TrustedAssumptions,
    pub trace: Trace,
    pub sensitivity: Sensitivity,
    pub digest: String,
}
fn canonical<T: Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_value(value)
        .and_then(|v| serde_json::to_string(&v))
        .map_err(|e| e.to_string())
}
pub fn certificate(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
    snapshot: &str,
    query: Query,
) -> Result<Certificate, String> {
    let p = compile(s, scope, texts)?;
    let trace = p
        .run(query.clone())
        .map_err(|e| format!("world execution {e:?}"))?;
    let changes = sensitivity(s, scope, texts, &p, &query, &trace);
    let mut cert = Certificate {
        schema: "onto.world.v1".into(),
        snapshot: snapshot.into(),
        scope: scope.cloned(),
        query,
        program_sha256: sha256_hex(canonical(&p)?.as_bytes()),
        trusted_assumptions: p.trusted_assumptions.clone(),
        program: p,
        trace,
        sensitivity: changes,
        digest: String::new(),
    };
    cert.digest = sha256_hex(canonical(&cert)?.as_bytes());
    Ok(cert)
}

impl Certificate {
    pub fn json(&self) -> Result<String, String> {
        let text = canonical(self)?;
        if text.len() > MAX_CERTIFICATE_BYTES {
            return Err("certificate exceeds byte limit".into());
        }
        Ok(text)
    }
}

// Deserialize only inputs. Nothing else in an untrusted certificate ever
// becomes executable IR. Equality to the complete regenerated bytes also
// rejects reordered records, duplicate keys, extra fields and stale proofs.
#[derive(Deserialize)]
struct Header {
    query: Query,
    scope: Option<InquiryId>,
}
pub fn verify(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
    snapshot: &str,
    input: &str,
    pin: Option<&Query>,
) -> Result<Certificate, String> {
    if input.len() > MAX_CERTIFICATE_BYTES {
        return Err("certificate exceeds byte limit".into());
    }
    let header: Header = serde_json::from_str(input).map_err(|e| e.to_string())?;
    if header.scope.as_ref() != scope || pin.is_some_and(|q| *q != header.query) {
        return Err("scope or query does not match pin".into());
    }
    let fresh = certificate(s, scope, texts, snapshot, header.query)?;
    let expected = fresh.json()?;
    let mut escaped = false;
    let mut in_string = false;
    let mut canonical_input = String::with_capacity(input.len());
    for c in input.chars() {
        if !in_string && c.is_ascii_whitespace() {
            continue;
        }
        canonical_input.push(c);
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == '"' {
            in_string = !in_string;
        }
    }
    if canonical_input != expected {
        return Err("ledger, query, program or execution certificate mismatch".into());
    }
    Ok(fresh)
}

fn rust_box(b: BoxQ) -> String {
    format!("I(Q({},{}),Q({},{}))", b.lo.n, b.lo.d, b.hi.n, b.hi.d)
}
impl Certificate {
    /// Standalone arithmetic enclosure checks. String fields are escaped as
    /// Rust literals. Export is a pure formatter and has no compiler hook.
    pub fn rust(&self) -> Result<String, String> {
        let mut code = String::from(RUST_ARITHMETIC);
        let _ = writeln!(
            code,
            "const TRUSTED_ASSUMPTIONS:&str={:?};",
            canonical(&self.trusted_assumptions)?
        );
        let _ = writeln!(code, "const CERTIFICATE:&str={:?};", self.json()?);
        code.push_str(
            "fn main(){\nassert!(!TRUSTED_ASSUMPTIONS.is_empty() && !CERTIFICATE.is_empty());\n",
        );
        for e in &self.trace.executions {
            for (v, d) in &e.deltas {
                if let (Some(x), Some(y)) = (e.base.get(v), e.values.get(v)) {
                    let _ = writeln!(
                        code,
                        "assert!({}.sub({}).contains({}));",
                        rust_box(*y),
                        rust_box(*x),
                        rust_box(*d)
                    );
                }
            }
            for (values, rows) in [(&e.base, &e.base_constraints), (&e.values, &e.constraints)] {
                for row in rows {
                    let (a, b) =
                        sides(&self.program.rules[row.rule]).ok_or("invalid constraint")?;
                    let _ = writeln!(
                        code,
                        "assert!({}.sub({}).contains({}));",
                        rust_box(values[&a]),
                        rust_box(values[&b]),
                        rust_box(row.slack)
                    );
                }
                for rule in &self.program.rules {
                    let Rule::Defines { to, op, .. } = rule else {
                        continue;
                    };
                    let Some(v) = values.get(to) else { continue };
                    if std::ptr::eq(values, &e.values)
                        && matches!(&self.query,Query::Shift(x,_)|Query::Do(x,_) if x==to)
                    {
                        continue;
                    }
                    let lit = |x: &Var| values.get(x).copied().map(rust_box);
                    let expr = match op {
                        Op::Observe(_, x) | Op::Parameter(x) => Some(rust_box(*x)),
                        Op::Product(x, y) | Op::Quotient(x, y) => {
                            lit(x).zip(lit(y)).map(|(a, b)| {
                                format!(
                                    "{a}.{}({b})",
                                    if matches!(op, Op::Product(..)) {
                                        "mul"
                                    } else {
                                        "div"
                                    }
                                )
                            })
                        }
                        Op::Affine(xs, c) => {
                            xs.iter()
                                .try_fold(rust_box(BoxQ::point(*c)), |acc, (x, k)| {
                                    Some(format!(
                                        "{acc}.add({}.mul({}))",
                                        lit(x)?,
                                        rust_box(BoxQ::point(*k))
                                    ))
                                })
                        }
                        Op::Lag { .. } | Op::Select { .. } => None,
                    };
                    if let Some(expr) = expr {
                        let _ = writeln!(code, "assert!({expr}.contains({}));", rust_box(*v));
                    }
                }
            }
        }
        code.push_str("}\n");
        Ok(code)
    }
}
const RUST_ARITHMETIC: &str = r#"#![forbid(unsafe_code)]
#![allow(dead_code)]
// Arithmetic enclosure certificate. trusted_assumptions are literal data.
// Full ledger provenance and query replay require onto world verify.
#[derive(Clone,Copy)] struct Q(i128,i128);
#[derive(Clone,Copy)] struct I(Q,Q);
impl Q {
 fn mul(self,b:Self)->Self{Self(self.0.checked_mul(b.0).unwrap(),self.1.checked_mul(b.1).unwrap()).reduce()}
 fn add(self,b:Self)->Self{Self(self.0.checked_mul(b.1).unwrap().checked_add(b.0.checked_mul(self.1).unwrap()).unwrap(),self.1.checked_mul(b.1).unwrap()).reduce()}
 fn reduce(self)->Self{assert!(self.1>0);let(mut x,mut y)=(self.0.unsigned_abs(),self.1 as u128);while y!=0{(x,y)=(y,x%y)} Self(self.0/(x as i128),self.1/(x as i128))}
 fn neg(self)->Self{Self(self.0.checked_neg().unwrap(),self.1)}
 fn le(self,b:Self)->bool{self.0.checked_mul(b.1).unwrap()<=b.0.checked_mul(self.1).unwrap()}
 fn inv(self)->Self{Self(self.0.signum()*self.1,self.0.checked_abs().unwrap()).reduce()}
}
impl I{
 fn contains(self,b:Self)->bool{self.0.le(b.0)&&b.0.le(b.1)&&b.1.le(self.1)}
 fn add(self,b:Self)->Self{Self(self.0.add(b.0),self.1.add(b.1))}
 fn sub(self,b:Self)->Self{self.add(Self(b.1.neg(),b.0.neg()))}
 fn mul(self,b:Self)->Self{let mut z=self.0.mul(b.0);let mut w=z;for x in [self.0.mul(b.1),self.1.mul(b.0),self.1.mul(b.1)]{if x.le(z){z=x}if w.le(x){w=x}} Self(z,w)}
 fn div(self,b:Self)->Self{assert!(b.0.0>0||b.1.0<0);self.mul(Self(b.1.inv(),b.0.inv()))}
}
"#;
