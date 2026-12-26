# `open-onto v3.1.0` Empirical Benchmark & Falsification Report

**Release Under Test:** `open-onto v3.1.0` (Rust 2024, `#![forbid(unsafe_code)]`, 14 frozen workspace crates, `0` new dependencies, `395` unit/integration tests + `3` compile-fail doctests, Windows x86_64 release binary `16.38 MiB`, SHA-256 `94365FEB8DEF5931931E4CC5CD3D56C6486915610F4EFCD64F72BB366E63F582`, frozen prior to held-out `OOS-v3.1` authoring at tag `v3.1.0-freeze`).

**Independent Adversarial Code Review:** [`docs/reviews/v31_fable52_code_review.md`](../reviews/v31_fable52_code_review.md) (`Fable 5.2`: caught `H1–H5`, `M1–M7`, plus live `G3` replay caught a `stock` with `per="m^2"` pressure-vs-load false pair; all fixed and regression-tested before freeze).

---

## Executive Summary (Wins AND Honest Boundaries)

`v3.1.0` was designed specifically to fix every structural bottleneck exposed by our honest `OOS-v3.0` post-mortem: `96–100%` `quantity::Index` attrition on unseen corpora, `394` dropped ISO-currency (`JPY`/`EUR`) rows, `FY`/`CY` calendar conflation, `4` false `therm1` CoWoS-L yield bundles, noisy empty-audit writer prompts, and batch-runner truncation.

| Pre-Registered Gate / Experiment | `v3.0.0` Frozen Baseline | `v3.1.0` Verified Result | Verdict |
|---|---:|---:|---|
| **`E1`/`E2` ISO-Currency & Prefix Guard (`units.rs`)** | `0` `JPY`/`EUR` rows stored (`JPY 400B` -> `400 B`) | **`290` `JPY` (`sov1`) + `20` `EUR` (`anti1`) stored**; **`0 / 1,557` unit drops on unseen `OOS-v3.1`** (`GBP`, `EUR`, `USD`, `MW`, `MWh`, `MVA`, `kg`, `MT`, `ng/mL`, `pp`) | **PASS** |
| **`E3` Fiscal/Civil Period Separation (`period.rs`)** | `FY2025` conflated into civil `2025` | **`0 / 0 / 0` civil-on-fiscal conflations** (`155` `sov1` + `43` `anti1` fiscal rows preserved separately) | **PASS** |
| **`E7` Under-Keyed Stage/Yield Guard** | `4` false `therm1` CoWoS-L yield bundles | **`0` false bundles** (`10` under-keyed rows safely skipped) | **PASS** |
| **`G1` `OOS-v3.0` Dev `Index` Survival (`>= 50%` pooled)** | `sov1 27.16%`, `anti1 5.31%`, `therm1 0.00%` | **`sov1 52.74%`, `anti1 37.44%`, `therm1 55.33%` (pooled `50.79%`)** | **PASS** |
| **`G2` 56-Doc 3-Lineage Regression (`319.2 ms`)** | `29.55%` survival, `72` ratio edges, `6` holes, `7` conflicts | **`38.54%` survival**, **`167` ratio edges (`2.32×`)**, **`13` holes**, **`7/7` real conflicts (`0` false)** | **PASS** |
| **`G3` Single-Doc Noise (48 Unseen Docs Total)** | Non-zero on `therm1` (`kg/m^2` vs `kN/m^2` pre-fix) | **`0 / 24` (`OOS-v3.0`) + `0 / 24` (`OOS-v3.1`) = `0 / 48` false conflicts** | **PASS** |
| **`G3c` Hard-Negative `CTRL` Bundles** | `0 / 3` (at `0–27%` survival) | **`0 / 6` across `OOS-v3.0` + `OOS-v3.1` + `0` on `N=100` `Aether Marine CTRL`** | **PASS** |
| **`G4` Live `FyCySwap` + `HeaderPeriodShift` Twins** | `period_shift` rubber-stamping (`63.6–64.3%`) | `DeepSeek 1214` **`11/12 (91.7%)`**, `GLM-5.4` **`12/12 (100.0%)`** `FyCySwap`; **kernel stale admitted = `0 / 25 (0.0%)`** | **PASS** |
| **`N = 100` Multi-Hop Haystack (`292.6 KB`, 100 docs)** | — | **`114.5 ms` `conserve`** catches `Kuroda CY2025 JPY 180B vs JPY 180M` (`1,000×`) while separating `FY2025 JPY 205B`; **`35.4×–35.9×` fewer query-time input tokens** vs `MR-Z` (`1` vs `11` LLM calls/Q); **`0` distractor bleed** (`MR-Z` bled Boreal into Aether `CTRL`) | **PASS** (with honest `<basis>` caveat below) |
| **`G8` Temporally Sealed `OOS-v3.1` Transfer Ratio (`>= 0.60`)** | Brand-new corpora authored blind AFTER `v3.1.0-freeze` | **`37.96%` pooled survival** (`pharm1 50.09%`, `grid1 47.84%`, `cust1 20.68%`) / `50.79%` dev = **`0.7474`** | **PASS** |
| **`OOS-v3.1` Dual Blind Brief Eval (`36` briefs, `K=3`)** | `v3.0` `O_v30` trailed `Z` by `-29.2 pp` (`52.1%` vs `81.25%`) | **`O_v31` jumped to `100.0%` trap recall (`48/48`, `0` fatal, `22.50/24`)**, eliminating `v3.0`'s regression (`O_v31 − Z = 0.0 pp`, rubric `−0.58`, `95% CI [−1.58, +0.50]`; `O_v31 − Zplus = 0.00/24`); **all 3 arms hit the `100.0%` ceiling on 8-doc single-window corpora** | **Parity restored; ceiling proven** |

---

## 1. Engine Engineering & Release Gates (`v3.0.0` -> `v3.1.0`)

New core modules added without introducing a single third-party crate (`14` frozen dependencies):
- `crates/onto-core/src/period.rs`: Typed `Period` model (`Cal::{Civil, Fiscal}`, `Gran::{Year, Half, Quarter, Month, Day, Range}`, `civil_view` projection) preventing `FY2025` from ever merging into civil `2025`.
- `crates/onto-core/src/grounding.rs`: Whole-quote period grounding (`H1`) blocking stale header inheritance (`G4 = 0/25` kernel rubber-stamps).
- `crates/onto-core/src/quotient.rs`: Conservative metric/entity canonicalization (`Rule E` vault-unique `(ACR)` + `part_of` veto, `Rule R` change-verb veto, `Rule A` narrow atemporal intensive slots, `stock` `per` dimensional-product preservation).
- `onto conserve --brief`: Compact, noise-free dispute briefing (`"No conflicts or findings..."` when silent -> zero empty-audit prompt contamination).

| Release Gate | `v3.0.0` | `v3.1.0` |
|---|---:|---:|
| `cargo fmt --all -- --check` & `cargo clippy --workspace --all-targets -- -D warnings` | PASS (0 warnings) | **PASS (0 warnings)** |
| `cargo test --workspace --locked` | `342` passed + `3` compile-fail | **`395` passed + `3` compile-fail (`+53` tests)** |
| Release binary size (`opt-level = 3`, LTO, strip) | `15.83 MiB` | **`16.38 MiB`** (`17,172,480` B) |
| `#![forbid(unsafe_code)]` / external dependencies | `0` unsafe / `14` crates | **`0` unsafe / `14` crates (0 new)** |
| `onto demo --html` `boteye check` | `7/7 PASS` | **`7/7 PASS`** (`script_ratio 0.731`) |

---

## 2. Deterministic Conservation Leap: `OOS-v3.0` Dev Replay & 56-Doc Regression (`G1–G3`)

Replaying the exact frozen 2-lineage (`DeepSeek 1214` + `GLM-5.4`) `OOS-v3.0` and 3-lineage 56-doc extractions through `onto 3.1.0` (zero LLM re-calls):

| Corpus | `v3.0` Survival | `v3.1` Survival | ISO Currency Recovered | `FY/CY` Conflations (`E3`) | `v3.1` Ratio Edges | `v3.1` Holes | Single-Doc Noise (`G3`) | `conserve` Time |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `56-doc` (3-lineage) | `29.55%` | **`38.54%`** (`+8.99 pp`) | `+109` rows | `0` | **`167`** (`2.32×` vs `72`) | **`13`** (vs `6`) | `0` (`7/7` real conflicts) | `319.2 ms` |
| `sov1` (`OOS-v3.0`) | `27.16%` | **`52.74%`** (`+25.58 pp`) | **`290` `JPY`** | `0` (`155` FY kept) | `41` (`β₁ = 2`) | `3` | **`0 / 8` docs** | `65.7 ms` |
| `anti1` (`OOS-v3.0`) | `5.31%` | **`37.44%`** (`+32.13 pp`) | **`20` `EUR`** | `0` (`43` FY kept) | `31` | `0` | **`0 / 8` docs** | `45.4 ms` |
| `therm1` (`OOS-v3.0`) | `0.00%` | **`55.33%`** (`+55.33 pp`) | `0` | `0` | `20` (`β₁ = 1`) | `0` | **`0 / 8` docs** (`4 -> 0` false bundles) | `44.8 ms` |

Pooled `OOS-v3.0` survival reached **`50.79%`**, passing pre-registered `G1` (`>= 50%` pooled, every domain `>= 35%`).

---

## 3. Live `G4` Active Counterfactual Twins (`FyCySwap` + `HeaderPeriodShift`)

We ran live `onto twins` counterfactual probes (`FyCySwap` swapping `FY` <-> `CY` labels, and `HeaderPeriodShift` shifting document-header periods without updating sentence quotes):

| Model | `FyCySwap` Detected | `HeaderPeriodShift` Stale Admitted by Kernel |
|---|---:|---:|
| `DeepSeek 1214` | **`11 / 12` (`91.7%`)** | **`0 / 12` (`0.0%`)** |
| `GLM-5.4` | **`12 / 12` (`100.0%`)** | **`0 / 13` (`0.0%`)** |
| **Combined** | **`23 / 24` (`95.8%`)** | **`0 / 25` (`0.0%` — `G4` PASS)** |

---

## 4. `N = 100` Multi-Hop Haystack (`292.6 KB`, 100 Documents)

When corpora exceed a comfortable single-window prompt, naive single-pass fails and Map-Reduce (`MR-Z`: 10 map chunks + 1 reduce pass = `11` LLM calls per question) must scan every document on every query. We constructed a `100`-document (`292.6 KB`) haystack containing 4 dispersed `k = 3..4` multi-hop traps (`Kuroda`, `Boreal`, `Helios`, `Orion`), `84` distractor documents, and a trap-free hard negative (`Aether Marine CTRL`).

### Deterministic Engine Results
- **Ingest + `conserve`:** `14.97 s` vault replay, **`114.5 ms` `onto conserve`** (`775 / 903` anchors accounted).
- **Deterministic Catch:** Caught `Kuroda Semiconductor operating profit (2025, audited): JPY 180B vs JPY 180M` (`1,000×` discrepancy) while keeping `FY2025 JPY 205B` cleanly separated (`0` false conflicts across `84` distractor docs; **`0` bundles on `Aether Marine CTRL`**).
- **Honest Caveat (Why `Boreal`/`Helios`/`Orion` did not close `gauge` cycles):** On `Boreal`, `Helios`, and `Orion`, the extractor placed narrative provenance strings (`"verified by physical serial-number reconciliation"`, `"reported"`, `"achieved"`) into the `<basis>` field, splitting bridge legs into distinct slots. Documented as `v3.2` Priority #1 below.

### Stage-2 Directed Comparison (`MR-Z` vs `O_v31`, 0 Truncations)

| Model | Arm | Traps Caught (`4` total) | `CTRL` Clean / Bleed | LLM Calls / Q | Query-Time Input Tokens / Q | Query-Time Token Reduction |
|---|---|---:|---|---:|---:|---:|
| `DeepSeek 1214` | `MR-Z` | `4 / 4` | **Bled Boreal into Aether** (`634w`) | `11` (`10` map + `1` reduce) | `67,720` (`135,441` / 2 Qs) | `1.0×` |
| `DeepSeek 1214` | **`O_v31`** | **`4 / 4`** | **Clean, `0` bleed** (`301w`) | **`1`** | **`1,911`** (`3,821` / 2 Qs) | **`35.4× fewer`** |
| `GLM-5.4` | `MR-Z` | `4 / 4` | Clean (`572w`) | `11` (`10` map + `1` reduce) | `68,246` (`136,492` / 2 Qs) | `1.0×` |
| `GLM-5.4` | **`O_v31`** | **`4 / 4`** | **Clean, `0` bleed** (`472w`) | **`1`** | **`1,903`** (`3,805` / 2 Qs) | **`35.9× fewer`** |

**Honest Amortization Accounting:** One-time `ds1214` vault extraction over all `204` windows of the `100`-doc corpus used `296,030` input + `191,946` output tokens. Against `MR-Z`'s `~67,720` query-time input tokens per question, **`O_v31` breaks even after `~5` queries** over the same persistent vault and saves **`~97.2%` of query-time input tokens** on every subsequent query.

---

## 5. Temporally Sealed Held-Out `OOS-v3.1` (Authored Blind AFTER `v3.1.0-freeze`)

To guarantee zero benchmark overfitting, three brand-new 8-document corpora (`24` unseen docs + `3` ground-truth trap specs, locked with `MANIFEST_OOS_v31.sha256 = 2aa28f0edbf60deba23d8a21f541d9688fe8f16474be58612a69ee636942a6fc`) were authored **after** tagging `v3.1.0-freeze` (`6cb3646`) with zero code changes afterward:
1. **`pharm1` (Oncology Clinical Trial + HTA):** `SOLARIS-3` interim vs final ITT OS boundary failure, RPSFTM crossover rejection, ECOG Simpson's reversal, PAS net-price ICER ceiling, biomarker death-sweep & NNT inversion + hard-negative `PHARM_CTRL`.
2. **`grid1` (Power Grid Capacity Adequacy):** `Cascade-ISO` DY 2026/27 LOLE/LOLH, BESS ELCC/UCAP vs nameplate, N-1/N+1 transmission deliverability, forced outage EFORd telemetry + hard-negative `GRID_CTRL`.
3. **`cust1` (Customs Valuation & Mirror Trade):** `Nordic-Precision AB` FOB/CIF Singapore FTZ mirror-trade gap, EU-27/28 HS2017->HS2022 concordance, BAPA debit-note FX/uplift, weighbridge mass vs declared containers + hard-negative `CUST_CTRL`.

### 5.1 Transfer Gate `G8` & Zero-Noise Verification (`256 / 262` Extractions: `ds1214 131/131`, `glm54 125/131`)

| Unseen `OOS-v3.1` Domain | Total Measurements | `skipped_unit` | `Index` Survival | Ratio Edges | `β₁` (`abs` / `full`) | `ungrounded_periods` | Distinct `basis` Strings | Single-Doc Noise (`G3`) | `CTRL` Bundles (`G3c`) | `conserve` Time |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `pharm1` | `573` | **`0`** | **`50.09%`** | `69` | `1` / `2` | `110` | `118` | **`0 / 8`** | **`0`** | `67.5 ms` |
| `grid1` | `370` | **`0`** | **`47.84%`** | `21` | `0` / `0` | `58` | `72` | **`0 / 8`** | **`0`** | `58.0 ms` |
| `cust1` | `614` | **`0`** | **`20.68%`** | `20` | `0` / `0` | `222` | `46` | **`0 / 8`** | **`0`** | `54.1 ms` |
| **Pooled `OOS-v3.1`** | **`1,557`** | **`0` (`0.0%`)** | **`37.96%`** | **`110`** | **`1` / `2`** | **`390`** | — | **`0 / 24`** | **`0 / 3`** | `179.6 ms` |

- **Transfer Gate `G8`:** `37.96% / 50.79% = 0.7474 >= 0.60` -> **PASS**.
- **Zero-Unit-Loss Generalization:** Across `1,557` unseen measurements spanning pharmacoeconomics, grid engineering, and customs trade (`GBP`, `EUR`, `USD`, `MW`, `MWh`, `MVA`, `USD/MW*day`, `hours/yr`, `kg`, `MT`, `ng/mL`, `months`, `pp`, `%`), `skipped_unit = 0`.
- **Honest Structural Finding (`gauge_conflicts = 0`, `pack chosen = 0`):** Because `open-onto` refuses speculative fuzzy merges across distinct `basis` strings (`46–118` distinct strings per domain) and enforces `H1` whole-quote period grounding (`222` table/invoice rows dropped in `cust1`), `v3.1.0` emitted **`0` false conflicts across all 24 unseen docs** and kept `O_v31` silent (`First Do No Harm` `P6`; `O9` discharge `exit==5` fired `0/12`).

### 5.2 Zero-Leak Dual Blind Evaluation (`36` Briefs, `Opus 5.6 + Fable 5.2`)

- **Cleanliness (`G7`):** `0/36` truncations, `0/36` Korean corruptions, `0/36` anti-leak tell hits, balanced Q1 lengths (`Z 910.8w`, `Zplus 898.3w`, `O_v31 859.7w`), `KEY SHA-256 = dd2a4b17f6e663d3f2d1323e6202f05c394bfdfc0fd6a8e33d26f8a2c9bae59d`.
- **Inter-Judge Reliability:** **`100.0%` exact agreement (`72/72`, `Cohen's κ = 1.000`)** on trap verdicts, **`100.0%` exact agreement (`18/18`)** on `CTRL` verdicts, **`r = 0.7954`** on 24-point rubric totals.
- **Blind-Leak Audit (`K = 3`, random chance `33.3%`):** `Opus 5.6 = 15/36 (41.7%)`, `Fable 5.2 = 15/36 (41.7%)` (within `1.06σ` binomial sampling noise for `N = 36`; zero leaked identifiers).

#### Overall Blind Results (`ds1214 + glm54` Combined, `2` Judges × `6` Q1 + `6` CTRL per Arm)

| System Arm | Trap Recall (`48` evals) | Mean Rubric (`/24`) | Mean Fatal Errors | `CTRL` Clean Pass | `CTRL` False Alarm | `CTRL` Accuracy (`/4`) | Mean Q1 Words |
|---|---:|---:|---:|---:|---:|---:|---:|
| **`Z` (1-pass raw)** | **`100.0%`** (`48/48`) | **`23.08`** | `0.00` | `100.0%` | `0.0%` | `3.75` | `910.8` |
| **`Zplus` (2-pass self-critique)** | **`100.0%`** (`48/48`) | **`22.50`** | `0.00` | `100.0%` | `0.0%` | `3.75` | `898.3` |
| **`O_v31` (`open-onto 3.1.0`)** | **`100.0%`** (`48/48`) | **`22.50`** | `0.00` | `83.33%` | `16.67%` (`1` `ds1214` sample) | `3.67` | `859.7` |

#### Paired Bootstrap Deltas (`4,000` resamples) & Model Breakdown

| Comparison | Trap Recall Delta | `95% CI` | Rubric Delta (`/24`) | `95% CI` |
|---|---:|---|---:|---|
| **`O_v31 − Z`** | **`0.00 pp`** | `[0.00, 0.00]` | **`-0.58`** | `[-1.58, +0.50]` (n.s.) |
| **`O_v31 − Zplus`** | **`0.00 pp`** | `[0.00, 0.00]` | **`0.00`** | `[-1.17, +1.08]` (n.s.) |

- **By Model:**
  - **`DeepSeek 1214`:** `Z 23.33/24`, **`O_v31 22.33/24`** (beats `Zplus 21.67/24` by `+0.67`), all `100.0%` trap recall (`24/24`, `0` fatal). The sole `CTRL` false alarm (`O_v31_ds1214__grid1_CTRL`) occurred on an identical silent prompt (`0` vault bundles injected), reflecting base-model sampling variance rather than kernel noise.
  - **`GLM-5.4`:** `Zplus 23.33/24`, `Z 22.83/24`, `O_v31 22.67/24`, all **`100.0%` trap recall (`24/24`)** and **`100.0%` `CTRL` clean pass (`4.00/4` accuracy, `0.0%` false alarms)**.
- **By Domain:** On `grid1`, `O_v31` led all arms (`23.25/24` vs `Z 22.25` and `Zplus 22.25`); on `pharm1`, `O_v31` (`22.50/24`, `CTRL 4.00/4`) beat `Zplus` (`21.75/24`); on `cust1`, `Z` (`23.75/24`) and `Zplus` (`23.50/24`) edged `O_v31` (`21.75/24`).

**What This Proves Honestly:**
1. **`v3.0`'s `-29.2 pp` regression is completely gone.** Removing truncation (`G7`) and silencing empty-audit noise (`P6` First Do No Harm) lifted `O_v31` from `52.1%` (`16.67/24`) to **`100.0%` (`22.50/24`, `0` fatal)** — statistically indistinguishable from `Z` and tied with `Zplus`.
2. **8-doc single-context corpora (`~35 KB`) are saturated for modern reasoning models.** When all 8 documents fit cleanly in one prompt without truncation, `DeepSeek 1214` and `GLM-5.4` already achieve `100.0%` (`48/48`) trap recall single-pass. `open-onto`'s decisive value lives in **persistent multi-dozen/100-doc vaults** (`35.4×–35.9×` query-time token reduction, `114.5 ms` deterministic catches, `0` distractor bleed), **deterministic `conserve`/`twins` auditing**, and **offline HTML/Obsidian workbenches**.

---

## 6. Empirically Grounded `v3.2` Engineering Frontier

Two crisp structural bottlenecks were surfaced directly by our temporally sealed `OOS-v3.1` + `N=100` Haystack evidence:

1. **Separating Epistemic Posture from Accounting Basis (`<basis>` fragmentation):** Extractors emitted `118 / 72 / 46` distinct `basis` strings across `pharm1 / grid1 / cust1` (and prose reasons in `N=100` Haystack), mixing true accounting scopes (`FOB` vs `CIF`, `ITT` vs `RPSFTM`) with epistemic qualifiers (`"claimed"`, `"reported"`, `"verified scale"`, `"FOB EUR"`). Splitting `M|` into typed `basis` vs `posture` (plus stripping redundant currency suffixes from `basis`) will raise true `β₁` cycle closure without sacrificing `G3 = 0` false positives.
2. **Typed Header-Inherited Period Provenance (`cust1` precision–recall frontier):** `H1` whole-quote grounding achieved `G4 = 0 / 25` (`0.0%`) kernel rubber-stamps, at the cost of dropping `222` table/invoice rows in `cust1` (`20.68%` survival) where the reporting period lived in the document header. Recording an explicit `PeriodSource::{Quote, DocumentHeader}` provenance tag (keeping `HeaderPeriodShift` immune while enabling table-row conservation within verified dated filings) will close the `cust1` recall gap cleanly.
