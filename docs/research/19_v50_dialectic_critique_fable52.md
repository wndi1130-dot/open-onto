# open-onto v5.0 — Independent First-Principles Critique (Claude Fable 5.2)

Scope: `the repository root` at `main` = `6ba7926`, read-only. Tracked files are clean. One untracked file exists, `docs/research/18_v50_3d_jepa_codeworld_astra_blueprint.md`; I did not create it. Nothing in the repo was modified.

Evidence status
- `[V]` = I read that source line this session. Every `file:line` below is `[V]` unless marked.
- `[?]` = inference from reading, not executed.
- `not_run`: profiler, `cargo test`, any benchmark replay. This worker has no shell tool, so every latency attribution below is static analysis.
- Not opened: the four sealed `LedgerScale-150` vaults and the raw benchmark JSON logs. The six "forensic starting facts" are taken from the brief as given.
- Sections 0–5 were written before I read the untracked blueprint and do not depend on it. Section 6 answers it.

---

## 0. Verdict

1. **None of the six v4.1 losses is caused by missing geometry, JEPA or code-worlds.**
   - Suite 2: two printing bugs and one silence bug.
   - Suite 3: a dealing bug that splits every tension pair across hands, plus an arm that was mostly the placebo.
   - LedgerScale: one free-text key that conflates three things, a closed 15-word vocabulary, and a rule gated behind the wrong precondition.
   - Latency: an uncapped cross-product and per-lineage repetition are the leading suspects `[?]`.
   - `align applied = 0`: the correct outcome for the proposer that was used, with a task-generation defect behind it.
   - Parser recovery: not diagnosed here beyond one suggestion (2.6).
2. **Most of the proposed v5.0 pillars already exist in the tree under plainer names.** H¹-type cycle obstruction: `conservation.rs:816`, `:888`, `:1699`; sign holonomy: `sheaf.rs:109`. Predictive ledger: `expect.rs`, `conservation.rs:637` (`residue`). Counterfactual worlds: `worlds.rs`, `scenario.rs`, `manifold.rs`, `sim.rs`. Re-labelling them wins nothing.
3. **Six things are new, real and ablatable** (section 1, right column): typed transport legs, factoring `basis` into stage / provenance / reality, verified induced laws, closure-verified merges, draft-as-document audit, tension-pair dealing with derived cards.
4. **Two of the requested wins are not winnable as framed.** `vantage` *replacing* a checklist, and `deal` *beating* full-corpus `D0`, on corpora that fit in the model's context. Both arms are subsets of what the baseline already reads. Parity is the honest target for both; a win needs a reframed contrast or new derived content (2.2, 2.3).

### Premises in the brief that the code or report contradicts

| Brief / report claim | What I found |
|---|---|
| Fact 6: `decoys_issued = 0` is what blocks the 34 real `yes` proposals | It is one of two independent blocks, and removing it would admit nothing. The proposer chose a decoy in 49 of its 83 `yes` answers (report lines 47-50). With cust1 `same_entity` `V=10, R=8`, the knockoff bound `(V+1)/(k·R) ≤ 0.2` needs `k ≥ 6.9` decoys per candidate; grid1 (`V=5, R=2`) needs `k ≥ 15`; pharm1 (`V=34, R=20`) `k ≥ 8.75`. `MAX_HARD_DECOYS = 32` (`align.rs:22`) makes that unreachable. `applied = 0` is correct for this proposer. |
| Report line 26: the remaining ~550 ms is `quotient`/`balance`/`gauge` | Not profiled as far as the repo shows. Reading the code, the strongest suspects are elsewhere (2.1). Treat the attribution as `[?]`. |
| Suite 2 `5 vs 21`, `p = 0.0025` | 26 judgments over 20 shared pairs are not independent (the report says so, line 65). More important: in 7 of the 10 vaults the `V` arm was a junk page (fact 1). The result measures printing bugs, not the concept. |
| Report line 5: `0` hardcoded domain literals in `onto-core` | False as written. `align.rs:1468-1470` (`placebo`, `control`, `sham`, `vehicle`), `align.rs:1472-1483` (`subsidiary`, `europe`, `emea`, `apac`), `facet.rs:33-64` (`guidance`, `consensus`, `budget`, `pro forma`), `grounding.rs:184` (six currency codes only), `quantity.rs:545-553` (bridge leg words). The last two *grant* licences. |
| The four LedgerScale vaults are a sealed test | Their internals are now listed in the brief and in the report (line 45). They are development data from here on. Tuning v5.0 to them and reporting `4/4` would be overfitting. |

---

## 1. Buzzword autopsy

| Pillar | Fake on 8–120-doc vaults (do not build) | Real mechanism (build, with ablation) |
|---|---|---|
| **H₂ cavities** | A relation graph has no 2-cells. Any 2-complex you bolt on (cliques, laws-as-faces, witnessed triples) makes β₂ a function of *absent* cells. On the 56-doc vault the text census found 2,306 unit-bearing numbers and 1,276 were recorded (`docs/design/v31/V31_CRITIQUE_FABLE52.md:229`, v3.0-era). At ~55% recall the six edges of a minimal 2-cycle are all present with probability ≈ 0.55⁶ ≈ 3%. A "void" is an extractor miss, not a finding. | Nothing. Keep reporting β₁ (`betti1_full`, `delta_betti1`, `conservation.rs:1636-1647`). An H₁ cycle with one unstated leg is already `ratio_holes` (`conservation.rs:2105`). |
| **Hodge / sheaf Laplacian** | Eigen-decomposition is floating point; it breaks exact rational arithmetic. Its kernel dimension answers what LP feasibility already answers, and `certify::minimize_iis` already localises the obstruction exactly (`balance.rs:2507`). | Nothing new. The one place topology buys something is speed: 2-core pruning before Bellman–Ford (2.1, S4). |
| **Fiber bundle / gauge transport** | "Connection" and "curvature" as vocabulary. | **Typed transport legs.** A leg in another frame (currency, unit, finer basis, sub-period) is carried into the total's frame by a factor *the documents state*, with exact `BoxQ::mul` and a named premise. Lands in `balance.rs` `record_plan` / `linked_rollup`. Ablation: FX-type vaults with the transport leg on and off. |
| **Control-volume conservation** | — | Real and half-built: `close = open + in − out` (`conservation.rs:2180`, `balance.rs:1602`). The limit is `flow_leg` (`quantity.rs:545-553`): 15 fixed words decide what an inflow or outflow is. `curtailment`, `credit note`, `returns`, `discontinued` cannot bind. Generalise by printed sign plus verified induced laws. |
| **3D multi-view parallax** | Metaphor. | The content is "several observers of one quantity at one measurement point must agree". It exists for extractor lineages (`grade_and_fuse`, `conservation.rs:372`). New: treat *provenance* (`revenue meter` vs `ISO settlement`) as an observer coordinate that is checked for agreement, instead of a slot key that prevents comparison. |
| **JEPA: learned encoder + predictor + SIGReg** | SIGReg tests Gaussianity of 1-D random projections of an embedding batch (LeJEPA). LeWorldModel trains an encoder and a next-embedding predictor end-to-end from pixel sequences. A vault has ~10³ heterogeneous measurements and no sequences to predict along. Cost: a tensor dependency (14 frozen crates), embeddings in a replay path (the harness forbids them in Spearhead replays), and no route to Cost-0. | **Leave-one-out exact surprise.** For each reading inside a closed law, drop it, compute the implied interval from the rest (`RelationGraph::implied`, `conservation.rs:1226`; `Worlds::prediction`), and score the gap in units of printed precision. Energy today is {0, ∞}; a graded value is a *ranking* signal for `vantage` and `deal`, never a conflict. Ablation: rank by surprise vs rank by seeded hash. |
| **JEPA: anti-collapse** | Importing SIGReg maths. | The symbolic analogue of collapse is over-merging entities. It is already controlled by vetoes (`quotient.rs:794-836`) and knockoffs. No new mechanism. |
| **World-as-Code: a model writes a simulator** | WorldCoder fits a Python transition model to *environment interactions* and adds an optimism-about-reward constraint. A static vault has neither interactions nor reward, so nothing can falsify the program. It also means executing generated code. | **Laws as code, vault as test suite.** A proposer (value-masked, like `align`) nominates an equation over named slots. The kernel accepts it only if it closes exactly on ≥ 3 independent instances with 0 violations (the threshold `residue` already uses, `MIN_RULE_DOCS`, `conservation.rs:572`) and beats leg-permuted knockoff laws. Always Cost ≥ 1. This is the domain-free replacement for the `flow_leg` word list. |
| **World-as-Code: counterfactuals** | "Simulating the business". | **Merge-as-program-edit.** `align::project` + `conditional` (`align.rs:2076`, `:2168`) already re-run the balance engine under a hypothetical merge, but only to *print forks*. Use the same run to *verify* the claim (2.5). |

Rule carried into section 4: a pillar that cannot be ablated to a measurable loss on its own target type is deleted.

---

## 2. Code-level root causes

### 2.1 Latency: 56-doc 3-lineage `conserve` at ~560 ms

Call path: `conservation.rs:2933 conserve` → `census` → `ledger_witnesses` → `grade_and_fuse` → `residue` → `decoy_calibrate` → `Analysis::new` (`:2873`: `Index::with_texts`, `reports`, `facet::candidates`, `contrast::scan`, `balance::analyze`, `horizon::group_values`) → `near::from_analysis`.

One observation frames the rest. Haystack-100 stores 975 measurements and takes 124 ms; the 56-doc vault stores about 2,970 over three lineages and takes 562 ms. That is 3.05× the rows for 4.5× the time. The excess sits in paths that run only when a slot has several readings — `horizon.rs:1166` skips single-reading slots — and three lineages reading one printed number give most slots three readings. `[?]` (I assume Haystack is single-lineage.)

| # | `file:line:fn` | Cost | Check-preserving fix |
|---|---|---|---|
| S1 | `near.rs:345-377 splits` | **O(E²) per `(period, dim)` group, uncapped.** Every pair of entities sharing a period and a dimension becomes an `EntitySplit` with two cloned names and two ids, inserted into a `BTreeSet` of large enums, then serialised with the report (`near.rs:140-144`). The `near` pass arrived in v4.0, when 319 ms became 518 ms. | Emit only pairs that pass `identity_candidate` (`align.rs:967`); build `align` negatives separately (2.5). **This one changes output** (`near.items`, `blocker_counts.entity_split`); declare it. |
| S2 | `conservation.rs:284 grade` | Three `fold` allocations plus a possible whole-document `match_indices` (`:294`) per call. Called up to about ten times per measurement: `:2638`, `:2685-2686`, `:2746-2758`, `:2770`, then once more per witness at `:391`. `:2625` also re-folds every candidate anchor's raw text. | Memoise `(anchor, folded cue) → grade`; fold each clause once per anchor (the pattern already at `:499-507`); carry the grade from `ledger_witnesses` into `grade_and_fuse`. |
| S3 | `horizon.rs:1162 group_values` → `gates.rs:243 cluster_origins` → `:156 merge_similar`; `quotient.rs:616-684`; `quotient.rs:999-1097` (`home` → `phrase` → `decompose` → `extract_measures_spanned`, `:913`); `balance.rs:900-903` (`record_keys(&ev.quote)` per reading, uncached) | Every per-quote text operation runs once per lineage on byte-identical quotes. `cluster_origins` shingles each quote into 5-word slices for most slots. | Intern quotes vault-wide and memoise the pure functions of a quote (`name_key`, `record_keys`, clause split, measures, date tokens). Then collapse readings that share canonical source, overlapping span, raw literal, effective unit and bounds into one `Reading` that keeps every lineage and statement id. The literal half of that key already exists at `quantity.rs:336-342`. |
| S4 | `conservation.rs:1667-1693 gauge_report` + `:1699 exact_cycle` | Bellman–Ford restarts from scratch once per cycle found, rebuilding all arcs with a gcd-normalising division per edge (`:1708`), over a star graph where most vertices are leaves of vertex 0. v4.0 reports 169 ratio edges on this vault. | Prune to the 2-core first: a simple cycle is either two value edges on one vertex or contains a non-value edge. Existence and count of conflicts are preserved. *Which* of two overlapping cycles is reported may change, so add a canonical choice. |
| S5 | `conservation.rs:1251 amount_key`, `:1406 bind`, `:1536 closing_flows` (re-parses a period key per candidate, `:1557-1561`); `balance.rs:1262-1266`, `:1464-1470`; `quantity.rs:647-659`, run from `conservation.rs:2181` and twice from `balance.rs:1611` | `Slot` (six strings, a set, a `Dim` with a map) is cloned and deep-compared as a map key throughout. | Intern `Slot → u32` once in `Index`. |
| S6 | `balance.rs:512-519 Links::members` | Linear scan of the anchor map per call, inside per-part, per-node loops (`:1258-1296`). | Build the inverse map once in `Links::new`. |

Path to < 200 ms. This needs 2.8×, and v3.1 did a smaller job in 319 ms, so it is a target, not a promise.
1. **Measure first.** A dozen named spans to stderr behind an env flag. Also record the size of `conserve --json`; if it is megabytes, serialisation is a top item and S1 is the reason.
2. Apply S3, S1, S2, S4, S5, S6 in the order the spans dictate.
3. Proof that no check was weakened: **byte-identical `conserve --json`** against v4.1 goldens on 56-doc, Haystack-100 and the three OOS vaults, except the declared `near` change; `7/7` Cost-0 conflicts; `0/148`.
4. Only if still above target: an analysis cache keyed by the full-prefix SHA-256, written on the write path beside `state.bin`. Never by a read-only handle.

### 2.2 `gates.rs` / `vantage.rs`

| Bug | Where | Mechanism | Fix |
|---|---|---|---|
| B1 self-duplicate | `gates.rs:483-485` | The only self-exclusion is `*other != id`. Two lineages extract one sentence as two statements with two `Condition` hyperlinks (`:360-380`); each "addresses" the other. | Drop any `other` whose supporting evidence overlaps the condition's span in the same canonical source, or whose `quote_key` joins it under `merge_similar` (`:156`, already written). Collapse conditions sharing `(source, span)` into one gate. |
| B2 non-actionable line at high priority | `gates.rs:421-436`, `:468-469`; `vantage.rs:635-644` | "Addressed" means any statement that mentions the entity, is a link endpoint, has a reading on it, or cites the condition. The module's own second line says a mention never decides polarity. Yet each `by` entry prints one line at priority 2, above repairs (3), with two 180-character excerpts. `estimated_tokens` is ASCII bytes / 4 (`view.rs:1222`): about 100 tokens a line, six lines fill 600. | Keep `Addressed` in JSON; do not print it on the page. |
| B3 census counts fragments | `gates.rs:338-355`; `text.rs:83-110`, `:65-81` | Every `\n` and `.!?` ends a "sentence" and any non-empty fragment is kept: `","`, `======`, table rules, `Source-URL: …`. Samples are the first five in source-then-document order (`:347-353`) and the page prints `.first()` (`vantage.rs:679-683`): always header boilerplate of the first source. | One eligibility predicate for numerator *and* denominator, script-neutral: a minimum count of alphabetic characters (a word count would drop CJK sentences), not `grounding::drawn` (`grounding.rs:48`, exists), not `key: URI`, not a table label row (column syntax next to a rule row). Sample the uncovered sentence that holds a census anchor — a number nobody recorded is actionable. |
| B4 junk page is not silent | `vantage.rs:323-324` | `silent` only when there are no sections. A page whose sole content is one priority-5 radar line is delivered as advice (the 46- and 37-token pages). | Silent unless some item has priority ≤ 2. |

**Why a fixed `vantage --complement` still cannot beat the checklist at 8 docs.** After B1–B4, a clean small vault produces an empty page, correctly. An empty arm ties at best. The deeper reason: every line `vantage` prints is in the corpus, and the drafter already has the whole corpus in context. `V` can only redirect attention, and on a `0/148`-clean vault there is almost nothing to redirect to. The checklist names the judge's rubric dimensions and triggers a whole-corpus re-read, so its value does not depend on the vault.

**The exact upgrade: audit the draft instead of filtering by it.** Today the draft is only a suppressor: `Draft::mentions/cites/value` (`vantage.rs:172-224`) set `covered`, and `Page::add` drops the line (`:250-254`). Treat it as a ninth document:

1. `conservation::census("draft", draft)` — the same deterministic scanner.
2. For each draft number, find ledger readings with an equal exact box.
   - One slot matches: compare the draft sentence's entity, period (`period::date_tokens`) and reality tokens with the slot. A mismatch is *attribution drift* ("draft says FY2025; the only source of 4.2% is CY2024 [st]").
   - None matches: try one-step derivations (sum, difference, ratio, growth) over slots named in that sentence. Derivable only from slots that differ in basis, period or dimension → *mixed-basis computation*. Not derivable → *unsourced number*.
3. For every slot the draft uses, print the ledger facts attached to it that the draft omits: an open gate on that statement, a competing reading, a provenance shift between the two periods it compares.

In memory only, no ledger write, no model call. This is corpus- and draft-specific content a five-bullet list cannot contain. It is falsifiable: if drafts carry no such errors, the audit is silent and loses. Test `P + V_audit` against `P`, never `V` against `P`.

### 2.3 `deal.rs`: why `A3` did not separate from `A2` or `D0`

| Cause | Where | Effect |
|---|---|---|
| D1 **pairs are split across hands** | `deal.rs:493-494` (seeded-hash order), `:465-471` (the two `examples` of one motif bridge pushed as separate items), `:590-610` (one card per hand per slot, cursors `h % 3`) | Tension is a relation between statements; the unit dealt is one statement. `friction[0]` goes to hand 1 and `friction[1]` to hand 4. Both sides of a conflict, or of a cross-domain bridge, land in different hands. No hand sees the tension. |
| D2 friction means contradiction | `deal.rs:422-452` | The stratum draws from conflicts, findings, residuals, open gates and broken expectations. A vault that passes `G3` has almost none: pools of 0 / 1 / 1 / 2. The engine's precision starves its own stratum. |
| D3 the remote stratum is mostly uniform random | `deal.rs:552-568`, `:355-389`, `:575-577` | One longest quote per source (8 cards), ordered by farthest-point lexical distance; then every remaining statement in seeded-hash order. Of 24 cards, at least 12 are a uniform random draw — the `A2` arm by construction. |
| D4 motif stratum unfiltered when small | `motif.rs:489` | Below 32 graph vertices the FDR filter is skipped; `deal.rs:456-462` only re-orders. |
| D5 information bound | `deal.rs:323-327`, `:627-630` | Cards are verbatim quotes, a subset of what `D0` reads. In an ideation task a small context can still help, but any six sentences give that benefit: `A2` had the highest diversity of all arms (0.9174, `A3` 0.9109, `D0` 0.8866; report line 93). Restriction helps. Selection has not been shown to. |

The mathematics. The `A3 − A2` effect is (share of cards whose distribution differs) × (effect per card). That share was at most (2 + 8)/24, and the 8 longest-per-source cards have no demonstrated effect, so about 2/24. With 24 decisive judgments an exact two-sided test needs 18 wins; 80% power needs a true win rate near 0.80. Detecting 0.65 needs about 85 independent decisive pairs, and the 30 judgments came from 15 ideas. The experiment could not have shown the effect if it existed.

Operators to build, each with its control:

| Operator | Content | Control arm |
|---|---|---|
| **Tension pairs** | Deal both members to the same hand. Sources that exist on clean vaults: basis forks (`facet::candidates`), cross-document `MetricSplit` (`near.rs:353-363`), provenance shifts, a ratio with its unstated leg (`ratio_holes`), an open gate with the statement it conditions, residual signals (`balance.rs:665`, `:1521`). | `A2′` = random *pairs* from different sources. Without it you cannot tell selection from pairing. |
| **Derived cards** | Computed, labelled as derived, not verbatim: the implied value of a hole (`NecessaryHole.arithmetic`), a threshold flip (`balance.rs:2161`), "stated parts leave N unexplained", the top leave-one-out surprises. This is the only content `D0` does not already hold in usable form. It deliberately breaks the header rule "ONLY uniform plain-prose raw quotes" (`deal.rs:4-6`). | `A3′` (pairs, no derived cards). |
| **Structural-hole pairs** | Motif bridges tagged `Signal`, both examples in one hand, only with FDR ≤ 0.20 and ≥ 32 vertices; otherwise the stratum is empty. | Motif-only ablation. |
| **No silent backfill** | If the tension pool is short, deal fewer hands and say so. Record the dose (non-random cards per hand) in the key. | Dose–response inside `A3′`: win rate must rise with dose. |

"Topological void framing" reduces to the second row. There is no H₂ operator worth dealing.

### 2.4 `balance.rs` and LedgerScale-150

| Vault symptom | Root cause in code |
|---|---|
| `audited` vs `audited weighbridge` | `balance.rs:870-874`: `shared = Slot { entity, metric, ..k.clone() }` keeps `basis` verbatim. Vouchers and the total fall into different groups; then `:911` (fewer than 3 documents) or `:970` (`!has_summary`) ends it. No refinement relation exists: `facet::reality` (`facet.rs:25`) only locks forecast-type words. Bridges tolerate two bases at Cost-1 (`:1715-1750`); `record_plans` and `linked_rollup` (`:1262-1265`, `:1466-1469`) tolerate none. |
| `Valkyrie Bulk Terminals (SEAA)` vs the bare name | The rule for exactly this case exists — `NameForm.group_is_acronym` and `extends` (`align.rs:1527-1528`, `:1565-1569`) — but `entity_anchors` reaches it only for names containing a letter-digit code (`align.rs:1590-1592`; `high_entropy_tokens`, `:1405`). `HELIX-2 (SEAD)` has a digit and works. `Valkyrie … (SEAA)` does not. `quotient::own_name` (`quotient.rs:552-557`) strips a bracket only when it is the acronym of the words before it. |
| `EUR` + `USD` | Different currency → different `dim` → different slots. There is no conversion leg. `grounding::currency` knows six codes (`grounding.rs:184`). |
| credit notes, curtailment | `record_plan` rejects a negative total (`:1022-1024`) and asserts "separate non-negative parts" (`:1087-1090`); `linked_rollup` rejects any negative reading (`:1329-1340`). `flow_leg` (`quantity.rs:545-553`) does not know these words. The `Deductions` law needs the extractor to have filled `net_of` (`:1556-1598`). |
| `gross generation` / `revenue meter` / `ISO settlement` / `''` | All four sit in the one free-text `basis` key. Two are measurement *stages* (they differ by the curtailed energy), two are *instruments* at one stage (they must agree), one is unstated. A single string cannot say which is which. |
| trial `1/10` | `unify_counts` (`balance.rs:404-423`) joins a bare count with one noun and refuses two nouns. Legs with other count nouns are other dimensions. `[?]` — inferred from the one checked leg's `unit: discontinued`. |

Unlock design. Every new licence is Cost ≥ 1 and never enters the hard set.

1. **Factor `basis` into stage × provenance × reality, decided by the vault and not by a word list.** For two bases A and B of one `(entity, metric, period, dim)`: if some document prints one number under both, the difference is provenance *for that slot family* and the readings are compared. If some document prints disjoint numbers under A and B, the difference is a stage and they never merge. Otherwise it is unknown.
2. **Refinement rollup.** Records at basis A, total at basis B, where `tokens(B) ⊂ tokens(A)` or B is blank: allowed under the premise "basis A is read as a refinement of B", only when reality tokens are equal.
3. **Transport legs.** A EUR leg is multiplied by a rate measurement with dimension `USD·EUR⁻¹` and a compatible period. Two candidate rates → ambiguous → no choice, as `Bound::Ambiguous` does today (`conservation.rs:1138`).
4. **Signed legs as printed.** Reuse the parenthesis rule at `balance.rs:1576-1583`. A signed plan can be `Balanced` or closed-`ViolationExact`; `ViolationOverflow` needs non-negativity and is disabled.
5. **Acronym-suffix extension without a code**, only when the bare form and exactly one suffixed form exist vault-wide, there is no `recorded_apart` objection, and the form is not `designated()`. Priced by the existing premise (`balance.rs:522-529`).
6. **Induced stage laws** (`gross − curtailment = metered`) under the laws-as-code rule of section 1. With one instance it stays `NOT CHECKED`.

Two asymmetries keep this safe.
- **A premise may confirm; it may not accuse alone.** `Plan::report` already suppresses a violation that needs more than one assumption (`balance.rs:718-721`). A plan under a new licence that does not close is reported as an unexplained residual.
- **Structure grants, values only decide.** `balance.rs:835-836` forbids values from granting a licence. Keep it: the candidate set of legs must be fixed by structure (one table block, one record-key family, declared part-of children). Never search subsets for a sum that fits.

The status stays honest: `out.status = Checked` when `checked > 0` (`balance.rs:2765`), and each account lists its `premises`.

### 2.5 `align.rs`: `applied = 0`

Four separate mechanisms:

| # | Where | Mechanism |
|---|---|---|
| A1 | `align.rs:21-22`, `:614-620`, `:927`, `:952-954` | The quota is 20–32 hard decoys, all or nothing. An 8-doc vault rarely holds 20 proven-distinct, comparable entity pairs. With more than 32 real candidates the quota is below `M`, so `:2353` (`decoys >= candidates`) can never hold. |
| A2 | `align.rs:1004-1006` vs `:731-793`; audit at `:694-697`, `:952` | Real candidates are selected *for* name overlap. Decoys are selected *for* proven distinctness. The audit then demands that decoys be at least as lexically similar as candidates. That is selection on the audited variable; it fails by construction. |
| A3 | `near.rs:366-377` → `align.rs:1281-1313` | The uncapped `EntitySplit` cross-product becomes the task list. Pairs that fail `identity_candidate` become negative controls in which *both* choices are decoys (`:1096-1099`). The proposer is shown a closed two-way choice where the right answer is to abstain, and picked one 49 times. |
| A4 | `align.rs:2364-2373` | The fallback is an exact binomial bound on those same answers: cust1 `same_entity` is 10 decoys in 18, an upper bound near 0.8 against α = 0.2. Blocked, correctly. |

So fixing A1 and A2 alone changes nothing; this proposer is not usable in this role. "0 true merges" is also unknown: nothing in the run says which of the 34 were true.

Safe route to `applied > 0`:

1. **Tasks only for identity candidates.** Hard decoys come from the same generator: pairs that pass `identity_candidate` *and* are proven distinct in the vault (part-of siblings such as two regional arms of one parent; same-document disjoint values). Difficulty is matched by construction, so the audit at `:952` becomes satisfiable.
2. **Qualify the proposer** the way judges are qualified: an abstention exam on hard negatives with an upper bound ≤ 0.20. The model used would fail it.
3. **Verify each claim by execution; the proposer only nominates.** For claim `c`, run `project(base, [c])` and `analyze_subset` (both exist). Admit iff the merge is load-bearing in at least one newly bound law that closes exactly, with legs from both sides, and creates no equality fork or violation. Calibrate without a model: apply the same projection to `K` matched wrong partners and require `(1 + closures among knockoffs) / (1 + K) ≤ α`. A merge that enables no checkable law stays unapplied: it has no evidence and no use.
4. Unchanged: admitted merges are premises of conditional findings; the hard-set identity check (`align.rs:2418-2424`) stays an error; calibration is per vault (`:572-573`).
5. **A closure used to admit a merge is spent.** The law that verified the merge is reported as conditional on it and does not count again as an independent CHECKED rollup. Coverage reports list "closed under a self-selected premise" in its own column. Otherwise one coincidence is counted as two confirmations.

Step 3 uses values as a test statistic against a matched null, on candidates nominated without values. It does not let values *search* for a licence, which stays forbidden (2.4).

This is also what closes the entity half of `inv_sealed_01`: under the merge the voucher sum equals the summary total exactly, and under no knockoff does it. That closure belongs in the separate column of step 5.

### 2.6 Parser recovery (brief)

`handle_measure` rejects on `component()` failure with no second opinion (`extract.rs:1672-1686`). A deterministic one exists: the census scanner. If `units::extract_measures_spanned(quote)` finds exactly one anchor that bounded-matches the model's literal, adopt the scanner's parse. Two independent deterministic parsers agreeing on verbatim text cannot add `G3` noise, and shorthand both refuse stays refused. `[?]` — I did not bucket the 336 rejections.

The target itself needs repair: the 842-row denominator includes 259 rows rejected on purpose (report line 37). Label a sample of the 336 as should-parse / should-reject and set the target on that.

---

## 3. What must not be dropped

| Fence | Where it lives | How a v5.0 rewrite breaks it |
|---|---|---|
| **I1 Cost-0 purity** | `align.rs:2418-2424` (error if the hard set changes); multi-assumption suppression at `balance.rs:718-721`, `:2608-2611`, `conservation.rs:1677` | Any transport, refinement, induced law or verified merge emitted without a premise. |
| **`G3 = 0/148`** | Lanes for undated quantities `conservation.rs:1303-1330`; under-keyed quarantine `quantity.rs:186-268`; verbatim-with-boundaries `extract.rs:1638-1655` | Basis factoring or count-noun unification applied inside one document. Add `G3x`: zero new findings *of any cost* on the 148. |
| **Structure grants, values only withdraw** | `balance.rs:835-836` | Closure-searched rollups; a surprise score promoted to a finding. |
| **Vocabulary may veto, never license** | Veto lists: `align.rs:1459`, `facet.rs:25`, `balance.rs:242`. Licensing lists to retire: `quantity.rs:545-553`, `grounding.rs:184` | Adding domain words to make a benchmark vault pass. |
| **Never choose among ambiguous bindings** | `conservation.rs:1425-1430`, `:1138`; `quantity.rs:721-722`; `balance.rs:1148-1149` | A "best match" FX rate or leg. |
| **Exact rational proofs with replayable certificates** | `rat.rs`; `certify` checkers at `balance.rs:2499-2510`; `conservation.rs:1697-1698` | Laplacians, embeddings, any float in a decision. |
| **Read-only means zero writes** | `readonly_created_snapshot = false`; twins cannot become events (`twins.rs:7-27`, compile-fail doc-tests) | An analysis cache written by `conserve`; the draft audit persisting the draft. |
| **Per-vault calibration** | `align.rs:572-573` | Pooling decoys across vaults to reach the quota. |
| **No lineage voting** | `conservation.rs:370-371` | The S3 collapse, if it drops disagreeing lineages. Collapse only byte-identical observations and keep every id. |
| **Blind deal key separation** | `deal.rs:21`, `:92-93` | Derived cards whose wording reveals the stratum. |
| **Qualify judges and proposers before use; report losses beside wins; no re-run after unblinding** | report lines 65, 72-80 | Re-running Suites 2/3 until they pass. |
| 14 frozen crates, `#![forbid(unsafe_code)]`, 8 MCP tools, 561 tests unmodified | `Cargo.toml:16-29`; `onto-core/src/lib.rs:1` | Any ML or linear-algebra dependency. |

Drop without regret: `Addressed` lines on the page; the `EntitySplit` cross-product; the motif stratum below 32 vertices; silent random backfill in `deal`.

---

## 4. Benchmark and ablation protocol

The brief does not enumerate the eight dimensions. These are mine. The blueprint numbers them differently: its V1 = my V6, its V2 + V3 = my V7, V4 = my V2, V5 = my V4, V6 = my V3, V7 = my V5, V8 = V8. My V1 (purity) is a cross-cutting condition there.

### 4.1 Rules for every suite

1. **Family separation.** In v4.1 the drafters were `flash` and `glm-5.4` and so were the judges; in Suite 3 the generator and the mitigator were the two judges. Rule, at family level: judges ∩ (drafters ∪ generators ∪ mitigators ∪ extractor lineages of that suite) = ∅. At least three judge families.
2. **Objective primary endpoints.** Planted items with a sealed key, scored by a deterministic checker that is not the engine under test. Judge preference is secondary.
3. **The unit of analysis is the pair, not the judgment.** A pair counts for an arm only if a judge prefers it in both orders; judges are then aggregated per pair. Exact sign test on decisive pairs with a pre-registered minimum decisive share; ties are not counted as losses. Cluster bootstrap by vault.
4. **Judge exam at real difficulty.** v4.1 judges had 0 flips on the exam and 35% on real pairs: the exam was too easy. Add near-tie items with known truth (two drafts identical except one planted error).
5. **A human anchor.** Thirty blind pairs labelled by the owner; a judge with κ < 0.6 against it is dropped.
6. **Pre-registration.** Arms, n from a power calculation, primary endpoint, analysis script hash, one run. Holm correction across the eight primaries.
7. **Fresh sealed data.** OOS-v3.1 and LedgerScale-150 have been inspected and are development sets. Seeds for new sealed sets come from a public randomness beacon value fixed after the generator is committed.
8. **Controls for "more words" and "any structure".** Token-matched null advice; content from a different vault; random pairs.

### 4.2 V1–V8

| | Dimension | Primary endpoint and threshold | Kill |
|---|---|---|---|
| V1 | Purity | `G3 0/148`; `G3x` 0 findings of any cost on the 148 and on V8 clean twins; `cost0_sha256` identical with each new licence on and off; 561 tests unmodified; vault directory hash unchanged by every read command | Any single violation fails the release. |
| V2 | Latency | 56-doc 3-lineage warm `conserve` p50 < 200 ms, p95 < 240 ms, 30 runs; Haystack-100 p50 ≤ 124 ms; `--json` byte-identical to v4.1 except the declared `near` change | Any undeclared output difference. |
| V3 | Parser | On a labelled sample of the 336: ≥ 80% of should-parse recovered, 0 should-reject accepted; value-mutation twins change the stored value 100%, placebo twins 0%; reported on three fresh corpora | Any `G3` event. |
| V4 | Rollups | LedgerScale-v2: 24 fresh vaults (6 per type) + 30 negative controls where the correct answer is *not balanced*, including coincidental sums under a wrong grouping. Closable-law coverage ≥ 80%; 0/30 false `Balanced` or violation (upper bound 9.5%) | Any Cost-0 output from a new licence. |
| V5 | Align | Planted-alias vaults: ≥ 50% of closable true merges applied; 0 false merges on ≥ 60 matched hard negatives (upper bound 4.9%); hard set identical. Real vaults: every applied merge hand-audited | One false merge. |
| V6 | Vantage | Arms `P`, `P+V_fixed`, `P+V_audit`, `V_audit`, null, shuffled-vault. ≥ 40 vaults × 2 drafters, at 8 docs and at ≥ 56 docs. Primary: planted-trap recall and residual numeric errors in the revised draft. Win: `P+V_audit > P`, and shuffled ≈ null | `P+V_audit ≤ P` → the audit is cut. |
| V7 | Deal | Arms `D0`, `A2`, `A2′` (random pairs), `A3` (v4.1), `A3′` (tension pairs), `A3″` (+ derived), one-stratum ablations. ≥ 96 ideas per arm. Win: `A3′ > A2′`; `A3″` non-inferior to `D0` (margin −5 pp) at 8 docs and superior at ≥ 56; dose–response positive | `A3′ ≈ A2′` → stratum selection is cut, pairing kept. |
| V8 | WorldCode-3D | below | below |

### 4.3 V8 — WorldCode-3D

**Construction.** A seeded generator holds a hidden world program: a typed graph of quantities with part-of trees, measurement chains of ≥ 3 stages (gross → net of X → metered → settled), several instruments per stage, multi-currency legs with rates stated in some documents and absent in others, month → quarter → year aggregation, and signed flows. It renders each world into 8–40 documents of prose and tables through two model families used nowhere else in the suite, plus fixed templates. Each world ships in three versions:

- **violated**: k planted breaks of types T1 transport, T2 stage, T3 signed flow, T4 aggregation, T5 alias, T6 provenance disagreement;
- **clean twin**: no break;
- **near-miss twin**: a visible difference that a legitimate stage, basis or rate explains, and that must *not* be flagged.

Half the vaults replace every stage, instrument and flow word with pseudo-words.

**Arms.** `B0` the v4.1.0 frozen binary; `B1` v5.0; `B1−x` one ablation each (transport, basis factoring, induced laws, surprise ranking, verified merges); `L0` a full-context model without tools, two families; **`L1` the same models with a code interpreter**; a permutation null.

**Endpoints**, all scored from the key:
- recall per type, with exact statement ids;
- false alarms on clean and near-miss twins;
- coverage = laws closed / laws closable;
- interval validity: the hidden true value lies inside every implied interval, 100%;
- counterfactual accuracy: "replace reading r by r′ — which threshold decisions flip?" against the world program;
- determinism over three runs, latency, zero writes.

**Where v5.0 fails.**

| | Condition | Consequence |
|---|---|---|
| K1 | One Cost-0 false conflict on a clean or near-miss twin | V8 failed. |
| K2 | `B1 − B0` recall on T1–T4 below +15 pp, or its CI includes 0 | The transport and control-volume pillar did not help. Remove it. |
| K3 | An ablation `B1−x` loses less than its pre-registered margin on its own type | That component is dead weight. Remove it. |
| K4 | Pseudo-word vaults more than 5 pp below real-word vaults | Hidden vocabulary dependence. The zero-hardcoding claim is withdrawn until fixed. |
| K5 | `L1` matches `B1` on recall and false alarms at ≤ 2× cost | Report it. The engine's claim reduces to determinism, certificates and cost. |
| K6 | Any implied interval excludes the true value | Soundness bug. Release blocked. |
| K7 | Someone builds H₂ or a learned-JEPA variant | It enters as `B1+y` and must beat `B1` by the same margin, or it is deleted. |

Power: for a 15 pp paired recall difference at 80% power, about 150–200 planted items per type, for example 40 worlds × 5 items.

---

## 5. Order of work

0. Run the three counts of section 6.2. They decide whether the topology, predictor and program layers are built at all.
1. Fix B1–B4 and D1. They invalidated Suites 2 and 3; nothing else can be measured until they are gone.
2. Instrument `conserve`; fix S1 and A3 together (one cause).
3. Basis factoring, refinement, transport, signed legs; closure-verified merges.
4. Draft audit; tension pairs and derived cards.
5. Generators for LedgerScale-v2 and V8; pre-register; run once.

Do not start H₂, a Laplacian, a learned encoder, or model-written simulators before step 0 says the data can support them.

---

## 6. Cross-examination of the untracked blueprint

`docs/research/18_v50_3d_jepa_codeworld_astra_blueprint.md` was not in the brief's reading list. I read it after sections 0–5 were written.

It is more careful than the brief. It already forbids clique filling, separates a loop from a contradiction, keeps the predictor out of proofs, puts measurement before optimisation, and states that `decoys_issued = 0` is not the whole block (its §7.2). I do not repeat the points where we agree. The disagreements follow.

### 6.1 Objections

| # | Blueprint | Objection | Do instead |
|---|---|---|---|
| 1 | §3 builds an F₂ chain complex to dimension 3 and turns an unfilled four-face shell into a question. | The cells are extractor output. A missing 3-cell is far more likely an unrecorded relation than an absent mechanism (section 1, H₂ row). The blueprint's own removal test — "a typed missing-leg query recovers the same gaps" — is met today by `ratio_holes` and `bridge_holes`. | Count first (6.2). |
| 2 | §4 builds a fixed-point ridge predictor: LDLᵀ on `i128`, four-fold masking, a characteristic-function diagnostic with hand-written sine series. | Its consumers give it the lowest weight: fifth of six tiers on the page and +1 in a deal score where a verified break is +8 (§6.3). Retention needs a 99.375% one-sided bound above zero on a V1 or V2 margin (§10.3). A +1 tie-break will not clear that at 160 vaults. It is built to be deleted. The diagnostic `D` tests Gaussianity of features that include a one-hot block, so it fires always; the blueprint says as much ("discrete roles need not be Gaussian"). | Leave-one-out exact surprise (section 1) needs no training. Build the ridge only if that shows lift. |
| 3 | §5 adds a WorldProgram IR, an exporter and a verifier. | One licensed law with a threshold is what `balance.rs` flips compute now (`:2057`, `:2161`). The IR earns its cost only where two or more licensed laws chain. | Count first (6.2). |
| 4 | §2.1 blocks "an amount that happens to close a sum" as entity evidence, and qualifies merges by a labelled panel (0 errors in 59–80 vaults per tier). | My 2.5 admits a merge by closure. The difference is in 2.5: closure is a test statistic with a matched null, on candidates nominated without values, priced at Cost-1, and spent once. The labelled panel is sound but needs hundreds of adjudicated vaults before the first merge. | Closure-verified as the first tier; the labelled panel only for merges that enable no closable law. |
| 5 | V5 requires "≥ 1 native cost-zero rollup" on each of the four old vaults; a conditional law cannot substitute. | §2.1 of the same document blocks token containment and a blank basis without an explicit definition. If the only closable law in `inv_sealed_01` crosses `audited` / `audited weighbridge`, it is a fork by the blueprint's own rule and the gate fails by construction. `[?]` — vault not opened. The four are development data in any case. | Gate on fresh pairs only. On the old four, report Cost-0 and Cost-1 closures separately. |
| 6 | V7 requires "correctly apply ≥ 4 of the original 34". | Nobody knows whether four of the 34 are true merges. A gate of unknown attainability measures the vault. | Hand-label the 34 first, then set the number. |
| 7 | §10.1 counts a zero-aggregate vault as a non-win and passes at 96 of 160. | The stated power of 0.92 assumes no zero vaults. With a true 65% win rate among decisive vaults, 10% zeros give power 0.38 and 20% give 0.03 (normal approximation). v4.1 flip rates were 20–37% per judgment. | Sign test on decisive vaults with a pre-registered minimum decisive share, or a test on the mean margin. |
| 8 | Release is the conjunction of all gates, with six preference contrasts each tested for superiority. | At the blueprint's own 0.92 per contrast, six independent contrasts pass together with probability 0.61; with row 7, far less. A system that works would most likely be reported as failing. Two of the six (`V` vs `P`, `A3` vs `D0`) are contrasts where parity is the ceiling (section 0, point 4). | Superiority for `P+V` vs `P` and pairs vs random pairs. Non-inferiority for `V` vs `P` and `A3` vs `D0`. |
| 9 | §10.3 "incremental utility": +10 pp of families with a correct intervention **and** a supported cavity, against a baseline of printed laws and gap counts. | The baseline cannot emit a cavity, so it scores zero on the conjunction by definition. The margin is guaranteed. | An endpoint both arms can reach: the planted missing joint constraint is named with its supporting statements. |
| 10 | V8 baselines are simpler engine variants and a raw full-corpus prompt. | There is no model-with-code-interpreter arm (my `L1`) and no pseudo-word arm (my `K4`). The first is the real competitor. The second is the only test of the vocabulary claim. | Add both. |
| 11 | 160 fresh vaults per preference suite with a human vote per comparison; a 160-vault align panel; 240 V8 families split equally over 8, 56, 100 and 500 documents. | V8 alone is 60 × (8 + 56 + 100 + 500) = 39,840 documents before variants, each to be extracted. For one maintainer the panel is the binding cost. A design cut down after it starts is no longer pre-registered. | Two stages. A futility-only look at 48 vaults does not raise the false-win rate. Keep V8 worlds at 8–40 documents and test scale separately on a few. |

### 6.2 Three counts before building waves 4–6

Each is a read-only count over the vaults already on disk. Each needs a short Rust counter, not a model.

| Layer | Count per vault | Build only if |
|---|---|---|
| Topology (§3) | Witnessed relations with ≥ 3 roles under one guard; with ≥ 4 roles; 4-vertex sets whose four triples are all present. | The last count is non-zero on real vaults. If it is zero everywhere, β₂ is identically 0 and the layer is dead code on real data. |
| Predictor (§4) | Eligible `(x, r, y)` examples per coarse relation after origin grouping, against the blueprint's own minimums (64 training, 4 origins, 8 held-out). | A majority of the eight-document vaults qualify for at least one relation. Otherwise the predictor abstains exactly where Suites 2 and 3 are run. |
| Program (§5) | Chains of ≥ 2 licensed printed laws that share a variable and carry a direction licence. | The median vault has at least one. Otherwise `world run` never does more than the existing flips. |

I have not run these counts. `[?]`

---

## Sources

- [LeWorldModel: Stable End-to-End Joint-Embedding Predictive Architecture from Pixels (arXiv 2603.19312)](https://arxiv.org/abs/2603.19312)
- [LeJEPA: Provable and Scalable Self-Supervised Learning Without the Heuristics (arXiv 2511.08544), via summary](https://arxiviq.substack.com/p/lejepa-provable-and-scalable-self)
- [WorldCoder, a Model-Based LLM Agent (arXiv 2402.12275)](https://arxiv.org/abs/2402.12275)
