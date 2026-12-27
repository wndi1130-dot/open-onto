//! Falsification fixtures use the same extraction and placement path as a vault.
#![forbid(unsafe_code)]

use onto_core::{
    align::{self, BridgeRelation, Calibration, CalibrationTable},
    conservation,
    expect::{self, Obligation, Outcome},
    extract,
    model::*,
    near, pack,
    rat::{BoxQ, Rat},
    state,
    store::sha256_hex,
    text, worlds,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct Vault {
    state: State,
    texts: BTreeMap<SourceId, String>,
}

impl Vault {
    fn add(&mut self, body: &str, reply: &str) {
        let id = format!("doc{:03}", self.texts.len());
        let hash = sha256_hex(body.as_bytes());
        let src = Source {
            id: SourceId(id.clone()),
            origin: Origin::File,
            uri: format!("file:///{id}"),
            title: id.clone(),
            published: None,
            retrieved_at: Ts(0),
            raw_sha256: hash.clone(),
            text_sha256: hash,
            extractor: "test".into(),
            supersedes: None,
        };
        let (facts, bad) = extract::parse_lines(reply, &text::sentences(body), &src, body, &id);
        assert!(bad.is_empty(), "{id}: {bad:?}\n{reply}");
        self.texts.insert(src.id.clone(), body.into());
        let mut events = vec![Event::Source(src)];
        events.extend(facts);
        state::apply(
            &mut self.state,
            &Batch {
                v: LEDGER_VERSION,
                id: BatchId(id),
                at: Ts(1),
                actor: Actor::Human,
                events,
            },
        )
        .unwrap();
    }

    fn report(&self) -> conservation::ConservationReport {
        conservation::conserve(&self.state, None, &self.texts).unwrap()
    }
}

const VERIFIED: &str = "verified by physical serial-number reconciliation";
const RETIRED: &str =
    "due to end-of-warranty module retirements and third-party recycling transfers";
const AETHER: &str = "Aether Marine";
const BOREAL: &str = "Boreal Logistics";

fn inventory() -> Vault {
    let mut v = Vault::default();
    for (entity, context, body, metric, kind, date, raw, basis) in [
        (
            AETHER,
            "marine propulsion company",
            "As of year-end 2023, Aether Marine held opening shore-power battery inventory of 500 MWh.",
            "opening shore-power battery inventory",
            "stock",
            "2023-12-31",
            "500 MWh",
            "none",
        ),
        (
            BOREAL,
            "Nordic distribution depots",
            "As of year-end 2023, Boreal Logistics held closing battery inventory of 240 MWh across its Nordic distribution depots, verified by physical serial-number reconciliation.",
            "closing battery inventory",
            "stock",
            "2023-12-31",
            "240 MWh",
            VERIFIED,
        ),
        (
            AETHER,
            "marine propulsion company",
            "During 2024, Aether Marine recorded shore-power battery inventory inflow of 120 MWh across its Baltic and North Sea port terminals.",
            "shore-power battery inventory inflow",
            "flow",
            "2024",
            "120 MWh",
            "none",
        ),
        (
            BOREAL,
            "Nordic distribution depots",
            "During 2024, Boreal Logistics recorded battery inventory inflow of 95 MWh from newly commissioned modular lithium-iron-phosphate packs delivered under its master supply contract.",
            "battery inventory inflow",
            "flow",
            "2024",
            "95 MWh",
            "none",
        ),
        (
            BOREAL,
            "Nordic distribution depots",
            "During 2024, Boreal Logistics recorded battery inventory outflow of 40 MWh due to end-of-warranty module retirements and third-party recycling transfers, with zero revaluations.",
            "battery inventory outflow",
            "flow",
            "2024",
            "40 MWh",
            RETIRED,
        ),
        (
            AETHER,
            "marine battery pack operator",
            "During 2024, Aether Marine recorded shore-power battery inventory outflow of 70 MWh from scheduled pack replacements.",
            "shore-power battery inventory outflow",
            "flow",
            "2024",
            "70 MWh",
            "scheduled pack replacements",
        ),
        (
            BOREAL,
            "Nordic logistics operator",
            "As of year-end 2024, Boreal Logistics reported closing battery inventory of 345 MWh across the same Nordic distribution depot perimeter, with no unrecorded acquisitions or revaluations.",
            "closing battery inventory",
            "stock",
            "2024-12-31",
            "345 MWh",
            "reported",
        ),
        (
            AETHER,
            "",
            "As of year-end 2024, Aether Marine held closing shore-power battery inventory of 550 MWh across its port terminal network.",
            "shore-power battery inventory",
            "stock",
            "2024-12-31",
            "550 MWh",
            "none",
        ),
    ] {
        v.add(body, &format!("E|{entity}|org|{context}\nC|1|asserted|unknown|{body}\nM|{entity}|{metric}|{kind}|{date}|{raw}|{basis}|none|none|{metric}"));
    }
    assert_eq!(v.state.measurements.len(), 8);
    v
}

#[test]
fn p1_aether_balances_and_boreal_hits_basis_wall() {
    let mut v = inventory();
    let r = v.report();
    assert!(r.balances.checked >= 1, "{:?}", r.balances);
    assert!(r.balances.findings.is_empty());
    assert_eq!(r.balances.near_miss_basis_split, 1);
    assert_eq!(r.assumptions.multi_assumption_suppressed, 1);
    assert_eq!((r.near.funnel.stored, r.near.funnel.placed), (8, 8));
    assert_eq!(r.near.blocker_counts["basis_split"], 1);
    assert!(r.near.items.iter().any(|kind| matches!(kind,
        near::NearMissKind::BasisSplit {distinct_bases,..} if distinct_bases.len()==4)));
    let rank = near::compute(
        &v.state,
        None,
        &v.texts,
        &[worlds::Threshold::parse("height >= 3 m").unwrap()],
    )
    .unwrap();
    assert!(!rank.ranked_targets.is_empty());
    assert!(rank.ranked_targets.iter().all(|t| !t.decision_relevant));
    // Cross-company substitution must not fill an absent leg, even if the
    // label is identical. Remove a different leg of each balance.
    v.state
        .measurements
        .retain(|_, m| m.raw != "95 MWh" && m.raw != "70 MWh");
    for m in v.state.measurements.values_mut() {
        m.metric = m.metric.replace("shore-power ", "");
        m.basis = None;
    }
    let mixed = v.report();
    assert_eq!(mixed.balances.checked, 0);
    assert!(mixed.balances.findings.is_empty());
}

#[test]
fn f4_agreeing_synonym_inflow_preserves_bridge() {
    let mut v = inventory();
    v.state
        .measurements
        .retain(|_, m| !m.metric.contains("shore-power"));
    for m in v.state.measurements.values_mut() {
        m.basis = None;
    }
    for (number, expected) in [(95, 1), (140, 0)] {
        let body = format!(
            "During 2024, Boreal Logistics recorded battery inventory additions of {number} MWh."
        );
        v.add(&body, &format!("C|1|asserted|unknown|{body}\nM|{BOREAL}|battery inventory additions|flow|2024|{number} MWh|none|none|none|additions"));
        let r = v.report();
        assert_eq!(r.balances.checked, expected);
        assert_eq!(r.balances.findings.len(), expected);
        // H4: merged synonym legs must NEVER produce a Cost-0 defect; always priced at Cost >= 1!
        if expected == 1 {
            assert!(r.balances.findings[0].assumption_cost >= 1);
        }
    }
}

fn binary_test(id: &str, ones: u32) -> worlds::PassiveTest {
    worlds::PassiveTest {
        id: id.into(),
        label: id.into(),
        cost: Rat::ONE,
        outcomes_by_world: (0..3)
            .map(|i| BTreeSet::from([((ones >> i) & 1) as usize]))
            .collect(),
    }
}

#[test]
fn checkability_counts_distinct_printed_laws_and_limits_questions() {
    let mut v = Vault::default();
    for (name, part, n) in [
        ("first limit", "first part", 31),
        ("second limit", "second part", 45),
    ] {
        let line = format!("In 2025 Alpha recorded {name} of {n} kg for {part} plus remainder.");
        v.add(&line,&format!("C|1|asserted|unknown|{line}\nM|Alpha|{name}|stock|2025|{n} kg|none|none|none|{name}\nR|sum|{name}|+{part};+remainder"));
        let body = format!("In 2025 Alpha measured {part} of 12 kg.");
        v.add(
            &body,
            &format!(
                "C|1|asserted|unknown|{body}\nM|Alpha|{part}|stock|2025|12 kg|none|none|none|{part}"
            ),
        );
    }
    let rank = |q| {
        near::compute(
            &v.state,
            None,
            &v.texts,
            &[worlds::Threshold::parse(q).unwrap()],
        )
        .unwrap()
    };
    let related = rank("Alpha second limit >= 7 kg");
    assert_eq!(related.funnel.checked, 0);
    assert_eq!(related.ranked_targets.len(), 1, "{related:?}");
    assert_eq!(related.ranked_targets[0].laws_unlocked, 2);
    assert!(related.ranked_targets[0].decision_relevant);
    assert!(!rank("Delta second limit >= 7 kg").ranked_targets[0].decision_relevant);
    assert!(!rank("second limit >= 7 m").ranked_targets[0].decision_relevant);
}

#[test]
fn two_missing_observations_are_not_ranked_as_a_single_fix() {
    let mut v = Vault::default();
    let line = "In 2025 Alpha states total of 51 kg as left plus right.";
    v.add(line, &format!("C|1|asserted|unknown|{line}\nM|Alpha|total|stock|2025|51 kg|none|none|none|total\nR|sum|total|+left;+right"));
    let r = v.report().near;
    assert_eq!(r.blocker_counts["missing_leg"], 2);
    assert!(r.ranked_targets.is_empty());
    let line = "In 2025 Alpha recorded left of 11 kg.";
    v.add(
        line,
        &format!("C|1|asserted|unknown|{line}\nM|Alpha|left|stock|2025|11 kg|none|none|none|left"),
    );
    let line = "Alpha recorded right of 40 kg.";
    v.add(
        line,
        &format!(
            "C|1|asserted|unknown|{line}\nM|Alpha|right|stock|2025|40 kg|none|none|none|right"
        ),
    );
    let r = v.report().near;
    assert_eq!(r.funnel.checked, 0);
    assert!(r.ranked_targets.iter().any(|t| matches!(
        t.kind,
        near::NearMissKind::PeriodUngrounded { .. }
    ) && t.laws_unlocked == 1));
    assert!(r.ranked_targets.iter().all(|t| t.laws_unlocked == 1));
}

#[test]
fn printed_commitment_and_attribution_reach_the_unified_ledger() {
    let mut v = Vault::default();
    for (year, metric, raw, statement, rule) in [
        (2024, "charge", "1000 kg", "", ""),
        (2024, "rate", "10 kg", "", ""),
        (2024, "volume", "100", "", ""),
        (
            2025,
            "charge",
            "1620 kg",
            " from volume times rate and says rate drove growth",
            "\nR|product|charge|+volume;+rate",
        ),
        (2025, "rate", "9 kg", "", ""),
        (2025, "volume", "180", "", ""),
        (
            2025,
            "limit",
            "2000 kg",
            " for charge",
            "\nR|at_most|limit|+charge",
        ),
    ] {
        let line = format!("In {year} Alpha reported {metric} of {raw}{statement}.");
        v.add(&line, &format!("C|1|asserted|unknown|{line}\nM|Alpha|{metric}|stock|{year}|{raw}|none|none|none|{metric}{rule}"));
    }
    let r = expect::compute(&v.state, None, &v.texts, &[]).unwrap();
    assert_eq!(r.commitments.len(), 1, "{r:?}");
    assert!(r.commitments[0].verify());
    assert_eq!(r.commitments[0].expectation.outcome, Outcome::Met);
    assert_eq!(r.attributions.len(), 1, "{r:?}");
    let attribution = &r.attributions[0];
    assert_eq!(attribution.expectation.outcome, Outcome::Broken);
    assert_eq!(attribution.fork.as_ref().unwrap().assumption_cost, 1);
    assert!(r.ledger.contains(&attribution.expectation));
    assert!(r.ledger.contains(&r.commitments[0].expectation));
}

#[test]
fn decoy_tail_and_speaker_trials_are_exact_at_the_boundaries() {
    assert_eq!(align::upper_bound_95(0, 0), 1.0);
    assert_eq!(align::upper_bound_95(5, 5), 1.0);
    assert!((align::upper_bound_95(2, 1) - 0.95_f64.sqrt()).abs() < 1e-13);
    assert!((align::upper_bound_95(10, 9) - 0.95_f64.powf(0.1)).abs() < 1e-13);
    assert!((align::upper_bound_95(10, 1) - 0.3941633024365).abs() < 1e-12);
    assert!(!align::within_budget(&[f64::NAN], 0.1));
    assert!(!align::within_budget(&[-1.0], 0.1));
    assert!(!expect::statistically_skewed(5, 0));
    assert!(expect::statistically_skewed(6, 0));
    assert!(!expect::statistically_skewed(1, 7));
    assert!(expect::statistically_skewed(1, 8));
    assert!(expect::statistically_skewed(180, 1));
    assert!(!expect::statistically_skewed(86, 85));
    // M4: 6 years of the SAME (Alpha, mass, First vs Second) series are correlated and count as 1 trial!
    let mut v = Vault::default();
    for year in 2020..=2025 {
        for (speaker, n) in [("First", 91), ("Second", 11)] {
            let body = format!("In {year} {speaker} reported mass of {n} kg for Alpha.");
            v.add(&body,&format!("C|1|asserted|{speaker}|{body}\nM|Alpha|mass|stock|{year}|{n} kg|none|none|none|mass"));
        }
    }
    let r = expect::compute(&v.state, None, &v.texts, &[]).unwrap();
    assert_eq!(r.speaker_skew.len(), 2, "{r:?}");
    assert!(
        r.speaker_skew
            .iter()
            .any(|v| v.speaker == "First" && v.higher_count == 1 && !v.statistically_skewed),
        "M4: correlated multi-year same series must count once: {r:?}"
    );
    // 6 distinct series DO count as 6 independent trials and flag statistically_skewed.
    let mut v2 = Vault::default();
    for idx in 0..6 {
        let metric = format!("metric_{idx}");
        for (speaker, n) in [("First", 91), ("Second", 11)] {
            let body = format!("In 2025 {speaker} reported {metric} of {n} kg for Alpha.");
            v2.add(&body,&format!("C|1|asserted|{speaker}|{body}\nM|Alpha|{metric}|stock|2025|{n} kg|none|none|none|{metric}"));
        }
    }
    let r2 = expect::compute(&v2.state, None, &v2.texts, &[]).unwrap();
    assert!(
        r2.speaker_skew
            .iter()
            .any(|v| v.speaker == "First" && v.higher_count == 6 && v.statistically_skewed),
        "{r2:?}"
    );
}

#[test]
fn least_cost_cut_can_require_two_individually_unprofitable_tests() {
    let model = worlds::ActionModel {
        actions: vec!["a".into(), "b".into(), "c".into()],
        loss: vec![vec![2, 12, 12], vec![12, 2, 12], vec![12, 12, 2]]
            .into_iter()
            .map(|row| row.into_iter().map(Rat::from).collect())
            .collect(),
        epsilon: Rat::ZERO,
    };
    let sets = model.acceptable().unwrap();
    let regrets = model.regrets().unwrap();
    assert_eq!(sets, [1, 2, 4]);
    let mut expensive = binary_test("expensive", 4);
    expensive.cost = Rat::from(6);
    let tests = [expensive, binary_test("b", 2), binary_test("a", 1)];
    assert_eq!(tests[2].net_value(&regrets), Ok(Rat::NEG_ONE));
    let plan = worlds::plan_decision_cut(3, &sets, &regrets, &tests);
    assert_eq!(plan.selected_tests, ["a", "b"]);
    assert_eq!(plan.net_value, Rat::from(8));
    assert!(worlds::plan_decision_cut(3, &sets, &regrets, &tests[..1]).abstain);
    assert_eq!(worlds::decision_conflicts(&[0, 1, 1]), [1]);
    assert!(worlds::decision_conflicts(&[7, 7, 7]).is_empty());
}

#[test]
fn astra_21952_higher_order_decision_conflict_oracle() {
    let mut cases = 0;
    for a in 1..=7 {
        for b in 1..=7 {
            for c in 1..=7 {
                let acceptable = [a, b, c];
                let conflicts = worlds::decision_conflicts(&acceptable);
                for x in 0..8u32 {
                    for y in 0..8u32 {
                        let all_cut = conflicts.iter().all(|&mask| {
                            [x, y]
                                .iter()
                                .any(|&test| mask & test != 0 && mask & !test != 0)
                        });
                        let mut cells = [7; 4];
                        for (w, &set) in acceptable.iter().enumerate() {
                            let answer = ((x >> w) & 1) + 2 * ((y >> w) & 1);
                            cells[answer as usize] &= set;
                        }
                        assert_eq!(all_cut, !cells.contains(&0), "{acceptable:?}, {x}, {y}");
                        cases += 1;
                    }
                }
            }
        }
    }
    assert_eq!(cases, 21_952);
    let sets = [0b011, 0b110, 0b101];
    assert_eq!(worlds::decision_conflicts(&sets), vec![7]);
    let regrets: Vec<_> = sets
        .iter()
        .map(|mask| {
            (0..3)
                .map(|i| {
                    if mask & (1 << i) == 0 {
                        Rat::from(10)
                    } else {
                        Rat::ZERO
                    }
                })
                .collect()
        })
        .collect();
    let mut test = binary_test("split", 1);
    let plan = worlds::plan_decision_cut(3, &sets, &regrets, std::slice::from_ref(&test));
    assert_eq!(plan.selected_tests, ["split"]);
    assert_eq!(plan.baseline_regret, Rat::from(10));
    assert_eq!(plan.post_regret, Rat::ZERO);
    assert_eq!(plan.net_value, Rat::from(9));
    assert!(!plan.abstain);
    for outcomes in &mut test.outcomes_by_world {
        outcomes.insert(2);
    }
    let refusal = worlds::plan_decision_cut(3, &sets, &regrets, &[test]);
    assert!(refusal.abstain);
    assert!(refusal.selected_tests.is_empty());
}

fn hard(v: &Vault) -> Vec<u8> {
    let hard: Vec<_> = pack::vault_bundles(&v.state, None)
        .unwrap()
        .into_iter()
        .filter(|b| b.kind == pack::BundleKind::Tension && b.assumption_cost == 0)
        .collect();
    assert!(
        !hard.is_empty(),
        "the noninterference check must be non-vacuous"
    );
    serde_json::to_vec(&hard).unwrap()
}

#[test]
fn i1_i2_blind_bridge_masking_and_g3_noninterference() {
    let literals = ["95 MWh", "345 MWh", "−1,200.50%", "1e-3"];
    let masked = align::mask_numbers(
        "2023-12-31 95 MWh; 345 MWh and −1,200.50% ± 1e-3. ４２ cm",
        &literals,
    )
    .unwrap();
    assert!(masked.contains('▢') && !masked.chars().any(char::is_numeric));
    // M1: space-separated numeric runs collapse into one mask; currency, %, parens, scales scrubbed;
    // CJK/Korean/English spelled numerals rejected.
    assert_eq!(
        align::mask_numbers("-.5 2023-12-31 12,345.12", &["12"]).unwrap(),
        "▢"
    );
    assert_eq!(
        align::mask_numbers("Loss of ($1 234 567) or 12 billion and 50%", &[]).unwrap(),
        "Loss of ▢ or ▢ and ▢"
    );
    assert_eq!(
        align::mask_numbers("Sales reached twelve units", &[]).unwrap(),
        "Sales reached ▢ units"
    );
    assert!(align::mask_numbers("매출은 삼십억이다", &[]).is_err());
    assert!(align::mask_numbers("売上三十億", &[]).is_err());
    assert!(align::mask_numbers("A literal ▢", &["▢"]).is_err());
    assert!(
        literals
            .iter()
            .all(|v| !extract::contains_bounded_literal(&masked, v))
    );
    let mut v = inventory();
    for n in [11, 22] {
        let body = format!("In 2024 Gamma reported mass of {n} kg.");
        v.add(
            &body,
            &format!(
                "C|1|asserted|unknown|{body}\nM|Gamma|mass|stock|2024|{n} kg|none|none|none|mass"
            ),
        );
    }
    let before = hard(&v);
    let original = (v.state.entities.clone(), v.state.measurements.clone());
    let prompts = align::propose(&v.state, None, &v.texts).unwrap();
    assert_eq!(prompts, align::propose(&v.state, None, &v.texts).unwrap());
    let task = prompts
        .iter()
        .find(|t| t.relation == BridgeRelation::BasisIsProvenance)
        .unwrap();
    assert_eq!(task.decoy_ids.len(), 1);
    for text in std::iter::once(&task.target_masked_quote)
        .chain(task.candidates.iter().map(|c| &c.masked_quote))
    {
        assert!(!text.chars().any(char::is_numeric));
        for m in v.state.measurements.values() {
            assert!(!extract::contains_bounded_literal(text, &m.raw));
        }
    }
    assert!(!task.blind_input().to_string().contains("decoy_ids"));
    assert_eq!(
        prompts.iter().filter(|t| t.candidates.len() != 2).count(),
        0,
        "H1: every blind task including negative controls must have 2 candidates"
    );
    // H2: abstention must NOT count as a calibration trial.
    let abstain_ans = align::BridgeResponse {
        task_id: task.task_id.clone(),
        masked_input_sha256: task.masked_input_sha256.clone(),
        candidate_id: None,
        proposer: "reader".into(),
        retracted: false,
    };
    let abst = align::audit(&v.state, None, &v.texts, &[abstain_ans]).unwrap();
    assert_eq!(abst.abstained, 1);
    assert_eq!(abst.calibration.basis_is_provenance.trials, 0);
    let mut answer = align::BridgeResponse {
        task_id: task.task_id.clone(),
        masked_input_sha256: task.masked_input_sha256.clone(),
        candidate_id: Some(task.decoy_ids[0].clone()),
        proposer: "reader".into(),
        retracted: false,
    };
    let rejected =
        align::apply_responses(&v.state, None, &v.texts, &[answer.clone()], 0.1).unwrap();
    assert_eq!(
        rejected.audit.calibration.basis_is_provenance.false_accepts,
        1
    );
    assert!(rejected.audit.claims.is_empty());
    answer.candidate_id = Some(
        task.candidates
            .iter()
            .find(|c| !task.decoy_ids.contains(&c.id))
            .unwrap()
            .id
            .clone(),
    );
    assert!(align::audit(&v.state, None, &v.texts, &[answer.clone(), answer.clone()]).is_err());
    let mut claims = align::audit(&v.state, None, &v.texts, &[answer])
        .unwrap()
        .claims;
    assert_eq!(claims.len(), 1);
    let on = CalibrationTable {
        basis_is_provenance: Calibration {
            trials: 60,
            false_accepts: 0,
        },
        ..Default::default()
    };
    let risk = on.basis_is_provenance.upper_bound();
    assert!((risk - 0.04870).abs() < 0.00001);
    assert!(align::within_budget(&[risk, risk], 0.10));
    assert!(!align::within_budget(&[risk, risk, risk], 0.10));
    let apply = |claims: &[align::BridgeClaim], cal: &CalibrationTable| {
        align::apply_overlay(&v.state, None, &v.texts, claims, cal, 0.10).unwrap()
    };
    let off = apply(&[], &on);
    assert_eq!(off.checked, 0);
    assert!(apply(&claims, &Default::default()).findings.is_empty());
    let report = apply(&claims, &on);
    assert_eq!(report.findings.len(), 1, "{report:?}");
    let f = &report.findings[0];
    assert_eq!(f.arithmetic, "240 + 95 - 40 = 295 != 345 MWh");
    assert!(f.proof.as_ref().unwrap().verify());
    assert!(f.assumption_cost >= 1 && f.assumptions.contains(&claims[0].id));
    assert_eq!(report.forks[0].kind, pack::BundleKind::Fork);
    assert!(report.worlds.iter().any(|w| w.complete
        && w.suspects.iter().enumerate().any(|(j, s)| s
            == &worlds::Suspect::Premise(claims[0].id.clone())
            && w.worlds.iter().any(|v| v.removed == 1 << j))));
    assert!(report.cost0_identical);
    assert_eq!(off.cost0_sha256, report.cost0_sha256);
    assert_eq!(before, hard(&v));
    assert_eq!(
        original,
        (v.state.entities.clone(), v.state.measurements.clone())
    );
    assert!(
        report
            .provenance_shifts
            .iter()
            .any(|x| x.from_note == VERIFIED && x.to_note == "reported" && x.statements.len() == 2)
    );
    claims[0].retracted = true;
    assert!(apply(&claims, &on).findings.is_empty());
}

#[test]
fn fable52_v5_regressions_h3_m3_m5_m7() {
    // H3: Disjoint entity contexts ("US state" vs "country in the Caucasus") must NOT merge at Cost-0.
    let mut g = Vault::default();
    let s1 = "In 2024 Georgia had population of 11000000 people.";
    g.add(
        s1,
        &format!("C|1|asserted|unknown|{s1}\nE|Georgia|place|US state\nM|Georgia|population|stock|2024|11000000 people|none|none|none|population"),
    );
    let s2 = "In 2024 Georgia had population of 3700000 people.";
    g.add(
        s2,
        &format!("C|1|asserted|unknown|{s2}\nE|Georgia|place|country in the Caucasus\nM|Georgia|population|stock|2024|3700000 people|none|none|none|population"),
    );
    let gr = g.report();
    assert!(
        gr.gauge.conflicts.iter().all(|c| c.assumption_cost > 0),
        "H3: disjoint homonym contexts must not create Cost-0 conflict: {:?}",
        gr.gauge.conflicts
    );

    // M3: Comparative sentence with more numbers than prior-period tokens must NOT become Silent.
    let mut m3 = Vault::default();
    for (yr, n) in [(2022, 40), (2023, 51)] {
        let body = format!("In {yr} Alpha reported cargo of {n} kg and weight of 100 kg.");
        m3.add(
            &body,
            &format!("C|1|asserted|unknown|{body}\nM|Alpha|cargo|stock|{yr}|{n} kg|none|none|none|cargo\nM|Alpha|weight|stock|{yr}|100 kg|none|none|none|weight"),
        );
    }
    let body24 =
        "In 2024 Alpha reported weight of 110 kg. Cargo reached 62 kg, up from 51 kg in 2023.";
    m3.add(
        body24,
        &format!(
            "C|1|asserted|unknown|{body24}\nM|Alpha|weight|stock|2024|110 kg|none|none|none|weight"
        ),
    );
    let er = expect::compute(&m3.state, None, &m3.texts, &[]).unwrap();
    assert!(
        er.structural_silences
            .iter()
            .all(|e| e.outcome != Outcome::Silent)
            && er
                .structural_silences
                .iter()
                .any(|e| e.outcome == Outcome::OutOfReach),
        "M3: comparative current sentence must be OutOfReach, not Silent: {:?}",
        er.structural_silences
    );

    // M5: "not driven by rate" and "driven by price and volume" must NOT create Broken single-driver claims.
    let mut m5 = Vault::default();
    for (year, metric, raw, stmt, rule) in [
        (2024, "charge", "1000 kg", "", ""),
        (2024, "rate", "10 kg", "", ""),
        (2024, "volume", "100", "", ""),
        (
            2025,
            "charge",
            "1620 kg",
            " which was not driven by rate and was driven by rate and volume",
            "\nR|product|charge|+volume;+rate",
        ),
        (2025, "rate", "9 kg", "", ""),
        (2025, "volume", "180", "", ""),
    ] {
        let line = format!("In {year} Alpha reported {metric} of {raw}{stmt}.");
        m5.add(
            &line,
            &format!("C|1|asserted|unknown|{line}\nM|Alpha|{metric}|stock|{year}|{raw}|none|none|none|{metric}{rule}"),
        );
    }
    let m5r = expect::compute(&m5.state, None, &m5.texts, &[]).unwrap();
    assert!(
        m5r.attributions.is_empty(),
        "M5: negated or multi-driver attribution must not fire: {:?}",
        m5r.attributions
    );

    // M7: Clean single document with M same-dimension metrics must produce 0 MetricSplit inflation.
    let mut m7 = Vault::default();
    let doc = "In 2025 Alpha had m1 of 10 kg, m2 of 20 kg, m3 of 30 kg, m4 of 40 kg.";
    m7.add(
        doc,
        &format!(
            "C|1|asserted|unknown|{doc}\nM|Alpha|m1|stock|2025|10 kg|none|none|none|m1\nM|Alpha|m2|stock|2025|20 kg|none|none|none|m2\nM|Alpha|m3|stock|2025|30 kg|none|none|none|m3\nM|Alpha|m4|stock|2025|40 kg|none|none|none|m4"
        ),
    );
    let m7r = m7.report().near;
    assert_eq!(
        m7r.blocker_counts.get("metric_split").copied().unwrap_or(0),
        0,
        "M7: clean single doc must not generate quadratic MetricSplit noise"
    );
}

fn point(n: i128) -> BoxQ {
    BoxQ::point(n.into())
}

#[test]
fn aliases_require_real_choices_and_only_license_conditional_equality() {
    let mut v = Vault::default();
    for (entity, metric, n) in [
        ("Orchid North", "mass", 80),
        ("Orchid North", "weight", 50),
        ("Orchid South", "mass", 30),
        ("Delta", "mass", 12),
    ] {
        let line = format!("In 2025 {entity} reported {metric} of {n} kg.");
        v.add(&line, &format!("C|1|asserted|unknown|{line}\nM|{entity}|{metric}|stock|2025|{n} kg|none|none|none|{metric}"));
    }
    let tasks = align::propose(&v.state, None, &v.texts).unwrap();
    let mut calibration = CalibrationTable::default();
    for relation in [BridgeRelation::SameMeasure, BridgeRelation::SameEntity] {
        let task = tasks
            .iter()
            .find(|t| t.relation == relation && t.candidates.len() > t.decoy_ids.len())
            .unwrap();
        let candidate = task
            .candidates
            .iter()
            .find(|c| !task.decoy_ids.contains(&c.id))
            .unwrap();
        let answer = align::BridgeResponse {
            task_id: task.task_id.clone(),
            masked_input_sha256: task.masked_input_sha256.clone(),
            candidate_id: Some(candidate.id.clone()),
            proposer: "reviewer".into(),
            retracted: false,
        };
        let mut claims = align::audit(&v.state, None, &v.texts, &[answer])
            .unwrap()
            .claims;
        for _ in 0..60 {
            calibration.record(relation, false);
        }
        let apply = |claims: &[align::BridgeClaim]| {
            align::apply_overlay(&v.state, None, &v.texts, claims, &calibration, 0.1).unwrap()
        };
        let verified = apply(&claims);
        assert_eq!(verified.findings.len(), 1, "{verified:?}");
        assert_eq!(verified.findings[0].assumptions, [claims[0].id.clone()]);
        assert_eq!(verified.forks[0].kind, pack::BundleKind::Fork);
        assert!(
            verified.worlds[0]
                .suspects
                .contains(&worlds::Suspect::Premise(claims[0].id.clone()))
        );
        claims[0].evidence_for.clear();
        assert!(apply(&claims).applied.is_empty());
    }
    assert!(v.report().balances.findings.is_empty());
}

#[test]
fn expect_commitment_collision_and_structural_silence() {
    let obligation =
        |id: &str, expression: Vec<(&str, i128)>, rhs: i128, less_or_equal: bool| Obligation {
            id: id.into(),
            statement: StatementId(format!("quoted-{id}")),
            label: id.into(),
            expression: expression
                .into_iter()
                .map(|(k, c)| (k.into(), c.into()))
                .collect(),
            rhs: rhs.into(),
            less_or_equal,
        };
    let promises = [
        obligation(
            "lender",
            vec![("stock", 1), ("purchases", 1), ("retirements", -1)],
            300,
            false,
        ),
        obligation("purchases", vec![("purchases", 1)], 40, true),
        obligation("recycling", vec![("retirements", 1)], 60, false),
    ];
    for (stock, total, want) in [(345, 325, Outcome::Met), (295, 275, Outcome::Broken)] {
        let result =
            expect::check_commitments(&promises, &BTreeMap::from([("stock".into(), point(stock))]))
                .unwrap();
        assert_eq!(stock + 40 - 60, total);
        assert_eq!(result.expectation.outcome, want);
        assert!(result.verify());
        match &result.certificate {
            onto_core::certify::Phase::Point(_) => assert!(onto_core::certify::verify_point(
                3,
                &result.rows,
                &[40.into(), 60.into(), stock.into()]
            )),
            onto_core::certify::Phase::Empty(d) => {
                assert!(d.margin.n > 0 && onto_core::certify::verify_dual(3, &result.rows, d))
            }
            other => panic!("{other:?}"),
        }
    }
    // Carry the same licensed constraints through the actual viable repairs.
    // The removed close is inferred from the surviving balance in one world.
    let mut v = inventory();
    v.state
        .measurements
        .retain(|_, m| !m.metric.contains("shore-power"));
    for m in v.state.measurements.values_mut() {
        m.basis = None;
    }
    let components = worlds::compute(&v.state, None, &v.texts, &[]).unwrap();
    let component = &components[0];
    let close = component
        .suspects
        .iter()
        .position(|s| {
            matches!(s,
        worlds::Suspect::Value { value, .. } if value.mid() == Ok(345.into()))
        })
        .unwrap();
    let checks = expect::commitments_in_worlds(
        &promises,
        component,
        &BTreeMap::from([("stock".into(), close)]),
    )
    .unwrap();
    assert_eq!(checks.len(), component.viable());
    assert!(checks.iter().any(|c| c.removed == Some(1 << close)
        && c.expectation.outcome == Outcome::Broken
        && c.verify()));
    assert!(
        checks
            .iter()
            .any(|c| c.expectation.outcome == Outcome::Met && c.verify())
    );
    for (line, want) in [
        ("Cargo for 2024 reached 62 kg.", Outcome::NotExtracted),
        ("Cargo for 2023 reached 51 kg.", Outcome::Silent),
        ("No change in staffing.", Outcome::Silent),
        ("Cargo is no longer reported.", Outcome::Denied),
        ("Cargo: n/a.", Outcome::Denied),
    ] {
        let mut v = Vault::default();
        for year in [2022, 2023] {
            let line = format!("In {year} Alpha reported cargo of 51 kg.");
            v.add(&line,&format!("C|1|asserted|unknown|{line}\nM|Alpha|cargo|stock|{year}|51 kg|none|none|none|cargo"));
        }
        let first = "In 2024 Alpha reported mass of 40 kg.";
        v.add(
            &format!("{first}\n{line}"),
            &format!(
                "C|1|asserted|unknown|{first}\nM|Alpha|mass|stock|2024|40 kg|none|none|none|mass"
            ),
        );
        let r = expect::compute(&v.state, None, &v.texts, &[]).unwrap();
        assert_eq!(r.arithmetic_status, conservation::Coverage::NotChecked);
        assert_eq!(r.structural_silences.len(), 1);
        let e = &r.structural_silences[0];
        assert_eq!(e.outcome, want, "{line} {e:?}");
        let receipt = e.receipt.as_ref().unwrap();
        assert_eq!(receipt.searched_sources, 1);
        assert_eq!(receipt.found_in_raw_text, want != Outcome::Silent);
        assert!(matches!(&e.licence,expect::Licence::Precedent(ids) if ids.len()==2));
        v.texts.remove(&SourceId("doc002".into()));
        let missing = expect::compute(&v.state, None, &v.texts, &[]).unwrap();
        assert_eq!(missing.structural_silences[0].outcome, Outcome::OutOfReach);
    }
}

#[test]
fn expect_exact_rational_shapley_attribution() {
    let before = [point(10), point(100)];
    let after = [point(9), point(180)];
    let d = expect::shapley_product_deltas(&before, &after).unwrap();
    assert_eq!(d, [point(-140), point(760)]);
    assert_eq!(
        expect::shapley_sum_deltas(&before, &after).unwrap(),
        [point(-1), point(80)]
    );
    let mismatch =
        expect::audit_attribution("price drove revenue growth", 0, &d, point(620)).unwrap();
    assert_eq!(mismatch.expectation.outcome, Outcome::Broken);
    let fork = mismatch.fork.unwrap();
    assert!(fork.opposite_sign && fork.assumption_cost == 1 && fork.stronger_factor == Some(1));
    assert_eq!(
        expect::audit_attribution("volume drove revenue growth", 1, &d, point(620))
            .unwrap()
            .expectation
            .outcome,
        Outcome::Met
    );
    let a = [point(1), point(2), point(3)];
    let b = [point(2), point(3), point(4)];
    let p = expect::shapley_product_deltas(&a, &b).unwrap();
    assert_eq!(
        p,
        [53, 32, 23].map(|n| BoxQ::point(Rat::new(n, 6).unwrap()))
    );
    assert_eq!(
        p.into_iter().try_fold(BoxQ::ZERO, BoxQ::add).unwrap(),
        point(18)
    );
    assert_eq!(expect::shapley_sum_deltas(&a, &b).unwrap(), [point(1); 3]);
    assert!(expect::shapley_product_deltas(&[point(1); 6], &[point(2); 6]).is_err());
    let interval = BoxQ::new(1.into(), 3.into()).unwrap();
    let ranges =
        expect::shapley_product_deltas(&[interval, point(-1)], &[point(4), point(3)]).unwrap();
    assert_eq!(ranges[0], interval);
    assert_eq!(ranges[1], BoxQ::new(10.into(), 14.into()).unwrap());
}
