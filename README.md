# `open-onto` (`onto`)

> **Deterministic Rust evidence ledger, 3D executable Code-Worlds (`onto world`), checked exact-rational `v5.2` Super-Kernel (`DM` · `Farkas` · `Origin MUS` · `Sheaf H¹` · `Tropical` · `Zonotope` · `E-Value`), Active Evidence Conservation, Equalizing-Lens blind dealer (`onto deal`), Obsidian wiki, and offline HTML workbench.**  
> `v5.0 + v5.2` (`Cargo` workspace `4.1.0` lock-frozen) · Rust 2024 · `#![forbid(unsafe_code)]` · **14 frozen crates (0 new dependencies)** · strictly **8 MCP tools (`g3`)** · **0 hardcoded domain literals** · Apache-2.0.

`open-onto` turns scattered filings, research papers, technical specs, and competing claims into an **append-only evidence ledger (`ledger/events.jsonl` + SHA-256-verified `.onto/state.bin`)**, compiles licensed equations into **checked exact-rational 3D executable worlds (`onto world check | run | export | verify | solve`)**, runs **Active Evidence Conservation (`onto conserve`, `onto vantage`, `onto align`, `onto expect`, `onto twins`, `onto pack`, `onto discharge`)**, deals **format-equalized disjoint blind hands (`onto deal`)** for anti-canonical discovery, and exports **ownership-safe Obsidian Markdown** plus a **standalone offline HTML workbench (`boteye` 7/7 PASS)** — without hardcoding any domain ontology into Rust.

---

## Verified Empirical Progression (`v2.0` → `v5.0 + v5.2`)

Measured directly on the compiled Windows x86_64 `Cargo.toml` `fat LTO` release binary (`opt-level = 3`, `lto = true`, `codegen-units = 1`, `strip = true`) after independent cross-vendor adversarial reviews by `Gemini 4 Neon xhigh` and `Claude Fable 5.2 xhigh` ([`docs/reviews/v50_v52_neon_and_fable52_code_review.md`](docs/reviews/v50_v52_neon_and_fable52_code_review.md); full receipts in [`docs/benchmarks/v50_v52_empirical_benchmark_report.md`](docs/benchmarks/v50_v52_empirical_benchmark_report.md)).

| Dimension / Gate | `v4.0.0` | `v4.1.0-freeze` | **`v5.0 + v5.2` (`fat LTO`)** | Verified Behavior & Honest Boundary |
|---|---:|---:|---:|---|
| `fmt --check` & `clippy --all-targets -- -D warnings` | PASS (0) | PASS (0) | **PASS (`0` warnings)** | Pure sync Rust 2024, `#![forbid(unsafe_code)]`, **14 frozen crates** |
| `cargo test --workspace --locked` | `501` | `561` | **`780` passed (`0` failed)** | Includes `v5.2` kernel, `v5.2-cli` bridge, and all 12 red-team regressions |
| **V1 Purity (`G3` / `G4` / `I2` / Read-Only)** | `G3 0/148` | `G3 0/148` | **`G3 0/148` · `G4 0/54` · `I2 0/395`** | `I1` Cost-0 byte parity `true`, `ro_zero_write = true`, 0 domain literals |
| **V2 `56-doc` `conserve` p50 & `near` JSON** | `518.3 ms` | `423.96 ms` (`7×` quiet) / `538.8 ms` (`15×`) | **`344.71 ms`** (`7×`) / **`416.6 ms`** (`15×`) · **`near -59.3%`** | **`1.23–1.29×` faster** than `v4.1.0`; `balance_ms` `528.7 → 53.9 ms` (`9.8×`); `Haystack-100` `382.7 ms`. `vantage` `+23.6%` (`629.8 vs 509.7 ms`, JSON `-26.3%`) |
| **V3 `OOS-v3.1` Parser Recovery** | `1,730` | `1,910` | **`1,995` (`+85` vs `v4.1`, `+265` vs `v4.0`)** | `0` regressions, `G3 = 0/24` |
| **V4 `LedgerScale-v2`** | — | — | **`19/24` checked · `19/19 (100.0%)` accurate · `0/30` FP** | Signed stage CV `6/6`, basis refinement `5/6`, count partition `4/6`, FX `4/6` |
| **V5 Blind Knockoff+ `onto align`** | `applied = 0` | `203` tasks, `49` decoy `yes` | **`58` tasks (`3.5×`) · `3` decoy `yes` (`-94%`)** | `163` uncalibrated merges auto-blocked on 56-doc; small 8-doc vaults still `applied = 0` |
| **V6 `vantage --complement` (PV/VP Sonnet)** | — | `19.2%` (`5W/21L`) | **`43.8%` (`7W/9L/2T/2F`, `+24.6 pp`)** | Wins **`5W/3L (62.5%)`** on concise `glm-5.4` drafts; loses **`2W/6L`** on saturated 3–4 KB `flash` drafts |
| **V7 `onto deal` Suite 3 (3-family judge)** | — | `14W/10L (p = 0.541)` | **`23W/6L (79.3%, p = 0.0023)`** | Diversity `A3p 0.9226 > A2 0.9173 > D0 0.8505 (+7.21 pp)` |
| **V8 `WorldCode-3D` (40 worlds + 80 neg)** | — | `37.5%` (`15/40`) | **`34/40 (85.0%, +47.5 pp)` · `0/40` clean · `0/40` near-miss** | `Real 18/20 (90%)`, `Pseudo 16/20 (80%)`. `V8-Scale` (60-doc) single-pass 19-leg FX/covenants remain `0/12` (targeted in `v6.0`) |
| **V9–V10 `v5.2` Super-Kernel (`P1–P9`)** | — | — | **`88/88 (100.0%)` · `FP 0/44` · `FN 0/44`** | `0.0 pp` real-vs-pseudo gap, `152 µs – 3.43 ms` median wall (up to `179,000×` faster than LLM `L0`) |

---

## 30-Second Quick Start (Zero API Key Required)

```bash
# Build single static binary (Rust 2024, no unsafe, 14 frozen crates, bundled SQLite FTS5)
cargo build --release --locked
# Binary: target/release/onto (or target/release/onto.exe on Windows)

# 1. Launch the built-in zero-key teaching workbench (standalone HTML, boteye 7/7 PASS)
onto demo --open

# 2. Audit any local folder of .txt/.md files offline (zero API key)
onto audit ./your-documents --html report.html
```

### Persistent Vault, 3D Code-Worlds, `v5.2` Coupled Proof Solver & MCP Workflow

```bash
# Initialize a personal vault (gitignored by default)
onto --dir .onto-data init

# Open an inquiry under any of 11 domain-agnostic TOML lenses (or add your own .toml)
onto --dir .onto-data ask "Which grid-storage expansion thesis survives real financing constraints?" --lens finance

# Ingest local files, web pages (SSRF-hardened), or human notes
onto --dir .onto-data add ./notes/filing_10k.txt --inquiry <INQ_ID>
onto --dir .onto-data note "FY25 operating income already reflects $18.2B D&A." --inquiry <INQ_ID>

# Compile & audit 3D executable Code-Worlds (strictly read-only, zero-write)
onto --dir .onto-data world check --inquiry <INQ_ID> --json
onto --dir .onto-data world run --shift "var=delta" --inquiry <INQ_ID> --json
onto --dir .onto-data world export --format json --inquiry <INQ_ID> | onto --dir .onto-data world verify --stdin --inquiry <INQ_ID>

# Solve coupled worlds via checked v5.2 exact-rational proof kernels (DM, Farkas, Origin MUS, Sheaf H1, Tropical)
onto --dir .onto-data world solve --inquiry <INQ_ID> --json

# Run Active Evidence Conservation, Higher-Vantage --complement, Value-Masked Align, Motif & Expect
onto --dir .onto-data conserve --inquiry <INQ_ID> --json
onto --dir .onto-data vantage --inquiry <INQ_ID> --complement ./draft.md --json
onto --dir .onto-data align --propose --json > align_tasks.json
onto --dir .onto-data motif --json
onto --dir .onto-data expect --inquiry <INQ_ID> --json

# Deal disjoint format-equalized plain-prose hands (audit key stays strictly outside the vault)
onto --dir .onto-data deal --hands 4 --per-hand 6 --seed run1 --key-file ./deal_key.json

# Compile a budget-bounded evidence + dispute-bundle packet, then enforce Output Conservation
onto --dir .onto-data pack "capex depreciation margin" --budget 4000 --inquiry <INQ_ID> --json > pack.json
onto --dir .onto-data discharge ./draft.md --pack pack.json --json

# Run the dual-protocol stdio MCP server for Claude Code, Codex, or Antigravity (g3 = strictly 8 tools)
onto --dir .onto-data mcp --toolset g3
```

Optional BYOK extraction: set `ONTO_LLM_API_KEY` / `DEEPSEEK_API_KEY` or `OPENAI_API_KEY` to extract 9-field `M|` / `H|` / `F|` records with `Event::Observations` lineage provenance.

---

## When NOT to Use `open-onto` & Honest Boundaries (`v5.0 + v5.2`)

We publish every ceiling beside every win (see [`docs/benchmarks/v50_v52_empirical_benchmark_report.md`](docs/benchmarks/v50_v52_empirical_benchmark_report.md)):

- **Saturated 3–4 KB drafts on small 8-doc corpora (`V6`):** `vantage --complement` improved `+24.6 pp` over `v4.1` and wins `5W/3L (62.5%)` on concise `glm-5.4` drafts, **but still loses `2W/6L` when a drafter (`flash`) already saturated the prompt with surface details**. Use `--complement` additively on concise drafts or large corpora; kernel-proof injection into `vantage` is slated for `v6.0`.
- **Single-pass 19-leg mixed-FX + credit-note vouchers & free-text inequality covenants (`V8-Scale`):** While `v5.2` Super-Kernel achieves `88/88 (100%)` on structured kernel suites and `onto world solve` bridges `WorldProgram` into `DM`/`Farkas`/`Origin MUS`/`Sheaf H¹`/`Tropical`, automatic prose lifting of 18+ scattered foreign-currency vouchers with credit notes and free-text `>=` covenants into `WorldProgram` currently scores `0/12` on `V8-Scale` (`Real` counterfactual `6/6`, `Pseudo` `1/6`, `0/12` clean FA).
- **Small-vault `onto align` auto-apply yield (`V5`):** Knockoff+ cuts OOS false accepts by `-94%` (`49 → 3`) and blocks `163` uncalibrated merges on 56-doc vaults, but finite-sample decoy counts keep `applied = 0` on small 8-doc vaults. Wiring `kernel::evalue_align` (`P7`) online calibration into `align.rs` is slated for `v6.0`.
- **Evaluation methodology:** `V6` and `V7` used cross-family LLM judges without human blind grading; `V8-Scale` through `V10` used controlled synthetic/pseudo worlds alongside real-style OOS vaults (`V1–V5`).

---

## Architecture & Composable Modules

| Crate | Responsibility | Guarantees |
|---|---|---|
| `onto-core` | Append-only JSONL ledger v1–v4 (`model.rs`, `observe.rs`, `store.rs`) + SHA-256 binary snapshot (`snapshot.rs`), CJK/English FTS5 + hypergraph PPR (`text.rs`, `index.rs`, `search.rs`, `hyper.rs`), typed periods & whole-quote grounding (`period.rs`, `grounding.rs`, `quotient.rs`), 9-field extraction & units (`extract.rs`, `units.rs`, `quantity.rs`), Active Evidence Conservation & open-world rollups (`conservation.rs`, `balance.rs`, `ledger.rs`, `role.rs`, `transport.rs`, `pack.rs`, `twins.rs`), 3D executable Code-Worlds (`program.rs`, `predict.rs`, `complex.rs`, `rat.rs`), **checked exact-rational `v5.2` Super-Kernel (`kernel/{dm_decomp, farkas_repair, sheaf_h1, origin_mus, zonotope_pi, tropical, evalue_align, kr_en_struct, dream_lib, bridge}.rs`)**, Higher-Vantage (`vantage.rs`, `gates.rs`, `worlds.rs`), Near-Miss Funnel (`near.rs`), Value-Masked Knockoff+ Alignment (`align.rs`), Equalizing-Lens Blind Dealer (`deal.rs`), Rarity/FDR Motif (`motif.rs`), Expectation Ledger (`expect.rs`), and Obsidian compiler (`wiki.rs`) | 100% sync, `#![forbid(unsafe_code)]`, 0 hardcoded domain literals, bundled SQLite FTS5 |
| `onto-ingest` | SSRF-hardened sync HTTP fetcher (`ureq`, blocking loopback, RFC1918, CGNAT, link-local, ULA, NAT64), `robots.txt`, `dom_smoothie` HTML→Markdown extractor, zero-key Wikipedia search | 100% sync, `#![forbid(unsafe_code)]` |
| `onto-llm` | OpenAI-compatible BYOK client with atomic pre-call USD budget reservation, response-size cap, cost-multiplier guards, configurable `extra_body`, and deterministic `MockLlm` | 100% sync, `#![forbid(unsafe_code)]` |
| `onto-cli` | `clap` CLI (`demo`, `audit`, `world check|run|export|verify|solve`, `predict`, `conserve`, `vantage`, `align`, `deal`, `motif`, `expect`, `twins`, `pack`, `discharge`, `audit-draft`, `export`, `view`, `crux`, `sim`, `whatif`, `verify`, `sync`, `doctor`, `mcp`), standalone offline HTML workbench (`export_html.rs`, SHA-256 CSP, `boteye` 7/7 PASS), dual-protocol stdio MCP (`g3` = strictly 8 tools) | 100% sync, `#![forbid(unsafe_code)]` |

### 11 Domain-Agnostic Composable Lenses
All domain framing lives in plain TOML files under [`lenses/`](lenses/) — zero domain logic is compiled into Rust:
`explore.toml`, `mechanism.toml`, `opportunity.toml`, `learn.toml`, `decide.toml`, `market.toml`, `strategy.toml`, `finance.toml`, `geopolitics.toml`, `engineering.toml`, and `biology.toml`.

---

## Documentation Index

- [`docs/benchmarks/v50_v52_empirical_benchmark_report.md`](docs/benchmarks/v50_v52_empirical_benchmark_report.md) — `v5.0 + v5.2` sealed empirical benchmark report (`V1–V10`, `onto world solve`, honest ceilings)
- [`docs/reviews/v50_v52_neon_and_fable52_code_review.md`](docs/reviews/v50_v52_neon_and_fable52_code_review.md) — Independent cross-vendor `v5.0 + v5.2 + v5.2-cli` adversarial code reviews (`Gemini 4 Neon xhigh` + `Claude Fable 5.2 xhigh`) & 12/12 blocker fixes
- [`docs/research/20_v50_converged_master_spec.md`](docs/research/20_v50_converged_master_spec.md) — Converged `v5.0` master specification (synthesizing Astra 6.3 blueprint & Fable 5.2 dialectic critique)
- [`docs/benchmarks/v41_empirical_benchmark_report.md`](docs/benchmarks/v41_empirical_benchmark_report.md) — `v4.1.0` + `onto-spearhead v0.2.0` sealed empirical report
- [`docs/benchmarks/open_onto_independent_benchmark_viz.html`](docs/benchmarks/open_onto_independent_benchmark_viz.html) — Independent offline HTML benchmark dashboard (`v2.0–v4.1`, `boteye` 7/7 PASS)
- [`docs/research/`](docs/research/) — 20 domain-agnostic research syntheses spanning knowledge cartography, cellular sheaves, stock-flow consistency, ACH, TRI 2-role ideation, and 3D Code-Worlds

---

## License

Licensed under the [Apache License, Version 2.0](LICENSE). Personal vaults (`.onto-data/`, `raw/`, `ledger/`, `wiki/`, `onto.toml`) are excluded via `.gitignore`.
