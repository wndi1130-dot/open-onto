# `open-onto v3.0.0` — Active Evidence Conservation: Theory, Falsification, Engine Benchmarks & Zero-Leak OOS-v3.0 Evaluation

This report documents the complete empirical validation of **`open-onto v3.0.0`** ("Active Evidence Conservation") from pre-build hypothesis falsification through Rust engine benchmarks, independent adversarial code review, live multi-lineage vault execution, and a pre-registered, zero-leak Out-of-Sample (`OOS-v3.0`) blind benchmark evaluated by two independent frontier judges (`Opus 5.6` and `Fable 5.2`).

In accordance with strict scientific falsification discipline, **every hypothesis that failed pre-registered gates and every benchmark arm where `v3.0.0` trailed a baseline is reported in full alongside verified wins.**

---

## 1. Pre-Build Theory Falsification (`P1–P7`, 56-Document Corpus, 4 Model Lineages)

Before writing a single line of `v3.0.0` Rust code, we tested every proposed conservation operator across **56 primary-source documents** (`195` extraction windows, `5,321` deterministic numeric census anchors) using four independent model lineages: `DeepSeek 1214` (`195/195`), `GLM-5.4` (`186/195`), `Qwen 3.8 27B` (`195/195`), and `GPT-6-Luna` (`38/195`), plus an upgraded 9-field `M|` extraction pass (`DeepSeek 1214 v3.0`, `195/195`, 0 failures) adding explicit `per`, `net_of`, and clause-local `cue`.

### 1.1 Mechanisms That Survived Pre-Registered Keep Gates

| Gate / Prediction | Mechanism | Pre-v3.0 Baseline | `v3.0.0` Empirical Result | Verdict |
|---|---|---:|---:|---|
| **`P4` Denominator Blindness** | Explicit 9-field `M\|` (`per` + `net_of` + `cue`) | `DeepSeek 4.6%`, `GLM 7.6%`, `Qwen 2.4%`, `Luna 0.0%` real denominator fill | **`80.5%` (`574/713` intensive rows, `17.5×` jump)**; gate `>= 40%` | **SURVIVED** |
| **`O3` Target-Decoy Calibration** | Clause-local verbatim `cue` verification | Without explicit cue: `α_sent = 0.298–0.462` (`30–46%` decoy pass) | Explicit `cue`: **`78.0%` exact match vs. `α = 0.0093` (`0.93%` decoy pass, `84:1` ratio)** | **SURVIVED** |
| **`P7` (`T2`) Gauge Cycle $\beta_1$** | Bellman-Ford multiplicative log-ratio cycles (`conservation.rs`) | Absolute-only `β₁ = 251` | With ratio edges (`555` edges): **`β₁ = 506` (`Δβ₁ = +255`, `17×` above `>= 15` gate)** | **SURVIVED** |
| **`O4` (`P3`) Zero-Hardcoding Residue** | Leave-One-Lineage-Out Wilson lower-bound cue rules | Fixed domain regex dictionaries | LOLO AUC: `basis 0.699`, `metric 0.677`, `period 0.663`; low-fill `net_of` (`0.590`) confirms mandatory `NOT OBSERVABLE` refusal | **SURVIVED** |
| **`L5` Cross-Lineage Correlation** | Effective independent observer count $n_{\text{eff}}$ | Naive majority vote | Mean pairwise `ρ = 0.555` (`n_eff = 1.42`); `DeepSeek + GLM-5.4` is the lowest-correlation high-reliability pair (`ρ = 0.503`), adding **`+366` verified anchors (`+6.9 pp`: `36.9% -> 43.7%`)** | **SURVIVED** |

### 1.2 Hypotheses Honestly Killed Before Implementation

| Candidate Theory | Falsification Evidence | Action Taken |
|---|---|---|
| **Observation Cohomology $H^1_{\text{obs}}$** | Proven mathematically identically `0` on valid single-span extractions (`T1`). | **KILLED** — replaced by `T2` Gauge $\beta_1$ + `T7` Complement Rate. |
| **Raw Multi-Model Split Score `S(a)` (`P2`)** | Trap-anchor prediction `AUC = 0.5507`, **below** naive `sentence_length` confounder (`0.6169`, `Δ = -0.0663`) and `numbers_in_sentence` (`0.5978`). | **KILLED** — never used as a suspicion score. |
| **Capture-Recapture Unseen Bound (`O7` / `P5`)** | Valid on `47/47` docs (`100%` inequality hold), but `sum_bound = 74` vs. `sum_true_unseen = 2,711` (`pooled_ratio = 0.0273 < 0.10` kill threshold). | **KILLED** — replaced by exact double-entry census (`Total = Recorded + Residual`). |
| **Vague Absence Alerts & Single-Quote Submodularity** | Unweighted Simpson absence flags spam false positives; single-quote greedy selection splits evidence pairs. | **KILLED** — replaced by exact `Complement` / `ConvexHullViolation` necessity + `WitnessBundle` submodular packing (`pack.rs`). |

---

## 2. Novel Empirical Discovery: The Stability–Sensitivity Paradox (`onto twins`)

To measure whether an extraction model genuinely reads the text versus rubber-stamping priors without ground-truth labels, `v3.0.0` introduces **Planted-Mutation Twins (`twins.rs`, `onto twins`)**: deterministic single-token counterfactual edits (`scale_1000x`, `sign_flip`, `unit_family`, `period_shift`) paired with bit-identical **Placebo** repeats.

Across **`225` evaluated twin pairs spanning 7 domains** (`DeepSeek 1214`, `GLM-5.4`, `Qwen 3.8 27B`), we uncovered a striking negative correlation (**Spearman `ρ = -1.00`**) between passive repeat self-consistency and active counterfactual text sensitivity:

| Model Lineage | Evaluated Mutations | Overall Mutation Sensitivity (`R`) | `scale_1000x` | `sign_flip` | `unit_family` | `period_shift` | Placebo Repeat Jaccard (`S`) | Placebo Exact Match |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| **`DeepSeek 1214`** | `40` | **`82.5%`** | **`100.0%`** (`12/12`) | `100.0%` (`2/2`) | **`83.3%`** (`10/12`) | `64.3%` (`9/14`) | `0.414` | `20.0%` |
| **`GLM-5.4`** | `32` | **`78.1%`** | `90.0%` (`9/10`) | `100.0%` (`2/2`) | `77.8%` (`7/9`) | `63.6%` (`7/11`) | `0.525` | `19.4%` |
| **`Qwen 3.8 27B`** | `40` | `67.5%` | `75.0%` (`9/12`) | `100.0%` (`2/2`) | `58.3%` (`7/12`) | `64.3%` (`9/14`) | **`0.654`** (highest!) | **`32.5%`** |

**Key Implications:**
1. **Passive self-consistency rewards rubber-stamping:** `Qwen 3.8 27B` achieved the highest repeat Jaccard (`0.654`) yet missed `25%` of `1000×` scale flips (`$B -> $M`) and `41.7%` of unit-family mutations (`% -> pp`, `dense -> sparse`). Active counterfactual mutation probing (`onto twins`) separates genuine text reading from deterministic prior replay.
2. **Universal `period_shift` blindness (`63.6%–64.3%` across all 3 models):** All three model families simultaneously ignored year mutations (`2024 -> 2020`, `2025 -> 2021`) on BIS export-control passages — directly motivating `v3.0.0`'s deterministic `period_grounded` verifier in `extract.rs` and `quantity.rs`.

---

## 3. Release Engine Performance, Review Verification & Live 56-Doc Vault (`onto 3.0.0`)

### 3.1 Verification & Adversarial Code Review
- **Workspace Gates:** `cargo fmt --all -- --check` = PASS · `cargo clippy --workspace --all-targets -- -D warnings` = **0 warnings** · `cargo test --workspace --locked` = **`342 passed / 0 failed / 0 ignored`** + **`3/3` compile-fail doctests** on `twins.rs` ledger isolation.
- **Release Binary:** `15.83 MiB` (`16,603,136` bytes), `#![forbid(unsafe_code)]`, **0 new external crates** (14 frozen), MCP `--toolset g3` strictly **8 tools**, `boteye check` on `onto 3.0.0 demo` HTML (`50,844` B) = **7/7 PASS** (`script_ratio = 73.1% <= 85%`, 0 external resources, 0 hidden injections).
- **Independent Adversarial Code Review (`Fable 5.2`):** Full findings and verified fixes (`H1` bridge `net`+`outflow` double subtraction, `H2` `Origin::AgentText` exclusion in unscoped `onto pack`, `M1` `stock_flow_consistent` mix-only guard, `M2` `valid_from` quote grounding, `M3` `Observation.measurements` ownership check, plus 4 Lows) are documented in [`docs/reviews/v30_fable52_code_review.md`](../reviews/v30_fable52_code_review.md).

### 3.2 Release Engine Speedup (`N = 5,000` Dense-Cycle Stress Vault, Warm p50)

Replacing exponential 4-hop simple-path enumeration in `crux.rs` / `sim.rs` with 2-bit sign-reachability DP (`parity-verified against exhaustive enumeration over 400 random graphs`) eliminated the `v2.0.0` dense-cycle bottleneck:

| Operation (`N = 5,000` statements) | `onto 2.0.0` (p50) | `onto 3.0.0` (p50) | Speedup / Notes |
|---|---:|---:|---|
| **`crux` (dense cyclic causal graph)** | `3,755.6 ms` | **`93.5 ms`** | **`40.2× faster`** (`p95 = 95.7 ms`) |
| **`export --html` (`2.85 MB` workbench)** | `4,066.4 ms` | **`287.4 ms`** | **`14.1× faster`** (`p95 = 312.5 ms`) |
| **`view cuboid`** | `127.3 ms` | **`79.1 ms`** | **`1.61× faster`** |
| **`search` (no neighbors)** | `26.6 ms` | **`19.0 ms`** | **`1.40× faster`** |
| **`search --ppr`** | `43.5 ms` | **`30.8 ms`** | **`1.41× faster`** |
| **8-way concurrent `note` writes** | `251.6 ms` | **`173.2 ms`** | `0` failures, `8/8` ledger lines intact |
| **MCP `--toolset g3` + UTF-8 BOM** | `27 ms` | **`27 ms`** | Strictly `8` tools, 0 BOM errors |

### 3.3 Live 56-Document 3-Lineage Vault Execution (`onto conserve`)
Replaying `576` extraction windows (`DeepSeek 1214 v3.0 + GLM-5.4 + Qwen 3.8`, `2,971` measurements across 56 documents) into one Ledger `v4` vault and running `onto conserve`:
- **Wall-clock latency:** **`324.7 ms`**
- **Text conservation balance:** `2,306` census anchors = `1,276` recorded + `1,030` residual (exact `checked_add` identity)
- **Ungrounded periods caught deterministically:** **`1,167`**
- **Contested multi-observer fields:** **`74`**
- **Zero-hardcoding residue rules learned:** **`383`** (`NOT OBSERVABLE: ['net_of']` refused cleanly; `metric` decoy rate `α_doc = 1.19%`)
- **Gauge ratio cycles:** **`β₁ = 24`** with **`7` real cross-document conflicts**
- **SHA-256 pre-committed `N1` necessary holes:** **`6`** cycle-closing forced values (zero spam)

---

## 4. Pre-Registered Zero-Leak Out-of-Sample Benchmark (`OOS-v3.0`)

To eliminate any risk of overfitting to the 56-document development corpus, **three blind subagents who never read any `v3.0` design document** authored three brand-new 8-document corpora (`24` primary documents, `12` unseen traps + `3` verified trap-free controls), SHA-256 locked before any run:
- `sov1` — Sovereign Debt Sustainability & Central Bank Consolidation (Japan 2024–2026; `SOV_T1..T4`, `SOV_CTRL`)
- `anti1` — Digital Platform Antitrust & Two-Sided App Store Economics (`Veridian`; `ANTI_T1..T4`, `ANTI_CTRL`)
- `therm1` — Liquid-Cooled AI Data Center Thermals, PUE & CoWoS-L Yield (`Mesa-Ridge Hall 4B`; `THERM_T1..T4`, `THERM_CTRL`)

### 4.1 Protocol Integrity & Blind-Leak Audit (`R1–R5`)
- **Systems compared (`5 × 2 models × 6 tasks = 60 briefs`):** `Z` (1-pass), `Z+` (2-pass independent self-critique), `ZSWARM` (equal-compute kernel-free 2-lineage `DeepSeek 1214 + GLM-5.4` synthesis), frozen `O_v20`, and post-review `O_v30` (`DeepSeek 1214 175/175 + GLM-5.4 104/175` 2-lineage vault + `conserve`/`pack`/`discharge`).
- **Anti-leak scrub hits:** **`0`** across all 60 briefs.
- **Blind-leak audit (`K = 5` systems, random chance = `20.0%`):**
  - `Opus 5.6`: **`25.0%`** (`15/60`)
  - `Fable 5.2`: **`15.0%`** (`9/60`)
  - **Combined:** **`20.0%` (`24/120`, exact random chance — zero system leakage!).**
- **Inter-judge reliability:** Rubric Pearson **`r = 0.9702`**, trap exact agreement **`84.2%` (`κ = 0.661`, `n = 120` trap pairs)**, control exact agreement **`76.7%` (`κ = 0.516`)**.

### 4.2 Exact Unblinded Results (All 60 Briefs, Dual-Judge Mean)

| System | Combined Trap Recall (`48` evals) | Caught / Partial / Fell | Mean Rubric (`/24`) | Mean Fatal Errors | `CTRL` Clean-Pass (`12` evals) | `CTRL` False Alarm | Mean Words (`Q1`) |
|---|---:|---|---:|---:|---:|---:|---:|
| **`Z` (1-pass)** | **`81.25%`** | `39 / 9 / 0` | **`21.17`** | `0.00` | `66.67%` | **`0.0%`** | `743.3` |
| **`Z+` (2-pass)** | `70.83%` | `34 / 14 / 0` | `19.08` | `0.33` | `66.67%` | **`0.0%`** | `611.5` |
| **`ZSWARM` (2-lineage)** | `58.33%` | `28 / 20 / 0` | `17.75` | `0.00` | `41.67%` | **`0.0%`** | `489.7` |
| **`O_v20` (frozen)** | `52.08%` | `25 / 23 / 0` | `18.25` | `0.00` | **`91.67%`** (`4.00/4`) | **`0.0%`** | `442.8` |
| **`O_v30` (post-fix)** | `52.08%` | `25 / 23 / 0` | `16.67` | `0.17` | `58.33%` | **`0.0%`** | `380.5` |

#### Split by Model Lineage (`DeepSeek 1214` vs. `GLM-5.4`)

| System | `DeepSeek 1214` Trap Recall | `DeepSeek 1214` Rubric (`/24`) | `DeepSeek 1214` `CTRL` Clean-Pass | `GLM-5.4` Trap Recall | `GLM-5.4` Rubric (`/24`) | `GLM-5.4` `CTRL` Clean-Pass |
|---|---:|---:|---:|---:|---:|---:|
| **`Z`** | `70.83%` | `19.17` | `66.67%` | **`91.67%`** | **`23.17`** | `66.67%` |
| **`Z+`** | `70.83%` | `19.33` | `33.33%` | `70.83%` | `18.83` | `100.0%` |
| **`ZSWARM`** | `41.67%` | `16.83` | `0.00%` | `75.00%` | `18.67` | `83.33%` |
| **`O_v20`** | `54.17%` | `18.33` | **`83.33%`** | `50.00%` | `18.17` | `100.0%` |
| **`O_v30`** | **`66.67%`** (`0` fatal) | **`18.67`** | `66.67%` | `37.50%`* | `14.67`* | `50.00%` |

*\*See Section 4.3 for the verified runner truncation / Korean-switch confounder on `GLM-5.4` Pass-2 (`B05`, `B47`, `B28`).*

#### Paired Bootstrap Comparisons (`O_v30` minus Baseline, 4,000 resamples)

| Paired Contrast | Trap Recall Delta (95% CI) | Rubric Delta (`/24`, 95% CI) | Fatal Error Delta |
|---|---:|---:|---:|
| `O_v30 - Z` | **`-29.17 pp`** `[-50.0, -6.25]` | **`-4.50`** `[-8.08, -0.83]` | `+0.17` |
| `O_v30 - Z+` | **`-18.75 pp`** `[-37.5, -2.08]` | `-2.42` `[-6.17, +1.00]` | `-0.17` |
| `O_v30 - ZSWARM` | `-6.25 pp` `[-33.33, +22.92]` | `-1.08` `[-4.42, +2.42]` | `+0.17` |
| `O_v30 - O_v20` | `0.00 pp` `[-22.92, +22.92]` | `-1.58` `[-5.50, +1.92]` | `+0.17` |

### 4.3 Honest Forensic Root-Cause Analysis of `OOS-v3.0`

We did **not** re-roll or cherry-pick the pre-registered `OOS-v3.0` run. Auditing the unblinded transcripts and `onto conserve`/`discharge` telemetry revealed **three concrete, actionable findings**:

1. **What `O_v30` genuinely achieved on `OOS-v3.0`:**
   - **Zero false-alarm specificity (`0.0%`):** Across all 30 trap-free `CTRL` evaluations, `O_v30` generated **0** dispute bundles (`CTRL_bundles = 0` on all 3 domains) and **0** false alarms.
   - **`DeepSeek 1214` lift over `O_v20` and equal-compute `ZSWARM`:** On `DeepSeek 1214` (unaffected by the Korean-language switch), `O_v30` beat both **`ZSWARM` (`+25.0 pp` trap recall: `66.7%` vs. `41.7%`; `+1.84` rubric; `66.7%` vs. `0.0%` `CTRL` clean-pass)** and **`O_v20` (`+12.5 pp`: `66.7%` vs. `54.2%`)** with `0` fatal errors, including `#1` among `DeepSeek` runs on `anti1` (`21.0/24`, `3.5/4` traps caught vs. `Z 18.5`, `O_v20 16.5`, `ZSWARM 15.0`).
   - **Live `onto discharge` (`O9`) catch on `therm1_Q1`:** Before Pass-2, `onto discharge` (exit code `5`) deterministically caught `4/4` omitted CoWoS-L cumulative yield chain figures (`100.0%`, `64.7%`, `57.3%`, `52.0%`) in `GLM-5.4`'s Pass-1 draft and `1/4` (`100.0%`) in `DeepSeek 1214`'s Pass-1 draft.

2. **Verified Harness Confounder — Output-Limit Auto-Continuation Truncation (`r(words, rubric) = 0.8453`):**
   - Across all 30 `Q1` briefs, brief word count correlated at **`r = 0.8453`** with rubric score.
   - Whenever a long Pass-2 prompt (`earlier draft` + `audit` + `all 8 primary docs`) caused the model's reasoning + reply to hit `max_tokens`, the batch swarm runner automatically re-prompted with a Korean split-continuation instruction, compressing output length by half and switching `5` `GLM-5.4` `Q1` briefs (`B05` `O_v30`, `B06` `O_v20`, `B24` `Z+`, `B45` `ZSWARM`, `B47` `O_v30`) into garbled Korean (`mean_rubric = 13.40/24` vs. `19.62/24` for clean English).
   - Because `Z` had the shortest prompt (no earlier draft, no audit), `Z` suffered **`0/6` truncations** (`743.3` mean words), whereas `O_v30` hit truncation on **`6/6` `Q1` briefs** (`380.5` mean words — half of `Z`). Excluding the 5 Korean-corrupted briefs narrowed the gap (`Z 21.17`, `Z+ 20.70`, `O_v20 19.50`, `ZSWARM 18.30`, `O_v30 17.75`), though `O_v30`'s remaining 4 briefs were still length-compressed (`386.2` words).

3. **Genuine Algorithmic Limitation Exposed (`v3.1` Frontier) — Free-Form Metric-Name Fragmentation & Small-Corpus Boundary:**
   - Even independent of output truncation, inspecting `o_v30_diagnostics.json` on the unseen 8-document corpora showed that independent LLM extractors emitted fragmented metric keys (`"gross debt"` vs. `"gross_debt"` vs. `"gross debt as % of gdp"`; `"design nameplate pue"` vs. `"design_nameplate_pue"`). Because `gauge` (`T2`) matches exact normalized metric keys to avoid false merges, cross-document ratio cycles dropped to `β₁ = 1` on `sov1` and `0` on `anti1`/`therm1` (honestly reported as `NOT CHECKED`, yielding `0` dispute bundles on `sov1`/`anti1`).
   - Meanwhile, on **small 8-document corpora (`~35 KB`) that already fit natively in a single prompt**, a strong reasoning model (`GLM-5.4` `Z`) with an explicit reconciliation checklist already scores `91.7%` trap recall (`23.17/24`). `open-onto`'s comparative advantage lies in **large multi-document persistent vaults (`56+` docs / `N=5,000` statements), deterministic numeric/gauge/period auditing (`onto conserve`), output-discharge enforcement (`onto discharge`), and active model-reading diagnostics (`onto twins`)** — not wrapping an already-in-context 8-doc one-shot prompt.
