#![forbid(unsafe_code)]
use onto_core::{model::*, store::Store, view};
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

const BIN: &str = env!("CARGO_BIN_EXE_onto");

struct Vault(PathBuf);
impl Vault {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("onto-g3-{}", ulid::Ulid::new()));
        let store = Store::open(&dir).unwrap();
        let inquiry = InquiryId("q".into());
        let mut events = vec![Event::InquiryOpen(InquiryOpen {
            id: inquiry.clone(),
            title: "Test".into(),
            question: "Timing?".into(),
            lens: "explore".into(),
        })];
        for (id, slot) in [
            ("o", "option"),
            ("input", "criterion"),
            ("price", "criterion"),
        ] {
            events.push(Event::Item(Item {
                id: ItemId(id.into()),
                inquiry: inquiry.clone(),
                slot: slot.into(),
                text: id.into(),
                parent: None,
                statements: vec![],
            }));
            if slot == "criterion" {
                events.push(Event::Criterion(Criterion {
                    item: ItemId(id.into()),
                    weight: 1.,
                    unit: Some("KRW".into()),
                    direction: Direction::LowerBetter,
                }));
            }
        }
        store
            .append_fast(&[Batch {
                v: LEDGER_VERSION,
                id: BatchId("b".into()),
                at: Ts(1),
                actor: Actor::Human,
                events,
            }])
            .unwrap();
        Self(dir)
    }
    fn run(&self, args: &[&str]) -> Output {
        Command::new(BIN)
            .arg("--dir")
            .arg(&self.0)
            .arg("--json")
            .args(args)
            .output()
            .unwrap()
    }
    fn ok(&self, args: &[&str]) -> Value {
        let out = self.run(args);
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(&out.stdout).unwrap()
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
fn incompatible_cell_is_usage_error_and_ledger_is_byte_identical() {
    let v = Vault::new();
    let before = v.ledger();
    for value in ["500 ms", "500 USD", "=5 USD + 1 KRW"] {
        let out = v.run(&["cell", "o", "price", value]);
        assert_eq!(out.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&out.stderr).contains("UNIT_MISMATCH"));
        assert_eq!(v.ledger(), before);
    }
    v.ok(&["cell", "o", "input", "125 KRW"]);
    let result = v.ok(&["cell", "o", "price", "=input * 4"]);
    assert_eq!(result["evaluated"]["v"]["lo"], 500.0);
}

#[test]
fn cli_origins_actors_ack_and_commitment_records() {
    let v = Vault::new();
    let note = v.ok(&["note", "quartz varied by 19 weeks.", "--inquiry", "q"]);
    let id = note["statement"].as_str().unwrap();
    let hits = v.ok(&["search", "quartz", "--ppr"]);
    assert!(
        hits.as_array()
            .unwrap()
            .iter()
            .any(|h| h["origin"] == "human_note")
    );
    for actor in ["agent", "human", "engine"] {
        v.ok(&[
            "forecast",
            id,
            "--p",
            "0.7",
            "--horizon",
            "2099",
            "--falsify-if",
            "absent",
            "--by",
            actor,
        ]);
    }
    let discoveries = v.ok(&["discover", "--inquiry", "q"]);
    let f = discoveries[0]["id"].as_str().unwrap();
    assert!(f.starts_with("fnd_"));
    v.ok(&["ack", f, "--status", "dismissed", "--note", "later"]);
    let after = v.ok(&["discover", "--inquiry", "q"]);
    assert_eq!(after.as_array().unwrap().last().unwrap()["id"], f);
    let opened = v.ok(&[
        "expect",
        "measure again",
        "--kind",
        "human",
        "--p",
        "0.7",
        "--finding",
        f,
    ]);
    let expect = opened["d"]["id"].as_str().unwrap();
    v.ok(&["resolve", expect, "--outcome", "false", "--note", "checked"]);
    let state = Store::open_existing(&v.0).unwrap().load_state().unwrap();
    assert!(matches!(state.forecasts[0].1, Actor::Agent { .. }));
    assert_eq!(state.forecasts[1].1, Actor::Human);
    assert_eq!(state.forecasts[2].1, Actor::Engine);
    assert!(!state.resolutions[&ExpectId(expect.into())].2.outcome);
    assert_eq!(
        state.expects[&ExpectId(expect.into())]
            .2
            .by_finding
            .as_ref()
            .unwrap()
            .as_str(),
        f
    );
}

#[test]
fn cli_reading_modes_are_advisory_and_recording_is_explicit() {
    let v = Vault::new();
    v.ok(&["note", "온도 변화는 19 weeks 동안 지속.", "--inquiry", "q"]);
    let before = v.ledger();
    let expert = v.ok(&[
        "view",
        "온도",
        "--profile",
        "expert",
        "--format",
        "scqa",
        "--inquiry",
        "q",
        "--ppr",
    ]);
    assert_eq!(
        expert["section_order"],
        json!(["Situation", "Complication", "Question", "Candidate Theses"])
    );
    assert!(expert["scqa"].as_str().unwrap().contains("## Question"));
    assert_eq!(expert["situation"]["independent_clusters"], 1);
    let drill = v.ok(&["drill", "온도", "--step", "locate", "--inquiry", "q"]);
    assert!(view::estimated_tokens(&drill.to_string()) <= 900);
    assert_eq!(drill["independent_clusters"], 1);
    let path = v.0.join("answer.md");
    fs::write(&path, "온도 31 weeks").unwrap();
    let draft = v.ok(&["compare", "온도", "--answer-file", path.to_str().unwrap()]);
    let direct = v.ok(&["compare", "온도", "--answer", "온도 31 weeks"]);
    assert_eq!(draft, direct);
    let branches = v.ok(&["branches", "온도"]);
    assert!(branches["recommended"].is_string());
    assert!((2..=4).contains(&branches["directions"].as_array().unwrap().len()));
    assert!(v.ok(&["crux", "--inquiry", "q"]).is_array());
    let check = v.ok(&[
        "sim",
        "check",
        "134478.1 MW * 333.44 USD/MW/day * 365 day",
        "--against",
        "16.41e9 USD",
    ]);
    assert!(check["error_percent"].as_f64().unwrap() < 1.);
    assert_eq!(before, v.ledger());
    v.ok(&["view", "온도", "--record"]);
    let episodes = v.ok(&["episodes"]);
    assert_eq!(episodes["episodes"].as_array().unwrap().len(), 1);
    assert_eq!(episodes["episodes"][0]["query"], "온도");
}

fn mcp(dir: &Path, toolset: &str, requests: &[Value]) -> Vec<Value> {
    let mut child = Command::new(BIN)
        .arg("--dir")
        .arg(dir)
        .args(["mcp", "--toolset", toolset])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let mut input = child.stdin.take().unwrap();
        input.write_all(&[0xef, 0xbb, 0xbf]).unwrap();
        for r in requests {
            writeln!(input, "{r}").unwrap();
        }
    }
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect()
}
#[test]
fn g3_is_an_eight_tool_allowlist_with_core_v1_and_bom_compatibility() {
    let v = Vault::new();
    let list = json!({"jsonrpc":"2.0","id":1,"method":"tools/list"});
    for (name, count) in [("core", 7), ("v1", 12)] {
        assert_eq!(
            mcp(&v.0, name, std::slice::from_ref(&list))[0]["result"]["tools"]
                .as_array()
                .unwrap()
                .len(),
            count
        );
    }
    let mut requests = vec![list];
    for (i, (name, args)) in [
        ("onto_view", json!({"query":"x"})),
        ("onto_drill", json!({"query":"x","step":"pin"})),
        ("onto_compare", json!({"query":"x","answer":"free prose"})),
        ("onto_branches", json!({})),
        ("onto_crux", json!({})),
        ("onto_sim", json!({"action":"check","expr":"2 * 3"})),
        ("onto_verify", json!({})),
        ("onto_add_text", json!({"text":"should not write"})),
    ]
    .into_iter()
    .enumerate()
    {
        requests.push(json!({"jsonrpc":"2.0","id":i+2,"method":"tools/call","params":{"name":name,"arguments":args}}));
    }
    let before = v.ledger();
    let replies = mcp(&v.0, "g3", &requests);
    let names: Vec<_> = replies[0]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "onto_view",
            "onto_drill",
            "onto_compare",
            "onto_branches",
            "onto_crux",
            "onto_sim",
            "onto_propose",
            "onto_verify"
        ]
    );
    assert_eq!(replies.len(), requests.len());
    for r in &replies[1..8] {
        assert_eq!(r["result"]["isError"], false, "{r}");
    }
    assert_eq!(replies[8]["result"]["isError"], true);
    assert_eq!(before, v.ledger());
}
