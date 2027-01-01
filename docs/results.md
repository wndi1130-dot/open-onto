# Results and limits (v6.0)

Moved from the README on 2026-12-30 without changes to the numbers. The full report with receipts is [benchmarks/v60_empirical_benchmark_report.md](benchmarks/v60_empirical_benchmark_report.md).

## Summary as published in the v6.0 README

> **Deterministic Rust evidence ledger, 3D executable Code-Worlds (`onto world`), checked exact-rational `v6.0` Frontier Super-Kernel (`DM` · `Farkas` · `Origin MUS` · `Sheaf H¹` + `CoprimeBase`/AM-GM · `Tropical` + Parametric $t^*$ · `Zonotope` + Sensor Dual · `Unified 3-Arm E-Process` · Bitemporal `State::at(k,v)`), Active Evidence Conservation, Equalizing-Lens blind dealer (`onto deal`), Obsidian wiki, and offline HTML workbench.**  
> `v6.0` (`Cargo` workspace `4.1.0` lock-frozen) · Rust 2024 · `#![forbid(unsafe_code)]` · **13 frozen direct external workspace dependencies (0-byte manifest diff)** · strictly **8 MCP tools (`g3`)** · **0 hardcoded domain literals** · Apache-2.0.

Measured directly on the compiled Windows x86_64 `Cargo.toml` `fat LTO` release binary (`opt-level = 3`, `lto = true`, `codegen-units = 1`, `strip = true`, `27.3 MB`) after independent adversarial code reviews by `Gemini 4 Neon xhigh` ([Wave 1–2 review](reviews/v60_neon_xhigh_review_w12.md), [Wave 3 review](reviews/v60_neon_xhigh_review_w3.json) `0` P0 / `0` P1 / `2` P2 fixed; full receipts in [`docs/benchmarks/v60_empirical_benchmark_report.md`](benchmarks/v60_empirical_benchmark_report.md)).

| Dimension / Gate | `v4.1.0-freeze` | `v5.0 + v5.2` (`fat LTO`) | **`v6.0` (`fat LTO`)** | Verified Behavior & Honest Boundary |
|---|---:|---:|---:|---|
| `fmt --check` & `clippy --all-targets -- -D warnings` | PASS (`0`) | PASS (`0`) | **PASS (`0` warnings)** | Pure sync Rust 2024, `#![forbid(unsafe_code)]`, **13 frozen direct workspace deps** (`0 B` diff) |
| `cargo test --workspace --locked --release` | `561` | `780` | **`820` passed (`0` failed, `43` suites)** | Includes Wave 1–3 (`V12–V14`), `D1`/`D2 Core`/`D3`/`D4`, `UnifiedEProcess`, and all Neon xhigh regressions |
| **V1 Purity (`G3` / `G4` / `I2` / Read-Only)** | `G3 0/148` | `G3 0/148` · `G4 0/54` · `I2 0/395` | **`G3 0/148` · `G4 0/54` · `I2 0/395` · `ro=true`** | 56-doc `c0_bal_parity = true`; `c0_gauge` `7 → 6` removes 1 `v4.1`/`v5.2` false conflict between distinct `Q\|basis`-tagged PJM 2030 retirement scenarios |
| **V2 `56-doc` `conserve` & `Haystack-100` latency** | `507.2 ms` p50 (paired) | `344.7 ms` (quiet) · `near -59.3%` | **`371.2 ms` `--timing` (`449.9 ms` p50 paired) · `near -59.3%`** | `Haystack-100` warm p50 **`336.4 ms`** (`p95 458.5 ms`); `1.13×` faster than `v4.1.0` under concurrent load |
| **V3 `OOS-v3.1` Parser Recovery** | `1,910` | `1,995` (`+85`) | **`1,995` (`+85` vs `v4.1`, `+265` vs `v4.0`)** | `0` regressions, `G3 = 0/24` |
| **V4 `LedgerScale-v2`** | — | `19/24` · `100%` acc · `0/30` FP | **`19/24` · `19/19 (100.0%)` · `0/30` FP** | `signed_stage_cv 6/6`, `basis_refinement 5/6`, `count_partition 4/6`, `transport_fx 4/6` (H2 fail-closed on non-quote FX) |
| **V5 Small-Vault `onto align` (`V13` E-Process)** | `applied = 0` (8-doc) | `applied = 0` (8-doc), `-94%` decoy `yes` | **Positive yield on 8-doc vaults (`2/2`, `cost0_identical = true`)** | Exact finite-sample `FDR <= alpha` (`UnifiedEProcess` + `SynchronousFamily` + conflict-pruned e-BH shrink) |
| **V6 `vantage --complement` (`V6-RCT`, 80/80)** | `19.2%` (legacy) | `43.8%` (legacy Sonnet; `flash 25.0%`) | **RCT (`Sonnet`+`Fable`): `45.7%` (`16W/19L`, `p=0.736`) · `flash 52.9%` (`9W/8L`)** | Cuts `NOT CHECKED` spam `20/20`, lifts saturated `flash` **`+27.9 pp`** (`25.0% → 52.9%`). Legacy un-controlled `V6` (`22.2%` Sonnet) exposes the 5-bullet rubric confound (`+21.6 pp` in RCT). Small-corpus overall remains at parity (`p = 0.736`) |
| **V7 `onto deal` Suite 3 (3-family judge)** | `14W/10L (p = 0.541)` | `23W/6L (79.3%, p = 0.0023)` | **`23W/6L (79.3%, p = 0.0023)`** *(inherited `v5.0`)* | Diversity `A3p 0.9226 > A2 0.9173 > D0 0.8505 (+7.21 pp)` |
| **V8 `WorldCode-3D` (40 worlds + 80 neg)** | `37.5%` (`15/40`) | `34/40 (85.0%)` · `0/80` FA | **`34/40 (85.0%)` · `Real 18/20` · `Pseudo 16/20` · `0/80` FA** | Zero regression (`T1 7/7`, `T4 7/7`, `T5 6/6`, `T2 6/7`, `T3 5/7`, `T6 3/6`) |
| **V8-Scale `WorldCode-3D-Scale` (12 × 60-doc)** | — | `cf 7/12` (`Pseudo 1/6`), `tip 0/12`, `viol 1/12`, `FA 0/12` | **`cf 12/12 (100.0%, 0.0 pp gap)` · `tip 10/12 (83.3%)` · `viol 6/12` · `FA 0/12`** | Real `6/6` + Pseudo `6/6` counterfactual exactness (`+41.7 pp`), tipping (`+83.3 pp`), violation recall (`+41.7 pp`), **0 false alarms** |
| **V9–V10 `v5.2` Super-Kernel (`P1–P9`)** | — | `88/88 (100.0%)` · `0` FP/FN | **`88/88 (100.0%)` · `FP 0/44` · `FN 0/44` · `0.0 pp` gap** | `152 µs – 3.43 ms` median wall (up to `179,000×` faster than LLM `L0`) |
| **V14 Frontier Algebra (`D1`, `D3`, `D4`, Bridge)** | — | — | **`48/48` exact oracle panels · `0/32` mutated witnesses accepted** | `CoprimeBase` + AM-GM (`6/6`), 1D/2D Sensor Dual + 2-Copy Simplex (`9/9`), Parametric Tropical + Two Potentials (`7/7`), `RequestMeter` + Bridge (`7/7`) |

## When NOT to Use `open-onto` & Honest Boundaries (`v6.0`)

We publish every ceiling beside every win (see [`docs/benchmarks/v60_empirical_benchmark_report.md`](benchmarks/v60_empirical_benchmark_report.md)):

- **Small 8-doc prose corpora in `vantage --complement` (`V6-RCT`):** Eliminating `NOT CHECKED` spam (`20/20`) and holding the 5-bullet audit rubric constant lifted saturated `flash` drafts from `25.0% → 52.9%` (`9W/8L`), **but pooled `V6-RCT` (`Sonnet + Fable`, 80/80) remains at statistical parity (`45.7%`, `16W/19L`, `p = 0.736`)** because tiny 8-doc corpora already fit cleanly in one LLM context window. `open-onto` delivers its decisive edge on large multi-file vaults, quantitative reconciliation, and coupled algebraic/world-program checks.
- **60-doc multi-facility violation recall (`V8-Scale` `6/12`):** `v6.0` solved `V8-Scale` counterfactuals (`12/12`, `0.0 pp` real-vs-pseudo gap) and tipping (`10/12`) with `0/12` clean FA, while `6/12` violated worlds with unextracted FX rates or implicit cross-doc joins still fail closed rather than risking false alarms.
- **Evaluation methodology:** `V6-RCT`/`V6-Legacy` and `V7` used cross-family LLM judges (`Sonnet 5.5` + `Fable 5.2`, zero `gpt-6-luna`) without human blind grading; `V8-Scale` through `V14` used controlled synthetic/algebraic worlds alongside real-style OOS vaults (`V1–V5`, 56-doc PJM).
