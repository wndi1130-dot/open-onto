#![forbid(unsafe_code)]

use onto_core::{
    conservation::{self, *},
    crux, extract, horizon, lens,
    model::*,
    pack::{self, *},
    scale::{self, AuditCode},
    sim,
    state::{self, ApplyError},
    store::{Store, StoreError, sha256_hex},
    twins::{self, *},
    units::Interval,
    verify::Severity,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::PathBuf,
    time::Instant,
};

// ───────────────────────── Builders ─────────────────────────

fn source(id: &str, text: &str) -> Source {
    Source {
        id: SourceId(id.into()),
        origin: Origin::File,
        uri: format!("file:///{id}"),
        title: id.into(),
        published: None,
        retrieved_at: Ts(0),
        raw_sha256: sha256_hex(text.as_bytes()),
        text_sha256: sha256_hex(text.as_bytes()),
        extractor: "test".into(),
        supersedes: None,
    }
}

fn entity(id: &str) -> Event {
    Event::Entity(Entity {
        id: EntityId(id.into()),
        name: id.into(),
        kind: "org".into(),
        context: None,
        aliases: vec![],
        external_ids: BTreeMap::new(),
    })
}

fn statement(id: &str, text: &str) -> Statement {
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

fn date(d: &str) -> Option<PartialDate> {
    Some(PartialDate(d.into()))
}
fn flow(d: &str) -> QuantityKind {
    let (a, b) = d.split_once("..").unwrap_or((d, d));
    QuantityKind::Flow {
        from: date(a),
        to: date(b),
    }
}
fn stock(d: &str) -> QuantityKind {
    QuantityKind::Stock { at: date(d) }
}
fn ratio(per: &str, d: &str) -> QuantityKind {
    QuantityKind::Intensive {
        per: per.into(),
        at: date(d),
        weight: None,
    }
}

/// A measurement on its own statement, parsed from its literal exactly as extraction does.
fn measure(id: &str, who: &str, metric: &str, kind: QuantityKind, raw: &str) -> Measurement {
    let Ok(CellValue::Measure { lo, hi, unit }) = onto_core::units::parse_measure(raw) else {
        panic!("test literal {raw} must parse");
    };
    Measurement {
        id: MeasurementId(format!("m_{id}")),
        statement: StatementId(id.into()),
        entity: EntityId(who.into()),
        metric: metric.into(),
        kind,
        raw: raw.into(),
        lo,
        hi,
        unit: unit.unwrap_or_else(|| "1".into()),
        basis: None,
        net_of: BTreeSet::new(),
        surrogate_of: None,
        per_denominator: None,
        cue: None,
        lineage: None,
        period_grounded: true,
        period_note: None,
    }
}

fn apply(s: &mut State, events: Vec<Event>) {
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

fn vault(ms: Vec<Measurement>) -> State {
    let mut s = State::default();
    let mut ev = Vec::new();
    for m in ms {
        ev.push(entity(m.entity.as_str()));
        ev.push(Event::Statement(statement(
            m.statement.as_str(),
            &format!("{} {} was {}", m.entity, m.metric, m.raw),
        )));
        ev.push(Event::Measurement(m));
    }
    apply(&mut s, ev);
    s
}

fn part_of(s: &mut State, part: &str, whole: &str) {
    let id = format!("s_{part}_{whole}");
    apply(
        s,
        vec![
            entity(part),
            entity(whole),
            Event::Statement(statement(&id, &format!("{part} is part of {whole}"))),
            Event::Link(Link {
                id: LinkId(format!("l_{id}")),
                src: EntityId(part.into()),
                dst: EntityId(whole.into()),
                family: LinkFamily::PartOf,
                label: "part of".into(),
                statement: StatementId(id),
            }),
        ],
    );
}

fn iv(lo: f64, hi: f64) -> Interval {
    Interval::new(lo, hi).unwrap()
}

/// Small deterministic generator, so a failure reproduces.
struct Lcg(u64);
impl Lcg {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) as usize) % n
    }
}

fn tmp(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("onto-v30-{tag}-{}-{nanos}", std::process::id()))
}

// ───────────────────────── Part A: extraction ─────────────────────────

fn parse(text: &str, reply: &str) -> (Vec<Event>, Vec<BadLine>) {
    let spans = onto_core::text::sentences(text);
    extract::parse_lines(reply, &spans, &source("d", text), text, "p")
}
fn only_measure(text: &str, m_line: &str) -> Measurement {
    let (ev, bad) = parse(text, &format!("C|1|asserted|unknown|claim\n{m_line}"));
    assert!(bad.is_empty(), "{bad:?}");
    ev.into_iter()
        .find_map(|e| match e {
            Event::Measurement(m) => Some(m),
            _ => None,
        })
        .expect("one measurement")
}

#[test]
fn numbers_at_the_end_of_a_clause_or_sentence_are_quoted() {
    only_measure("Margin was 25%.", "M|Corp|margin|intensive|unknown|25%");
    only_measure("Groups showed 12%, 15%.", "M|A|rate|intensive|unknown|12%");
    for (text, invented) in [
        ("Rate was 1.5%.", "5%"),
        ("Rate was 15%.", "5%"),
        ("Load was 1,200 MW.", "200 MW"),
        ("Load was 5.25 MW.", "5"),
    ] {
        let (_, bad) = parse(
            text,
            &format!("C|1|asserted|unknown|c\nM|A|r|intensive|unknown|{invented}"),
        );
        assert_eq!(bad.len(), 1, "{invented} is not quoted in {text:?}");
    }
}

#[test]
fn nine_field_measure_keeps_per_net_of_and_cue_apart() {
    let m = only_measure(
        "Operating margin was 25% of total sales net of rebates in 2024.",
        "M|Corp|operating margin|intensive|2024|25%|GAAP|total sales|rebates; returns|25% of total sales",
    );
    assert_eq!(m.per_denominator.as_deref(), Some("total sales"));
    assert_eq!(m.denominator(), Some("total sales"));
    assert_eq!(m.basis.as_deref(), Some("GAAP"));
    assert_eq!(
        m.net_of,
        BTreeSet::from(["rebates".into(), "returns".into()])
    );
    assert_eq!(m.cue.as_deref(), Some("25% of total sales"));
    assert!(m.period_grounded);

    let bare = only_measure(
        "Output was $5M in 2024.",
        "M|Corp|output|flow|2024|$5M|unknown|none|none|in 2024",
    );
    assert_eq!((bare.denominator(), bare.basis.as_deref()), (None, None));
    assert!(bare.net_of.is_empty());
}

#[test]
fn legacy_measure_lines_keep_their_v2_meaning() {
    let text = "Margin was 25% of sales and output was $5M net of tax in 2024.";
    let i = only_measure(text, "M|Corp|margin|intensive|2024|25%|GAAP|sales");
    assert_eq!(i.kind, ratio("sales", "2024"));
    assert_eq!(
        (i.per_denominator.clone(), i.cue.clone(), i.denominator()),
        (None, None, Some("sales"))
    );
    let f = only_measure(text, "M|Corp|output|flow|2024|$5M|GAAP|tax");
    assert_eq!(f.net_of, BTreeSet::from(["tax".into()]));
    let five = only_measure(text, "M|Corp|margin|intensive|2024|25%");
    assert_eq!(five.denominator(), None);
    // A record without v3 content serializes exactly as before.
    let json = serde_json::to_string(&five).unwrap();
    for key in ["per_denominator", "cue", "lineage", "period_grounded"] {
        assert!(!json.contains(key), "{key} leaked into {json}");
    }
    assert!(
        serde_json::from_str::<Measurement>(&json)
            .unwrap()
            .period_grounded
    );
}

#[test]
fn period_is_grounded_only_by_its_own_date_token() {
    let grounded = |text: &str, period: &str, raw: &str| {
        only_measure(text, &format!("M|Corp|output|flow|{period}|{raw}")).period_grounded
    };
    assert!(grounded("Output was $5M in 2024.", "2024", "$5M"));
    assert!(!grounded("Output was $5M in 2024.", "2025", "$5M"));
    assert!(!grounded("Output was $5M.", "2024", "$5M"));
    assert!(grounded("Output was $5M in March 2024.", "2024-03", "$5M"));
    assert!(!grounded("Output was $5M in 2024.", "2024-03", "$5M"));
    assert!(grounded("2024년 3월 생산은 $5M였다.", "2024-03", "$5M"));
    // The year is in the quote but belongs to the neighbouring number.
    let two = "Output was $5M in 2023, and $7M in 2024.";
    assert!(grounded(two, "2024", "$7M"));
    assert!(!grounded(two, "2023", "$7M"));
    // A year stated once for the whole sentence still counts.
    assert!(grounded("In 2024, output was $5M.", "2024", "$5M"));
    // No period claimed, nothing to doubt.
    assert!(grounded("Output was $5M.", "unknown", "$5M"));
}

// ───────────────────────── Part A: conflict key ─────────────────────────

#[test]
fn definitions_that_differ_are_not_numeric_conflicts() {
    let gross = measure("s1", "Corp", "profit", flow("2024"), "$50M");
    let mut net = measure("s2", "Corp", "profit", flow("2024"), "$30M");
    assert_eq!(
        horizon::numeric_conflicts(&vault(vec![gross.clone(), net.clone()]), None).len(),
        1
    );
    net.net_of.insert("Depreciation".into());
    assert!(horizon::numeric_conflicts(&vault(vec![gross, net]), None).is_empty());

    let per = |id: &str, per: &str, raw: &str| {
        let mut m = measure(id, "Corp", "cost", ratio("unit", "2024"), raw);
        m.per_denominator = Some(per.into());
        m
    };
    let differ = vault(vec![per("a", "Sales", "20%"), per("b", "assets", "5%")]);
    assert!(horizon::numeric_conflicts(&differ, None).is_empty());
    let same = vault(vec![per("a", "Sales", "20%"), per("b", "sales", "5%")]);
    assert_eq!(horizon::numeric_conflicts(&same, None).len(), 1);
}

#[test]
fn a_sentence_and_its_typed_record_report_one_conflict_once() {
    let mut s = vault(vec![
        measure("s1", "Corp", "profit", flow("2024"), "$50M"),
        measure("s2", "Corp", "profit", flow("2024"), "$30M"),
    ]);
    for id in ["s1", "s2"] {
        let mut st = s.statements[&StatementId(id.into())].clone();
        st.qualifiers.insert("metric".into(), "profit".into());
        st.valid_from = date("2024");
        apply(
            &mut s,
            vec![
                Event::Statement(st),
                Event::Mention {
                    statement: StatementId(id.into()),
                    entity: EntityId("Corp".into()),
                },
            ],
        );
    }
    assert_eq!(horizon::numeric_conflicts(&s, None).len(), 1);
}

// ───────────────────────── Part A: wired kernels ─────────────────────────

fn stock_flow_vault(close: &str) -> State {
    vault(vec![
        measure("o", "Depot", "inventory", stock("2023"), "100 MWh"),
        measure("i", "Depot", "inventory inflow", flow("2024"), "50 MWh"),
        measure("x", "Depot", "inventory outflow", flow("2024"), "30 MWh"),
        measure("c", "Depot", "inventory", stock("2024"), close),
    ])
}

fn lens_status(s: &State) -> Option<Severity> {
    let mut s = s.clone();
    let q = InquiryId("q".into());
    let ids: Vec<StatementId> = s.statements.keys().cloned().collect();
    let mut ev = vec![Event::InquiryOpen(InquiryOpen {
        id: q.clone(),
        title: "T".into(),
        question: "Q".into(),
        lens: "finance".into(),
    })];
    ev.extend(ids.into_iter().map(|statement| Event::Attach {
        inquiry: q.clone(),
        statement,
        attached: true,
    }));
    apply(&mut s, ev);
    let mut l = Lens::load_from_dir(None, "finance").unwrap();
    l.check.retain(|c| c.code == "stock_flow_consistent");
    assert_eq!(l.check.len(), 1);
    let issue = lens::warnings(&s, &q, &l).into_iter().next();
    if let Some(i) = &issue
        && i.severity == Severity::Info
    {
        assert!(i.message.contains("NOT CHECKED"), "{}", i.message);
    }
    issue.map(|i| i.severity)
}

#[test]
fn stock_flow_check_passes_only_after_a_bridge_ran() {
    // Measurements exist, but nothing that could be bridged.
    let idle = vault(vec![measure("a", "Corp", "output", flow("2024"), "$5M")]);
    assert!(!scale::audit_vault_covered(&idle, None).1.any());
    assert_eq!(lens_status(&idle), Some(Severity::Info), "NOT CHECKED");

    let good = stock_flow_vault("120 MWh");
    let (findings, coverage) = scale::audit_vault_covered(&good, None);
    assert_eq!((findings.len(), coverage.stock_flow_bridges), (0, 1));
    assert_eq!(lens_status(&good), None, "a check that ran and held passes");

    let bad = stock_flow_vault("150 MWh");
    assert!(
        scale::audit_vault(&bad, None)
            .iter()
            .any(|f| f.code == AuditCode::StockFlowResidual)
    );
    assert_eq!(lens_status(&bad), Some(Severity::Warning));
}

#[test]
fn balance_nobody_stated_is_carried_through_consecutive_windows() {
    let chain = |close: &str| {
        vault(vec![
            measure("o", "Depot", "inventory", stock("2022"), "100 MWh"),
            measure("a", "Depot", "inventory net change", flow("2023"), "20 MWh"),
            measure("b", "Depot", "inventory net change", flow("2024"), "10 MWh"),
            measure("c", "Depot", "inventory", stock("2024"), close),
        ])
    };
    let (ok, coverage) = scale::audit_vault_covered(&chain("130 MWh"), None);
    assert_eq!(
        (
            ok.len(),
            coverage.stock_flow_bridges,
            coverage.chained_bridges
        ),
        (0, 0, 1)
    );
    let (bad, _) = scale::audit_vault_covered(&chain("180 MWh"), None);
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert_eq!(bad[0].statements.len(), 4);
}

/// Two groups whose rates both fall while the mix moves towards the high-rate group.
fn mix_vault(with_counts: bool) -> State {
    let mut ms = Vec::new();
    for (who, r0, r1, n0, n1) in [
        ("North", "80%", "70%", "200 cases", "500 cases"),
        ("South", "30%", "20%", "800 cases", "500 cases"),
    ] {
        for (y, r, n) in [("2023", r0, n0), ("2024", r1, n1)] {
            let mut m = measure(&format!("{who}{y}"), who, "yield", ratio("unit", y), r);
            m.per_denominator = Some("cases".into());
            ms.push(m);
            if with_counts {
                ms.push(measure(&format!("{who}{y}n"), who, "cases", stock(y), n));
            }
        }
    }
    for (y, r) in [("2023", "40%"), ("2024", "45%")] {
        let mut m = measure(&format!("all{y}"), "Region", "yield", ratio("unit", y), r);
        m.per_denominator = Some("cases".into());
        ms.push(m);
    }
    let mut s = vault(ms);
    part_of(&mut s, "North", "Region");
    part_of(&mut s, "South", "Region");
    s
}

#[test]
fn mix_reversal_needs_weights_and_never_fires_without_them() {
    let (findings, coverage) = scale::audit_vault_covered(&mix_vault(true), None);
    assert_eq!(coverage.mix_decompositions, 1);
    assert_eq!(
        findings
            .iter()
            .filter(|f| f.code == AuditCode::MixReversal)
            .count(),
        1
    );
    let (findings, coverage) = scale::audit_vault_covered(&mix_vault(false), None);
    assert_eq!(coverage.mix_decompositions, 0);
    assert!(findings.iter().all(|f| f.code != AuditCode::MixReversal));
}

// ───────────────────────── Part A: crux DP ─────────────────────────

fn causal_vault(nodes: usize, links: &[(usize, usize, Option<bool>)]) -> State {
    let mut s = State::default();
    let mut ev: Vec<Event> = (0..nodes).map(|i| entity(&format!("n{i:03}"))).collect();
    for (k, (a, b, sign)) in links.iter().enumerate() {
        let id = format!("s{k:05}");
        ev.push(Event::Statement(statement(&id, &id)));
        ev.push(Event::Link(Link {
            id: LinkId(format!("l{k:05}")),
            src: EntityId(format!("n{a:03}")),
            dst: EntityId(format!("n{b:03}")),
            family: LinkFamily::Causes,
            label: "c".into(),
            statement: StatementId(id),
        }));
        if let Some(up) = sign {
            ev.push(Event::LinkAttr(LinkAttr {
                link: LinkId(format!("l{k:05}")),
                polarity: Some(if *up {
                    Polarity::Promotes
                } else {
                    Polarity::Inhibits
                }),
                note: None,
            }));
        }
    }
    apply(&mut s, ev);
    s
}

/// Reference: enumerate every simple path of at most four links.
fn brute_pairs(nodes: usize, links: &[(usize, usize, Option<bool>)]) -> BTreeSet<(usize, usize)> {
    fn walk(
        links: &[(usize, usize, Option<bool>)],
        path: &mut Vec<usize>,
        up: bool,
        seen: &mut BTreeMap<usize, [bool; 2]>,
    ) {
        if path.len() > 4 {
            return;
        }
        let at = *path.last().unwrap();
        for (a, b, sign) in links {
            if let Some(sign) = sign
                && *a == at
                && !path.contains(b)
            {
                let now = up == *sign;
                seen.entry(*b).or_default()[usize::from(now)] = true;
                path.push(*b);
                walk(links, path, now, seen);
                path.pop();
            }
        }
    }
    let mut out = BTreeSet::new();
    for origin in 0..nodes {
        let mut seen = BTreeMap::new();
        walk(links, &mut vec![origin], true, &mut seen);
        out.extend(
            seen.into_iter()
                .filter(|(_, both)| both[0] && both[1])
                .map(|(t, _)| (origin, t)),
        );
    }
    out
}

#[test]
fn sign_dp_equals_simple_path_enumeration_on_random_graphs() {
    let mut rng = Lcg(7);
    let mut opposed_total = 0;
    for round in 0..400 {
        let nodes = 3 + rng.below(6);
        let links: Vec<_> = (0..rng.below(3 * nodes) + 1)
            .map(|_| {
                let sign = match rng.below(7) {
                    0 => None,
                    k => Some(k > 2),
                };
                (rng.below(nodes), rng.below(nodes), sign)
            })
            .collect();
        let s = causal_vault(nodes, &links);
        let pairs = sim::opposed(&s, None);
        let index = |id: &EntityId| id.as_str()[1..].parse::<usize>().unwrap();
        let got: BTreeSet<_> = pairs
            .iter()
            .map(|p| (index(&p.origin), index(&p.target)))
            .collect();
        assert_eq!(got.len(), pairs.len(), "each pair once");
        assert_eq!(got, brute_pairs(nodes, &links), "round {round}: {links:?}");
        opposed_total += got.len();

        // Each witness is a real simple path of its sign.
        for p in &pairs {
            for (path, want) in [(&p.positive_path, true), (&p.negative_path, false)] {
                let (mut at, mut up) = (index(&p.origin), true);
                let mut visited = BTreeSet::from([at]);
                for st in path {
                    let (a, b, sign) = links[st.as_str()[1..].parse::<usize>().unwrap()];
                    assert_eq!(a, at);
                    assert!(visited.insert(b), "vertex repeated");
                    (at, up) = (b, up == sign.unwrap());
                }
                assert_eq!((at, up), (index(&p.target), want));
                assert!((1..=4).contains(&path.len()));
            }
        }
        // And v2.0's own propagation agrees (it does not truncate at this size).
        let old: BTreeSet<_> = (0..nodes)
            .flat_map(|o| {
                sim::propagate(&s, &format!("n{o:03}"), "up")
                    .unwrap()
                    .into_iter()
                    .filter(|p| p.crux)
                    .map(move |p| (o, p.entity.as_str()[1..].parse::<usize>().unwrap()))
                    .collect::<Vec<_>>()
            })
            .collect();
        assert_eq!(got, old);
    }
    assert!(opposed_total > 500, "the sample must contain real cruxes");
}

#[test]
fn balancing_loops_do_not_create_cruxes() {
    // A walk around the loop returns with the other sign; a simple path cannot.
    let two = [(0, 1, Some(true)), (1, 0, Some(false))];
    assert!(sim::opposed(&causal_vault(2, &two), None).is_empty());
    let tail = [
        (0, 1, Some(true)),
        (1, 2, Some(true)),
        (2, 1, Some(false)),
        (2, 3, Some(true)),
    ];
    assert!(sim::opposed(&causal_vault(4, &tail), None).is_empty());
}

#[test]
fn dense_cycle_crux_scan_is_fast() {
    let mut rng = Lcg(11);
    let nodes = 150;
    let mut links: Vec<_> = (0..nodes)
        .map(|i| (i, (i + 1) % nodes, Some(i % 3 != 0)))
        .collect();
    while links.len() < 2_400 {
        let (a, b) = (rng.below(nodes), rng.below(nodes));
        if a != b {
            links.push((a, b, Some(rng.below(3) > 0)));
        }
    }
    let s = causal_vault(nodes, &links);
    // The fastest of five scans: other tests share the machine, and only the scan is judged.
    let mut took = std::time::Duration::MAX;
    for _ in 0..5 {
        let start = Instant::now();
        let cards = crux::cards(&s, None).len();
        took = took.min(start.elapsed());
        assert!(cards > 10_000, "dense graph has {cards} cards");
    }
    println!("dense crux scan: {took:?}");
    let limit = if cfg!(debug_assertions) { 500 } else { 200 };
    assert!(took.as_millis() < limit, "took {took:?}, limit {limit} ms");
}

// ───────────────────────── O1: census ─────────────────────────

#[test]
fn census_splits_clauses_but_not_numbers() {
    let text = "Load was 1,234.5 MW, losses were 3% and price $12/MWh; demand grew 4%.\nNext 7%.";
    let a = census("d", text);
    let view: Vec<_> = a
        .iter()
        .map(|x| (x.raw.as_str(), x.nums_in_clause, x.nums_in_sent))
        .collect();
    assert_eq!(
        view,
        [
            ("1,234.5 MW", 1, 4),
            ("3%", 2, 4),
            ("$12/MWh", 2, 4),
            ("4%", 1, 4),
            ("7%", 1, 1)
        ]
    );
    for x in &a {
        assert_eq!(&text[x.start..x.end], x.raw);
        assert!(x.clause.0 <= x.start && x.end <= x.clause.1);
    }
    assert_eq!(
        a.iter().map(|x| x.clause_id).collect::<BTreeSet<_>>().len(),
        4
    );
}

// ───────────────────────── O2: fusion ─────────────────────────

fn witness(anchor: usize, field: &str, value: &str, cue: &str, who: &str) -> Witness {
    Witness {
        anchor,
        field: field.into(),
        value: value.into(),
        cue: cue.into(),
        lineage: who.into(),
    }
}

const FUSION_TEXT: &str = "Cost was 25% of sales, while tax was 9% and duty 3% of assets. \
                           Rent is elsewhere described as net of rebates.";

#[test]
fn grades_follow_the_clause_of_the_number() {
    let a = census("d", FUSION_TEXT);
    assert_eq!(a.len(), 3);
    assert_eq!(grade(&a[0], "of Sales"), WitnessGrade::Discriminating);
    assert_eq!(grade(&a[1], "assets"), WitnessGrade::Local);
    assert_eq!(grade(&a[0], "net of rebates"), WitnessGrade::Remote);
    assert_eq!(grade(&a[0], "headcount"), WitnessGrade::Absent);
    // Cues must be whole words, and a number cannot vouch for itself.
    assert_eq!(grade(&a[0], "sale"), WitnessGrade::Absent);
    assert_eq!(grade(&a[0], "25%"), WitnessGrade::Absent);
}

#[test]
fn equal_strength_disagreement_is_contested_whatever_the_count() {
    let a = census("d", FUSION_TEXT);
    let many: Vec<Witness> = ["a", "b", "c", "d"]
        .iter()
        .map(|w| witness(0, "per", "sales", "of sales", w))
        .chain([witness(0, "per", "cost", "Cost was", "e")])
        .collect();
    let r = grade_and_fuse(&a, &many).unwrap();
    assert_eq!(r.attribution(0, "per"), Attribution::Contested, "4 to 1");

    // One well-tied witness outranks four with a cue from another sentence.
    let mut lone = vec![witness(0, "per", "sales", "of sales", "e")];
    lone.extend(["a", "b", "c", "d"].map(|w| witness(0, "per", "rebates", "net of rebates", w)));
    let r = grade_and_fuse(&a, &lone).unwrap();
    let cell = r.cell(0, "per").unwrap();
    assert_eq!(cell.attribution, Attribution::Held);
    assert_eq!(cell.weaker_dissent, BTreeSet::from(["rebates".into()]));

    let r = grade_and_fuse(&a, &lone[1..]).unwrap();
    assert_eq!(r.attribution(0, "per"), Attribution::Quarantined);
    assert_eq!(r.attribution(1, "per"), Attribution::Silent);
    let shared = grade_and_fuse(&a, &[witness(1, "per", "assets", "assets", "a")]).unwrap();
    assert!(shared.cell(1, "per").unwrap().provisional);
}

#[test]
fn text_account_balances_and_bad_witnesses_are_refused() {
    let a = census("d", FUSION_TEXT);
    let r = grade_and_fuse(&a, &[witness(0, "per", "sales", "of sales", "a")]).unwrap();
    assert_eq!(
        r.balance,
        BalanceAccount {
            total: 3,
            accounted: 1,
            residual: 2
        }
    );
    assert!(grade_and_fuse(&a, &[witness(9, "per", "x", "x", "a")]).is_err());
    assert!(BalanceAccount::new("t", 3, 1, 1).is_err());
    assert!(BalanceAccount::new("t", 0, usize::MAX, 1).is_err());
}

#[test]
fn fusion_is_byte_identical_over_all_120_arrival_orders() {
    let a = census("d", FUSION_TEXT);
    let observers: [Vec<Witness>; 5] = [
        vec![
            witness(0, "per", "sales", "of sales", "glm"),
            witness(1, "metric", "tax", "tax was", "glm"),
        ],
        vec![witness(0, "per", "Sales", "sales", "qwen")],
        vec![witness(0, "per", "cost", "Cost was", "gpt")],
        vec![], // a silent observer
        vec![
            witness(0, "net_of", "rebates", "net of rebates", "deepseek"),
            witness(2, "per", "assets", "of assets", "deepseek"),
        ],
    ];
    fn orders(n: usize) -> Vec<Vec<usize>> {
        if n == 0 {
            return vec![vec![]];
        }
        orders(n - 1)
            .into_iter()
            .flat_map(|p| {
                (0..n).map(move |i| {
                    let mut q = p.clone();
                    q.insert(i, n - 1);
                    q
                })
            })
            .collect()
    }
    let all = orders(5);
    assert_eq!(all.iter().collect::<BTreeSet<_>>().len(), 120);
    let outputs: BTreeSet<String> = all
        .iter()
        .map(|order| {
            let mut w: Vec<Witness> = order.iter().flat_map(|i| observers[*i].clone()).collect();
            w.extend(observers[order[0]].clone()); // repeats change nothing either
            serde_json::to_string(&grade_and_fuse(&a, &w).unwrap()).unwrap()
        })
        .collect();
    assert_eq!(outputs.len(), 1);
}

// ───────────────────────── O3 and O4 ─────────────────────────

#[test]
fn decoys_estimate_the_false_pass_rate_without_labels() {
    // Every number has its own cue, so a cue moved to another number must fail.
    let text = "North sold 5%, south lost 7%, east held 9%, west gained 11%.";
    let a = census("d", text);
    let w: Vec<Witness> = ["North", "south", "east", "west"]
        .iter()
        .enumerate()
        .map(|(i, c)| witness(i, "metric", c, c, "a"))
        .collect();
    let d = &decoy_calibrate(&a, &w)[0];
    assert_eq!((d.proposed, d.accepted), (4, 4));
    assert_eq!((d.tried_doc, d.passed_doc), (4, 0));
    assert_eq!((d.tried_sent, d.passed_sent), (4, 0));
    assert_eq!(d.alpha_doc, Some(0.25));
    assert_eq!(d.estimated_false_share, Some(0.25));

    // One clause shared by all numbers: any cue fits any of them.
    let crowded = census("d", "North sold 5% and south 7% and east 9% and west 11%.");
    let d = &decoy_calibrate(&crowded, &w)[0];
    assert_eq!((d.passed_doc, d.passed_sent), (4, 4));
    assert_eq!(d.estimated_false_share, Some(1.0));

    // Nothing to compare with: no rate, not a rate of zero.
    let lone = census("d", "North sold 5%.");
    let d = &decoy_calibrate(&lone, &w[..1])[0];
    assert_eq!((d.alpha_doc, d.alpha_sent), (None, None));
    assert_eq!(d.estimated_false_share, None);
}

#[test]
fn residue_learns_from_filled_numbers_and_refuses_unfilled_fields() {
    let mut anchors = Vec::new();
    for i in 0..12 {
        anchors.extend(census(
            &format!("doc{i:02}"),
            "Profit was 25% net of rebates. Volume was 40%.",
        ));
    }
    // Every document but the last has `net_of` recorded on its first number.
    let w: Vec<Witness> = (0..11)
        .map(|i| witness(2 * i, "net_of", "rebates", "net of rebates", "a"))
        .collect();
    let r = residue(&anchors, &grade_and_fuse(&anchors, &w).unwrap());
    assert!(r.rules_learned > 0);
    let hits: Vec<_> = r.omissions.iter().map(|o| (o.anchor, &*o.field)).collect();
    assert_eq!(
        hits,
        [(22, "net_of")],
        "only the skipped twin of the others"
    );
    assert!(r.omissions[0].docs >= 3);
    assert_eq!(
        r.not_observable_fields,
        ["basis", "metric", "per", "period"]
    );

    let empty = residue(&anchors, &grade_and_fuse(&anchors, &[]).unwrap());
    assert_eq!(empty.rules_learned, 0);
    assert_eq!(empty.not_observable_fields, conservation::WITNESS_FIELDS);
    assert!(empty.fields.iter().all(|f| f.status == "NOT OBSERVABLE"));

    // Two documents are not enough for a rule, and that is reported as unchecked.
    let two = residue(
        &anchors[..4],
        &grade_and_fuse(&anchors[..4], &w[..1]).unwrap(),
    );
    let net = two.fields.iter().find(|f| f.field == "net_of").unwrap();
    assert_eq!((net.rules, net.status), (0, "NOT CHECKED"));
}

// ───────────────────────── T2: gauge graph ─────────────────────────

fn margin_vault(per: Option<&str>) -> State {
    let mut m = measure("r", "Corp", "income", ratio("unit", "2024"), "25%");
    m.per_denominator = per.map(str::to_owned);
    vault(vec![
        measure("n", "Corp", "income", flow("2024"), "$30M"),
        measure("d", "Corp", "sales", flow("2024"), "$100M"),
        m,
    ])
}

#[test]
fn gauge_thirty_over_hundred_contradicts_twenty_five_percent() {
    let g = audit_gauge_graph(&margin_vault(Some("sales")), None);
    assert_eq!(
        (g.betti1_abs_only, g.betti1_full, g.delta_betti1),
        (0, 1, 1)
    );
    assert_eq!(g.status, Coverage::Checked);
    assert_eq!(g.conflicts.len(), 1);
    let c = &g.conflicts[0];
    assert_eq!(c.statements.len(), 3, "the cycle names all three records");
    assert!((c.implied.lo - 29.5 / 100.5).abs() < 1e-9, "{c:?}");
    assert!((c.implied.hi - 30.5 / 99.5).abs() < 1e-9);
    assert!((c.stated.lo - 0.245).abs() < 1e-9 && (c.stated.hi - 0.255).abs() < 1e-9);

    // Without the denominator there is no cycle, so nothing may be claimed.
    let silent = audit_gauge_graph(&margin_vault(None), None);
    assert_eq!((silent.betti1_full, silent.conflicts.len()), (0, 0));
    assert_eq!(silent.status, Coverage::NotChecked);
}

#[test]
fn gauge_accepts_consistent_ratios_and_checks_growth() {
    let mut ok = measure("r", "Corp", "income", ratio("unit", "2024"), "30%");
    ok.per_denominator = Some("sales".into());
    let mut base = vec![
        measure("n", "Corp", "income", flow("2024"), "$30M"),
        measure("d", "Corp", "sales", flow("2024"), "$100M"),
        ok,
    ];
    let g = audit_gauge_graph(&vault(base.clone()), None);
    assert_eq!((g.status, g.conflicts.len()), (Coverage::Checked, 0));

    // "Up 10% on 2023" with 80 in 2023 and 100 in 2024.
    let mut growth = measure("g", "Corp", "sales", ratio("unit", "2024"), "10%");
    growth.per_denominator = Some("2023".into());
    base.push(growth);
    base.push(measure("p", "Corp", "sales", flow("2023"), "$80M"));
    let g = audit_gauge_graph(&vault(base), None);
    assert_eq!(
        (g.growth_edges, g.betti1_full, g.conflicts.len()),
        (1, 2, 1)
    );
    assert_eq!(g.conflicts[0].statements.len(), 3);
}

#[test]
fn gauge_leaves_out_what_it_cannot_compare() {
    let mut loss = measure("l", "Corp", "income", flow("2024"), "-$5M");
    loss.lineage = None;
    let mut undated = measure("u", "Corp", "sales", flow("2024"), "$90M");
    undated.period_grounded = false;
    let g = audit_gauge_graph(&vault(vec![loss, undated]), None);
    assert_eq!((g.skipped_nonpositive, g.skipped_unbound_period), (1, 1));
    assert_eq!(g.edges, 0);
}

#[test]
fn gauge_solver_agrees_with_exhaustive_cycle_search() {
    /// Sum of upper bounds around every simple cycle; negative means contradictory.
    fn contradictory(n: usize, e: &[GaugeEdge]) -> bool {
        fn go(e: &[GaugeEdge], start: usize, at: usize, sum: f64, used: &mut Vec<usize>) -> bool {
            e.iter().any(|x| {
                [(x.from, x.to, x.hi), (x.to, x.from, -x.lo)]
                    .iter()
                    .any(|(u, v, w)| {
                        if *u != at || used.contains(v) && *v != start {
                            return false;
                        }
                        if *v == start {
                            return sum + w < -1e-7;
                        }
                        used.push(*v);
                        let hit = go(e, start, *v, sum + w, used);
                        used.pop();
                        hit
                    })
            })
        }
        (0..n).any(|s| go(e, s, s, 0.0, &mut vec![s]))
    }
    let mut rng = Lcg(3);
    let (mut yes, mut no) = (0, 0);
    for _ in 0..300 {
        let n = 2 + rng.below(4);
        let edges: Vec<GaugeEdge> = (0..rng.below(6) + 1)
            .filter_map(|k| {
                let (from, to) = (rng.below(n), rng.below(n));
                let mid = rng.below(40) as f64 / 10.0 - 2.0;
                let half = rng.below(12) as f64 / 10.0;
                (from != to).then_some(GaugeEdge {
                    from,
                    to,
                    lo: mid - half,
                    hi: mid + half,
                    statement: k,
                })
            })
            .collect();
        let got = gauge_conflict(n, &edges).unwrap();
        assert_eq!(got.is_some(), contradictory(n, &edges), "{edges:?}");
        if let Some(cycle) = got {
            yes += 1;
            // Inclusion-minimal: the cycle alone fails, and without any one record it holds.
            let part: Vec<GaugeEdge> = edges
                .iter()
                .filter(|e| cycle.contains(&e.statement))
                .copied()
                .collect();
            assert!(gauge_conflict(n, &part).unwrap().is_some());
            for skip in &cycle {
                let rest: Vec<_> = part
                    .iter()
                    .filter(|e| e.statement != *skip)
                    .copied()
                    .collect();
                assert!(gauge_conflict(n, &rest).unwrap().is_none());
            }
        } else {
            no += 1;
        }
    }
    assert!(yes > 30 && no > 30, "{yes} conflicts, {no} consistent");
    assert!(
        gauge_conflict(
            1,
            &[GaugeEdge {
                from: 0,
                to: 4,
                lo: 0.0,
                hi: 0.0,
                statement: 0
            }]
        )
        .is_err()
    );
}

// ───────────────────────── N1 to N3 ─────────────────────────

#[test]
fn complement_rate_matches_the_published_worked_example() {
    // 12.6% overall, 32.6% in a subgroup holding 15.7% of patients. The others: 67 of 757.
    let share = iv(0.157, 0.157);
    let c = complement_rate(iv(0.1255, 0.1265), share, iv(0.3255, 0.3265)).unwrap();
    let published = 67.0 / 757.0;
    assert!(c.lo <= published && published <= c.hi, "{c:?}");
    assert!((c.lo - 0.0881).abs() < 5e-5 && (c.hi - 0.0894).abs() < 5e-5);
    // Rounding the share as well only widens it.
    let wide = complement_rate(iv(0.1255, 0.1265), iv(0.1565, 0.1575), iv(0.3255, 0.3265)).unwrap();
    assert!(wide.lo <= c.lo && c.hi <= wide.hi);

    let impossible = complement_rate(iv(0.10, 0.11), iv(0.5, 0.5), iv(0.60, 0.61)).unwrap();
    assert!(impossible.hi < 0.0 && impossible_proportion(impossible));
    assert!(!impossible_proportion(c));
    assert!(complement_rate(iv(0.1, 0.1), iv(0.5, 1.0), iv(0.1, 0.1)).is_err());
}

/// Whole and part rates with the counts that give the share.
fn trial_vault(whole: &str, part: &str) -> State {
    let mut ms = Vec::new();
    for (id, who, r, n) in [
        ("w", "Treated", whole, "898 patients"),
        ("p", "Carriers", part, "141 patients"),
    ] {
        let mut m = measure(id, who, "event rate", ratio("unit", "2022"), r);
        m.per_denominator = Some("patients".into());
        ms.push(m);
        ms.push(measure(
            &format!("{id}n"),
            who,
            "patients",
            stock("2022"),
            n,
        ));
    }
    let mut s = vault(ms);
    part_of(&mut s, "Carriers", "Treated");
    s
}

#[test]
fn a_missing_complement_is_committed_before_anyone_is_asked() {
    let h = necessary_holes(&trial_vault("12.6%", "32.6%"), None).unwrap();
    let hole = h
        .holes
        .iter()
        .find(|x| x.kind == HoleKind::Complement)
        .expect("complement hole");
    let published = 67.0 / 757.0;
    assert!(hole.feasible.lo < published && published < hole.feasible.hi);
    assert!(hole.feasible.hi - hole.feasible.lo < 0.003, "{hole:?}");
    assert_eq!(
        hole.judge(iv(0.0885, 0.0885)).unwrap(),
        ProbeOutcome::Closed
    );
    assert_eq!(hole.judge(iv(0.2, 0.2)).unwrap(), ProbeOutcome::Mismatch);
    let mut moved = hole.clone();
    moved.feasible.hi = 0.5;
    assert!(moved.judge(iv(0.2, 0.2)).is_err(), "the target cannot move");

    let h = necessary_holes(&trial_vault("2%", "32.6%"), None).unwrap();
    assert!(h.holes.iter().all(|x| x.kind != HoleKind::Complement));
    assert_eq!(h.findings[0].code, NecessityCode::PopulationMismatch);
}

#[test]
fn hull_violation_needs_two_parts_and_a_whole_outside_them() {
    let p = |x: f64| iv(x - 0.005, x + 0.005);
    assert!(outside_hull(p(0.22), &[p(0.12), p(0.15)]));
    assert!(!outside_hull(p(0.22), &[p(0.12), p(0.25)]));
    assert!(!outside_hull(p(0.22), &[p(0.12)]));

    let groups = |high: &str| {
        let mut s = vault(vec![
            measure("a", "Young", "rate", ratio("unit", "2024"), "12%"),
            measure("b", "Old", "rate", ratio("unit", "2024"), high),
            measure("w", "Everyone", "rate", ratio("unit", "2024"), "22%"),
        ]);
        part_of(&mut s, "Young", "Everyone");
        part_of(&mut s, "Old", "Everyone");
        necessary_holes(&s, None).unwrap()
    };
    let fired = groups("15%");
    assert_eq!(fired.findings.len(), 1);
    assert_eq!(fired.findings[0].code, NecessityCode::ConvexHullViolation);
    assert_eq!(fired.findings[0].statements.len(), 3);
    let quiet = groups("25%");
    assert_eq!((quiet.findings.len(), quiet.hull_checks), (0, 1));
}

#[test]
fn direction_reversal_is_reported_with_a_probe_for_the_mix() {
    let h = necessary_holes(&mix_vault(false), None).unwrap();
    let hit: Vec<_> = h
        .findings
        .iter()
        .filter(|f| f.code == NecessityCode::DirectionReversal)
        .collect();
    assert_eq!((h.direction_checks, hit.len()), (1, 1));
    assert!(hit[0].probe.contains("share"));
}

#[test]
fn holes_state_forced_values_and_the_account_balances() {
    let mut r = measure("r", "Corp", "income", ratio("unit", "2024"), "25%");
    r.per_denominator = Some("sales".into());
    let mut unbound = measure("x", "Corp", "yield", ratio("unit", "2024"), "4%");
    unbound.per_denominator = None;
    let s = vault(vec![
        measure("n", "Corp", "income", flow("2024"), "$30M"),
        r.clone(),
        unbound,
        measure("o", "Depot", "inventory", stock("2023"), "100 MWh"),
        measure("i", "Depot", "inventory inflow", flow("2024"), "50 MWh"),
        measure("c", "Depot", "inventory", stock("2024"), "120 MWh"),
    ]);
    let h = necessary_holes(&s, None).unwrap();
    assert_eq!(h.unbound_denominators, 1);
    assert_eq!(h.holes.len(), 2);
    let den = &h.holes[0];
    assert!(den.closes_cycle && den.kind == HoleKind::RatioLeg);
    assert_eq!(den.unit, "USD");
    assert!((den.feasible.lo / 1e6 - 115.686).abs() < 1e-3, "{den:?}");
    assert!((den.feasible.hi / 1e6 - 124.490).abs() < 1e-3);
    let out = &h.holes[1];
    assert_eq!(out.kind, HoleKind::BridgeLeg);
    assert!(out.missing.contains("outflow"));
    // 100 + 50 - 120 MWh in joules, within rounding.
    assert!(out.feasible.lo < 30.0 * 3.6e9 && 30.0 * 3.6e9 < out.feasible.hi);
    let b = h.balance;
    assert_eq!((b.total, b.accounted, b.residual), (3 + 4, 2 + 3, 2));

    // Both amounts missing: counted, but no value follows and nothing is alarmed.
    let h = necessary_holes(&vault(vec![r]), None).unwrap();
    assert_eq!((h.holes.len(), h.unidentified_legs), (0, 2));
    let empty = necessary_holes(&State::default(), None).unwrap();
    assert_eq!(empty.status, Coverage::NotChecked);
}

// ───────────────────────── Whole report ─────────────────────────

fn quoted_vault(model: &str) -> (State, BTreeMap<SourceId, String>) {
    let text = "In 2024, income was $30M. Sales were $100M in 2024. \
                Income was 25% of sales in 2024. Rent was $4M.";
    let reply = "C|1|asserted|unknown|Income was $30M in 2024.\n\
         M|Corp|income|flow|2024|$30M|unknown|none|none|income was\n\
         C|2|asserted|unknown|Sales were $100M in 2024.\n\
         M|Corp|sales|flow|2024|$100M|unknown|none|none|Sales were\n\
         C|3|asserted|unknown|Income was 25% of sales in 2024.\n\
         M|Corp|income|intensive|2024|25%|unknown|sales|none|of sales";
    let src = source("d", text);
    let spans = onto_core::text::sentences(text);
    let (mut events, bad) = extract::parse_lines(reply, &spans, &src, text, "p");
    assert!(bad.is_empty(), "{bad:?}");
    for e in &mut events {
        if let Event::Measurement(m) = e {
            m.lineage = Some(model_family(model));
        }
    }
    let texts = BTreeMap::from([(src.id.clone(), text.to_owned())]);
    let mut s = State::default();
    let mut all = vec![Event::Source(src)];
    all.extend(events);
    apply(&mut s, all);
    (s, texts)
}

#[test]
fn conserve_accounts_for_every_number_in_the_text() {
    let (s, texts) = quoted_vault("vendor/GLM-5.4");
    let r = conserve(&s, None, &texts).unwrap();
    assert_eq!(r.text.balance.total, 4);
    assert_eq!((r.text.balance.accounted, r.text.balance.residual), (3, 1));
    assert_eq!(r.text.untyped_anchors[0].raw, "$4M");
    assert_eq!((r.text.unanchored_measurements, r.text.contested), (0, 0));
    assert_eq!(r.gauge.conflicts.len(), 1, "30 / 100 is not 25%");
    // Three stated relations' legs: one ratio, all of them filled.
    assert_eq!((r.holes.balance.total, r.holes.balance.residual), (3, 0));

    // Without the text nothing was counted, and the report says so.
    let blind = conserve(&s, None, &BTreeMap::new()).unwrap();
    assert_eq!(blind.text.status, Coverage::NotChecked);
    assert_eq!(blind.text.documents_without_text, 1);
    assert_eq!(blind.text.unanchored_measurements, 3);
}

#[test]
fn unrelated_cue_cannot_license_a_field() {
    let text = "Revenue-like total was 12% on a GAAP view. Elsewhere it is adjusted.";
    let src = source("d", text);
    let mut m = measure("s", "Corp", "total", ratio("unit", "2024"), "12%");
    m.basis = Some("adjusted".into());
    m.cue = Some("total was".into());
    let mut st = statement("s", "x");
    st.evidence.push(Evidence {
        source: src.id.clone(),
        span: Span { start: 0, end: 42 },
        quote: text[..42].into(),
        stance: Stance::Supports,
    });
    let mut s = State::default();
    apply(
        &mut s,
        vec![
            Event::Source(src.clone()),
            entity("Corp"),
            Event::Statement(st),
            Event::Measurement(m),
        ],
    );
    let r = conserve(&s, None, &BTreeMap::from([(src.id, text.into())])).unwrap();
    assert_eq!(r.text.quarantined_cells.len(), 2, "{:?}", r.text);
    assert!(
        r.text
            .quarantined_cells
            .iter()
            .any(|c| c.cell.field == "basis" && c.cell.grade == WitnessGrade::Remote)
    );
}

// ───────────────────────── Twins ─────────────────────────

const PASSAGE: &str = "[1] Output was $815B in 2024, excluding one-time items.\n\
                       [2] Higher prices raises demand by 12%.\n\
                       [3] The site used 40 MW.\n";

#[test]
fn twins_change_exactly_one_token_and_repeat_exactly() {
    let twins = generate_twins("w1", PASSAGE, 50);
    assert_eq!(twins, generate_twins("w1", PASSAGE, 50));
    let ops: BTreeSet<TwinOp> = twins.iter().map(TwinWindow::op).collect();
    assert_eq!(ops, BTreeSet::from(TwinOp::ALL));
    for t in &twins {
        let (old, new) = t.edit();
        assert_eq!(
            t.prompt_text().len() + old.len(),
            PASSAGE.len() + new.len(),
            "{t:?}"
        );
        let same_head = PASSAGE
            .bytes()
            .zip(t.prompt_text().bytes())
            .take_while(|(a, b)| a == b)
            .count();
        assert!(t.prompt_text()[same_head..].len() + old.len() + 8 >= PASSAGE.len() - same_head);
        for label in ["[1] ", "[2] ", "[3] "] {
            assert!(t.prompt_text().contains(label));
        }
    }
    let scale = twins
        .iter()
        .find(|t| t.op() == TwinOp::Scale1000x && t.sentence() == 1)
        .unwrap();
    assert_eq!(scale.edit(), ("$815B", "$815M"));
    assert_eq!(
        scale.expected_delta(),
        &ExpectedDelta::Value { factor: 1e-3 }
    );
    assert_eq!(generate_twins("w1", PASSAGE, 4).len(), 4);
    assert!(generate_twins("w1", "", 4).is_empty());
}

#[test]
fn twin_scores_separate_reading_from_stability() {
    let m = |raw: &str, year: &str| {
        format!(
            "C|1|asserted|unknown|Output was {raw} in {year}, excluding one-time items.\n\
             M|Corp|output|flow|{year}|{raw}|unknown|none|one-time items|excluding one-time items\n\
             C|2|asserted|unknown|Higher prices raises demand by 12%.\n\
             L|prices|causes+|raises|demand\n"
        )
    };
    let original = m("$815B", "2024");
    let twins = generate_twins("w1", PASSAGE, 50);
    let pick = |op, sentence| {
        twins
            .iter()
            .find(|t| t.op() == op && t.sentence() == sentence)
            .unwrap()
    };
    let (scale, year) = (pick(TwinOp::Scale1000x, 1), pick(TwinOp::PeriodShift, 1));
    let (sign, caveat) = (pick(TwinOp::SignFlip, 2), pick(TwinOp::CaveatDrop, 1));
    let (load, placebo) = (pick(TwinOp::Scale1000x, 3), pick(TwinOp::Placebo, 1));
    let reader = [
        (scale, m("$815M", "2024")),
        (year, m("$815B", "2023")),
        (sign, original.replace("causes+", "causes-")),
        (
            caveat,
            original
                .replace(", excluding one-time items", "")
                .replace("one-time items|excluding one-time items", "none|none"),
        ),
        (load, original.clone()),
        (placebo, original.replace("C|2", "C|3")),
    ];
    let mut originals = Vec::new();
    let mut replies = Vec::new();
    for (model, stamps) in [("reader", false), ("parrot", true)] {
        originals.push(OriginalReply {
            window_id: "w1".into(),
            model: model.into(),
            reply: original.clone(),
        });
        for (twin, reply) in &reader {
            replies.push(TwinReply {
                twin,
                model: model.into(),
                reply: if stamps {
                    original.clone()
                } else {
                    reply.clone()
                },
            });
        }
    }
    let r = evaluate_twins(&originals, &replies);
    assert_eq!((r.pairs, r.unpaired), (12, 0));
    for (model, reflected) in [("reader", 1), ("parrot", 0)] {
        for op in [
            TwinOp::Scale1000x,
            TwinOp::PeriodShift,
            TwinOp::SignFlip,
            TwinOp::CaveatDrop,
        ] {
            let s = &r.sensitivity[model][&op];
            assert_eq!(
                (s.applicable, s.reflected),
                (1, reflected),
                "{model} {op:?}"
            );
            assert_eq!(s.applicable, s.reflected + s.rubber_stamped + s.lost);
        }
        // Sentence 3 was never recorded, so its twin is not counted against anyone.
        assert_eq!(r.sensitivity[model][&TwinOp::Scale1000x].not_recorded, 1);
    }
    // The model that ignores every change is also the most stable one.
    assert_eq!(r.stability["parrot"].mean_jaccard, Some(1.0));
    assert!(r.stability["reader"].mean_jaccard.unwrap() < 1.0);
    assert_eq!(r.rubber_stamp_passages.len(), 4);
    assert!(
        r.rubber_stamp_passages
            .iter()
            .all(|p| p.ignored_by == BTreeSet::from(["parrot".into()]) && p.tested == 2)
    );
    replies.reverse();
    assert_eq!(r, evaluate_twins(&originals, &replies));
}

#[test]
fn an_edited_twin_manifest_is_refused() {
    let m = TwinManifest::generate(
        vec![OriginalWindow {
            window_id: "w1".into(),
            text: PASSAGE.into(),
        }],
        6,
    );
    let json = serde_json::to_string(&m).unwrap();
    assert_eq!(TwinManifest::from_json(&json).unwrap(), m);
    assert!(TwinManifest::from_json(&json.replace("$815M", "$815K")).is_err());
    assert!(TwinManifest::from_json(&json.replace("twins.v1", "twins.v9")).is_err());
}

// ───────────────────────── O8 and O9 ─────────────────────────

fn bundle(rng: &mut Lcg, k: usize) -> WitnessBundle {
    let sides = (0..2 + rng.below(3))
        .map(|_| BundleSide {
            statement: StatementId(format!("s{}", rng.below(9))),
            quote: "q".repeat(1 + rng.below(200)),
            value: None,
        })
        .chain([0, 1].map(|i| BundleSide {
            statement: StatementId(format!("s{}", (k + i) % 9)),
            quote: "q".into(),
            value: None,
        }))
        .collect();
    WitnessBundle::new(format!("t{k}"), sides, None, "a".into(), "f".into()).unwrap()
}

#[test]
fn bundle_objective_is_submodular_and_monotone() {
    let mut rng = Lcg(5);
    let mut strict = 0;
    for _ in 0..500 {
        let pool: Vec<WitnessBundle> = (0..9).map(|k| bundle(&mut rng, k)).collect();
        let x = &pool[8];
        let b: Vec<&WitnessBundle> = pool[..8].iter().filter(|_| rng.below(2) == 0).collect();
        let a: Vec<&WitnessBundle> = b.iter().copied().filter(|_| rng.below(2) == 0).collect();
        let f = |set: &[&WitnessBundle]| pack::separated_pairs(set.iter().copied());
        let with = |set: &[&WitnessBundle]| {
            let mut s = set.to_vec();
            s.push(x);
            f(&s) - f(set)
        };
        assert!(with(&a) >= with(&b));
        assert!(f(&a) <= f(&b));
        strict += usize::from(with(&a) > with(&b));
    }
    assert!(strict > 0, "the sample must contain diminishing returns");
}

#[test]
fn compiler_stays_in_budget_and_its_bound_holds() {
    let mut rng = Lcg(9);
    for _ in 0..200 {
        let mut pool: Vec<WitnessBundle> = (0..8).map(|k| bundle(&mut rng, k)).collect();
        let budget = 60 + rng.below(300);
        let r = compile_bundles(&pool, budget);
        let best = (0u32..256)
            .filter_map(|mask| {
                let set: Vec<&WitnessBundle> = pool
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| mask >> i & 1 == 1)
                    .map(|(_, b)| b)
                    .collect();
                (set.iter().map(|b| b.tokens).sum::<usize>() <= budget)
                    .then(|| pack::separated_pairs(set))
            })
            .max()
            .unwrap();
        assert!(r.tokens_used <= budget);
        assert!(best as f64 <= r.upper_bound + 1e-9, "{best} {r:?}");
        assert!(r.covered_pairs as f64 >= 0.316 * best as f64);
        assert_eq!(r.chosen.len() + r.left_out.len(), pool.len());
        pool.reverse();
        assert_eq!(
            r,
            compile_bundles(&pool, budget),
            "input order is irrelevant"
        );
    }
    let none = compile_bundles(&[], 100);
    assert_eq!((none.covered_pairs, none.achieved_ratio), (0, 1.0));
}

#[test]
fn a_big_bundle_beats_many_dense_small_ones() {
    let side = |id: String, n: usize| BundleSide {
        statement: StatementId(id),
        quote: "q".repeat(n),
        value: None,
    };
    let small = WitnessBundle::new(
        "small".into(),
        vec![side("a".into(), 1), side("b".into(), 1)],
        None,
        String::new(),
        String::new(),
    )
    .unwrap();
    let big = WitnessBundle::new(
        "big".into(),
        (0..7).map(|i| side(format!("x{i}"), 700)).collect(),
        None,
        String::new(),
        String::new(),
    )
    .unwrap();
    let budget = big.tokens;
    let r = compile_bundles(&[small, big], budget);
    assert_eq!(
        (r.method.as_str(), r.covered_pairs),
        ("best_single_bundle", 21)
    );
}

#[test]
fn draft_must_return_every_value_unit_and_qualifier() {
    let gross = measure("s1", "Corp", "profit", flow("2024"), "$50M");
    let mut net = measure("s2", "Corp", "profit", flow("2024"), "$30M");
    net.net_of.insert("depreciation".into());
    let s = vault(vec![
        gross,
        net,
        measure("s3", "Corp", "load", stock("2024"), "40 MW"),
        measure("s4", "Corp", "load", stock("2024"), "55 MW"),
    ]);
    let bundles = pack::vault_bundles(&s, None).unwrap();
    assert_eq!(bundles.len(), 2, "{bundles:?}");
    let packed = compile_bundles(&bundles, 10_000);
    assert_eq!(packed.chosen.len(), 2);

    let full = "Profit was $50 million, or $30 million net of depreciation.\n\n\
                Load is reported as 40 MW and as 55,000 kW.";
    let d = check_discharge(full, &packed.chosen).unwrap();
    assert_eq!((d.balance.accounted, d.balance.residual), (2, 0), "{d:?}");

    // Right digits with the wrong unit, a missing qualifier, and values split over paragraphs.
    let thin = "Profit was $50 million or $30 million.\n\nLoad is 40 MW.\n\nLater 55 kW.";
    let d = check_discharge(thin, &packed.chosen).unwrap();
    assert_eq!((d.balance.total, d.balance.residual), (2, 2));
    let missing: BTreeSet<&str> = d
        .undischarged
        .iter()
        .flat_map(|u| u.missing.iter().map(String::as_str))
        .collect();
    assert_eq!(
        missing,
        BTreeSet::from(["qualifier \"depreciation\"", "value 55 MW [s4]"])
    );
    assert!(pack::revision_request(&d).contains("add qualifier \"depreciation\""));

    // One rounded number cannot stand for both readings.
    let once = check_discharge("Load is about 47 MW.", &packed.chosen).unwrap();
    assert_eq!(once.balance.residual, 2);
    assert_eq!(
        check_discharge("", &packed.chosen)
            .unwrap()
            .balance
            .residual,
        2
    );
    assert_eq!(
        check_discharge("x", &[]).unwrap().status,
        Coverage::NotChecked
    );
    let twice = [packed.chosen[0].clone(), packed.chosen[0].clone()];
    assert!(check_discharge("x", &twice).is_err());
}

#[test]
fn packet_reserves_half_the_budget_for_the_question() {
    let mut rng = Lcg(2);
    let bundles: Vec<WitnessBundle> = (0..9).map(|k| bundle(&mut rng, k)).collect();
    let ranked = (0..40).map(|i| ("statement".into(), format!("s{i}"), "word ".repeat(20)));
    let p = compile_packet("q", ranked, &bundles, 401);
    assert_eq!(p.reserved_for_relevance, 201);
    assert!(p.bundles.tokens_used <= 200 && p.tokens_used <= 401);
    let relevant: usize = p.relevant.iter().map(|r| r.tokens).sum();
    assert!(relevant + 40 > 201, "retrieval used its share: {relevant}");
    assert_eq!(p.tokens_used, relevant + p.bundles.tokens_used);
    assert_eq!(p.off_topic_bundles, 0);

    // Disputes retrieval did not touch stay out, and are counted.
    let other = [("statement".into(), "elsewhere".into(), "word".into())];
    let p = compile_packet("q", other, &bundles, 401);
    assert_eq!((p.bundles.chosen.len(), p.off_topic_bundles), (0, 9));
}

// ───────────────────────── Part B: ledger v4 ─────────────────────────

fn extraction_batch(model: &str) -> (Batch, Source) {
    let text = "Output was $5M in 2024. Load was 40 MW.";
    let src = source("d", text);
    let spans = onto_core::text::sentences(text);
    let reply = "C|1|asserted|unknown|Output was $5M in 2024.\n\
                 M|Corp|output|flow|2024|$5M|unknown|none|none|Output was\n\
                 L|Corp|causes+|drives|Output\n\
                 C|2|asserted|unknown|Load was 40 MW.\n\
                 M|Corp|load|stock|unknown|40 MW|unknown|none|none|Load was";
    let (facts, bad) = extract::parse_lines(reply, &spans, &src, text, "p");
    assert!(bad.is_empty(), "{bad:?}");
    let runs: BTreeMap<StatementId, usize> = facts
        .iter()
        .filter_map(|e| match e {
            Event::Statement(s) => Some((s.id.clone(), 0)),
            _ => None,
        })
        .collect();
    let mut events = vec![Event::LlmRun(LlmRun {
        kind: RunKind::Extract,
        source: Some(src.id.clone()),
        statement: None,
        inquiry: None,
        model: model.into(),
        prompt_sha256: "0".repeat(64),
        window: Some((1, 2)),
        status: RunStatus::Ok,
        in_tokens: 0,
        out_tokens: 0,
        cost_micro_usd: 0,
        detail: BTreeMap::new(),
    })];
    events.extend(facts);
    let mut before = State::default();
    apply(&mut before, vec![Event::Source(src.clone())]);
    let block = onto_core::observe::assemble(&before, model, &events, &runs).expect("a block");
    events.push(Event::Observations(block));
    let batch = Batch {
        v: LEDGER_VERSION,
        id: BatchId("b_obs".into()),
        at: Ts(2),
        actor: Actor::Model { id: model.into() },
        events,
    };
    (batch, src)
}

fn with_source(src: &Source) -> State {
    let mut s = State::default();
    apply(&mut s, vec![Event::Source(src.clone())]);
    s
}

#[test]
fn span_hash_depends_on_text_and_offsets_only() {
    let sha = sha256_hex(b"text");
    let at = |a, b| span_hash(&sha, Span { start: a, end: b });
    assert_eq!(at(0, 4), at(0, 4));
    assert_ne!(at(0, 4), at(0, 5));
    assert_eq!(at(4, 4), None);
    assert_eq!(span_hash("nothex", Span { start: 0, end: 1 }), None);
    // Fixed vector: SHA256("onto.span.v1\0" || digest bytes || 0u32 || 4u32).
    let mut raw = b"onto.span.v1\0".to_vec();
    raw.extend((0..32).map(|i| u8::from_str_radix(&sha[2 * i..2 * i + 2], 16).unwrap()));
    raw.extend([0, 0, 0, 0, 0, 0, 0, 4]);
    assert_eq!(at(0, 4), Some(sha256_hex(&raw)));
}

#[test]
fn observation_block_credits_the_observer_and_survives_the_store() {
    let (batch, src) = extraction_batch("vendor/GLM-5.4");
    let mut s = with_source(&src);
    state::apply(&mut s, &batch).unwrap();
    assert_eq!(s.observations.len(), 2);
    let o = s.observations.values().next().unwrap();
    assert_eq!((o.model_family.as_str(), o.measurements.len()), ("glm", 1));

    let dir = tmp("obs");
    let store = Store::open(&dir).unwrap();
    store
        .append_fast(&[Batch {
            v: LEDGER_VERSION,
            id: BatchId("b0".into()),
            at: Ts(1),
            actor: Actor::Human,
            events: vec![Event::Source(src)],
        }])
        .unwrap();
    store.append_fast(&[batch]).unwrap();
    let lines = fs::read_to_string(dir.join("ledger/events.jsonl")).unwrap();
    let versions: Vec<bool> = lines.lines().map(|l| l.starts_with("{\"v\":4,")).collect();
    assert_eq!(versions, [false, true], "only the tagged batch needs v4");
    assert_eq!(store.load_state().unwrap().observations, s.observations);
    assert_eq!(store.rebuild_index().unwrap().observations.len(), 2);
    drop(store);
    fs::remove_dir_all(dir).unwrap();

    // A later rewrite of the fact is not what this observer said.
    let mut m = s.measurements.values().next().unwrap().clone();
    m.metric = "other".into();
    apply(&mut s, vec![Event::Measurement(m)]);
    assert_eq!(s.observations.len(), 1);
}

#[test]
fn a_wrong_observation_block_rejects_the_whole_batch() {
    let (good, src) = extraction_batch("glm-5.4");
    let refuse = |change: &dyn Fn(&mut Batch)| {
        let mut b = good.clone();
        change(&mut b);
        let mut s = with_source(&src);
        assert!(matches!(
            state::apply(&mut s, &b),
            Err(ApplyError::Invalid(_))
        ));
        assert!(s.statements.is_empty() && s.llm_runs.is_empty());
    };
    fn block(b: &mut Batch) -> &mut ObservationBlock {
        match b.events.last_mut() {
            Some(Event::Observations(o)) => o,
            _ => panic!("block is last"),
        }
    }
    refuse(&|b| b.v = 3);
    refuse(&|b| b.actor = Actor::Human);
    refuse(&|b| b.actor = Actor::Model { id: "other".into() });
    refuse(&|b| b.events.swap(0, 1));
    refuse(&|b| {
        let last = b.events.pop().unwrap();
        b.events.insert(1, last);
    });
    refuse(&|b| {
        let again = b.events.last().unwrap().clone();
        b.events.push(again);
    });
    refuse(&|b| block(b).spans[0].span_hash = "0".repeat(64));
    refuse(&|b| block(b).spans[0].span_hash = "F".repeat(64));
    refuse(&|b| block(b).spans[0].rows[0].0 = 99);
    refuse(&|b| {
        block(b).spans.pop();
    });
    refuse(&|b| {
        block(b).spans[0].rows[0].1.clear();
    });
    refuse(&|b| {
        if let Event::LlmRun(r) = &mut b.events[0] {
            r.status = RunStatus::Truncated;
        }
    });

    // It can be neither proposed nor queued.
    let ev = good.events.last().unwrap().clone();
    let agent = Actor::Agent { name: "a".into() };
    for by in [&agent, &Actor::Human, &good.actor] {
        assert!(matches!(
            state::admit(&with_source(&src), &BTreeMap::new(), by, ev.clone()),
            Admission::Reject(_)
        ));
    }
    let queued = Event::Queued {
        proposal: ProposalId("p".into()),
        reason: QueueReason::AgentProposed,
        event: Box::new(ev),
    };
    assert!(state::check_event(&queued).is_err());
}

#[test]
fn v4_appends_to_v1_and_v2_ledgers_and_v5_is_refused_untouched() {
    for (tag, fixture) in [
        ("v1", include_str!("fixtures/ledger_v1.jsonl")),
        ("v2", include_str!("fixtures/ledger_v2.jsonl")),
    ] {
        let dir = tmp(tag);
        fs::create_dir_all(dir.join("ledger")).unwrap();
        let path = dir.join("ledger/events.jsonl");
        fs::write(&path, fixture).unwrap();
        let store = Store::open(&dir).unwrap();
        let old = store.load_state().unwrap();
        let (batch, src) = extraction_batch("glm-5.4");
        store
            .append_fast(&[
                Batch {
                    v: LEDGER_VERSION,
                    id: BatchId("b_src".into()),
                    at: Ts(1),
                    actor: Actor::Human,
                    events: vec![Event::Source(src)],
                },
                batch,
            ])
            .unwrap();
        let new = store.load_state().unwrap();
        assert_eq!(new.statements.len(), old.statements.len() + 2);
        assert!(old.statements.iter().all(|(k, v)| new.statements[k] == *v));
        assert_eq!(new.observations.len(), 2);
        let raw = fs::read(&path).unwrap();
        assert!(raw.starts_with(fixture.as_bytes()), "old lines untouched");
        drop(store);

        let mut f = fs::OpenOptions::new().append(true).open(&path).unwrap();
        // Without a newline this could be mistaken for a torn tail and cut off.
        write!(
            f,
            r#"{{"v":5,"id":"x","at":3,"actor":{{"by":"human"}},"events":[{{"t":"later","d":{{}}}}]}}"#
        )
        .unwrap();
        drop(f);
        let before = fs::read(&path).unwrap();
        assert!(matches!(
            Store::open(&dir).and_then(|s| s.load_state()),
            Err(StoreError::Apply(ApplyError::UnsupportedVersion(5)))
        ));
        assert_eq!(fs::read(&path).unwrap(), before);
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn twin_module_never_touches_a_ledger() {
    let dir = tmp("twin");
    let store = Store::open(&dir).unwrap();
    let (batch, src) = extraction_batch("glm-5.4");
    let mut first = batch.clone();
    first.events = vec![Event::Source(src)];
    first.actor = Actor::Human;
    store.append_fast(&[first, batch]).unwrap();
    let path = dir.join("ledger/events.jsonl");
    let before = fs::read(&path).unwrap();
    let list = twins::generate_twins("w1", PASSAGE, 50);
    let replies: Vec<TwinReply<'_>> = list
        .iter()
        .map(|twin| TwinReply {
            twin,
            model: "m".into(),
            reply: "C|1|asserted|unknown|Output was $815M.".into(),
        })
        .collect();
    evaluate_twins(&[], &replies);
    assert_eq!(fs::read(&path).unwrap(), before);
    drop(store);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_v2_cache_is_rebuilt_and_the_ledger_is_left_alone() {
    let dir = tmp("cache");
    let store = Store::open(&dir).unwrap();
    let (batch, src) = extraction_batch("glm-5.4");
    let first = Batch {
        events: vec![Event::Source(src)],
        actor: Actor::Human,
        id: BatchId("b_src".into()),
        ..batch.clone()
    };
    store.append_fast(&[first, batch]).unwrap();
    let hits = |s: &Store| -> Vec<String> {
        s.search("Output", 5, false)
            .unwrap()
            .into_iter()
            .map(|h| h.id)
            .collect()
    };
    let expected = hits(&store);
    assert!(!expected.is_empty());
    drop(store);
    let ledger = fs::read(dir.join("ledger/events.jsonl")).unwrap();

    // A cache left behind by v2.0, with its contents gone.
    let cache = dir.join(".onto/index.sqlite");
    let version = |c: &rusqlite::Connection| -> String {
        c.query_row("SELECT v FROM meta WHERE k='schema_version'", [], |r| {
            r.get(0)
        })
        .unwrap()
    };
    let db = rusqlite::Connection::open(&cache).unwrap();
    assert_eq!(version(&db), "7");
    db.execute("UPDATE meta SET v='6' WHERE k='schema_version'", [])
        .unwrap();
    db.execute("DELETE FROM fts_docs", []).unwrap();
    drop(db);

    let store = Store::open(&dir).unwrap();
    assert_eq!(hits(&store), expected);
    assert_eq!(store.load_state().unwrap().observations.len(), 2);
    drop(store);
    let db = rusqlite::Connection::open(&cache).unwrap();
    assert_eq!(version(&db), "7");
    drop(db);
    assert_eq!(fs::read(dir.join("ledger/events.jsonl")).unwrap(), ledger);
    fs::remove_dir_all(dir).unwrap();
}

// ───────────────────────── Fable 5.2 review regression tests ─────────────────────────

#[test]
fn net_change_with_gross_flows_does_not_double_subtract_outflow() {
    // H1: open=100, inflow=30, outflow=10, net=20, close=120 must pass without subtracting outflow twice.
    let good = vault(vec![
        measure("o", "Depot", "inventory", stock("2023"), "100 MWh"),
        measure("i", "Depot", "inventory inflow", flow("2024"), "30 MWh"),
        measure("x", "Depot", "inventory outflow", flow("2024"), "10 MWh"),
        measure("n", "Depot", "inventory net change", flow("2024"), "20 MWh"),
        measure("c", "Depot", "inventory", stock("2024"), "120 MWh"),
    ]);
    let (findings, coverage) = scale::audit_vault_covered(&good, None);
    assert!(findings.is_empty(), "{findings:?}");
    assert_eq!(coverage.stock_flow_bridges, 1);
    assert_eq!(lens_status(&good), None);

    // Opposite direction: close=110 (wrong by 10) must fail instead of falsely passing.
    let bad = vault(vec![
        measure("o", "Depot", "inventory", stock("2023"), "100 MWh"),
        measure("i", "Depot", "inventory inflow", flow("2024"), "30 MWh"),
        measure("x", "Depot", "inventory outflow", flow("2024"), "10 MWh"),
        measure("n", "Depot", "inventory net change", flow("2024"), "20 MWh"),
        measure("c", "Depot", "inventory", stock("2024"), "110 MWh"),
    ]);
    assert!(
        scale::audit_vault(&bad, None)
            .iter()
            .any(|f| f.code == AuditCode::StockFlowResidual)
    );

    // Bridge hole when close is missing: open(100) + net(20) = 120, not 140.
    let hole_vault = vault(vec![
        measure("o", "Depot", "inventory", stock("2023"), "100 MWh"),
        measure("i", "Depot", "inventory inflow", flow("2024"), "30 MWh"),
        measure("x", "Depot", "inventory outflow", flow("2024"), "10 MWh"),
        measure("n", "Depot", "inventory net change", flow("2024"), "20 MWh"),
    ]);
    let empty_texts = BTreeMap::new();
    let report = conservation::conserve(&hole_vault, None, &empty_texts).unwrap();
    let hole = report
        .holes
        .holes
        .iter()
        .find(|h| h.kind == HoleKind::BridgeLeg)
        .expect("missing close must form a bridge hole");
    // 1 MWh = 3.6e9 J in SI canonical units -> 120 MWh = 432e9 J (buggy 140 MWh would be 504e9 J).
    let mid: f64 = 0.5 * (hole.feasible.lo + hole.feasible.hi);
    assert!(
        (mid - 432e9).abs() < 1e6,
        "expected implied close ~120 MWh (432e9 J), got {mid} ({:?})",
        hole.feasible
    );
}

#[test]
fn mix_only_vault_does_not_pass_stock_flow_consistent() {
    // M1: mix_decompositions > 0 with 0 stock-flow bridges must stay NOT CHECKED, not Pass.
    let mix = mix_vault(true);
    let (_, coverage) = scale::audit_vault_covered(&mix, None);
    assert!(coverage.mix_decompositions > 0);
    assert_eq!(coverage.stock_flow_bridges + coverage.chained_bridges, 0);
    assert_eq!(lens_status(&mix), Some(Severity::Info));
}

#[test]
fn ungrounded_statement_valid_from_does_not_bypass_period_grounding() {
    // M2: statement valid_from="2021" not present in quote ("... in 2025.") must be skipped.
    let empty_texts = BTreeMap::new();
    let mut s = State::default();
    let src = source("s1", "Revenue was $50M in 2025.");
    let mut st_bad = statement("st_bad", "Revenue was $50M in 2025.");
    st_bad.valid_from = date("2021");
    st_bad.evidence.push(Evidence {
        source: src.id.clone(),
        span: Span {
            start: 0,
            end: "Revenue was $50M in 2025.".len() as u32,
        },
        quote: "Revenue was $50M in 2025.".into(),
        stance: Stance::Supports,
    });
    let m_bad = measure(
        "st_bad",
        "Corp",
        "revenue",
        QuantityKind::Flow {
            from: None,
            to: None,
        },
        "$50M",
    );
    apply(
        &mut s,
        vec![
            Event::Source(src.clone()),
            entity("Corp"),
            Event::Statement(st_bad),
            Event::Measurement(m_bad),
        ],
    );
    let rep_bad = conservation::conserve(&s, None, &empty_texts).unwrap();
    assert_eq!(rep_bad.gauge.skipped_unbound_period, 1);

    // When statement valid_from IS grounded in the quote ("2025"), it is accepted.
    let mut s_ok = State::default();
    let mut st_ok = statement("st_ok", "Revenue was $50M in 2025.");
    st_ok.valid_from = date("2025");
    st_ok.evidence.push(Evidence {
        source: src.id.clone(),
        span: Span {
            start: 0,
            end: "Revenue was $50M in 2025.".len() as u32,
        },
        quote: "Revenue was $50M in 2025.".into(),
        stance: Stance::Supports,
    });
    let m_ok = measure(
        "st_ok",
        "Corp",
        "revenue",
        QuantityKind::Flow {
            from: None,
            to: None,
        },
        "$50M",
    );
    apply(
        &mut s_ok,
        vec![
            Event::Source(src),
            entity("Corp"),
            Event::Statement(st_ok),
            Event::Measurement(m_ok),
        ],
    );
    let rep_ok = conservation::conserve(&s_ok, None, &empty_texts).unwrap();
    assert_eq!(rep_ok.gauge.skipped_unbound_period, 0);
}

#[test]
fn human_added_measurement_on_observed_statement_keeps_unattributed_lineage() {
    // M3: a human measurement added later onto a model-observed statement must not inherit the model lineage.
    let (batch, src) = extraction_batch("glm-5.4");
    let mut s = State::default();
    apply(&mut s, vec![Event::Source(src.clone())]);
    state::apply(&mut s, &batch).unwrap();
    let (observed_stmt, sample_raw) = s
        .measurements
        .values()
        .find(|m| s.observations.contains_key(&m.statement))
        .map(|m| (m.statement.clone(), m.raw.clone()))
        .expect("batch binds observed measurement");
    let mut human_m = measure("h", "Corp", "human_metric", flow("2024"), &sample_raw);
    human_m.id = MeasurementId("m_human_added".into());
    human_m.statement = observed_stmt;
    human_m.lineage = None;
    apply(&mut s, vec![Event::Measurement(human_m)]);

    let anchors = census("doc", "Output was $5M in 2024. Load was 40 MW.");
    let mut doc_of = BTreeMap::new();
    doc_of.insert(src.id, "doc".into());
    let lw = ledger_witnesses(&s, None, &anchors, &doc_of);
    let human_w = lw
        .witnesses
        .iter()
        .find(|w| w.field == "metric" && w.value == "human_metric")
        .expect("human measurement witness present");
    assert_eq!(human_w.lineage, "unattributed");
}

#[test]
fn per_1000_is_not_parsed_as_growth_base_year() {
    let mut m = measure("r", "Clinic", "incidence", ratio("1000", "2025"), "12%");
    m.per_denominator = Some("1000".into());
    let s = vault(vec![m]);
    let report = conservation::conserve(&s, None, &BTreeMap::new()).unwrap();
    assert_eq!(report.gauge.growth_edges, 0);
}

#[test]
fn two_part_complement_mismatch_emits_once() {
    // 30% lies inside [20%, 50%] (no hull violation), but 0.5*20% + 0.5*50% = 35% != 30%.
    let mut s = vault(vec![
        measure("w", "Total", "margin", ratio("sales", "2024"), "30%"),
        measure("p1", "UnitA", "margin", ratio("sales", "2024"), "20%"),
        measure("p2", "UnitB", "margin", ratio("sales", "2024"), "50%"),
        measure("s1", "UnitA", "sales", ratio("total", "2024"), "50%"),
        measure("s2", "UnitB", "sales", ratio("total", "2024"), "50%"),
    ]);
    let link = |id: &str, src: &str, dst: &str| {
        Event::Link(Link {
            id: LinkId(id.into()),
            statement: StatementId("w".into()),
            family: LinkFamily::PartOf,
            label: "part of".into(),
            src: EntityId(src.into()),
            dst: EntityId(dst.into()),
        })
    };
    apply(
        &mut s,
        vec![link("l1", "UnitA", "Total"), link("l2", "UnitB", "Total")],
    );
    let report = conservation::conserve(&s, None, &BTreeMap::new()).unwrap();
    let mismatches = report
        .holes
        .findings
        .iter()
        .filter(|f| f.code == NecessityCode::PopulationMismatch)
        .count();
    assert_eq!(mismatches, 1, "{:?}", report.holes.findings);
}
