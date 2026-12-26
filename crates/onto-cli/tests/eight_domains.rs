//! Offline, deterministic end-to-end integration suite: 8 unrelated domains + adversarial suites.
//! Exercises both the real compiled `onto` binary and `onto_core` APIs.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use onto_core::model::*;
use onto_core::store::Store;

const BIN: &str = env!("CARGO_BIN_EXE_onto");

/// Minimal scratch directory (unique per test).
struct Scratch {
    path: PathBuf,
}

impl Scratch {
    fn new(tag: &str) -> Self {
        let id = ulid::Ulid::new();
        let path = std::env::temp_dir().join(format!("onto-it-{tag}-{id}"));
        fs::create_dir_all(&path).expect("create scratch dir");
        Self { path }
    }

    fn dir(&self) -> &Path {
        &self.path
    }

    fn join(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

fn onto(dir: &Path, args: &[&str]) -> Run {
    let mut cmd = Command::new(BIN);
    cmd.arg("--dir").arg(dir).arg("--json").args(args);
    let out = cmd.output().expect("spawn onto");
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

fn onto_plain(dir: &Path, args: &[&str]) -> Run {
    let mut cmd = Command::new(BIN);
    cmd.arg("--dir").arg(dir).args(args);
    let out = cmd.output().expect("spawn onto");
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

fn json_of(run: &Run) -> serde_json::Value {
    serde_json::from_str(&run.stdout).unwrap_or_else(|e| {
        panic!(
            "invalid JSON ({e}): stdout={} stderr={}",
            run.stdout, run.stderr
        )
    })
}

fn assert_ok(run: &Run, what: &str) {
    assert!(
        run.code == 0,
        "{what} failed (code {}): stdout={} stderr={}",
        run.code,
        run.stdout,
        run.stderr
    );
}

fn critical_count(report: &serde_json::Value) -> u64 {
    report
        .get("issues")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter(|i| i.get("severity").and_then(|s| s.as_str()) == Some("critical"))
                .count() as u64
        })
        .unwrap_or(0)
}

fn warning_count(report: &serde_json::Value) -> u64 {
    report
        .get("issues")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter(|i| i.get("severity").and_then(|s| s.as_str()) == Some("warning"))
                .count() as u64
        })
        .unwrap_or(0)
}

// ───────────────────────── Domain 1: Startup Contest (opportunity) ─────────────────────────

#[test]
fn eight_domains_end_to_end_zero_domain_bias() {
    let s = Scratch::new("eight-domains");
    let dir = s.dir();

    // Domain 1 — Startup Contest (opportunity lens): zero Critical.
    let d1_ask = onto(
        dir,
        &[
            "ask",
            "Why do field ops still use spreadsheets?",
            "--lens",
            "opportunity",
        ],
    );
    assert_ok(&d1_ask, "d1 ask");
    let d1_inq = json_of(&d1_ask)["inquiry"]
        .as_str()
        .expect("d1 inquiry id")
        .to_string();
    assert_ok(
        &onto(
            dir,
            &[
                "note",
                "Field crews keep offline spreadsheets because the truck has no signal.",
                "--inquiry",
                &d1_inq,
            ],
        ),
        "d1 note",
    );
    assert_ok(
        &onto(
            dir,
            &[
                "item",
                &d1_inq,
                "friction",
                "Trucks have no cellular coverage",
            ],
        ),
        "d1 friction",
    );
    assert_ok(
        &onto(
            dir,
            &[
                "item",
                &d1_inq,
                "workaround",
                "Crews download spreadsheets nightly",
            ],
        ),
        "d1 workaround",
    );
    assert_ok(
        &onto(
            dir,
            &[
                "item",
                &d1_inq,
                "test",
                "Survey 12 crews on nightly upload friction",
            ],
        ),
        "d1 test",
    );
    let v1 = onto(dir, &["verify", "--inquiry", &d1_inq]);
    assert_ok(&v1, "d1 verify");
    assert_eq!(critical_count(&json_of(&v1)), 0, "d1 must have 0 Critical");

    // Domain 2 — Macro / Interest Rates (mechanism lens), CJK search + 0 Critical.
    assert_ok(
        &onto(
            dir,
            &["ask", "Who wins when rates rise?", "--lens", "mechanism"],
        ),
        "d2 ask",
    );
    let kr = s.join("rates.txt");
    fs::write(
        &kr,
        "기준금리 3.5% 인상과 중소형주 자금조달 비용.\n\
Interest-rate hikes squeeze small-cap refinancing costs.\n\
기준금리 인상은 중소형주 밸류에이션에 압박을 준다.\n",
    )
    .expect("write kr file");
    assert_ok(
        &onto(dir, &["add", kr.to_str().expect("utf8 path")]),
        "d2 add",
    );
    let q_kr = onto(dir, &["search", "기준금리"]);
    assert_ok(&q_kr, "d2 search cjk");
    let kr_hits = json_of(&q_kr).as_array().cloned().unwrap_or_default();
    assert!(
        !kr_hits.is_empty(),
        "CJK query must find hits: {}",
        q_kr.stdout
    );

    let q_en = onto(dir, &["search", "금"]);
    assert_ok(&q_en, "d2 search short cjk");
    let en_hits = json_of(&q_en).as_array().cloned().unwrap_or_default();
    assert!(
        !en_hits.is_empty(),
        "short CJK query must find hits: {}",
        q_en.stdout
    );

    let v2 = onto(dir, &["verify"]);
    assert_ok(&v2, "d2 verify");
    assert_eq!(critical_count(&json_of(&v2)), 0, "d2 must have 0 Critical");

    // Domain 3 — AI Agents (explore lens).
    assert_ok(
        &onto(
            dir,
            &[
                "ask",
                "Do tool-using agents reduce or add supervision?",
                "--lens",
                "explore",
            ],
        ),
        "d3 ask",
    );
    assert_ok(
        &onto(
            dir,
            &[
                "note",
                "Agents cut routine tickets while adding review load.",
            ],
        ),
        "d3 note a",
    );
    assert_ok(
        &onto(
            dir,
            &[
                "note",
                "Agents increase review load when tools fail silently.",
            ],
        ),
        "d3 note b",
    );
    let q3 = onto(dir, &["search", "agents"]);
    assert_ok(&q3, "d3 search");
    assert!(
        !json_of(&q3)
            .as_array()
            .cloned()
            .unwrap_or_default()
            .is_empty()
    );

    // Domain 4 — History Debate (mechanism lens), speakers + sync wiki.
    let d4_ask = onto(
        dir,
        &[
            "ask",
            "Was the decline structural or contingent?",
            "--lens",
            "mechanism",
        ],
    );
    assert_ok(&d4_ask, "d4 ask");
    let d4_inq = json_of(&d4_ask)["inquiry"]
        .as_str()
        .expect("d4 inq")
        .to_string();
    assert_ok(
        &onto(
            dir,
            &[
                "note",
                "The decline was structural.",
                "--inquiry",
                &d4_inq,
                "--speaker",
                "Gibbon",
            ],
        ),
        "d4 note gibbon",
    );
    assert_ok(
        &onto(
            dir,
            &[
                "note",
                "The decline was contingent on a run of bad luck.",
                "--inquiry",
                &d4_inq,
                "--speaker",
                "Heather",
            ],
        ),
        "d4 note heather",
    );
    let sync4 = onto(dir, &["sync"]);
    assert_ok(&sync4, "d4 sync");
    let wiki_dir = dir.join("wiki");
    assert!(wiki_dir.is_dir(), "wiki dir must exist after sync");
    let mut pages = 0usize;
    for entry in fs::read_dir(&wiki_dir).expect("read wiki dir") {
        let p = entry.expect("dir entry").path();
        if p.extension().is_some_and(|e| e == "md") {
            let content = fs::read_to_string(&p).expect("read page");
            assert!(
                !content.trim().is_empty(),
                "page {} must be non-empty",
                p.display()
            );
            pages += 1;
        }
    }
    assert!(pages > 0, "sync must render at least one wiki page");

    // Domain 5 — Math Theorem (learn lens): 0 Warnings / 0 Critical, no contrarian planting needed.
    let s5 = Scratch::new("dom5-math");
    let d5 = s5.dir();
    let d5_ask = onto(
        d5,
        &[
            "ask",
            "Why does a compact metric space have convergent subsequences?",
            "--lens",
            "learn",
        ],
    );
    assert_ok(&d5_ask, "d5 ask");
    let d5_inq = json_of(&d5_ask)["inquiry"]
        .as_str()
        .expect("d5 inq")
        .to_string();
    assert_ok(
        &onto(
            d5,
            &[
                "note",
                "A metric space is compact iff it is sequentially compact.",
                "--inquiry",
                &d5_inq,
                "--modality",
                "definition",
            ],
        ),
        "d5 note definition",
    );
    assert_ok(
        &onto(d5, &["item", &d5_inq, "concept", "Sequential compactness"]),
        "d5 concept",
    );
    assert_ok(
        &onto(
            d5,
            &[
                "item",
                &d5_inq,
                "prerequisite",
                "Bolzano-Weierstrass theorem",
            ],
        ),
        "d5 prereq",
    );
    assert_ok(
        &onto(
            d5,
            &[
                "item",
                &d5_inq,
                "counterexample",
                "Open interval (0,1) is not compact",
            ],
        ),
        "d5 counterexample",
    );
    let v5 = onto(d5, &["verify", "--inquiry", &d5_inq]);
    assert_ok(&v5, "d5 verify");
    let j5 = json_of(&v5);
    assert_eq!(
        warning_count(&j5),
        0,
        "d5 must have 0 Warnings: {}",
        v5.stdout
    );
    assert_eq!(
        critical_count(&j5),
        0,
        "d5 must have 0 Critical: {}",
        v5.stdout
    );

    // Domain 6 — Sourdough Baking (explore lens): empirical calibration 0.5.
    let s6 = Scratch::new("dom6-bread");
    let d6 = s6.dir();
    let d6_ask = onto(
        d6,
        &[
            "ask",
            "What bulk-ferment time works at 22C?",
            "--lens",
            "explore",
        ],
    );
    assert_ok(&d6_ask, "d6 ask");
    let d6_inq = json_of(&d6_ask)["inquiry"]
        .as_str()
        .expect("d6 inq")
        .to_string();
    let d6_note = onto(
        d6,
        &[
            "note",
            "At 22C a 6 hour bulk ferment is usually adequate.",
            "--inquiry",
            &d6_inq,
        ],
    );
    assert_ok(&d6_note, "d6 note");
    let d6_st = json_of(&d6_note)["statement"]
        .as_str()
        .expect("d6 stmt id")
        .to_string();
    assert_ok(
        &onto(d6, &["verdict", &d6_st, "--outcome", "correct"]),
        "d6 verdict correct",
    );
    assert_ok(
        &onto(d6, &["verdict", &d6_st, "--outcome", "wrong"]),
        "d6 verdict wrong",
    );
    let v6 = onto(d6, &["verify"]);
    assert_ok(&v6, "d6 verify");
    let j6 = json_of(&v6);
    let acc = j6["calibration"]["by_actor"]
        .as_array()
        .and_then(|arr| arr.iter().find(|b| b["key"] == "human"))
        .and_then(|b| b["accuracy"].as_f64())
        .unwrap_or_else(|| panic!("calibration.by_actor human accuracy missing: {}", v6.stdout));
    assert!(
        (acc - 0.5).abs() < 1e-9,
        "expected empirical accuracy 0.5, got {acc}"
    );

    // Domain 7 — Music Theory (learn lens): local file, search, sync readable.
    let s7 = Scratch::new("dom7-music");
    let d7 = s7.dir();
    assert_ok(
        &onto(
            d7,
            &[
                "ask",
                "Why does the circle of fifths organize keys?",
                "--lens",
                "learn",
            ],
        ),
        "d7 ask",
    );
    let fifths = s7.join("fifths.txt");
    fs::write(
        &fifths,
        "The circle of fifths orders keys by perfect fifths.\n\
Moving one step around the circle of fifths adds a sharp.\n\
The circle of fifths therefore encodes key signatures compactly.\n",
    )
    .expect("write fifths file");
    assert_ok(
        &onto(d7, &["add", fifths.to_str().expect("utf8 path")]),
        "d7 add",
    );
    let q7 = onto(d7, &["search", "fifths"]);
    assert_ok(&q7, "d7 search");
    let hits7 = json_of(&q7).as_array().cloned().unwrap_or_default();
    assert!(
        !hits7.is_empty(),
        "music query must find hits: {}",
        q7.stdout
    );
    assert_ok(&onto(d7, &["sync"]), "d7 sync");
    let wiki7 = d7.join("wiki");
    assert!(wiki7.is_dir(), "d7 wiki dir must exist");
    let mut md7 = 0usize;
    for entry in fs::read_dir(&wiki7).expect("read d7 wiki") {
        let p = entry.expect("entry").path();
        if p.extension().is_some_and(|e| e == "md") {
            let content = fs::read_to_string(&p).expect("read page");
            assert!(!content.trim().is_empty(), "d7 page {} empty", p.display());
            md7 += 1;
        }
    }
    assert!(md7 > 0, "d7 sync must create at least one readable page");

    // Domain 8 — Everyday Health (decide lens): unknown interval, weight flip, top_voi_unknowns.
    let s8 = Scratch::new("dom8-coffee");
    let d8 = s8.dir();
    let d8_ask = onto(
        d8,
        &[
            "ask",
            "When should I drink coffee to protect sleep?",
            "--lens",
            "decide",
        ],
    );
    assert_ok(&d8_ask, "d8 ask");
    let d8_inq = json_of(&d8_ask)["inquiry"]
        .as_str()
        .expect("d8 inq")
        .to_string();
    let item_out = |slot: &str, text: &str| -> String {
        let r = onto(d8, &["item", &d8_inq, slot, text]);
        assert_ok(&r, "d8 item");
        json_of(&r)["item"]
            .as_str()
            .unwrap_or_else(|| panic!("item id missing: {}", r.stdout))
            .to_string()
    };
    let morning = item_out("option", "Morning Coffee");
    let afternoon = item_out("option", "Afternoon Coffee");
    let decaf = item_out("option", "Decaf");

    let crit_sleep = item_out("criterion", "Sleep Latency");
    let crit_alert = item_out("criterion", "Alertness");
    assert_ok(
        &onto(d8, &["criterion", &d8_inq, &crit_sleep, "--dir", "lower"]),
        "d8 crit sleep",
    );
    assert_ok(
        &onto(d8, &["criterion", &d8_inq, &crit_alert, "--dir", "higher"]),
        "d8 crit alert",
    );

    // Cells with explicit unknown spans.
    assert_ok(
        &onto(d8, &["cell", &morning, &crit_sleep, "unknown"]),
        "d8 cell m/s",
    );
    assert_ok(
        &onto(d8, &["cell", &morning, &crit_alert, "8"]),
        "d8 cell m/a",
    );
    assert_ok(
        &onto(d8, &["cell", &afternoon, &crit_sleep, "unknown"]),
        "d8 cell a/s",
    );
    assert_ok(
        &onto(d8, &["cell", &afternoon, &crit_alert, "6"]),
        "d8 cell a/a",
    );
    assert_ok(
        &onto(d8, &["cell", &decaf, &crit_sleep, "1"]),
        "d8 cell d/s",
    );
    assert_ok(
        &onto(d8, &["cell", &decaf, &crit_alert, "2"]),
        "d8 cell d/a",
    );

    let wf = onto(d8, &["whatif", &d8_inq]);
    assert_ok(&wf, "d8 whatif");
    let ranks = json_of(&wf)
        .as_array()
        .cloned()
        .unwrap_or_else(|| panic!("whatif ranks array missing: {}", wf.stdout));
    assert!(!ranks.is_empty(), "whatif must return RankRange items");
    let any_interval = ranks.iter().any(|r| {
        let best = r.get("best_rank").and_then(|v| v.as_u64()).unwrap_or(0);
        let worst = r.get("worst_rank").and_then(|v| v.as_u64()).unwrap_or(0);
        let unknown = r
            .get("unknown_criteria")
            .and_then(|v| v.as_array())
            .map(|a| !a.is_empty())
            .unwrap_or(false);
        unknown && worst > best
    });
    assert!(
        any_interval,
        "unknown criteria must widen rank interval: {}",
        wf.stdout
    );

    let wf_w = onto(
        d8,
        &["whatif", &d8_inq, "--weight", &format!("{crit_alert}=5")],
    );
    assert_ok(&wf_w, "d8 whatif weight");
    assert!(
        !json_of(&wf_w)
            .as_array()
            .cloned()
            .unwrap_or_default()
            .is_empty(),
        "weighted whatif must return ranks: {}",
        wf_w.stdout
    );

    let v8 = onto(d8, &["verify", "--inquiry", &d8_inq]);
    assert_ok(&v8, "d8 verify");
    let j8 = json_of(&v8);
    let voi = j8["uncertainty"]["top_voi_unknowns"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(
        !voi.is_empty(),
        "verify must surface top_voi_unknowns: {}",
        v8.stdout
    );
}

// ───────────────────────── Custom TOML lens ─────────────────────────

#[test]
fn custom_toml_lens_loaded_at_runtime() {
    let s = Scratch::new("custom-lens");
    let lenses = s.join("lenses");
    fs::create_dir_all(&lenses).expect("create lenses dir");
    fs::write(
        lenses.join("cooking.toml"),
        "name = \"cooking\"\n\
title = \"Cooking (Ramen Broth)\"\n\
description = \"Compare broth base, fat, and aroma.\"\n\
slots = [\"broth\", \"aroma\", \"question\", \"test\"]\n\
prompt_hint = \"Extract broth ingredients and cooking times.\"\n",
    )
    .expect("write cooking lens");

    let out = Command::new(BIN)
        .arg("--dir")
        .arg(s.dir())
        .arg("--lenses")
        .arg(&lenses)
        .arg("--json")
        .args(["ask", "Best ramen broth?", "--lens", "cooking"])
        .output()
        .expect("spawn onto");
    let code = out.status.code().unwrap_or(-1);
    assert_eq!(
        code,
        0,
        "custom TOML lens must load: stdout={} stderr={}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );

    let bad = Command::new(BIN)
        .arg("--dir")
        .arg(s.dir())
        .arg("--lenses")
        .arg(&lenses)
        .arg("--json")
        .args(["ask", "anything", "--lens", "nonexistent"])
        .output()
        .expect("spawn onto");
    assert_eq!(
        bad.status.code(),
        Some(2),
        "unknown lens must exit 2: stdout={} stderr={}",
        String::from_utf8_lossy(&bad.stdout),
        String::from_utf8_lossy(&bad.stderr)
    );
}

// ───────────────────────── Obsidian human edit preservation ─────────────────────────

#[test]
fn obsidian_human_edit_preservation_and_sync_idempotency() {
    let s = Scratch::new("obsidian");
    let dir = s.dir();
    assert_ok(
        &onto(dir, &["ask", "How do hydration and oven spring interact?"]),
        "ask",
    );
    assert_ok(
        &onto(dir, &["note", "Steam early, then vent for crust."]),
        "note",
    );
    assert_ok(&onto(dir, &["sync"]), "sync 1");

    let wiki = dir.join("wiki");
    let page = fs::read_dir(&wiki)
        .expect("read wiki")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .find(|p| p.extension().is_some_and(|e| e == "md"))
        .expect("initial sync must create a page");

    let original = fs::read_to_string(&page).expect("read page");
    let marker_human = "\nHUMAN_NOTE_ALPHA: keep this paragraph intact.\n";
    let edited = format!("{original}{marker_human}");
    fs::write(&page, &edited).expect("write human edit");

    assert_ok(&onto(dir, &["sync"]), "sync 2");
    let after2 = fs::read_to_string(&page).expect("read page after sync 2");
    assert!(
        after2.contains(marker_human.trim()),
        "human prose outside auto blocks must be preserved byte-for-byte"
    );

    // Sync must be idempotent (byte-identical) once human edits are settled.
    assert_ok(&onto(dir, &["sync"]), "sync 3");
    let after3 = fs::read_to_string(&page).expect("read page after sync 3");
    assert_eq!(
        after2, after3,
        "third sync must be byte-identical to second"
    );
}

// ───────────────────────── MCP dual protocol + anti self-certification ─────────────────────────

fn mcp_call(
    child: &mut std::process::Child,
    stdin: &mut impl std::io::Write,
    req: &serde_json::Value,
) -> serde_json::Value {
    let line = serde_json::to_string(req).expect("serialize request");
    writeln!(stdin, "{line}").expect("write mcp request");
    stdin.flush().expect("flush mcp stdin");

    let stdout = child.stdout.as_mut().expect("child stdout");
    use std::io::BufRead;
    let mut reader = std::io::BufReader::new(stdout);
    let mut buf = String::new();
    reader.read_line(&mut buf).expect("read mcp response");
    serde_json::from_str(&buf).unwrap_or_else(|e| panic!("invalid mcp JSON ({e}): {buf}"))
}

#[test]
fn mcp_dual_protocol_and_anti_self_certification() {
    let s = Scratch::new("mcp");
    let dir = s.dir();

    let fixtures = s.join("fixtures");
    fs::create_dir_all(&fixtures).expect("mkdir fixtures");

    let mut child = Command::new(BIN)
        .arg("--dir")
        .arg(dir)
        .arg("mcp")
        .arg("--allow-dir")
        .arg(&fixtures)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn mcp child");
    let mut stdin = child.stdin.take().expect("piped stdin");

    // 1. initialize
    let init = mcp_call(
        &mut child,
        &mut stdin,
        &serde_json::json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}),
    );
    assert!(
        init.get("result").is_some(),
        "initialize must return result: {init}"
    );

    // 2. server/discover → 2026-07-28
    let disc = mcp_call(
        &mut child,
        &mut stdin,
        &serde_json::json!({"jsonrpc":"2.0","id":2,"method":"server/discover","params":{}}),
    );
    assert!(
        disc.to_string().contains("2026-07-28"),
        "discover must advertise 2026-07-28: {disc}"
    );

    // 3. tools/list → all 7 tools
    let list = mcp_call(
        &mut child,
        &mut stdin,
        &serde_json::json!({"jsonrpc":"2.0","id":3,"method":"tools/list","params":{}}),
    );
    let tools = list
        .get("result")
        .and_then(|r| r.get("tools"))
        .and_then(|t| t.as_array())
        .cloned()
        .unwrap_or_default();
    let names: Vec<String> = tools
        .iter()
        .filter_map(|t| {
            t.get("name")
                .and_then(|n| n.as_str())
                .map(|x| x.to_string())
        })
        .collect();
    for required in [
        "onto_search",
        "onto_read",
        "onto_inbox",
        "onto_verify",
        "onto_add_source",
        "onto_add_text",
        "onto_propose",
    ] {
        assert!(
            names.iter().any(|n| n == required),
            "missing tool {required}: {names:?}"
        );
    }
    // Agents must NEVER have an MCP tool to self-approve queued proposals.
    assert!(
        !names.iter().any(|n| n == "onto_resolve"),
        "MCP must not expose self-approval"
    );

    // 4. onto_add_text → AgentText, can_be_evidence == false
    let add_text = mcp_call(
        &mut child,
        &mut stdin,
        &serde_json::json!({
            "jsonrpc":"2.0","id":4,"method":"tools/call",
            "params":{"name":"onto_add_text","arguments":{
                "title":"Agent Memo",
                "text":"Agent claims rates will fall next quarter."
            }}
        }),
    );
    let at_inner: serde_json::Value = serde_json::from_str(
        add_text["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_else(|| panic!("onto_add_text missing text content: {add_text}")),
    )
    .expect("parse onto_add_text content JSON");
    let agent_source = at_inner["source_id"]
        .as_str()
        .unwrap_or_else(|| panic!("onto_add_text must return source_id: {add_text}"))
        .to_string();
    assert_eq!(at_inner["can_be_evidence"], serde_json::json!(false));

    // 5. onto_propose citing AgentText source → isError true
    let propose_bad = mcp_call(
        &mut child,
        &mut stdin,
        &serde_json::json!({
            "jsonrpc":"2.0","id":5,"method":"tools/call",
            "params":{"name":"onto_propose","arguments":{
                "text":"Rates will fall next quarter.",
                "basis":"reported",
                "modality":"forecast",
                "source_id": agent_source,
                "quote":"Agent claims rates will fall next quarter."
            }}
        }),
    );
    let bad_err = propose_bad["result"]["isError"].as_bool().unwrap_or(false);
    assert!(
        bad_err,
        "AgentText self-certification must be rejected: {propose_bad}"
    );

    // 6a. Path outside --allow-dir MUST be refused (blocks traversal / arbitrary read)
    let outside = s.join("outside_secret.txt");
    fs::write(&outside, "secret data outside allow-dir").expect("write outside");
    let escape_res = mcp_call(
        &mut child,
        &mut stdin,
        &serde_json::json!({
            "jsonrpc":"2.0","id":60,"method":"tools/call",
            "params":{"name":"onto_add_source","arguments":{
                "uri": outside.to_str().expect("utf8 path")
            }}
        }),
    );
    assert!(
        escape_res["result"]["isError"].as_bool().unwrap_or(false),
        "path outside --allow-dir must be refused: {escape_res}"
    );

    // 6b. onto_add_source on a real local file inside operator-authorized fixtures dir
    let file = fixtures.join("evidence.txt");
    fs::write(
        &file,
        "The central bank raised the policy rate by 25 basis points.\nThe statement was published after the meeting.\n",
    )
    .expect("write evidence file");
    let add_src = mcp_call(
        &mut child,
        &mut stdin,
        &serde_json::json!({
            "jsonrpc":"2.0","id":6,"method":"tools/call",
            "params":{"name":"onto_add_source","arguments":{
                "uri": file.to_str().expect("utf8 path")
            }}
        }),
    );
    let src_inner: serde_json::Value = serde_json::from_str(
        add_src["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or_else(|| panic!("onto_add_source missing text content: {add_src}")),
    )
    .expect("parse onto_add_source JSON");
    let real_source = src_inner["source_id"]
        .as_str()
        .unwrap_or_else(|| panic!("onto_add_source must return source_id: {add_src}"))
        .to_string();

    // 7. onto_propose citing the real file → succeeds (queued)
    let propose_ok = mcp_call(
        &mut child,
        &mut stdin,
        &serde_json::json!({
            "jsonrpc":"2.0","id":7,"method":"tools/call",
            "params":{"name":"onto_propose","arguments":{
                "text":"The central bank raised the policy rate by 25 basis points.",
                "basis":"reported",
                "modality":"asserted",
                "source_id": real_source,
                "quote":"The central bank raised the policy rate by 25 basis points."
            }}
        }),
    );
    assert!(
        propose_ok.get("result").is_some(),
        "real-source propose must return result: {propose_ok}"
    );
    assert!(
        !propose_ok
            .get("result")
            .and_then(|r| r.get("isError"))
            .and_then(|e| e.as_bool())
            .unwrap_or(false),
        "real-source propose must succeed: {propose_ok}"
    );

    // 8. onto_inbox shows 1 pending proposal
    let inbox = mcp_call(
        &mut child,
        &mut stdin,
        &serde_json::json!({"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"onto_inbox","arguments":{}}}),
    );
    let inbox_text = inbox.to_string();
    assert!(
        inbox_text.contains("The central bank raised the policy rate")
            || inbox_text.contains("\"pending\"")
            || inbox_text.contains("\"queued\""),
        "inbox must surface the queued proposal: {inbox_text}"
    );

    // 9. onto_verify returns a valid 6-axis VerificationReport
    let verify = mcp_call(
        &mut child,
        &mut stdin,
        &serde_json::json!({"jsonrpc":"2.0","id":9,"method":"tools/call","params":{"name":"onto_verify","arguments":{}}}),
    );
    let vt = verify.to_string();
    for axis in [
        "provenance",
        "diversity",
        "temporal",
        "uncertainty",
        "contestation",
        "calibration",
    ] {
        assert!(vt.contains(axis), "verify output missing axis {axis}: {vt}");
    }

    drop(stdin);
    let status = child.wait().expect("wait mcp child");
    assert!(status.success(), "mcp child must exit 0, got {status:?}");
}

// ───────────────────────── Adversarial: cycle → Critical exit code 5 ─────────────────────────

#[test]
fn surpassing_spearhead_rlvr_anti_bias_and_critical_exit_code() {
    let s = Scratch::new("cycle");
    let dir = s.dir();

    let store = Store::open(dir).expect("open store");
    let (raw_sha, text_sha) = store
        .write_raw(
            b"Alpha implies beta. Beta implies alpha.",
            "Alpha implies beta. Beta implies alpha.",
        )
        .expect("write raw");
    let source = Source {
        id: SourceId("src-1".into()),
        origin: Origin::File,
        uri: "file://cycle.txt".into(),
        title: "Cycle fixture".into(),
        published: None,
        retrieved_at: Ts(1_700_000_000_000),
        raw_sha256: raw_sha,
        text_sha256: text_sha.clone(),
        extractor: "test".into(),
        supersedes: None,
    };
    let stmt_a = Statement {
        id: StatementId("st-a".into()),
        basis: Basis::Inference,
        modality: Modality::Asserted,
        text: "Alpha implies beta.".into(),
        speaker: None,
        qualifiers: BTreeMap::new(),
        valid_from: None,
        valid_to: None,
        evidence: vec![],
        support_sets: vec![vec![StatementId("st-b".into())]],
    };
    let stmt_b = Statement {
        id: StatementId("st-b".into()),
        basis: Basis::Inference,
        modality: Modality::Asserted,
        text: "Beta implies alpha.".into(),
        speaker: None,
        qualifiers: BTreeMap::new(),
        valid_from: None,
        valid_to: None,
        evidence: vec![],
        support_sets: vec![vec![StatementId("st-a".into())]],
    };

    let batch = Batch {
        v: LEDGER_VERSION,
        id: BatchId("batch-1".into()),
        at: Ts(1_700_000_000_001),
        actor: Actor::Human,
        events: vec![
            Event::Source(source),
            Event::Statement(stmt_a),
            Event::Statement(stmt_b),
        ],
    };
    store.append_batch(&batch).expect("append cycle batch");

    let run = onto(dir, &["verify"]);
    assert_eq!(
        run.code, 5,
        "circular support cycle must yield Critical exit code 5: stdout={} stderr={}",
        run.stdout, run.stderr
    );
    let report = json_of(&run);
    let issues = report
        .get("issues")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    assert!(
        issues
            .iter()
            .any(|i| i.to_string().contains("UNGROUNDED_CYCLE")),
        "issues must report UNGROUNDED_CYCLE: {}",
        run.stdout
    );
    assert!(critical_count(&report) > 0, "cycle must be Critical");
}

#[test]
fn opus56_blocker_regressions() {
    let s = Scratch::new("opus56-regressions");
    let dir = s.dir();

    // B1a: Same title twice must NOT overwrite each other's wiki pages.
    let a1 = onto(dir, &["ask", "Same Title?", "--title", "Same Title"]);
    let a2 = onto(dir, &["ask", "Same Title?", "--title", "Same Title"]);
    assert_ok(&a1, "ask 1");
    assert_ok(&a2, "ask 2");
    let p1 = json_of(&a1)["page"].as_str().expect("p1").to_string();
    let p2 = json_of(&a2)["page"].as_str().expect("p2").to_string();
    assert_ne!(p1, p2, "identical titles must produce distinct wiki files");
    let inq1 = json_of(&a1)["inquiry"].as_str().expect("inq1").to_string();

    // B1b: Unclosed code fence in My Notes -> `sync` MUST refuse to overwrite!
    let orig = fs::read_to_string(&p1).expect("read p1");
    let broken = format!("{orig}\n```rust\nlet precious_human_note = 42;\n");
    fs::write(&p1, &broken).expect("write broken fence");
    let sync_broken = onto_plain(dir, &["sync"]);
    assert_ne!(
        sync_broken.code, 0,
        "sync should warn/exit non-zero on broken page"
    );
    let after_sync = fs::read_to_string(&p1).expect("read p1 after sync");
    assert_eq!(
        after_sync, broken,
        "sync MUST NOT overwrite page with unclosed fence"
    );

    // Restore valid p1 and verify I4 (newly added matrix appears on existing page after sync!).
    fs::write(&p1, &orig).expect("restore p1");
    let opt_id = json_of(&onto(dir, &["item", &inq1, "option", "Plan A"]))["item"]
        .as_str()
        .expect("opt")
        .to_string();
    let crit_id = json_of(&onto(dir, &["item", &inq1, "criterion", "Cost"]))["item"]
        .as_str()
        .expect("crit")
        .to_string();

    // B2: nan/inf rejected with EXIT_USAGE (2) and ledger stays readable!
    assert_eq!(
        onto(dir, &["criterion", &inq1, &crit_id, "--weight", "nan"]).code,
        2
    );
    assert_ok(
        &onto(
            dir,
            &[
                "criterion",
                &inq1,
                &crit_id,
                "--weight",
                "1.0",
                "--dir",
                "lower",
            ],
        ),
        "valid crit",
    );
    assert_eq!(onto(dir, &["cell", &opt_id, &crit_id, "nan"]).code, 2);
    assert_eq!(onto(dir, &["cell", &opt_id, &crit_id, "inf"]).code, 2);
    assert_ok(
        &onto(dir, &["cell", &opt_id, &crit_id, "Unknown"]),
        "capitalized Unknown",
    );
    assert_ok(&onto(dir, &["sync"]), "sync adds matrix");
    let synced_p1 = fs::read_to_string(&p1).expect("read synced p1");
    assert!(
        synced_p1.contains("id=matrix sha="),
        "sync must append newly materialized matrix block"
    );

    // B4: Hypothesis note stays Unsupported (NOT Supported / NOT in known).
    let hyp = onto(
        dir,
        &[
            "note",
            "Cold fermentation slows yeast.",
            "--inquiry",
            &inq1,
            "--basis",
            "hypothesis",
        ],
    );
    assert_ok(&hyp, "hypothesis note");
    let hyp_id = json_of(&hyp)["statement"]
        .as_str()
        .expect("hyp id")
        .to_string();
    let show = json_of(&onto(dir, &["show", &inq1]));
    let hyp_standing = show["statements"]
        .as_array()
        .and_then(|arr| arr.iter().find(|x| x["id"] == hyp_id))
        .and_then(|x| x["standing"].as_str());
    assert_eq!(
        hyp_standing,
        Some("unsupported"),
        "hypothesis must NOT self-support"
    );

    // B5 & I1 & I9: invalid outcome rejected (2), missing verify inquiry returns 3,
    // check + retract + support all reachable from CLI, and model verdict credits model actor!
    assert_eq!(
        onto(dir, &["verdict", &hyp_id, "--outcome", "incorrect"]).code,
        2
    );
    assert_eq!(
        onto(dir, &["verify", "--inquiry", "nonexistent_inq"]).code,
        3
    );
    assert_ok(
        &onto(dir, &["check", &hyp_id, "--outcome", "entails"]),
        "cli check",
    );
    assert_ok(
        &onto(dir, &["retract", &hyp_id, "--reason", "superseded"]),
        "cli retract",
    );

    // B5 model actor credit check via Store: model statement judged wrong by Human -> model bucket!
    let store = Store::open(dir).expect("open store");
    let m_sid = StatementId("st_model_pred".into());
    store
        .append_batch(&Batch {
            v: LEDGER_VERSION,
            id: BatchId("b_model".into()),
            at: Ts(1_700_000_000_010),
            actor: Actor::Model {
                id: "ds-1214".into(),
            },
            events: vec![Event::Statement(Statement {
                id: m_sid.clone(),
                basis: Basis::Hypothesis,
                modality: Modality::Forecast,
                text: "Forecast X".into(),
                speaker: None,
                qualifiers: BTreeMap::new(),
                valid_from: None,
                valid_to: None,
                evidence: vec![],
                support_sets: vec![],
            })],
        })
        .expect("append model stmt");
    // B5 & support regression (Opus 5.6 Turn 2): adding a premise via `onto support`
    // MUST preserve the original Model author & recorded_at timestamp!
    let prem = onto(dir, &["note", "Reported premise fact.", "--inquiry", &inq1]);
    assert_ok(&prem, "premise note");
    let prem_id = json_of(&prem)["statement"]
        .as_str()
        .expect("prem id")
        .to_string();
    assert_ok(
        &onto(dir, &["support", "st_model_pred", "--premise", &prem_id]),
        "cli support on model stmt",
    );
    assert_ok(
        &onto(dir, &["verdict", "st_model_pred", "--outcome", "wrong"]),
        "human verdict on model stmt after support",
    );
    let v_rep = json_of(&onto(dir, &["verify"]));
    let model_bucket = v_rep["calibration"]["by_actor"]
        .as_array()
        .and_then(|arr| arr.iter().find(|b| b["key"] == "model:ds-1214"))
        .unwrap_or_else(|| panic!("model:ds-1214 calibration bucket missing: {v_rep}"));
    assert_eq!(model_bucket["misses"], 1);
    assert_eq!(model_bucket["accuracy"], 0.0);
    // Verify original recorded_at (1_700_000_000_010) was preserved too!
    let st_after = store.load_state().expect("reload state");
    assert_eq!(
        st_after.statement_actors.get(&m_sid),
        Some(&Actor::Model {
            id: "ds-1214".into()
        })
    );
    assert_eq!(
        st_after.statement_recorded_at.get(&m_sid),
        Some(&Ts(1_700_000_000_010))
    );
}

#[allow(dead_code)]
fn _assert_plain_runner_still_used(dir: &Path) {
    let _ = onto_plain(dir, &["verify"]);
}
