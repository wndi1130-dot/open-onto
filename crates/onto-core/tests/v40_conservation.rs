//! Public-path regressions for ingest conservation, typed comparisons and checked proofs.
#![forbid(unsafe_code)]

use onto_core::{extract, model::*, pack, period, state, store::sha256_hex, text, units};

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

fn read(s: &mut State, id: &str, body: &str, reply: &str) {
    let src = source(id, body);
    let (facts, bad) = extract::parse_lines(reply, &text::sentences(body), &src, body, id);
    assert!(bad.is_empty(), "{id}: {bad:?}");
    let mut events = vec![Event::Source(src)];
    events.extend(facts);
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

fn claims(rows: &[(&str, &str)]) -> State {
    let mut s = State::default();
    for (i, (body, m)) in rows.iter().enumerate() {
        read(
            &mut s,
            &format!("doc{i}"),
            body,
            &format!("C|1|asserted|unknown|{body}\nM|{m}"),
        );
    }
    s
}

#[test]
fn tonne_is_exact_and_mt_is_ambiguous() {
    let kg = units::parse_unit("kg").unwrap();
    for u in ["t", "tonne", "tonnes"] {
        let t = units::parse_unit(u).unwrap();
        let converted = units::convert(units::Interval::new(19.2, 19.2).unwrap(), &t, &kg).unwrap();
        assert_eq!((converted.lo, converted.hi), (19200., 19200.));
    }
    assert_ne!(units::parse_unit("MT").unwrap().dim, kg.dim);
}

#[test]
fn accounting_parentheses_require_a_financial_literal() {
    for (raw, value) in [
        ("(1,204)", -1204.),
        ("($12.5M)", -12.5e6),
        ("(EUR 1.2M)", -1.2e6),
    ] {
        assert!(
            matches!(units::parse_measure(raw),Ok(CellValue::Measure{lo,hi,..}) if lo==value && hi==value),
            "{raw}"
        );
    }
    for raw in ["(41.9%)", "(2024)", "(1,204 kg)", "(12)"] {
        assert!(units::parse_measure(raw).is_err(), "{raw}");
    }
}

#[test]
fn split_year_precedes_month_and_preserves_calendars() {
    let key = |s: &str| period::parse(s).map(|p| p.period.key());
    assert_eq!(key("2011/12").as_deref(), Some("2011/12"));
    assert_ne!(key("2011/12"), key("December 2011"));
    assert_eq!(key("2026/27").as_deref(), Some("2026/27"));
    assert_ne!(key("2026/27"), key("DY 2026/27"));
    assert_ne!(key("FY 2023-24"), key("2023/24"));
    assert_eq!(key("2021-2025"), key("2021..2025"));
    assert_eq!(key("year-end 2025"), key("end-CY2025"));
    assert_ne!(key("end-2025"), key("end-FY2025"));
}

#[test]
fn leading_and_compound_literals_are_conserved() {
    for (raw, kind, val, unit, per) in [
        ("22.5% of revenue", "intensive", 22.5, "%", "revenue"),
        (
            "GBP 8,400 per 28-day cycle",
            "flow",
            8400.,
            "GBP",
            "28-day cycle",
        ),
        (
            "0.7 per million hours",
            "intensive",
            0.7,
            "1",
            "million hours",
        ),
        ("GBP 34,980/QALY", "intensive", 34980., "GBP", "QALY"),
        ("N = 640", "stock", 640., "1", ""),
        ("n=320", "stock", 320., "1", ""),
        ("132 (41.9%)", "intensive", 41.9, "%", ""),
        ("132 (41.9%)", "stock", 132., "1", ""),
        ("60/315 (19.0%)", "flow", 60., "1", "315"),
        ("58.4% (184/315)", "intensive", 58.4, "%", "315"),
    ] {
        let s = claims(&[(
            &format!("In 2025 Alpha reported {raw}."),
            &format!("Alpha|amount|{kind}|2025|{raw}|unknown|none|none|reported"),
        )]);
        let m = s
            .measurements
            .values()
            .next()
            .unwrap_or_else(|| panic!("{raw}"));
        assert_eq!((m.lo, m.hi, m.unit.as_str()), (val, val, unit), "{raw}");
        assert_eq!(
            m.per_denominator.as_deref().unwrap_or_default(),
            per,
            "{raw}"
        );
        assert_eq!(m.raw, raw);
    }
}

#[test]
fn own_currency_is_redundant_in_basis() {
    let s = claims(&[
        (
            "In 2025 Alpha reported FOB EUR 55.",
            "Alpha|price|flow|2025|EUR 55|FOB EUR|none|none|reported",
        ),
        (
            "In 2025 Alpha reported FOB EUR 82.",
            "Alpha|price|flow|2025|EUR 82|FOB|none|none|reported",
        ),
    ]);
    assert!(
        pack::vault_bundles(&s, None)
            .unwrap()
            .iter()
            .any(|b| b.kind == pack::BundleKind::Tension)
    );
}

mod proofs {
    use onto_core::{
        certify::{
            self, Phase, Rollup, Row, Stop, solve_phase1, verify_dual, verify_iis, verify_point,
        },
        rat::{BoxQ, Rat},
    };

    // Independent integer Fourier–Motzkin oracle. Every generated denominator
    // divides 12. No simplex code, rational arithmetic, or tolerance is reused.
    fn feasible(vars: usize, rows: &[Row]) -> bool {
        let mut system: Vec<Vec<i128>> = rows
            .iter()
            .map(|r| {
                let mut a = vec![0; vars + 1];
                for &(j, q) in &r.a {
                    assert_eq!(12 % q.d, 0);
                    a[j] += q.n * (12 / q.d);
                }
                assert_eq!(12 % r.b.d, 0);
                a[vars] = r.b.n * (12 / r.b.d);
                a
            })
            .collect();
        for _ in 0..vars {
            let mut next: Vec<_> = system
                .iter()
                .filter(|r| r[0] == 0)
                .map(|r| r[1..].to_vec())
                .collect();
            for pos in system.iter().filter(|r| r[0] > 0) {
                for neg in system.iter().filter(|r| r[0] < 0) {
                    let combined = pos
                        .iter()
                        .zip(neg)
                        .skip(1)
                        .map(|(p, n)| (-neg[0]) * p + pos[0] * n)
                        .collect();
                    next.push(combined);
                }
            }
            system = next;
        }
        system.iter().all(|r| r[0] >= 0)
    }

    #[test]
    fn exact_phase_one_and_minimal_cores_match_1500_seeded_systems() {
        let mut seed = 0x0bad_5eed_4030_u64;
        let mut random = |max: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 21) % max
        };
        let mut empty = 0;
        for case in 0..1500 {
            let n = 1 + random(3) as usize;
            let m = 1 + random(7) as usize;
            let mut rows = Vec::new();
            for k in 0..m {
                let mut q =
                    || Rat::new(i128::from(random(9)) - 4, 1 + i128::from(random(4))).unwrap();
                let mut a: Vec<_> = (0..n).map(|j| (j, q())).filter(|(_, q)| q.n != 0).collect();
                if case % 7 == 0 {
                    a.push((0, q()));
                }
                rows.push(Row::new(a, q(), if case % 3 == 0 { k / 2 } else { k }));
            }
            let oracle = feasible(n, &rows);
            match solve_phase1(n, &rows) {
                Phase::Point(point) => {
                    assert!(oracle, "false feasible at {case}");
                    assert!(verify_point(n, &rows, &point));
                }
                Phase::Empty(dual) => {
                    empty += 1;
                    assert!(!oracle, "false infeasible at {case}");
                    assert!(verify_dual(n, &rows, &dual));
                    let proof = certify::minimize_iis(n, &rows, &dual).unwrap();
                    assert!(verify_iis(n, &rows, &proof));
                    let core: Vec<_> = rows
                        .iter()
                        .filter(|r| proof.groups.contains(&r.group))
                        .cloned()
                        .collect();
                    assert!(!feasible(n, &core));
                    for g in &proof.groups {
                        let subset: Vec<_> =
                            core.iter().filter(|r| r.group != *g).cloned().collect();
                        assert!(feasible(n, &subset), "nonminimal group {g} at {case}");
                    }
                    let mut bad = proof.clone();
                    bad.dual.margin = Rat::ZERO;
                    assert!(!verify_dual(n, &rows, &bad.dual));
                    bad = proof;
                    bad.deletions.pop();
                    assert!(!verify_iis(n, &rows, &bad));
                }
                Phase::Unknown(why) => panic!("unexpected stop at {case}: {why:?} {rows:?}"),
            }
        }
        assert!((300..1200).contains(&empty), "one-sided generator: {empty}");
    }

    fn int(n: i128) -> Rat {
        Rat::integer(n)
    }
    fn span(a: i128, b: i128) -> BoxQ {
        BoxQ::new(int(a), int(b)).unwrap()
    }

    #[test]
    fn rational_limits_ties_and_rounded_zero() {
        assert_eq!(Rat::new(i128::MIN, i128::MIN), Ok(Rat::ONE));
        assert_eq!(int(i128::MIN).neg(), Err(Stop::Overflow));
        assert_eq!(int(i128::MIN).div(int(i128::MIN)), Ok(Rat::ONE));
        assert_eq!(int(i128::MAX).add(int(1)), Err(Stop::Overflow));
        assert_eq!(int(1).div(int(0)), Err(Stop::ZeroDivisor));
        assert!(
            Rat::new(i128::MAX, i128::MAX - 1)
                .unwrap()
                .cmp_checked(Rat::new(i128::MAX - 1, i128::MAX).unwrap())
                .unwrap()
                .is_gt()
        );
        let big = Rat::new(i128::MAX, 2).unwrap();
        assert_eq!(big.mul(Rat::new(2, i128::MAX).unwrap()), Ok(Rat::ONE));
        assert_eq!(
            BoxQ::literal("$0.0M", "USD", false).unwrap(),
            span(-50000, 50000)
        );
        assert_eq!(
            BoxQ::literal("($12.5M)", "USD", false).unwrap(),
            span(-12_550_000, -12_450_000)
        );
        assert_eq!(
            BoxQ::literal("19.2 t", "t", false).unwrap(),
            span(19150, 19250)
        );
        assert_eq!(
            BoxQ::literal("200,000", "1", true).unwrap(),
            span(150000, 250000)
        );
        assert_eq!(
            BoxQ::printed("1.0e2", int(1), false).unwrap(),
            span(95, 105)
        );
        assert_eq!(span(1, 3).div(span(-1, 0)), Err(Stop::ZeroDivisor));
        assert_eq!(serde_json::from_str::<Rat>(r#"["2","4"]"#).ok(), None);
        assert_eq!(
            serde_json::from_str::<Rat>(&serde_json::to_string(&big).unwrap()).unwrap(),
            big
        );
        assert!(!certify::strict_cycle([Rat::new(1, 3).unwrap(), int(3)]).unwrap());
        let below = Rat::new(999999999999999999, 1000000000000000000).unwrap();
        assert!(certify::strict_cycle([below]).unwrap());
        assert_eq!(solve_phase1(33, &[]), Phase::Unknown(Stop::Limit));
        assert_eq!(
            solve_phase1(1, &vec![Row::new(vec![], int(0), 0); 97]),
            Phase::Unknown(Stop::Limit)
        );
        assert_eq!(
            solve_phase1(1, &[Row::new(vec![(1, int(1))], int(-1), 0)]),
            Phase::Unknown(Stop::Invalid)
        );
    }

    #[test]
    fn rollups_realize_descendants_and_replay_signed_duals() {
        let mut bounds = [
            span(1, 5),
            span(0, 3),
            span(1, 20),
            span(-3, 2),
            span(12, 12),
        ];
        let tree = [
            Rollup {
                parent: 2,
                children: vec![(0, int(1)), (1, int(1))],
                offset: int(0),
            },
            Rollup {
                parent: 4,
                children: vec![(2, int(2)), (3, int(-1))],
                offset: int(1),
            },
        ];
        let Phase::Point(x) = certify::solve_tree(&bounds, &tree) else {
            panic!()
        };
        assert!(verify_point(
            5,
            &certify::tree_rows(&bounds, &tree).unwrap(),
            &x
        ));
        bounds[4] = span(23, 25);
        let Phase::Empty(d) = certify::solve_tree(&bounds, &tree) else {
            panic!()
        };
        assert_eq!(d.margin, int(3));
        let rows = certify::tree_rows(&bounds, &tree).unwrap();
        assert!(verify_dual(5, &rows, &d));
        let wide = certify::minimize_iis(5, &rows, &d).unwrap();
        assert!(wide.groups.len() > certify::MAX_DISPLAY_QUOTES);
        assert!(certify::verify_iis(5, &rows, &wide));
        let mut bad = tree;
        bad[1].children.push((0, int(1)));
        assert!(matches!(
            certify::solve_tree(&bounds, &bad),
            Phase::Unknown(Stop::Ambiguous)
        ));
    }

    #[test]
    fn coupled_system_requires_one_common_point() {
        let mut rows = vec![];
        for (g, cols) in [vec![0, 1], vec![1, 2], vec![0, 2], vec![0, 1, 2]]
            .into_iter()
            .enumerate()
        {
            rows.extend(
                Row::new(cols.into_iter().map(|j| (j, int(1))).collect(), int(1), g)
                    .equality()
                    .unwrap(),
            );
        }
        let Phase::Empty(d) = solve_phase1(3, &rows) else {
            panic!()
        };
        let core = certify::minimize_iis(3, &rows, &d).unwrap();
        assert_eq!(core.groups, vec![0, 1, 2, 3]);
        assert!(verify_iis(3, &rows, &core));
        let mut tampered = rows.clone();
        tampered[core.dual.weights[0].0].b = int(333);
        assert!(!verify_iis(3, &tampered, &core));
    }
}

use onto_core::{conservation, facet, frontier, table, twins};
use std::collections::{BTreeMap, BTreeSet};

fn report(s: &State) -> conservation::ConservationReport {
    conservation::conserve(s, None, &BTreeMap::new()).unwrap()
}

fn record_at(body: &str, raw: &str, period: &str) -> Measurement {
    let spans = text::sentences(body);
    let i = spans
        .iter()
        .position(|s| body[s.start as usize..s.end as usize].contains(raw))
        .unwrap()
        + 1;
    let reply = format!(
        "C|{i}|asserted|unknown|Alpha reported {raw}.\nM|Alpha|sales|flow|{period}|{raw}|unknown|none|none|sales"
    );
    let mut s = State::default();
    read(&mut s, "a", body, &reply);
    s.measurements
        .into_values()
        .next()
        .expect("a stored reading")
}

#[test]
fn account_zero_reconciles_every_rejection_under_the_original_quote() {
    let body = "In 2025 Alpha and Beta reported 42 kg and 15% of sales, or 16% of profit.";
    let reply = format!(
        "C|1|asserted|unknown|{body}\n\
        E|Beta|place\nE|Beta|person\n\
        M|Alpha|mass|stock|2025|42 kg\n\
        M|Beta|mass|stock|2025|42 kg\n\
        M|Alpha|mass|other|2025|42 kg\n\
        M|Alpha|rate|intensive|2025|5% of sales\n\
        M|Alpha|rate|intensive|2025|15% of sales, or 16% of profit\n\
        M|Alpha|malformed"
    );
    let (ev, bad, account) = extract::parse_lines_with_stats(
        &reply,
        &text::sentences(body),
        &source("a", body),
        body,
        "a",
    );
    assert_eq!(bad.len(), 5, "{bad:?}");
    assert_eq!(
        account,
        IngestStats {
            emitted_m: 6,
            stored_m: 1,
            rejected_raw_unparseable: 1,
            rejected_not_verbatim: 1,
            rejected_bad_kind: 1,
            rejected_ambiguous_entity: 1,
            rejected_malformed: 1,
            ..Default::default()
        }
    );
    assert_eq!(
        ev.iter()
            .filter(|e| matches!(e, Event::Measurement(_)))
            .count(),
        account.stored_m
    );
    assert_eq!(account.emitted_m, account.stored_m + account.rejected_m());
    assert!(report(&State::default()).ingest.is_none());
}

#[test]
fn currency_inheritance_needs_the_printed_own_currency() {
    for (printed, want) in [("Sales (EUR)", "EUR"), ("Sales (USD)", "1"), ("Sales", "1")] {
        let s = claims(&[(
            &format!("{printed} were 428 in 2025."),
            "Alpha|sales (EUR)|flow|2025|428|none|none|none|Sales",
        )]);
        assert_eq!(s.measurements.values().next().unwrap().unit, want);
    }
    assert_eq!(facet::basis("FOB EUR USD", "EUR"), "fob usd");
    assert_eq!(facet::basis("FOB EUR", "kg"), "fob eur");
}

#[test]
fn study_labels_are_quote_only_and_never_fiscal_dates() {
    for label in [
        "Month-12",
        "Month 12",
        "Day 7",
        "28-day cycle",
        "steady-state",
    ] {
        let m = record_at(&format!("At {label} Alpha recorded 42 kg."), "42 kg", label);
        assert!(m.period_grounded, "{label}: {m:?}");
        assert!(!record_at("In 2025 Alpha recorded 42 kg.", "42 kg", label).period_grounded);
        assert!(
            !record_at(
                &format!("# Report\n## {label}\nAlpha recorded 42 kg."),
                "42 kg",
                label
            )
            .period_grounded
        );
    }
    assert_ne!(
        period::parse_stated("Month-12"),
        period::parse_stated("Month 12")
    );
}

#[test]
fn cust1_table_counts_once_but_a_nearer_date_still_blocks_it() {
    for sep in [" | ", "   "] {
        let mut body = "# Report\n\n## FY 2023-24 Results\n\n".to_owned();
        for j in 1..=11 {
            body += &format!("Line {j}{sep}{} kg\n", j + 31);
        }
        body += &format!("Sales{sep}19.2 MT\n");
        let m = record_at(&body, "19.2 MT", "FY 2023-24");
        assert!(
            matches!(
                m.period_note.as_ref().map(|p| p.via),
                Some(PeriodVia::Heading { .. })
            ),
            "{m:?}"
        );
        let nearer = body.replace("Line 9", "FY 2025 proceeds");
        assert!(!record_at(&nearer, "19.2 MT", "FY 2023-24").period_grounded);
    }
    let s = claims(&[
        (
            "In FY 2023-24 Alpha reported 19.2 MT.",
            "Alpha|mass|flow|FY 2023-24|19.2 MT|none|none|none|reported",
        ),
        (
            "In FY 2023-24 Alpha reported 19,200 kg.",
            "Alpha|mass|flow|FY 2023-24|19,200 kg|none|none|none|reported",
        ),
    ]);
    assert!(pack::vault_bundles(&s, None).unwrap().is_empty());
    let q = onto_core::quotient::Quotient::with_texts(&s, &BTreeMap::new());
    let m = s.measurements.values().find(|m| m.unit == "MT").unwrap();
    assert_eq!(
        units::parse_unit(q.effective_unit(m)).unwrap(),
        units::parse_unit("t").unwrap()
    );
}

#[test]
fn document_field_needs_an_explicit_period_and_no_obstruction() {
    let base = "# Alpha\nPeriod: FY 2023-24\n\nSales reached 75 kg.";
    let m = record_at(base, "75 kg", "FY 2023-24");
    assert!(matches!(
        m.period_note.map(|p| p.via),
        Some(PeriodVia::DocHeader { .. })
    ));
    assert!(!matches!(
        record_at(base, "75 kg", "unknown")
            .period_note
            .map(|p| p.via),
        Some(PeriodVia::DocHeader { .. })
    ));
    for header in [
        "Filed: FY 2023-24",
        "Issued: FY 2023-24",
        "Period: FY 2023-24 or FY 2024-25",
        "Period: FY 2023-24\nFiled: 2026-02-14",
        "Period: FY 2023-24\nResults in 2025.",
        "Period: FY 2023-24\nLast year sales declined.",
    ] {
        assert!(
            !record_at(
                &format!("# Alpha\n{header}\nSales reached 75 kg."),
                "75 kg",
                "FY 2023-24"
            )
            .period_grounded,
            "{header}"
        );
    }
    let mut s = State::default();
    for (id, raw) in [("left", "75 kg"), ("right", "91 kg")] {
        read(
            &mut s,
            id,
            &base.replace("75 kg", raw),
            &format!(
                "C|3|asserted|unknown|Sales reached {raw}.\nM|Alpha|sales|flow|FY 2023-24|{raw}|none|none|none|Sales"
            ),
        );
    }
    let bs = pack::vault_bundles(&s, None).unwrap();
    assert!(!bs.is_empty());
    assert!(
        bs.iter()
            .all(|b| b.kind == pack::BundleKind::Fork && b.assumption_cost == 1),
        "{bs:?}"
    );
    assert!(onto_core::horizon::numeric_conflicts(&s, None).is_empty());
}

#[test]
fn document_header_shift_scores_and_rejects_all_25_stale_periods() {
    use twins::{OriginalReply, TwinOp, TwinReply, evaluate_twins, generate_twins};
    let mut stale = 0;
    for i in 0..25 {
        let year = 2001 + i;
        let period = format!("FY {year}-{:02}", (year + 1) % 100);
        let body = format!("Period: {period}\nSales reached 75 kg.");
        let numbered = extract::format_numbered_sentences(&body, &text::sentences(&body));
        let twin = generate_twins(&format!("w{i}"), &numbered, 24)
            .into_iter()
            .find(|t| t.op() == TwinOp::DocHeaderShift)
            .expect("reporting-field edit");
        let (before, after) = twin.edit();
        assert_eq!(before, period);
        assert_eq!(twin.prompt_text(), numbered.replacen(before, after, 1));
        let changed = body.replacen(before, after, 1);
        assert!(record_at(&body, "75 kg", before).period_grounded);
        stale += usize::from(record_at(&changed, "75 kg", before).period_grounded);
        assert!(record_at(&changed, "75 kg", after).period_grounded);
        let reply = |p: &str| {
            format!(
                "C|2|asserted|unknown|Sales reached 75 kg.\nM|Alpha|sales|flow|{p}|75 kg|unknown|none|none|Sales"
            )
        };
        let check = |p: &str| {
            evaluate_twins(
                &[OriginalReply {
                    window_id: twin.window_id().into(),
                    model: "m".into(),
                    reply: reply(before),
                }],
                &[TwinReply {
                    twin: &twin,
                    model: "m".into(),
                    reply: reply(p),
                }],
            )
            .sensitivity["m"][&TwinOp::DocHeaderShift]
                .clone()
        };
        assert_eq!(check(before).rubber_stamped, 1);
        assert_eq!(check(after).reflected, 1);
    }
    assert_eq!(stale, 0);
}

#[test]
fn unlabelled_invoice_lines_stay_quarantined() {
    let mut s = State::default();
    read(
        &mut s,
        "bill",
        "Invoice lines\nA   EUR 125\nB   EUR 322",
        "C|2|asserted|unknown|A is EUR 125\nM|Alpha|price|stock|unknown|EUR 125|none|none|none|A\n\
         C|3|asserted|unknown|B is EUR 322\nM|Alpha|price|stock|unknown|EUR 322|none|none|none|B",
    );
    assert_eq!(report(&s).gauge.skipped_underkeyed, 2);
    assert!(pack::vault_bundles(&s, None).unwrap().is_empty());
}

fn findings(s: &State) -> Vec<pack::WitnessBundle> {
    pack::vault_bundles(s, None).unwrap()
}

#[test]
fn assumptions_must_be_named_unique_and_cross_source() {
    let make = |a: &str, b: &str| {
        claims(&[
            (
                "In 2025 Alpha recorded 31 kg.",
                &format!("Alpha|mass|stock|2025|31 kg|{a}|none|none|recorded"),
            ),
            (
                "In 2025 Alpha recorded 58 kg.",
                &format!("Alpha|mass|stock|2025|58 kg|{b}|none|none|recorded"),
            ),
        ])
    };
    let s = make("ITT", "RPSFTM");
    let bs = findings(&s);
    let [f] = bs.as_slice() else {
        panic!("{bs:?}");
    };
    assert_eq!(f.kind, pack::BundleKind::Fork);
    assert_eq!(f.assumption_cost, 1);
    assert_eq!(f.assumptions.len(), 1);
    assert!(f.assumptions[0].contains("basis: ITT vs RPSFTM"));
    assert!(f.assumptions[0].contains("unprinted"));
    assert!(report(&s).gauge.conflicts.is_empty());
    for status in [
        "f",
        "E",
        "forecast",
        "target",
        "guidance",
        "estimate",
        "pro forma",
        "preliminary",
        "budget",
        "design",
        "consensus",
        "hypothetical",
    ] {
        assert!(
            !findings(&make(status, "verified"))
                .iter()
                .any(|b| b.kind != pack::BundleKind::Distinction),
            "{status}"
        );
    }
    let s = make("ITT", "none");
    let bs = findings(&s);
    assert!(
        bs.iter()
            .any(|b| b.assumptions.iter().any(|x| x.contains("'ITT'")))
    );
    let mut same = State::default();
    read(
        &mut same,
        "one",
        "In 2025 the first value was 31 kg. In 2025 the second was 58 kg.",
        "C|1|asserted|unknown|In 2025 the first value was 31 kg.\nM|Alpha|mass|stock|2025|31 kg|first|none|none|first\n\
         C|2|asserted|unknown|In 2025 the second was 58 kg.\nM|Alpha|mass|stock|2025|58 kg|second|none|none|second",
    );
    assert!(findings(&same).is_empty());
}

#[test]
fn fragile_rounding_is_a_fork_and_two_premises_never_escape() {
    let make = |basis: &str| {
        claims(&[
            (
                "In 2025 the amount was 200,000 kg.",
                "Alpha|amount|stock|2025|200,000 kg|none|none|none|amount",
            ),
            (
                "In 2025 the amount was 202,501 kg.",
                &format!("Alpha|amount|stock|2025|202,501 kg|{basis}|none|none|amount"),
            ),
        ])
    };
    let bs = findings(&make("none"));
    assert_eq!(bs.len(), 1);
    assert_eq!(bs[0].kind, pack::BundleKind::Fork);
    assert_eq!(bs[0].assumptions, [facet::ROUNDING_ASSUMPTION]);
    let s = make("other");
    assert!(report(&s).assumptions.multi_assumption_suppressed > 0);
    assert!(
        !findings(&s)
            .iter()
            .any(|b| matches!(b.kind, pack::BundleKind::Tension | pack::BundleKind::Fork))
    );
}

fn boreal(closing_basis: &str) -> State {
    claims(&[
        (
            "Boreal reported closing battery inventory of 240 MWh at end-2024.",
            "Boreal|closing battery inventory|stock|end-2024|240 MWh|reported|none|none|closing",
        ),
        (
            "Boreal reported battery inventory inflow of 95 MWh in 2025.",
            "Boreal|battery inventory inflow|flow|2025|95 MWh|reported|none|none|inflow",
        ),
        (
            "Boreal reported battery inventory outflow of 40 MWh in 2025.",
            "Boreal|battery inventory outflow|flow|2025|40 MWh|reported|none|none|outflow",
        ),
        (
            &format!("Boreal {closing_basis} closing battery inventory of 345 MWh at end-2025."),
            &format!(
                "Boreal|closing battery inventory|stock|end-2025|345 MWh|{closing_basis}|none|none|closing"
            ),
        ),
    ])
}

#[test]
fn boreal_stem_bridge_has_an_independently_verifiable_quote_minimal_proof() {
    let s = boreal("reported");
    let r = report(&s);
    let [f] = r.balances.findings.as_slice() else {
        panic!("{:?}", r.balances);
    };
    assert_eq!(r.balances.trees, 1);
    assert_eq!(f.arithmetic, "240 + 95 - 40 = 295 != 345 MWh");
    let p = f.proof.as_ref().unwrap();
    assert!(p.verify());
    assert_eq!(p.quotes.len(), 4);
    assert_eq!(p.iis.groups.len(), 5);
    assert!(p.iis.groups.contains(&p.laws[0].group));
    assert!(p.laws[0].group >= p.quotes.len());
    for &g in &p.iis.groups {
        let rows: Vec<_> = p.rows.iter().filter(|r| r.group != g).cloned().collect();
        assert!(matches!(
            onto_core::certify::solve_phase1(p.variables.len(), &rows),
            onto_core::certify::Phase::Point(_)
        ));
    }
    assert!(
        findings(&s)
            .iter()
            .any(|b| b.kind == pack::BundleKind::Tension)
    );
    let fs = findings(&boreal("verified"));
    let f = fs.iter().find(|b| b.arithmetic.contains("295")).unwrap();
    assert_eq!(f.kind, pack::BundleKind::Fork);
    assert_eq!(f.assumptions, ["basis: reported vs verified"]);
    assert!(findings(&boreal("forecast")).is_empty());
}

#[test]
fn licensed_numerator_must_be_unique_in_its_own_named_family() {
    let rows = [
        (
            "In 2025 Alpha reported 17 containers.",
            "Alpha|containers|stock|2025|17|none|none|none|containers",
        ),
        (
            "In 2025 unit mass was 12 kg per containers.",
            "Alpha|unit mass|intensive|2025|12 kg|none|containers|none|unit mass",
        ),
        (
            "In 2025 total mass was 315 kg.",
            "Alpha|total mass|stock|2025|315 kg|none|none|none|total mass",
        ),
        (
            "In 2025 mass was 514 kg.",
            "Alpha|mass|stock|2025|514 kg|none|none|none|mass",
        ),
    ];
    let r = report(&claims(&rows[..3]));
    assert_eq!(r.gauge.conflicts.len(), 1, "{:?}", r.gauge);
    let r = report(&claims(&rows));
    assert!(r.gauge.conflicts.is_empty());
    assert!(r.gauge.skipped_ambiguous > 0);
    let mut no_name = rows;
    no_name[2] = (
        "In 2025 another quantity was 315 kg.",
        "Alpha|unrelated|stock|2025|315 kg|none|none|none|another",
    );
    assert!(report(&claims(&no_name[..3])).gauge.conflicts.is_empty());
    no_name[1] = (
        "In 2025 unit mass was 12 kg.",
        "Alpha|unit mass|intensive|2025|12 kg|none|none|none|unit mass",
    );
    assert!(report(&claims(&no_name)).gauge.conflicts.is_empty());
}

#[test]
fn table_needs_two_independent_columns_and_small_chance_bound() {
    let discover = |body: &str| {
        table::discover(&BTreeMap::from([(
            SourceId("table".into()),
            body.to_owned(),
        )]))
    };
    assert!(discover("A | 2141\nB | 5922\nTotal | 8063").is_empty());
    assert!(discover("A | 2141 | 4282\nB | 5922 | 11844\nTotal | 8063 | 16126").is_empty());
    assert!(discover("A   1   3\nB   3   1\nTotal   4   4").is_empty());
    assert!(discover("A | 2141 | 5101\nB | 5922 | 3102\nGamma | 8063 | 8203").is_empty());
    for sep in ["  ", " | "] {
        let body = format!(
            "A{sep}2141{sep}5101{sep}29\nB{sep}5922{sep}3102{sep}12\nTotal{sep}8063{sep}8203{sep}83"
        );
        let found = discover(&body);
        assert_eq!(found.len(), 1, "{body:?}");
        assert_eq!(found[0].independent_columns, [0, 1]);
        assert!(
            found[0]
                .expected_chance
                .cmp_checked(onto_core::rat::Rat::new(1, 1000).unwrap())
                .unwrap()
                .is_le()
        );
    }
}

#[test]
fn net_of_requires_every_named_deduction() {
    let rows = [
        (
            "Alpha had EUR 145 income in 2025.",
            "Alpha|income|flow|2025|EUR 145|none|none|none|income",
        ),
        (
            "Alpha had EUR 33 fees in 2025.",
            "Alpha|fees|flow|2025|EUR 33|none|none|none|fees",
        ),
        (
            "Alpha had EUR 85 income net of fees in 2025.",
            "Alpha|income|flow|2025|EUR 85|none|none|fees|income",
        ),
    ];
    let r = report(&claims(&rows));
    assert!(
        r.balances
            .findings
            .iter()
            .any(|f| f.arithmetic == "145 - 33 = 112 != 85 EUR"),
        "{:?}",
        r.balances
    );
    assert!(
        report(&claims(&[rows[0], rows[2]]))
            .balances
            .findings
            .is_empty()
    );
}

fn partition(whole: &str, parts: &[&str], s: &mut State) {
    for (i, part) in parts.iter().enumerate() {
        let body = format!("{part} belongs to {whole}.");
        read(
            s,
            &format!("link{i}"),
            &body,
            &format!("C|1|asserted|unknown|{body}\nL|{part}|part_of|{whole}"),
        );
    }
}

#[test]
fn pooled_ratio_with_no_printed_per_has_no_hull_or_complement() {
    for name in ["hazard ratio", "odds ratio", "index"] {
        let mut s = claims(&[
            (
                &format!("All had {name} 0.55 in 2025."),
                &format!("All|{name}|intensive|2025|0.55|none|none|none|had"),
            ),
            (
                &format!("North had {name} 0.72 in 2025."),
                &format!("North|{name}|intensive|2025|0.72|none|none|none|had"),
            ),
            (
                &format!("South had {name} 0.81 in 2025."),
                &format!("South|{name}|intensive|2025|0.81|none|none|none|had"),
            ),
        ]);
        partition("All", &["North", "South"], &mut s);
        let holes = report(&s).holes;
        assert!(
            !holes
                .findings
                .iter()
                .any(|f| f.code == conservation::NecessityCode::ConvexHullViolation)
        );
        assert!(
            !holes
                .holes
                .iter()
                .any(|h| h.kind == conservation::HoleKind::Complement)
        );
        assert!(findings(&s).is_empty());
    }
}

fn parts(whole: &str) -> State {
    let mut s = claims(&[
        (
            &format!("All had {whole} in 2025."),
            &format!("All|mass|stock|2025|{whole}|none|none|none|had"),
        ),
        (
            "North had 173 kg in 2025.",
            "North|mass|stock|2025|173 kg|none|none|none|had",
        ),
        (
            "South had 224 kg in 2025.",
            "South|mass|stock|2025|224 kg|none|none|none|had",
        ),
    ]);
    partition("All", &["North", "South"], &mut s);
    s
}

fn packet(s: &State, draft: Option<&str>, expand: bool, budget: usize) -> pack::Packet {
    let ranked: Vec<_> = s
        .statements
        .values()
        .map(|st| ("statement".into(), st.id.0.clone(), st.text.clone()))
        .collect();
    frontier::compile_packet(
        s,
        None,
        &BTreeMap::new(),
        frontier::Request {
            query: "Alpha",
            ranked: &ranked,
            retrieved_sources: &BTreeSet::new(),
            budget,
            complement: draft,
        },
        expand,
    )
    .unwrap()
}

#[test]
fn non_exhaustive_parts_only_object_to_overshoot_and_show_large_residuals() {
    let low = parts("311 kg");
    let r = report(&low);
    let [finding] = r.balances.findings.as_slice() else {
        panic!("{:?}", r.balances);
    };
    assert_eq!(finding.assumption_cost, 0);
    assert!(finding.proof.as_ref().unwrap().verify());
    assert!(finding.arithmetic.contains("397 > 311"));
    assert!(
        packet(&low, None, true, 4000)
            .expansion
            .iter()
            .any(|c| c.kind == frontier::SignalKind::E1)
    );
    for (whole, expected) in [("437 kg", 0), ("488 kg", 1)] {
        let s = parts(whole);
        let r = report(&s);
        assert!(r.balances.findings.is_empty());
        assert_eq!(r.balances.residuals.len(), expected);
        assert_eq!(
            packet(&s, None, true, 4000)
                .expansion
                .iter()
                .filter(|c| c.kind == frontier::SignalKind::E3)
                .count(),
            expected
        );
    }
}

fn law_vault(law: &str, observed: Option<&str>) -> State {
    let mut s = State::default();
    let body = "In 2025 Alpha set limit at 151 kg for base plus extra.";
    read(
        &mut s,
        "result",
        body,
        &format!(
            "C|1|asserted|unknown|{body}\nM|Alpha|limit|stock|2025|151 kg|list|none|none|limit\nR|{law}|limit|+base;+extra"
        ),
    );
    let mut add = |id: &str, name: &str, raw: &str, b: &str| {
        let body = format!("In 2025 the {b} {name} was {raw}.");
        read(
            &mut s,
            id,
            &body,
            &format!(
                "C|1|asserted|unknown|{body}\nM|Alpha|{name}|stock|2025|{raw}|{b}|none|none|{name}"
            ),
        );
    };
    add("base", "base", "63 kg", "list");
    if let Some(raw) = observed {
        add("extra", "extra", raw, "list");
    }
    s
}

#[test]
fn r_lines_are_quote_licensed_and_cannot_be_replayed_as_v4() {
    let body = "In 2025 Alpha reports subtotal 218 kg for apples plus pears.";
    let prefix = format!(
        "C|1|asserted|unknown|{body}\nM|Alpha|subtotal|stock|2025|218 kg|none|none|none|subtotal"
    );
    let parse = |law: &str| {
        extract::parse_lines(
            &format!("{prefix}\n{law}"),
            &text::sentences(body),
            &source("a", body),
            body,
            "a",
        )
    };
    for law in [
        "R|sum|total|+apples;+pears",
        "R|sum|subtotal|+apples;+invented",
        "R|sum|subtotal|+apples;+apples",
        "R|bad|subtotal|+apples;+pears",
    ] {
        let (events, bad) = parse(law);
        assert_eq!(bad.len(), 1);
        assert!(!events.iter().any(|e| matches!(e, Event::Law(_))));
    }
    let (mut events, bad) = parse("R|sum|subtotal|+apples;+pears");
    assert!(bad.is_empty(), "{bad:?}");
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Law(_)) && e.min_version() == 5)
    );
    events.insert(0, Event::Source(source("a", body)));
    let mut b = Batch {
        v: 4,
        id: BatchId("b".into()),
        at: Ts(1),
        actor: Actor::Human,
        events,
    };
    assert!(state::apply(&mut State::default(), &b).is_err());
    b.v = 5;
    let mut s = State::default();
    state::apply(&mut s, &b).unwrap();
    assert_eq!(s.laws.len(), 1);
    let mut forged = b.clone();
    let Event::Law(law) = forged
        .events
        .iter_mut()
        .find(|e| matches!(e, Event::Law(_)))
        .unwrap()
    else {
        unreachable!()
    };
    law.operands[0].1 = "peach".into();
    assert!(state::apply(&mut State::default(), &forged).is_err());
}

#[test]
fn printed_products_check_units_and_division_without_searching_for_a_match() {
    let mut s = State::default();
    read(
        &mut s,
        "r",
        "In 2025 Alpha reports mass 518 kg as amount times rate.",
        "C|1|asserted|unknown|Mass equals amount times rate.\nM|Alpha|mass|stock|2025|518 kg|none|none|none|mass\nR|product|mass|+amount;+rate",
    );
    read(
        &mut s,
        "x",
        "In 2025 Alpha reports amount 31.",
        "C|1|asserted|unknown|In 2025 amount was 31.\nM|Alpha|amount|stock|2025|31|none|none|none|amount",
    );
    read(
        &mut s,
        "y",
        "In 2025 Alpha reports rate 11 kg.",
        "C|1|asserted|unknown|In 2025 rate was 11 kg.\nM|Alpha|rate|stock|2025|11 kg|none|none|none|rate",
    );
    let r = report(&s);
    assert!(
        r.balances
            .findings
            .iter()
            .any(|f| f.arithmetic.contains("341 != 518 kg")),
        "{:?}",
        r.balances
    );
    s.laws.clear();
    assert!(report(&s).balances.findings.is_empty());
}

#[test]
fn missing_leg_is_precommitted_and_only_printed_alternatives_create_live_flips() {
    let s = law_vault("sum", None);
    let p = packet(&s, None, true, 4000);
    let missing = p
        .expansion
        .iter()
        .find(|c| c.kind == frontier::SignalKind::E2)
        .unwrap();
    assert_eq!(missing.commitment.as_deref().unwrap().len(), 64);
    assert_eq!(
        report(&s).balances.missing[0].interval,
        onto_core::rat::BoxQ::new(87.into(), 89.into()).unwrap()
    );
    assert_eq!(packet(&s, None, true, 4000), p);
    let mut s = law_vault("at_most", Some("42 kg"));
    assert!(report(&s).balances.flips.is_empty());
    read(
        &mut s,
        "alt",
        "In 2025 the retail extra was 124 kg.",
        "C|1|asserted|unknown|The retail extra was 124 kg.\nM|Alpha|extra|stock|2025|124 kg|retail|none|none|extra",
    );
    let r = report(&s);
    assert_eq!(r.balances.flips.len(), 1, "{:?}", r.balances);
    let p = packet(&s, None, true, 4000);
    let flip = p
        .expansion
        .iter()
        .find(|c| c.kind == frontier::SignalKind::E4)
        .unwrap();
    assert!(flip.explanation.contains("42 kg") && flip.explanation.contains("124 kg"));
}

#[test]
fn transaction_references_link_unretrieved_evidence_and_exclude_dates_and_unit_literals() {
    use onto_core::quotient::{Quotient, printed_identifiers};
    let ids = printed_identifiers(
        "BL-SG-401 NP-BAPA-2024-03 PO-1182 #AB19 2025-04-01 FY2025 1500kg 123456",
    );
    assert_eq!(
        ids,
        BTreeSet::from(["BL-SG-401", "NP-BAPA-2024-03", "PO-1182", "#AB19"].map(String::from))
    );
    let mut s = State::default();
    let mut texts = BTreeMap::new();
    for (id, raw) in [
        ("seen", "Reference BL-SG-401 arrived."),
        ("unseen", "Reference BL-SG-401 was amended."),
        ("other", "Reference BL-SG-402 arrived."),
    ] {
        read(&mut s, id, raw, &format!("C|1|asserted|unknown|{raw}"));
        texts.insert(SourceId(id.into()), raw.to_owned());
    }
    let q = Quotient::with_texts(&s, &texts);
    assert_eq!(q.doc_identifiers["BL-SG-401"].len(), 2);
    assert!(!q.doc_identifiers.contains_key("BL-SG-402"));
    let get = |draft: Option<&str>| {
        frontier::compute_cards(
            &s,
            None,
            &texts,
            frontier::Request {
                query: "arrived",
                ranked: &[],
                retrieved_sources: &BTreeSet::from([SourceId("seen".into())]),
                budget: 4000,
                complement: draft,
            },
        )
        .unwrap()
    };
    let cards = get(None);
    assert_eq!(cards.len(), 1);
    assert_eq!(cards[0].kind, frontier::SignalKind::E6);
    assert_eq!(cards[0].support[0].source.as_str(), "unseen");
    assert!(get(Some("The amendment appears in [unseen].")).is_empty());
}

fn simpson(axis: onto_core::contrast::Axis) -> State {
    use onto_core::contrast::Axis;
    let mut s = State::default();
    for (j, (who, pct, count)) in [
        ("North", 80, 200),
        ("South", 30, 800),
        ("North", 70, 500),
        ("South", 20, 500),
    ]
    .into_iter()
    .enumerate()
    {
        let side = if j < 2 { "early" } else { "late" };
        let year = if axis == Axis::Period && j < 2 {
            2024
        } else {
            2025
        };
        let basis = if axis == Axis::Basis { side } else { "none" };
        let q = match axis {
            Axis::Arm => format!("Q|arm|{side}\n"),
            Axis::Cohort => format!("Q|cohort|{side}\n"),
            _ => String::new(),
        };
        let body = format!("In {year} {who} {side} success was {pct}% across {count} cases.");
        let reply = format!(
            "C|1|asserted|unknown|{body}\n{q}M|{who}|success|intensive|{year}|{pct}%|{basis}|cases|none|success\nM|{who}|cases|stock|{year}|{count}|{basis}|none|none|cases"
        );
        read(&mut s, &format!("cell{j}"), &body, &reply);
    }
    partition("All", &["North", "South"], &mut s);
    s
}

#[test]
fn strict_simpson_decomposition_works_on_exactly_one_coordinate() {
    use onto_core::{contrast::Axis, rat::Rat};
    for axis in [Axis::Period, Axis::Arm, Axis::Cohort, Axis::Basis] {
        let s = simpson(axis);
        let r = report(&s);
        let [reversal] = r.contrasts.reversals.as_slice() else {
            panic!("{axis:?}: {:?}", r.contrasts);
        };
        assert_eq!(reversal.axis, axis);
        let d = &reversal.decomposition;
        assert_eq!(d.point_rate, Rat::new(-1, 10).unwrap());
        assert_eq!(d.point_mix, Rat::new(3, 20).unwrap());
        assert_eq!(d.point_delta, Rat::new(1, 20).unwrap());
        assert_eq!(d.delta.sign(), 1);
        let bs = findings(&s);
        assert!(
            bs.iter().any(|b| b.kind == pack::BundleKind::Reversal),
            "{bs:?}"
        );
        assert!(
            !bs.iter().any(|b| b.kind == pack::BundleKind::Tension),
            "{bs:?}"
        );
        let p = packet(&s, None, true, 4000);
        assert!(
            p.expansion
                .iter()
                .any(|c| c.kind == frontier::SignalKind::E5),
            "{p:?}"
        );
    }
}

#[test]
fn unresolved_interval_sign_is_never_a_reversal() {
    use onto_core::{
        contrast::{Cell, decompose},
        rat::BoxQ,
    };
    let r = |lo: i128, hi: i128, w: i128| Cell {
        rate: BoxQ::new(lo.into(), hi.into()).unwrap(),
        weight: BoxQ::point(w.into()),
    };
    let rows = [[r(78, 82, 2), r(70, 72, 4)], [r(28, 32, 8), r(20, 22, 6)]];
    let d = decompose(&rows, [None, None]).unwrap();
    assert!(d.point_delta.n > 0 && d.delta.sign() == 0);
    assert!(!d.reversal);
    let rows = [[r(75, 85, 2), r(65, 75, 5)], [r(28, 32, 8), r(19, 21, 5)]];
    assert!(!decompose(&rows, [None, None]).unwrap().reversal);
}

#[test]
fn expansion_is_bounded_silent_when_covered_and_cannot_create_o9_debt() {
    let s = boreal("reported");
    let plain = packet(&s, None, false, 4000);
    let expanded = packet(&s, None, true, 4000);
    assert_eq!(plain.bundles, expanded.bundles);
    assert!(!expanded.expansion.is_empty());
    assert!(!expanded.markdown().contains("H¹"));
    for n in [0, 1, 50, 250, 700, 1500, 4000, 10000] {
        let p = packet(&s, None, true, n);
        assert!(p.tokens_used <= n);
        assert_eq!(p.reserved_for_relevance, n.div_ceil(2));
        assert!(p.expansion.len() <= 5);
        let cost = frontier::tokens(&p.expansion);
        assert!(cost <= 600.min(n / 5));
        assert!(cost + p.bundles.tokens_used <= n / 2);
        assert_eq!(
            p.tokens_used,
            p.relevant.iter().map(|x| x.tokens).sum::<usize>() + cost + p.bundles.tokens_used
        );
    }
    let covered = packet(&s, Some(&expanded.markdown()), true, 4000);
    assert_eq!(plain.markdown().as_bytes(), covered.markdown().as_bytes());
    assert_eq!(
        serde_json::to_value(&plain).unwrap(),
        serde_json::to_value(&covered).unwrap()
    );
    let mut only = expanded.clone();
    let mut fork = only.bundles.chosen[0]
        .clone()
        .into_fork("basis: A vs B".into());
    fork.id = "first".into();
    let mut reversal = only.bundles.chosen[0].clone().into_reversal();
    reversal.id = "second".into();
    let distinction = only.bundles.chosen[0]
        .clone()
        .into_distinction(BTreeSet::new());
    only.bundles.chosen = vec![fork, reversal, distinction];
    let json = serde_json::to_value(&only).unwrap();
    assert_eq!(json["bundles"]["chosen"][0]["kind"], "fork");
    assert_eq!(json["bundles"]["chosen"][1]["kind"], "reversal");
    let back: pack::Packet = serde_json::from_value(json).unwrap();
    assert_eq!(back, only);
    assert_eq!(pack::check_discharge("", &back).unwrap().balance.total, 0);
    assert_eq!(
        pack::check_discharge("", &back.bundles.chosen)
            .unwrap()
            .balance
            .total,
        0
    );
    assert!(pack::check_discharge("", &plain).unwrap().balance.residual > 0);
    let mut old = serde_json::to_value(&plain).unwrap();
    for b in old["bundles"]["chosen"].as_array_mut().unwrap() {
        b.as_object_mut().unwrap().remove("assumption_cost");
        b.as_object_mut().unwrap().remove("assumptions");
    }
    assert_eq!(serde_json::from_value::<pack::Packet>(old).unwrap(), plain);
}

#[test]
fn overhead_context_is_counted_once_as_outside_the_owned_window() {
    let body = "In 2025 Alpha sold 15 kg.\nIn 2025 Alpha sold 26 kg.";
    let reply = "C|1|asserted|unknown|Alpha sold 15 kg.\nM|Alpha|mass|flow|2025|15 kg\n\
               C|2|asserted|unknown|Alpha sold 26 kg.\nM|Alpha|mass|flow|2025|26 kg";
    let window = extract::Window {
        first: 1,
        last: 2,
        own_last: 1,
    };
    let (ev, bad, stats) = extract::parse_window_with_stats(
        reply,
        &text::sentences(body),
        &source("w", body),
        body,
        "w",
        window,
    );
    assert!(bad.is_empty(), "{bad:?}");
    assert_eq!(
        (
            stats.emitted_m,
            stats.stored_m,
            stats.rejected_outside_window
        ),
        (2, 1, 1)
    );
    assert!(stats.balanced());
    assert_eq!(
        ev.iter()
            .filter(|e| matches!(e, Event::Measurement(_)))
            .count(),
        1
    );
}

#[test]
fn old_unwritten_notes_with_newly_recognized_text_are_still_replayable() {
    let mut m = record_at("Alpha recorded 15 kg.", "15 kg", "FY 2023-24");
    m.period_grounded = false;
    m.period_note = Some(PeriodNote {
        raw: "FY 2023-24".into(),
        via: PeriodVia::Unwritten,
    });
    let old = Batch {
        v: 4,
        id: BatchId("legacy".into()),
        at: Ts(5),
        actor: Actor::Human,
        events: vec![Event::Measurement(m)],
    };
    let mut s = State::default();
    state::apply(&mut s, &old).unwrap();
    assert_eq!(s.measurements.len(), 1);
    assert!(findings(&s).is_empty());
}

#[test]
fn accounting_scanner_does_not_drop_the_negative_sign_or_expand_the_span() {
    for (literal, value) in [
        ("(1,204)", -1204.),
        ("($12.5M)", -12500000.),
        ("(EUR 1.2M)", -1200000.),
    ] {
        let body = format!("Costs | {literal} | notes");
        let values = units::extract_measures_spanned(&body);
        let [m] = values.as_slice() else {
            panic!("{values:?}");
        };
        assert_eq!(m.value, value);
        assert_eq!(&body[m.start..m.end], literal);
    }
    assert!(units::parse_measure("(123,2)").is_err());
}

#[test]
fn deep_rollup_is_iterative_and_small_trees_agree_with_phase_one() {
    use onto_core::{
        certify::{self, Phase, Rollup},
        rat::{BoxQ, Rat},
    };
    let span = |a: i128, b: i128| BoxQ::new(a.into(), b.into()).unwrap();
    let chain: Vec<_> = (1..2048)
        .map(|v| Rollup {
            parent: v,
            children: vec![(v - 1, Rat::ONE)],
            offset: Rat::ONE,
        })
        .collect();
    let bounds = vec![span(0, 2048); 2048];
    let Phase::Point(p) = certify::solve_tree(&bounds, &chain) else {
        panic!("deep chain");
    };
    assert_eq!(p.last().unwrap().sub(p[0]).unwrap(), 2047.into());
    let mut seed = 0x1424_3137_u64;
    let mut sample = |n: u64| {
        seed = seed
            .wrapping_mul(2862933555777941757)
            .wrapping_add(3037000493);
        (seed >> 26) % n
    };
    for _ in 0..100 {
        let mut tree = Vec::new();
        for v in 0..3 {
            tree.push(Rollup {
                parent: v,
                children: vec![
                    (2 * v + 1, Rat::ONE),
                    (
                        2 * v + 2,
                        if sample(2) == 1 {
                            Rat::NEG_ONE
                        } else {
                            Rat::ONE
                        },
                    ),
                ],
                offset: Rat::integer(i128::from(sample(5)) - 2),
            });
        }
        let bounds: Vec<_> = (0..7)
            .map(|_| {
                let a = i128::from(sample(10)) - 5;
                span(a, a + i128::from(sample(8)))
            })
            .collect();
        let rows = certify::tree_rows(&bounds, &tree).unwrap();
        let a = certify::solve_tree(&bounds, &tree);
        let b = certify::solve_phase1(7, &rows);
        match (a, b) {
            (Phase::Point(x), Phase::Point(y)) => {
                assert!(certify::verify_point(7, &rows, &x));
                assert!(certify::verify_point(7, &rows, &y));
            }
            (Phase::Empty(x), Phase::Empty(y)) => {
                assert!(certify::verify_dual(7, &rows, &x));
                assert!(certify::verify_dual(7, &rows, &y));
            }
            pair => panic!("tree disagreed with simplex {pair:?}"),
        }
    }
}

#[test]
fn coupled_printed_laws_cannot_assign_two_values_to_the_same_operand() {
    let mut s = State::default();
    read(
        &mut s,
        "total",
        "In 2025 Alpha total 101 kg equals base plus left and also base plus right.",
        "C|1|asserted|unknown|Alpha total equals base plus left and also base plus right.\n\
        M|Alpha|total|stock|2025|101 kg|none|none|none|total\n\
        R|sum|total|+base;+left\nR|sum|total|+base;+right",
    );
    for (name, raw) in [
        ("base", "[0,100] kg"),
        ("left", "17 kg"),
        ("right", "64 kg"),
    ] {
        let body = format!("In 2025 Alpha {name} was {raw}.");
        read(
            &mut s,
            name,
            &body,
            &format!(
                "C|1|asserted|unknown|{body}\nM|Alpha|{name}|stock|2025|{raw}|none|none|none|{name}"
            ),
        );
    }
    let r = report(&s);
    assert_eq!(r.balances.coupled, 1, "{:?}", r.balances);
    let f = &r.balances.findings[0];
    assert!(f.proof.as_ref().unwrap().verify());
    for i in 0..2 {
        let mut one = s.clone();
        one.laws.values_mut().next().unwrap().remove(i);
        let single = report(&one).balances;
        assert_eq!(single.checked, 1);
        assert!(single.findings.is_empty());
    }
}

#[test]
fn an_unprinted_denominator_cannot_create_a_mandatory_cycle() {
    let s = claims(&[
        (
            "In 2025 income was GBP 33.",
            "Alpha|income|flow|2025|GBP 33|none|none|none|income",
        ),
        (
            "In 2025 costs were GBP 102.",
            "Alpha|costs|flow|2025|GBP 102|none|none|none|costs",
        ),
        (
            "In 2025 income was 57%.",
            "Alpha|income|intensive|2025|57%|none|costs|none|income",
        ),
    ]);
    let bs = findings(&s);
    assert!(
        bs.iter().any(|b| b.kind == pack::BundleKind::Fork
            && b.assumptions.iter().any(|p| p.contains("costs"))),
        "{bs:?}"
    );
    assert!(!bs.iter().any(|b| b.kind == pack::BundleKind::Tension));
    assert!(
        !packet(&s, None, true, 4000)
            .expansion
            .iter()
            .any(|c| c.kind == frontier::SignalKind::E1)
    );
}

#[test]
fn doc_header_and_section_shifts_both_reject_25_stale_values() {
    for i in 0..25 {
        let year = 2000 + i;
        let old = format!("FY{year}");
        let new = format!("FY{}", year + 1);
        let body = format!("# Report\n## {old} results\nSales reached 42 kg.");
        assert!(record_at(&body, "42 kg", &old).period_grounded);
        assert!(!record_at(&body.replace(&old, &new), "42 kg", &old).period_grounded);
        assert!(record_at(&body.replace(&old, &new), "42 kg", &new).period_grounded);
    }
}

#[test]
fn token_boundaries_reject_ambiguous_or_competing_literals() {
    for (quote, raw) in [
        ("Costs reached 122.5% of revenue.", "22.5% of revenue"),
        (
            "Costs reached 22.5% of revenue plus 41%.",
            "22.5% of revenue plus 41%",
        ),
        (
            "Sales were GBP 8,400 per 28-day cycle or 52 days.",
            "GBP 8,400 per 28-day cycle or 52 days",
        ),
        ("Results were 60/0 (19.0%).", "60/0 (19.0%)"),
        ("Cases N = 640.5.", "N = 640.5"),
    ] {
        let reply = format!(
            "C|1|asserted|unknown|{quote}\nM|Alpha|test|intensive|unknown|{raw}|none|none|none|test"
        );
        let (facts, bad, stats) = extract::parse_lines_with_stats(
            &reply,
            &text::sentences(quote),
            &source("s", quote),
            quote,
            "s",
        );
        assert!(
            !facts.iter().any(|f| matches!(f, Event::Measurement(_))),
            "{raw}"
        );
        assert_eq!(bad.len(), 1);
        assert!(stats.balanced());
    }
}

#[test]
fn table_identity_licenses_its_own_failure_and_prices_a_document_transfer() {
    let body = "# Report\n## 2025 results\nA | 4101 | 5101 | 29\nB | 5202 | 3102 | 12\nTotal | 9303 | 8203 | 83";
    let mut s = State::default();
    read(
        &mut s,
        "table",
        body,
        "C|3|asserted|unknown|2025 A is 29.\nM|Alpha|A|stock|2025|29|none|none|none|A\n\
         C|4|asserted|unknown|2025 B is 12.\nM|Alpha|B|stock|2025|12|none|none|none|B\n\
         C|5|asserted|unknown|2025 Total is 83.\nM|Alpha|Total|stock|2025|83|none|none|none|Total",
    );
    let mut texts = BTreeMap::from([(SourceId("table".into()), body.to_owned())]);
    let r = conservation::conserve(&s, None, &texts).unwrap();
    assert_eq!(r.balances.tables.len(), 1);
    assert_eq!(r.balances.findings.len(), 1, "{:?}", r.balances);
    assert_eq!(r.balances.findings[0].assumption_cost, 0);
    assert!(r.balances.findings[0].proof.as_ref().unwrap().verify());
    let next = "In 2026 A was 32.\nIn 2026 B was 26.\nIn 2026 Total was 95.";
    read(
        &mut s,
        "next",
        next,
        "C|1|asserted|unknown|In 2026 A was 32.\nM|Alpha|A|stock|2026|32|none|none|none|A\n\
         C|2|asserted|unknown|In 2026 B was 26.\nM|Alpha|B|stock|2026|26|none|none|none|B\n\
         C|3|asserted|unknown|In 2026 Total was 95.\nM|Alpha|Total|stock|2026|95|none|none|none|Total",
    );
    texts.insert(SourceId("next".into()), next.to_owned());
    let r = conservation::conserve(&s, None, &texts).unwrap();
    assert!(
        !r.balances
            .findings
            .iter()
            .any(|f| f.arithmetic.contains("58 != 95"))
    );
    assert_eq!(r.assumptions.multi_assumption_suppressed, 1);
    let (_, transfer) = r
        .balances
        .passports
        .iter()
        .find(|(_, p)| p.applied_doc.as_str() == "next")
        .unwrap();
    assert_eq!(transfer.assumption_cost(), 2);
    assert_eq!(transfer.witnessed_period, "2025");
    assert_eq!(transfer.applied_period, "2026");
}

#[test]
fn support_changes_cannot_turn_a_corrupt_dual_into_valid_evidence() {
    use onto_core::{
        certify::{self, Phase, Row},
        rat::Rat,
    };
    let rows = vec![
        Row::new(vec![(0, Rat::ONE)], 3.into(), 0),
        Row::new(vec![(0, Rat::NEG_ONE)], (-7).into(), 1),
    ];
    let Phase::Empty(dual) = certify::solve_phase1(1, &rows) else {
        panic!("contradiction");
    };
    let valid = certify::minimize_iis(1, &rows, &dual).unwrap();
    for k in 0..4 {
        let mut proof = valid.clone();
        match k {
            0 => proof.dual.weights[0].0 = usize::MAX,
            1 => proof.dual.weights[0].1 = Rat::NEG_ONE,
            2 => proof.groups[0] = usize::MAX,
            _ => proof.deletions[0].1[0] = Rat { n: 0, d: 0 },
        }
        assert!(!certify::verify_iis(1, &rows, &proof));
    }
    let mut changed = rows;
    changed[0].b = 20.into();
    assert!(!certify::verify_dual(1, &changed, &dual));
    assert!(!certify::verify_iis(1, &changed, &valid));
}

#[test]
fn month_keys_round_trip_without_turning_december_into_a_split() {
    let mut m = record_at(
        "In December 2011 Alpha recorded 89 kg.",
        "89 kg",
        "December 2011",
    );
    assert!(m.period_grounded);
    let p = m.period_info();
    assert_eq!(p.key.as_deref(), Some("2011-12"));
    assert!(p.period.unwrap().is_calendar());
    m.period_note = Some(PeriodNote {
        raw: "2011/12".into(),
        via: PeriodVia::Quote,
    });
    assert_ne!(m.period_info().key, p.key);
    assert!(!m.period_info().period.unwrap().is_calendar());
    for label in ["FY2024/25", "2023-24", "2011-12", "DY 2026/27", "2099/00"] {
        assert!(
            matches!(
                period::parse_stated(label).unwrap().period,
                period::Period::SplitYear { .. }
            ),
            "{label}"
        );
    }
}

#[test]
fn fiscal_and_split_balance_windows_do_not_borrow_a_civil_close() {
    let make = |opening: &str, period: &str| {
        claims(&[
            (
                &format!("Alpha opening mass in {opening} was 132 kg."),
                &format!("Alpha|opening mass|stock|{opening}|132 kg|none|none|none|opening"),
            ),
            (
                &format!("Alpha mass inflow in {period} was 84 kg."),
                &format!("Alpha|mass inflow|flow|{period}|84 kg|none|none|none|inflow"),
            ),
            (
                &format!("Alpha mass outflow in {period} was 17 kg."),
                &format!("Alpha|mass outflow|flow|{period}|17 kg|none|none|none|outflow"),
            ),
            (
                &format!("Alpha closing mass in {period} was 283 kg."),
                &format!("Alpha|closing mass|stock|{period}|283 kg|none|none|none|closing"),
            ),
        ])
    };
    for (own, other) in [
        ("FY2025", "2025"),
        ("FY 2023-24", "2023/24"),
        ("DY 2026/27", "FY 2026/27"),
    ] {
        let same = report(&make(own, own)).balances;
        assert_eq!(same.findings.len(), 1, "{own}: {same:?}");
        assert_eq!(same.findings[0].arithmetic, "132 + 84 - 17 = 199 != 283 kg");
        assert!(report(&make(other, own)).balances.findings.is_empty());
    }
}

#[test]
fn table_dates_are_headers_and_values_from_different_columns_never_combine() {
    let raw = "Item | 2023 | 2024 | 2025\nA | 4101 | 5101 | 29\nB | 5202 | 3102 | 12\nTotal | 9303 | 8203 | 83";
    let ids = table::discover(&BTreeMap::from([(SourceId("a".into()), raw.into())]));
    assert_eq!(ids.len(), 1);
    assert_eq!(ids[0].parts, ["A", "B"]);
    assert_eq!(
        &raw[ids[0].start..ids[0].end],
        raw.split_once('\n').unwrap().1
    );
    let body = "# Report\n## 2025 results\nA | 4101 | 5101 | 29\nB | 5202 | 3102 | 12\nTotal | 9303 | 8203 | 83";
    let mut s = State::default();
    read(
        &mut s,
        "table",
        body,
        "C|3|asserted|unknown|2025 A is 4101.\nM|Alpha|A|stock|2025|4101|none|none|none|A\n\
         C|4|asserted|unknown|2025 B is 12.\nM|Alpha|B|stock|2025|12|none|none|none|B\n\
         C|5|asserted|unknown|2025 Total is 83.\nM|Alpha|Total|stock|2025|83|none|none|none|Total",
    );
    let texts = BTreeMap::from([(SourceId("table".into()), body.to_owned())]);
    let report = conservation::conserve(&s, None, &texts).unwrap();
    assert!(report.balances.findings.is_empty());
}

#[test]
fn no_table_law_if_two_other_columns_fail_even_after_the_chance_bound_passes() {
    let raw = "A | 4101 | 5101 | 29 | 18\nB | 5202 | 3102 | 12 | 24\nTotal | 9303 | 8203 | 83 | 61";
    assert!(table::discover(&BTreeMap::from([(SourceId("t".into()), raw.into())])).is_empty());
}

#[test]
fn separate_equation_line_needs_unambiguous_amounts_in_its_source() {
    let mut s = State::default();
    let body = "Alpha states that total equals left plus right.\nIn 2025 total was 211 kg.\nIn 2025 left was 35 kg.\nIn 2025 right was 24 kg.";
    read(
        &mut s,
        "form",
        body,
        "C|1|asserted|unknown|Alpha states that total equals left plus right.\nR|sum|total|+left;+right\n\
        C|2|asserted|unknown|Total was 211 kg.\nM|Alpha|total|stock|2025|211 kg|none|none|none|total\n\
        C|3|asserted|unknown|Left was 35 kg.\nM|Alpha|left|stock|2025|35 kg|none|none|none|left\n\
        C|4|asserted|unknown|Right was 24 kg.\nM|Alpha|right|stock|2025|24 kg|none|none|none|right",
    );
    let result = report(&s).balances;
    let [finding] = result.findings.as_slice() else {
        panic!("{result:?}");
    };
    assert_eq!(finding.statements.len(), 4);
    assert!(finding.proof.as_ref().unwrap().verify());
    let m = s
        .measurements
        .values_mut()
        .find(|m| m.metric == "right")
        .unwrap();
    m.basis = Some("elsewhere".into());
    assert!(report(&s).balances.findings.is_empty());
}

#[test]
fn aggregate_unit_consensus_cannot_override_a_conflicting_tonne_convention() {
    let s = claims(&[
        (
            "In 2025 Alpha reported 19.2 MT next to 80 kg.",
            "Alpha|mass|stock|2025|19.2 MT|none|none|none|reported",
        ),
        (
            "In 2025 Alpha reported 2 MtCO2.",
            "Alpha|other|stock|2025|2 MtCO2|none|none|none|reported",
        ),
    ]);
    let q = onto_core::quotient::Quotient::from_state(&s);
    let m = s.measurements.values().find(|m| m.unit == "MT").unwrap();
    assert_eq!(q.effective_unit(m), "MT");
    let mut forged = m.clone();
    forged.unit = "GBP".into();
    assert!(onto_core::rat::BoxQ::measurement(&forged, "GBP", false).is_err());
}

#[test]
fn discharge_uses_the_same_contextual_mass_as_the_comparison() {
    let s = claims(&[
        (
            "In FY 2023-24 Alpha reported 19.2 MT.",
            "Alpha|mass|flow|FY 2023-24|19.2 MT|none|none|none|reported",
        ),
        (
            "In FY 2023-24 Alpha reported 32,123 kg.",
            "Alpha|mass|flow|FY 2023-24|32,123 kg|none|none|none|reported",
        ),
    ]);
    let p = packet(&s, None, false, 4000);
    let selected = &p.bundles.chosen;
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].kind, pack::BundleKind::Tension);
    assert!(
        selected[0]
            .sides
            .iter()
            .filter_map(|s| s.value.as_ref())
            .any(|v| v.raw == "19.2 MT" && v.unit == "t")
    );
    for amount in ["19.2 MT", "19,200 kg", "19.2 tonnes"] {
        let text = format!("In FY 2023-24 Alpha reported {amount} versus 32,123 kg.");
        assert_eq!(
            pack::check_discharge(&text, &p).unwrap().discharged.len(),
            1,
            "{text}"
        );
    }
    let wrong = "In FY 2023-24 Alpha reported 19.2 kg versus 32,123 kg.";
    assert_eq!(
        pack::check_discharge(wrong, &p).unwrap().undischarged.len(),
        1
    );
}

#[test]
fn local_tree_contradiction_keeps_its_original_coordinates_above_the_simplex_cap() {
    use onto_core::{
        certify::{self, Phase, Rollup},
        rat::{BoxQ, Rat, Stop},
    };
    let mut bounds = vec![BoxQ::new(Rat::ZERO, 500.into()).unwrap(); 128];
    bounds[125] = BoxQ::point(6.into());
    bounds[127] = BoxQ::point(4.into());
    let chain: Vec<_> = (1..bounds.len())
        .map(|i| Rollup {
            parent: i,
            children: vec![(i - 1, Rat::ONE)],
            offset: Rat::ZERO,
        })
        .collect();
    let rows = certify::tree_rows(&bounds, &chain).unwrap();
    let n = bounds.len();
    assert!(matches!(
        certify::solve_phase1(n, &rows),
        Phase::Unknown(Stop::Limit)
    ));
    let Phase::Empty(dual) = certify::solve_tree(&bounds, &chain) else {
        panic!("the two distant nodes must agree");
    };
    let mut proof = certify::minimize_iis(n, &rows, &dual).unwrap();
    assert_eq!(proof.groups, [125, 127, n + 125, n + 126]);
    assert!(proof.deletions.iter().all(|(_, p)| p.len() == n));
    assert!(certify::verify_iis(n, &rows, &proof));
    proof.deletions[0].1[127] = Rat::ZERO;
    assert!(!certify::verify_iis(n, &rows, &proof));
}

#[test]
fn explicit_iso_range_endpoints_keep_their_calendar_months() {
    for (raw, close) in [
        ("2011-12..2012-03", "2012-03-31"),
        ("2023-04..2024-03", "2024-03-31"),
        ("2023-04-01..2024-03-31", "2024-03-31"),
        ("2021..2022", "2022-12-31"),
    ] {
        let p = period::parse_stated(raw).unwrap().period;
        assert!(matches!(p, period::Period::Range { .. }));
        assert_eq!(p.key(), raw);
        assert_eq!(p.closing().unwrap().key(), close);
    }
    assert!(period::parse_stated("FY2024..2025").is_none());
    assert!(period::parse_stated("2024-03..2023-04").is_none());
    assert!(matches!(
        period::parse_stated("2011-12").unwrap().period,
        period::Period::SplitYear { .. }
    ));
}

#[test]
fn a_shared_weight_name_does_not_license_adding_counts_to_mass() {
    let mut s = simpson(onto_core::contrast::Axis::Period);
    let m = s
        .measurements
        .values_mut()
        .find(|m| m.metric == "cases" && m.lo == 200.)
        .unwrap();
    m.unit = "kg".into();
    m.raw = "200 kg".into();
    let r = report(&s);
    assert!(r.contrasts.reversals.is_empty());
    assert!(r.contrasts.unresolved > 0);
    assert!(
        !findings(&s)
            .iter()
            .any(|b| b.kind == pack::BundleKind::Reversal)
    );
}

#[test]
fn a_model_only_population_name_does_not_license_a_pooled_check() {
    let mut s = claims(&[
        (
            "All had a rate of 15% in 2025.",
            "All|rate|intensive|2025|15%|none|participants|none|rate",
        ),
        (
            "North had a rate of 43% in 2025.",
            "North|rate|intensive|2025|43%|none|participants|none|rate",
        ),
        (
            "South had a rate of 81% in 2025.",
            "South|rate|intensive|2025|81%|none|participants|none|rate",
        ),
    ]);
    partition("All", &["North", "South"], &mut s);
    let r = report(&s);
    assert!(
        r.holes
            .findings
            .iter()
            .all(|f| f.code != conservation::NecessityCode::ConvexHullViolation)
    );
    assert!(
        r.holes
            .holes
            .iter()
            .all(|h| h.kind != conservation::HoleKind::Complement)
    );
}

#[test]
fn a_live_flip_can_follow_a_unique_printed_formula_into_a_threshold() {
    let mut s = State::default();
    for (id, body, m, rule) in [
        (
            "threshold",
            "In 2025 Alpha set limit at 101 kg for charge.",
            "limit|stock|2025|101 kg|list",
            "R|at_most|limit|+charge",
        ),
        (
            "formula",
            "In 2025 Alpha reported charge of 63 kg from volume times rate.",
            "charge|stock|2025|63 kg|list",
            "R|product|charge|+volume;+rate",
        ),
        (
            "volume",
            "In 2025 Alpha reported volume of 3.",
            "volume|stock|2025|3|list",
            "",
        ),
        (
            "list",
            "In 2025 Alpha stated a list rate of 21 kg.",
            "rate|stock|2025|21 kg|list",
            "",
        ),
        (
            "retail",
            "In 2025 Alpha stated a retail rate of 62 kg.",
            "rate|stock|2025|62 kg|retail",
            "",
        ),
    ] {
        read(
            &mut s,
            id,
            body,
            &format!("C|1|asserted|unknown|{body}\nM|Alpha|{m}|none|none|Alpha\n{rule}"),
        );
    }
    let r = report(&s);
    let [flip] = r.balances.flips.as_slice() else {
        panic!("{:?}", r.balances);
    };
    assert!(flip.arithmetic.contains("21 kg") && flip.arithmetic.contains("62 kg"));
    assert_eq!(flip.statements.len(), 5);
    assert!(
        packet(&s, None, true, 4000)
            .expansion
            .iter()
            .any(|c| c.kind == frontier::SignalKind::E4)
    );
    let mut unlicensed = s.clone();
    unlicensed
        .laws
        .retain(|_, v| v.iter().all(|l| l.kind != LawKind::Product));
    assert!(report(&unlicensed).balances.flips.is_empty());
    let mut ambiguous = s;
    read(
        &mut ambiguous,
        "second",
        "In 2025 Alpha recorded charge of 63 kg from volume times rate.",
        "C|1|asserted|unknown|Alpha recorded charge of 63 kg.\nM|Alpha|charge|stock|2025|63 kg|list|none|none|charge\nR|product|charge|+volume;+rate",
    );
    assert!(report(&ambiguous).balances.flips.is_empty());
}

fn corroborated_boreal() -> State {
    let mut s = boreal("reported");
    for mut m in s.measurements.clone().into_values() {
        let mut st = s.statements[&m.statement].clone();
        st.id = StatementId(format!("again_{}", st.id));
        m.id = MeasurementId(format!("again_{}", m.id));
        m.statement = st.id.clone();
        m.lineage = Some("second".into());
        s.statements.insert(st.id.clone(), st);
        s.measurements.insert(m.id.clone(), m);
    }
    s
}

#[test]
fn h1_corroboration_preserves_the_bridge_and_all_witnesses() {
    let before = report(&boreal("reported"));
    let after = report(&corroborated_boreal());
    assert_eq!(after.balances.slots_lost_to_agreement, 0);
    assert_eq!(after.balances.findings.len(), 1);
    let f = &after.balances.findings[0];
    assert_eq!(f.arithmetic, before.balances.findings[0].arithmetic);
    assert_eq!(f.statements.len(), 8);
    assert!(f.proof.as_ref().unwrap().verify());
}

fn wide_parts(n: usize, valid: bool) -> State {
    let mut s = State::default();
    let names: Vec<_> = (0..n).map(|j| format!("Branch{j}")).collect();
    let mut add = |label: &str, value: usize| {
        let body = format!("{label} had {value} kg in 2025.");
        read(
            &mut s,
            label,
            &body,
            &format!(
                "C|1|asserted|unknown|{body}\nM|{label}|mass|stock|2025|{value} kg|none|none|none|had"
            ),
        );
    };
    for name in &names {
        add(name, 137);
    }
    add("All", if valid { n * 137 } else { n * 137 - 83 });
    partition(
        "All",
        &names.iter().map(String::as_str).collect::<Vec<_>>(),
        &mut s,
    );
    s
}

#[test]
fn h2_wide_single_law_proofs_and_balanced_controls() {
    for n in [3, 8, 16, 25] {
        let broken = report(&wide_parts(n, false));
        assert_eq!(broken.balances.unknown_width, 0);
        assert_eq!(broken.balances.findings.len(), 1, "{n} parts");
        let f = &broken.balances.findings[0];
        assert_eq!(f.statements.len(), n + 1);
        assert!(f.proof.as_ref().unwrap().verify());
        let control = report(&wide_parts(n, true));
        assert!(control.balances.findings.is_empty());
        assert!(control.balances.checked > 0);
    }
}

fn copies(n: usize) -> State {
    let mut s = State::default();
    for j in 0..=n {
        let v = if j == 0 { 71 } else { 133 };
        let body =
            format!("In 2025 Alpha reported mass of {v} kg for the current reference batch.");
        read(
            &mut s,
            &format!("copy{j}"),
            &body,
            &format!(
                "C|1|asserted|unknown|{body}\nM|Alpha|mass|stock|2025|{v} kg|none|none|none|mass"
            ),
        );
    }
    s
}

#[test]
fn h3_one_tension_per_slot_regardless_of_copies() {
    for n in [1, 2, 5, 10] {
        let s = copies(n);
        let bs = findings(&s);
        let tensions: Vec<_> = bs
            .iter()
            .filter(|b| b.kind == pack::BundleKind::Tension)
            .collect();
        assert_eq!(tensions.len(), 1, "copies={n}");
        assert_eq!(tensions[0].sides.len(), 2);
    }
}

#[test]
fn fable52_h1_wrapped_paragraph_date_blocks_doc_header_grounding() {
    let body = "Period: FY 2023-24\n\nRevenue reached $5.0B\nin FY 2022-23, up from $4.1B.";
    let m = record_at(body, "$5.0B", "FY 2023-24");
    assert!(
        !m.period_grounded,
        "wrapped line date must veto DocHeader grounding: {m:?}"
    );
    assert!(matches!(
        m.period_note.map(|p| p.via),
        Some(PeriodVia::Unwritten)
    ));
}

#[test]
fn fable52_h2_compound_korean_currency_never_corrupts_exact_box() {
    use onto_core::rat::{BoxQ, Stop};
    for raw in ["3조 2,000억원", "1억 5,000만원", "3조 2,000억 5,000만원"] {
        let Ok(CellValue::Measure { lo, hi, unit }) = units::parse_measure(raw) else {
            panic!("expected parse_measure ok for {raw}");
        };
        let u = unit.as_deref().unwrap_or("KRW");
        match BoxQ::literal(raw, u, false) {
            Err(Stop::Unlicensed) => {}
            Ok(b) => {
                let d = b.display_interval();
                assert!(
                    d.lo <= lo && hi <= d.hi,
                    "{raw}: float [{lo},{hi}] outside exact box [{},{}]",
                    d.lo,
                    d.hi
                );
            }
            Err(other) => panic!("unexpected error {other:?} for {raw}"),
        }
    }
}

#[test]
fn fable52_h3_nested_part_of_and_financial_unobserved_parts_emit_zero_cost0_tensions() {
    // Nested part_of: X -> A -> Group and X -> Group directly (consistent: 100 >= 70 >= 40)
    let mut s = claims(&[
        (
            "Group had mass of 100 kg in 2025.",
            "Group|mass|stock|2025|100 kg|none|none|none|mass",
        ),
        (
            "DivisionA had mass of 70 kg in 2025.",
            "DivisionA|mass|stock|2025|70 kg|none|none|none|mass",
        ),
        (
            "UnitX had mass of 40 kg in 2025.",
            "UnitX|mass|stock|2025|40 kg|none|none|none|mass",
        ),
    ]);
    partition("Group", &["DivisionA", "UnitX"], &mut s);
    partition("DivisionA", &["UnitX"], &mut s);
    let r = report(&s);
    assert!(
        r.balances.findings.is_empty(),
        "nested part_of must not double-count UnitX: {:?}",
        r.balances.findings
    );

    // Financial whole 100 with one part 150 (unobserved elimination -50) must NEVER be Cost-0 Tension
    let mut f = claims(&[
        (
            "HoldCo reported profit of $100M in 2025.",
            "HoldCo|profit|flow|2025|$100M|none|none|none|profit",
        ),
        (
            "CoreOp reported profit of $150M in 2025.",
            "CoreOp|profit|flow|2025|$150M|none|none|none|profit",
        ),
    ]);
    partition("HoldCo", &["CoreOp"], &mut f);
    let fr = report(&f);
    assert!(
        fr.balances.findings.iter().all(|x| x.assumption_cost >= 1),
        "financial AtMost must be priced >= Cost 1: {:?}",
        fr.balances.findings
    );
}

#[test]
fn fable52_h4_parenthesized_deduction_and_outflow_emit_zero_tensions() {
    let s = claims(&[
        (
            "Alpha reported gross sales of $10,000 in 2025.",
            "Alpha|sales|flow|2025|$10,000|none|none|none|gross",
        ),
        (
            "Alpha recorded returns of ($1,204) in 2025.",
            "Alpha|returns|flow|2025|($1,204)|none|none|none|returns",
        ),
        (
            "Alpha reported net sales of $8,796 in 2025.",
            "Alpha|sales|flow|2025|$8,796|none|none|returns|net",
        ),
    ]);
    let r = report(&s);
    assert!(
        r.balances.findings.is_empty(),
        "parenthesized contra deduction must not double-negate: {:?}",
        r.balances.findings
    );

    let b = claims(&[
        (
            "Boreal held opening cash of $100M at 2025-01-01.",
            "Boreal|cash|stock|2025-01-01|$100M|none|none|none|opening",
        ),
        (
            "Boreal recorded inflow of $20M during 2025.",
            "Boreal|cash|flow|2025|$20M|none|none|none|inflow",
        ),
        (
            "Boreal recorded outflow of ($40M) during 2025.",
            "Boreal|cash|flow|2025|($40M)|none|none|none|outflow",
        ),
        (
            "Boreal held closing cash of $80M at 2025-12-31.",
            "Boreal|cash|stock|2025-12-31|$80M|none|none|none|closing",
        ),
    ]);
    let br = report(&b);
    assert!(
        br.balances.findings.is_empty(),
        "parenthesized outflow must not double-negate: {:?}",
        br.balances.findings
    );
}

#[test]
fn fable52_m1_inflected_and_suffixed_estimates_stay_reality_separated() {
    for marker in [
        "estimated",
        "projected",
        "forecasted",
        "budgeted",
        "targets",
        "2025E",
        "2026F",
    ] {
        assert!(
            !facet::reality(marker).is_empty(),
            "reality lock missed {marker:?}"
        );
    }
    let s = claims(&[
        (
            "Alpha reported revenue of $100M in 2025.",
            "Alpha|revenue|flow|2025|$100M|actual|none|none|reported",
        ),
        (
            "Analyst estimated Alpha revenue at $140M for 2025E.",
            "Alpha|revenue|flow|2025|$140M|2025E estimated|none|none|estimated",
        ),
    ]);
    let r = report(&s);
    assert!(
        r.forks.is_empty(),
        "2025E estimated must not fork against actual: {:?}",
        r.forks
    );
    assert!(r.assumptions.reality_separated > 0);
}
