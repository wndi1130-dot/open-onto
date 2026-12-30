use super::*;
const I: fn(i128) -> Rat = Rat::integer;
const FRESH: KnockoffLaw = KnockoffLaw::ConditionalFresh {
    null_id: 1,
    law_id: [7; 32],
};
fn fresh(round: u64, ordinal: u16, id: u8) -> KnockoffDraw {
    KnockoffDraw {
        round,
        trial: draw(ordinal, 1),
        law_id: [7; 32],
        realization: [id; 32],
    }
}
#[test]
fn t10_frozen_law_rejects_static_or_replayed_realizations() -> Checked<()> {
    assert!(matches!(
        KnockoffProcess::freeze(design(2)?, KnockoffLaw::StaticRealization),
        Err(Stop::NonExchangeable)
    ));
    let mut p = KnockoffProcess::freeze(design(2)?, FRESH)?;
    let before = p.advance(fresh(1, 1, 5))?.clone();
    assert_eq!(p.advance(fresh(2, 2, 5)), Err(Stop::ReusedRealization));
    assert_eq!(p.evidence(1)?, &before);
    let mut stale = fresh(2, 2, 6);
    stale.law_id[0] = 9;
    assert_eq!(p.advance(stale), Err(Stop::Stale));
    assert_eq!(p.advance(fresh(2, 2, 6))?.eligible, 2);
    Ok(())
}
#[test]
fn t11_round_reuse_and_out_of_order_are_atomic() -> Checked<()> {
    let mut p = KnockoffProcess::freeze(design(2)?, FRESH)?;
    p.advance(fresh(15, 1, 1))?;
    for r in [0, 14, 15] {
        assert_eq!(p.advance(fresh(r, 2, 2)), Err(Stop::RoundReuse));
    }
    assert_eq!(p.advance(fresh(16, 3, 2)), Err(Stop::OutOfOrder));
    assert_eq!(p.round(), 15);
    p.advance(fresh(16, 2, 2))?;
    assert_eq!(p.round(), 16);
    let mut f = Family::freeze(design(2)?)?;
    f.advance(draw(1, 1))?;
    assert_eq!(f.advance(draw(1, 1)), Err(Stop::RoundReuse));
    Ok(())
}

#[test]
fn exact_null_distributions_for_selection_and_reused_evidence() -> Checked<()> {
    let alpha = Rat::new(1, 20)?;
    let rule = Calibrator::Threshold(alpha).freeze()?;
    let (hit, miss) = (rule.reveal(alpha)?, rule.reveal(I(1))?);
    let mut naive = 0_i128;
    let mut corrected = 0_i128;
    let mut anytime = 0_i128;
    // All 2^10 outcomes, weighted by their exact probability under each
    // null. There is no sampling error or dependence on a random seed.
    for path in 0..1024_u32 {
        let weight = 19_i128.pow(10 - path.count_ones());
        let mut scores = [miss; 10];
        let mut process = KnockoffProcess::freeze(design(10)?, FRESH)?;
        for (i, score) in scores.iter_mut().enumerate() {
            let selected = path & (1 << i) != 0;
            if selected {
                *score = hit;
            }
            let mut event = fresh(i as u64 + 1, i as u16 + 1, i as u8);
            if !selected {
                event.trial.scores.swap(0, 1);
            }
            process.advance(event)?;
        }
        naive += i128::from(path != 0) * weight;
        corrected += i128::from(!e_bh(&scores, alpha)?.is_empty()) * weight;
        anytime += i128::from(process.evidence(1)?.first_crossing.is_some());
    }
    let total = 20_i128.pow(10);
    assert_eq!(naive, total - 19_i128.pow(10));
    assert!(
        Rat::new(naive, total)?
            .cmp_checked(Rat::new(2, 5)?)?
            .is_gt()
    );
    assert_eq!(corrected, 1);
    assert!(Rat::new(anytime, 1024)?.cmp_checked(alpha)?.is_le());
    let mut process = KnockoffProcess::freeze(design(10)?, FRESH)?;
    process.advance(fresh(1, 1, 0))?;
    assert!(Rat::new(3, 2)?.pow(10)?.cmp_checked(I(20))?.is_gt());
    for i in 2..=10 {
        assert_eq!(
            process.advance(fresh(i, 2, 0)),
            Err(Stop::ReusedRealization)
        );
    }
    assert_eq!(process.evidence(1)?.eligible, 1);
    assert_eq!(process.evidence(1)?.first_crossing, None);
    Ok(())
}
fn design(count: u32) -> Checked<Design> {
    Ok(Design {
        family: 1,
        definition: [3; 32],
        policy: 5,
        alpha: Rat::new(1, 20)?,
        calibration: Calibration::Conditional {
            null_id: 1,
            exchangeable: true,
            authoritative_prefix: true,
        },
        weights: vec![(1, I(1))],
        discovery: BTreeSet::from([0]),
        schedule: (1..=count)
            .map(|i| Pair {
                candidate: 1,
                origins: vec![i],
                include: true,
            })
            .collect(),
    })
}
fn draw(i: u16, v: i128) -> Trial {
    Trial {
        ordinal: i,
        candidate: 1,
        definition: [3; 32],
        origins: vec![i.into()],
        control_origins: vec![i.into()],
        scores: [I(v), I(0)],
        post_selected: false,
    }
}
#[test]
fn exact_wealth_and_first_crossing() -> Checked<()> {
    let mut f = Family::freeze(design(40)?)?;
    for i in 1..=40 {
        let value = f.advance(draw(i, 1))?;
        if i == 8 {
            assert_eq!(value.wealth[0], Rat::new(6561, 256)?);
            assert_eq!(value.first_crossing, None);
        }
        if i == 9 {
            assert_eq!(value.first_crossing, Some(9));
        }
    }
    let value = f.evidence(1)?;
    assert_eq!(value.eligible, 40);
    assert_eq!(value.first_crossing, Some(9));
    assert_eq!(
        value.wealth,
        [Rat::new(3, 2)?.pow(40)?, Rat::new(5, 4)?.pow(40)?]
    );
    assert_eq!(value.maximum, value.e);
    Ok(())
}
#[test]
fn tie_skip_and_frozen_maximum() -> Checked<()> {
    let mut d = design(4)?;
    d.schedule[1].include = false;
    let mut f = Family::freeze(d)?;
    for (i, w) in [1, 1, 0, -1].into_iter().enumerate() {
        f.advance(draw(i as u16 + 1, w))?;
    }
    let e = f.evidence(1)?;
    assert_eq!((e.ties, e.skipped, e.origin_count), (1, 1, 3));
    assert_eq!(e.maximum, Rat::new(11, 8)?);
    assert_eq!(e.wealth, [Rat::new(3, 4)?, Rat::new(15, 16)?]);
    Ok(())
}
#[test]
fn uncalibrated_reused_and_post_selected() -> Checked<()> {
    let mut d = design(2)?;
    d.calibration = Calibration::Descriptive;
    assert!(matches!(Family::freeze(d), Err(Stop::Uncalibrated)));
    let mut d = design(2)?;
    d.calibration = Calibration::Conditional {
        null_id: 4,
        exchangeable: false,
        authoritative_prefix: true,
    };
    assert!(matches!(Family::freeze(d), Err(Stop::NonExchangeable)));
    let mut d = design(2)?;
    d.schedule[1].origins = vec![1];
    assert!(matches!(Family::freeze(d), Err(Stop::ReusedOrigin)));
    let mut d = design(2)?;
    d.discovery.insert(2);
    assert!(matches!(Family::freeze(d), Err(Stop::ReusedOrigin)));
    let mut f = Family::freeze(design(2)?)?;
    for i in 0..5 {
        let mut bad = draw(1, 1);
        match i {
            0 => bad.post_selected = true,
            1 => bad.definition[0] = 9,
            2 => bad.ordinal += 1,
            3 => bad.control_origins.push(3),
            _ => bad.scores[1].d = 0,
        }
        assert!(f.advance(bad).is_err());
        assert_eq!(f.evidence(1)?.e, I(1));
        assert!(f.prefix().is_empty());
    }
    Ok(())
}
#[test]
fn prefix_rewrite_and_atomic_suffix() -> Checked<()> {
    let mut f = Family::freeze(design(3)?)?;
    f.advance(draw(1, 1))?;
    assert!(f.advance(draw(1, 1)).is_err());
    f.extend_prefix(&[draw(1, 1)])?;
    assert_eq!(f.extend_prefix(&[draw(1, -1)]), Err(Stop::Stale));
    assert!(
        f.extend_prefix(&[draw(1, 1), draw(2, 1), draw(2, 1)])
            .is_err()
    );
    assert_eq!(f.prefix(), &[draw(1, 1)]);
    f.extend_prefix(&[draw(1, 1), draw(2, 1), draw(3, 0)])?;
    assert_eq!(f.evidence(1)?.eligible, 3);
    Ok(())
}
#[test]
fn family_weights_zero_spend_and_caps() -> Checked<()> {
    assert!(matches!(Family::freeze(design(41)?), Err(Stop::Limit)));
    let mut d = design(10)?;
    d.weights = vec![(1, I(1)), (2, I(1))];
    assert!(Family::freeze(d.clone()).is_err());
    d.weights = vec![(1, I(0)), (2, I(1))];
    let mut f = Family::freeze(d)?;
    for i in 1..=10 {
        f.advance(draw(i, 1))?;
    }
    assert_eq!(f.evidence(1)?.first_crossing, None);
    assert!(f.evidence(1)?.e.cmp_checked(I(20))?.is_gt());
    Ok(())
}
#[test]
fn finite_stopping_and_marginal_fairness_counterexample() -> Checked<()> {
    let mut sum = I(0);
    let mut crossed = 0;
    for path in 0..256 {
        let mut d = design(8)?;
        d.alpha = Rat::new(1, 4)?;
        let mut f = Family::freeze(d)?;
        for i in 1..=8 {
            let e = f.advance(draw(i, if path & (1 << (i - 1)) == 0 { -1 } else { 1 }))?;
            if e.first_crossing.is_some() {
                crossed += 1;
                break;
            }
        }
        sum = sum.add(f.evidence(1)?.e)?;
    }
    assert!(crossed > 0 && crossed <= 64);
    assert_eq!(sum, I(256));
    let correlated = Rat::new(3, 2)?
        .pow(2)?
        .add(Rat::new(1, 2)?.pow(2)?)?
        .div(I(2))?;
    assert_eq!(correlated, Rat::new(5, 4)?);
    assert_eq!(I(1).sub(Rat::new(31, 32)?.pow(2)?)?, Rat::new(63, 1024)?);
    Ok(())
}
#[test]
fn fixed_look_exact_tail() -> Checked<()> {
    assert!(fixed_upper_at_most(
        5,
        0,
        Rat::new(1, 2)?,
        Rat::new(1, 32)?
    )?);
    assert!(!fixed_upper_at_most(
        5,
        1,
        Rat::new(1, 2)?,
        Rat::new(1, 32)?
    )?);
    assert!(!fixed_upper_at_most(
        5,
        5,
        Rat::new(1, 2)?,
        Rat::new(1, 2)?
    )?);
    Ok(())
}
