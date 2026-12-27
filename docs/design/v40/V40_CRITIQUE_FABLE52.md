# `open-onto v4.0` — Adversarial Falsification & Anti-Overengineering Critique (Fable 5.2)

- **Role:** devil's advocate before any v4.0 Rust is written (`[X1]`: "what breaks without it, and why can it not be removed").
- **Base read:** `v3.1.0` at `e87e3b5`. Read in full this session: `docs/benchmarks/v31_empirical_benchmark_report.md`, `docs/reviews/v31_fable52_code_review.md`, `crates/onto-core/src/{period,grounding,quotient,conservation,scale,pack,extract}.rs`. Read in addition, because the slot key lives there: `quantity.rs`, parts of `horizon.rs`, `model.rs`, `sheaf.rs`, `twins.rs`, `onto-cli/src/conserve.rs`, and `docs/design/v31/V31_{CRITIQUE_FABLE52,CONVERGED_MASTER_SPEC}.md`.
- **Evidence marks:** `[V]` read in code or report this session (traced by reading, **not executed**). `[E]` my estimate, assumptions stated. `[?]` hypothesis that an experiment below must settle.
- **Not done:** nothing was compiled or run (`cargo test`, replays, twins: `not_run`; this job had no shell). The raw `DeepSeek 1214` / `GLM-5.4` extraction outputs and the OOS corpora are **not in the repository**, so every counterexample below is constructed from the code and from the strings the report quotes, not replayed on real rows. P1–P3 exist to close exactly that gap.

---

## 0. Verdict

**All four proposals treat a binding problem as an algebra problem or a prompting problem.** v3.1.0 already contains the algebra the proposals ask for, and it produced `0/12` deterministic catches on `OOS-v3.1` and `1/4` on the haystack:

| v4 proposal asks for | Already in v3.1.0 `[V]` |
|---|---|
| Bilinear closure (`MW × ELCC = UCAP`, `ΔCost/ΔQALY = ICER`) | Log-space difference constraints with simple-cycle witnesses: `gauge_conflict` (`conservation.rs:796`), dimension-checked by the `Dimensions` union-find (`:925`). `UCAP / MW = ELCC` *is* a `Ratio` edge. |
| Additive `∑ parts = whole` | `LatticeRelation::Sum { total, parts }` with interval propagation `tarski_tighten` (`sheaf.rs:538`, `:568`); stock-flow bridges and chains (`scale.rs:158`, `:191`). |
| Simpson / mix-shift detector | `outside_hull` (N2), `direction_check` (N3), `complement_checks`, exact midpoint decomposition with `MixReversal` (`conservation.rs:1537`, `:2034`, `:2088`; `scale.rs:105`, `:284`). |
| Missing-bridge / nullspace queries | `NecessaryHole` with a SHA-256 commitment taken before probing (`conservation.rs:1569`). |
| Posture kept apart from scope | Three channels already: `Statement.modality`, `Statement.basis: Basis::{Reported, Inference, Assumption, Hypothesis}` (`model.rs:1058`), `EpistemicFrame { design, incentive }` inferred from `audited consolidated`, `press release` (`extract.rs:398`). |
| Period provenance | `PeriodVia::{Quote, Column, Heading, Unwritten, Undated, Atemporal}` (`model.rs:503`). |

`pharm1` contains an ECOG Simpson reversal and the Simpson code exists; `grid1` contains ELCC/UCAP against nameplate and the ratio graph exists; both scored zero. So the engines did not lose because they are too weak. They lost because the legs never arrived in the same slot. A more general engine starves the same way.

A slot is the 8-tuple `(entity, metric, period, basis, net_of, kind, per, dim)` (`quantity.rs:18`). Two legs bind only if every component matches, so `P(bind) ≈ ∏ P(component matches)`. The report blames two components (`basis`, `period`). It shows no ablation. v3.0's own post-mortem blamed a third (`metric` naming). Fixing one factor of a product that has three or four small factors moves the product very little. **Nobody has yet measured which factor blocks which missed trap.** That measurement (P1) costs no production code and decides the whole v4 scope.

| # | Proposal | Verdict | What survives | Decided by |
|---|---|---|---|---|
| 1 | Posture out of `Basis` | **Restrict hard.** As stated (4-value enum, removed from the key) it creates single-document conflicts and destroys Rule A4. | Read-time, rule-by-rule: strip a currency token only when it equals the record's own unit; split *reality status* (stays in key) from *attestation* (label on a bundle). | P1, P2 |
| 2 | Dual-provenance period lattice | **Restrict hard.** Silent fill and title inheritance are dead on arrival. The report's own counter shows the 222 rows are *stated* periods, so fill is not even needed. | Fix table-block reach; ground a *stated* period against one unambiguous document-level reporting period; never fill; never let it be the only support of a Tension. | P3 |
| 3 | General algebraic engine | **Kill the general engine; keep two narrow checks.** Unlicensed Buckingham-Π, vault-wide LP/IIS and fuzzy perimeter detection are killed outright. | Deterministic table footing; `Sum` over a text-licensed partition, reusing `tarski_tighten`; a numerator-binding rule for the existing ratio graph. | P1, P4, P5 |
| 4 | Non-coercive Eye-Opener | **Unproven; build nothing until a pilot shows headroom.** There is no positive evidence that injected structure helps a frontier model, and one negative data point (v3.0, `−29.2 pp`). | A coverage index ("where to look") at `N ≥ 100`, plus the existing Tension bundles. Silent otherwise. | P6, P7 |

---

## 1. Four weaknesses in the v3.1 evidence that v4 must not build on

These are not attacks on v3.1.0. They are places where the report's numbers are thinner than the v4 plan assumes.

1. **The haystack headline has no ablation separating retrieval from conservation `[V]`.** `O_v31` caught `4/4` traps while the kernel caught `1/4` deterministically. Three of four catches therefore came from retrieval plus the model. Both arms scored `4/4`, so the task is saturated too; the measured win is tokens (`35.4×`) and one bleed instance (`n = 1`). An arm "pack without bundles" was not run. Until it is, the `35×` number is a retrieval result and says nothing about v4's algebra.
2. **`κ = 1.000` at a 100% ceiling is not a reliability measurement `[E]`.** If every verdict in every arm is "caught" (`48/48` in all three arms), observed and chance agreement are both 1 and Cohen's κ is `0/0`. Judge reliability is unmeasured until verdicts vary.
3. **The zero-leak audit was run in the regime where leakage is nearly impossible `[V]`.** On `OOS-v3.1` the kernel injected `0` bundles, so the `O_v31` prompt was almost the `Z` prompt. Judges still identified the arm at `41.7%` against `33.3%` chance. Once v4 injects non-empty content, briefs will carry its fingerprints (statement ids, bundle phrasing). The v3.1 audit gives no assurance for that regime.
4. **"Sampling variance, not kernel noise" for the one `CTRL` false alarm is unsupported either way `[V]`.** `1/6` against `0/6` has no power. One concrete alternative `[?]`: when silent, `brief()` prints `No conflicts or findings. Ratios: NOT CHECKED. Forced values: NOT CHECKED.` (`onto-cli/src/conserve.rs:132`). A model may read `NOT CHECKED` as "unverified, be suspicious". I could not see the writer prompt, so this is a hypothesis; P6 tests it with repeated samples.

Small denominators in general `[E]`: zero events in `n` trials bound the true rate only below about `3/n`. `0/48` means "below 6.3%". `0/25` means "below 12%". `0/6` `CTRL` bundles means "below 39%". v4 adds mechanisms that fire far more often than v3.1's, so these denominators must grow before they are used as safety gates (V4-G1).

Also note for the "FinBalance-class" goal: the published FinBalance paper (arXiv 2606.15949, abstract read this session) reports that six LLMs reach at most 46% exact final balance sheets on 710 records, that models "fail to bind [entries] to supporting documents and aggregate them consistently", that **citation-pressure prompting barely changes document-linking errors**, and that **ledger-feedback ablations substantially improve** reported balance sheets. That is one external data point in favour of deterministic replay and against prompt-only nudging, which bears directly on proposal 4. Caveat: I read the abstract only, and its bundle sizes are not stated, so "N = 100–200" is this project's extrapolation.

---

## 2. Failure-mode autopsy

### 2.1 Proposal 1 — Posture factorized out of `Basis`

**How the key works today `[V]`.** `Home.basis` is `name_key(m.basis)`, plus the part named by a share phrase, plus the period qualifier `rest` (`f`, `E`, `target`, `baseline`) (`quotient.rs:749-774`). It is a component of `Slot` and of `amount_key` (`conservation.rs:1177`). Rule A4 uses it as the posture key of atemporal slots, and `nameplates` keeps an undated spec only when its basis is non-empty (`quantity.rs:279-285`).

**CX-1.1 Forecast against actual (G3c, cross-document).** `FY2026f revenue 5.0B` in a guidance note; `FY2026 revenue 4.2B` in the later annual report. Today `f` lands in `basis` and the two never meet. If "posture" is taken out of the key, they share a slot, the intervals are disjoint, and every corpus that holds guidance and actuals (`sov1`, `anti1`, any earnings set) grows a false Tension. A posture enum that includes forecast/target/design is the one posture that **must** stay in the key.

**CX-1.2 Declared against verified inside one document (G3, single-document).** An audit note: "declared FOB value EUR 1.20M; post-audit verified FOB value EUR 1.26M" (same entity, metric, period). Posture out of the key gives one slot with two disjoint values from two statements of one source. `numeric_conflicts_in` emits same-source pairs (`horizon.rs:689`, `best_any`). The under-keyed quarantine does not rescue it: for a `Place::Dated` record it applies only when the period came from a column header (`quantity.rs:193-200`, `headed`). Result: a single-document conflict about two numbers that the document itself told apart, which is exactly what `rivals()` calls `told_apart` (`pack.rs:615`). `G3 = 0/48` breaks.

**CX-1.3 The quarantine eats the trap (undated variant).** Same sentence without a date. Now the quarantine does fire (`Place::Unstated` or atemporal, `shared = true`), and it removes *both* readings of that document from every check (`skipped_underkeyed`). The verified figure, which is the one another document's claim should collide with, is gone. Posture-out-of-key can therefore delete the evidence it was meant to connect.

**CX-1.4 Honest tolerance on a control (G3c).** "Declared gross mass 24,000 kg" (bill of lading) and "weighbridge 24,180 kg" (terminal) differ by 0.75%, normal for tare and moisture. Rounding intervals are disjoint, so one slot gives a Tension on a trap-free `CUST_CTRL`. The kernel has no notion of an acceptable declared-versus-measured tolerance and, under "zero hardcoded domain dictionaries", may not be given one.

**CX-1.5 Posture words are accounting bases somewhere.** "Reported EPS" is the GAAP basis against "adjusted EPS". "Declared value" is a customs valuation basis. "Declared net capacity" is a regulated grid quantity distinct from nameplate. "Proven reserves" is a reserve class. "Claimed" against "paid" in insurance are two quantities. A closed list `claimed / declared / verified / audited` both violates the no-dictionary invariant and mislabels real scopes as posture. Stripping "reported" from `reported EPS 2.10` merges it with a bare `EPS 2.45` that the extractor left unqualified (and that context shows is adjusted): a false conflict on an honest filing.

**CX-1.6 "Strip redundant currency suffixes" is not always redundant.** `FOB EUR` on a record whose unit is `EUR` is redundant. `FOB USD (converted at ECB reference rate)` on a `EUR`-invoiced shipment is the FX basis, and `cust1`'s BAPA debit-note trap is an FX/uplift trap. The safe rule is narrow and checkable: drop a currency token from `basis` **only if it equals the currency of the record's own unit**.

**CX-1.7 Extraction noise.** A tenth `M|` field cannot be appended: the cue is read as "everything after the eighth pipe" because cues contain `|` (`extract.rs:1048`), and rows with 5–7 fields keep the v2.0 meaning (`:975`). More important, a grammar change orphans the frozen extraction outputs, and replay with zero LLM calls is the method behind `G1`, `G2` and `G8`. Then the behavioural problem: the extractor that wrote `"verified by physical serial-number reconciliation"` into `<basis>` will write it into `<posture>` too, or fill `reported` everywhere. v3.1 already learned this with periods ("laziness becomes a live key"). Finally, attestation usually sits in a title or a section header, which `grade()` scores `Remote`, and `Remote` is `Quarantined`, never `Held` (`conservation.rs:419`). Attestation is a property of the *source or statement*, where `EpistemicFrame` already lives, not of the number.

**The dilemma in one line.** If posture stays in the key, nothing binds that did not bind before; the fragmentation only moves to a second column. If posture leaves the key, CX-1.1 to CX-1.4 follow. A field cannot resolve this. Only a comparison rule can, and its `CTRL` cost has to be measured first.

**Minimal safe form.** (a) Read-time only, in `quotient.rs`, so it is a function of the name and the vault and stays an equivalence relation (no fuzzy pairwise similarity, which is not transitive). (b) Two axes, not one enum: *reality status* (actual / forecast / target / design) stays in the key; *attestation* never merges slots by itself. (c) A cross-attestation disagreement on an otherwise equal key is emitted with `separator = attestation: claimed vs verified`, using the existing `Separator`, and its bundle kind is decided by P2's `CTRL` count: Tension only if that count is zero, otherwise a gated Distinction. (d) The currency rule of CX-1.6. (e) Do not name the new type next to `model::Basis` without renaming one of them; `Statement.basis: Basis` and `Measurement.basis: Option<String>` already mean different things.

### 2.2 Proposal 2 — Dual-provenance period lattice

**What the 222 rows are `[V]`.** `ungrounded_periods` counts `!m.period_grounded` (`conservation.rs:2257`), and `period_grounded` is false only for `PeriodVia::Unwritten` (`extract.rs:380`, `:395`). So the 222 `cust1` rows are records where **the model stated a period** and the kernel found it in neither the quote, the column header, nor a near heading. Rows where the model wrote `unknown` are counted elsewhere (`skipped_unbound_period`). Two consequences: silent fill from a document header is not needed for these rows at all, and the open question is where the model got the period from, because a window holds at most 18 sentences (`extract.rs:1187`) and often does not contain the header.

**A cheaper suspect `[?]`.** In `section()` every non-blank line between the row and its heading counts toward `HEADING_REACH = 4`, including the table's own header row and earlier data rows (`grounding.rs:529-554`). Read literally, only the first three data rows of a table under `## Q1 2025 shipments` can be heading-grounded; row four onward falls to `Unwritten`. If P3 confirms this explains a large share of the 222, the fix is "rows of one table are one block", and no `DocHeader` concept is involved.

**CX-2.1 Recovered rows become single-document conflicts (G3).** An invoice dated March 2025 with two line items, both extracted as `(Nordic-Precision AB, invoice amount, 2025-03, FOB)`: `EUR 12,400` and `EUR 8,150`. Today both are `Unwritten` and silent. Grounded through a document header they are `Place::Dated`, not column-headed, so the quarantine does not apply (`quantity.rs:193-200`) and one slot holds two disjoint values from one document. That is a G3 false conflict created by the recovery itself. Adding the new provenance to the quarantine fixes G3 and discards most recovered rows as `skipped_underkeyed`. Either way, invoice rows without a row label do not become usable by dating them.

**CX-2.2 The document date is not the reporting period.** "Filed 14 February 2026" over FY2025 results. A customs declaration carries a declaration date, an invoice date, a shipment window and an entry date in one header block. A single-date requirement (the rule headings already obey) fails on exactly these documents; relaxing it stamps the wrong date.

**CX-2.3 Falling through vagueness (re-opens M7).** A report titled `Annual Report 2025` with columns `2025 | 2024` whose alignment the column resolver cannot settle (`column.vague`). Today that blocks (`grounding.rs:691-693`, `:703-710`). A lattice that "falls back" to the document level assigns `2025` to the 2024 column's number, and the prior-year figure then contradicts the real 2025 figure in another document.

**CX-2.4 Composing partial dates across levels (re-opens E3).** Title `Annual Report 2025` for a March year-end company, row label `Q3`. Composition gives civil `2025-07..2025-09`; the truth is October–December 2024. `Reading::Bare` is deliberately "a date that names no period" and blocks borrowing (`period.rs:198`, `:805`).

**CX-2.5 Silent fill demotes other documents (non-local regression).** Rule A2: one dated reading of `(entity, metric)` anywhere turns every atemporal reading of it into `Nameplate`, outside all checks (`quantity.rs:235-247`). Filling document dates into undated spec values therefore removes atemporal comparisons in *other* documents. `G1`/`G2` survival can fall on corpora that were never touched.

**CX-2.6 `G4` cannot see this mechanism.** `HeaderPeriodShift` mutates "a section heading or a column header" (`twins.rs:57`), not a title or header block. Document-level grounding would pass `G4 = 0/25` vacuously. And an exact-match rule passes a stale-header twin by construction anyway, so staleness is the wrong risk to gate on. The real risk is *scope-wrong admission* (CX-2.2 to CX-2.4), which needs hand-labelled truth.

**CX-2.7 Survival is a proxy.** Dated by invoice day, an export line (`2025-03-14`) and its mirror import line (`2025-03-29`) still sit in different slots. Survival rises and `G8` looks better while no leg closes. The v3.1 critique already asked for three numbers (survived, resolved, participating in at least one relation); v4 should gate on the third.

**Minimal safe form.** (1) P3 taxonomy first. (2) Table-block reach fix if confirmed. (3) Document-level grounding only for a period the model *stated*, only against one unambiguous reporting-period expression, same calendar, window shape matching the kind (the existing `Flow && is_instant` refusal, `grounding.rs:659`), blocked by any nearer date including vague ones. (4) Never fill a silent period. (5) A Tension needs at least one side grounded by quote or column; document-against-document disagreement is counted, not emitted, mirroring how heading-only slots are already excluded from distinctions (`pack.rs:546`). (6) A new `PeriodVia` variant makes new ledgers unreadable by v3.1 binaries; decide the version story explicitly. (7) Write the new twin before the mechanism.

### 2.3 Proposal 3 — General algebraic conservation engine

**3a. Additive hyperedges with Farkas/IIS.**

- **CX-3.1 Overlapping partition axes (G3, every annual report).** "Revenue $10.0B. Cloud $6.0B, Devices $4.0B. Americas $5.5B, EMEA $3.0B, APAC $1.5B." The extractor emits five `part_of` links to the same whole. `partitions()` is a map from whole to an unlabelled set of parts (`quantity.rs:409`). That is harmless for hull checks (an average stays inside its parts whatever the axis) and fatal for sums: `∑ = 20.0 ≠ 10.0` on an honest document.
- **CX-3.2 Incomplete and flattened partitions.** "Rest of world" not extracted gives `∑ < whole`. Subtotals flattened by the model (`A1 part_of Total` as well as `A part_of Total`) give a double count. Without a licence for completeness the only sound form is the inequality `∑ reported parts ≤ whole` for non-negative quantities, which catches overshoot only.
- **CX-3.3 Signs.** The gauge graph skips non-positive values (`skipped_nonpositive`). Sums need signs, and accounting negatives are written `(1,204)`. Whether the unit scanner reads that as negative is unverified `[?]`; if it reads `+1,204`, every bridge with a deduction is off by twice the item.
- **CX-3.4 Model-authored equations (`B|` or similar).** The grammar has `C Q E L H M` only `[V]`, so this is a new record in which the model asserts an identity. Models complete equations, add wrong members and compute totals (the prompt already has to say "do NOT compute multipliers yourself"). A claim may cite at most five consecutive sentences (`MAX_SPAN_SENTENCES`), and a window holds 18. So an authored equation can only cover a table that fits one window, which makes it "does this table foot?", a single-document check. The multi-document identity that FinBalance-class tasks need (parts in documents A, B, C; total in D) is seen by no window. The kernel has to assemble it from slot keys, which is the binding problem again.
- **CX-3.5 LP and IIS over noisy text.** One garbage record makes the minimal infeasible subsystem contain that record and tells the writer nothing about which side is wrong; `k` garbage records give combinatorially many IISs. Floating-point Farkas certificates produce false infeasibility at tight margins, exact arithmetic needs big rationals, and "0 new crates" means writing and proving an exact simplex in-house. Interval propagation, which exists, is sound and incomplete; it loses to LP only when at least two equations share at least two variables. Whether real vaults contain such components around a trap leg is unmeasured `[?]` (P5c). For a single violated sum the equation is already its own minimal, human-checkable witness.

**3b. Buckingham-Π bilinear closures.**

- **CX-3.6 Coincidence counts `[E]`.** Take one entity-period group with 12 currency amounts and 10 dimensionless values. Every triple `(USD, dimensionless, USD)` is dimensionally admissible: `12 × 11 × 10 = 1,320` candidate identities. A two-significant-digit factor such as `12%` has a rounding window of about ±4%. If `ln(c/a)` spreads over roughly four decades, a random triple closes with probability near 1%. That is on the order of **ten coincidental closures per group**. A *near-miss* detector (within 10% but outside rounding) has a window about 2.5 times wider and therefore fires more often than the coincidence rate, on honest data. Counts written as unit `1` match everything.
- **CX-3.7 Units that cancel.** `grid1`: `269.92 USD/MW-day × MW × days = USD`. Four MW figures (nameplate, UCAP, peak load, N-1 transfer limit), four day counts (365, 92, 30, outage days) and ten dollar totals give 160 candidate identities; "N-1 limit × outage days × price ≈ a penalty figure, within 3%" is dimensionally perfect nonsense.
- **CX-3.8 Scenario matching.** An honest HTA submission has three `ΔCost` (list, PAS net, with wastage) and four `ΔQALY` (ITT, RPSFTM, discounted, undiscounted): twelve quotients against three or four stated ICERs. Most pairings rightly do not match. An identity checker flags eight "violations". Which inputs belong to which output is a matching problem, i.e. basis binding.
- **What is actually missing `[V]`.** In `RelationGraph::relate` the numerator vertex is named after the ratio's own metric (`to = amount(&slot.metric, …)`, `conservation.rs:1077`). "Unit mass 12 kg per container" therefore points at a quantity called `unit mass`, never at `total mass`. Only the phrase forms in `decompose` (`X as % of Y`, `X to Y`) rename the numerator. The gap is a **numerator-binding rule**, not a new solver.
- **Power `[?]`.** Products of two-digit inputs carry ±5–10% intervals. A trap smaller than that cannot be detected by any closure check. Compute discrepancy over interval width for each bilinear trap before building (P4).

**3c. Simpson and partition/perimeter change.**

- **CX-3.9 Simpson is arithmetic, not error.** N3 fires whenever the whole moves against every part. On an honest mix-shift table in `PHARM_CTRL` that is a true statement and, emitted as a Tension, a `CTRL` false alarm. Also `[V]`: `audit_simpson_mix_shift` takes the sign of `total_delta` from midpoints, and `firm` covers only the part rates (`scale.rs:128-130`, `:355`), so a total near zero flips on rounding. That has to be made interval-robust before anything leans on it.
- **CX-3.10 Perimeter change is invisible or trigger-happy.** `name_key("EU-28")` is `eu 28` and `name_key("EU-27")` is `eu 27` `[V]` (`quotient.rs:68-90`), correctly distinct. A detector must posit that they are one series with a changed membership. Matching names that differ in one numeric token also matches `Phase 2/3`, `ECOG 0/1`, `Tier 1/2`, `Scope 1/2/3`, `N-1/N-2`, `IFRS 16/17`, `Boeing 737/747`. When the label does not change ("EU" in both years) the detector is blind. Numbers alone only license the either-or that `NecessityFinding.meaning` already prints ("a shift in the mix, or an unreported part").
- **What is deterministic and cheap.** Restatement language in the cited clause ("like-for-like", "restated", "pro forma", "on a comparable basis", "excluding X from 2020"), detected like the existing structural lists `CHANGE_WORDS` and `relative_time`, attached to the series as a comparability flag and shown as a separator.

**The strongest case for a restricted proposal 3** is not contradiction hunting. It is *aggregation with provenance*: the kernel computes what the documents add up to and lists which documents contributed. FinBalance's result (models at most 46% exact, ledger replay helps) is where a deterministic sum can beat a writer outright.

### 2.4 Proposal 4 — Non-coercive Eye-Opener compiler

- **CX-4.1 The silence dilemma.** Where the kernel finds nothing (`OOS-v3.1`: `pack chosen = 0`), First Do No Harm requires silence, so the compiler adds nothing. Where it finds something, a Tension bundle already carries it. The only new room is content that is not a finding. That content must be shown to be neutral on controls before it ships, because v3.0 showed what non-finding content does (`O_v30` truncated on `6/6` briefs; `r(words, rubric) = 0.8453`).
- **CX-4.2 `H¹` is a synonym.** A non-trivial obstruction is an inconsistent cycle, which is a `GaugeConflict`, already described in plain arithmetic by `describe()`. On `OOS-v3.1`, `β₁` was `1/2`, so there is nothing to print where help is needed most. The vocabulary adds tokens and invites a frontier model to produce matching pseudo-mathematics.
- **CX-4.3 Leading questions.** "Which missing quantity would reconcile A and B?" presupposes a problem. On a control it manufactures one (false alarm). On a real trap it invites an invented bridge (FX, timing, restatement) that explains the contradiction away (missed trap). Both directions are measurable and neither has been measured.
- **CX-4.4 Hole dumps.** v3.1 keeps unidentified legs "counted, not alarmed" (`conservation.rs:1671`). A nullspace section that lists them grows with the number of ratio records, not with the question.
- **CX-4.5 Flip surfaces need a conclusion.** `flips_if` today is a fixed sentence per bundle type (`pack.rs:458`, `:474`, `:516`, `:717`). A computed flip surface belongs to a conclusion, and the kernel has none; the writer does. For a gauge cycle the flip set is "drop any one record", which the simple-cycle property already states.
- **CX-4.6 Token arithmetic.** The `O_v31` prompt is about 1,900 tokens per question. Adding 1,500 tokens of structure is +79% and takes `35.4×` to about `20×`.
- **CX-4.7 One artifact for two audiences.** v3.0 already shows the crossover: `O_v30` beat `ZSWARM` by `+25 pp` on `DeepSeek 1214` and lost to `Z` overall. Scaffolds that help a weak reader tend to cost a strong one. Pooled results will hide it.
- **CX-4.8 Non-coercive output escapes the output account.** Account 3 is `compiled = discharged + undischarged`. Eye-opener items are either inside it (then coercive, and discharge is the one mechanism with a measured live catch, `4/4` on `therm1`) or outside it (then an unaudited channel). If built, it needs its own account, `offered = cited + ignored`, measured with `cites()` and reported, not enforced.
- **External prior.** FinBalance: prompting pressure "barely changes" linking errors; deterministic ledger feedback helps. That favours feedback over hints.

**Minimal safe form.** A coverage index for `N ≥ 100`: for the question's retrieved entities, which metrics, periods and sources exist. Value is measured as aggregation completeness, not trap recall. Plus existing Tensions, at most three gated Distinctions, and identified cycle-closing holes that are on topic. No mathematical vocabulary, no question that presupposes a defect, nothing at all when the kernel is silent.

---

## 3. Chesterton's fences — what must not be removed or weakened

Each row: the fence, where it lives, what it stops, and the concrete break if relaxed. "Threat" names the proposal that pushes on it.

| # | Fence `[V]` | Location | Break if relaxed | Threat |
|---|---|---|---|---|
| F1 | **Compare only when entity, metric, period, basis and deductions are all stated and equal.** The root fence; every v4 proposal relaxes it. | `quantity.rs:3-5`, `Slot` | Any relaxation that is not explicit, per rule and reversible turns honest differences into conflicts (CX-1.1 to 1.5). | 1, 2, 3 |
| F2 | **A dated quote disables header and column fallback** (the report's "`H1` whole-quote grounding"). | `grounding.rs:686-701`; spec §2.1 | `## FY2024 Results` + "In 2023, … sales were $5.0B" becomes an FY2024 figure and contradicts the true one. `G4 > 0`. | 2 |
| F3 | **Each grounding step runs only when the nearer one holds no date at all; a vague date blocks.** Includes M7. | `grounding.rs:3-4`, `:691`, `:703` | CX-2.3: prior-year column stamped current year. | 2 |
| F4 | **Headings: exactly one date, within reach, never a title, never with relative-time words, never fill a silent period; heading-only slots make no distinction.** | `grounding.rs:423`, `:433`, `:538-545`; `pack.rs:546` | "In the prior year…" under `## FY2024` grounds to FY2024 (M6). A title date leaks into every number (CX-2.2). | 2 |
| F5 | **`Cal::{Civil, Fiscal}` keys are disjoint; nothing converts; `civil_view` blanks fiscal tokens; open or bare readings are `None`, counted, never guessed.** | `period.rs:1-8`, `:819`; `extract.rs:322-355` | `E3` conflations return. The one haystack catch depended on `FY2025 JPY 205B` staying apart from `CY2025 180B vs 180M`. CX-2.4. | 2 |
| F6 | **Prose is not a table row** (the review log's `H1`): a spaced cell holds a number and at most a short label; character and screen columns must agree (`H3`). | `grounding.rs:161`, `:182`, `:194-215` | Double-spaced sentences borrow years from neighbours. Table footing (3a) depends on this. | 2, 3 |
| F7 | **Rule A (A0–A4), `Nameplate` demotion, one lane per document for undated numbers.** | `quantity.rs:137-159`, `:235-247`; `conservation.rs:1208-1244` | Time collapse: "2019 capacity 40 MW" against "2025 capacity 60 MW". A4 needs posture in the key (CX-1.1). CX-2.5. | 1, 2 |
| F8 | **Under-keyed quarantine per `(source, slot)`.** | `quantity.rs:175-233` | The four false `therm1` bundles return. Any mechanism that dates or merges rows without adding a row label feeds this (CX-1.3, CX-2.1). | 1, 2 |
| F9 | **Rule E: acronym only if vault-unique and defined by two sources or spelled out by every user; veto on `part_of` / `is_a` / `contrasts`, on differing kind or context, on `DistinctFrom`.** | `quotient.rs:334-431`, `:546-586` | A subsidiary merges into its parent; one document rewrites how others resolve. | 1 (if basis gets alias logic) |
| F10 | **Rule R: decompose a ratio phrase only with one number in the clause and no word of change; `total Y` guard.** | `quotient.rs:651-714` | "Rose by 0.5% of GDP" contradicts the level "2.0% of GDP". | 3 |
| F11 | **`name_key` keeps `<`, `≥`, `%`, signs, `+`, `#`, operator hyphens.** | `quotient.rs:34-103` | `Adults <65` equals `Adults ≥65`; `N-1` equals `N+1`. Any basis normalizer must reuse it. | 1 |
| F12 | **Ratio edges only for intensive slots, never when `per` names a physical unit, with dimensional parity across parallel edges.** | `conservation.rs:913-920`, `:1113` | `1,450 kg/m²` against `14.2 kN/m²` (the live G3 catch). Bilinear closures push straight on this. | 3 |
| F13 | **The quotient is read-time; nothing writes the ledger; a key is a function of the name and the vault.** | `quotient.rs:1-7` | Pairwise fuzzy merging is not transitive, so slot membership depends on order. Writing merges to the ledger makes them irreversible and changes what frozen extractions mean. | 1 |
| F14 | **The model never authors quotes or numbers; the literal must stand verbatim in the cited quote and Rust parses all of it.** | `extract.rs:1-4`, `:937-973` | Model-computed totals enter equations (CX-3.4). | 3 |
| F15 | **No votes. Lineages are listed, never counted; `Contested` stays contested; `Held` is not "true".** | `conservation.rs:9-10`, `:357-360` | Two lineages agreeing on a wrong posture or equation becomes "verified". | 1, 3 |
| F16 | **`NOT CHECKED` is never `PASS`; the three accounts must balance.** | `conservation.rs:36-86` | An engine that never ran reports clean. The current `0/12` is honest because of this. | 3, 4 |
| F17 | **First Do No Harm: silent when nothing; Tensions first; at most three Distinctions, only when every side was retrieved and the question names the quantity; half the budget stays with retrieval; bundles only on topic.** | `pack.rs:132-150`, `:221-266`, `:797-823`; `conserve.rs:125-137` | v3.0's `−29.2 pp`. | 4 |
| F18 | **A bundle is complete or absent; discharge checks presence and exits 5.** | `pack.rs:1-6`, `:885-930` | Half a crux in a prompt; an unaudited output channel (CX-4.8). | 4 |
| F19 | **A hole's interval is committed before the probe.** | `conservation.rs:1593-1641` | A "missing bridge" answer moves its own target (CX-4.3). | 4 |
| F20 | **Contradictions are simple cycles, edge-disjoint, capped at 32.** | `conservation.rs:790-833`, `:1396-1445` | IIS enumeration over noisy data explodes (CX-3.5). | 3 |
| F21 | **One date scanner in the kernel.** | `period.rs:783` | A second parser for document headers that disagrees with the first. | 2 |
| F22 | **0 new crates, `forbid(unsafe_code)`, no hardcoded domain dictionaries, ledgers v1–v4 load, MCP `g3` has 8 tools.** | spec §0 | An LP crate; a posture word list; a `PeriodVia` variant old binaries cannot read. | 1, 2, 3 |
| F23 | **Freeze tag before OOS authoring; replay frozen extractions with zero LLM calls.** | report §5 | A grammar change voids every replay baseline (CX-1.7). | 1, 3 |

---

## 4. Kill list, restrict list, survivor list

**Kill outright.**

| | Idea | Reason |
|---|---|---|
| K1 | Buckingham-Π search by dimensions alone | CX-3.6, CX-3.7. No licence, no check. |
| K2 | Near-miss detection without a licensed identity | Fires more often than coincidence, on honest data. |
| K3 | Vault-wide LP / simplex / Farkas / IIS | CX-3.5; breaks F20 and F22 for components nobody has shown to exist. |
| K4 | Olog / category-theory layer; `H¹` wording in any model-facing text | No decision changes because of it. `β₁` stays an internal counter. |
| K5 | Posture as a closed enum from a word list, or removed from the key globally; `M|` grammar change before read-time evidence | CX-1.1 to 1.7; F7, F22, F23. |
| K6 | Silent period fill from a document header; title inheritance; composing bare months or quarters with a header year; "most specific wins" | CX-2.2 to 2.5; F3, F4, F5. |
| K7 | Model-authored balance equations with unanchored or computed members | CX-3.4; F14. |
| K8 | Perimeter-change detection by near-name matching; Simpson reversal emitted as a Tension | CX-3.9, CX-3.10. |
| K9 | "What would reconcile these?" prompts; unidentified-leg dumps; any eye-opener text when the kernel is silent; one prompt for small and frontier models | CX-4.1 to 4.7; F17, F19. |
| K10 | Survival % as a headline or a gate | CX-2.7. Report it; gate on participation and catches. |

**Restrict.**

- R1 Additive checks: deterministic table footing, and `Sum` over a partition whose axis and completeness the text licenses. Existing `tarski_tighten`. One equation is its own witness.
- R2 Bilinear checks: only as ratio edges in the existing gauge graph, plus a numerator-binding rule licensed by `per` and the number's own clause.
- R3 Attestation: read-time label and separator, never a merge by itself (2.1).
- R4 Period: table-block reach; stated-only document grounding; never the sole support of a Tension (2.2).
- R5 Eye-opener: coverage index plus existing bundles, under a token cap (2.4).

**Survivor core, in build order.**

- S0 **Instrumentation.** Add to `conserve --json` the starvation counters per lineage (already computed: `hull_checks`, `direction_checks`, `relations`, `identified_legs`, `unbound_denominators`, `skipped_*`) and a blocker matrix: for each pair of slots equal in all but one component, which component differs. Small, permanent, and it turns P1 into a command.
- S1 **Whatever P1 proves is the top blocker.** Likely several at once. Each as a separate read-time rule with an on/off switch, so every rule has a measured marginal catch and a measured `CTRL` cost.
- S2 Currency-token rule and the reality-status / attestation split, if P2 passes.
- S3 Table-block reach and stated-only document grounding, if P3 passes.
- S4 Deterministic aggregation with provenance over licensed partitions: the FinBalance-class value.
- S5 Coverage index for `N ≥ 100`, if P6 passes.

---

## 5. Mandatory pre-build experiments P1–P7

Rules for all seven: frozen `v3.1.0` binary; frozen `DeepSeek 1214` and `GLM-5.4` outputs; zero new LLM extraction calls unless stated; thresholds below are fixed before the run; a mechanism that misses its threshold is dropped, not tuned.

**On language.** The order asks for Python. That is allowed here as "the order names the language". Two cautions. Anything that needs kernel semantics (period parsing, unit parsing, `name_key`, slot keys) must come from the frozen `onto` binary's JSON, not from a Python re-implementation, or the experiment measures a second parser. And these scripts will be rerun for every v4 candidate, which by `[E14]` makes them reusable code that belongs in Rust (an `examples/` target over `onto-core`). The sketches below are specifications, not saved scripts. The lead decides the language.

### P1 — Blocker matrix and oracle closure (run first; decides everything)

- **Question.** For each trap the kernel missed (the `OOS-v3.1` set behind `0/12`, plus `Boreal`, `Helios`, `Orion`), which slot component keeps its legs apart, and how many traps would close if that one component were perfect?
- **Method.** (a) Print the starvation counters on every corpus. (b) From each trap's ground-truth spec, locate the leg records each lineage actually extracted, or mark "leg never extracted". (c) Record the 8-tuple of each leg and the components on which legs that should bind differ. (d) Apply oracle edits to a *copy* of the ledger, one component at a time and then cumulatively, and rerun `onto conserve`. Oracle edits are written from the strings alone by someone who has not seen the outcome. (e) Apply the same edit *rules* to every `CTRL`, the 84 distractors and all 48 single documents.

```python
for trap in traps:                                   # from the sealed trap specs
    legs = find_legs(ledger, trap)                   # None if a leg was never extracted
    diff = {c for c in COMPONENTS if len({leg[c] for leg in legs}) > 1}
    for fix in [("basis",), ("period",), ("metric",), ("entity",), ("per",), COMPONENTS]:
        closes[trap, fix] = conserve(apply_oracle(ledger, legs, fix)).catches(trap)
report(closes, never_extracted, starvation_counters, new_conflicts_on_controls)
```

- **Kill thresholds.**
  - Basis-only oracle closes fewer than 3 of the 15 missed traps → proposal 1 is not a v4 headline; keep at most the currency rule.
  - Period-only oracle closes fewer than 3 → proposal 2 shrinks to the table-reach fix.
  - All-components oracle closes fewer than half → deterministic catching is capped by extraction recall; v4 pivots to aggregation and navigation, and proposal 3's contradiction engines are dropped.
  - Any proposed engine whose existing sibling ran zero times on the corpus that holds its target trap (for example `direction_checks = 0` on `pharm1`) is blocked until its legs are shown to bind.
  - Any oracle rule that creates a conflict on a control, a distractor or a single document is dead in that form.

### P2 — Basis-string taxonomy and the posture rule

- **Question.** Is posture really what fragments `basis`, and can a deterministic rule separate it without new single-document conflicts?
- **Method.** Dump every distinct `basis` string with counts per lineage and document (the `118 / 72 / 46` plus the haystack). Two independent labellers (two model families, human adjudication of disagreements) tag each token span as accounting scope, reality status, attestation, redundant unit, period qualifier or narrative. Then apply candidate rules offline through `name_key`: the currency rule; attestation moved out of the key. Count newly co-slotted reading pairs and label each disjoint one as true trap or honest difference.
- **Kill thresholds.**
  - Rows carrying an attestation token are under 10% of fragmented rows → posture is not the fragmentation; drop the factorization.
  - Labeller agreement on "attestation or scope" below κ 0.80 → the distinction is not well defined enough to become a type.
  - One or more new disjoint co-slotted pairs on controls, distractors or single documents → attestation may never merge slots; it stays a label.
  - The currency rule changes any `G1`–`G3` number for the worse → dropped.

### P3 — Taxonomy of the 390 ungrounded periods, and precision of each recovery rule

- **Question.** Where is the stated period of each `Unwritten` record actually printed, and how often would each candidate rule assign a wrong date?
- **Method.** For all 390 (`222 + 110 + 58`), compute mechanically: is the stated period printed anywhere in the document; where (title line, first lines, a heading beyond reach, a failed column header, a key-value line, nowhere); how many distinct dates stand in the head block; row depth in its table; whether the header is inside the model's window. Hand-label the true period for a stratified sample of at least 100 by reading the document. Evaluate three rules offline: table-block reach; stated-only document grounding; silent fill (as a negative control that is expected to fail).
- **Kill thresholds.**
  - Precision below 99% on the labelled sample (more than one wrong date in 100) → that rule is dead. A wrong date is worse than a dropped row.
  - Fewer than 10% of recovered rows land in a slot with a second independent reading or in a relation → not worth a provenance type.
  - More than 20% of recovered rows end `skipped_underkeyed` → the rows lack labels, not dates; fix extraction instead.
  - Any new conflict on the 48 single documents, or any `Atemporal → Nameplate` demotion on the 56-document and `OOS-v3.0` replays → dead.
  - Stated period printed nowhere in the document in more than 30% of rows → the model is inventing periods; no grounding rule should rescue those.
  - Prerequisite: a `DocHeaderShift` twin with stale admissions `0` out of at least 25.

### P4 — Bilinear coincidence null (target–decoy) and power

- **Question.** How many product identities hold by accident, and can a licensed subset reach the traps?
- **Method.** On real slots, enumerate dimension-admissible triples inside each `(entity, period, basis)` group; count closures and near-misses. Decoy: permute values among slots of equal dimension across entities and recount. Repeat for the licensed subset (the three numbers share a sentence or a table row, or `per` names the denominator). For each bilinear trap, compute discrepancy divided by product interval width.

```python
hits   = count(closes(a, b, c) for a, b, c in admissible(slots))
decoys = mean(count(closes(*t) for t in admissible(permute(slots, seed))) for seed in range(200))
fdr    = decoys / max(hits, 1)                        # same for near-misses and for licensed triples
```

- **Kill thresholds.**
  - Unlicensed FDR above 5%, or any unlicensed near-miss on a control → unlicensed search is killed for good (this is the expected outcome).
  - Licensed triples reach fewer than 3 trap legs → no bilinear work beyond the numerator-binding rule.
  - A trap whose discrepancy is under 1.5 interval widths is declared undetectable and removed from the catch target.

### P5 — Additive footing, partition axes and component structure

- **Method.** (a) Deterministic table footing over census anchors on every document (24 + 24 + 100 + 56): rows labelled as totals against the column above them; hand-check every violation. (b) `∑ parts` against the whole using existing `part_of` links and `LatticeRelation::Sum` on controls and single documents; count wholes with two or more partition axes. (c) Build the constraint hypergraph and count components in which at least two equations share at least two variables. (d) Count accounting-parenthesis negatives and how the scanner reads them.
- **Kill thresholds.**
  - (a) Any false footing violation on a single document that a structural, non-dictionary rule cannot remove → killed; fewer than 2 true catches across the trap sets → not worth building.
  - (b) Any violation on a control or a single document → sums over raw `part_of` links are dead until partition axes are licensed by text.
  - (c) Zero such components containing a trap leg → LP / Farkas / IIS stays killed.
  - (d) Any parenthesised negative read as positive → fix the scanner before any additive check exists.

### P6 — Eye-Opener harm and headroom pilot (prompt level, no compiler)

- **Arms**, same documents and questions, per model: `Z` where it fits; `MR-Z`; `O_rel` (pack with relevance only, no bundles: the missing ablation); `O_v31`; `O_eye` (kernel-visible structure rendered by a script); `O_placebo` (true but irrelevant structure of equal token count, the control for prompt length); `O_oracle` (the perfect hint written from the trap spec: an upper bound). Controls sampled at least 20 times per prompt. One extra A/B on controls: the silent line `Ratios: NOT CHECKED` present against absent, 30 samples each.
- **Kill thresholds.**
  - `O_oracle − best baseline` below +5 pp where the baseline is at or below 80% → no headroom for that model class; drop the claim for it.
  - `O_eye` raises the control false-alarm rate by more than 5 pp, or lowers trap recall on any model → that content type is dead.
  - `O_eye` no better than `O_placebo` → the structure has no value beyond length.
  - `O_v31` no better than `O_rel` on the haystack → today's bundles add nothing to the headline; say so in the v4 report.
  - `NOT CHECKED` wording moves control false alarms by more than 10 pp → fix the wording first.

### P7 — Benchmark validity pilot (before any comparative run)

- **Method.** Build the `N = 100–200` generator (section 7) and run only baselines on 20 pilot items per cell. Run the arm-identification test on briefs produced with non-empty packets. Run two judges on a set with at least 30% negative verdicts.
- **Kill thresholds.**
  - A cell whose best baseline is outside 25–75% after two difficulty adjustments is not used for any claim.
  - Arm identification above chance + 10 pp (upper 95% bound) after normalization → fix normalization before comparing arms.
  - Judge κ below 0.70 on the mixed set → no judge-scored claim.
  - Extraction cost per corpus not recorded → no amortization claim.

---

## 6. Pre-registered acceptance gates V4-G1 to V4-G8

| Gate | Requirement | Fails if |
|---|---|---|
| **V4-G1 No-harm superset** | Every v3.1 gate re-passes on frozen replays: `G3` `0/48`, `G3c` `0` bundles on all controls, `G4` stale `0/25` and `FyCySwap ≥ 23/24`, `E3` `0`, `skipped_unit 0/1,557`, 56-document `7/7` real with `0` false. All 395 tests pass unmodified (added, never deleted or loosened). `0` new crates, no `unsafe`, ledgers v1–v4 load. The single-document denominator grows to at least 300 documents (every haystack document alone counts). | Any regression; any test edited to pass. |
| **V4-G2 Deterministic catch** | On a new sealed `OOS-v4` and a sealed `N ≥ 100` set: Tension bundles catch at least 40% of *catchable* traps (every leg extracted by at least one lineage, decided mechanically before the run) and at least 25% of all traps, with `0` control bundles. Dev replay (`OOS-v3.1`, haystack) is reported, not gated: v4 was designed on it. | Below either rate, or any control bundle. |
| **V4-G3 Precision of each new finding type** | Target–decoy FDR at most 1% on dev; `0` emitted on controls, distractors, single documents; hand audit of every new-type finding on the sealed set at least 95% correct, with at least 20 findings, otherwise the type is `NOT CHECKED` and may not be claimed. | Any of the three. |
| **V4-G4 Period provenance** | Scope-wrong admissions at most 1 in 100 hand-labelled recovered rows; stale `0` out of at least 25 on each of `HeaderPeriodShift` and `DocHeaderShift`; at least 10% of recovered rows participate in a relation or a multi-reading slot. | Any wrong-date rate above 1%. |
| **V4-G5 Transfer** | Sealed over dev ratio of *relation participation* (measurements in at least one relation or multi-statement slot) at least 0.60. Survival is reported next to it and not gated. | Ratio below 0.60. |
| **V4-G6 Eye-Opener** | Frontier: `O_v4 − best baseline` has a lower 95% bound of at least −2 pp, and the control false-alarm difference has an upper bound of at most +5 pp. Small models: lower bound above 0 with a point estimate of at least +10 pp. `O_v4 > O_placebo` (lower bound above 0) for any claim that structure helps. Eye-opener share at most 25% of the packet; query-time reduction at `N = 100` at least `25×`. Each model class is tested and reported separately. | Any bound missed; pooled reporting. |
| **V4-G7 Benchmark validity** | Every cell behind a claim has its best baseline in 25–75%. Arm identification at most chance + 10 pp with non-empty packets. Judge κ at least 0.70 on a set with at least 30% negatives. Numeric answers are scored by program, not by a judge. Manifest hash is sealed after the freeze tag; no item, template family or entity reused from dev. Paired items sized for a 10 pp minimum detectable effect (about 240 pairs at 30% discordance `[E]`; recompute from the pilot). | Any item missing. |
| **V4-G8 Subtraction** | Every new mechanism ships with an off switch and a measured marginal sealed catch. A mechanism whose marginal sealed catch is zero is removed before release. `conserve` at `N = 100` stays within 2× of `114.5 ms`. | A mechanism kept "for later". |

---

## 7. Benchmark design

### 7.1 "Frontier Eye-Opener Value"

- **Definition.** The paired difference between `O_v4` and the strongest non-onto baseline at equal call and token budget, and separately against the equal-length placebo, on tasks where that baseline is between 25% and 75%.
- **Why three comparisons.** Against `O_rel` isolates bundles from retrieval. Against `O_placebo` isolates structure from length (v3.0's confound). Against the best of `Z`, `MR-Z` and a plain retrieval baseline is the claim a reader cares about.
- **Controls are half the design.** At least 40% of items carry no defect, so the false-alarm difference has a usable interval; about 300 control items per arm give roughly ±3.5 pp on a difference at a 5% base rate `[E]`.
- **Leak control with non-empty packets.** Strip statement ids, bundle ids and section titles from briefs; equalize length bands; then run the arm-identification test and publish the confusion matrix per arm. If one arm is identifiable, the comparison is not blind, whatever the pooled accuracy says.
- **Reliability.** Judges are scored on a set where verdicts vary. Trap and aggregation outcomes are decided by program wherever the answer is a number or a document set.
- **Mechanism check.** Report, per offered item, whether the brief cites it (`cites()`), and accuracy with and without citation. This is observational and is labelled so.

### 7.2 `N = 100–200` FinBalance-class multi-document aggregation

- **Generator, not a hand-written corpus.** A seeded deterministic ledger produces the documents and the truth, as FinBalance does. Use the idea, not its public split: it has been public since June 2026, and the extractors' training cut-offs are unknown `[?]`.
- **Domain-neutral conservation**, to respect the no-dictionary invariant and to test transfer: inventory mass balance, grid energy balance, trial patient disposition (randomized = analysed + excluded + lost), budget roll-up. The sealed set holds at least one domain and one inconsistency type absent from dev.
- **Three scored outputs per item.** The aggregate (program-scored within rounding); the contributing document set (precision and recall); the inconsistency, or "none" on controls.
- **Difficulty knobs.** Documents per sum `k = 3…40`; near-duplicate distractors differing in exactly one slot component (entity, period, basis, unit scale); restatements that supersede; claimed-and-verified pairs; partitions on two axes.
- **Ceiling and floor control.** Calibrate the knobs on a pilot using baselines only, never the onto arm, until baselines sit at 40–60%; freeze generator code and seeds by hash; generate the sealed set with fresh seeds after the v4 freeze tag.
- **Kernel-only score.** Report how often the kernel alone produces the exact aggregate and document set. This is where a deterministic engine can win outright and where proposal 3's restricted form earns its place.
- **Cost.** Report one-time extraction tokens and the break-even query count next to every token-reduction figure, as §4 of the v3.1 report already does.

---

## 8. Open points

- `[?]` Everything in 2.1 and 2.2 about what the real `basis` strings and the 222 rows look like. I saw three quoted strings and the counts. P2 and P3 replace inference with data.
- `[?]` The `HEADING_REACH` reading of table rows (2.2) is by code trace; a ten-line failing test settles it.
- `[?]` Whether the writer prompt in the `O_v31` arm contained the `NOT CHECKED` line.
- `[?]` How `units.rs` reads `(1,204)`.
- `[E]` The coincidence rates in CX-3.6 are order-of-magnitude; P4 measures them.
- Naming: "`H1`" means two different things in the two documents read (whole-quote grounding in the benchmark report; spaced prose as table rows in the review log). F2 and F6 keep them apart. The v4 spec should pick one.
 (all keys returned HTTP 402), so the one external lookup used the built-in web search.

**Source:** [FinBalance: A Multi-Document Accounting Reconciliation Benchmark (arXiv 2606.15949)](https://arxiv.org/abs/2606.15949)
