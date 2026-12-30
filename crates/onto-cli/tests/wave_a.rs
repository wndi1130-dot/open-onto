//! The inspection path must work with only a ledger and must not create a lock or snapshot.
#![forbid(unsafe_code)]

use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};

#[test]
fn mcp_discovery_does_not_initialize_a_vault() {
    let dir = std::env::temp_dir().join(format!("onto-wave-mcp-{}", ulid::Ulid::new()));
    let mut child = Command::new(env!("CARGO_BIN_EXE_onto"))
        .arg("--dir")
        .arg(&dir)
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\"}\n{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\"}\n"
    ).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let replies = String::from_utf8(output.stdout).unwrap();
    assert_eq!(replies.lines().count(), 2);
    for line in replies.lines() {
        let reply: serde_json::Value = serde_json::from_str(line).unwrap();
        assert!(reply.get("result").is_some());
    }
    assert!(!dir.exists());
}

#[test]
fn conserve_timing_is_exclusive_and_readers_leave_no_files() {
    let dir = std::env::temp_dir().join(format!("onto-wave-a-{}", ulid::Ulid::new()));
    let ledger = dir.join("ledger");
    fs::create_dir_all(&ledger).unwrap();
    fs::write(ledger.join("events.jsonl"), b"").unwrap();
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_onto"))
            .arg("--dir")
            .arg(&dir)
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{args:?} {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            !ledger.join(".lock").exists() && !dir.join(".onto").exists(),
            "{args:?}"
        );
        out
    };
    let plain = run(&["conserve", "--json"]);
    let profiled = run(&["conserve", "--json", "--timing"]);
    assert_eq!(profiled.stdout, plain.stdout);
    let spans = String::from_utf8(profiled.stderr).unwrap();
    let times: Vec<_> = spans
        .lines()
        .map(|line| {
            let (phase, value) = line.split_once('=').unwrap();
            (phase, value.parse::<f64>().unwrap())
        })
        .collect();
    assert_eq!(
        times.iter().map(|t| t.0).collect::<Vec<_>>(),
        [
            "open_ms",
            "source_ms",
            "census_grade_ms",
            "quotient_ms",
            "gauge_ms",
            "balance_ms",
            "horizon_ms",
            "near_ms",
            "format_ms",
            "total_ms"
        ]
    );
    assert!(times.iter().all(|t| t.1.is_finite() && t.1 >= 0.));
    let sum: f64 = times[..9].iter().map(|t| t.1).sum();
    assert!(sum <= times[9].1 + 0.005, "{spans}");
    for command in [
        "inbox",
        "verify",
        "vantage",
        "episodes",
        "calibration",
        "horizon",
    ] {
        run(&[command, "--json"]);
    }
    fs::remove_dir_all(dir).unwrap();
}
