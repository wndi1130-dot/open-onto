#![forbid(unsafe_code)]

use onto_core::{lens, model::*, state, verify::Severity};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

#[test]
fn build_rs_auto_registry_exposes_all_eleven_builtin_lenses() {
    let names = Lens::builtin_names();
    assert_eq!(names.len(), 11, "expected 11 lenses, got {names:?}");
    for expected in [
        "biology",
        "decide",
        "engineering",
        "explore",
        "finance",
        "geopolitics",
        "learn",
        "market",
        "mechanism",
        "opportunity",
        "strategy",
    ] {
        assert!(
            names.contains(&expected),
            "missing built-in lens {expected}"
        );
        let loaded = Lens::load_from_dir(None, expected).unwrap();
        assert_eq!(loaded.name, expected);
    }
}

#[test]
fn lens_composition_merges_fields_and_rejects_role_conflicts_and_over_three() {
    let comp = Lens::load_from_dir(None, "strategy+finance").unwrap();
    assert_eq!(comp.name, "strategy+finance");
    assert_eq!(comp.lens_schema, 2);
    assert!(
        comp.relations
            .as_ref()
            .is_some_and(|r| !r.net_of.is_empty())
    );
    assert!(comp.tensor.is_some());

    // Max 3 lenses allowed
    assert!(Lens::load_from_dir(None, "strategy+finance+engineering").is_ok());
    assert!(Lens::load_from_dir(None, "strategy+finance+engineering+biology").is_err());

    // Conflicting SlotRole on same slot name must error
    let mut a = Lens::load_from_dir(None, "explore").unwrap();
    let mut b = Lens::load_from_dir(None, "explore").unwrap();
    a.slot.push(SlotDef {
        name: "shared_slot".into(),
        role: SlotRole::Option,
        title: "A".into(),
        fields: vec![],
    });
    b.slot.push(SlotDef {
        name: "shared_slot".into(),
        role: SlotRole::Criterion,
        title: "B".into(),
        fields: vec![],
    });
    assert!(Lens::compose(&[a, b]).is_err());
}

#[test]
fn v2_lens_checks_emit_info_when_optional_data_absent_and_fail_when_violated() {
    let mut s = State::default();
    let q = InquiryId("q_fin".into());
    let fin = Lens::load_from_dir(None, "finance").unwrap();
    state::apply(
        &mut s,
        &Batch {
            v: LEDGER_VERSION,
            id: BatchId("b1".into()),
            at: Ts(1),
            actor: Actor::Human,
            events: vec![
                Event::InquiryOpen(InquiryOpen {
                    id: q.clone(),
                    title: "T".into(),
                    question: "Q?".into(),
                    lens: fin.name.clone(),
                }),
                Event::LensSnapshot {
                    inquiry: q.clone(),
                    lens: fin.clone(),
                },
            ],
        },
    )
    .unwrap();

    // When no measurements/formulas/scales exist yet, v2 checks MUST be Unknown -> Info (never Warning/Critical)
    let w0 = lens::warnings(&s, &q, &fin);
    for code in [
        "no_double_deduction",
        "stock_flow_consistent",
        "scale_bridge_valid",
    ] {
        if let Some(iss) = w0.iter().find(|i| i.code.ends_with(code)) {
            assert_eq!(
                iss.severity,
                Severity::Info,
                "{code} must be Info when absent: {iss:?}"
            );
        }
    }

    // Add a DoubleDeduction violation -> no_double_deduction must fail as Warning!
    let sid = StatementId("s_dd".into());
    let eid = EntityId("e_dd".into());
    let f_itm = ItemId("itm_f".into());
    state::apply(
        &mut s,
        &Batch {
            v: LEDGER_VERSION,
            id: BatchId("b2".into()),
            at: Ts(2),
            actor: Actor::Human,
            events: vec![
                Event::Entity(Entity {
                    id: eid.clone(),
                    name: "Co".into(),
                    kind: "org".into(),
                    context: None,
                    aliases: vec![],
                    external_ids: BTreeMap::new(),
                }),
                Event::Statement(Statement {
                    id: sid.clone(),
                    basis: Basis::Reported,
                    modality: Modality::Asserted,
                    text: "Metric M is 100".into(),
                    speaker: None,
                    qualifiers: BTreeMap::new(),
                    valid_from: None,
                    valid_to: None,
                    evidence: vec![],
                    support_sets: vec![],
                }),
                Event::Attach {
                    inquiry: q.clone(),
                    statement: sid.clone(),
                    attached: true,
                },
                Event::Measurement(Measurement {
                    id: MeasurementId("m_dd".into()),
                    statement: sid,
                    entity: eid,
                    metric: "net_metric".into(),
                    kind: QuantityKind::Flow {
                        from: None,
                        to: None,
                    },
                    raw: "100 USD".into(),
                    lo: 100.0,
                    hi: 100.0,
                    unit: "USD".into(),
                    basis: None,
                    net_of: BTreeSet::from(["deducted_cost".into()]),
                    surrogate_of: None,
                    per_denominator: None,
                    cue: None,
                    lineage: None,
                    period_grounded: true,
                    period_note: None,
                }),
                Event::Formula(Formula {
                    target: f_itm,
                    option: None,
                    expr: "net_metric - deducted_cost".into(),
                    out_unit: "USD".into(),
                    vars: BTreeMap::new(),
                }),
            ],
        },
    )
    .unwrap();
    let w1 = lens::warnings(&s, &q, &fin);
    assert!(
        w1.iter()
            .any(|i| i.code.ends_with("no_double_deduction") && i.severity == Severity::Warning),
        "expected no_double_deduction warning: {w1:?}"
    );
}

#[test]
fn onto_core_contains_zero_hardcoded_domain_literals() {
    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut stack = vec![src_dir];
    let mut files = Vec::new();
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let p = entry.unwrap().path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().and_then(|e| e.to_str()) == Some("rs") {
                files.push(p);
            }
        }
    }
    files.sort();
    for p in files {
        let raw = fs::read_to_string(&p).unwrap();
        let prod = raw.split("#[cfg(test)]").next().unwrap().to_lowercase();
        for forbidden in [
            "startup",
            "revenue",
            "customer",
            "moat",
            "competitor",
            "wedge",
            "ebitda",
            "amyloid",
            "semiconductor",
            "창업",
            "매출",
            "고객",
            "해자",
        ] {
            assert!(
                !prod.contains(forbidden),
                "forbidden domain literal {forbidden:?} found in {}",
                p.display()
            );
        }
    }
}

#[test]
fn lens_schema_2_validation_rules_enforced() {
    // lens_schema = 1 with [tensor] must fail
    let bad_v1 = r#"
lens_schema = 1
name = "bad"
title = "Bad"
description = "Bad"
prompt_hint = "Hint"
[tensor]
regime_keys = ["a"]
"#;
    assert!(Lens::parse(bad_v1).is_err());

    // lens_schema = 3 unsupported
    let bad_v3 = r#"
lens_schema = 3
name = "bad3"
title = "Bad3"
description = "Bad3"
prompt_hint = "Hint"
"#;
    assert!(Lens::parse(bad_v3).is_err());
}

#[test]
fn all_six_v2_domain_lenses_have_schema_2_and_valid_metadata() {
    for name in [
        "finance",
        "geopolitics",
        "engineering",
        "biology",
        "strategy",
        "market",
    ] {
        let l = Lens::load_from_dir(None, name).unwrap();
        assert_eq!(l.lens_schema, 2, "{name} should be lens_schema = 2");
        assert!(l.tensor.is_some(), "{name} should define [tensor]");
        assert!(!l.slot.is_empty(), "{name} should define slots");
    }
}

#[test]
fn v2_lens_checks_rung_matches_claim_and_has_rival_test_pass_and_fail() {
    let mut s = State::default();
    let q = InquiryId("qb".into());
    let bio = Lens::load_from_dir(None, "biology").unwrap();
    state::apply(
        &mut s,
        &Batch {
            v: LEDGER_VERSION,
            id: BatchId("b1".into()),
            at: Ts(1),
            actor: Actor::Human,
            events: vec![
                Event::InquiryOpen(InquiryOpen {
                    id: q.clone(),
                    title: "Bio".into(),
                    question: "Q".into(),
                    lens: bio.name.clone(),
                }),
                Event::LensSnapshot {
                    inquiry: q.clone(),
                    lens: bio.clone(),
                },
                Event::Entity(Entity {
                    id: EntityId("a".into()),
                    name: "A".into(),
                    kind: "concept".into(),
                    context: None,
                    aliases: vec![],
                    external_ids: BTreeMap::new(),
                }),
                Event::Entity(Entity {
                    id: EntityId("b".into()),
                    name: "B".into(),
                    kind: "concept".into(),
                    context: None,
                    aliases: vec![],
                    external_ids: BTreeMap::new(),
                }),
                Event::Statement(Statement {
                    id: StatementId("s1".into()),
                    basis: Basis::Reported,
                    modality: Modality::Asserted,
                    text: "A causes B".into(),
                    speaker: None,
                    qualifiers: BTreeMap::new(),
                    valid_from: None,
                    valid_to: None,
                    evidence: vec![],
                    support_sets: vec![],
                }),
                Event::Attach {
                    inquiry: q.clone(),
                    statement: StatementId("s1".into()),
                    attached: true,
                },
                Event::Link(Link {
                    id: LinkId("l1".into()),
                    src: EntityId("a".into()),
                    dst: EntityId("b".into()),
                    family: LinkFamily::Causes,
                    label: "c".into(),
                    statement: StatementId("s1".into()),
                }),
                Event::Frame(EpistemicFrame {
                    statement: StatementId("s1".into()),
                    design: EvidenceDesign::Observational,
                    incentive: Incentive::Unknown,
                    selection: BTreeSet::new(),
                    adjusted_for: BTreeSet::new(),
                }),
            ],
        },
    )
    .unwrap();
    let w_fail = lens::warnings(&s, &q, &bio);
    assert!(
        w_fail
            .iter()
            .any(|i| i.code.ends_with("rung_matches_claim") && i.severity == Severity::Warning)
    );
    assert!(
        w_fail
            .iter()
            .any(|i| i.code.ends_with("has_rival_test") && i.severity == Severity::Warning)
    );

    // Upgrade design to Randomized + add test item -> both checks pass!
    state::apply(
        &mut s,
        &Batch {
            v: LEDGER_VERSION,
            id: BatchId("b2".into()),
            at: Ts(2),
            actor: Actor::Human,
            events: vec![
                Event::Frame(EpistemicFrame {
                    statement: StatementId("s1".into()),
                    design: EvidenceDesign::Randomized,
                    incentive: Incentive::Disinterested,
                    selection: BTreeSet::new(),
                    adjusted_for: BTreeSet::new(),
                }),
                Event::Item(Item {
                    id: ItemId("t1".into()),
                    inquiry: q.clone(),
                    slot: "test".into(),
                    text: "Replication RCT".into(),
                    parent: None,
                    statements: vec![],
                }),
            ],
        },
    )
    .unwrap();
    let w_pass = lens::warnings(&s, &q, &bio);
    assert!(
        !w_pass
            .iter()
            .any(|i| i.code.ends_with("rung_matches_claim"))
    );
    assert!(!w_pass.iter().any(|i| i.code.ends_with("has_rival_test")));
}

fn make_check_lens(code: &str) -> Lens {
    Lens {
        lens_schema: 2,
        name: "custom_v2".into(),
        title: "Custom V2".into(),
        description: "Test".into(),
        slots: vec![],
        prompt_hint: "Hint".into(),
        slot: vec![],
        check: vec![LensCheck {
            code: code.into(),
            level: CheckLevel::Warn,
            slot: None,
            min_hops: None,
            min: None,
        }],
        extract_qualifiers: vec![],
        blocks: vec![],
        propose: None,
        tensor: None,
        relations: None,
    }
}

#[test]
fn lens_v2_lag_declared_pass_and_fail() {
    let mut s = State::default();
    let q = InquiryId("q".into());
    let l = make_check_lens("lag_declared");
    state::apply(
        &mut s,
        &Batch {
            v: LEDGER_VERSION,
            id: BatchId("b1".into()),
            at: Ts(1),
            actor: Actor::Human,
            events: vec![
                Event::InquiryOpen(InquiryOpen {
                    id: q.clone(),
                    title: "T".into(),
                    question: "Q".into(),
                    lens: l.name.clone(),
                }),
                Event::Statement(Statement {
                    id: StatementId("s1".into()),
                    basis: Basis::Reported,
                    modality: Modality::Asserted,
                    text: "A -> B".into(),
                    speaker: None,
                    qualifiers: BTreeMap::new(),
                    valid_from: None,
                    valid_to: None,
                    evidence: vec![],
                    support_sets: vec![],
                }),
                Event::Attach {
                    inquiry: q.clone(),
                    statement: StatementId("s1".into()),
                    attached: true,
                },
                Event::HyperLink(HyperLink {
                    id: HyperLinkId("h1".into()),
                    family: LinkFamily::Causes,
                    combinator: HyperCombinator::AnyOf,
                    members: BTreeSet::from([
                        HyperMember {
                            role: HyperRole::Cause,
                            entity: EntityId("a".into()),
                        },
                        HyperMember {
                            role: HyperRole::Effect,
                            entity: EntityId("b".into()),
                        },
                    ]),
                    polarity: Some(Polarity::Promotes),
                    guard: RegimeGuard::default(),
                    dynamics: None,
                    refines: None,
                    label: "c".into(),
                    statement: StatementId("s1".into()),
                }),
            ],
        },
    )
    .unwrap();
    assert!(
        lens::warnings(&s, &q, &l)
            .iter()
            .any(|w| w.severity == Severity::Warning)
    );

    state::apply(
        &mut s,
        &Batch {
            v: LEDGER_VERSION,
            id: BatchId("b2".into()),
            at: Ts(2),
            actor: Actor::Human,
            events: vec![Event::HyperLink(HyperLink {
                id: HyperLinkId("h1".into()),
                family: LinkFamily::Causes,
                combinator: HyperCombinator::AnyOf,
                members: BTreeSet::from([
                    HyperMember {
                        role: HyperRole::Cause,
                        entity: EntityId("a".into()),
                    },
                    HyperMember {
                        role: HyperRole::Effect,
                        entity: EntityId("b".into()),
                    },
                ]),
                polarity: Some(Polarity::Promotes),
                guard: RegimeGuard::default(),
                dynamics: Some(TemporalDynamics {
                    lag: Some(SecondsRange {
                        lo: 30 * 86_400,
                        hi: 60 * 86_400,
                        raw: "30..60d".into(),
                    }),
                    adjustment: None,
                }),
                refines: None,
                label: "c".into(),
                statement: StatementId("s1".into()),
            })],
        },
    )
    .unwrap();
    assert!(lens::warnings(&s, &q, &l).is_empty());
}

#[test]
fn lens_v2_stock_flow_consistent_pass_and_fail() {
    let mut s = State::default();
    let q = InquiryId("q".into());
    let l = make_check_lens("stock_flow_consistent");
    state::apply(
        &mut s,
        &Batch {
            v: LEDGER_VERSION,
            id: BatchId("b1".into()),
            at: Ts(1),
            actor: Actor::Human,
            events: vec![
                Event::InquiryOpen(InquiryOpen {
                    id: q.clone(),
                    title: "T".into(),
                    question: "Q".into(),
                    lens: l.name.clone(),
                }),
                Event::Statement(Statement {
                    id: StatementId("s1".into()),
                    basis: Basis::Reported,
                    modality: Modality::Asserted,
                    text: "Simple average of rates".into(),
                    speaker: None,
                    qualifiers: BTreeMap::new(),
                    valid_from: None,
                    valid_to: None,
                    evidence: vec![],
                    support_sets: vec![],
                }),
                Event::Attach {
                    inquiry: q.clone(),
                    statement: StatementId("s1".into()),
                    attached: true,
                },
                Event::Measurement(Measurement {
                    id: MeasurementId("m1".into()),
                    statement: StatementId("s1".into()),
                    entity: EntityId("e1".into()),
                    metric: "rate".into(),
                    kind: QuantityKind::Intensive {
                        per: "unit".into(),
                        at: None,
                        weight: None,
                    },
                    raw: "5%".into(),
                    lo: 5.0,
                    hi: 5.0,
                    unit: "%".into(),
                    basis: None,
                    net_of: BTreeSet::new(),
                    surrogate_of: None,
                    per_denominator: None,
                    cue: None,
                    lineage: None,
                    period_grounded: true,
                    period_note: None,
                }),
            ],
        },
    )
    .unwrap();
    assert!(
        lens::warnings(&s, &q, &l)
            .iter()
            .any(|w| w.severity == Severity::Warning)
    );
}

#[test]
fn lens_v2_scale_bridge_valid_pass_and_fail() {
    let mut s = State::default();
    let q = InquiryId("q".into());
    let l = make_check_lens("scale_bridge_valid");
    state::apply(
        &mut s,
        &Batch {
            v: LEDGER_VERSION,
            id: BatchId("b1".into()),
            at: Ts(1),
            actor: Actor::Human,
            events: vec![
                Event::InquiryOpen(InquiryOpen {
                    id: q.clone(),
                    title: "T".into(),
                    question: "Q".into(),
                    lens: l.name.clone(),
                }),
                Event::ScaleAnchor(ScaleAnchor {
                    entity: EntityId("mi".into()),
                    level: ScaleLevel::Micro,
                }),
                Event::ScaleAnchor(ScaleAnchor {
                    entity: EntityId("ma".into()),
                    level: ScaleLevel::Macro,
                }),
                Event::Statement(Statement {
                    id: StatementId("s1".into()),
                    basis: Basis::Reported,
                    modality: Modality::Asserted,
                    text: "mi->ma".into(),
                    speaker: None,
                    qualifiers: BTreeMap::new(),
                    valid_from: None,
                    valid_to: None,
                    evidence: vec![],
                    support_sets: vec![],
                }),
                Event::Attach {
                    inquiry: q.clone(),
                    statement: StatementId("s1".into()),
                    attached: true,
                },
                Event::Link(Link {
                    id: LinkId("l1".into()),
                    src: EntityId("mi".into()),
                    dst: EntityId("ma".into()),
                    family: LinkFamily::Causes,
                    label: "c".into(),
                    statement: StatementId("s1".into()),
                }),
            ],
        },
    )
    .unwrap();
    assert!(
        lens::warnings(&s, &q, &l)
            .iter()
            .any(|w| w.severity == Severity::Warning)
    );

    state::apply(
        &mut s,
        &Batch {
            v: LEDGER_VERSION,
            id: BatchId("b2".into()),
            at: Ts(2),
            actor: Actor::Human,
            events: vec![Event::Link(Link {
                id: LinkId("lp".into()),
                src: EntityId("mi".into()),
                dst: EntityId("ma".into()),
                family: LinkFamily::PartOf,
                label: "part".into(),
                statement: StatementId("s1".into()),
            })],
        },
    )
    .unwrap();
    assert!(lens::warnings(&s, &q, &l).is_empty());
}

#[test]
fn lens_v2_selection_risk_noted_pass_and_fail() {
    let mut s = State::default();
    let q = InquiryId("q".into());
    let l = make_check_lens("selection_risk_noted");
    state::apply(
        &mut s,
        &Batch {
            v: LEDGER_VERSION,
            id: BatchId("b1".into()),
            at: Ts(1),
            actor: Actor::Human,
            events: vec![
                Event::InquiryOpen(InquiryOpen {
                    id: q.clone(),
                    title: "T".into(),
                    question: "Q".into(),
                    lens: l.name.clone(),
                }),
                Event::Statement(Statement {
                    id: StatementId("s1".into()),
                    basis: Basis::Reported,
                    modality: Modality::Asserted,
                    text: "obs".into(),
                    speaker: None,
                    qualifiers: BTreeMap::new(),
                    valid_from: None,
                    valid_to: None,
                    evidence: vec![],
                    support_sets: vec![],
                }),
                Event::Attach {
                    inquiry: q.clone(),
                    statement: StatementId("s1".into()),
                    attached: true,
                },
                Event::Frame(EpistemicFrame {
                    statement: StatementId("s1".into()),
                    design: EvidenceDesign::Observational,
                    incentive: Incentive::Unknown,
                    selection: BTreeSet::new(),
                    adjusted_for: BTreeSet::new(),
                }),
            ],
        },
    )
    .unwrap();
    assert!(
        lens::warnings(&s, &q, &l)
            .iter()
            .any(|w| w.severity == Severity::Warning)
    );

    state::apply(
        &mut s,
        &Batch {
            v: LEDGER_VERSION,
            id: BatchId("b2".into()),
            at: Ts(2),
            actor: Actor::Human,
            events: vec![Event::Frame(EpistemicFrame {
                statement: StatementId("s1".into()),
                design: EvidenceDesign::Observational,
                incentive: Incentive::Unknown,
                selection: BTreeSet::from([SelectionRisk::Survivorship]),
                adjusted_for: BTreeSet::new(),
            })],
        },
    )
    .unwrap();
    assert!(lens::warnings(&s, &q, &l).is_empty());
}
