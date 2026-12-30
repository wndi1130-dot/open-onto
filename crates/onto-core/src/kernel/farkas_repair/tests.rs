use super::*;
const I: fn(i128) -> Rat = Rat::integer;

fn problem<const N: usize>(rows: &[([i128; N], i128)]) -> Problem {
    Problem {
        variables: N,
        rows: rows
            .iter()
            .map(|&(a, b)| Constraint::at_most(a.map(I).to_vec(), I(b)))
            .collect(),
    }
}
fn repair(p: &Problem, b: &mut Budget) -> Checked<Repair> {
    let opt = p.minimum_l1(b)?;
    p.verify_l1(&opt, b)?;
    let Optimum::Repaired(r) = opt else { panic!() };
    Ok(r)
}
fn smallest(p: &Problem, b: &mut Budget) -> Checked<MinimumSet> {
    let result = p.minimum_cardinality(256, b)?;
    p.verify_cardinality(&result, b)?;
    let Cardinality::Minimum(c) = result else {
        panic!()
    };
    Ok(c)
}

#[test]
fn l1_not_cardinality_two_disjoint_half_half_rays_no_single_row() -> Checked<()> {
    let p = problem(&[([1, 0], 0), ([-1, 0], -2), ([0, 1], 0), ([0, -1], -2)]);
    let b = &mut Budget::default();
    let half = Rat::new(1, 2)?;
    for (mask, y) in [
        (3, vec![half, half, I(0), I(0)]),
        (12, vec![I(0), I(0), half, half]),
    ] {
        assert_eq!(p.verify_iis(0, &Farkas { y }, b)?, mask);
    }
    let singles = p.single_rows(b)?;
    for (i, s) in singles.iter().enumerate() {
        p.verify_single(i, s, b)?;
        assert!(matches!(s, SingleRow::InfeasibleSingleRow(_)));
    }
    assert_eq!(repair(&p, b)?.cost, I(4));
    let mut c = smallest(&p, b)?;
    assert_eq!(c.rows.len(), 2);
    assert_eq!(c.repair.cost, I(4));
    assert_eq!(c.cuts.len(), 3);
    c.cuts.remove(&0);
    assert!(p.verify_cardinality(&Cardinality::Minimum(c), b).is_err());
    Ok(())
}
#[test]
fn minimum_l1_support_three_minimum_cardinality_two() -> Checked<()> {
    let p = problem(&[
        ([1, 0, 0], 0),
        ([0, 1, 0], 0),
        ([0, 0, 1], 0),
        ([-1, -1, 0], -1),
        ([0, -1, -1], -1),
        ([-1, 0, -1], -1),
    ]);
    let b = &mut Budget::default();
    let h = Rat::new(1, 2)?;
    let r = repair(&p, b)?;
    assert_eq!(r.cost, Rat::new(3, 2)?);
    assert_eq!(r.point, [h; 3]);
    assert_eq!(r.delta, [h, h, h, I(0), I(0), I(0)]);
    assert_eq!(r.dual, [I(1), I(1), I(1), h, h, h]);
    assert!(
        p.single_rows(b)?
            .iter()
            .all(|s| matches!(s, SingleRow::InfeasibleSingleRow(_)))
    );
    let c = smallest(&p, b)?;
    assert_eq!(c.rows.len(), 2);
    assert_eq!(c.repair.cost, I(2));
    Ok(())
}
#[test]
fn three_objectives_one_102_103_and_fixed_law_collision() -> Checked<()> {
    let mut p = problem(&[
        ([1, 0], 0),
        ([0, 1], 0),
        ([-1, -1], -1),
        ([1, -1], -100),
        ([0, 1], -1),
    ]);
    let b = &mut Budget::default();
    let r = repair(&p, b)?;
    assert_eq!(r.cost, I(102));
    assert_eq!(r.support(), [2, 4]);
    let c = smallest(&p, b)?;
    assert_eq!(c.rows, [2]);
    assert_eq!(c.repair.cost, I(103));
    for (j, s) in p.single_rows(b)?.iter().enumerate() {
        p.verify_single(j, s, b)?;
        if j == 2 {
            assert!(matches!(s,SingleRow::Finite{t,..} if *t==I(103)));
        } else {
            assert!(matches!(s, SingleRow::InfeasibleSingleRow(_)));
        }
    }
    for r in &mut p.rows[..3] {
        r.price = None;
    }
    let result = p.minimum_l1(b)?;
    p.verify_l1(&result, b)?;
    assert!(matches!(result, Optimum::Irreparable(_)));
    assert!(matches!(
        p.minimum_cardinality(32, b)?,
        Cardinality::Irreparable(_)
    ));
    assert_eq!(p.single_row(1, b)?, SingleRow::Immutable);
    Ok(())
}

#[test]
fn exact_weighted_and_grouped_equality_repairs() -> Checked<()> {
    let b = &mut Budget::default();
    let mut p = problem(&[([1], 0), ([-100], -100)]);
    p.rows[1].price = Some(Rat::new(1, 100)?);
    for (i, s) in p.single_rows(b)?.iter().enumerate() {
        let SingleRow::Finite { t, repair } = s else {
            panic!()
        };
        assert_eq!(*t, [I(1), I(100)][i]);
        assert_eq!(repair.cost, I(1));
    }
    let mut p = Problem {
        variables: 1,
        rows: vec![
            Constraint::equal(vec![I(1)], Rat::new(1, 3)?),
            Constraint::equal(vec![I(1)], Rat::new(-1, 2)?),
        ],
    };
    p.rows[1].price = None;
    let r = repair(&p, b)?;
    assert_eq!(r.delta, [Rat::new(-5, 6)?, I(0)]);
    assert_eq!(r.dual, [I(-1), I(1)]);
    assert_eq!(r.cost, Rat::new(5, 6)?);
    let s = p.single_row(0, b)?;
    p.verify_single(0, &s, b)?;
    assert_eq!(smallest(&p, b)?.rows, [0]);
    Ok(())
}

#[test]
fn difference_cycle_free_coordinates_and_zero_row() -> Checked<()> {
    let b = &mut Budget::default();
    let p = Problem {
        variables: 3,
        rows: vec![
            Constraint::difference(3, 0, 1, I(3))?,
            Constraint::difference(3, 1, 2, I(-4))?,
            Constraint::difference(3, 2, 0, Rat::new(1, 3)?)?,
        ],
    };
    assert_eq!(repair(&p, b)?.cost, Rat::new(2, 3)?);
    for (i, s) in p.single_rows(b)?.iter().enumerate() {
        p.verify_single(i, s, b)?;
        assert!(matches!(s,SingleRow::Finite{t,..} if *t==Rat::new(2,3)?));
    }
    assert_eq!(repair(&problem(&[([], -4)]), b)?.cost, I(4));
    assert!(
        smallest(&problem(&[([1], -3), ([-1], 4)]), b)?
            .rows
            .is_empty()
    );
    assert!(smallest(&problem::<2>(&[]), b)?.rows.is_empty());
    Ok(())
}

#[test]
fn rejects_primal_dual_edits_tampering_and_budget_exhaustion() -> Checked<()> {
    let p = problem(&[([1], 0), ([-1], -1)]);
    let b = &mut Budget::default();
    let good = repair(&p, b)?;
    for i in 0..6 {
        let mut fake = good.clone();
        match i {
            0 => fake.point[0] = I(5),
            1 => fake.dual[0] = I(0),
            2 => fake.cost = I(0),
            3 => fake.delta[0] = I(-1),
            4 => fake.dual = vec![I(2), I(2)],
            _ => fake.point.clear(),
        }
        assert!(p.verify_l1(&Optimum::Repaired(fake), b).is_err());
    }
    assert_eq!(p.minimum_cardinality(1, b), Err(Stop::Limit));
    assert_eq!(p.minimum_l1(&mut Budget::new(1, 0)), Err(Stop::Limit));
    assert_eq!(
        problem(&[([i128::MIN], 0)]).minimum_l1(b),
        Err(Stop::Overflow)
    );
    assert!(p.single_row(128, b).is_err());
    let mut bad = p;
    bad.rows[0].price = Some(I(0));
    assert_eq!(bad.minimum_l1(b), Err(Stop::Invalid));
    Ok(())
}

#[test]
fn weighted_one_dimensional_oracle_against_every_breakpoint() -> Checked<()> {
    for seed in 0..256usize {
        let mut p = problem(&[([1], 0), ([-1], 1), ([2], 2), ([-3], -1)]);
        for (i, row) in p.rows.iter_mut().enumerate() {
            if seed & (1 << i) != 0 {
                row.relation = Relation::Equal;
            }
            row.price = Some(I(if seed & (1 << (i + 4)) != 0 { 2 } else { 1 }));
            row.rhs = I(((seed * 7 + i * 3) % 9) as i128 - 4);
        }
        let b = &mut Budget::new(4_000_000, 500_000);
        let mut l1 = I(1000);
        let mut count = 5;
        let mut singles = [None; 4];
        for row in &p.rows {
            let x = row.rhs.div(row.a[0])?;
            let gaps = p.residuals(&[x], b)?;
            count = count.min(gaps.iter().filter(|q| q.n != 0).count());
            let mut price = I(0);
            for (i, &q) in gaps.iter().enumerate() {
                price = price.add(q.abs()?.mul(p.rows[i].price.ok_or(Stop::Invalid)?)?)?;
                if gaps.iter().enumerate().all(|(j, d)| j == i || d.n == 0) {
                    singles[i] = Some(q.abs()?.min(singles[i].unwrap_or(I(1000)))?);
                }
            }
            l1 = l1.min(price)?;
        }
        assert_eq!(repair(&p, b)?.cost, l1);
        assert_eq!(smallest(&p, b)?.rows.len(), count);
        for (j, result) in p.single_rows(b)?.iter().enumerate() {
            p.verify_single(j, result, b)?;
            let value = match result {
                SingleRow::Finite { t, .. } => Some(*t),
                _ => None,
            };
            assert_eq!(value, singles[j]);
        }
    }
    Ok(())
}

// Every face of the line arrangement clipped to the fixed box has a vertex.
// On one face L1 is affine and moving to its boundary cannot add violations.
// The same enumeration therefore checks all three objectives independently.
#[test]
fn two_dimensional_mixed_rows_against_all_arrangement_vertices() -> Checked<()> {
    for seed in 0..192_i128 {
        let mut p = problem(&[
            ([1, 0], 3),
            ([-1, 0], 3),
            ([0, 1], 3),
            ([0, -1], 3),
            ([2, 1], 0),
            ([-1, 2], 0),
            ([1, -2], 0),
            ([-3, -2], 0),
            ([1, 1], 0),
        ]);
        for row in &mut p.rows[..4] {
            row.price = None;
        }
        for (j, row) in p.rows[4..].iter_mut().enumerate() {
            let k = j as i128;
            row.rhs = Rat::new((seed * (k + 5) + k * 11) % 29 - 14, 2 + k % 2)?;
            row.price = Some(Rat::new((seed + k) % 5 + 1, k + 1)?);
            if seed & (1 << j) != 0 {
                row.relation = Relation::Equal;
            }
        }
        let mut best = I(1000);
        let mut cardinality = 6;
        let mut singles = [None; 5];
        for (i, r) in p.rows.iter().enumerate() {
            for s in &p.rows[..i] {
                let det = r.a[0].mul(s.a[1])?.sub(r.a[1].mul(s.a[0])?)?;
                if det.n == 0 {
                    continue;
                }
                let x = r.rhs.mul(s.a[1])?.sub(r.a[1].mul(s.rhs)?)?.div(det)?;
                let y = r.a[0].mul(s.rhs)?.sub(r.rhs.mul(s.a[0])?)?.div(det)?;
                if x.abs()?.cmp_checked(I(3))?.is_gt() || y.abs()?.cmp_checked(I(3))?.is_gt() {
                    continue;
                }
                let mut cost = I(0);
                let mut gaps = [I(0); 5];
                for (row, d) in p.rows[4..].iter().zip(&mut gaps) {
                    let gap = x.mul(row.a[0])?.add(y.mul(row.a[1])?)?.sub(row.rhs)?;
                    *d = if row.relation == Relation::Equal {
                        gap.abs()?
                    } else {
                        gap.max(I(0))?
                    };
                    cost = cost.add(d.mul(row.price.ok_or(Stop::Invalid)?)?)?;
                }
                best = best.min(cost)?;
                let count = gaps.iter().filter(|q| q.n != 0).count();
                cardinality = cardinality.min(count);
                for (slot, d) in singles.iter_mut().zip(gaps) {
                    if count == 0 || (count == 1 && d.n != 0) {
                        *slot = Some(d.min(slot.unwrap_or(I(1000)))?);
                    }
                }
            }
        }
        let b = &mut Budget::new(20_000_000, 2_000_000);
        assert_eq!(repair(&p, b)?.cost, best, "{seed}");
        assert_eq!(smallest(&p, b)?.rows.len(), cardinality, "{seed}");
        for (i, result) in p.single_rows(b)?.iter().enumerate() {
            p.verify_single(i, result, b)?;
            if i < 4 {
                assert_eq!(*result, SingleRow::Immutable);
            } else {
                let t = match result {
                    SingleRow::Finite { t, .. } => Some(*t),
                    SingleRow::InfeasibleSingleRow(_) => None,
                    SingleRow::Immutable => return Err(Stop::Invalid),
                };
                assert_eq!(t, singles[i - 4], "{seed} row {i}");
            }
        }
    }
    Ok(())
}
