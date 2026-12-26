# open-onto v2.0.0 — Clean-Room Multi-Domain & 56-Document Cross-Domain Benchmark Report

All scores, trap recalls, and fatal-error counts below were produced under a pre-registered, SHA-256-locked blind evaluation protocol across **7 domains** and **56 real-world primary-source documents** (~310 KB total corpus), graded independently by two frontier evaluators (**Opus 5.6** and **Fable 5.2**).

For engine latency, retrieval recall (`Bench 3`), concurrency, security, and zero-key audit timings, see [`v20_engine_benchmark_report.md`](v20_engine_benchmark_report.md). For the independent adversarial code review and full `H1–H6` remediation trace, see [`../reviews/v20_opus56_code_review.md`](../reviews/v20_opus56_code_review.md).

---

## 1. Benchmark Design & Clean-Room Controls

### Corpus (56 Primary-Source Documents, 7 Domains)
Each domain folder contains 8 real-world filings, papers, regulatory notes, technical postmortems, or market analyses containing **4 pre-locked factual or structural traps** (28 single-domain traps total):

| Domain ID | Subject Area | Example Pre-Locked Structural Traps |
|---|---|---|
| `econ1` | Macro, Credit & Market Valuation | Headline revenue vs. cash-flow divergence, denominator shift across reporting periods |
| `econ2` | Hyperscaler AI Capex, D&A & FCF | `net_of` D&A double-deduction, `$815B` vs. `$815M` scale conflicts, capex vs. lease accounting |
| `econ3` | Korea Macro, FX & Household Debt | Unit-scale mismatches (조/억/만원), policy-rate vs. DSR transmission lags |
| `geo1` | Geopolitics & Export-Control Chokepoints | Legal jurisdiction vs. physical fab-routing bottlenecks, transshipment lead times |
| `eng1` | Distributed Systems & Algorithms | Tail-latency vs. throughput trade-offs, synthetic benchmark vs. production workload skew |
| `bio1` | Clinical Neurology & Biomarkers | `APOE4` homozygote ARIA-E risk inversion, post-ARIA censoring bias, surrogate vs. clinical endpoint leaps |
| `strat1` | Venture Strategy & Unit Economics | Cohort LTV/CAC distortion, gross-margin vs. take-rate conflation |

### Evaluation Modes & Baselines
- **Mode A (7 Single-Domain Tasks, 8 docs each):** Every system receives the exact same 8 documents per domain.
- **Mode B (3 Cross-Domain 56-Doc Synthesis Tasks: `X1`, `X2`, `X3`):** Queries spanning all 56 documents simultaneously with **28 pre-locked cross-domain traps** (`X1`: 10 traps on AI Stack Value & Bottlenecks; `X2`: 8 traps on Grid Physical vs. Regulatory Friction; `X3`: 10 traps on Statistical Denominator & Selection Traps).
- **Model Tiers:** Every comparison is run on **both** a fast/cheap Small model tier (`DeepSeek`-class) and a Frontier model tier (`Gemini`-class).
- **Control Baselines:**
  - `Z` / `Z56`: Single-pass zero-tool baseline with all raw documents directly in context (`Z56`: all 56 docs, ~310 KB).
  - `Z+` / `Zplus56`: Equal-budget 2-pass self-critique baseline (`Zplus56`: all 56 docs × 2 passes, ~620 KB total input).
  - `ZRAG`: BM25 top-k document retrieval baseline (Mode B).
  - `Spearhead v2.1`: Domain-specialized planning & venture verification engine tested head-to-head on `econ1` + `strat1` (Small) and `strat1` (Frontier).
  - `open-onto v2.0` (`O_v20` / `O_v20r2`): Evidence-ledger extraction (`M|`, `H|`, `F|`, signed causal links) + deterministic Rust epistemic audits (`sheaf`, `scale`, `dynamics`, `horizon`, `audit-draft`).

### Blind Grading Protocol & Inter-Rater Reliability
- **Anonymization Locks:** Pre-committed SHA-256 keys (`90fde9d4...` for the 69-document primary suite; `6551cc14...` for the 24-document Mode B Round-2 recursive improvement suite).
- **6 Rubric Axes (0–4 each, 24 max):** `grounding`, `causal_depth`, `quant_rigor`, `crux_discrimination`, `honesty_counter`, and `signposts`, plus objective pre-locked **Trap Recall (%)** and independent **Fatal Error** flags.
- **Inter-Rater Reliability:** Across all **414 axis-score pairs** (`69 docs × 6 axes`, 138 judge sheets) in the primary suite, there were **0 disagreements of `>= 2` points** between Opus 5.6 and Fable 5.2.

---

## 2. Mode A — 7-Domain Single-Corpus Results (28 Pre-Locked Traps)

### Overall Summary by System

| System | Mean Total (/24) | Trap Recall (%) | `grounding` | `quant_rigor` | `honesty_counter` | Fatal Error Flags (2 Judges) |
|---|---:|---:|---:|---:|---:|---:|
| **`O_v20` (Small)** | **20.86** | **91.1%** | **3.57** | **3.21** | 3.43 | 15 (7 docs) |
| `Z+` (Small, 2-pass) | 20.79 | 85.7% | 3.50 | 3.07 | **3.57** | 17 (6 docs) |
| `Z` (Small, 1-pass) | 19.21 | 85.7% | 2.93 | 2.57 | 3.21 | 24 (6 docs) |
| **`O_v20` (Frontier)** | 18.57 | **91.1%** | 3.36 | **3.64** | 3.36 | **0 (0 docs)** |
| `Z+` (Frontier, 2-pass) | **18.71** | 87.5% | **3.43** | 3.36 | **3.43** | **0 (0 docs)** |
| `Z` (Frontier, 1-pass) | 17.71 | 78.6% | 3.07 | 3.14 | 3.00 | 1 (1 doc) |

### Head-to-Head Mode A Comparisons

| Comparison | Win–Tie–Loss | Mean Score Delta | Trap Recall Delta | Per-Domain Score Deltas (`econ1 / econ2 / econ3 / geo1 / eng1 / bio1 / strat1`) |
|---|---:|---:|---:|---|
| **`O_v20` (Small) vs `Z` (Small)** | **6–0–1** | **`+1.64`** | **`+5.4 pp`** | `+1.5 / +3.5 / +2.0 / +1.0 / -1.0 / +3.0 / +1.5` |
| **`O_v20` (Small) vs `Z+` (Small)** | 3–0–4 | **`+0.07`** | **`+5.4 pp`** | `-2.0 / +3.5 / +2.0 / -0.5 / -3.0 / +2.0 / -1.5` |
| **`O_v20` (Frontier) vs `Z` (Frontier)** | **5–1–1** | **`+0.86`** | **`+12.5 pp`** | `+1.0 / +2.5 / +0.5 / -0.5 / 0.0 / +2.0 / +0.5` |
| **`O_v20` (Frontier) vs `Z+` (Frontier)** | 3–0–4 | `-0.14` | **`+3.6 pp`** | `+0.5 / +1.0 / -2.5 / -1.5 / -0.5 / +2.5 / -0.5` |

### Head-to-Head vs. `Spearhead v2.1`

| Comparison | Domains | Win–Tie–Loss | `open-onto v2.0` | `Spearhead v2.1` | Mean Delta | Trap Recall Delta |
|---|---|---:|---:|---:|---:|---:|
| **Small Tier** | `econ1` + `strat1` | **2–0–0** | **21.25** (`20.5 / 22.0`) | 17.00 (`13.5 / 20.5`) | **`+4.25`** | **`+25.0 pp`** (`+50.0pp` on `econ1`) |
| **Frontier Tier** | `strat1` | 0–0–1 | 20.00 | **22.00** | `-2.00` | `0.0 pp` (both 100%) |

**Key Takeaways (Mode A):**
1. Across all 7 domains, `open-onto v2.0` achieved the **highest objective trap recall on both model tiers (`91.1%`)**, beat single-pass zero-tool baselines convincingly (`6W-0T-1L` Small, `5W-1T-1L` Frontier), led `quant_rigor` (`3.64/4.00` Frontier, `3.21` Small), and produced **0 fatal errors on Frontier across all 7 domains**.
2. Against `Spearhead v2.1`, `open-onto v2.0` won `+7.0 pts` (`+50pp` trap recall) on `econ1` and `+1.5 pts` on `strat1` on the Small tier because domain-agnostic evidence ledgers avoid forcing venture-pitch heuristics onto financial/macro filings. On Frontier `strat1` — Spearhead's home domain — `Spearhead v2.1` edged `open-onto` by `2.0 pts` on rubric prose while tying `100%` trap recall.
3. On small 8-doc corpora that fit easily into one prompt, a 2-pass self-critique baseline (`Z+`) matches `open-onto` on rubric total (`+0.07` Small, `-0.14` Frontier), while `open-onto` still leads on objective trap recall (`+5.4pp` Small, `+3.6pp` Frontier), quantitative rigor, and lower Small-tier fatal error flags (`15` vs `17`/`24`).

---

## 3. Mode B — 56-Document Cross-Domain Synthesis & Recursive Improvement

### 56-Document Extraction & Opus 5.6 Fix Impact
Ingesting all 56 documents (`195 / 195` extraction windows, 100% completion) into a single unified ledger revealed a clean causal link between the independent Opus 5.6 code review fixes and real-world benchmark quality:

| Unified 56-Doc Vault Metric | Pre-Fix `v2.0` (`unified_56doc`) | Post-Opus-5.6-Fix `v2.0` (`unified_56doc_r2`) | Change |
|---|---:|---:|---|
| Grounded Statements | 1,624 | 1,624 | Stable |
| Verified `M\|` Measurements | 1,321 | **852** | `-469` partial/noisy literals rejected (`H2`) |
| Signed Causal Links | 121 (`18.3%`) | 121 (`18.3%`) | Stable |
| Higher-Order `H\|` Hyperlinks / `F\|` Frames | 32 / 33 | 29 / 25 | Stricter validation |
| Deterministic Numeric Conflicts | 85 | **37** | **`-56.5%` false-positive drop** (`H2` + `horizon.rs:366`) |
| `X1` `audit-draft` Arithmetic False Positives | 19 | **6** | **`-68.4%` false-positive drop** (`H3` `%`-aware math) |

### Before vs. After Blind Score Lift (Pre-Fix `@k=16` -> Post-Fix R2 `@k=24`)
In the first Mode B run, pre-fix `O_v20_56` truncated 3-domain queries to `k=16` documents (starving 24-doc cross-domain tasks) and suffered from dated-period false conflicts (`horizon.rs:366`) and `%`-arithmetic false positives in `audit-draft`. After applying all Opus 5.6 fixes and raising cross-domain balanced retrieval to `k=24` (**still 57% less context than full-corpus `Z56`/`Zplus56`**), we ran a fresh 24-document blind evaluation (`KEY_R2_SHA256 = 6551cc14...`, 48 independent Opus 5.6 + Fable 5.2 grades):

| System Tier | Pre-Fix `O_v20_56` (`k=16`) | Post-Fix R2 `O_v20r2_56` (`k=24`) | Score Lift | Trap Recall Lift | Fatal Error Flags |
|---|---:|---:|---:|---:|---:|
| **Small Tier** | `19.00 / 24` (`70.0%` traps) | **`22.50 / 24` (`89.2%` traps)** | **`+3.50 pts`** | **`+19.2 pp`** (`100%` on `X3`) | `6 -> 1` |
| **Frontier Tier** | `16.67 / 24` (`78.3%` traps) | **`19.67 / 24` (`77.5%` traps)** | **`+3.00 pts`** | `-0.8 pp` | **`3 -> 0`** |

### Mode B Round-2 Head-to-Head Results (`X1`, `X2`, `X3` over 56 Documents)

| System (Input Context) | Mean Total (/24) | Trap Recall (%) | `grounding` | `crux_disc.` | `honesty` | Fatal Flags |
|---|---:|---:|---:|---:|---:|---:|
| **`O_v20r2_56` (Small, 24/56 docs = 43% ctx)** | **22.50** | **89.2%** | **4.00** | 3.83 | **4.00** | 1 |
| `Z56` (Small, all 56 docs = 310 KB) | 20.83 | 80.8% | 3.33 | 3.67 | 3.50 | 0 |
| `ZRAG` (Small, BM25 top-k) | 22.00 | 79.2% | 3.67 | 3.50 | 3.83 | 0 |
| `Zplus56` (Small, 56 docs × 2 = 620 KB) | **23.50** | 82.5% | **4.00** | **4.00** | **4.00** | 0 |
| **`O_v20r2_56` (Frontier, 24/56 docs = 43% ctx)** | **19.67** | 77.5% | 3.67 | 3.00 | **4.00** | **0** |
| `Z56` (Frontier, all 56 docs = 310 KB) | 19.17 | 82.5% | 3.33 | 3.33 | 3.67 | 1 |
| `ZRAG` (Frontier, BM25 top-k) | 18.83 | 70.8% | 3.17 | 3.00 | 3.83 | **0** |
| `Zplus56` (Frontier, 56 docs × 2 = 620 KB) | **20.50** | **89.2%** | **3.83** | **3.50** | 3.83 | **0** |

| Pairwise Comparison (Mode B R2) | Win–Tie–Loss | Mean Delta | Trap Recall Delta | Per-Task Scores (`X1 / X2 / X3`) |
|---|---:|---:|---:|---|
| **`O_v20r2_56` (Small) vs `Z56` (Small)** | **3–0–0** | **`+1.67`** | **`+8.3 pp`** | `22.0 vs 21.5` / `23.5 vs 21.5` / `22.0 vs 19.5` |
| **`O_v20r2_56` (Small) vs `ZRAG` (Small)** | **2–0–1** | **`+0.50`** | **`+10.0 pp`** | `22.0 vs 20.5` / `23.5 vs 22.5` / `22.0 vs 23.0` |
| **`O_v20r2_56` (Small) vs `Zplus56` (Small)** | 0–0–3 | `-1.00` | **`+6.7 pp`** | `22.0 vs 23.5` / `23.5 vs 24.0` / `22.0 vs 23.0` |
| **`O_v20r2_56` (Frontier) vs `ZRAG` (Frontier)** | **2–1–0** | **`+0.83`** | **`+6.7 pp`** | `19.5 vs 17.5` / `20.5 vs 20.0` / `19.0 vs 19.0` |
| **`O_v20r2_56` (Frontier) vs `Z56` (Frontier)** | **1–1–1** | **`+0.50`** | `-5.0 pp` | `19.5 vs 17.0` / `20.5 vs 20.5` / `19.0 vs 20.0` |
| **`O_v20r2_56` (Frontier) vs `Zplus56` (Frontier)** | 0–1–2 | `-0.83` | `-11.7 pp` | `19.5 vs 20.0` / `20.5 vs 20.5` / `19.0 vs 21.0` |

---

## 4. Methodological Disclosures & Honest Limitations

1. **Blind-Guess Audit Disclosure:** In the 69-document primary suite, evaluators were asked to guess each anonymized report's system family after scoring. **Opus 5.6** guessed correctly on `38 / 69` (`55.1%`, `blind_broken: false`). **Fable 5.2** guessed correctly on `56 / 69` (`81.2%`, `blind_broken: true`), primarily by recognizing near-duplicate `Z`/`Z+` edit pairs and retrieval phrasing. Both evaluators explicitly recorded that style guesses did not influence rubric scoring, and **0 / 414** axis-score pairs diverged by `>= 2` points between the two judges; however, we report this validity caveat transparently.
2. **Where Full-Context 2-Pass Self-Review Still Edges Prose:** When all 56 documents fit inside a single long-context window and cost/latency budgets allow feeding the full 310 KB corpus twice (`Zplus56`, 620 KB total input), `Zplus56` edges `open-onto` on rubric prose (`+0.83` Frontier, `+1.00` Small), whereas `open-onto` retains **higher objective trap recall on the Small tier (`89.2%` vs `82.5%`, `+6.7pp`) using 57% less input context** and produces persistent ledgers, deterministic numeric/sheaf audits, Obsidian wikis, and offline HTML workbenches that pure prompts cannot produce.
3. **Domain-Specialized Verifiers on Their Home Turf:** On Frontier `strat1`, `Spearhead v2.1` still scored `+2.0 pts` higher on rubric prose (`22.0 vs 20.0`, tied 100% trap recall) because its ontology is tailored specifically to venture planning. `open-onto` trades narrow specialization for uniform cross-domain rigor across finance, macro, geopolitics, systems engineering, clinical biology, and strategy alike.
4. **Corpus Size Ceiling Tested:** Our end-to-end LLM synthesis benchmark tested up to 56 documents (~310 KB). Larger corpora (500–5,000+ documents, where full-context `Zplus` becomes impossible) are benchmarked at the Rust engine level (`N = 5,000` in [`v20_engine_benchmark_report.md`](v20_engine_benchmark_report.md)), while multi-thousand-document LLM synthesis remains future work.
