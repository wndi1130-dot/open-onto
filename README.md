# `open-onto` (`onto`)

> **Deterministic Rust evidence ledger, Active Evidence Conservation engine, ownership-safe Obsidian wiki, and offline single-file HTML workbench for cross-document analysis.**  
> `v3.0.0` · Rust 2024 · `#![forbid(unsafe_code)]` · 14 frozen crates (0 new dependencies) · single `15.83 MiB` static binary · zero external services · Apache-2.0.

`open-onto` turns scattered filings, research papers, technical specs, and competing claims into an **append-only evidence ledger (`ledger/events.jsonl`, Ledger `v4`)**, a **deterministic Active Evidence Conservation audit (`onto conserve`, `onto twins`, `onto pack`, `onto discharge`)**, a **rebuildable CJK/English FTS5 + hypergraph index**, **human-owned Obsidian Markdown pages**, and a **standalone offline HTML workbench** — without hardcoding any single domain's ontology into the core engine.

---

## What `open-onto v3.0.0` Checks Deterministically (Before You Decide)

Unlike prompt-only pipelines that summarize fluently while letting scale errors, ungrounded dates, silent omissions, or rubber-stamping models slip past, `open-onto` enforces double-entry accounting over text, ratios, causal graphs, and output drafts:

| Engine Layer | Deterministic Rust Check | Verified Empirical Behavior |
|---|---|---|
| **Text & Period Conservation (`onto conserve`)** | Double-entry numeric census (`Total = Recorded + Residual`), clause-local `cue` target-decoy calibration (`O3`), zero-hardcoding residue rules (`O4`), and `period_grounded` verifier | On a live 56-doc 3-lineage vault (`324.7 ms`): accounts for all `2,306` anchors (`1,276 + 1,030`), catches **`1,167` ungrounded periods**, learns `383` cue rules (`α_doc = 1.19%`), and refuses `NOT OBSERVABLE` fields (`net_of`) instead of guessing |
| **Gauge Ratio & Stock-Flow Conservation (`conservation.rs`, `scale.rs`)** | Multiplicative log-ratio Bellman-Ford cycle checker (`T2` $\beta_1$), stock-flow bridge & chain tightening (`tarski_tighten`), subgroup `ConvexHull` / `Complement` necessity (`T7`), and SHA-256 pre-committed `N1` holes | Explicit 9-field `M\|` (`per` + `net_of` + `cue`) lifts real denominator fill `4.6% -> 80.5%` (`17.5×`) and ratio `β₁` from `251 -> 506` (`+255`); catches `7` real cross-doc conflicts and `6` cycle-closing holes on 56 docs |
| **Active Counterfactual Probing (`onto twins`)** | Planted-Mutation Twins (`scale_1000x`, `sign_flip`, `unit_family`, `period_shift`) + identical Placebos in a ledger-isolated module (3 compile-fail doctests) | Discovered the **Stability–Sensitivity Paradox (`Spearman ρ = -1.00`)**: `Qwen 3.8` had the highest repeat Jaccard (`0.654`) yet lowest mutation sensitivity (`67.5%`), while `DeepSeek 1214` had `82.5%` sensitivity (`100%` on `1000×` scale) and lowest repeat Jaccard (`0.414`); exposed universal `period_shift` rubber-stamping (`63.6–64.3%`) |
| **Output Conservation (`onto pack` + `onto discharge`)** | Submodular `WitnessBundle` packing (reserving `>= 50%` budget for relevance; excludes `AgentText`) + `Compiled = Discharged + Undischarged` gate (exit `5` on open disputes) | Caught `4/4` dropped CoWoS-L yield chain values in a live unseen `therm1` draft before revision while emitting `0` false alarms on all trap-free `CTRL` tasks |
| **Fast Causal Cycles & Interval Decisions (`crux.rs`, `sim.rs`, `score.rs`)** | 2-bit sign-reachability DP (`parity-verified on 400 random graphs`), cellular sheaf holonomy, and `[0, 1]` interval What-If with `< 1e-9` Rust/JS parity | **`40.2×` faster `crux`** (`3,755.6 -> 93.5 ms` at `N = 5,000`) and **`14.1×` faster `export --html`** (`4,066.4 -> 287.4 ms`) |

---

## 30-Second Quick Start (Zero API Key Required)

```bash
# Build single static binary (Rust 2024, no unsafe, bundled SQLite FTS5)
cargo build --release --locked
# Binary: target/release/onto (or target/release/onto.exe on Windows)

# 1. Launch the built-in zero-key teaching workbench (50.8 KB standalone HTML, boteye 7/7 PASS)
#    Demonstrates 1 double-deduction, 1 numeric conflict, 2 sheaf tensions, and 4 tornado flips
onto demo --open

# 2. Audit any local folder of .txt/.md files offline (zero API key, ~35–80 ms)
onto audit ./your-documents --html report.html
```

### Full Persistent Vault, Active Evidence Conservation, Obsidian Wiki & MCP Workflow

```bash
# Initialize a personal vault (gitignored by default)
onto --dir .onto-data init

# Open an inquiry under any of 11 domain-agnostic TOML lenses (or add your own .toml)
onto --dir .onto-data ask "Which grid-storage expansion thesis survives real financing constraints?" --lens finance

# Ingest local files, web pages (SSRF-hardened), or human notes (Ledger v4 records ObservationBlock provenance)
onto --dir .onto-data add ./notes/filing_10k.txt --inquiry <INQ_ID>
onto --dir .onto-data note "FY25 operating income already reflects $18.2B D&A." --inquiry <INQ_ID>

# Run Active Evidence Conservation (text census, gauge β1 cycles, necessary holes, NOT OBSERVABLE refusals)
onto --dir .onto-data conserve --inquiry <INQ_ID> --json

# Compile a budget-bounded evidence + dispute-bundle packet, then enforce Output Conservation on a draft
onto --dir .onto-data pack "capex depreciation margin" --budget 4000 --inquiry <INQ_ID> --json > pack.json
onto --dir .onto-data discharge ./draft.md --pack pack.json --json
onto --dir .onto-data audit-draft ./draft.md --inquiry <INQ_ID>

# Probe any extraction model's true text reading vs. rubber-stamping (vault-free, ledger-isolated)
onto twins generate ./passages.jsonl --out manifest.json
onto twins score --manifest manifest.json --replies replies.jsonl --json

# Explore with Personalized PageRank (--ppr) or hypergraph PPR (--ho), export offline HTML, sync Obsidian
onto --dir .onto-data search "capex depreciation" --ppr --timing
onto --dir .onto-data view "capex depreciation" --profile cuboid
onto --dir .onto-data export --html workbench.html --public
onto --dir .onto-data sync

# Run the dual-protocol stdio MCP server for Claude Code, Codex, or Antigravity (g3 = strictly 8 tools)
onto --dir .onto-data mcp --toolset g3
```

Optional BYOK extraction: set `ONTO_LLM_API_KEY` / `DEEPSEEK_API_KEY` (automatically disables thinking with atomic pre-call USD budget reservation) or `OPENAI_API_KEY` to extract 9-field `M|` / `H|` / `F|` records with `Event::Observations` lineage provenance.

---

## Verified Release Engine & Empirical Benchmarks (`v3.0.0`)

### 1. Release Engine Performance, Correctness & Security (`onto 3.0.0`)
Measured directly on the compiled Windows x86_64 release binary (`opt-level = 3`, LTO, strip) after independent adversarial review by `Fable 5.2` ([`docs/reviews/v30_fable52_code_review.md`](docs/reviews/v30_fable52_code_review.md)).

| Verification Gate / Metric | `onto 2.0.0` | `onto 3.0.0` | Change |
|---|---:|---:|---|
| `cargo fmt --check` & `cargo clippy --all-targets -- -D warnings` | PASS (0) | **PASS (0)** | Clean |
| `cargo test --workspace --locked` | `281` passed | **`342` passed + `3` compile-fail doctests** | `+64` tests (`0` failed) |
| Release binary / `unsafe` / new crates | `14.70 MiB` / `0` / `0` | **`15.83 MiB` / `0` / `0`** (14 frozen) | `+1.13 MiB` |
| `N = 5,000` `crux` warm p50 (dense cyclic graph) | `3,755.6 ms` | **`93.5 ms`** | **`40.2× faster`** |
| `N = 5,000` `export --html` warm p50 (`2.85 MB`) | `4,066.4 ms` | **`287.4 ms`** | **`14.1× faster`** |
| `N = 5,000` `view cuboid` / `search` / `search --ppr` | `127.3` / `26.6` / `43.5 ms` | **`79.1` / `19.0` / `30.8 ms`** | **`1.4–1.6× faster`** |
| 8-way concurrent `note` writes | `251.6 ms` (8/8) | **`173.2 ms` (8/8, 0 fail)** | **`1.45× faster`** |
| Live 56-doc 3-lineage `onto conserve` | — | **`324.7 ms`** (`1,167` ungrounded periods, `7` gauge conflicts) | New in `v3.0` |
| Security & HTML workbench (`boteye check`) | 7/7 PASS | **7/7 PASS** (`script_ratio 73.1%`, SHA-256 CSP, `--public` redaction) | Verified |

### 2. Clean-Room & Out-of-Sample Benchmarks (Wins AND Honest Losses)

We publish both our 56-document development corpus results (`v2.0` + `v3.0` pre-build gates) and our brand-new **pre-registered, zero-leak Out-of-Sample `OOS-v3.0` benchmark** (`sov1`, `anti1`, `therm1`; `60` briefs graded blindly by `Opus 5.6` + `Fable 5.2` with **`20.0%` combined blind-leak guess rate = exact random chance** and **`r = 0.9702`** inter-judge correlation). Full tables and root-cause forensics are in [`docs/benchmarks/v30_active_evidence_conservation_report.md`](docs/benchmarks/v30_active_evidence_conservation_report.md) and [`docs/benchmarks/v20_multidomain_benchmark_report.md`](docs/benchmarks/v20_multidomain_benchmark_report.md).

| Benchmark Suite | Comparison | Verified Result | Honest Takeaway |
|---|---|---|---|
| **56-Doc Cross-Domain (`Mode B R2`, 28 traps)** | `O_v20r2_56` (Small, `43%` ctx) vs. `Z56` (`100%` ctx) / `ZRAG` | **3–0–0** vs `Z56` (`+1.67` pts, `+8.3 pp` traps); **2–0–1** vs `ZRAG` (`+10.0 pp`) | Strongest edge when corpora exceed one comfortable pass |
| **56-Doc Multi-Lineage Pre-Build (`v3.0`)** | 9-field `M\|` + `conserve` + `twins` (`225` twins) | Denom fill `4.6% -> 80.5%` (`17.5×`); `cue` decoy `0.93%` (`84:1`); `Δβ₁ = +255`; Twins `ρ = -1.00` | Proves deterministic conservation & active mutation probing |
| **Unseen `OOS-v3.0` (`DeepSeek 1214`, 12 traps + 3 `CTRL`)** | `O_v30` vs. `ZSWARM` / `O_v20` / `Z` | **`66.7%` trap recall (`0` fatal)** — beats `ZSWARM` (`+25.0 pp`, `CTRL` `66.7%` vs `0%`) & `O_v20` (`+12.5 pp`); trails `Z` (`70.8%`) | Clean `O_v30` win over equal-compute `ZSWARM` and `O_v20` on `DeepSeek` |
| **Unseen `OOS-v3.0` (Overall Combined `ds1214 + glm54`)** | `O_v30` vs. `Z` / `Z+` / `ZSWARM` / `O_v20` | `O_v30` `52.1%` (`16.67/24`) vs `Z` `81.25%` (`21.17/24`), `Z+` `70.8%`, `ZSWARM` `58.3%`, `O_v20` `52.1%`; **`0.0%` `CTRL` false alarms** | **Honest loss on 8-doc single-window corpora:** driven by (1) batch-runner `max_tokens` Korean-retry truncation on `6/6` `O_v30` `Q1` prompts (`r(words, rubric) = 0.845`) and (2) free-form metric-name fragmentation (`gross debt` vs `gross_debt`) leaving `gauge β₁ = 0` on 2 of 3 unseen domains |

---

## Architecture & Composable Modules

| Crate | Responsibility | Guarantees |
|---|---|---|
| `onto-core` | Append-only JSONL ledger v1–v4 (`model.rs`, `observe.rs`, `store.rs`), CJK/English FTS5 + bipartite/hypergraph PPR (`text.rs`, `index.rs`, `search.rs`, `hyper.rs`), 9-field `M\|`/`H\|`/`F\|` extraction with `period_grounded` (`extract.rs`, `units.rs`, `quantity.rs`), Active Evidence Conservation (`conservation.rs`, `pack.rs`, `twins.rs`), cellular sheaf & stock-flow (`sheaf.rs`, `scale.rs`), 2-bit sign DP (`crux.rs`, `sim.rs`), interval What-If (`score.rs`, `manifold.rs`), post-draft verifier (`view.rs`), and Obsidian compiler (`wiki.rs`) | 100% sync, `#![forbid(unsafe_code)]`, bundled SQLite FTS5 |
| `onto-ingest` | SSRF-hardened sync HTTP fetcher (`ureq`, blocking loopback, RFC1918, CGNAT, link-local, ULA, NAT64), `robots.txt`, `dom_smoothie` HTML→Markdown extractor, zero-key Wikipedia search | 100% sync, `#![forbid(unsafe_code)]` |
| `onto-llm` | OpenAI-compatible BYOK client with atomic pre-call USD budget reservation, response-size cap, cost-multiplier guards, configurable `extra_body`, and deterministic `MockLlm` | 100% sync, `#![forbid(unsafe_code)]` |
| `onto-cli` | `clap` CLI (`demo`, `audit`, `conserve`, `twins`, `pack`, `discharge`, `audit-draft`, `export`, `view`, `crux`, `sim`, `whatif`, `verify`, `sync`, `doctor`, `mcp`), standalone offline HTML workbench (`export_html.rs`, SHA-256 CSP), dual-protocol stdio MCP (`g3` = strictly 8 tools) | 100% sync, `#![forbid(unsafe_code)]` |

### 11 Domain-Agnostic Composable Lenses
All domain framing lives in plain TOML files under [`lenses/`](lenses/) — zero domain logic is compiled into Rust:
`explore.toml`, `mechanism.toml`, `opportunity.toml`, `learn.toml`, `decide.toml`, `market.toml`, `strategy.toml`, `finance.toml`, `geopolitics.toml`, `engineering.toml`, and `biology.toml`.

---

## When NOT to Use `open-onto` & Known Limitations

We prefer honest boundaries over hype:

- **Small 8-doc corpora that fit natively in one prompt:** As our pre-registered `OOS-v3.0` benchmark proved, when an entire 8-document corpus (`~35 KB`) fits cleanly in one context window of a strong reasoning model (`GLM-5.4` or frontier), a single-pass prompt (`Z`) with an explicit reconciliation checklist is simpler and beat multi-pass `O_v30` (`81.25%` vs `52.08%`). Use `open-onto` when corpora span **dozens of documents / persistent cross-session vaults**, when you need **deterministic numeric/period/gauge conservation checks (`onto conserve`)**, **draft discharge verification (`onto discharge`)**, **model sensitivity auditing (`onto twins`)**, **Obsidian sync**, or **offline HTML workbenches**.
- **Cross-document metric-name fragmentation (`v3.1` roadmap):** Independent extractors still emit synonymous metric strings (`gross debt` vs `gross_debt` vs `gross debt as % of gdp`). Because `gauge` refuses speculative fuzzy merges to maintain zero false positives, unseen corpora with high naming variance can report `gauge NOT CHECKED` (`β₁ = 0`).
- **Non-SI / domain-exotic units:** `units.rs` covers standard SI, financial currencies (`USD`, `KRW`, `EUR`, `JPY`, `CNY`, `B/M/K/mln/bln`, Korean `조/억/만`), rates, percentages, and time units with strict token boundaries; exotic notations may require explicit formula normalization.

---

## Documentation Index

- [`docs/benchmarks/v30_active_evidence_conservation_report.md`](docs/benchmarks/v30_active_evidence_conservation_report.md) — `v3.0.0` theory falsification (`P1–P7`), Stability–Sensitivity Paradox (`225` twins), `40.2×` engine speedup, 56-doc live `conserve`, and pre-registered zero-leak `OOS-v3.0` blind benchmark
- [`docs/reviews/v30_fable52_code_review.md`](docs/reviews/v30_fable52_code_review.md) — Independent adversarial `v3.0.0` code review (`Fable 5.2`: `H1–H2`, `M1–M3` & verified regression fixes)
- [`docs/design/v30/V30_CONVERGED_MASTER_SPEC.md`](docs/design/v30/V30_CONVERGED_MASTER_SPEC.md) — Converged `v3.0.0` Active Evidence Conservation architecture specification
- [`docs/benchmarks/v20_multidomain_benchmark_report.md`](docs/benchmarks/v20_multidomain_benchmark_report.md) — 7-domain & 56-doc cross-domain blind benchmark + recursive improvement R2
- [`docs/benchmarks/v20_engine_benchmark_report.md`](docs/benchmarks/v20_engine_benchmark_report.md) — `v2.0.0` baseline release engine scale (`N=100..5,000`), Bench 3 retrieval, concurrency & security audits
- [`docs/reviews/v20_opus56_code_review.md`](docs/reviews/v20_opus56_code_review.md) — `v2.0.0` independent adversarial code review (`Opus 5.6`)

---

## License

Licensed under the [Apache License, Version 2.0](LICENSE). Personal vaults (`.onto-data/`, `raw/`, `ledger/`, `wiki/`, `onto.toml`) are excluded via `.gitignore`.
