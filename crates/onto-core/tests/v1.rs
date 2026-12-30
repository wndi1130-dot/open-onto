#![forbid(unsafe_code)]
use onto_core::{
    calib, causal,
    discover::{self, EpistemicTag},
    entail, extract, horizon, lens,
    model::*,
    motif, scenario, score, state,
    store::{Store, sha256_hex},
    text, verify, zoom,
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
        "onto-v1-{}-{}",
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
fn snapshot(path: &std::path::Path) -> Vec<Vec<String>> {
    let c = rusqlite::Connection::open(path.join(".onto/index.sqlite")).unwrap();
    c.execute_batch("CREATE VIRTUAL TABLE temp.terms USING fts5vocab(main,fts_fts,instance); INSERT INTO fts_fts(fts_fts,rank) VALUES('integrity-check',1);").unwrap();
    let mut ret = Vec::new();
    for table in [
        "meta",
        "fts_docs",
        "entity_links",
        "cites",
        "passage",
        "source_info",
        "dead",
        "pending",
        "fact",
        "terms",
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
        ret.push(rows)
    }
    ret
}
#[test]
fn randomized_500_event_tail_matches_full_rebuild_row_for_row() {
    let path = temp();
    let store = Store::open(&path).unwrap();
    let mut seed = 20261225u64;
    let mut batches = Vec::new();
    for i in 0..500 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let a = format!("k{}", (seed >> 32) % 29);
        let b = format!("k{}", (seed >> 16) % 29);
        let e = match seed % 11 {
            0 | 1 => Event::Statement(st(&a, &format!("물결 ocean {i}"))),
            2 => Event::Entity(entity(&a)),
            3 => Event::Link(link(&a, &a, &b)),
            4 => Event::Retract {
                target: StatementId(a),
                reason: "expired".into(),
            },
            5 => Event::Check(Check {
                statement: StatementId(a),
                outcome: CheckOutcome::Partial,
            }),
            6 => Event::Mention {
                statement: StatementId(a),
                entity: EntityId(b),
            },
            7 => Event::Supersede(Supersede {
                old: StatementId(a),
                new: None,
                effective: None,
                reason: "stale".into(),
                withdrawn: i % 2 == 0,
            }),
            8 => Event::Queued {
                proposal: ProposalId(a),
                reason: QueueReason::AgentProposed,
                event: Box::new(Event::Statement(st(&b, "queued"))),
            },
            9 => Event::Resolved {
                proposal: ProposalId(a),
                accepted: i % 2 == 0,
            },
            _ => Event::SupportAdd {
                statement: StatementId(a),
                premises: vec![StatementId(b)],
            },
        };
        batches.push(batch(i, vec![e]));
    }
    for chunk in batches[..480].chunks(31) {
        store.append_fast(chunk).unwrap();
    }
    let mut tail = Vec::new();
    for b in &batches[480..] {
        serde_json::to_writer(&mut tail, b).unwrap();
        tail.push(b'\n');
    }
    use std::io::Write;
    fs::OpenOptions::new()
        .append(true)
        .open(path.join("ledger/events.jsonl"))
        .unwrap()
        .write_all(&tail)
        .unwrap();
    let opened = Store::open_existing(&path).unwrap();
    let before = snapshot(&path);
    let hits = opened.search("ocean utterlymissing", 8, false).unwrap();
    assert!(!hits.is_empty());
    assert_eq!(opened.timings().folded_batches, 0);
    let folded = store.rebuild_index().unwrap();
    assert_eq!(before, snapshot(&path));
    assert_eq!(
        store.search("ocean utterlymissing", 8, false).unwrap(),
        hits
    );
    let derived = state::derive(&folded);
    for h in hits {
        assert_eq!(h.standing, Some(derived[&StatementId(h.id)].standing))
    }
    let warm = Store::open_existing(&path).unwrap();
    assert!(warm.timings().ledger_bytes_read <= 4096);
    assert_eq!(warm.timings().folded_batches, 0);
}
#[test]
fn multi_hop_bm25_one_hop_and_ppr() {
    let path = temp();
    let store = Store::open(&path).unwrap();
    let mut events = Vec::new();
    for (n, chain) in [
        ["rainfall", "runoff", "silt", "delta"],
        ["sunlight", "chlorophyll", "glucose", "respiration"],
        ["heat", "evaporation", "salinity", "crystals"],
    ]
    .iter()
    .enumerate()
    {
        for name in chain {
            events.push(Event::Entity(entity(name)))
        }
        for i in 0..3 {
            let id = format!("edge{n}-{i}");
            events.extend([
                Event::Statement(st(&id, &format!("{} affects {}", chain[i], chain[i + 1]))),
                Event::Link(link(&id, chain[i], chain[i + 1])),
            ]);
        }
    }
    store.append_fast(&[batch(1, events)]).unwrap();
    let mut totals = [0; 3];
    for (n, query) in ["rainfall", "sunlight", "heat"].iter().enumerate() {
        for (i, (hop, ppr)) in [(false, false), (true, false), (false, true)]
            .into_iter()
            .enumerate()
        {
            let hits = store.search_ranked(query, 10, hop, ppr).unwrap();
            totals[i] += usize::from(hits.iter().any(|h| h.id == format!("edge{n}-2")));
        }
    }
    assert_eq!(totals, [0, 0, 3]);
}
#[test]
fn zero_overlap_structural_transfer_even_without_primary_sources() {
    let mut s = State::default();
    for (id, a, b) in [("1", "tide", "shore"), ("2", "heat", "metal")] {
        apply(
            &mut s,
            vec![
                Event::Entity(entity(a)),
                Event::Entity(entity(b)),
                Event::Statement(st(id, &format!("{a} {b}"))),
                Event::Link(link(id, a, b)),
            ],
        );
    }
    let bridges = motif::bisociate(&s, None, 4);
    assert!(
        bridges
            .iter()
            .any(|b| b.score == 1. && b.lexical_jaccard == 0. && b.tag == EpistemicTag::Spark)
    );
    assert!(
        discover::discover(&s, None)
            .iter()
            .any(|f| f.axis == "analogy")
    );
}
#[test]
fn horizon_separates_search_failure_empty_and_alternative_support() {
    let mut s = State::default();
    apply(&mut s, vec![question()]);
    let mut receipt = SearchReceipt {
        inquiry: Some(q()),
        target: None,
        intent: SearchIntent::Counter,
        provider: "fixture".into(),
        query: "test".into(),
        lang: "en".into(),
        hits: vec![],
        added_sources: vec![],
        error: Some("timeout".into()),
    };
    apply(&mut s, vec![Event::Receipt(receipt.clone())]);
    assert_eq!(horizon::coverage(&s, &q()), horizon::Coverage::Unsearched);
    receipt.error = None;
    apply(&mut s, vec![Event::Receipt(receipt)]);
    assert_eq!(
        horizon::coverage(&s, &q()),
        horizon::Coverage::SearchedEmpty
    );
    let (a, b) = (st("a", "premise"), st("b", "backup"));
    let mut c = st("c", "requires both");
    let mut d = st("d", "either");
    c.support_sets = vec![vec![a.id.clone(), b.id.clone()]];
    d.support_sets = vec![vec![a.id.clone()], vec![b.id.clone()]];
    apply(
        &mut s,
        vec![
            Event::Statement(a.clone()),
            Event::Statement(b),
            Event::Statement(c.clone()),
            Event::Statement(d),
        ],
    );
    assert_eq!(horizon::blast_radius(&s, &a.id), BTreeSet::from([c.id]));
    assert!(
        horizon::horizon(&s, None)
            .iter()
            .any(|x| x.text.contains("Reading B"))
    );
}
#[test]
fn polarity_cycle_source_clusters_and_symmetric_counter() {
    let mut s = State::default();
    for (id, a, b) in [("1", "x", "y"), ("2", "y", "z"), ("3", "y", "x")] {
        let source = src(id, id);
        let mut claim = st(id, "test");
        claim.evidence.push(evidence(&source, id));
        let l = link(id, a, b);
        apply(
            &mut s,
            vec![
                Event::Source(source),
                Event::Statement(claim),
                Event::Link(l.clone()),
                Event::LinkAttr(LinkAttr {
                    link: l.id,
                    polarity: Some(Polarity::Inhibits),
                    note: None,
                }),
            ],
        );
    }
    let mut copy = src("duplicate", "1");
    copy.uri = "https://www.2.invalid/archive".into();
    apply(&mut s, vec![Event::Source(copy)]);
    let roots = causal::canonical_sources(&s);
    assert_eq!(roots[&SourceId("1".into())], roots[&SourceId("2".into())]);
    let r = causal::report(&s);
    assert_eq!(r.cycles.len(), 1);
    assert!(
        r.chains.iter().any(|c| c.nodes.len() == 3
            && c.polarity == Some(Polarity::Promotes)
            && c.clusters == 1)
    );
    let target = VerdictTarget::Statement(StatementId("1".into()));
    assert!(!causal::has_counter(&s, &target));
    apply(
        &mut s,
        vec![Event::Receipt(SearchReceipt {
            inquiry: None,
            target: Some(target.clone()),
            intent: SearchIntent::Counter,
            provider: "fixture".into(),
            query: "alternative".into(),
            lang: "en".into(),
            hits: vec![],
            added_sources: vec![],
            error: None,
        })],
    );
    assert!(causal::has_counter(&s, &target));
}
#[test]
fn blinded_payload_numeric_cap_human_veto_and_spark_lattice() {
    let mut s = State::default();
    let t = "The sample contains 15 units.";
    let src = src("a", t);
    let mut x = st("c", "The sample contains 50 units.");
    x.evidence.push(evidence(&src, t));
    apply(
        &mut s,
        vec![Event::Source(src.clone()), Event::Statement(x.clone())],
    );
    let payload = entail::build_payload(&s, &x, &BTreeMap::from([(src.id, t.into())])).unwrap();
    let raw = serde_json::to_string(&payload).unwrap();
    assert!(
        !raw.contains("blinded-title")
            && !raw.contains("hidden-model")
            && !raw.contains("https://")
    );
    assert_eq!(
        entail::decide(&payload, "entails"),
        Some(CheckOutcome::Partial)
    );
    assert_eq!(entail::decide(&payload, "abstain"), None);
    assert_eq!(discover::tag(&s, &x), EpistemicTag::Signal);
    apply(
        &mut s,
        vec![Event::Check(Check {
            statement: x.id.clone(),
            outcome: CheckOutcome::Entails,
        })],
    );
    s.checks.get_mut(&x.id).unwrap().push((
        Actor::Model { id: "x".into() },
        Ts(2),
        CheckOutcome::NotEntailed,
    ));
    assert_eq!(discover::tag(&s, &x), EpistemicTag::Grounded);
    assert!(!Origin::AgentText.can_be_evidence());
}
#[test]
fn pre_registration_brier_base_rate_and_historical_dates() {
    let mut s = State::default();
    let target = VerdictTarget::Statement(StatementId("s".into()));
    let f = Forecast {
        p: 0.8,
        target: target.clone(),
        horizon: Some(PartialDate("2030".into())),
        falsify_if: "no change".into(),
    };
    s.forecasts.push((Ts(1), Actor::Human, f.clone()));
    s.forecasts.push((Ts(3), Actor::Human, f));
    s.verdicts.push((
        Ts(2),
        Actor::Human,
        Verdict {
            target,
            prediction: None,
            outcome: Some("correct".into()),
            note: String::new(),
        },
    ));
    let result = calib::calibration(&s);
    assert_eq!(result.n, 1);
    assert_eq!(result.base_rate, Some(1.));
    assert!((result.brier.unwrap() - 0.04).abs() < 1e-12);
    assert_eq!(PartialDate("1970".into()).to_start_ts(), Some(Ts(0)));
    assert!(
        PartialDate("-0044-03-15".into()).to_start_ts()
            < PartialDate("0000-02-29".into()).to_start_ts()
    );
    assert!(PartialDate("1800-02-29".into()).to_end_ts().is_none());
    assert!(PartialDate("9999-12".into()).to_end_ts().is_some());
}
#[test]
fn forward_link_windows_and_verbatim_zoom() {
    let text = "Photons accelerate electrons.";
    let source = src("photo", text);
    let (events, errors) = extract::parse_lines(
        "C|1|asserted|-|Photons accelerate electrons.\nL|Photons|causes|electrons\nE|electrons|particle|charge",
        &text::sentences(text),
        &source,
        text,
        "p",
    );
    assert!(errors.is_empty());
    assert!(events.iter().any(|e|matches!(e,Event::Entity(x) if x.kind=="particle" && x.context.as_deref()==Some("charge"))));
    assert!(
        events
            .iter()
            .any(|e| matches!(e,Event::Link(x) if x.label=="causes"))
    );
    let wins = extract::windows(40, 18, 2);
    assert_eq!(
        wins.iter().map(|w| (w.first, w.last)).collect::<Vec<_>>(),
        [(1, 18), (17, 34), (33, 40)]
    );
    let store = Store::open(temp()).unwrap();
    store.write_raw(text.as_bytes(), text).unwrap();
    let mut all = vec![Event::Source(source)];
    all.extend(events);
    store.append_fast(&[batch(0, all)]).unwrap();
    let view = zoom::zoom(&store, "Photons", None, false).unwrap();
    assert_eq!(view["micro"][0]["quote"], text);
    assert!(view.to_string().len() < 4200);
    assert_eq!(store.timings().folded_batches, 0);
}
#[test]
fn scenario_interval_and_no_ledger_writes() {
    let p = temp();
    let store = Store::open(&p).unwrap();
    let mut events = vec![question()];
    for (id, slot) in [("a", "option"), ("b", "option"), ("c", "criterion")] {
        events.push(Event::Item(Item {
            id: ItemId(id.into()),
            slot: slot.into(),
            text: id.into(),
            inquiry: q(),
            parent: None,
            statements: vec![],
        }));
    }
    events.push(Event::Criterion(Criterion {
        item: ItemId("c".into()),
        direction: Direction::AtLeast { limit: 2. },
        weight: 1.,
        unit: Some("m".into()),
    }));
    let state = store.append_batch(&batch(1, events)).unwrap();
    fs::create_dir_all(p.join("scenarios")).unwrap();
    let raw = "inquiry='q'\n[[set]]\noption='a'\ncriterion='c'\nvalue='[10, 90] cm'";
    fs::write(p.join("scenarios/short.toml"), raw).unwrap();
    let before = fs::read(p.join("ledger/events.jsonl")).unwrap();
    let diff = scenario::named(&p, &state, "short").unwrap();
    assert!(!diff.changed.is_empty());
    assert!(scenario::named(&p, &state, "../short").is_err());
    assert!(scenario::parse_file("inquiry='q'\nbase='short'").is_err());
    assert!(
        scenario::evaluate(
            &state,
            &scenario::parse_file(&raw.replace("'a'", "'missing'")).unwrap()
        )
        .is_err()
    );
    assert_eq!(before, fs::read(p.join("ledger/events.jsonl")).unwrap());
}
#[test]
fn b1_through_b13_core_lens_boundaries() {
    let src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut stack = vec![src_dir];
    while let Some(dir) = stack.pop() {
        for f in fs::read_dir(dir).unwrap() {
            let path = f.unwrap().path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("rs")
                || path.file_name().and_then(|n| n.to_str()) == Some("tests.rs")
            {
                continue;
            }
            let raw = fs::read_to_string(&path).unwrap();
            let code = raw
                .split("#[cfg(test)]\nmod tests")
                .next()
                .unwrap()
                .to_lowercase();
            for w in [
                "startup",
                "revenue",
                "customer",
                "moat",
                "competitor",
                "wedge",
                "창업",
                "매출",
                "고객",
                "해자",
            ] {
                assert!(!code.contains(w), "{w} in core ({})", path.display())
            }
        }
    }
    let raw = include_str!("../../../lenses/explore.toml");
    assert!(Lens::parse(&format!("execute='anything'\n{raw}")).is_err());
    assert!(Lens::parse(&raw.replace("slot_filled", "arbitrary")).is_err());
    let mut s = State::default();
    apply(&mut s, vec![question()]);
    for topic in ["플랫폼 인프라", "orbital motion", "photoelectric effect"] {
        apply(&mut s, vec![Event::Statement(st(topic, topic))]);
    }
    let core = |s: &State| {
        serde_json::to_vec(&(
            state::derive(s),
            format!(
                "{:?}",
                state::admit(
                    s,
                    &BTreeMap::new(),
                    &Actor::Human,
                    Event::Statement(st("x", "hypothesis"))
                )
            ),
            score::rank(s, &q(), &[]),
            calib::calibration(s),
        ))
        .unwrap()
    };
    let expected = core(&s);
    for name in [
        "decide",
        "opportunity",
        "explore",
        "learn",
        "mechanism",
        "market",
        "strategy",
    ] {
        let lens = Lens::builtin(name);
        assert_eq!(lens.name, name);
        assert!(!lens.slot.is_empty());
        let warnings = lens::warnings(&s, &q(), &lens);
        assert!(
            warnings
                .iter()
                .all(|w| w.severity != verify::Severity::Critical && w.code.starts_with("lens:"))
        );
        assert_eq!(expected, core(&s));
    }
    let v = serde_json::to_value(verify::verify(&s, None)).unwrap();
    assert!(v.get("overall_pass").is_none());
    assert_eq!(Lens::builtin("기획").name, "explore");
    let mut item = Item {
        id: ItemId("skip".into()),
        slot: "question".into(),
        inquiry: q(),
        parent: None,
        text: "not_applicable:".into(),
        statements: vec![],
    };
    apply(&mut s, vec![Event::Item(item.clone())]);
    assert!(!lens::filled(&s, &q(), "question"));
    item.text.push_str(" outside this study");
    apply(&mut s, vec![Event::Item(item)]);
    assert!(lens::filled(&s, &q(), "question"));
}
#[test]
fn copied_lens_prompt_all_evidence_origins() {
    let mut s = State::default();
    apply(&mut s, vec![question()]);
    let hint = Lens::builtin("explore").prompt_hint;
    for (id, origin) in [
        ("a", Origin::HumanNote),
        ("b", Origin::File),
        ("c", Origin::Web),
    ] {
        let mut source = src(id, &hint);
        source.origin = origin;
        let mut claim = st(id, &hint);
        claim.evidence.push(evidence(&source, &hint));
        apply(&mut s, vec![Event::Source(source), Event::Statement(claim)]);
    }
    assert_eq!(verify::verify(&s, None).provenance.laundering_overlaps, 3);
}
