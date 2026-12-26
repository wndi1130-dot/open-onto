#![forbid(unsafe_code)]

use onto_core::{
    model::*,
    state,
    store::{Store, StoreError, sha256_hex},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

fn tmp_dir(tag: &str) -> PathBuf {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let p = std::env::temp_dir().join(format!(
        "onto-v20-replay-{tag}-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&p).unwrap();
    p
}

fn copy_fixture(tag: &str, raw: &str) -> PathBuf {
    let dir = tmp_dir(tag);
    fs::create_dir_all(dir.join("ledger")).unwrap();
    fs::write(dir.join("ledger/events.jsonl"), raw).unwrap();
    dir
}

#[test]
fn replays_committed_ledger_v1_fixture() {
    let dir = copy_fixture("v1", include_str!("fixtures/ledger_v1.jsonl"));
    let store = Store::open_existing(&dir).unwrap();
    let st = store.load_state().unwrap();
    assert!(st.inquiries.contains_key(&InquiryId("inq_v1".into())));
    assert!(st.statements.contains_key(&StatementId("st_v1_1".into())));
    assert_eq!(st.links.len(), 1);
    assert!(store.has_inquiry(&InquiryId("inq_v1".into())).unwrap());
    assert_eq!(store.total_statement_count(None).unwrap(), 1);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn replays_committed_ledger_v2_fixture_with_historical_resolution() {
    // L3: historical v2 Resolve must replay even without live numeric candidate matching.
    let dir = copy_fixture("v2", include_str!("fixtures/ledger_v2.jsonl"));
    let store = Store::open_existing(&dir).unwrap();
    let st = store.load_state().unwrap();
    assert!(st.inquiries.contains_key(&InquiryId("inq_v2".into())));
    assert!(st.expects.contains_key(&ExpectId("exp_v2_1".into())));
    assert!(st.resolutions.contains_key(&ExpectId("exp_v2_1".into())));
    assert_eq!(
        st.link_attrs
            .get(&LinkId("l_v2_1".into()))
            .and_then(|a| a.polarity),
        Some(Polarity::Promotes)
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn event_min_version_tracks_v1_v2_v3_accurately() {
    let st_ev = Event::Statement(Statement {
        id: StatementId("s1".into()),
        basis: Basis::Reported,
        modality: Modality::Asserted,
        text: "t".into(),
        speaker: None,
        qualifiers: BTreeMap::new(),
        valid_from: None,
        valid_to: None,
        evidence: vec![],
        support_sets: vec![],
    });
    assert_eq!(st_ev.min_version(), 1);

    let la_ev = Event::LinkAttr(LinkAttr {
        link: LinkId("l1".into()),
        polarity: Some(Polarity::Promotes),
        note: None,
    });
    assert_eq!(la_ev.min_version(), 2);

    let hyp_ev = Event::HyperLink(HyperLink {
        id: HyperLinkId("h1".into()),
        family: LinkFamily::Causes,
        combinator: HyperCombinator::AllOf,
        members: BTreeSet::new(),
        polarity: Some(Polarity::Promotes),
        guard: RegimeGuard::default(),
        dynamics: None,
        refines: None,
        label: "c".into(),
        statement: StatementId("s1".into()),
    });
    assert_eq!(hyp_ev.min_version(), 3);

    let meas_ev = Event::Measurement(Measurement {
        id: MeasurementId("m1".into()),
        statement: StatementId("s1".into()),
        entity: EntityId("e1".into()),
        metric: "m".into(),
        kind: QuantityKind::Stock { at: None },
        raw: "10".into(),
        lo: 10.0,
        hi: 10.0,
        unit: "1".into(),
        basis: None,
        net_of: BTreeSet::new(),
        surrogate_of: None,
        per_denominator: None,
        cue: None,
        lineage: None,
        period_grounded: true,
        period_note: None,
    });
    assert_eq!(meas_ev.min_version(), 3);

    let frm_ev = Event::Frame(EpistemicFrame {
        statement: StatementId("s1".into()),
        design: EvidenceDesign::Randomized,
        incentive: Incentive::Disinterested,
        selection: BTreeSet::new(),
        adjusted_for: BTreeSet::new(),
    });
    assert_eq!(frm_ev.min_version(), 3);

    let scale_ev = Event::ScaleAnchor(ScaleAnchor {
        entity: EntityId("e1".into()),
        level: ScaleLevel::Macro,
    });
    assert_eq!(scale_ev.min_version(), 3);

    let v2_lens = Lens::load_from_dir(None, "finance").unwrap();
    let snap_ev = Event::LensSnapshot {
        inquiry: InquiryId("q".into()),
        lens: v2_lens,
    };
    assert_eq!(snap_ev.min_version(), 3);
}

#[test]
fn l4_future_ledger_version_is_rejected_without_truncating_file() {
    let dir = copy_fixture("future", include_str!("fixtures/ledger_v1.jsonl"));
    let ledger = dir.join("ledger/events.jsonl");
    let future_line = r#"{"v":99,"id":"b_future","at":1900000000000,"actor":{"by":"human"},"events":[{"t":"future_thing","d":{}}]}"#;
    {
        let mut f = fs::OpenOptions::new().append(true).open(&ledger).unwrap();
        writeln!(f, "{future_line}").unwrap();
    }
    let before = fs::read(&ledger).unwrap();
    let Err(err) = Store::open_existing(&dir) else {
        panic!("must fail on v99");
    };
    assert!(
        matches!(
            err,
            StoreError::Apply(state::ApplyError::UnsupportedVersion(99))
        ),
        "expected UnsupportedVersion(99), got {err:?}"
    );
    // L4: salvage_torn_tail MUST NOT truncate future-version lines!
    let after = fs::read(&ledger).unwrap();
    assert_eq!(before, after, "future version batch was truncated!");
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn torn_tail_still_salvages_corrupt_partial_line() {
    let dir = copy_fixture("torn", include_str!("fixtures/ledger_v1.jsonl"));
    let ledger = dir.join("ledger/events.jsonl");
    {
        let mut f = fs::OpenOptions::new().append(true).open(&ledger).unwrap();
        f.write_all(b"{\"v\":3,\"id\":\"partial_torn").unwrap();
    }
    // Read-only open_existing refuses to mutate torn tail; writable Store::open salvages it cleanly.
    assert!(Store::open_existing(&dir).is_err());
    let store = Store::open(&dir).unwrap();
    let st = store.load_state().unwrap();
    assert!(st.inquiries.contains_key(&InquiryId("inq_v1".into())));
    let content = fs::read_to_string(&ledger).unwrap();
    assert!(!content.contains("partial_torn"));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn l3_write_time_resolution_checks_candidates_while_replay_allows_historical() {
    let dir = tmp_dir("l3_write");
    let store = Store::open(&dir).unwrap();
    let exp = Expect {
        id: ExpectId("exp_1".into()),
        target_kind: ExpectKind::NumericRange,
        spec: "Alpha|rate|5..10".into(),
        p: 0.7,
        horizon: Some(PartialDate("2035".into())),
        source_clusters: vec!["src1.invalid".into()],
        by_finding: None,
    };
    store
        .append_fast(&[Batch {
            v: LEDGER_VERSION,
            id: BatchId("b1".into()),
            at: Ts(100),
            actor: Actor::Human,
            events: vec![Event::Expect(exp)],
        }])
        .unwrap();

    // Writing an unbacked automated resolve must fail write-time validation (while replay allows historical)
    let bad_resolve = Batch {
        v: LEDGER_VERSION,
        id: BatchId("b2".into()),
        at: Ts(200),
        actor: Actor::Engine,
        events: vec![Event::Resolve(Resolve {
            expect: ExpectId("exp_1".into()),
            outcome: true,
            note: "no candidate exists".into(),
            evidence_clusters: vec!["nonexistent.invalid".into()],
        })],
    };
    assert!(store.append_fast(&[bad_resolve]).is_err());

    // Direct admit by automated actor also rejects mismatched candidate
    let st = store.load_state().unwrap();
    let adm = state::admit(
        &st,
        &BTreeMap::new(),
        &Actor::Engine,
        Event::Resolve(Resolve {
            expect: ExpectId("exp_1".into()),
            outcome: true,
            note: "no candidate".into(),
            evidence_clusters: vec!["nonexistent.invalid".into()],
        }),
    );
    assert!(matches!(adm, Admission::Reject(_)));
    let _ = fs::remove_dir_all(dir);
}

fn snapshot_v20(path: &std::path::Path) -> Vec<Vec<String>> {
    let c = rusqlite::Connection::open(path.join(".onto/index.sqlite")).unwrap();
    let mut ret = Vec::new();
    for table in [
        "meta",
        "fts_docs",
        "entity_links",
        "hyper_member",
        "inquiry_ids",
        "lens_hints",
        "fact",
    ] {
        let mut stmt = c.prepare(&format!("SELECT * FROM {table}")).unwrap();
        let n = stmt.column_count();
        let mut rows = stmt
            .query_map([], |r| {
                Ok((0..n)
                    .map(|i| format!("{:?}", r.get_ref(i).unwrap()))
                    .collect::<Vec<_>>()
                    .join("|"))
            })
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        rows.sort();
        ret.push(rows);
    }
    ret
}

#[test]
fn schema_6_incremental_tail_matches_full_rebuild_for_all_v20_events() {
    let dir = tmp_dir("schema6");
    let store = Store::open(&dir).unwrap();
    let lens = Lens::load_from_dir(None, "finance").unwrap();
    let mut batches = vec![Batch {
        v: LEDGER_VERSION,
        id: BatchId("b0".into()),
        at: Ts(1),
        actor: Actor::Human,
        events: vec![
            Event::InquiryOpen(InquiryOpen {
                id: InquiryId("q1".into()),
                title: "Q".into(),
                question: "Test?".into(),
                lens: lens.name.clone(),
            }),
            Event::LensSnapshot {
                inquiry: InquiryId("q1".into()),
                lens,
            },
        ],
    }];

    for i in 0..80 {
        let e1 = EntityId(format!("e{}", i % 15));
        let e2 = EntityId(format!("e{}", (i + 1) % 15));
        let e3 = EntityId(format!("e{}", (i + 2) % 15));
        let sid = StatementId(format!("s{i}"));
        let evs = vec![
            Event::Entity(Entity {
                id: e1.clone(),
                name: format!("Ent{}", i % 15),
                kind: "concept".into(),
                context: None,
                aliases: vec![],
                external_ids: BTreeMap::new(),
            }),
            Event::Entity(Entity {
                id: e2.clone(),
                name: format!("Ent{}", (i + 1) % 15),
                kind: "concept".into(),
                context: None,
                aliases: vec![],
                external_ids: BTreeMap::new(),
            }),
            Event::Entity(Entity {
                id: e3.clone(),
                name: format!("Ent{}", (i + 2) % 15),
                kind: "concept".into(),
                context: None,
                aliases: vec![],
                external_ids: BTreeMap::new(),
            }),
            Event::Statement(Statement {
                id: sid.clone(),
                basis: Basis::Reported,
                modality: Modality::Asserted,
                text: format!("Signal {i} connects entities."),
                speaker: None,
                qualifiers: BTreeMap::new(),
                valid_from: None,
                valid_to: None,
                evidence: vec![],
                support_sets: vec![],
            }),
            Event::Attach {
                inquiry: InquiryId("q1".into()),
                statement: sid.clone(),
                attached: true,
            },
            Event::HyperLink(HyperLink {
                id: HyperLinkId(format!("h{i}")),
                family: LinkFamily::Causes,
                combinator: HyperCombinator::AllOf,
                members: BTreeSet::from([
                    HyperMember {
                        role: HyperRole::Cause,
                        entity: e1.clone(),
                    },
                    HyperMember {
                        role: HyperRole::Condition,
                        entity: e2.clone(),
                    },
                    HyperMember {
                        role: HyperRole::Effect,
                        entity: e3.clone(),
                    },
                ]),
                polarity: Some(Polarity::Promotes),
                guard: RegimeGuard::default(),
                dynamics: None,
                refines: None,
                label: "joint".into(),
                statement: sid.clone(),
            }),
            Event::Measurement(Measurement {
                id: MeasurementId(format!("m{i}")),
                statement: sid.clone(),
                entity: e1.clone(),
                metric: "cap".into(),
                kind: QuantityKind::Stock {
                    at: Some(PartialDate("2026".into())),
                },
                raw: "$10M".into(),
                lo: 10e6,
                hi: 10e6,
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
            Event::Frame(EpistemicFrame {
                statement: sid.clone(),
                design: EvidenceDesign::Observational,
                incentive: Incentive::Disinterested,
                selection: BTreeSet::new(),
                adjusted_for: BTreeSet::new(),
            }),
            Event::ScaleAnchor(ScaleAnchor {
                entity: e1,
                level: match i % 3 {
                    0 => ScaleLevel::Macro,
                    1 => ScaleLevel::Meso,
                    _ => ScaleLevel::Micro,
                },
            }),
        ];
        batches.push(Batch {
            v: LEDGER_VERSION,
            id: BatchId(format!("b{}", i + 1)),
            at: Ts((i + 2) as i64),
            actor: Actor::Human,
            events: evs,
        });
    }

    store.append_fast(&batches[..65]).unwrap();
    // Append last 16 directly to ledger file to exercise tail catch-up
    let mut tail = Vec::new();
    for b in &batches[65..] {
        serde_json::to_writer(&mut tail, b).unwrap();
        tail.push(b'\n');
    }
    fs::OpenOptions::new()
        .append(true)
        .open(dir.join("ledger/events.jsonl"))
        .unwrap()
        .write_all(&tail)
        .unwrap();

    let opened = Store::open_existing(&dir).unwrap();
    assert!(opened.has_inquiry(&InquiryId("q1".into())).unwrap());
    assert_eq!(
        opened
            .total_statement_count(Some(&InquiryId("q1".into())))
            .unwrap(),
        80
    );
    let before = snapshot_v20(&dir);
    let rebuilt = store.rebuild_index().unwrap();
    assert_eq!(rebuilt.hyperlinks.len(), 80);
    assert_eq!(rebuilt.measurements.len(), 80);
    assert_eq!(rebuilt.frames.len(), 80);
    assert_eq!(rebuilt.scales.len(), 15);
    assert_eq!(before, snapshot_v20(&dir));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn overlaps_generated_fast_path_and_lens_hint_detection() {
    let dir = tmp_dir("overlap");
    let store = Store::open(&dir).unwrap();
    let lens = Lens::load_from_dir(None, "explore").unwrap();
    let hint = lens.prompt_hint.clone();
    store
        .append_fast(&[Batch {
            v: LEDGER_VERSION,
            id: BatchId("b1".into()),
            at: Ts(1),
            actor: Actor::Human,
            events: vec![
                Event::InquiryOpen(InquiryOpen {
                    id: InquiryId("q".into()),
                    title: "T".into(),
                    question: "Q?".into(),
                    lens: lens.name.clone(),
                }),
                Event::LensSnapshot {
                    inquiry: InquiryId("q".into()),
                    lens,
                },
            ],
        }])
        .unwrap();

    // Short text < 40 chars takes fast path and returns false
    assert!(
        !store
            .overlaps_generated("short note under forty chars")
            .unwrap()
    );
    // Exact copy of >=40 chars from lens prompt_hint is flagged
    if hint.chars().count() >= 40 {
        assert!(store.overlaps_generated(&hint).unwrap());
    }
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn frozen_composed_lens_snapshot_replays_without_lenses_directory() {
    let dir = tmp_dir("frozen_lens");
    let store = Store::open(&dir).unwrap();
    let composed = Lens::load_from_dir(None, "strategy+finance").unwrap();
    let title_orig = composed.title.clone();
    let body = "Test source";
    store.write_raw(body.as_bytes(), body).unwrap();
    store
        .append_fast(&[Batch {
            v: LEDGER_VERSION,
            id: BatchId("b1".into()),
            at: Ts(1),
            actor: Actor::Human,
            events: vec![
                Event::InquiryOpen(InquiryOpen {
                    id: InquiryId("qc".into()),
                    title: "Composed".into(),
                    question: "Test?".into(),
                    lens: composed.name.clone(),
                }),
                Event::LensSnapshot {
                    inquiry: InquiryId("qc".into()),
                    lens: composed,
                },
                Event::Source(Source {
                    id: SourceId("src1".into()),
                    origin: Origin::Web,
                    uri: "https://example.org/a".into(),
                    title: "A".into(),
                    published: None,
                    retrieved_at: Ts(1),
                    raw_sha256: sha256_hex(body.as_bytes()),
                    text_sha256: sha256_hex(body.as_bytes()),
                    extractor: "plain".into(),
                    supersedes: None,
                }),
            ],
        }])
        .unwrap();
    let reopened = Store::open_existing(&dir).unwrap().load_state().unwrap();
    let resolved = onto_core::lens::for_inquiry(&reopened, &InquiryId("qc".into()));
    assert_eq!(resolved.name, "strategy+finance");
    assert_eq!(resolved.title, title_orig);
    assert_eq!(resolved.lens_schema, 2);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn check_event_rejects_invalid_v20_events() {
    // Empty HyperLink members
    let empty_h = Event::HyperLink(HyperLink {
        id: HyperLinkId("h_bad".into()),
        family: LinkFamily::Causes,
        combinator: HyperCombinator::AllOf,
        members: BTreeSet::new(),
        polarity: None,
        guard: RegimeGuard::default(),
        dynamics: None,
        refines: None,
        label: "c".into(),
        statement: StatementId("s1".into()),
    });
    assert!(state::check_event(&empty_h).is_err());

    // HyperLink > 16 members
    let mut big = BTreeSet::new();
    big.insert(HyperMember {
        role: HyperRole::Effect,
        entity: EntityId("eff".into()),
    });
    for i in 0..17 {
        big.insert(HyperMember {
            role: HyperRole::Cause,
            entity: EntityId(format!("e{i}")),
        });
    }
    let big_h = Event::HyperLink(HyperLink {
        id: HyperLinkId("h_big".into()),
        family: LinkFamily::Causes,
        combinator: HyperCombinator::AllOf,
        members: big,
        polarity: None,
        guard: RegimeGuard::default(),
        dynamics: None,
        refines: None,
        label: "c".into(),
        statement: StatementId("s1".into()),
    });
    assert!(state::check_event(&big_h).is_err());

    // Measurement with lo > hi or NaN
    let bad_m = Event::Measurement(Measurement {
        id: MeasurementId("m_bad".into()),
        statement: StatementId("s1".into()),
        entity: EntityId("e1".into()),
        metric: "m".into(),
        kind: QuantityKind::Stock { at: None },
        raw: "10".into(),
        lo: 20.0,
        hi: 10.0,
        unit: "USD".into(),
        basis: None,
        net_of: BTreeSet::new(),
        surrogate_of: None,
        per_denominator: None,
        cue: None,
        lineage: None,
        period_grounded: true,
        period_note: None,
    });
    assert!(state::check_event(&bad_m).is_err());

    let nan_m = Event::Measurement(Measurement {
        id: MeasurementId("m_nan".into()),
        statement: StatementId("s1".into()),
        entity: EntityId("e1".into()),
        metric: "m".into(),
        kind: QuantityKind::Stock { at: None },
        raw: "10".into(),
        lo: f64::NAN,
        hi: 10.0,
        unit: "USD".into(),
        basis: None,
        net_of: BTreeSet::new(),
        surrogate_of: None,
        per_denominator: None,
        cue: None,
        lineage: None,
        period_grounded: true,
        period_note: None,
    });
    assert!(state::check_event(&nan_m).is_err());
}

#[test]
fn mixed_v1_v2_v3_batches_replay_cleanly_in_one_ledger() {
    let dir = tmp_dir("mixed_v123");
    fs::create_dir_all(dir.join("ledger")).unwrap();
    let combined = format!(
        "{}{}",
        include_str!("fixtures/ledger_v1.jsonl"),
        include_str!("fixtures/ledger_v2.jsonl")
    );
    fs::write(dir.join("ledger/events.jsonl"), combined).unwrap();
    let store = Store::open_existing(&dir).unwrap();
    store
        .append_fast(&[Batch {
            v: LEDGER_VERSION,
            id: BatchId("b_v3_001".into()),
            at: Ts(1_760_000_000_000),
            actor: Actor::Human,
            events: vec![
                Event::ScaleAnchor(ScaleAnchor {
                    entity: EntityId("e_v1_a".into()),
                    level: ScaleLevel::Macro,
                }),
                Event::Frame(EpistemicFrame {
                    statement: StatementId("st_v2_1".into()),
                    design: EvidenceDesign::QuasiExperimental,
                    incentive: Incentive::Disinterested,
                    selection: BTreeSet::new(),
                    adjusted_for: BTreeSet::new(),
                }),
            ],
        }])
        .unwrap();
    let st = Store::open_existing(&dir).unwrap().load_state().unwrap();
    assert!(st.inquiries.contains_key(&InquiryId("inq_v1".into())));
    assert!(st.inquiries.contains_key(&InquiryId("inq_v2".into())));
    assert_eq!(
        st.scales.get(&EntityId("e_v1_a".into())),
        Some(&ScaleLevel::Macro)
    );
    assert_eq!(
        st.frames
            .get(&StatementId("st_v2_1".into()))
            .map(|f| f.design),
        Some(EvidenceDesign::QuasiExperimental)
    );
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn state_fold_updates_scale_anchor_and_frame_last_write_wins() {
    let mut s = State::default();
    state::apply(
        &mut s,
        &Batch {
            v: LEDGER_VERSION,
            id: BatchId("b1".into()),
            at: Ts(1),
            actor: Actor::Human,
            events: vec![
                Event::ScaleAnchor(ScaleAnchor {
                    entity: EntityId("e1".into()),
                    level: ScaleLevel::Micro,
                }),
                Event::ScaleAnchor(ScaleAnchor {
                    entity: EntityId("e1".into()),
                    level: ScaleLevel::Macro,
                }),
            ],
        },
    )
    .unwrap();
    assert_eq!(
        s.scales.get(&EntityId("e1".into())),
        Some(&ScaleLevel::Macro)
    );
}

#[test]
fn check_event_accepts_valid_hyperlink_at_least_and_rejects_bad_k() {
    let ok = Event::HyperLink(HyperLink {
        id: HyperLinkId("h_ok".into()),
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
                entity: EntityId("d".into()),
            },
        ]),
        polarity: Some(Polarity::Promotes),
        guard: RegimeGuard::default(),
        dynamics: None,
        refines: None,
        label: "k2".into(),
        statement: StatementId("s1".into()),
    });
    assert!(state::check_event(&ok).is_ok());

    let bad = Event::HyperLink(HyperLink {
        id: HyperLinkId("h_badk".into()),
        family: LinkFamily::Causes,
        combinator: HyperCombinator::AtLeast { min_active: 1 },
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
                entity: EntityId("d".into()),
            },
        ]),
        polarity: Some(Polarity::Promotes),
        guard: RegimeGuard::default(),
        dynamics: None,
        refines: None,
        label: "k1".into(),
        statement: StatementId("s1".into()),
    });
    assert!(state::check_event(&bad).is_err());
}
