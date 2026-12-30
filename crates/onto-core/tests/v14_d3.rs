//! V14 D3. Reference evaluates every dual intersection directly. It shares
//! neither the solver's slope selection nor its primal recovery algorithm.
use onto_core::kernel::{
    Checked, Rat, Stop,
    lin::RequestMeter,
    zonotope_pi::{
        SensorPolytope, SensorRow, rank_sensor_sets, solve_sensor_radius, verify_sensor_certificate,
    },
};

fn r(n: i128) -> Rat {
    Rat::integer(n)
}
fn row(id: u32, coeffs: &[i128], noise: Rat, cost: i128) -> SensorRow {
    SensorRow {
        id,
        coeffs: coeffs.iter().copied().map(r).collect(),
        noise,
        cost: r(cost),
    }
}

fn exhaustive(target: &[Rat], s: &[&SensorRow]) -> Checked<Rat> {
    let mut points = vec![[r(0); 2]];
    for (j, sensor) in s.iter().enumerate() {
        for (i, &a) in sensor.coeffs.iter().enumerate() {
            if a.n != 0 {
                let mut point = [r(0); 2];
                point[j] = target[i].div(a)?;
                points.push(point);
            }
        }
    }
    if let [x, y] = s {
        let (a, b) = (&x.coeffs, &y.coeffs);
        for i in 0..target.len() {
            for j in 0..i {
                let det = a[i].mul(b[j])?.sub(a[j].mul(b[i])?)?;
                if det.n == 0 {
                    continue;
                }
                points.push([
                    target[i].mul(b[j])?.sub(target[j].mul(b[i])?)?.div(det)?,
                    a[i].mul(target[j])?.sub(a[j].mul(target[i])?)?.div(det)?,
                ]);
            }
        }
    }
    let mut best = r(i128::MAX);
    for lambda in points {
        let mut f = Rat::ZERO;
        for (k, &g) in target.iter().enumerate() {
            let mut v = g;
            for (row, l) in s.iter().zip(lambda) {
                v = v.sub(row.coeffs[k].mul(l)?)?;
            }
            f = f.add(v.abs()?)?;
        }
        for (row, l) in s.iter().zip(lambda) {
            f = f.add(row.noise.mul(l.abs()?)?)?;
        }
        best = best.min(f)?;
    }
    Ok(best)
}

#[test]
fn v14_d3_non_submodular_pair_and_cost_order() -> Checked<()> {
    let sensors = [row(8, &[1, 1], r(0), 1), row(3, &[0, 1], r(0), 3)];
    let mut meter = RequestMeter::default();
    let target = [r(1), r(0)];
    let ranked = rank_sensor_sets(&target, &sensors, None, Some(r(0)), &mut meter)?;
    assert_eq!(ranked.len(), 4);
    assert_eq!(ranked[0].sensor_ids, [3, 8]);
    assert_eq!(ranked[0].radius, r(0));
    assert_eq!(ranked[0].straddles_threshold, None);
    assert!(ranked[1].sensor_ids.is_empty());
    assert_eq!(ranked[2].sensor_ids, [8]);
    assert_eq!(ranked[3].sensor_ids, [3]);
    for cert in &ranked[1..] {
        assert_eq!(cert.radius, r(1));
        assert_eq!(cert.straddles_threshold, Some(r(0)));
    }
    for cert in &ranked {
        verify_sensor_certificate(&target, &sensors, None, Some(r(0)), cert, &mut meter)?;
    }
    Ok(())
}

#[test]
fn v14_d3_all_breakpoints_and_intersections_48_panels_through_d32() -> Checked<()> {
    for case in 0..48_i128 {
        let d = 1 + case % 32;
        let vector = |seed: i128| -> Vec<i128> {
            (0..d)
                .map(|i| ((i * i + seed * i * 3 + case * seed + 7 * seed * seed) % 13) - 6)
                .collect()
        };
        let target: Vec<_> = vector(1).into_iter().map(r).collect();
        let candidates = [
            row(5, &vector(2), Rat::new(case % 3, 2)?, 2),
            row(2, &vector(3), Rat::new(case % 5, 3)?, 1),
            row(7, &vector(4), Rat::new(case % 7, 4)?, 1),
        ];
        let mut meter = RequestMeter::default();
        let ranked = rank_sensor_sets(&target, &candidates, None, None, &mut meter)?;
        let mut expected = Vec::new();
        for mask in 0..7 {
            let set: Vec<_> = candidates
                .iter()
                .enumerate()
                .filter_map(|(i, s)| (mask & (1 << i) != 0).then_some(s))
                .collect();
            let mut ids: Vec<_> = set.iter().map(|s| s.id).collect();
            ids.sort_unstable();
            expected.push((
                exhaustive(&target, &set)?,
                Rat::sum(set.iter().map(|s| s.cost))?,
                ids,
            ));
        }
        expected.sort_by(|a, b| {
            a.0.cmp_checked(b.0)
                .unwrap()
                .then_with(|| a.1.cmp_checked(b.1).unwrap())
                .then_with(|| a.2.cmp(&b.2))
        });
        assert_eq!(ranked.len(), expected.len());
        for (cert, (radius, _, ids)) in ranked.iter().zip(expected) {
            assert_eq!(
                (&cert.sensor_ids, cert.radius),
                (&ids, radius),
                "case {case}"
            );
            verify_sensor_certificate(&target, &candidates, None, None, cert, &mut meter)?;
        }
        assert_eq!(meter.live_scratch_bytes, 0);
    }
    Ok(())
}

#[test]
fn v14_d3_collinear_tied_active_coordinates_and_noise() -> Checked<()> {
    let target = [r(1), r(-1), r(1), r(-1)];
    let s = [
        row(1, &[1, -1, 1, -1], Rat::new(1, 2)?, 0),
        row(2, &[-2, 2, -2, 2], Rat::new(1, 2)?, 0),
    ];
    let mut m = RequestMeter::default();
    let one = solve_sensor_radius(&target, &s[..1], None, None, &mut m)?;
    assert_eq!(one.radius, Rat::new(1, 2)?);
    let pair = solve_sensor_radius(&target, &s, None, None, &mut m)?;
    assert_eq!(pair.radius, Rat::new(1, 4)?);
    let zero = [row(1, &[0; 4], r(0), 0), row(2, &[0; 4], r(0), 0)];
    assert_eq!(
        solve_sensor_radius(&target, &zero, None, None, &mut m)?.radius,
        r(4)
    );
    let loose = [row(1, &[2, 3, 4, 5], r(100), 0)];
    assert_eq!(
        solve_sensor_radius(&target, &loose, None, None, &mut m)?.radius,
        r(4)
    );
    Ok(())
}

#[test]
fn v14_d3_all_137_sets_under_one_request() -> Checked<()> {
    let candidates: Vec<_> = (0..16)
        .map(|j| {
            let a: Vec<_> = (0..32)
                .map(|i| ((j + 2) * i + j * j + i * i) % 17 - 8)
                .collect();
            row(j as u32, &a, r(j % 4), 1)
        })
        .collect();
    let g: Vec<_> = (0..32).map(|i| r((i * 7 + 9) % 19 - 9)).collect();
    let mut meter = RequestMeter::default();
    let ranked = rank_sensor_sets(&g, &candidates, None, None, &mut meter)?;
    assert_eq!(ranked.len(), 137);
    for c in ranked {
        verify_sensor_certificate(&g, &candidates, None, None, &c, &mut meter)?;
    }
    assert_eq!(meter.live_scratch_bytes, 0);
    Ok(())
}

fn segment() -> SensorPolytope {
    // x+y=5, x>=1, y>=2. Both worlds are entirely outside the unit box.
    SensorPolytope {
        equalities: vec![(vec![r(1), r(1)], r(5))],
        inequalities: vec![(vec![r(-1), r(0)], r(-1)), (vec![r(0), r(-1)], r(-2))],
    }
}

#[test]
fn v14_d3_two_copy_constrained_and_independent_upper_bound() -> Checked<()> {
    let p = segment();
    let target = [r(1), r(0)];
    let sensors = [row(3, &[1, -1], Rat::new(1, 2)?, 0)];
    let mut meter = RequestMeter::default();
    let mut free = solve_sensor_radius(&target, &sensors, None, None, &mut meter)?;
    free.dual_lambda.clear();
    assert!(
        verify_sensor_certificate(&target, &sensors, Some(&p), None, &free, &mut meter).is_err()
    );
    let ranked = rank_sensor_sets(&target, &sensors, Some(&p), None, &mut meter)?;
    assert_eq!(ranked[0].radius, Rat::new(1, 4)?);
    assert_eq!(ranked[1].radius, r(1));
    for c in &ranked {
        assert!(c.dual_lambda.is_empty());
        for w in [&c.counterworld_pos, &c.counterworld_neg] {
            assert_eq!(w[0].add(w[1])?, r(5));
            assert!(w[0].cmp_checked(r(1))?.is_ge());
            assert!(w[1].cmp_checked(r(2))?.is_ge());
        }
        verify_sensor_certificate(&target, &sensors, Some(&p), None, c, &mut meter)?;
    }
    let mut suboptimal = ranked[0].clone();
    suboptimal
        .counterworld_pos
        .clone_from(&suboptimal.counterworld_neg);
    suboptimal.radius = r(0);
    assert!(
        verify_sensor_certificate(&target, &sensors, Some(&p), None, &suboptimal, &mut meter)
            .is_err()
    );
    // A common translation preserves the target gap and sensor agreement.
    for mut invalid in [ranked[0].clone(), ranked[1].clone()] {
        for w in [&mut invalid.counterworld_pos, &mut invalid.counterworld_neg] {
            w[0] = w[0].add(r(4))?;
            w[1] = w[1].sub(r(4))?;
        }
        assert!(
            verify_sensor_certificate(&target, &sensors, Some(&p), None, &invalid, &mut meter)
                .is_err()
        );
    }
    Ok(())
}

#[test]
fn v14_d3_polytope_48_exact_intervals_and_infeasible_sets() -> Checked<()> {
    let mut meter = RequestMeter::default();
    for i in -24..24 {
        let width = r(i * i % 8 + 1);
        let p = SensorPolytope {
            inequalities: vec![(vec![r(-1)], r(-i)), (vec![r(1)], r(i).add(width)?)],
            ..Default::default()
        };
        let sensors = [row(9, &[2], Rat::new(i * i % 7, 3)?, 1)];
        let cert = solve_sensor_radius(&[r(-3)], &sensors, Some(&p), None, &mut meter)?;
        let diameter = width.min(sensors[0].noise)?;
        assert_eq!(cert.radius, diameter.mul(r(3))?.div(r(2))?);
        verify_sensor_certificate(&[r(-3)], &sensors, Some(&p), None, &cert, &mut meter)?;
    }
    let impossible = SensorPolytope {
        inequalities: vec![(vec![r(1)], r(0)), (vec![r(-1)], r(-1))],
        ..Default::default()
    };
    assert_eq!(
        solve_sensor_radius(&[r(1)], &[], Some(&impossible), None, &mut meter),
        Err(Stop::Uninhabited)
    );
    assert!(
        solve_sensor_radius(
            &[r(1)],
            &[],
            Some(&SensorPolytope::default()),
            None,
            &mut meter
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn v14_d3_two_copy_pairs_match_48_translated_boxes() -> Checked<()> {
    // Translation and one pinned coordinate change feasibility but cancel
    // out of diameters. The low-dimensional dual gives an independent oracle.
    for i in 0..48_i128 {
        let n = 1 + (i % 4) as usize;
        let values = |seed: i128| -> Vec<i128> {
            (0..n)
                .map(|j| ((i + seed) * (j as i128 + 2) + seed * seed) % 9 - 4)
                .collect()
        };
        let mut target: Vec<_> = values(5).into_iter().map(r).collect();
        let mut sensors = [
            row(8, &values(1), Rat::new(i % 3, 2)?, 1),
            row(4, &values(3), Rat::new(i % 7, 3)?, 1),
        ];
        let expected = exhaustive(&target, &[&sensors[0], &sensors[1]])?;
        let mut p = SensorPolytope::default();
        let mut pinned = vec![r(0); n + 1];
        pinned[n] = r(1);
        p.equalities.push((pinned, r(i - 23)));
        target.push(r(-2));
        sensors[0].coeffs.push(r(2));
        sensors[1].coeffs.push(r(-3));
        for j in 0..n {
            let offset = i % 9 - j as i128 - 4;
            for sign in [-1, 1] {
                let mut a = vec![r(0); n + 1];
                a[j] = r(sign);
                p.inequalities.push((a, r(1 + sign * offset)));
            }
        }
        let mut meter = RequestMeter::default();
        let c = solve_sensor_radius(&target, &sensors, Some(&p), None, &mut meter)?;
        assert_eq!(c.radius, expected, "translated case {i}");
        assert_eq!(c.counterworld_pos[n], r(i - 23));
        assert_eq!(c.counterworld_neg[n], r(i - 23));
        verify_sensor_certificate(&target, &sensors, Some(&p), None, &c, &mut meter)?;
    }
    Ok(())
}

#[test]
fn v14_d3_reject_32_mutations() -> Checked<()> {
    let s = [row(1, &[1, 1], r(0), 0), row(2, &[0, 1], r(0), 1)];
    let g = [r(1), r(0)];
    let mut m = RequestMeter::default();
    let original = solve_sensor_radius(&g, &s, None, Some(r(0)), &mut m)?;
    for i in 0..32 {
        let mut c = original.clone();
        let delta = r(i + 3);
        match i % 8 {
            0 => c.radius = delta,
            1 => c.counterworld_pos[0] = delta,
            2 => c.counterworld_neg[1] = delta,
            3 => c.dual_lambda[0] = delta,
            4 => c.sensor_ids[1] = (i + 5) as u32,
            5 => c.straddles_threshold = Some(delta),
            6 => c.dual_lambda[1] = Rat { n: i, d: 0 },
            _ => c.counterworld_neg[0] = Rat { n: i, d: -2 },
        }
        assert!(
            verify_sensor_certificate(&g, &s, None, Some(r(0)), &c, &mut m).is_err(),
            "mutation {i}"
        );
    }
    Ok(())
}

#[test]
fn v14_d3_reject_bad_catalogue_and_exhausted_meters() {
    let mut m = RequestMeter::default();
    let s = row(1, &[1], r(0), 0);
    for invalid in [
        row(1, &[1], r(-1), 1),
        row(2, &[], r(0), 1),
        row(3, &[1], r(0), -1),
    ] {
        assert!(rank_sensor_sets(&[r(1)], &[invalid], None, None, &mut m).is_err());
    }
    assert_eq!(
        rank_sensor_sets(&[r(1)], &[s.clone(), s.clone()], None, None, &mut m),
        Err(Stop::Invalid)
    );
    assert_eq!(
        rank_sensor_sets(&[r(1)], &vec![s; 17], None, None, &mut m),
        Err(Stop::Limit)
    );
    for mut tiny in [
        RequestMeter {
            replay_steps_rem: 0,
            ..Default::default()
        },
        RequestMeter {
            search_steps_rem: 0,
            ..Default::default()
        },
        RequestMeter {
            max_scratch_bytes: 0,
            ..Default::default()
        },
    ] {
        assert_eq!(
            solve_sensor_radius(&[r(1)], &[], None, None, &mut tiny),
            Err(Stop::Limit)
        );
        assert_eq!(tiny.live_scratch_bytes, 0);
    }
}
