//! First contact of affine difference constraints. For a feasible base, every
//! obstructing cycle to the right of zero has positive total slope. Moving to
//! its exact ratio strictly decreases the trial time unless it is already tight.
use crate::kernel::{
    Checked, Rat, Stop,
    graph_alg::tarjan,
    lin::{RequestMeter, scratch_bytes},
    rat::{gcd, require},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParamEdge {
    pub from: usize,
    pub to: usize,
    pub a: Rat,
    pub b: Rat,
    pub strict: bool,
    pub document: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TropicalRegimeCertificate {
    pub t_star: Rat,
    pub strict_binding: bool,
    pub pot_zero: Vec<Rat>,
    pub pot_star: Vec<Rat>,
    pub binding_cycle: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TropicalRegimeOutcome {
    BaseInfeasible {
        cycle: Vec<usize>,
    },
    FeasibleThroughEndpoint {
        pot_zero: Vec<Rat>,
        pot_end: Vec<Rat>,
    },
    Boundary(TropicalRegimeCertificate),
    /// An upper bound on the first ratio, conditional on a feasible base.
    /// This variant makes no feasibility or exact-contact claim.
    Bracketed {
        lo: Rat,
        hi: Rat,
        upper_cycle: Vec<usize>,
    },
}

fn validate(n: usize, edges: &[ParamEdge], end: Rat) -> Checked<()> {
    end.validate()?;
    require(end.n >= 0)?;
    for e in edges {
        require(e.from < n && e.to < n)?;
        e.a.validate()?;
        e.b.validate()?;
    }
    Ok(())
}

fn times(x: i128, y: i128) -> Checked<i128> {
    x.checked_mul(y).ok_or(Stop::Overflow)
}

fn plus(x: i128, y: i128) -> Checked<i128> {
    x.checked_add(y).ok_or(Stop::Overflow)
}

/// A single LCM for the entire graph, including both coefficients of every
/// edge. At p/q the only distance unit is 1 / (q * lcm).
struct Scaled<'a> {
    n: usize,
    edges: &'a [ParamEdge],
    lcm: i128,
    coeffs: Vec<(i128, i128)>,
}

enum Pass {
    Potential(Vec<Rat>),
    Cycle(Vec<usize>),
}

impl<'a> Scaled<'a> {
    fn new(n: usize, edges: &'a [ParamEdge]) -> Checked<Self> {
        let mut lcm = 1_i128;
        for e in edges {
            for d in [e.a.d, e.b.d] {
                lcm = times(lcm / gcd(lcm as u128, d as u128) as i128, d)?;
            }
        }
        let scaled = |x: Rat| times(x.n, lcm / x.d);
        let coeffs = edges
            .iter()
            .map(|e| Ok((scaled(e.a)?, scaled(e.b)?)))
            .collect::<Checked<_>>()?;
        Ok(Self {
            n,
            edges,
            lcm,
            coeffs,
        })
    }

    fn ratio(&self, cycle: &[usize]) -> Checked<Rat> {
        let (mut a, mut b) = (0, 0);
        for &i in cycle {
            a = plus(a, self.coeffs[i].0)?;
            b = plus(b, self.coeffs[i].1)?;
        }
        require(a >= 0 && b > 0)?;
        Rat::new(a, b)
    }

    fn cycle(&self, mut v: usize, pred: &[usize]) -> Checked<Vec<usize>> {
        let previous = |v: usize| self.edges.get(pred[v]).map(|e| e.from).ok_or(Stop::Invalid);
        for _ in 0..self.n {
            v = previous(v)?;
        }
        let start = v;
        let mut indices = Vec::with_capacity(self.n);
        loop {
            require(indices.len() < self.n)?;
            indices.push(pred[v]);
            v = previous(v)?;
            if v == start {
                indices.reverse();
                return Ok(indices);
            }
        }
    }

    /// Lexicographic distances use the second integer only to break ties.
    /// In a feasible graph a shortest simple path has at most n-1 strict
    /// edges, so replacing one infinitesimal by 1/(n+1) scaled units is safe.
    /// A directional pass tests for closed contact exactly at the endpoint.
    fn pass(&self, t: Rat, mode: Mode, meter: &mut RequestMeter) -> Checked<Pass> {
        let unit = times(self.lcm, t.d)?;
        let mut weights = Vec::with_capacity(self.edges.len());
        meter.charge_search((self.n + self.edges.len()) as u64)?;
        for (&(a, b), e) in self.coeffs.iter().zip(self.edges) {
            let w = times(a, t.d)?
                .checked_sub(times(b, t.n)?)
                .ok_or(Stop::Overflow)?;
            let tie = match mode {
                Mode::Strict => -i128::from(e.strict),
                Mode::Closed => 0,
                Mode::Right => b.checked_neg().ok_or(Stop::Overflow)?,
            };
            weights.push((w, tie));
        }
        let mut dist = vec![(0_i128, 0_i128); self.n];
        let mut pred = vec![usize::MAX; self.n];
        for round in 0..self.n {
            meter.charge_search(self.edges.len() as u64)?;
            let mut last = None;
            for (i, (e, &(w, tie))) in self.edges.iter().zip(&weights).enumerate() {
                let (d, k) = dist[e.from];
                let next = (plus(d, w)?, plus(k, tie)?);
                if next < dist[e.to] {
                    dist[e.to] = next;
                    pred[e.to] = i;
                    last = Some(e.to);
                }
            }
            let Some(v) = last else { break };
            if round + 1 == self.n {
                meter.charge_search(2 * self.n as u64)?;
                return Ok(Pass::Cycle(self.cycle(v, &pred)?));
            }
        }
        if matches!(mode, Mode::Right) {
            return Ok(Pass::Potential(Vec::new()));
        }
        let scale = self.n as i128 + 1;
        let pot = dist
            .into_iter()
            .map(|(d, k)| {
                if k == 0 {
                    Rat::new(d, unit)
                } else {
                    Rat::new(plus(times(d, scale)?, k)?, times(unit, scale)?)
                }
            })
            .collect::<Checked<_>>()?;
        Ok(Pass::Potential(pot))
    }

    fn search(&self, end: Rat, meter: &mut RequestMeter) -> Checked<TropicalRegimeOutcome> {
        use TropicalRegimeOutcome::*;
        let pot_zero = match self.pass(Rat::ZERO, Mode::Strict, meter)? {
            Pass::Cycle(cycle) => return Ok(BaseInfeasible { cycle }),
            Pass::Potential(pot) => pot,
        };
        let mut upper = None;
        let mut t = end;
        // The meter also bounds every individual relaxation pass.
        for _ in 0..128 {
            let trial = if t.n == 0 {
                Ok(Pass::Potential(pot_zero.clone()))
            } else {
                self.pass(t, Mode::Strict, meter)
            };
            let mut cycle = match trial {
                Err(Stop::Limit) if upper.is_some() => break,
                Err(e) => return Err(e),
                Ok(Pass::Potential(pot_star)) => {
                    // At t_max a non-strict zero cycle need not have caused
                    // any relaxation. Probe the right derivative on ties.
                    let binding_cycle = match upper {
                        Some(c) => c,
                        None => match self.pass(t, Mode::Right, meter)? {
                            Pass::Cycle(c) => c,
                            Pass::Potential(_) => {
                                return Ok(FeasibleThroughEndpoint {
                                    pot_zero,
                                    pot_end: pot_star,
                                });
                            }
                        },
                    };
                    return Ok(Boundary(TropicalRegimeCertificate {
                        t_star: t,
                        strict_binding: false,
                        pot_zero,
                        pot_star,
                        binding_cycle,
                    }));
                }
                Ok(Pass::Cycle(c)) => c,
            };
            let mut next = self.ratio(&cycle)?;
            if next == t {
                // A strict zero cycle may mask another, negative cycle.
                // Only a closed potential at the same t certifies contact.
                match self.pass(t, Mode::Closed, meter) {
                    Ok(Pass::Potential(pot_star)) => {
                        return Ok(Boundary(TropicalRegimeCertificate {
                            t_star: t,
                            strict_binding: true,
                            pot_zero,
                            pot_star,
                            binding_cycle: cycle,
                        }));
                    }
                    Ok(Pass::Cycle(c)) => {
                        cycle = c;
                        next = self.ratio(&cycle)?;
                    }
                    Err(Stop::Limit) => {
                        upper = Some(cycle);
                        break;
                    }
                    Err(e) => return Err(e),
                }
            }
            require(next.cmp_checked(t)?.is_lt())?;
            if next.n == 0 {
                return Ok(Boundary(TropicalRegimeCertificate {
                    t_star: Rat::ZERO,
                    strict_binding: false,
                    pot_star: pot_zero.clone(),
                    pot_zero,
                    binding_cycle: cycle,
                }));
            }
            t = next;
            upper = Some(cycle);
        }
        Ok(Bracketed {
            lo: Rat::ZERO,
            hi: t,
            upper_cycle: upper.ok_or(Stop::Limit)?,
        })
    }
}

#[derive(Clone, Copy)]
enum Mode {
    Strict,
    Closed,
    Right,
}

/// Solve on [0, t_max]. A limit before any upper witness is available is a
/// refusal. All other returned results are checked on the original rationals.
pub fn solve_parametric_tropical(
    n_verts: usize,
    edges: &[ParamEdge],
    t_max: Rat,
    meter: &mut RequestMeter,
) -> Checked<TropicalRegimeOutcome> {
    meter.charge_search(1 + 3 * edges.len() as u64)?;
    validate(n_verts, edges, t_max)?;
    let bytes = scratch_bytes::<(Rat, Rat, Rat, usize, usize, usize)>(n_verts)?
        .checked_add(scratch_bytes::<[i128; 4]>(edges.len())?)
        .ok_or(Stop::Limit)?;
    let outcome = meter.with_scratch(bytes, |m| Scaled::new(n_verts, edges)?.search(t_max, m))?;
    verify_parametric_tropical(n_verts, edges, t_max, &outcome, meter)?;
    Ok(outcome)
}

fn replay_cycle(n: usize, edges: &[ParamEdge], cycle: &[usize]) -> Checked<(Rat, Rat, bool)> {
    require(!cycle.is_empty() && cycle.len() <= n)?;
    let mut seen = vec![false; n];
    let start = edges.get(cycle[0]).ok_or(Stop::Invalid)?.from;
    let (mut v, mut a, mut b, mut strict) = (start, Rat::ZERO, Rat::ZERO, false);
    for &i in cycle {
        let e = edges.get(i).ok_or(Stop::Invalid)?;
        require(e.from == v && !seen[v])?;
        seen[v] = true;
        v = e.to;
        a = a.add(e.a)?;
        b = b.add(e.b)?;
        strict |= e.strict;
    }
    require(v == start)?;
    Ok((a, b, strict))
}

fn replay_potential(
    n: usize,
    edges: &[ParamEdge],
    t: Rat,
    pot: &[Rat],
    strict: bool,
) -> Checked<()> {
    require(pot.len() == n)?;
    for x in pot {
        x.validate()?;
    }
    for e in edges {
        let lhs = pot[e.to].sub(pot[e.from])?;
        let bound = e.a.sub(e.b.mul(t)?)?;
        let cmp = lhs.cmp_checked(bound)?;
        require(cmp.is_lt() || (cmp.is_eq() && !(strict && e.strict)))?;
    }
    Ok(())
}

/// With a closed potential a cycle has zero weight iff every edge is tight.
/// Thus a different, tied strict cycle cannot be hidden by a non-strict one.
fn exclude_strict_ties(
    edges: &[ParamEdge],
    t: Rat,
    pot: &[Rat],
    meter: &mut RequestMeter,
) -> Checked<()> {
    if !edges.iter().any(|e| e.strict) {
        return Ok(());
    }
    let tight = |e: &ParamEdge| -> Checked<bool> {
        Ok(pot[e.to].sub(pot[e.from])? == e.a.sub(e.b.mul(t)?)?)
    };
    let bytes = scratch_bytes::<(Vec<usize>, [usize; 4])>(pot.len())?
        .checked_add(scratch_bytes::<[usize; 2]>(edges.len())?)
        .ok_or(Stop::Limit)?;
    meter.with_scratch(bytes, |m| {
        let mut adj = vec![vec![]; pot.len()];
        for e in edges {
            if tight(e)? {
                adj[e.from].push(e.to);
            }
        }
        let components = m.with_budget(true, |b| tarjan(&adj, b))?;
        for e in edges.iter().filter(|e| e.strict) {
            require(components.of[e.from] != components.of[e.to] || !tight(e)?)?;
        }
        Ok(())
    })
}

/// Independent linear replay. No Bellman-Ford, cycle search, or denominator
/// clearing is shared with the solver.
pub fn verify_parametric_tropical(
    n_verts: usize,
    edges: &[ParamEdge],
    t_max: Rat,
    outcome: &TropicalRegimeOutcome,
    meter: &mut RequestMeter,
) -> Checked<()> {
    use TropicalRegimeOutcome::*;
    let steps = n_verts
        .checked_add(edges.len())
        .and_then(|x| x.checked_mul(7))
        .and_then(|x| x.checked_add(1))
        .ok_or(Stop::Limit)?;
    meter.charge_replay(steps as u64)?;
    validate(n_verts, edges, t_max)?;
    let cycle = |indices: &[usize], m: &mut RequestMeter| {
        m.with_scratch(scratch_bytes::<bool>(n_verts)?, |_| {
            replay_cycle(n_verts, edges, indices)
        })
    };
    match outcome {
        BaseInfeasible { cycle: indices } => {
            let (a, _, strict) = cycle(indices, meter)?;
            require(a.n < 0 || (a.n == 0 && strict))
        }
        FeasibleThroughEndpoint { pot_zero, pot_end } => {
            replay_potential(n_verts, edges, Rat::ZERO, pot_zero, true)?;
            replay_potential(n_verts, edges, t_max, pot_end, true)
        }
        Boundary(c) => {
            require(c.t_star.n >= 0 && !c.t_star.cmp_checked(t_max)?.is_gt())?;
            replay_potential(n_verts, edges, Rat::ZERO, &c.pot_zero, true)?;
            replay_potential(n_verts, edges, c.t_star, &c.pot_star, false)?;
            let (a, b, strict) = cycle(&c.binding_cycle, meter)?;
            require(b.n > 0 && a == b.mul(c.t_star)? && strict == c.strict_binding)?;
            if !strict {
                exclude_strict_ties(edges, c.t_star, &c.pot_star, meter)?;
            }
            Ok(())
        }
        Bracketed {
            lo,
            hi,
            upper_cycle,
        } => {
            require(*lo == Rat::ZERO && hi.n > 0 && !hi.cmp_checked(t_max)?.is_gt())?;
            let (a, b, _) = cycle(upper_cycle, meter)?;
            require(b.n > 0 && a == b.mul(*hi)?)
        }
    }
}
