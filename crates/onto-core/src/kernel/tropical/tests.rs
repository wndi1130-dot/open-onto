use super::*;
use Semiring::{MaxPlus, MinPlus};
use Weight::{Finite, Zero};
const I: fn(i128) -> Rat = Rat::integer;
fn graph(n: usize, edges: &[(usize, usize, i128)]) -> TropicalGraph {
    TropicalGraph {
        vertices: n,
        arcs: edges
            .iter()
            .enumerate()
            .map(|(i, &(from, to, w))| Arc {
                from,
                to,
                weight: I(w),
                document: i as u32,
            })
            .collect(),
    }
}

#[test]
fn ten_node_maximum_mean_is_not_maximum_total() -> Checked<()> {
    // R3 T1 §3.2: the two original cycles plus four vertices on a one-way
    // bridge. The very large bridge weights cannot raise a cycle mean.
    let g = graph(
        10,
        &[
            (0, 1, 2),
            (1, 0, 1),
            (2, 3, 2),
            (3, 4, 1),
            (4, 5, 1),
            (5, 2, 1),
            (1, 6, 99),
            (6, 7, 99),
            (7, 8, 99),
            (8, 9, 99),
            (9, 2, 99),
        ],
    );
    let b = &mut Budget::default();
    let max = g.analyze(MaxPlus, b)?;
    assert!(max.infeasible());
    let Extremum::Critical {
        mean,
        total,
        cycle,
        documents,
    } = &max.extremum
    else {
        panic!()
    };
    assert_eq!((*mean, *total), (Rat::new(3, 2)?, I(3)));
    assert_eq!(cycle, &[0, 1]);
    assert_eq!(documents, &[0, 1]);
    let min = g.analyze(MinPlus, b)?;
    assert_eq!(min.mean(), Finite(Rat::new(5, 4)?));
    assert!(!min.infeasible());
    assert!(g.verify(MinPlus, &max, b).is_err());
    // A second lock uses all ten nodes on cycles.
    let mut h = graph(10, &[(0, 1, 6), (1, 0, 4)]);
    for i in 2..10 {
        h.arcs.push(Arc {
            from: i,
            to: 2 + (i - 1) % 8,
            weight: I(3),
            document: 2,
        });
    }
    assert_eq!(h.analyze(MaxPlus, b)?.mean(), Finite(I(5)));
    Ok(())
}
#[test]
fn conservation_blind_three_document_cascade() -> Checked<()> {
    let mut g = graph(
        6,
        &[
            (0, 1, 1),
            (3, 4, -1),
            (1, 2, 1),
            (4, 5, -1),
            (2, 0, 1),
            (5, 3, -1),
        ],
    );
    for (i, e) in g.arcs.iter_mut().enumerate() {
        e.document = (i / 2) as u32;
    }
    for doc in g.arcs.chunks(2) {
        assert_eq!(doc[0].weight.add(doc[1].weight)?, I(0));
    }
    for mode in [MaxPlus, MinPlus] {
        let p = g.analyze(mode, &mut Budget::default())?;
        assert!(p.infeasible());
        assert_eq!(p.mean(), Finite(I(if mode == MaxPlus { 1 } else { -1 })));
        let Extremum::Critical { documents, .. } = p.extremum else {
            panic!()
        };
        assert_eq!(documents, [0, 1, 2]);
    }
    Ok(())
}
#[test]
fn window_proves_capacity_violation_or_exact_schedule() -> Checked<()> {
    let g = graph(3, &[(0, 1, 3), (1, 2, 5)]);
    let b = &mut Budget::default();
    let p = g.analyze(MaxPlus, b)?;
    assert_eq!(p.mean(), Zero);
    assert_eq!(p.schedule(), Some([I(0), I(3), I(8)].as_slice()));
    for limit in [7, 8, 9] {
        let bounded = g.with_bounds(
            MaxPlus,
            &[
                Constraint::Lower {
                    vertex: 0,
                    value: I(0),
                    document: 17,
                },
                Constraint::Upper {
                    vertex: 2,
                    value: I(limit),
                    document: 18,
                },
            ],
            b,
        )?;
        let p = bounded.analyze(MaxPlus, b)?;
        assert_eq!(p.infeasible(), limit < 8);
        assert_eq!(p.mean(), Finite(Rat::new(8 - limit, 4)?));
        if let Some(x) = p.schedule() {
            assert!(x[0].sub(x[3])?.n >= 0);
            assert!(x[2].sub(x[3])?.cmp_checked(I(limit))?.is_le());
        }
    }
    Ok(())
}
#[test]
fn exact_fractional_karp_parallel_loops_and_unreachable_scc() -> Checked<()> {
    let mut g = graph(
        4,
        &[
            (0, 1, 3),
            (1, 0, 2),
            (1, 2, 0),
            (2, 3, 0),
            (3, 1, 2),
            (0, 3, 0),
            (3, 0, 1),
        ],
    );
    for (j, n) in [(2, 7), (3, 3), (5, 1)] {
        g.arcs[j].weight = Rat::new(n, 2)?;
    }
    let b = &mut Budget::default();
    let proof = g.analyze(MaxPlus, b)?;
    assert_eq!(proof.mean(), Finite(Rat::new(5, 2)?));
    g.verify(MaxPlus, &proof, b)?;
    let mut h = graph(4, &[(1, 2, 9), (1, 2, 10), (2, 1, 0), (3, 3, 0)]);
    h.arcs[3].weight = Rat::new(-7, 3)?;
    let p = h.analyze(MaxPlus, b)?;
    assert_eq!(p.mean(), Finite(I(5)));
    assert!(matches!(p.extremum,Extremum::Critical {cycle,..} if cycle==[1,2]));
    assert_eq!(h.analyze(MinPlus, b)?.mean(), Finite(Rat::new(-7, 3)?));
    Ok(())
}
#[test]
fn independent_replay_rejects_nonoptimum_and_forged_evidence() -> Checked<()> {
    let g = graph(3, &[(0, 1, 2), (1, 0, 1), (2, 2, 1)]);
    let b = &mut Budget::default();
    for i in 0..7 {
        let mut p = g.analyze(MaxPlus, b)?;
        let Extremum::Critical {
            cycle,
            total,
            mean,
            documents,
        } = &mut p.extremum
        else {
            panic!()
        };
        match i {
            0 => {
                *mean = I(1);
                *total = I(1);
                *cycle = vec![2];
                *documents = vec![2];
            }
            1 => documents[0] = 99,
            2 => cycle[0] = 100,
            3 => p.potential[0] = I(99),
            4 => *total = I(5),
            5 => *mean = I(0),
            _ => {
                p.extremum = Extremum::Acyclic {
                    order: vec![0, 1, 2],
                }
            }
        }
        assert!(g.verify(MaxPlus, &p, b).is_err());
    }
    Ok(())
}
#[test]
fn tropical_semiring_laws_checked() -> Checked<()> {
    let b = &mut Budget::default();
    let mut seed = 23_u64;
    let mut random = || -> Checked<Weight> {
        seed = seed * 48271 % 2147483647;
        Ok(Finite(Rat::new(
            (seed % 41) as i128 - 20,
            1 + (seed % 7) as i128,
        )?))
    };
    for mode in [MaxPlus, MinPlus] {
        for _ in 0..1000 {
            let (x, y, z) = (random()?, random()?, random()?);
            assert_eq!(mode.plus(x, Zero)?, x);
            assert_eq!(mode.times(x, Zero)?, Zero);
            assert_eq!(mode.times(x, Weight::ONE)?, x);
            assert_eq!(mode.plus(x, y)?, mode.plus(y, x)?);
            assert_eq!(
                mode.plus(x, mode.plus(y, z)?)?,
                mode.plus(mode.plus(x, y)?, z)?
            );
            assert_eq!(
                mode.times(x, mode.plus(y, z)?)?,
                mode.plus(mode.times(x, y)?, mode.times(x, z)?)?
            );
        }
        assert_eq!(
            mode.times(Finite(I(i128::MAX)), Finite(I(1))),
            Err(Stop::Overflow)
        );
        assert_eq!(graph(0, &[]).analyze(mode, b)?.mean(), Zero);
        assert_eq!(graph(1, &[(1, 0, 1)]).analyze(mode, b), Err(Stop::Invalid));
        assert_eq!(
            graph(2, &[(0, 1, i128::MAX), (1, 0, 1)]).analyze(mode, b),
            Err(Stop::Overflow)
        );
    }
    Ok(())
}

fn brute(g: &TropicalGraph, mode: Semiring) -> Checked<Weight> {
    let mut best = Zero;
    for start in 0..g.vertices {
        let mut pending = vec![(start, 1usize << start, I(0))];
        while let Some((u, visited, sum)) = pending.pop() {
            for e in g.arcs.iter().filter(|e| e.from == u && e.to >= start) {
                let sum = sum.add(e.weight)?;
                if e.to == start {
                    let q = sum.div(I(visited.count_ones().into()))?;
                    best = mode.plus(best, Finite(q))?;
                } else if visited & (1 << e.to) == 0 {
                    pending.push((e.to, visited | (1 << e.to), sum));
                }
            }
        }
    }
    Ok(best)
}
#[test]
fn differential_ten_thousand_small_rational_multigraphs() -> Checked<()> {
    let mut state = 19_u64;
    let mut draw = |n: u64| {
        state = state * 48271 % 2147483647;
        state % n
    };
    for case in 0..10_000 {
        let n = 1 + draw(8) as usize;
        let mut g = graph(n, &[]);
        for e in 0..draw((n * 2 + 2) as u64) {
            g.arcs.push(Arc {
                from: draw(n as u64) as usize,
                to: draw(n as u64) as usize,
                document: e as u32,
                weight: Rat::new(draw(7) as i128 - 3, draw(3) as i128 + 1)?,
            });
        }
        for mode in [MaxPlus, MinPlus] {
            let b = &mut Budget::default();
            let p = g.analyze(mode, b)?;
            assert_eq!(p.mean(), brute(&g, mode)?, "{case}: {g:?}");
            g.verify(mode, &p, b)?;
        }
    }
    Ok(())
}
