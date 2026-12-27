# `open-onto v4.0` — Competing Architecture: Certified Laws, Priced Assumptions, Draft-Complement Signals

Author: Opus 5.6, independent theorist. Base: `e87e3b5` (`v3.1.0`). Read-only review of the repository.

Labels: **[V]** read in code, or in a source opened this session. **[R]** number from the repository's own reports, not re-measured. **[C]** arithmetic done here. **[?]** inference or forecast. Nothing was compiled or run. The `OOS-v3.1` corpora, trap specs and extraction replies are not in this repository, so every per-trap statement comes from the theme lists in report §4–§5.

---

## 0. The design in one page

**Thesis.** `v3.1` fails because it has two verdicts, *same slot* and *different slot*. Any uncertainty about basis, period or law becomes "different slot", which means silence. Loosening the merge would buy recall with false conflicts. `v4.0` makes the uncertainty part of the output: every finding carries the list of assumptions it needs, and the kernel limits that list to one.

Three mechanisms:

1. **Certified laws.** A quantity relation is an integer-coefficient row in one of two charts: raw values for sums, logarithms for products. A contradiction is an elementary vector of the row space whose interval sum excludes 0. The existing gauge cycles are the special case where every row has two unknown amounts.
2. **Priced assumptions.** A finding with 0 assumptions is a **Tension**. With exactly 1 it is a **Fork**: a question that names the assumption and shows the quotes. With 2 or more it is counted and never shown.
3. **Draft-complement signals.** The frontier model answers first, unaided. The kernel then shows only signals the draft does not already cover, as questions. If nothing is left, the draft is returned byte-identical.

**What I would not build:** an LP solver, a new cohomology module, an English posture dictionary, a fuzzy basis merger, or a mandatory audit checklist.

**Cheapest way to kill this design:** count whether all legs of the 15 missed traps exist in the stored extractions (§6, F0). If they do not, no algebra helps and the work belongs in extraction.

### 0.1 Where the brief and the files disagree

| Brief | What I found | Consequence |
|---|---|---|
| "`H1` quote-only period grounding" | `grounding.rs:634-719` already grounds by quote, then column header, then nearest section heading; `PeriodVia` has six values **[V]** | A two-valued `PeriodSource` would be a step back. The missing cases are the document header block, and rows that need no period at all |
| 222 dropped rows explain the `cust1` gap | 614 rows, about 127 survive, about 487 lost; 222 is 46% of the loss **[C]** | Recovering all 222 caps `cust1` at **56.8%**. The other ~265 losses have another cause |
| Posture in `<basis>` lowers survival | `basis` only splits slots (`quotient.rs:749`); it never drops a row **[V]** | Fragmentation hurts cycles, not survival. They need separate metrics |
| Zero unit drops | `MT` parses as a custom unit, not as 1,000 kg: the prefix table has no `t` or `T` base (`units.rs:138-182`) **[V]** | `kg` and `MT` can never meet. "0 skipped" hid a broken conversion in the weighbridge trap |
| FinBalance replay adds +26 to +41 pp | That is the gap between stated and replayed sheets for **four of six** models. GPT-5: **−0.2 pp**. Grok-4.3: +4.0 pp **[V]** | Replay helps models that aggregate badly. It is not evidence that a frontier model gains |
| 46% ceiling | On 480 standard records (GPT-5, 0.465). Findings of EMNLP 2026 **[V]** | Quote it with that scope |
| "Zero domain hardcoding" | `flow_leg` matches English and Korean words (`quantity.rs:470-489`); `CHANGE_WORDS` and `averages` are word lists **[V]** | v4 should shrink these lists, and stop claiming zero |
| Trap classes `Type I–V` | Not defined anywhere in `docs/` or `crates/` **[V]** | I define them in §1.2 |

### 0.2 Three `v3.1` statistics to correct before building on them

- **`κ = 1.000` on trap verdicts is undefined.** All arms scored 100%, so both judges said "caught" 72 times out of 72. Expected agreement is then 1 and κ is 0/0. Report raw agreement plus the marginals.
- **Zero-event gates are weak.** Exact 95% upper bounds **[C]**: `G4` 0/25 → 11.3%; `G3` 0/48 → 6.1%; `CTRL` 0/6 → 39.3%. Certifying ≤ 1% needs 299 clean trials.
- **Survival does not predict catches.** `pharm1` survived at 50.09% and caught nothing. Replace survival as the headline with **closable laws**: laws whose legs are all present and comparable.

---

## 1. Failure taxonomy

### 1.1 Loss stages

A trap is caught only if it passes every stage. `v3.1` measures only stage 3.

| Stage | Question | `v3.1` status |
|---|---|---|
| S1 Leg present | Is each number in the ledger? | Unmeasured per trap |
| S2 Leg typed | Are unit and period representable? | Two defects below |
| S3 Leg indexed | Does the row survive `Index`? | Measured, 37.96% pooled [R] |
| S4 Legs co-keyed | Do legs share entity, period, basis? | Breaks on free-text basis |
| S5 Law known | Does the kernel know the equation? | Two-term ratios, growth, one stock-flow bridge, part/whole rates |
| S6 Violation certified | Is it outside rounding? | Works for cycles |

Defects found by reading:

- **Split years cannot be represented.** `2026/27` reads as `Open`, so `parse` returns `None` (`period.rs:281-289`) **[V]**. That is `grid1`'s native delivery year. Worse, `2011/12` without a label reads as **December 2011**, because `year_first` tries `YYYY/MM` first (`period.rs:558-578`) **[V]**.
- **Basis is never checked against the text.** A period must be printed to count; a basis need not be. An observer's own phrase splits a slot as strongly as `ITT`. The extraction prompt also never says what `basis` means (`extract.rs:33`, rules) **[V]**.
- **The hull check fires on ratios that are not averages.** `subgroup_checks` accepts any dated intensive metric, even with an empty `per` (`conservation.rs:1936-1944`) **[V]**. A pooled hazard or odds ratio can lie outside its subgroup values with no confounding, so this rule can report a false `ConvexHullViolation`. It did not fire in `G3`, but `v4` adds subgroup structure and would expose it.
- **`LatticeRelation::Sum` has no production caller.** Only tests construct it **[V]**. The missing part is not a sum solver but a source of sum laws.

### 1.2 Trap classes and minimal primitives

| Class | Definition | Minimal primitive |
|---|---|---|
| **I Additive** | A total and its parts do not add up | Raw-chart law |
| **II Multiplicative** | Product, quotient, conversion or uplift does not close | Log-chart law, coupled to raw |
| **III Aggregation** | Strata and whole disagree in direction | Contrast pair over a partition |
| **IV Perimeter** | Same name, different membership or version | Set order and version siblings |
| **V Definition or status** | Same quantity under another basis, status or threshold | Facets, one-assumption Fork, live flip |

### 1.3 The 15 missed traps

"A0" means zero assumptions, "A1" means one. All forecasts are **[?]** and assume S1 holds. The report lists five `pharm1` themes for four traps, so that mapping needs the locked spec.

| Theme | Class | First broken stage | Primitive | Forecast |
|---|---|---|---|---|
| `pharm1` interim vs final OS boundary | V | S5 | `p ≤ α` as an inequality, evaluated per data cut | A1 |
| `pharm1` RPSFTM rejection | V | S4 | Distinction ITT vs RPSFTM. *That a regulator rejected it* is not arithmetic | Distinction only |
| `pharm1` ECOG reversal | III | S5: `v3.1` contrasts periods, not arms | Contrast on any single coordinate | A0 if the table parses |
| `pharm1` net-price ICER | II + V | S5 | `ICER = ΔC/ΔQ`, then a live flip between list and net price | A0 or A1 |
| `pharm1` death sweep, NNT | II | S5 | `NNT · ARR = 1`, `ARR = r₀ − r₁` | A0 for NNT only |
| `grid1` LOLE vs LOLH | V | S2 (split year) | Opaque period, distinction | A1 |
| `grid1` ELCC → UCAP | II | S5 | `UCAP = ICAP · ELCC`. Dimensions cannot help: MW × 1 = MW | A0 if `per` is printed, else A1 |
| `grid1` N-1 / N+1 deliverability | I | S5 | `deliverable ≤ limit` | A1 |
| `grid1` EFORd | II | S5 | `UCAP = ICAP · (1 − EFORd)` | A1 |
| `cust1` FOB/CIF mirror gap | I | S3, S5 | `CIF = FOB + F + I`. Re-export routing stays a residual | A0 for the sum |
| `cust1` EU-28/27, HS2017/2022 | IV | S5 | Version siblings under one comparison | A1 |
| `cust1` BAPA FX and uplift | II | S5 | `SGD = USD · fx · (1 + u)` | A1 |
| `cust1` weighbridge mass | II | S2 (`MT`) | Tonne fix, then `count · unit mass = total` | A0 |
| Haystack `Boreal`, `Helios`, `Orion` | II | S4 | Unprinted basis stops splitting | A0 or A1 |

Forecast across the 15: 4–6 at A0, 8–11 at A0 or A1. **If A0 + A1 stays below 5, this engine is not worth shipping.**

---

## 2. The algebraic engine

### 2.1 Facets: Basis, Posture, Perimeter

Definitions by *effect on the number*, not by vocabulary:

- **Basis**: a convention that changes the number for the same members (FOB, ITT, net).
- **Perimeter**: which members are counted (EU-27, ECOG 1, adults ≥ 65).
- **Posture**: who vouches for the number and how firmly (claimed, audited). Changing it leaves the target quantity the same.

A posture difference therefore never explains a value difference. "Claimed 180B" against "audited 180M" is a conflict *about one quantity*, with posture as its separator. That is why posture must leave the slot key and stay in the witness.

**Rules, in order.** None consults an English word list.

| Rule | Test on each basis phrase | Result | Cost when merged across |
|---|---|---|---|
| B1 Redundant | Its tokens repeat the row's own unit, period, entity, metric or `per` (`FOB EUR` on a EUR row → `FOB`) | Remove token | 0 |
| B2 Unprinted | It is not in the number's clause, row or column header, or nearest heading | Keep as a note; does not split the slot | **1** |
| B3 Perimeter | It resolves to a vault entity, a `part_of` member, a version sibling, or carries a comparison (`<65`, `N-1`) | Move to perimeter | 1 |
| B4 Posture | It equals the statement's speaker or source, or was stated in the new `F` line | Move to posture | 0 if stated and printed, else 1 |
| B5 Default | Anything else | Stays basis, splits the slot | 1 |

B2 is the main lever and needs no new extraction. Its danger is real: a model may correctly infer `ITT` from a distant section, and dropping it would merge ITT with RPSFTM. That is why B2 costs 1 and can only yield a Fork, never a Tension.

**A learned posture test is too data-hungry.** One could call a token posture if values agree across minimal pairs differing only in that token. With a Wilson lower bound of 0.8, that needs at least 16 agreeing pairs and no failures **[C]**. An 8-document corpus will not supply them. Keep it as a diagnostic.

**Grammar change, additive.** `M` ends in a free cue that may contain `|`, so fields cannot be appended. Use a follow-up line:

```
F|<posture_or_unknown>|<perimeter_or_unknown>
R|<sum|product|at_most>|<result>|<+a;+b;-c>
```

`F` attaches to the preceding `M`, `R` to the preceding `C`. Old replies parse unchanged. The prompt gains the three effect definitions above. An `R` line whose terms do not all occur in the cited text is kept as a proposal, not as a law.

### 2.2 Laws and licences

```rust
pub enum Chart { Raw, Log }
pub enum Sense { Equal, AtMost }              // AtMost adds a slack in [0, ∞)
pub enum Licence {
    Printed { statement: StatementId },       // the text states the relation
    Witnessed { fits: u16, log10_chance: f64 }, // the corpus demonstrates it
    Proposed { lineage: String },             // a model suggested it
}
pub struct Law { chart: Chart, sense: Sense, terms: Vec<(VarId, i8)>, licence: Licence }
```

| Source of a law | Licence | Cost |
|---|---|---|
| `net_of = {a, b}`: `gross − a − b = net` (field exists today) | Printed | 0 |
| Ratio with `per` (exists today) | Printed | 0 |
| `R` line whose terms are all in the quote | Printed | 0 |
| Table identity, used in the same table | Witnessed | 0 |
| Table identity, carried to another document | Witnessed | 1 |
| `part_of` with non-negative amounts: `Σ parts ≤ whole`, parts known disjoint | Printed | 0 |
| `part_of` as an equality | needs exhaustiveness | 1 |
| Domain knowledge from a model (`CIF = FOB + F + I`) | Proposed | 1 |

So domain knowledge enters as *data with a price*, never as Rust.

**Witnessed identities.** Table sum discovery has prior art: AggreCol (EDBT 2022) detects sums, differences, averages, divisions and relative changes in CSV files. I claim no novelty for detection. The new use is to carry an identity the corpus has demonstrated to a place where it fails.

The acceptance rule controls chance. With `C` candidate equations in a table and `ρ_j` the share of the value range inside the rounding window in column `j`, the expected number of accidental fits is

`E = C · Π_j ρ_j`

For 12 rows and `ρ = 10⁻³` **[C]**:

| Search space | Candidates | 1 column | 2 columns | 3 columns |
|---|---:|---:|---:|---:|
| Contiguous runs next to a total | 110 | 0.11 | 1.1 × 10⁻⁴ | 1.1 × 10⁻⁷ |
| Any signed 2–3 legs | 15,840 | **15.8** | 0.016 | 1.6 × 10⁻⁵ |

Accept when `E ≤ 10⁻³ / tables in the vault`. A single invoice column proves nothing by itself; ten invoices with the same row labels can. Two guards: columns that are proportional to each other count once, and a law must fit every column except at most the one it accuses.

### 2.3 Contradictions as elementary vectors

Let `A` be the integer matrix of laws in one chart, with a box `I_v` for each variable. A stated number has its rounding interval; an unstated one has `(−∞, ∞)`.

**Theorem (Rockafellar, *Convex Analysis* 22.6; also called Minty's lemma).** Exactly one holds: some `x` satisfies `Ax = 0` with every `x_v ∈ I_v`; or some elementary (support-minimal) vector `z` of the row space of `A` has `Σ_v z_v·x_v > 0` for all `x_v ∈ I_v`. *(I confirmed the attribution from search excerpts and did not open the book.)*

Consequences:

1. **Unstated quantities vanish by themselves.** An unbounded box forces `z_v = 0`, so a certificate contains only stated numbers.
2. **`v3.1` is a special case.** If every law links two unknown amounts through one stated ratio, elementary vectors are simple cycles. `gauge_conflict` stays unchanged for those.
3. **One quote per number.** Only one end of each box is active, given the sign of `z_v`. The certificate cites the statement that supplies that end, not all agreeing ones.
4. **No LP solver is needed.** With a cap on certificate size, enumeration suffices.

**Algorithm.**
1. Run the existing Bellman–Ford on two-amount log laws.
2. For laws with three or more terms, start from each row. Eliminate a shared variable with another row, keeping `i64` coefficients reduced by their gcd. Combine at most **3 laws**.
3. Reject any combination with an unbounded variable or more than **5 quotes**, counting quotes that license a law.
4. Evaluate `Σ z_v I_v` with outward rounding (`f64::next_down` / `next_up`; the workspace already requires Rust 1.89).
5. Emit if 0 is excluded and total cost is at most 1. Count the rest as `wide_contradictions` and `multi_assumption`.

This is **sound** for every emitted certificate. It is **complete only** for contradictions using at most 3 multi-term laws and 5 quotes. The report must say so.

**Rounding guard.** `literal_interval` reads `200,000` as ±0.5. Trailing zeros often mean coarser rounding. Recompute with half a unit of the last *non-zero* digit. If the contradiction disappears, label it `rounding_dependent` and do not show it as a Tension.

**Arbitration.** Today, two conflicting readings make `agreed` return `None`, which removes that quantity from every other check. Instead, test each reading separately. If one satisfies an independent law and the other does not, say which reading the balance supports. This turns "A and B disagree" into "B breaks the balance", without calling A true.

### 2.4 Bilinear closure

A product is linear in logarithms: `ln total = ln count + ln unit_mass`. Mixed laws need both charts:

- `ICER = (C₁ − C₀) / (Q₁ − Q₀)`: differences in raw, quotient in log.
- `UCAP = ICAP · (1 − EFORd)`: complement in raw, product in log.
- `SGD = USD · fx · (1 + u)`: uplift in raw, product in log.

`exp` and `ln` are monotone, so an interval moves between charts exactly and carries its quotes and cost along. Alternate until nothing tightens, at most 4 rounds. This coupling is **sound but not complete**. A variable whose interval touches 0 does not enter the log chart.

**Safety conditions for a product law:**
1. Dimensions balance. This is necessary and never sufficient.
2. If any factor is dimensionless, dimensions say nothing. The law then needs a printed `per`, a printed relation, or a witness.
3. Entity and period agree, or the shared-identifier join of §2.6 holds.
4. Exactly one candidate fills each leg. Two candidates mean silence, as `Bound::Ambiguous` does now.

**Fix units first.** Add `t`, `tonne`, `tonnes` as 1,000 kg. `MT` is ambiguous (metric tonne or megatonne), so read it as a tonne only when the document prints both `MT` and a `kg` figure that agree under that reading. Otherwise it stays custom and is counted.

### 2.5 Reversal detector (Simpson)

Generalise time to **contrast**: two slots that differ in exactly one coordinate, whether period, arm, basis or perimeter.

For contrast sides `a ∈ {0,1}` and strata `s`, let `dir` be the sign of a change that rounding cannot explain, else 0:

`Reversal ⇔ ∃σ ≠ 0: dir(r₀ₛ, r₁ₛ) = σ for every reported s, and dir(r₀, r₁) = −σ`

| Case | Output |
|---|---|
| Rate has a printed `per`, weights reproduce both pooled rates | **Signal**: a true reversal, with rate and mix effects |
| Weights missing | **Hole**: ask for the stratum sizes on both sides |
| Pooled rate outside the strata range, `per` printed | **Tension**: a part is missing or definitions differ |
| No printed `per` (hazard ratio, odds ratio, index) | Direction question only; **hull and complement checks disabled** |

A reversal is not an error. Presenting it as a contradiction would be a false claim. The last row also repairs the `v3.1` defect in §1.1.

Arms crossed with strata need two parents per cell. A table supplies them directly as row and column headers, which is the main reason for the `grid` module.

### 2.6 Periods: recover `cust1` without claiming a date

Three additions to the existing `PeriodVia` order:

**P1. Opaque labels.** `2026/27`, `FY2024/25` and `DY 2026/27` become `Label("2026/27")`. A label equals only itself. It has no order, no year and no growth base. This does not guess; it stops discarding a printed name. Labels must be printed under the same rules as dates.

**P2. Document lane.** A balance inside one invoice needs its lines to be on the same invoice; it does not need a date. Rows that are `Undated` or `Unwritten` therefore enter a lane keyed `@doc:<source>`, usable **only by laws whose legs all come from that document**. The observer's unprinted date is discarded, not trusted. The under-keyed quarantine still applies.

**P3. Identifier join.** Documents about one transaction share a printed identifier, not a period. A token qualifies if it mixes digits with letters or separators, or has at least 6 digits; is neither a measure nor a date; and occurs in 2 to 5 documents. Two lanes may join at cost 0 if they share an identifier under the same label, otherwise at cost 1. The frequency cap keeps commodity codes from joining everything.

A date found only in the document's header block is recorded as `Document { start, end }`. It may *label* a lane but never *dates* a number: an invoice date is not a shipment period.

**Why `G4` holds by construction.** `G4` counts stale periods that reach `Index`. P2 admits rows under a key with no period in it, and P1 requires the label in the text. No path lets an unprinted period through. The gate must still be run, at 299 twins or more.

**Expected effect:** at most 56.8% `cust1` survival from the 222 rows. The target metric is closable laws per document.

FinBalance supports P3 most directly: 93.1% of standard records had document-linking failures, and an evidence-only oracle cut mismatches by 26.4 pp, while citation-pressure prompting changed them by 1.4 pp **[V]**. Linking is the bottleneck there, and prompting barely moves it.

### 2.7 Perimeter

- **Order.** If `A ⊂ B` is stated and the metric is a non-negative amount, then `x_A ≤ x_B`. No exhaustiveness needed.
- **Version siblings.** Two names equal after removing one numeric token (`EU-28`/`EU-27`, `HS2017`/`HS2022`) are siblings. They are never merged. A Fork is emitted only if one comparison, growth rate or total uses both. Otherwise `Phase 2`/`Phase 3` would flood the output.

---

## 3. Non-coercive epistemic expansion

### 3.1 Why context can narrow a strong model

- **Relevance is not diagnosticity.** Retrieval ranks passages similar to the question, and they tend to repeat its framing. What would change the answer often shares few words with it.
- **Shared context narrows samples.** In a study of 45,000 ideas, every retrieval strategy reduced diversity within one paper set, by 5.6–17.9%. Pooling across *different* sets raised it by 10.2–18.1% for most strategies **[V]**. The lesson is to vary context, not to remove it. Counter-evidence exists: another study reports that RAG increased diversity of knowledge claims (search excerpt only).
- **Audit feedback displaces other checks.** In FinBalance, two-pass ledger feedback raised exact balance sheets by 35.8 pp and lowered inconsistency-code match by 21.7 pp (CI −40.0 to −5.3) **[V]**. The model fixed what it was shown and noticed less of the rest.
- **This project saw it too.** `v3.0` trailed the raw baseline by 29.2 pp with noisy audit prompts [R], though truncation confounds that figure.

### 3.2 Contract

Let `D₀` be the model's unaided draft, `Σ` the kernel's signals, and `Σ∖D₀` those the draft does not already cover.

| # | Rule | Property |
|---|---|---|
| N1 | Draft first, from the original documents, before any signal is shown | Initial hypotheses are formed without anchoring |
| N2 | Show only `Σ∖D₀` | No repetition, little bloat |
| N3 | If `Σ∖D₀ = ∅`, return `D₀` byte-identical | No possible harm on silent input |
| N4 | Signals are questions with quotes. "Irrelevant" is an accepted answer | No forced discussion |
| N5 | At most 5 signals and 600 tokens | Bounded cost |
| N6 | Removing a draft claim needs a stated reason and a quote | Correct ideas are not silently lost |
| N7 | `check_discharge` applies to Tensions only, never to signals | No pressure to please the checker |

N3 covers *silent* input only. Harm from irrelevant signals is measured by the placebo arm in §4.2.

`Σ∖D₀` can reuse `check_discharge`: a signal is covered when one paragraph already holds its numbers and separator. That detects presence, not understanding.

### 3.3 The signals

| Signal | Exact computation | Asked as |
|---|---|---|
| **E1 Obstruction** | Elementary vector excluding 0. Gap = distance from 0 ÷ total rounding width | "These cannot all hold. Which has another scope?" |
| **E2 Missing leg** | Elementary vector with exactly one unbounded variable; the rest give its interval | "Nobody states X. It would have to lie in [a, b]. Is that plausible?" |
| **E3 Residual** | `whole − Σ parts` excludes 0 and exceeds 10% of the whole | "18% of the change has no stated source" |
| **E4 Live flip** | A conclusion `y ≷ T` reverses at `x*`, **and another printed reading of `x` lies beyond `x*`** | "The conclusion holds at list price and fails at the net price in doc 41" |
| **E5 Reversal** | §2.5 | "Every subgroup moves against the total" |
| **E6 Dark documents** | Documents that share an identifier or entity with the draft's cited evidence, but that the draft never uses | "These 3 documents concern the same shipment" |
| **E7 Law analogy** | Same chart, coefficients and dimension pattern in another domain, where the leg missing here is filled | "There, the unstated leg was the accreditation factor. Is there one here?" |

**E4 is the strongest candidate.** Ordinary sensitivity analysis varies inputs arbitrarily. A live flip needs both values printed in the corpus, so it invents nothing. For a log leg the margin is `|ln(x*/x)|`; for a raw leg it is `|x* − x| / |x|`.

**E7 is the weakest.** It has the highest risk of forced analogy, and `motif::bisociate` already offers a structural variant. Ship it off by default.

**On `H¹`.** For two-term laws, a cycle residual is the holonomy, and "H¹ obstruction" is a fair name. With interval data and multi-term laws, the exact object is the elementary-vector certificate. A cohomology module would add a name and no detection. Use `H¹` in the documentation, not in the code.

**Ranking.** The scores have different units, so adding them would be meaningless. Order within each type, then take at most two per type: E1, E4, E5, E2, E6, E3.

**Optional, to be ablated:** give disjoint signal subsets to two independent samples and merge. The diversity result in §3.1 suggests this beats putting all signals in one context **[?]**.

### 3.4 Small models

For small models the bottleneck is aggregation and linking, so the interface differs: the kernel does the arithmetic and the model answers one local question at a time ("Is this freight figure for invoice PO-1182? Quote the line"). Each answer returns through the existing verbatim-quote gate. This may be directive, because the task is lookup, not judgement.

---

## 4. `v4.0-Bench`

### 4.1 Rules for both benchmarks

1. **Non-saturation is tested before locking.** On a separate calibration set, the strongest single-pass baseline must score **30–70%**. If not, change difficulty and rebuild. Never select items by which system failed them.
2. **Equal compute.** Every multi-pass system faces a baseline with the same number of passes.
3. **A code-tool arm is mandatory.** A frontier model with a sandbox and `grep` can write its own ledger. If `open-onto` does not beat it, that is the headline.
4. **A placebo arm is mandatory.** Real signal format, drawn from another vault's entities. It separates content from an extra pass.
5. **Zero-leak.** Common output schema and renderer, tool vocabulary linted out, claims judged individually without arm labels, and a leak audit before scores are opened. Pass: at most `1/K + 10 pp`.
6. **Agreement.** Report raw agreement, marginals and Gwet's AC1. Report κ only when both categories occur.
7. **Author separation.** Corpus authors read no v4 document. I have read the mechanisms, so my trap ideas are contaminated: at least one third of traps must be the authors' own types.

### 4.2 `LedgerScale-150`

| Item | Design |
|---|---|
| Size | 24 vaults × 150 documents, 6 domains |
| Items | 12 per vault: 8 traps, 4 clean controls. Total 192 traps, 96 controls |
| Trap mix per vault | 2 additive, 2 multiplicative, 1 reversal, 1 perimeter, 1 threshold or status, 1 author's own |
| Dispersion | Legs across 3–6 documents; at least half need an identifier join |
| Distractors | Near-duplicates: superseded invoices, restated tables, sibling entities, correct figures on another basis |
| Controls | Numbers that differ and are properly reconciled in the text |
| External anchor | FinBalance official split (480 standard, 230 inconsistent), unmodified |

**Arms:** `Z` (all documents), `Z2` (two passes), `RAG`, `MR-Z`, `Z + code`, `Replay` (the model's own entries through a ledger, no other kernel feature), `O_v40`, `O_v40 placebo`. **Models:** `DeepSeek 1214`, `GLM-5.4`, and two frontier models.

**Scoring.** A trap is caught only if the answer gives all legs, the right documents and the right direction. Secondary: exact final figure, document-link accuracy, controls falsely accused, total tokens including extraction.

**Power [C].** Assume 25% discordant pairs, intra-vault correlation 0.1 (both **[?]**), two-sided 5%, 80% power. The design effect for 8 traps per vault is 1.7, so 192 traps act like 113, and the minimum detectable difference is about **13 pp**. Smaller differences must not be reported as findings. With 0 false alarms in 96 controls the upper bound is 3.1%, or 11.7% if each vault counts once.

**Extraction cost [C].** Scaled from the haystack (296,030 input and 191,946 output tokens per 100 documents [R]): about 10.7M input and 6.9M output tokens per lineage for 3,600 documents.

**FinBalance without hardcoding.** Debit = credit and the account classes go into a lens file as `Printed` laws, not into Rust. The claim to test is *not* that replay helps, since that is published. It is that identifier joins improve document linking **without** lowering inconsistency detection.

**Pre-registered predictions [?]**

| Contrast | Prediction |
|---|---|
| Small: `O_v40 − MR-Z` | ≥ +13 pp |
| Small: `O_v40 − Replay` | > 0. Otherwise the gain is just a calculator |
| Frontier: `O_v40 − Z2` | +5 to +15 pp, possibly undetectable |
| Frontier: `O_v40 − (Z + code)` | Near 0. **I expect this to be the hardest comparison** |

### 4.3 `EyeOpener-Blind`

**Question:** do signals help a frontier model find valid structure it would otherwise miss, without losing what it had?

| Item | Design |
|---|---|
| Corpora | 20: 10 synthetic with generator-known structure, 10 real and published after model cutoffs |
| Tasks | 40 open questions ("What should the decision-maker understand here?"). None mentions errors, conflicts or audits |
| Reference | Synthetic: hidden structure list. Real: pooled claims from all arms, each validated by two domain experts |

**Arms, one contrast each:**

| Arm | Isolates |
|---|---|
| `F` | Single pass |
| `F2` | A second pass with "reconsider your draft" |
| `F + RAG` | Retrieval |
| `F + code` | Self-built tools |
| `F2 + placebo` | An extra pass with irrelevant signals |
| `F2 + v4` | The product |

**Metrics.** Answers are split into atomic claims, style-normalised, deduplicated across arms and judged once.

- **Primary:** validated non-obvious claims per answer. *Non-obvious* means found in fewer than 25% of `F` samples from a separate pre-run.
- **Co-primary:** precision, non-inferior within 3 pp of `F2`.
- **Coercion index:** share of valid draft claims dropped or weakened after irrelevant signals. Pass at ≤ 2%.
- **Depth:** number of documents a claim must combine.
- **Uptake:** share of signals used, rejected with a reason, or ignored. High uptake of *placebo* signals means the format is coercive.

**Primary contrast:** `(F2 + v4) − (F2 + placebo)`, with `F2` as a required second win. With 40 paired tasks, the minimum detectable effect is 0.44 SD **[C]**.

**Failure rule.** If `v4` beats `F2` but not the placebo, the benefit is prompting, and the eye-opener claim is withdrawn.

---

## 5. Scope and Rust footprint

### 5.1 Modules in `crates/onto-core/src/`

| Module | Responsibility | Est. lines [?] |
|---|---|---:|
| `facet.rs` | B1–B5; printed grade of each phrase | 300 |
| `grid.rs` | Table cells with row and column headers; generalises the parser in `grounding.rs` | 400 |
| `law.rs` | `Law`, `Licence`, sources, witnessed identities, chance bound | 600 |
| `certify.rs` | Row combination, outward-rounded check, chart coupling, arbitration | 450 |
| `contrast.rs` | One-coordinate contrasts, reversal, perimeter order, siblings | 350 |
| `signal.rs` | E1–E7, draft complement, ranking, rendering | 400 |

**Edited:** `units.rs` (tonne), `period.rs` (labels, `2011/12`), `grounding.rs` (header block), `quotient.rs` (identifiers), `quantity.rs` (facets, document lane), `extract.rs` (`F`, `R`, definitions), `pack.rs` (assumption line, Fork kind), `conservation.rs` (shared index).

**Removed after parity tests:** `audit_mix_shift` (into `contrast`), `tarski_tighten` with its non-minimal trails (into `certify`), and the `flow_leg` word list (into a lens file).

### 5.2 Constraints

- **Dependencies:** none added. `#![forbid(unsafe_code)]`, synchronous.
- **Ledger:** `Measurement` gains optional `facets`. A new `PeriodVia` variant would break v3.1 readers, so batches using new fields declare version 5. Old ledgers load unchanged and get B1, B2 and B5 at read time.
- **Speed:** "`< 250 ms` on 100 docs" is the wrong gate. `v3.1` takes 114.5 ms on the 100-document haystack but **319.2 ms on 56 denser documents** [R]. Gate on records: ≤ 250 ms at 2,500 measurements. At `cust1` density, about 77 per document over two lineages, a 150-document vault has about 11,500 measurements and would take about 1.2 s at today's rate **[C]**.
- **First saving:** `conserve` builds the index once, and `vault_bundles` builds it three more times **[V]**. Build it once and pass it down.
- **Caps, all reported when hit:** 16 laws per variable, 3 laws per certificate, 5 quotes, 40 rows per table search.

### 5.3 Tests to write first

1. Pooled hazard ratio outside its subgroup values → no hull finding.
2. `19.2 t` against `19,200 kg` → same quantity.
3. `2026/27` equals itself and nothing else; `2011/12` is not December 2011.
4. `FOB EUR` and `FOB` on EUR rows → one slot.
5. Unprinted `ITT` against printed `RPSFTM` with different values → Fork, never Tension.
6. A sum that fits one column only → no law.
7. Proportional columns count as one witness.
8. Header date shifted, body unchanged → the stale date is absent from `Index`.
9. Two shipments on one invoice without row labels → quarantined, no Tension.
10. Every emitted certificate: removing any one quote restores feasibility (property test).

---

## 6. Riskiest assumptions, cheapest first

F0–F5 replay stored extractions and need no model calls.

| # | Assumption | Test | Kill or redirect if |
|---|---|---|---|
| **F0** | The legs of missed traps are in the ledger | For the 15 traps, mark each leg present, typed, indexed | < 60% of traps have all legs → stop the algebra, fix extraction and `grid` |
| **F1** | Losses are what we think | Split the ~966 lost `OOS-v3.1` rows by exact skip reason | Document lane and labels together explain < 30% → redesign §2.6 |
| **F2** | Much basis text is unprinted | Share of basis phrases failing the B2 test | < 25% → B2 is not the lever; rely on the `F` line |
| **F3** | Tables supply laws safely | Witnessed laws per 100 documents, hand-checked | Precision < 98%, or < 1 law per 10 documents |
| **F4** | One-assumption Forks are useful | Forks on trap corpora and controls, blind-labelled | Precision < 50%, or > 1 per control vault |
| **F5** | Zero-assumption findings stay clean | `G3` and `CTRL` at the new recall | Any false Tension |
| **F6** | Signals beat placebo | 8-task pilot of the main `EyeOpener` contrast | Placebo ≥ real signals → ship the ledger engine only |
| **F7** | The kernel beats a code tool | Frontier `Z + code` on 3 vaults | No difference → position v4 as audit and persistence, not discovery |

**Order of work:** F0–F2, then unit, period and hull fixes, `facet`, `grid` + `law`, `certify`, `contrast`, `signal`. Each step sits behind a flag and stays only if it adds true findings without breaking F5. Any corpus used for these replays becomes development data and cannot serve as held-out evidence.

### What this design cannot do

- It cannot judge whether a regulator was right, a surrogate valid or a motive suspect.
- It cannot catch a trap whose number was never extracted. E6 only points at the document.
- A certificate proves the *recorded* numbers and laws are incompatible. An extraction error can produce one, which is why quotes are always shown.
- The Fork budget is a judgement: one assumption is readable, two are speculation. F4 tests the first half only.

---

## 7. Sources

Opened this session:
- [FinBalance, arXiv 2606.15949](https://arxiv.org/html/2606.15949v1), venue via [ACL Anthology listing](https://aclanthology.org/2026.findings-emnlp.675/) (listing seen in search only)
- [Tracing the Influence of Retrieved Literature on Scientific Ideation in LLMs, arXiv 2610.39060](https://arxiv.org/abs/2610.39060) (abstract)

Search excerpts only:
- Rockafellar 22.6 / Minty's lemma: [arXiv 2212.11039](https://arxiv.org/pdf/2212.11039) (PDF text unreadable here), [arXiv 1512.00267](https://arxiv.org/pdf/1512.00267)
- [Aggregation Detection in CSV Files, EDBT 2022](https://openproceedings.org/2022/conf/edbt/paper-44.pdf)
- Non-collapsibility: [PMC12263472](https://pmc.ncbi.nlm.nih.gov/articles/PMC12263472/), [arXiv 2303.16008](https://arxiv.org/pdf/2303.16008)
- RAG counter-evidence: [arXiv 2510.04226](https://arxiv.org/html/2510.04226v2)

 on all keys, so the built-in `WebSearch` was used. No project data was sent.
