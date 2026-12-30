use super::*;
const I: fn(i128) -> Rat = Rat::integer;
fn triangle(last: i128) -> OffsetBlock {
    OffsetBlock {
        dims: [3, 3, 0],
        faces: vec![],
        d: vec![
            vec![I(-1), I(1), I(0)],
            vec![I(0), I(-1), I(1)],
            vec![I(1), I(0), I(-1)],
        ],
        b: vec![I(1), I(1), I(last)],
    }
}

#[test]
fn same_betti_distinct_class_and_filled_face() -> Checked<()> {
    let b = &mut Budget::default();
    let clean = triangle(-2);
    let section = check(&clean, b);
    verify(&clean, &section, b)?;
    assert!(matches!(
        section,
        Answer::Proved(Section { h0: 1, h1: 1, .. })
    ));
    let mut bad = triangle(-1);
    let mut global = check(&bad, b);
    verify(&bad, &global, b)?;
    let Answer::Refuted(Obstruction::Global {
        y, h0: 1, h1: 1, ..
    }) = &mut global
    else {
        panic!()
    };
    assert_eq!(y, &vec![I(1); 3]);
    y[0] = I(-1);
    assert!(verify(&bad, &global, b).is_err());
    bad.faces = vec![vec![I(1); 3]];
    bad.dims[2] = 1;
    let face = check(&bad, b);
    assert!(matches!(
        face,
        Answer::Refuted(Obstruction::Face { h1: 0, .. })
    ));
    verify(&bad, &face, b)?;
    bad.faces[0][0] = I(2);
    assert_eq!(check(&bad, b), Answer::Unknown(Stop::Invalid));
    Ok(())
}

#[test]
fn reject_longer_conflict_when_no_edge_repairs_all() -> Checked<()> {
    let g = graph(
        Kind::Additive,
        5,
        &[(0, 1, 1), (1, 2, 1), (2, 0, -1), (3, 4, 0), (4, 3, 1)],
    )?;
    let b = &mut Budget::default();
    let Answer::Refuted(cycle) = g.forest(b) else {
        panic!()
    };
    assert_eq!(cycle.steps.len(), 3);
    let forged = Answer::Refuted(Conflict {
        cycle,
        components: 2,
        h1: 2,
        repairs: vec![],
    });
    assert_eq!(g.replay(&forged, b), Err(Stop::Invalid));
    Ok(())
}

#[test]
fn twisted_zero_and_typed_replay() -> Checked<()> {
    let b = &mut Budget::default();
    let side = |vertex, q| Restriction {
        vertex,
        map: vec![vec![I(q)]],
    };
    let mut complex = Complex {
        stalks: vec![1; 3],
        overlaps: (0..3)
            .map(|i| Overlap {
                tail: side(i, 1),
                head: side((i + 1) % 3, if i == 2 { 2 } else { 1 }),
                offset: vec![I(0)],
                source: i as u32,
                license: 7,
            })
            .collect(),
        faces: vec![],
    };
    let result = check(&complex.lower(b)?, b);
    assert_eq!(
        result,
        Answer::Proved(Section {
            x: vec![I(0); 3],
            h0: 0,
            h1: 0
        })
    );
    complex.replay(&result, b)?;
    let active = (0..3).map(|source| Grant { source, license: 7 }).collect();
    let mut licensed = complex.prove_licensed(&active, b)?;
    complex.replay_licensed(&active, &licensed, b)?;
    assert_eq!(
        complex.replay_licensed(&Default::default(), &licensed, b),
        Err(Stop::Stale)
    );
    licensed.grants.swap(0, 2);
    assert_eq!(
        complex.replay_licensed(&active, &licensed, b),
        Err(Stop::Invalid)
    );
    complex.overlaps[2].head.map[0][0] = I(1);
    assert!(complex.replay(&result, b).is_err());
    complex.faces.push(Face {
        width: 1,
        incident: (0..3).map(|i| (i, vec![vec![I(1)]])).collect(),
    });
    assert_eq!(complex.lower(b)?.faces, vec![vec![I(1); 3]]);
    complex.overlaps[0].head.vertex = 3;
    assert!(complex.lower(b).is_err());
    Ok(())
}

#[test]
fn pins_and_interval_guard() -> Checked<()> {
    let b = &mut Budget::default();
    let block = triangle(-1);
    let mut boxes = block.b.iter().copied().map(BoxQ::point).collect::<Vec<_>>();
    assert!(!interval_pairing(&block, &boxes, &[I(1); 3], b)?.contains(I(0))?);
    boxes[2] = BoxQ::new(I(-3), I(-1))?;
    assert!(interval_pairing(&block, &boxes, &[I(1); 3], b)?.contains(I(0))?);
    let row = vec![I(1), I(0), I(0)];
    assert!(matches!(
        pin(&block, &[row.clone(), row.clone()], &[I(1), I(2)], b)?,
        Pinned::Conflict { .. }
    ));
    let Pinned::Restricted { block, .. } = pin(&triangle(-2), &[row], &[I(7)], b)? else {
        panic!()
    };
    assert!(matches!(
        check(&block, b),
        Answer::Proved(Section { h0: 0, .. })
    ));
    Ok(())
}

fn graph(kind: Kind, vertices: usize, rows: &[(usize, usize, i32)]) -> Checked<Graph> {
    let edges = rows
        .iter()
        .map(|&(from, to, v)| {
            Ok(Edge {
                from,
                to,
                value: match kind {
                    Kind::Additive => I(v.into()),
                    Kind::Multiplicative => I(2).pow(v)?,
                },
            })
        })
        .collect::<Checked<_>>()?;
    Ok(Graph {
        kind,
        vertices,
        edges,
    })
}

#[test]
fn shortest_conflict_matches_all_dense_subsystems() -> Checked<()> {
    let mut seed = 109_u64;
    let mut draw = |m: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize % m
    };
    for _ in 0..100 {
        let n = draw(5) + 1;
        let rows = (0..draw(7) + 1)
            .map(|_| (draw(n), draw(n), draw(5) as i32 - 2))
            .collect::<Vec<_>>();
        let mut min = None;
        for mask in 1_u32..(1 << rows.len()) {
            let len = mask.count_ones() as usize;
            if min.is_some_and(|m| m <= len) {
                continue;
            }
            let (mut d, mut rhs) = (vec![], vec![]);
            for (i, &(u, v, q)) in rows.iter().enumerate() {
                if mask & (1 << i) == 0 {
                    continue;
                }
                let mut row = vec![I(0); n];
                row[u] = row[u].sub(I(1))?;
                row[v] = row[v].add(I(1))?;
                d.push(row);
                rhs.push(I(q.into()));
            }
            if matches!(
                lin::solve(&d, n, &rhs, &mut Budget::default())?.1,
                Linear::Dual(_)
            ) {
                min = Some(len);
            }
        }
        // The same signed exponents describe positive powers of two. No
        // logarithm is evaluated by either solver.
        for kind in [Kind::Additive, Kind::Multiplicative] {
            let g = graph(kind, n, &rows)?;
            let answer = g.localize(&mut Budget::default());
            g.replay(&answer, &mut Budget::default())?;
            let actual = match answer {
                Answer::Proved(_) => None,
                Answer::Refuted(c) => Some(c.cycle.steps.len()),
                Answer::Unknown(e) => return Err(e),
            };
            assert_eq!(min, actual);
        }
    }
    Ok(())
}

#[test]
fn forest_handles_large_rings_with_linear_space() -> Checked<()> {
    let n = 4096;
    let mut edges = (0..n)
        .map(|i| Edge {
            from: i,
            to: (i + 1) % n,
            value: I(1),
        })
        .collect::<Vec<_>>();
    edges[n - 1].value = I(-(n as i128) + 2);
    let g = Graph {
        kind: Kind::Additive,
        vertices: n,
        edges,
    };
    let mut b = Budget::new(64 * n as u64, 32 * n);
    let Answer::Refuted(c) = g.forest(&mut b) else {
        panic!()
    };
    assert_eq!(c.steps.len(), n);
    assert_eq!(c.obstruction, I(1));
    Ok(())
}

#[test]
fn unique_tree_edge_repair_and_independent_dual() -> Checked<()> {
    for kind in [Kind::Additive, Kind::Multiplicative] {
        let g = graph(
            kind,
            5,
            &[(0, 1, 2), (1, 2, 1), (0, 2, 2), (3, 0, -3), (3, 1, -2)],
        )?;
        let b = &mut Budget::default();
        let mut result = g.localize(b);
        g.replay(&result, b)?;
        let Answer::Refuted(c) = &mut result else {
            panic!()
        };
        assert_eq!(c.repairs, [0]);
        assert_eq!(c.cycle.steps.len(), 3);
        assert_eq!(
            c.cycle.obstruction,
            if kind == Kind::Additive { I(1) } else { I(2) }
        );
        if kind == Kind::Additive {
            let y = g.additive_dual(&c.cycle, b)?;
            let mut d = vec![vec![I(0); 5]; g.edges.len()];
            let mut rhs = Vec::new();
            for (row, e) in d.iter_mut().zip(&g.edges) {
                row[e.from] = I(-1);
                row[e.to] = I(1);
                rhs.push(e.value);
            }
            lin::verify_dual(&d, 5, &rhs, &y, b)?;
            let mut bad = y;
            bad[0] = I(0);
            assert!(g.verify_additive_dual(&bad, b).is_err());
        }
        let mut wrong_rank = c.clone();
        wrong_rank.h1 += 1;
        assert!(g.replay(&Answer::Refuted(wrong_rank), b).is_err());
        c.repairs.clear();
        assert!(g.replay(&result, b).is_err());
    }
    Ok(())
}

#[test]
fn every_edge_ambiguous_or_no_repair() -> Checked<()> {
    for kind in [Kind::Additive, Kind::Multiplicative] {
        let b = &mut Budget::default();
        let g = graph(kind, 3, &[(1, 0, -1), (2, 1, -1), (2, 0, -1)])?;
        let proof = g.localize(b);
        g.replay(&proof, b)?;
        let Answer::Refuted(c) = proof else { panic!() };
        assert_eq!(c.repairs, [0, 1, 2]);
        for i in c.repairs {
            let mut h = g.clone();
            h.edges.remove(i);
            assert!(matches!(h.forest(b), Answer::Proved(_)));
        }
        let g = graph(
            kind,
            5,
            &[(0, 1, 1), (1, 2, 1), (2, 0, -1), (3, 4, 0), (4, 3, 1)],
        )?;
        let proof = g.localize(b);
        g.replay(&proof, b)?;
        let Answer::Refuted(c) = proof else { panic!() };
        assert!(c.repairs.is_empty());
        assert_eq!(c.cycle.steps.len(), 2);
    }
    Ok(())
}

#[test]
fn refuses_invalid_ratios_and_tampered_walk() -> Checked<()> {
    let mut g = graph(Kind::Multiplicative, 1, &[(0, 0, 1)])?;
    let b = &mut Budget::default();
    let mut result = g.localize(b);
    g.replay(&result, b)?;
    let Answer::Refuted(c) = &mut result else {
        panic!()
    };
    c.cycle.steps[0].forward = false;
    assert!(g.replay(&result, b).is_err());
    g.edges[0].value = I(0);
    assert_eq!(g.forest(b), Answer::Unknown(Stop::Invalid));
    assert_eq!(
        g.localize(&mut Budget::new(0, 0)),
        Answer::Unknown(Stop::Limit)
    );
    Ok(())
}

#[test]
fn randomized_multigraph_repairs_match_exhaustive_deletions() -> Checked<()> {
    let mut seed = 87_u64;
    let mut draw = |max| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        (seed >> 32) as usize % max
    };
    for _ in 0..700 {
        let n = draw(6) + 1;
        let rows = (0..draw(12))
            .map(|_| (draw(n), draw(n), draw(7) as i32 - 3))
            .collect::<Vec<_>>();
        for kind in [Kind::Additive, Kind::Multiplicative] {
            let g = graph(kind, n, &rows)?;
            let b = &mut Budget::default();
            let proof = g.localize(b);
            g.replay(&proof, b)?;
            if let Answer::Refuted(c) = proof {
                for i in 0..g.edges.len() {
                    let mut h = g.clone();
                    h.edges.remove(i);
                    assert_eq!(
                        c.repairs.contains(&i),
                        matches!(h.forest(b), Answer::Proved(_))
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn t1_ordered_non_abelian_holonomy_is_not_a_scalar_dual() -> Checked<()> {
    // h after g scales the shift as well. Commuting the two would erase a unit defect.
    let translate = AffineGain {
        scale: I(1),
        shift: I(1),
    };
    let double = AffineGain {
        scale: I(2),
        shift: I(0),
    };
    let mut graph = GainGraph {
        vertices: 3,
        edges: vec![
            (0, 1, translate),
            (1, 2, double),
            (
                0,
                2,
                AffineGain {
                    scale: I(2),
                    shift: I(1),
                },
            ),
        ],
    };
    let walk = vec![
        Step {
            edge: 0,
            forward: true,
        },
        Step {
            edge: 1,
            forward: true,
        },
        Step {
            edge: 2,
            forward: false,
        },
    ];
    let defect = AffineGain {
        scale: I(1),
        shift: Rat::new(1, 2)?,
    };
    let proof = GainCertificate::Holonomy {
        walk: walk.clone(),
        defect,
    };
    graph.verify(&proof, &mut Budget::default())?;
    let bad = GainCertificate::Holonomy {
        walk,
        defect: translate,
    };
    assert!(graph.verify(&bad, &mut Budget::default()).is_err());
    graph.edges[2].2.shift = I(2);
    assert!(graph.verify(&proof, &mut Budget::default()).is_err());
    graph.verify(
        &GainCertificate::Frame(vec![AffineGain::IDENTITY, translate, graph.edges[2].2]),
        &mut Budget::default(),
    )?;
    Ok(())
}

#[test]
fn t1_sparse_replay_fits_linear_budget_and_rejects_false_relative_residual() -> Checked<()> {
    assert_eq!(
        verify_sparse(
            usize::MAX,
            &[],
            &Linear::Dual(vec![]),
            &mut Budget::new(u64::MAX, usize::MAX)
        ),
        Err(Stop::Limit)
    );
    let n = 10_000;
    let rows: Vec<_> = (0..n)
        .map(|j| SparseRow {
            terms: vec![(j, I(-1)), ((j + 1) % n, I(1))],
            rhs: I(i128::from(j == 0)),
        })
        .collect();
    verify_sparse(
        n,
        &rows,
        &Linear::Dual(vec![I(1); n]),
        &mut Budget::new(25 * n as u64, n),
    )?;
    let bad = [
        SparseRow {
            terms: vec![(0, I(1))],
            rhs: I(0),
        },
        SparseRow {
            terms: vec![(1, I(1))],
            rhs: I(0),
        },
        SparseRow {
            terms: vec![(0, I(1)), (1, I(1))],
            rhs: I(1),
        },
    ];
    let huge = 1_i128 << 60;
    let q = Rat::new(-huge, huge + 1)?;
    assert_eq!(
        verify_sparse(
            2,
            &bad,
            &Linear::Dual(vec![q, q, I(1)]),
            &mut Budget::default()
        ),
        Err(Stop::Invalid)
    );
    Ok(())
}

#[test]
fn t2_gains_equal_mod_five_require_exact_replay() -> Checked<()> {
    let mut graph = Graph {
        vertices: 3,
        kind: Kind::Multiplicative,
        edges: [2, 3, 1]
            .into_iter()
            .enumerate()
            .map(|(i, w)| Edge {
                from: i,
                to: (i + 1) % 3,
                value: I(w),
            })
            .collect(),
    };
    let b = &mut Budget::default();
    let result = graph.forest(b);
    graph.verify_forest(&result, b)?;
    let Answer::Refuted(c) = &result else {
        panic!()
    };
    assert_eq!(c.obstruction, I(6));
    for e in &mut graph.edges {
        e.value = I(1);
    }
    assert!(graph.verify_forest(&result, b).is_err());
    let consistent = graph.forest(b);
    graph.verify_forest(&consistent, b)?;
    assert!(matches!(consistent, Answer::Proved(_)));
    Ok(())
}

#[test]
fn red_team_near_unity_and_product_overflow() -> Checked<()> {
    let ratio = Rat::new((1 << 53) + 1, 1 << 53)?;
    let graph = Graph {
        vertices: 2,
        kind: Kind::Multiplicative,
        edges: vec![
            Edge {
                from: 0,
                to: 1,
                value: ratio,
            },
            Edge {
                from: 1,
                to: 0,
                value: ratio,
            },
        ],
    };
    let b = &mut Budget::default();
    let Answer::Refuted(c) = graph.forest(b) else {
        panic!()
    };
    assert_eq!(c.obstruction, ratio.pow(2)?);
    graph.verify_cycle(&c, b)?;
    assert_eq!(Rat::new(65537, 65536)?.pow(8), Err(Stop::Overflow));
    assert_eq!(
        I(59_649_589_127_497_217).mul(I(5_704_689_200_685_129_054_721)),
        Err(Stop::Overflow)
    );
    for values in [
        vec![Rat::new(65537, 65536)?; 8],
        vec![I(59_649_589_127_497_217), I(5_704_689_200_685_129_054_721)],
    ] {
        let vertices = values.len();
        let ring = Graph {
            kind: Kind::Multiplicative,
            vertices,
            edges: values
                .into_iter()
                .enumerate()
                .map(|(j, value)| Edge {
                    from: j,
                    to: (j + 1) % vertices,
                    value,
                })
                .collect(),
        };
        assert_eq!(ring.forest(b), Answer::Unknown(Stop::Overflow));
        assert_eq!(ring.localize(b), Answer::Unknown(Stop::Overflow));
    }
    Ok(())
}

#[test]
fn t3_four_by_four_checked_determinant_and_ill_conditioned_lift() -> Checked<()> {
    let big = I(10_000_000_000);
    let mut d = vec![vec![I(0); 4]; 4];
    for (i, row) in d.iter_mut().enumerate() {
        row[i] = big;
    }
    let b = &mut Budget::default();
    assert_eq!(lin::determinant(&d, b), Err(Stop::Overflow));
    assert_eq!(
        lin::determinant(&[vec![I(1 << 64), I(0)], vec![I(0), I(1 << 64)]], b),
        Err(Stop::Overflow)
    );
    assert_eq!(
        lin::solve(&d, 4, &[big; 4], b)?.1,
        Linear::Point(vec![I(1); 4])
    );
    for (i, row) in d.iter_mut().enumerate().skip(1) {
        row[i - 1] = I(1);
    }
    let block = OffsetBlock {
        dims: [4, 4, 0],
        d,
        faces: vec![],
        b: vec![I(1), I(0), I(0), I(0)],
    };
    assert_eq!(check(&block, b), Answer::Unknown(Stop::Overflow));
    Ok(())
}
