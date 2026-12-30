# `open-onto v6.0` Empirical Benchmark & Falsification Report (`V1–V14`)

- **Scope:** Unified `open-onto v6.0` on `v6.0-dev` — Wave 1 (`V8-Scale` multi-hop FX + signed credit-note rollups, explicit header alias resolution, verbatim quote-grounded comparative bounds, connected-component local tipping points), Wave 2 (`V6` `vantage --complement` `Δ`-Gate + `V5-SmallVault` Unified 3-Arm E-Process / `SynchronousFamily` exact finite-sample FDR + `D2 Core` bitemporal `State::at(known_at, valid_at)` with `StockPoint`/`FlowInterval` discipline), and Wave 3 (`V14` Algebraic Frontier Kernels: `RequestMeter`, `D1` Pairwise `CoprimeBase` + exact AM-GM, `D3` Exact 1D/2D Sensor Dual + 2-Copy Constrained Polytope Simplex, `D4` Parametric Tropical + Two Potentials, and additive frontier bridge).
- **Hard Invariants Verified (`[V]`):**
  - Pure synchronous Rust 2024, `#![forbid(unsafe_code)]`.
  - **0-byte diff** on root `Cargo.toml`, all 4 crate `Cargo.toml` files (`onto-core`, `onto-cli`, `onto-ingest`, `onto-llm`), and `Cargo.lock` vs frozen `v4.1.0` (**13 direct external workspace dependencies**, 0 new dependencies).
  - Strictly **8 MCP tools** in `g3`.
  - **0 hardcoded domain/benchmark literals** across `crates/onto-core/src/**`.
  - Strictly read-only zero-write on all inspection commands (`ro_zero_write = true`).
  - `cargo fmt --all -- --check` PASS · `cargo clippy --workspace --all-targets --locked -- -D warnings` PASS (`0` warnings) · **`cargo test --workspace --locked --release`: 43 suites, `820` passed / `0` failed / `0` ignored** (`+40` new tests vs `v5.2`'s `780`, `+259` vs `v4.1.0`'s `561`).
  - Standalone HTML workbench (`onto demo --html`) and benchmark dashboard (`docs/benchmarks/open_onto_independent_benchmark_viz.html`): **`boteye check` 7/7 PASS**.
  - Production `fat LTO` binary (`opt-level = 3`, `lto = true`, `codegen-units = 1`, `strip = true`): `27,307,008` bytes (`SHA-256: 59295EC80517B856FF2BE87751DCADE0D791D6034D697364485713D89ECD15CA`).
- **Independent Adversarial Code Reviews (`Gemini 4 Neon xhigh`):**
  - **Wave 1 + Wave 2** ([`docs/reviews/v60_neon_xhigh_review_w12.md`](../reviews/v60_neon_xhigh_review_w12.md)): 13 findings audited (`9` blockers, `3` majors, `1` minor). Blocker #2 (`Rat::cmp_checked` overflow) was verified non-reproducible because `kernel/rat.rs` already uses overflow-free continued-fraction `compare(...)` (proved by regression test at `t = 40, m = 16`); all 12 remaining findings were fixed with regression tests in `crates/onto-core/tests/wave2_v60.rs` (including private `UnifiedEProcess` fields + getters, exact e-BH fixed-point shrink after conflict pruning, per-`new` bitemporal withdrawal, token-bounded currency inference, `Q|basis` protection without whole-doc bleed, quote-grounded bound parsing with local polarity/negation/waiver/scale/rate guards, exact `raw_fine` `Op::Quotient` on inverse verbatim FX, connected-component `clean_limits`, signed-currency/European-decimal `DraftFootprint`, and `Parallax` coverage deduplication).
  - **Wave 3** ([`docs/reviews/v60_neon_xhigh_review_w3.json`](../reviews/v60_neon_xhigh_review_w3.json), `agy-worker review`, 13 files, `227,431` tokens): **`0` P0 blockers, `0` P1 majors, `2` P2 findings** (singleton fast-path `replay_steps_rem` charging and `solve_component_tropical` `RequestMeter` bypass on exhausted search budget) — both fixed in `crates/onto-core/src/kernel/bridge.rs` and locked by regression test in `crates/onto-core/tests/v14_bridge.rs` (`7/7` PASS).

> **Reporting discipline:** Every verified gain AND every verified ceiling, protocol confound, or null result is reported side by side below. `gpt-6-luna` was excluded across all `v6.0` evaluations.

---

## 1. Executive Summary (`v4.1.0` → `v5.0 + v5.2` → `v6.0`, Production `fat LTO`)

| Dim | Benchmark / Gate | `v4.1.0-freeze` | `v5.0 + v5.2` (`fat LTO`) | **`v6.0` (`fat LTO`)** | Verified Delta & Honest Boundary |
|---|---|---:|---:|---:|---|
| **Build** | `fmt` · `clippy -D warnings` · `cargo test --release` | `561` passed (`0` fail) | `780` passed (`0` fail) | **`820` passed (`0` fail, `43` suites)** | Pure sync Rust 2024, `#![forbid(unsafe_code)]`, **13 direct workspace deps** (`0 B` manifest diff), `8` MCP tools |
| **V1** | Purity & Zero-Write (`G3`, `G4`, `I2`, `ro_zero_write`) | `G3 0/148` | `G3 0/148` · `G4 0/54` · `I2 0/395` · `ro=true` | **`G3 0/148` · `G4 0/54` · `I2 0/395` · `ro=true`** | 56-doc `c0_bal_parity = true`; `c0_gauge` moved `7 → 6` by eliminating 1 genuine `v4.1`/`v5.2` false positive between two explicitly `Q\|basis`-tagged PJM 2030 coal retirement scenarios (`s18` vs `s19`) |
| **V2** | `56-doc` `conserve` latency & `near` JSON | `507.2 ms` p50 (paired) · `near 1.03 MB` | `344.7 ms` (quiet) / `416.6 ms` (15×) · `near -59.3%` | **`371.2 ms` internal `--timing` (`449.9 ms` p50 vs `v4.1 507.2 ms` paired) · `near -59.3%` (`417 KB`)** | `Haystack-100` warm p50 **`336.4 ms`** (`p95 458.5 ms`, faster than `v5.2`'s `382.7 ms`); `1.13×` faster than `v4.1.0` even under concurrent benchmark load |
| **V3** | `OOS-v3.1` Parser Recovery (blind 24 docs) | `1,910` stored | `1,995` stored (`+85`) | **`1,995` stored (`+85` vs `v4.1`, `+265` vs `v4.0`)** | `0` regressions, `G3 = 0/24` |
| **V4** | `LedgerScale-v2` (24 positive + 30 negative) | — | `19/24` · `19/19 (100%)` · `0/30` FP | **`19/24` · `19/19 (100.0%)` · `0/30` FP** | `signed_stage_cv 6/6`, `basis_refinement 5/6`, `count_partition 4/6`, `transport_fx 4/6` (2 ungrounded non-quote FX rates rejected fail-closed under H2) |
| **V5-Small** | Small-Vault `onto align` (`UnifiedEProcess` + `SynchronousFamily`) | `applied = 0` on 8-doc | `applied = 0` on 8-doc (`-94%` decoy `yes`) | **Positive yield on 8-doc vaults (`2/2` real aliases applied, `cost0_identical = true`)** | Exact finite-sample `FDR <= alpha` proved by exhaustive enumeration (`2^10` optional-stopping `E[E_tau] = 1`, `2^6` 100%-correlated nulls, `2^8` independent nulls) + exact conflict-pruned e-BH shrink |
| **V6-RCT** | `vantage --complement` Controlled RCT (`P+V` vs `P`, identical 5-bullet rubric) | — | — | **Pooled (`Sonnet`+`Fable`, 80/80): `16W/19L/0T/5F (45.7%, p=0.736)` · `flash` `9W/8L (52.9%)`** | Eliminates `NOT CHECKED` spam `20/20`, lifts saturated `flash` drafter from `v5.0` `25.0%` (`2W/6L`) → **`52.9%` (`9W/8L`, `+27.9 pp`)** (`Fable` `5W/4L = 55.6%`, `Sonnet` `4W/4L = 50.0%`). **Honest ceiling:** overall small-corpus RCT remains at statistical parity (`p = 0.736`) |
| **V6-Legacy** | Legacy `V6` (`Vantage Δ` without 5-bullet rubric vs `Placebo` with rubric) | `19.2%` (`5W/21L`) | `43.8%` (`7W/9L` Sonnet) / `23.5%` (`4W/13L` Helium) | **`22.2%` (`4W/14L` Sonnet, `p=0.031`) · `30.0%` (`6W/14L` Helium `w2`, `+6.5 pp`)** | Exposes the legacy benchmark protocol confound (`+21.6 pp` jump when holding the 5-bullet checklist constant across both arms in `V6-RCT`) |
| **V7** | `onto deal` Suite 3 (3-family blind judge) | `14W/10L (p = 0.541)` | `23W/6L (79.3%, p = 0.0023)` | Unchanged (`deal.rs` untouched; all `v41_deal_equalizing_lens` tests PASS) | Inherited from `v5.0` (not re-run with LLM judges in `v6.0`) |
| **V8** | `WorldCode-3D` (40 violated + 40 clean + 40 near-miss) | `37.5%` (`15/40`) | `34/40 (85.0%)` · `0/80` FA | **`34/40 (85.0%)` · `Real 18/20` · `Pseudo 16/20` · `0/80` FA** | `0` regression (`T1 7/7`, `T4 7/7`, `T5 6/6`, `T2 6/7`, `T3 5/7`, `T6 3/6`) |
| **V8-Scale** | `WorldCode-3D-Scale` (12 × 60-doc, 50% pseudo) | — | `cf 7/12` (`Real 6/6`, `Pseudo 1/6`), `tip 0/12`, `viol 1/12`, `clean FA 0/12` | **`cf 12/12 (100.0%, Real 6/6 · Pseudo 6/6 · 0.0 pp gap)` · `tip 10/12 (83.3%)` · `viol 6/12 (50.0%)` · `clean FA 0/12`** | Massive jump across all three axes (`+41.7 pp` counterfactual, `+83.3 pp` tipping, `+41.7 pp` violation detection) with **zero false alarms** |
| **V9–V10** | `v5.2` Super-Kernel (`P1–P9`) | — | `88/88 (100.0%)` · `FP 0/44` · `FN 0/44` | **`88/88 (100.0%)` · `FP 0/44` · `FN 0/44` · `0.0 pp` gap** | Zero regression; all kernel unit & integration tests PASS |
| **V14** | Wave 3 Algebraic Frontier Kernels (`D1`, `D3`, `D4`, `RequestMeter`, Bridge) | — | — | **`48/48` exact oracle panels PASS · `0/32` mutated witnesses accepted per panel · `28/28` `v14_*` tests PASS** | `D1` Pairwise `CoprimeBase` + AM-GM (`6/6`), `D3` Exact 1D/2D Sensor Dual + 2-Copy Polytope Simplex (`9/9`), `D4` Parametric Tropical + Two Potentials (`7/7`), Frontier Bridge + `RequestMeter` (`7/7`) |

---

## 2. Detailed Wave Findings & Forensic Receipts

### 2.1 Wave 1: `V8-Scale` 60-Doc Coupled Multi-Facility Worlds (`d44cba6` + Review Hardening)
- **Before (`v5.2`):** `counterfactual_exact = 7/12` (`Real 6/6`, `Pseudo 1/6` — a `83.3 pp` pseudo-word collapse!), `tipping_exact = 0/12`, `violated_detected = 1/12`, `clean_FA = 0/12`.
- **After (`v6.0` production `fat LTO`, `eval_wc3d_scale_v60_final2.json`):**
  - **`counterfactual_exact = 12/12 (100.0%)`** — `Real 6/6`, `Pseudo 6/6`, **`0.0 pp` real-vs-pseudo gap**.
  - **`tipping_exact = 10/12 (83.3%)`** — exact SI tipping increments computed on consistent local connected components even when another period (e.g. `FY2027` forecasts) has unrelated conflicts.
  - **`violated_detected = 6/12 (50.0%)`** — `clean_FA = 0/12 (0.0%)`.
- **56-Doc PJM Cost-0 False-Positive Elimination (`shadow_report_v60_final2.json`):**
  - `v4.1.0` and `v5.2` reported `7` Cost-0 gauge conflicts on the 56-doc PJM vault; `v6.0` reports `6` (`c0_bal_parity = true`). Direct inspection of `ledger/events.jsonl` proved the dropped 7th conflict was a genuine `v4.1`/`v5.2` false positive between `st_01MASPZX6DP9B103CTD5B7KW4J_s18` (`Q|basis = without_additional_forecasted_retirements`, `38,288 MW` in 2030) and `s19` (`Q|basis = with_pjm_forecasted_generator_retirements_removed`, `26,464 MW` in 2030), which `v6.0` now separates cleanly via verbatim-grounded `Q|basis` healing.

### 2.2 Wave 2: `V6` Controlled RCT, `V5-SmallVault` Unified 3-Arm E-Process, and `D2 Core` Bitemporal `State::at(k, v)`
1. **`V6` `vantage --complement` Forensic Audit & Controlled RCT (`eval_v6_vantage_v6.py`, zero `luna`):**
   - Suppressing internal `NOT CHECKED` radar noise (`20/20` drafts), gating internal tipping points on explicit `--threshold` (fixing `flash__pharm1`), and deduplicating `Parallax` coverage on engaged drafts eliminated spam completely.
   - **Protocol Confound Proved Empirically:** In the legacy `V6` harness, `Placebo` received a 5-bullet structured audit rubric while `Vantage` received NO rubric and a false-reassurance message on silent vaults.
     - Legacy `V6` (`Sonnet 5.5`, 40/40): `4W/14L/0T/2F (22.2%, p = 0.031)`.
     - Controlled `V6-RCT` (`Placebo 5-bullet checklist + Vantage Δ` vs `Placebo 5-bullet checklist only`, 80/80 complete judgments):
       - **`Claude Sonnet 5.5` (40/40):** `7W/9L/0T/4F (43.8%, p = 0.804)` — `flash` `4W/4L (50.0%)`, `glm-5.4` `3W/5L (37.5%)`; on non-silent delta vaults `7W/7L (50.0%)` (`flash 4W/3L = 57.1%`).
       - **`Claude Fable 5.2` (40/40):** `9W/10L/0T/1F (47.4%, p = 1.0)` — `flash` `5W/4L (55.6%)`, `glm-5.4` `4W/6L (40.0%)`.
       - **Pooled (`Sonnet + Fable`, 80/80):** **`16W/19L/0T/5F (45.7%, p = 0.736)`** — saturated `flash` drafter rose from `v5.0` `2W/6L (25.0%)` to **`9W/8L (52.9%, +27.9 pp)`**, while `glm-5.4` scored `7W/11L (38.9%)`.
     - Note on `Helium` judge: `v60_w2` `Helium` legacy completed `40/40` (`6W/14L = 30.0%` vs `v5.0` `Helium` `4W/13L = 23.5%`, `+6.5 pp`). On `v60_final`, local AIS Chrome experienced transient `ActivePortReadError` (`26/40` RCT, `3/40` legacy), so `Helium` partial rows were excluded from the final pooled table and replaced with complete `40/40` `Fable 5.2` alongside `40/40` `Sonnet 5.5`.
2. **`V5-SmallVault` (`kernel/evalue_align/unified.rs` + `align.rs::apply_synchronous_evalue`):**
   - Exact 3-arm dyadic-rational supermartingale $E_t^{v6} = \frac{5}{8}\prod(1+X_s) + \frac{1}{4}\prod(1+X_s/2) + \frac{1}{8}\prod(1+X_s/4)$ stays strictly within checked `i128` through `40` steps ($8 \cdot 4^{40} = 2^{83} \ll 2^{127}-1$), handles ties (`×1`) with zero penalty, recovers from early losses (`W=11, L=1 => E > 10`), and enforces exact finite-sample `FDR <= alpha` even after mutual conflict pruning via e-BH fixed-point shrink.
   - Unlocks positive alignment yield (`2/2` real aliases applied, `cost0_identical = true`) on 8-doc vaults where batch Knockoff+ remained blocked (`applied = 0`).
3. **`D2 Core` Bitemporal `State::at(known_at, valid_at)` (`state.rs`):**
   - Zero future leakage, batch-reordering invariance after `known_at`, per-`new` supersession/withdrawal cancellation without orphaned future withdrawals hiding active supersessions, and strict `StockPoint` vs `FlowInterval` query discipline (refusing unsliced sub-interval or interior point evaluation of annual flows).

### 2.3 Wave 3: `V14` Algebraic Frontier Kernels (`2ec205d` + P2 Hardening)
Implemented by `gpt-6.3-astra` (`persistent`), independently verified by `Gemini 4 Neon xhigh` (`0` P0, `0` P1, `2/2` P2 fixed):
- **`RequestMeter` (`kernel/lin.rs`):** Shared `search_steps_rem`, `replay_steps_rem`, and `live_scratch_bytes` budget across all coupled solvers; exhaustion fails closed without upgrading partial solves to proofs.
- **`D1` Pairwise `CoprimeBase` + AM-GM (`kernel/sheaf_h1/coprime.rs`, `v14_d1.rs` 6/6):** Exact factorization-free multiplicative inconsistency certificates over arbitrary prime/composite positive rationals (tested on `10^9 + 7` vs `10^9 + 9`, refusing possible-zero cancellation) plus exact quadratic sum-product AM-GM witnesses ($S^2 < 4P$).
- **`D3` Exact 1D/2D Sensor Dual & 2-Copy Constrained Polytope Simplex (`kernel/zonotope_pi/sensor_dual.rs`, `v14_d3.rs` 9/9):** Exact optimal sensor-acquisition value certificates without approximate float LP solvers, rejecting `32/32` mutated witnesses.
- **`D4` Parametric Tropical & Two Potentials (`kernel/tropical/parametric.rs`, `v14_d4.rs` 7/7):** Exact critical common-margin $t^*$ over strict/non-strict difference constraints with independent two-potential certificate replay, preserving strictness (`0`-cycle infeasible when strict) without altering linear verdicts.
- **Additive Frontier Bridge (`kernel/bridge/frontier.rs` + `kernel/bridge.rs`, `v14_bridge.rs` 7/7):** Preserves `onto.kernel.world_solve.v1` compatibility (optional fields omitted when inactive) while exposing exact `amgm`, `coprime`, and `parametric_tropical` verified certificates.

---

## 3. Honest Remaining Ceilings (`v6.0`)

1. **Small-corpus `vantage --complement` (`V6-RCT` `45.7%` pooled, `p = 0.736`):** While `v6.0` eliminated `NOT CHECKED` spam (`20/20`) and lifted saturated `flash` drafts from `25.0% → 52.9%`, on 8-document corpora that already fit comfortably in a single LLM context window, adding deterministic delta bullets on top of a strong 5-bullet checklist yields statistical parity rather than a statistically significant win. Use `vantage --complement` for large multi-file vaults, numeric reconciliation, and saturated-draft conflict catches; do not expect large gains on tiny qualitative prose corpora.
2. **`V8-Scale` violation recall (`6/12`) & tipping (`10/12`):** Counterfactual exactness reached `12/12 (100%)` and tipping `10/12 (83.3%)` with `0/12` clean FA, while `6/12` violated 60-doc multi-facility worlds (mostly unextracted FX rates or implicit multi-doc schema mismatches where strict H2 refuses ungrounded inference) remain undetected rather than risking false alarms.
3. **Evaluation scope:** `V6-RCT` and `V6-Legacy` used blind cross-family LLM judges (`Sonnet 5.5` and `Fable 5.2`, zero `luna`) rather than human domain-expert grading; `V8-Scale` and `V14` used sealed controlled/algebraic benchmark suites alongside real multi-doc vaults (`V1–V5`, 56-doc PJM).
