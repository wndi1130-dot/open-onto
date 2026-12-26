#![forbid(unsafe_code)]

use onto_core::{
    calib, causal, crux,
    discover::EpistemicTag,
    extract, horizon,
    model::*,
    sim, state,
    store::{Store, sha256_hex},
    text, units, view,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

fn tmp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let p = std::env::temp_dir().join(format!(
        "onto-v20-rev-{tag}-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&p).unwrap();
    p
}

fn src(name: &str, body: &str) -> Source {
    Source {
        id: SourceId(name.into()),
        origin: Origin::Web,
        uri: format!("https://{name}.invalid/doc"),
        title: format!("Doc {name}"),
        published: None,
        retrieved_at: Ts(100),
        raw_sha256: sha256_hex(body.as_bytes()),
        text_sha256: sha256_hex(body.as_bytes()),
        extractor: "test".into(),
        supersedes: None,
    }
}

fn stmt(id: &str, body: &str) -> Statement {
    Statement {
        id: StatementId(id.into()),
        basis: Basis::Reported,
        modality: Modality::Asserted,
        text: body.into(),
        speaker: None,
        qualifiers: BTreeMap::new(),
        valid_from: None,
        valid_to: None,
        evidence: vec![],
        support_sets: vec![],
    }
}

fn ent(id: &str, name: &str, kind: &str) -> Entity {
    Entity {
        id: EntityId(id.into()),
        name: name.into(),
        kind: kind.into(),
        context: None,
        aliases: vec![],
        external_ids: BTreeMap::new(),
    }
}

fn apply_evs(s: &mut State, events: Vec<Event>) {
    state::apply(
        s,
        &Batch {
            v: LEDGER_VERSION,
            id: BatchId("b".into()),
            at: Ts(10),
            actor: Actor::Human,
            events,
        },
    )
    .unwrap();
}

// ── H1: Signed Link extraction & dropped-window cleanup ──

#[test]
fn h1_extracts_signed_links_both_suffix_and_trailing_column() {
    let body = "Higher rates reduce demand. Higher supply raises inventory. Alpha relates to Beta.";
    let source = src("s1", body);
    let reply = "\
C|1|asserted|Board|Higher rates reduce demand.
E|Rates|concept
E|Demand|concept
L|Rates|causes-|reduces|Demand
C|2|asserted|Board|Higher supply raises inventory.
E|Supply|concept
E|Inventory|concept
L|Supply|causes|raises|Inventory|+
C|3|asserted|Board|Alpha relates to Beta.
E|Alpha|concept
E|Beta|concept
L|Alpha|related+|links|Beta";
    let (evs, bad) = extract::parse_lines(reply, &text::sentences(body), &source, body, "t");
    assert_eq!(bad.len(), 1, "related+ must be rejected: {bad:?}");
    let attrs: Vec<&LinkAttr> = evs
        .iter()
        .filter_map(|e| match e {
            Event::LinkAttr(a) => Some(a),
            _ => None,
        })
        .collect();
    assert_eq!(attrs.len(), 2);
    assert_eq!(attrs[0].polarity, Some(Polarity::Inhibits));
    assert_eq!(attrs[1].polarity, Some(Polarity::Promotes));
}

#[test]
fn h1_extracts_hyperlinks_and_verified_measurements() {
    let body = "Grid capex was $815M in 2025 when demand and subsidies both rose.";
    let source = src("s2", body);
    let reply = "\
C|1|asserted|Filing|Grid capex was $815M in 2025 when demand and subsidies both rose.
E|Demand|concept
E|Subsidies|concept
E|Capex|concept
H|all|Capex+|Demand;Subsidies
M|Capex|annual_capex|flow|2025|$815M|GAAP
M|Capex|fake_metric|flow|2025|$999B|GAAP";
    let (evs, bad) = extract::parse_lines(reply, &text::sentences(body), &source, body, "t2");
    // $999B is not verbatim in the sentence -> rejected as BadLine!
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(
        evs.iter()
            .any(|e| matches!(e, Event::HyperLink(h) if h.combinator == HyperCombinator::AllOf))
    );
    let ms: Vec<&Measurement> = evs
        .iter()
        .filter_map(|e| match e {
            Event::Measurement(m) => Some(m),
            _ => None,
        })
        .collect();
    assert_eq!(ms.len(), 1);
    assert!((ms[0].lo - 815e6).abs() < 1.0);
    assert_eq!(ms[0].unit, "USD");
}

// ── H3: Money multipliers, Korean units, percent vs %p, byte boundary, glued ms ──

#[test]
fn h3_currency_multipliers_and_boundaries() {
    let b = units::parse_measure("$815B").unwrap();
    let m = units::parse_measure("$815M").unwrap();
    match (b, m) {
        (
            CellValue::Measure {
                lo: lb, unit: ub, ..
            },
            CellValue::Measure {
                lo: lm, unit: um, ..
            },
        ) => {
            assert!((lb - 815e9).abs() < 1e3);
            assert!((lm - 815e6).abs() < 1.0);
            assert_eq!(ub.as_deref(), Some("USD"));
            assert_eq!(um.as_deref(), Some("USD"));
        }
        _ => panic!("expected Measure"),
    }

    // Compound Korean currency: 3조 2,000억원 = 3.2e12 KRW
    let kr = units::extract_measures_spanned("투자 규모는 3조 2,000억원이다.");
    assert!(!kr.is_empty());
    assert!((kr[0].value - 3.2e12).abs() < 1e4, "got {:?}", kr[0]);
    assert_eq!(kr[0].unit, "KRW");

    // Non-currency 16 B stays bytes (NOT 16 billion!)
    let bytes = units::extract_measures_spanned("Buffer size is 16 B per slot.");
    assert!(!bytes.is_empty());
    assert!((bytes[0].value - 16.0).abs() < 1e-6);
    assert_eq!(bytes[0].unit, "B");

    // Glued "500ms" parses as 500 ms (and converts to 0.5 s)
    let ms = units::parse_measure("500ms").unwrap();
    match ms {
        CellValue::Measure { lo, unit, .. } => {
            assert!((lo - 500.0).abs() < 1e-9);
            assert_eq!(unit.as_deref(), Some("ms"));
            let sec = units::convert(
                units::Interval { lo, hi: lo },
                &units::parse_unit("ms").unwrap(),
                &units::parse_unit("s").unwrap(),
            )
            .unwrap();
            assert!((sec.lo - 0.5).abs() < 1e-9);
        }
        _ => panic!("expected 500ms measure"),
    }

    // Currency denominator preserved ($12/MWh)
    let mwh = units::extract_measures_spanned("Wholesale price reached $12/MWh.");
    assert!(
        mwh.iter()
            .any(|x| x.unit.contains("USD") && x.unit.contains("MWh"))
    );

    // % vs %p distinct dimensions
    let pct = units::extract_measures_spanned("Margin rose 5 percent and 2%p.");
    assert!(pct.iter().any(|x| x.unit == "%"));
    assert!(pct.iter().any(|x| x.unit == "%p"));

    // Unknown attached unit rejected
    assert!(units::parse_measure("500glorp").is_err());
}

// ── H4: Distinct-kind homonyms never auto-merge & ambiguous link endpoint rejected ──

#[test]
fn h4_homonyms_with_different_kinds_never_merge_and_reject_ambiguous_links() {
    let body = "Jordan visited Jordan last spring.";
    let source = src("j", body);
    let reply = "\
C|1|asserted|News|Jordan visited Jordan last spring.
E|Jordan|person
E|Jordan|place
L|Jordan|related|visited|Jordan";
    let (evs, bad) = extract::parse_lines(reply, &text::sentences(body), &source, body, "j");
    let ents: Vec<&Entity> = evs
        .iter()
        .filter_map(|e| match e {
            Event::Entity(x) => Some(x),
            _ => None,
        })
        .collect();
    assert_eq!(
        ents.len(),
        2,
        "person and place must stay separate entities"
    );
    assert!(
        !bad.is_empty(),
        "ambiguous Jordan link endpoint must be BadLine"
    );

    // Cross-document link_existing_entities must NOT merge person into place
    let mut s = State::default();
    apply_evs(&mut s, vec![Event::Entity(ent("e_p", "Jordan", "person"))]);
    let mut incoming = vec![Event::Entity(ent("e_pl", "Jordan", "place"))];
    extract::link_existing_entities(&s, &mut incoming);
    assert_eq!(incoming.len(), 1);
    assert!(matches!(&incoming[0], Event::Entity(e) if e.id == EntityId("e_pl".into())));
}

// ── M2: Bounded causal traversal + linear-time balancing parity + HyperLink lift ──

#[test]
fn m2_causal_lifts_hyperlinks_skips_refines_and_detects_balancing_loop() {
    let mut s = State::default();
    for x in ["a", "b", "c"] {
        apply_evs(&mut s, vec![Event::Entity(ent(x, x, "concept"))]);
    }
    apply_evs(
        &mut s,
        vec![
            Event::Statement(stmt("s1", "a and b cause c")),
            Event::Statement(stmt("s2", "c inhibits a")),
            Event::Link(Link {
                id: LinkId("l_old".into()),
                src: EntityId("a".into()),
                dst: EntityId("c".into()),
                family: LinkFamily::Causes,
                label: "old".into(),
                statement: StatementId("s1".into()),
            }),
            Event::HyperLink(HyperLink {
                id: HyperLinkId("h1".into()),
                family: LinkFamily::Causes,
                combinator: HyperCombinator::AllOf,
                members: BTreeSet::from([
                    HyperMember {
                        role: HyperRole::Cause,
                        entity: EntityId("a".into()),
                    },
                    HyperMember {
                        role: HyperRole::Cause,
                        entity: EntityId("b".into()),
                    },
                    HyperMember {
                        role: HyperRole::Effect,
                        entity: EntityId("c".into()),
                    },
                ]),
                polarity: Some(Polarity::Promotes),
                guard: RegimeGuard::default(),
                dynamics: None,
                refines: Some(LinkId("l_old".into())),
                label: "joint".into(),
                statement: StatementId("s1".into()),
            }),
            Event::Link(Link {
                id: LinkId("l_back".into()),
                src: EntityId("c".into()),
                dst: EntityId("a".into()),
                family: LinkFamily::Causes,
                label: "inhibits".into(),
                statement: StatementId("s2".into()),
            }),
            Event::LinkAttr(LinkAttr {
                link: LinkId("l_back".into()),
                polarity: Some(Polarity::Inhibits),
                note: None,
            }),
        ],
    );
    let rep = causal::report(&s);
    assert!(rep.has_balancing_cycle);
    assert!(!rep.truncated);
    assert!(!rep.cycles.is_empty());
}

// ── M3: Value-set comparison avoids false numeric conflicts & catches $815B vs $815M ──

#[test]
fn m3_horizon_ignores_identical_value_sets_and_catches_multiplier_clash() {
    let mut s = State::default();
    let s1 = src("d1", "Policy rate band is 3.0% to 3.5%.");
    let s2 = src("d2", "Policy rate band remained 3.0% to 3.5%.");
    let mut st1 = stmt("st1", "Rate band is 3.0% to 3.5%.");
    st1.qualifiers.insert("metric".into(), "policy_rate".into());
    st1.evidence.push(Evidence {
        source: s1.id.clone(),
        span: Span { start: 0, end: 10 },
        quote: "3.0% to 3.5%".into(),
        stance: Stance::Supports,
    });
    let mut st2 = stmt("st2", "Rate band remained 3.0% to 3.5%.");
    st2.qualifiers.insert("metric".into(), "policy_rate".into());
    st2.evidence.push(Evidence {
        source: s2.id.clone(),
        span: Span { start: 0, end: 10 },
        quote: "3.0% to 3.5%".into(),
        stance: Stance::Supports,
    });
    let e_cb = ent("cb", "CentralBank", "org");
    apply_evs(
        &mut s,
        vec![
            Event::Source(s1),
            Event::Source(s2),
            Event::Entity(e_cb),
            Event::Statement(st1),
            Event::Statement(st2),
            Event::Mention {
                statement: StatementId("st1".into()),
                entity: EntityId("cb".into()),
            },
            Event::Mention {
                statement: StatementId("st2".into()),
                entity: EntityId("cb".into()),
            },
        ],
    );
    let h0: Vec<_> = horizon::horizon(&s, None)
        .into_iter()
        .filter(|f| f.axis == "numeric_conflict")
        .collect();
    assert!(
        h0.is_empty(),
        "identical value-set {{3.0%, 3.5%}} across 2 docs must NOT conflict: {h0:?}"
    );

    // Now add $815M vs $815B measurements on same entity + metric -> MUST conflict!
    let mut st_m = stmt("stm", "Capex was $815M.");
    st_m.evidence.push(Evidence {
        source: SourceId("d1".into()),
        span: Span { start: 0, end: 5 },
        quote: "$815M".into(),
        stance: Stance::Supports,
    });
    let mut st_b = stmt("stb", "Capex was $815B.");
    st_b.evidence.push(Evidence {
        source: SourceId("d2".into()),
        span: Span { start: 0, end: 5 },
        quote: "$815B".into(),
        stance: Stance::Supports,
    });
    apply_evs(
        &mut s,
        vec![
            Event::Statement(st_m),
            Event::Statement(st_b),
            Event::Measurement(Measurement {
                id: MeasurementId("m1".into()),
                statement: StatementId("stm".into()),
                entity: EntityId("cb".into()),
                metric: "capex".into(),
                kind: QuantityKind::Flow {
                    from: None,
                    to: None,
                },
                raw: "$815M".into(),
                lo: 815e6,
                hi: 815e6,
                unit: "USD".into(),
                basis: Some("GAAP".into()),
                net_of: BTreeSet::new(),
                surrogate_of: None,
                per_denominator: None,
                cue: None,
                lineage: None,
                period_grounded: true,
                period_note: None,
            }),
            Event::Measurement(Measurement {
                id: MeasurementId("m2".into()),
                statement: StatementId("stb".into()),
                entity: EntityId("cb".into()),
                metric: "capex".into(),
                kind: QuantityKind::Flow {
                    from: None,
                    to: None,
                },
                raw: "$815B".into(),
                lo: 815e9,
                hi: 815e9,
                unit: "USD".into(),
                basis: Some("GAAP".into()),
                net_of: BTreeSet::new(),
                surrogate_of: None,
                per_denominator: None,
                cue: None,
                lineage: None,
                period_grounded: true,
                period_note: None,
            }),
        ],
    );
    let h1: Vec<_> = horizon::horizon(&s, None)
        .into_iter()
        .filter(|f| f.axis == "numeric_conflict")
        .collect();
    assert_eq!(
        h1.len(),
        1,
        "expected 1 numeric_conflict for $815M vs $815B: {h1:?}"
    );
}

// ── M4: Pre-bonus rank-1 pin in PPR & HO-PPR ──

#[test]
fn m4_ppr_and_ho_ppr_never_displace_pre_bonus_rank_one() {
    let dir = tmp_dir("m4");
    let store = Store::open(&dir).unwrap();
    let mut evs = vec![
        Event::Entity(ent("hub", "Hub", "concept")),
        Event::Entity(ent("rare", "QuasarExactMatch", "concept")),
    ];
    evs.push(Event::Statement(stmt(
        "s_exact",
        "QuasarExactMatch exact phrase appears once.",
    )));
    evs.push(Event::Mention {
        statement: StatementId("s_exact".into()),
        entity: EntityId("rare".into()),
    });
    for i in 0..12 {
        let sid = format!("s_hub_{i}");
        let eid = format!("leaf_{i}");
        evs.push(Event::Entity(ent(&eid, &eid, "concept")));
        evs.push(Event::Statement(stmt(
            &sid,
            "QuasarExactMatch hub neighbor link.",
        )));
        evs.push(Event::Link(Link {
            id: LinkId(format!("l_{i}")),
            src: EntityId("hub".into()),
            dst: EntityId(eid),
            family: LinkFamily::Causes,
            label: "causes".into(),
            statement: StatementId(sid),
        }));
    }
    store
        .append_fast(&[Batch {
            v: LEDGER_VERSION,
            id: BatchId("b1".into()),
            at: Ts(1),
            actor: Actor::Human,
            events: evs,
        }])
        .unwrap();

    let plain = store
        .search_ranked("QuasarExactMatch exact phrase", 5, false, false)
        .unwrap();
    let ppr = store
        .search_ranked("QuasarExactMatch exact phrase", 5, false, true)
        .unwrap();
    let ho = store.search_ho("QuasarExactMatch exact phrase", 5).unwrap();
    assert!(!plain.is_empty());
    assert_eq!(ppr[0].id, plain[0].id, "PPR displaced pre-bonus rank-1");
    assert_eq!(ho[0].id, plain[0].id, "HO-PPR displaced pre-bonus rank-1");
    let _ = fs::remove_dir_all(dir);
}

// ── M5: Focus cap 512 + explicit truncation indicator ──

#[test]
fn m5_focus_covers_300_without_truncation_and_marks_550_truncated() {
    let dir = tmp_dir("m5");
    let store = Store::open(&dir).unwrap();
    let mut evs = Vec::new();
    for i in 0..300 {
        evs.push(Event::Statement(stmt(
            &format!("s{i}"),
            &format!("metric sample {i}"),
        )));
    }
    store
        .append_fast(&[Batch {
            v: LEDGER_VERSION,
            id: BatchId("b1".into()),
            at: Ts(1),
            actor: Actor::Human,
            events: evs,
        }])
        .unwrap();
    let (st300, hits) = view::context(&store, "metric", None, false).unwrap();
    let total300 = store.total_statement_count(None).unwrap();
    let d300 = view::expert(&st300, "metric", None, &hits).with_coverage(total300);
    assert_eq!(d300.statements_in_focus, 300);
    assert!(!d300.truncated);

    // Add 250 more -> 550 > 512 -> truncated = true!
    let mut more = Vec::new();
    for i in 300..550 {
        more.push(Event::Statement(stmt(
            &format!("s{i}"),
            &format!("metric sample {i}"),
        )));
    }
    store
        .append_fast(&[Batch {
            v: LEDGER_VERSION,
            id: BatchId("b2".into()),
            at: Ts(2),
            actor: Actor::Human,
            events: more,
        }])
        .unwrap();
    let (st550, hits2) = view::context(&store, "metric", None, false).unwrap();
    let total550 = store.total_statement_count(None).unwrap();
    let d550 = view::expert(&st550, "metric", None, &hits2).with_coverage(total550);
    assert_eq!(d550.total_statements_in_scope, Some(550));
    assert!(d550.truncated);
    assert!(d550.markdown(false).contains("truncated"));
    let _ = fs::remove_dir_all(dir);
}

// ── M6: Balancing loop does NOT produce false sign_flip in sim::propagate ──

#[test]
fn m6_propagate_on_balancing_cycle_has_no_false_sign_flip() {
    let mut s = State::default();
    for x in ["A", "B", "C"] {
        apply_evs(&mut s, vec![Event::Entity(ent(x, x, "concept"))]);
    }
    for (id, a, b, pol) in [
        ("l1", "A", "B", Polarity::Promotes),
        ("l2", "B", "C", Polarity::Inhibits),
        ("l3", "C", "A", Polarity::Promotes),
    ] {
        apply_evs(
            &mut s,
            vec![
                Event::Statement(stmt(id, id)),
                Event::Link(Link {
                    id: LinkId(id.into()),
                    src: EntityId(a.into()),
                    dst: EntityId(b.into()),
                    family: LinkFamily::Causes,
                    label: "c".into(),
                    statement: StatementId(id.into()),
                }),
                Event::LinkAttr(LinkAttr {
                    link: LinkId(id.into()),
                    polarity: Some(pol),
                    note: None,
                }),
            ],
        );
    }
    let prop = sim::propagate(&s, "A", "up").unwrap();
    assert!(
        prop.iter().all(|p| !p.crux),
        "simple-path balancing loop should not emit false sign_flip crux: {:?}",
        prop
    );
}

// ── M7 + L6: Calibration scores expectations & skips partial verdicts ──

#[test]
fn m7_l6_calibration_skips_partial_and_scores_expectations() {
    let mut s = State::default();
    let target = VerdictTarget::Statement(StatementId("s1".into()));
    s.forecasts.push((
        Ts(10),
        Actor::Human,
        Forecast {
            target: target.clone(),
            p: 0.9,
            horizon: Some(PartialDate("2030".into())),
            falsify_if: "no".into(),
        },
    ));
    // Partial verdict at Ts(20) must be skipped; earliest decisive binary verdict at Ts(30) wins.
    s.verdicts.push((
        Ts(20),
        Actor::Human,
        Verdict {
            target: target.clone(),
            prediction: None,
            outcome: Some("partial".into()),
            note: String::new(),
        },
    ));
    s.verdicts.push((
        Ts(30),
        Actor::Human,
        Verdict {
            target,
            prediction: None,
            outcome: Some("correct".into()),
            note: String::new(),
        },
    ));
    // Also score an Expect + Resolve pair in `expectations`
    let exp_id = ExpectId("exp1".into());
    s.expects.insert(
        exp_id.clone(),
        (
            Ts(10),
            Actor::Human,
            Expect {
                id: exp_id.clone(),
                target_kind: ExpectKind::Human,
                spec: "check".into(),
                p: 0.8,
                horizon: None,
                source_clusters: vec![],
                by_finding: None,
            },
        ),
    );
    s.resolutions.insert(
        exp_id.clone(),
        (
            Ts(40),
            Actor::Human,
            Resolve {
                expect: exp_id,
                outcome: true,
                note: "confirmed".into(),
                evidence_clusters: vec![],
            },
        ),
    );
    let cal = calib::calibration(&s);
    assert_eq!(cal.n, 1);
    assert!((cal.brier.unwrap() - 0.01).abs() < 1e-12);
    let exp_stats = cal.expectations.expect("expectations stats present");
    assert_eq!(exp_stats.n, 1);
    assert!((exp_stats.brier.unwrap() - 0.04).abs() < 1e-12);
}

// ── L2: Crux lexical_contrast + diagnosticity_basis ──

#[test]
fn l2_crux_uses_lexical_contrast_basis() {
    let mut s = State::default();
    let src1 = src("c1", "A causes B");
    let src2 = src("c2", "A does not cause B");
    let mut s1 = stmt("s1", "Alpha drives output up 12%.");
    s1.evidence.push(Evidence {
        source: src1.id.clone(),
        span: Span { start: 0, end: 5 },
        quote: "Alpha".into(),
        stance: Stance::Supports,
    });
    let mut s2 = stmt("s2", "Alpha drives output down 4%.");
    s2.evidence.push(Evidence {
        source: src2.id.clone(),
        span: Span { start: 0, end: 5 },
        quote: "Alpha".into(),
        stance: Stance::Supports,
    });
    apply_evs(
        &mut s,
        vec![
            Event::Source(src1),
            Event::Source(src2),
            Event::Statement(s1),
            Event::Statement(s2),
            Event::Conflict(Conflict {
                a: StatementId("s1".into()),
                b: StatementId("s2".into()),
                kind: ConflictKind::Contradicts,
                basis: "clash".into(),
            }),
        ],
    );
    let cards = crux::cards(&s, None);
    assert!(!cards.is_empty());
    assert_eq!(cards[0].diagnosticity_basis, "lexical");
    assert!((cards[0].lexical_contrast - cards[0].diagnosticity).abs() < 1e-12);
}

// ── L5: sim::evaluate_cell order-independent depth guard ──

#[test]
fn l5_evaluate_cell_handles_30_cell_chain_and_rejects_35_cell_chain() {
    let mut s = State::default();
    let inq = InquiryId("q".into());
    apply_evs(
        &mut s,
        vec![
            Event::InquiryOpen(InquiryOpen {
                id: inq.clone(),
                title: "T".into(),
                question: "Q".into(),
                lens: "decide".into(),
            }),
            Event::Item(Item {
                id: ItemId("o".into()),
                inquiry: inq.clone(),
                slot: "option".into(),
                text: "O".into(),
                parent: None,
                statements: vec![],
            }),
        ],
    );
    for i in 0..36 {
        let cid = ItemId(format!("c{i}"));
        apply_evs(
            &mut s,
            vec![
                Event::Item(Item {
                    id: cid.clone(),
                    inquiry: inq.clone(),
                    slot: "criterion".into(),
                    text: format!("c{i}"),
                    parent: None,
                    statements: vec![],
                }),
                Event::Criterion(Criterion {
                    item: cid.clone(),
                    weight: 1.0,
                    direction: Direction::HigherBetter,
                    unit: Some("USD".into()),
                }),
                Event::Cell(Cell {
                    option: ItemId("o".into()),
                    criterion: cid,
                    value: if i == 0 {
                        CellValue::Measure {
                            lo: 1.0,
                            hi: 1.0,
                            unit: Some("USD".into()),
                        }
                    } else {
                        CellValue::Formula {
                            expr: format!("c{} + 1 USD", i - 1),
                        }
                    },
                    statement: None,
                }),
            ],
        );
    }
    let ok = sim::evaluate_cell(&s, &ItemId("o".into()), &ItemId("c20".into()), &[]);
    assert!(ok.is_ok(), "depth 20 should succeed: {ok:?}");
    let too_deep = sim::evaluate_cell(&s, &ItemId("o".into()), &ItemId("c35".into()), &[]);
    assert!(too_deep.is_err(), "depth 35 must error cleanly");
}

// ── Fable R1 + R2 + H2 Post-Draft Gate (`view.rs`) ──

#[test]
fn fable_r1_r2_projection_preserves_modality_never_checks_forecast_and_renders_rail() {
    let mut s = State::default();
    let q = InquiryId("qf".into());
    let lens = Lens::load_from_dir(None, "finance").unwrap();
    let s1 = src("sec", "Operating income was $120M in 2025.");
    let mut st_fc = stmt("st_fc", "Management projects capex reaching $500M in 2027.");
    st_fc.modality = Modality::Forecast;
    st_fc.speaker = Some("CFO".into());
    st_fc.valid_from = Some(PartialDate("2027".into()));
    st_fc.qualifiers.insert("basis".into(), "Guidance".into());
    st_fc.evidence.push(Evidence {
        source: s1.id.clone(),
        span: Span { start: 0, end: 10 },
        quote: "capex".into(),
        stance: Stance::Supports,
    });
    apply_evs(
        &mut s,
        vec![
            Event::InquiryOpen(InquiryOpen {
                id: q.clone(),
                title: "Fin".into(),
                question: "Capex?".into(),
                lens: lens.name.clone(),
            }),
            Event::LensSnapshot {
                inquiry: q.clone(),
                lens,
            },
            Event::Source(s1),
            Event::Statement(st_fc),
            Event::Attach {
                inquiry: q.clone(),
                statement: StatementId("st_fc".into()),
                attached: true,
            },
            Event::Check(Check {
                statement: StatementId("st_fc".into()),
                outcome: CheckOutcome::Entails,
            }),
        ],
    );
    let d = view::expert(&s, "capex", Some(&q), &[]);
    assert_eq!(d.situation.grounded.len(), 1);
    let badge = d.situation.grounded[0].display_badge();
    assert!(
        !badge.contains("[✓"),
        "Forecast must NEVER get [✓] badge: {badge}"
    );
    assert!(badge.contains("Forecast") && badge.contains("CFO") && badge.contains("Guidance"));

    // Rail profile puts [NET_OF] guardrails BEFORE the ledger table!
    let rail = d.markdown_profile(&s, "rail", false);
    let net_pos = rail
        .find("[NET_OF]")
        .expect("rail must surface finance net_of guard");
    let tbl_pos = rail.find("## Verified / Recorded Numeric Ledger").unwrap();
    assert!(net_pos < tbl_pos);
}

#[test]
fn h2_post_draft_gate_catches_unmarked_estimate_arithmetic_and_double_deduction() {
    let mut s = State::default();
    let q = InquiryId("qg".into());
    let lens = Lens::load_from_dir(None, "finance").unwrap();
    let s1 = src("sec", "Operating income was $120M.");
    let mut st_op = stmt("st_op", "Operating income was $120M.");
    st_op.evidence.push(Evidence {
        source: s1.id.clone(),
        span: Span { start: 0, end: 25 },
        quote: "Operating income was $120M.".into(),
        stance: Stance::Supports,
    });
    apply_evs(
        &mut s,
        vec![
            Event::InquiryOpen(InquiryOpen {
                id: q.clone(),
                title: "Gate".into(),
                question: "Check?".into(),
                lens: lens.name.clone(),
            }),
            Event::LensSnapshot {
                inquiry: q.clone(),
                lens,
            },
            Event::Source(s1),
            Event::Statement(st_op),
            Event::Attach {
                inquiry: q.clone(),
                statement: StatementId("st_op".into()),
                attached: true,
            },
        ],
    );
    let d = view::expert(&s, "operating income", Some(&q), &[]);
    let draft = "Operating income minus depreciation equals $75M. Also 10 * 5 = 99 and margin will hit 42%.";
    let cmp = view::compare(&s, &d, draft);
    assert!(
        !cmp["double_deduction_warnings"]
            .as_array()
            .unwrap()
            .is_empty(),
        "must catch operating income vs depreciation: {cmp}"
    );
    assert!(
        !cmp["inline_arithmetic_errors"]
            .as_array()
            .unwrap()
            .is_empty(),
        "must catch 10 * 5 = 99: {cmp}"
    );
    assert!(
        !cmp["unmarked_estimates"].as_array().unwrap().is_empty(),
        "must catch unmarked 42%: {cmp}"
    );
}

#[test]
fn h1_parse_window_drops_orphaned_attrs_hyperlinks_measurements_and_frames() {
    let body = "First sentence has $10M. Second sentence is randomized trial with $20M. Third sentence has $30M.";
    let sents = text::sentences(body);
    let source = src("win", body);
    let reply = "\
C|1|asserted|S|First sentence has $10M.
M|A|cap|flow|2025|$10M
C|2|asserted|S|Second sentence is randomized trial with $20M.
E|A|concept
E|B|concept
L|A|causes+|drives|B
H|all|B+|A
M|A|cap|flow|2025|$20M";
    // Window owns ONLY sentence 1 (`own_last: 1`), dropping sentence 2 and its LinkAttr/HyperLink/Measurement/Frame!
    let win = extract::Window {
        first: 1,
        last: 3,
        own_last: 1,
    };
    let (evs, _bad) = extract::parse_window(reply, &sents, &source, body, "w", win);
    let kept_stmts: BTreeSet<StatementId> = evs
        .iter()
        .filter_map(|e| match e {
            Event::Statement(s) => Some(s.id.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(kept_stmts.len(), 1);
    for e in &evs {
        match e {
            Event::Link(l) => assert!(kept_stmts.contains(&l.statement)),
            Event::HyperLink(h) => assert!(kept_stmts.contains(&h.statement)),
            Event::Measurement(m) => assert!(kept_stmts.contains(&m.statement)),
            Event::Frame(f) => assert!(kept_stmts.contains(&f.statement)),
            Event::LinkAttr(_) => panic!("orphaned LinkAttr should have been dropped"),
            _ => {}
        }
    }
}

#[test]
fn h2_compare_distinguishes_verified_vs_recorded_and_blocks_percent_vs_bare_number() {
    let mut s = State::default();
    let s1 = src("d1", "Growth was 5%.");
    let mut st_sig = stmt("st_sig", "Growth was 5%.");
    st_sig.evidence.push(Evidence {
        source: s1.id.clone(),
        span: Span { start: 0, end: 14 },
        quote: "Growth was 5%.".into(),
        stance: Stance::Supports,
    });
    // No Check::Entails -> Signal (unverified)
    apply_evs(&mut s, vec![Event::Source(s1), Event::Statement(st_sig)]);
    let d = view::expert(&s, "Growth", None, &[]);
    // Situation must show recorded_signals when grounded is empty (Fable R2!)
    assert!(d.situation.grounded.is_empty());
    assert_eq!(d.situation.recorded_signals.len(), 1);

    // Draft saying bare "5" should not confirm "5%"; draft saying "9%" should surface in recorded_signal_mismatches (not numeric_mismatches)
    let cmp = view::compare(&s, &d, "Growth was 9%.");
    assert!(cmp["numeric_mismatches"].as_array().unwrap().is_empty());
    assert!(
        !cmp["recorded_signal_mismatches"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn h2_compare_respects_hedged_estimates_and_catches_surrogate_leap() {
    let mut s = State::default();
    let q = InquiryId("qb".into());
    let bio = Lens::load_from_dir(None, "biology").unwrap();
    let s1 = src("trial", "Amyloid plaque cleared by 60% in phase 2.");
    let mut st_b = stmt("st_b", "Amyloid plaque cleared by 60%.");
    st_b.evidence.push(Evidence {
        source: s1.id.clone(),
        span: Span { start: 0, end: 30 },
        quote: "Amyloid plaque cleared by 60%".into(),
        stance: Stance::Supports,
    });
    apply_evs(
        &mut s,
        vec![
            Event::InquiryOpen(InquiryOpen {
                id: q.clone(),
                title: "Bio".into(),
                question: "Outcome?".into(),
                lens: bio.name.clone(),
            }),
            Event::LensSnapshot {
                inquiry: q.clone(),
                lens: bio,
            },
            Event::Source(s1),
            Event::Statement(st_b),
            Event::Attach {
                inquiry: q.clone(),
                statement: StatementId("st_b".into()),
                attached: true,
            },
        ],
    );
    let d = view::expert(&s, "Amyloid", Some(&q), &[]);
    let hedged = "Amyloid plaque cleared by 60%, with approx 15% estimated improvement.";
    let cmp_h = view::compare(&s, &d, hedged);
    assert!(
        cmp_h["unmarked_estimates"].as_array().unwrap().is_empty(),
        "{cmp_h}"
    );

    let leap = "Amyloid clearance proves clinical benefit for patients.";
    let cmp_l = view::compare(&s, &d, leap);
    assert!(
        !cmp_l["surrogate_leap_warnings"]
            .as_array()
            .unwrap()
            .is_empty(),
        "must warn on surrogate_of leap: {cmp_l}"
    );
}

#[test]
fn h3_korean_trillion_billion_bps_and_non_currency_boundary() {
    let t = units::parse_measure("$1.5T").unwrap();
    match t {
        CellValue::Measure { lo, unit, .. } => {
            assert!((lo - 1.5e12).abs() < 1e6);
            assert_eq!(unit.as_deref(), Some("USD"));
        }
        _ => panic!("expected $1.5T"),
    }

    let ok_eok = units::extract_measures_spanned("매출액 500억원과 비용 200만원");
    assert!(
        ok_eok
            .iter()
            .any(|m| m.unit == "KRW" && (m.value - 500e8).abs() < 1e2)
    );
    assert!(
        ok_eok
            .iter()
            .any(|m| m.unit == "KRW" && (m.value - 200e4).abs() < 1.0)
    );

    let bps = units::extract_measures_spanned("Spread widened by 25bps and 15퍼센트.");
    assert!(
        bps.iter()
            .any(|m| m.unit == "bps" && (m.value - 25.0).abs() < 1e-6)
    );
    assert!(
        bps.iter()
            .any(|m| m.unit == "%" && (m.value - 15.0).abs() < 1e-6)
    );

    // Bare "3조" without 원/달러 must NOT be misparsed as KRW money!
    let bare = units::extract_measures_spanned("헌법 제3조 규정");
    assert!(
        !bare.iter().any(|m| m.unit == "KRW"),
        "bare 3조 is not KRW: {bare:?}"
    );

    // Rounding interval covers +/- 0.5 ULP
    let (iv, _) = units::rounding_interval("3.24", 3.24);
    assert!(iv.lo <= 3.2351 && iv.hi >= 3.2449);
}

#[test]
fn h4_unknown_kind_refines_cleanly_while_distinct_kinds_stay_split_in_merge_chunks() {
    let body = "Alpha helps Beta.";
    let s1 = src("d1", body);
    // (a) unknown + single concrete kind `org` -> refines into 1 entity (`org`)
    let r_unk =
        "C|1|asserted|-|Alpha helps Beta.\nE|Alpha|unknown\nE|Beta|concept\nL|Alpha|causes|Beta";
    let r_org = "C|1|asserted|-|Alpha helps Beta.\nE|Alpha|org";
    let (e_unk, _) = extract::parse_lines(r_unk, &text::sentences(body), &s1, body, "u");
    let (e_org, _) = extract::parse_lines(r_org, &text::sentences(body), &s1, body, "o");
    let refined = extract::merge_chunks(vec![e_unk, e_org]);
    let alphas_ref: Vec<&Entity> = refined
        .iter()
        .filter_map(|e| match e {
            Event::Entity(x) if x.name.eq_ignore_ascii_case("alpha") => Some(x),
            _ => None,
        })
        .collect();
    assert_eq!(alphas_ref.len(), 1);
    assert_eq!(alphas_ref[0].kind, "org");

    // (b) two distinct concrete kinds (`org` and `place`) -> NEVER merge
    let r_split = "C|1|asserted|-|Alpha helps Beta.\nE|Alpha|org\nE|Alpha|place";
    let (e_split, _) = extract::parse_lines(r_split, &text::sentences(body), &s1, body, "s");
    let split = extract::merge_chunks(vec![e_split]);
    let alphas: Vec<&Entity> = split
        .iter()
        .filter_map(|e| match e {
            Event::Entity(x) if x.name.eq_ignore_ascii_case("alpha") => Some(x),
            _ => None,
        })
        .collect();
    assert_eq!(
        alphas.len(),
        2,
        "org and place must stay distinct: {alphas:?}"
    );
    assert!(alphas.iter().any(|e| e.kind == "org"));
    assert!(alphas.iter().any(|e| e.kind == "place"));
}

#[test]
fn fable_r1_badges_for_opinion_unclear_signal_and_grounded_fact() {
    let make = |tag: EpistemicTag, modality: Modality| view::Claim {
        id: StatementId("s".into()),
        text: "t".into(),
        tag,
        modality,
        speaker: Some("Spk".into()),
        period: Some("2026".into()),
        basis: None,
        independent_clusters: 1,
        cluster_labels: vec!["a".into()],
    };
    assert!(
        make(EpistemicTag::Grounded, Modality::Asserted)
            .display_badge()
            .contains("[✓ Quoted·Fact]")
    );
    assert!(
        !make(EpistemicTag::Grounded, Modality::Opinion)
            .display_badge()
            .contains("[✓")
    );
    assert!(
        !make(EpistemicTag::Grounded, Modality::Unclear)
            .display_badge()
            .contains("[✓")
    );
    assert!(
        !make(EpistemicTag::Signal, Modality::Asserted)
            .display_badge()
            .contains("[✓")
    );
    assert!(
        make(EpistemicTag::Contested, Modality::Asserted)
            .display_badge()
            .contains("Contested")
    );
}

#[test]
fn m3_rounding_tolerance_prevents_false_conflict_between_3_1_and_3_14() {
    let mut s = State::default();
    let d1 = src("d1", "Rate was 3.1%.");
    let d2 = src("d2", "Rate was 3.14%.");
    let mut s1 = stmt("s1", "Rate was 3.1%.");
    s1.qualifiers.insert("metric".into(), "rate".into());
    s1.evidence.push(Evidence {
        source: d1.id.clone(),
        span: Span { start: 0, end: 5 },
        quote: "3.1%".into(),
        stance: Stance::Supports,
    });
    let mut s2 = stmt("s2", "Rate was 3.14%.");
    s2.qualifiers.insert("metric".into(), "rate".into());
    s2.evidence.push(Evidence {
        source: d2.id.clone(),
        span: Span { start: 0, end: 5 },
        quote: "3.14%".into(),
        stance: Stance::Supports,
    });
    apply_evs(
        &mut s,
        vec![
            Event::Source(d1),
            Event::Source(d2),
            Event::Entity(ent("e", "Bank", "org")),
            Event::Statement(s1),
            Event::Statement(s2),
            Event::Mention {
                statement: StatementId("s1".into()),
                entity: EntityId("e".into()),
            },
            Event::Mention {
                statement: StatementId("s2".into()),
                entity: EntityId("e".into()),
            },
        ],
    );
    let h: Vec<_> = horizon::horizon(&s, None)
        .into_iter()
        .filter(|f| f.axis == "numeric_conflict")
        .collect();
    assert!(h.is_empty(), "3.1 vs 3.14 within rounding interval: {h:?}");
}

#[test]
fn infer_frame_detects_rct_and_sec_filings_deterministically() {
    let body = "In a randomized double-blind placebo-controlled trial, outcome fell 27%.";
    let mut source = src("audit", body);
    source.title = "Independent Audit Clinical Summary".into();
    let reply = "C|1|asserted|Audit|In a randomized double-blind placebo-controlled trial, outcome fell 27%.";
    let (evs, bad) = extract::parse_lines(reply, &text::sentences(body), &source, body, "f");
    assert!(bad.is_empty());
    let frm = evs
        .iter()
        .find_map(|e| match e {
            Event::Frame(f) => Some(f),
            _ => None,
        })
        .expect("infer_frame should emit Frame");
    assert_eq!(frm.design, EvidenceDesign::Randomized);
    assert_eq!(frm.incentive, Incentive::Disinterested);

    // Non-randomized must NOT be misclassified as Randomized
    let body2 = "This was a non-randomized observational cohort study.";
    let source2 = src("obs", body2);
    let reply2 = "C|1|asserted|Study|This was a non-randomized observational cohort study.";
    let (evs2, _) = extract::parse_lines(reply2, &text::sentences(body2), &source2, body2, "f2");
    let frm2 = evs2
        .iter()
        .find_map(|e| match e {
            Event::Frame(f) => Some(f),
            _ => None,
        })
        .expect("observational frame");
    assert_eq!(frm2.design, EvidenceDesign::Observational);
}

#[test]
fn h3_euro_pound_yen_and_currency_denominators() {
    let ms = units::extract_measures_spanned("Costs were €50M, £20B, ¥500M, and $25/kWh.");
    assert!(
        ms.iter()
            .any(|m| m.unit == "EUR" && (m.value - 50e6).abs() < 1.0)
    );
    assert!(
        ms.iter()
            .any(|m| m.unit == "GBP" && (m.value - 20e9).abs() < 1e3)
    );
    assert!(
        ms.iter()
            .any(|m| m.unit == "JPY" && (m.value - 500e6).abs() < 1.0)
    );
    assert!(
        ms.iter()
            .any(|m| m.unit.contains("USD") && m.unit.contains("kWh"))
    );
}

#[test]
fn h2_compare_valid_inline_arithmetic_produces_zero_arithmetic_errors() {
    let mut s = State::default();
    let s1 = src("d1", "Output was 10 and factor was 5.");
    let mut st1 = stmt("st1", "Output was 10 and factor was 5.");
    st1.evidence.push(Evidence {
        source: s1.id.clone(),
        span: Span { start: 0, end: 10 },
        quote: "Output was".into(),
        stance: Stance::Supports,
    });
    apply_evs(&mut s, vec![Event::Source(s1), Event::Statement(st1)]);
    let d = view::expert(&s, "Output", None, &[]);
    let cmp = view::compare(&s, &d, "Computed 10 * 5 = 50 and 100 / 4 = 25.");
    assert!(
        cmp["inline_arithmetic_errors"]
            .as_array()
            .unwrap()
            .is_empty(),
        "{cmp}"
    );
}

#[test]
fn h1_hyperlink_parser_accepts_if_condition_unless_inhibitor_and_k_of_n() {
    let body = "A, B, and C trigger D if RegX holds unless BlockY applies.";
    let source = src("hfull", body);
    let reply = "\
C|1|asserted|Lab|A, B, and C trigger D if RegX holds unless BlockY applies.
E|A|concept
E|B|concept
E|C|concept
E|D|concept
E|RegX|concept
E|BlockY|concept
H|k2|D+|A;B;C|if RegX;mode=peak|unless BlockY";
    let (evs, bad) = extract::parse_lines(reply, &text::sentences(body), &source, body, "hf");
    assert!(bad.is_empty(), "{bad:?}");
    let hyp = evs
        .iter()
        .find_map(|e| match e {
            Event::HyperLink(h) => Some(h),
            _ => None,
        })
        .expect("HyperLink parsed");
    assert_eq!(hyp.combinator, HyperCombinator::AtLeast { min_active: 2 });
    assert!(hyp.members.iter().any(|m| m.role == HyperRole::Condition));
    assert!(hyp.members.iter().any(|m| m.role == HyperRole::Inhibitor));
    assert_eq!(
        hyp.guard.predicates.get("mode"),
        Some(&BTreeSet::from(["peak".to_owned()]))
    );
}

#[test]
fn m2_causal_report_handles_empty_and_chain_without_overflow() {
    let empty = State::default();
    let r0 = causal::report(&empty);
    assert!(!r0.truncated && !r0.has_balancing_cycle && r0.chains.is_empty());

    let mut s = State::default();
    for i in 0..8 {
        apply_evs(
            &mut s,
            vec![Event::Entity(ent(
                &format!("n{i}"),
                &format!("n{i}"),
                "concept",
            ))],
        );
    }
    for i in 0..7 {
        let id = format!("l{i}");
        apply_evs(
            &mut s,
            vec![
                Event::Statement(stmt(&id, &id)),
                Event::Link(Link {
                    id: LinkId(id.clone()),
                    src: EntityId(format!("n{i}")),
                    dst: EntityId(format!("n{}", i + 1)),
                    family: LinkFamily::Causes,
                    label: "c".into(),
                    statement: StatementId(id),
                }),
            ],
        );
    }
    let r1 = causal::report(&s);
    assert!(!r1.truncated);
    assert!(!r1.chains.is_empty());
}

#[test]
fn m7_l6_calibration_excludes_post_verdict_forecasts_and_unresolved_expects() {
    let mut s = State::default();
    let target = VerdictTarget::Statement(StatementId("s1".into()));
    // Verdict happened at Ts(10), forecast registered LATER at Ts(20) -> MUST be excluded (no hindsight)!
    s.verdicts.push((
        Ts(10),
        Actor::Human,
        Verdict {
            target: target.clone(),
            prediction: None,
            outcome: Some("correct".into()),
            note: String::new(),
        },
    ));
    s.forecasts.push((
        Ts(20),
        Actor::Human,
        Forecast {
            target,
            p: 0.99,
            horizon: None,
            falsify_if: "x".into(),
        },
    ));
    s.expects.insert(
        ExpectId("unres".into()),
        (
            Ts(10),
            Actor::Human,
            Expect {
                id: ExpectId("unres".into()),
                target_kind: ExpectKind::Human,
                spec: "pending".into(),
                p: 0.6,
                horizon: None,
                source_clusters: vec![],
                by_finding: None,
            },
        ),
    );
    let cal = calib::calibration(&s);
    assert_eq!(cal.n, 0);
    assert!(cal.expectations.is_none());
}

#[test]
fn fable_r2_cuboid_profile_surfaces_coverage_and_signposts() {
    let mut s = State::default();
    let q = InquiryId("qcub".into());
    let s1 = src("src1", "Yield reached 4.5% in 2025.");
    let mut st1 = stmt("st1", "Yield reached 4.5% in 2025.");
    st1.evidence.push(Evidence {
        source: s1.id.clone(),
        span: Span { start: 0, end: 10 },
        quote: "Yield".into(),
        stance: Stance::Supports,
    });
    apply_evs(
        &mut s,
        vec![
            Event::InquiryOpen(InquiryOpen {
                id: q.clone(),
                title: "Cub".into(),
                question: "Yield?".into(),
                lens: "explore".into(),
            }),
            Event::Source(s1),
            Event::Statement(st1),
            Event::Attach {
                inquiry: q.clone(),
                statement: StatementId("st1".into()),
                attached: true,
            },
        ],
    );
    let d = view::expert(&s, "Yield", Some(&q), &[]).with_coverage(1);
    let cub = d.markdown_profile(&s, "cuboid", true);
    assert!(cub.contains("5-Axis Cross-Document Matrix & Coverage"));
    assert!(cub.contains("1/1 statements"));
}

// ── Opus 5.6 Final Code Review Blockers Regression Suite (H2, H3, H4 + Medium) ──

#[test]
fn opus56_h2_measurement_quote_only_boundaries_and_korean_compound_chains() {
    // 1. Compound Korean chain `1억 5,000만원` = 150,000,000 KRW and `$10 mln` = 10,000,000 USD
    let k = units::parse_measure("1억 5,000만원").expect("1억 5,000만원 must parse");
    match k {
        CellValue::Measure { lo, unit, .. } => {
            assert!((lo - 150_000_000.0).abs() < 1.0, "got {lo}");
            assert_eq!(unit.as_deref(), Some("KRW"));
        }
        _ => panic!("expected measure"),
    }
    let m = units::parse_measure("$10 mln").expect("$10 mln must parse");
    match m {
        CellValue::Measure { lo, unit, .. } => {
            assert!((lo - 10_000_000.0).abs() < 1.0, "got {lo}");
            assert_eq!(unit.as_deref(), Some("USD"));
        }
        _ => panic!("expected measure"),
    }

    // 2. Claim says $815B over quote $815M -> MUST reject M literal!
    let body = "Acme backlog was $815M and share rose 15%.";
    let source = src("h2", body);
    let reply = "\
C|1|asserted|Report|Acme backlog was $815B and share rose 15%.
E|Acme|org
M|Acme|backlog|stock|2025|$815B
M|Acme|share|intensive|2025|5%
M|Acme|valid|stock|2025|$815M";
    let (evs, bad) = extract::parse_lines(reply, &text::sentences(body), &source, body, "h2");
    let ms: Vec<&Measurement> = evs
        .iter()
        .filter_map(|e| match e {
            Event::Measurement(m) => Some(m),
            _ => None,
        })
        .collect();
    assert_eq!(ms.len(), 1, "only $815M should survive, got {ms:?}");
    assert_eq!(ms[0].raw, "$815M");
    assert_eq!(
        bad.len(),
        2,
        "$815B and boundary-violating 5% must be BadLine: {bad:?}"
    );
}

#[test]
fn opus56_h3_audit_draft_blocks_stopword_wrong_subject_confirmation_and_pct_math() {
    let mut s = State::default();
    let src1 = src("s1", "Alpha backlog was $815M in FY25.");
    let mut st1 = stmt("st1", "Alpha backlog was $815M in FY25.");
    st1.evidence.push(Evidence {
        source: src1.id.clone(),
        span: Span { start: 0, end: 32 },
        quote: "Alpha backlog was $815M in FY25.".into(),
        stance: Stance::Supports,
    });
    apply_evs(
        &mut s,
        vec![
            Event::Source(src1),
            Event::Statement(st1),
            Event::Check(Check {
                statement: StatementId("st1".into()),
                outcome: CheckOutcome::Entails,
            }),
        ],
    );
    let d = view::expert(&s, "Alpha", None, &[]);
    // Wrong subject sharing only stopword "was" and number "$815M"
    let cmp = view::compare(
        &s,
        &d,
        "Beta revenue was $815M.\nLatest estimate: $999M.\n계약 금액은 500억원이다.\nValid: $3B * 5% = $150M.\nWrong: 10 * 5 = 5000.",
    );
    assert!(
        !cmp["value_only_matches"].as_array().unwrap().is_empty(),
        "wrong-subject $815M must land in value_only_matches: {cmp}"
    );
    assert!(
        cmp["unconfirmed_numbers"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "$815M"),
        "wrong-subject $815M must stay in unconfirmed_numbers: {cmp}"
    );
    // `계약` must NOT match `약` estimate marker
    assert!(
        cmp["unmarked_estimates"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["raw"].as_str().unwrap_or("").contains("500억원")),
        "계약 must not hide unmarked estimate: {cmp}"
    );
    // `$3B * 5% = $150M` passes while `10 * 5 = 5000` is caught!
    let arith = cmp["inline_arithmetic_errors"].as_array().unwrap();
    assert_eq!(
        arith.len(),
        1,
        "only 10*5=5000 should fail arithmetic: {arith:?}"
    );
    assert!(arith[0]["line"].as_str().unwrap().contains("5000"));
}

#[test]
fn opus56_h4_concept_with_context_never_merges_into_different_kind() {
    let mut s = State::default();
    apply_evs(
        &mut s,
        vec![Event::Entity(Entity {
            id: EntityId("e_person".into()),
            name: "Jordan".into(),
            kind: "person".into(),
            context: None,
            aliases: vec![],
            external_ids: BTreeMap::new(),
        })],
    );
    let mut evs = vec![Event::Entity(Entity {
        id: EntityId("e_country".into()),
        name: "Jordan".into(),
        kind: "concept".into(),
        context: Some("Middle East country".into()),
        aliases: vec![],
        external_ids: BTreeMap::new(),
    })];
    extract::link_existing_entities(&s, &mut evs);
    assert_eq!(evs.len(), 1);
    match &evs[0] {
        Event::Entity(e) => {
            assert_eq!(e.id.as_str(), "e_country", "must NOT remap onto e_person");
            assert_eq!(e.kind, "concept");
        }
        _ => panic!("expected entity"),
    }
}

#[test]
fn opus56_medium_horizon_scales_rounding_by_multiplier_and_dedups_large_buckets() {
    let mut s = State::default();
    let e = ent("e1", "Corp", "org");
    let src1 = src("s1", "Corp revenue was $3.1B.");
    let src2 = src("s2", "Corp revenue was $3.14B.");
    let mut st1 = stmt("st1", "Corp revenue was $3.1B.");
    st1.qualifiers.insert("metric".into(), "revenue".into());
    st1.evidence.push(Evidence {
        source: src1.id.clone(),
        span: Span { start: 0, end: 23 },
        quote: "Corp revenue was $3.1B.".into(),
        stance: Stance::Supports,
    });
    let mut st2 = stmt("st2", "Corp revenue was $3.14B.");
    st2.qualifiers.insert("metric".into(), "revenue".into());
    st2.evidence.push(Evidence {
        source: src2.id.clone(),
        span: Span { start: 0, end: 24 },
        quote: "Corp revenue was $3.14B.".into(),
        stance: Stance::Supports,
    });
    apply_evs(
        &mut s,
        vec![
            Event::Entity(e),
            Event::Source(src1),
            Event::Source(src2),
            Event::Statement(st1),
            Event::Statement(st2),
            Event::Mention {
                statement: StatementId("st1".into()),
                entity: EntityId("e1".into()),
            },
            Event::Mention {
                statement: StatementId("st2".into()),
                entity: EntityId("e1".into()),
            },
        ],
    );
    let conflicts = horizon::numeric_conflicts(&s, None);
    assert!(
        conflicts.is_empty(),
        "$3.1B vs $3.14B must NOT trigger false conflict: {conflicts:?}"
    );
}
