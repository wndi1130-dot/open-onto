//! Motif ranking, the state image and two page fixes, through the public paths only.
#![forbid(unsafe_code)]
use onto_core::{
    conservation, expect, extract,
    model::*,
    motif::{self, Bridge},
    snapshot::{self, Image, SnapshotError, Stamp},
    state,
    store::{Store, sha256_hex},
    text,
    vantage::{self, VantageRequest},
    worlds::Threshold,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

// ───────────────────────── Fixtures ─────────────────────────

fn batch(id: &str, events: Vec<Event>) -> Batch {
    Batch {
        v: LEDGER_VERSION,
        id: BatchId(id.into()),
        at: Ts(1),
        actor: Actor::Human,
        events,
    }
}

fn source(id: &str, body: &str) -> Source {
    let hash = sha256_hex(body.as_bytes());
    Source {
        id: SourceId(id.into()),
        origin: Origin::File,
        uri: format!("file:///{id}"),
        title: id.into(),
        published: None,
        retrieved_at: Ts(1),
        raw_sha256: hash.clone(),
        text_sha256: hash,
        extractor: "test".into(),
        supersedes: None,
    }
}

fn statement(id: &str, body: &str) -> Statement {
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

fn entity(id: &str, name: &str) -> Entity {
    Entity {
        id: EntityId(id.into()),
        name: name.into(),
        kind: "concept".into(),
        context: None,
        aliases: vec![],
        external_ids: BTreeMap::new(),
    }
}

fn same_as(id: &str, a: &str, b: &str) -> Event {
    Event::Identity(Identity {
        id: IdentityId(id.into()),
        a: EntityId(a.into()),
        b: EntityId(b.into()),
        relation: IdentityRelation::SameAs,
        basis: "test".into(),
    })
}

struct Vault(PathBuf);
impl Vault {
    fn new() -> Self {
        static NO: AtomicU64 = AtomicU64::new(0);
        let n = NO.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("onto-v41-cache-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    fn ledger(&self) -> PathBuf {
        self.0.join("ledger/events.jsonl")
    }
    fn image(&self) -> PathBuf {
        self.0.join(".onto/state.bin")
    }
    fn reader(&self) -> Store {
        Store::open_existing_readonly(&self.0).unwrap()
    }
    /// What a replay from byte 0 gives, computed without the store.
    fn cold(&self) -> State {
        let mut s = State::default();
        for line in fs::read_to_string(self.ledger()).unwrap().lines() {
            state::apply(&mut s, &serde_json::from_str(line).unwrap()).unwrap();
        }
        s
    }
}
impl Drop for Vault {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// `Debug` prints every field, so it is an oracle that does not share code with the codec.
fn same(a: &State, b: &State) {
    let (a, b) = (format!("{a:?}"), format!("{b:?}"));
    if a != b {
        let at = a.bytes().zip(b.bytes()).take_while(|(x, y)| x == y).count();
        let cut = |s: &str| {
            let bytes = &s.as_bytes()[at.saturating_sub(80)..(at + 80).min(s.len())];
            String::from_utf8_lossy(bytes).into_owned()
        };
        panic!("states differ at {at}:\n{}\n{}", cut(&a), cut(&b));
    }
}

/// One extracted document as the CLI would store it.
fn document(store: &Store, id: &str, body: &str, reply: &str) -> Vec<Event> {
    store.write_raw(body.as_bytes(), body).unwrap();
    let src = source(id, body);
    let (facts, bad) = extract::parse_lines(reply, &text::sentences(body), &src, body, id);
    assert!(bad.is_empty(), "{id} {bad:?}");
    let mut events = vec![Event::Source(src)];
    events.extend(facts);
    events
}

fn reading(store: &Store, id: &str, line: &str, fields: &str) -> Vec<Event> {
    document(
        store,
        id,
        line,
        &format!("C|1|asserted|unknown|{line}\nM|{fields}"),
    )
}

/// A balance that does not close, for `subject`.
fn open_component(store: &Store, tag: &str, subject: &str) -> Vec<Event> {
    [
        (
            "open",
            format!("{subject} reported closing inventory of 240 MWh at end-2024."),
            format!(
                "{subject}|closing inventory|stock|end-2024|240 MWh|reported|none|none|closing"
            ),
        ),
        (
            "in",
            format!("{subject} reported inventory inflow of 95 MWh in 2025."),
            format!("{subject}|inventory inflow|flow|2025|95 MWh|reported|none|none|inflow"),
        ),
        (
            "out",
            format!("{subject} reported inventory outflow of 40 MWh in 2025."),
            format!("{subject}|inventory outflow|flow|2025|40 MWh|reported|none|none|outflow"),
        ),
        (
            "close",
            format!("{subject} reported closing inventory of 345 MWh at end-2025."),
            format!(
                "{subject}|closing inventory|stock|end-2025|345 MWh|reported|none|none|closing"
            ),
        ),
    ]
    .iter()
    .flat_map(|(part, line, fields)| reading(store, &format!("{tag}{part}"), line, fields))
    .collect()
}

fn texts(store: &Store, s: &State) -> BTreeMap<SourceId, String> {
    s.sources
        .values()
        .filter_map(|src| {
            let body = store.read_source_text(&src.text_sha256).ok()?;
            Some((src.id.clone(), body))
        })
        .collect()
}

/// `conserve`, `vantage` and `expect`, as text.
fn outputs(store: &Store, s: &State) -> [String; 3] {
    let texts = texts(store, s);
    let thresholds = [Threshold::parse("closing_inventory >= 300 MWh").unwrap()];
    let request = VantageRequest {
        thresholds: &thresholds,
        ..Default::default()
    };
    [
        serde_json::to_string(&conservation::conserve(s, None, &texts).unwrap()).unwrap(),
        serde_json::to_string(&vantage::compute(s, &texts, request).unwrap()).unwrap(),
        serde_json::to_string(&expect::compute(s, None, &texts, &thresholds).unwrap()).unwrap(),
    ]
}

// ───────────────────────── Motif ─────────────────────────

/// Eight unrelated single links per label, and two hubs from different sources with the same five
/// arcs around differently named neighbours.
struct Shapes {
    events: Vec<Event>,
}
impl Shapes {
    fn link(&mut self, src: &str, dst: &str, family: LinkFamily, polarity: Option<Polarity>) {
        let id = format!("l{:04}", self.events.len());
        let body = format!("{src} {dst}");
        let document = source(&format!("doc-{id}"), &body);
        let mut st = statement(&id, &body);
        st.evidence.push(Evidence {
            source: document.id.clone(),
            span: Span {
                start: 0,
                end: body.len() as u32,
            },
            quote: body,
            stance: Stance::Supports,
        });
        self.events.extend([
            Event::Source(document),
            Event::Statement(st),
            Event::Link(Link {
                id: LinkId(id.clone()),
                src: EntityId(src.into()),
                dst: EntityId(dst.into()),
                family,
                label: "x".into(),
                statement: StatementId(id.clone()),
            }),
            Event::LinkAttr(LinkAttr {
                link: LinkId(id),
                polarity,
                note: None,
            }),
        ]);
    }
}

const HUB: [(LinkFamily, Option<Polarity>); 5] = [
    (LinkFamily::Precedes, Some(Polarity::Inhibits)),
    (LinkFamily::Contrasts, Some(Polarity::Promotes)),
    (LinkFamily::IsA, None),
    (LinkFamily::Analogous, Some(Polarity::Inhibits)),
    (LinkFamily::PartOf, Some(Polarity::Promotes)),
];

fn shapes(rename: &dyn Fn(&str) -> String) -> State {
    let mut g = Shapes { events: vec![] };
    for hub in ["glacier", "senate"] {
        for (i, (family, polarity)) in HUB.into_iter().enumerate() {
            g.link(hub, &format!("{hub}spoke{i}"), family, polarity);
        }
    }
    for i in 0..60 {
        let polarity = [Some(Polarity::Promotes), None][i % 2];
        g.link(
            &format!("cause{i}"),
            &format!("effect{i}"),
            LinkFamily::Causes,
            polarity,
        );
    }
    let mut names = BTreeSet::new();
    for e in &mut g.events {
        if let Event::Link(l) = e {
            for id in [&mut l.src, &mut l.dst] {
                names.insert(id.0.clone());
                id.0 = rename(&id.0);
            }
        }
    }
    let entities = names
        .iter()
        .map(|n| Event::Entity(entity(&rename(n), n)))
        .collect();
    let mut s = State::default();
    state::apply(&mut s, &batch("names", entities)).unwrap();
    state::apply(&mut s, &batch("graph", g.events)).unwrap();
    s
}

type Row = (String, String, u64, u64, u64, u64, u64);
fn rows(bridges: &[Bridge]) -> Vec<Row> {
    bridges
        .iter()
        .map(|b| {
            (
                b.left_name.clone(),
                b.right_name.clone(),
                b.signature,
                b.score.to_bits(),
                b.motif_sim.to_bits(),
                b.rarity_bits.to_bits(),
                b.estimated_fdr.to_bits(),
            )
        })
        .collect()
}

#[test]
fn motif_e2_suppresses_leaf_pairs_and_keeps_the_rare_shape() {
    let s = shapes(&|n| n.to_owned());
    let bridges = motif::bisociate(&s, None, 32);
    let pair = BTreeSet::from([
        bridges[0].left_name.as_str(),
        bridges[0].right_name.as_str(),
    ]);
    assert_eq!(pair, BTreeSet::from(["glacier", "senate"]));
    let top = &bridges[0];
    // Five arcs, each held by 2 of the 132 entities.
    assert!((top.rarity_bits - 5. * 66f64.log2()).abs() < 1e-9);
    assert!(top.estimated_fdr <= motif::MAX_FDR, "{top:?}");
    assert_eq!((top.motif_sim, top.lexical_jaccard), (1., 0.));
    assert_eq!(top.score, 1.);
    assert!(
        bridges
            .iter()
            .all(|b| !b.left_name.starts_with("cause") && !b.left_name.starts_with("effect")),
        "{bridges:?}"
    );
    let json = serde_json::to_value(top).unwrap();
    for field in [
        "left",
        "right",
        "left_name",
        "right_name",
        "motif_sim",
        "lexical_jaccard",
        "score",
        "tag",
        "signature",
        "examples",
        "rarity_bits",
        "estimated_fdr",
    ] {
        assert!(!json[field].is_null(), "{field}");
    }
}

#[test]
fn motif_large_graph_of_leaves_reports_nothing() {
    let mut g = Shapes { events: vec![] };
    for i in 0..40 {
        g.link(
            &format!("a{i}"),
            &format!("b{i}"),
            LinkFamily::Causes,
            Some(Polarity::Promotes),
        );
    }
    let mut s = State::default();
    state::apply(&mut s, &batch("leaves", g.events)).unwrap();
    assert!(motif::bisociate(&s, None, 32).is_empty());
}

#[test]
fn motif_ranking_does_not_depend_on_entity_ids() {
    let reference = rows(&motif::bisociate(&shapes(&|n| n.to_owned()), None, 32));
    let renames: [&dyn Fn(&str) -> String; 3] = [
        &|n| n.chars().rev().collect(),
        &|n| sha256_hex(n.as_bytes()),
        &|n| format!("st_{}_e1", sha256_hex(format!("salt{n}").as_bytes())),
    ];
    for rename in renames {
        assert_eq!(
            rows(&motif::bisociate(&shapes(rename), None, 32)),
            reference
        );
    }
    // The same holds where every pair ties: a small graph of identical links.
    let tied = |rename: &dyn Fn(&str) -> String| {
        let mut s = State::default();
        let mut events = vec![];
        for i in 0..6 {
            let (a, b) = (format!("left{i}"), format!("right{i}"));
            let id = format!("t{i}");
            events.extend([
                Event::Entity(entity(&rename(&a), &a)),
                Event::Entity(entity(&rename(&b), &b)),
                Event::Statement(statement(&id, &format!("{a} {b}"))),
                Event::Link(Link {
                    id: LinkId(id.clone()),
                    src: EntityId(rename(&a)),
                    dst: EntityId(rename(&b)),
                    family: LinkFamily::Causes,
                    label: "x".into(),
                    statement: StatementId(id),
                }),
            ]);
        }
        state::apply(&mut s, &batch("tied", events)).unwrap();
        rows(&motif::bisociate(&s, None, 5))
    };
    let reference = tied(&|n| n.to_owned());
    assert_eq!(reference.len(), 5);
    for rename in renames {
        assert_eq!(tied(rename), reference);
    }
}

#[test]
fn motif_reads_hyperlink_roles_and_partial_overlap() {
    let mut s = State::default();
    let mut events = vec![];
    let hyper = |events: &mut Vec<Event>, hub: &str, i: usize, role: HyperRole| {
        let id = format!("{hub}{i}");
        let (other, end) = (format!("{hub}in{i}"), format!("{hub}out{i}"));
        events.push(Event::Statement(statement(&id, &format!("{hub} {other}"))));
        let member = |role, id: &str| HyperMember {
            role,
            entity: EntityId(id.into()),
        };
        events.push(Event::HyperLink(HyperLink {
            id: HyperLinkId(id.clone()),
            family: LinkFamily::Causes,
            combinator: HyperCombinator::AllOf,
            members: BTreeSet::from([
                member(role, hub),
                member(HyperRole::Cause, &other),
                member(HyperRole::Effect, &end),
            ]),
            polarity: None,
            guard: RegimeGuard::default(),
            dynamics: None,
            refines: None,
            label: "x".into(),
            statement: StatementId(id),
        }));
    };
    use HyperRole::{Agent, Condition, Inhibitor};
    // Three shared roles, and a fourth arc on each side that the other lacks.
    for (hub, last) in [("reef", Agent), ("bank", Inhibitor)] {
        for (i, role) in [Condition, Agent, Inhibitor, last].into_iter().enumerate() {
            hyper(&mut events, hub, i, role);
        }
    }
    state::apply(&mut s, &batch("hyper", events)).unwrap();
    assert!(s.links.is_empty());
    let bridges = motif::bisociate(&s, None, 32);
    assert_eq!(bridges.len(), 1, "{bridges:?}");
    let b = &bridges[0];
    assert_eq!(
        BTreeSet::from([b.left_name.as_str(), b.right_name.as_str()]),
        BTreeSet::from(["bank", "reef"])
    );
    assert!(b.motif_sim > 0. && b.motif_sim < 1., "{b:?}");
}

// ───────────────────────── State image ─────────────────────────

const LENS: &str = r#"
lens_schema = 2
name = "own"
title = "Own"
description = "d"
prompt_hint = "h"
extract_qualifiers = ["unit"]
blocks = ["b"]
[[slot]]
name = "option"
role = "option"
title = "Options"
fields = ["f"]
[[check]]
code = "min_statements"
level = "gate"
slot = "option"
min = 2
[propose]
slots = ["option"]
buckets = ["x"]
max_candidates = 4
min_buckets = 2
[tensor]
scale_labels = { micro = "part" }
regime_keys = ["phase"]
[relations]
net_of = { net = ["tax"] }
surrogate_of = { proxy = "real" }
part_of = { whole = ["part"] }
"#;

/// Records for every collection of `State`, so that the codec cannot skip one unnoticed.
fn everything(store: &Store) -> Vec<Batch> {
    let mut out = Vec::new();
    let mut facts = open_component(store, "z", "Zephyr");
    let regulator = "Transfer requires regulator consent.";
    facts.extend(document(
        store,
        "permit",
        regulator,
        &format!("C|1|asserted|unknown|{regulator}\nH|all|transfer|sale|if regulator consent"),
    ));
    out.push(batch("facts", facts));
    // Older records reach the collections that extraction does not fill.
    let raw = r#"[
      {"t":"source","d":{"id":"S","origin":"web","uri":"https://a.invalid","title":"é漢","published":"2024-02","retrieved_at":-5,"raw_sha256":"0000000000000000000000000000000000000000000000000000000000000001","text_sha256":"0000000000000000000000000000000000000000000000000000000000000002","extractor":"x","supersedes":"zopen"}},
      {"t":"statement","d":{"id":"A","basis":"inference","modality":"forecast","text":"Total = North + South","speaker":"Kim","qualifiers":{"unit":"kg"},"valid_from":"2024","valid_to":"2025-01-02","evidence":[{"source":"S","span":{"start":0,"end":21},"quote":"Total = North + South","stance":"supports"}],"support_sets":[["B"],[]]}},
      {"t":"statement","d":{"id":"B","basis":"reported","modality":"unclear","text":"b","speaker":null,"valid_from":null,"valid_to":null}},
      {"t":"check","d":{"statement":"B","outcome":"partial"}},
      {"t":"retract","d":{"target":"B","reason":"gone"}},
      {"t":"entity","d":{"id":"E1","name":"Alpha","kind":"org","context":"north","aliases":["Al"],"external_ids":{"k":"v"}}},
      {"t":"entity","d":{"id":"E2","name":"Beta","kind":"org","context":null}},
      {"t":"identity","d":{"id":"I","a":"E1","b":"E2","relation":"distinct_from","basis":"seen"}},
      {"t":"link","d":{"id":"L","src":"E1","dst":"E2","family":"depends_on","label":"needs","statement":"A"}},
      {"t":"link_attr","d":{"link":"L","polarity":"inhibits","note":"n"}},
      {"t":"inquiry_open","d":{"id":"Q","title":"t","question":"q","lens":"explore"}},
      {"t":"attach","d":{"inquiry":"Q","statement":"A","attached":true}},
      {"t":"attach_source","d":{"inquiry":"Q","source":"S","attached":true}},
      {"t":"item","d":{"id":"O","inquiry":"Q","slot":"option","text":"o","parent":null,"statements":["A"]}},
      {"t":"item","d":{"id":"C","inquiry":"Q","slot":"criterion","text":"c","parent":"O","statements":["A"]}},
      {"t":"item_state","d":{"item":"O","state":"chosen"}},
      {"t":"criterion","d":{"item":"C","weight":0.1,"direction":{"rule":"at_most","limit":-2.5},"unit":"kg"}},
      {"t":"cell","d":{"option":"O","criterion":"C","value":{"k":"measure","lo":1.1,"hi":1.3,"unit":"kg"},"statement":"A"}},
      {"t":"cell","d":{"option":"C","criterion":"C","value":{"k":"rating","v":4},"statement":null}},
      {"t":"search","d":{"inquiry":"Q","item":"O","provider":"p","query":"q","lang":"ko","hits":300,"relevant":2,"error":null}},
      {"t":"verdict","d":{"target":{"k":"item","id":"O"},"prediction":"p","outcome":null,"note":"n"}},
      {"t":"prose","d":{"page":"p","block":"b","markdown":"m","cites":["A"]}},
      {"t":"human_text","d":{"page":"p","skeleton":"{{onto:b}}"}},
      {"t":"queued","d":{"proposal":"P1","reason":"not_reported","event":{"t":"item_field","d":{"item":"O","key":"k","value":{"k":"prob","v":0.3}}}}},
      {"t":"queued","d":{"proposal":"P2","reason":"identity_clash","event":{"t":"mention","d":{"statement":"A","entity":"E1"}}}},
      {"t":"resolved","d":{"proposal":"P2","accepted":true}},
      {"t":"supersede","d":{"old":"B","new":"A","effective":"2024","reason":"newer","withdrawn":true}},
      {"t":"conflict","d":{"a":"B","b":"A","kind":"tension","basis":"x"}},
      {"t":"source_meta","d":{"source":"S","published":"2023","via":"human","lang":"en"}},
      {"t":"source_link","d":{"a":"S","b":"zopen","relation":"independent","basis":"human"}},
      {"t":"item_field","d":{"item":"O","key":"due","value":{"k":"date","v":"2026"}}},
      {"t":"formula","d":{"target":"C","option":null,"expr":"a*b","out_unit":"kg","vars":{"a":{"k":"cell","option":"O","criterion":"C"},"b":{"k":"const","lo":0.1,"hi":0.2,"unit":"1","grade":"assumed","statement":null}}}},
      {"t":"receipt","d":{"inquiry":"Q","target":{"k":"statement","id":"A"},"intent":"counter","provider":"p","query":"q","lang":"en","hits":[{"uri":"u","title":"t"}],"added_sources":["S"],"error":null}},
      {"t":"forecast","d":{"target":{"k":"statement","id":"A"},"p":0.7,"horizon":"2030","falsify_if":"no"}},
      {"t":"llm_run","d":{"kind":"check","source":"S","statement":"A","inquiry":null,"model":"m","prompt_sha256":"h","window":[1,9],"status":"truncated","in_tokens":7,"out_tokens":70000,"cost_micro_usd":5000000000,"detail":{"a":"b"}}},
      {"t":"proposal_meta","d":{"proposal":"P1","inquiry":"Q","kind":"merge","bucket":"b","dedupe_key":"k","rationale":"S","finding":"F"}},
      {"t":"finding_ack","d":{"finding":"F","status":"pursued","note":"n"}},
      {"t":"scenario_merged","d":{"scenario":"SC","title":"t","staged_sha256":"h","accepted":1,"rejected":0}},
      {"t":"approval","d":{"proposals":["P1"],"tty":true,"agent_markers":["X"]}},
      {"t":"verify_stamp","d":{"scope":"Q","rules_version":3,"ledger_bytes":9,"ledger_tail_sha256":"h","report_sha256":"r","critical":0,"warning":2}},
      {"t":"hyper_link","d":{"id":"H","family":"causes","combinator":{"op":"at_least","min_active":2},"members":[{"role":"cause","entity":"E1"},{"role":"agent","entity":"E2"},{"role":"cause","entity":"E3"},{"role":"effect","entity":"E4"}],"polarity":"promotes","guard":{"valid_from":"2020","predicates":{"phase":["dry","wet"]}},"dynamics":{"lag":{"lo":1,"hi":2,"raw":"1-2 s"}},"refines":"L","label":"l","statement":"A"}},
      {"t":"measurement","d":{"id":"M","statement":"A","entity":"E1","metric":"mass","kind":{"k":"intensive","per":"unit","at":"2024","weight":"zopen_m1"},"raw":"0.1 kg","lo":0.1,"hi":0.30000000000000004,"unit":"kg","basis":"b","net_of":["tax"],"surrogate_of":"s","per_denominator":"d","cue":"c","lineage":"l","period_grounded":false,"period_note":{"raw":"FY24","via":{"column":{"start":3,"end":9}}}}},
      {"t":"frame","d":{"statement":"A","design":"synthesis","incentive":"against_interest","selection":["attrition"],"adjusted_for":["E1"]}},
      {"t":"scale_anchor","d":{"entity":"E1","level":"macro"}}
    ]"#;
    out.push(batch("records", serde_json::from_str(raw).unwrap()));
    let one = |id: &str, event: Event| batch(id, vec![event]);
    out.push(one(
        "lens",
        Event::LensSnapshot {
            inquiry: InquiryId("Q".into()),
            lens: Lens::parse(LENS).unwrap(),
        },
    ));
    out.push(one(
        "law",
        Event::Law(PrintedLaw {
            statement: StatementId("A".into()),
            kind: LawKind::Sum,
            result: "Total".into(),
            operands: vec![(1, "North".into()), (-1, "South".into())],
        }),
    ));
    out.push(one(
        "expect",
        Event::Expect(Expect {
            id: ExpectId("X".into()),
            target_kind: ExpectKind::Human,
            spec: "s".into(),
            p: 0.25,
            horizon: None,
            source_clusters: vec!["c".into()],
            by_finding: Some(FindingId("F".into())),
        }),
    ));
    out.push(one(
        "resolve",
        Event::Resolve(Resolve {
            expect: ExpectId("X".into()),
            outcome: true,
            evidence_clusters: vec!["other".into()],
            note: "n".into(),
        }),
    ));
    out.push(one(
        "episode",
        Event::Episode(Episode {
            id: EpisodeId("EP".into()),
            query: "q".into(),
            inquiry: Some(InquiryId("Q".into())),
            profile: "p".into(),
            shown_findings: vec![FindingId("F".into())],
            evidence_ids: vec![StatementId("A".into())],
            source_clusters: 3,
            latency_us: 1 << 40,
        }),
    ));
    out
}

/// An observed extraction, which fills `observations` and `ingest`.
fn observed(store: &Store, before: &State) -> Batch {
    let line = "Quarry shipped 12 t in 2025.";
    let mut events = reading(
        store,
        "quarry",
        line,
        "Quarry|shipments|flow|2025|12 t|none|none|none|shipped",
    );
    let run = serde_json::json!({"t":"llm_run","d":{"kind":"extract","source":"quarry",
        "statement":null,"inquiry":null,"model":"glm-5","prompt_sha256":"h","window":[1,1],
        "status":"ok","in_tokens":1,"out_tokens":1,"cost_micro_usd":1}});
    events.insert(1, serde_json::from_value(run).unwrap());
    let runs = events
        .iter()
        .filter_map(|e| match e {
            Event::Statement(st) => Some((st.id.clone(), 1)),
            _ => None,
        })
        .collect();
    let mut block = onto_core::observe::assemble(before, "glm-5", &events, &runs).unwrap();
    block.ingest = Some(IngestStats {
        emitted_m: 1,
        stored_m: 1,
        ..Default::default()
    });
    events.push(Event::Observations(block));
    Batch {
        actor: Actor::Model { id: "glm-5".into() },
        ..batch("observed", events)
    }
}

fn filled() -> (Vault, Store) {
    let vault = Vault::new();
    let store = Store::open(&vault.0).unwrap();
    for b in everything(&store) {
        store.append_fast(&[b]).unwrap();
    }
    let block = observed(&store, &store.load_state().unwrap());
    store.append_fast(&[block]).unwrap();
    (vault, store)
}

#[test]
fn snapshot_fixture_fills_every_collection() {
    let (vault, _store) = filled();
    let printed = format!("{:?}", vault.cold());
    // An empty collection prints as `name: {}` or `name: []` at the top level.
    let empty: Vec<_> = [
        "laws",
        "ingest",
        "sources",
        "statements",
        "statement_actors",
        "statement_recorded_at",
        "evidence_recorded_at",
        "checks",
        "retractions",
        "entities",
        "identities",
        "links",
        "link_recorded_at",
        "inquiries",
        "inquiry_statements",
        "items",
        "item_states",
        "criteria",
        "cells",
        "cell_recorded_at",
        "searches",
        "verdicts",
        "prose",
        "human_texts",
        "pending_queue",
        "resolved_proposals",
        "supersedes",
        "conflicts",
        "mentions",
        "link_attrs",
        "source_meta",
        "source_links",
        "inquiry_sources",
        "inquiry_lens",
        "item_fields",
        "formulas",
        "receipts",
        "forecasts",
        "expects",
        "resolutions",
        "episodes",
        "llm_runs",
        "proposal_meta",
        "finding_acks",
        "scenario_merges",
        "approvals",
        "verify_stamps",
        "hyperlinks",
        "measurements",
        "frames",
        "scales",
        "observations",
    ]
    .into_iter()
    .filter(|f| {
        assert!(printed.contains(&format!("{f}: ")), "{f}");
        ["{}", "[]"]
            .iter()
            .any(|e| printed.contains(&format!(" {f}: {e}")))
    })
    .collect();
    assert_eq!(empty, Vec::<&str>::new());
}

#[test]
fn snapshot_equals_cold_fold() {
    let (vault, store) = filled();
    let cold = vault.cold();
    let expected = outputs(&store, &cold);

    // Warm: the append left an image of the whole ledger, so no line is parsed.
    let reader = vault.reader();
    let warm = reader.load_state_readonly().unwrap();
    assert_eq!(reader.timings().folded_batches, 0);
    same(&warm, &cold);
    assert_eq!(outputs(&reader, &warm), expected);

    // Incremental: put an older image back. A read-only handle catches up in memory without
    // writing to the vault; a writable handle refreshes the image safely.
    let old = fs::read(vault.image()).unwrap();
    let more = batch("more", open_component(&store, "y", "Yarrow"));
    store.append_fast(&[more]).unwrap();
    let (cold, newest) = (vault.cold(), fs::read(vault.image()).unwrap());
    let expected = outputs(&store, &cold);
    assert_ne!(old, newest);
    fs::write(vault.image(), &old).unwrap();
    let reader = vault.reader();
    let caught_up = reader.load_state_readonly().unwrap();
    assert_eq!(reader.timings().folded_batches, 1);
    same(&caught_up, &cold);
    assert_eq!(outputs(&reader, &caught_up), expected);
    // Read-only handles MUST leave the vault untouched (zero writes).
    assert_eq!(fs::read(vault.image()).unwrap(), old);
    // Writable handle's lock-free read refreshes the image to match the writer.
    let writer_read = Store::open_existing(&vault.0).unwrap();
    same(&writer_read.load_state_readonly().unwrap(), &cold);
    assert_eq!(fs::read(vault.image()).unwrap(), newest);

    // Damage: one flipped bit anywhere, a cut or no file at all gives a full replay.
    let batches = fs::read_to_string(vault.ledger()).unwrap().lines().count() as u64;
    let mut damaged: Vec<Vec<u8>> = (0..24)
        .map(|k| {
            let mut bytes = newest.clone();
            let at = k * (bytes.len() - 1) / 23;
            bytes[at] ^= 1 << (k % 8);
            bytes
        })
        .collect();
    damaged.extend([
        vec![],
        newest[..7].to_vec(),
        newest[..newest.len() - 1].to_vec(),
        [&newest[..], b"x"].concat(),
    ]);
    for (k, bytes) in damaged.iter().enumerate() {
        fs::write(vault.image(), bytes).unwrap();
        let reader = vault.reader();
        let replayed = reader.load_state_readonly().unwrap();
        assert_eq!(reader.timings().folded_batches, batches, "case {k}");
        assert_eq!(
            fs::read(vault.image()).unwrap(),
            *bytes,
            "readonly must not mutate case {k}"
        );
        if k % 9 == 0 {
            same(&replayed, &cold);
            assert_eq!(outputs(&reader, &replayed), expected);
        }
    }
    fs::remove_file(vault.image()).unwrap();
    same(&vault.reader().load_state_readonly().unwrap(), &cold);
    assert!(
        !vault.image().exists(),
        "readonly must not create state.bin"
    );
    same(
        &Store::open_existing(&vault.0)
            .unwrap()
            .load_state_readonly()
            .unwrap(),
        &cold,
    );
    assert_eq!(fs::read(vault.image()).unwrap(), newest);
}

#[test]
fn snapshot_of_another_ledger_or_version_is_a_miss() {
    let (vault, _store) = filled();
    let (other, _other_store) = {
        let v = Vault::new();
        let store = Store::open(&v.0).unwrap();
        store
            .append_fast(&[batch("b", vec![Event::Entity(entity("E", "Elsewhere"))])])
            .unwrap();
        (v, store)
    };
    fs::copy(other.image(), vault.image()).unwrap();
    same(
        &vault.reader().load_state_readonly().unwrap(),
        &vault.cold(),
    );

    // A ledger that got shorter than its image.
    let ledger = fs::read(vault.ledger()).unwrap();
    let cut = ledger[..ledger.len() - 1]
        .iter()
        .rposition(|b| *b == b'\n')
        .unwrap()
        + 1;
    fs::write(vault.ledger(), &ledger[..cut]).unwrap();
    same(
        &vault.reader().load_state_readonly().unwrap(),
        &vault.cold(),
    );

    let bytes = fs::read(vault.image()).unwrap();
    assert!(Image::open(&bytes).and_then(|i| i.state()).is_ok());
    for at in [0, 8, 12] {
        let mut foreign = bytes.clone();
        foreign[at] ^= 0x40;
        assert_eq!(
            Image::open(&foreign).err(),
            Some(SnapshotError::Foreign),
            "byte {at}"
        );
    }
}

#[test]
fn readers_take_no_lock_and_leave_an_unfinished_line_alone() {
    let (vault, store) = filled();
    let cold = vault.cold();
    let image = fs::read(vault.image()).unwrap();
    // A writer holds the lock and is halfway through a line.
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(vault.0.join("ledger/.lock"))
        .unwrap();
    lock.try_lock().unwrap();
    let whole = fs::read(vault.ledger()).unwrap();
    let mut partial = whole.clone();
    partial.extend_from_slice(b"{\"v\":5,\"id\":\"half\",\"at\":1,\"act");
    fs::write(vault.ledger(), &partial).unwrap();
    fs::remove_file(vault.image()).unwrap();
    let start = Instant::now();
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..3 {
                    same(&vault.reader().load_state_readonly().unwrap(), &cold);
                }
            });
        }
    });
    // Waiting for the lock would take 15 seconds and fail.
    assert!(start.elapsed() < Duration::from_secs(14));
    assert!(!vault.image().exists(), "the lock was held");
    assert_eq!(fs::read(vault.ledger()).unwrap(), partial);
    lock.unlock().unwrap();

    // The writer is gone: a read-only handle still leaves the vault untouched, while a writable
    // handle may leave an image covering complete lines only.
    same(&vault.reader().load_state_readonly().unwrap(), &cold);
    assert!(!vault.image().exists(), "readonly must not write image");
    same(&store.load_state_readonly().unwrap(), &cold);
    assert_eq!(fs::read(vault.image()).unwrap(), image);
    assert_eq!(fs::read(vault.ledger()).unwrap(), partial);
    fs::write(vault.ledger(), &whole).unwrap();
    drop(store);

    let reader = vault.reader();
    assert!(reader.append_fast(&[batch("no", vec![])]).is_err());
    assert!(reader.write_raw(b"x", "x").is_err());
    assert!(reader.rebuild_index().is_err());
    assert!(!reader.search("Zephyr", 5, false).unwrap().is_empty());
    assert_eq!(fs::read(vault.ledger()).unwrap(), whole);
    assert!(Store::open_existing_readonly(vault.0.join("missing")).is_err());
    let leftovers = fs::read_dir(vault.0.join(".onto"))
        .unwrap()
        .filter(|e| {
            let name = e.as_ref().unwrap().file_name();
            name.to_string_lossy().contains("state.bin.tmp")
        })
        .count();
    assert_eq!(leftovers, 0);
}

#[test]
fn concurrent_writers_and_readers_agree() {
    let vault = Vault::new();
    let store = Store::open(&vault.0).unwrap();
    std::thread::scope(|scope| {
        for w in 0..2 {
            let store = store.clone();
            scope.spawn(move || {
                for i in 0..8 {
                    let id = format!("w{w}-{i}");
                    store
                        .append_fast(&[batch(&id, vec![Event::Statement(statement(&id, &id))])])
                        .unwrap();
                }
            });
        }
        for _ in 0..2 {
            scope.spawn(|| {
                let mut seen = 0;
                for _ in 0..20 {
                    let now = vault.reader().load_state_readonly().unwrap();
                    assert!(now.statements.len() >= seen);
                    seen = now.statements.len();
                }
            });
        }
    });
    let reader = vault.reader();
    let last = reader.load_state_readonly().unwrap();
    assert_eq!(
        (last.statements.len(), reader.timings().folded_batches),
        (16, 0)
    );
    same(&last, &vault.cold());
}

/// If this fails, the image layout or the fold changed. Bump `snapshot::FORMAT_VERSION` or
/// `snapshot::FOLD_SEMANTICS_EPOCH` and pin the new digest, or old images would be trusted.
#[test]
fn snapshot_layout_and_fold_are_pinned() {
    // Fixed records only: a better extractor must not look like a new layout.
    let vault = Vault::new();
    let store = Store::open(&vault.0).unwrap();
    let mut s = State::default();
    for b in everything(&store).iter().skip(1) {
        state::apply(&mut s, b).unwrap();
    }
    let mut ledger = fs::File::open(vault.ledger()).unwrap();
    let bytes = snapshot::encode(&s, &Stamp::read(&mut ledger, 0).unwrap());
    assert_eq!(&bytes[..8], b"ONTOSNP\x01");
    assert_eq!(
        (
            snapshot::FORMAT_VERSION,
            snapshot::FOLD_SEMANTICS_EPOCH,
            sha256_hex(&bytes).as_str()
        ),
        (1, 1, PINNED)
    );
}
const PINNED: &str = "0fbb433012fca5fb4db77810b4eb506ec29bfc251b4af0741eef4233293b6b02";

/// 56 documents, 337 batches and about 7 MB, the shape of the vault that took 520 ms.
fn large(path: &Path) -> Store {
    let store = Store::open(path).unwrap();
    let mut batches = Vec::new();
    for n in 0..337 {
        let doc = n % 56;
        let mut events = Vec::new();
        for i in 0..18 {
            let line = format!(
                "Producer {doc} reported output of {} MWh for unit {i} in period {n}, which the operator described as consistent with the published maintenance plan.",
                100 + i
            );
            let id = format!("st_01MAQ{n:05}{i:03}ABCDEFGHJK");
            let src = source(&format!("src_01MAQ{doc:05}"), &format!("document {doc}"));
            let who = format!("{id}_e1");
            let mut st = statement(&id, &line);
            st.evidence.push(Evidence {
                source: src.id.clone(),
                span: Span {
                    start: 0,
                    end: line.len() as u32,
                },
                quote: line.clone(),
                stance: Stance::Supports,
            });
            if i == 0 {
                events.push(Event::Source(src));
            }
            let measurement = serde_json::json!({"t":"measurement","d":{
                "id":format!("{id}_m1"),"statement":id,"entity":who,"metric":"output",
                "kind":{"k":"flow","from":"2025","to":"2025"},"raw":format!("{} MWh",100+i),
                "lo":f64::from(100+i),"hi":f64::from(100+i),"unit":"MWh","cue":"output",
                "lineage":"glm"}});
            events.extend([
                Event::Entity(entity(&who, &format!("Producer {doc}"))),
                Event::Statement(st),
                serde_json::from_value(measurement).unwrap(),
                Event::Mention {
                    statement: StatementId(id),
                    entity: EntityId(who),
                },
            ]);
        }
        batches.push(batch(&format!("b{n}"), events));
    }
    store.append_fast(&batches).unwrap();
    store
}

#[test]
fn warm_read_of_a_seven_megabyte_ledger() {
    let vault = Vault::new();
    let store = large(&vault.0);
    let bytes = fs::metadata(vault.ledger()).unwrap().len();
    assert!((6_500_000..9_000_000).contains(&bytes), "{bytes}");
    let time = |f: &dyn Fn() -> State| {
        let start = Instant::now();
        let s = f();
        let took = start.elapsed();
        assert_eq!(s.statements.len(), 337 * 18);
        took
    };
    let median = |f: &dyn Fn() -> State| {
        let mut runs: Vec<_> = (0..7).map(|_| time(f)).collect();
        runs.sort_unstable();
        runs[3]
    };
    let warm = median(&|| {
        let reader = vault.reader();
        let s = reader.load_state_readonly().unwrap();
        assert_eq!(reader.timings().folded_batches, 0);
        s
    });
    let cold = median(&|| store.load_state().unwrap());
    let one = |id: &str| batch(id, vec![Event::Entity(entity(id, id))]);
    let start = Instant::now();
    store.append_fast(&[one("n1")]).unwrap();
    let append = start.elapsed();
    let image = fs::metadata(vault.image()).unwrap().len();
    eprintln!(
        "ledger {bytes} B, image {image} B: warm {warm:?}, locked replay {cold:?}, one append {append:?}"
    );
    assert!(warm < cold, "warm {warm:?} cold {cold:?}");
    // Timing is only a gate in an optimized build on a quiet machine.
    if std::env::var_os("ONTO_SNAPSHOT_BENCH").is_some() {
        assert!(warm < Duration::from_millis(80), "{warm:?}");
    }
}

// ───────────────────────── Page and names ─────────────────────────

fn next_lines(view: &vantage::VantageReport) -> Vec<String> {
    view.sections
        .iter()
        .filter(|s| s.heading == "CHECK NEXT")
        .flat_map(|s| s.lines.clone())
        .collect()
}

#[test]
fn missing_threshold_is_said_once() {
    let vault = Vault::new();
    let store = Store::open(&vault.0).unwrap();
    let subjects = ["Boreal", "Cobalt", "Dunlin", "Ember", "Fjord", "Garnet"];
    for name in subjects {
        store
            .append_fast(&[batch(name, open_component(&store, name, name))])
            .unwrap();
    }
    let s = store.load_state().unwrap();
    let texts = texts(&store, &s);
    let page = |thresholds: &[Threshold], budget: usize| {
        let request = VantageRequest {
            thresholds,
            budget_tokens: budget,
            ..Default::default()
        };
        vantage::compute(&s, &texts, request).unwrap()
    };
    let view = page(&[], 600);
    assert_eq!(view.worlds.len(), 6);
    let human = view.markdown();
    assert_eq!(human.matches("No decision threshold").count(), 1, "{human}");
    assert!(human.contains("6 open components"), "{human}");
    assert!(human.contains("--threshold"), "{human}");

    // Six thresholds would match nothing here, and that is a different remark.
    let view = page(&[Threshold::parse("rainfall >= 3 mm").unwrap()], 600);
    let human = view.markdown();
    assert!(!human.contains("No decision threshold"), "{human}");
    assert_eq!(human.matches("No supplied threshold").count(), 1);
    for budget in [60, 200, 600] {
        let lines = next_lines(&page(&[], budget));
        let distinct: BTreeSet<_> = lines.iter().collect();
        assert_eq!(distinct.len(), lines.len());
    }
}

#[test]
fn entity_names_are_readable() {
    let mut s = State::default();
    let mut nameless = entity("st_4_e1", "st_4_e1");
    nameless.aliases = vec!["st_9_e2".into(), "Delta Works".into(), "Delta".into()];
    state::apply(
        &mut s,
        &batch(
            "names",
            vec![
                Event::Entity(entity("st_1_e1", "Alpha Holdings")),
                Event::Entity(entity("st_2_e1", "Alpha")),
                Event::Entity(entity("st_0_e1", "st_0_e1")),
                Event::Entity(entity("st_3_e1", "")),
                Event::Entity(nameless),
                Event::Entity(entity("st_5_e1", "st_8_e7")),
                Event::Entity(entity("plain", "The st_andard_e1x")),
                same_as("i1", "st_1_e1", "st_2_e1"),
                same_as("i2", "st_0_e1", "st_3_e1"),
                same_as("i3", "st_3_e1", "st_2_e1"),
            ],
        ),
    )
    .unwrap();
    let name = |s: &State, id: &str| s.display_entity_name(&EntityId(id.into())).to_owned();
    // The canonical entity has no name of its own, so the shortest merged one stands in for all.
    for id in ["st_0_e1", "st_1_e1", "st_2_e1", "st_3_e1"] {
        assert_eq!(name(&s, id), "Alpha");
    }
    assert_eq!(name(&s, "st_4_e1"), "Delta");
    assert_eq!(name(&s, "plain"), "The st_andard_e1x");
    // Nobody named these.
    assert_eq!(name(&s, "st_5_e1"), "st_5_e1");
    assert_eq!(name(&s, "absent"), "absent");
    // Withdrawing the merge separates the names again.
    let mut undone = same_as("i4", "st_1_e1", "st_2_e1");
    if let Event::Identity(i) = &mut undone {
        i.relation = IdentityRelation::Withdrawn;
    }
    state::apply(&mut s, &batch("undo", vec![undone])).unwrap();
    assert_eq!(name(&s, "st_1_e1"), "Alpha Holdings");
}
