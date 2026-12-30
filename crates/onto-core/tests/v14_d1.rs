//! V14 D1. Generate compatible rows from known positive worlds, then
//! perturb only the dependent row. Every contradiction has an exact witness.
use onto_core::kernel::{
    Checked, Rat, Stop,
    lin::RequestMeter,
    sheaf_h1::{
        CoprimeBase, MonomialOutcome as Outcome, MonomialRow, check_amgm_contradiction,
        check_monomial_cancellation, verify_amgm, verify_monomial_cancellation,
    },
};

fn r(n: i128) -> Rat {
    Rat::integer(n)
}
fn row(coefficients: &[i32], rhs: Rat, origin: u32) -> MonomialRow {
    MonomialRow {
        exponents: coefficients.to_vec(),
        rhs,
        origin,
    }
}

#[test]
fn v14_d1_multiplicative_chords_48_panels() -> Checked<()> {
    let mut m = RequestMeter::default();
    for i in 1..=48_i128 {
        let x = Rat::new(2 * i + 1, i + 1)?;
        let y = Rat::new(i + 4, 3)?;
        let z = Rat::new(7, i + 2)?;
        let mut rows = [
            row(&[1, 1, 0], x.mul(y)?, 7),
            row(&[0, 1, 1], y.mul(z)?, 4),
            row(&[1, 0, 1], x.mul(z)?, 3),
            row(&[2, 2, 2], x.mul(y)?.mul(z)?.pow(2)?, 4),
            row(&[0, 0, 0], Rat::ONE, 99),
        ];
        assert_eq!(
            check_monomial_cancellation(3, &rows, &mut m)?,
            Outcome::Consistent
        );
        rows[3].rhs = rows[3].rhs.mul(Rat::new(i + 1, i)?)?;
        let Outcome::Contradiction(c) = check_monomial_cancellation(3, &rows, &mut m)? else {
            panic!("missed chord {i}")
        };
        assert_eq!(c.origins, [3, 4, 7]);
        verify_monomial_cancellation(3, &rows, &c, &mut m)?;
        assert_eq!(m.live_scratch_bytes, 0);
    }
    Ok(())
}

#[test]
fn v14_d1_hidden_factors_and_signed_exponents() -> Checked<()> {
    let mut m = RequestMeter::default();
    let values = [Rat::new(12, 35)?, Rat::new(45, 14)?, r(27), Rat::ONE];
    let base = CoprimeBase::from_rhs(&values, &mut m)?;
    assert_eq!(base.generators, [2, 3, 5, 7]);
    assert_eq!(base.decompose(values[0], &mut m)?, [2, 1, -1, -1]);
    assert_eq!(base.decompose(values[1], &mut m)?, [-1, 2, 1, -1]);
    let mut rows = [
        row(&[1, -1], values[0], 1),
        row(&[-1, 1], Rat::new(35, 12)?, 2),
    ];
    assert_eq!(
        check_monomial_cancellation(2, &rows, &mut m)?,
        Outcome::Consistent
    );
    rows[1].rhs = Rat::new(35, 18)?;
    assert!(matches!(
        check_monomial_cancellation(2, &rows, &mut m)?,
        Outcome::Contradiction(_)
    ));
    // Irrational roots are allowed over the positive reals.
    let roots = [row(&[2], r(2), 4), row(&[4], r(4), 3)];
    assert_eq!(
        check_monomial_cancellation(1, &roots, &mut m)?,
        Outcome::Consistent
    );
    Ok(())
}

#[test]
fn v14_d1_large_coprime_inputs_never_form_the_product() -> Checked<()> {
    let mut m = RequestMeter::default();
    let (p, q) = (r(1_000_000_007), r(1_000_000_009));
    for k in 1..=48 {
        let rows = [row(&[3 * k, -6 * k], p, 11), row(&[5 * k, -10 * k], q, 12)];
        let Outcome::Contradiction(c) = check_monomial_cancellation(2, &rows, &mut m)? else {
            panic!("missed dependency")
        };
        assert_eq!(c.coprime_base.generators, [p.n, q.n]);
        assert_eq!(c.row_multipliers, [-5, 3]);
        assert_eq!(c.net_exponent, -5);
        verify_monomial_cancellation(2, &rows, &c, &mut m)?;
    }
    let large = [row(&[1], r(i128::MAX), 1), row(&[1], r(i128::MAX - 1), 2)];
    assert!(matches!(
        check_monomial_cancellation(1, &large, &mut m)?,
        Outcome::Contradiction(_)
    ));
    Ok(())
}

#[test]
fn v14_d1_reject_32_mutations() -> Checked<()> {
    let rows = [
        row(&[3, -6], Rat::new(12, 5)?, 1),
        row(&[5, -10], Rat::new(18, 7)?, 2),
    ];
    let mut m = RequestMeter::default();
    let Outcome::Contradiction(original) = check_monomial_cancellation(2, &rows, &mut m)? else {
        panic!("missing certificate")
    };
    for i in 0..32 {
        let mut c = original.clone();
        match i % 8 {
            0 => c.net_exponent += i128::from(i + 1),
            1 => c.row_multipliers[0] -= i128::from(i + 1),
            2 => c.coprime_base.generators[0] = 3 * i128::from(i + 1),
            3 => c.rhs_exponents[0][0] += i + 1,
            4 => c.non_zero_base_idx = (i + 30) as usize,
            5 => c.origins[0] = (i + 7) as u32,
            6 => c.rhs_exponents[1][1] = i32::MIN + i,
            _ => c.coprime_base.generators[1] = -i128::from(i),
        }
        assert!(
            verify_monomial_cancellation(2, &rows, &c, &mut m).is_err(),
            "mutation {i}"
        );
    }
    assert_eq!(m.live_scratch_bytes, 0);
    Ok(())
}

#[test]
fn v14_d1_amgm_exact_discriminant() -> Checked<()> {
    let mut c = check_amgm_contradiction(r(5), r(7))?.expect("negative discriminant");
    assert_eq!((c.four_product, c.sum_squared), (r(28), r(25)));
    verify_amgm(r(5), r(7), &c)?;
    assert!(verify_amgm(r(6), r(7), &c).is_err());
    c.four_product = r(29);
    assert!(verify_amgm(r(5), r(7), &c).is_err());
    for product in [r(-2), r(0), r(6), Rat::new(25, 4)?] {
        assert!(check_amgm_contradiction(r(5), product)?.is_none());
    }
    assert!(check_amgm_contradiction(r(-5), r(7))?.is_some());
    assert!(check_amgm_contradiction(r(5), Rat::new(625001, 100000)?)?.is_some());
    Ok(())
}

#[test]
fn v14_d1_invalid_shapes_constants_and_budget_fail_closed() -> Checked<()> {
    let mut m = RequestMeter::default();
    for value in [r(0), r(-1), Rat { n: 4, d: 2 }] {
        assert_eq!(
            check_monomial_cancellation(1, &[row(&[1], value, 1)], &mut m),
            Err(Stop::Invalid)
        );
    }
    let constant = [row(&[], r(2), 1)];
    assert_eq!(
        check_monomial_cancellation(1, &constant, &mut m),
        Err(Stop::Invalid)
    );
    assert!(matches!(
        check_monomial_cancellation(0, &constant, &mut m)?,
        Outcome::Contradiction(_)
    ));
    assert_eq!(
        check_monomial_cancellation(0, &[], &mut m)?,
        Outcome::Consistent
    );
    let mut tiny = RequestMeter {
        max_scratch_bytes: 16,
        ..Default::default()
    };
    assert_eq!(
        check_monomial_cancellation(0, &constant, &mut tiny),
        Err(Stop::Limit)
    );
    assert_eq!(tiny.live_scratch_bytes, 0);
    let mut no_replay = RequestMeter {
        replay_steps_rem: 0,
        ..Default::default()
    };
    assert_eq!(
        check_monomial_cancellation(0, &constant, &mut no_replay),
        Err(Stop::Limit)
    );
    assert_eq!(no_replay.live_scratch_bytes, 0);
    Ok(())
}
