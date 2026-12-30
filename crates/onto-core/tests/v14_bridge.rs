//! The nonlinear diagnostics are additive to the v5.2 linear verdict.
use onto_core::{
    kernel::{
        bridge::{WorldSolveReport, solve_world, solve_world_metered},
        lin::RequestMeter,
    },
    model::State,
    program::{Op, Rule, WorldProgram},
    rat::{BoxQ, Rat},
};

fn point(n: i128) -> BoxQ {
    BoxQ::new(Rat::integer(n), Rat::integer(n)).unwrap()
}

fn report(p: &WorldProgram) -> WorldSolveReport {
    solve_world(&State::default(), p, "immutable").unwrap()
}

#[test]
fn v14_bridge_empty_report_omits_optional_diagnostics() {
    let r = report(&WorldProgram::default());
    let json = serde_json::to_value(&r).unwrap();
    assert_eq!(json["schema"], "onto.kernel.world_solve.v1");
    assert_eq!(r.verdict, "empty");
    assert!(json.get("amgm").is_none());
    assert!(json.get("coprime").is_none());
}

#[test]
fn v14_bridge_exact_sum_and_product_only() {
    let mut p = WorldProgram::default();
    p.define(
        2,
        Op::Affine(vec![(0, Rat::integer(1)), (1, Rat::integer(1))], Rat::ZERO),
        "sum",
    );
    p.define(3, Op::Product(1, 0), "product");
    p.observed_outputs.insert(2, point(5));
    p.observed_outputs.insert(3, point(7));
    let original = p.clone();
    let r = report(&p);
    assert_eq!(r.verdict, "partial");
    assert_eq!(r.skipped_nonlinear_rules, 1);
    let proof = r.amgm.unwrap();
    assert_eq!((proof.sum_rule, proof.product_rule), (0, 1));
    assert_eq!(
        (proof.sum_squared.as_str(), proof.four_product.as_str()),
        ("25", "28")
    );
    assert!(proof.proof_verified);
    assert_eq!(p, original);
    p.observed_outputs
        .insert(3, BoxQ::new(Rat::integer(6), Rat::integer(8)).unwrap());
    assert!(report(&p).amgm.is_none());
    p.observed_outputs.insert(3, point(0));
    assert!(report(&p).amgm.is_none());
    p.observed_outputs.insert(3, point(7));
    p.observed_outputs
        .insert(2, BoxQ::new(Rat::integer(5), Rat::integer(6)).unwrap());
    assert!(report(&p).amgm.is_none());
}

#[test]
fn v14_bridge_cross_component_multiplication_and_quotient() {
    let mut p = WorldProgram::default();
    p.define(2, Op::Product(0, 1), "first");
    p.define(3, Op::Product(1, 0), "second");
    p.observed_outputs.insert(2, point(1_000_000_007));
    p.observed_outputs.insert(3, point(1_000_000_009));
    let r = report(&p);
    assert_eq!(r.verdict, "partial");
    assert_eq!(r.components.len(), 2);
    let proof = r.coprime.as_ref().unwrap();
    assert_eq!(proof.terms.len(), 4);
    assert!(proof.proof_verified);
    let json = serde_json::to_value(&r).unwrap();
    assert_eq!(json["coprime"]["generators"].as_array().unwrap().len(), 2);
    p.observed_outputs.insert(3, point(1_000_000_007));
    assert!(report(&p).coprime.is_none());

    let mut q = WorldProgram::default();
    q.define(0, Op::Parameter(point(12)), "numerator");
    q.define(1, Op::Parameter(point(5)), "denominator");
    q.define(2, Op::Quotient(0, 1), "ratio");
    q.observed_outputs.insert(2, point(2));
    assert!(report(&q).coprime.unwrap().proof_verified);
}

#[test]
fn v14_bridge_never_cancels_a_possible_zero_factor() {
    let mut p = WorldProgram::default();
    p.define(1, Op::Parameter(point(2)), "first");
    p.define(2, Op::Parameter(point(3)), "second");
    p.define(3, Op::Product(0, 1), "first product");
    p.define(4, Op::Product(0, 2), "second product");
    p.rules.push(Rule::Equals(3, 4));
    assert!(report(&p).coprime.is_none());
    p.define(0, Op::Parameter(point(0)), "zero");
    assert!(report(&p).coprime.is_none());
}

#[test]
fn v14_bridge_common_margin_preserves_strictness_without_changing_verdict() {
    let mut p = WorldProgram::default();
    p.define(0, Op::Parameter(point(2)), "lower");
    p.define(1, Op::Parameter(point(5)), "upper");
    p.rules.push(Rule::AtMost(0, 1));
    for strict in [false, true] {
        if strict {
            p.strict.insert(2);
        }
        let r = report(&p);
        assert_eq!(r.verdict, "consistent");
        let d = r.components[0].parametric_tropical.as_ref().unwrap();
        assert_eq!(d.t_star.as_deref(), Some("3"));
        assert_eq!(d.strict_binding, Some(strict));
        assert_eq!(d.cycle_rows.len(), 3);
        assert_eq!(d.status, "boundary");
        assert!(d.proof_verified);
        assert_eq!(
            serde_json::to_value(&r).unwrap()["components"][0]["parametric_tropical"]["t_star"],
            "3"
        );
    }
    let mut shared = RequestMeter::default();
    let initial = shared.clone();
    let full = solve_world_metered(&State::default(), &p, "immutable", &mut shared).unwrap();
    assert_eq!(full, report(&p));
    assert!(shared.search_steps_rem < initial.search_steps_rem);
    assert!(shared.replay_steps_rem < initial.replay_steps_rem);
    // With just the last part of the optional search cut off, the linear
    // verdict is unchanged and no exact boundary can be advertised.
    let mut almost = RequestMeter {
        search_steps_rem: initial.search_steps_rem - shared.search_steps_rem - 1,
        ..Default::default()
    };
    let reduced = solve_world_metered(&State::default(), &p, "immutable", &mut almost).unwrap();
    assert_eq!(reduced.verdict, full.verdict);
    assert!(
        reduced.components[0]
            .parametric_tropical
            .as_ref()
            .is_none_or(|d| d.t_star.is_none())
    );
    assert_eq!(almost.live_scratch_bytes, 0);

    let mut meter = RequestMeter {
        search_steps_rem: 0,
        ..Default::default()
    };
    let limited = solve_world_metered(&State::default(), &p, "immutable", &mut meter).unwrap();
    assert_eq!(limited.verdict, "partial");
    assert!(!limited.all_proofs_verified);
    assert!(limited.components[0].parametric_tropical.is_none());
    assert_eq!(meter.live_scratch_bytes, 0);
}

#[test]
fn v14_bridge_strict_zero_cycle_is_not_closed_feasibility() {
    let mut p = WorldProgram::default();
    p.define(0, Op::Parameter(point(2)), "x");
    p.define(1, Op::Parameter(point(2)), "y");
    p.rules.push(Rule::AtLeast(0, 1));
    p.strict.insert(2);
    let r = report(&p);
    let d = r.components[0].parametric_tropical.as_ref().unwrap();
    assert_eq!(d.status, "base_infeasible");
    assert!(d.t_star.is_none());
    assert!(d.proof_verified);
}

#[test]
fn v14_bridge_singleton_fast_path_charges_replay_and_tropical_search() {
    let mut p = WorldProgram::default();
    p.define(
        0,
        Op::Parameter(BoxQ::new(Rat::integer(0), Rat::integer(10)).unwrap()),
        "x",
    );
    // 1. Singleton consistent component must charge replay budget for witness verification.
    let mut full_meter = RequestMeter::default();
    let init_replay = full_meter.replay_steps_rem;
    let ok = solve_world_metered(&State::default(), &p, "immutable", &mut full_meter).unwrap();
    assert_eq!(ok.verdict, "consistent");
    assert!(ok.all_proofs_verified);
    assert!(
        full_meter.replay_steps_rem < init_replay,
        "singleton fast-path must charge replay_steps_rem"
    );

    let mut zero_replay = RequestMeter {
        replay_steps_rem: 0,
        ..Default::default()
    };
    assert!(
        solve_world_metered(&State::default(), &p, "immutable", &mut zero_replay).is_err(),
        "singleton fast-path must fail closed when replay budget is exhausted"
    );

    // 2. When search budget is exhausted before Farkas, tropical must NOT bypass RequestMeter.
    let mut zero_search = RequestMeter {
        search_steps_rem: 0,
        ..Default::default()
    };
    let lim = solve_world_metered(&State::default(), &p, "immutable", &mut zero_search).unwrap();
    assert_eq!(lim.verdict, "partial");
    assert!(!lim.all_proofs_verified);
    assert_eq!(lim.components[0].farkas.status, "limit_exceeded");
    assert_eq!(
        lim.components[0]
            .tropical
            .as_ref()
            .map(|t| t.status.as_str()),
        Some("limit_exceeded")
    );
}
