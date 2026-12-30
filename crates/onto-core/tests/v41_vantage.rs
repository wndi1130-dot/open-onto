//! Falsification fixtures use the public extraction and ledger paths.
#![forbid(unsafe_code)]

use onto_core::{
    certify::Row,
    conservation, extract,
    gates::{self, BreakKind, Gate, Mismatch},
    model::*,
    pack,
    rat::Rat,
    state,
    store::sha256_hex,
    text,
    vantage::{self, VantageRequest},
    view::estimated_tokens,
    worlds::{self, FIXED, Sign3, Suspect, Threshold},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct Ledger {
    state: State,
    texts: BTreeMap<SourceId, String>,
}

impl Ledger {
    fn add(&mut self, id: &str, body: &str, reply: &str) {
        let hash = sha256_hex(body.as_bytes());
        let src = Source {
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
        };
        let (facts, bad) = extract::parse_lines(reply, &text::sentences(body), &src, body, id);
        assert!(bad.is_empty(), "{id} {bad:?}");
        self.texts.insert(src.id.clone(), body.into());
        let mut events = vec![Event::Source(src)];
        events.extend(facts);
        state::apply(
            &mut self.state,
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

    fn reading(&mut self, id: &str, body: &str, fields: &str) {
        self.add(
            id,
            body,
            &format!("C|1|asserted|unknown|{body}\nM|{fields}"),
        );
    }
}

fn boreal(closing: usize, copies: usize) -> Ledger {
    let mut vault = Ledger::default();
    for (id, body, fields) in [
        (
            "open",
            "Boreal reported closing inventory of 240 MWh at end-2024.",
            "Boreal|closing inventory|stock|end-2024|240 MWh|reported|none|none|closing",
        ),
        (
            "in",
            "Boreal reported inventory inflow of 95 MWh in 2025.",
            "Boreal|inventory inflow|flow|2025|95 MWh|reported|none|none|inflow",
        ),
        (
            "out",
            "Boreal reported inventory outflow of 40 MWh in 2025.",
            "Boreal|inventory outflow|flow|2025|40 MWh|reported|none|none|outflow",
        ),
    ] {
        vault.reading(id, body, fields);
    }
    for i in 0..copies {
        let line = format!("Boreal reported closing inventory of {closing} MWh at end-2025.");
        vault.add(&format!("close{i}"), &format!("{line}\nEdition {i}."),
            &format!("C|1|asserted|unknown|{line}\nM|Boreal|closing inventory|stock|end-2025|{closing} MWh|reported|none|none|closing"));
    }
    vault
}

struct Rng(u64);
impl Rng {
    fn below(&mut self, bound: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 32) as usize % bound
    }
}

// Independent, exact two-variable oracle. The fixed box makes every nonempty
// feasible region bounded, so even a segment or a point has a vertex. Test
// all boundary intersections with integer cross-products, without simplex.
#[derive(Clone, Copy, Debug)]
struct Line(i64, i64, i64, usize);

fn brute_force(k: usize, lines: &[Line]) -> BTreeSet<u32> {
    let mut violations = BTreeSet::new();
    for (i, &Line(a, b, c, _)) in lines.iter().enumerate() {
        for &Line(d, e, f, _) in &lines[..i] {
            let det = a * e - b * d;
            if det == 0 {
                continue;
            }
            let x = (c * e - b * f) * det.signum();
            let y = (a * f - c * d) * det.signum();
            let mut mask = 0;
            let mut viable = true;
            for &Line(u, v, w, g) in lines {
                if u * x + v * y > w * det.abs() {
                    if g == FIXED {
                        viable = false;
                        break;
                    }
                    mask |= 1u32 << g;
                }
            }
            if viable {
                violations.insert(mask);
            }
        }
    }
    let consistent: Vec<_> = (0..1u32 << k)
        .map(|mask| violations.iter().any(|&v| mask & v == v))
        .collect();
    (0..1u32 << k)
        .filter(|&mask| {
            consistent[mask as usize]
                && (0..k).all(|i| mask & (1 << i) == 0 || !consistent[(mask ^ (1 << i)) as usize])
        })
        .collect()
}

fn linear(k: usize, lines: &[Line], seeds: &[u32]) -> worlds::Worlds {
    let suspects = (0..k).map(|i| Suspect::Premise(format!("p{i}"))).collect();
    let rows = lines
        .iter()
        .map(|&Line(a, b, c, g)| {
            let terms = [a, b]
                .into_iter()
                .enumerate()
                .filter(|&(_, v)| v != 0)
                .map(|(i, v)| (i, Rat::integer(v.into())))
                .collect();
            Row::new(terms, Rat::integer(c.into()), g)
        })
        .collect();
    worlds::solve(suspects, 2, rows, seeds)
}

fn compare_repairs(seed: u64, max_suspects: usize) -> usize {
    let mut rng = Rng(seed);
    let mut complete = 0;
    let mut subsets = 0;
    for trial in 0..500 {
        let k = 2 + rng.below(max_suspects - 1);
        let mut lines = vec![
            Line(1, 0, 12, FIXED),
            Line(0, 1, 12, FIXED),
            Line(-1, 0, 0, FIXED),
            Line(0, -1, 0, FIXED),
        ];
        let mut seeds = vec![];
        if trial % 4 != 0 {
            let floor = 1 + rng.below(10) as i64;
            lines.extend([Line(1, 0, floor - 1, 0), Line(-1, 0, -floor, 1)]);
            if trial % 2 == 1 {
                seeds.extend([3, 3]);
            }
            if k >= 4 && trial % 3 == 0 {
                lines.extend([Line(0, 1, 3, 2), Line(0, -1, -5, 3), Line(1, 1, 8, 0)]);
                seeds.extend([12, 15]);
            }
        }
        for g in 0..k {
            let (a, b) =
                [(1, 1), (-1, 1), (1, -2), (-2, -1), (0, 1), (-1, 0), (2, 3)][rng.below(7)];
            let c = rng.below(25) as i64 - 10;
            lines.push(Line(a, b, c, g));
            if rng.below(5) == 0 {
                lines.push(Line(2 * a, 2 * b, 2 * c, g));
            }
        }
        if trial % 37 == 0 {
            lines.push(Line(1, 1, -1, FIXED));
        }
        let expected = brute_force(k, &lines);
        subsets += 1usize << k;
        let result = linear(k, &lines, &seeds);
        let actual: BTreeSet<_> = result.worlds.iter().map(|w| w.removed).collect();
        assert_eq!(actual.len(), result.worlds.len());
        assert!(
            actual.is_subset(&expected),
            "unverified repair in case {trial}"
        );
        if result.complete {
            complete += 1;
            assert_eq!(
                actual, expected,
                "case {trial}, rows {lines:?}, seeds {seeds:?}"
            );
        }
    }
    eprintln!("H4 (k <= {max_suspects}): {complete}/500 complete, {subsets} subsets, 0 mismatches");
    complete
}

#[test]
fn h4_exact_repairs_on_500_seeded_linear_components() {
    let complete = compare_repairs(0x416c_7068_6121, 10);
    assert!(complete >= 400, "too few complete comparisons: {complete}");
}

#[test]
fn h4_independent_seed_up_to_twelve_suspects() {
    // Together the two batches also exercise the larger sample in §6.1.
    let complete = compare_repairs(0x616c_7465_726e_6174, 12);
    assert!(complete >= 300, "too few complete comparisons: {complete}");
}

#[test]
fn h4_unverified_seed_must_not_hide_a_minimal_repair() {
    let lines = [Line(1, 0, 1, 0), Line(-1, 0, -2, 1)];
    for seeds in [vec![1], vec![0, 2], vec![1, 2, 3, 3]] {
        let result = linear(2, &lines, &seeds);
        assert!(result.complete, "{result:?}");
        assert_eq!(
            result
                .worlds
                .iter()
                .map(|w| w.removed)
                .collect::<BTreeSet<_>>(),
            BTreeSet::from([1, 2])
        );
    }
}

#[test]
fn h6_extracted_conditions_and_inhibitors_reach_the_ledger() {
    let mut ledger = boreal(295, 1);
    for (i, clause) in ["if regulator consent", "unless permit suspension"]
        .iter()
        .enumerate()
    {
        let line = format!("Transfer proceeds on sale {clause}.");
        ledger.add(
            &format!("term{i}"),
            &line,
            &format!("C|1|asserted|unknown|{line}\nH|all|transfer|sale|{clause}"),
        );
    }
    let roles: BTreeSet<_> = ledger
        .state
        .hyperlinks
        .values()
        .flat_map(|h| h.members.iter().map(|m| m.role))
        .collect();
    assert!(roles.contains(&HyperRole::Condition) && roles.contains(&HyperRole::Inhibitor));
    let open = gates::compute(&ledger.state, None, &ledger.texts).unwrap();
    assert_eq!(open.gates.len(), 2);
    assert!(
        open.gates
            .iter()
            .all(|g| matches!(g,Gate::Open{quote,..} if quote.contains("Transfer")))
    );
    assert!(
        worlds::compute(&ledger.state, None, &ledger.texts, &[floor()])
            .unwrap()
            .is_empty()
    );
    let refusal = "The regulator refused consent to the transfer.";
    ledger.add(
        "refusal",
        refusal,
        &format!("C|1|asserted|unknown|{refusal}"),
    );
    let addressed = gates::compute(&ledger.state, None, &ledger.texts).unwrap();
    assert!(matches!(addressed.gates.as_slice(),
        [Gate::Addressed{condition,quote,by},Gate::Open{..}]
        if condition.as_str()=="term0_s1" && quote.contains("regulator consent")
        && by==&[(StatementId("refusal_s1".into()), refusal.into())]));
    let q = InquiryId("sale".into());
    ledger
        .state
        .inquiry_statements
        .insert(q.clone(), BTreeSet::from([StatementId("term0_s1".into())]));
    let restricted = gates::compute(&ledger.state, Some(&q), &ledger.texts).unwrap();
    assert!(matches!(restricted.gates.as_slice(), [Gate::Open { .. }]));
    assert_eq!(restricted.radar.sentence_census.total, 1);
    ledger.state.retractions.insert(
        StatementId("refusal_s1".into()),
        vec![(Actor::Human, Ts(2), "withdrawn".into())],
    );
    let withdrawn = gates::compute(&ledger.state, None, &ledger.texts).unwrap();
    assert_eq!(withdrawn.gates, open.gates);
    assert!(
        withdrawn
            .radar
            .sentence_census
            .uncovered_samples
            .iter()
            .any(|(_, q)| q == refusal)
    );
}

fn floor() -> Threshold {
    Threshold::parse("closing_inventory >= 300 MWh").unwrap()
}

#[test]
fn boreal_repairs_preserve_units_bounds_and_minimax() {
    for copies in [1, 5] {
        let ledger = boreal(345, copies);
        let results = worlds::compute(&ledger.state, None, &ledger.texts, &[floor()]).unwrap();
        assert_eq!(results.len(), 1, "{results:?}");
        let w = &results[0];
        assert!(
            w.complete && w.worlds.len() == 5 && w.viable() == 4,
            "{w:?}"
        );
        assert_eq!(w.classes.len(), 2, "{w:?}");
        assert!(
            w.next_check.contains("closing inventory") && w.next_check.contains("2025"),
            "{w:?}"
        );
        let mut dropped = BTreeSet::new();
        for repair in &w.worlds {
            assert_eq!(repair.removed.count_ones(), 1);
            let i = repair.removed.trailing_zeros() as usize;
            let (reading, implied, decision) = match &w.suspects[i] {
                Suspect::Value {
                    value, statements, ..
                } => match value.mid().unwrap().n {
                    345 => {
                        assert_eq!(statements.len(), copies);
                        ("close", Some(295), Sign3::Fails)
                    }
                    240 => ("open", Some(290), Sign3::Holds),
                    95 => ("in", Some(145), Sign3::Holds),
                    40 => ("out", Some(-10), Sign3::Holds),
                    _ => panic!("unexpected value {value}"),
                },
                Suspect::Law { .. } => ("law", None, Sign3::Holds),
                Suspect::Premise(_) => panic!("unlicensed premise"),
            };
            dropped.insert(reading);
            assert_eq!(
                repair.implied.first().map(|(idx, v)| {
                    assert_eq!(*idx, i);
                    v.mid().unwrap()
                }),
                implied.map(Rat::integer)
            );
            assert_eq!(repair.decision, [decision]);
            if reading == "out" {
                assert!(repair.excluded_by.as_deref().is_some_and(|reason| {
                    reason.contains("outflow") && reason.contains("negative")
                }));
            } else {
                assert!(repair.excluded_by.is_none());
            }
        }
        assert_eq!(
            dropped,
            BTreeSet::from(["close", "open", "in", "out", "law"])
        );
    }
}

fn annual(vault: &mut Ledger, metric: &str, year: usize, value: i32) {
    let body = format!("In {year} Alpha reported {metric} of {value} kg.");
    vault.reading(
        &format!("doc{metric}{year}"),
        &body,
        &format!("Alpha|{metric}|stock|{year}|{value} kg|none|none|none|{metric}"),
    );
}

fn series(values: &[i32]) -> gates::RadarCounters {
    let mut ledger = Ledger::default();
    for (t, &value) in values.iter().enumerate() {
        annual(&mut ledger, "cargo", 2000 + t, value);
    }
    gates::compute(&ledger.state, None, &ledger.texts)
        .unwrap()
        .radar
}

#[test]
fn h5_persistent_steps_and_isolated_errors() {
    let mut rng = Rng(0x5641_4e54_4147_4505);
    let (mut hits, mut false_breaks) = (0, 0);
    for i in 0..20 {
        let n = 6 + rng.below(7);
        let at = if i % 4 == 0 {
            n - 2
        } else {
            2 + rng.below(n - 3)
        };
        let slope = rng.below(5) as i32 - 2;
        let shift = (35 + rng.below(55) as i32) * if i % 2 == 0 { 1 } else { -1 };
        let mut series0: Vec<_> = (0..n)
            .map(|t| 200 + slope * t as i32 + rng.below(3) as i32 - 1)
            .collect();
        let mut planted = series0.clone();
        for v in &mut planted[at..] {
            *v += shift;
        }
        let bad = rng.below(n);
        series0[bad] += shift;
        let detect = series(&planted);
        let control = series(&series0);
        assert_eq!(detect.singleton_metrics.total_metrics, 1);
        assert_eq!(control.singleton_metrics.singletons, 0);
        hits += usize::from(detect.regime_breaks.iter().any(|b| {
            b.period == (2000 + at).to_string()
                && b.kind == BreakKind::Level
                && b.metric == "cargo"
                && b.unit == "kg"
        }));
        false_breaks += usize::from(!control.regime_breaks.is_empty());
    }
    eprintln!("H5: {hits}/20 named breaks, {false_breaks}/20 false breaks");
    assert!(hits >= 16 && false_breaks <= 1);
}

#[test]
fn h5_four_period_boundary_and_persistent_change_in_slope() {
    for at in 0..4 {
        let mut smooth = [40, 42, 44, 46];
        smooth[at] += 80;
        assert!(series(&smooth).regime_breaks.is_empty());
    }
    assert_eq!(series(&[40, 42, 94, 96]).regime_breaks[0].period, "2002");
    // The trend has small rounding errors. A single extreme observation
    // must not serve as confirmation for a much smaller inferred shift.
    let spike = series(&[502, 505, 507, 512, 516, 518, 584, 530, 534, 536]);
    assert!(spike.regime_breaks.is_empty());
    let slope = series(&[10, 12, 14, 16, 18, 41, 64, 87, 110]);
    assert!(
        matches!(slope.regime_breaks.as_slice(), [b] if b.period=="2005" && b.kind==BreakKind::Slope),
        "{slope:?}"
    );
}

#[test]
fn h5_quarterly_changes_and_reporting_gaps_survive_canonical_month_ranges() {
    let mut vault = Ledger::default();
    for (q, value) in [(4, 96), (2, 42), (1, 40), (3, 94)] {
        let key = format!("2025-Q{q}");
        let body = format!("In {key} Alpha reported mass of {value} kg.");
        vault.reading(
            &format!("mass{q}"),
            &body,
            &format!("Alpha|mass|flow|{key}|{value} kg|none|none|none|mass"),
        );
        if q < 3 {
            let body = format!("In {key} Alpha reported cargo of 30 kg.");
            vault.reading(
                &format!("cargo{q}"),
                &body,
                &format!("Alpha|cargo|flow|{key}|30 kg|none|none|none|cargo"),
            );
        }
    }
    annual(&mut vault, "unrelated", 2026, 72);
    let radar = gates::compute(&vault.state, None, &vault.texts)
        .unwrap()
        .radar;
    assert!(
        matches!(radar.regime_breaks.as_slice(),
        [b] if b.metric == "mass" && b.period == "2025-07..2025-09"),
        "{radar:?}"
    );
    assert!(
        matches!(radar.stopped_reporting.as_slice(),
        [gap] if gap.metric == "cargo" && gap.latest_period == "2025-10..2025-12"),
        "{radar:?}"
    );
}

#[test]
fn h6_suppressed_table_transfer_still_exposes_the_passport() {
    let mut vault = Ledger::default();
    let table = "# Report\n## 2025 results\nA | 4101 | 5101 | 29\nB | 5202 | 3102 | 12\nTotal | 9303 | 8203 | 41";
    vault.add(
        "table",
        table,
        "C|3|asserted|unknown|2025 A is 29.\nM|Alpha|A|stock|2025|29|none|none|none|A\n\
         C|4|asserted|unknown|2025 B is 12.\nM|Alpha|B|stock|2025|12|none|none|none|B\n\
         C|5|asserted|unknown|2025 Total is 41.\nM|Alpha|Total|stock|2025|41|none|none|none|Total",
    );
    vault.add("next","In 2026 A was 32.\nIn 2026 B was 26.\nIn 2026 Total was 95.",
        "C|1|asserted|unknown|In 2026 A was 32.\nM|Alpha|A|stock|2026|32|none|none|none|A\n\
         C|2|asserted|unknown|In 2026 B was 26.\nM|Alpha|B|stock|2026|26|none|none|none|B\n\
         C|3|asserted|unknown|In 2026 Total was 95.\nM|Alpha|Total|stock|2026|95|none|none|none|Total");
    let report = gates::compute(&vault.state, None, &vault.texts).unwrap();
    assert_eq!(report.radar.unpriced_transfers, 0);
    // The shared heading is a measurement span. It counts exactly once,
    // while the unreferenced title remains in the uncovered sample.
    let census = &report.radar.sentence_census;
    assert_eq!((census.total, census.covered, census.uncovered), (8, 7, 1));
    assert_eq!(census.uncovered_samples[0].1, "# Report");
    assert!(
        matches!(report.gates.as_slice(), [Gate::OutOfScope{mismatches,witness,..}]
        if mismatches==&[Mismatch::Document,Mismatch::Period] && witness.contains("[table] 2025") && witness.contains("[next] 2026")),
        "{report:?}"
    );
    for st in vault.state.statements.values_mut() {
        let label = if st.id.as_str().starts_with("table") {
            "gross"
        } else {
            "net"
        };
        st.qualifiers.insert("regime".into(), label.into());
    }
    let changed = gates::compute(&vault.state, None, &vault.texts).unwrap();
    assert!(
        matches!(changed.gates.as_slice(),[Gate::OutOfScope{mismatches,..}]
        if mismatches==&[Mismatch::Document,Mismatch::Period,Mismatch::Regime])
    );
    let page = vantage::compute(&vault.state, &vault.texts, VantageRequest::default())
        .unwrap()
        .markdown();
    for label in [
        "Out of scope",
        "Document, Period, Regime",
        "[table] 2025",
        "[next] 2026",
    ] {
        assert!(page.contains(label), "{page}");
    }
}

#[test]
fn c8_wide_proof_is_visible_as_unchecked_and_never_as_a_world() {
    let mut vault = Ledger::default();
    // Chain 12 short 3-operand printed equations (total 37 variables > certify::MAX_VARS = 32)
    // plus one overlapping cycle equation so `solve_tree` falls back to `solve_phase1` -> `Stop::Limit`.
    for i in 0..24 {
        let m = format!("p{i}");
        let body = format!("All had {m} of 10 kg in 2025.");
        vault.reading(
            &m,
            &body,
            &format!("All|{m}|stock|2025|10 kg|none|none|none|had"),
        );
    }
    vault.reading(
        "s0",
        "All had s0 of 20 kg in 2025.",
        "All|s0|stock|2025|20 kg|none|none|none|had",
    );
    for k in 0..12 {
        let prev = format!("s{k}");
        let next = format!("s{}", k + 1);
        let a = format!("p{}", 2 * k);
        let b = format!("p{}", 2 * k + 1);
        let val = 20 + (k + 1) * 20;
        let body =
            format!("All had {next} of {val} kg in 2025, where {next} = {prev} + {a} + {b}.");
        vault.add(
            &format!("eq{k}"),
            &body,
            &format!(
                "C|1|asserted|unknown|{body}\n\
                 M|All|{next}|stock|2025|{val} kg|none|none|none|had\n\
                 R|sum|{next}|+{prev};+{a};+{b}"
            ),
        );
    }
    let cyc = "All had cyc of 20 kg in 2025, where cyc = p0 + p1.";
    vault.add(
        "cyc",
        cyc,
        "C|1|asserted|unknown|All had cyc of 20 kg in 2025, where cyc = p0 + p1.\n\
         M|All|cyc|stock|2025|20 kg|none|none|none|had\n\
         R|sum|cyc|+p0;+p1",
    );
    let view = vantage::compute(&vault.state, &vault.texts, VantageRequest::default()).unwrap();
    assert_eq!(view.radar.unknown_width, 1, "{view:?}");
    assert!(view.worlds.is_empty());
    assert_eq!(
        serde_json::to_value(&view).unwrap()["radar"]["unknown_width"],
        1
    );
    assert!(!view.markdown().contains("width or check limit"));
}

#[test]
fn radar_census_series_holes_and_zero_trial_bound() {
    let mut ledger = Ledger::default();
    annual(&mut ledger, "cargo", 2020, 42);
    annual(&mut ledger, "cargo", 2021, 43);
    annual(&mut ledger, "stockpile", 2022, 50);
    ledger.add(
        "gap",
        "Inventory rose.\n허가 조건이 남았다.\nNo report.",
        "C|1|asserted|unknown|Inventory rose.",
    );
    let r = gates::compute(&ledger.state, None, &ledger.texts)
        .unwrap()
        .radar;
    let c = &r.sentence_census;
    assert_eq!((c.total, c.covered, c.uncovered), (6, 4, 2));
    assert_eq!(
        c.uncovered_samples[0],
        (SourceId("gap".into()), "허가 조건이 남았다.".into())
    );
    assert_eq!(r.singleton_metrics.singletons, 1);
    assert_eq!(r.singleton_metrics.total_metrics, 2);
    assert!(
        matches!(r.stopped_reporting.as_slice(),[miss] if miss.metric=="cargo"
        && miss.last_reported=="2021" && miss.latest_period=="2022"),
        "{r:?}"
    );
    assert_eq!(
        (
            r.unpriced_transfers,
            r.unknown_width,
            r.slots_lost_to_agreement
        ),
        (0, 0, 0)
    );
    let partial = boreal(295, 0);
    let holes = gates::compute(&partial.state, None, &partial.texts).unwrap();
    assert_eq!(holes.radar.laws_missing_one_leg, 1, "{holes:?}");
    ledger
        .texts
        .insert(SourceId("gap".into()), "corrupted".into());
    assert!(
        gates::compute(&ledger.state, None, &ledger.texts)
            .unwrap_err()
            .contains("hash mismatch")
    );
    assert_eq!(gates::zero_event_upper_95(0), None);
    assert_eq!(gates::zero_event_upper_95(1), Some(0.95));
    assert!(gates::zero_event_upper_95(298).unwrap() > 0.01);
    assert!(gates::zero_event_upper_95(299).unwrap() < 0.01);
}

#[test]
fn five_word_jaccard_cutoff_and_flood_are_per_value() {
    // 11 shared shingles out of 20 in the union. One more unique
    // shingle must keep the other statement in a separate root.
    for (suffix, count) in [("", 1), (" extra", 2)] {
        let mut ledger = Ledger::default();
        let common =
            "In 2025 Alpha reported mass of 133 kg for the current reference batch of steel";
        let left = format!("{common} one two three four.");
        let right = format!("{common} five six seven eight nine{suffix}.");
        for (id, line) in [("a", left), ("b", right)] {
            ledger.reading(
                id,
                &line,
                "Alpha|mass|stock|2025|133 kg|none|none|none|mass",
            );
        }
        annual(&mut ledger, "mass", 2025, 71);
        let report = conservation::conserve(&ledger.state, None, &ledger.texts).unwrap();
        let slot = &report.slot_pressure[0];
        assert_eq!(slot.pressure.tension_items, 1);
        assert_eq!(gates::origin_roots(&slot.values[1]), (2, count));
        let radar = gates::compute(&ledger.state, None, &ledger.texts)
            .unwrap()
            .radar;
        assert_eq!(radar.flood, if count == 1 { 2 } else { 1 });
    }
}

fn permit(ledger: &mut Ledger) {
    let text = "Transfer requires prior regulator consent.";
    ledger.add(
        "permit",
        text,
        &format!("C|1|asserted|unknown|{text}\nH|all|transfer|sale|if regulator consent"),
    );
}

#[test]
fn h7_page_preserves_decisions_evidence_and_exact_next_check() {
    let mut ledger = boreal(345, 5);
    permit(&mut ledger);
    let thresholds = [floor()];
    let reference = worlds::compute(&ledger.state, None, &ledger.texts, &thresholds).unwrap();
    let request = VantageRequest {
        query: Some("closing inventory"),
        thresholds: &thresholds,
        ..Default::default()
    };
    let view = vantage::compute(&ledger.state, &ledger.texts, request).unwrap();
    let page = view.markdown();
    eprintln!("H7: {} tokens\n{page}", view.tokens_used);
    assert_eq!(view.worlds, reference);
    assert_eq!(view.radar.flood, 5);
    assert_eq!(view.radar.slots_lost_to_agreement, 0);
    assert_eq!(view.tokens_used, estimated_tokens(&page));
    assert!(view.tokens_used <= 600 && !view.silent);
    assert_eq!(view.omitted_for_budget, 0);
    assert_eq!(
        view.sections.iter().map(|s| s.heading).collect::<Vec<_>>(),
        [
            "DECISION",
            "CHECK NEXT",
            "WHO SAYS IT",
            "OPEN GATES",
            "NOT CHECKED"
        ]
    );
    assert!(page.contains(&reference[0].next_check));
    for term in [
        "Fails",
        "Holds",
        "Excluded",
        "-10",
        "295",
        "345",
        "5 documents, 1 origin",
        "derived, not stated by anyone",
        "regulator consent",
        "permit_s1",
    ] {
        assert!(page.contains(term), "{term} absent in {page}");
    }
    assert!(
        view.who_says_it
            .iter()
            .any(|x| x.value == "345" && x.documents == 5 && x.origins == 1 && !x.derived)
    );
    assert!(
        view.who_says_it
            .iter()
            .any(|x| x.value == "295" && x.documents == 0 && x.origins == 0 && x.derived)
    );
    let covered = vantage::compute(
        &ledger.state,
        &ledger.texts,
        VantageRequest {
            complement: Some(&page),
            ..request
        },
    )
    .unwrap();
    assert!(covered.silent && covered.sections.is_empty() && covered.omitted_as_covered > 0);
    assert_eq!(covered.markdown(), "");
    assert_eq!(covered.tokens_used, 0);
    assert_eq!(covered.worlds, reference);
    let partial = vantage::compute(
        &ledger.state,
        &ledger.texts,
        VantageRequest {
            complement: Some("We checked regulator consent and [close0_s1]."),
            ..request
        },
    )
    .unwrap();
    assert!(!partial.silent && partial.omitted_as_covered >= 2);
    assert!(!partial.markdown().contains("OPEN GATES"));
    assert!(!partial.markdown().contains("5 documents, 1 origin"));
    assert!(partial.markdown().contains("derived, not stated by anyone"));
    let unrelated = vantage::compute(
        &ledger.state,
        &ledger.texts,
        VantageRequest {
            complement: Some(
                "-345 MWh, 3450 MWh and 345.1 MWh. Refer to permit_s11 or close0_s10.",
            ),
            ..request
        },
    )
    .unwrap();
    assert_eq!(unrelated.omitted_as_covered, 0);
    assert_eq!(view, unrelated);
}

#[test]
fn h7_all_threshold_classes_survive_query_and_budget_changes() {
    let ledger = boreal(345, 1);
    for thresholds in [
        vec![
            floor(),
            Threshold::parse("closing_inventory < 320 MWh").unwrap(),
        ],
        vec![Threshold::parse("closing inventory >= 200 MWh").unwrap()],
        vec![Threshold::parse("closing inventory >= 295 MWh").unwrap()],
        vec![],
    ] {
        let reference = worlds::compute(&ledger.state, None, &ledger.texts, &thresholds).unwrap();
        for budget in [0, 1, 6, 27, 80, 192, 600, usize::MAX] {
            let page = vantage::compute(
                &ledger.state,
                &ledger.texts,
                VantageRequest {
                    query: Some("unrelated"),
                    thresholds: &thresholds,
                    budget_tokens: budget,
                    ..Default::default()
                },
            )
            .unwrap();
            assert_eq!(page.worlds, reference);
            let output = page.markdown();
            assert_eq!(page.tokens_used, estimated_tokens(&output));
            assert!(page.tokens_used <= budget.min(600));
            if budget == 80 {
                assert!(output.contains("omitted") && page.omitted_for_budget > 0);
            }
            if budget >= 600 && !thresholds.is_empty() {
                assert_eq!(
                    output.contains("The decision does not depend on this conflict"),
                    thresholds[0].label.contains("200"),
                    "{output}"
                );
            }
        }
    }
}

#[test]
fn h7_incomplete_search_never_sounds_exhaustive() {
    let mut ledger = Ledger::default();
    // Exceed both independent limits. A component just over MAX_SUSPECTS
    // can still have a complete provenance list within 600 tokens.
    for i in 0..2 * worlds::MAX_SUSPECTS {
        let raw = format!("{} kg", 101 + i * 7);
        let body = format!("Alpha recorded mass of {raw} in 2025.");
        ledger.reading(
            &format!("r{i}"),
            &body,
            &format!("Alpha|mass|stock|2025|{raw}|none|none|none|mass"),
        );
    }
    let view = vantage::compute(
        &ledger.state,
        &ledger.texts,
        VantageRequest {
            budget_tokens: usize::MAX,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(view.worlds.len(), 1);
    assert!(!view.worlds[0].complete);
    assert!(
        view.markdown().contains("at least") && view.markdown().contains("Enumeration stopped")
    );
    assert!(!view.markdown().contains("does not depend"));
    assert!(view.tokens_used <= 600 && view.omitted_for_budget > 0);
    assert!(
        view.markdown()
            .contains(&format!("{} items omitted", view.omitted_for_budget))
    );
    assert_eq!(view.tokens_used, estimated_tokens(&view.markdown()));
}

#[test]
fn h9_clean_balances_and_single_document_noise_add_no_tension() {
    for copies in [1, 5] {
        let mut ledger = boreal(295, copies);
        ledger.add(
            "noise",
            "The 2023 estimate mentions 7 kg.\nReview needed.",
            "C|1|asserted|unknown|The estimate mentions 7 kg.",
        );
        assert!(
            pack::vault_bundles(&ledger.state, None)
                .unwrap()
                .iter()
                .all(|b| b.kind != pack::BundleKind::Tension)
        );
        let view = vantage::compute(
            &ledger.state,
            &ledger.texts,
            VantageRequest {
                thresholds: &[floor()],
                ..Default::default()
            },
        )
        .unwrap();
        assert!(view.worlds.is_empty() && view.who_says_it.is_empty() && view.gates.is_empty());
        assert_eq!(view.radar.flood, 0);
        assert_eq!(view.radar.laws_missing_one_leg, 0);
        assert!(!view.markdown().contains("DECISION"));
        assert!(!view.markdown().contains("CHECK NEXT"));
    }
    let empty = vantage::compute(
        &State::default(),
        &BTreeMap::new(),
        VantageRequest::default(),
    )
    .unwrap();
    assert!(empty.silent && empty.markdown().is_empty());
}

#[test]
fn h6_mentions_are_scoped_and_refusals_remain_visible() {
    let mut ledger = Ledger::default();
    let clause = "Transfer requires the regulator's prior consent.";
    let unrelated = "The regulator published a new list of fees.";
    let reply = "Consent from the regulator was refused.";
    ledger.add(
        "term",
        clause,
        &format!(
            "C|1|asserted|unknown|{clause}\nH|all|transfer|sale|if the regulator's prior consent"
        ),
    );
    ledger.add(
        "fees",
        unrelated,
        &format!("C|1|asserted|unknown|{unrelated}"),
    );
    let open = vantage::compute(&ledger.state, &ledger.texts, VantageRequest::default()).unwrap();
    assert!(matches!(open.gates.as_slice(), [Gate::Open { .. }]));
    ledger.add("answer", reply, &format!("C|1|asserted|unknown|{reply}"));
    let view = vantage::compute(
        &ledger.state,
        &ledger.texts,
        VantageRequest {
            complement: Some(clause),
            ..Default::default()
        },
    )
    .unwrap();
    assert!(matches!(view.gates.as_slice(),[Gate::Addressed{by,..}] if by.len()==1));
    let rendered = view.markdown();
    let json = serde_json::to_value(&view.gates).unwrap();
    assert_eq!(json[0]["kind"], "addressed");
    assert_eq!(json[0]["quote"], clause);
    assert_eq!(json[0]["by"][0][1], reply);
    assert!(!rendered.contains(reply) && !rendered.contains("Addressed"));
    let q = InquiryId("only-term".into());
    ledger
        .state
        .inquiry_statements
        .insert(q.clone(), BTreeSet::from([StatementId("term_s1".into())]));
    ledger
        .texts
        .insert(SourceId("answer".into()), "out of scope".into());
    let restricted = vantage::compute(
        &ledger.state,
        &ledger.texts,
        VantageRequest {
            scope: Some(&q),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(restricted.gates, open.gates);
    assert!(!restricted.markdown().contains(reply));
}

#[test]
fn h6_one_mentioned_member_does_not_hide_an_unmentioned_inhibitor() {
    let mut ledger = Ledger::default();
    let term = "Transfer on sale requires regulator consent and is blocked by permit suspension.";
    let reply = "The regulator refused consent.";
    ledger.add(
        "rule",
        term,
        &format!(
            "C|1|asserted|unknown|{term}\nH|all|transfer|sale|if regulator consent|unless permit suspension"
        ),
    );
    ledger.add("reply", reply, &format!("C|1|asserted|unknown|{reply}"));
    let view = vantage::compute(&ledger.state, &ledger.texts, VantageRequest::default()).unwrap();
    assert!(matches!(
        view.gates.as_slice(),
        [Gate::Open { quote, .. }, Gate::Addressed { by, .. }]
            if quote == term && by == &[(StatementId("reply_s1".into()), reply.into())]
    ));
    let page = view.markdown();
    let json = serde_json::to_value(&view.gates).unwrap();
    assert_eq!(json[0]["kind"], "open");
    assert_eq!(json[1]["kind"], "addressed");
    assert_eq!(json[1]["by"][0][1], reply);
    assert!(page.contains("At least one condition") && !page.contains(reply));
}

#[test]
fn reporting_audit_distinguishes_an_unextracted_label_from_prior_period_text() {
    for (year, expected) in [(2022, 0), (2021, 1)] {
        let mut ledger = Ledger::default();
        annual(&mut ledger, "cargo", 2020, 51);
        annual(&mut ledger, "cargo", 2021, 61);
        let body = format!("In 2022 Alpha reported mass of 40 kg.\nCargo for {year} was 61 kg.");
        ledger.add("news",&body,"C|1|asserted|unknown|Alpha reported mass of 40 kg.\nM|Alpha|mass|stock|2022|40 kg|none|none|none|mass");
        let r = gates::compute(&ledger.state, None, &ledger.texts).unwrap();
        assert_eq!(r.radar.stopped_reporting.len(), expected, "{year} {r:?}");
        assert_eq!(r.radar.sentence_census.uncovered, 1);
    }
}

#[test]
fn h7_duplicate_and_converted_readings_do_not_create_an_unstated_value() {
    let mut ledger = Ledger::default();
    for (id, raw) in [("a", "42 kg"), ("b", "87000 g")] {
        let body = format!("In 2025 Alpha reported mass of {raw}.");
        ledger.reading(
            id,
            &body,
            &format!("Alpha|mass|stock|2025|{raw}|none|none|none|mass"),
        );
    }
    let req = VantageRequest {
        thresholds: &[Threshold::parse("mass >= 50 kg").unwrap()],
        ..Default::default()
    };
    let report = vantage::compute(&ledger.state, &ledger.texts, req).unwrap();
    assert_eq!(report.worlds[0].classes.len(), 2);
    assert_eq!(report.who_says_it.len(), 2, "{}", report.markdown());
    assert!(report.who_says_it.iter().all(|x| !x.derived));
}

#[test]
fn h5_independent_seed_final_two_periods_and_errors_at_every_position() {
    // Different seed, wider quantization noise and exactly two post-change
    // reports. Move an isolated error through the ends as well as the middle.
    let mut rng = Rng(0x51f4_635a_2f9b_7013);
    let (mut hits, mut false_breaks) = (0, 0);
    for trial in 0..20 {
        let direction = if trial < 10 { 1 } else { -1 };
        let mut values: Vec<_> = (0..10)
            .map(|t| 500 + direction * 4 * t + rng.below(5) as i32 - 2)
            .collect();
        let jump = direction * (55 + rng.below(35) as i32);
        let mut changed = values.clone();
        changed[8] += jump;
        changed[9] += jump;
        values[trial % 10] += jump;
        hits += usize::from(
            series(&changed)
                .regime_breaks
                .iter()
                .any(|b| b.period == "2008" && b.kind == BreakKind::Level),
        );
        false_breaks += usize::from(!series(&values).regime_breaks.is_empty());
    }
    eprintln!("H5 independent seed: {hits}/20 final steps, {false_breaks}/20 false breaks");
    assert!(hits >= 16 && false_breaks <= 1);
}

#[path = "wave_b/stage.rs"]
mod stage;
