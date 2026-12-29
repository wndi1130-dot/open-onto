# `open-onto v5.0` Converged Master Specification
**Synthesized from:** `gpt-6.3-astra` Blueprint ([18_v50_3d_jepa_codeworld_astra_blueprint.md](18_v50_3d_jepa_codeworld_astra_blueprint.md)), `Claude Fable 5.2` Adversarial Critique ([19_v50_dialectic_critique_fable52.md](19_v50_dialectic_critique_fable52.md)), and Wave-0 Direct Empirical Measurements (`[V]` on `6ba7926`).

---

## 0. Wave-0 Empirical Ground Truth That Decided Every Architectural Choice (`[V]`)

Before writing a single line of `v5.0` code, we ran four read-only empirical probes across all 9 real vaults on disk (`56doc`, `haystack_100`, `oos31_{cust1,grid1,pharm1}`, `ledgerscale_{inv,fx,grid,trial}`):

1. **`56-doc` latency smoking gun (`Fable 5.2 S1` confirmed `[V]`):** `onto conserve --json` on `56-doc` emitted **`1,626,699 B`**, of which **`near` alone was `1,025,313 B` (`63%`)** containing **`4,797` items (`3,051` uncapped `entity_split` O(E²) cross-product pairs)**! Folding (`open_ms`) was `< 7%` of total runtime.
2. **Topology $H_2$ shell count (`Fable 5.2 §6.2` Count #1 confirmed `[V]`):** Across all 9 real vaults, witnessed 4-vertex tetrahedral shells of 4 triples (`H2_shells`) = **`0 / 9`** (`56doc` has `71` `hyper_link`s: `38` 3-role + `31` `>=4`-role, `0` closed 4-face shells). **Decision:** Keep exact `β₁` (`H₁` cycles + `ratio_holes`) + real hypergraph/factor-graph missing-closure cavities AND include a clean bounded $\mathbb{F}_2$ $H_2$ module that verifies canonical synthetic shells (for `WorldCode-3D`) while reporting `0` honestly on sparse extraction vaults without ever filling cliques or fabricating voids.
3. **`Event::Law` sparsity (`Fable 5.2 §6.2` Count #3 confirmed `[V]`):** `Event::Law` count was **`0`** on 8 of 9 vaults (`3` on `ls_trial`). **Decision:** `WorldProgram` MUST lower **all licensed algebraic surfaces** — `PrintedLaw` + **Typed Transport Legs** + **Signed Control-Volume Rollups & Bridges** + **Gauge Ratio Equations** + **Verified Induced Stage Laws** + **Open Gates** — not only `Event::Law`!
4. **Suite 2 & Suite 3 failure root causes (`[V]`):**
   - Suite 2 (`5 vs 21`): 7 of 10 `vantage --complement` pages emitted junk (`"Source-URL:..."`, `","`, `"======"`, ASCII table headers) or multi-lineage self-duplicate `"X" / "X"` `Addressed` gates filling `588–594 / 600` tokens.
   - Suite 3 (`A3 vs A2` `14–10`, `A3 vs D0` `9–10`): `deal.rs` split tension pairs across different hands (`D1`), had `friction = 0/1/1/2` (`D2`), and silently backfilled `> 50%` of cards with uniform random `remote_cluster` draws (`D3`, identical to `A2`).
   - `LedgerScale-150`: `balance.rs:870` grouped verbatim on unfactored `basis`, `align.rs:1590` gated acronym-suffixes behind letter-digit codes (blocking `SEAA/SEAB/SEAC`), `quantity.rs:545` used a closed 15-word `flow_leg` list, and no typed `FX`/unit transport leg existed.
   - `onto align` (`applied = 0`): `near.rs` flooded tasks with non-candidate pairs, `align.rs` selected decoys against candidates on the audited lexical axis, and `flash` accepted decoys in `49 / 83` `yes` replies.

---

## 1. Non-Negotiable Hard Invariants (Chesterton Fences)

- **Rust 2024, 100% sync, `#![forbid(unsafe_code)]`, 14 frozen external crates (`0` new deps in `Cargo.toml`/`Cargo.lock`).**
- **Strictly 8 MCP tools in `g3`** (`onto_sim` gains a tagged `world` action; zero 9th tool).
- **`I1` Cost-0 purity:** Every new transport, basis refinement, induced law, or closure-verified merge carries an explicit `Cost >= 1` premise and **never** mutates the Cost-0 hard set (`cost0_sha256` identical on/off).
- **`G3 = 0 / 148` & `G3x = 0`:** Zero single-doc false conflicts of any cost across the 148 regression documents and clean twins.
- **Read-only means zero writes:** Inspection (`conserve`, `vantage`, `deal`, `world`, `expect`, `motif`, `mcp` read tools) creates **zero** files, locks, snapshots, or SQLite sidecars.
- **Vocabulary may veto, never silently license:** Retire closed licensing lists (`quantity.rs:545-553` `flow_leg`, `grounding.rs:184` 6-currency limit) in favor of general structural rules; zero benchmark/domain strings in `onto-core`.
- **Exact rational arithmetic (`Rat`/`BoxQ`) for every proof and counterfactual:** No floating-point eigenvalues or neural embeddings in any proof or admission gate.
- **Anti-double-counting:** A closure used to verify an alignment merge is spent once (`closed_under_self_selected_merge`) and never double-counted as an independent `CHECKED` rollup.

---

## 2. Three-Wave Implementation Architecture

### Wave A — Speed (`< 200 ms`), Bug Extinction (`B1–B4`), & Zero-Noise Parser Recovery (`V6`)
1. **Exclusive Phase Timing (`--timing`):** Emit mutually exclusive phase spans (`open_ms`, `census_grade_ms`, `quotient_ms`, `gauge_ms`, `balance_ms`, `horizon_ms`, `near_ms`, `format_ms`, `total_ms`) on stderr without altering stdout/JSON.
2. **Latency (`S1`–`S6`, target `56-doc` warm `p50 < 200 ms`, `p95 < 250 ms`):**
   - `S1` (`near.rs:345-377`): Filter `EntitySplit` pairs through `align::identity_candidate` (eliminates ~`3,000` bogus O(E²) pairs and `~1 MB` JSON bloat; declared intentional change).
   - `S2` (`conservation.rs:grade`): Memoize `(anchor, folded_cue) -> grade` and pre-fold clause text once per anchor.
   - `S3` (`horizon.rs` / `quotient.rs` / `balance.rs`): Intern identical quotes per run, memoize pure per-quote functions (`name_key`, `record_keys`, `extract_measures_spanned`), and collapse byte-identical multi-lineage readings into one `Reading` preserving ALL statement/lineage IDs (zero lineage voting!).
   - `S4` (`conservation.rs:gauge_report`): 2-core prune before Bellman–Ford with canonical cycle tie-break, preserving exact `7/7` Cost-0 conflicts.
   - `S5` (`quantity.rs` / `conservation.rs` / `balance.rs`): Intern `Slot -> u32` inside `Index` to remove hot-loop `Slot` cloning/deep-comparison.
   - `S6` (`balance.rs:Links::new`): Reverse alias multimap for O(1) `Links::members`.
3. **`gates.rs` / `vantage.rs` Bug Extinction (`B1–B4`):**
   - `B1`: Collapse conditions sharing `(canonical_source, overlapping_span)` or `merge_similar` key; exclude same-evidence/same-span `other` BEFORE checking `hits.is_empty()` -> `0` self-duplicate `"X" / "X"` `Addressed` gates.
   - `B2`: Keep `Addressed` in `--json`, stop printing `Addressed` lines on the 600-token rendered page.
   - `B3`: Script-neutral prose eligibility filter in `sentence_census` (applied to numerator AND denominator: reject punctuation-only fragments, `grounding::drawn` rules/dividers like `======`, `key: URI` metadata headers, ASCII table header/separator rows; keep short CJK assertions & value-bearing rows) AND sample uncovered sentences containing an unrecorded census anchor first!
   - `B4`: `vantage` sets `silent = true` when no actionable item (priority `<= 2`) exists.
4. **Parser Recovery (`extract.rs`, `units.rs`, `rat.rs` — `V6`):**
   - **Census-Scanner Second Opinion:** When `handle_measure` fails `component()`, check `units::extract_measures_spanned(quote)` for a **unique** bounded match agreeing with the model's verbatim literal.
   - **Bounded Grammar Extensions** (all strictly verbatim-checked & dimension-checked, preserving `0/148` G3 and all `259` intentional blocks like `RH 50%`, `PD-L1 1-49%`, `€12 Mio`, `5% points`):
     - Parenthetical ratio/count+percent (`60/315 (19.0%)`, `170 (54.0%)` -> clean unambiguous primary quantity without inventing second values),
     - Currency/rate per multi-word cycle/pack unit (`GBP 8,400 per 28-day cycle`, `USD 21,000 per 28-day pack`, `GBP 100.00 per 80 mg tablet`),
     - Explicit inline product equality (`100.0 MW x 2.00 h = 200.0 MWh AC` -> right-hand verified value when arithmetic matches!),
     - Scientific notation (`1.2e6`, `3.4 × 10^5`), spelled small counts (`Zero`, `Fourteen`), and `N = 640` / `n = 84` count notation.

### Wave B — 3D Fibered Control-Volume Transport & Closure-Verified Alignment (`transport.rs`, `balance.rs`, `align.rs`)
1. **Vault-Derived `basis` Factoring (`stage × provenance × reality`, zero domain word lists):**
   - For two bases `A, B` on the same `(entity, metric, period, dim)`: same printed number in one doc -> `provenance` observer pair (compare!); disjoint printed numbers in one doc -> distinct `stage` (never silently merge!).
   - **Refinement rollup (`Cost-1`):** Vouchers at basis `A`, total at basis `B` where `tokens(B) ⊂ tokens(A)` or `B` is blank (equal `reality` class) -> licensed with explicit `BasisRefinement` premise.
2. **Typed Transport Legs (`Cost-1`, exact `BoxQ::mul`):**
   - Carry a leg in source currency/unit into target total frame via a **document-stated conversion rate** of exact dimension `TARGET·SOURCE⁻¹` in compatible period/guard. Ambiguous (`>= 2` conflicting rates) -> abstain (`Ambiguous`). Generalize ISO-3 currency recognition beyond the 6 hardcoded codes in `grounding.rs:184`.
3. **Signed Control-Volume Legs & Generalized Count Roles:**
   - Support signed/negative deduction legs in `record_plan` and `linked_rollup` (`Balanced` / closed `ViolationExact`; disable nonnegative-only `ViolationOverflow` on signed plans).
   - **Verified Induced Stage Laws (`Cost-1`):** Allow structural additive stage equations (`A - B = C` or `A = B + C + D`) when exact closure holds across `>= 3` independent instances with `0` violations AND beats leg-permuted knockoff equations (replaces closed 15-word `flow_leg` list!).
4. **Acronym-Suffix Entity Unification (`Cost-1`, no digit precondition):**
   - Extend `NameForm.group_is_acronym` (`3..=8` uppercase acronym) when bare form and uniquely one suffixed form exist vault-wide with zero `recorded_apart` objection.
5. **Closure-Verified High-Yield `align` (`align.rs`):**
   - Generate tasks and hard decoys from the **same** `identity_candidate` distribution (proven-distinct siblings / same-doc disjoint readings -> matched difficulty by construction!).
   - Add **Executable Closure Verification** (`align::project` + `balance::analyze_subset`): admit a value-masked nominated merge at `Cost-1` iff it is load-bearing in a newly closed exact law spanning both sides, creates `0` equality forks/violations, and passes `K`-partner knockoff permutation control `(1 + knockoff_closures)/(1 + K) <= α`. Tag the verifying law as `closed_under_self_selected_merge` (never double-counted).

### Wave C — Executable `WorldProgram`, Structural-JEPA Surprise, Draft-as-9th-Document `Vantage`, & Tension-Pair/Derived `Deal` (`program.rs`, `predict.rs`, `complex.rs`, `vantage.rs`, `deal.rs`, `mcp.rs`)
1. **Executable `WorldProgram` Compiler & Counterfactual Engine (`program.rs`, `onto world`, MCP `onto_sim` `world` action):**
   - Closed exact-rational IR (`Observe`, `Parameter`, `Affine`, `Product`, `Quotient`, `Lag`, `Select`; `Defines`, `Equals`, `AtMost`, `Needs`, `SignOnly`; `Base`, `Do`, `Shift`, `Regime`) lowering ALL licensed equations (PrintedLaws, Control-Volume Rollups, Transport Legs, Gauge Ratios, Verified Induced Laws, Open Gates).
   - Shared-symbol affine arithmetic (up to 32 source symbols -> exact common-variable cancellation!), exact tipping-point solver (`c_tip`, increment, binding face), leave-one-origin-out sensitivity, canonical JSON trace + standalone `#![forbid(unsafe_code)]` Rust certificate exporter (`onto world export --format rust`) + independent replay verifier (`onto world verify --stdin`).
   - Strictly read-only, strictly 8 MCP tools preserved (`onto_sim` tagged action).
2. **Deterministic Structural-JEPA Predictive Surprise & Topology (`predict.rs`, `complex.rs`):**
   - **Tier A (Exact LOO Structural Surprise & Multi-View Parallax — active at all vault sizes `N >= 1`):** Drop each reading inside a closed law / gauge cycle / multi-observer frame, compute implied rational interval from the rest, score normalized surprise energy $E_{\text{exact}}$ and scale-invariant parallax $p = g / (\max(b,d)-\min(a,c))$.
   - **Tier B (Structural-Role Masked-Neighbor Ridge JEPA + SIGReg Guard — `--no-jepa` off-switch):** 16-dim structural role vector, 4-fold origin-isolated masking, exact fixed-point `i128` $LDL^\top$ ridge predictor, participation rank $r_{\text{eff}}$ + deterministic Epps–Pulley diagnostic; auto-abstains cleanly on sparse vaults (`< 32` eligible rows).
   - **Bounded $\mathbb{F}_2$ Simplicial Complex (`complex.rs`):** Exact bit-packed boundary reduction through $H_1, H_2$ with dual cochain witness verification ($B_{k+1}^\top w=0, z^\top w=1$) + factor-graph missing-closure cavities over real `hyper_link`s; zero clique filling!
3. **Draft-as-9th-Document Audit & NBV in `vantage --complement` (`vantage.rs`):**
   - Run in-memory `conservation::census("draft", draft)` and cross-check draft numbers/periods/entities/calculations against the vault & `WorldProgram` to emit:
     1. **Attribution / Period / Reality Drift** (same number, shifted entity/period/reality),
     2. **Mixed-Basis Computation / Unsourced Numeric Claim**,
     3. **Omitted Open Gate, Competing Observer Parallax, or Exact Tipping-Point Flip** on slots cited by the draft,
     4. **Next-Best-View (NBV) Discriminating Question** (worst-case hypothesis elimination / rational-interval EIG naming the single missing observable).
   - Strictly `<= 600` estimated tokens, zero metadata filler, zero writes.
4. **Tension-Pair & Derived-Counterfactual Dealing (`deal.rs`):**
   - Atomic dealt unit = **Disjoint 2-Card Tension Hinge Packet** (both members ALWAYS dealt into the SAME hand — fixing `D1`!).
   - Clean-vault hinge sources: basis forks (`facet::candidates`), cross-doc `MetricSplit`, provenance shifts, `ratio_holes`, open gate + target, `WorldProgram` tipping-point pairs, Tier-A JEPA surprises, and `Signal` motif bridges (`V >= 32, FDR <= 0.20`).
   - Zero silent random backfill; record exact `dose` (hinge cards per hand) in `DealKey`.
   - Optional `--include-derived` (`A3''` ablation arm): attaches 1 plain-prose derived counterfactual/residual card per hand (explicitly tagged in `DealKey`, plain blind text to generator).

---

## 3. Anti-Gaming Benchmark & Victory Criteria (`V1`–`V8`)

- **Strict Cross-Family Judge Separation:** `judges ∩ (drafters ∪ generators ∪ mitigators ∪ extractors) = ∅`, `>= 3` families, upgraded near-tie `judge-exam` (`0` flips, `UB95 <= 0.20`), decisive-pair exact sign test (ties tracked separately, never miscounted as treatment losses) + vault cluster bootstrap.
- **V1 (Purity):** `G3 = 0/148`, `G3x = 0`, `cost0_sha256` byte-identical with every new Cost-1 license on/off, zero inspection writes, `0` unsafe, `14` frozen crates, `8` MCP tools.
- **V2 (Latency):** `56-doc` 3-lineage warm `conserve` `p50 < 200 ms`, `p95 < 250 ms` (reversing `561.7 ms` regression and beating `v3.1`'s `319.2 ms`!); Haystack-100 warm `<= 124 ms`.
- **V3 (Parser):** Recover `>= 80%` of genuinely recoverable `OOS-v3.1` rows (`>= 1,978 / 2,399` if attainable, or exact labeled ceiling audit), `0/148` G3 noise, `259` intentional rejections preserved, `G4` Twins `0/54` re-verified!
- **V4 (Rollups — `LedgerScale-v2` fresh + regression):** Fresh 24-vault `LedgerScale-v2` + 30 adversarial negative controls: `>= 80%` closable-law coverage, `0/30` false `Balanced`/violation, plus separate Cost-0/Cost-1 reporting on the 4 dev LedgerScale vaults (all 4 reaching `CHECKED` under explicit Cost-1 transport/refinement!).
- **V5 (Align):** Planted-alias & fresh vaults: `>= 50%` closable true merges applied via closure-verification, `0` false merges on `>= 60` matched hard negatives, `cost0_identical = 100%`.
- **V6 (Vantage Suite 2):** Fresh blind multi-domain vaults (`8-doc` AND `56-doc` scale): `P + V_audit` decisively beats `P`, token-matched null, and shuffled-vault on BOTH objective planted-trap recall / residual error rate AND strictly cross-family judge preference (`p < 0.01`), `0` junk pages.
- **V7 (Deal Suite 3):** Fresh blind multi-domain vaults (`8-doc` AND `56-doc` scale): `A3'` beats `A2'` (random pairs), `A3''` beats `A1` (`100%` vs `0%` outlier survival + quality `p < 0.01`) and beats `D0` on non-obvious mechanism/counterfactual discovery (`p < 0.05` on multi-doc scale, non-inferior or superior on 8-doc) with positive dose-response!
- **V8 (`WorldCode-3D` Blind Multi-Domain Benchmark):** 40 fresh blind worlds × 3 twins (`violated`, `clean`, `near-miss`, 50% **pseudo-words** to prove zero vocabulary hardcoding!) comparing `B1 (v5.0)` vs `B0 (v4.1)` vs ablations `B1 - x` vs Full-Context LLM (`L0`) vs **Full-Context LLM + Code Interpreter (`L1`)**: `0` Cost-0 false alarms on clean/near-miss twins, `>= +15 pp` recall over `v4.1`, `100%` sound intervals, `<= 5 pp` pseudo-word gap, `>= 95%` exact counterfactual & replay accuracy!
