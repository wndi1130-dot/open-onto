//! V14 D4. The oracle enumerates simple cycles, independently of the solver.
use onto_core::kernel::{
    Checked, Rat, Stop,
    lin::RequestMeter,
    tropical::{
        ParamEdge, TropicalRegimeOutcome as Outcome, solve_parametric_tropical,
        verify_parametric_tropical,
    },
};

fn r(n: i128) -> Rat {
    Rat::integer(n)
}

fn edge(from: usize, to: usize, a: i128, b: i128, strict: bool) -> ParamEdge {
    ParamEdge {
        from,
        to,
        a: r(a),
        b: r(b),
        strict,
        document: 0,
    }
}

#[derive(Default)]
struct Oracle {
    bad_base: bool,
    contact: Option<(Rat, bool)>,
}

impl Oracle {
    fn visit(
        &mut self,
        edges: &[ParamEdge],
        start: usize,
        at: usize,
        seen: u16,
        acc: (Rat, Rat, bool),
    ) -> Checked<()> {
        for e in edges.iter().filter(|e| e.from == at && e.to >= start) {
            let (a, b, strict) = (acc.0.add(e.a)?, acc.1.add(e.b)?, acc.2 || e.strict);
            if e.to == start {
                self.bad_base |= a.n < 0 || (a.n == 0 && strict);
                if b.n > 0 {
                    let ratio = a.div(b)?;
                    match self.contact {
                        Some((best, s)) if best == ratio => {
                            self.contact = Some((best, s || strict))
                        }
                        Some((best, _)) if best.cmp_checked(ratio)?.is_lt() => {}
                        _ => self.contact = Some((ratio, strict)),
                    }
                }
            } else if seen & (1 << e.to) == 0 {
                self.visit(edges, start, e.to, seen | (1 << e.to), (a, b, strict))?;
            }
        }
        Ok(())
    }
}

fn compare(n: usize, edges: &[ParamEdge], end: Rat) -> Checked<()> {
    let mut reference = Oracle::default();
    for start in 0..n {
        reference.visit(edges, start, start, 1 << start, (r(0), r(0), false))?;
    }
    let mut meter = RequestMeter::default();
    let outcome = solve_parametric_tropical(n, edges, end, &mut meter)?;
    verify_parametric_tropical(n, edges, end, &outcome, &mut meter)?;
    assert_eq!(meter.live_scratch_bytes, 0);
    if reference.bad_base {
        assert!(
            matches!(outcome, Outcome::BaseInfeasible { .. }),
            "{outcome:?}"
        );
    } else if let Some((time, strict)) = reference.contact
        && !time.cmp_checked(end)?.is_gt()
    {
        let Outcome::Boundary(c) = outcome else {
            panic!("missed {time}: {outcome:?}")
        };
        assert_eq!((c.t_star, c.strict_binding), (time, strict), "{edges:?}");
    } else {
        assert!(
            matches!(outcome, Outcome::FeasibleThroughEndpoint { .. }),
            "{outcome:?}"
        );
    }
    Ok(())
}

#[test]
fn v14_d4_all_simple_cycles_48_graphs() -> Checked<()> {
    for case in 0..48_usize {
        let n = case % 8 + 1;
        let mut edges = Vec::new();
        for u in 0..n {
            for v in 0..n {
                let k = (case + 13) * (u + 11) + (v + 7) * (case + 3 * u + 1);
                if v != (u + 1) % n && (u == v || k % 5 > 1) {
                    continue;
                }
                let mut e = edge(u, v, 0, 0, k % 7 == 0);
                // Telescoping vertex offsets allow negative weights at zero.
                e.a = Rat::new((k % 9 + 1) as i128, (k % 3 + 1) as i128)?
                    .add(r(v as i128 - u as i128))?;
                e.b = Rat::new((k % 11) as i128 - 4, (k % 4 + 1) as i128)?;
                edges.push(e);
            }
        }
        match case / 8 {
            0 => edges.push(edge(0, 0, 0, 2, false)),
            1 => edges.push(edge(0, 0, 0, -3, true)),
            2 => edges.push(edge(n - 1, n - 1, -1, -2, false)),
            3 => edges.iter_mut().for_each(|e| e.b = r(-1)),
            4 => edges.extend([edge(0, 0, 1, 2, false), edge(n - 1, n - 1, 2, 4, true)]),
            _ => {}
        }
        compare(n, &edges, r(9))?;
    }
    Ok(())
}

#[test]
fn v14_d4_every_labeling_of_the_three_vertex_digraph() -> Checked<()> {
    let arcs = [(0, 1), (0, 2), (1, 2), (1, 0), (2, 0), (2, 1)];
    for mut code in 0..5_usize.pow(arcs.len() as u32) {
        let mut graph = Vec::new();
        for (u, v) in arcs {
            let label = code % 5;
            code /= 5;
            let (a, b, strict) = match label {
                0 => continue,
                1 => (-1, -2, false),
                2 => (2, 3, true),
                3 => (0, 1, false),
                _ => (1, 0, false),
            };
            graph.push(edge(u, v, a, b, strict));
        }
        compare(3, &graph, Rat::new(5, 3)?)?;
    }
    Ok(())
}

#[test]
fn v14_d4_common_scale_and_independent_strict_replay() -> Checked<()> {
    let mut edges = [
        edge(0, 1, 0, 0, true),
        edge(1, 2, 0, 0, false),
        edge(2, 0, 0, 0, false),
    ];
    // Large but shared denominators. Repeated scaling of distances would
    // overflow long before this cycle reaches its exact ratio.
    let q = 1_000_000_007;
    edges[0].a = Rat::new(-1, q)?;
    edges[1].a = Rat::new(3, 2 * q)?;
    edges[2].a = Rat::new(1, 3 * q)?;
    edges[1].b = Rat::new(1, 6 * q)?;
    let mut m = RequestMeter::default();
    let Outcome::Boundary(c) = solve_parametric_tropical(3, &edges, r(9), &mut m)? else {
        panic!("missing exact ratio")
    };
    assert_eq!(c.t_star, r(5));
    assert!(c.strict_binding);
    let mut forged = c.clone();
    forged.strict_binding = false;
    assert!(
        verify_parametric_tropical(3, &edges, r(9), &Outcome::Boundary(forged), &mut m).is_err()
    );
    let mut forged = c;
    forged.pot_zero = forged.pot_star.clone();
    assert!(
        verify_parametric_tropical(3, &edges, r(9), &Outcome::Boundary(forged), &mut m).is_err()
    );
    Ok(())
}

#[test]
fn v14_d4_endpoint_strict_ties_and_stalled_zero() -> Checked<()> {
    let edges = [edge(0, 1, -1, -2, false), edge(1, 0, 3, 3, false)];
    for end in [r(0), r(1), r(2), r(4)] {
        compare(2, &edges, end)?;
    }
    let zero = [edge(0, 1, -2, 1, false), edge(1, 0, 2, 0, false)];
    compare(2, &zero, r(0))?;
    compare(2, &zero, r(8))?;
    compare(0, &[], r(0))?;
    let tied = [edge(0, 0, 2, 1, false), edge(1, 1, 4, 2, true)];
    let mut m = RequestMeter::default();
    let Outcome::Boundary(mut c) = solve_parametric_tropical(2, &tied, r(2), &mut m)? else {
        panic!("strict contact expected")
    };
    assert!(c.strict_binding);
    c.strict_binding = false;
    c.binding_cycle = vec![0];
    assert_eq!(
        verify_parametric_tropical(2, &tied, r(2), &Outcome::Boundary(c), &mut m),
        Err(Stop::Invalid)
    );
    // A strict zero cycle at the first trial can hide an earlier closed contact.
    compare(2, &[edge(0, 0, 1, 1, false), edge(1, 1, 4, 1, true)], r(4))?;
    Ok(())
}

#[test]
fn v14_d4_reject_32_mutations() -> Checked<()> {
    let edges = [
        edge(0, 1, -1, -1, true),
        edge(1, 2, 2, 3, false),
        edge(2, 0, 5, 1, false),
    ];
    let mut meter = RequestMeter::default();
    let Outcome::Boundary(original) = solve_parametric_tropical(3, &edges, r(9), &mut meter)?
    else {
        panic!("missing certificate")
    };
    for i in 0..32 {
        let mut c = original.clone();
        let shift = r(10 + i);
        match i % 8 {
            0 => c.t_star = shift,
            1 => c.pot_zero[0] = shift,
            2 => c.pot_star[1] = shift,
            3 => c.binding_cycle.push(i as usize),
            4 => c.binding_cycle[0] = usize::MAX - i as usize,
            5 => {
                c.strict_binding = false;
                c.pot_zero[2] = shift;
            }
            6 => c.pot_zero[1] = Rat { n: i, d: 0 },
            _ => c.pot_star[2] = Rat { n: i, d: -1 },
        }
        assert!(
            verify_parametric_tropical(3, &edges, r(9), &Outcome::Boundary(c), &mut meter).is_err(),
            "mutation {i}"
        );
    }
    assert_eq!(meter.live_scratch_bytes, 0);
    Ok(())
}

#[test]
fn v14_d4_bracket_needs_witness_and_limits_release_scratch() -> Checked<()> {
    let edges = [edge(0, 1, 3, 2, false), edge(1, 0, 1, 0, false)];
    let mut bracket = None;
    for steps in 0..100 {
        let mut meter = RequestMeter {
            search_steps_rem: steps,
            ..Default::default()
        };
        let result = solve_parametric_tropical(2, &edges, r(7), &mut meter);
        assert_eq!(meter.live_scratch_bytes, 0);
        match result {
            Err(Stop::Limit) => {}
            Ok(out @ Outcome::Bracketed { .. }) => {
                bracket = Some(out);
                break;
            }
            other => panic!("unexpected {other:?}"),
        }
    }
    let out = bracket.expect("limit after a cycle must preserve the upper bound");
    let mut m = RequestMeter::default();
    verify_parametric_tropical(2, &edges, r(7), &out, &mut m)?;
    let Outcome::Bracketed { lo, hi, .. } = out else {
        unreachable!()
    };
    assert_eq!((lo, hi), (r(0), r(2)));
    let invalid = Outcome::Bracketed {
        lo,
        hi,
        upper_cycle: vec![1],
    };
    assert!(verify_parametric_tropical(2, &edges, r(7), &invalid, &mut m).is_err());
    let mut huge = edges;
    huge[0].a = Rat::new(1, i128::MAX)?;
    huge[1].a = Rat::new(1, 2)?;
    assert_eq!(
        solve_parametric_tropical(2, &huge, r(7), &mut m),
        Err(Stop::Overflow)
    );
    assert_eq!(m.live_scratch_bytes, 0);
    assert_eq!(
        solve_parametric_tropical(usize::MAX, &[], r(0), &mut m),
        Err(Stop::Limit)
    );
    Ok(())
}

#[test]
fn v14_request_meter_independent_allowances() -> Checked<()> {
    let mut m = RequestMeter::default();
    assert_eq!(
        (m.search_steps_rem, m.replay_steps_rem, m.max_scratch_bytes),
        (16_000_000, 8_000_000, 32 * 1024 * 1024)
    );
    m.charge_search(16_000_000)?;
    assert_eq!(m.charge_search(1), Err(Stop::Limit));
    m.charge_replay(8_000_000)?;
    assert_eq!(m.charge_replay(1), Err(Stop::Limit));
    let n = m.reserve_scratch(80)?;
    assert_eq!(m.reserve_scratch(usize::MAX), Err(Stop::Limit));
    assert_eq!(m.live_scratch_bytes, 80);
    m.release_scratch(n);
    assert_eq!(m.live_scratch_bytes, 0);
    Ok(())
}
