#![forbid(unsafe_code)]
use onto_core::{
    model::State,
    program::{self, History, Op, Query, Rule, WorldProgram},
    rat::{BoxQ, Rat, Stop},
};
use std::collections::BTreeMap;

fn b(n: i128) -> BoxQ {
    BoxQ::point(Rat::integer(n))
}
fn iv(lo: i128, hi: i128) -> BoxQ {
    BoxQ::new(Rat::integer(lo), Rat::integer(hi)).unwrap()
}
fn net(g: BoxQ) -> WorldProgram {
    let mut p = WorldProgram::default();
    p.define(0, Op::Observe("g".into(), g), "observed");
    p.define(1, Op::Parameter(b(8)), "input");
    p.define(
        2,
        Op::Affine(vec![(0, Rat::ONE), (1, Rat::NEG_ONE)], Rat::ZERO),
        "signed",
    );
    p.define(3, Op::Parameter(b(90)), "threshold");
    p.rules.push(Rule::AtLeast(2, 3));
    p
}
#[test]
fn cancellation_and_dirty_cone() {
    let p = net(iv(99, 101));
    let e = p.execute(Query::Shift(1, b(5))).unwrap();
    assert_eq!(e.base[&2], iv(91, 93));
    assert_eq!(e.deltas[&2], b(-5));
    assert_eq!(e.recomputed, [1, 2]);
    let set = p.execute(Query::Do(0, b(4))).unwrap();
    assert_eq!(set.values[&0], b(4));
    let shifted = p.execute(Query::Shift(0, b(4))).unwrap();
    assert_eq!(shifted.values[&0], iv(103, 105));
    assert_eq!(shifted.deltas[&2], b(4));
}

#[test]
fn tips_are_boundary_not_failure() {
    let p = net(b(100));
    let t = p.run(Query::Shift(1, b(2))).unwrap();
    let c = t.tipping_points.iter().find(|x| x.variable == 1).unwrap();
    assert_eq!(c.level, Rat::integer(10));
    assert_eq!(c.increment, Rat::integer(2));
    assert!(c.holds_at_contact);
    assert!(t.executions[0].crossed_thresholds.is_empty());
    assert_eq!(
        p.execute(Query::Shift(1, b(3))).unwrap().crossed_thresholds,
        [4]
    );
    let rows =
        [(2, 1), (4, 2), (1, 0), (3, -1), (0, 0)].map(|(a, b)| (Rat::integer(a), Rat::integer(b)));
    let contact = program::tip(&rows).unwrap().unwrap();
    assert_eq!(contact.binding, [0, 1]);
    assert_eq!(contact.active, [0, 1, 4]);
    assert!(program::tip(&rows[2..]).unwrap().is_none());
    assert_eq!(
        program::tip(&[(Rat::NEG_ONE, Rat::ONE)]),
        Err(Stop::Invalid)
    );
}
#[test]
fn lag_is_history_and_division_stops_locally() {
    let mut p = WorldProgram::default();
    p.define(
        1,
        Op::Lag {
            previous: 0,
            ticks: 1,
        },
        "past",
    );
    p.define(0, Op::Affine(vec![(1, Rat::ONE)], Rat::ONE), "step");
    p.define(2, Op::Parameter(iv(-1, 1)), "input");
    p.define(3, Op::Quotient(2, 2), "divide");
    let e = p
        .execute_at(Query::Base, 1, &History::from([((0, 0), b(2))]))
        .unwrap();
    assert_eq!(e.values[&0], b(3));
    assert_eq!(e.values[&1], b(2));
    assert_eq!(e.stops[&3], Stop::ZeroDivisor);
    assert_eq!(p.execute(Query::Base).unwrap().stops[&1], Stop::Missing);
    let mut cycle = WorldProgram::default();
    cycle.define(0, Op::Affine(vec![(0, Rat::HALF)], Rat::ONE), "implicit");
    assert!(!cycle.run(Query::Base).unwrap().complete);
}
#[test]
fn nonvacuity_and_surviving_hypotheses() {
    let mut p = WorldProgram::default();
    p.define(0, Op::Parameter(b(2)), "source");
    p.define(1, Op::Affine(vec![(0, Rat::integer(3))], Rat::ZERO), "a");
    p.define(2, Op::Affine(vec![(0, Rat::ONE)], Rat::integer(4)), "b");
    p.define(
        3,
        Op::Select {
            guard: "g".into(),
            yes: 1,
            no: 2,
        },
        "choice",
    );
    p.observed_outputs.insert(3, b(6));
    p.define(4, Op::Parameter(b(100)), "limit");
    p.rules.push(Rule::AtMost(3, 4));
    let t = p.run(Query::Do(0, b(4))).unwrap();
    assert_eq!(t.surviving_models, 2);
    assert_eq!(t.disagreement_axes[&3], [b(8), b(12)]);
    assert_eq!(t.shared_invariants, [5]);
    p.rules.push(Rule::Equals(0, 0));
    assert!(
        p.run(Query::Base)
            .unwrap()
            .vacuous_rules
            .iter()
            .any(|r| r.rule == 6)
    );
    p.rules.push(Rule::Equals(0, 4));
    let none = p.run(Query::Base).unwrap();
    assert_eq!(none.surviving_models, 0);
    assert!(none.shared_invariants.is_empty() && !none.checked);
}

#[test]
fn empty_vault_is_unchecked_and_certificate_is_strict() {
    let (s, texts) = (State::default(), BTreeMap::new());
    let c = program::certificate(&s, None, &texts, "pinned", Query::Base).unwrap();
    assert!(!c.trace.checked);
    let raw = c.json().unwrap();
    let verify = |t: &str| program::verify(&s, None, &texts, "pinned", t, None);
    assert_eq!(verify(&raw).unwrap(), c);
    assert!(verify(&raw.replacen('{', r#"{"extra":0,"#, 1)).is_err());
    assert!(verify(&raw.replacen('{', r#"{"query":"base","#, 1)).is_err());
    assert!(verify(&raw.replace("pinned", "old")).is_err());
    assert!(verify(&raw.replace(&c.digest, "tampered")).is_err());
    assert!(verify(&raw.replace(r#""checked":false"#, r#""checked":true"#)).is_err());
    assert!(program::verify(&s, None, &texts, "pinned", &raw, Some(&Query::Do(0, b(1)))).is_err());
    let rust = c.rust().unwrap();
    assert!(
        rust.contains("#![forbid(unsafe_code)]")
            && rust.contains("trusted_assumptions")
            && rust.contains("checked_mul")
    );
}
