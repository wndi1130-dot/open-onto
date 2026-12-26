# `open-onto v3.0.0` — Converged Master Specification: Active Evidence Conservation

**Synthesized from 3-way independent frontier dialectics** (`Opus 5.6`, `Fable 5.2`, `Astra 6.3`) **and pre-build empirical falsification over 4 heterogeneous model lineages (`DeepSeek 1214`, `GLM-5.4`, `Qwen 3.8`, `GPT-6-Luna`) across 56 primary documents (5,321 census anchors) + 240 Planted-Mutation Twin probes.**

---

## 1. Pre-Build Empirical Gate Verdicts (What Survived vs. What Was Killed)

| Mechanism / Prediction | Empirical Measurement (`[V]`) | Verdict |
|---|---|---|
| **Plumbing Fixes (`P4` Denominator Blindness)** | Old `v2.0` prompt real-denominator rate: `DeepSeek 4.6%`, `GLM 7.6%`, `Qwen 2.4%`, `Luna 0.0%`. Adding explicit `per` + `cue` jumped `DeepSeek 1214` (`195/195`) to **`80.5%` (`574/713`, `17.5×` jump)**! | **SHIP (Core)** |
| **Target-Decoy Unlabeled Calibration (`O3`)** | Loose token match had `30–47%` same-sentence decoy false-pass. Explicit clause `cue` achieved **`78.0%` exact match vs. `0.93%` (`α = 0.0093`) decoy rate (`84:1` signal/decoy)**! | **SHIP (Core)** |
| **World Gauge Cohomology (`T2` / `P7`, $\beta_1 = |E|-|V|+c$)** | Ratio edges from explicit `per` jumped `β₁` from `251` to **`513` (`Δβ₁ = +262`, 17× above `>=15` gate)** with `555` ratio edges. | **SHIP (Core)** |
| **Planted-Mutation Twins (`twins.rs`, Fable 5.2)** | Unlabeled counterfactual interventions (`scale_1000x`, `unit_family`, `period_shift`, `sign_flip`) + Placebos discovered the **Stability–Sensitivity Paradox**: `Qwen 3.8` had highest placebo stability (`0.720`) yet lowest mutation sensitivity (`59.1%`, `%→pp = 20.0%`), whereas `DeepSeek 1214` (`82.5%`, `scale=100%`) & `GLM-5.4` (`77.4%`, `scale=90%`) read text changes. Also exposed universal **`period_shift` rubber-stamping (`60–64%`)** across all 3 lineages! | **SHIP (Core)** |
| **Zero-Hardcoding Residue (`O4` / `P3`, `WilsonLower`)** | Leave-One-Lineage-Out AUC without labels/wordlists: `basis 0.699`, `metric 0.677`, `period 0.663`; low-fill `net_of` (`0.590`) proved `NOT OBSERVABLE` refusal is mandatory. | **SHIP (Core)** |
| **Multi-Lineage Correlation (`L5`) & Semilattice** | 3-lineage `mean_rho = 0.555` (`n_eff = 1.42`); `DeepSeek + GLM-5.4` is the lowest-correlation high-reliability pair (`ρ = 0.503`), adding `+366` verified census anchors (`+6.9pp`). | **SHIP (Belnap + Semilattice)** |
| **Observer Cohomology ($H^1_{\text{obs}}$) & Raw Split `S(a)` (`P2`)** | Proved $H^1_{\text{obs}} \equiv 0$ identically (`T1`); raw anchor split `S(a)` scored `AUC = 0.551` vs `sent_len` `0.617` (`-0.066` loss). | **KILLED** |
| **Capture-Recapture Unseen Bound (`O7` / `P5`)** | `47/47` valid (`100%`), yet `pooled bound/truth = 0.027 < 0.10` kill gate; superseded by exact `O1` Document Census. | **KILLED** |
| **Vague Simpson Absence Alerts & Single-Quote Submodularity** | Replaced by `N1/N2/N3` Proof-of-Necessity Holes (`complement_rate`, Convex Hull Violation) and Complete-Bundle Submodular Compilation (`O8` + `O9` Discharge). | **REPLACED** |

---

## 2. The Three Double-Entry Conservation Laws + Active Intervention

1. **Text Conservation (`Census = Typed + Residue`):**
   - `O1` Model-free numeric anchor census (`units::extract_measures_spanned` + clause splitting).
   - `O2` Clause-level witness grading (`Absent | Remote | Local | Discriminating`) + Belnap 4-value attribution `{Silent, Held, Contested, Quarantined}` over order-invariant witness sets (Ledger `v4` `ObservationBlock` + `span_hash`).
   - `O3` Target-Decoy unlabeled false-share calibration (`alpha_doc`, `alpha_sent`).
   - `O4` Zero-hardcoding `WilsonLower(n_tf, n_t) - b_f` Residue detector + `NOT OBSERVABLE` guard.
2. **Relation Conservation (`Legs = Filled + Necessary Holes`):**
   - `T2` World Gauge Cohomology (`gauge_conflict`: Bellman-Ford negative-cycle detection over $\ln(x_v/x_u)$ interval ratio/growth edges + exact `β₁ = |E| - |V| + c`).
   - `N1/N2/N3` Necessary Holes: 1-missing-leg closure with pre-committed interval, Convex Hull Violation ($R \notin [\min r_i, \max r_i]$), and exact Simpson `complement_rate(whole, share, part)` interval arithmetic.
   - Wired v2.0 conservation kernels (`tarski_tighten`, `audit_stock_flow_bridge`, `audit_simpson_mix_shift`) + strict `NOT CHECKED` vs `PASS` distinction in `lens.rs`.
3. **Output Conservation (`Compiled Bundles = Discharged + Undischarged`):**
   - `O8` Complete-Bundle Submodular Compiler (`>= 50%` budget reserved for query relevance `--ppr`, greedy-by-density vs best-single-bundle `>= 0.316` guarantee + instance-specific upper-bound ratio).
   - `O9` Deterministic Draft Discharge Check verifying each compiled crux bundle's both values + unit + separating qualifier appear in the draft; emits exact undischarged list for targeted Pass-2.
4. **Active Counterfactual Intervention (`twins.rs` — Planted-Mutation Twins):**
   - Type-isolated `TwinWindow` (zero path to `Event`; ledger byte-identity enforced by type system & tests).
   - Closed deterministic operators: `Scale1000x`, `UnitFamily`, `PeriodShift`, `SignFlip`, `CaveatDrop`, `Placebo`.
   - Computes unlabeled `R[model, operator]`, placebo stability `S[model]`, rubber-stamp passage flags, and draft decorative-citation checks.

---

## 3. Performance, Compatibility & Safety Invariants

- **Zero new external crates** (frozen `Cargo.toml` / `Cargo.lock`), **`#![forbid(unsafe_code)]`** across all 4 crates, Rust 2024.
- **Backward compatibility:** Ledger `v4` replays `v1..v3` identically (`ledger_v1.jsonl`, `ledger_v2.jsonl`, all 281 existing tests pass unchanged); SQLite cache bumped cleanly to schema `7`.
- **`N = 5,000` `crux` speedup:** Replace unmemoized 4-hop DFS in `crux::from_findings` with exact 4-hop **2-bit sign-reachability DP** (`3,755 ms → < 200 ms`, `>= 15×` speedup).
- **MCP `g3` invariant:** Strictly **8 tools** preserved (`onto_view`, `onto_drill`, `onto_compare`, `onto_branches`, `onto_crux`, `onto_sim`, `onto_propose`, `onto_verify`), extended via additive optional parameters only.
- **Balance enforcement:** `census = typed + untyped`, `legs = filled + holes`, and `compiled = discharged + undischarged` are checked before returning reports (`Err` on mismatch).
