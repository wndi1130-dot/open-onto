# `open-onto v4.0` — Converged Master Specification: Fibered Conservation & Priced-Assumption Engine

**Synthesis Basis:** Tri-model dialectical convergence across `V40_THEORY_ASTRA63.md` (Fibered Conservation Hypergraph, exact rational `Rat(i128, i128)` Phase-I Simplex & Farkas IIS, tree fast path, verified symmetric Simpson decomposition), `V40_DESIGN_OPUS56.md` (Priced-Assumption `Tension`/`Fork` lattice, split-year/opaque period labels, `MT`/`tonne` fix, transaction identifier joins, Draft-Complement Eye-Opener contract `N1–N7`), and `V40_CRITIQUE_FABLE52.md` (23 Chesterton Fences `F1–F23`, kill list `K1–K10`, `HEADING_REACH` table-block diagnosis, `V4-G1..V4-G8` acceptance gates) — arbitrated by **live zero-call empirical ledger autopsies (`P1–P5`)** on frozen `OOS-v3.1` and `N = 100` Haystack vaults.

---

## 0. Hard Empirical Facts That Determined Scope (`[V]` Pre-Build Autopsy)

Before designing any Rust module, zero-call forensics on the frozen `v3.1.0` extractions (`2,399` `M|` lines in `OOS-v3.1`; `1,351` in `N = 100` Haystack) settled four critical hypotheses:

1. **Account 0 Violation (Silent Ingest Loss = `35.1%–36.3%`):** `extract.rs` silently discarded **`842 / 2,399` (`35.1%`)** `M|` records in `OOS-v3.1` and **`490 / 1,351` (`36.3%`)** in `N = 100` Haystack before ledger commit — including `22.5% of revenue` (the missing `Helios` trap leg!), `GBP 8,400 per 28-day cycle`, `GBP 4,704 per 28-day cycle`, `31.25% of ITT`, `132 (41.9%)`, `60/315 (19.0%)`, and `N = 640`. Because these died pre-ledger, `conserve` reported `skipped_unit = 0` (survivorship bias).
2. **Period Losses Are Split-Years, Ranges & Table Reach (`0` Invented Dates in `cust1`):** Of `cust1`'s `222` ungrounded periods, **`0` were invented**, **`161 / 222` (`72.5%`)** were split-years/ranges (`FY 2023-24`, `2023/24`, `2023-04-01..2024-03-31`), and **`96 / 222` (`43.2%`)** failed `HEADING_REACH = 4` because table rows counted individually. In `grid1`, **`51 / 58` (`87.9%`)** were split-years/ranges (`DY 2026/27`). In `pharm1`, **`60 / 110` (`54.5%`)** were verbatim clinical study timepoints (`Month-12`, `Day 7`, `28-day cycle`). In `hay100`, **`109`** were `end-CY2025` / `end-2023`.
3. **Missing Mass Unit Conversion:** `cust1` had `50` `MT` and `55` `kg` measurements that never met because `units.rs` lacked `t`/`tonne`/`MT` -> `1,000 kg`.
4. **Unlicensed Buckingham-Π Killed by Target–Decoy Null (`P4`):** Dimension-only product search produced **`38.3%` FDR (`pharm1`), `15.0%` FDR (`grid1`), and `32.4%` FDR (`cust1`)** against permuted decoys — well above the `5%` kill threshold. **PERMANENTLY KILLED.**

---

## 1. Hard Architectural Constraints (Non-Negotiable `F1–F23`)

- **Rust 2024**, `#![forbid(unsafe_code)]`, 100% synchronous, **`0` new external crates** (`14` frozen dependencies in `Cargo.lock`).
- **Backward compatibility:** Ledgers `v1–v4` load and replay cleanly with zero rewrites. Optional additive `R|` law records and new period/facet metadata bump written batches to `LEDGER_VERSION = 5` only when used (`v4`-only batches stay `v4`).
- **Zero hardcoded domain dictionaries:** No domain names (`FOB`, `ICER`, `ELCC`, `UCAP`, `BAPA`, etc.) or English posture word lists in `onto-core`.
- **Single-pass shared `Index`:** `conserve` and `vault_bundles` build `Index` once per snapshot (fixing `v3.1`'s 4× rebuild).
- **All `395` existing workspace tests + `3` compile-fail doctests pass unmodified.**
- **MCP `g3` toolset** stays strictly at `8` tools.

---

## 2. The 5 Core `v4.0` Modules & Exact Specifications

### 2.1 Pillar 1 — Conservation of Observations (Account 0), Exact Ingest, Units & Periods
**Files:** `extract.rs`, `units.rs`, `period.rs`, `grounding.rs`, `model.rs`, `conservation.rs`

1. **Account 0 (`IngestAccount`):** Track `emitted_m = stored_m + rejected_m` with structured rejection counters (`raw_unparseable`, `not_verbatim`, `bad_kind`, `ambiguous_entity`, `malformed_line`) inside `ExtractionStats` / `ObservationBlock` and surface them in `conserve --json` so silent drops can never hide.
2. **Safe Verbatim Literal Recovery (`extract.rs`):**
   - **Trailing denominator phrase:** If `raw_lit` is verbatim in the cited quote and `units::parse_measure` fails, check `extract_measures_spanned(raw_lit)`. If the leading span starts at byte `0` and the remaining tail starts with a grammatical denominator marker (`"of "`, `"per "`, `"/"`) containing no second competing value (`spans.len() == 1`, or a unit denominator like `"per 28-day cycle"`, `"per 80 mg tablet"`, `"per million hours"`, `"/QALY"`, `"/MW-day"`): accept the leading `(lo, hi, unit)` AND populate `per_denominator` (if empty) from the verbatim tail!
   - **Sample-size prefix (`N = 640`, `n=320`):** If `raw_lit` matches `^[Nn]\s*=\s*(.+)$` verbatim in quote and the RHS parses as a clean finite measure, accept it.
   - **Compound count + percentage (`132 (41.9%)`, `60/315 (19.0%)`, `58.4% (184/315)`):** When `raw_lit` is verbatim in quote and matches an explicit parenthesized `(count + %)` or `(% + num/den)` form: emit the value matching `kind` (`Intensive` -> the `%`, `Stock/Flow` -> the leading count; and if `num/den` is printed, record `per_denominator` when empty).
   - **Metric-Header Currency Recovery (`quotient.rs` / `extract.rs`):** If `unit == "1"` (dimensionless) and `metric` ends with a parenthesized 3-letter ISO currency code `(EUR)`, `(USD)`, `(GBP)`, `(JPY)`, `(CNY)`, `(KRW)` that is printed in the quote/header, inherit that currency unit at read/ingest time.
   - **Accounting Parentheses (`units.rs`):** Parse standalone financial negatives like `(1,204)` or `($12.5M)` / `(EUR 1.2M)` as negative `[-hi, -lo]`, strictly excluding parenthesized percentages `(41.9%)` or citations `(2024)`.
3. **Mass Tonne Conversion (`units.rs`):**
   - Add exact SI mass alias `t`, `tonne`, `tonnes` = `1,000 kg`.
   - For `MT` (ambiguous between metric tonne and megatonne), resolve `MT` = `1,000 kg` ONLY when the source document explicitly prints `metric ton` / `metric tonne` OR co-prints `kg` in the same vault/document context without `MtCO2`/`megaton`; otherwise keep custom `MT` (Opus §2.4 safety rule).
4. **Split-Year, Range, Closing-Instant & Opaque Label Periods (`period.rs` + `grounding.rs`):**
   - **Fix `2011/12` bug (`period.rs`):** Before trying `YYYY/MM`, check whether `YYYY/YY` or `YYYY-YY` satisfies `YY == (YYYY + 1) % 100` (e.g. `2011/12`, `2023-24`, `2026/27`). Parse these as **`Period::SplitYear { cal, start_year, end_year }`** (preserving `Cal::Fiscal` for `FY 2023-24`, `Cal::Delivery` or labeled calendar for `DY 2026/27`, `Cal::Civil` for bare `2023/24`) — NEVER as December!
   - **Date Ranges & Closing Instants:** Parse explicit ranges (`2023-04-01..2024-03-31`, `2023-04..2024-03`, `2021-2025`, `2021..2022`) as typed `Period::Range { start, end }`. Parse `end-CY2025`, `end-FY2025`, `end-2023`, `year-end 2025` as typed end-of-period instants preserving `Cal::{Civil, Fiscal}`!
   - **Opaque Verbatim Labels:** Allow verbatim non-calendar study/cycle timepoints printed inside the cited quote (`Month-12`, `Month 12`, `Day 7`, `28-day cycle`, `steady-state`) to ground as `Period::OpaqueLabel(canonical)` — equal ONLY to themselves, never ordered or merged with calendar dates!
   - **Table-Block Reach (`grounding.rs`):** In `section()`, treat a contiguous table block (pipe or space-aligned rows) as **1 block** rather than counting each data row separately against `HEADING_REACH = 4`, recovering table rows under a dated heading while preserving `F2`, `F3`, `F4`, `F6` (dated quote blocks borrowing; vague dates block; title lines never count).
   - **Stated-Only Checked `DocHeader` Grounding (`grounding.rs` + `twins.rs`):** When a period was **explicitly stated by the model** (NEVER silent fill!) and failed Quote/Column/SectionHeader with NO intervening/vague date blocking it, allow grounding against a single unambiguous reporting-period header field in the document's pre-body block (top lines before body, e.g. `Period: FY 2023-24` / `Delivery Year: DY 2026/27` — rejecting filing/publication dates like `Filed: 2026-02-14` or competing multi-date headers). Record `PeriodVia::DocHeader` and enforce Fable's guard: **two `DocHeader`-only readings may NOT emit a `Tension` without at least one Quote/Column/Section-grounded side** (counted, or `Cost 1 Fork`). Add **`DocHeaderShift`** to `twins.rs` and verify `0 / 25` stale admissions!

---

### 2.2 Pillar 2 — Priced-Assumption Algebra (`Cost 0 = Tension`, `Cost 1 = Fork`) & Read-Time Facets
**New module:** `crates/onto-core/src/facet.rs` + updates in `quotient.rs`, `quantity.rs`, `pack.rs`

Every finding carries an explicit `assumption_cost: u8` and `assumptions: Vec<String>`:
- **`Cost 0` -> `BundleKind::Tension`:** Zero unverified assumptions. Subject to `O9` `check_discharge`.
- **`Cost 1` -> `BundleKind::Fork`:** Exactly ONE explicitly named assumption (rendered as a concise question showing both sides and the named assumption). Opt-in / non-blocking on `O9` unless explicitly requested.
- **`Cost >= 2` -> Counted only (`multi_assumption_suppressed`), NEVER emitted.**

Read-time facet rules (100% pure function of record + vault, zero English dictionaries, preserves `F7`/`F11`/`F13`):
- **Rule B1 (`Cost 0` — Redundant Currency Token):** Strip a currency token from `basis` ONLY when it equals the record's own parsed currency unit (`FOB EUR` on a `EUR` row -> `FOB`; never strip `USD` on a `EUR` row).
- **Rule B2 (`Cost 1` — Unprinted Basis Note):** Check if the `basis` phrase's tokens appear in the cited statement quote or its row/column/heading. If unprinted (e.g., `"verified scale"`, `"trial result"`), keep the strict key for `Cost 0`, AND allow a `Cost 1` `Fork` candidate under the stripped key, naming `"assumption: unprinted basis note '<X>' does not change accounting scope"`.
- **Rule B3 (`Cost 1` — Printed Basis/Attribution Mismatch):** Reality-status markers (`f`, `E`, `forecast`, `target`, `guidance`, `estimate`, `pro forma`, `preliminary`, `budget`, `design`, `consensus`, `hypothetical`) stay locked in the key (`CX-1.1` fence — NEVER relaxed!). For two readings of the exact same `(entity, metric, period, kind, per, net_of)` that differ ONLY in non-reality-status basis strings (e.g. `Boreal`'s `"reported"` vs `"verified by physical serial-number reconciliation"`, or `Helios`'s `"audited"` vs `"audited consolidated"`), allow them to meet at **`Cost 1` (`Fork`)** naming the exact separator `"basis differs: <A> vs <B>"`, strictly subject to cross-source requirement (`source_a != source_b`, preventing `G3` single-document conflicts!).
- **Transaction Identifier Extraction (`quotient.rs`):** Extract high-entropy printed reference tokens (`[A-Z]{2,}-[\w-]*\d[\w-]*` or `#[A-Z0-9-]{4,}` or mixed alpha+digit tokens of length `>= 5` containing at least 1 digit and 1 letter/hyphen, excluding dates and unit literals) appearing in **`2..=5` distinct documents** in the vault. Store `doc_identifiers: BTreeMap<String, BTreeSet<SourceId>>` for `E6 Dark Documents` and cross-document transaction linking.

---

### 2.3 Pillar 3 — Exact Rational Proof Engine & Licensed Linear/Bilinear Conservation
**New modules:** `crates/onto-core/src/rat.rs`, `crates/onto-core/src/certify.rs`

1. **Exact Checked Rational (`rat.rs`):**
   - `Rat { n: i128, d: i128 }` (canonical reduced, `d > 0`, checked `add`/`sub`/`mul`/`div`/`cmp_checked`, returns `Option`/`Result<_, Stop::Overflow>` — zero panic, zero float fallback, `0` external crates).
   - `BoxQ { lo: Rat, hi: Rat }` parsed directly from printed literal mantissa `m` and scale `s` (`[(m - 1/2)q, (m + 1/2)q]`), plus **coarse trailing-zero stress test** (Opus §2.3: if a conflict disappears under half a unit of the last non-zero digit, mark `rounding_dependent` and downgrade from `Tension` to `Fork`!).
2. **Exact Linear Feasibility, Tree Fast Path, Farkas Dual & Minimal IIS (`certify.rs`):**
   - **Tree Fast Path (`O(V + P)`):** For acyclic aggregation roll-ups (journal-to-account-to-statement trees, `FinBalance`-class totals), exact upward interval Minkowski sum + downward realization with exact dual witness composition on empty intersection.
   - **Bounded Exact Phase-I Simplex (`max_vars = 32`, `max_rows = 96`, `max_pivots = 256`, Bland's rule):** Runs ONLY on small coupled linear components where propagation did not settle feasibility. Produces either a verified `Point(Vec<Rat>)` or an independently re-verified **Farkas Dual (`y >= 0, A^T y = 0, b^T y = -δ < 0`)** + deletion-minimized **IIS (`<= 5` quotes)**!
   - **Independent Checker (`verify_dual` & `verify_iis`):** Pure standalone verification function re-evaluating every original row from source leaves — zero trust in solver state!
3. **Licensed Law Sources ONLY (`K1/K3` fence strictly enforced!):**
   - **Exact Rational Gauge Cycle Replay:** Verify every `gauge` cycle via exact rational product (`∏ h_i < 1`, eliminating `ln` float rounding risk!).
   - **Enhanced Stock-Flow Conservation (`scale.rs` + `certify.rs`):** Generalize stock-flow matching so `"closing battery inventory"` (`stock`) binds with `"battery inventory inflow"` / `"battery inventory outflow"` (`flow`) when the shared stem (`"battery inventory"`) matches on the same entity & unit (exact `Cost 0` when basis matches, `Cost 1 Fork` when only non-reality basis differs — deterministically catching `Boreal`'s `240 + 95 - 40 = 295 != 345 MWh`!).
   - **Numerator-Binding Rule for Licensed Ratios (Fable R2):** When an intensive ratio has an explicit `per` denominator matching an existing stock/flow entity-metric in the same period/unit-compatible family (`units × unit_mass = total_mass`, `ICAP × ELCC = UCAP`), bind the product/quotient cleanly ONLY on unique match (`Hit::One`, never `Many`) and check exact rational enclosure (`Cost 0` if dimensions & `per` printed, `Cost 1` if dimensionless ratio needs explicit `per` link).
   - **Licensed Additive Laws:**
     - `net_of` deductions (`gross - ∑ deductions = net`, `Cost 0`),
     - `part_of` non-negative upper bound (`∑ parts <= whole`, `Cost 0`, catching overshoot without assuming exhaustiveness!),
     - Optional Ledger `v5` `R|<sum|product|at_most>|<result>|<+a;+b;-c>` lines ONLY when every operand token appears verbatim in the cited statement quote (`F14`),
     - **Witnessed Multi-Column Table Identities:** For space-aligned or pipe tables with an explicit summary row across `>= 2` non-proportional numeric columns, accept an additive identity ONLY when chance bound $E = C \prod_j \rho_j \le 10^{-3} / T$ (`Cost 0` inside table, `Cost 1` across docs).

---

### 2.4 Pillar 4 — Interval-Safe Contrast & Simpson's Paradox Detector
**New module:** `crates/onto-core/src/contrast.rs` (superseding `audit_mix_shift` after parity verification)

1. **Fix `v3.1` Non-Collapsibility Defect (`conservation.rs`):** In `subgroup_checks`, require a non-empty printed `per` denominator before firing `ConvexHull` or `Complement` violations (fixes false alarms on pooled hazard ratios, odds ratios, and indices).
2. **Strict Interval Reversal Check:** Generalize comparisons across any single varying coordinate (`period`, `arm`, `cohort`, `basis`). Compute outer rational/interval enclosures for $D_i = r_{i,1} - r_{i,0}$ and $D = R_1 - R_0$, requiring **strict interval sign exclusion** (`inf D_i > 0 && sup D < 0` or vice versa — fixing `scale.rs` midpoint rounding vulnerability `CX-3.9`!).
3. **Exact Symmetric Decomposition:** Output within-rate contribution $\sum_i \frac{w_{i1}+w_{i0}}{2}(r_{i1}-r_{i0})$ + mix-shift contribution $\sum_i \frac{r_{i1}+r_{i0}}{2}(w_{i1}-w_{i0})$ as **`BundleKind::Reversal`** — informative structural signal, NEVER misclassified as a `Tension`!

---

### 2.5 Pillar 5 — Non-Coercive "Eye-Opener" Compiler (`onto frontier` & `pack --expand`)
**New module:** `crates/onto-core/src/frontier.rs` + CLI commands `onto frontier` and `onto pack --expand [--complement <draft.md>]`

1. **6 Deterministic Signal Cards (`Card`, plain analytical prose — ZERO `H¹` / category-theory jargon!):**
   - `E1` **Obstruction:** Certified `Cost 0` Tension (IIS / rational cycle) with exact quote support.
   - `E2` **Missing Leg:** Licensed law with 1 unbounded variable -> pre-committed implied interval `[a, b]` and SHA-256 commitment hash.
   - `E3` **Unexplained Residual:** `whole - ∑ parts` excludes `0` and exceeds `10%` of `whole`.
   - `E4` **Live Flip:** A threshold/comparison flips sign between two **actually printed** corpus readings of the same input variable (e.g. list price vs net price -> ICER flips across threshold!).
   - `E5` **Strict Reversal:** Interval-verified Simpson reversal (`contrast.rs`) with rate vs mix decomposition.
   - `E6` **Dark Linked Documents:** Documents in the vault that share a high-entropy transaction identifier (`P3`) or exact entity with the retrieved evidence/draft, yet were NOT retrieved or cited!
2. **Strict Non-Coercive Contract (`N1–N7`):**
   - `onto pack` (default) stays **100% backward-compatible** (mandatory `Tension` bundles + ≤3 gated `Distinction`s; silent when empty).
   - `onto pack --expand` adds an opt-in `expansion` section capped at `<= 5` cards and `<= min(budget/5, 600)` tokens, AFTER reserving `>= 50%` for relevance and fixing mandatory bundles. Unused expansion budget returns to relevance passages.
   - `onto pack --expand --complement <draft.md>` (or `onto frontier --complement <draft.md>`) filters out every signal already covered in `<draft.md>` (`Σ \ D₀`), returning **empty / byte-identical** if nothing new remains!
   - **`O9` Discharge Isolation:** `check_discharge` checks ONLY `BundleKind::Tension` in `packet.bundles.chosen` — NEVER `Fork`, `Reversal`, or `frontier` `Card`s!

---

## 3. Pre-Registered `v4.0` Acceptance Gates (`V4-G1..V4-G8`)

- **`V4-G1` (Zero-Harm Superset):** All `395` existing tests pass unmodified; `0` warnings; `0` unsafe; `14` frozen crates (`0` new); `boteye 7/7`; `56-doc` `7/7` real conflicts preserved (`0` false); `G3 = 0/48` on OOS + **`0/148` expanded single-doc noise** across all 100 Haystack docs + 48 OOS docs; `G3c = 0` `Tension` bundles on all `CTRL` tasks; `E3 = 0`.
- **`V4-G2` (Deterministic Recall Leap):** On frozen dev replays (zero LLM calls!): recover `>= 50%` of the `842` silent ingest drops; lift `cust1` survival `20.68% -> >= 45%`; catch **`>= 2/4`** `N=100` Haystack traps deterministically (at `Cost 0` or `Cost 1 Fork`, up from `1/4`) AND `>= 1` genuine deterministic catch/fork per `OOS-v3.1` domain (`0` false `Tension`s). On brand-new temporally sealed `OOS-v4` / `LedgerScale-150`: `>= 40%` catchable deterministic recall, `0` `CTRL` `Tension`s.
- **`V4-G3` (Exact Proof Soundness):** Standalone Fourier-Motzkin oracle cross-check across `1,000+` seeded small rational systems (`0` wrong answers, `0` unsound certificates, `0` invalid IIS minimality claims).
- **`V4-G4` (Period Provenance):** `G4` `HeaderPeriodShift = 0/25` AND new `DocHeaderShift = 0/25` stale admissions; `FyCySwap >= 23/24`; `2011/12` never misparsed as December.
- **`V4-G5` (Performance):** `N = 100` Haystack `conserve --json` warm p95 **`< 250 ms`**; `56-doc` faster than `v3.1`'s `319.2 ms` (thanks to shared single `Index`!).
- **`V4-G6` (Non-Saturated `LedgerScale-150` Multi-Doc Aggregation):** Program-scored exact numeric balance + doc-set F1 + contradiction catch across `{MR-Z, O_rel (retrieval-only), O_v31, O_v40, O_v40_placebo}` on `DeepSeek 1214` & `GLM-5.4` (pre-calibrated baseline in `30–70%`!).
- **`V4-G7` (Frontier `EyeOpener-Blind` Pilot):** Draft-Complement (`F2 + v4`) vs `F2` vs `F2 + Placebo` blind-judged by an independent judge outside writer lineage (`0` leaks, explicit arm confusion matrix, non-inferior precision + verified non-obvious discovery!).
- **`V4-G8` (Honest Subtraction):** Every new mechanism is tested by ablation; any mechanism with zero marginal catch or `G3`/`G3c` harm is stripped before `v4.0.0` release.
