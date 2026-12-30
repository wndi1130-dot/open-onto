//! End-to-end CLI and MCP verification for `onto world solve` (v5.2 Super-Kernel bridge).
#![forbid(unsafe_code)]

use onto_core::{
    extract,
    model::*,
    store::{Store, sha256_hex},
    text,
};
use serde_json::Value;
use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

fn add_doc(dir: &Path, store: &Store, id: &str, body: &str, reply: &str) {
    let hash = sha256_hex(body.as_bytes());
    let raw_dir = dir.join("raw");
    fs::create_dir_all(&raw_dir).unwrap();
    fs::write(raw_dir.join(format!("{hash}.txt")), body).unwrap();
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
    assert!(bad.is_empty(), "{id}: {bad:?}");
    let mut events = vec![Event::Source(src)];
    events.extend(facts);
    store
        .append_fast(&[Batch {
            v: LEDGER_VERSION,
            id: BatchId(id.into()),
            at: Ts(1),
            actor: Actor::Human,
            events,
        }])
        .unwrap();
}

#[test]
fn world_solve_empty_is_readonly_and_zero_write() {
    let dir = std::env::temp_dir().join(format!("onto-v52-ro-{}", ulid::Ulid::new()));
    let ledger = dir.join("ledger");
    fs::create_dir_all(&ledger).unwrap();
    fs::write(ledger.join("events.jsonl"), b"").unwrap();

    let out = Command::new(env!("CARGO_BIN_EXE_onto"))
        .arg("--dir")
        .arg(&dir)
        .args(["world", "solve", "--json"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!ledger.join(".lock").exists());
    assert!(!dir.join(".onto").exists());

    let parsed: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(parsed["schema"], "onto.kernel.world_solve.v1");
    assert_eq!(parsed["verdict"], "empty");
    assert_eq!(parsed["all_proofs_verified"], true);

    let human = Command::new(env!("CARGO_BIN_EXE_onto"))
        .arg("--dir")
        .arg(&dir)
        .args(["world", "solve"])
        .output()
        .unwrap();
    assert!(human.status.success());
    let text = String::from_utf8(human.stdout).unwrap();
    assert!(text.contains("world-solve empty"), "{text}");
    assert!(!ledger.join(".lock").exists());
    assert!(!dir.join(".onto").exists());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn world_solve_cli_and_g3_mcp_detect_verified_conflict() {
    let dir = std::env::temp_dir().join(format!("onto-v52-solve-{}", ulid::Ulid::new()));
    let store = Store::open(&dir).unwrap();

    let rows = [
        (
            "doc_open",
            "As of year-end 2023, Meridian Depot held opening battery inventory of 500 MWh.",
            "opening battery inventory",
            "stock",
            "2023-12-31",
            "500 MWh",
        ),
        (
            "doc_in",
            "During 2024, Meridian Depot recorded battery inventory inflow of 120 MWh.",
            "battery inventory inflow",
            "flow",
            "2024",
            "120 MWh",
        ),
        (
            "doc_out",
            "During 2024, Meridian Depot recorded battery inventory outflow of 70 MWh.",
            "battery inventory outflow",
            "flow",
            "2024",
            "70 MWh",
        ),
        (
            "doc_close",
            "As of year-end 2024, Meridian Depot held closing battery inventory of 580 MWh.",
            "closing battery inventory",
            "stock",
            "2024-12-31",
            "580 MWh",
        ),
    ];
    for (id, body, metric, kind, date, raw) in rows {
        let reply = format!(
            "E|Meridian Depot|org|logistics depot\nC|1|asserted|unknown|{body}\nM|Meridian Depot|{metric}|{kind}|{date}|{raw}|none|none|none|{metric}"
        );
        add_doc(&dir, &store, id, body, &reply);
    }

    drop(store);
    // Remove .onto cache to verify `world solve` works strictly read-only from ledger + raw.
    let _ = fs::remove_dir_all(dir.join(".onto"));
    let _ = fs::remove_file(dir.join("ledger/.lock"));

    let out = Command::new(env!("CARGO_BIN_EXE_onto"))
        .arg("--dir")
        .arg(&dir)
        .args(["world", "solve", "--json"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!dir.join(".onto").exists());
    assert!(!dir.join("ledger/.lock").exists());

    let parsed: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(parsed["schema"], "onto.kernel.world_solve.v1");
    assert_eq!(parsed["verdict"], "coupled_conflict", "{parsed}");
    assert_eq!(parsed["all_proofs_verified"], true);
    assert_eq!(parsed["dm_decomp"]["proof_verified"], true);
    assert_eq!(parsed["dm_decomp"]["blind_spots"], 0, "{parsed}");
    assert!(parsed["dm_decomp"]["variables"].as_u64().unwrap() >= 4);
    let comp = parsed["components"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["farkas"]["status"] == "repaired")
        .expect("expected repaired coupled component");
    // 1 MWh = 3.6e9 J; each printed integer has +/-0.5 MWh half-ULP rounding slack,
    // so 4 legs absorb 2 MWh and the exact unexplainable SI gap is (30 - 2) * 3.6e9 = 100_800_000_000 J.
    assert_eq!(comp["farkas"]["l1_cost"], "100800000000", "{comp}");
    assert_eq!(comp["farkas"]["min_cardinality"], 1, "{comp}");
    assert_eq!(comp["farkas"]["proof_verified"], true);
    assert_eq!(comp["origin_mus"]["status"], "core_found", "{comp}");
    assert_eq!(comp["origin_mus"]["proof_verified"], true);
    assert_eq!(
        comp["origin_mus"]["minimal_origins"],
        serde_json::json!(["doc_close", "doc_in", "doc_open", "doc_out"]),
        "{comp}"
    );
    assert_eq!(comp["origin_mus"]["omission_witnesses_verified"], 4);
    // 4-term conservation equality is outside difference-constraint grammar -> must be subset_feasible, never unqualified feasible.
    assert_eq!(comp["tropical"]["status"], "subset_feasible", "{comp}");
    assert_eq!(comp["tropical"]["dropped_rows"], 1, "{comp}");

    // MCP g3 must stay strictly 8 tools and support action=world mode=solve.
    let mut child = Command::new(env!("CARGO_BIN_EXE_onto"))
        .arg("--dir")
        .arg(&dir)
        .args(["mcp", "--toolset", "g3"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(
            concat!(
                "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\"}\n",
                "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\"}\n",
                "{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"tools/call\",\"params\":{\"name\":\"onto_sim\",\"arguments\":{\"action\":\"world\",\"mode\":\"solve\"}}}\n",
                "{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"tools/call\",\"params\":{\"name\":\"onto_sim\",\"arguments\":{\"action\":\"world\",\"mode\":\"solve\",\"do\":\"x=1\"}}}\n"
            )
            .as_bytes(),
        )
        .unwrap();
    let mcp_out = child.wait_with_output().unwrap();
    assert!(mcp_out.status.success());
    let lines: Vec<Value> = String::from_utf8(mcp_out.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(lines.len(), 4);
    let tools = lines[1]["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 8, "g3 MCP must remain strictly 8 tools");

    let solve_text = lines[2]["result"]["content"][0]["text"].as_str().unwrap();
    let mcp_solve: Value = serde_json::from_str(solve_text).unwrap();
    assert_eq!(mcp_solve, parsed);

    // Intervention on `solve` must be rejected.
    assert!(
        lines[3]["result"]["isError"].as_bool() == Some(true) || lines[3].get("error").is_some()
    );
    assert!(!dir.join(".onto").exists());

    fs::remove_dir_all(dir).unwrap();
}
