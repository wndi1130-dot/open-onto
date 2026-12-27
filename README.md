# `open-onto` (`onto`)

> **Deterministic Rust evidence ledger, Higher-Vantage & Active Evidence Conservation engine, Value-Masked Decoy-FDR alignment, ownership-safe Obsidian wiki, and offline single-file HTML workbench for cross-document analysis.**  
> `v4.0.0` · Rust 2024 · `#![forbid(unsafe_code)]` · 14 frozen crates (0 new dependencies) · single `18.68 MiB` static binary · zero external services · Apache-2.0.

`open-onto` turns scattered filings, research papers, technical specs, and competing claims into an **append-only evidence ledger (`ledger/events.jsonl`, Ledger `v4`)**, a **deterministic Active Evidence Conservation & Higher-Vantage audit (`onto conserve`, `onto vantage`, `onto align`, `onto expect`, `onto twins`, `onto pack`, `onto discharge`)**, a **rebuildable CJK/English FTS5 + hypergraph index**, **human-owned Obsidian Markdown pages**, and a **standalone offline HTML workbench** — without hardcoding any single domain's ontology into the core engine.

---

## What `open-onto v4.0.0` Checks Deterministically (Before You Decide)

Unlike prompt-only pipelines that summarize fluently while letting scale errors, `FY/CY` calendar slips, unverified legal/provenance gates, false entity merges, or silent omissions slip past, `open-onto` enforces double-entry accounting over text, ratios, periods, worlds, expectations, and output drafts:

| Engine Layer | Deterministic Rust Check | Verified Empirical Behavior (`v4.0.0`) |
|---|---|---|
| **Higher-Vantage, Decision Cuts & Draft-First `--complement` (`vantage.rs`, `gates.rs`, `worlds.rs`)** | Compiles epistemic worlds, open verification gates, decision-conflict cuts, and draft-first `--complement` diffs (`<= 600` tokens) without injecting pre-draft bias | Blind 3-arm Frontier pilot (`Opus 5.6` drafter, `Fable 5.2` blind judge): **`60 / 60` (`20.0`)** vs unaided `D0` **`54 / 60` (`18.0`)** and matched `Placebo` **`54 / 60` (`18.0`, `+0.0` gain)** — **`3 / 3` wins (`+4` on `cust1`, `0 / 3` false alarms)**; `N = 100` Haystack warm `vantage p95 = 209.8 ms` |
| **Value-Masked Alignment + Clopper–Pearson Decoy FDR (`align.rs`, `onto align`)** | Masks all numeric magnitudes (`▢`, units, spelled & CJK numerals), injects matched sibling decoys, and blocks auto-application whenever the exact 95% upper bound exceeds `alpha = 0.20` while keeping Cost-0 byte-identical (`I1`) | **`0 / 4,550` digit leaks (`I2`)** and **`100%` Cost-0 byte-identical (`I1`)**; caught **`64.0%` (`16/25` `DS1214`)** and **`60.7%` (`17/28` `GLM-5.4`)** false sibling entity merges on `oos31_cust1` and **blocked `100%`** before mutating the ledger |
| **Near-Miss Funnel & Expectation Ledger (`near.rs`, `expect.rs`, `onto expect`)** | Surfaces near-miss conservation splits (`basis_split`, `missing_leg`), commitment collisions, structural silence with `SearchReceipt`, exact rational Shapley attribution, and speaker skew | Expanded **`0 / 148` (`0.0%`, 95% UB `<= 2.00%`)** single-doc false conflicts (`V4-G3`); `N = 100` Haystack `conserve` warm **`186.4 ms` p50 / `236.1 ms` p95** (`balances.status = CHECKED`, `near_miss_basis_split = 1`, `multi_assumption_suppressed = 1`) |
| **Typed Period, ISO-Currency & Active Counterfactual Twins (`period.rs`, `grounding.rs`, `twins.rs`)** | Typed `Cal::{Civil, Fiscal}` periods, whole-quote period grounding (`H1`), ISO currencies, and ledger-isolated counterfactual mutation probes (`fy_cy_swap`, `header_period_shift`, `doc_header_shift`) | Live `V4-G4` Twins: **`0 / 54` (`0.0%`, 95% UB `<= 5.4%`)** stale kernel admissions (`DS1214 0/27`, `GLM-5.4 0/27`); `56-doc` 3-lineage preserves **`7 / 7` Cost-0 gauge conflicts (`0` false)** |
| **Output Conservation & Optional One-Way Bridge (`onto pack`, `onto discharge`, `onto-spearhead`)** | Submodular `WitnessBundle` packing + `Compiled = Discharged + Undischarged` gate (exit `5` on erased disputes) + optional standalone one-way valve (`onto-spearhead v0.1.0`) | Sealed `LedgerScale-150` (`480` docs): vault retrieval **`4/4` (`100%`)** vs Map-Reduce `MRZ`/`MRZ_Zcode` **`3/4` (`75%`)**, **`-58.8%` to `-77.7%`** query tokens (`Q* = 13.8–19.5`); `onto-spearhead`: **`0` venture leaks in default `neutral`**, `100%` byte-identical vault, `0.0 FAIL` vs `1.0 PASS` anti-collapse |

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

# Run Active Evidence Conservation, Higher-Vantage --complement, Value-Masked Align & Expectation Ledger
onto --dir .onto-data conserve --inquiry <INQ_ID> --json
onto --dir .onto-data conserve --inquiry <INQ_ID> --brief
onto --dir .onto-data vantage --inquiry <INQ_ID> --complement ./draft.md --json
onto --dir .onto-data align --propose --json > align_tasks.json
onto --dir .onto-data expect --inquiry <INQ_ID> --json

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

## Verified Release Engine & Empirical Benchmarks (`v4.0.0`)

### 1. Release Engine Performance, Correctness & Security (`onto 4.0.0`)
Measured directly on the compiled Windows x86_64 release binary (`v4.0.0-freeze`, commit `1a2a796`, `opt-level = 3`, LTO, strip) after independent adversarial reviews by `Fable 5.2` ([`docs/reviews/v40_fable52_code_review.md`](docs/reviews/v40_fable52_code_review.md), [`docs/reviews/v31_fable52_code_review.md`](docs/reviews/v31_fable52_code_review.md), [`docs/reviews/v30_fable52_code_review.md`](docs/reviews/v30_fable52_code_review.md)).

| Verification Gate / Metric | `onto 2.0.0` | `onto 3.0.0` | `onto 3.1.0` | `onto 4.0.0` |
|---|---:|---:|---:|---:|
| `cargo fmt --check` & `cargo clippy --all-targets -- -D warnings` | PASS (0) | PASS (0) | PASS (0) | **PASS (0)** |
| `cargo test --workspace --locked` | `281` | `342 + 3` | `395 + 3` | **`501` passed (`0` failed)** |
| Release binary / `unsafe` / external crates | `14.70 MiB` / `0` / `14` | `15.83 MiB` / `0` / `14` | `16.38 MiB` / `0` / `14` | **`18.68 MiB` / `0` / `14` frozen** |
| Single-doc false conflicts (`G3`) | — | `0 / 24` | `0 / 48` | **`0 / 148` (`0.0%`, 95% UB `<= 2.00%`)** |
| Live `G4` Twins stale kernel admissions | — | — | `0 / 25` | **`0 / 54` (`0.0%`, 95% UB `<= 5.4%`)** |
| `N = 100` Haystack warm `conserve` / `vantage` (`p95`) | — | — | `114.5 ms` / — | **`236.1 ms` / `209.8 ms` (`< 250 ms` PASS)** |
| Live 56-doc 3-lineage `conserve` (`p50`, Cost-0 conflicts) | — | `324.7 ms` | `319.2 ms` (`7/7`) | **`518.3 ms` (`588.5 ms` p95; `7/7`, `0` false)** |
| Security & HTML workbench (`boteye check`) | 7/7 PASS | 7/7 PASS | 7/7 PASS | **7/7 PASS** (`script_ratio 73.1%`, `0` ext scripts) |

### 2. Clean-Room, Frontier `--complement`, Value-Masked Alignment & Sealed `LedgerScale-150` (Wins AND Honest Boundaries)

We publish every pre-registered result — including where `open-onto v4.0.0` wins decisively and where it ties or hits structural ceilings. Full tables, SHA-256s, and root-cause forensics live in [`docs/benchmarks/v40_empirical_benchmark_report.md`](docs/benchmarks/v40_empirical_benchmark_report.md) and the independent adversarial HTML visualization [`docs/benchmarks/open_onto_independent_benchmark_viz.html`](docs/benchmarks/open_onto_independent_benchmark_viz.html).

| Benchmark Suite | Comparison | Verified Result | Honest Takeaway |
|---|---|---|---|
| **Frontier Draft-First `--complement` Pilot (`3` messy vaults)** | `rev_vantage` vs. unaided `D0` (`Opus 5.6`) & `rev_placebo` (blind judge: `Fable 5.2`) | **`60 / 60` (`20.0`)** vs `54 / 60` (`18.0`) `D0` and `54 / 60` (`18.0`, **`+0.0` placebo gain**); **`3/3` wins (`+4` on `cust1`), `0/3` false alarms** | Strong mechanistic proof that draft-first `--complement` opens blind spots without constraining frontier reasoning (`n = 3` pilot, sign-test `p = 0.125`) |
| **Stage-1 Value-Masked Alignment + Decoy FDR (`4,550` tasks)** | Blind `DS1214` & `GLM-5.4` against sibling decoys (`alpha = 0.20`) | **`0 / 4,550` digit leaks (`I2`)**, `100%` Cost-0 identical (`I1`); caught **`64.0%` (`16/25` `DS1214`)** and **`60.7%` (`17/28` `GLM-5.4`)** false entity merges on `cust1` -> **`100%` blocked** | Proves live why uncalibrated LLM auto-merges corrupt ledgers; small-`n` relations (`n = 1..3`) honestly stay advisory until cross-vault calibration |
| **Temporally Sealed `LedgerScale-150` (`480` docs, `7` arms × `2` models)** | `MRZ` / `MRZ_Zcode` vs `Orel` / `Orel_Zcode` / `Ov40` / `Ov40Vantage` / `Oplacebo` | Retrieval arms **`4/4` (`100%`)** vs `MRZ`/`MRZ_Zcode` **`3/4` (`75%`)** on both models, **`-58.8%` to `-77.7%`** query tokens (`Q* = 13.8–19.5` Qs/vault); **`Ov40` & `Ov40Vantage` tied `Orel` & `Oplacebo` at `4/4`** | Indexing beats chunked Map-Reduce, **but** `v4.0`'s balance kernel models aggregate stock-flow laws rather than summing 18 individual per-voucher docs (`NOT CHECKED` on all 4 vaults) |
| **`onto-spearhead v0.1.0` One-Way Valve Audit (`4` real vaults)** | Standalone bridge (`47/47` tests, live `spearhead-mcp 2.3.0`) | **`6/6` frame neutrality**, **`0` venture leaks in `neutral`**, `4/4` honest `NOT_RUN`, `4/4` byte-identical ledger, `0.0 FAIL` vs `1.0 PASS` anti-collapse | Keeps optional downstream venture framing strictly downstream and non-contaminating |
| **Temporally Sealed `OOS-v3.1` & `N = 100` Haystack (`v3.1` baseline)** | `O_v31` vs `Z` / `Zplus` / `MR-Z` | `OOS-v3.1`: `O_v31` **`100%` trap recall (`48/48`)** matching `Z`; `N = 100` Haystack: **`35.4×–35.9×`** fewer query tokens vs `MR-Z`, `0` distractor bleed | `v4.0` preserves all `v3.1` guarantees (`0/148` `G3`, `0/54` `G4`, `7/7` `56-doc` conflicts) |

---

## Architecture & Composable Modules

| Crate | Responsibility | Guarantees |
|---|---|---|
| `onto-core` | Append-only JSONL ledger v1–v4 (`model.rs`, `observe.rs`, `store.rs`), CJK/English FTS5 + bipartite/hypergraph PPR (`text.rs`, `index.rs`, `search.rs`, `hyper.rs`), typed fiscal/civil periods & whole-quote grounding (`period.rs`, `grounding.rs`, `quotient.rs`), 9-field `M\|`/`H\|`/`F\|` extraction (`extract.rs`, `units.rs`, `quantity.rs`), Active Evidence Conservation (`conservation.rs`, `pack.rs`, `twins.rs`), Higher-Vantage & Decision Cuts (`vantage.rs`, `gates.rs`, `worlds.rs`), Near-Miss Funnel (`near.rs`), Value-Masked Alignment (`align.rs`), Expectation Ledger (`expect.rs`), cellular sheaf & stock-flow (`sheaf.rs`, `scale.rs`), 2-bit sign DP (`crux.rs`, `sim.rs`), interval What-If (`score.rs`, `manifold.rs`), post-draft verifier (`view.rs`), and Obsidian compiler (`wiki.rs`) | 100% sync, `#![forbid(unsafe_code)]`, bundled SQLite FTS5 |
| `onto-ingest` | SSRF-hardened sync HTTP fetcher (`ureq`, blocking loopback, RFC1918, CGNAT, link-local, ULA, NAT64), `robots.txt`, `dom_smoothie` HTML→Markdown extractor, zero-key Wikipedia search | 100% sync, `#![forbid(unsafe_code)]` |
| `onto-llm` | OpenAI-compatible BYOK client with atomic pre-call USD budget reservation, response-size cap, cost-multiplier guards, configurable `extra_body`, and deterministic `MockLlm` | 100% sync, `#![forbid(unsafe_code)]` |
| `onto-cli` | `clap` CLI (`demo`, `audit`, `conserve`, `vantage`, `align`, `expect`, `twins`, `pack`, `discharge`, `audit-draft`, `export`, `view`, `crux`, `sim`, `whatif`, `verify`, `sync`, `doctor`, `mcp`), standalone offline HTML workbench (`export_html.rs`, SHA-256 CSP), dual-protocol stdio MCP (`g3` = strictly 8 tools) | 100% sync, `#![forbid(unsafe_code)]` |

### 11 Domain-Agnostic Composable Lenses
All domain framing lives in plain TOML files under [`lenses/`](lenses/) — zero domain logic is compiled into Rust:
`explore.toml`, `mechanism.toml`, `opportunity.toml`, `learn.toml`, `decide.toml`, `market.toml`, `strategy.toml`, `finance.toml`, `geopolitics.toml`, `engineering.toml`, and `biology.toml`.

---

## When NOT to Use `open-onto` & Known Limitations

We prefer honest boundaries over hype:

- **Per-voucher transaction summation & one-shot queries (`LedgerScale-150` finding):** `open-onto v4.0.0`'s balance kernel models period-level aggregate stock-flow identities rather than summing 18 separate per-voucher/per-BOL transaction rows (`balances.status = NOT CHECKED` on all 4 sealed `LedgerScale-150` vaults; `Ov40`/`Ov40Vantage` tied bare retrieval `Orel` and `Oplacebo` at `4/4`). One-time ingestion extraction also requires `Q >= 14–19` queries/vault to break even on input tokens against chunked Map-Reduce.
- **Small 8-doc corpora that fit natively in one prompt:** As `OOS-v3.0` and `OOS-v3.1` proved, when an entire 8-document corpus (`~35 KB`) fits cleanly in one prompt without truncation, single-pass prompting already reaches `100%` trap recall — use `onto vantage --complement` *after* drafting `D0` on frontier models (`60/60` vs `54/60` in our 3-case blind pilot) rather than replacing the prompt with summaries.
- **Small-`n` blind alignment calibration & `56-doc` warm latency:** Single-vault low-frequency alignments (`n = 1..3`) honestly remain blocked under `alpha = 0.20` Clopper–Pearson even at `0` decoy errors (requiring cross-vault calibration in future releases), and `56-doc` 3-lineage warm `conserve` latency rose from `319.2 ms` (`v3.1`) to `518.3 ms` p50 / `588.5 ms` p95 due to the added `near`/`expect`/`vantage` passes.

---

## Documentation Index

- [`docs/benchmarks/v40_empirical_benchmark_report.md`](docs/benchmarks/v40_empirical_benchmark_report.md) — `v4.0.0` + `onto-spearhead v0.1.0` full falsification report (`V4-G1..G5`, `0/148` `G3`, `0/54` `G4`, Stage-1 Value-Masked Decoy FDR, Frontier `Vantage --complement` 3-arm pilot, temporally sealed `LedgerScale-150` 7-arm × 2-model results)
- [`docs/benchmarks/open_onto_independent_benchmark_viz.html`](docs/benchmarks/open_onto_independent_benchmark_viz.html) — Independent offline HTML benchmark dashboard & collapse audit authored by `Fable 5.2`
- [`docs/reviews/v40_fable52_code_review.md`](docs/reviews/v40_fable52_code_review.md) — Independent adversarial `v4.0.0` code review (`Fable 5.2`: `H1–H4`, `M1–M7` & verified regression fixes)
- [`docs/benchmarks/v31_empirical_benchmark_report.md`](docs/benchmarks/v31_empirical_benchmark_report.md) — `v3.1.0` empirical gates (`G1–G8`), `N = 100` Multi-Hop Haystack (`35.4×–35.9×` query-time token reduction), live `G4` Twins, and temporally sealed `OOS-v3.1` dual-blind report
- [`docs/reviews/v31_fable52_code_review.md`](docs/reviews/v31_fable52_code_review.md) — Independent adversarial `v3.1.0` code review (`Fable 5.2`: `H1–H5`, `M1–M7` & verified regression fixes)
- [`docs/design/v31/V31_CONVERGED_MASTER_SPEC.md`](docs/design/v31/V31_CONVERGED_MASTER_SPEC.md) — Converged `v3.1.0` specification (`period.rs`, `grounding.rs`, `quotient.rs`, `G1–G8` gates)
- [`docs/benchmarks/v30_active_evidence_conservation_report.md`](docs/benchmarks/v30_active_evidence_conservation_report.md) — `v3.0.0` theory falsification (`P1–P7`), Stability–Sensitivity Paradox (`225` twins), `40.2×` engine speedup, 56-doc live `conserve`, and pre-registered zero-leak `OOS-v3.0` blind benchmark
- [`docs/reviews/v30_fable52_code_review.md`](docs/reviews/v30_fable52_code_review.md) — Independent adversarial `v3.0.0` code review (`Fable 5.2`: `H1–H2`, `M1–M3` & verified regression fixes)
- [`docs/design/v30/V30_CONVERGED_MASTER_SPEC.md`](docs/design/v30/V30_CONVERGED_MASTER_SPEC.md) — Converged `v3.0.0` Active Evidence Conservation architecture specification
- [`docs/benchmarks/v20_multidomain_benchmark_report.md`](docs/benchmarks/v20_multidomain_benchmark_report.md) — 7-domain & 56-doc cross-domain blind benchmark + recursive improvement R2
- [`docs/benchmarks/v20_engine_benchmark_report.md`](docs/benchmarks/v20_engine_benchmark_report.md) — `v2.0.0` baseline release engine scale (`N=100..5,000`), Bench 3 retrieval, concurrency & security audits
- [`docs/reviews/v20_opus56_code_review.md`](docs/reviews/v20_opus56_code_review.md) — `v2.0.0` independent adversarial code review (`Opus 5.6`)

---

## License

Licensed under the [Apache License, Version 2.0](LICENSE). Personal vaults (`.onto-data/`, `raw/`, `ledger/`, `wiki/`, `onto.toml`) are excluded via `.gitignore`.
