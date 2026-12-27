//! Exercise the public commands and the stored version of each batch.
//! No extraction server, external model or network access.
#![forbid(unsafe_code)]
use onto_core::{extract, model::*, observe, store::Store, text};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
    process::{Command, Output},
};

const BIN: &str = env!("CARGO_BIN_EXE_onto");

struct Vault(PathBuf);
impl Vault {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("onto-v40-test-{}", ulid::Ulid::new()));
        fs::create_dir(&dir).unwrap();
        drop(Store::open(&dir).unwrap());
        Self(dir)
    }
    fn add(&self, id: &str, body: &str, reply: &str, account: bool) {
        let store = Store::open_existing(&self.0).unwrap();
        let (raw_sha256, text_sha256) = store.write_raw(body.as_bytes(), body).unwrap();
        let src = Source {
            id: SourceId(id.into()),
            origin: Origin::File,
            uri: format!("file:///{id}"),
            title: id.into(),
            published: None,
            retrieved_at: Ts(1),
            raw_sha256,
            text_sha256,
            extractor: "fixture".into(),
            supersedes: None,
        };
        let (facts, bad, ingest) =
            extract::parse_lines_with_stats(reply, &text::sentences(body), &src, body, id);
        assert_eq!(bad.len(), usize::from(account), "{bad:?}");
        let run = LlmRun {
            kind: RunKind::Extract,
            source: Some(src.id.clone()),
            statement: None,
            inquiry: None,
            model: "test-observer".into(),
            prompt_sha256: onto_core::store::sha256_hex(b"fixture"),
            window: Some((1, 1)),
            status: RunStatus::Ok,
            in_tokens: 0,
            out_tokens: 0,
            cost_micro_usd: 0,
            detail: BTreeMap::new(),
        };
        let mut events = vec![Event::Source(src), Event::LlmRun(run)];
        let runs = facts
            .iter()
            .filter_map(|e| match e {
                Event::Statement(st) => Some((st.id.clone(), 1)),
                _ => None,
            })
            .collect();
        events.extend(facts);
        let before = store.load_state().unwrap();
        let mut block = observe::assemble(&before, "test-observer", &events, &runs).unwrap();
        if account {
            block.ingest = Some(ingest);
        }
        events.push(Event::Observations(block));
        store
            .append_fast(&[Batch {
                v: LEDGER_VERSION,
                id: BatchId(id.into()),
                at: Ts(2),
                actor: Actor::Model {
                    id: "test-observer".into(),
                },
                events,
            }])
            .unwrap();
    }
    fn run(&self, args: &[&str]) -> Output {
        Command::new(BIN)
            .arg("--dir")
            .arg(&self.0)
            .args(args)
            .output()
            .unwrap()
    }
    fn ok(&self, args: &[&str]) -> Vec<u8> {
        let result = self.run(args);
        assert!(
            result.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        result.stdout
    }
    fn json(&self, args: &[&str]) -> Value {
        let mut args = args.to_vec();
        args.push("--json");
        serde_json::from_slice(&self.ok(&args)).unwrap()
    }
    fn file(&self, name: &str, content: impl AsRef<[u8]>) -> String {
        let p = self.0.join(name);
        fs::write(&p, content).unwrap();
        p.to_str().unwrap().to_owned()
    }
    fn ledger(&self) -> Vec<u8> {
        fs::read(self.0.join("ledger/events.jsonl")).unwrap()
    }
}
impl Drop for Vault {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn stored_version_depends_on_events_and_v4_replays_byte_identically() {
    let vault = Vault::new();
    vault.add("old","In 2025 Alpha sold 33 kg.",
        "C|1|asserted|unknown|In 2025 Alpha sold 33 kg.\nM|Alpha|sales|flow|2025|33 kg|none|none|none|sold",false);
    let old = vault.ledger();
    let b: Batch = serde_json::from_slice(&old).unwrap();
    assert_eq!(b.v, 4);
    assert!(vault.json(&["conserve"])["ingest"].is_null());
    assert_eq!(vault.ledger(), old);
    vault.add("new","In 2025 Alpha recorded ceiling 62 kg for sales plus returns.",
        "C|1|asserted|unknown|Alpha recorded ceiling 62 kg for sales plus returns.\nM|Alpha|ceiling|flow|2025|62 kg|none|none|none|ceiling\nM|Alpha|sales|flow|2025|2 kg\nR|sum|ceiling|+sales;+returns",true);
    let raw = vault.ledger();
    assert!(raw.starts_with(&old));
    let tail: Batch = serde_json::from_slice(&raw[old.len()..]).unwrap();
    assert_eq!(tail.v, 5);
    assert!(tail.events.iter().any(|e| matches!(e, Event::Law(_))));
    let s = Store::open_existing(&vault.0)
        .unwrap()
        .load_state()
        .unwrap();
    assert_eq!(s.laws.len(), 1);
    assert_eq!(s.observations.len(), 2);
    let r = vault.json(&["conserve"]);
    assert_eq!(r["ingest"]["emitted_m"], 2);
    assert_eq!(r["ingest"]["stored_m"], 1);
    assert_eq!(r["ingest"]["rejected_not_verbatim"], 1);
    assert_eq!(r["balances"]["missing"].as_array().unwrap().len(), 1);
    assert_eq!(vault.ledger(), raw);
    assert_eq!(
        String::from_utf8(vault.ok(&["-V"])).unwrap().trim(),
        "onto 4.0.0"
    );
}

#[test]
fn cli_frontier_returns_only_uncited_links_and_empty_expansion_is_exactly_plain_pack() {
    let vault = Vault::new();
    vault.add(
        "entry",
        "Needle shipment BL-SG-401 left port.",
        "C|1|asserted|unknown|Needle shipment BL-SG-401 left port.",
        false,
    );
    vault.add(
        "amendment",
        "Receipt BL-SG-401 was corrected.",
        "C|1|asserted|unknown|Receipt BL-SG-401 was corrected.",
        false,
    );
    let before = vault.ledger();
    let frontier = vault.json(&["frontier", "Needle", "--budget", "4000"]);
    let cards = frontier["cards"].as_array().unwrap();
    assert_eq!(cards.len(), 1, "{frontier}");
    assert_eq!(cards[0]["kind"], "E6");
    assert_eq!(cards[0]["support"][0]["source"], "amendment");
    let plain = vault.ok(&["pack", "Needle"]);
    let expanded = vault.ok(&["pack", "Needle", "--expand"]);
    assert!(expanded.starts_with(&plain));
    assert!(expanded.len() > plain.len());
    let packet = vault.json(&["pack", "Needle", "--expand"]);
    assert_eq!(packet["expansion"], frontier["cards"]);
    let draft = vault.file("draft.md", &expanded);
    assert_eq!(
        vault.ok(&["pack", "Needle", "--expand", "--complement", &draft]),
        plain
    );
    assert_eq!(
        vault.json(&["frontier", "Needle", "--complement", &draft])["cards"],
        json!([])
    );
    assert_eq!(
        vault.ok(&["pack", "Needle", "--budget", "36", "--expand"]),
        vault.ok(&["pack", "Needle", "--budget", "36"])
    );
    assert!(
        !vault
            .run(&["frontier", "Needle", "--inquiry", "missing"])
            .status
            .success()
    );
    assert_eq!(vault.ledger(), before);
}

#[test]
fn cli_does_not_gate_a_draft_on_a_card_fork_or_reversal() {
    let vault = Vault::new();
    for (id, raw) in [("entry", "33 kg"), ("other", "85 kg")] {
        let body = format!("In 2025 Alpha shipped {raw}.");
        vault.add(
            id,
            &body,
            &format!(
                "C|1|asserted|unknown|{body}\nM|Alpha|cargo|stock|2025|{raw}|none|none|none|shipped"
            ),
            false,
        );
    }
    let mut packet = vault.json(&["pack", "Alpha", "--expand"]);
    assert!(
        !packet["expansion"].as_array().unwrap().is_empty(),
        "{packet}"
    );
    let draft = vault.file("draft.md", "An unrelated paragraph.");
    let mandatory = vault.file("mandatory.json", packet.to_string());
    assert_eq!(
        vault
            .run(&["discharge", &draft, "--pack", &mandatory])
            .status
            .code(),
        Some(5)
    );
    let mut f = packet["bundles"]["chosen"][0].clone();
    f["kind"] = json!("fork");
    f["assumption_cost"] = json!(1);
    f["assumptions"] = json!(["basis: a vs b"]);
    let mut rev = f.clone();
    rev["id"] = json!("rev");
    rev["kind"] = json!("reversal");
    rev["assumption_cost"] = json!(0);
    rev["assumptions"] = json!([]);
    packet["bundles"]["chosen"] = json!([f, rev]);
    let optional = vault.file("optional.json", packet.to_string());
    let r = vault.json(&["discharge", &draft, "--pack", &optional]);
    assert_eq!(r["balance"]["total"], 0);
    assert_eq!(r["undischarged"], json!([]));
}

fn inventory(closing: u32, copies: usize) -> Vault {
    let vault = Vault::new();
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
        vault.add(
            id,
            body,
            &format!("C|1|asserted|unknown|{body}\nM|{fields}"),
            false,
        );
    }
    for i in 0..copies {
        let line = format!("Boreal reported closing inventory of {closing} MWh at end-2025.");
        vault.add(&format!("close{i}"),&line,&format!(
            "C|1|asserted|unknown|{line}\nM|Boreal|closing inventory|stock|end-2025|{closing} MWh|reported|none|none|closing"),
            false);
    }
    vault
}

const FLOOR: &str = "closing_inventory >= 300 MWh";

#[test]
fn h9_vantage_balanced_control_and_errors_are_read_only() {
    let vault = inventory(295, 1);
    let before = vault.ledger();
    let view = vault.json(&["vantage", "--threshold", FLOOR]);
    assert_eq!(view["worlds"], json!([]));
    assert_eq!(view["who_says_it"], json!([]));
    assert_eq!(view["gates"], json!([]));
    assert_eq!(view["radar"]["sentence_census"]["uncovered"], 0);
    assert_eq!(view["radar"]["unpriced_transfers"], 0);
    assert_eq!(view["radar"]["slots_lost_to_agreement"], 0);
    let control = vault.json(&["pack", "Boreal"]);
    assert!(
        control["bundles"]["chosen"]
            .as_array()
            .unwrap()
            .iter()
            .all(|b| b["kind"] != "tension")
    );
    for args in [
        ["vantage", "--threshold", "broken"],
        ["vantage", "--inquiry", "missing"],
        ["vantage", "--complement", "does-not-exist-v41.md"],
    ] {
        let result = vault.run(&args);
        assert!(!result.status.success() && result.stdout.is_empty() && !result.stderr.is_empty());
    }
    assert_eq!(vault.ledger(), before);
}

#[test]
fn vantage_cli_matches_the_page_budget_origins_gates_and_timing() {
    let vault = inventory(345, 5);
    vault.add("permit","Transfer requires regulator consent.\nThis annex is not indexed.",
        "C|1|asserted|unknown|Transfer requires regulator consent.\nH|all|transfer|sale|if regulator consent",false);
    let before = vault.ledger();
    let args = ["vantage", "Boreal", "--threshold", FLOOR];
    let view = vault.json(&args);
    let human = String::from_utf8(vault.ok(&args)).unwrap();
    assert_eq!(view["worlds"].as_array().unwrap().len(), 1);
    let component = &view["worlds"][0];
    assert_eq!(component["classes"].as_array().unwrap().len(), 2);
    assert_eq!(component["worlds"].as_array().unwrap().len(), 5);
    assert_eq!(component["complete"], true);
    assert!(human.contains(component["next_check"].as_str().unwrap()));
    assert_eq!(view["gates"][0]["kind"], "open");
    assert_eq!(view["radar"]["sentence_census"]["uncovered"], 1);
    assert_eq!(view["radar"]["flood"], 5);
    assert_eq!(view["silent"], false);
    assert_eq!(
        view["tokens_used"],
        onto_core::view::estimated_tokens(&human)
    );
    assert!(view["tokens_used"].as_u64().unwrap() <= 600);
    for label in [
        "DECISION",
        "CHECK NEXT",
        "WHO SAYS IT",
        "OPEN GATES",
        "NOT CHECKED",
        "5 documents, 1 origin",
        "derived, not stated by anyone",
        "regulator consent",
        "295",
        "345",
        "-10",
    ] {
        assert!(human.contains(label), "{label} missing in {human}");
    }
    let timed = vault.run(&[
        "--timing",
        "vantage",
        "--threshold",
        FLOOR,
        "--threshold",
        "closing_inventory < 320 MWh",
        "--budget",
        "85",
        "--json",
    ]);
    assert!(timed.status.success(), "{:?}", timed.stderr);
    assert!(String::from_utf8_lossy(&timed.stderr).contains("open_ms="));
    let short: Value = serde_json::from_slice(&timed.stdout).unwrap();
    assert_eq!(
        short["worlds"][0]["thresholds"].as_array().unwrap().len(),
        2
    );
    assert!(
        short["tokens_used"].as_u64().unwrap() <= 85
            && short["omitted_for_budget"].as_u64().unwrap() > 0
    );
    let full = vault.file("draft.md", &human);
    let complement = [
        "vantage",
        "Boreal",
        "--threshold",
        FLOOR,
        "--complement",
        &full,
    ];
    assert!(
        vault.ok(&complement).is_empty(),
        "silence must include no newline"
    );
    let silent = vault.json(&complement);
    assert_eq!(silent["silent"], true);
    assert_eq!(silent["tokens_used"], 0);
    assert_eq!(silent["sections"], json!([]));
    assert!(silent["omitted_as_covered"].as_u64().unwrap() > 0);
    let partial = vault.file("partial.md", "The application needs regulator consent.");
    let fresh =
        String::from_utf8(vault.ok(&["vantage", "--threshold", FLOOR, "--complement", &partial]))
            .unwrap();
    assert!(fresh.contains("DECISION") && !fresh.contains("OPEN GATES"));
    assert_eq!(vault.ledger(), before);
}

#[test]
fn fable52_m2_conserve_brief_json_includes_cost0_balance_tensions() {
    let vault = inventory(345, 1);
    let brief_json = vault.json(&["conserve", "--brief"]);
    let balances = brief_json["balances"]
        .as_array()
        .expect("conserve --brief --json must include Cost-0 balance findings");
    assert_eq!(balances.len(), 1, "{brief_json}");
    assert_eq!(balances[0]["assumption_cost"], 0);
}

#[test]
fn v5_align_blind_decoys_and_expect_ledger_are_read_only() {
    let vault = inventory(345, 1);
    let line = "Aether reported closing inventory of 550 MWh at end-2025.";
    vault.add("other",line,&format!("C|1|asserted|unknown|{line}\nM|Aether|closing inventory|stock|end-2025|550 MWh|reported|none|none|closing"),false);
    let line2 = "Helios reported closing inventory of 410 MWh at end-2025.";
    vault.add("third",line2,&format!("C|1|asserted|unknown|{line2}\nM|Helios|closing inventory|stock|end-2025|410 MWh|reported|none|none|closing"),false);
    let before = vault.ledger();
    let manifest = vault.json(&["align", "--propose"]);
    assert_eq!(manifest, vault.json(&["align", "--propose"]));
    // M2: default blind propose output must NOT contain decoy_ids!
    assert!(manifest.get("decoy_ids").is_none(), "{manifest}");
    let with_keys = vault.json(&["align", "--propose", "--audit-keys"]);
    assert!(with_keys.get("decoy_ids").is_some());
    let tasks = manifest["tasks"].as_array().unwrap();
    assert!(!tasks.is_empty(), "{manifest}");
    for task in tasks {
        let input = &task["input"];
        assert!(input.get("decoy_ids").is_none());
        let target = input["target_masked_quote"].as_str().unwrap();
        assert!(target.contains('▢') && !target.chars().any(char::is_numeric));
        let opts = input["candidates"].as_array().unwrap();
        assert_eq!(
            opts.len(),
            2,
            "H1: every task must have equal candidate count: {input}"
        );
        for option in opts {
            let quote = option["masked_quote"].as_str().unwrap();
            assert!(quote.contains('▢') && !quote.chars().any(char::is_numeric));
        }
    }
    let task = tasks
        .iter()
        .find(|t| t["input"]["relation"] == "same_entity")
        .unwrap();
    let id = task["input"]["task_id"].as_str().unwrap();
    let decoy = with_keys["decoy_ids"][id][0].as_str().unwrap();
    let answer = json!({"task_id":id,"candidate_id":decoy,"masked_input_sha256":task["masked_input_sha256"],"proposer":"reviewer"});
    let replies = vault.file(
        "answers.json",
        serde_json::to_vec(&json!([answer])).unwrap(),
    );
    let applied = vault.json(&["align", "--apply", &replies, "--alpha", "0.10"]);
    assert_eq!(
        applied["audit"]["calibration"]["same_entity"]["false_accepts"],
        1
    );
    assert_eq!(applied["audit"]["upper_bounds_95"]["same_entity"], 1.0);
    assert_eq!(applied["audit"]["upper_bounds_95"]["same_measure"], 1.0);
    assert_eq!(
        applied["audit"]["upper_bounds_95"]["basis_is_provenance"],
        1.0
    );
    assert_eq!(applied["overlay"]["cost0_identical"], true);
    assert_eq!(applied["overlay"]["status"], "NOT CHECKED");
    assert_eq!(applied["overlay"]["findings"], json!([]));
    let replay = vault.file(
        "replay.json",
        serde_json::to_vec(&json!([answer, answer])).unwrap(),
    );
    assert!(!vault.run(&["align", "--apply", &replay]).status.success());
    let mut stale = answer.clone();
    stale["masked_input_sha256"] = json!("stale");
    let invalid = vault.file("stale.json", serde_json::to_vec(&json!([stale])).unwrap());
    assert!(!vault.run(&["align", "--apply", &invalid]).status.success());
    let mut fabricated = answer.clone();
    fabricated["candidate_id"] = json!("an unlisted choice");
    let unknown = vault.file(
        "unknown.json",
        serde_json::to_vec(&json!([fabricated])).unwrap(),
    );
    assert!(!vault.run(&["align", "--apply", &unknown]).status.success());
    let forged = vault.file(
        "forged.json",
        serde_json::to_vec(&json!({
            "responses": [answer],
            "calibration": {"same_entity":{"trials":60,"false_accepts":0}}
        }))
        .unwrap(),
    );
    assert!(!vault.run(&["align", "--apply", &forged]).status.success());
    assert!(!vault.run(&["align", "--alpha", "NaN"]).status.success());
    assert!(
        !vault
            .run(&["align", "--propose", "--apply", &replies])
            .status
            .success()
    );
    let ledger = vault.json(&["expect", "--threshold", FLOOR]);
    assert_eq!(ledger["arithmetic_status"], "CHECKED");
    assert!(
        ledger["ledger"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["outcome"] == "Broken")
    );
    assert!(ledger["ranked_targets"].is_array());
    let view = vault.json(&["vantage", "--threshold", FLOOR]);
    assert_eq!(
        view["expect"]["arithmetic_status"],
        ledger["arithmetic_status"]
    );
    assert_eq!(view["near"]["funnel"]["checked"], ledger["checked"]);
    assert!(
        !vault
            .run(&["expect", "--inquiry", "missing"])
            .status
            .success()
    );
    assert!(
        !vault
            .run(&["expect", "--threshold", "malformed"])
            .status
            .success()
    );
    assert!(!vault.run(&["expect", "--p", "0.5"]).status.success());
    assert_eq!(vault.ledger(), before);
}

#[test]
fn v5_expect_empty_and_unchecked_are_not_checked() {
    let vault = Vault::new();
    for empty in [true, false] {
        if !empty {
            let line = "In 2024 Alpha reported mass of 41 kg.";
            vault.add(
                "lone",
                line,
                &format!(
                    "C|1|asserted|unknown|{line}\nM|Alpha|mass|stock|2024|41 kg|none|none|none|mass"
                ),
                false,
            );
        }
        let before = vault.ledger();
        let ledger = vault.json(&["expect"]);
        assert_eq!(ledger["checked"], 0);
        assert_eq!(ledger["arithmetic_status"], "NOT CHECKED");
        assert_eq!(ledger["ledger"][0]["outcome"], "NotRun");
        assert!(
            String::from_utf8(vault.ok(&["expect"]))
                .unwrap()
                .contains("NOT CHECKED")
        );
        let r = vault.json(&["conserve"]);
        assert_eq!(r["balances"]["status"], "NOT CHECKED");
        assert_eq!(r["near"]["funnel"]["checked"], 0);
        assert_eq!(vault.ledger(), before);
    }
}
