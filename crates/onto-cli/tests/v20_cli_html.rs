#![forbid(unsafe_code)]

use onto_core::{model::*, store::Store};
use serde_json::{Value, json};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

const BIN: &str = env!("CARGO_BIN_EXE_onto");

struct TestVault(PathBuf);
impl TestVault {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("onto-v20-cli-{}", ulid::Ulid::new()));
        let store = Store::open(&dir).unwrap();
        let inq = InquiryId("q".into());
        let lens = Lens::load_from_dir(None, "finance").unwrap();
        let events = vec![
            Event::InquiryOpen(InquiryOpen {
                id: inq.clone(),
                title: "CLI v2.0 Test".into(),
                question: "Audit?".into(),
                lens: lens.name.clone(),
            }),
            Event::LensSnapshot {
                inquiry: inq.clone(),
                lens,
            },
            Event::Item(Item {
                id: ItemId("o1".into()),
                inquiry: inq.clone(),
                slot: "option".into(),
                text: "Opt A".into(),
                parent: None,
                statements: vec![],
            }),
            Event::Item(Item {
                id: ItemId("o2".into()),
                inquiry: inq.clone(),
                slot: "option".into(),
                text: "Opt B".into(),
                parent: None,
                statements: vec![],
            }),
            Event::Item(Item {
                id: ItemId("c1".into()),
                inquiry: inq.clone(),
                slot: "criterion".into(),
                text: "Price".into(),
                parent: None,
                statements: vec![],
            }),
            Event::Item(Item {
                id: ItemId("c2".into()),
                inquiry: inq.clone(),
                slot: "criterion".into(),
                text: "Return".into(),
                parent: None,
                statements: vec![],
            }),
            Event::Item(Item {
                id: ItemId("t1".into()),
                inquiry: inq.clone(),
                slot: "test".into(),
                text: "Compare Opt A vs Opt B".into(),
                parent: None,
                statements: vec![],
            }),
            Event::Criterion(Criterion {
                item: ItemId("c1".into()),
                weight: 1.0,
                direction: Direction::LowerBetter,
                unit: Some("KRW".into()),
            }),
            Event::Criterion(Criterion {
                item: ItemId("c2".into()),
                weight: 1.0,
                direction: Direction::HigherBetter,
                unit: Some("%".into()),
            }),
            Event::Cell(Cell {
                option: ItemId("o1".into()),
                criterion: ItemId("c2".into()),
                value: CellValue::Measure {
                    lo: 5.0,
                    hi: 15.0,
                    unit: Some("%".into()),
                },
                statement: None,
            }),
            Event::Cell(Cell {
                option: ItemId("o2".into()),
                criterion: ItemId("c2".into()),
                value: CellValue::Measure {
                    lo: 10.0,
                    hi: 10.0,
                    unit: Some("%".into()),
                },
                statement: None,
            }),
            Event::Entity(Entity {
                id: EntityId("e1".into()),
                name: "Rates".into(),
                kind: "concept".into(),
                context: None,
                aliases: vec![],
                external_ids: std::collections::BTreeMap::new(),
            }),
            Event::Entity(Entity {
                id: EntityId("e2".into()),
                name: "Demand".into(),
                kind: "concept".into(),
                context: None,
                aliases: vec![],
                external_ids: std::collections::BTreeMap::new(),
            }),
            Event::Statement(Statement {
                id: StatementId("st1".into()),
                basis: Basis::Reported,
                modality: Modality::Asserted,
                text: "Operating income was $120M; </script><img src=x onerror=alert(1)>".into(),
                speaker: Some("Internal Speaker".into()),
                qualifiers: std::collections::BTreeMap::new(),
                valid_from: Some(PartialDate("2025".into())),
                valid_to: Some(PartialDate("2025".into())),
                evidence: vec![],
                support_sets: vec![],
            }),
            Event::Attach {
                inquiry: inq,
                statement: StatementId("st1".into()),
                attached: true,
            },
            Event::Link(Link {
                id: LinkId("l1".into()),
                src: EntityId("e1".into()),
                dst: EntityId("e2".into()),
                family: LinkFamily::Causes,
                label: "affects".into(),
                statement: StatementId("st1".into()),
            }),
        ];
        store
            .append_fast(&[Batch {
                v: LEDGER_VERSION,
                id: BatchId("b0".into()),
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
            "{args:?} failed ({:?}): {}",
            out.status.code(),
            String::from_utf8_lossy(&out.stderr)
        );
        serde_json::from_slice(&out.stdout).unwrap()
    }

    fn ledger(&self) -> Vec<u8> {
        fs::read(self.0.join("ledger/events.jsonl")).unwrap()
    }
}
impl Drop for TestVault {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn l1_glued_500ms_rejected_against_krw_while_dates_and_text_prefix_allowed() {
    let v = TestVault::new();
    let before = v.ledger();
    let out = v.run(&["cell", "o1", "c1", "500ms"]);
    assert_eq!(
        out.status.code(),
        Some(2),
        "500ms against KRW must return EXIT_USAGE"
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains("UNIT_MISMATCH"));
    assert_eq!(v.ledger(), before, "ledger must remain untouched on error");

    // Dates and explicit text: stay CellValue::Text
    v.ok(&["cell", "o1", "c1", "2026-01"]);
    v.ok(&["cell", "o1", "c1", "text:500ms"]);
}

#[test]
fn m1_expect_source_cluster_unions_with_known_clusters() {
    let v = TestVault::new();
    v.ok(&["note", "Baseline fact from local note", "--inquiry", "q"]);
    let exp = v.ok(&[
        "expect",
        "Rates|level|3..5",
        "--kind",
        "human",
        "--p",
        "0.7",
        "--source-cluster",
        "custom.cluster",
    ]);
    let clusters: Vec<&str> = exp["d"]["source_clusters"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(clusters.contains(&"custom.cluster"));
    assert!(
        clusters.len() >= 2,
        "must union custom cluster with known clusters: {clusters:?}"
    );
}

#[test]
fn cli_link_attr_profiles_audit_draft_doctor_fill_and_search_ho() {
    let v = TestVault::new();
    v.ok(&[
        "link-attr",
        "l1",
        "--polarity",
        "inhibits",
        "--note",
        "rate drag",
    ]);

    let rail = v.ok(&["view", "Operating", "--profile", "rail", "--inquiry", "q"]);
    assert_eq!(rail["profile"], "rail");
    assert!(rail["rendered"].as_str().unwrap().contains("[NET_OF]"));

    let cuboid = v.ok(&["view", "Operating", "--profile", "cuboid", "--inquiry", "q"]);
    assert_eq!(cuboid["profile"], "cuboid");
    assert!(
        cuboid["rendered"]
            .as_str()
            .unwrap()
            .contains("5-Axis Cross-Document Matrix")
    );

    let draft_path = v.0.join("draft.md");
    fs::write(
        &draft_path,
        "Operating income minus depreciation is 99% and 2 * 3 = 11.",
    )
    .unwrap();
    let ad = v.ok(&[
        "audit-draft",
        draft_path.to_str().unwrap(),
        "--query",
        "Operating",
        "--inquiry",
        "q",
    ]);
    assert!(
        !ad["double_deduction_warnings"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(
        !ad["inline_arithmetic_errors"]
            .as_array()
            .unwrap()
            .is_empty()
    );

    let doc = v.ok(&["doctor", "--fill"]);
    assert_eq!(doc["fill"]["signed_links"], 1);

    let ho = v.ok(&["search", "Operating", "--ho"]);
    assert!(ho.is_array());
}

#[test]
fn cli_sim_laws_manifold_tornado_signposts() {
    let v = TestVault::new();
    let lit = v.ok(&["sim", "law", "little", "--lambda", "50", "--latency", "0.2"]);
    assert!((lit["value"].as_f64().unwrap() - 10.0).abs() < 1e-6);

    let usl = v.ok(&[
        "sim",
        "law",
        "usl",
        "--lambda1",
        "100",
        "--alpha",
        "0.05",
        "--beta",
        "0.0",
        "--n",
        "8",
    ]);
    assert!(usl["details"].as_str().unwrap().contains("beta = 0"));

    let fan = v.ok(&["sim", "law", "fanout", "--p", "0.01", "--n", "50"]);
    assert!(fan["value"].as_f64().unwrap() > 0.39);

    let torn = v.ok(&["sim", "tornado", "q"]);
    assert!(
        torn.as_array()
            .unwrap()
            .iter()
            .any(|t| t["flips_winner"] == true)
    );

    let sp = v.ok(&["sim", "signposts", "q"]);
    assert_eq!(sp.as_array().unwrap().len(), 1);

    let mf = v.ok(&[
        "sim",
        "manifold",
        "q",
        "--x",
        "o1:c2=5..15",
        "--y",
        "o2:c2=8..12",
        "--grid",
        "7",
    ]);
    assert_eq!(mf["total_cells"], 49);
}

#[test]
fn zero_key_local_folder_audit_and_html_export_security_csp_and_public_redaction() {
    let v = TestVault::new();
    // 1. Zero-key local folder audit
    let raw_dir = v.0.join("raw_docs");
    fs::create_dir_all(&raw_dir).unwrap();
    fs::write(
        raw_dir.join("doc1.md"),
        "Capex balance as of 2025 was $815M.",
    )
    .unwrap();
    fs::write(raw_dir.join("doc2.md"), "Press claimed $815B capex.").unwrap();
    let local_html = v.0.join("local_audit.html");
    let local_out = Command::new(BIN)
        .args([
            "--json",
            "audit",
            raw_dir.to_str().unwrap(),
            "--html",
            local_html.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        local_out.status.success(),
        "{}",
        String::from_utf8_lossy(&local_out.stderr)
    );
    assert!(local_html.exists());

    // 2. Vault export --html: hostile XSS escape, strict SHA-256 CSP, zero innerHTML, overwrite guard
    let out_html = v.0.join("workbench.html");
    v.ok(&[
        "export",
        "--html",
        out_html.to_str().unwrap(),
        "--inquiry",
        "q",
    ]);
    let html = fs::read_to_string(&out_html).unwrap();
    assert!(html.contains("default-src 'none'"));
    assert!(html.contains("script-src 'sha256-"));
    assert!(html.contains("style-src 'sha256-"));
    assert!(!html.contains("innerHTML"));
    assert!(
        !html.contains("</script><img"),
        "raw hostile script-close must be unicode-escaped!"
    );
    assert!(
        html.contains("\\u003c/script\\u003e"),
        "escaped sequence must appear inside JSON"
    );

    // Overwrite without --force fails; with --force succeeds
    let refuse = v.run(&[
        "export",
        "--html",
        out_html.to_str().unwrap(),
        "--inquiry",
        "q",
    ]);
    assert!(!refuse.status.success());
    v.ok(&[
        "export",
        "--html",
        out_html.to_str().unwrap(),
        "--inquiry",
        "q",
        "--public",
        "--force",
    ]);
    let pub_html = fs::read_to_string(&out_html).unwrap();
    assert!(
        !pub_html.contains("Internal Speaker"),
        "--public must redact speaker names"
    );
    assert!(pub_html.contains("\"public_redacted\":true"));
}

#[test]
fn cli_demo_generates_workbench_catching_all_four_traps() {
    let tmp = std::env::temp_dir().join(format!("onto-demo-{}.html", ulid::Ulid::new()));
    let out = Command::new(BIN)
        .args(["--json", "demo", "--html", tmp.to_str().unwrap(), "--force"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let val: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(val["catches"]["double_deduction"].as_u64().unwrap() >= 1);
    assert!(val["catches"]["sheaf_tensions"].as_u64().unwrap() >= 2);
    assert!(val["catches"]["numeric_conflicts"].as_u64().unwrap() >= 1);
    assert!(val["catches"]["tornado_flips"].as_u64().unwrap() >= 1);
    let html = fs::read_to_string(&tmp).unwrap();
    assert!(html.contains("open-onto v2.0"));
    let _ = fs::remove_file(tmp);
}

#[test]
fn mcp_g3_keeps_exact_eight_tools_and_supports_v20_extensions() {
    let v = TestVault::new();
    let reqs = vec![
        json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"onto_view","arguments":{"query":"Operating","profile":"rail","inquiry":"q"}}}),
        json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"onto_sim","arguments":{"action":"audit","inquiry":"q"}}}),
        json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"onto_propose","arguments":{"kind":"link_attr","link_id":"l1","polarity":"promotes"}}}),
    ];
    let mut child = Command::new(BIN)
        .arg("--dir")
        .arg(&v.0)
        .args(["mcp", "--toolset", "g3"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let mut inp = child.stdin.take().unwrap();
        for r in &reqs {
            writeln!(inp, "{r}").unwrap();
        }
    }
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let replies: Vec<Value> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(replies[0]["result"]["tools"].as_array().unwrap().len(), 8);
    assert_eq!(replies[1]["result"]["isError"], false);
    assert_eq!(replies[2]["result"]["isError"], false);
    assert_eq!(replies[3]["result"]["isError"], false);
    let prop_txt = replies[3]["result"]["content"][0]["text"].as_str().unwrap();
    let prop_val: Value = serde_json::from_str(prop_txt).unwrap();
    assert_eq!(prop_val["queued"], true);
    assert_eq!(prop_val["auto_accepted"], false);
    let _ = Path::new(&v.0);
}

#[test]
fn cli_ask_supports_composed_lens_and_vault_audit_exports_html() {
    let v = TestVault::new();
    let asked = v.ok(&["ask", "Does expansion hold?", "--lens", "strategy+finance"]);
    assert_eq!(asked["lens"], "strategy+finance");

    let html_path = v.0.join("audit_out.html");
    let aud = v.ok(&[
        "audit",
        "--inquiry",
        "q",
        "--html",
        html_path.to_str().unwrap(),
    ]);
    assert!(aud["sheaf"].is_object());
    assert!(aud["scale"].is_array());
    assert!(aud["dynamics"].is_array());
    assert!(aud["coverage"].is_object());
    assert!(html_path.exists());
}

#[test]
fn exported_html_csp_sha256_hashes_match_embedded_style_and_script_exactly() {
    use sha2::{Digest, Sha256};

    fn b64(bytes: &[u8]) -> String {
        const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        for c in bytes.chunks(3) {
            let n = ((c[0] as u32) << 16)
                | ((c.get(1).copied().unwrap_or(0) as u32) << 8)
                | (c.get(2).copied().unwrap_or(0) as u32);
            out.push(T[((n >> 18) & 0x3f) as usize] as char);
            out.push(T[((n >> 12) & 0x3f) as usize] as char);
            out.push(if c.len() > 1 {
                T[((n >> 6) & 0x3f) as usize] as char
            } else {
                '='
            });
            out.push(if c.len() > 2 {
                T[(n & 0x3f) as usize] as char
            } else {
                '='
            });
        }
        out
    }

    let v = TestVault::new();
    let out_html = v.0.join("csp_check.html");
    v.ok(&[
        "export",
        "--html",
        out_html.to_str().unwrap(),
        "--inquiry",
        "q",
    ]);
    let html = fs::read_to_string(&out_html).unwrap();

    let style_body = html
        .split("<style>")
        .nth(1)
        .unwrap()
        .split("</style>")
        .next()
        .unwrap();
    let script_body = html
        .split("<script>")
        .nth(1)
        .unwrap()
        .split("</script>")
        .next()
        .unwrap();

    let style_h = b64(Sha256::digest(style_body.as_bytes()).as_slice());
    let script_h = b64(Sha256::digest(script_body.as_bytes()).as_slice());
    assert!(html.contains(&format!("style-src 'sha256-{style_h}'")));
    assert!(html.contains(&format!("script-src 'sha256-{script_h}'")));
    assert!(!style_body.contains("http://") && !style_body.contains("https://"));
    assert!(!script_body.contains("http://") && !script_body.contains("https://"));
}

#[test]
fn exported_html_obsidian_vault_included_only_when_not_public_and_human_notes_redacted() {
    let v = TestVault::new();
    v.ok(&["note", "PRIVATE_HUMAN_NOTE_TOKEN_9911", "--inquiry", "q"]);
    let priv_html = v.0.join("priv.html");
    let pub_html = v.0.join("pub.html");

    v.ok(&[
        "export",
        "--html",
        priv_html.to_str().unwrap(),
        "--inquiry",
        "q",
        "--obsidian-vault",
        "MyVault",
    ]);
    let priv_s = fs::read_to_string(&priv_html).unwrap();
    assert!(priv_s.contains("\"obsidian_vault\":\"MyVault\""));
    assert!(priv_s.contains("PRIVATE_HUMAN_NOTE_TOKEN_9911"));

    v.ok(&[
        "export",
        "--html",
        pub_html.to_str().unwrap(),
        "--inquiry",
        "q",
        "--obsidian-vault",
        "MyVault",
        "--public",
    ]);
    let pub_s = fs::read_to_string(&pub_html).unwrap();
    assert!(pub_s.contains("\"obsidian_vault\":null"));
    assert!(!pub_s.contains("PRIVATE_HUMAN_NOTE_TOKEN_9911"));
}

#[test]
fn verify_strict_does_not_fail_on_unknown_optional_v2_checks() {
    let v = TestVault::new();
    // finance lens checks `stock_flow_consistent` and `no_double_deduction` are Unknown (no measurements/formulas) -> Info only!
    let out = v.run(&["verify", "--inquiry", "q", "--lens-strict"]);
    let val: Value = serde_json::from_slice(&out.stdout).unwrap();
    let issues = val["issues"].as_array().unwrap();
    for code in ["stock_flow_consistent", "no_double_deduction"] {
        if let Some(iss) = issues
            .iter()
            .find(|i| i["code"].as_str().unwrap_or("").ends_with(code))
        {
            assert_eq!(iss["severity"], "info", "absent data must stay info: {iss}");
        }
    }
}

#[test]
fn js_rank_whatif_matches_rust_score_rank_with_weights_within_1e9() {
    let v = TestVault::new();
    // Set numeric prices so both criteria are active
    v.ok(&["cell", "o1", "c1", "100 KRW"]);
    v.ok(&["cell", "o2", "c1", "200 KRW"]);
    let out_html = v.0.join("parity.html");
    v.ok(&[
        "export",
        "--html",
        out_html.to_str().unwrap(),
        "--inquiry",
        "q",
    ]);
    let html = fs::read_to_string(&out_html).unwrap();

    // Extract embedded JSON payload & compare Rust score::rank_with_weights against JS rankWhatIf if Node is available
    let json_raw = html
        .split("<script id=\"onto-data\" type=\"application/json\">")
        .nth(1)
        .unwrap()
        .split("</script>")
        .next()
        .unwrap();
    let payload: Value = serde_json::from_str(json_raw).unwrap();
    assert!(payload["whatif"]["options"].as_array().unwrap().len() == 2);

    let st = Store::open_existing(&v.0).unwrap().load_state().unwrap();
    let weights =
        std::collections::BTreeMap::from([(ItemId("c1".into()), 2.0), (ItemId("c2".into()), 1.0)]);
    let rust_ranks =
        onto_core::score::rank_with_weights(&st, &InquiryId("q".into()), &[], &weights);

    if Command::new("node")
        .arg("-v")
        .output()
        .is_ok_and(|o| o.status.success())
    {
        let js_src = include_str!("../assets/explorer.js");
        let fn_start = js_src.find("function rankWhatIf").unwrap();
        let fn_end = js_src.find("window.__ontoRankWhatIf").unwrap();
        let rank_fn = &js_src[fn_start..fn_end];
        let harness = format!(
            "{rank_fn}\nconst model = {};\nconst res = rankWhatIf(model, {{\"c1\":2.0,\"c2\":1.0}});\nconsole.log(JSON.stringify(res));",
            payload["whatif"]
        );
        let node_out = Command::new("node")
            .args(["-e", &harness])
            .output()
            .unwrap();
        assert!(
            node_out.status.success(),
            "{}",
            String::from_utf8_lossy(&node_out.stderr)
        );
        let js_ranks: Vec<Value> = serde_json::from_slice(&node_out.stdout).unwrap();
        assert_eq!(js_ranks.len(), rust_ranks.len());
        for (r, j) in rust_ranks.iter().zip(js_ranks.iter()) {
            assert_eq!(r.option.0, j["id"].as_str().unwrap());
            assert_eq!(r.best_rank as u64, j["best_rank"].as_u64().unwrap());
            assert_eq!(r.worst_rank as u64, j["worst_rank"].as_u64().unwrap());
            assert!((r.min_score - j["min_score"].as_f64().unwrap()).abs() < 1e-9);
            assert!((r.max_score - j["max_score"].as_f64().unwrap()).abs() < 1e-9);
        }
    }
}

#[test]
fn cli_audit_local_nonexistent_path_returns_usage_error() {
    let out = Command::new(BIN)
        .args(["audit", "definitely_missing_folder_xyz_987654"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn opus56_h1_public_export_redacts_conflicting_human_notes_from_crux_and_alerts() {
    let v = TestVault::new();
    let n1 = v.ok(&[
        "note",
        "SECRET_HUMAN_NOTE_ALPHA_4411 cost $900B",
        "--inquiry",
        "q",
    ]);
    let n2 = v.ok(&[
        "note",
        "SECRET_HUMAN_NOTE_BETA_5522 cost $900M",
        "--inquiry",
        "q",
    ]);
    let id1 = n1["statement"].as_str().unwrap();
    let id2 = n2["statement"].as_str().unwrap();
    v.ok(&["challenge", id1, id2, "--reason", "private conflict"]);

    let pub_html = v.0.join("public_conflict_redacted.html");
    v.ok(&[
        "export",
        "--html",
        pub_html.to_str().unwrap(),
        "--inquiry",
        "q",
        "--public",
    ]);
    let html = fs::read_to_string(&pub_html).unwrap();
    assert!(
        !html.contains("SECRET_HUMAN_NOTE_ALPHA_4411"),
        "H1 leak: conflicting human note A leaked into --public HTML"
    );
    assert!(
        !html.contains("SECRET_HUMAN_NOTE_BETA_5522"),
        "H1 leak: conflicting human note B leaked into --public HTML"
    );
}

#[test]
fn opus56_h5_h6_js_whatif_parity_ratings_formulas_constraints_and_single_pass_template() {
    let v = TestVault::new();
    // Add rating criterion (A=5, B=4), numeric criterion (A=0, B=10), equal LowerBetter, formula, and unknown hard constraint!
    let r_crit = v.ok(&["item", "q", "criterion", "QualityRating"]);
    let rc_id = r_crit["item"].as_str().unwrap();
    v.ok(&[
        "criterion",
        "q",
        rc_id,
        "--weight",
        "1.0",
        "--dir",
        "higher",
    ]);
    v.ok(&["cell", "o1", rc_id, "rating:5"]);
    v.ok(&["cell", "o2", rc_id, "rating:4"]);

    let n_crit = v.ok(&["item", "q", "criterion", "ScoreNum"]);
    let nc_id = n_crit["item"].as_str().unwrap();
    v.ok(&[
        "criterion",
        "q",
        nc_id,
        "--weight",
        "0.5",
        "--dir",
        "higher",
    ]);
    v.ok(&["cell", "o1", nc_id, "0"]);
    v.ok(&["cell", "o2", nc_id, "10"]);

    let f_crit = v.ok(&["item", "q", "criterion", "DoubledScore"]);
    let fc_id = f_crit["item"].as_str().unwrap();
    v.ok(&[
        "criterion",
        "q",
        fc_id,
        "--weight",
        "0.25",
        "--dir",
        "higher",
    ]);
    v.ok(&["cell", "o1", fc_id, "=([ScoreNum] * 2)"]);
    v.ok(&["cell", "o2", fc_id, "=([ScoreNum] * 2)"]);

    // Equal LowerBetter cells (both 100 KRW -> Rust scores 0.0)
    v.ok(&["cell", "o1", "c1", "100 KRW"]);
    v.ok(&["cell", "o2", "c1", "100 KRW"]);

    // Hard constraint left unknown on o1 -> worst_rank must widen to 2
    let h_crit = v.ok(&["item", "q", "criterion", "MinSafety"]);
    let hc_id = h_crit["item"].as_str().unwrap();
    v.ok(&[
        "criterion",
        "q",
        hc_id,
        "--weight",
        "0.0",
        "--dir",
        "at_least",
        "--limit",
        "5",
    ]);
    v.ok(&["cell", "o2", hc_id, "8"]);

    // Also include literal `__ONTO_JS__` in a note to test single-pass template substitution (H6/Low)!
    v.ok(&[
        "note",
        "Literal marker __ONTO_JS__ and __ONTO_CSS__ inside text",
        "--inquiry",
        "q",
    ]);

    let out_html = v.0.join("h5_parity.html");
    v.ok(&[
        "export",
        "--html",
        out_html.to_str().unwrap(),
        "--inquiry",
        "q",
    ]);
    let html = fs::read_to_string(&out_html).unwrap();
    assert!(
        html.contains("Literal marker __ONTO_JS__ and __ONTO_CSS__ inside text"),
        "single-pass substitution must leave literal marker untouched inside JSON"
    );

    let json_raw = html
        .split("<script id=\"onto-data\" type=\"application/json\">")
        .nth(1)
        .unwrap()
        .split("</script>")
        .next()
        .unwrap();
    let payload: Value = serde_json::from_str(json_raw).unwrap();
    let st = Store::open_existing(&v.0).unwrap().load_state().unwrap();
    let weights = std::collections::BTreeMap::from([
        (ItemId("c1".into()), 1.0),
        (ItemId("c2".into()), 0.0),
        (ItemId(rc_id.into()), 1.0),
        (ItemId(nc_id.into()), 0.5),
        (ItemId(fc_id.into()), 0.25),
    ]);
    let rust_ranks =
        onto_core::score::rank_with_weights(&st, &InquiryId("q".into()), &[], &weights);

    let js_src = include_str!("../assets/explorer.js").replace("\r\n", "\n");
    let fn_start = js_src.find("function rankWhatIf").unwrap();
    let fn_end = js_src.find("window.__ontoRankWhatIf").unwrap();
    let rank_fn = &js_src[fn_start..fn_end];
    let w_json = serde_json::json!({
        "c1": 1.0,
        "c2": 0.0,
        rc_id: 1.0,
        nc_id: 0.5,
        fc_id: 0.25
    });
    let harness = format!(
        "{rank_fn}\nconst model = {};\nconst res = rankWhatIf(model, {});\nconsole.log(JSON.stringify(res));",
        payload["whatif"], w_json
    );
    let node_out = Command::new("node")
        .args(["-e", &harness])
        .output()
        .expect("node required to verify H5 JS/Rust What-If parity");
    assert!(
        node_out.status.success(),
        "{}",
        String::from_utf8_lossy(&node_out.stderr)
    );
    let js_ranks: Vec<Value> = serde_json::from_slice(&node_out.stdout).unwrap();
    assert_eq!(js_ranks.len(), rust_ranks.len());
    for (r, j) in rust_ranks.iter().zip(js_ranks.iter()) {
        assert_eq!(
            r.option.0,
            j["id"].as_str().unwrap(),
            "order mismatch: {rust_ranks:?} vs {js_ranks:?}"
        );
        assert_eq!(
            r.best_rank as u64,
            j["best_rank"].as_u64().unwrap(),
            "best_rank mismatch"
        );
        assert_eq!(
            r.worst_rank as u64,
            j["worst_rank"].as_u64().unwrap(),
            "worst_rank mismatch"
        );
        assert!(
            (r.min_score - j["min_score"].as_f64().unwrap()).abs() < 1e-9,
            "min_score mismatch: {} vs {}",
            r.min_score,
            j["min_score"]
        );
        assert!(
            (r.max_score - j["max_score"].as_f64().unwrap()).abs() < 1e-9,
            "max_score mismatch: {} vs {}",
            r.max_score,
            j["max_score"]
        );
    }
}
