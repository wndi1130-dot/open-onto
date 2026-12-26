#![forbid(unsafe_code)]

use onto_core::{
    calib, causal, crux,
    discover::{self, EpistemicTag, Finding},
    diverge, entail, episode, extract, horizon,
    model::*,
    motif, score, sim, state,
    store::{Store, sha256_hex},
    text, units, view, zoom,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
    sync::atomic::{AtomicU64, Ordering},
};

fn batch(n: usize, events: Vec<Event>) -> Batch {
    Batch {
        v: LEDGER_VERSION,
        id: BatchId(n.to_string()),
        at: Ts(n as i64),
        actor: Actor::Human,
        events,
    }
}
fn temp() -> PathBuf {
    static NO: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "onto-v11-{}-{}",
        std::process::id(),
        NO.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&path).unwrap();
    path
}
fn src(name: &str, body: &str) -> Source {
    Source {
        id: SourceId(name.into()),
        origin: Origin::Web,
        uri: format!("https://{name}.invalid/p"),
        title: "blinded-title".into(),
        published: None,
        retrieved_at: Ts(1),
        raw_sha256: sha256_hex(body.as_bytes()),
        text_sha256: sha256_hex(body.as_bytes()),
        extractor: "hidden-model".into(),
        supersedes: None,
    }
}
fn st(id: &str, body: &str) -> Statement {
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
fn evidence(src: &Source, t: &str) -> Evidence {
    Evidence {
        source: src.id.clone(),
        span: Span {
            start: 0,
            end: t.len() as u32,
        },
        quote: t.into(),
        stance: Stance::Supports,
    }
}
fn entity(id: &str) -> Entity {
    Entity {
        id: EntityId(id.into()),
        name: id.into(),
        kind: "concept".into(),
        context: None,
        aliases: vec![],
        external_ids: BTreeMap::new(),
    }
}
fn link(id: &str, a: &str, b: &str) -> Link {
    Link {
        id: LinkId(id.into()),
        src: EntityId(a.into()),
        dst: EntityId(b.into()),
        family: LinkFamily::Causes,
        label: "effect".into(),
        statement: StatementId(id.into()),
    }
}
fn q() -> InquiryId {
    InquiryId("q".into())
}
fn question() -> Event {
    Event::InquiryOpen(InquiryOpen {
        id: q(),
        title: "Field".into(),
        question: "What changes?".into(),
        lens: "explore".into(),
    })
}
fn apply(s: &mut State, events: Vec<Event>) {
    state::apply(s, &batch(1, events)).unwrap()
}

fn named(id: &str, name: &str, context: Option<&str>) -> Entity {
    Entity {
        name: name.into(),
        kind: "place".into(),
        context: context.map(str::to_owned),
        ..entity(id)
    }
}
fn attach(id: &str) -> Event {
    Event::Attach {
        inquiry: q(),
        statement: StatementId(id.into()),
        attached: true,
    }
}

#[test]
fn extract_documents_preserve_context_and_rewrite_mentions() {
    let mut s = State::default();
    for (doc, from, to) in [("d1", "River", "Delta"), ("d2", "DELTA", "Ocean")] {
        let body = format!("{from} feeds {to}.");
        let reply =
            format!("C|1|asserted|-|{body}\nE|{from}|place\nE|{to}|place\nL|{from}|causes|{to}");
        let (raw, bad) = extract::parse_lines(
            &reply,
            &text::sentences(&body),
            &src(doc, &body),
            &body,
            doc,
        );
        assert!(bad.is_empty(), "{bad:?}");
        let mut events = extract::merge_chunks(vec![raw]);
        extract::link_existing_entities(&s, &mut events);
        apply(&mut s, events);
    }
    assert_eq!(s.entities.len(), 3);
    let a = s
        .links
        .values()
        .find(|l| s.entities[&l.src].name == "River")
        .unwrap();
    let b = s
        .links
        .values()
        .find(|l| s.entities[&l.dst].name == "Ocean")
        .unwrap();
    assert_eq!(a.dst, b.src);
    let root = a.dst.clone();
    let mut events = vec![
        Event::Entity(named("new", " Delta ", Some("water"))),
        Event::Mention {
            statement: a.statement.clone(),
            entity: EntityId("new".into()),
        },
    ];
    extract::link_existing_entities(&s, &mut events);
    assert!(
        events
            .iter()
            .any(|e| matches!(e,Event::Mention{entity,..} if *entity==root))
    );
    apply(&mut s, events);
    let mut homonym = vec![Event::Entity(named("homonym", "delta", Some("alphabet")))];
    extract::link_existing_entities(&s, &mut homonym);
    assert!(matches!(&homonym[0],Event::Entity(e) if e.id.as_str()=="homonym"));
    apply(&mut s, homonym);
    let mut uncertain = vec![Event::Entity(named("third", "DELTA", None))];
    extract::link_existing_entities(&s, &mut uncertain);
    assert_eq!(uncertain.len(), 1);
    let mut exact = vec![Event::Entity(named("four", "DELTA", Some("water")))];
    extract::link_existing_entities(&s, &mut exact);
    assert!(exact.is_empty());
}

#[test]
fn multi_source_bridge_beats_repeated_endpoint_sentences_and_origin_needs_no_fold() {
    let dir = temp();
    let store = Store::open(&dir).unwrap();
    let mut events: Vec<_> = ["e0", "e1", "e2", "e3"]
        .into_iter()
        .map(|id| Event::Entity(entity(id)))
        .collect();
    for (doc, body, from, to) in [
        (
            "alpha",
            "Quartz disruptions reduce local output. Quartz hazards persist. Quartz glows. Quartz darkens.",
            "e0",
            "e1",
        ),
        (
            "bridge",
            "An intermediate filter controls throughput.",
            "e1",
            "e2",
        ),
        (
            "omega",
            "Saffron shipments decline. Saffron supply. Saffron stock. Saffron levels.",
            "e2",
            "e3",
        ),
    ] {
        let source = src(doc, body);
        store.write_raw(body.as_bytes(), body).unwrap();
        let mut claim = st(doc, body);
        claim.evidence.push(evidence(&source, body));
        events.extend([
            Event::Source(source),
            Event::Statement(claim),
            Event::Link(link(doc, from, to)),
        ]);
    }
    store.append_fast(&[batch(1, events)]).unwrap();
    let plain = store
        .search_ranked("quartz saffron", 5, false, false)
        .unwrap();
    assert!(
        !plain
            .iter()
            .any(|r| r.source_id.as_ref().is_some_and(|s| s.as_str() == "bridge"))
    );
    let hits = store
        .search_ranked("quartz saffron", 5, false, true)
        .unwrap();
    for id in ["alpha", "bridge", "omega"] {
        assert!(
            hits.iter()
                .any(|r| r.source_id.as_ref().is_some_and(|s| s.as_str() == id)),
            "{hits:?}"
        );
    }
    assert!(
        hits.iter()
            .filter(|h| h.source_id.is_some())
            .all(|h| h.origin == Some(Origin::Web))
    );
    assert_eq!(store.timings().folded_batches, 0);
    for (i, origin) in [Origin::HumanNote, Origin::AgentText, Origin::File]
        .into_iter()
        .enumerate()
    {
        let body = format!("ProvenanceToken{i}.");
        let mut source = src(&format!("s{i}"), &body);
        source.origin = origin;
        store.write_raw(body.as_bytes(), &body).unwrap();
        store
            .append_fast(&[batch(20 + i, vec![Event::Source(source)])])
            .unwrap();
        let hit = store
            .search_ranked(&format!("ProvenanceToken{i}"), 1, false, false)
            .unwrap();
        assert_eq!(hit[0].origin, Some(origin));
    }
    assert_eq!(store.timings().folded_batches, 0);
}

#[test]
fn graph_frontier_is_bounded_at_five_thousand() {
    let store = Store::open(temp()).unwrap();
    let mut events = Vec::new();
    for n in 0..32 {
        events.push(Event::Entity(entity(&format!("hub{n}"))));
    }
    for n in 0..5000 {
        let id = format!("s{n}");
        let leaf = format!("leaf{n}");
        events.extend([
            Event::Statement(st(&id, if n < 32 { "gateway" } else { "background" })),
            Event::Entity(entity(&leaf)),
            Event::Link(link(&id, &format!("hub{}", n % 32), &leaf)),
        ]);
    }
    store.append_fast(&[batch(1, events)]).unwrap();
    let hits = store.search_ranked("gateway", 10, false, true).unwrap();
    assert_eq!(hits.len(), 10);
    assert_eq!(store.timings().graph_nodes, 600);
    assert_eq!(store.timings().folded_batches, 0);
}

#[test]
fn prose_measurements_use_identity_period_metric_dimension_and_basis() {
    let mut s = State::default();
    apply(
        &mut s,
        vec![
            Event::Entity(named("a", "North Grid", None)),
            Event::Entity(named("b", "Grid alias", None)),
            Event::Identity(Identity {
                id: IdentityId("merge".into()),
                a: EntityId("a".into()),
                b: EntityId("b".into()),
                relation: IdentityRelation::SameAs,
                basis: "confirmed".into(),
            }),
        ],
    );
    for (id, node, year, metric, body, basis) in [
        ("y1", "a", "2024", "Output", "134,478.1 MW", "peak"),
        ("y2", "a", "2025", "Output", "145,777.1 MW", "peak"),
        ("other", "b", "2024", "Consumption", "99 MW", "peak"),
        ("unit", "a", "2024", "Output", "1 KRW", "peak"),
        ("unit2", "b", "2024", "Output", "9 USD", "peak"),
        ("different", "b", "2024", "Output", "21 MW", "mean"),
        ("same", "b", "2024", "output", "134478100 kW", "peak"),
        ("bad", "b", "2024", "output", "145,777.1 MW", "peak"),
    ] {
        if id == "bad" {
            assert!(horizon::numeric_conflicts(&s, None).is_empty());
        }
        let mut claim = st(id, body);
        claim.valid_from = Some(PartialDate(year.into()));
        claim.qualifiers.insert("metric".into(), metric.into());
        claim.qualifiers.insert("basis".into(), basis.into());
        apply(
            &mut s,
            vec![Event::Statement(claim), Event::Link(link(id, node, "v"))],
        );
    }
    let found = horizon::horizon(&s, None);
    assert!(found.iter().any(|f| f.axis == "numeric_conflict"
        && f.text.contains("134478.1")
        && f.text.contains("145777.1")
        && f.query.contains("North Grid")));
    assert!(
        crux::cards(&s, None)
            .iter()
            .any(|c| c.open_alternative_slot && c.shared_evidence.len() == 2)
    );
    let times = units::extract_measures("Lead time 19 weeks versus 31 weeks and 148 weeks.");
    assert_eq!(
        times.iter().map(|m| m.value).collect::<Vec<_>>(),
        [19., 31., 148.]
    );
    assert_eq!(
        units::parse_unit("weeks").unwrap(),
        units::parse_unit("week").unwrap()
    );
}

#[test]
fn conflicting_product_inputs_and_distinct_scope_are_visible_without_links() {
    let mut s = State::default();
    apply(
        &mut s,
        vec![Event::Entity(named(
            "metric",
            "Panel assembly lead time",
            None,
        ))],
    );
    for (i, n) in ["134,478.1", "145,777.1"].into_iter().enumerate() {
        let mut c = st(
            &format!("p{i}"),
            &format!("Using {n} MW, {n} MW * 333.44 USD/MW/day * 365 days = 16.4e9 USD"),
        );
        c.text = c.text.replace("Using ", "Using UCAP of ");
        c.qualifiers.insert("unit".into(), "MW".into());
        c.qualifiers.insert("value".into(), n.into());
        apply(&mut s, vec![Event::Statement(c)]);
    }
    for (id, n, basis) in [("a", 19, "release"), ("b", 31, "full process")] {
        let mut c = st(id, &format!("Panel assembly lead time is {n} weeks."));
        c.qualifiers.insert("basis".into(), basis.into());
        apply(&mut s, vec![Event::Statement(c)]);
    }
    let findings = horizon::horizon(&s, None);
    assert!(
        findings
            .iter()
            .any(|f| f.axis == "numeric_conflict" && f.text.contains("145777.1"))
    );
    assert!(findings.iter().any(|f| f.axis == "basis_mismatch"
        && f.text.contains("19 weeks")
        && f.text.contains("31 weeks")));
}

fn signed(s: &mut State, id: &str, a: &str, b: &str, polarity: Option<Polarity>) {
    let body = format!("{a} affects {b}");
    let source = src(id, &body);
    let mut claim = st(id, &body);
    claim.evidence.push(evidence(&source, &body));
    let l = link(id, a, b);
    apply(
        s,
        vec![
            Event::Source(source),
            Event::Statement(claim),
            Event::Link(l.clone()),
            Event::LinkAttr(LinkAttr {
                link: l.id,
                polarity,
                note: None,
            }),
        ],
    );
}
#[test]
fn readable_names_clusters_cycles_and_opposed_paths() {
    use Polarity::*;
    let mut s = State::default();
    for (id, n) in [
        ("raw_a", "Orchard"),
        ("raw_b", "River"),
        ("raw_c", "Salinity"),
        ("raw_d", "Prism"),
        ("raw_e", "Laser"),
    ] {
        apply(&mut s, vec![Event::Entity(named(id, n, None))]);
    }
    signed(&mut s, "one", "raw_a", "raw_b", Some(Promotes));
    signed(&mut s, "two", "raw_b", "raw_c", Some(Promotes));
    signed(&mut s, "other", "raw_d", "raw_e", Some(Promotes));
    let bridges = motif::bisociate(&s, None, 12);
    assert!(
        bridges
            .iter()
            .any(|b| b.left_name == "Orchard" || b.right_name == "Orchard")
    );
    signed(&mut s, "three", "raw_c", "raw_a", Some(Inhibits));
    let r = causal::report(&s);
    assert_eq!(r.cycles[0].len(), 4);
    assert_eq!(r.cycle_details[0].kind, causal::CycleKind::Balancing);
    assert!(
        r.chains
            .iter()
            .any(|p| p.node_names == ["Orchard", "River", "Salinity"]
                && p.independent_clusters == 2
                && p.cluster_labels.len() == 2)
    );
    for (polarity, kind) in [
        (Some(Promotes), causal::CycleKind::Reinforcing),
        (None, causal::CycleKind::Unsigned),
    ] {
        apply(
            &mut s,
            vec![Event::LinkAttr(LinkAttr {
                link: LinkId("three".into()),
                polarity,
                note: None,
            })],
        );
        assert_eq!(causal::report(&s).cycle_details[0].kind, kind);
    }
    signed(&mut s, "direct", "raw_a", "raw_c", Some(Inhibits));
    let p = sim::propagate(&s, "Orchard", "up").unwrap();
    assert!(p.iter().any(|p| p.name == "Salinity"
        && p.crux
        && p.direction == "ambiguous"
        && p.hops == 1
        && p.independent_clusters == 3));
    assert!(
        crux::cards(&s, None)
            .iter()
            .any(|c| c.title.contains("Orchard") && c.title.contains("Salinity"))
    );
    let mut contrast = link("direct", "raw_a", "raw_b");
    contrast.family = LinkFamily::Contrasts;
    apply(&mut s, vec![Event::Link(contrast)]);
    assert!(
        horizon::horizon(&s, None)
            .iter()
            .any(|f| f.axis == "contrast"
                && f.text.contains("Orchard")
                && f.query.contains("River")
                && !f.text.contains("raw_"))
    );
}

#[test]
fn archive_mean_hamming_stable_id_dismissal_and_noncyclic_axes() {
    let raw = |v: &str| Finding::new("leap", EpistemicTag::Spark, 1., v.into(), String::new());
    let a = raw("islands");
    let b = raw("conductor");
    let c = raw("shore");
    let expected = (["conductor", "shore"]
        .iter()
        .map(|t| (diverge::simhash("islands") ^ diverge::simhash(t)).count_ones())
        .sum::<u32>() as f64)
        / 128.;
    let mut ranked = discover::archive(vec![a.clone(), b, c]);
    assert_eq!(
        ranked.iter().find(|r| r.id == a.id).unwrap().novelty,
        expected
    );
    assert_eq!(
        a.id.0,
        format!("fnd_{}", &sha256_hex(b"leap|islands")[..12])
    );
    assert_eq!(discover::archive(vec![raw("only")])[0].novelty, 1.);
    let mut s = State::default();
    apply(
        &mut s,
        vec![Event::FindingAck {
            finding: a.id.clone(),
            status: AckStatus::Dismissed,
            note: String::new(),
        }],
    );
    discover::prioritize(&s, &mut ranked);
    assert_eq!(ranked.len(), 3);
    assert_eq!(ranked.last().unwrap().id, a.id);
    let axes = vec!["scale".to_owned(), "inversion".to_owned()];
    assert_eq!(diverge::axis_of("[inversion] Surprise", &axes), "inversion");
    assert_eq!(diverge::axis_of("scale: ratio", &axes), "scale");
    assert_eq!(
        diverge::axis_of("untagged\nscale: other", &axes),
        "unclassified"
    );
    assert_eq!(
        diverge::axis_of("[unsupported] idea", &axes),
        "unclassified"
    );
}

#[test]
fn unicode_packing_and_local_numeric_context() {
    let rows = |c: &str| {
        [
            serde_json::json!(c.repeat(100)),
            serde_json::json!(c.repeat(100)),
        ]
    };
    assert_eq!(zoom::pack(rows("한"), 206).len(), 2);
    assert_eq!(zoom::pack(rows("x"), 206).len(), 2);
    let mut p = entail::CheckPayload {
        claim: "Over the decade following the 1960s, 19 changed.".into(),
        modality: Modality::Asserted,
        speaker: None,
        qualifiers: BTreeMap::new(),
        before: "In the 1960s.".into(),
        quote: "Over the next decade.".into(),
        after: "19 changed.".into(),
    };
    assert!(!entail::numeric_mismatch(&p));
    p.claim.push_str(" New value 123987.");
    assert!(entail::numeric_mismatch(&p));
    assert_eq!(entail::decide(&p, "entails"), Some(CheckOutcome::Partial));
}

#[test]
fn murphy_bins_and_actor_breakdown_keep_the_exact_brier() {
    let mut s = State::default();
    for (i, (p, y, by)) in [
        (0.1, false, Actor::Human),
        (0.1, true, Actor::Human),
        (0.85, true, Actor::Agent { name: "a".into() }),
        (1., true, Actor::Engine),
    ]
    .into_iter()
    .enumerate()
    {
        let target = VerdictTarget::Statement(StatementId(i.to_string()));
        s.forecasts.push((
            Ts(1),
            by,
            Forecast {
                target: target.clone(),
                p,
                horizon: None,
                falsify_if: "negative".into(),
            },
        ));
        s.verdicts.push((
            Ts(2),
            Actor::Human,
            Verdict {
                target,
                prediction: None,
                outcome: Some(y.to_string()),
                note: String::new(),
            },
        ));
    }
    let cal = calib::calibration(&s);
    assert_eq!(cal.by_actor["human"].n, 2);
    assert_eq!(cal.by_actor["engine"].bins[9].n, 1);
    assert_eq!(cal.by_actor["agent"].n, 1);
    assert_eq!(cal.bins.len(), 10);
    assert!(
        (cal.brier.unwrap()
            - (cal.reliability.unwrap() - cal.resolution.unwrap() + cal.uncertainty.unwrap()))
        .abs()
            < 1e-12
    );
}

#[test]
fn seven_strict_builtins_handle_unknown_checks() {
    for id in [
        "decide",
        "explore",
        "learn",
        "mechanism",
        "opportunity",
        "market",
        "strategy",
    ] {
        let lens = Lens::load_from_dir(None, id).unwrap();
        assert_eq!(lens.name, id);
        assert_eq!(lens, Lens::builtin(id));
    }
    for raw in [
        include_str!("../../../lenses/market.toml"),
        include_str!("../../../lenses/strategy.toml"),
    ] {
        assert!(Lens::parse(raw).is_ok());
        assert!(Lens::parse(&raw.replace("has_forecast", "no_such_rule")).is_err());
        assert!(Lens::parse(&format!("foreign=true\n{raw}")).is_err());
    }
}

fn item(id: &str, slot: &str, text: &str) -> Event {
    Event::Item(Item {
        id: ItemId(id.into()),
        inquiry: q(),
        slot: slot.into(),
        text: text.into(),
        parent: None,
        statements: vec![],
    })
}
fn criterion(id: &str, unit: Option<&str>) -> Event {
    Event::Criterion(Criterion {
        item: ItemId(id.into()),
        weight: 1.,
        direction: Direction::HigherBetter,
        unit: unit.map(str::to_string),
    })
}
fn cell(option: &str, crit: &str, value: CellValue) -> Cell {
    Cell {
        option: ItemId(option.into()),
        criterion: ItemId(crit.into()),
        value,
        statement: None,
    }
}
fn number(option: &str, crit: &str, v: f64) -> Event {
    Event::Cell(cell(option, crit, CellValue::Number { v }))
}
fn expect(id: &str, kind: ExpectKind, spec: &str) -> Event {
    Event::Expect(Expect {
        id: ExpectId(id.into()),
        target_kind: kind,
        spec: spec.into(),
        p: 0.7,
        horizon: None,
        source_clusters: vec!["base".into()],
        by_finding: None,
    })
}
fn assertion(id: &str, source: &Source, text: &str) -> Event {
    let mut statement = st(id, text);
    statement.evidence.push(evidence(source, text));
    Event::Statement(statement)
}
#[test]
fn expectations_require_fresh_independent_evidence_and_preserve_manual_resolution() {
    let path = temp();
    let store = Store::open(&path).unwrap();
    let a = src("base", "old");
    let hello = vec![
        Event::Source(a.clone()),
        Event::Entity(entity("x")),
        Event::Entity(entity("y")),
        expect("link", ExpectKind::LinkAppears, "x|causes|y"),
        expect("manual", ExpectKind::Human, "observe a color"),
    ];
    store.append_fast(&[batch(1, hello)]).unwrap();
    let mut copy = src("copy", "new");
    copy.uri = "https://www.base.invalid/next".into();
    let second = batch(
        2,
        vec![
            Event::Source(copy.clone()),
            assertion("linked", &copy, "new"),
            Event::Link(link("linked", "x", "y")),
        ],
    );
    let state = store.append_batch(&second).unwrap();
    assert!(episode::auto_resolve(&state).is_empty());
    let false_claim = Resolve {
        expect: ExpectId("link".into()),
        outcome: true,
        evidence_clusters: vec!["copy".into()],
        note: "via copy".into(),
    };
    let before = fs::read(path.join("ledger/events.jsonl")).unwrap();
    assert_eq!(
        state::admit(
            &state,
            &BTreeMap::new(),
            &Actor::Engine,
            Event::Resolve(false_claim.clone())
        ),
        Admission::Reject(RejectCode::NotEvidence)
    );
    let engine = Batch {
        actor: Actor::Engine,
        ..batch(3, vec![Event::Resolve(false_claim)])
    };
    assert!(store.append_fast(&[engine]).is_err());
    assert_eq!(before, fs::read(path.join("ledger/events.jsonl")).unwrap());
    let independent = src("other", "outside");
    let state = store
        .append_batch(&batch(
            4,
            vec![
                Event::Source(independent.clone()),
                Event::EvidenceAdd {
                    statement: StatementId("linked".into()),
                    evidence: evidence(&independent, "outside"),
                },
            ],
        ))
        .unwrap();
    let mut candidates = episode::auto_resolve(&state);
    assert_eq!(candidates.len(), 1);
    let r = candidates.pop().unwrap();
    assert_eq!(r.evidence_clusters, ["other"]);
    assert_eq!(
        state::admit(
            &state,
            &BTreeMap::new(),
            &Actor::Engine,
            Event::Resolve(r.clone())
        ),
        Admission::Accept(Event::Resolve(r.clone()))
    );
    let engine = Batch {
        actor: Actor::Engine,
        ..batch(5, vec![Event::Resolve(r)])
    };
    store.append_fast(&[engine]).unwrap();
    let by_hand = Resolve {
        expect: ExpectId("manual".into()),
        outcome: false,
        evidence_clusters: vec![],
        note: "direct judgment".into(),
    };
    let ep = Episode {
        id: EpisodeId("ep1".into()),
        query: "alpha".into(),
        inquiry: None,
        profile: "expert".into(),
        shown_findings: vec![FindingId("fnd_1".into())],
        evidence_ids: vec![StatementId("linked".into())],
        source_clusters: 2,
        latency_us: 123,
    };
    assert_eq!(
        state::admit(
            &state,
            &BTreeMap::new(),
            &Actor::Engine,
            Event::Episode(ep.clone())
        ),
        Admission::Accept(Event::Episode(ep.clone()))
    );
    let state = store
        .append_batch(&batch(
            6,
            vec![Event::Resolve(by_hand.clone()), Event::Episode(ep.clone())],
        ))
        .unwrap();
    assert_eq!(state.resolutions.len(), 2);
    assert_eq!(state.episodes[0].2, ep);
    assert!(episode::auto_resolve(&state).is_empty());
    assert!(
        store
            .append_fast(&[batch(7, vec![Event::Resolve(by_hand)])])
            .is_err()
    );
    assert_eq!(store.rebuild_index().unwrap().episodes[0].2, ep);
}

#[test]
fn auto_resolution_covers_range_rank_standing_and_rejects_generated_text() {
    let mut s = State::default();
    let setup = vec![
        question(),
        item("o", "option", "A"),
        item("b", "option", "B"),
        item("power", "criterion", "Power"),
        criterion("power", Some("MW")),
        number("b", "power", 0.),
        Event::Entity(entity("grid")),
        Event::Entity(entity("meter")),
        expect(
            "range",
            ExpectKind::NumericRange,
            "grid | effect | [10,15] MW",
        ),
        expect("rank", ExpectKind::RankFirst, "q|o"),
        expect("standing", ExpectKind::StandingBecomes, "st|supported"),
    ];
    state::apply(&mut s, &batch(5, setup)).unwrap();
    let mut source = src("report", "Recorded 12 MW.");
    source.origin = Origin::AgentText;
    let mut obs = cell("o", "power", CellValue::Number { v: 12. });
    obs.statement = Some(StatementId("st".into()));
    state::apply(
        &mut s,
        &batch(
            6,
            vec![
                Event::Source(source.clone()),
                assertion("st", &source, "Recorded 12 MW."),
                Event::Link(link("st", "grid", "meter")),
                Event::Cell(obs),
            ],
        ),
    )
    .unwrap();
    assert!(episode::auto_resolve(&s).is_empty());
    let independent = src("second", "Confirmed 12 MW.");
    state::apply(
        &mut s,
        &batch(
            7,
            vec![
                Event::Source(independent.clone()),
                Event::EvidenceAdd {
                    statement: StatementId("st".into()),
                    evidence: evidence(&independent, "Confirmed 12 MW."),
                },
                Event::Check(Check {
                    statement: StatementId("st".into()),
                    outcome: CheckOutcome::Entails,
                }),
            ],
        ),
    )
    .unwrap();
    let ids: BTreeSet<_> = episode::auto_resolve(&s)
        .into_iter()
        .map(|r| r.expect.0)
        .collect();
    assert_eq!(
        ids,
        BTreeSet::from(["range".to_owned(), "rank".into(), "standing".into()])
    );
}

#[test]
fn formula_graph_is_live_dimension_checked_and_interval_safe() {
    let mut s = State::default();
    apply(
        &mut s,
        vec![
            question(),
            item("a", "option", "A"),
            item("b", "option", "B"),
            item("w", "criterion", "Power Level"),
            item("price", "criterion", "Rate"),
            item("total", "criterion", "Total"),
            criterion("w", Some("MW")),
            criterion("price", Some("USD/MW")),
            criterion("total", Some("USD")),
            number("a", "w", 5.),
            number("a", "price", 4.),
            number("b", "w", 4.),
            number("b", "price", 4.),
            Event::Cell(cell(
                "a",
                "total",
                CellValue::Formula {
                    expr: "([Power Level] + 1 MW) * price".into(),
                },
            )),
            Event::Cell(cell(
                "b",
                "total",
                CellValue::Formula {
                    expr: "w * Rate".into(),
                },
            )),
        ],
    );
    let a = ItemId("a".into());
    let total = ItemId("total".into());
    let eval = |overrides: &[Cell]| sim::evaluate_cell(&s, &a, &total, overrides);
    assert_eq!(eval(&[]).unwrap().v.lo, 24.);
    let change = [cell(
        "a",
        "w",
        CellValue::Measure {
            lo: 1000.,
            hi: 2000.,
            unit: Some("kW".into()),
        },
    )];
    assert_eq!(
        eval(&change).unwrap().v,
        units::Interval { lo: 8., hi: 12. }
    );
    assert!(
        score::rank(&s, &q(), &[])
            .iter()
            .all(|r| r.unknown_criteria.is_empty())
    );
    assert_eq!(
        score::rank(&s, &q(), &change)
            .iter()
            .find(|r| r.option.as_str() == "b")
            .unwrap()
            .best_rank,
        1
    );
    for expr in [
        "total * 1",
        "price + w",
        "1 / 0",
        "NaN",
        "1e999",
        "1.1 USD + 1 KRW",
        "a()",
        "(3",
    ] {
        assert!(
            eval(&[cell("a", "total", CellValue::Formula { expr: expr.into() })]).is_err(),
            "{expr}"
        );
    }
    let mut formula = Formula {
        target: total,
        option: None,
        expr: "-(a - (6 MW)) * 4 USD/MW".into(),
        out_unit: "USD".into(),
        vars: BTreeMap::new(),
    };
    formula.vars.insert(
        "a".into(),
        VarBinding::Cell {
            option: a,
            criterion: ItemId("w".into()),
        },
    );
    assert_eq!(sim::evaluate_formula(&s, &formula, &[]).unwrap().v.lo, 4.);
    let result = sim::check(
        "134478.1 MW * 333.44 USD/MW/day * 365 day",
        Some("16.41e9 USD"),
    )
    .unwrap();
    assert!((result.calculated.v.lo - 134478.1 * 333.44 * 365.).abs() < 1e-4);
    assert!(result.error_percent.unwrap() < 1.);
    assert!(sim::check("1 MW = 1 USD", None).is_err());
}

#[test]
fn neutral_diagnostics_distinguish_counter_search_controls_and_hierarchy() {
    let mut s = State::default();
    for (id, a) in [("first", "alpha"), ("second", "beta"), ("third", "gamma")] {
        signed(&mut s, id, a, "result", Some(Polarity::Promotes));
    }
    for (id, child, parent) in [
        ("part1", "left", "p"),
        ("part2", "right", "p"),
        ("part3", "left", "other"),
    ] {
        let mut l = link(id, child, parent);
        l.family = LinkFamily::PartOf;
        apply(
            &mut s,
            vec![Event::Statement(st(id, "uncertain")), Event::Link(l)],
        );
    }
    let diagnostics = discover::discover(&s, None);
    for hint in [
        "ONE_SIDED_FORCE_MAP",
        "CORRELATIONAL_ATTRIBUTION_RISK",
        "PartitionGap",
        "MultiParentOverlap",
        "SingleChildBranch",
    ] {
        assert!(diagnostics.iter().any(|d| d.axis == hint), "{hint}");
    }
    apply(
        &mut s,
        vec![Event::Receipt(SearchReceipt {
            target: Some(VerdictTarget::Statement(StatementId("first".into()))),
            inquiry: None,
            intent: SearchIntent::Counter,
            provider: "manual".into(),
            query: "alternative".into(),
            lang: "en".into(),
            hits: vec![],
            added_sources: vec![],
            error: None,
        })],
    );
    let row = causal::force_balance(&s).pop().unwrap();
    assert_eq!(row.promotes.chains, 3);
    assert!(row.hint.is_none());
    assert_eq!(row.promotes.counter_search_ratio, 1. / 3.);
    let mut stmt = s.statements[&StatementId("second".into())].clone();
    stmt.qualifiers
        .insert("counterfactual_baseline".into(), "untreated".into());
    apply(
        &mut s,
        vec![
            Event::Statement(stmt),
            Event::Conflict(Conflict {
                a: StatementId("first".into()),
                b: StatementId("third".into()),
                kind: ConflictKind::Contradicts,
                basis: "timing".into(),
            }),
        ],
    );
    assert!(
        discover::tree_gaps(&s)
            .iter()
            .any(|f| f.axis == "RIGID_PARTITION_RISK")
    );
    assert_eq!(
        discover::discover(&s, None)
            .iter()
            .filter(|f| f.axis == "CORRELATIONAL_ATTRIBUTION_RISK")
            .count(),
        1
    );
    assert!(
        crux::cards(&s, None)
            .iter()
            .any(|c| c.title.contains("timing"))
    );
    assert_eq!(
        crux::diagnosticity("same observable", "same observable"),
        0.
    );
}

#[test]
fn profile_diagnostics_preserve_outlying_axes_and_convergence() {
    let mut s = State::default();
    apply(&mut s, vec![question()]);
    for id in ["x", "y", "z", "similar"] {
        apply(&mut s, vec![item(id, "criterion", id), criterion(id, None)]);
    }
    for (o, x, y, z) in [("a", 10., 0., 0.), ("b", 9., 10., 8.), ("c", 9., 8., 10.)] {
        apply(
            &mut s,
            vec![
                item(o, "option", o),
                number(o, "x", x),
                number(o, "y", y),
                number(o, "z", z),
                number(o, "similar", 99.),
            ],
        );
    }
    let diagnostics = score::profile_diagnostics(&s, &q());
    assert!(
        diagnostics
            .iter()
            .any(|d| d.kind == "CriterionParityConvergence")
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.kind == "DivergentProfile" && d.option.as_ref().unwrap().as_str() == "a")
    );
}

#[test]
fn expert_dossier_drill_draft_and_branches_are_local_read_only() {
    let path = temp();
    let store = Store::open(&path).unwrap();
    let body = "샘플 측정값은 19 weeks. 이 문장은 원문이에요.";
    let source = src("sources", body);
    store.write_raw(body.as_bytes(), body).unwrap();
    let mut events = vec![
        question(),
        Event::Source(source.clone()),
        assertion("a", &source, body),
        attach("a"),
        Event::Check(Check {
            statement: StatementId("a".into()),
            outcome: CheckOutcome::Entails,
        }),
        Event::Entity(named("e1", "First source", None)),
        Event::Entity(entity("e2")),
        Event::Link(link("a", "e1", "e2")),
        Event::Statement(st("b", &format!("31 weeks {}", "가".repeat(3000)))),
        Event::Link(link("b", "e1", "e2")),
        attach("b"),
    ];
    let mut agent = src("agent", "Odd proposal.");
    agent.origin = Origin::AgentText;
    events.extend(diverge::queue(
        &State::default(),
        &q(),
        &[],
        "Odd proposal.",
        agent,
        "p",
    ));
    store.append_fast(&[batch(9, events)]).unwrap();
    let before = fs::read(path.join("ledger/events.jsonl")).unwrap();
    let (s, hits) = view::context(&store, "weeks", Some(&q()), true).unwrap();
    let d = view::expert(&s, "weeks", Some(&q()), &hits);
    assert_eq!(d.situation.independent_clusters, 1);
    assert_eq!(d.situation.grounded.len(), 1);
    assert!(
        d.spark_lane
            .iter()
            .any(|f| f.text == "Odd proposal." && f.badge == "[⚡]")
    );
    let md = d.markdown(true);
    let sections = [
        "## Situation",
        "## Complication",
        "## Question",
        "## Candidate Theses",
    ]
    .map(|x| md.find(x).unwrap());
    assert!(sections.windows(2).all(|w| w[0] < w[1]));
    let comparison = view::compare(&s, &d, "The length was 41 weeks.");
    assert!(
        !comparison["numeric_mismatches"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(!comparison["missed_crux"].as_array().unwrap().is_empty());
    let packet = view::drill(&store, &s, &d, "challenge").unwrap();
    assert!(view::estimated_tokens(&packet.to_string()) <= 900);
    assert_eq!(packet["allowed_exits"].as_array().unwrap().len(), 5);
    assert_eq!(packet["direct_verbatim_evidence"][0]["quote"], body);
    let branches = view::branches(&d);
    let directions = branches["directions"].as_array().unwrap();
    assert!((2..=4).contains(&directions.len()));
    assert_eq!(
        directions
            .iter()
            .filter(|r| r["direction"] == branches["recommended"])
            .count(),
        1
    );
    assert_eq!(before, fs::read(path.join("ledger/events.jsonl")).unwrap());
    assert_eq!(store.timings().folded_batches, 0);
}

#[test]
fn a_signed_component_can_contain_different_cycles_and_four_hop_frontiers() {
    use Polarity::*;
    let mut s = State::default();
    for (id, a, b, sign) in [
        ("ab", "a", "b", Promotes),
        ("bc", "b", "c", Inhibits),
        ("ca", "c", "a", Promotes),
        ("cd", "c", "d", Inhibits),
        ("de", "d", "e", Promotes),
        ("ea", "e", "a", Promotes),
        ("ef", "e", "f", Promotes),
    ] {
        signed(&mut s, id, a, b, Some(sign));
    }
    let report = causal::report(&s);
    assert_eq!(report.cycles.len(), 2);
    assert!(
        report
            .cycle_details
            .iter()
            .any(|c| c.links.len() == 3 && c.kind == causal::CycleKind::Balancing)
    );
    assert!(
        report
            .cycle_details
            .iter()
            .any(|c| c.links.len() == 5 && c.kind == causal::CycleKind::Reinforcing)
    );
    let p = sim::propagate(&s, "a", "down").unwrap();
    assert!(
        p.iter()
            .any(|x| x.name == "e" && x.hops == 4 && x.direction == "-")
    );
    assert!(!p.iter().any(|x| x.name == "f"));
}

#[test]
fn live_formula_and_constraint_flip_use_the_same_override_snapshot() {
    let mut s = State::default();
    apply(
        &mut s,
        vec![
            question(),
            item("opt", "option", "Station"),
            item("in", "criterion", "Input"),
            item("out", "criterion", "Capacity"),
            criterion("in", Some("kW")),
            Event::Criterion(Criterion {
                item: ItemId("out".into()),
                weight: 1.,
                direction: Direction::AtLeast { limit: 9. },
                unit: Some("MW".into()),
            }),
            Event::Cell(cell(
                "opt",
                "in",
                CellValue::Measure {
                    lo: 4000.,
                    hi: 5000.,
                    unit: Some("kW".into()),
                },
            )),
            Event::Formula(Formula {
                target: ItemId("out".into()),
                option: Some(ItemId("opt".into())),
                expr: "in * 2".into(),
                vars: BTreeMap::new(),
                out_unit: "MW".into(),
            }),
        ],
    );
    let cards = crux::cards(&s, Some(&q()));
    assert!(
        cards
            .iter()
            .any(|c| c.title.contains("Capacity") && c.reading_a.contains("9 MW"))
    );
    let input = cell("opt", "in", CellValue::Number { v: 3000. });
    let ranks = score::rank(&s, &q(), &[input]);
    assert_eq!(ranks[0].disqualified_by, [ItemId("out".into())]);
    assert_eq!(crux::cards(&s, Some(&q()))[0].id, cards[0].id);
}

#[test]
fn same_bin_distinct_probabilities_report_the_binning_residual() {
    let mut s = State::default();
    assert_eq!(calib::calibration(&s).brier, None);
    for (i, p) in [0.31, 0.39].into_iter().enumerate() {
        let target = VerdictTarget::Item(ItemId(format!("i{i}")));
        s.forecasts.push((
            Ts(1),
            Actor::Human,
            Forecast {
                target: target.clone(),
                p,
                horizon: None,
                falsify_if: "falsifier".into(),
            },
        ));
        s.verdicts.push((
            Ts(2),
            Actor::Human,
            Verdict {
                target,
                prediction: None,
                outcome: Some((i == 0).to_string()),
                note: String::new(),
            },
        ));
    }
    let stats = calib::calibration(&s);
    let grouped =
        stats.reliability.unwrap() - stats.resolution.unwrap() + stats.uncertainty.unwrap();
    assert!((stats.brier.unwrap() - grouped - stats.binning_residual.unwrap()).abs() < 1e-12);
    assert!(stats.binning_residual.unwrap().abs() > 1e-6);
}

#[test]
fn two_sided_retrieval_never_equates_homonyms_or_rewards_a_single_shared_name() {
    let root = temp();
    let store = Store::open(&root).unwrap();
    let mut events = Vec::new();
    for (id, body, a, b) in [
        (
            "a",
            "Quartz quartz quartz. Quartz quartz. Quartz persists. Heat.",
            "Acid",
            "Silver Fall",
        ),
        (
            "c",
            "Saffron saffron saffron. Saffron saffron. Saffron fades. Heat.",
            "Iron Gate",
            "Salt",
        ),
        ("foil", "Heat heat heat heat.", "Silver Fall", "Other"),
        (
            "b",
            "Heat affects a separate intermediate across two observations.",
            "Silver Fall",
            "Iron Gate",
        ),
    ] {
        let source = src(id, body);
        store.write_raw(body.as_bytes(), body).unwrap();
        let mut claim = st(id, body);
        claim.evidence.push(evidence(&source, body));
        let x = format!("{id}_x");
        let y = format!("{id}_y");
        events.extend([
            Event::Source(source),
            Event::Statement(claim),
            Event::Entity(named(&x, a, Some(id))),
            Event::Entity(named(&y, b, Some(id))),
            Event::Link(link(id, &x, &y)),
        ]);
    }
    store.append_fast(&[batch(1, events)]).unwrap();
    let before = fs::read(root.join("ledger/events.jsonl")).unwrap();
    let hits = store
        .search_ranked("quartz saffron heat", 5, false, true)
        .unwrap();
    let docs: Vec<_> = hits
        .iter()
        .filter_map(|h| h.source_id.as_ref().map(SourceId::as_str))
        .collect();
    for d in ["a", "b", "c"] {
        assert!(docs.contains(&d), "{docs:?}");
    }
    if let Some(i) = docs.iter().position(|d| *d == "foil") {
        assert!(docs.iter().position(|d| *d == "b").unwrap() < i, "{docs:?}");
    }
    assert_eq!(fs::read(root.join("ledger/events.jsonl")).unwrap(), before);
    let state = store.load_state().unwrap();
    assert_eq!(state.entities.len(), 8);
    assert!(state.identities.is_empty());
}
