//! Wave A exercises the public parser, state fold, analysis and page, including refused inputs.
#![forbid(unsafe_code)]

use onto_core::{
    conservation, extract,
    gates::Gate,
    model::*,
    rat::{BoxQ, Rat},
    state,
    store::sha256_hex,
    text,
    vantage::{self, VantageRequest},
};
use std::collections::BTreeMap;

fn source(id: &str, body: &str) -> Source {
    let digest = sha256_hex(body.as_bytes());
    Source {
        id: SourceId(id.into()),
        origin: Origin::File,
        uri: format!("file:///{id}"),
        title: id.into(),
        published: None,
        retrieved_at: Ts(0),
        raw_sha256: digest.clone(),
        text_sha256: digest,
        extractor: "test".into(),
        supersedes: None,
    }
}

fn insert(s: &mut State, src: &Source, body: &str, id: &str, reply: &str) {
    let (mut events, bad) = extract::parse_lines(reply, &text::sentences(body), src, body, id);
    assert!(bad.is_empty(), "{bad:?}");
    if !s.sources.contains_key(&src.id) {
        events.insert(0, Event::Source(src.clone()));
    }
    for ev in &mut events {
        if let Event::Measurement(m) = ev {
            m.lineage = Some(id.into());
        }
    }
    state::apply(
        s,
        &Batch {
            v: LEDGER_VERSION,
            id: BatchId(id.into()),
            at: Ts(1),
            actor: Actor::Human,
            events,
        },
    )
    .unwrap();
}

#[test]
fn same_support_is_one_open_gate_and_a_real_answer_is_json_only() {
    let mut s = State::default();
    let body = "Transfer requires regulator consent.\nThe regulator refused consent.";
    let src = source("doc", body);
    let texts = BTreeMap::from([(src.id.clone(), body.to_owned())]);
    let reply = "C|1|asserted|unknown|Transfer requires regulator consent.\nH|all|transfer|sale|if regulator consent";
    for id in ["first", "second"] {
        insert(&mut s, &src, body, id, reply);
        let statement = StatementId(format!("{id}_s1"));
        let span = s.statements[&statement].evidence[0].span;
        s.observations.insert(
            statement,
            Observation {
                observer_id: id.into(),
                model_family: id.into(),
                source: src.id.clone(),
                span,
                span_hash: sha256_hex(&body.as_bytes()[span.start as usize..span.end as usize]),
                measurements: Vec::new(),
                batch: BatchId(id.into()),
            },
        );
    }
    let view = vantage::compute(&s, &texts, VantageRequest::default()).unwrap();
    assert!(matches!(view.gates.as_slice(), [Gate::Open { .. }]));
    let origins = view.condition_origins.values().next().unwrap();
    assert_eq!(origins.len(), 2);
    for id in ["first", "second"] {
        assert!(origins[&StatementId(format!("{id}_s1"))].contains(id));
    }
    let covered = vantage::compute(
        &s,
        &texts,
        VantageRequest {
            complement: Some("[second_s1]"),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(covered.silent && covered.omitted_as_covered > 0);
    assert!(!view.silent && view.markdown().contains("Open"));
    insert(
        &mut s,
        &src,
        body,
        "third",
        "C|2|asserted|unknown|The regulator refused consent.",
    );
    let view = vantage::compute(&s, &texts, VantageRequest::default()).unwrap();
    assert!(matches!(view.gates.as_slice(), [Gate::Addressed{by,..}] if by.len()==1));
    assert!(view.silent && view.markdown().is_empty());
    assert!(serde_json::to_string(&view).unwrap().contains("addressed"));
}

#[test]
fn a_longer_citation_and_a_reprinted_condition_do_not_answer_themselves() {
    let rule = "The transfer of the remaining assets after closing requires regulator consent.";
    let rest = "A detailed timetable will follow the annual review of all outstanding commitments.";
    let body = format!("{rule}\n{rest}");
    let copy = format!("Updated: {rule}");
    let mut s = State::default();
    let original = source("original", &body);
    let reprint = source("reprint", &copy);
    let instruction = "H|all|transfer|sale|if regulator consent";
    insert(
        &mut s,
        &original,
        &body,
        "first",
        &format!("C|1|asserted|unknown|{rule}\n{instruction}"),
    );
    // This longer window does not have enough shared shingles. Its byte
    // range alone disqualifies it as an independent response.
    insert(
        &mut s,
        &original,
        &body,
        "wide",
        "C|1-2|asserted|unknown|The regulator consent rule and timetable were reported.",
    );
    // The additional word defeats exact normalized equality, and these
    // are different sources. Five-word overlap joins the two spellings.
    insert(
        &mut s,
        &reprint,
        &copy,
        "other",
        &format!("C|1|asserted|unknown|{copy}\n{instruction}"),
    );
    let texts = BTreeMap::from([(original.id, body), (reprint.id, copy)]);
    let view = vantage::compute(&s, &texts, VantageRequest::default()).unwrap();
    assert!(
        matches!(view.gates.as_slice(), [Gate::Open { .. }]),
        "{:?}",
        view.gates
    );
    assert_eq!(view.condition_origins.values().next().unwrap().len(), 2);
}

#[test]
fn prose_filter_is_symmetric_and_numbers_outrank_earlier_samples() {
    let body = ",\n.\n======\n------\nSource-URL: https://example.org/path\n| Description | Quantity |\n|---|---|\n| A | 25 kg |\n허가 조건이 남았다.\nData remain pending.\nAn additional statement.\nOne more statement.\nAnother introduction.\nThe overview continues.\n값 ≥ 9 kg.";
    let src = source("doc", body);
    let mut s = State::default();
    insert(
        &mut s,
        &src,
        body,
        "a",
        "C|1|asserted|unknown|This fragment was quoted.",
    );
    let texts = BTreeMap::from([(src.id.clone(), body.to_owned())]);
    let v = vantage::compute(&s, &texts, VantageRequest::default()).unwrap();
    let c = &v.radar.sentence_census;
    assert_eq!((c.total, c.covered, c.uncovered), (8, 0, 8), "{c:?}");
    assert!(
        c.uncovered_samples[0].1.contains("25 kg") && c.uncovered_samples[1].1.contains("9 kg")
    );
    assert!(v.silent && v.markdown().is_empty() && v.tokens_used == 0);
}

#[test]
fn conservation_marks_each_phase_once_without_changing_evidence() {
    let mut s = State::default();
    let mut texts = BTreeMap::new();
    for (id, name, value) in [("a", "Alpha", 25), ("b", "Beta", 45), ("c", "Alpha", 27)] {
        let body = format!("{name} measured {value} kg in 2025.");
        let src = source(id, &body);
        insert(
            &mut s,
            &src,
            &body,
            id,
            &format!(
                "C|1|asserted|unknown|{body}\nM|{name}|mass|stock|2025|{value} kg|none|none|none|measured"
            ),
        );
        texts.insert(src.id, body);
    }
    let mut phases = Vec::new();
    let r = conservation::conserve_profiled(&s, None, &texts, |p| phases.push(p)).unwrap();
    assert_eq!(
        phases,
        ["census_grade", "quotient", "gauge", "balance", "horizon"]
    );
    assert_eq!(r.near.blocker_counts.get("entity_split"), None);
    assert_eq!(r.gauge.conflicts.len(), 1);
    assert_eq!(r.gauge.conflicts[0].assumption_cost, 0);
    assert_eq!(
        serde_json::to_vec(&r).unwrap(),
        serde_json::to_vec(&conservation::conserve(&s, None, &texts).unwrap()).unwrap()
    );
}

fn read(raw: &str, kind: &str, metric: &str) -> Option<Measurement> {
    let body = format!("Alpha reported {raw} overall.");
    let src = source("x", &body);
    let sentences = text::sentences(&body);
    let reply = format!(
        "C|1-{}|asserted|unknown|{body}\nM|Alpha|{metric}|{kind}|unknown|{raw}|none|none|none|reported",
        sentences.len()
    );
    let (events, _, stats) = extract::parse_lines_with_stats(&reply, &sentences, &src, &body, "x");
    assert_eq!(stats.emitted_m, 1);
    assert!(stats.stored_m <= 1);
    events.into_iter().find_map(|e| {
        if let Event::Measurement(m) = e {
            Some(m)
        } else {
            None
        }
    })
}

#[test]
fn primary_quantity_preserves_count_share_and_denominator() {
    for (raw, kind, value, unit, per) in [
        ("60/315 (19.0%)", "intensive", 19.0, "%", Some("315")),
        ("170 (54.0%)", "stock", 170., "1", None),
        ("58.4% (184/315)", "intensive", 58.4, "%", Some("315")),
        ("N = 640", "stock", 640., "1", None),
        ("n = 84", "stock", 84., "1", None),
        (
            "GBP 8,400 per 28-day cycle",
            "intensive",
            8400.,
            "GBP",
            Some("28-day cycle"),
        ),
        (
            "USD 21,000 per 28-day pack",
            "intensive",
            21000.,
            "USD",
            Some("28-day pack"),
        ),
        (
            "GBP 100.00 per 80 mg tablet",
            "intensive",
            100.,
            "GBP",
            Some("80 mg tablet"),
        ),
        (
            "GBP 3,696 discount per cycle",
            "intensive",
            3696.,
            "GBP",
            Some("cycle"),
        ),
    ] {
        let m = read(raw, kind, "level").unwrap_or_else(|| panic!("{raw}"));
        assert_eq!(
            (m.lo, m.hi, m.unit.as_str(), m.per_denominator.as_deref()),
            (value, value, unit, per),
            "{raw}"
        );
        assert_eq!(m.raw, raw);
        assert!(BoxQ::measurement(&m, &m.unit, false).is_ok(), "{raw}");
    }
}

#[test]
fn product_and_scientific_keep_written_precision() {
    for (raw, value, unit) in [
        ("100.0 MW x 2.00 h = 200.0 MWh AC", 200., "MWh"),
        ("125.0 MVA x 0.95 = 118.75 MW AC", 118.75, "MW"),
        ("1.2e6", 1200000., "1"),
        ("3.4 × 10^5", 340000., "1"),
        ("2.4-fold", 2.4, "1"),
    ] {
        let m = read(raw, "intensive", "level").unwrap_or_else(|| panic!("{raw}"));
        assert_eq!((m.lo, m.unit.as_str()), (value, unit), "{raw}");
        let b = BoxQ::measurement(&m, unit, false).unwrap();
        if unit == "1" && value > 1000. {
            assert_eq!(
                b.width().unwrap(),
                Rat::integer(if value > 1e6 { 100000 } else { 10000 })
            );
        }
    }
    for (raw, n) in [("Zero", 0), ("Three", 3), ("Fourteen", 14)] {
        let m = read(raw, "stock", "event count").unwrap();
        assert_eq!(
            BoxQ::measurement(&m, "1", false).unwrap(),
            BoxQ::point(Rat::integer(n))
        );
        assert!(read(raw, "intensive", "level").is_none());
    }
}

#[test]
fn recovery_never_steals_a_scale_unit_sign_or_neighbor() {
    for raw in [
        "RH 50%",
        "PD-L1 1-49%",
        "€12 Mio",
        "5% points",
        "3.4 × 10^9999",
        "3 kg x 2 h = 6 kg",
        "3 kg x 2 = 9 kg",
        "1.2e999",
        "3 kg + 5 kg",
        "2.4-fold to 8",
    ] {
        assert!(read(raw, "intensive", "level").is_none(), "{raw}");
    }
    assert!(!extract::contains_bounded_literal("15%", "5%"));
    assert!(!extract::contains_bounded_literal("Target: —500M", "-500M"));
}

#[test]
fn shared_quotes_keep_every_reading_and_never_outvote_dissent() {
    let mut s = State::default();
    let mut texts = BTreeMap::new();
    for (doc, value, observers) in [
        ("left", 25, &["a", "b", "c"][..]),
        ("right", 27, &["d"][..]),
    ] {
        let body = format!("Alpha measured {value} kg in 2025.");
        let src = source(doc, &body);
        let reply = format!(
            "C|1|asserted|unknown|{body}\nM|Alpha|mass|stock|2025|{value} kg|none|none|none|measured"
        );
        for id in observers {
            insert(&mut s, &src, &body, id, &reply);
        }
        texts.insert(src.id, body);
    }
    let r = conservation::conserve(&s, None, &texts).unwrap();
    assert_eq!(r.text.measurements, 4);
    let partition = r
        .slot_pressure
        .iter()
        .find(|p| p.values.len() == 2)
        .expect("two different values");
    let copies = &partition.values[0];
    assert_eq!(copies.statements.len(), 3);
    assert_eq!(copies.measurements.len(), 3);
    assert_eq!(
        copies.origins.as_slice(),
        std::slice::from_ref(&copies.statements)
    );
    assert_eq!(
        copies
            .measurements
            .iter()
            .map(|id| s.measurements[id].lineage.as_deref().unwrap())
            .collect::<std::collections::BTreeSet<_>>(),
        std::collections::BTreeSet::from(["a", "b", "c"])
    );
    assert!(r.gauge.conflicts.iter().any(|hit| hit.assumption_cost == 0));
}

#[test]
fn a_cardinal_requires_a_printed_count_and_cannot_lose_a_scale() {
    for (body, raw, metric, ok) in [
        ("Three items remain.", "Three", "items", true),
        (
            "Fourteen randomized subjects remain.",
            "Fourteen randomized subjects",
            "subjects",
            true,
        ),
        ("Three million items remain.", "Three", "item count", false),
        (
            "Three-fold growth was reported.",
            "Three",
            "event count",
            false,
        ),
        ("Zero interest was charged.", "Zero", "status", false),
        ("One to three items remain.", "One", "item count", false),
        ("Three kg were reported.", "Three", "item count", false),
        (
            "Three sets and Three items remain.",
            "Three",
            "item count",
            false,
        ),
    ] {
        let src = source("a", body);
        let reply = format!(
            "C|1|asserted|unknown|{body}\nM|Alpha|{metric}|stock|unknown|{raw}|none|none|none|reported"
        );
        let (_, _, stats) =
            extract::parse_lines_with_stats(&reply, &text::sentences(body), &src, body, "x");
        assert_eq!(stats.stored_m, usize::from(ok), "{body}");
    }
}

#[test]
fn explicit_metric_mass_and_duration_words_have_exact_scales() {
    for (raw, unit, canonical) in [
        ("30.00 metric tonnes", "t", 30000),
        ("4-hour", "hour", 14400),
        ("2.0-hr", "hr", 7200),
        ("28-day", "day", 2419200),
    ] {
        let m = read(raw, "stock", "amount").unwrap_or_else(|| panic!("{raw}"));
        assert_eq!(m.unit, unit);
        let bound = BoxQ::measurement(&m, unit, false).unwrap();
        assert_eq!(bound.mid().unwrap(), Rat::integer(canonical), "{raw}");
    }
    for raw in ["30.0 metric units", "4-kg", "4-hr extra", "4--hour"] {
        assert!(read(raw, "stock", "amount").is_none(), "{raw}");
    }
}

#[test]
fn duration_modifiers_never_turn_unknown_or_variable_units_into_fixed_time() {
    for (raw, unit, modifier, seconds) in [
        ("2.00 consecutive hours", "hours", "consecutive", 7200),
        ("120 calendar days", "days", "calendar", 10368000),
    ] {
        let m = read(raw, "flow", "duration").unwrap();
        assert_eq!(m.unit, unit);
        assert_eq!(m.basis.as_deref(), Some(modifier));
        assert_eq!(m.raw, raw);
        assert_eq!(
            BoxQ::measurement(&m, unit, false).unwrap().mid().unwrap(),
            Rat::integer(seconds)
        );
    }
    for raw in [
        "120 working days",
        "4 calendar months",
        "4 calendar kg",
        "2 consecutive MW",
        "2consecutive hours",
        "2 consecutive hours or 3",
    ] {
        assert!(read(raw, "flow", "duration").is_none(), "{raw}");
    }
}

#[test]
fn unrelated_subjects_allow_blind_abstention_but_never_a_positive_claim() {
    let mut s = State::default();
    let mut texts = BTreeMap::new();
    for (id, name, n) in [("a", "Orchid", 1), ("b", "Sepia", 2), ("c", "Violet", 3)] {
        let body = format!("{name} reported a mass of {n} kg in 2025.");
        let src = source(id, &body);
        insert(
            &mut s,
            &src,
            &body,
            id,
            &format!(
                "C|1|asserted|unknown|{body}\nM|{name}|mass|stock|2025|{n} kg|none|none|none|mass"
            ),
        );
        texts.insert(src.id, body);
    }
    let r = conservation::conserve(&s, None, &texts).unwrap();
    assert!(!r.near.blocker_counts.contains_key("entity_split"));
    let prompts = onto_core::align::propose(&s, None, &texts).unwrap();
    let test = prompts
        .iter()
        .find(|p| p.relation == onto_core::align::BridgeRelation::SameEntity)
        .unwrap();
    assert_eq!(test.candidates.len(), 2);
    assert!(
        test.candidates
            .iter()
            .all(|c| test.decoy_ids.contains(&c.id))
    );
}

#[test]
fn entity_splits_need_a_name_signal_and_respect_identifier_vetoes() {
    let mut s = State::default();
    let mut texts = BTreeMap::new();
    for (id, name) in [("a", "Orchid East"), ("b", "Orchid West"), ("c", "Sepia")] {
        let body = format!("{name} measured 42 kg in 2025.");
        let src = source(id, &body);
        let reply = format!(
            "C|1|asserted|unknown|{body}\nM|{name}|mass|stock|2025|42 kg|none|none|none|measured"
        );
        insert(&mut s, &src, &body, id, &reply);
        texts.insert(src.id, body);
    }
    let splits = |s: &State| {
        conservation::conserve(s, None, &texts)
            .unwrap()
            .near
            .blocker_counts
            .get("entity_split")
            .copied()
            .unwrap_or(0)
    };
    assert_eq!(splits(&s), 1);
    for e in s.entities.values_mut() {
        e.external_ids.insert("code".into(), e.id.0.clone());
    }
    assert_eq!(splits(&s), 0);
}
