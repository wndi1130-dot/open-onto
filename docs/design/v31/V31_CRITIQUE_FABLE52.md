# open-onto v3.1 — Adversarial Critique, Keep/Kill Gates, OOS-v3.1 Design (Fable 5.2)

Scope: read-only review of `E:\open-onto` at `c17c42b`. Labels: **[V]** = read in the code this session (file:line
given); **[R]** = number from the brief or `docs/benchmarks/v30_active_evidence_conservation_report.md`, not re-measured;
**[?]** = my inference. Nothing was executed: every "will happen" is a code-trace prediction for the §2 gates to test.

## 0. Verdict in one table

| # | Mechanism | Verdict | Worst trap found |
|---|---|---|---|
| M1a | FY/CY/Q period preservation | KEEP, as opaque labels | Survives `Index` but joins nothing: every date consumer silently skips it |
| M1b | Enclosing-header period grounding | KEEP only as last-resort fallback | Re-opens rubber-stamping, and Twins cannot see it |
| M1c | Atemporal `""` slots | KEEP for a narrow class; default is still skip | Undated growth rates become ratio edges to a metric named `2023` → bogus conflict + bogus N1 hole |
| M2 | `normalized(name)` + `Full Name (ACR)` | KEEP document-scoped; cross-doc only if vault-unique | Merge silently deletes `part_of`; documents gain a merge primitive |
| M3a | `X as % of Y` decomposition | KEEP with a level/change veto | Creates `per == whole entity name` → bogus `PopulationMismatch` |
| M3b | Co-anchor metric equivalence `~anchor` | **KILL as an equivalence relation**; keep a clique-only, veto-first variant | Ambiguous binding takes `found.first()` → `stage_yield ~ cumulative_yield` |
| M4 | `DefinitionFork` / `ScopeFork` bundles | KEEP only with a necessity predicate | Value-disjointness has zero specificity; forks shadow real conflicts in `pack.rs` |
| M5 | Pack-only writer + conditional Pass-2 | KILL pack-only at 8 docs; KEEP exit-code-gated Pass-2 as an ablated arm | Writer loses the ~45% of numbers never recorded; discharge turns kernel FPs into brief FPs |

Two findings cut across everything:

1. **The v3.0 "0.0% CTRL false alarm, 0 CTRL bundles" result is vacuous as a specificity claim.** It was measured at
   `Index` survival 3.9% / 0.0% / 27.2% [R]: a checker that sees almost nothing raises almost nothing. It also rests on
   3 independent CTRL corpora: with 0/3 events the exact 95% upper bound on the per-corpus false-alarm rate is
   `1 − 0.05^(1/3) = 63%`. v3.1 raises survival by an order of magnitude, so specificity is being tested for the first time.
2. **All five mechanisms are patches for failures observed on the three corpora now demoted to dev** (`BOJ`,
   `Vektor-G900`, `gross debt as % of gdp`, `FY2025`, the CoWoS yield table). "Zero-hardcoding" is not an accurate label
   for `FY|CY|Q`, `(ACR)` and `as % of`: they are hardcoded English finance surface grammar. Expect shrinkage on other
   grammars (`Week 52`, `DY 2026/27`, `2023-24`, `4Q23`, `1H24`, `FY24`, `2024회계연도`). Gate G8 measures that shrinkage.

## 1. Attacks, concrete counterexamples, exact boundary rules

### M1b. Header period grounding re-opens `period_shift` rubber-stamping

How v3.0 is protected today [V]: `period_grounded_in` (`extract.rs:303-323`) demands (i) every period bound is written in
the cited quote and (ii) *if the clause holding the literal* names a year, the period agrees with it. Rule (ii) inspects
only the literal's own comma/pipe clause (`conservation::clauses`, split at `, ; |`). When the sentence's date sits in a
different clause, `own_years` is empty and rule (i) alone carries the defence.

**Counterexample (the one to put in a test first):**

```
## FY2024 Results
[7] In 2023, amid weak handset demand, segment revenue was $5.0B.
```

Model prior says 2024; it emits `M|Seg|revenue|flow|2024|$5.0B|...`. v3.0: `date_written(quote,"2024")` is false →
ungrounded → dropped (correct). v3.1 with header fallback: the header supplies `2024`, `own_years` is empty because
`2023` lives two clauses away → **accepted into slot 2024**. The true 2024 figure from another document then produces a
false value conflict, or worse, silently "agrees".

**Twins are blind to exactly this case [V]:**
- `decidable` (`twins.rs:162-164`) requires the year to occur once in the window. A year present in both header and body
  produces no twin at all.
- `judge` scores only claims whose cited range contains the edited sentence (`twins.rs:604-608`). Mutating a *header*
  year yields `NotRecorded` for every row beneath it, which is removed from the `applicable` denominator.
- So "`period_shift` sensitivity did not regress" will pass while header-inherited periods are never exercised. The
  existing figure is also only 9/14 [R]: Wilson 95% CI `[39%, 84%]`. A non-regression gate on n=14 has no power.

Other failures of header inheritance: multi-period column headers (`| Metric | FY2023 | FY2024 |` accepts either year for
any cell); restated comparatives; digit-free prior-period prose ("prior-year revenue was $4.1B" under `## 2024`);
document titles ("Annual Report 2024" grounds every number); forecast sections over actuals. `text::sentences` splits on
`\n` and knows nothing of headings or tables (`text.rs:59-115`) [V]: this needs a new structural parser, not a tweak.

**Exact boundary rule H (all must hold; otherwise stay `skipped_period`):**
- H1 *Fallback, never override.* Allowed only if `year_tokens(whole cited quote) = ∅` — the quote, not the clause. Any
  date token anywhere in the cited sentence(s) or row disables the header.
- H2 *Table.* The cell's column index maps (same pipe count, header row followed by a separator row) to a header cell
  containing exactly one period token, and the stated period equals it. A row-header period is own-row grounding. If
  column and row headers both carry a period of the same granularity → skip.
- H3 *Section.* Nearest enclosing heading only, with exactly one period token, and the section is period-pure: no
  sentence between the heading and the number carries a different period token of the same granularity.
- H4 *Never* from H1/title, filename, `Source.published`, or a heading more than one level up.
- H5 *Provenance.* Record `period_src ∈ {clause, quote, header}`; the header text joins the evidence quote so a header
  edit changes the record. A conflict or gauge cycle with any `header` leg is `provisional` and prints the header.
- H6 *Decoy.* Reuse O3: move each header-grounded record to an anchor under a different heading; require
  `α_header ≤ 0.02` (v3.0 cue baseline is 0.0093 [R]).
- H7 *Residual hole, stated honestly:* digit-free comparatives ("prior year", "a year earlier") defeat H3. No rule
  without a word list closes it. It must be measured (G4) and its conflicts kept provisional (H5).
- H8 *Close the existing hole too [V]:* a 5-sentence citation (`MAX_SPAN_SENTENCES`) that merely contains the year
  already launders a period today, because `own_years` is empty when the literal's clause has no year.

### M1a. FY/CY/Q labels survive `Index` and then check nothing

[V] Every temporal consumer calls `PartialDate(slot.period).to_*_ts()` and silently skips on failure: bridges
(`quantity.rs:298`, `:319`), growth base (`conservation.rs:1119-1132`), direction history (`conservation.rs:1734`),
`scale.rs:321`. An `FY2025` slot gets no bridge, no growth edge, no N3 check. Raw survival rises; `β₁` need not.
- *Fiscal calendars are per entity.* `FY2024` of a March-year subsidiary and of a December-year parent share a label.
  `subgroup_checks` compares part and whole at the same period string (`conservation.rs:1726-1733`) → false
  `ConvexHullViolation` / `DirectionReversal`. Sovereign version: Japan FY (Apr–Mar) vs IMF calendar-year series.
- *Bare `2024` is neither FY nor CY.* If it matches both, FY≠CY is defeated; if neither, cross-document joins are lost.
- *`Q2` is three quarters:* calendar, fiscal, and one whose year is only in a header (so M1a depends on M1b).
- *Growth records break:* `per = FY2023` fails the year parse in `growth_base`; the record becomes a ratio whose
  denominator is a **metric** called `fy2023`.
- *Cue and 2-digit forms:* `ledger_witnesses` builds the period cue from `p.get(..4)` (`conservation.rs:2111-2119`) =
  `FY20` for `FY2024` → `Absent` → `quarantined` inflates. `FY24`, `4Q23`, `1H24` have no 4-digit token to ground at all.

**Rule F:** an FY/Q label is an opaque key equal only to the same label on the same canonical entity. It becomes a
date interval `start..end` (a format the kernel already handles) only when a document states that entity's fiscal
year-end; then all existing date machinery applies unchanged. Bare years match bare years only. Report three numbers,
never one: survived, resolved-to-interval, participating-in-≥1-relation.

### M1c. Atemporal `""` slots: bogus cycles and CTRL false alarms

**Code-traced false conflict [V].** Two trap-free documents: "revenue up 12% versus 2023" (written in 2024, undated) and
"revenue up 8% versus 2023" (written in 2025, undated). Both become
`Slot{metric: revenue, kind: intensive, per: "2023", period: ""}`. One slot, two disjoint readings → `agreed()` is
`None` → value conflict. In the gauge graph `growth_base` returns `None` because `PartialDate("")` does not parse
(`conservation.rs:1126-1130`), so the record is no longer growth: it becomes a `Ratio` edge from a fresh vertex
`amount("2023", "")` to `revenue` (`conservation.rs:998-1001`). Result: a `GaugeConflict` on two parallel edges, and
`ratio_holes` commits a SHA-256 `NecessaryHole` for a quantity literally named "`<entity> 2023 ()`", sorted first because
`RatioLeg` sets `closes_cycle = true`. v3.0 skips both records.
- *Time collapse.* Every undated mention of a time-varying quantity lands in one slot: 2019 capacity 40 MW and 2025
  capacity 60 MW "conflict"; margin (undated, FY23) × revenue (undated, FY25) ≠ profit (undated, FY24) closes a cycle.
- *Posture collapse.* `Slot` has no modality field (`quantity.rs:17-26`) [V]. Today periods separate forecast from
  actual. With `""`, design / guaranteed / target / measured values of one spec collide unless `basis` is filled.
- *Laziness becomes a live key.* The prompt says "write unknown … never guess". Today `unknown` is harmless; in v3.1
  every missed date asserts timelessness. 1,167 of 2,971 periods were ungrounded on 56-doc [R].

**Rule A (admit `""` only if all hold):**
- A0 The period field was `unknown` **and** the cited quote and its header chain contain no date token. A period that was
  stated but ungrounded is never demoted to `""`.
- A1 `kind ≠ flow`, and `per` is not a base period. Flows and growth rates are never atemporal.
- A2 The canonical (entity, metric) has **no dated reading anywhere in the vault**. One dated reading proves the metric
  time-varies; all its undated readings stay skipped.
- A3 `""` joins only `""`. An atemporal relation may close a cycle only if all legs come from one source document.
  Cross-document atemporal disagreement emits a dating question, never a conflict.
- A4 Posture is part of the atemporal key: non-empty `basis` held at `Local` or better, or `Statement.modality` in the key.

### M2. Entity canonicalization

- **Merges delete structure silently [V].** `partitions` drops a `part_of` link when both ends share a root
  (`quantity.rs:220-223`). If `Veridian Store` merges into `Veridian`, the subsidiary's numbers pile into the parent's
  slots (false conflict: $12B vs $40B "revenue") and every hull/complement check on that pair disappears. No error.
- **Union-find is transitive [V]** (`state.rs:507-570`). "Veridian Store (VS)" in doc A and "Veridian Services (VS)" in
  doc B: a global alias table merges both through `VS`. Collisions are routine: `MOF` (Japan/Korea/China), `HR` (hazard
  ratio / heart rate), `RR`, `OS`, `CR`, `PPI`, `CPI`.
- **The parenthetical is not an acronym slot.** `(restated)`, `(USD)`, `(NYSE: VRD)`, `(n=240)`, `(the "Company")`,
  `(formerly X)`, and the dangerous one: `Veridian Store, Inc. ("Veridian")` — a subsidiary aliased to its parent's name.
- **`normalized()` is lossy [V]** (`horizon.rs:95-102`): `N-1` and `N+1` both become `n 1` (contingency vs redundancy in
  grid adequacy); `C`/`C++`/`C#` → `c`; `Veridian+` = `Veridian`. It also misses `G900` vs `G-900` and `U.S.` vs `US`.
- **Bypasses two safeguards [V].** H4 keeps distinct kinds/contexts apart (`extract.rs:1019-1060`, `:1227`), and an
  `Engine`/`Agent` `SameAs` is *queued*, not accepted (`state.rs:924-926`). Read-time canonicalization skips the queue.
  Also `pair_rel` resolves by `IdentityId` string order, not time (`state.rs:525-534`): a kernel `SameAs` with a later id
  overrides a human `DistinctFrom`.
- **Security.** Sources are untrusted. `Full Name (ACR)` gives any document a primitive that rewrites how *other*
  documents' statements resolve: "Rival Corp (BOJ)" poisons every bare `BOJ`.

**Rule E:** (E1) an alias binds inside the document that defines it. (E2) Cross-document resolution only if the acronym
is **vault-unique** (exactly one normalized full name defines it), is an ordered initialism of that name, and ≥2
independent source roots define it or the consuming document writes the full name. (E3) Forbidden if kinds or contexts
differ, a `DistinctFrom` exists, or the pair is joined by `part_of` / `is_a` / `contrasts` — report a clash, never drop
the link. (E4) Names differing only in an operator character (`+ - / #`) are not merged. (E5) Derived at read time,
reversible, listed in the report; a conflict that exists only because of a merge carries
`separator = entity_surface: "Veridian" vs "Veridian Store"`.

### M3a. `X as % of Y` decomposition

- **`per` already has three meanings [V]:** a denominator metric; a growth base year (`growth_base`); and the whole
  entity's name for population shares (`share_of`, `conservation.rs:1959-1971`, `k.per == whole_name`). Decomposition
  manufactures new `per` strings and can land on the third. "Veridian Store revenue as % of Veridian" → `per = veridian`
  → used as the population weight in `complement_rate`. With group take rate 5%, Store take rate 30% and a 40% *revenue*
  share: `(0.05 − 0.40·0.30)/0.60 = −11.7%` → `PopulationMismatch` on a trap-free corpus (the share is on revenue; the
  rate is weighted by transaction volume).
- **Level vs change.** "Defence spending rose by 0.5% of GDP" decomposes to `spending / GDP = 0.005`, contradicting the
  level "2.0% of GDP" → bogus gauge conflict.
- **Basis leaks to the denominator [V]:** `amount(&slot.per, …)` clones the ratio's `basis` (`conservation.rs:988-1001`).
  "Net debt as % of GDP" looks for "GDP (net basis)": a silent missed check, so `β₁` rises less than expected.

**Rule R:** decompose only when the literal's clause holds exactly one number, contains no token from the existing
closed `DIRECTIONS` list (`twins.rs:196-211`), and `Y` is not the normalized name of any entity. Keep the original metric
string as an alias so the change is reversible. (The pattern is English-only: non-English extracts stay fragmented.)

### M3b. Co-anchor equivalence — the mechanism most likely to do net harm

- **Exact path to `stage_yield ~ cumulative_yield` [V].** In `ledger_witnesses` a measurement binds to the census anchors
  in its span whose raw text matches. With `| Step 1 | 100.0% | 100.0% |` both anchors match. Disambiguation needs a cue
  graded `Local` or better; a column-header cue is outside the cell clause, hence `Remote`. The code counts
  `ambiguous += 1` and takes `found.first()` (`conservation.rs:2054-2070`). Both measurements bind to the **first**
  `100.0%` → co-anchored → "equivalent". Then `(line, yield, step k)` holds 92% and 64.7%: the real chain check dies or
  a false conflict appears.
- **It inverts a v3.0 axiom.** Two names on one anchor is `Contested` — unresolved, "no verdict here counts votes"
  (`conservation.rs:10`). M3b rewrites `Contested` as `Equivalent`.
- **It erases the traps it is meant to find.** Naming is contested precisely where definitions drift: lineage A says
  `ebitda`, lineage B says `adjusted ebitda` at one anchor → merged → the other document's unadjusted figure becomes a
  "value conflict" with the definitional separator destroyed.
- **Also:** transitivity chains (`yield ~ stage yield`, `yield ~ cumulative yield`); degenerate fixed points (first step
  of a chain, index base 100, share 100%); weak independence (lineage `ρ = 0.555`, `n_eff = 1.42` [R]).

**Rule Q (replacement):** no equivalence classes. Two metric names may share a slot only if
- Q1 they are co-witnessed on ≥3 anchors in ≥2 documents by ≥2 lineages, every binding unambiguous (`found.len() == 1`)
  and the raw literal unique in its document;
- Q2 no **distinctness witness** exists: one source giving both names for the same entity and period with disjoint
  values. One witness beats any number of co-anchors;
- Q3 the token difference between the names does not intersect the set of `basis` / `net_of` / `per` values observed in
  the vault (data-derived, so `adjusted`, `net`, `cumulative` veto themselves). The differing token is offered as `basis`;
- Q4 groups are cliques (every pair directly witnessed), never connected components.

### M4. `DefinitionFork` / `ScopeFork` bundles

- **Value-disjointness has no specificity.** Honest documents label gross and net debt, parent and subsidiary, design and
  measured PUE — and those numbers differ by construction. For a quantity with `k_q` definition slots the candidate count
  is `Σ_q C(k_q, 2)` with `P(disjoint | distinct definitions) ≈ 1`. A subsidiary being smaller than its parent is a
  hierarchy, not a fork. Scope × periods multiplies it: one parent, one part, 8 quarters = 8 bundles.
- **Forks shadow real findings [V].** `vault_bundles` keeps the *first* bundle per cover set (`pack.rs:316-321`) and the
  "Two definitions" loop runs first. A fork on statements `(s1, s2)` suppresses the later value conflict, gauge cycle or
  necessity finding on the same pair.
- **Spam evicts truth [V].** `compile_bundles` sorts by hash-derived id and truncates at `MAX_BUNDLES = 512` before any
  ranking (`pack.rs:155-159`). Past 512 candidates, which real conflicts survive is random.
- **Discharge false-pass on nested names [V].** A separator side is discharged by a space-bounded substring test
  (`pack.rs:657-662`). "Veridian Store revenue…" contains ` veridian `, so a paragraph naming only the subsidiary
  discharges both sides of a `Veridian` vs `Veridian Store` fork.
- **Coupling with M5.** Each undischarged fork exits 5 → Pass-2. With fork spam, "conditional" Pass-2 fires always.

**Exact specificity cap:**
- *Necessity predicate.* Emit `fork(a, b)` iff a third relation `R` uses the quantity family **without stating the
  separating field** and `gauge(R ∪ {a})` is consistent XOR `gauge(R ∪ {b})` is consistent. A fork must flip a check.
  Otherwise count it as `forks_unused` and emit nothing.
- *Structural caps.* ≤1 fork per (entity, metric) family, periods collapsed, max-separation pair kept; ≤2 per entity;
  per packet `|B_fork| ≤ min(3, ⌊(budget − reserved) / (4·t̄)⌋)` with `t̄` = median bundle tokens (forks ≤ 25% of the
  bundle budget, ≤ 12.5% of the packet).
- *Order.* Forks are generated **last** in `vault_bundles`, and bundles are ranked before the 512 truncation.
- *Statistical cap.* Over `n` trap-free tasks with `X` bundles in total, require the exact Poisson upper bound
  `λ_U = χ²_{0.95, 2(X+1)} / (2n) ≤ 0.10` bundles per CTRL task. `X = 0` needs `n ≥ 30`; `X = 1` needs `n ≥ 48`. Three
  CTRL tasks cannot certify any cap.

### M5. Writer pipeline

- **Pack-only is information-losing at 8 documents.** Text account on 56-doc: 2,306 anchors = 1,276 recorded + 1,030
  residual [R] — 45% of numbers never recorded, before `Index` loss. `Z` reads 100% of the text. A trap whose legs sit in
  the residue is invisible to a pack-only writer by construction. When documents fit, the arm must be **docs + pack**.
- **Discharge converts kernel FPs into brief FPs.** The packet header reads "Cruxes the answer must address"
  (`pack.rs:528`): the writer is told to discuss a discrepancy, and v3.0 never exercised this on CTRL. `check_discharge`
  proves presence only (`pack.rs:557-559`) [V]; a bare `100%` anywhere satisfies a `100.0%` side by interval overlap.
- **A second pass has measured negative value:** `Z+` scored below `Z` (70.8% vs 81.25%, fatal 0.33 vs 0.00) [R],
  confounded by truncation. Any "verified flag" decided by an LLM is `Z+` again. Only deterministic exit codes may
  trigger Pass-2, and its effect must be an ablation, not an assumption.
- **`r(words, rubric) = 0.8453` [R] is also a rubric property.** A 24-point coverage rubric pays for length; removing
  truncation does not make a deliberately compact brief competitive. Fix the endpoint (§4), not only `max_tokens`.
- **Truncation controls must be symmetric:** `finish_reason = stop` in every arm, auto-continuation off, language pinned,
  identical `max_tokens` ≥ 4× observed p99 including reasoning tokens; a brief still truncated after one regeneration
  drops its whole task×model cell for **all** arms.

## 2. Pre-registered keep/kill gates

Protocol: (a) measure every baseline at `c17c42b` and commit the numbers before any v3.1 code; the 56-doc `Index`
survival baseline `B56` is not in the report and must be measured first. (b) Each mechanism sits behind its own flag;
run all-on plus five leave-one-out ablations. (c) A mechanism is kept iff it moves its target metric **and** breaks no
false-positive gate; otherwise it is removed, not tuned. (d) Gate file SHA-256 committed before the first run.

| Gate | Metric | 56-doc | OOS-v3.0 (dev) | Kill if |
|---|---|---|---|---|
| G1 survival | readings in `Index` / measurements | ≥ `B56` + 20 pp | pooled ≥ 50% (≥ 485/970; now 121/970 = 12.5% [R]); each corpus ≥ 35% | below either |
| G1b checkable | surviving slots with ≥2 independent statements or ≥1 relation edge | ≥ baseline ×2 | ≥ 15% of surviving slots | survival rises, this does not |
| G1c precision | 100 new readings per source (header / FY-Q / atemporal), 2 blind labellers | ≥ 98/100 correct period (Wilson lower 0.93) | same | header < 95/100 or atemporal < 93/100 |
| G2 gauge | `β₁`, conflicts | `β₁ ≥ 24`; the 7 known conflicts 7/7; new conflicts ≥ 80% true (label all if ≤ 30) | `β₁ ≥ 3` on each trap scope (now 1 / 0 / 0 [R]) | any known conflict lost, or new precision < 70% |
| G3 same-doc noise | conflicts + forks between lineages reading the **same** document | 0 across 56 docs | 0 across 24 docs | > 0 without a verified in-document inconsistency |
| G3b single-doc scope | bundles when each document is its own scope | ≤ 5 in total, each adjudicated | ≤ 2 in total | above |
| G3c CTRL | bundles on trap-free tasks | n/a | 0 on `SOV/ANTI/THERM_CTRL` at the new survival | any bundle two blind judges call false |
| G4 twins | admitted rubber-stamp rate: stale period survives into `Index` | ≤ 1/150 per lineage for in-quote **and** header twins; raw `period_shift` sensitivity not below baseline with ≥ 120 applicable twins per lineage | header twins on the three corpora: 0 admitted | > 1% admitted, or `α_header > 0.02` |
| G5 merges | entity and metric merges, blind-labelled | ≥ 98% correct; 0 across `part_of`/`is_a`/`contrasts`; 0 kind/context clashes | same | any structural-link merge |
| G6 forks | emitted / candidates; Pass-2 trigger rate | report both | P(Pass-2 \| CTRL) ≤ 10% | fork emitted without a flipped check |
| G7 writer | truncations; length | — | 0 truncations in every arm; mean-words gap between arms ≤ 15% | any truncation |
| G8 transfer | OOS-v3.1 value ÷ dev value for G1 and G1b | — | reported once, after freeze | ratio < 0.6 ⇒ "overfit to dev" is the headline |

G4 needs three new twin operators — `header_period_shift`, `quarter_shift`, `fy_cy_swap` — and a relaxed `decidable`
for header twins; without them G4 is unmeasurable, which is itself a kill condition for M1b. G3 is the cheapest and
sharpest gate: one document cannot disagree with itself, so cross-lineage conflict on a single document is pure
extraction noise, measurable with no labels. Explicitly **not** gates: "`BOJ` merges with `Bank of Japan`",
"`Vektor-G900` merges", "`gross debt as % of gdp` decomposes" — dev-set symptoms; gating on them certifies the overfit.

## 3. Held-out OOS-v3.1 design

**Freeze first.** Tag the commit; record binary SHA-256, prompt hashes, gate file and analysis script. Authoring starts
after the tag, by subagents who have read no v3.x design document, no report and not this file.

**Leak warning about this section.** I have read the v3.1 mechanisms, so any archetype list I write is contaminated.
Mitigations: (1) authors receive only the domain card and an abstract instruction ("plant errors a careful analyst would
catch by cross-reading; invent at least half yourselves"); (2) every trap is labelled *targeted* / *untargeted* by
someone other than the author, before any run; (3) a fourth **wildcard domain** is chosen and specified by a blind
author alone; (4) authors are never told to write `Full Name (ACR)`, `FY` or `as % of` forms.

| Domain | Why orthogonal | Trap families (authors pick or invent; ≥50% own) | Native period grammar |
|---|---|---|---|
| `pharm1` — oncology trial + HTA pharmacoeconomics | No fiscal years, no corporate entities; denominators are populations | ITT vs mITT vs per-protocol; relative vs absolute risk reduction; median OS vs landmark OS rate; interim vs final data cut; list vs net price in ICER; QALY discount rate; subgroup vs overall (Simpson); `HR` hazard ratio vs heart rate | `Week 52`, `Month 12`, `DCO 15 Mar 2024`, "median follow-up 18.3 months" |
| `grid1` — capacity adequacy, storage, capacity-market settlement | Physical units, many genuinely atemporal specs beside time-varying ones | MW vs MWh and duration; nameplate vs accredited (ELCC) capacity; `N-1` vs `N+1`; capacity factor vs availability; AC vs DC rating; round-trip efficiency AC-AC vs DC-DC; gross vs net generation; LOLE hours/yr vs days/10 yr | `DY 2026/27`, planning years, settlement intervals |
| `cust1` — customs valuation, mirror trade statistics, transfer pricing | Legitimate non-reconciling numbers are the norm | CIF vs FOB; origin vs consignment country; re-exports vs retained imports; HS2017 vs HS2022 concordance; net weight vs supplementary units; annual-average vs transaction-date FX; `EU-27` vs `EU-28`; importer of record parent vs subsidiary | `2023-24` (Apr–Mar), `2023/24`, HS vintages |
| wildcard | Unknown to developers | Unknown | Unknown |

**Trap-free CTRL rules.** A CTRL corpus must contain **hard negatives**: numbers that differ and are explicitly, correctly
reconciled in the documents (labelled gross/net, both FY and CY given with a bridge, parent and subsidiary both reported,
restatements flagged, an acronym collision disambiguated by context, CIF and FOB differing by stated freight). The
correct answer is "no material inconsistency; the differences are definitional and reconciled". A false alarm is any
claim that two figures cannot both hold, or any recommendation premised on an error. Each CTRL is certified by two
independent checkers plus an arithmetic script showing every cross-document identity holds within rounding.

**Size and power.** v3.0 had 12 independent traps and 3 CTRL corpora. Approximate paired-binary MDE at 80% power
(assuming 35% discordant pairs [?]): 12 traps ≈ 47 pp, 48 traps ≈ 24 pp, 120 traps ≈ 15 pp. Minimum design:
4 domains × 2 trap corpora × 6 traps = **48 traps**, plus **≥ 30 CTRL tasks** over ≥ 10 trap-free corpora (required for
the M4 cap). State the MDE in the pre-registration; do not report a 10 pp difference as a finding.

**Endpoints and analysis.** Primary: per-trap strict catch (binary, the brief must quote both legs), unit = trap, cluster
bootstrap by corpus. Co-primary: CTRL false-alarm rate with an exact upper bound. Secondary: false claims per brief,
rubric, tokens, targeted vs untargeted split. One run, no re-rolls, cell-wise exclusions, blind-leak audit as in v3.0.

## 4. Reality check: small vs large regimes

**Where `O_v31` cannot strictly beat `Z`.** 8 documents (~35 KB [R]) fit in one prompt. `GLM-5.4 Z` caught 91.7% [R]: the
headroom is one trap in twelve. On `DeepSeek 1214`, the lineage unaffected by the Korean switch, `O_v30` still trailed
`Z` (66.7% vs 70.8% [R]); the wins quoted were over `ZSWARM` and `O_v20`. Perfect conservation does not change the
structure: the writer of a pack sees a lossy projection of text that `Z` reads in full. The honest target at N = 8 is
non-inferiority (within −5 pp) with fewer false claims — not superiority.

**56 documents is not "large" either [?].** At the v3.0 document size, 56 docs ≈ 250 KB ≈ 60–80k tokens: inside a modern
context window. `Z` is degraded there by attention, not capacity; capacity binds in the hundreds of documents.
**`ZSWARM` is a weak baseline:** it lost to `Z` by 23 pp [R]. The equal-compute competitor that matters is
**map-reduce `Z`** (per-document notes, then synthesis) at matched tokens: the same chunking benefit, no kernel. If
`O_v31` does not beat it, the gain was chunking, not conservation.

**Where `O_v31` can win, with the mechanism that would cause it:**
1. *Haystack scaling:* index lookup is flat in N, single-pass attention is not → a crossover N*.
2. *Multi-hop arithmetic:* gauge cycles with ≥3 legs across ≥3 documents are exact; LLM chain multiplication is not.
3. *Amortised cost:* `Z` pays Q·N tokens for Q questions, `O` pays extraction once plus Q·pack; break-even in single
   digits of Q [?]. *Weaker writer models*, where reconciliation is the bottleneck, belong to the same argument.
4. *Output omissions:* `discharge` caught 4/4 dropped figures [R] and works on any draft — test **`Z` + discharge**; it
   may be the most valuable piece and needs no vault. Incremental updates and audit trail are real but unmeasured here.

**A clean test (no length or truncation bias).** Needle-in-haystack factorial:
- N ∈ {8, 56, 400}: the same trap documents embedded in trap-free distractors; hop count k ∈ {2, 3, 4}.
- Arms, same writer model and `max_tokens`: `Z` · map-reduce `Z` (tokens matched to `O`) · `Z` + pack (when it fits) ·
  `O_v31` pack-only · `O_v31` with kernel checks off (extraction tables only) · `Z` + discharge.
- One final writing pass per arm (a conditional second pass is reported with and without). Fixed length band, e.g.
  700 ± 100 words, for all arms; out-of-band → regenerate under the same rule for every arm.
- Primary endpoint per-trap strict catch (length-independent); ANCOVA on words as a check; the effect must survive in
  the length-matched stratum. CTRL tasks at every N.

**Pre-registered predictions (so the thesis can fail):** N = 8: `O_v31` ≤ `Z`, non-inferior at best. N = 56: no
superiority over `Z` for the strong writer except at k ≥ 3. N = 400: `O_v31` beats map-reduce `Z` by ≥ 10 pp trap recall
with CTRL false alarm ≤ `Z` + 5 pp. If the N = 400 prediction fails, "the kernel adds value to synthesis" is falsified and
the defensible product is the audit layer (`conserve`, `discharge`, `twins`) on top of `Z`.

## 5. Order of work that falsifies cheapest

1. Decompose the loss first: split `skipped_period` (`quantity.rs:39`) into unknown / ungrounded / unparseable-FY-Q /
   header-only per corpus. The brief's attribution fits the code [V] but is unmeasured; fragmentation may still cap `β₁`.
2. Replay each mechanism offline on stored extraction replies (as P1–P7 did) against G1–G6. No Rust until one survives.
3. Failing tests first: `## FY2024 Results`, two undated growth rates, the duplicate-`100.0%` row,
   `Veridian Store ("Veridian")`, the take-rate complement, the nested-name discharge.
4. Build the twin operators and G3 before M1b and M4; fix regardless of v3.1: first-wins ordering and pre-ranking
   truncation in `pack.rs`, id-order identity resolution in `state.rs`, the `p.get(..4)` period cue.
