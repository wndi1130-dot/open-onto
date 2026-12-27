# `open-onto` (`onto`)

> **Deterministic Rust evidence ledger, Active Evidence Conservation & Higher-Vantage engine, Value-Masked Knockoff+ Decoy-FDR alignment, Equalizing-Lens blind card dealer (`onto deal`), binary state snapshots, ownership-safe Obsidian wiki, and offline single-file HTML workbench.**  
> `v4.1.0` · Rust 2024 · `#![forbid(unsafe_code)]` · 14 frozen crates (0 new dependencies) · single `20.17 MiB` static binary · zero external services · Apache-2.0.

`open-onto` turns scattered filings, research papers, technical specs, and competing claims into an **append-only evidence ledger (`ledger/events.jsonl`, Ledger `v4` + full-prefix-verified `.onto/state.bin` snapshot)**, a **deterministic Active Evidence Conservation & Higher-Vantage audit (`onto conserve`, `onto vantage`, `onto align`, `onto expect`, `onto twins`, `onto pack`, `onto discharge`)**, a **format-equalized disjoint blind-hand dealer (`onto deal`)** for anti-canonical ideation, a **rarity/FDR-gated cross-domain structural analogy finder (`onto motif`)**, **human-owned Obsidian Markdown pages**, and a **standalone offline HTML workbench** — without hardcoding any single domain's ontology into the core engine.

---

## What `open-onto v4.1.0` Checks Deterministically (Before You Decide)

Unlike prompt-only pipelines that summarize fluently while letting scale errors, `FY/CY` calendar slips, unverified legal/provenance gates, false entity merges, or canonical-table bias slip past, `open-onto` enforces double-entry accounting over text, ratios, periods, worlds, expectations, and output drafts:

| Engine Layer | Deterministic Rust Check | Verified Empirical Behavior (`v4.1.0-freeze`) |
|---|---|---|
| **Parser Recovery & Grounded Units (`units.rs`, `extract.rs`)** | Accounting negatives `($500M) (FY24)`, negative-exponent & leading-slash units (`m^-2`, `50/day`), dispersion vs operating-condition separation (`PD-L1 1-49%`, `RH 50%`), rescaling/multiplier guards (`Mio`, `000s`, `5% points`), em-dash verbatim guard | **`0 / 148` (`0.0%`, 95% UB `<= 2.00%`)** single-doc false conflicts (`G3`); Haystack **`943 → 975` (`+32` vs `v4.0`, `+114` vs `v3.1`)** & `OOS-v3.1` **`1,731 → 1,804` (`+73` vs `v4.0`, `+247` / `29.3%` cumulative vs `v3.1`)** while preserving `100%` of non-verbatim / window / malformed blocks |
| **Binary State Snapshot & Motif FDR (`snapshot.rs`, `store.rs`, `motif.rs`)** | Full-prefix SHA-256-stamped `.onto/state.bin` (strictly zero-write on `open_existing_readonly`), information-content rarity + 20-round label-shuffle FDR motif ranking (zero `EntityId` bias) | **`50.1 ms`** warm vs `88.4 ms` cold locked replay on synthetic `6.92 MB` (`337`-batch) release test; `N = 100` Haystack warm `conserve` **`124.1 ms` p50** (`-33.4%`) / `vantage` **`104.8 ms` p50 / `113.4 ms` p95** (`-33.4%` / `-45.9%`); `56-doc` `onto motif` returns **`32` cross-domain `Signal` bridges (`FDR = 0.0136`)**, `1×` threshold note, `0` raw entity ID leaks |
| **Value-Masked Knockoff+ Alignment & Open-World Rollups (`align.rs`, `balance.rs`)** | Layer-0 HEIT anchors (`I1` premise-enforced), Knockoff+ intra-vault hard-decoy FDP (`M_issued`, `decoys == decoys_issued`), open-world three-state rollup lattice (`Balanced`, `PartialBoundOk`, `ViolationOverflow`), lowercase count-noun unification | Live `OOS-v3.1` (`203` blind tasks): **`0` uncalibrated merges escaped (`49` decoy `yes`, `34` real `yes` blocked, `applied = 0`, `cost0_identical = 3/3`)**; `LedgerScale-150` `trial_sealed_01` upgraded to **`CHECKED`** (`1/10`, `discontinued`); `inv`/`fx`/`grid` honestly remain `NOT CHECKED` (basis/non-HEIT boundary) |
| **Equalizing-Lens Blind Dealer + TRI Bridge (`deal.rs`, `onto-spearhead v0.2.0`)** | Deals disjoint format-equalized plain-prose hands across `Friction`, `RemoteCluster`, and `RareMotif` (full audit trail strictly outside vault via symlink-hardened `--key-file`); pairs with standalone `onto-spearhead v0.2.0` (`mitigator-check`, `viability-card`, `judge-exam`) | `E0-b`: **`9 vs 0` (`p = 0.0039`)** format equalization; Suite 3 (`62` valid ideas of `64` planned): **`100%` (`4/4`) top-outlier survival** vs `0%` (`0/15`) naive harsh critic (`15/15` refused by `mitigator-check`), **`16 vs 6` (`72.7%`, borderline `p = 0.0525`)** vs `A1`, **`14 vs 10` (`p = 0.541`)** vs random disjoint `A2`, **`9 vs 10`** parity vs full-corpus `D0` at `1/25` context; `judge-exam` disqualified `qwen` (hype-fooled on `SI03`) & `luna` (incomplete `8/26`) |
| **Higher-Vantage, Output Conservation & Twins (`vantage.rs`, `pack.rs`, `twins.rs`)** | Epistemic worlds, open gates, `--complement` diffs, `Compiled = Discharged + Undischarged` (exit `5`), vault-free counterfactual `onto twins` | `v4.0` Frontier pilot (`Opus 5.6`, `n = 3`): `60/60` vs `54/60` `D0`/`Placebo`; **`v4.1` Suite 2 (`n = 10` small 8-doc vaults, `flash`/`glm-5.4`): honest negative `5 vs 21` (`p = 0.0025`)** when `--complement` *replaces* a full-corpus basis checklist — proving `--complement` must be **additive** on small corpora |

---

## 30-Second Quick Start (Zero API Key Required)

```bash
# Build single static binary (Rust 2024, no unsafe, bundled SQLite FTS5)
cargo build --release --locked
# Binary: target/release/onto (or target/release/onto.exe on Windows)

# 1. Launch the built-in zero-key teaching workbench (standalone HTML, boteye 7/7 PASS)
onto demo --open

# 2. Audit any local folder of .txt/.md files offline (zero API key, ~35–80 ms)
onto audit ./your-documents --html report.html
```

### Full Persistent Vault, Active Evidence Conservation, Equalizing-Lens Ideation & MCP Workflow

```bash
# Initialize a personal vault (gitignored by default)
onto --dir .onto-data init

# Open an inquiry under any of 11 domain-agnostic TOML lenses (or add your own .toml)
onto --dir .onto-data ask "Which grid-storage expansion thesis survives real financing constraints?" --lens finance

# Ingest local files, web pages (SSRF-hardened), or human notes
onto --dir .onto-data add ./notes/filing_10k.txt --inquiry <INQ_ID>
onto --dir .onto-data note "FY25 operating income already reflects $18.2B D&A." --inquiry <INQ_ID>

# Run Active Evidence Conservation, Higher-Vantage --complement, Value-Masked Align, Motif & Expect
onto --dir .onto-data conserve --inquiry <INQ_ID> --json
onto --dir .onto-data vantage --inquiry <INQ_ID> --complement ./draft.md --json
onto --dir .onto-data align --propose --json > align_tasks.json
onto --dir .onto-data motif --json
onto --dir .onto-data expect --inquiry <INQ_ID> --json

# Deal disjoint format-equalized plain-prose hands (provenance key stays strictly outside the vault)
onto --dir .onto-data deal --hands 4 --per-hand 6 --seed run1 --key-file ./deal_key.json

# Compile a budget-bounded evidence + dispute-bundle packet, then enforce Output Conservation
onto --dir .onto-data pack "capex depreciation margin" --budget 4000 --inquiry <INQ_ID> --json > pack.json
onto --dir .onto-data discharge ./draft.md --pack pack.json --json

# Probe any extraction model's true text reading vs. rubber-stamping (vault-free)
onto twins generate ./passages.jsonl --out manifest.json
onto twins eval --manifest manifest.json --originals orig.jsonl --twins replies.jsonl --json

# Run the dual-protocol stdio MCP server for Claude Code, Codex, or Antigravity (g3 = strictly 8 tools)
onto --dir .onto-data mcp --toolset g3
```

Optional BYOK extraction: set `ONTO_LLM_API_KEY` / `DEEPSEEK_API_KEY` or `OPENAI_API_KEY` to extract 9-field `M|` / `H|` / `F|` records with `Event::Observations` lineage provenance.

---

## Verified Release Engine & Empirical Progression (`v2.0` → `v4.1.0`)

Measured directly on the compiled Windows x86_64 release binary (`v4.1.0-freeze`, commit `eab45d1`, `opt-level = 3`, LTO, strip) after independent cross-family adversarial reviews by `Gemini 4 Neon xhigh` and `Claude Fable 5.2` ([`docs/reviews/v41_neon_and_fable52_code_review.md`](docs/reviews/v41_neon_and_fable52_code_review.md)).

| Verification Gate / Metric | `onto 2.0.0` | `onto 3.0.0` | `onto 3.1.0` | `onto 4.0.0` | **`onto 4.1.0`** |
|---|---:|---:|---:|---:|---:|
| `fmt --check` & `clippy --all-targets -- -D warnings` | PASS (0) | PASS (0) | PASS (0) | PASS (0) | **PASS (0)** |
| `cargo test --workspace --locked` | `281` | `345` | `398` | `501` | **`561` passed (`0` failed)** |
| Release binary / `unsafe` / external crates | `14.70 MiB` / `0` / `14` | `15.83 MiB` / `0` / `14` | `16.38 MiB` / `0` / `14` | `18.68 MiB` / `0` / `14` | **`20.17 MiB` / `0` / `14` frozen** |
| Single-doc false conflicts (`G3`) | — | `0 / 24` | `0 / 48` | `0 / 148` | **`0 / 148` (`0.0%`, 95% UB `<= 2.00%`)** |
| `N = 100` Haystack stored measurements | — | — | `861` | `943` | **`975` (`+3.4%` vs `v4.0`, `+13.2%` vs `v3.1`)** |
| `N = 100` Haystack warm `conserve` / `vantage` (`p95`) | — | — | `114.5 ms` / — | `236.1` / `209.8 ms` | **`156.0` / `113.4 ms` (`-34%` / `-46%`)** |
| Synthetic `6.92 MB` (`337`-batch) snapshot vs cold replay (`v4.1` test) | — | — | — | — | **`50.1 ms` warm vs `88.4 ms` cold (`1.76×`, full-prefix SHA-256)** |
| `56-doc` 3-lineage `onto motif` (`E2`) | — | — | Leaf ties | Leaf ties | **`32` cross-domain `Signal` bridges (`FDR = 0.0136`)** |
| `onto-spearhead` real-binary E2E | — | — | — | `47` (`v0.1.0`) | **`76` (`v0.2.0`: `mitigator-check`, `viability-card`, `judge-exam`)** |

---

## When NOT to Use `open-onto` & Honest Boundaries (`v4.1.0`)

We publish every negative finding beside every win (full forensics in [`docs/benchmarks/v41_empirical_benchmark_report.md`](docs/benchmarks/v41_empirical_benchmark_report.md) and [`docs/benchmarks/open_onto_independent_benchmark_viz.html`](docs/benchmarks/open_onto_independent_benchmark_viz.html)):

- **Do NOT replace a full-corpus basis/definition checklist with `vantage --complement` alone on small 8-doc corpora (`Suite 2`: `5 vs 21`, per-judge `p = 0.0386`/`0.0574`, pooled `p = 0.0025`):** When the entire corpus fits inside a single prompt, `vantage --complement` should be tested *additively* (`P + V`, untested in `v4.1`) alongside whole-corpus checks rather than replacing them. Multi-lineage duplicate sentences also currently emit self-duplicate `Addressed` gate pairs (`cust1`/`grid1`), slated for `v4.2` deduplication.
- **Dense multi-lineage `56-doc` latency regression (`561.7 ms` Suite 1 warm p50 / `606.6 ms` quiet single-run vs `518.3 ms` in `v4.0`):** `.onto/state.bin` cuts ledger folding (`50.1 ms` on synthetic `6.92 MB`), so conservation analysis (`quotient`/`balance`/`gauge`) is now the primary latency floor.
- **Cross-basis & non-HEIT transaction rollups (`LedgerScale-150`) & `align` yield:** `trial_sealed_01` is now `CHECKED` (`1/10`), while `inv_sealed_01`, `fx_sealed_01`, and `grid_sealed_01` honestly remain `NOT CHECKED` (distinct stated bases or non-HEIT entity names). Live Stage-1 `onto align` blocked all uncalibrated merges (`applied = 0` on `3/3` vaults) — safe, but zero auto-apply yield on small 8-doc vaults for two releases in a row.
- **Disjoint ideation (`onto deal`) vs random disjoint & full-corpus baselines (`Suite 3`):** `A3` preserves `100%` (`4/4`) of novel outliers against harsh critics (`16 vs 6` vs `A1`, borderline `p = 0.0525`), matches full-corpus `D0` (`9 vs 10`, `p = 1.0`) at `1/25` context with higher set-level diversity (`0.9109` vs `0.8866`), **but was not statistically separated from random disjoint 6-sentence dealing `A2` (`14 vs 10`, `p = 0.541`, diversity `A2 0.9174 > A3 0.9109`) at `n = 24`**, and Suite 2/3 used same-family LLM judges without human evaluation.

---

## Architecture & Composable Modules

| Crate | Responsibility | Guarantees |
|---|---|---|
| `onto-core` | Append-only JSONL ledger v1–v4 (`model.rs`, `observe.rs`, `store.rs`) + full-prefix SHA-256 binary snapshot (`snapshot.rs`), CJK/English FTS5 + bipartite/hypergraph PPR (`text.rs`, `index.rs`, `search.rs`, `hyper.rs`), typed fiscal/civil periods & whole-quote grounding (`period.rs`, `grounding.rs`, `quotient.rs`), hardened 9-field extraction & units (`extract.rs`, `units.rs`, `quantity.rs`), Active Evidence Conservation & open-world rollups (`conservation.rs`, `balance.rs`, `pack.rs`, `twins.rs`), Higher-Vantage & Decision Cuts (`vantage.rs`, `gates.rs`, `worlds.rs`), Near-Miss Funnel (`near.rs`), Value-Masked Knockoff+ Alignment (`align.rs`), Equalizing-Lens Blind Dealer (`deal.rs`), Rarity/FDR Motif Analogies (`motif.rs`), Expectation Ledger (`expect.rs`), cellular sheaf & stock-flow (`sheaf.rs`, `scale.rs`), 2-bit sign DP (`crux.rs`, `sim.rs`), interval What-If (`score.rs`, `manifold.rs`), post-draft verifier (`view.rs`), and Obsidian compiler (`wiki.rs`) | 100% sync, `#![forbid(unsafe_code)]`, bundled SQLite FTS5 |
| `onto-ingest` | SSRF-hardened sync HTTP fetcher (`ureq`, blocking loopback, RFC1918, CGNAT, link-local, ULA, NAT64), `robots.txt`, `dom_smoothie` HTML→Markdown extractor, zero-key Wikipedia search | 100% sync, `#![forbid(unsafe_code)]` |
| `onto-llm` | OpenAI-compatible BYOK client with atomic pre-call USD budget reservation, response-size cap, cost-multiplier guards, configurable `extra_body`, and deterministic `MockLlm` | 100% sync, `#![forbid(unsafe_code)]` |
| `onto-cli` | `clap` CLI (`demo`, `audit`, `conserve`, `vantage`, `align`, `deal`, `motif`, `expect`, `twins`, `pack`, `discharge`, `audit-draft`, `export`, `view`, `crux`, `sim`, `whatif`, `verify`, `sync`, `doctor`, `mcp`), standalone offline HTML workbench (`export_html.rs`, SHA-256 CSP), dual-protocol stdio MCP (`g3` = strictly 8 tools) | 100% sync, `#![forbid(unsafe_code)]` |

### 11 Domain-Agnostic Composable Lenses
All domain framing lives in plain TOML files under [`lenses/`](lenses/) — zero domain logic is compiled into Rust:
`explore.toml`, `mechanism.toml`, `opportunity.toml`, `learn.toml`, `decide.toml`, `market.toml`, `strategy.toml`, `finance.toml`, `geopolitics.toml`, `engineering.toml`, and `biology.toml`.

---

## Documentation Index

- [`docs/benchmarks/v41_empirical_benchmark_report.md`](docs/benchmarks/v41_empirical_benchmark_report.md) — `v4.1.0` + `onto-spearhead v0.2.0` sealed empirical report (Suite 1 Core Gates, Suite 2 `Vantage --complement` 10-vault honest negative `5 vs 21`, Suite 3 TRI 2-role ideation + `judge-exam` + `onto deal`)
- [`docs/benchmarks/open_onto_independent_benchmark_viz.html`](docs/benchmarks/open_onto_independent_benchmark_viz.html) — Independent offline HTML benchmark dashboard & collapse audit authored by `Fable 5.2` (`v2.0–v4.1.0`)
- [`docs/reviews/v41_neon_and_fable52_code_review.md`](docs/reviews/v41_neon_and_fable52_code_review.md) — Independent cross-family `v4.1.0` & `onto-spearhead v0.2.0` adversarial code reviews (`Gemini 4 Neon xhigh` + `Claude Fable 5.2`) & verified fixes
- [`docs/research/17_tri_two_role_ideation_and_anti_canonical_synthesis.md`](docs/research/17_tri_two_role_ideation_and_anti_canonical_synthesis.md) — Research synthesis behind `onto deal` Equalizing-Lens & TRI non-blocking 2-role ideation
- [`docs/benchmarks/v40_empirical_benchmark_report.md`](docs/benchmarks/v40_empirical_benchmark_report.md) — `v4.0.0` + `onto-spearhead v0.1.0` falsification report
- [`docs/reviews/v40_fable52_code_review.md`](docs/reviews/v40_fable52_code_review.md) — Independent `v4.0.0` code review (`Fable 5.2`)
- [`docs/benchmarks/v31_empirical_benchmark_report.md`](docs/benchmarks/v31_empirical_benchmark_report.md) — `v3.1.0` empirical gates, `N = 100` Haystack, and `OOS-v3.1` dual-blind report
- [`docs/benchmarks/v30_active_evidence_conservation_report.md`](docs/benchmarks/v30_active_evidence_conservation_report.md) — `v3.0.0` Active Evidence Conservation & `OOS-v3.0` blind benchmark
- [`docs/benchmarks/v20_multidomain_benchmark_report.md`](docs/benchmarks/v20_multidomain_benchmark_report.md) & [`docs/benchmarks/v20_engine_benchmark_report.md`](docs/benchmarks/v20_engine_benchmark_report.md) — `v2.0.0` baseline reports

---

## License

Licensed under the [Apache License, Version 2.0](LICENSE). Personal vaults (`.onto-data/`, `raw/`, `ledger/`, `wiki/`, `onto.toml`) are excluded via `.gitignore`.
