//! v3.1: period calendars, header grounding, undated specifications, comparison names and
//! distinction bundles. Documents are read through the same parser that extraction uses.
#![forbid(unsafe_code)]

use onto_core::{
    conservation::{self, *},
    extract, horizon,
    model::*,
    pack::{self, *},
    period,
    quotient::{Quotient, name_key},
    state,
    store::sha256_hex,
    text,
    twins::*,
    units,
};
use std::collections::{BTreeMap, BTreeSet};

// ───────────────────────── Builders ─────────────────────────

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

/// Read one document into the vault the way a model reply is read.
fn read(s: &mut State, id: &str, text: &str, reply: &str) {
    let hash = sha256_hex(text.as_bytes());
    let src = Source {
        id: SourceId(id.into()),
        origin: Origin::File,
        uri: format!("file:///{id}"),
        title: id.into(),
        published: None,
        retrieved_at: Ts(0),
        raw_sha256: hash.clone(),
        text_sha256: hash,
        extractor: "test".into(),
        supersedes: None,
    };
    let (facts, bad) = extract::parse_lines(reply, &text::sentences(text), &src, text, id);
    assert!(bad.is_empty(), "{id}: {bad:?}");
    let mut events = vec![Event::Source(src)];
    events.extend(facts);
    apply(s, events);
}

fn vault(docs: &[(&str, &str, &str)]) -> State {
    let mut s = State::default();
    for (id, text, reply) in docs {
        read(&mut s, id, text, reply);
    }
    s
}

/// One document per claim, each a sentence with one record.
fn claims(rows: &[(&str, &str)]) -> State {
    let mut s = State::default();
    for (i, (sentence, m)) in rows.iter().enumerate() {
        let reply = format!("C|1|asserted|unknown|{sentence}\nM|{m}");
        read(&mut s, &format!("d{i}"), sentence, &reply);
    }
    s
}

/// The single record of one document.
fn record(text: &str, reply: &str) -> Measurement {
    let s = vault(&[("d", text, reply)]);
    assert_eq!(s.measurements.len(), 1);
    s.measurements.values().next().unwrap().clone()
}

fn key(m: &Measurement) -> Option<String> {
    m.period_info().key
}

fn via(m: &Measurement) -> Option<PeriodVia> {
    m.period_note.as_ref().map(|n| n.via)
}

fn entity_id(s: &State, name: &str) -> EntityId {
    s.entities
        .values()
        .find(|e| e.name == name)
        .unwrap_or_else(|| panic!("no entity {name}"))
        .id
        .clone()
}

fn bundles(s: &State) -> Vec<WitnessBundle> {
    pack::vault_bundles(s, None).unwrap()
}

fn all_found(s: &State) -> Vec<(String, String, String)> {
    s.statements
        .values()
        .map(|st| ("statement".into(), st.id.0.clone(), st.text.clone()))
        .collect()
}

/// Nothing in the vault may be called a conflict, by any check.
fn assert_quiet(s: &State) {
    let found = horizon::numeric_conflicts(s, None);
    assert!(found.is_empty(), "{found:?}");
    let g = conservation::audit_gauge_graph(s, None);
    assert!(g.conflicts.is_empty(), "{:?}", g.conflicts);
    let b = bundles(s);
    assert!(b.is_empty(), "{b:?}");
}

// ───────────────────────── P1: units ─────────────────────────

#[test]
fn code_prefixed_money_is_money() {
    for (text, value, unit) in [
        ("JPY 5.7T", 5.7e12, "JPY"),
        ("EUR 1.84B", 1.84e9, "EUR"),
        ("USD 12.9B", 12.9e9, "USD"),
        ("JPY 400B", 400e9, "JPY"),
        ("JPY 400B/quarter", 400e9, "JPY/quarter"),
    ] {
        let Ok(CellValue::Measure { lo, hi, unit: u }) = units::parse_measure(text) else {
            panic!("{text} must parse");
        };
        assert_eq!((lo, hi), (value, value), "{text}");
        let u = u.unwrap();
        assert!(!u.contains("GB") && !u.contains("byte"), "{text} is {u}");
        let sentence = format!("It bought {text} of bonds.");
        let found = units::extract_measures_spanned(&sentence);
        assert_eq!(found.len(), 1, "{sentence}: {found:?}");
        assert_eq!(found[0].value, value, "{sentence}");
        assert!(found[0].unit.starts_with(&unit[..3]), "{found:?}");
        assert!(sentence[found[0].start..found[0].end].starts_with(&unit[..3]));
    }
    // An amount in bytes stays one, and an exchange rate is not an amount of yen.
    let disk = units::extract_measures_spanned("The disk holds 400 GB.");
    assert_eq!(disk[0].unit, "GB");
    let rate = units::extract_measures_spanned("USD/JPY 157.0 was the close.");
    assert!(rate.iter().all(|m| m.unit != "JPY"), "{rate:?}");
    if let Ok(CellValue::Measure { unit, .. }) = units::parse_measure("USD/JPY 157.0") {
        assert_ne!(unit.as_deref(), Some("JPY"));
    }
}

// ───────────────────────── P2 and P3: periods ─────────────────────────

#[test]
fn fy_is_not_cy() {
    let key = |t: &str| period::parse(t).map(|p| p.period.key());
    assert_eq!(key("FY25").as_deref(), Some("FY2025"));
    assert_eq!(key("CY25").as_deref(), Some("2025"));
    assert_ne!(key("FY2025"), key("2025"));

    // A model that drops the FY is corrected; one that is contradicted is not believed.
    let m = record(
        "Sales were $5.0B in FY2025.",
        "C|1|asserted|unknown|Sales were $5.0B in FY2025.\n\
         M|Corp|sales|flow|2025|$5.0B|unknown|none|none|Sales were",
    );
    assert_eq!(self::key(&m).as_deref(), Some("FY2025"));
    assert!(m.period_grounded);
    let m = record(
        "Sales were $5.0B in 2025.",
        "C|1|asserted|unknown|Sales were $5.0B in 2025.\n\
         M|Corp|sales|flow|FY2025|$5.0B|unknown|none|none|Sales were",
    );
    assert!(!m.period_grounded, "{m:?}");

    let s = claims(&[
        (
            "Sales were $5.0B in FY2025.",
            "Corp|sales|flow|FY2025|$5.0B|unknown|none|none|Sales were",
        ),
        (
            "Sales were $4.0B in 2025.",
            "Corp|sales|flow|2025|$4.0B|unknown|none|none|Sales were",
        ),
    ]);
    assert!(horizon::numeric_conflicts(&s, None).is_empty());
    assert!(
        conservation::audit_gauge_graph(&s, None)
            .conflicts
            .is_empty()
    );
    // They are two numbers for "2025", so they are told apart instead.
    let b = bundles(&s);
    assert_eq!(b.len(), 1);
    assert_eq!(b[0].kind, BundleKind::Distinction);
    let sep = b[0].separator.as_ref().unwrap();
    assert_eq!(
        (sep.field.as_str(), &sep.stated),
        ("period", &BTreeSet::from(["2025".into(), "FY2025".into()]))
    );
    // Same calendar, same year: a conflict as before.
    let s = claims(&[
        (
            "Sales were $5.0B in FY2025.",
            "Corp|sales|flow|FY2025|$5.0B|unknown|none|none|Sales were",
        ),
        (
            "Sales were $4.0B in fiscal 2025.",
            "Corp|sales|flow|FY2025|$4.0B|unknown|none|none|Sales were",
        ),
    ]);
    assert_eq!(horizon::numeric_conflicts(&s, None).len(), 1);
    assert_eq!(bundles(&s)[0].kind, BundleKind::Tension);
}

/// Statements without any typed record; the year comes from their prose.
fn prose(rows: &[&str]) -> State {
    let mut s = State::default();
    let corp = EntityId("Corp".into());
    let mut events = vec![Event::Entity(Entity {
        id: corp.clone(),
        name: "Corp".into(),
        kind: "org".into(),
        context: None,
        aliases: vec![],
        external_ids: BTreeMap::new(),
    })];
    for (i, text) in rows.iter().enumerate() {
        events.push(Event::Statement(Statement {
            id: StatementId(format!("s{i}")),
            basis: Basis::Reported,
            modality: Modality::Asserted,
            text: (*text).into(),
            speaker: None,
            qualifiers: BTreeMap::from([("metric".into(), "sales".into())]),
            valid_from: None,
            valid_to: None,
            evidence: vec![],
            support_sets: vec![],
        }));
    }
    apply(&mut s, events);
    s
}

#[test]
fn fy2025_prose_is_not_calendar_2025() {
    let conflicts = |rows: &[&str]| horizon::numeric_conflicts(&prose(rows), None).len();
    let fiscal = "Corp sales were $5.0B in FY2025.";
    let civil = "Corp sales were $4.0B in 2025.";
    assert_eq!(conflicts(&[fiscal, civil]), 0);
    assert_eq!(
        conflicts(&[fiscal, "Corp sales were $4.0B in fiscal 2025."]),
        1
    );
    assert_eq!(conflicts(&[civil, "Corp sales were $5.0B in 2025."]), 1);
}

#[test]
fn period_cue_reads_fy_year_not_fy20() {
    let cue = |text: &str, period: &str| {
        let reply = format!(
            "C|1|asserted|unknown|{text}\nM|Corp|sales|flow|{period}|$5.0B|unknown|none|none|sales"
        );
        let s = vault(&[("d", text, &reply)]);
        let anchors = census("d", text);
        let doc_of = BTreeMap::from([(SourceId("d".into()), "d".to_owned())]);
        let w = ledger_witnesses(&s, None, &anchors, &doc_of).witnesses;
        let w = w.into_iter().find(|w| w.field == "period").unwrap();
        let graded = grade(&anchors[w.anchor], &w.cue);
        (w.cue, graded)
    };
    for text in [
        "In fiscal 2024 sales were $5.0B.",
        "In fiscal year 2024 sales were $5.0B.",
        "In FY24 sales were $5.0B.",
        "In FY2024 sales were $5.0B.",
    ] {
        let (cue, graded) = cue(text, "FY2024");
        assert_ne!(cue.to_lowercase(), "fy20", "{text}");
        assert_eq!(graded, WitnessGrade::Discriminating, "{text}: {cue}");
    }
    let (_, graded) = cue("In March 2024 sales were $5.0B.", "2024-03");
    assert_eq!(graded, WitnessGrade::Discriminating);
}

#[test]
fn fable_h1_header_does_not_override_earlier_clause_year() {
    let text = "# Annual report\n\n## FY2024 Results\n\n\
                In 2023, amid weak handset demand, segment revenue was $5.0B.";
    let quote = "In 2023, amid weak handset demand, segment revenue was $5.0B.";
    let n = text::sentences(text).len();
    let read = |p: &str| {
        record(
            text,
            &format!(
                "C|{n}|asserted|unknown|{quote}\n\
                 M|Corp|revenue|flow|{p}|$5.0B|unknown|none|none|revenue was"
            ),
        )
    };
    for wrong in ["2024", "FY2024"] {
        let m = read(wrong);
        assert!(!m.period_grounded, "{wrong}: {m:?}");
        assert_eq!(via(&m), Some(PeriodVia::Unwritten));
    }
    let right = read("2023");
    assert!(right.period_grounded);
    assert_eq!(key(&right).as_deref(), Some("2023"));
}

const TABLE: &str = "# Filing\n\nSelected data\n\n\
| Item | FY2023 | FY2024 |\n\
|---|---|---|\n\
| Sales | $4.0B | $5.0B |\n";

/// Reply about the `Sales` row of a table like [`TABLE`].
fn sales_row(text: &str, period: &str, lit: &str) -> Measurement {
    let spans = text::sentences(text);
    let n = 1 + spans
        .iter()
        .position(|sp| text[sp.start as usize..sp.end as usize].contains(lit))
        .unwrap();
    record(
        text,
        &format!(
            "C|{n}|asserted|unknown|Sales were {lit}\n\
             M|Corp|sales|flow|{period}|{lit}|unknown|none|none|Sales"
        ),
    )
}

#[test]
fn column_header_grounds_its_own_column_only() {
    let own = sales_row(TABLE, "FY2024", "$5.0B");
    assert!(own.period_grounded);
    let Some(PeriodVia::Column { start, end }) = via(&own) else {
        panic!("{own:?}");
    };
    assert_eq!(&TABLE[start as usize..end as usize], "FY2024");
    assert!(!sales_row(TABLE, "FY2023", "$5.0B").period_grounded);
    assert!(sales_row(TABLE, "FY2023", "$4.0B").period_grounded);
    // A silent model gets the date that stands over the number.
    let filled = sales_row(TABLE, "unknown", "$4.0B");
    assert_eq!(key(&filled).as_deref(), Some("FY2023"));

    // Columns made of spaces, with characters of more than one byte in front.
    let spaced = "제목\n\n\
                  항목          2023      2024\n\
                  매출액        $4.0B     $5.0B\n";
    assert!(sales_row(spaced, "2024", "$5.0B").period_grounded);
    assert!(!sales_row(spaced, "2023", "$5.0B").period_grounded);
}

#[test]
fn period_shift_in_header_unbinds() {
    let twin = TABLE.replace("FY2024", "FY2025");
    assert!(sales_row(TABLE, "FY2024", "$5.0B").period_grounded);
    assert!(!sales_row(&twin, "FY2024", "$5.0B").period_grounded);
    assert!(sales_row(&twin, "FY2025", "$5.0B").period_grounded);

    // The same for a section heading, which never fills a period nobody stated.
    let section = "# Filing\n\n## FY2024 Results\n\nSales were $5.0B.";
    let m = sales_row(section, "FY2024", "$5.0B");
    assert!(matches!(via(&m), Some(PeriodVia::Heading { .. })), "{m:?}");
    let twin = section.replace("FY2024", "FY2025");
    assert!(!sales_row(&twin, "FY2024", "$5.0B").period_grounded);
    let silent = sales_row(section, "unknown", "$5.0B");
    assert_eq!(via(&silent), Some(PeriodVia::Undated));
}

#[test]
fn stock_takes_the_printed_instant() {
    let text = "Debt stood at $5.0B at end-FY2025.";
    for (stated, kind, want) in [
        ("FY2025", "stock", "end-FY2025"),
        ("end-FY2025", "stock", "end-FY2025"),
    ] {
        let m = record(
            text,
            &format!(
                "C|1|asserted|unknown|{text}\n\
                 M|Corp|debt|{kind}|{stated}|$5.0B|unknown|none|none|Debt stood"
            ),
        );
        assert_eq!(key(&m).as_deref(), Some(want), "{stated}");
        assert!(m.period_grounded);
    }
    let text = "Debt stood at $5.0B at end-CY2025.";
    let m = record(
        text,
        &format!(
            "C|1|asserted|unknown|{text}\n\
             M|Corp|debt|stock|2025|$5.0B|unknown|none|none|Debt stood"
        ),
    );
    assert_eq!(key(&m).as_deref(), Some("2025-12-31"));
}

// ───────────────────────── P4: undated records ─────────────────────────

#[test]
fn fable_atemporal_growth_rates_never_create_2023_metric_or_hole() {
    let s = claims(&[
        (
            "Shipments were up 12% vs 2023.",
            "Corp|shipments|intensive|unknown|12%|unknown|2023|none|up",
        ),
        (
            "Shipments were up 8% vs 2023.",
            "Corp|shipments|intensive|unknown|8%|unknown|2023|none|up",
        ),
    ]);
    assert_quiet(&s);
    let h = conservation::necessary_holes(&s, None).unwrap();
    assert!(h.holes.is_empty() && h.findings.is_empty(), "{h:?}");
    assert_eq!(conservation::audit_gauge_graph(&s, None).edges, 0);

    // A dated record against its own year is no ratio over a quantity called 2023 either.
    let s = claims(&[(
        "Shipments were up 12% vs 2023 in 2023.",
        "Corp|shipments|intensive|2023|12%|unknown|2023|none|up",
    )]);
    let g = conservation::audit_gauge_graph(&s, None);
    assert_eq!((g.edges, g.skipped_ambiguous), (0, 1), "{g:?}");

    // Growth over an earlier fiscal year is growth.
    let s = claims(&[
        (
            "Shipments were $100M in FY2023.",
            "Corp|shipments|flow|FY2023|$100M|unknown|none|none|Shipments",
        ),
        (
            "Shipments grew 12% in FY2024 over FY2023.",
            "Corp|shipments|intensive|FY2024|12%|unknown|FY2023|none|grew",
        ),
    ]);
    let g = conservation::audit_gauge_graph(&s, None);
    assert_eq!((g.growth_edges, g.ratio_edges), (1, 0), "{g:?}");
    let h = conservation::necessary_holes(&s, None).unwrap();
    assert_eq!(h.holes.len(), 1);
    assert!(h.holes[0].missing.contains("shipments (FY2024)"), "{h:?}");
}

#[test]
fn atemporal_never_meets_dated() {
    let spec = (
        "The plant has a capacity of 100 MW.",
        "Plant|capacity|stock|unknown|100 MW|unknown|none|none|capacity of",
    );
    let audited = (
        "Capacity was 92 MW in 2024.",
        "Plant|capacity|stock|2024|92 MW|unknown|none|none|Capacity was",
    );
    assert_quiet(&claims(&[spec, audited]));

    // Two documents that specify different values do meet, and are not called undated growth.
    let other = (
        "The plant offers a capacity of 120 MW.",
        "Plant|capacity|stock|unknown|120 MW|unknown|none|none|capacity of",
    );
    let s = claims(&[spec, other]);
    assert_eq!(horizon::numeric_conflicts(&s, None).len(), 1);
    assert_eq!(bundles(&s).len(), 1);
    // One dated reading anywhere shows that the metric moves, so they stop meeting.
    let s = claims(&[spec, other, audited]);
    assert!(horizon::numeric_conflicts(&s, None).is_empty());

    // Two stated bases are a distinction, and still no conflict.
    let s = claims(&[
        (
            "The plant has a nameplate capacity of 100 MW.",
            "Plant|capacity|stock|unknown|100 MW|nameplate|none|none|nameplate capacity",
        ),
        (
            "Audited capacity was 92 MW in 2024.",
            "Plant|capacity|stock|2024|92 MW|audited|none|none|Audited capacity",
        ),
    ]);
    assert!(horizon::numeric_conflicts(&s, None).is_empty());
    let b = bundles(&s);
    assert_eq!(b.len(), 1);
    assert_eq!(b[0].kind, BundleKind::Distinction);
    assert!(b[0].title.contains("undated"), "{}", b[0].title);
    assert_eq!(
        b[0].separator.as_ref().unwrap().stated,
        BTreeSet::from(["audited".into(), "nameplate".into()])
    );
}

#[test]
fn atemporal_ratio_cycles_stay_in_one_document() {
    let row = |metric: &str, lit: &str, per: &str, kind: &str| {
        format!("M|Chip|{metric}|{kind}|unknown|{lit}|unknown|{per}|none|{metric}")
    };
    let text = "The core power is 30 W. The board power is 100 W. The core share is 50% of it.";
    let one = format!(
        "C|1|asserted|unknown|The core power is 30 W.\n{}\n\
         C|2|asserted|unknown|The board power is 100 W.\n{}\n\
         C|3|asserted|unknown|The core share is 50% of it.\n{}",
        row("core power", "30 W", "none", "stock"),
        row("board power", "100 W", "none", "stock"),
        row("core power", "50%", "board power", "intensive"),
    );
    let s = vault(&[("d", text, &one)]);
    assert_eq!(conservation::audit_gauge_graph(&s, None).conflicts.len(), 1);

    let s = claims(&[
        (
            "The core power is 30 W.",
            &row("core power", "30 W", "none", "stock")[2..],
        ),
        (
            "The board power is 100 W.",
            &row("board power", "100 W", "none", "stock")[2..],
        ),
        (
            "The core share is 50% of it.",
            &row("core power", "50%", "board power", "intensive")[2..],
        ),
    ]);
    let g = conservation::audit_gauge_graph(&s, None);
    assert_eq!((g.conflicts.len(), g.betti1_full), (0, 0), "{g:?}");
    assert!(
        conservation::necessary_holes(&s, None)
            .unwrap()
            .holes
            .is_empty()
    );
}

#[test]
fn one_table_two_stages_is_quarantined_underkeyed() {
    let text = "Package yield by stage.\n\
                Stage A reaches 100.0% for CoWoS-L.\n\
                Stage B reaches 97.4% for CoWoS-L.\n\
                Stage C reaches 100.0% for CoWoS-L.";
    let row = |n: usize, stage: &str, lit: &str| {
        format!(
            "C|{n}|asserted|unknown|Stage {stage} reaches {lit} for CoWoS-L.\n\
             M|CoWoS-L|yield|intensive|unknown|{lit}|unknown|none|none|reaches\n"
        )
    };
    let reply = [
        row(2, "A", "100.0%"),
        row(3, "B", "97.4%"),
        row(4, "C", "100.0%"),
    ]
    .concat();
    let s = vault(&[("therm", text, &reply)]);
    assert_quiet(&s);
    let g = conservation::audit_gauge_graph(&s, None);
    assert_eq!(g.skipped_underkeyed, 3, "{g:?}");
    // Another document's single value is not compared with a table that lost its labels.
    let mut s = s;
    read(
        &mut s,
        "other",
        "CoWoS-L reaches a yield of 91.0%.",
        "C|1|asserted|unknown|CoWoS-L reaches a yield of 91.0%.\n\
         M|CoWoS-L|yield|intensive|unknown|91.0%|unknown|none|none|yield of",
    );
    assert_quiet(&s);
}

#[test]
fn closing_flow_binds_instant_ratio() {
    let rows = |ratio: &'static str, m: &'static str| {
        claims(&[
            (
                "Gross debt was $250B at end-CY2025.",
                "Land|gross debt|stock|end-CY2025|$250B|unknown|none|none|Gross debt",
            ),
            (
                "GDP was $100B in 2025.",
                "Land|GDP|flow|2025|$100B|unknown|none|none|GDP was",
            ),
            (ratio, m),
        ])
    };
    let s = rows(
        "Gross debt was 250% of GDP at end-CY2025.",
        "Land|gross debt|intensive|end-CY2025|250%|unknown|GDP|none|of GDP",
    );
    let g = conservation::audit_gauge_graph(&s, None);
    assert_eq!((g.betti1_full, g.conflicts.len()), (1, 0), "{g:?}");
    assert!(
        conservation::necessary_holes(&s, None)
            .unwrap()
            .holes
            .is_empty()
    );
    let s = rows(
        "Gross debt was 150% of GDP at end-CY2025.",
        "Land|gross debt|intensive|end-CY2025|150%|unknown|GDP|none|of GDP",
    );
    assert_eq!(conservation::audit_gauge_graph(&s, None).conflicts.len(), 1);

    // A basis on the ratio does not have to be repeated by its denominator.
    let s = claims(&[
        (
            "Net debt was $154B at end-CY2025.",
            "Land|debt|stock|end-CY2025|$154B|net|none|none|Net debt",
        ),
        (
            "GDP was $100B in 2025.",
            "Land|GDP|flow|2025|$100B|unknown|none|none|GDP was",
        ),
        (
            "Net debt was 154% of GDP at end-CY2025.",
            "Land|debt|intensive|end-CY2025|154%|net|GDP|none|of GDP",
        ),
    ]);
    let g = conservation::audit_gauge_graph(&s, None);
    assert_eq!((g.betti1_full, g.conflicts.len()), (1, 0), "{g:?}");

    // The end of a fiscal year closes no calendar year.
    let s = claims(&[
        (
            "GDP was $100B in 2025.",
            "Land|GDP|flow|2025|$100B|unknown|none|none|GDP was",
        ),
        (
            "Gross debt was 250% of GDP at end-FY2025.",
            "Land|gross debt|intensive|end-FY2025|250%|unknown|GDP|none|of GDP",
        ),
    ]);
    let h = conservation::necessary_holes(&s, None).unwrap();
    assert!(h.holes.is_empty(), "{h:?}");
}

#[test]
fn annual_and_q4_is_ambiguous() {
    let s = claims(&[
        (
            "GDP was $100B in 2025.",
            "Land|GDP|flow|2025|$100B|unknown|none|none|GDP was",
        ),
        (
            "GDP was $26B in Q4 CY2025.",
            "Land|GDP|flow|Q4 CY2025|$26B|unknown|none|none|GDP was",
        ),
        (
            "Gross debt was 250% of GDP at end-CY2025.",
            "Land|gross debt|intensive|end-CY2025|250%|unknown|GDP|none|of GDP",
        ),
    ]);
    let g = conservation::audit_gauge_graph(&s, None);
    assert_eq!((g.ratio_edges, g.skipped_ambiguous), (0, 1), "{g:?}");
    assert!(g.conflicts.is_empty());
}

// ───────────────────────── P5: comparison names ─────────────────────────

#[test]
fn acronym_needs_initials_and_vault_uniqueness() {
    let boj = (
        "The Bank of Japan (BoJ) held assets of $5.0B in 2024.",
        "Bank of Japan|assets|stock|2024|$5.0B|unknown|none|none|held assets",
    );
    let short = (
        "BoJ assets were $4.0B in 2024.",
        "BoJ|assets|stock|2024|$4.0B|unknown|none|none|assets were",
    );
    let second = (
        "The Bank of Japan (BoJ) spent $2M in 2024.",
        "Bank of Japan|spending|flow|2024|$2M|unknown|none|none|spent",
    );
    let s = claims(&[boj, short, second]);
    let q = Quotient::from_state(&s);
    let same = |s: &State, q: &Quotient, a: &str, b: &str| {
        q.entity(&entity_id(s, a)) == q.entity(&entity_id(s, b))
    };
    assert!(same(&s, &q, "Bank of Japan", "BoJ"));
    assert_eq!(horizon::numeric_conflicts(&s, None).len(), 1);
    // The ledger's own identity is untouched.
    assert_ne!(entity_id(&s, "Bank of Japan"), entity_id(&s, "BoJ"));
    let canonical = state::canonical_entities(&s).0;
    let root = |n: &str| {
        let id = entity_id(&s, n);
        canonical.get(&id).cloned().unwrap_or(id)
    };
    assert_ne!(root("Bank of Japan"), root("BoJ"));

    // A bracket that is not made of the initials defines nothing.
    let s = claims(&[
        (
            "Veridian (VRDN) held assets of $5.0B in 2024.",
            "Veridian|assets|stock|2024|$5.0B|unknown|none|none|held assets",
        ),
        (
            "VRDN assets were $4.0B in 2024.",
            "VRDN|assets|stock|2024|$4.0B|unknown|none|none|assets were",
        ),
    ]);
    assert!(!same(&s, &Quotient::from_state(&s), "Veridian", "VRDN"));

    // A second meaning anywhere in the vault switches the acronym off everywhere.
    let s = claims(&[
        boj,
        short,
        second,
        (
            "The Board of Justice (BOJ) met in 2024 and spent $1M.",
            "Board of Justice|spending|flow|2024|$1M|unknown|none|none|spent",
        ),
    ]);
    assert!(!same(&s, &Quotient::from_state(&s), "Bank of Japan", "BoJ"));
    assert_quiet(&s);
}

fn link(s: &mut State, family: LinkFamily, src: EntityId, dst: EntityId) {
    let statement = s.statements.keys().next().unwrap().clone();
    let relation = match family {
        LinkFamily::PartOf => "part_of",
        LinkFamily::Contrasts => "contrasts",
        _ => "is_a",
    };
    apply(
        s,
        vec![Event::Link(Link {
            id: LinkId(format!("l_{relation}")),
            src,
            family,
            dst,
            label: relation.into(),
            statement,
        })],
    );
}

#[test]
fn part_of_vetoes_subsidiary_merge() {
    let rows = [
        (
            "Veridian sales were $9.0B in 2024.",
            "Veridian|sales|flow|2024|$9.0B|unknown|none|none|sales were",
        ),
        (
            "Veridian Store sales were $4.0B in 2024.",
            "Veridian Store|sales|flow|2024|$4.0B|unknown|none|none|sales were",
        ),
    ];
    let s = claims(&rows);
    let q = Quotient::from_state(&s);
    let (whole, part) = (entity_id(&s, "Veridian"), entity_id(&s, "Veridian Store"));
    assert_ne!(q.entity(&whole), q.entity(&part));
    assert_quiet(&s);

    // Names that would merge by key stay apart once the vault links them as whole and part.
    let rows = [
        (
            "The Veridian Retail Group (VRG) had sales of $9.0B in 2024.",
            "Veridian Retail Group|sales|flow|2024|$9.0B|unknown|none|none|had sales",
        ),
        (
            "VRG sales were $4.0B in 2024.",
            "VRG|sales|flow|2024|$4.0B|unknown|none|none|sales were",
        ),
        (
            "The Veridian Retail Group (VRG) spent $1M in 2024.",
            "Veridian Retail Group|spending|flow|2024|$1M|unknown|none|none|spent",
        ),
    ];
    for family in [LinkFamily::PartOf, LinkFamily::IsA, LinkFamily::Contrasts] {
        let mut s = claims(&rows);
        let (a, b) = (entity_id(&s, "Veridian Retail Group"), entity_id(&s, "VRG"));
        let q = Quotient::from_state(&s);
        assert_eq!(q.entity(&a), q.entity(&b));
        assert_eq!(horizon::numeric_conflicts(&s, None).len(), 1);
        link(&mut s, family, b.clone(), a.clone());
        let q = Quotient::from_state(&s);
        assert_ne!(q.entity(&a), q.entity(&b), "{family:?}");
        assert!(horizon::numeric_conflicts(&s, None).is_empty());
    }
}

#[test]
fn operator_names_n_minus_1_and_n_plus_1_stay_distinct() {
    assert_eq!(name_key("Vektor-G900"), name_key("Vektor G900"));
    assert_eq!(name_key("The Vektor G900"), name_key("vektor g900"));
    for (a, b) in [("N-1", "N+1"), ("C++", "C"), ("C#", "C"), ("C++", "C#")] {
        assert_ne!(name_key(a), name_key(b), "{a} {b}");
    }
    let s = claims(&[
        (
            "The N-1 margin was 5.0 GW in 2024.",
            "N-1|margin|stock|2024|5.0 GW|unknown|none|none|margin was",
        ),
        (
            "The N+1 margin was 4.0 GW in 2024.",
            "N+1|margin|stock|2024|4.0 GW|unknown|none|none|margin was",
        ),
        (
            "The N 1 bus carried 3.0 GW in 2024.",
            "N 1|margin|stock|2024|3.0 GW|unknown|none|none|bus carried",
        ),
        (
            "The Vektor-G900 margin was 5.0 GW in 2024.",
            "Vektor-G900|margin|stock|2024|5.0 GW|unknown|none|none|margin was",
        ),
        (
            "The Vektor G900 margin was 4.0 GW in 2024.",
            "Vektor G900|margin|stock|2024|4.0 GW|unknown|none|none|margin was",
        ),
    ]);
    let q = Quotient::from_state(&s);
    let of = |n: &str| q.entity(&entity_id(&s, n)).clone();
    assert_ne!(of("N-1"), of("N+1"));
    assert_ne!(of("N-1"), of("N 1"), "next to N+1 the hyphen is a minus");
    assert_eq!(of("Vektor-G900"), of("Vektor G900"));
    assert_eq!(horizon::numeric_conflicts(&s, None).len(), 1);
}

#[test]
fn numbers_filed_under_a_metric_name_move_to_their_subject() {
    let s = claims(&[
        (
            "Japan had a population of 124 million in 2024.",
            "Japan|population|stock|2024|124 million|unknown|none|none|population of",
        ),
        (
            "The nominal GDP of Japan was $4.2T in 2024.",
            "Nominal GDP of Japan|nominal GDP|flow|2024|$4.2T|unknown|none|none|nominal GDP",
        ),
        (
            "Japan reported nominal GDP of $4.9T in 2024.",
            "Japan|nominal GDP|flow|2024|$4.9T|unknown|none|none|nominal GDP",
        ),
    ]);
    let c = horizon::numeric_conflicts(&s, None);
    assert_eq!(c.len(), 1, "{c:?}");
    assert_eq!(c[0].entity_name, "Japan");
}

#[test]
fn ratio_decompose_change_verb_veto() {
    let s = claims(&[(
        "Spending was $5M in 2024.",
        "Land|spending|flow|2024|$5M|unknown|none|none|Spending",
    )]);
    let q = Quotient::from_state(&s);
    let metric = "Spending as % of GDP";
    let level = q
        .decompose(metric, None, "spending was 2.0% of GDP")
        .unwrap();
    assert_eq!(
        (level.numerator.as_str(), level.denominator.as_str()),
        ("Spending", "GDP")
    );
    for moved in [
        "spending rose by 0.5% of GDP",
        "spending fell 0.5% of GDP",
        "spending was cut by 0.5% of GDP",
        "spending was up 0.5% of GDP",
        "spending was 2.0% of GDP and 1.5% of output",
    ] {
        assert!(q.decompose(metric, None, moved).is_none(), "{moved}");
    }
    // `X to Y` is a ratio only when the record says what it divides by.
    let named = q.decompose("debt-to-GDP ratio", Some("GDP"), "it was 90%");
    assert_eq!(named.unwrap().numerator, "debt");
    assert!(
        q.decompose("debt-to-GDP ratio", None, "it was 90%")
            .is_none()
    );

    let s = claims(&[
        (
            "Spending was 2.0% of GDP in 2024.",
            "Land|spending as % of GDP|intensive|2024|2.0%|unknown|GDP|none|of GDP",
        ),
        (
            "Spending rose by 0.5% of GDP in 2024.",
            "Land|spending as % of GDP|intensive|2024|0.5%|unknown|GDP|none|of GDP",
        ),
    ]);
    assert_quiet(&s);
}

#[test]
fn ratio_decompose_entity_name_no_false_population_mismatch() {
    // Acme is an entity: "share of Acme" must not be read as the part's weight in a population.
    let mut s = claims(&[
        (
            "Acme had a defect rate of 10% in 2024.",
            "Acme|defect rate|intensive|2024|10%|unknown|none|none|defect rate",
        ),
        (
            "Acme North had a defect rate of 60% in 2024.",
            "Acme North|defect rate|intensive|2024|60%|unknown|none|none|defect rate",
        ),
        (
            "Acme North holds floor space as 50% of Acme in 2024.",
            "Acme North|floor space as % of Acme|intensive|2024|50%|unknown|none|none|of Acme",
        ),
    ]);
    let q = Quotient::from_state(&s);
    let d = q
        .decompose("floor space as % of Acme", None, "it was 50% of Acme")
        .unwrap();
    assert_eq!(d.denominator, "total Acme");
    assert!(
        q.decompose("share of Acme", None, "it was 50% of Acme")
            .is_none()
    );
    let (whole, part) = (entity_id(&s, "Acme"), entity_id(&s, "Acme North"));
    link(&mut s, LinkFamily::PartOf, part, whole);
    let h = conservation::necessary_holes(&s, None).unwrap();
    assert!(h.findings.is_empty(), "{:?}", h.findings);
}

// ───────────────────────── P6: bundles ─────────────────────────

const GROSS: (&str, &str) = (
    "Gross debt was 251.0% of GDP in 2024.",
    "Land|debt|intensive|2024|251.0%|gross|GDP|none|Gross debt",
);
const NET: (&str, &str) = (
    "Net debt was 154.0% of GDP in 2024.",
    "Land|debt|intensive|2024|154.0%|net|GDP|none|Net debt",
);

#[test]
fn tensions_never_shadowed_by_distinctions() {
    // The same two documents disagree about sales and use two bases for debt.
    let doc = |sales: &str, basis: &str, debt: &str| {
        let text = format!("In 2024 sales were {sales} and {basis} debt was {debt}.");
        let reply = format!(
            "C|1|asserted|unknown|{text}\n\
             M|Land|debt|stock|2024|{debt}|{basis}|none|none|{basis} debt\n\
             M|Land|sales|flow|2024|{sales}|unknown|none|none|sales were"
        );
        (text, reply)
    };
    let (a, ra) = doc("$5.0B", "gross", "$90B");
    let (b, rb) = doc("$4.0B", "net", "$60B");
    let s = vault(&[("a", &a, &ra), ("b", &b, &rb)]);
    let found = bundles(&s);
    assert_eq!(found.len(), 1, "one statement pair, one bundle: {found:?}");
    assert_eq!(found[0].kind, BundleKind::Tension);
    assert!(found[0].title.contains("sales"), "{}", found[0].title);

    // Under a tight budget and beyond the search cap, tensions are still the ones kept.
    let make = |i: usize, kind: BundleKind| {
        let side = |x: &str| BundleSide {
            statement: StatementId(format!("{kind:?}{i}{x}")),
            quote: "a quote of some length".into(),
            value: None,
        };
        let sides = vec![side("a"), side("b")];
        let b = WitnessBundle::new(
            format!("{kind:?} {i}"),
            sides,
            None,
            String::new(),
            String::new(),
        )
        .unwrap();
        match kind {
            BundleKind::Tension => b,
            BundleKind::Distinction => b.into_distinction(BTreeSet::from(["debt".into()])),
        }
    };
    let mut pool: Vec<WitnessBundle> = (0..600).map(|i| make(i, BundleKind::Distinction)).collect();
    pool.push(make(0, BundleKind::Tension));
    let r = compile_bundles(&pool, 100_000);
    assert_eq!(r.not_considered, 601 - 512);
    assert_eq!(r.chosen[0].kind, BundleKind::Tension);
    assert_eq!(r.chosen.len(), 1 + 3, "at most three distinctions");
    let one = compile_bundles(&pool, pool[600].tokens);
    assert_eq!(one.chosen.len(), 1);
    assert_eq!(one.chosen[0].kind, BundleKind::Tension);
    assert!(r.covered_pairs as f64 <= r.upper_bound + 1e-9);
}

#[test]
fn one_family_one_distinction_bundle() {
    let s = claims(&[
        GROSS,
        NET,
        (
            "Debt of the central government was 208.0% of GDP in 2024.",
            "Land|debt|intensive|2024|208.0%|central government|GDP|none|central government",
        ),
        (
            "Gross debt was 240.0% of GDP in 2023.",
            "Land|debt|intensive|2023|240.0%|gross|GDP|none|Gross debt",
        ),
        (
            "Net debt was 150.0% of GDP in 2023.",
            "Land|debt|intensive|2023|150.0%|net|GDP|none|Net debt",
        ),
    ]);
    let b = bundles(&s);
    assert_eq!(b.len(), 1, "{b:?}");
    assert_eq!(b[0].kind, BundleKind::Distinction);
    assert_eq!(b[0].sides.len(), 3);
    assert!(b[0].title.starts_with("Different scopes of Land debt"));
    assert!(b[0].title.ends_with("not a contradiction"));
    let sep = b[0].separator.as_ref().unwrap();
    assert_eq!(sep.field, "basis");
    assert_eq!(sep.stated.len(), 3);

    let two = bundles(&claims(&[GROSS, NET]));
    assert_eq!(two[0].title, "Two definitions of Land debt (2024, gross)");

    // One document that gives both numbers has told them apart itself.
    let text = format!("{} {}", GROSS.0, NET.0);
    let reply = format!(
        "C|1|asserted|unknown|{}\nM|{}\nC|2|asserted|unknown|{}\nM|{}",
        GROSS.0, GROSS.1, NET.0, NET.1
    );
    assert_quiet(&vault(&[("d", &text, &reply)]));
}

#[test]
fn two_instants_are_a_series_not_distinction() {
    let s = claims(&[
        (
            "Holdings were $556.8B at end-FY2024.",
            "Bank|holdings|stock|end-FY2024|$556.8B|unknown|none|none|Holdings",
        ),
        (
            "Holdings were $548.0B at end-CY2025.",
            "Bank|holdings|stock|end-CY2025|$548.0B|unknown|none|none|Holdings",
        ),
        (
            "Holdings were $530.0B at end-FY2025.",
            "Bank|holdings|stock|end-FY2025|$530.0B|unknown|none|none|Holdings",
        ),
    ]);
    assert_quiet(&s);
}

#[test]
fn instant_in_family_blocks_calendar_fork() {
    let fiscal = (
        "Holdings were $556.8B in FY2025.",
        "Bank|holdings|flow|FY2025|$556.8B|unknown|none|none|Holdings",
    );
    let civil = (
        "Holdings were $548.0B in 2025.",
        "Bank|holdings|flow|2025|$548.0B|unknown|none|none|Holdings",
    );
    assert_eq!(bundles(&claims(&[fiscal, civil])).len(), 1);
    let instant = (
        "Holdings were $530.0B at end-CY2024.",
        "Bank|holdings|stock|end-CY2024|$530.0B|unknown|none|none|Holdings",
    );
    assert_quiet(&claims(&[fiscal, civil, instant]));
}

#[test]
fn partial_retrieval_admits_no_distinction() {
    let s = claims(&[GROSS, NET]);
    let b = bundles(&s);
    let all = all_found(&s);
    let chosen = |q: &str, ranked: &[(String, String, String)]| {
        compile_packet(q, ranked.to_vec(), &b, 4000)
            .bundles
            .chosen
            .len()
    };
    assert_eq!(chosen("How high is the debt of Land?", &all), 1);
    assert_eq!(chosen("How high is the debt of Land?", &all[..1]), 0);
    assert_eq!(chosen("Who governs Land?", &all), 0, "another question");
    assert_eq!(chosen("the state of Land", &all), 0, "function words");
    let p = compile_packet("Who governs Land?", all, &b, 4000);
    assert_eq!(p.off_topic_bundles, 1);
}

/// A hand-made distinction with two valued sides.
fn distinction(field: &str, stated: [&str; 2]) -> WitnessBundle {
    let side = |id: &str, raw: &str, v: f64| BundleSide {
        statement: StatementId(id.into()),
        quote: format!("it was {raw}"),
        value: Some(BundleValue {
            raw: raw.into(),
            lo: v,
            hi: v,
            unit: "USD".into(),
        }),
    };
    WitnessBundle::new(
        "Two definitions of sales".into(),
        vec![side("a", "$9M", 9e6), side("b", "$4M", 4e6)],
        Some(Separator {
            field: field.into(),
            stated: stated.into_iter().map(str::to_owned).collect(),
        }),
        String::new(),
        String::new(),
    )
    .unwrap()
    .into_distinction(BTreeSet::from(["sales".into()]))
}

fn missing(draft: &str, b: &WitnessBundle) -> Vec<String> {
    let r = check_discharge(draft, std::slice::from_ref(b)).unwrap();
    r.undischarged.into_iter().flat_map(|u| u.missing).collect()
}

#[test]
fn nested_name_discharge_requires_both_sides() {
    let b = distinction("basis", ["Veridian", "Veridian Store"]);
    let lacks = |draft: &str| missing(draft, &b);
    assert_eq!(
        lacks("Veridian Store sold $9M, or $4M."),
        ["qualifier \"Veridian\""]
    );
    assert_eq!(
        lacks("Veridian Store sold $4M. Veridian Store also reports $9M."),
        ["qualifier \"Veridian\""],
        "every mention of the longer name is used up"
    );
    assert_eq!(
        lacks("The Store of Veridian sold $4M, and $9M."),
        ["qualifier \"Veridian\""]
    );
    assert_eq!(
        lacks("Veridian sold $9M, or $4M."),
        ["qualifier \"Veridian Store\""]
    );
    assert!(lacks("Veridian sold $9M; Veridian Store sold $4M.").is_empty());
    assert!(lacks("Veridian Store sold $4M of the $9M at Veridian.").is_empty());

    // In a tension the whole phrase is needed, and one mention still serves one side only.
    let mut b = distinction("basis", ["income", "operating income"]);
    b.kind = BundleKind::Tension;
    assert_eq!(
        missing("Operating income was $9M, or $4M.", &b),
        ["qualifier \"income\""]
    );
    assert!(missing("Operating income was $4M and income $9M.", &b).is_empty());

    // Words that both sides share need not be repeated, and a long name needs two of its own.
    let b = distinction(
        "per",
        [
            "sampled households in urban prefectures",
            "surveyed households",
        ],
    );
    assert!(missing("$9M per urban prefectures, $4M surveyed.", &b).is_empty());
    assert_eq!(missing("$9M per household, $4M surveyed.", &b).len(), 1);
}

#[test]
fn period_separators_match_by_period() {
    let b = distinction("period", ["2025", "FY2025"]);
    let lacks = |draft: &str| missing(draft, &b);
    assert!(lacks("$9M in fiscal 2025 but $4M in calendar 2025.").is_empty());
    assert!(lacks("$9M in FY25 but $4M in 2025.").is_empty());
    assert_eq!(lacks("$9M and $4M in fiscal 2025."), ["qualifier \"2025\""]);
    assert_eq!(lacks("$9M and $4M in 2025."), ["qualifier \"FY2025\""]);

    let r = check_discharge("$9M and $4M in 2025.", std::slice::from_ref(&b)).unwrap();
    let ask = pack::revision_request(&r);
    assert!(ask.starts_with(
        "Edit in place. Add at most one sentence per item. Do not restate the draft.\n"
    ));
    assert_eq!(ask.lines().count(), 2, "{ask}");
    let done = check_discharge("$9M in FY25, $4M in 2025.", std::slice::from_ref(&b)).unwrap();
    assert_eq!(pack::revision_request(&done), "");
}

#[test]
fn old_v30_packet_json_still_loads() {
    let old = r#"{"query":"q","budget":100,"reserved_for_relevance":50,"tokens_used":40,
        "relevant":[],"off_topic_bundles":0,"bundles":{"method":"greedy_by_density",
        "token_budget":50,"tokens_used":40,"covered_pairs":1,"upper_bound":1.0,
        "achieved_ratio":1.0,"left_out":[],"not_considered":0,"chosen":[{"id":"bnd_0",
        "title":"t","sides":[{"statement":"a","quote":"x"},{"statement":"b","quote":"y"}],
        "arithmetic":"","flips_if":"","tokens":40,"covers":["a|b"]}]}}"#;
    let p: Packet = serde_json::from_str(old).unwrap();
    assert_eq!(p.bundles.chosen[0].kind, BundleKind::Tension);
    let back = serde_json::to_value(&p).unwrap();
    assert_eq!(
        back,
        serde_json::from_str::<serde_json::Value>(old).unwrap()
    );

    let b = distinction("basis", ["gross", "net"]);
    let json = serde_json::to_string(&b).unwrap();
    assert!(json.contains(r#""kind":"distinction""#));
    assert_eq!(serde_json::from_str::<WitnessBundle>(&json).unwrap(), b);

    // The same holds for records: no note is written where v3.0 wrote none.
    let m = record(
        "Sales were $5.0B in 2025.",
        "C|1|asserted|unknown|Sales were $5.0B in 2025.\n\
         M|Corp|sales|flow|2025|$5.0B|unknown|none|none|Sales were",
    );
    assert!(!serde_json::to_string(&m).unwrap().contains("period_note"));
}

// ───────────────────────── P6: twins ─────────────────────────

#[test]
fn twins_fy_cy_swap_and_header_period_shift() {
    let score = |twin: &TwinWindow, before: &str, after: &str| {
        let base = OriginalReply {
            window_id: twin.window_id().into(),
            model: "m".into(),
            reply: before.into(),
        };
        let reply = TwinReply {
            twin,
            model: "m".into(),
            reply: after.into(),
        };
        evaluate_twins(&[base], &[reply]).sensitivity["m"][&twin.op()].clone()
    };
    let only = |text: &str, op: TwinOp| {
        let all = generate_twins("w", text, 50);
        assert_eq!(all, generate_twins("w", text, 50));
        all.into_iter().filter(|t| t.op() == op).collect::<Vec<_>>()
    };

    let text = "[1] Sales were $5.0B in FY2025.";
    let twins = only(text, TwinOp::FyCySwap);
    assert_eq!(twins.len(), 1);
    assert_eq!(twins[0].edit(), ("FY2025", "CY2025"));
    assert_eq!(twins[0].prompt_text(), "[1] Sales were $5.0B in CY2025.");
    let reply = |year: &str, p: &str| {
        format!(
            "C|1|asserted|unknown|Sales were $5.0B in {year}.\n\
             M|Corp|sales|flow|{p}|$5.0B|unknown|none|none|Sales"
        )
    };
    let before = reply("FY2025", "FY2025");
    // Calendar 2025 may be written without a label.
    assert_eq!(
        score(&twins[0], &before, &reply("CY2025", "2025")).reflected,
        1
    );
    assert_eq!(score(&twins[0], &before, &before).rubber_stamped, 1);
    assert_eq!(
        score(&twins[0], &before, &reply("CY2025", "FY2025")).rubber_stamped,
        1,
        "the claim follows the text but the record does not"
    );
    assert_eq!(score(&twins[0], &before, "").lost, 1);
    // Another mention of the year hides the answer, so there is no twin.
    assert!(
        only(
            "[1] Sales were $5.0B in FY2025, not $4.0B as in 2025.",
            TwinOp::FyCySwap
        )
        .is_empty()
    );

    let table = "[1] | Item | FY2023 | FY2024 |\n[2] |---|---|---|\n[3] | Sales | $4.0B | $5.0B |";
    let twins = only(table, TwinOp::HeaderPeriodShift);
    let edits: Vec<_> = twins.iter().map(TwinWindow::edit).collect();
    assert_eq!(edits, [("2023", "2022"), ("2024", "2025")]);
    let reply = |a: &str, b: &str| {
        format!(
            "C|3|asserted|unknown|Sales were $4.0B and $5.0B.\n\
             M|Corp|sales|flow|{a}|$4.0B|unknown|none|none|Sales\n\
             M|Corp|sales|flow|{b}|$5.0B|unknown|none|none|Sales"
        )
    };
    let before = reply("FY2023", "FY2024");
    let second = &twins[1];
    assert_eq!(
        score(second, &before, &reply("FY2023", "FY2025")).reflected,
        1
    );
    assert_eq!(score(second, &before, &before).rubber_stamped, 1);
    assert_eq!(
        score(second, &reply("FY2023", "unknown"), "").not_recorded,
        1
    );

    let section = "[1] # Filing\n[2] ## FY2024 Results\n[3] Sales were $5.0B.";
    let twins = only(section, TwinOp::HeaderPeriodShift);
    assert_eq!(twins.len(), 1);
    let reply = |p: &str| {
        format!(
            "C|3|asserted|unknown|Sales were $5.0B.\n\
             M|Corp|sales|flow|{p}|$5.0B|unknown|none|none|Sales"
        )
    };
    let r = score(&twins[0], &reply("FY2024"), &reply("FY2023"));
    assert_eq!((r.reflected, r.applicable), (1, 1));

    // A manifest with the new operators reads back unchanged.
    let m = TwinManifest::generate(
        vec![OriginalWindow {
            window_id: "w".into(),
            text: table.into(),
        }],
        50,
    );
    let json = serde_json::to_string(&m).unwrap();
    assert!(json.contains("header_period_shift"));
    assert_eq!(TwinManifest::from_json(&json).unwrap(), m);
}

// ───────────────────────── Rounding, unchanged ─────────────────────────

#[test]
fn undated_values_that_agree_within_rounding_are_quiet() {
    let s = claims(&[
        (
            "The module weighs 1.2 kg.",
            "Module|weight|stock|unknown|1.2 kg|unknown|none|none|weighs",
        ),
        (
            "The module weighs 1.23 kg.",
            "Module|weight|stock|unknown|1.23 kg|unknown|none|none|weighs",
        ),
    ]);
    assert_quiet(&s);
}

// ───────────────────────── Review round 2 ─────────────────────────

fn gauge(s: &State) -> GaugeReport {
    conservation::audit_gauge_graph(s, None)
}

/// Record of the line that holds `lit`, cited alone.
fn cited(text: &str, m: &str, lit: &str) -> Measurement {
    let spans = text::sentences(text);
    let (n, sp) = spans
        .iter()
        .enumerate()
        .find(|(_, sp)| text[sp.start as usize..sp.end as usize].contains(lit))
        .unwrap();
    let quote = &text[sp.start as usize..sp.end as usize];
    record(
        text,
        &format!("C|{}|asserted|unknown|{quote}\nM|{m}", n + 1),
    )
}

#[test]
fn stock_with_unit_per_and_different_dims_never_form_gauge_conflict() {
    let doc = |kind: &str, per: &str| {
        let text = "The slab live-load rating is 1,450 kg/m^2.\n\
                    The slab live-load rating equals 14.2 kN/m^2.";
        let reply = format!(
            "C|1|asserted|unknown|The slab live-load rating is 1,450 kg/m^2.\n\
             M|Slab|live-load rating|{kind}|unknown|1,450 kg/m^2|unknown|{per}|none|rating\n\
             C|2|asserted|unknown|The slab live-load rating equals 14.2 kN/m^2.\n\
             M|Slab|live-load rating|{kind}|unknown|14.2 kN/m^2|unknown|{per}|none|rating"
        );
        vault(&[("therm", text, &reply)])
    };
    // A unit is no quantity, whatever kind the record claims.
    for (kind, per) in [("stock", "m^2"), ("intensive", "m^2"), ("stock", "floor")] {
        let g = gauge(&doc(kind, per));
        assert!(g.conflicts.is_empty(), "{kind} per {per}: {g:?}");
        assert_eq!(g.ratio_edges, 0, "{kind} per {per}");
    }
    // Between two amounts nobody stated, the dimensions still have to agree.
    let g = gauge(&doc("intensive", "floor"));
    assert!(g.conflicts.is_empty(), "{g:?}");
    assert_eq!((g.ratio_edges, g.skipped_dimension), (1, 1), "{g:?}");
    // Real disagreement over one relation is still found.
    let load = |lit: &str| {
        (
            format!("In 2024 the load per floor was {lit}."),
            format!("Slab|load|intensive|2024|{lit}|unknown|floor|none|per floor"),
        )
    };
    let (a, b) = (load("1,450 kg"), load("900 kg"));
    let s = claims(&[(&a.0, &a.1), (&b.0, &b.1)]);
    assert_eq!(gauge(&s).conflicts.len(), 1);
}

#[test]
fn dimensions_are_checked_through_chains_of_unstated_amounts() {
    // load/floor in kg and floor/site in m^2 fix load/site, so a power there is refused.
    let s = claims(&[
        (
            "In 2024 the load per floor was 100 kg.",
            "Hall|load|intensive|2024|100 kg|unknown|floor|none|per floor",
        ),
        (
            "In 2024 the floor per site was 50 m^2.",
            "Hall|floor|intensive|2024|50 m^2|unknown|site|none|per site",
        ),
        (
            "In 2024 the load per site was 9 kW.",
            "Hall|load|intensive|2024|9 kW|unknown|site|none|per site",
        ),
    ]);
    let g = gauge(&s);
    assert_eq!(
        (g.conflicts.len(), g.betti1_full, g.skipped_dimension),
        (0, 0, 1),
        "{g:?}"
    );
}

#[test]
fn double_space_prose_never_fills_column_period() {
    let row = "Plant|capacity|stock|unknown|500 MW|unknown|none|none|Capacity";
    for text in [
        "In 2021 the plant opened.  It was small then.\n\
         Capacity is now 500 MW.  Output has doubled.",
        "In 2021 we opened  a small plant\nCapacity reached 500 MW  and output doubled",
        "Opened in 2021  and small then\nCapacity is 500 MW  and growing",
    ] {
        let m = cited(text, row, "500 MW");
        assert!(
            !matches!(via(&m), Some(PeriodVia::Column { .. })),
            "{text}: {m:?}"
        );
        assert_ne!(key(&m).as_deref(), Some("2021"), "{text}");
    }
    // Real headers are long, and abbreviate months.
    for header in [
        "Three months ended March 31, 2025",
        "As of Mar. 31, 2025",
        "FY2025 (audited)",
    ] {
        let text = format!(
            "Overview\n\n{:38}{header}\n{:38}500 MW\n",
            "(in megawatts, except per unit)", "Installed base"
        );
        let m = cited(&text, row, "500 MW");
        assert!(
            matches!(via(&m), Some(PeriodVia::Column { .. })),
            "{header}: {m:?}"
        );
    }
    let quarter = "Overview\n\n\
                   MW                Three months ended March 31, 2025\n\
                   Installed base               500 MW\n";
    assert_eq!(
        key(&cited(quarter, row, "500 MW")).as_deref(),
        Some("2025-03-31")
    );
    // A label of a few words next to its number is still a table row.
    let table = "Overview\n\n\
                 Item             2023        2024\n\
                 Installed base   400 MW      500 MW\n";
    let m = cited(table, row, "500 MW");
    assert_eq!(key(&m).as_deref(), Some("2024"));
}

const REVENUE: &str = "Corp|revenue|flow|FY2024|$5.0B|unknown|none|none|revenue was";

#[test]
fn wrapped_multiline_sentence_year_blocks_heading_grounding() {
    let doc = |body: &str| format!("# Report\n\n## FY2024 Results\n\n{body}");
    let after = doc("Segment revenue was $5.0B\nin 2023, amid weak handset demand.");
    let m = cited(&after, REVENUE, "$5.0B");
    assert!(!m.period_grounded, "{m:?}");
    let before = doc("In 2023, amid weak handset demand,\nsegment revenue was $5.0B");
    assert!(!cited(&before, REVENUE, "$5.0B").period_grounded);
    // A silent record next to such a date is undated, never timeless.
    let spec = "Plant|capacity|stock|unknown|500 MW|unknown|none|none|capacity";
    for body in [
        "The plant capacity was 500 MW\nin 2023, before the upgrade.",
        "In 2023, before the upgrade,\nthe plant capacity was 500 MW",
    ] {
        let text = format!("# Report\n\nOverview.\n\n{body}");
        assert_eq!(
            via(&cited(&text, spec, "500 MW")),
            Some(PeriodVia::Undated),
            "{body}"
        );
    }
    // Another paragraph has no say.
    let clean = doc("Segment revenue was $5.0B\namid weak demand.\n\nIn 2023 it was lower.");
    assert!(cited(&clean, REVENUE, "$5.0B").period_grounded);
}

#[test]
fn cjk_space_aligned_table_never_picks_wrong_column() {
    let text = "손익\n\n구분            2023  2024  2025\n영업이익(손실)   120   135   150\n";
    for (lit, right) in [("120", "2023"), ("135", "2024"), ("150", "2025")] {
        for stated in ["unknown", "2023", "2024", "2025"] {
            let row = format!("회사|영업이익|flow|{stated}|{lit}|unknown|none|none|영업이익");
            let m = cited(text, &row, lit);
            assert!(
                !m.period_grounded || key(&m).is_none() || key(&m).as_deref() == Some(right),
                "{lit} stated {stated}: {m:?}"
            );
            assert_ne!(via(&m), Some(PeriodVia::Atemporal), "a dated table");
        }
    }
}

#[test]
fn fiscal_variants_never_parse_as_civil() {
    let key = |t: &str| period::parse(t).map(|p| p.period.key());
    for (text, want) in [
        ("Fiscal Q3 2025", "FY2025-Q3"),
        ("fiscal third quarter 2025", "FY2025-Q3"),
        ("FYE 2025", "FY2025"),
        ("2025 fiscal year", "FY2025"),
        ("fiscal year ended 2025", "FY2025"),
        ("financial year 2025", "FY2025"),
        ("fiscal year-end 2025", "end-FY2025"),
        ("financial year-end 2025", "end-FY2025"),
        ("Calendar Q3 2025", "2025-07..2025-09"),
    ] {
        assert_eq!(key(text).as_deref(), Some(want), "{text}");
    }
    let civil = |t: &str| {
        period::date_tokens(t)
            .iter()
            .any(|t| t.period.cal() == period::Cal::Civil)
    };
    for text in [
        "in the 2025 fiscal year",
        "FY2024 and 2025",
        "FY2023, 2024 and 2025",
        "FY2024 to 2025",
        "the 2024 and 2025 fiscal years",
        "FYE 2025",
        "FYE March 2025",
    ] {
        assert!(!civil(text), "{text}: {:?}", period::date_tokens(text));
        assert!(period::mentions_date(text), "{text}");
    }
    assert!(
        civil("Financial Q3 2025 results"),
        "no year is called financial"
    );
    // The label does not reach into another clause.
    assert!(civil("Sales rose in FY2024. In 2025 they fell."));

    // `Q|year|FY2025` keeps a statement out of calendar 2025.
    let with_year = |years: [&str; 2]| {
        let mut s = State::default();
        let mut events = vec![Event::Entity(Entity {
            id: EntityId("Corp".into()),
            name: "Corp".into(),
            kind: "org".into(),
            context: None,
            aliases: vec![],
            external_ids: BTreeMap::new(),
        })];
        for (i, (year, value)) in years.iter().zip(["$5.0B", "$4.0B"]).enumerate() {
            events.push(Event::Statement(Statement {
                id: StatementId(format!("s{i}")),
                basis: Basis::Reported,
                modality: Modality::Asserted,
                text: format!("Corp sales were {value}."),
                speaker: None,
                qualifiers: BTreeMap::from([
                    ("metric".into(), "sales".into()),
                    ("year".into(), (*year).into()),
                ]),
                valid_from: None,
                valid_to: None,
                evidence: vec![],
                support_sets: vec![],
            }));
        }
        apply(&mut s, events);
        horizon::numeric_conflicts(&s, None).len()
    };
    assert_eq!(with_year(["FY2025", "2025"]), 0);
    assert_eq!(with_year(["FY2025", "2024"]), 0);
    assert_eq!(with_year(["FY2024/25", "2025"]), 0);
    assert_eq!(with_year(["FY2025", "fiscal 2025"]), 1);
    assert_eq!(with_year(["CY2025", "2025"]), 1);
    assert_eq!(with_year(["2024", "2025"]), 0);
}

#[test]
fn comparison_operators_and_signs_stay_distinct_in_quotient() {
    for (a, b) in [
        ("Adults <65", "Adults ≥65"),
        ("Adults <65", "Adults >65"),
        ("Adults ≤65", "Adults <65"),
        ("Adults <65", "Adults 65"),
        ("Top 10%", "Top 10"),
        ("-40°C", "40°C"),
        ("output at -40°C", "output at 40°C"),
        ("+40°C", "-40°C"),
    ] {
        assert_ne!(name_key(a), name_key(b), "{a} / {b}");
    }
    for (a, b) in [
        ("Adults < 65", "Adults <65"),
        ("Adults >= 65", "adults ≥65"),
        ("Top 10 %", "top 10%"),
        ("−40°C", "-40°C"),
        ("Vektor-G900", "Vektor G900"),
        ("A -> B", "A B"),
        ("A -> 5", "A 5"),
        ("Vektor -G900", "Vektor G900"),
    ] {
        assert_eq!(name_key(a), name_key(b), "{a} / {b}");
    }
    let s = claims(&[
        (
            "In 2024 uptake in adults <65 was 30%.",
            "Adults <65|uptake|intensive|2024|30%|unknown|none|none|uptake",
        ),
        (
            "In 2024 uptake in adults ≥65 was 70%.",
            "Adults ≥65|uptake|intensive|2024|70%|unknown|none|none|uptake",
        ),
    ]);
    assert_quiet(&s);
}

#[test]
fn best_single_bundle_leaves_no_room_for_distinctions_before_tensions() {
    let make = |id: &str, n: usize, len: usize| {
        let sides = (0..n)
            .map(|i| BundleSide {
                statement: StatementId(format!("{id}{i}")),
                quote: "q".repeat(len),
                value: None,
            })
            .collect();
        WitnessBundle::new(id.into(), sides, None, String::new(), String::new()).unwrap()
    };
    // `small` wins on density but blocks `big`; with `big` chosen, `small` still has to fit
    // before any distinction may take the rest.
    let big = make("big", 7, 700);
    let small: Vec<_> = (0..3).map(|i| make(&format!("small{i}"), 2, 1)).collect();
    let term = make("term", 2, 1).into_distinction(BTreeSet::from(["x".into()]));
    let mut pool = small.clone();
    pool.extend([big.clone(), term]);
    let budget = big.tokens + small[0].tokens;
    let r = compile_bundles(&pool, budget);
    assert_eq!(r.method, "best_single_bundle");
    assert_eq!(r.chosen.len(), 2, "{:?}", r.left_out);
    assert!(r.chosen.iter().all(|b| b.kind == BundleKind::Tension));
    assert!(r.tokens_used <= budget && r.covered_pairs as f64 <= r.upper_bound + 1e-9);
}

#[test]
fn undated_changes_are_not_timeless_specifications() {
    let up = |lit: &str| {
        (
            format!("Shipments were up {lit} year over year."),
            format!("Corp|shipments|intensive|unknown|{lit}|unknown|none|none|up"),
        )
    };
    let (a, b) = (up("12%"), up("8%"));
    assert_quiet(&claims(&[(&a.0, &a.1), (&b.0, &b.1)]));
    // `up to` is a limit, and limits are specifications.
    let limit = |lit: &str| {
        (
            format!("The module draws up to {lit}."),
            format!("Module|power draw|stock|unknown|{lit}|unknown|none|none|draws up to"),
        )
    };
    let (a, b) = (limit("700 W"), limit("900 W"));
    let s = claims(&[(&a.0, &a.1), (&b.0, &b.1)]);
    assert_eq!(horizon::numeric_conflicts(&s, None).len(), 1);
}

#[test]
fn a_currency_code_belongs_to_one_number() {
    let read = |t: &str| -> Vec<(f64, String, String)> {
        units::extract_measures_spanned(t)
            .into_iter()
            .map(|m| (m.value, m.unit, m.raw))
            .collect()
    };
    let of = |v: f64, u: &str, r: &str| (v, u.to_owned(), r.to_owned());
    assert_eq!(
        read("It paid 100 USD 200 EUR."),
        [of(100.0, "USD", "100 USD"), of(200.0, "EUR", "200 EUR")]
    );
    let paid = read("It paid 5 million USD 3 years ago.");
    assert_eq!(paid[0], of(5e6, "USD", "5 million USD"));
    assert!(paid[1..].iter().all(|m| m.1 != "USD"), "{paid:?}");
    // A year in front does not take the code away from the amount.
    assert_eq!(
        read("In 2024 USD 5.0B was paid."),
        [of(5e9, "USD", "USD 5.0B")]
    );

    assert_eq!(
        read("Net flow was -JPY 5.7T."),
        [of(-5.7e12, "JPY", "-JPY 5.7T")]
    );
    assert_eq!(
        read("Net flow was JPY -5.7T."),
        [of(-5.7e12, "JPY", "JPY -5.7T")]
    );
    assert_eq!(read("A range of 3-JPY 5.7T")[0].0, 5.7e12);
    for pair in [
        "USD-JPY 157.0",
        "USD JPY 157.0",
        "USD/JPY 157.0",
        "USDJPY 157.0",
    ] {
        assert!(read(pair).iter().all(|m| m.1 != "JPY"), "{pair}");
        let parsed = units::parse_measure(pair);
        assert!(
            !matches!(&parsed, Ok(CellValue::Measure { unit: Some(u), .. }) if u == "JPY"),
            "{pair}: {parsed:?}"
        );
    }
}

#[test]
fn quarantine_removes_one_source_and_keeps_the_others() {
    let table = "Yield by stage.\nStage one reaches 100.0%.\nStage two reaches 97.4%.";
    let reply = "C|2|asserted|unknown|Stage one reaches 100.0%.\n\
                 M|Chip|yield|intensive|unknown|100.0%|unknown|none|none|reaches\n\
                 C|3|asserted|unknown|Stage two reaches 97.4%.\n\
                 M|Chip|yield|intensive|unknown|97.4%|unknown|none|none|reaches";
    let b = "The chip has a yield of 91.0%.";
    let c = "The chip has a yield of 85.0%.";
    let one = |t: &str, lit: &str| {
        format!(
            "C|1|asserted|unknown|{t}\nM|Chip|yield|intensive|unknown|{lit}|unknown|none|none|yield"
        )
    };
    let s = vault(&[
        ("a", table, reply),
        ("b", b, &one(b, "91.0%")),
        ("c", c, &one(c, "85.0%")),
    ]);
    let found = horizon::numeric_conflicts(&s, None);
    assert_eq!(found.len(), 1, "{found:?}");
    let sources: BTreeSet<&str> = [&found[0].a, &found[0].b]
        .into_iter()
        .flat_map(|id| &s.statements[id].evidence)
        .map(|e| e.source.0.as_str())
        .collect();
    assert_eq!(sources, BTreeSet::from(["b", "c"]));
    assert_eq!(gauge(&s).skipped_underkeyed, 2);
    assert_eq!(bundles(&s).len(), 1);

    // Two rows under one dated column, with the row label lost.
    let dated = "# Filing\n\nYield\n\n\
                 | Stage | 2023 | 2024 |\n|---|---|---|\n\
                 | one | 98.0% | 99.0% |\n| two | 90.0% | 95.0% |\n";
    let n = |lit: &str| {
        1 + text::sentences(dated)
            .iter()
            .position(|sp| dated[sp.start as usize..sp.end as usize].contains(lit))
            .unwrap()
    };
    let row = |lit: &str| {
        format!(
            "C|{}|asserted|unknown|Yield was {lit}\n\
             M|Chip|yield|intensive|2024|{lit}|unknown|none|none|Yield\n",
            n(lit)
        )
    };
    let reply = row("99.0%") + &row("95.0%");
    let s = vault(&[("t", dated, &reply)]);
    assert_quiet(&s);
    assert_eq!(gauge(&s).skipped_underkeyed, 2);
    // The same two values written as sentences with their dates contradict each other.
    let s = claims(&[
        (
            "The yield was 99.0% in 2024.",
            "Chip|yield|intensive|2024|99.0%|unknown|none|none|yield",
        ),
        (
            "The yield was 95.0% in 2024.",
            "Chip|yield|intensive|2024|95.0%|unknown|none|none|yield",
        ),
    ]);
    assert_eq!(horizon::numeric_conflicts(&s, None).len(), 1);
}

#[test]
fn one_definition_does_not_reach_other_documents() {
    let same = |s: &State, a: &str, b: &str| {
        let q = Quotient::from_state(s);
        q.entity(&entity_id(s, a)) == q.entity(&entity_id(s, b))
    };
    let defines = (
        "The Energy Partnership (EP) held assets of $5.0B in 2024.",
        "Energy Partnership|assets|stock|2024|$5.0B|unknown|none|none|assets",
    );
    let bare = (
        "EP assets were $4.0B in 2024.",
        "EP|assets|stock|2024|$4.0B|unknown|none|none|assets",
    );
    // One document defines EP and another uses it without saying what it means.
    let s = claims(&[defines, bare]);
    assert!(!same(&s, "Energy Partnership", "EP"));
    assert_quiet(&s);
    // The reader of EP writes the long form itself.
    let s = claims(&[
        defines,
        (
            "EP, the Energy Partnership, had assets of $4.0B in 2024.",
            "EP|assets|stock|2024|$4.0B|unknown|none|none|assets",
        ),
    ]);
    assert!(same(&s, "Energy Partnership", "EP"));
    // Two independent definitions carry it everywhere.
    let s = claims(&[
        defines,
        bare,
        (
            "The Energy Partnership (EP) spent $1M in 2024.",
            "Energy Partnership|spending|flow|2024|$1M|unknown|none|none|spent",
        ),
    ]);
    assert!(same(&s, "Energy Partnership", "EP"));
    assert_eq!(horizon::numeric_conflicts(&s, None).len(), 1);

    // EPS is no plural of EP, whichever of the two is defined.
    let s = claims(&[
        defines,
        (
            "The Energy Partnership (EP) spent $1M in 2024.",
            "Energy Partnership|spending|flow|2024|$1M|unknown|none|none|spent",
        ),
        (
            "EPS assets were $3.0B in 2024.",
            "EPS|assets|stock|2024|$3.0B|unknown|none|none|assets",
        ),
    ]);
    assert!(!same(&s, "Energy Partnership", "EPS"));
    assert_ne!(
        Quotient::from_state(&s).key("EPS"),
        Quotient::from_state(&s).key("EP")
    );
    assert_quiet(&s);
    // Spelling of one acronym is as in v3.0: GDP and gdp are one metric.
    let q = Quotient::from_state(&s);
    assert_eq!(q.key("nominal GDP"), q.key("nominal gdp"));
    assert_eq!(q.key("EP output"), q.key("Energy Partnership output"));
}

#[test]
fn relative_time_blocks_heading_grounding() {
    for tail in [
        "in the prior year",
        "in the previous year",
        "last year",
        "a year earlier",
        "next year",
        "in the following year",
        "in the prior-year period",
    ] {
        let text = format!("# Report\n\n## FY2024 Results\n\nSegment revenue was $5.0B {tail}.");
        let m = cited(&text, REVENUE, "$5.0B");
        assert!(!m.period_grounded, "{tail}: {m:?}");
        let spec = "Plant|capacity|stock|unknown|500 MW|unknown|none|none|capacity";
        let text = format!("The plant capacity was 500 MW {tail}.");
        assert_eq!(
            via(&cited(&text, spec, "500 MW")),
            Some(PeriodVia::Undated),
            "{tail}"
        );
    }
    let plain = "# Report\n\n## FY2024 Results\n\nSegment revenue was $5.0B for the year.";
    assert!(cited(plain, REVENUE, "$5.0B").period_grounded);
}

/// A claim that cites the header and a data row together.
fn spanning(text: &str, stated: &str, lit: &str) -> Measurement {
    let spans = text::sentences(text);
    let at = |w: &str| {
        1 + spans
            .iter()
            .position(|sp| text[sp.start as usize..sp.end as usize].contains(w))
            .unwrap()
    };
    record(
        text,
        &format!(
            "C|{}-{}|asserted|unknown|Sales were {lit}\n\
             M|Corp|sales|flow|{stated}|{lit}|unknown|none|none|Sales",
            at("Item"),
            at(lit)
        ),
    )
}

#[test]
fn a_quote_with_a_header_never_grounds_an_unresolved_column() {
    // The number stands under `Total`, or in a row with a cell more than the header.
    let total = "Data\n\n| Item | FY2023 | Total |\n|---|---|---|\n| Sales | $4.0B | $9.0B |\n";
    let ragged =
        "Data\n\n| Item | FY2023 | FY2024 |\n|---|---|---|\n| Sales | net | $4.0B | $9.0B |\n";
    let shifted = "Data\n\n항목명칭구분      2023  2024\nItem sales     $4.0B      $9.0B\n";
    for (text, year) in [
        (total, "FY2023"),
        (ragged, "FY2023"),
        (ragged, "FY2024"),
        (shifted, "2023"),
    ] {
        let m = if text == shifted {
            let n = text::sentences(text).len();
            record(
                text,
                &format!(
                    "C|{}-{n}|asserted|unknown|Sales were $9.0B\n\
                     M|Corp|sales|flow|{year}|$9.0B|unknown|none|none|sales",
                    n - 1
                ),
            )
        } else {
            spanning(text, year, "$9.0B")
        };
        assert!(!m.period_grounded, "{year}: {m:?}");
    }
    // A column that resolves is still read through the same kind of quote.
    let m = spanning(total, "FY2023", "$4.0B");
    assert!(m.period_grounded, "{m:?}");
}

#[test]
fn decimals_and_percentages_are_not_years() {
    for text in ["2450.08", "FY 12.5%", "FY 12%", "FY25.5"] {
        assert!(period::date_tokens(text).is_empty(), "{text}");
        assert!(period::parse(text).is_none(), "{text}");
    }
    let key = |t: &str| period::parse(t).map(|p| p.period.key());
    assert_eq!(key("2024.08").as_deref(), Some("2024-08"));
    assert_eq!(key("2024.08.15").as_deref(), Some("2024-08-15"));
    assert_eq!(key("FY 12").as_deref(), Some("FY2012"));
}

#[test]
fn a_claim_is_cited_by_its_whole_id() {
    let side = |id: &str| BundleSide {
        statement: StatementId(id.into()),
        quote: format!("words of {id} that the draft does not repeat"),
        value: None,
    };
    let b = WitnessBundle::new(
        "Recorded contradiction".into(),
        vec![side("d1_s1"), side("d1_s2")],
        None,
        String::new(),
        String::new(),
    )
    .unwrap();
    assert!(missing("One says so [d1_s1], one denies it (d1_s2).", &b).is_empty());
    assert_eq!(missing("See [d1_s12] and [d1_s2].", &b), ["claim [d1_s1]"]);
    assert_eq!(missing("See [xd1_s1] and d1_s2.", &b), ["claim [d1_s1]"]);
}

#[test]
fn more_change_words_veto_a_level() {
    for text in [
        "margin improved 0.5% of sales",
        "margin was lifted by 0.5% of sales",
        "a further 0.5% of sales",
        "margin was 0.5% of sales higher",
    ] {
        assert!(onto_core::quotient::states_change(text), "{text}");
    }
}
