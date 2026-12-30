//! Additional verified diagnostics. These are deliberately separate from
//! the linear subsystem's verdict and its accounting for excluded rules.
use super::{LinearRow, fmt_rat, to_krat};
use crate::{
    kernel::{
        Checked, Rat, Stop,
        lin::{RequestMeter, scratch_bytes},
        sheaf_h1::{
            MonomialOutcome, MonomialRow, check_amgm_contradiction, check_monomial_cancellation,
        },
        tropical::{ParamEdge, TropicalGraph, TropicalRegimeOutcome, solve_parametric_tropical},
    },
    program::{Op, Rule, Var, WorldProgram},
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticOrigin {
    Rule(usize),
    ObservedOutput(Var),
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct AmGmReport {
    pub sum_rule: usize,
    pub product_rule: usize,
    pub sum_origin: DiagnosticOrigin,
    pub product_origin: DiagnosticOrigin,
    pub sum: String,
    pub product: String,
    pub sum_squared: String,
    pub four_product: String,
    pub proof_verified: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct CoprimeReport {
    pub generators: Vec<String>,
    pub non_zero_base_idx: usize,
    pub net_exponent: String,
    pub terms: Vec<(DiagnosticOrigin, String)>,
    pub proof_verified: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct ParametricTropicalReport {
    pub parameter: &'static str,
    pub status: &'static str,
    pub t_max: String,
    pub dropped_rows: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub t_star: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub strict_binding: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bracket: Option<[String; 2]>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cycle_rows: Vec<usize>,
    pub proof_verified: bool,
}

fn observations(
    program: &WorldProgram,
) -> impl Iterator<Item = (Var, crate::rat::BoxQ, DiagnosticOrigin)> + '_ {
    program
        .rules
        .iter()
        .enumerate()
        .filter_map(|(i, rule)| {
            if let Rule::Defines {
                to,
                op: Op::Observe(_, b) | Op::Parameter(b),
                ..
            } = rule
            {
                Some((*to, *b, DiagnosticOrigin::Rule(i)))
            } else {
                None
            }
        })
        .chain(
            program
                .observed_outputs
                .iter()
                .map(|(&v, &b)| (v, b, DiagnosticOrigin::ObservedOutput(v))),
        )
}

fn pair(a: Var, b: Var) -> (Var, Var) {
    (a.min(b), a.max(b))
}

pub(super) fn amgm(
    program: &WorldProgram,
    meter: &mut RequestMeter,
) -> Checked<Option<AmGmReport>> {
    let mut points = BTreeMap::new();
    for (v, b, origin) in observations(program) {
        meter.charge_search(1)?;
        if b.lo == b.hi {
            points.insert(v, (to_krat(b.lo)?, origin));
        }
    }
    let mut sums = BTreeMap::new();
    for (i, rule) in program.rules.iter().enumerate() {
        meter.charge_search(1)?;
        let Rule::Defines {
            to,
            op: Op::Affine(terms, bias),
            ..
        } = rule
        else {
            continue;
        };
        if bias.n != 0 {
            continue;
        }
        let Some(&(s, origin)) = points.get(to) else {
            continue;
        };
        let vars = match terms.as_slice() {
            [(a, x), (b, y)] if to_krat(*x)? == Rat::ONE && to_krat(*y)? == Rat::ONE => {
                pair(*a, *b)
            }
            [(a, x)] if to_krat(*x)? == Rat::integer(2) => (*a, *a),
            _ => continue,
        };
        sums.insert(vars, (i, s, origin));
    }
    for (i, rule) in program.rules.iter().enumerate() {
        meter.charge_search(1)?;
        let Rule::Defines {
            to,
            op: Op::Product(a, b),
            ..
        } = rule
        else {
            continue;
        };
        let Some(&(sum_rule, s, sum_origin)) = sums.get(&pair(*a, *b)) else {
            continue;
        };
        let Some(&(p, product_origin)) = points.get(to) else {
            continue;
        };
        meter.charge_search(3)?;
        meter.charge_replay(3)?;
        if let Some(c) = check_amgm_contradiction(s, p)? {
            return Ok(Some(AmGmReport {
                sum_rule,
                product_rule: i,
                sum_origin,
                product_origin,
                sum: fmt_rat(s),
                product: fmt_rat(p),
                sum_squared: fmt_rat(c.sum_squared),
                four_product: fmt_rat(c.four_product),
                proof_verified: true,
            }));
        }
    }
    Ok(None)
}

/// out = x * y, or out = scale * x when y is absent.
struct Product {
    out: Var,
    x: Var,
    y: Option<Var>,
    scale: Rat,
    rule: usize,
}

impl Product {
    fn vars(&self) -> impl Iterator<Item = Var> {
        [self.out, self.x].into_iter().chain(self.y)
    }
}

pub(super) fn coprime(
    program: &WorldProgram,
    meter: &mut RequestMeter,
) -> Checked<Option<CoprimeReport>> {
    let mut facts = Vec::new();
    let mut nonzero = BTreeSet::new();
    for (v, b, origin) in observations(program) {
        meter.charge_search(1)?;
        if b.lo.n > 0 || b.hi.n < 0 {
            nonzero.insert(v);
            if b.lo == b.hi {
                facts.push((v, to_krat(b.lo)?.abs()?, origin));
            }
        }
    }
    let mut laws = Vec::new();
    for (i, rule) in program.rules.iter().enumerate() {
        meter.charge_search(1)?;
        let (out, x, y, scale) = match rule {
            Rule::Defines {
                to,
                op: Op::Product(a, b),
                ..
            } => (*to, *a, Some(*b), Rat::ONE),
            Rule::Defines {
                to,
                op: Op::Quotient(a, b),
                ..
            } => (*a, *to, Some(*b), Rat::ONE),
            Rule::Equals(a, b) => (*a, *b, None, Rat::ONE),
            Rule::Defines {
                to,
                op: Op::Affine(terms, bias),
                ..
            } if bias.n == 0 => {
                let [(v, k)] = terms.as_slice() else { continue };
                if k.n == 0 {
                    continue;
                }
                (*to, *v, None, to_krat(*k)?.abs()?)
            }
            _ => continue,
        };
        laws.push(Product {
            out,
            x,
            y,
            scale,
            rule: i,
        });
    }
    // Magnitudes are positive only after nonzero has been established.
    // In particular a shared zero factor cannot be cancelled.
    loop {
        let before = nonzero.len();
        meter.charge_search(laws.len() as u64)?;
        for law in &laws {
            if nonzero.contains(&law.out) {
                nonzero.insert(law.x);
                nonzero.extend(law.y);
            } else if nonzero.contains(&law.x) && law.y.is_none_or(|v| nonzero.contains(&v)) {
                nonzero.insert(law.out);
            }
        }
        if nonzero.len() == before {
            break;
        }
    }
    laws.retain(|law| law.vars().all(|v| nonzero.contains(&v)));
    if !laws.iter().any(|law| law.y.is_some()) {
        return Ok(None);
    }
    let vars: BTreeSet<_> = laws.iter().flat_map(Product::vars).collect();
    let col: BTreeMap<_, _> = vars.into_iter().enumerate().map(|(i, v)| (v, i)).collect();
    facts.retain(|(v, _, _)| col.contains_key(v));
    let n = col.len();
    let k = facts.len().checked_add(laws.len()).ok_or(Stop::Limit)?;
    let bytes = scratch_bytes::<i32>(k.checked_mul(n).ok_or(Stop::Limit)?)?
        .checked_add(scratch_bytes::<(MonomialRow, DiagnosticOrigin)>(k)?)
        .ok_or(Stop::Limit)?;
    meter.with_scratch(bytes, |m| {
        m.charge_search((k * n) as u64)?;
        let mut origins = Vec::with_capacity(k);
        let mut rows = Vec::with_capacity(k);
        let mut push = |exponents, rhs, source| -> Checked<()> {
            let origin = u32::try_from(origins.len()).map_err(|_| Stop::Limit)?;
            origins.push(source);
            rows.push(MonomialRow {
                exponents,
                rhs,
                origin,
            });
            Ok(())
        };
        for (v, value, source) in facts {
            let mut a = vec![0; n];
            a[col[&v]] = 1;
            push(a, value, source)?;
        }
        for law in laws {
            let mut a = vec![0; n];
            a[col[&law.out]] += 1;
            a[col[&law.x]] -= 1;
            if let Some(y) = law.y {
                a[col[&y]] -= 1;
            }
            push(a, law.scale, DiagnosticOrigin::Rule(law.rule))?;
        }
        let MonomialOutcome::Contradiction(c) = check_monomial_cancellation(n, &rows, m)? else {
            return Ok(None);
        };
        Ok(Some(CoprimeReport {
            generators: c
                .coprime_base
                .generators
                .iter()
                .map(i128::to_string)
                .collect(),
            non_zero_base_idx: c.non_zero_base_idx,
            net_exponent: c.net_exponent.to_string(),
            terms: origins
                .into_iter()
                .zip(c.row_multipliers)
                .filter(|(_, z)| *z != 0)
                .map(|(source, z)| (source, z.to_string()))
                .collect(),
            proof_verified: true,
        }))
    })
}

/// WorldProgram has no time slopes. Measure the common additional margin
/// on explicit comparisons only. Observations and identities stay fixed.
pub(super) fn parametric(
    graph: &TropicalGraph,
    row_ids: &[usize],
    rows: &[LinearRow],
    dropped: usize,
    program: &WorldProgram,
    meter: &mut RequestMeter,
) -> Checked<Option<ParametricTropicalReport>> {
    if graph.arcs.len() != row_ids.len() {
        return Err(Stop::Invalid);
    }
    meter.with_scratch(scratch_bytes::<ParamEdge>(row_ids.len())?, |m| {
        m.charge_search(row_ids.len() as u64)?;
        let mut edges = Vec::with_capacity(row_ids.len());
        let mut max_weight = Rat::ZERO;
        for (arc, &ri) in graph.arcs.iter().zip(row_ids) {
            let comparison = rows[ri].rule_index.filter(|&i| {
                matches!(
                    program.rules.get(i),
                    Some(Rule::AtMost(..) | Rule::AtLeast(..))
                )
            });
            edges.push(ParamEdge {
                from: arc.from,
                to: arc.to,
                a: arc.weight,
                b: if comparison.is_some() {
                    Rat::ONE
                } else {
                    Rat::ZERO
                },
                strict: comparison.is_some_and(|i| program.strict.contains(&i)),
                document: arc.document,
            });
            max_weight = max_weight.max(arc.weight)?;
        }
        if edges.iter().all(|e| e.b.n == 0) {
            return Ok(None);
        }
        // A simple cycle has at most V edges and any positive B is at least
        // one. Thus this endpoint covers every possible finite contact.
        let end = max_weight.mul(Rat::integer(graph.vertices as i128))?;
        let outcome = solve_parametric_tropical(graph.vertices, &edges, end, m)?;
        let mut report = ParametricTropicalReport {
            parameter: "common_comparison_margin",
            status: "feasible_through_endpoint",
            t_max: fmt_rat(end),
            dropped_rows: dropped,
            t_star: None,
            strict_binding: None,
            bracket: None,
            cycle_rows: Vec::new(),
            proof_verified: true,
        };
        let cycle = match outcome {
            TropicalRegimeOutcome::BaseInfeasible { cycle } => {
                report.status = "base_infeasible";
                cycle
            }
            TropicalRegimeOutcome::FeasibleThroughEndpoint { .. } => vec![],
            TropicalRegimeOutcome::Boundary(c) => {
                report.status = "boundary";
                report.t_star = Some(fmt_rat(c.t_star));
                report.strict_binding = Some(c.strict_binding);
                c.binding_cycle
            }
            TropicalRegimeOutcome::Bracketed {
                lo,
                hi,
                upper_cycle,
            } => {
                report.status = "bracketed";
                report.bracket = Some([fmt_rat(lo), fmt_rat(hi)]);
                upper_cycle
            }
        };
        report.cycle_rows = cycle.into_iter().map(|i| row_ids[i]).collect();
        Ok(Some(report))
    })
}
