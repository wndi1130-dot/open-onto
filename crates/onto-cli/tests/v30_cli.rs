#![forbid(unsafe_code)]

use onto_core::{extract, model::*, store::Store, text};
use serde_json::{Value, json};
use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

const BIN: &str = env!("CARGO_BIN_EXE_onto");
const TEXT: &str = "In 2024, income was $30M. Sales were $100M in 2024. \
                    Income was 25% of sales in 2024. Rent was $4M.";
const REPLY: &str = "C|1|asserted|unknown|Income was $30M in 2024.\n\
    M|Corp|income|flow|2024|$30M|unknown|none|none|income was\n\
    C|2|asserted|unknown|Sales were $100M in 2024.\n\
    M|Corp|sales|flow|2024|$100M|unknown|none|none|Sales were\n\
    C|3|asserted|unknown|Income was 25% of sales in 2024.\n\
    M|Corp|income|intensive|2024|25%|unknown|sales|none|of sales";

struct Vault(PathBuf);
impl Vault {
    /// A vault holding `TEXT`, its three typed statements and one inquiry.
    fn new() -> Self {
        let v = Self::empty();
        let store = Store::open(&v.0).unwrap();
        let (raw_sha256, text_sha256) = store.write_raw(TEXT.as_bytes(), TEXT).unwrap();
        let source = Source {
            id: SourceId("src".into()),
            origin: Origin::File,
            uri: "file:///C:/private/report.txt".into(),
            title: "Report".into(),
            published: None,
            retrieved_at: Ts(1),
            raw_sha256,
            text_sha256,
            extractor: "test".into(),
            supersedes: None,
        };
        let q = InquiryId("q".into());
        let lens = Lens::load_from_dir(None, "finance").unwrap();
        let mut events = vec![
            Event::InquiryOpen(InquiryOpen {
                id: q.clone(),
                title: "Margin".into(),
                question: "What is the margin?".into(),
                lens: lens.name.clone(),
            }),
            Event::LensSnapshot {
                inquiry: q.clone(),
                lens,
            },
            Event::Source(source.clone()),
        ];
        let (facts, bad) = extract::parse_lines(REPLY, &text::sentences(TEXT), &source, TEXT, "st");
        assert!(bad.is_empty(), "{bad:?}");
        for e in facts {
            let id = match &e {
                Event::Statement(s) => Some(s.id.clone()),
                _ => None,
            };
            events.push(e);
            events.extend(id.map(|statement| Event::Attach {
                inquiry: q.clone(),
                statement,
                attached: true,
            }));
        }
        store
            .append_fast(&[Batch {
                v: LEDGER_VERSION,
                id: BatchId("b1".into()),
                at: Ts(1),
                actor: Actor::Human,
                events,
            }])
            .unwrap();
        v
    }

    fn empty() -> Self {
        let dir = std::env::temp_dir().join(format!("onto-v30-cli-{}", ulid::Ulid::new()));
        drop(Store::open(&dir).unwrap());
        Self(dir)
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut c = Command::new(BIN);
        c.arg("--dir").arg(&self.0).args(args);
        c
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    fn json(&self, args: &[&str]) -> Value {
        let out = self.command(args).arg("--json").output().unwrap();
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

    fn file(&self, name: &str, body: &str) -> String {
        let p = self.0.join(name);
        fs::write(&p, body).unwrap();
        p.to_str().unwrap().to_owned()
    }
}
impl Drop for Vault {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn stdout(o: &Output) -> String {
    String::from_utf8(o.stdout.clone()).unwrap()
}

#[test]
fn conserve_reports_all_accounts_and_reads_only() {
    let v = Vault::new();
    let before = v.ledger();
    let r = v.json(&["conserve", "--inquiry", "q"]);
    assert_eq!(
        r["text"]["balance"],
        json!({"total":4,"accounted":3,"residual":1})
    );
    assert_eq!(r["text"]["status"], "CHECKED");
    assert_eq!(r["text"]["untyped_anchors"][0]["raw"], "$4M");
    assert!(!r["text"]["decoys"].as_array().unwrap().is_empty());
    let unobservable = r["text"]["not_observable_fields"].as_array().unwrap();
    assert!(unobservable.contains(&json!("net_of")));
    assert_eq!(r["gauge"]["betti1_full"], 1);
    assert_eq!(r["gauge"]["betti1_abs_only"], 0);
    assert_eq!(r["gauge"]["conflicts"].as_array().unwrap().len(), 1);
    assert_eq!(
        r["holes"]["balance"],
        json!({"total":3,"accounted":3,"residual":0})
    );

    let human = v.run(&["conserve", "--timing"]);
    assert!(human.status.success());
    let shown = stdout(&human);
    for part in [
        "4 numbers = 3 recorded + 1 not",
        "! conflict:",
        "NOT OBSERVABLE",
    ] {
        assert!(shown.contains(part), "{part} missing in\n{shown}");
    }
    assert!(String::from_utf8_lossy(&human.stderr).contains("total_ms="));

    let empty = stdout(&Vault::empty().run(&["conserve"]));
    assert_eq!(empty.matches("NOT CHECKED:").count(), 3, "{empty}");
    assert_eq!(
        v.run(&["conserve", "--inquiry", "nope"]).status.code(),
        Some(2)
    );
    assert_eq!(v.ledger(), before);
}

#[test]
fn cli_conserve_brief_has_no_counts() {
    let v = Vault::new();
    let before = v.ledger();
    let out = v.run(&["conserve", "--brief"]);
    assert!(out.status.success());
    let shown = stdout(&out);
    assert_eq!(shown.lines().count(), 1, "{shown}");
    assert!(shown.starts_with("! conflict: "), "{shown}");
    for noise in [
        "silent",
        "held",
        "note:",
        "NOT OBSERVABLE",
        "omissions",
        "numbers =",
        "legs =",
        "? ",
    ] {
        assert!(!shown.contains(noise), "{noise:?} in\n{shown}");
    }

    let r = v.json(&["conserve", "--brief", "--inquiry", "q"]);
    let keys: Vec<&String> = r.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["conflicts", "findings", "status"]);
    assert_eq!(r["conflicts"].as_array().unwrap().len(), 1);
    assert_eq!(
        r["conflicts"],
        v.json(&["conserve", "--inquiry", "q"])["gauge"]["conflicts"]
    );

    // Silence is not a clean bill of health, and it holds no number either.
    let empty = stdout(&Vault::empty().run(&["conserve", "--brief"]));
    assert!(empty.contains("No conflicts or findings"), "{empty}");
    assert!(empty.contains("NOT CHECKED"), "{empty}");
    assert!(!empty.contains(|c: char| c.is_ascii_digit()), "{empty}");
    assert_eq!(v.ledger(), before);
}

#[test]
fn twins_leave_the_ledger_byte_identical_and_need_no_vault() {
    let v = Vault::new();
    let before = v.ledger();
    let folder = v.0.join("texts");
    fs::create_dir_all(folder.join("sub")).unwrap();
    fs::write(folder.join("a.txt"), TEXT).unwrap();
    fs::write(folder.join("sub/b.md"), "The site used 40 MW in 2024.").unwrap();
    let folder = folder.to_str().unwrap().to_owned();
    let manifest = v.json(&["twins", "generate", &folder, "--max", "8"]);
    assert_eq!(
        manifest,
        v.json(&["twins", "generate", &folder, "--max", "8"])
    );
    let windows: Vec<&str> = manifest["windows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|w| w["window_id"].as_str().unwrap())
        .collect();
    assert_eq!(
        windows,
        ["a.txt#1", "sub/b.md#1"],
        "labels carry no local path"
    );
    let path = v.file("manifest.json", &manifest.to_string());

    // One model that repeats itself whatever the text says.
    let row = |k: &str, id: &Value| json!({k: id, "model": "parrot", "reply": REPLY}).to_string();
    let originals = v.file("orig.jsonl", &row("window_id", &json!("a.txt#1")));
    let twins: Vec<String> = manifest["twins"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| row("twin_id", &t["twin_id"]))
        .collect();
    let replies = v.file("twins.jsonl", &twins.join("\n"));
    let r = v.json(&["twins", "eval", &path, &originals, &replies]);
    let scale = &r["sensitivity"]["parrot"]["scale_1000x"];
    assert!(scale["applicable"].as_u64().unwrap() > 0);
    assert_eq!(scale["sensitivity"], 0.0);
    assert_eq!(r["stability"]["parrot"]["mean_jaccard"], 1.0);
    assert!(!r["rubber_stamp_passages"].as_array().unwrap().is_empty());
    assert!(r["unpaired"].as_u64().unwrap() > 0, "b.md has no original");

    // Wrong inputs are refused, never scored.
    let edited = v.file("edited.json", &manifest.to_string().replace("$30B", "$30K"));
    assert_ne!(fs::read(&path).unwrap(), fs::read(&edited).unwrap());
    let unknown = v.file("unknown.jsonl", &row("twin_id", &json!("nope")));
    for args in [
        ["twins", "eval", &edited, &originals, &replies],
        ["twins", "eval", &path, &originals, &unknown],
        ["twins", "eval", &path, &replies, &originals],
    ] {
        assert_eq!(v.run(&args).status.code(), Some(2), "{args:?}");
    }
    assert_eq!(v.ledger(), before, "no twin event was ever written");

    let nowhere = v.0.join("no-such-vault");
    let out = Command::new(BIN)
        .arg("--dir")
        .arg(&nowhere)
        .args(["twins", "generate", &folder])
        .output()
        .unwrap();
    assert!(out.status.success() && !nowhere.exists());
}

#[test]
fn pack_and_discharge_close_the_loop() {
    let v = Vault::new();
    let before = v.ledger();
    let p = v.json(&["pack", "income sales", "--budget", "2000", "--inquiry", "q"]);
    assert_eq!(p["reserved_for_relevance"], 1000);
    assert!(p["tokens_used"].as_u64().unwrap() <= 2000);
    assert_eq!(p["bundles"]["chosen"].as_array().unwrap().len(), 1);
    assert_eq!(p["bundles"]["achieved_ratio"], 1.0);
    let pack = v.file("pack.json", &p.to_string());

    let full = v.file(
        "full.md",
        "Income of $30M on sales of $100M in 2024 gives 30%, yet the report states 25% of sales.",
    );
    let r = v.json(&["discharge", &full, "--pack", &pack]);
    assert_eq!(
        r["balance"],
        json!({"total":1,"accounted":1,"residual":0}),
        "{r}"
    );

    let thin = v.file("thin.md", "Income was $30M.");
    let out = v.run(&["discharge", &thin, "--pack", &pack, "--json"]);
    assert_eq!(out.status.code(), Some(5), "an open dispute fails the gate");
    let r: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(r["undischarged"].as_array().unwrap().len(), 1);
    let human = v.run(&["discharge", &thin, "--pack", &pack]);
    assert!(stdout(&human).contains("1 compiled = 0 discharged + 1 undischarged"));

    // Nothing on this topic: the packet has no dispute, and the gate says it tested nothing.
    let none = v.json(&["pack", "zebra"]);
    assert!(none["bundles"]["chosen"].as_array().unwrap().is_empty());
    assert_eq!(none["off_topic_bundles"], 1);
    let none = v.file("none.json", &none.to_string());
    let r = v.json(&["discharge", &thin, "--pack", &none]);
    assert_eq!(r["status"], "NOT CHECKED");

    assert!(stdout(&v.run(&["pack", "income"])).contains("## Cruxes the answer must address"));
    assert_eq!(
        v.run(&["discharge", &thin, "--pack", &thin]).status.code(),
        Some(2)
    );
    assert_eq!(v.ledger(), before);
}

fn mcp(v: &Vault, calls: &[Value]) -> Vec<Value> {
    let mut child = v
        .command(&["mcp", "--toolset", "g3"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    for c in calls {
        writeln!(input, "{c}").unwrap();
    }
    drop(input);
    stdout(&child.wait_with_output().unwrap())
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

#[test]
fn g3_offers_conservation_without_a_ninth_tool() {
    let v = Vault::new();
    let before = v.ledger();
    let sim = |args: Value| json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"onto_sim","arguments":args}});
    let r = mcp(
        &v,
        &[
            json!({"jsonrpc":"2.0","id":0,"method":"tools/list"}),
            sim(json!({"action":"conserve","inquiry":"q"})),
            sim(json!({"action":"gauge"})),
            sim(json!({"action":"holes","inquiry":"q"})),
            sim(json!({"action":"gauge","inquiry":"nope"})),
            sim(json!({"action":"tornado9"})),
        ],
    );
    let tools = r[0]["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 8);
    let body = |i: usize| -> Value {
        assert_eq!(r[i]["result"]["isError"], false, "{}", r[i]);
        serde_json::from_str(r[i]["result"]["content"][0]["text"].as_str().unwrap()).unwrap()
    };
    let whole = body(1);
    assert_eq!(whole["text"]["balance"]["total"], 4);
    assert_eq!(whole["gauge"], body(2));
    assert_eq!(whole["holes"], body(3));
    assert_eq!(whole, v.json(&["conserve", "--inquiry", "q"]));
    assert_eq!(r[4]["result"]["isError"], true);
    assert_eq!(r[5]["result"]["isError"], true);
    assert_eq!(v.ledger(), before);
}

fn payload(html: &str) -> Value {
    let open = "type=\"application/json\">";
    let from = html.find(open).unwrap() + open.len();
    let to = from + html[from..].find("</script>").unwrap();
    serde_json::from_str(&html[from..to]).unwrap()
}

fn export(v: &Vault, name: &str, extra: &[&str]) -> String {
    let path = v.0.join(name);
    let mut args = vec!["export", "--html", path.to_str().unwrap()];
    args.extend(extra);
    v.json(&args);
    fs::read_to_string(path).unwrap()
}

#[test]
fn html_shows_conservation_badges_and_public_export_stays_redacted() {
    let v = Vault::new();
    v.json(&[
        "note",
        "SECRET_NOTE_7731 income was $900B",
        "--inquiry",
        "q",
    ]);
    let private = payload(&export(&v, "private.html", &["--inquiry", "q"]));
    let html = export(&v, "public.html", &["--inquiry", "q", "--public"]);
    let public = payload(&html);
    let badge = |p: &Value, name: &str| -> (String, String) {
        let b = p["summary"]["badges"]
            .as_array()
            .unwrap()
            .iter()
            .find(|b| b["name"] == name)
            .unwrap()
            .clone();
        (
            b["status"].as_str().unwrap().into(),
            b["text"].as_str().unwrap().into(),
        )
    };
    assert_eq!(badge(&public, "gauge").0, "conflict");
    assert_eq!(badge(&public, "holes").0, "verified");
    let (status, counted) = badge(&public, "conservation");
    assert_eq!(status, "signal");
    assert!(
        counted.starts_with("4 numbers = 3 recorded + 1"),
        "{counted}"
    );
    let kinds = |p: &Value| -> usize {
        p["alerts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|a| a["kind"] == "GaugeConflict")
            .count()
    };
    assert_eq!((kinds(&private), kinds(&public)), (1, 1));

    // The private note adds a fifth number, and only to the private page.
    let own = badge(&private, "conservation").1;
    assert!(own.starts_with("5 numbers"), "{own}");
    for secret in ["SECRET_NOTE_7731", "$900B", "C:/private", "commitment"] {
        assert!(!html.contains(secret), "{secret} leaked");
    }

    let demo = std::env::temp_dir().join(format!("onto-v30-{}.html", ulid::Ulid::new()));
    v.json(&["demo", "--html", demo.to_str().unwrap()]);
    let page = fs::read_to_string(&demo).unwrap();
    fs::remove_file(demo).unwrap();
    assert_eq!(
        badge(&payload(&page), "conservation"),
        ("missing".into(), "NOT CHECKED".into()),
        "the demo has no source text to count"
    );
}

/// Answer every request on a loopback port with one extraction reply.
fn model_server(reply: &str, answers: usize) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://{}", listener.local_addr().unwrap());
    let body = json!({
        "choices": [{"message": {"content": reply}, "finish_reason": "stop"}],
        "usage": {"prompt_tokens": 10, "completion_tokens": 10}
    })
    .to_string();
    std::thread::spawn(move || {
        for stream in listener.incoming().take(answers) {
            let mut s = stream.unwrap();
            let (mut got, mut buf) = (Vec::new(), [0u8; 4096]);
            loop {
                let n = s.read(&mut buf).unwrap();
                got.extend_from_slice(&buf[..n]);
                let seen = String::from_utf8_lossy(&got).to_ascii_lowercase();
                let done = seen.split_once("\r\n\r\n").is_some_and(|(head, _)| {
                    let len: usize = head
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length:")?.trim().parse().ok())
                        .unwrap_or(0);
                    got.len() >= head.len() + 4 + len
                });
                if n == 0 || done {
                    break;
                }
            }
            write!(
                s,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        }
    });
    at
}

fn extract_with(v: &Vault, reply: &str, doc: &Path) -> Output {
    v.command(&["add", doc.to_str().unwrap(), "--extract", "--quiet"])
        .env("ONTO_LLM_API_KEY", "local-test")
        .env("ONTO_LLM_BASE_URL", model_server(reply, 1))
        .env("ONTO_LLM_MODEL", "vendor/GLM-5.4")
        .env("NO_PROXY", "127.0.0.1")
        .output()
        .unwrap()
}

#[test]
fn extraction_records_who_read_which_span() {
    let v = Vault::empty();
    let doc = v.0.join("report.txt");
    fs::write(&doc, TEXT).unwrap();
    // The last line claims a year that its sentence does not state.
    let reply = format!(
        "{REPLY}\nC|4|asserted|unknown|Rent was $4M.\n\
         M|Corp|rent|flow|2023|$4M|unknown|none|none|Rent was"
    );
    let out = extract_with(&v, &reply, &doc);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let ledger = String::from_utf8(v.ledger()).unwrap();
    let last: Value = serde_json::from_str(ledger.lines().last().unwrap()).unwrap();
    assert_eq!(last["v"], 4);
    assert_eq!(
        last["events"].as_array().unwrap().last().unwrap()["t"],
        "observations"
    );
    let s = Store::open(&v.0).unwrap().load_state().unwrap();
    assert_eq!((s.statements.len(), s.observations.len()), (4, 4));
    assert!(s.observations.values().all(|o| o.model_family == "glm"));
    assert!(
        s.measurements
            .values()
            .all(|m| m.lineage.as_deref() == Some("glm"))
    );
    let doubtful: Vec<&str> = s
        .measurements
        .values()
        .filter(|m| !m.period_grounded)
        .map(|m| m.metric.as_str())
        .collect();
    assert_eq!(doubtful, ["rent"]);
    let r = v.json(&["conserve"]);
    assert_eq!(r["text"]["balance"]["residual"], 0);
    assert_eq!(r["text"]["ungrounded_periods"], 1);
}

#[test]
fn version_is_three() {
    let out = Command::new(BIN).arg("--version").output().unwrap();
    assert_eq!(stdout(&out).trim(), "onto 4.1.0");
}

#[test]
fn agent_text_excluded_from_unscoped_pack_evidence() {
    // H2: agent-authored text must never surface in `onto pack` "Evidence for:" passages.
    let v = Vault::new();
    let store = Store::open(&v.0).unwrap();
    let agent_doc = "ZebraWidget revenue was $900B in 2025 according to an unverified draft.";
    let (raw_sha256, text_sha256) = store.write_raw(agent_doc.as_bytes(), agent_doc).unwrap();
    store
        .append_fast(&[Batch {
            v: LEDGER_VERSION,
            id: BatchId("b_agent".into()),
            at: Ts(2),
            actor: Actor::Model { id: "agent".into() },
            events: vec![Event::Source(Source {
                id: SourceId("src_agent".into()),
                origin: Origin::AgentText,
                uri: "agent://draft".into(),
                title: "Agent Draft".into(),
                published: None,
                retrieved_at: Ts(2),
                raw_sha256,
                text_sha256,
                extractor: "agent".into(),
                supersedes: None,
            })],
        }])
        .unwrap();
    drop(store);

    let p = v.json(&["pack", "ZebraWidget revenue"]);
    let passages = p["relevant"].as_array().unwrap();
    assert!(
        passages.is_empty(),
        "AgentText sentence leaked into pack relevant passages: {passages:?}"
    );
    let human = stdout(&v.run(&["pack", "ZebraWidget revenue"]));
    assert!(
        !human.contains("unverified draft"),
        "leaked in human pack: {human}"
    );
    assert!(!human.contains("$900B"), "leaked in human pack: {human}");
}
