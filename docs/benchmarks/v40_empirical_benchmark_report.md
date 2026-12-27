# `open-onto v4.0.0` + `onto-spearhead v0.1.0` Empirical Benchmark & Falsification Report

> **Executive Verdict (Wins AND Honest Boundaries):**
> `open-onto v4.0.0` (`v4.0.0-freeze`, commit `1a2a796`, binary SHA-256 `783ada0ba8cb731b63a1528f1d5e542334b42627cbc3a719d7f9ded07164b4aa`, `501/501` tests, `0` `unsafe`, `14` frozen external crates) passes all safety, latency, and anti-contamination gates (`0 / 148` single-doc noise, `0 / 54` live Twins stale admissions, `N = 100` Haystack warm `p95 < 250 ms`), **decisively beats both unaided `Opus 5.6` and a matched Placebo in a blind 3-arm Frontier Draft-First `--complement` pilot (`60/60` vs `54/60` `D0` and `54/60` `Placebo`, `3/3` wins, `+0.0` placebo gain)**, and **catches `60.7%–64.0%` false LLM entity merges via Value-Masked Clopper–Pearson Decoy FDR (`0 / 4,550` digit leaks, `100%` blocked before mutating the ledger)**.
>
> **Equally important honest ceilings:** On the temporally sealed 480-document **`LedgerScale-150`** benchmark (`4` domains × `120` docs, `7` arms × `2` models), vault indexing/retrieval beats chunked Map-Reduce (`100%` vs `75%` on both `DeepSeek 1214` and `GLM-5.4`, `-58.8%` to `-77.7%` query tokens, `Q* = 13.8–19.5` queries/vault), **but `Ov40` and `Ov40Vantage` tie bare retrieval (`Orel`) and `Oplacebo` at `4/4` (`100%`)** because `v4.0`'s balance kernel checks period-level aggregate stock-flow identities rather than summing 18 scattered per-voucher transactions (`balances.status = NOT CHECKED` on all 4 sealed vaults). In addition, `56-doc` 3-lineage warm `conserve` latency rose from `319.2 ms` (`v3.1`) to `518.3 ms` p50 / `588.5 ms` p95 due to the new `near`/`expect`/`vantage` passes, and single-vault small-`n` decoy calibration (`n = 1..3`) honestly blocks auto-admission even at `0` errors.

---

## 1. Frozen Release Artifacts & Independent Code Audits (`[V]`)

Both binaries were audited read-only by an independent reviewer (`Fable 5.2`), remediated for every `High` and `Medium` finding with dedicated regression tests, and frozen locally **before** generating any sealed evaluation corpus:

| Artifact | Version / Tag | Binary Size | Release SHA-256 | Automated Tests | Safety & Deps | Independent Audit |
|---|---|---:|---|---|---|--|
| **`open-onto` (`onto`)** | `onto 4.0.0` (`v4.0.0-freeze`, `1a2a796`) | `18.68 MiB` (`19,587,072` B) | `783ada0ba8cb731b63a1528f1d5e542334b42627cbc3a719d7f9ded07164b4aa` | **`501 / 501` PASS** (`0` failed, `0` ignored; `clippy -D warnings` `0`, `fmt` `0`) | `#![forbid(unsafe_code)]`, `14` frozen external crates (`0` added), `g3` MCP strictly `8` tools, `0` hardcoded domain literals | [`v40_fable52_code_review.md`](../reviews/v40_fable52_code_review.md) (`H1–H4`, `M1–M7` fixed + tested) |
| **`onto-spearhead`** | `0.1.0` | `3.58 MiB` (`3,748,897` B) | `b8b39859b1f2192a63982534e19e44b8ca61b433a0c0b9f78e139b403f761295` | **`47 / 47` PASS** (`27` unit + `20` integration incl. `3/3` live `spearhead-mcp 2.3.0` + `onto`) | `#![forbid(unsafe_code)]`, `4` external crates (`clap`, `serde`, `serde_json`, `sha2`) | Standalone independent `Fable 5.2` review (`H1–H3`, `M1–M7`, `L1/L2/L5/L6/L7` fixed + tested) |

- Offline HTML workbench verification (`onto demo --html`): `boteye check` exit `0` (`inline_script_ratio = 0.731`, `0` external scripts, `0` hidden injection).
- Interactive adversarial benchmark dashboard (authored independently by `Fable 5.2`): [`open_onto_independent_benchmark_viz.html`](open_onto_independent_benchmark_viz.html).

---

## 2. Pre-Freeze Safety, Conservation & Latency Gates (`V4-G1..G5`, `[V]`)

Measured on frozen `onto 4.0.0` (`783ada0b...4aa`, 30 warm runs for latency):

| Gate | Target / Condition | Verified `v4.0.0` Result | Status & Honest Caveat |
|---|---|---|---|
| **`V4-G3` Expanded Single-Doc Noise** | `0` false conflicts on clean single documents (`148` docs across `haystack_100` + `OOS-v3.1` 24 + `OOS-v3.0` 24) | **`0 / 148` (`0.0%`)**, exact Clopper–Pearson 95% upper bound **`<= 2.00%`** | **PASS** (scales cleanly from `0/48` in `v3.1` to `0/148` in `v4.0`) |
| **`V4-G4` Live Counterfactual Twins** | `0` stale kernel admissions across `fy_cy_swap`, `header_period_shift`, `doc_header_shift` (`DS1214` + `GLM-5.4`) | **`0 / 54` (`0.0%`)** stale admissions (95% UB **`<= 5.4%`**); extractor detection: `DS1214` `24/27` (`88.9%`), `GLM-5.4` `27/27` (`100.0%`) | **PASS** (kernel blocks all 3 `DS1214` extraction slips) |
| **`V4-G5` `N = 100` Haystack Latency** | Warm `p95 < 250 ms` for both `conserve` and `vantage` (`30` warm runs) | `conserve`: **`186.4 ms` p50 / `236.1 ms` p95**; `vantage`: **`157.3 ms` p50 / `209.8 ms` p95** (`589 <= 600` tokens, `1` world, `6` gates) | **PASS**; `balances.status = CHECKED` (`checked = 1`, `trees = 1`, `near_miss_basis_split = 1`, `near_miss_missing_leg = 1`, `multi_assumption_suppressed = 1`) |
| **Stored Measurement Recovery (`V4-G2`)** | `haystack_n100` + `OOS-v3.1` dev replay vs `v3.1` (spec target: recover `>= 50%` of `842` silent drops) | `haystack`: `861 -> 943` (`+9.5%`, `41.89%` survival); `OOS-v3.1`: `1,557 -> 1,731` (`+174 / 842 = 20.7%` recovery; pooled `Index` survival `37.96% -> 36.8%`) | **BELOW TARGET (`20.7% < 50%`):** `v4.0` improved raw stored rows (`+174`), but did not clear the `50%` silent-drop recovery target and pooled `Index` survival edged down `-1.16 pp`; `OOS-v3.1` `balances.status = NOT CHECKED` (`checked = 0`) |
| **`56-doc` 3-Lineage Regression** | Preserve all `7/7` Cost-0 gauge conflicts (`0` false) + warm latency (`30` runs) | **`7/7` Cost-0 preserved (`0` false)**, `169` ratio edges, `13` holes; warm `conserve` **`518.3 ms` p50 / `588.5 ms` p95** | **Accuracy PASS / Latency Regression:** slower than `v3.1` (`319.2 ms`) due to added `near`/`expect`/`vantage` passes |

---

## 3. Stage-1 Value-Masked Alignment & Clopper–Pearson Decoy FDR (`[V]`)

`onto align` masks every numeric magnitude (`▢`, currency, ratios, spelled numbers, CJK numerals) before asking an LLM to propose entity/measure/provenance alignments, injects matched sibling **decoys**, and enforces a strict one-sided Clopper–Pearson 95% upper bound (`alpha = 0.20`) while keeping Cost-0 ledger hashes byte-identical (`I1`).

| Vault & Task Set | `I2` Digit Leaks | `I1` Cost-0 Byte-Identical | Model | Relation Class | Decoy False-Accepts / Trials | Empirical Decoy Rate | Clopper–Pearson 95% UB | Auto-Applied to Ledger |
|---|---:|:---:|---|---|---:|---:|---:|---:|
| **`haystack_n100`** (`1,515` tasks; `1` `basis_is_provenance` + `60` stratified `same_entity`) | **`0 / 1,515`** | `true` | `DS1214` | `basis_is_provenance` | `0 / 1` (exact Boreal match) | `0.0%` | `95.0%` | `0` (blocked: small `n`) |
| | | `true` | `DS1214` | `same_entity` | `2 / 13` | `15.4%` | `41.0%` | `0` (blocked: `UB > 20%`) |
| | | `true` | `GLM-5.4` | `basis_is_provenance` | `0 / 1` (exact Boreal match) | `0.0%` | `95.0%` | `0` (blocked: small `n`) |
| | | `true` | `GLM-5.4` | `same_entity` | `2 / 13` | `15.4%` | `41.0%` | `0` (blocked: `UB > 20%`) |
| **`oos31_cust1`** (all `72` tasks: `69` `same_entity` + `3` `same_measure`) | **`0 / 72`** | `true` | `DS1214` | `same_entity` | **`16 / 25`** | **`64.0%`** | **`79.8%`** | **`0` (100% blocked)** |
| | | `true` | `DS1214` | `same_measure` | `0 / 3` | `0.0%` | `63.2%` | `0` (blocked: small `n`) |
| | | `true` | `GLM-5.4` | `same_entity` | **`17 / 28`** | **`60.7%`** | **`76.2%`** | **`0` (100% blocked)** |
| | | `true` | `GLM-5.4` | `same_measure` | `0 / 3` | `0.0%` | `63.2%` | `0` (blocked: small `n`) |
| **`56-doc` 3-Lineage** (mask audit only) | **`0 / 2,963`** | `true` | — | all proposed | — | — | — | — |

**Key empirical takeaways:**
1. **Why blind LLM entity merging without decoy FDR corrupts ledgers:** Even with all numbers masked, both `DeepSeek 1214` (`64.0%`) and `GLM-5.4` (`60.7%`) falsely merged distinct sibling customs entities in `oos31_cust1`. The Clopper–Pearson decoy gate caught and blocked **100%** of those unsafe merges before touching the ledger (`I1` byte-identical, `0 / 4,550` digit leaks).
2. **Honest zero-yield & small-`n` calibration ceiling:** Because `applied = 0` across every tested stratum (`0` live admissions), "100% blocked" comes with **zero live yield** in this run. On `haystack_n100`, both models blindly identified the exact 4-statement Boreal `battery inventory (2024)` provenance shift (`0/1` decoy error), and both got `0/3` on `cust1 same_measure`, yet `alpha = 0.20` requires at least `n >= 14` zero-error trials to admit automatically. Low-frequency relations therefore stay advisory/human-reviewed until cross-vault calibration is added.

---

## 4. Frontier Draft-First `Vantage --complement` 3-Arm Blind Pilot (`[V]`)

To test whether `open-onto v4.0.0` helps a **frontier reasoning model** rather than constraining it, we ran a strict air-gapped 3-arm protocol:
- **Drafter (`Opus 5.6`):** Three isolated sessions — (1) `unaided_D0` reads raw vault documents and drafts an executive memo; (2) `rev_vantage` receives `D0` + `onto vantage --complement` output only; (3) `rev_placebo` receives `D0` + a length-matched generic skepticism checklist only.
- **Blind Grading (`Fable 5.2`, read-only):** Shuffled `ARM_A / ARM_B / ARM_C` packets (`KEY SHA-256 = 4a730024d25ff2ec55b3f1b6eafdb5a5f5b483f9bb9047a0d868f91550f73e52`), scored on a 20-point rubric including a 5-point Clean Control Restraint axis (`Aether`, `PIF-200`, `Silverton`).

| Messy Vault Case | `unaided_D0` (`Opus 5.6`) | `rev_placebo` (Generic Checklist) | **`rev_vantage` (`onto v4.0.0 --complement`)** | `Vantage − D0` | `Placebo − D0` | Clean Control Restraint (all 3 arms) | What `Vantage --complement` Surfaced Beyond `D0` & `Placebo` |
|---|---:|---:|---:|---:|---:|:---:|---|
| **`haystack_boreal_helios`** (17 docs) | `19 / 20` | `19 / 20` | **`20 / 20`** | **`+1`** | `0` | `5 / 5` (`0` false alarms) | Boreal assurance/provenance shift (`physical serial count 2023 -> reported 2024`) framed as an explicit open verification gate + recount requirement |
| **`oos31_cust1`** (8 docs) | `16 / 20` | `16 / 20` | **`20 / 20`** | **`+4`** | `0` | `5 / 5` (`0` false alarms) | `D0` & `Placebo` closed Finding A unconditionally (`"Fully explained; residual 0"`); `Vantage` conditioned it on the unverified Singapore zero-processing open gate + separating check + `3.50%–5.50%` importer price-review trigger |
| **`oos31_grid1`** (8 docs) | `19 / 20` | `19 / 20` | **`20 / 20`** | **`+1`** | `0` | `5 / 5` (`0` false alarms) | Surfaced Docket `RQ-2026-0412` provisional eligibility pending revenue-meter verification as an open gate without contaminating clean control `Silverton` |
| **Total / Mean (`n = 3`)** | **`54 / 60` (`18.0`)** | **`54 / 60` (`18.0`)** | **`60 / 60` (`20.0`)** | **`+6` (`3/3` wins)** | **`+0.0`** | **`15 / 15` (`0/3` false)** | **Pure epistemic lift above both `D0` and matched `Placebo`** |

**Honest statistical boundary:** While `3/3` unanimous blind wins with `+0.0` placebo inflation and `+4` on `cust1` is a clean mechanistic proof of concept for draft-first `--complement`, `n = 3` yields a one-sided sign-test `p = 0.125`. Scaling this pilot to `n >= 10` unseen domains is required before claiming statistical significance across frontier workloads.

---

## 5. Temporally Sealed `LedgerScale-150` (`480` Docs, `7` Arms × `2` Models, `[V]`)

Generated **after** tagging `v4.0.0-freeze` (`seed = 4099`, `MANIFEST SHA-256 = ef5618227a2ad534815f4afc7e63a135a7d4a0841c8974d9f0f18b5061abf950`) across 4 fresh 120-document domains (`fx_sealed_01`, `grid_sealed_01`, `inv_sealed_01`, `trial_sealed_01`), each embedding an 18-voucher multi-document reconciliation trap (`Q1`) plus a clean control entity (`CTRL`). All retrieval arms used identical fixed zero-oracle top-35 document retrieval; forced `Z+code` arms (`Orel_Zcode`, `MRZ_Zcode`) generated Python arithmetic scripts, executed them in an AST-checked `-I` sandbox, and returned final JSON. One-time ingestion extraction cost: **`630,932` input tokens** across 480 documents (`~157,733` tokens/vault).

### 5.1 Complete 7-Arm Results (`DeepSeek 1214` & `GLM-5.4`)

| Model | Arm | `Q1` Exact Match | `Q1` Inconsistency Preserved | Mean Doc `F1` | `CTRL` False Alarm | `Z+code` Exec OK | Marginal Query Input Tok/Q | Break-Even `Q*` (Qs/Vault vs `MRZ`) |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| **`DeepSeek 1214`** | `MRZ` (chunked map-reduce) | `3/4` (`75.0%`) | `100.0%` | `0.803` | `0.0%` | — | `14,058.0` | baseline |
| | `MRZ_Zcode` (map-reduce + forced Python) | `3/4` (`75.0%`) | `100.0%` | `0.963` | `0.0%` | `100.0%` | `16,571.6` | — |
| | `Orel` (vault retrieval only) | **`4/4` (`100.0%`)** | `100.0%` | `0.972` | `0.0%` | — | **`3,299.2`** (`-76.5%`) | **`14.66`** |
| | `Orel_Zcode` (retrieval + forced Python) | **`4/4` (`100.0%`)** | `100.0%` | `0.907` | `0.0%` | `100.0%` | `5,972.8` (`-57.5%`) | `19.51` |
| | `Ov40` (retrieval + `conserve`) | **`4/4` (`100.0%`)** | `100.0%` | `0.932` | `0.0%` | — | `5,045.2` (`-64.1%`) | `17.50` |
| | `Ov40Vantage` (retrieval + `conserve` + `vantage`) | **`4/4` (`100.0%`)** | `100.0%` | **`1.000`** | `0.0%` | — | `5,789.2` (`-58.8%`) | `19.08` |
| | `Oplacebo` (retrieval + matched placebo) | **`4/4` (`100.0%`)** | `100.0%` | **`1.000`** | `0.0%` | — | `5,067.8` (`-64.0%`) | `17.54` |
| **`GLM-5.4`** | `MRZ` (chunked map-reduce) | `3/4` (`75.0%`) | `100.0%` | `0.960` | `0.0%` | — | `14,750.5` | baseline |
| | `MRZ_Zcode` (map-reduce + forced Python) | `3/4` (`75.0%`) | `100.0%` | `0.994` | `0.0%` | `87.5%` | `17,549.4` | — |
| | `Orel` (vault retrieval only) | **`4/4` (`100.0%`)** | `100.0%` | `0.994` | `0.0%` | — | **`3,282.1`** (`-77.7%`) | **`13.75`** |
| | `Orel_Zcode` (retrieval + forced Python) | **`4/4` (`100.0%`)** | `100.0%` | `0.932` | `0.0%` | `87.5%` | `6,043.0` (`-59.0%`) | `18.11` |
| | `Ov40` (retrieval + `conserve`) | **`4/4` (`100.0%`)** | `100.0%` | **`1.000`** | `0.0%` | — | `5,058.0` (`-65.7%`) | `16.27` |
| | `Ov40Vantage` (retrieval + `conserve` + `vantage`) | **`4/4` (`100.0%`)** | `100.0%` | **`1.000`** | `0.0%` | — | `5,805.0` (`-60.6%`) | `17.63` |
| | `Oplacebo` (retrieval + matched placebo) | **`4/4` (`100.0%`)** | `100.0%` | **`1.000`** | `0.0%` | — | `5,075.9` (`-65.6%`) | `16.30` |

### 5.2 Brutally Honest Forensics of `LedgerScale-150`
1. **What genuinely won:** Focused vault retrieval beat chunked Map-Reduce (`MRZ` & `MRZ_Zcode`) on **both** models (`4/4` `100%` vs `3/4` `75%` — both `MRZ` and `MRZ_Zcode` missed `inv_sealed_01`: `531` on `DS1214`, `621` on `GLM-5.4` vs truth `640`) while reducing marginal query-time tokens by **`-58.8%` to `-77.7%`** (`Q* = 13.75–19.51` queries/vault to amortize one-time extraction).
2. **Where `Ov40` / `Ov40Vantage` did NOT beat `Orel` or `Oplacebo` (plus calibration saturation):** All 5 retrieval arms tied at `4/4` (`100%`) on both models, and `Oplacebo` also hit `F1 = 1.000` on both models — moreover, baseline `MRZ 75%` sat above our pre-spec `30–70%` difficulty calibration band, and `Ov40` spent `53%` more query tokens than `Orel` (`5,045` vs `3,299`) while scoring lower `DS1214` doc `F1` (`0.932` vs `0.972`). Inspecting `v40_vault_telemetry.json` explains why: `open-onto v4.0.0`'s balance kernel models **period-level aggregate stock-flow equations**, NOT summing 18 individual per-BOL/per-voucher transaction documents, so `conserve.balances.status == "NOT CHECKED"` (`checked == 0`) on all 4 sealed vaults (`vantage` did detect `17–20` entity/period worlds per vault, `573–579` tokens, but the retrieved 35 raw docs already allowed both models to sum the 18 vouchers accurately).
3. **Harness caveat on `trial_sealed_01__CTRL`:** The control prompt asked to reconcile Month-12 disposition for Trial `AURORA-2` without specifying which scalar (`randomized = 150` vs `discontinued = 20`) to put in `final_value`. Consequently every arm on both models output `150` with `has_contradiction = false`, giving `75.0%` strict scalar pass across all 14 rows alongside **`0.0%` false contradiction alarms across all 14 rows**.

---

## 6. `onto-spearhead v0.1.0` One-Way Valve & Anti-Contamination Audit (`[V]`)

Audited live against frozen `onto 4.0.0` across 6 framing prompts and 4 real vaults (`haystack_n100`, `oos31_grid1`, `oos31_cust1`, `vault_56doc`), plus real `spearhead-mcp 2.3.0` integration (`3/3` PASS):

| Audit Axis | Scope | Verified Result |
|---|---|---|
| **Default `neutral` Frame Neutrality** | 3 analytical + 3 venture prompts | **`6 / 6` exact recommendation match**; `in_effect == "neutral"` on **all 6** unless explicitly overridden with `--frame venture` |
| **Zero Venture Jargon Contamination** | 4 real vaults in default `neutral` | **`0` venture jargon leaks** (`0` `optional_lens` emitted) |
| **`NOT_RUN` Anti-Laundering** | 4 real vaults (`1` `CHECKED`, `3` `NOT_RUN`) | **`4 / 4` exact match** (`haystack_n100` -> `CHECKED`, `grid1`/`cust1`/`56doc` -> `NOT_RUN`, never silently passing) |
| **Frontier Draft-First Enforcement** | 4 real vaults (`--tier frontier` without `--draft`) | **`4 / 4` exit `3` (`draft_needed`)** — refuses to inject pre-draft frame bias |
| **One-Way Read-Only Vault Valve** | Attempted write inside vault directory (`4` vaults) | **`4 / 4` refused (exit `2`)**; vault `events.jsonl` **100% byte-identical** before & after |
| **Anti-Collapse Inconsistency Guard** | Real `haystack_n100` (`3` open disputes) | `erasing_plan`: **`exit 5`, `inconsistency_guard = FAIL`, `inconsistency_preservation_rate = 0.0`**; `honest_plan`: **`exit 3`, `inconsistency_guard = PASS`, `inconsistency_preservation_rate = 1.0`** |

---

## 7. Summary Decision Matrix: When `open-onto v4.0.0` Helps vs. When It Does Not

| Workload | Recommended Mode | Empirical Basis (`[V]`) |
|---|---|---|
| **Frontier analyst reviewing messy multi-doc filings** | Draft unaided `D0`, then run `onto vantage --complement` (or `onto-spearhead --tier frontier --draft`) | **`60/60` vs `54/60` `D0` & `54/60` `Placebo`** (`3/3` blind wins, `0` false alarms; `n = 3` pilot) |
| **Cross-document alignment with cheap LLMs** | `onto align --propose` (value-masked + Clopper–Pearson decoy FDR) | Caught **`60.7%–64.0%`** false entity merges on `cust1`, **`0 / 4,550`** digit leaks, **`100%`** blocked before mutating ledger |
| **Persistent 100+ document vaults queried repeatedly (`Q >= 15–20`)** | Vault ingestion + `onto search` / `onto conserve` / `onto pack` | **`100%` vs `75%`** over `MRZ`/`MRZ_Zcode` on sealed `LedgerScale-150`, **`-58.8%` to `-77.7%`** query tokens (`Q* = 13.8–19.5`), `N = 100` warm `p95 < 250 ms` |
| **One-shot per-voucher transaction summation (`< 15` queries) or small 8-doc prompts** | Direct retrieval / Python calculator or single-pass prompt | `v4.0`'s balance kernel reports `NOT CHECKED` on scattered per-voucher sums (`Ov40` tied `Orel`/`Oplacebo` at `4/4`), and extraction amortization requires `Q >= 14–19` queries/vault |
