# `open-onto` (`onto`)

> **Deterministic Rust evidence ledger, Active Evidence Conservation engine, ownership-safe Obsidian wiki, and offline single-file HTML workbench for cross-document analysis.**  
> `v3.1.0` · Rust 2024 · `#![forbid(unsafe_code)]` · 14 frozen crates (0 new dependencies) · single `16.38 MiB` static binary · zero external services · Apache-2.0.

`open-onto` turns scattered filings, research papers, technical specs, and competing claims into an **append-only evidence ledger (`ledger/events.jsonl`, Ledger `v4`)**, a **deterministic Active Evidence Conservation audit (`onto conserve`, `onto twins`, `onto pack`, `onto discharge`)**, a **rebuildable CJK/English FTS5 + hypergraph index**, **human-owned Obsidian Markdown pages**, and a **standalone offline HTML workbench** — without hardcoding any single domain's ontology into the core engine.

---

## What `open-onto v3.1.0` Checks Deterministically (Before You Decide)

Unlike prompt-only pipelines that summarize fluently while letting scale errors, `FY/CY` calendar slips, ungrounded dates, silent omissions, or rubber-stamping models slip past, `open-onto` enforces double-entry accounting over text, ratios, periods, causal graphs, and output drafts:

| Engine Layer | Deterministic Rust Check | Verified Empirical Behavior (`v3.1.0`) |
|---|---|---|
| **Typed Period & ISO-Currency Conservation (`period.rs`, `grounding.rs`, `units.rs`)** | Typed `Cal::{Civil, Fiscal}` periods (`FY2025` never merges with civil `2025`), whole-quote period grounding (`H1`), ISO currency-prefix parsing (`JPY`/`EUR`/`GBP`/`USD`/`KRW`/`CNY`), and conservative quotient canonicalization (`quotient.rs`) | Recovers **`+310` ISO-currency rows** (`290` `JPY` + `20` `EUR`) with **`0` `FY/CY` conflations** (`E3`) and **`0 / 1,557` unit-parse drops** across 3 unseen `OOS-v3.1` domains; lifts `OOS-v3.0` `Index` survival to **`50.79%`** (`therm1 0% -> 55.33%`) and passes unseen **`G8` transfer (`37.96%`, ratio `0.7474 >= 0.60`)** with **`0 / 48` single-doc false conflicts (`G3`)** |
| **Text, Gauge Ratio & Stock-Flow Conservation (`onto conserve`, `--brief`)** | Double-entry numeric census (`Total = Recorded + Residual`), log-ratio Bellman-Ford cycle checker (`T2` $\beta_1$), stock-flow `tarski_tighten`, subgroup `ConvexHull`/`Complement` (`T7`), under-keyed stage guard (`E7`), and zero-noise `--brief` | Live 56-doc 3-lineage vault (`319.2 ms`): **`38.54%` survival**, **`167` ratio edges (`2.32×` vs `v3.0`)**, **`13` holes**, **`7/7` real conflicts (`0` false)**; `N = 100` Haystack (`114.5 ms`): catches `Kuroda CY2025 JPY 180B vs 180M` (`1,000×`) while separating `FY2025 JPY 205B` (`0` distractor false alarms) |
| **Active Counterfactual Probing (`onto twins`)** | Planted-Mutation Twins (`scale_1000x`, `sign_flip`, `unit_family`, `period_shift`, `fy_cy_swap`, `header_period_shift`) + Placebos in a ledger-isolated module (3 compile-fail doctests) | Discovered the **Stability–Sensitivity Paradox (`Spearman ρ = -1.00`)**; live `G4` probe scores `DeepSeek 1214` `11/12` (`91.7%`) and `GLM-5.4` `12/12` (`100.0%`) on `FyCySwap` while enforcing **`0 / 25` (`0.0%`) stale header-period admission** in the kernel |
| **Output Conservation (`onto pack` + `onto discharge`)** | Tension-first submodular `WitnessBundle` packing (excludes `AgentText`; First Do No Harm silent-when-clean) + `Compiled = Discharged + Undischarged` gate (exit `5` on open disputes) | Eliminates `4/4` false `therm1` bundles (`E7`); restores `O_v31` to **`100.0%` trap recall (`48/48`, `0` fatal)** on unseen `OOS-v3.1`; cuts query-time input tokens **`35.4×–35.9×`** vs Map-Reduce (`MR-Z`) on `N = 100` Haystack with **`0` distractor bleed** |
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

# Run Active Evidence Conservation (text census, gauge β1 cycles, necessary holes, or compact --brief)
onto --dir .onto-data conserve --inquiry <INQ_ID> --json
onto --dir .onto-data conserve --inquiry <INQ_ID> --brief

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

## Verified Release Engine & Empirical Benchmarks (`v3.1.0`)

### 1. Release Engine Performance, Correctness & Security (`onto 3.1.0`)
Measured directly on the compiled Windows x86_64 release binary (`opt-level = 3`, LTO, strip) after independent adversarial reviews by `Fable 5.2` ([`docs/reviews/v31_fable52_code_review.md`](docs/reviews/v31_fable52_code_review.md), [`docs/reviews/v30_fable52_code_review.md`](docs/reviews/v30_fable52_code_review.md)).

| Verification Gate / Metric | `onto 2.0.0` | `onto 3.0.0` | `onto 3.1.0` | Change (`v3.0 -> v3.1`) |
|---|---:|---:|---:|---|
| `cargo fmt --check` & `cargo clippy --all-targets -- -D warnings` | PASS (0) | PASS (0) | **PASS (0)** | Clean |
| `cargo test --workspace --locked` | `281` passed | `342` + `3` doc | **`395` passed + `3` compile-fail** | **`+53` tests (`0` failed)** |
| Release binary / `unsafe` / new crates | `14.70 MiB` / `0` / `0` | `15.83 MiB` / `0` / `0` | **`16.38 MiB` / `0` / `0`** (14 frozen) | `+0.55 MiB`, `0` new deps |
| `N = 5,000` `crux` / `export --html` warm p50 | `3,755.6` / `4,066.4 ms` | `93.5` / `287.4 ms` | **`93.5` / `287.4 ms`** | `40.2×` / `14.1×` vs `v2.0` |
| Live 56-doc 3-lineage `onto conserve` | — | `324.7 ms` (`29.55%` surv, `72` ratio, `6` holes) | **`319.2 ms` (`38.54%` surv, `167` ratio, `13` holes, `7/7` conflicts)** | **`2.32×` ratio edges, `0` false** |
| `OOS-v3.0` Dev Replay (`sov1` / `anti1` / `therm1`) | — | `27.2%` / `5.3%` / `0.0%` | **`52.7%` / `37.4%` / `55.3%` (`50.79%` pooled)** | **`+310` ISO currency rows, `0` `E3`, `0` `G3`** |
| Security & HTML workbench (`boteye check`) | 7/7 PASS | 7/7 PASS | **7/7 PASS** (`script_ratio 73.1%`, SHA-256 CSP, `--public`) | Verified |

### 2. Clean-Room, `N = 100` Haystack & Temporally Sealed `OOS-v3.1` Benchmarks (Wins AND Honest Boundaries)

We publish every pre-registered result — including where `open-onto` wins decisively and where single-pass prompting is already at ceiling. Full tables and root-cause forensics live in [`docs/benchmarks/v31_empirical_benchmark_report.md`](docs/benchmarks/v31_empirical_benchmark_report.md), [`docs/benchmarks/v30_active_evidence_conservation_report.md`](docs/benchmarks/v30_active_evidence_conservation_report.md), and [`docs/benchmarks/v20_multidomain_benchmark_report.md`](docs/benchmarks/v20_multidomain_benchmark_report.md).

| Benchmark Suite | Comparison | Verified Result | Honest Takeaway |
|---|---|---|---|
| **`N = 100` Multi-Hop Haystack (`292.6 KB`, 100 docs)** | `O_v31` vs. Map-Reduce `MR-Z` (`ds1214 + glm54`) | **`114.5 ms` `conserve`** catches `Kuroda CY2025 JPY 180B vs 180M` (`1,000×`), keeps `FY2025` separate; **`4/4` traps**, **`35.4×–35.9×` fewer query-time input tokens** (`1` vs `11` LLM calls/Q, breaks even at `~5` queries), **`0` distractor bleed** (`MR-Z` bled Boreal into Aether `CTRL`) | Decisive win on multi-dozen/100-doc persistent vaults |
| **Temporally Sealed `OOS-v3.1` (`24` unseen docs, post-freeze)** | Transfer Gate `G8` + Dual Blind (`Opus 5.6 + Fable 5.2`, `36` briefs, `κ = 1.000`) | **`G8 = 0.7474 >= 0.60` PASS** (`37.96%` pooled surv, **`0 / 1,557` unit drops**, **`0 / 24` single-doc noise**); **`O_v31` `100.0%` trap recall (`48/48`, `0` fatal, `22.50/24`)** vs `Z` `100.0%` (`23.08`, `CI [−1.58, +0.50]` n.s.) & `Zplus` `100.0%` (`22.50`) | Completely eliminates `v3.0`'s `-29.2 pp` regression; confirms 8-doc single-context corpora hit a `100%` ceiling for modern reasoning models |
| **56-Doc Cross-Domain (`Mode B R2`, 28 traps)** | `O_v20r2_56` (Small, `43%` ctx) vs. `Z56` (`100%` ctx) / `ZRAG` | **3–0–0** vs `Z56` (`+1.67` pts, `+8.3 pp` traps); **2–0–1** vs `ZRAG` (`+10.0 pp`) | Strongest reasoning edge when corpora exceed one comfortable pass |
| **Active Counterfactual Twins (`225` + `G4` live)** | `onto twins` (`scale_1000x`, `fy_cy_swap`, `header_period_shift`) | Stability–Sensitivity Paradox (`ρ = -1.00`); `FyCySwap` `91.7%` (`ds1214`) / `100.0%` (`glm54`); **`0 / 25` (`0.0%`) kernel stale admission** | Deterministic protection against period rubber-stamping |

---

## Architecture & Composable Modules

| Crate | Responsibility | Guarantees |
|---|---|---|
| `onto-core` | Append-only JSONL ledger v1–v4 (`model.rs`, `observe.rs`, `store.rs`), CJK/English FTS5 + bipartite/hypergraph PPR (`text.rs`, `index.rs`, `search.rs`, `hyper.rs`), typed fiscal/civil periods & whole-quote grounding (`period.rs`, `grounding.rs`, `quotient.rs`), 9-field `M\|`/`H\|`/`F\|` extraction (`extract.rs`, `units.rs`, `quantity.rs`), Active Evidence Conservation (`conservation.rs`, `pack.rs`, `twins.rs`), cellular sheaf & stock-flow (`sheaf.rs`, `scale.rs`), 2-bit sign DP (`crux.rs`, `sim.rs`), interval What-If (`score.rs`, `manifold.rs`), post-draft verifier (`view.rs`), and Obsidian compiler (`wiki.rs`) | 100% sync, `#![forbid(unsafe_code)]`, bundled SQLite FTS5 |
| `onto-ingest` | SSRF-hardened sync HTTP fetcher (`ureq`, blocking loopback, RFC1918, CGNAT, link-local, ULA, NAT64), `robots.txt`, `dom_smoothie` HTML→Markdown extractor, zero-key Wikipedia search | 100% sync, `#![forbid(unsafe_code)]` |
| `onto-llm` | OpenAI-compatible BYOK client with atomic pre-call USD budget reservation, response-size cap, cost-multiplier guards, configurable `extra_body`, and deterministic `MockLlm` | 100% sync, `#![forbid(unsafe_code)]` |
| `onto-cli` | `clap` CLI (`demo`, `audit`, `conserve`, `twins`, `pack`, `discharge`, `audit-draft`, `export`, `view`, `crux`, `sim`, `whatif`, `verify`, `sync`, `doctor`, `mcp`), standalone offline HTML workbench (`export_html.rs`, SHA-256 CSP), dual-protocol stdio MCP (`g3` = strictly 8 tools) | 100% sync, `#![forbid(unsafe_code)]` |

### 11 Domain-Agnostic Composable Lenses
All domain framing lives in plain TOML files under [`lenses/`](lenses/) — zero domain logic is compiled into Rust:
`explore.toml`, `mechanism.toml`, `opportunity.toml`, `learn.toml`, `decide.toml`, `market.toml`, `strategy.toml`, `finance.toml`, `geopolitics.toml`, `engineering.toml`, and `biology.toml`.

---

## When NOT to Use `open-onto` & Known Limitations

We prefer honest boundaries over hype:

- **Small 8-doc corpora that fit natively in one prompt:** As both `OOS-v3.0` and `OOS-v3.1` proved, when an entire 8-document corpus (`~35 KB`) fits cleanly in one context window of a modern reasoning model (`DeepSeek 1214`, `GLM-5.4`, or frontier) without output truncation, single-pass `Z` already reaches a `100%` trap-recall ceiling (`O_v31` matches `100%` recall with zero harm via `P6`). Use `open-onto` when corpora span **dozens to hundreds of documents / persistent cross-session vaults** (`35×` query-time token savings, `0` distractor bleed on `N = 100` Haystack), or when you need **deterministic numeric/period/gauge conservation checks (`onto conserve`)**, **draft discharge verification (`onto discharge`)**, **model sensitivity auditing (`onto twins`)**, **Obsidian sync**, or **offline HTML workbenches**.
- **Free-text `<basis>` provenance drift & table-row header periods (`v3.2` roadmap):** In unseen `OOS-v3.1` and `N = 100` Haystack, extractors placed epistemic qualifiers (`"claimed"`, `"verified scale"`) into `<basis>` (`46–118` distinct strings/domain), keeping `gauge β₁` sparse while preserving `0 / 48` false conflicts; and `H1` whole-quote period grounding (`0/25` `G4` rubber-stamps) dropped `222` table/invoice rows in `cust1` whose reporting period appeared only in the filing header. `v3.2` will separate typed `posture` from `basis` and add explicit `PeriodSource::DocumentHeader` provenance.
- **Non-SI / domain-exotic units:** `units.rs` covers standard SI, ISO currencies (`USD`, `KRW`, `EUR`, `JPY`, `CNY`, `GBP`, `B/M/K/mln/bln`, Korean `조/억/만`), rates, percentages, and time units with strict token boundaries (`0 / 1,557` drops on unseen `OOS-v3.1`).

---

## Documentation Index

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
