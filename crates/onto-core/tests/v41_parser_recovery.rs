//! v4.1 V4-G2: literals that v4.0 dropped are read, and the ones that must not be read stay out.
//! Every case goes through the parser that extraction uses.
#![forbid(unsafe_code)]

use onto_core::{
    conservation, extract, horizon, model::*, pack, quotient::name_key, rat::BoxQ, state,
    store::sha256_hex, text, units,
};

// ───────────────────────── Builders ─────────────────────────

fn source(id: &str, body: &str) -> Source {
    let hash = sha256_hex(body.as_bytes());
    Source {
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
    }
}

fn parse(body: &str, reply: &str) -> (Vec<Measurement>, IngestStats) {
    let (events, _, stats) = extract::parse_lines_with_stats(
        reply,
        &text::sentences(body),
        &source("d", body),
        body,
        "d",
    );
    let found = events
        .into_iter()
        .filter_map(|e| match e {
            Event::Measurement(m) => Some(m),
            _ => None,
        })
        .collect();
    (found, stats)
}

/// One record whose literal stands in its own sentence.
fn read(kind: &str, literal: &str) -> Option<Measurement> {
    let body = format!("Alpha showed {literal} overall.");
    // `p.u.` may look like the end of a sentence, so the claim cites all of the text.
    let n = text::sentences(&body).len();
    let reply = format!(
        "C|1-{n}|asserted|unknown|{body}\nM|Alpha|level|{kind}|unknown|{literal}|unknown|none|none|showed"
    );
    let (mut found, stats) = parse(&body, &reply);
    assert_eq!(stats.rejected_not_verbatim, 0, "{literal}");
    assert_eq!(found.len() + stats.rejected_raw_unparseable, 1, "{literal}");
    found.pop()
}

fn ratio(literal: &str) -> Measurement {
    read("intensive", literal).unwrap_or_else(|| panic!("{literal} must be read"))
}

fn stock(literal: &str) -> Measurement {
    read("stock", literal).unwrap_or_else(|| panic!("{literal} must be read"))
}

fn refused(literals: &[&str]) {
    for l in literals {
        for kind in ["stock", "intensive"] {
            let m = read(kind, l);
            assert!(m.is_none(), "{l} must stay unread: {m:?}");
        }
    }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

fn assert_value(m: &Measurement, lo: f64, hi: f64, unit: &str) {
    assert!(close(m.lo, lo) && close(m.hi, hi), "{m:?}");
    assert_eq!(m.unit, unit, "{m:?}");
}

fn bounds(raw: &str) -> Option<(f64, f64, String)> {
    match units::parse_measure(raw) {
        Ok(CellValue::Measure { lo, hi, unit }) => Some((lo, hi, unit.unwrap_or_default())),
        _ => None,
    }
}

/// A vault with one document that states every literal for the same dated metric.
fn single_doc(kind: &str, literals: &[&str]) -> State {
    let mut body = String::new();
    let mut reply = String::new();
    for (i, l) in literals.iter().enumerate() {
        let sentence = format!("Alpha had a level of {l} in 2024.");
        body.push_str(&sentence);
        body.push('\n');
        reply.push_str(&format!(
            "C|{}|asserted|unknown|{sentence}\nM|Alpha|level|{kind}|2024|{l}|unknown|none|none|level of\n",
            i + 1
        ));
    }
    vault(&[("d", body, reply)], literals.len())
}

/// One document per literal.
fn two_docs(kind: &str, literals: [&str; 2]) -> State {
    let docs: Vec<_> = ["a", "b"]
        .into_iter()
        .zip(literals)
        .map(|(id, l)| {
            let body = format!("Alpha had a level of {l} in 2024.");
            let reply = format!(
                "C|1|asserted|unknown|{body}\nM|Alpha|level|{kind}|2024|{l}|unknown|none|none|level of"
            );
            (id, body, reply)
        })
        .collect();
    vault(&docs, 2)
}

fn vault(docs: &[(&str, String, String)], expected: usize) -> State {
    let mut s = State::default();
    for (id, body, reply) in docs {
        let src = source(id, body);
        let (facts, bad) = extract::parse_lines(reply, &text::sentences(body), &src, body, id);
        assert!(bad.is_empty(), "{bad:?}");
        let mut events = vec![Event::Source(src)];
        events.extend(facts);
        state::apply(
            &mut s,
            &Batch {
                v: LEDGER_VERSION,
                id: BatchId((*id).into()),
                at: Ts(1),
                actor: Actor::Human,
                events,
            },
        )
        .unwrap();
    }
    assert_eq!(s.measurements.len(), expected);
    s
}

fn conflicts(s: &State) -> usize {
    let tensions = pack::vault_bundles(s, None)
        .unwrap()
        .into_iter()
        .filter(|b| b.kind == pack::BundleKind::Tension && b.assumption_cost == 0)
        .count();
    horizon::numeric_conflicts(s, None).len()
        + conservation::audit_gauge_graph(s, None).conflicts.len()
        + tensions
}

fn assert_apart(kind: &str, literals: &[&str]) {
    let s = single_doc(kind, literals);
    assert_eq!(conflicts(&s), 0, "false conflict between {literals:?}");
}

// ───────────────────────── P0 ─────────────────────────

#[test]
fn p0_accounting_negatives_come_before_notes() {
    for (raw, value, unit) in [
        ("(1,204)", -1204., "1"),
        ("($4.2M)", -4.2e6, "USD"),
        ("(EUR 1.2M)", -1.2e6, "EUR"),
    ] {
        let m = stock(raw);
        assert_value(&m, value, value, unit);
        assert_eq!(m.basis, None, "{raw}");
    }
    refused(&[
        "(41.9%)",
        "(2024)",
        "(12)",
        "(1,204 kg)",
        "($3 to $5M)",
        "(~$5M)",
    ]);
    // Two parentheses are not one that wraps the whole.
    refused(&["(a) 5 kg (b)"]);
}

// ───────────────────────── P1 ─────────────────────────

#[test]
fn p1_dispersion_notes_leave_the_basis_alone() {
    for (raw, value, unit) in [
        ("14,400 ng*h/mL (CV 34%)", 14400., "ng*h/mL"),
        ("14,400 ng*h/mL (CV=34%)", 14400., "ng*h/mL"),
        ("0.71 (95% CI 0.58-0.87)", 0.71, "1"),
        ("0.71 (95% CI: 0.58 to 0.87)", 0.71, "1"),
        ("0.71 (95% CI, 0.58–0.87)", 0.71, "1"),
        ("4.1 months (95% CI 3.2-5.0)", 4.1, "months"),
        ("3.0 h (range 1.5-6.0 h)", 3.0, "h"),
        ("-5.1% (-8.0 to -2.2)", -5.1, "%"),
        ("12.0 kg (±0.4)", 12.0, "kg"),
        ("80.0% (512 / 640 = 0.80)", 80.0, "%"),
        ("$4.1M ($3.2M-$5.0M)", 4.1e6, "USD"),
    ] {
        let m = ratio(raw);
        assert_value(&m, value, value, unit);
        assert_eq!(m.basis, None, "{raw}");
        assert_eq!(m.raw, raw);
    }
    // So the reading meets the same number without its interval, and a different one conflicts.
    assert_eq!(
        conflicts(&two_docs(
            "intensive",
            ["4.1 kg (95% CI 3.2-5.0)", "4.1 kg"]
        )),
        0
    );
    assert!(
        conflicts(&two_docs(
            "intensive",
            ["4.1 kg (95% CI 3.2-5.0)", "7.9 kg"]
        )) > 0
    );
}

#[test]
fn p1_scope_notes_enter_the_basis() {
    let m = ratio("96.0% (one-way, POI to DC bus)");
    assert_value(&m, 96., 96., "%");
    assert_eq!(m.basis.as_deref(), Some("one-way, POI to DC bus"));
    assert_apart(
        "intensive",
        &["96.0% (one-way, POI to DC bus)", "92.2% (round-trip)"],
    );
    // A condition in front of a percentage, an age group and a year are not dispersion.
    for raw in [
        "96.0% (load 50%)",
        "3.60 V (SOC 50%)",
        "12.0% (ages 18-65)",
        "12.0% (2023-2024)",
        "12.0% (2024-01-15)",
        "12.0% (2024)",
        "12.0% (Q3 (unaudited))",
    ] {
        assert!(ratio(raw).basis.is_some(), "{raw}");
    }
    assert_apart("intensive", &["96.0% (load 50%)", "91.0% (load 100%)"]);
    assert_apart("intensive", &["12.0% (ages 18-65)", "31.0% (ages 66-80)"]);
    // The interval goes, the condition printed next to it stays.
    let m = ratio("96.0% (one-way, 94.0-98.0%)");
    assert_eq!(m.basis.as_deref(), Some("one-way"));
    // Two notes behind each other.
    let m = ratio("4.1 months (95% CI 3.2-5.0) (adjusted)");
    assert_eq!(m.basis.as_deref(), Some("adjusted"));
}

#[test]
fn p1_note_joins_a_stated_basis_once() {
    let body = "Alpha showed 96.0% (one-way) overall.";
    for (stated, basis) in [
        ("unknown", "one-way"),
        ("nameplate", "nameplate; one-way"),
        ("One-Way", "One-Way"),
    ] {
        let reply = format!(
            "C|1|asserted|unknown|{body}\nM|Alpha|level|intensive|unknown|96.0% (one-way)|{stated}|none|none|showed"
        );
        let (found, _) = parse(body, &reply);
        assert_eq!(found[0].basis.as_deref(), Some(basis));
    }
}

#[test]
fn p1_counts_and_shares_keep_their_reading() {
    let m = ratio("512 (80%)");
    assert_value(&m, 80., 80., "%");
    let m = stock("512 (80%)");
    assert_value(&m, 512., 512., "1");
    let m = ratio("80% (512/640)");
    assert_value(&m, 80., 80., "%");
    assert_eq!(m.per_denominator.as_deref(), Some("640"));
    let m = stock("80% (512/640)");
    assert_eq!((m.lo, m.per_denominator.as_deref()), (512., Some("640")));
}

#[test]
fn p1_refuses_stolen_multipliers_units_and_second_values() {
    refused(&[
        // The note goes on with the number.
        "5.2 kg (x 10^3)",
        "5.2 kg (×10³)",
        "5.2 kg (*1000)",
        "5.2 kg (10^3)",
        "5.2 kg (10³)",
        "5.2 kg (^2)",
        "5.2 kg (/day)",
        "5.2 kg (e3)",
        "5.2 kg (E+3)",
        // The note is the unit or the scale.
        "1,204 (thousands)",
        "120 (kg)",
        "45 ($M)",
        "45 (in millions)",
        "45 (USD)",
        "$1,204 (thousands)",
        "$45 (M)",
        "1,204 (thousands, 95% CI 1,100-1,300)",
        "1,204 (see note)",
        "640 (18-65)",
        "640 (3/15/2025)",
        "640 (2025/2026)",
        // Two values.
        "15% (5%)",
        "$120 ($110)",
        "15% (~14%)",
        "15% (3-5%)",
        // The head is no number.
        "5 + (3)",
        "5 kg / (3 h)",
        "about (3 h)",
        "5 kg ()",
        "5 kg (a))",
        "5 kg ((a)",
    ]);
}

// ───────────────────────── P2 ─────────────────────────

#[test]
fn p2_variables_keep_their_case_and_their_population() {
    let m = stock("N = 640 randomized ITT");
    assert_value(&m, 640., 640., "1");
    assert_eq!(m.basis.as_deref(), Some("N [upper]; randomized ITT"));
    let m = stock("N = 626 in the Treated / Safety Set");
    assert_value(&m, 626., 626., "1");
    assert!(m.basis.unwrap().ends_with("in the Treated / Safety Set"));
    assert_eq!(
        stock("n=1,204 (as treated)").basis.as_deref(),
        Some("n; as treated")
    );
    let key = |l: &str| name_key(stock(l).basis.as_deref().unwrap());
    assert_ne!(key("N = 640"), key("n = 512"));
    assert_apart("stock", &["N = 640", "n = 512"]);
    assert_apart(
        "stock",
        &["N = 640 randomized ITT", "N = 626 in the Safety Set"],
    );
    // The same variable with two values is still a conflict.
    assert!(conflicts(&two_docs("stock", ["N = 640", "N = 512"])) > 0);
}

#[test]
fn p2_ratio_of_counts() {
    let m = ratio("n = 512 / 640");
    assert_value(&m, 0.8, 0.8, "1");
    assert_eq!(m.per_denominator.as_deref(), Some("640"));
    let m = stock("n = 512 / 640");
    assert_value(&m, 512., 512., "1");
    assert_eq!(m.per_denominator.as_deref(), Some("640"));
    assert_eq!(
        stock("n = 512/640 responders").basis.as_deref(),
        Some("n; responders")
    );
    assert_value(&ratio("n = 512 (80%)"), 80., 80., "%");
    // The quantum of the ratio is replayed from its first count.
    assert_eq!(conflicts(&single_doc("intensive", &["n = 512 / 640"])), 0);
}

#[test]
fn p2_refuses_dates_and_changed_counts() {
    refused(&[
        "n = 2025/2026",
        "n = 03/15/2025",
        "n = 512/0",
        "n = 512/",
        "512/640",
        "N = 640 million",
        "N = 640 in thousands",
        "N = 640 kg",
        "N = 640%",
        "N = 640 %",
        "N = 640 to 700",
        "N = 640 of 700",
        "N = 640 - 700",
        "N = 640 x 10",
        "N = 640 ± 5",
        "N = 640 (thousands)",
        "N = 6.4",
        "N = -640",
        "N = 640abc",
        "N == 640",
        "K = 640",
    ]);
}

// ───────────────────────── P3 ─────────────────────────

#[test]
fn p3_approximate_values_span_the_printed_digits() {
    for (raw, lo, hi, unit) in [
        ("~72%", 71.5, 72.5, "%"),
        ("~14%", 13.5, 14.5, "%"),
        ("≈ 3.2 kg", 3.15, 3.25, "kg"),
        ("≃0.71", 0.705, 0.715, "1"),
        ("~$3.2M", 3.15e6, 3.25e6, "USD"),
        ("~-5%", -5.5, -4.5, "%"),
        ("~1.0 days/10 yr", 0.095, 0.105, "days/yr"),
    ] {
        let m = ratio(raw);
        assert_value(&m, lo, hi, unit);
    }
    let m = ratio("~72% of patients");
    assert_value(&m, 71.5, 72.5, "%");
    assert_eq!(m.per_denominator.as_deref(), Some("patients"));
    refused(&[
        "<5%",
        "<=5%",
        ">5%",
        ">= 5%",
        "≤5%",
        "≥5%",
        "~<5%",
        "~>5%",
        "~",
        "~~5%",
        "~3-5 kg",
        "~3조 2,000억원",
        "~(1,204)",
    ]);
}

#[test]
fn p3_intervals() {
    for (raw, lo, hi, unit) in [
        ("3.50% to 5.50%", 3.5, 5.5, "%"),
        ("0.92 - 1.05 p.u.", 0.92, 1.05, "p.u."),
        ("35-40 C", 35., 40., "C"),
        ("35–40 °C", 35., 40., "°C"),
        ("0.61-1.36", 0.61, 1.36, "1"),
        ("0.61 — 1.36", 0.61, 1.36, "1"),
        ("3.5..5.5 kg", 3.5, 5.5, "kg"),
        ("3 to 5", 3., 5., "1"),
        ("3-5 kg", 3., 5., "kg"),
        ("3 kg-5 kg", 3., 5., "kg"),
        ("500 g to 1.5 kg", 0.5, 1.5, "kg"),
        ("-5 to -3 C", -5., -3., "C"),
        ("$3.5 - 5.5M", 3.5e6, 5.5e6, "USD"),
        ("$3.5M - $5.5M", 3.5e6, 5.5e6, "USD"),
        ("$500K - 1.2M", 5e5, 1.2e6, "USD"),
        ("USD 3.5-5.5M", 3.5e6, 5.5e6, "USD"),
        ("3-5억 달러", 3e8, 5e8, "USD"),
        ("1e-3 to 2e-3 kg", 1e-3, 2e-3, "kg"),
        ("35-40 mg/day", 35., 40., "mg/day"),
    ] {
        assert_value(&ratio(raw), lo, hi, unit);
    }
    let m = ratio("35-40% of users");
    assert_value(&m, 35., 40., "%");
    assert_eq!(m.per_denominator.as_deref(), Some("users"));
}

#[test]
fn p3_refuses_dates_codes_and_mismatched_ends() {
    refused(&[
        // Not strictly increasing.
        "5.5 - 3.5 kg",
        "3.5 - 3.5 kg",
        "$500 - 1.2M",
        "$500 - $1.2M",
        // Dates and codes.
        "03-15",
        "03-15 kg",
        "2024-05-01",
        "2025-2026",
        "2025 to 2026",
        "2025-26",
        "3-5",
        "3 – 5",
        "3..5",
        "1,200-1,500",
        "555-1234",
        // More than one separator, or none that counts.
        "3-5-7 kg",
        "3 to 5 to 7 kg",
        "3-to-5 kg",
        "3 -to- 5 kg",
        "3...5 kg",
        "5 -3 kg",
        "5 - -3 kg",
        // Two quantities.
        "3.5 kg - 5.5 m",
        "3.5 kg - 5.5",
        "3.5% - 5.5",
        "€3 - $5",
        "3 to 5 years old",
    ]);
}

// ───────────────────────── P4 ─────────────────────────

#[test]
fn p4_compound_units_share_a_dimension_across_spellings() {
    let dim = |raw: &str| {
        let (_, _, unit) = bounds(raw).unwrap_or_else(|| panic!("{raw}"));
        units::parse_unit(&unit).unwrap()
    };
    for group in [
        &["75 mg/m2", "75 mg/m^2", "75 mg/m²", "75mg/m2"][..],
        &["5 ng*h/mL", "5 ng·h/mL", "5 ng⋅h/mL", "5 ng×h/mL"],
        &["35 C", "35 °C", "35°C", "35 ℃"],
        &["3 µg/mL", "3 μg/mL"],
    ] {
        for raw in group {
            assert_eq!(dim(raw), dim(group[0]), "{raw}");
        }
    }
    assert_ne!(dim("35 °C").dim, dim("35 K").dim);
    assert_ne!(dim("75 mg/m2").dim, dim("75 mg").dim);
    for (raw, value, unit) in [
        ("5.0 ng/mL", 5., "ng/mL"),
        ("0.5 %/yr", 0.5, "%/yr"),
        ("36 days/yr", 36., "days/yr"),
        ("3 tablets/cycle", 3., "tablets/cycle"),
        ("0.5 draws/weather year", 0.5, "draws/weather_year"),
        ("0.95 p.u.", 0.95, "p.u."),
    ] {
        assert_value(&ratio(raw), value, value, unit);
    }
    // A plain year is not a kind of year.
    assert_ne!(
        dim("0.5 draws/weather year").dim,
        units::parse_unit("draws/yr").unwrap().dim
    );
    // Digits are no unit, and glued unknown words still are none.
    for raw in ["5 100", "5 kg*2", "500glorp", "1234C", "5 mg/dose a day"] {
        assert!(bounds(raw).is_none(), "{raw}");
    }
}

#[test]
fn p4_exact_and_float_scales_agree_on_canonical_units() {
    for raw in ["75 mg/m2", "75 mg/cm²", "14,400 ng*h/mL", "3 μg/mL"] {
        let (lo, _, unit) = bounds(raw).unwrap();
        let scale = units::parse_unit(&unit).unwrap().scale;
        let exact = BoxQ::literal(raw, &unit, false).unwrap().display_interval();
        let value = lo * scale;
        assert!(exact.lo < value && value < exact.hi, "{raw}: {exact:?}");
        assert!((exact.hi - exact.lo) < value, "{raw}: {exact:?}");
    }
    // One mantissa proves neither a range nor a rescaled value.
    for raw in ["35-40 kg", "5 to 5.4 kg", "~72%", "5 mg/10 kg"] {
        let (_, _, unit) = bounds(raw).unwrap();
        assert!(BoxQ::literal(raw, &unit, false).is_err(), "{raw}");
    }
}

#[test]
fn p4_numbers_behind_the_slash_scale_the_value() {
    let m = ratio("1.0 days/10 yr");
    assert_value(&m, 0.1, 0.1, "days/yr");
    assert_eq!(m.per_denominator.as_deref(), Some("yr"));
    assert_value(&ratio("5 mg/10 kg/day"), 0.5, 0.5, "mg/kg/day");
    assert_value(&ratio("5 g/1,000 kg"), 0.005, 0.005, "g/kg");
    assert_eq!(
        conflicts(&two_docs("intensive", ["1.0 days/10 yr", "0.1 days/yr"])),
        0
    );
    assert!(conflicts(&two_docs("intensive", ["1.0 days/10 yr", "1.0 days/yr"])) > 0);
    for raw in [
        "1.0 days/0 yr",
        "1.0 days/010 yr",
        "1.0 days/1.5 yr",
        "1.0 days/-10 yr",
    ] {
        assert!(bounds(raw).is_none(), "{raw}");
    }
    // A named dosing cycle is a denominator of its own.
    let m = ratio("80 mg/28-day cycle");
    assert_value(&m, 80., 80., "mg");
    assert_eq!(m.per_denominator.as_deref(), Some("28-day cycle"));
}

#[test]
fn p4_trailing_words_enter_the_basis() {
    for (raw, value, unit, basis) in [
        ("75 mg/m2 Q3W", 75., "mg/m^2", "Q3W"),
        ("75 mg/m2 IV", 75., "mg/m^2", "IV"),
        ("75 mg/m2 IV Q3W", 75., "mg/m^2", "IV Q3W"),
        ("2.3% annually", 2.3, "%", "annually"),
        ("$5M upfront", 5e6, "USD", "upfront"),
        ("75 mg/m2 (range 60-90) Q3W", 75., "mg/m^2", "Q3W"),
    ] {
        let m = ratio(raw);
        assert_value(&m, value, value, unit);
        assert_eq!(m.basis.as_deref(), Some(basis), "{raw}");
    }
    assert_apart("intensive", &["75 mg/m2 Q3W", "50 mg/m2 Q2W"]);
    refused(&[
        "75 mg Q3W",
        "5% or more",
        "5% of GDP in 2024",
        "5% 7%",
        "$5 CAD",
        "75 mg/m2 one two three four",
        "75 mg/m2 +5",
        "75 mg/m2 kg",
    ]);
}

#[test]
fn p4_scanner_reads_the_whole_compound_unit() {
    let read = |t: &str| -> Vec<(f64, String, String)> {
        units::extract_measures_spanned(t)
            .into_iter()
            .map(|m| (m.value, m.unit, m.raw))
            .collect()
    };
    let of = |v: f64, u: &str, r: &str| (v, u.to_owned(), r.to_owned());
    assert_eq!(
        read("The dose was 75 mg/m2, then 14 ng*h/mL."),
        [
            of(75., "mg/m^2", "75 mg/m2"),
            of(14., "ng*h/mL", "14 ng*h/mL")
        ]
    );
    assert_eq!(read("It is **5 kg** now."), [of(5., "kg", "5 kg")]);
}

// ───────────────────────── Verbatim check ─────────────────────────

#[test]
fn verbatim_check_folds_typography_only() {
    use extract::contains_bounded_literal as has;
    for (quote, lit) in [
        ("rose to 5\u{a0}% now", "5 %"),
        ("rose to 5\u{2009}kg now", "5 kg"),
        ("spread\n  over  35 kg", "over 35 kg"),
        ("from 35–40 °C", "35-40 °C"),
        ("from 35-40 °C", "35–40 °C"),
        ("was −5% then", "-5%"),
        ("AUC 14 ng·h/mL here", "14 ng*h/mL"),
        ("AUC 14 ng×h/mL here", "14 ng⋅h/mL"),
        ("was 3 µg here", "3 μg"),
        ("sales—$5.0B—rose", "$5.0B"),
        ("was 25%.", "25%"),
        ("was 25%, then", "25%"),
        ("**5 kg** now", "5 kg"),
        ("| 5% | 6% |", "5%"),
        ("dose 75 mg/m2 Q3W", "75 mg/m2"),
    ] {
        assert!(has(quote, lit), "{quote:?} prints {lit:?}");
    }
    for (quote, lit) in [
        ("rose 15%", "5%"),
        ("rose 1.5%", "5%"),
        ("rose .5%", "5%"),
        ("rose 1,005%", "005%"),
        ("fell -5%", "5%"),
        ("fell −5%", "5%"),
        ("from 3-5%", "5%"),
        ("from 3–5%", "5%"),
        ("up +5%", "5%"),
        ("dose 75 mg/m2", "75 mg"),
        ("dose 75 mg/m2", "75 mg/m"),
        ("dose 75 mg/m²", "75 mg/m"),
        ("AUC 14 ng·h/mL", "14 ng"),
        ("rose 5%", "5"),
        ("was 35°C", "35"),
        ("was 5.25", "5.2"),
        ("was 5.2", "5.20"),
        ("no digits", "5%"),
    ] {
        assert!(!has(quote, lit), "{quote:?} does not print {lit:?}");
    }
}

#[test]
fn a_respelled_literal_keeps_the_date_of_its_column() {
    let body =
        "# Filing\n\n| Item | FY2023 | FY2024 |\n|---|---|---|\n| Limit | 30–35 °C | 35–40 °C |\n";
    let spans = text::sentences(body);
    let row = 1 + spans
        .iter()
        .position(|s| body[s.start as usize..s.end as usize].contains("35–40"))
        .unwrap();
    let reply = format!(
        "C|{row}|asserted|unknown|Limit was 35-40 °C.\nM|Alpha|limit|stock|FY2024|35-40 °C|unknown|none|none|Limit"
    );
    let (found, stats) = parse(body, &reply);
    assert_eq!(stats.rejected_not_verbatim, 0);
    assert_value(&found[0], 35., 40., "°C");
    assert!(found[0].period_grounded, "{:?}", found[0]);
}

// ───────────────────────── Arbitrary input ─────────────────────────

#[test]
fn arbitrary_literals_never_panic_and_never_lose_a_bound() {
    const PIECES: [&str; 44] = [
        "0", "3", "5.5", "03", "1,204", "2025", "640", "1e-3", " ", " ", " ", "\u{a0}", "-", "–",
        "—", "−", "..", " to ", "/", "*", "·", "^2", "²", "(", ")", "( ", "%", "$", "₩", "EUR ",
        "M", "억", "조", "kg", "m2", "μg", "°C", "p.u.", "yr", "N = ", "~", "±", "CV", "<",
    ];
    let mut seed = 7u64;
    let mut below = |n: usize| {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 33) as usize % n
    };
    let mut stored = 0;
    for _ in 0..4_000 {
        let literal: String = (0..1 + below(7))
            .map(|_| PIECES[below(PIECES.len())])
            .collect();
        let literal = literal.trim();
        if literal.is_empty() {
            continue;
        }
        let quote = format!("Alpha — {literal} 억.");
        extract::contains_bounded_literal(&quote, literal);
        extract::contains_bounded_literal(literal, "5.5 kg");
        units::extract_measures_spanned(&quote);
        if let Some((lo, hi, unit)) = bounds(literal) {
            assert!(lo.is_finite() && hi.is_finite() && lo <= hi, "{literal}");
            assert!(units::parse_unit(&unit).is_ok(), "{literal} gave {unit}");
            // The exact box is refused, or it holds the value that is stored.
            if let Ok(b) = BoxQ::literal(literal, &unit, false) {
                let (b, scale) = (
                    b.display_interval(),
                    units::parse_unit(&unit).unwrap().scale,
                );
                let slack = 1e-9 * (lo.abs().max(hi.abs()) * scale).max(1e-12);
                assert!(
                    b.lo <= lo * scale + slack && hi * scale <= b.hi + slack,
                    "{literal}: [{lo}, {hi}] {unit} outside {b:?}"
                );
            }
        }
        let body = format!("Alpha showed {literal} overall.");
        let n = text::sentences(&body).len();
        for kind in ["stock", "intensive"] {
            let (found, _) = parse(
                &body,
                &format!(
                    "C|1-{n}|asserted|unknown|{body}\nM|Alpha|level|{kind}|unknown|{literal}|unknown|none|none|showed"
                ),
            );
            for m in found {
                stored += 1;
                assert!(
                    m.lo.is_finite() && m.hi.is_finite() && m.lo <= m.hi,
                    "{m:?}"
                );
                assert!(
                    !literal
                        .trim_start_matches('~')
                        .trim_start()
                        .starts_with('<'),
                    "{m:?}"
                );
            }
        }
    }
    assert!(stored > 100, "only {stored} literals were read");
}

// ───────────────────────── Adversarial Review Regressions ─────────────────────────

#[test]
fn review_regressions_negative_exponents_reciprocals_dispersion_rescales_and_verbatim() {
    // P1-7: Negative-exponent compound units must parse without separator mis-splitting.
    for (raw, val, unit) in [
        ("10 m^-2", 10.0, "m^-2"),
        ("5.2 s^-1", 5.2, "s^-1"),
        ("9.8 m*s^-2", 9.8, "m*s^-2"),
        ("100 W*m^-2", 100.0, "W*m^-2"),
    ] {
        assert_value(&ratio(raw), val, val, unit);
    }

    // P1-8: Leading-slash reciprocal units retain s^-1 dimension (48/day == 2/h).
    for (raw, val, unit) in [
        ("50/day", 50.0, "1/day"),
        ("100/yr", 100.0, "1/yr"),
        ("10 / s", 10.0, "1/s"),
        ("100/m²", 100.0, "1/m^2"),
    ] {
        assert_value(&ratio(raw), val, val, unit);
    }
    let u_day = units::parse_unit(&ratio("48/day").unit).unwrap();
    let u_hr = units::parse_unit(&ratio("2/h").unit).unwrap();
    assert_eq!(u_day.dim, u_hr.dim);
    let conv = units::convert(units::Interval::new(48.0, 48.0).unwrap(), &u_day, &u_hr).unwrap();
    assert!(close(conv.lo, 2.0) && close(conv.hi, 2.0), "{conv:?}");
    assert!(conflicts(&two_docs("intensive", ["48/day", "10/day"])) > 0);

    // P1-9: `n = 512 / 640` intensive (0.8) must NOT widen to [0.3, 1.3] and mask 0.8 vs 0.4.
    assert!(conflicts(&two_docs("intensive", ["n = 512 / 640", "n = 256 / 640"])) > 0);

    // P1-10 & Fable P0-1: Operating conditions, cohorts, horizons, and dates MUST stay in basis
    // and never trigger single-document false conflicts.
    for pair in [
        &["40% (PD-L1 1-49%)", "55% (PD-L1 50-100%)"][..],
        &["120 MWh (RH 50%)", "100 MWh (RH 80%)"],
        &["500 MW (CF 40%)", "600 MW (CF 80%)"],
        &["$400M (US 40%)", "$300M (EU 35%)"],
        &["25% (ages 18-65)", "40% (ages 30-50)"],
        &["$3.5M (1-5 years)", "$4.8M (1-10 years)"],
        &["100 MW (10-2025)", "120 MW (11-2025)"],
    ] {
        assert_apart("intensive", pair);
    }

    // P1-11 & Fable P0-2: Rescaling notes, Mio/mil multipliers, and percentage-point tails refused.
    refused(&[
        "$500 ($M)",
        "$500 (millions USD)",
        "$500 (in USD millions)",
        "$500 (millions of dollars)",
        "500 (±10, thousands of units)",
        "$412 (in thousands of dollars)",
        "$412 (000s)",
        "€12 Mio",
        "$3 mil",
        "5 percent points",
        "5% points",
    ]);

    // P1-12: `extract_measures_spanned` captures middle dot `·` and `×` compound units.
    let scanned: Vec<(f64, String)> =
        units::extract_measures_spanned("AUC was 14 ng·h/mL and 14 ng×h/mL and 14 kW·h.")
            .into_iter()
            .map(|m| (m.value, m.unit))
            .collect();
    assert_eq!(
        scanned,
        vec![
            (14.0, "ng*h/mL".into()),
            (14.0, "ng*h/mL".into()),
            (14.0, "kW*h".into()),
        ]
    );

    // P1-13 & Fable P2: Refuse multiplier theft onto negative bounds & calendar month ranges.
    refused(&["-$500 to $1.2M", "-$500 to -$1.2M", "10-12 May"]);

    // P1-14: Verbatim boundaries reject bare digits against ℃/‰ and em-dash minus fabrication,
    // while preserving 45%/38% and 3%,5%.
    use extract::contains_bounded_literal as has;
    assert!(!has("Temperature reached 25℃", "25"));
    assert!(!has("Salinity was 5‰", "5"));
    assert!(!has("Target: —500M", "-500M"));
    assert!(!has("Revenue (GAAP) —500M", "-500M"));
    assert!(has("Split was 45%/38%.", "45%"));
    assert!(has("Rates were 3%,5%.", "5%"));

    // P2-21: Accounting negatives followed by a parenthetical scope note parse cleanly.
    let neg = stock("($500M) (FY24)");
    assert_value(&neg, -5e8, -5e8, "USD");
    assert_eq!(neg.basis.as_deref(), Some("FY24"));
    let neg2 = stock("($12.4M) (unaudited)");
    assert_value(&neg2, -12.4e6, -12.4e6, "USD");
    assert_eq!(neg2.basis.as_deref(), Some("unaudited"));
}
