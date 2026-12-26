#![forbid(unsafe_code)]

use onto_core::{
    dynamics::{self, CausalAuditKind, Dag},
    hyper::{self, HoParams, HyperCsr},
    manifold::{self, AxisSpec, CellRegime},
    model::*,
    scale::{self, AuditCode, SimpsonSubgroup},
    sheaf::{self, GuardOverlap, LatticeCell, LatticeInterval, LatticeRelation, TensionKind},
    state,
    units::Interval,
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
        "onto-v20-math-{tag}-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&p).unwrap();
    p
}

fn ent(id: &str) -> Entity {
    Entity {
        id: EntityId(id.into()),
        name: id.into(),
        kind: "concept".into(),
        context: None,
        aliases: vec![],
        external_ids: BTreeMap::new(),
    }
}

fn stmt(id: &str, text: &str) -> Statement {
    Statement {
        id: StatementId(id.into()),
        basis: Basis::Reported,
        modality: Modality::Asserted,
        text: text.into(),
        speaker: None,
        qualifiers: BTreeMap::new(),
        valid_from: None,
        valid_to: None,
        evidence: vec![],
        support_sets: vec![],
    }
}

fn apply_evs(s: &mut State, events: Vec<Event>) {
    state::apply(
        s,
        &Batch {
            v: LEDGER_VERSION,
            id: BatchId("b".into()),
            at: Ts(1),
            actor: Actor::Human,
            events,
        },
    )
    .unwrap();
}

// ── hyper.rs: HyperCsr + 2-phase soft-conjunctive HO-PPR ──

#[test]
fn hyper_allof_gate_elevates_joint_causes_over_single_input_and_converges() {
    let mut s = State::default();
    for e in ["c1", "c2", "eff", "other"] {
        apply_evs(&mut s, vec![Event::Entity(ent(e))]);
    }
    apply_evs(
        &mut s,
        vec![
            Event::Statement(stmt("sh", "c1 and c2 jointly cause eff")),
            Event::Statement(stmt("so", "c1 causes other")),
            Event::HyperLink(HyperLink {
                id: HyperLinkId("h_and".into()),
                family: LinkFamily::Causes,
                combinator: HyperCombinator::AllOf,
                members: BTreeSet::from([
                    HyperMember {
                        role: HyperRole::Cause,
                        entity: EntityId("c1".into()),
                    },
                    HyperMember {
                        role: HyperRole::Cause,
                        entity: EntityId("c2".into()),
                    },
                    HyperMember {
                        role: HyperRole::Effect,
                        entity: EntityId("eff".into()),
                    },
                ]),
                polarity: Some(Polarity::Promotes),
                guard: RegimeGuard::default(),
                dynamics: None,
                refines: None,
                label: "joint".into(),
                statement: StatementId("sh".into()),
            }),
            Event::Link(Link {
                id: LinkId("l_other".into()),
                src: EntityId("c1".into()),
                dst: EntityId("other".into()),
                family: LinkFamily::Causes,
                label: "single".into(),
                statement: StatementId("so".into()),
            }),
        ],
    );

    let csr = HyperCsr::build(&s, None);
    let i_c1 = csr.entity_index[&EntityId("c1".into())];
    let i_c2 = csr.entity_index[&EntityId("c2".into())];
    let i_eff = csr.entity_index[&EntityId("eff".into())];

    let params = HoParams {
        rounds: 24,
        ..HoParams::default()
    };
    let r_one = hyper::ho_ppr(&csr, &[(i_c1, 1.0)], &[], &params);
    let r_both = hyper::ho_ppr(&csr, &[(i_c1, 0.5), (i_c2, 0.5)], &[], &params);
    assert!(
        r_both.residual < 1e-6,
        "residual did not converge: {}",
        r_both.residual
    );
    assert!(
        r_both.vertex[i_eff] > r_one.vertex[i_eff],
        "AllOf joint activation ({}) must exceed single-cause ({})",
        r_both.vertex[i_eff],
        r_one.vertex[i_eff]
    );
}

#[test]
fn hyper_skips_refined_binary_link_and_handles_empty_graph() {
    let empty = State::default();
    let csr_e = HyperCsr::build(&empty, None);
    let r_e = hyper::ho_ppr(&csr_e, &[], &[], &HoParams::default());
    assert_eq!(r_e.rounds, 0);

    let mut s = State::default();
    for e in ["a", "b"] {
        apply_evs(&mut s, vec![Event::Entity(ent(e))]);
    }
    apply_evs(
        &mut s,
        vec![
            Event::Statement(stmt("s1", "a causes b")),
            Event::Link(Link {
                id: LinkId("l1".into()),
                src: EntityId("a".into()),
                dst: EntityId("b".into()),
                family: LinkFamily::Causes,
                label: "c".into(),
                statement: StatementId("s1".into()),
            }),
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
                refines: Some(LinkId("l1".into())),
                label: "refined".into(),
                statement: StatementId("s1".into()),
            }),
        ],
    );
    let csr = HyperCsr::build(&s, None);
    assert_eq!(csr.edge_count(), 1, "refined binary link must be omitted");
}

// ── sheaf.rs: GuardOverlap, Holonomy, TensionKind separation, Tarski Meet, Coverage ──

#[test]
fn sheaf_guard_overlap_three_valued_logic() {
    let g_reg_a = RegimeGuard {
        valid_from: Some(PartialDate("2025".into())),
        valid_to: Some(PartialDate("2025".into())),
        predicates: BTreeMap::from([("market".into(), BTreeSet::from(["regulated".into()]))]),
    };
    let g_reg_b = RegimeGuard {
        valid_from: Some(PartialDate("2025".into())),
        valid_to: Some(PartialDate("2025".into())),
        predicates: BTreeMap::from([("market".into(), BTreeSet::from(["merchant".into()]))]),
    };
    let g_date_later = RegimeGuard {
        valid_from: Some(PartialDate("2027".into())),
        valid_to: None,
        predicates: BTreeMap::from([("market".into(), BTreeSet::from(["regulated".into()]))]),
    };
    let g_missing = RegimeGuard::default();

    assert_eq!(
        sheaf::guard_overlap(&g_reg_a, &g_reg_b),
        GuardOverlap::Disjoint
    );
    assert_eq!(
        sheaf::guard_overlap(&g_reg_a, &g_date_later),
        GuardOverlap::Disjoint
    );
    assert_eq!(
        sheaf::guard_overlap(&g_reg_a, &g_missing),
        GuardOverlap::Unknown
    );
    assert_eq!(
        sheaf::guard_overlap(&g_reg_a, &g_reg_a),
        GuardOverlap::Overlaps
    );
}

#[test]
fn sheaf_distinguishes_regime_boundary_direct_clash_opposing_mechanisms_and_order_paradox() {
    let mut s = State::default();
    for e in ["R", "M", "X", "Y", "Z", "P1", "P2"] {
        apply_evs(&mut s, vec![Event::Entity(ent(e))]);
    }
    let mut s_ra = stmt("s_ra", "R raises M under regulated");
    s_ra.qualifiers
        .insert("regime.kind".into(), "regulated".into());
    let mut s_rb = stmt("s_rb", "R lowers M under merchant");
    s_rb.qualifiers
        .insert("regime.kind".into(), "merchant".into());
    apply_evs(
        &mut s,
        vec![
            Event::Statement(s_ra),
            Event::Statement(s_rb),
            Event::Statement(stmt("s_xy", "X raises Y")),
            Event::Statement(stmt("s_yz", "Y raises Z")),
            Event::Statement(stmt("s_xz", "X inhibits Z")),
            Event::Statement(stmt("s_p1", "P1 precedes P2")),
            Event::Statement(stmt("s_p2", "P2 precedes P1")),
            // RegimeBoundary: R ->+ M vs R ->- M under disjoint regime.kind
            Event::Link(Link {
                id: LinkId("l1".into()),
                src: EntityId("R".into()),
                dst: EntityId("M".into()),
                family: LinkFamily::Causes,
                label: "pos".into(),
                statement: StatementId("s_ra".into()),
            }),
            Event::LinkAttr(LinkAttr {
                link: LinkId("l1".into()),
                polarity: Some(Polarity::Promotes),
                note: None,
            }),
            Event::Link(Link {
                id: LinkId("l2".into()),
                src: EntityId("R".into()),
                dst: EntityId("M".into()),
                family: LinkFamily::Causes,
                label: "neg".into(),
                statement: StatementId("s_rb".into()),
            }),
            Event::LinkAttr(LinkAttr {
                link: LinkId("l2".into()),
                polarity: Some(Polarity::Inhibits),
                note: None,
            }),
            // OpposingMechanisms: X ->+ Y ->+ Z vs X ->- Z (multi-hop!)
            Event::Link(Link {
                id: LinkId("l3".into()),
                src: EntityId("X".into()),
                dst: EntityId("Y".into()),
                family: LinkFamily::Causes,
                label: "p".into(),
                statement: StatementId("s_xy".into()),
            }),
            Event::LinkAttr(LinkAttr {
                link: LinkId("l3".into()),
                polarity: Some(Polarity::Promotes),
                note: None,
            }),
            Event::Link(Link {
                id: LinkId("l4".into()),
                src: EntityId("Y".into()),
                dst: EntityId("Z".into()),
                family: LinkFamily::Causes,
                label: "p".into(),
                statement: StatementId("s_yz".into()),
            }),
            Event::LinkAttr(LinkAttr {
                link: LinkId("l4".into()),
                polarity: Some(Polarity::Promotes),
                note: None,
            }),
            Event::Link(Link {
                id: LinkId("l5".into()),
                src: EntityId("X".into()),
                dst: EntityId("Z".into()),
                family: LinkFamily::Causes,
                label: "n".into(),
                statement: StatementId("s_xz".into()),
            }),
            Event::LinkAttr(LinkAttr {
                link: LinkId("l5".into()),
                polarity: Some(Polarity::Inhibits),
                note: None,
            }),
            // OrderParadox: P1 precedes P2 precedes P1
            Event::Link(Link {
                id: LinkId("l6".into()),
                src: EntityId("P1".into()),
                dst: EntityId("P2".into()),
                family: LinkFamily::Precedes,
                label: "before".into(),
                statement: StatementId("s_p1".into()),
            }),
            Event::Link(Link {
                id: LinkId("l7".into()),
                src: EntityId("P2".into()),
                dst: EntityId("P1".into()),
                family: LinkFamily::Precedes,
                label: "before".into(),
                statement: StatementId("s_p2".into()),
            }),
        ],
    );
    let scan = sheaf::scan_tensions(&s, None);
    assert!(
        scan.tensions
            .iter()
            .any(|t| t.kind == TensionKind::RegimeBoundary)
    );
    assert!(
        scan.tensions
            .iter()
            .any(|t| t.kind == TensionKind::OpposingMechanisms)
    );
    assert!(
        scan.tensions
            .iter()
            .any(|t| t.kind == TensionKind::OrderParadox)
    );
}

#[test]
fn sheaf_tarski_tighten_detects_empty_meet_with_exact_provenance() {
    let cells = vec![
        LatticeCell {
            label: "total".into(),
            interval: LatticeInterval::Range {
                lo: 100.0,
                hi: 100.0,
            },
            statement: Some(StatementId("st_tot".into())),
        },
        LatticeCell {
            label: "part_a".into(),
            interval: LatticeInterval::Range { lo: 70.0, hi: 80.0 },
            statement: Some(StatementId("st_a".into())),
        },
        LatticeCell {
            label: "part_b".into(),
            interval: LatticeInterval::Range { lo: 50.0, hi: 60.0 },
            statement: Some(StatementId("st_b".into())),
        },
    ];
    let res = sheaf::tarski_tighten(
        &cells,
        &[LatticeRelation::Sum {
            total: 0,
            parts: vec![1, 2],
        }],
        16,
    );
    assert!(
        !res.clashes.is_empty(),
        "70..80 + 50..60 = 120..140 cannot equal 100"
    );
    let trail = &res.clashes[0].trail;
    assert!(trail.contains(&StatementId("st_tot".into())));
    assert!(trail.contains(&StatementId("st_a".into())));
    assert!(trail.contains(&StatementId("st_b".into())));
}

// ── scale.rs: Stock-Flow Bridge, Simpson Exact Midpoint, Engineering Laws, Zero-Key Audit ──

#[test]
fn scale_stock_flow_bridge_passes_balanced_and_flags_residual() {
    let iv = |v: f64| Interval { lo: v, hi: v };
    let ok = scale::audit_stock_flow_bridge(iv(100.0), iv(130.0), iv(50.0), iv(20.0), None, vec![]);
    assert!(ok.is_none());

    let bad = scale::audit_stock_flow_bridge(
        iv(100.0),
        iv(150.0),
        iv(50.0),
        iv(20.0),
        Some(iv(0.0)),
        vec![StatementId("s1".into())],
    )
    .expect("must detect +20 residual");
    assert_eq!(bad.code, AuditCode::StockFlowResidual);
    assert_eq!(bad.level, onto_core::verify::Severity::Warning);
}

#[test]
fn scale_simpson_midpoint_identity_and_reversal() {
    let groups = vec![
        SimpsonSubgroup {
            name: "Small".into(),
            share_t0: 0.8,
            rate_t0: 0.90,
            share_t1: 0.2,
            rate_t1: 0.95,
        },
        SimpsonSubgroup {
            name: "Large".into(),
            share_t0: 0.2,
            rate_t0: 0.50,
            share_t1: 0.8,
            rate_t1: 0.55,
        },
    ];
    let res = scale::audit_simpson_mix_shift(&groups).unwrap();
    assert!(
        res.residual.abs() < 1e-12,
        "midpoint residual must be 0: {}",
        res.residual
    );
    assert!(
        res.reversal,
        "both subgroups rose +5% while aggregate fell -> Simpson reversal"
    );
    assert!(res.rate_effect > 0.0 && res.mix_effect < 0.0);

    // Non-unit shares rejected
    assert!(
        scale::audit_simpson_mix_shift(&[SimpsonSubgroup {
            name: "Bad".into(),
            share_t0: 0.5,
            rate_t0: 0.5,
            share_t1: 0.5,
            rate_t1: 0.5
        }])
        .is_err()
    );
}

#[test]
fn scale_engineering_laws_and_zero_key_local_folder_audit() {
    let l = scale::law_little(200.0, 0.05).unwrap();
    assert!((l.value - 10.0).abs() < 1e-9);

    let usl_amdahl = scale::law_usl(100.0, 0.05, 0.0, 10.0).unwrap();
    assert!(usl_amdahl.details.contains("beta = 0"));
    let usl_peak = scale::law_usl(100.0, 0.05, 0.01, 10.0).unwrap();
    assert!(usl_peak.details.contains("N*"));

    let tail = scale::law_fanout_tail(0.01, 100).unwrap();
    assert!((tail.value - (1.0 - 0.99f64.powi(100))).abs() < 1e-9);

    // Zero-key local folder scan
    let dir = tmp_dir("local_audit");
    fs::write(
        dir.join("a.md"),
        "As of 2025-12-31 capex balance was $815M.",
    )
    .unwrap();
    fs::write(
        dir.join("b.md"),
        "Annual figure cited as $815B in press note.",
    )
    .unwrap();
    fs::write(
        dir.join("b_copy.md"),
        "Annual figure cited as $815B in press note.",
    )
    .unwrap();
    let audit = scale::audit_local_files(&dir).unwrap();
    assert_eq!(audit.files_scanned, 3);
    assert!(audit.total_measures >= 3);
    assert_eq!(audit.duplicate_content_groups.len(), 1);
    assert!(
        audit
            .unit_spreads
            .iter()
            .any(|u| u.unit == "USD" && u.ratio > 900.0)
    );
    let _ = fs::remove_dir_all(dir);
}

// ── dynamics.rs: Bayes-Ball, RungGap, OpenBackdoor, ColliderOpened, DelayOscillation ──

#[test]
fn dynamics_bayes_ball_blocks_fork_and_opens_collider() {
    // Fork: 0 <- 1 -> 2
    let fork = Dag {
        parents: vec![vec![1], vec![], vec![1]],
        children: vec![vec![], vec![0, 2], vec![]],
    };
    assert!(dynamics::active_reach(&fork, 0, &[false, false, false])[2]);
    assert!(!dynamics::active_reach(&fork, 0, &[false, true, false])[2]);

    // Collider: 0 -> 1 <- 2, with descendant 1 -> 3
    let collider = Dag {
        parents: vec![vec![], vec![0, 2], vec![], vec![1]],
        children: vec![vec![1], vec![3], vec![1], vec![]],
    };
    assert!(!dynamics::active_reach(&collider, 0, &[false, false, false, false])[2]);
    assert!(dynamics::active_reach(&collider, 0, &[false, true, false, false])[2]);
    assert!(dynamics::active_reach(&collider, 0, &[false, false, false, true])[2]);
}

#[test]
fn dynamics_audit_detects_rung_gap_collider_and_delay_oscillation() {
    let mut s = State::default();
    for e in ["X", "Y", "Coll"] {
        apply_evs(&mut s, vec![Event::Entity(ent(e))]);
    }
    apply_evs(
        &mut s,
        vec![
            Event::Statement(stmt("s_xy", "X causes Y")),
            Event::Statement(stmt("s_xc", "X causes Coll")),
            Event::Statement(stmt("s_yc", "Y causes Coll")),
            Event::Statement(stmt("s_del", "delayed inhibition")),
            Event::Link(Link {
                id: LinkId("l1".into()),
                src: EntityId("X".into()),
                dst: EntityId("Y".into()),
                family: LinkFamily::Causes,
                label: "c".into(),
                statement: StatementId("s_xy".into()),
            }),
            Event::Link(Link {
                id: LinkId("l2".into()),
                src: EntityId("X".into()),
                dst: EntityId("Coll".into()),
                family: LinkFamily::Causes,
                label: "c".into(),
                statement: StatementId("s_xc".into()),
            }),
            Event::Link(Link {
                id: LinkId("l3".into()),
                src: EntityId("Y".into()),
                dst: EntityId("Coll".into()),
                family: LinkFamily::Causes,
                label: "c".into(),
                statement: StatementId("s_yc".into()),
            }),
            Event::Frame(EpistemicFrame {
                statement: StatementId("s_xy".into()),
                design: EvidenceDesign::Observational,
                incentive: Incentive::Unknown,
                selection: BTreeSet::new(),
                adjusted_for: BTreeSet::from([EntityId("Coll".into())]),
            }),
            Event::HyperLink(HyperLink {
                id: HyperLinkId("h_del".into()),
                family: LinkFamily::Causes,
                combinator: HyperCombinator::AnyOf,
                members: BTreeSet::from([
                    HyperMember {
                        role: HyperRole::Cause,
                        entity: EntityId("X".into()),
                    },
                    HyperMember {
                        role: HyperRole::Effect,
                        entity: EntityId("Y".into()),
                    },
                ]),
                polarity: Some(Polarity::Inhibits),
                guard: RegimeGuard::default(),
                dynamics: Some(TemporalDynamics {
                    lag: Some(SecondsRange {
                        lo: 120 * 86_400,
                        hi: 180 * 86_400,
                        raw: "120..180d".into(),
                    }),
                    adjustment: Some(SecondsRange {
                        lo: 30 * 86_400,
                        hi: 60 * 86_400,
                        raw: "30..60d".into(),
                    }),
                }),
                refines: None,
                label: "supply_lag".into(),
                statement: StatementId("s_del".into()),
            }),
        ],
    );
    let findings = dynamics::audit_dynamics(&s, None);
    assert!(findings.iter().any(|f| f.kind == CausalAuditKind::RungGap));
    assert!(
        findings
            .iter()
            .any(|f| f.kind == CausalAuditKind::ColliderOpened)
    );
    assert!(
        findings
            .iter()
            .any(|f| f.kind == CausalAuditKind::DelayOscillation)
    );
    assert!(findings.iter().all(|f| !f.disclaimer.is_empty()));
}

// ── manifold.rs: 2D sweep, Contested corridor, Tornado, Signposts EIG & Chernoff ──

#[test]
fn manifold_sweep_tornado_and_signpost_eig_validation() {
    let mut s = State::default();
    let q = InquiryId("qm".into());
    let o1 = ItemId("o1".into());
    let o2 = ItemId("o2".into());
    let c1 = ItemId("c1".into());
    let c2 = ItemId("c2".into());
    let t1 = ItemId("t1".into());
    apply_evs(
        &mut s,
        vec![
            Event::InquiryOpen(InquiryOpen {
                id: q.clone(),
                title: "Decide".into(),
                question: "Which?".into(),
                lens: "decide".into(),
            }),
            Event::Item(Item {
                id: o1.clone(),
                inquiry: q.clone(),
                slot: "option".into(),
                text: "Alpha Plan".into(),
                parent: None,
                statements: vec![],
            }),
            Event::Item(Item {
                id: o2.clone(),
                inquiry: q.clone(),
                slot: "option".into(),
                text: "Beta Plan".into(),
                parent: None,
                statements: vec![],
            }),
            Event::Item(Item {
                id: c1.clone(),
                inquiry: q.clone(),
                slot: "criterion".into(),
                text: "Return".into(),
                parent: None,
                statements: vec![],
            }),
            Event::Item(Item {
                id: c2.clone(),
                inquiry: q.clone(),
                slot: "criterion".into(),
                text: "Cost".into(),
                parent: None,
                statements: vec![],
            }),
            Event::Item(Item {
                id: t1.clone(),
                inquiry: q.clone(),
                slot: "test".into(),
                text: "Benchmark Alpha Plan vs Beta Plan".into(),
                parent: None,
                statements: vec![],
            }),
            Event::Criterion(Criterion {
                item: c1.clone(),
                weight: 1.0,
                direction: Direction::HigherBetter,
                unit: Some("%".into()),
            }),
            Event::Criterion(Criterion {
                item: c2.clone(),
                weight: 1.0,
                direction: Direction::LowerBetter,
                unit: Some("USD".into()),
            }),
            Event::Cell(Cell {
                option: o1.clone(),
                criterion: c1.clone(),
                value: CellValue::Measure {
                    lo: 5.0,
                    hi: 15.0,
                    unit: Some("%".into()),
                },
                statement: None,
            }),
            Event::Cell(Cell {
                option: o2.clone(),
                criterion: c1.clone(),
                value: CellValue::Measure {
                    lo: 10.0,
                    hi: 10.0,
                    unit: Some("%".into()),
                },
                statement: None,
            }),
            Event::Cell(Cell {
                option: o1.clone(),
                criterion: c2.clone(),
                value: CellValue::Measure {
                    lo: 100.0,
                    hi: 100.0,
                    unit: Some("USD".into()),
                },
                statement: None,
            }),
            Event::Cell(Cell {
                option: o2.clone(),
                criterion: c2.clone(),
                value: CellValue::Measure {
                    lo: 100.0,
                    hi: 100.0,
                    unit: Some("USD".into()),
                },
                statement: None,
            }),
        ],
    );

    let mf = manifold::sweep_manifold_2d(
        &s,
        &q,
        &AxisSpec {
            option: o1.clone(),
            criterion: c1.clone(),
            lo: 5.0,
            hi: 15.0,
            steps: 9,
        },
        &AxisSpec {
            option: o2.clone(),
            criterion: c2.clone(),
            lo: 50.0,
            hi: 150.0,
            steps: 9,
        },
    )
    .unwrap();
    assert_eq!(mf.total_cells, 81);
    assert!(!mf.flip_brackets.is_empty());

    let torn = manifold::tornado_1d(&s, &q);
    assert_eq!(torn.len(), 1);
    assert!(torn[0].flips_winner);
    assert!((torn[0].flip_point.unwrap() - 10.0).abs() < 0.2);

    // Without likelihood rows -> separation count only, assumed_likelihood = false
    let sp0 = manifold::rank_signposts(&s, &q).unwrap();
    assert_eq!(sp0.len(), 1);
    assert_eq!(sp0[0].separated_hypotheses, 2);
    assert!(!sp0[0].assumed_likelihood);
    assert!(sp0[0].eig_nats.is_none());

    // Add valid likelihood rows summing to 1.0 -> EIG & Chernoff computed!
    apply_evs(
        &mut s,
        vec![
            Event::ItemField {
                item: t1.clone(),
                key: "likelihood:o1:pass".into(),
                value: FieldValue::Measure {
                    lo: 0.9,
                    hi: 0.9,
                    unit: None,
                },
            },
            Event::ItemField {
                item: t1.clone(),
                key: "likelihood:o1:fail".into(),
                value: FieldValue::Measure {
                    lo: 0.1,
                    hi: 0.1,
                    unit: None,
                },
            },
            Event::ItemField {
                item: t1.clone(),
                key: "likelihood:o2:pass".into(),
                value: FieldValue::Measure {
                    lo: 0.2,
                    hi: 0.2,
                    unit: None,
                },
            },
            Event::ItemField {
                item: t1.clone(),
                key: "likelihood:o2:fail".into(),
                value: FieldValue::Measure {
                    lo: 0.8,
                    hi: 0.8,
                    unit: None,
                },
            },
        ],
    );
    let sp1 = manifold::rank_signposts(&s, &q).unwrap();
    assert!(sp1[0].assumed_likelihood);
    assert!(sp1[0].eig_nats.unwrap() > 0.2);
    assert!(sp1[0].chernoff_info.unwrap() > 0.1);

    // Corrupt likelihood sum (0.9 + 0.5 = 1.4) -> MUST error, never silently normalize!
    apply_evs(
        &mut s,
        vec![Event::ItemField {
            item: t1,
            key: "likelihood:o1:fail".into(),
            value: FieldValue::Measure {
                lo: 0.5,
                hi: 0.5,
                unit: None,
            },
        }],
    );
    assert!(manifold::rank_signposts(&s, &q).is_err());

    // Confirm CellRegime variants serialize cleanly
    let c = CellRegime::Contested {
        options: vec![o1, o2],
    };
    assert!(serde_json::to_string(&c).unwrap().contains("contested"));
}

#[test]
fn hyper_at_least_two_of_three_gate_and_inquiry_scoping() {
    let mut s = State::default();
    let q1 = InquiryId("q1".into());
    let q2 = InquiryId("q2".into());
    for e in ["a", "b", "c", "eff", "other"] {
        apply_evs(&mut s, vec![Event::Entity(ent(e))]);
    }
    apply_evs(
        &mut s,
        vec![
            Event::InquiryOpen(InquiryOpen {
                id: q1.clone(),
                title: "1".into(),
                question: "1".into(),
                lens: "explore".into(),
            }),
            Event::InquiryOpen(InquiryOpen {
                id: q2.clone(),
                title: "2".into(),
                question: "2".into(),
                lens: "explore".into(),
            }),
            Event::Statement(stmt("s1", "a b c -> eff")),
            Event::Statement(stmt("s2", "other")),
            Event::Attach {
                inquiry: q1.clone(),
                statement: StatementId("s1".into()),
                attached: true,
            },
            Event::Attach {
                inquiry: q2.clone(),
                statement: StatementId("s2".into()),
                attached: true,
            },
            Event::HyperLink(HyperLink {
                id: HyperLinkId("hk".into()),
                family: LinkFamily::Causes,
                combinator: HyperCombinator::AtLeast { min_active: 2 },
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
                        role: HyperRole::Cause,
                        entity: EntityId("c".into()),
                    },
                    HyperMember {
                        role: HyperRole::Effect,
                        entity: EntityId("eff".into()),
                    },
                ]),
                polarity: Some(Polarity::Promotes),
                guard: RegimeGuard::default(),
                dynamics: None,
                refines: None,
                label: "k2of3".into(),
                statement: StatementId("s1".into()),
            }),
            Event::Link(Link {
                id: LinkId("l_other".into()),
                src: EntityId("a".into()),
                dst: EntityId("other".into()),
                family: LinkFamily::Causes,
                label: "x".into(),
                statement: StatementId("s2".into()),
            }),
        ],
    );
    let csr_q1 = HyperCsr::build(&s, Some(&q1));
    assert_eq!(csr_q1.edge_count(), 1, "inquiry scope must exclude q2 link");
    let ranked = hyper::rank_statements(
        &s,
        Some(&q1),
        &[EntityId("a".into()), EntityId("b".into())],
        &HoParams::default(),
    );
    assert_eq!(ranked.len(), 1);
    assert_eq!(ranked[0].0, StatementId("s1".into()));
}

#[test]
fn sheaf_direct_clash_and_regime_unknown_and_holonomy_balance() {
    // Holonomy: balanced triangle (+, +, +) vs unbalanced triangle (+, +, -)
    let bal = sheaf::holonomy(3, &[(0, 1, 1), (1, 2, 1), (2, 0, 1)]);
    assert!(bal.balanced.iter().all(|&b| b));
    let unbal = sheaf::holonomy(3, &[(0, 1, 1), (1, 2, 1), (2, 0, -1)]);
    assert!(unbal.balanced.iter().any(|&b| !b));
    assert!(unbal.witness.iter().any(|w| w.is_some()));

    // DirectClash (1-hop vs 1-hop overlapping) & RegimeUnknown (one side has guard key, other doesn't)
    let mut s = State::default();
    for e in ["A", "B", "C", "D"] {
        apply_evs(&mut s, vec![Event::Entity(ent(e))]);
    }
    let mut su = stmt("su1", "C raises D in regime X");
    su.qualifiers.insert("regime.env".into(), "cold".into());
    apply_evs(
        &mut s,
        vec![
            Event::Statement(stmt("sd1", "A raises B")),
            Event::Statement(stmt("sd2", "A lowers B")),
            Event::Statement(su),
            Event::Statement(stmt("su2", "C lowers D")),
            Event::Link(Link {
                id: LinkId("l1".into()),
                src: EntityId("A".into()),
                dst: EntityId("B".into()),
                family: LinkFamily::Causes,
                label: "p".into(),
                statement: StatementId("sd1".into()),
            }),
            Event::LinkAttr(LinkAttr {
                link: LinkId("l1".into()),
                polarity: Some(Polarity::Promotes),
                note: None,
            }),
            Event::Link(Link {
                id: LinkId("l2".into()),
                src: EntityId("A".into()),
                dst: EntityId("B".into()),
                family: LinkFamily::Causes,
                label: "n".into(),
                statement: StatementId("sd2".into()),
            }),
            Event::LinkAttr(LinkAttr {
                link: LinkId("l2".into()),
                polarity: Some(Polarity::Inhibits),
                note: None,
            }),
            Event::Link(Link {
                id: LinkId("l3".into()),
                src: EntityId("C".into()),
                dst: EntityId("D".into()),
                family: LinkFamily::Causes,
                label: "p".into(),
                statement: StatementId("su1".into()),
            }),
            Event::LinkAttr(LinkAttr {
                link: LinkId("l3".into()),
                polarity: Some(Polarity::Promotes),
                note: None,
            }),
            Event::Link(Link {
                id: LinkId("l4".into()),
                src: EntityId("C".into()),
                dst: EntityId("D".into()),
                family: LinkFamily::Causes,
                label: "n".into(),
                statement: StatementId("su2".into()),
            }),
            Event::LinkAttr(LinkAttr {
                link: LinkId("l4".into()),
                polarity: Some(Polarity::Inhibits),
                note: None,
            }),
        ],
    );
    let scan = sheaf::scan_tensions(&s, None);
    assert!(
        scan.tensions
            .iter()
            .any(|t| t.kind == TensionKind::DirectClash)
    );
    assert!(
        scan.tensions
            .iter()
            .any(|t| t.kind == TensionKind::RegimeUnknown)
    );
}

#[test]
fn sheaf_tarski_bridge_and_coverage_cooccurrence_gap() {
    let cells = vec![
        LatticeCell {
            label: "open".into(),
            interval: LatticeInterval::Range {
                lo: 100.0,
                hi: 100.0,
            },
            statement: None,
        },
        LatticeCell {
            label: "close".into(),
            interval: LatticeInterval::Range { lo: 0.0, hi: 500.0 },
            statement: None,
        },
        LatticeCell {
            label: "in".into(),
            interval: LatticeInterval::Range { lo: 40.0, hi: 50.0 },
            statement: None,
        },
        LatticeCell {
            label: "out".into(),
            interval: LatticeInterval::Range { lo: 10.0, hi: 20.0 },
            statement: None,
        },
    ];
    let res = sheaf::tarski_tighten(
        &cells,
        &[LatticeRelation::Bridge {
            open: 0,
            close: 1,
            inflow: 2,
            outflow: 3,
            reval: None,
        }],
        16,
    );
    assert!(res.converged);
    assert!(res.clashes.is_empty());
    assert_eq!(
        res.cells[1],
        LatticeInterval::Range {
            lo: 120.0,
            hi: 140.0
        }
    );

    // Co-occurrence gap: two entities share 2 docs with 0 links
    let mut s = State::default();
    let mut add_doc = |id: &str| {
        let src_id = SourceId(id.into());
        let st_id = StatementId(format!("st_{id}"));
        let mut st = stmt(&st_id.0, "Alpha and Beta appear.");
        st.evidence.push(Evidence {
            source: src_id.clone(),
            span: Span { start: 0, end: 5 },
            quote: "Alpha".into(),
            stance: Stance::Supports,
        });
        apply_evs(
            &mut s,
            vec![
                Event::Source(Source {
                    id: src_id,
                    origin: Origin::Web,
                    uri: format!("https://{id}.invalid"),
                    title: id.into(),
                    published: None,
                    retrieved_at: Ts(1),
                    raw_sha256: id.into(),
                    text_sha256: id.into(),
                    extractor: "t".into(),
                    supersedes: None,
                }),
                Event::Entity(ent("a")),
                Event::Entity(ent("b")),
                Event::Statement(st),
                Event::Mention {
                    statement: st_id.clone(),
                    entity: EntityId("a".into()),
                },
                Event::Mention {
                    statement: st_id,
                    entity: EntityId("b".into()),
                },
            ],
        );
    };
    add_doc("doc1");
    add_doc("doc2");
    let cov = sheaf::coverage_map(&s, None);
    assert!(!cov.cooccurrence_gaps.is_empty());
    assert_eq!(cov.cooccurrence_gaps[0].shared_docs, 2);
}

#[test]
fn scale_audit_vault_catches_flow_window_intensive_sum_and_scale_bridge_missing() {
    let mut s = State::default();
    apply_evs(
        &mut s,
        vec![
            Event::Entity(ent("micro_e")),
            Event::Entity(ent("macro_e")),
            Event::ScaleAnchor(ScaleAnchor {
                entity: EntityId("micro_e".into()),
                level: ScaleLevel::Micro,
            }),
            Event::ScaleAnchor(ScaleAnchor {
                entity: EntityId("macro_e".into()),
                level: ScaleLevel::Macro,
            }),
            Event::Statement(stmt("s_q1", "Q1 flow")),
            Event::Statement(stmt("s_fy", "FY flow")),
            Event::Statement(stmt("s_avg", "Simple average of rates")),
            Event::Statement(stmt("s_cross", "micro drives macro")),
            Event::Measurement(Measurement {
                id: MeasurementId("mq".into()),
                statement: StatementId("s_q1".into()),
                entity: EntityId("micro_e".into()),
                metric: "output".into(),
                kind: QuantityKind::Flow {
                    from: Some(PartialDate("2025-01-01".into())),
                    to: Some(PartialDate("2025-03-31".into())),
                },
                raw: "100".into(),
                lo: 100.0,
                hi: 100.0,
                unit: "1".into(),
                basis: None,
                net_of: BTreeSet::new(),
                surrogate_of: None,
                per_denominator: None,
                cue: None,
                lineage: None,
                period_grounded: true,
                period_note: None,
            }),
            Event::Measurement(Measurement {
                id: MeasurementId("mfy".into()),
                statement: StatementId("s_fy".into()),
                entity: EntityId("micro_e".into()),
                metric: "output".into(),
                kind: QuantityKind::Flow {
                    from: Some(PartialDate("2025-01-01".into())),
                    to: Some(PartialDate("2025-12-31".into())),
                },
                raw: "400".into(),
                lo: 400.0,
                hi: 400.0,
                unit: "1".into(),
                basis: None,
                net_of: BTreeSet::new(),
                surrogate_of: None,
                per_denominator: None,
                cue: None,
                lineage: None,
                period_grounded: true,
                period_note: None,
            }),
            Event::Measurement(Measurement {
                id: MeasurementId("mint".into()),
                statement: StatementId("s_avg".into()),
                entity: EntityId("micro_e".into()),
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
            Event::Link(Link {
                id: LinkId("l_sc".into()),
                src: EntityId("micro_e".into()),
                dst: EntityId("macro_e".into()),
                family: LinkFamily::Causes,
                label: "drives".into(),
                statement: StatementId("s_cross".into()),
            }),
        ],
    );
    let findings = scale::audit_vault(&s, None);
    assert!(
        findings
            .iter()
            .any(|f| f.code == AuditCode::FlowWindowMismatch)
    );
    assert!(
        findings
            .iter()
            .any(|f| f.code == AuditCode::IntensiveSummed)
    );
    assert!(
        findings
            .iter()
            .any(|f| f.code == AuditCode::ScaleBridgeMissing)
    );
}

#[test]
fn scale_laws_reject_invalid_parameters() {
    assert!(scale::law_little(-1.0, 0.5).is_err());
    assert!(scale::law_little(f64::NAN, 0.5).is_err());
    assert!(scale::law_usl(0.0, 0.1, 0.0, 4.0).is_err());
    assert!(scale::law_usl(10.0, 1.0, 0.0, 4.0).is_err());
    assert!(scale::law_usl(10.0, 0.1, -0.01, 4.0).is_err());
    assert!(scale::law_fanout_tail(1.5, 10).is_err());
    assert!(scale::law_fanout_tail(0.01, 0).is_err());
}

#[test]
fn dynamics_open_backdoor_and_cyclic_undetermined() {
    // OpenBackdoor: Z -> X, Z -> Y, X -> Y, adjusted_for = {W} (misses Z!)
    let mut s = State::default();
    for e in ["X", "Y", "Z", "W"] {
        apply_evs(&mut s, vec![Event::Entity(ent(e))]);
    }
    apply_evs(
        &mut s,
        vec![
            Event::Statement(stmt("s1", "X causes Y")),
            Event::Statement(stmt("s2", "Z causes X")),
            Event::Statement(stmt("s3", "Z causes Y")),
            Event::Link(Link {
                id: LinkId("l1".into()),
                src: EntityId("X".into()),
                dst: EntityId("Y".into()),
                family: LinkFamily::Causes,
                label: "c".into(),
                statement: StatementId("s1".into()),
            }),
            Event::Link(Link {
                id: LinkId("l2".into()),
                src: EntityId("Z".into()),
                dst: EntityId("X".into()),
                family: LinkFamily::Causes,
                label: "c".into(),
                statement: StatementId("s2".into()),
            }),
            Event::Link(Link {
                id: LinkId("l3".into()),
                src: EntityId("Z".into()),
                dst: EntityId("Y".into()),
                family: LinkFamily::Causes,
                label: "c".into(),
                statement: StatementId("s3".into()),
            }),
            Event::Frame(EpistemicFrame {
                statement: StatementId("s1".into()),
                design: EvidenceDesign::QuasiExperimental,
                incentive: Incentive::Unknown,
                selection: BTreeSet::new(),
                adjusted_for: BTreeSet::from([EntityId("W".into())]),
            }),
        ],
    );
    let f1 = dynamics::audit_dynamics(&s, None);
    assert!(f1.iter().any(|f| f.kind == CausalAuditKind::OpenBackdoor));

    // Add Y -> X feedback cycle -> must emit CyclicUndetermined instead of DAG Bayes-Ball!
    apply_evs(
        &mut s,
        vec![
            Event::Statement(stmt("s4", "Y causes X")),
            Event::Link(Link {
                id: LinkId("l4".into()),
                src: EntityId("Y".into()),
                dst: EntityId("X".into()),
                family: LinkFamily::Causes,
                label: "c".into(),
                statement: StatementId("s4".into()),
            }),
        ],
    );
    let f2 = dynamics::audit_dynamics(&s, None);
    assert!(
        f2.iter()
            .any(|f| f.kind == CausalAuditKind::CyclicUndetermined)
    );
}

#[test]
fn manifold_clamps_grid_to_41_rejects_bad_bounds_and_detects_infeasible() {
    let mut s = State::default();
    let q = InquiryId("qi".into());
    let o1 = ItemId("o1".into());
    let c1 = ItemId("c1".into());
    apply_evs(
        &mut s,
        vec![
            Event::InquiryOpen(InquiryOpen {
                id: q.clone(),
                title: "I".into(),
                question: "Q".into(),
                lens: "decide".into(),
            }),
            Event::Item(Item {
                id: o1.clone(),
                inquiry: q.clone(),
                slot: "option".into(),
                text: "O1".into(),
                parent: None,
                statements: vec![],
            }),
            Event::Item(Item {
                id: c1.clone(),
                inquiry: q.clone(),
                slot: "criterion".into(),
                text: "MinVal".into(),
                parent: None,
                statements: vec![],
            }),
            Event::Criterion(Criterion {
                item: c1.clone(),
                weight: 1.0,
                direction: Direction::AtLeast { limit: 100.0 },
                unit: None,
            }),
        ],
    );
    // Bad bounds rejected
    assert!(
        manifold::sweep_manifold_2d(
            &s,
            &q,
            &AxisSpec {
                option: o1.clone(),
                criterion: c1.clone(),
                lo: 10.0,
                hi: 5.0,
                steps: 5
            },
            &AxisSpec {
                option: o1.clone(),
                criterion: c1.clone(),
                lo: 1.0,
                hi: 2.0,
                steps: 5
            },
        )
        .is_err()
    );

    // Below hard AtLeast 100 -> all Infeasible, and grid 99 clamped to 41!
    let res = manifold::sweep_manifold_2d(
        &s,
        &q,
        &AxisSpec {
            option: o1.clone(),
            criterion: c1.clone(),
            lo: 1.0,
            hi: 10.0,
            steps: 99,
        },
        &AxisSpec {
            option: o1,
            criterion: c1,
            lo: 1.0,
            hi: 10.0,
            steps: 3,
        },
    )
    .unwrap();
    assert_eq!(res.x_axis.steps, 41);
    assert_eq!(res.grid[0][0], CellRegime::Infeasible);
}

#[test]
fn sheaf_tarski_equal_relation_tightens_both_sides_and_converges() {
    let cells = vec![
        LatticeCell {
            label: "x".into(),
            interval: LatticeInterval::Range { lo: 10.0, hi: 50.0 },
            statement: Some(StatementId("sx".into())),
        },
        LatticeCell {
            label: "y".into(),
            interval: LatticeInterval::Range { lo: 20.0, hi: 30.0 },
            statement: Some(StatementId("sy".into())),
        },
    ];
    let res = sheaf::tarski_tighten(&cells, &[LatticeRelation::Equal { a: 0, b: 1 }], 16);
    assert!(res.converged);
    assert!(res.clashes.is_empty());
    assert_eq!(res.cells[0], LatticeInterval::Range { lo: 20.0, hi: 30.0 });
    assert_eq!(res.cells[1], LatticeInterval::Range { lo: 20.0, hi: 30.0 });
}

#[test]
fn sheaf_tarski_slack_tolerance_prevents_fp_noise_false_clash() {
    let a = LatticeInterval::Range {
        lo: 1.0,
        hi: 1.0 + 1e-12,
    };
    let b = LatticeInterval::Range {
        lo: 1.0 + 5e-12,
        hi: 2.0,
    };
    assert_ne!(a.meet(b), LatticeInterval::Empty);
}

#[test]
fn scale_audit_vault_silent_when_part_of_bridge_exists() {
    let mut s = State::default();
    apply_evs(
        &mut s,
        vec![
            Event::Entity(ent("micro_e")),
            Event::Entity(ent("macro_e")),
            Event::ScaleAnchor(ScaleAnchor {
                entity: EntityId("micro_e".into()),
                level: ScaleLevel::Micro,
            }),
            Event::ScaleAnchor(ScaleAnchor {
                entity: EntityId("macro_e".into()),
                level: ScaleLevel::Macro,
            }),
            Event::Statement(stmt("s1", "micro part of macro")),
            Event::Statement(stmt("s2", "micro drives macro")),
            Event::Link(Link {
                id: LinkId("lp".into()),
                src: EntityId("micro_e".into()),
                dst: EntityId("macro_e".into()),
                family: LinkFamily::PartOf,
                label: "part".into(),
                statement: StatementId("s1".into()),
            }),
            Event::Link(Link {
                id: LinkId("lc".into()),
                src: EntityId("micro_e".into()),
                dst: EntityId("macro_e".into()),
                family: LinkFamily::Causes,
                label: "drives".into(),
                statement: StatementId("s2".into()),
            }),
        ],
    );
    let findings = scale::audit_vault(&s, None);
    assert!(
        !findings
            .iter()
            .any(|f| f.code == AuditCode::ScaleBridgeMissing)
    );
}

#[test]
fn scale_stock_flow_bridge_handles_revaluation_and_interval_uncertainty() {
    let iv = |v: f64| Interval { lo: v, hi: v };
    // Balanced with revaluation (+15)
    assert!(
        scale::audit_stock_flow_bridge(
            iv(100.0),
            iv(145.0),
            iv(50.0),
            iv(20.0),
            Some(iv(15.0)),
            vec![]
        )
        .is_none()
    );
    // Wide interval covering 0 residual passes without false positive
    let wide_close = Interval {
        lo: 125.0,
        hi: 140.0,
    };
    assert!(
        scale::audit_stock_flow_bridge(iv(100.0), wide_close, iv(50.0), iv(20.0), None, vec![])
            .is_none()
    );
}

#[test]
fn dynamics_delay_oscillation_damped_vs_divergent_and_silent_without_adjustment() {
    let mut s = State::default();
    apply_evs(
        &mut s,
        vec![Event::Entity(ent("A")), Event::Entity(ent("B"))],
    );
    apply_evs(
        &mut s,
        vec![
            Event::Statement(stmt("sdamp", "damped")),
            Event::Statement(stmt("sdiv", "divergent")),
            Event::Statement(stmt("snoadj", "no adjustment")),
            Event::HyperLink(HyperLink {
                id: HyperLinkId("h_damp".into()),
                family: LinkFamily::Causes,
                combinator: HyperCombinator::AnyOf,
                members: BTreeSet::from([
                    HyperMember {
                        role: HyperRole::Cause,
                        entity: EntityId("A".into()),
                    },
                    HyperMember {
                        role: HyperRole::Effect,
                        entity: EntityId("B".into()),
                    },
                ]),
                polarity: Some(Polarity::Inhibits),
                guard: RegimeGuard::default(),
                dynamics: Some(TemporalDynamics {
                    lag: Some(SecondsRange {
                        lo: 50 * 86_400,
                        hi: 60 * 86_400,
                        raw: "50..60d".into(),
                    }),
                    adjustment: Some(SecondsRange {
                        lo: 100 * 86_400,
                        hi: 100 * 86_400,
                        raw: "100d".into(),
                    }),
                }),
                refines: None,
                label: "damped_loop".into(),
                statement: StatementId("sdamp".into()),
            }),
            Event::HyperLink(HyperLink {
                id: HyperLinkId("h_div".into()),
                family: LinkFamily::Causes,
                combinator: HyperCombinator::AnyOf,
                members: BTreeSet::from([
                    HyperMember {
                        role: HyperRole::Cause,
                        entity: EntityId("A".into()),
                    },
                    HyperMember {
                        role: HyperRole::Effect,
                        entity: EntityId("B".into()),
                    },
                ]),
                polarity: Some(Polarity::Inhibits),
                guard: RegimeGuard::default(),
                dynamics: Some(TemporalDynamics {
                    lag: Some(SecondsRange {
                        lo: 200 * 86_400,
                        hi: 220 * 86_400,
                        raw: "200..220d".into(),
                    }),
                    adjustment: Some(SecondsRange {
                        lo: 100 * 86_400,
                        hi: 100 * 86_400,
                        raw: "100d".into(),
                    }),
                }),
                refines: None,
                label: "divergent_loop".into(),
                statement: StatementId("sdiv".into()),
            }),
            Event::HyperLink(HyperLink {
                id: HyperLinkId("h_noadj".into()),
                family: LinkFamily::Causes,
                combinator: HyperCombinator::AnyOf,
                members: BTreeSet::from([
                    HyperMember {
                        role: HyperRole::Cause,
                        entity: EntityId("A".into()),
                    },
                    HyperMember {
                        role: HyperRole::Effect,
                        entity: EntityId("B".into()),
                    },
                ]),
                polarity: Some(Polarity::Inhibits),
                guard: RegimeGuard::default(),
                dynamics: Some(TemporalDynamics {
                    lag: Some(SecondsRange {
                        lo: 200 * 86_400,
                        hi: 220 * 86_400,
                        raw: "200..220d".into(),
                    }),
                    adjustment: None,
                }),
                refines: None,
                label: "no_adj".into(),
                statement: StatementId("snoadj".into()),
            }),
        ],
    );
    let fs = dynamics::audit_dynamics(&s, None);
    assert!(
        fs.iter()
            .any(|f| f.statement == StatementId("sdamp".into()) && f.message.contains("damped"))
    );
    assert!(
        fs.iter()
            .any(|f| f.statement == StatementId("sdiv".into()) && f.message.contains("divergent"))
    );
    assert!(
        !fs.iter()
            .any(|f| f.statement == StatementId("snoadj".into()))
    );
}

#[test]
fn manifold_contested_corridor_and_unknown_inquiry_error() {
    let mut s = State::default();
    let q = InquiryId("qc".into());
    let o1 = ItemId("o1".into());
    let o2 = ItemId("o2".into());
    let c1 = ItemId("c1".into());
    let c2 = ItemId("c2".into());
    apply_evs(
        &mut s,
        vec![
            Event::InquiryOpen(InquiryOpen {
                id: q.clone(),
                title: "C".into(),
                question: "Q".into(),
                lens: "decide".into(),
            }),
            Event::Item(Item {
                id: o1.clone(),
                inquiry: q.clone(),
                slot: "option".into(),
                text: "A".into(),
                parent: None,
                statements: vec![],
            }),
            Event::Item(Item {
                id: o2.clone(),
                inquiry: q.clone(),
                slot: "option".into(),
                text: "B".into(),
                parent: None,
                statements: vec![],
            }),
            Event::Item(Item {
                id: c1.clone(),
                inquiry: q.clone(),
                slot: "criterion".into(),
                text: "X".into(),
                parent: None,
                statements: vec![],
            }),
            Event::Item(Item {
                id: c2.clone(),
                inquiry: q.clone(),
                slot: "criterion".into(),
                text: "Y".into(),
                parent: None,
                statements: vec![],
            }),
            Event::Criterion(Criterion {
                item: c1.clone(),
                weight: 1.0,
                direction: Direction::HigherBetter,
                unit: None,
            }),
            Event::Criterion(Criterion {
                item: c2.clone(),
                weight: 1.0,
                direction: Direction::HigherBetter,
                unit: None,
            }),
            // Wide overlapping interval on o2.c2 creates Contested corridor across sweep!
            Event::Cell(Cell {
                option: o1.clone(),
                criterion: c2.clone(),
                value: CellValue::Measure {
                    lo: 5.0,
                    hi: 5.0,
                    unit: None,
                },
                statement: None,
            }),
            Event::Cell(Cell {
                option: o2.clone(),
                criterion: c2.clone(),
                value: CellValue::Measure {
                    lo: 1.0,
                    hi: 9.0,
                    unit: None,
                },
                statement: None,
            }),
        ],
    );
    let res = manifold::sweep_manifold_2d(
        &s,
        &q,
        &AxisSpec {
            option: o1.clone(),
            criterion: c1.clone(),
            lo: 4.0,
            hi: 6.0,
            steps: 5,
        },
        &AxisSpec {
            option: o2.clone(),
            criterion: c1.clone(),
            lo: 4.0,
            hi: 6.0,
            steps: 5,
        },
    )
    .unwrap();
    assert!(res.contested_cells > 0);
    assert!(
        manifold::sweep_manifold_2d(
            &s,
            &InquiryId("missing".into()),
            &AxisSpec {
                option: o1,
                criterion: c1.clone(),
                lo: 1.0,
                hi: 2.0,
                steps: 3
            },
            &AxisSpec {
                option: o2,
                criterion: c1,
                lo: 1.0,
                hi: 2.0,
                steps: 3
            },
        )
        .is_err()
    );
}
