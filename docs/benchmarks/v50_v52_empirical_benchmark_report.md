# `open-onto v5.0 + v5.2` Empirical Benchmark & Falsification Report (`V1–V10`)

- **Scope:** Unified `open-onto v5.0` (Wave A read-only zero-write & `near` compression, Wave B `Owners` + `listing()` + `role` + `LedgerScale-v2` + `WorldCode-3D`, Wave C `WorldProgram` + `predict` + `complex` + upgraded `vantage.rs`), `v5.2` Super-Kernel (`onto_core::kernel` `P1–P9`), and `v5.2-cli` (`onto world solve` + MCP `onto_sim { action: "world", mode: "solve" }`).
- **Hard Invariants Verified:** Pure sync Rust 2024, `#![forbid(unsafe_code)]`, `Cargo.toml`/`Cargo.lock` 0-byte diff vs frozen `v4.1.0` (**14 frozen external crates**, 0 new dependencies), strictly **8 MCP tools** in `g3`, **0 hardcoded domain literals** across all of `crates/onto-core/src/**`, strictly read-only zero-write on all inspection commands (`ro_zero_write = true`), `cargo fmt --all -- --check` PASS, `cargo clippy --workspace --all-targets --locked -- -D warnings` PASS (`0` warnings), **`780` passed / `0` failed** (`+219` tests vs `v4.1.0`'s `561`).
- **Independent Cross-Vendor Adversarial Reviews:** `Gemini 4 Neon xhigh` (`6` `v5.0` blockers + `5` `v5.2-cli` blockers + `0` `v5.2` Super-Kernel blockers) and `Claude Fable 5.2 xhigh` (all 83 files read directly: `1` `v5.0` blocker + `0` `v5.2` Super-Kernel blockers). All `12/12` confirmed blockers were resolved with regression tests ([`docs/reviews/v50_v52_neon_and_fable52_code_review.md`](../reviews/v50_v52_neon_and_fable52_code_review.md)).

> **Reporting discipline:** Every verified gain AND every verified ceiling or negative result is published side by side below. No metric was re-run after unblinding or selectively omitted.

---

## 1. Executive Summary (`V1–V10` Verified on `Cargo.toml` `fat LTO` Release Binary)

| Dim | Benchmark / Gate | `v4.1.0-freeze` | **`v5.0 + v5.2` (`fat LTO`)** | Delta & Honest Boundary |
|---|---|---:|---:|---|
| **V1** | Purity & Zero-Write Gates (`G3`, `G4`, `I1`, `I2`) | `G3 0/148`, `I1/I2` clean | **`G3 0/148` · `G4 0/54` · `I2 0/395` · `I1` Cost-0 parity `true` · `ro_zero_write = true`** | Zero single-doc noise, zero twin drift, zero unmasked digit leaks, zero disk writes on read-only commands |
| **V2** | `56-doc` 3-lineage `conserve --json` latency & payload | `423.96 ms` p50 (7× quiet) / `538.8 ms` (15× warm) · `near 1.03 MB` | **`344.71 ms` p50** (7× quiet, range `281.4–382.0 ms`) / **`416.6 ms`** (15× warm) · **`near -59.3%`** (`417 KB`) · total JSON **`-46.7%`** | **`1.23–1.29×` faster** than `v4.1.0`; `balance_ms` cut `9.8×` (`528.7 → 53.9 ms`); `Haystack-100` warm `conserve` p50 **`382.7 ms`** (`p95 432.6 ms`). **Trade-off:** `56doc vantage --json` is `+23.6%` (`629.8 vs 509.7 ms`, JSON `-26.3%`) due to Wave C program compilation |
| **V3** | `OOS-v3.1` Parser Recovery (blind 24 docs) | `1,910` stored (`v4.0: 1,730`) | **`1,995` stored (`+85` vs `v4.1`, `+265` vs `v4.0`)** | `0` regressions, `G3 = 0/24` noise |
| **V4** | `LedgerScale-v2` (24 positive + 30 negative vaults) | — | **`19/24` checked · `19/19 (100.0%)` verdict accuracy · `0/30` FP** | `signed_stage_cv 6/6`, `basis_refinement 5/6`, `count_partition 4/6`, `transport_fx 4/6`; `negative_c0_fp = 0/30` |
| **V5** | Value-Masked Knockoff+ `onto align` | OOS `203` tasks, `49` decoy `yes`, `0` applied | OOS **`58` tasks (`3.5×` leaner)**, **`3` decoy `yes` (`-94%`)**; 56-doc `395/395` tasks, **`0/395` `I2` leaks**, `163` uncalibrated merges blocked | `hard_decoy_audit_passed = true`, `cost0_identical = true`. **Ceiling:** small 8-doc vaults still yield `applied = 0` under batch Knockoff+ |
| **V6** | `vantage --complement` (10 vaults × 2 drafters, PV/VP swapped Sonnet judge) | `19.2%` (`5W/21L`, `p = 0.0025`) | **`43.8%` (`7W/9L/2T/2F`, `+24.6 pp`)** | **Split by drafter saturation:** wins **`5W/3L (62.5%)`** on concise `glm-5.4` drafts (`bio1, anti1, therm1, cust1, grid1`), **loses `2W/6L`** on already-saturated 3–4 KB `flash` drafts |
| **V7** | `onto deal` Suite 3 (3-family pooled blind judge) | `A3 vs A2: 14W/10L (p = 0.541)` | **`A3p vs A2: 23W/6L (79.3%, exact two-sided p = 0.0023)`** | Sonnet `12W/1L (p = 0.0034)`, Helium `9W/3L`, Luna `2W/2L`; diversity `A3p 0.9226 > A2 0.9173 > D0 0.8505 (+7.21 pp)` |
| **V8** | `WorldCode-3D` (40 real/pseudo worlds + 40 clean + 40 near-miss) | `37.5%` (`15/40`) | **`34/40 (85.0%, +47.5 pp)`** · `Real 18/20 (90%)` · `Pseudo 16/20 (80%)` · **`0/40` clean FA · `0/40` near-miss FA** | `T1_transport 7/7`, `T4_aggregation 7/7`, `T5_alias 6/6`, `T2_stage 6/7`, `T3_signed_flow 5/7`, `T6_provenance 3/6` (strict `Stock != Flow` & `net_of` soundness after Neon B6) |
| **V8-Scale** | `WorldCode-3D-Scale` (12 × 60-doc multi-facility, 50% pseudo) | — | Clean `FY2026` FA **`0/12`**, cert replay **`12/12 (100%)`**, SI counterfactual **`7/12` (`Real 6/6 = 100%`, `Pseudo 1/6`)** | **Honest scaling ceiling:** single-pass `conserve` scored **`0/12`** on 18-voucher mixed-FX + credit-note sums & free-text covenant tipping (`>= threshold`), motivating `v5.2` Super-Kernel & `v6.0` |
| **V9–V10** | `v5.2` Super-Kernel (`P1–P9`, 5 proof suites) | — | **`88/88 (100.0%)`** · `FP 0/44` · `FN 0/44` · **`0.0 pp`** real-vs-pseudo gap | Median wall **`152 µs – 3,430 µs`** (up to `179,000×` faster than `L0` LLM baseline), exact `i128/i128` checked rationals with independent proof replay |

---

## 2. `v5.2-cli` Coupled World Solver (`onto world solve` & MCP `onto_sim`)

`crates/onto-core/src/kernel/bridge.rs` compiles any pinned read-only `WorldProgram` into connected components and executes five independently verified `v5.2` proof kernels:

1. **Dulmage–Mendelsohn Structural Decomposition (`dm_decomp`):** Classifies variables/equations into `over`, `well` (with simultaneous SCC count), and `under` blocks while pinning interval-observed readings so `blind_spots` and `recommended_sensors` identify genuinely unmeasured variables. Verified by König matching-cover replay.
2. **Exact Rational Farkas Repair & Minimum Cardinality (`farkas_repair`):** Solves weighted `L1` minimum observation repair (`minimum_l1` + `verify_l1`), minimum-edit-count repair (`minimum_cardinality` + `verify_cardinality`), or emits an irreducible `Farkas` ray (`y^T A = 0, y^T b = -1`) when fixed laws contradict.
3. **Inclusion-Minimal Origin MUS (`origin_mus`):** Lowers CNF provenance (`Why::Any` across corroborating sources of one statement, `Why::All` across distinct required licensing statements; strictly `Stance::Supports` only) to certify the minimal conflicting origin set and verify one feasible omission point per root.
4. **Cellular Sheaf `H^1` (`sheaf_h1`):** Normalizes scaled 2-term difference equalities and anchored unary equalities, certifying `H^1` holonomy cycles, additive duals, and exact single-edge repairs (`subset_consistent` whenever non-difference rows exist).
5. **Tropical Min-Plus Constraint Analysis (`tropical`):** Detects impossible difference/bound chains with verified negative-mean critical cycles and full multi-origin attribution (`subset_feasible` whenever 3+ term rows exist).

- **Live end-to-end verification:**
  - 4-doc stock-flow conflict fixture (`v52_world_solve.rs`): detects exact SI rounding-aware gap `100,800,000,000 J` (`28 MWh` beyond `4 × 0.5 MWh` half-ULP slack), `min_cardinality = 1`, `origin_mus = ["doc_close", "doc_in", "doc_open", "doc_out"]` with 4 verified omission witnesses, `blind_spots = 0`, MCP `g3` strictly 8 tools, and 0 disk writes.
  - Real 56-doc multi-lineage vault (`1,177` variables, `2,366` constraints): completes read-only with `all_proofs_verified = true`, surfacing 7 exact rational conflicts with verified Farkas edits, MUS origins, and Tropical cycles.

---

## 3. Open Empirical Ceilings Slated for `v6.0`

1. **`V8-Scale` 60-doc coupled vouchers & free-text covenants (`0/12` violation, `0/12` tipping, `1/6` pseudo counterfactual):** Lifting multi-hop FX + signed credit-note partitions, explicit header alias declarations amidst shared-acronym sibling distractors, free-text `>=`/`<=` covenants, and `kr_en_struct` Korean/English magnitudes directly into `WorldProgram` + `v5.2` Super-Kernel.
2. **Saturated frontier drafters in `vantage --complement` (`2W/6L` on 3–4 KB `flash` drafts):** Replacing surface reminders on rich drafts with silence-gated coupled kernel proofs (`Farkas MUS`, `Sheaf H^1`, `DM` blind-spot sensors, `Tropical` chains).
3. **Small-vault `onto align` auto-apply yield (`applied = 0` on 8-doc vaults):** Wiring `kernel::evalue_align` (`P7`) anytime-valid E-values and `kernel::dream_lib` (`P9`) calibration into `align.rs` while preserving `I1`/`I2`.
4. **Real unstructured public filings + human blind grading:** Benchmarking on live messy DART/SEC/clinical PDFs alongside human blind evaluation beyond cross-family LLM judges.
