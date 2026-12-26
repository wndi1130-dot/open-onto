# `open-onto` (`onto`)

> **Deterministic Rust evidence ledger, higher-dimensional epistemic audit engine, ownership-safe Obsidian wiki, and offline single-file HTML workbench for cross-document analysis.**  
> Rust 2024 · `#![forbid(unsafe_code)]` · 14 frozen crates · single `14.70 MiB` static binary · zero external services · Apache-2.0.

`open-onto` turns scattered filings, research papers, local notes, and competing claims into an **append-only evidence ledger (`ledger/events.jsonl`)**, a **rebuildable CJK/English FTS5 + hypergraph index**, **human-owned Obsidian Markdown pages**, and a **standalone offline HTML workbench** — without hardcoding any single domain's ontology into the core engine.

---

## What `open-onto` Actually Catches (Deterministically, Before You Decide)

Unlike pure prompt templates that summarize smoothly while letting subtle numeric or structural contradictions slip past, `open-onto` runs deterministic Rust audits over normalized measurements, signed causal hypergraphs, and decision intervals:

| Failure Mode | Deterministic Engine Check | Concrete Verified Catch |
|---|---|---|
| **1,000× Unit & Scale Conflicts** | Quote-bounded `M\|` normalization (`units.rs`, `horizon.rs`), including Korean compound units (`1억 5,000만원`, `3조 2,000억`) | Flags `$815B` vs. `$815M` across sources; rejects partial-literal spoofing (`5%` inside `15%`) and glued unit mismatches (`500ms` vs. `KRW`) |
| **Accounting Double-Deduction & Draft Drift** | `onto audit-draft` (`view.rs`) checks `net_of` qualifiers, subject-bound numbers, unmarked estimates, and `%`-aware inline arithmetic | Flags drafts that subtract D&A twice from a metric already reported net of D&A, or attribute a number to the wrong entity |
| **Causal Cycles & Regime Contradictions** | Cellular sheaf / holonomy tension detector (`sheaf.rs`), multi-scale stock-flow checks (`scale.rs`), and signed hypergraph dynamics (`hyper.rs`, `dynamics.rs`) | Surfaces conflicting signed causal loops (e.g., policy-rate vs. credit regimes) and biomarker-vs.-clinical-endpoint leaps (e.g., `APOE4` homozygote risk inversion) |
| **Premature Decision Convergence** | Interval What-If scoring (`score.rs`, `manifold.rs`) preserving `Unknown` cells as `[0, 1]` intervals with `< 1e-9` Rust/JS parity | Surfaces exact rank-flip thresholds (tornado sensitivity) and blocks declaring a winner while rival intervals overlap |

---

## 30-Second Quick Start (Zero API Key Required)

```bash
# Build single static binary (Rust 2024, no unsafe, bundled SQLite FTS5)
cargo build --release
# Binary: target/release/onto (or target/release/onto.exe on Windows)

# 1. Launch the built-in zero-key teaching workbench (26.8 ms, 49.9 KB standalone HTML)
#    Demonstrates 1 double-deduction, 1 numeric conflict, 2 sheaf tensions, and 4 tornado flips
onto demo --open

# 2. Audit any local folder of .txt/.md files offline (zero API key, ~35–80 ms)
onto audit ./your-documents --html report.html
```

### Full Persistent Vault, Obsidian Wiki & MCP Workflow

```bash
# Initialize a personal vault (gitignored by default)
onto --dir .onto-data init

# Open an inquiry under any of 11 domain-agnostic TOML lenses (or add your own .toml)
onto --dir .onto-data ask "Which grid-storage expansion thesis survives real financing constraints?" --lens finance

# Ingest local files, web pages (SSRF-hardened), or human notes
onto --dir .onto-data add ./notes/filing_10k.txt
onto --dir .onto-data note "FY25 operating income already reflects $18.2B D&A." --inquiry <INQ_ID>

# Explore with Personalized PageRank (--ppr) or hypergraph PPR (--ho), then audit a draft
onto --dir .onto-data search "capex depreciation" --ppr --timing
onto --dir .onto-data view "capex depreciation" --profile cuboid
onto --dir .onto-data audit-draft ./draft.md --inquiry <INQ_ID>

# Export a standalone offline HTML workbench (--public strips all private HumanNote/AgentText)
onto --dir .onto-data export --html workbench.html --public

# Compile ownership-safe Obsidian Markdown pages (never overwrites human prose outside auto blocks)
onto --dir .onto-data sync

# Run the dual-protocol stdio MCP server for Claude Code, Codex, or Antigravity (g3 = strictly 8 tools)
onto --dir .onto-data mcp --toolset g3
```

Optional BYOK extraction: set `DEEPSEEK_API_KEY` (automatically sends `"thinking": {"type": "disabled"}` with atomic pre-call USD budget reservation) or `OPENAI_API_KEY` when ingesting large unstructured corpora into structured `M|` / `H|` / `F|` ledger events.

---

## Verified Clean-Room Benchmarks (`v2.0.0`)

### 1. Multi-Domain & 56-Document Cross-Domain Blind Evaluation
Evaluated across **7 domains** (`econ1`, `econ2`, `econ3`, `geo1`, `eng1`, `bio1`, `strat1`; **56 real primary-source documents**, ~310 KB corpus) under SHA-256-locked anonymization by **two independent frontier judges (Opus 5.6 & Fable 5.2)** with **0 / 414** inter-rater axis disagreements `>= 2`. Full tables and validity disclosures are in [`docs/benchmarks/v20_multidomain_benchmark_report.md`](docs/benchmarks/v20_multidomain_benchmark_report.md).

| Benchmark Suite | Comparison | Win–Tie–Loss | Score Delta (/24) | Trap Recall Delta | Key Notes |
|---|---|---:|---:|---:|---|
| **Mode A (7 Single Domains, 28 traps)** | `O_v20` (Small) vs `Z` (Small, 1-pass) | **6–0–1** | **`+1.64`** (`20.86` vs `19.21`) | **`+5.4 pp`** (`91.1%` vs `85.7%`) | Highest Small trap recall; fewer fatal flags (`15` vs `24`) |
| **Mode A (7 Single Domains, 28 traps)** | `O_v20` (Frontier) vs `Z` (Frontier, 1-pass) | **5–1–1** | **`+0.86`** (`18.57` vs `17.71`) | **`+12.5 pp`** (`91.1%` vs `78.6%`) | **`0` fatal errors across all 7 domains**; `#1` `quant_rigor` (`3.64/4`) |
| **Mode A (`econ1` + `strat1`)** | `O_v20` (Small) vs `Spearhead v2.1` | **2–0–0** | **`+4.25`** (`21.25` vs `17.00`) | **`+25.0 pp`** (`+50pp` on `econ1`) | Avoids startup-ontology bias on financial filings |
| **Mode A (`strat1`)** | `O_v20` (Frontier) vs `Spearhead v2.1` | 0–0–1 | `-2.00` (`20.00` vs `22.00`) | `0.0 pp` (both `100%`) | Specialized venture verifier edges Frontier prose on home turf |
| **Mode B R2 (56-Doc Cross-Domain, 28 traps)** | `O_v20r2_56` (Small, 43% ctx) vs `Z56` (100% ctx) | **3–0–0** | **`+1.67`** (`22.50` vs `20.83`) | **`+8.3 pp`** (`89.2%` vs `80.8%`) | **`+3.50 pts` lift** after Opus 5.6 review fixes; `100%` traps on `X3` |
| **Mode B R2 (56-Doc Cross-Domain, 28 traps)** | `O_v20r2_56` (Small, 43% ctx) vs `ZRAG` (BM25) | **2–0–1** | **`+0.50`** (`22.50` vs `22.00`) | **`+10.0 pp`** (`89.2%` vs `79.2%`) | Beats pure BM25 RAG on both tiers (`2–1–0` Frontier) |
| **Mode B R2 (56-Doc Cross-Domain, 28 traps)** | `O_v20r2_56` (Small, 43% ctx) vs `Zplus56` (2×100% ctx) | 0–0–3 | `-1.00` (`22.50` vs `23.50`) | **`+6.7 pp`** (`89.2%` vs `82.5%`) | Higher Small trap recall using **57% less input context** |

### 2. Release Engine Performance, Retrieval & Security (`onto 2.0.0`)
Measured directly on the compiled Windows x86_64 release binary (`opt-level = 3`, LTO, strip). Full details in [`docs/benchmarks/v20_engine_benchmark_report.md`](docs/benchmarks/v20_engine_benchmark_report.md) and [`docs/reviews/v20_opus56_code_review.md`](docs/reviews/v20_opus56_code_review.md).

| Verification Gate / Metric | Verified Result (`onto 2.0.0`) |
|---|---|
| `cargo fmt --check` & `cargo clippy --all-targets -- -D warnings` | **PASS** (0 diffs, 0 warnings) |
| `cargo test --workspace` | **281 passed / 0 failed / 0 ignored** |
| Release binary size / `unsafe` blocks / new external crates | **`14.70 MiB`** / **`0` unsafe** / **`0` new crates** (14 frozen) |
| Warm p50 latency at `N = 5,000` statements | `search` **`26.6 ms`** · `--ppr` **`43.5 ms`** · `note` write **`37.3 ms`** · `view cuboid` **`127.3 ms`** · `audit` **`166.1 ms`** |
| Multi-hop retrieval (`Bench 3`, 20 queries) | `--ppr` **`0.8917` Recall@5 (`15/20` All-Gold)** vs. BM25 `0.7000` (`7/20`); `--ho` **`0.8333` MRR@5** (`0` rank-1 flips) |
| Concurrency & crash recovery | 8-way concurrent writes: `251.6 ms`, **0 failures, 8/8 intact**; torn-tail JSONL safely salvaged by `onto doctor` |
| Security & HTML workbench hygiene | XSS escaped (`\u003c`), LF-normalized SHA-256 CSP, 0 external URLs, `--public` full pre-redaction (`H1` fixed), **`boteye check` 7/7 PASS** |

---

## Architecture & Composable Modules

### Workspace Crates

| Crate | Responsibility | Guarantees |
|---|---|---|
| `onto-core` | Append-only JSONL ledger (`model.rs`, `store.rs`), CJK/English FTS5 & bipartite/hypergraph PPR (`text.rs`, `index.rs`, `search.rs`, `hyper.rs`), quote-bounded `M\|`/`H\|`/`F\|` extraction (`extract.rs`, `units.rs`), cellular sheaf holonomy (`sheaf.rs`), multi-scale stock-flow & signed dynamics (`scale.rs`, `dynamics.rs`, `causal.rs`), horizon & decision-manifold interval What-If (`horizon.rs`, `score.rs`, `manifold.rs`), post-draft verifier (`view.rs`), 6-axis epistemic verifier & calibration (`verify.rs`, `calib.rs`), and ownership-safe Obsidian compiler (`wiki.rs`) | 100% sync, `#![forbid(unsafe_code)]`, bundled SQLite FTS5 |
| `onto-ingest` | SSRF-hardened sync HTTP fetcher (`ureq`, blocking IPv4/IPv6 loopback, RFC1918, CGNAT, link-local, ULA, NAT64), `robots.txt` compliance, `dom_smoothie` HTML→Markdown extractor, zero-key Wikipedia search | 100% sync, `#![forbid(unsafe_code)]` |
| `onto-llm` | OpenAI-compatible BYOK client with atomic pre-call USD budget reservation, response-size cap, cost-multiplier guards (`n`/`best_of`), configurable `extra_body`, and deterministic `MockLlm` | 100% sync, `#![forbid(unsafe_code)]` |
| `onto-cli` | `clap` CLI (`demo`, `audit`, `audit-draft`, `export`, `view`, `crux`, `drill`, `branches`, `compare`, `sim`, `whatif`, `verify`, `sync`, `doctor`, `mcp`), standalone offline HTML workbench (`export_html.rs`, embedded LF-normalized JS/CSS with SHA-256 CSP), dual-protocol stdio MCP server (`core`, `v1`, `g3`), and end-to-end adversarial test suite | 100% sync, `#![forbid(unsafe_code)]` |

### 11 Domain-Agnostic Composable Lenses
All domain framing lives in plain TOML files under [`lenses/`](lenses/) — zero domain logic is compiled into Rust:
`explore.toml`, `mechanism.toml`, `opportunity.toml`, `learn.toml`, `decide.toml`, `market.toml`, `strategy.toml`, `finance.toml`, `geopolitics.toml`, `engineering.toml`, and `biology.toml`. Drop a custom `<domain>.toml` into `--lenses` without recompiling.

### Ownership-Safe Living Obsidian Wiki (`onto sync`)
`onto` only writes inside explicit `<!-- onto:auto:begin id=... sha=... -->` ... `<!-- onto:auto:end -->` fences. Everything outside those fences belongs to the human author, is backed up as `Event::HumanText`, and if you edit inside a generated block, your edits are preserved above the regenerated block rather than overwritten.

---

## When NOT to Use `open-onto` & Known Limitations

We prefer honest boundaries over hype:

- **Small, one-off single-prompt questions:** If all your documents already fit comfortably inside one LLM prompt and you do not need persistent cross-session ledgers, deterministic numeric/conflict audits, Obsidian sync, or shareable HTML workbenches, a 2-pass full-context self-review (`Z+`) is simpler and matched or edged `open-onto` on prose rubric scores (`+0.14` to `+1.0 pt`) in our clean-room tests.
- **Dense synthetic `N = 5,000` cyclic graphs:** On real 8–56 document vaults, `export --html` runs in `26–90 ms`. On a synthetic `N = 5,000` dense-cycle stress vault (5,000 cyclic edges across 150 nodes), 4-hop sign propagation in `crux` takes `~3.76 s` (~92% of `export --html` time).
- **Non-SI / domain-exotic units:** `units.rs` covers standard SI, financial/currency (`USD`, `KRW`, `EUR`, `JPY`, `CNY`, `B/M/K/mln/bln`, Korean `조/억/만`), rates, percentages, and time units with strict token boundaries; domain-specific non-standard compound notations may require explicit unit normalization in formulas.
- **Blind-benchmark validity disclosure:** In the primary 69-document blind suite, one judge (`Opus 5.6`) had `55.1%` system-guess accuracy (`blind_broken: false`), while the second (`Fable 5.2`) guessed `81.2%` by noticing near-duplicate `Z`/`Z+` edit pairs. Inter-rater agreement remained strict (`0 / 414` axis differences `>= 2`), and the full disclosure is documented in [`docs/benchmarks/v20_multidomain_benchmark_report.md`](docs/benchmarks/v20_multidomain_benchmark_report.md).

---

## Documentation Index

- [`docs/benchmarks/v20_multidomain_benchmark_report.md`](docs/benchmarks/v20_multidomain_benchmark_report.md) — 7-domain & 56-doc cross-domain blind benchmark + recursive improvement R2
- [`docs/benchmarks/v20_engine_benchmark_report.md`](docs/benchmarks/v20_engine_benchmark_report.md) — Release engine scale (`N=100..5,000`), Bench 3 retrieval, concurrency, security & zero-key audits
- [`docs/reviews/v20_opus56_code_review.md`](docs/reviews/v20_opus56_code_review.md) — Independent read-only adversarial code review (`H1–H6` findings & verified fixes)
- [`docs/design/V20_CONVERGED_MASTER_SPEC.md`](docs/design/V20_CONVERGED_MASTER_SPEC.md) — Converged v2.0 architecture specification
- [`docs/research/`](docs/research/) — Literature synthesis (hypergraphs, cellular sheaves, multi-scale SFC, intelligence ACH, sensemaking, management science)

---

## License

Licensed under the [Apache License, Version 2.0](LICENSE). Personal vaults (`.onto-data/`, `raw/`, `ledger/`, `wiki/`, `onto.toml`) are excluded via `.gitignore`.
