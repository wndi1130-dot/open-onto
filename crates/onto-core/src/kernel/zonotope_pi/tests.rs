use super::*;
const I: fn(i128) -> Rat = Rat::integer;
fn interval(a: i128, b: i128) -> Checked<BoxQ> {
    BoxQ::new(I(a), I(b))
}
#[test]
fn low_level_inputs_reserve_later_symbol_ids() -> Checked<()> {
    let x = AForm {
        x0: I(0),
        c: vec![(1, I(1))],
    };
    let y = AForm {
        x0: I(0),
        c: vec![(2, I(1))],
    };
    let s = &mut Symbols::for_inputs([&x, &y])?;
    let square = x.mul(&x, s)?;
    assert_eq!(square.c[0].0, 3);
    assert_eq!(square.sub(&y, s)?.range()?, interval(-1, 2)?);
    Ok(())
}
#[test]
fn different_evaluation_scopes_are_not_the_same_form() -> Checked<()> {
    let mut a = Symbols::default();
    let mut b = Symbols::default();
    let x = a.source(interval(1, 3)?)?;
    let y = b.source(interval(1, 3)?)?;
    assert_ne!(x, y);
    assert_eq!(x, x.clone());
    assert!(x.sub(&y, &mut a).is_err());
    Ok(())
}
#[test]
fn shared_product_meet_and_do() -> Checked<()> {
    let s = &mut Symbols::default();
    let x = s.source(interval(1, 3)?)?;
    let y = Bound::constant(I(4))?.sub(&x, s)?;
    assert_eq!(x.mul(&y, s)?.range(), interval(3, 4)?);
    assert_eq!(x.sub(&x, s)?.range(), BoxQ::point(I(0)));
    assert_eq!(x.div(&x, s)?.range(), BoxQ::point(I(1)));
    let other = s.source(interval(1, 3)?)?;
    assert_eq!(x.sub(&other, s)?.range(), interval(-2, 2)?);
    let product = x.mul(&other, s)?;
    assert_eq!(
        product.form().ok_or(Stop::Invalid)?.range()?,
        interval(-1, 9)?
    );
    assert_eq!(product.range(), interval(1, 9)?);
    assert_eq!(product.inverse(s)?.quality(), Quality::IntervalOnly);
    assert_eq!(
        product.inverse(s)?.range(),
        BoxQ::new(Rat::new(1, 9)?, I(1))?
    );
    let mut external = Symbols::default();
    assert_eq!(
        x.sub(&external.source(interval(1, 3)?)?, s),
        Err(Stop::Invalid)
    );
    Ok(())
}
#[test]
fn independent_squares_and_shift() -> Checked<()> {
    let s = &mut Symbols::default();
    let x = s.source(interval(-1, 1)?)?;
    let y = s.source(interval(-1, 1)?)?;
    assert_eq!(
        x.mul(&x, s)?.sub(&y.mul(&y, s)?, s)?.range(),
        interval(-1, 1)?
    );
    assert_eq!(x.div(&x, s), Err(Stop::ZeroDivisor));
    let g = s.source(interval(99, 101)?)?;
    let base = g.sub(&Bound::constant(I(3))?, s)?;
    let shifted = g.sub(&Bound::constant(I(8))?, s)?;
    assert_eq!(shifted.sub(&base, s)?.range(), BoxQ::point(I(-5)));
    assert_eq!(shifted.range().sub(base.range())?, interval(-7, -3)?);
    Ok(())
}
#[test]
fn tangent_remainder_both_signs_and_zero() -> Checked<()> {
    let s = &mut Symbols::default();
    for sign in [-1, 1] {
        let y = AForm {
            x0: I(sign * 3),
            c: vec![(13, I(2))],
        };
        let inv = y.inverse(s)?;
        let new = inv.c[1];
        assert!(new.0 > 13);
        assert_eq!(new.1.abs()?, Rat::new(2, 9)?);
        for k in -24..=24 {
            let z = Rat::new(k, 24)?;
            let exact = I(1).div(y.x0.add(I(2).mul(z)?)?)?;
            let residual = exact.sub(inv.x0.add(inv.c[0].1.mul(z)?)?)?;
            assert!(!residual.abs()?.cmp_checked(new.1.abs()?)?.is_gt());
        }
    }
    let zero = AForm {
        x0: I(2),
        c: vec![(0, I(-2))],
    };
    assert_eq!(zero.inverse(s), Err(Stop::ZeroDivisor));
    Ok(())
}
#[test]
fn mixed_sign_diagonal_contains_grid() -> Checked<()> {
    let x = AForm {
        x0: I(3),
        c: vec![(1, I(1)), (2, I(1))],
    };
    let y = AForm {
        x0: I(4),
        c: vec![(1, I(1)), (2, I(-1))],
    };
    let product = x.mul(&y, &mut Symbols::default())?;
    assert_eq!(product.c.last(), Some(&(3, I(3))));
    for i in -8..=8 {
        for j in -8..=8 {
            let (p, q) = (Rat::new(i, 8)?, Rat::new(j, 8)?);
            let value = x.x0.add(p)?.add(q)?.mul(y.x0.add(p)?.sub(q)?)?;
            let linear = product
                .x0
                .add(product.c[0].1.mul(p)?)?
                .add(product.c[1].1.mul(q)?)?;
            assert!(!value.sub(linear)?.abs()?.cmp_checked(I(3))?.is_gt());
        }
    }
    Ok(())
}
#[test]
fn compression_cap_fresh_tail_and_exhaustion() -> Checked<()> {
    let x = AForm {
        x0: I(0),
        c: (0..32).map(|i| (i, I(1))).collect(),
    };
    let y = AForm {
        x0: I(0),
        c: vec![(32, I(-3))],
    };
    let s = &mut Symbols::default();
    let z = x.add(&y, s)?;
    assert_eq!(z.c.len(), 32);
    assert_eq!(z.c[29], (29, I(1)));
    assert_eq!(z.c[30], (32, I(-3)));
    assert_eq!(z.c[31], (33, I(2)));
    assert_eq!(z.radius()?, I(35));
    assert_eq!(x.add(&y, s)?.c[31], (34, I(2)));
    let mut last = Symbols::starting_at(u32::MAX);
    let z = last.source(interval(2, 3)?)?;
    assert_eq!(z.mul(&z, &mut last)?.quality(), Quality::IntervalOnly);
    assert_eq!(last.source(interval(1, 2)?), Err(Stop::Limit));
    Ok(())
}
#[test]
fn rebasing_and_licensed_drift() -> Checked<()> {
    let dims = [vec![I(1), I(0), I(1)], vec![I(0), I(1), I(-1)]];
    let basis = pi_basis(&dims)?;
    let pi = &basis[0];
    assert_eq!(pi.powers, [1, -1, -1]);
    let x = [I(6), I(2), I(3)];
    assert_eq!(pi.eval(&x)?, I(1));
    for a in 1..=5 {
        for b in 1..=7 {
            assert_eq!(pi.eval(&[I(6 * a), I(2 * b), Rat::new(3 * a, b)?])?, I(1));
        }
    }
    let before = x.map(BoxQ::point);
    let after = [I(12), I(2), I(3)].map(BoxQ::point);
    assert_eq!(drift(pi, 4, None, &before, &after)?, Drift::Unlicensed);
    let law = Constancy {
        law: 9,
        scope: 4,
        monomial: pi.clone(),
    };
    assert!(matches!(
        drift(pi, 4, Some(&law), &before, &after)?,
        Drift::Disjoint { law: 9, .. }
    ));
    assert_eq!(
        drift(pi, 4, Some(&law), &before, &before)?,
        Drift::Inconclusive
    );
    assert!(drift(pi, 3, Some(&law), &before, &after).is_err());
    Ok(())
}
#[test]
fn primitive_basis_limits_and_empty_axes() -> Checked<()> {
    let basis = pi_basis(&[vec![I(2), I(1), I(1)]])?;
    assert_eq!(basis[0].powers, [1, -2, 0]);
    assert_eq!(basis[1].powers, [1, 0, -2]);
    assert_eq!(pi_basis_with(&[], 3, &mut Budget::default())?.len(), 3);
    assert!(pi_basis(&[vec![Rat::new(1, 2)?]]).is_err());
    assert_eq!(pi_basis(&[vec![I(33), I(1)]]), Err(Stop::Limit));
    Ok(())
}
#[test]
fn exact_tied_boundary() -> Checked<()> {
    let slacks = [(I(2), I(1)), (I(4), I(2)), (I(1), I(0)), (I(3), I(-1))];
    assert_eq!(
        boundary(&slacks, I(8), I(1), I(1))?,
        Boundary::Finite {
            time: I(2),
            increment: I(2),
            level: I(10),
            first_grid_failure: I(11),
            binding: vec![0, 1]
        }
    );
    assert_eq!(
        boundary(&slacks[2..], I(8), I(1), I(1))?,
        Boundary::NoFiniteBoundary
    );
    assert!(boundary(&[], I(0), I(1), I(1)).is_err());
    Ok(())
}

#[test]
fn wide_source_keeps_the_sound_interval() -> Checked<()> {
    let s = &mut Symbols::default();
    let point = BoxQ::point(I(i128::MAX));
    assert_eq!(s.source(point)?.range(), point);
    let wide = interval(i128::MIN, i128::MAX)?;
    let x = s.source(wide)?;
    assert_eq!(x.range(), wide);
    assert_eq!(x.quality(), Quality::IntervalOnly);
    Ok(())
}

#[test]
fn shared_square_and_opposite_keep_their_dependency() -> Checked<()> {
    let s = &mut Symbols::default();
    let x = s.source(interval(-1, 1)?)?;
    let neg = Bound::constant(I(0))?.sub(&x, s)?;
    assert_eq!(x.add(&neg, s)?.range(), BoxQ::point(I(0)));
    let square = x.mul(&x, s)?;
    assert_eq!(square.range(), interval(0, 1)?);
    assert!(!square.range().contains(Rat::new(-1, 4)?)?);
    let shifted = s.source(interval(-1, 3)?)?;
    assert_eq!(shifted.mul(&shifted.clone(), s)?.range(), interval(0, 9)?);
    let pos = s.source(interval(1, 3)?)?;
    assert_eq!(pos.div(&pos.clone(), s)?.range(), BoxQ::point(I(1)));
    let other = s.source(pos.range())?;
    assert!(pos.div(&other, s)?.range().contains(I(3))?);
    let ia = Bound::interval(interval(1, 3)?)?;
    assert!(ia.div(&ia.clone(), s)?.range().contains(I(3))?);
    Ok(())
}

#[test]
fn ten_thousand_correlated_polynomials_enclose_exact_samples() -> Checked<()> {
    let mut state = 823_i128;
    let mut draw = || {
        state = (state * 48271) % 2_147_483_647;
        state % 13 - 6
    };
    for _ in 0..10_000 {
        let s = &mut Symbols::default();
        let (a, b, c, d) = (draw(), draw().abs() + 1, draw(), draw().abs() + 1);
        let x = s.source(interval(a - b, a + b)?)?;
        let y = s.source(interval(c - d, c + d)?)?;
        let h = x.add(&y, s)?;
        let k = x.sub(&y, s)?;
        let poly = h.mul(&k, s)?.add(&x.mul(&y, s)?, s)?;
        let square = h.mul(&h.clone(), s)?;
        assert!(square.range().lo.n >= 0);
        for (u, v) in [(-6, -6), (6, 6), (-6, 6), (6, -6), (draw(), draw())] {
            let x = Rat::new(6 * a + u * b, 6)?;
            let y = Rat::new(6 * c + v * d, 6)?;
            let exact = x.mul(x)?.sub(y.mul(y)?)?.add(x.mul(y)?)?;
            assert!(poly.range().contains(exact)?);
            assert!(square.range().contains(x.add(y)?.pow(2)?)?);
        }
    }
    Ok(())
}

#[test]
fn primitive_pi_and_ten_thousand_ranks_against_direct_minors() -> Checked<()> {
    let d = [[0, 1, 1, 0], [1, 0, -2, 0], [0, 0, 0, 1]].map(|r| r.map(I).to_vec());
    assert_eq!(pi_basis_rational(&d)?[0].powers, [2, -1, 1, 0]);
    // A permutation of the base-five encodings gives 10,000 distinct 2x3
    // matrices, including the zero matrix and coincident columns.
    for seed in 0..10_000 {
        let mut code = (seed * 47 + 7812) % 15625;
        let a = [(); 2].map(|_| {
            [(); 3].map(|_| {
                let x = i128::from(code % 5) - 2;
                code /= 5;
                x
            })
        });
        let rank = if (0..3).any(|i| (0..i).any(|j| a[0][i] * a[1][j] != a[1][i] * a[0][j])) {
            2
        } else {
            usize::from(a.iter().flatten().any(|&x| x != 0))
        };
        let basis = pi_basis_rational(&a.map(|r| r.map(I).to_vec()))?;
        assert_eq!(basis.len(), 3 - rank);
        for pi in basis {
            for row in a {
                assert_eq!(
                    row.iter()
                        .zip(&pi.powers)
                        .map(|(&m, &p)| m * i128::from(p))
                        .sum::<i128>(),
                    0
                );
            }
        }
    }
    Ok(())
}
