use super::*;
const I: fn(i128) -> Rat = Rat::integer;

#[test]
fn mixed_zones_causal_dag_and_minimum_sensors() -> Checked<()> {
    let g = Bipartite::new(
        6,
        vec![vec![0], vec![0], vec![1, 0, 0], vec![1, 2], vec![3, 4]],
    )?;
    let b = &mut Budget::default();
    let dm = g.decompose(b)?;
    g.verify(&dm, b)?;
    assert_eq!(dm.matching.size(), 4);
    assert_eq!(
        dm.over,
        Block {
            equations: vec![0, 1],
            variables: vec![0]
        }
    );
    assert_eq!(
        dm.under,
        Block {
            equations: vec![4],
            variables: vec![3, 4, 5]
        }
    );
    assert_eq!(dm.well[0].equations, [2]);
    assert_eq!(dm.well[1].equations, [3]);
    assert_eq!(dm.dag, [(0, 1)]);
    assert_eq!((dm.surplus, dm.blind_spots), (1, 2));
    assert_eq!(dm.sensors, [4, 5]);
    let plan = g.place_sensors(&[vec![3], vec![3, 4], vec![5]], b)?;
    assert_eq!(plan.selected, [0, 2]);
    assert_eq!(plan.remaining, Block::default());
    let partial = g.place_sensors(&[vec![3], vec![4]], b)?;
    assert_eq!(partial.selected, [0]);
    assert_eq!(partial.remaining.variables, [5]);
    Ok(())
}

#[test]
fn counterexample_contradiction_hidden_in_w() -> Checked<()> {
    // Counterexample: contradiction hidden in W. Full structural rank, but
    // twice the first LHS is the second, whereas 2*2 != 5.
    let a = [[1, 1], [2, 2]].map(|r| r.map(I).to_vec());
    let b = &mut Budget::default();
    let rhs = [I(2), I(5)];
    let mut c = certify(&a, 2, &rhs, b)?;
    assert_eq!(c.dm.over, Block::default());
    assert_eq!(c.dm.well.len(), 1);
    assert_eq!((c.dm.matching.size(), c.rank), (2, 1));
    assert_eq!(c.witness, Linear::Dual(vec![I(-2), I(1)]));
    c.witness = Linear::Point(vec![I(0), I(2)]);
    c.numerical_sensors = Some(vec![1]);
    assert!(c.verify(&a, 2, &rhs, b).is_err());
    let consistent = certify(&a, 2, &[I(2), I(4)], b)?;
    assert_eq!(consistent.dm.blind_spots, 0);
    assert_eq!(consistent.numerical_sensors, Some(vec![1]));
    Ok(())
}
#[test]
fn singular_u_and_consistent_surplus() -> Checked<()> {
    let b = &mut Budget::default();
    let a = [[1, 1, 1], [2, 2, 2]].map(|r| r.map(I).to_vec());
    let c = certify(&a, 3, &[I(0), I(0)], b)?;
    assert_eq!(c.dm.blind_spots, 1);
    assert_eq!(c.numerical_sensors, Some(vec![1, 2]));
    assert!(matches!(
        certify(&a, 3, &[I(0), I(1)], b)?.witness,
        Linear::Dual(_)
    ));
    let a = [[1, 1], [1, -1], [2, 0]].map(|r| r.map(I).to_vec());
    let c = certify(&a, 2, &[I(1), I(1), I(2)], b)?;
    assert_eq!(c.dm.surplus, 1);
    assert_eq!(c.witness, Linear::Point(vec![I(1), I(0)]));
    Ok(())
}

#[test]
fn dependencies_between_all_three_strata_and_unmatched_rows() -> Checked<()> {
    let a = [[1, 0, 0, 0], [2, 0, 0, 0], [3, 1, 0, 0], [0, 2, 1, 1]].map(|r| r.map(I).to_vec());
    let b = &mut Budget::default();
    let c = certify(&a, 4, &[I(3), I(6), I(2), I(1)], b)?;
    assert_eq!(c.witness, Linear::Point(vec![I(3), I(-7), I(15), I(0)]));
    let c = certify(&a, 4, &[I(3), I(7), I(2), I(1)], b)?;
    assert_eq!(c.witness, Linear::Dual(vec![I(-2), I(1), I(0), I(0)]));
    Ok(())
}

fn all_matchings(rows: &[Vec<usize>], m: &mut Matching, i: usize, out: &mut Vec<Matching>) {
    if i == rows.len() {
        out.push(m.clone());
        return;
    }
    all_matchings(rows, m, i + 1, out);
    for &v in &rows[i] {
        if m.var_to_eq[v].is_none() {
            m.eq_to_var[i] = Some(v);
            m.var_to_eq[v] = Some(i);
            all_matchings(rows, m, i + 1, out);
            m.eq_to_var[i] = None;
            m.var_to_eq[v] = None;
        }
    }
}
#[test]
fn canonical_for_every_maximum_matching_of_all_three_by_three_graphs() -> Checked<()> {
    for mask in 0..512 {
        let rows = (0..3)
            .map(|i| (0..3).filter(|j| mask & (1 << (3 * i + j)) != 0).collect())
            .collect();
        let g = Bipartite::new(3, rows)?;
        let b = &mut Budget::default();
        let dm = g.decompose(b)?;
        let mut all = Vec::new();
        all_matchings(
            &g.rows,
            &mut Matching {
                eq_to_var: vec![None; 3],
                var_to_eq: vec![None; 3],
            },
            0,
            &mut all,
        );
        let best = all.iter().map(Matching::size).max().ok_or(Stop::Invalid)?;
        assert_eq!(dm.matching.size(), best);
        for m in all {
            let expected = m.size() == best;
            let replay = g.partition(m, b);
            if expected {
                let other = replay?;
                assert_eq!(dm.well, other.well);
                assert_eq!(dm.dag, other.dag);
                assert_eq!(dm.over, other.over);
                assert_eq!(dm.under, other.under);
            } else {
                assert!(replay.is_err());
            }
        }
    }
    Ok(())
}
#[test]
fn invalid_tampered_empty_and_exhaustion() -> Checked<()> {
    assert_eq!(Bipartite::new(1, vec![vec![1]]), Err(Stop::Invalid));
    let b = &mut Budget::default();
    assert_eq!(certify(&[], 3, &[], b)?.dm.blind_spots, 3);
    assert!(matches!(
        certify(&[vec![]], 0, &[I(1)], b)?.witness,
        Linear::Dual(_)
    ));
    let g = Bipartite::new(1, vec![vec![0]])?;
    assert_eq!(g.decompose(&mut Budget::new(0, 0)), Err(Stop::Limit));
    let mut dm = g.decompose(b)?;
    dm.matching.eq_to_var[0] = Some(usize::MAX);
    assert!(g.verify(&dm, b).is_err());
    Ok(())
}
#[test]
fn iterative_deep_path_no_recursive_augment_or_scc_stack() -> Checked<()> {
    let n = 10_000;
    let mut rows: Vec<_> = (0..n - 1).map(|i| vec![i, i + 1]).collect();
    rows.push(vec![0]);
    let g = Bipartite::new(n, rows)?;
    let dm = g.decompose(&mut Budget::new(10_000_000, 1_000_000))?;
    assert_eq!(
        (dm.well.len(), dm.dag.len(), dm.matching.size()),
        (n, n - 1, n)
    );
    Ok(())
}
