# `open-onto v2.0` Converged Master Specification

- **Base Commit:** `741eba5` (`v1.1.0-astra-r2`)
- **Synthesis Sources:** `docs/reviews/v11_opus56_code_review.md` (18 review items), `docs/benchmarks/v11_empirical_benchmark_report.md` (15-doc blind results), `docs/design/V20_BLUEPRINT_OPUS56.md`, `docs/design/V20_CRITIQUE_FABLE52.md`, `docs/design/V20_RUST_PLAN_ASTRA.md`, and `docs/research/13..16`.
- **Hard Invariants:** Rust 2024, `#![forbid(unsafe_code)]` in every crate & build script, Apache-2.0, **0 new external crates in `Cargo.toml`** (keep exact existing dependency set), synchronous deterministic core (no wall clock / RNG / network in `onto-core`), no new `.unwrap()` / `.expect()` in non-test library code, zero hardcoded domain literals in `onto-core`.

---

## 1. Mandatory Implementation Order & Exit Gate

Implement strictly in phases S0 → S6; do NOT stop until ALL checks pass:
1. `cargo fmt --all -- --check` → exit `0`
2. `cargo clippy --workspace --all-targets -- -D warnings` → exit `0`
3. `cargo test --workspace` → exit `0` (**>= 270 passing tests**, 0 failed, 0 ignored failures — keeping all 186 existing tests plus >= 84 new v2.0 tests!)
4. `cargo build --release` → exit `0` (`target/release/onto.exe` <= 15 MB)
5. Run release-binary Bench 1/3/4/5 verification (5k warm `search --no-neighbors`, `search --ppr`, `view`, `audit`, `note` p50 `< 100 ms`; Bench 3 `doc_recall@5 >= 0.917`, `all_gold@5 >= 16/20`, `MRR@5 >= v1.1`; `export --html` engine layout+render `< 130 ms`; headless Edge/DOM self-test if Edge available, else deterministic Rust HTML security + JS/Rust What-If vector verification) and write verified `[V]` report to `docs/benchmarks/v20_astra_build_report.md`.

---

## 2. Phase S1–S2: Fix All 18 `v1.1` Review Findings + Projection Fidelity (Zero Regressions)

Write failing regression tests first in `crates/onto-core/tests/v20_replay.rs` and `crates/onto-core/tests/v20_review.rs`:

1. **L3 (BEFORE H3):** Split `episode::validate_resolution` into immutable replay structural validation (Expect exists, time, uniqueness, actor, evidence shape) and write-time `matches_candidate` (enforced in `admit` + locked `append_fast` preflight only). Replay NEVER re-runs today's matcher.
2. **L4 + LEDGER_VERSION = 3:** Shared `store::decode_batch` inspecting version header `{v}` before typed decode; reject `v > 3` with `UnsupportedVersion` WITHOUT truncating tail (`salvage_torn_tail` must NEVER truncate future-version lines!). Keep `Event::min_version()` returning `1`/`2` for unchanged legacy events and `3` for new v2.0 events & `lens_schema >= 2`. Commit `crates/onto-core/tests/fixtures/ledger_v1.jsonl` & `ledger_v2.jsonl` (`v20_replay.rs`).
3. **H3 + L1 (`units.rs` + `main.rs`):** Unified `scan_measure` money-multiplier table:
   - Currency context only: `K/k/thousand/천` (`1e3`), `만/만원` (`1e4`), `M/MM/mn/million/백만` (`1e6`), `억/억원/억 달러` (`1e8`), `B/bn/billion/십억` (`1e9`), `T/tn/trillion/조/조원/조 달러` (`1e12`), compound Korean (`3조 2,000억원`), currency denominators preserved (`$12/MWh`).
   - Non-currency boundaries: `16 B` stays bytes; `3조` without currency is NOT money; unknown attached multipliers rejected at input boundaries (`EXIT_USAGE`), NEVER silently dropped.
   - `percent` / `퍼센트` / `프로`(attached) == `%` (`1e-2`); `bps`/`bp` (`1e-4`); `%p`/`pp`/`퍼센트포인트` distinct dim from `%`.
   - `parse_cell_value`: glued `"500ms"` routes through full-consumption `parse_measure` (against KRW → `rc=2`, unchanged ledger; dates like `2026-01` and `text:` prefix stay `Text`).
4. **H1 + M6 (`extract.rs`, `causal.rs`, `sim.rs`, `commands.rs`, `mcp.rs`):**
   - Accept BOTH `L|src|causes+|dst` / `L|src|causes-|label|dst` AND `L|src|family|label|dst|+` (`-`/`?`); emit `Link` + `LinkAttr` with matching `LinkId`; clean up dropped-window attrs.
   - Add CLI `onto link-attr <link_id> --polarity promotes|inhibits|unknown [--note ..]` & `onto link add ... --polarity +|-`, and extend MCP `onto_propose` (`kind: "link_attr"`, keeping exact 8 `g3` tools!).
   - `sim::propagate_graph`: path-local `[dense_id; 5]` visited check through 4 hops so balancing loops NEVER produce false `sign_flip` conflicts!
5. **H2 + Post-Draft Verification Gate (`view.rs::compare` + `onto audit-draft`):**
   - Separate `Grounded` (`verified_alternatives`) from `Signal`/`Contested` (`recorded_alternatives`, labeled `"unverified recorded signal"`).
   - Match by `(canonical_subject, normalized_metric, unit/dim, period)` + byte-span consumption (`5%` ≠ `5`, different entity's `5` never confirms).
   - Add deterministic post-draft checks (available via `onto compare` AND alias `onto audit-draft <file>`):
     - `unmarked_estimates`: numbers in draft not matching vault AND lacking explicit estimate/hedging cue (`약`, `추정`, `가정`, `~`, `approx`, `est`, `if`, `may`, `scenario`) or inline formula.
     - `inline_arithmetic_errors`: re-evaluate explicit inline `A * B = C` / `A / B = x%` arithmetic via `sim.rs`.
     - `double_deduction_warnings`: flag clauses comparing/subtracting a metric against an item in its `net_of` set (e.g., Operating Income vs Depreciation).
     - `surrogate_leap_warnings`: flag claims asserting endpoint when vault only records `surrogate_of`.
6. **H4 (`extract.rs`):** Unified `kind_match` (`Same | Refinable | Different`) across `ensure_entity`, `merge_chunks`, `link_existing_entities`. NEVER auto-merge `Jordan|person` and `Jordan|place`; enqueue `Identity{SameAs}` merge proposal; mark ambiguous `L|` endpoints as `BadLine`.
7. **M1–M5, M7, L2, L5, L6:**
   - `M1`: `--source-cluster` takes sorted union with `episode::known_clusters`.
   - `M2`: Deterministic traversal budgets (`32,768` inspected arcs, `128` cycles, `4,096` chains/paths) + `truncated: bool` + linear-time spanning-forest parity preserving exact balancing-loop presence.
   - `M3`: Shared `observation_key` (`subject, metric, dim, basis, role`), value-set comparison (`{3.0%, 3.5%}` twice = 0 conflicts!), missing `basis` flagged as `"basis unknown"` not false conflict, rounding-interval overlap tolerance.
   - `M4`: Pin pre-bonus RRF #1 (`next_down()` cap on boosted tail) + report `MRR@5`.
   - `M5`: Ranked focus (search hits → query overlap → recency) with cap raised to `512` statements (covering Econ-2 `290` & Econ-3 `266` completely!) + `FocusStats { eligible, selected, closure_added, truncated }` always surfaced in JSON and Markdown!
   - `M7 + L6`: Score resolved `Expect` probabilities separately in `Calibration.expectations` using earliest decisive binary verdict strictly after registration (skipping `partial`).
   - `L2`: Rename heuristic field `lexical_contrast` (keep `diagnosticity` compat accessor) + `diagnosticity_basis: "lexical" | "likelihood"`.
   - `L5`: Iterative DAG height check for `sim.rs` >32 cells (order-independent!).
8. **Projection Fidelity Fix (Fable R1 + R2 — `view.rs`, `discover.rs`):**
   - Preserve `modality`, `speaker`, `period`, `basis`, `source_cluster_count`, and `origin` on EVERY projected claim in `view`, `zoom`, `drill`, `crux`, `dossier`.
   - NEVER attach `[✓]` to `Forecast`/`Estimate`/`Opinion` claims — distinguish `[Fact·Quoted]` vs `[Estimate·Quoted]` vs `[Claim·Stakeholder]` vs `[Contested]`.
   - Fix `Situation` when only `Signal` claims exist (show recorded signals with clear `"unverified signal"` banner instead of empty section!).
9. **`note` Write Optimization (`113.0ms → <100ms` at 5k):**
   - Fast-path `overlaps_generated` when normalized body `< 40` chars, use indexed `inquiry(id)` lookup instead of scanning all `q`/`prose` rows (keep `fsync` intact!).

---

## 3. Phase S3: Minimal `LEDGER_VERSION = 3` Schema, Index `SCHEMA "6"`, & Extraction

### 3.1 Four Clean Additive Events ONLY (`model.rs`)
Keep existing `Link`, `Statement`, `Item`, `ItemField`, `Formula`, `Expect`, `Resolve` unchanged. Add ONLY 4 additive events:
1. **`Event::HyperLink(HyperLink)`:**
   - `id: HyperLinkId`, `family: LinkFamily`, `combinator: HyperCombinator::{AllOf, AnyOf, AtLeast { min_active: u16 }}` (`Condition` role is always required, avoiding redundant `Conditional` combinator), `members: BTreeSet<HyperMember>` (`HyperRole::{Cause, Agent, Condition, Inhibitor, Effect, Member}`), `polarity: Option<Polarity>`, `guard: RegimeGuard { valid_from, valid_to, predicates: BTreeMap<String, BTreeSet<String>> }`, `dynamics: Option<TemporalDynamics { lag, adjustment }>`, `refines: Option<LinkId>`, `label: String`, `statement: StatementId`.
2. **`Event::Measurement(Measurement)`:**
   - `id: MeasurementId`, `statement: StatementId`, `entity: EntityId`, `metric: String`, `kind: QuantityKind::{Stock { at }, Flow { from, to }, Intensive { per, at, weight }}`, `raw: String`, `lo: f64`, `hi: f64`, `unit: String`, `basis: Option<String>`, `net_of: BTreeSet<String>`, `surrogate_of: Option<String>`.
3. **`Event::Frame(EpistemicFrame)`:**
   - `statement: StatementId`, `design: EvidenceDesign::{Unknown, Anecdote, Observational, QuasiExperimental, Randomized, Synthesis}`, `incentive: Incentive::{Unknown, Disinterested, FavorsClaim, AgainstInterest}`, `selection: BTreeSet<SelectionRisk>`, `adjusted_for: BTreeSet<EntityId>`.
4. **`Event::ScaleAnchor(ScaleAnchor)`:**
   - `entity: EntityId`, `level: ScaleLevel::{Micro, Meso, Macro}`.

### 3.2 Exhaustive Index (`index.rs`, `SCHEMA "5" → "6"`)
- Replace `_ => return Ok(())` in `project_event` with an exhaustive match listing every non-indexed event explicitly so future events can never be silently dropped!
- Project `HyperLink` (`fact kind "h"` + `hyper_member(hid, stmt, entity, role)` + `entity_links`), `Measurement` (`"m"`), `Frame` (`"f"`), `ScaleAnchor` (`"z"`).
- Update `randomized_500_event_tail_matches_full_rebuild_row_for_row` to cover all 4 new events.

### 3.3 Compact Extraction + Zero-Key Deterministic Scanner
- **LLM Extraction (`extract.rs`):** Keep `C|`, `E|`, `Q|`, `L|` 100% compatible. Add:
  - Signed `L|` (`causes+`/`causes-` or trailing `|+`/`|-`/`|?`)
  - Optional `H|all|effect+|in1;in2|if cond|unless inhib` (or 1-based E positions `H|1,2|all|3|+|lag|regime`)
  - Typed `M|entity|metric|stock|flow|intensive|period|raw_literal|basis|net_of` — **Rust re-parses `raw_literal` directly against the cited verbatim span and computes `lo`/`hi`/`unit` deterministically** (never trusting LLM multiplier arithmetic!).
  - Emit deterministic `Frame` heuristic from citation prose & source URL/metadata (`sec.gov`/`clinicaltrials.gov`/RCT/cohort/press release keywords) without forcing LLMs to guess 8 enums!
  - Log attempt/valid/admitted/fill-rate stats in `LlmRun.detail`, and add **`onto doctor --fill`** showing field fill-rates transparently!
- **Zero-Key Deterministic Local Audit (`onto audit [path] [--inquiry ID] [--html out.html]`):**
  - When pointed at a local folder of `.txt`/`.md`/`.csv` files (with ZERO API key!), deterministically scans prose + Markdown/CSV tables for normalized quantities (`scan_measure`), stock/flow/ratio hints, cross-doc value comparison matrix, unit/multiplier/period mismatches, syndication/cluster echoes, and prints fill-rates + optional standalone HTML report!
  - When run on an existing vault (no path), runs the full read-only vault audit (`sheaf` + `scale` + `dynamics` + coverage/fill-rates).

---

## 4. Phase S4–S5: Five Lean Bounded Rust Modules (High Signal, Anti-Bloat)

No `β_1` persistent homology, no 26 `h-motif`s, no CG harmonic extension, no full 4-quadruple SFC matrix, no ODE/hysteresis simulator, no 3D manifold, no fabricated dollar EVSI!

1. **`core/hyper.rs` (`HyperCsr` + `HO-PPR`):**
   - Dual-incidence `HyperCsr` lifting binary `Link` + `HyperLink` (respecting `refines` to avoid double counting).
   - 2-phase soft-conjunctive `HO-PPR` (freeze gates after 4 rounds, run remaining 12 rounds to `< 1e-7` residual, reset `0.5`, 600-node cap, rank-1 protection).
   - Expose `--ho` on `search`; keep `--ppr` on v1.1 path unless Bench 3 proves BOTH `MRR@5` and `recall@5` >= v1.1 (no regression!).
2. **`core/sheaf.rs` (Regime-Conditional Consistency & Interval Meet):**
   - **Signed Parity Filter (`O(V+E)` spanning forest):** Skip balanced components instantly; in unbalanced components, run bounded 4-hop simple-path search for same-origin same-target opposite-sign pairs intersecting 3-value `RegimeGuard` (`Disjoint | Overlaps | Unknown`) + temporal windows.
   - Classify honestly (engineer-clear names):
     - `RegimeBoundary` (disjoint guards — both can hold under different conditions!)
     - `DirectClash` (length 1 vs 1, overlapping guards)
     - `OpposingMechanisms` (multi-hop opposite-sign mechanisms under overlapping guards — net effect requires magnitude measurement, NOT falsely labeled a logical contradiction!)
     - `RegimeUnknown` (missing guard key)
     - `BalancingLoop` (directed negative cycle)
     - `OrderParadox` (`Precedes`/`IsA`/`PartOf` directed cycle with overlapping guards — true contradiction!)
   - **Interval Meet Consistency (`tarski_tighten`):** Monotone interval tightening ONLY over explicit relations (`Formula`, same-key `Equal`, `Sum`, `Product`, `Bridge`), outward rounding + `1e-9` slack, capped at 8,192 relaxations, returning exact `StatementId` provenance trail on empty intersection.
   - **Co-occurrence Gap & Missing-Evidence Coverage Map:** Deterministic count of entities co-occurring in >= 3 docs with 0 links + per-metric/per-facet coverage counts (`AbsentExpected`).
3. **`core/scale.rs` (Stock/Flow, Net-Of, Surrogate, Simpson, Engineering Laws):**
   - `AuditCode::{StockAddedAcrossTime, IntensiveSummed, FlowWindowMismatch, StockFlowResidual, DoubleDeduction, SurrogateLeap, MixReversal, ScaleBridgeMissing}`.
   - Exact midpoint Simpson identity (`Δ = Σ w̄_i Δr_i + Σ r̄_i Δw_i`, residual < `1e-9`).
   - Partial Stock-Flow Bridge check (runs ONLY when opening/closing/flow legs exist; silent otherwise).
   - `onto sim law <little|usl|fanout> ...` with explicit assumption banners (`β=0` USL no-peak handling, `1-(1-p)^n` independence warning).
4. **`core/dynamics.rs` + `core/manifold.rs`:**
   - `O(V+E)` `bayes_ball_reachable` on explicit DAGs (refuses cyclic SCCs as `CyclicUndetermined`, ALWAYS appends `"recorded-graph only; unobserved confounders not visible"` disclaimer) + observational-vs-causal `RungGap` + delay-oscillation check (`k*τ > 1/e` / `π/2`, silent if `lag` or `adjustment` missing).
   - `onto sim manifold <inquiry> --x ... --y ... [--grid 41]`: 2D parameter-sweep regime boundary reusing `score::rank_with_weights`, emitting `Winner | Contested | Infeasible`, 8-step bisection on adjacent flips (`multi_boundary` if 3rd label appears), PLUS **1D Tornado sensitivity** (`sim tornado`).
   - `onto sim signposts <inquiry>`: Always ranks observables by hypothesis-separation count (no invented probabilities!); computes Lindley EIG & Chernoff min-KL ONLY when explicit `likelihood:<option>:<outcome>` rows sum to `1 ± 1e-6` (`assumed_likelihood: true` flag, ZERO dollar EVSI!).
5. **`view.rs` Dual Profiles + `lenses/` (`lens_schema = 2`):**
   - `--profile rail` (Small LLM, ≤2,000 tokens: Numeric Ledger Table + Pre-Computed `net_of`/`Stock-Flow`/`surrogate_of` Warnings + Top Crux/Signpost + Prohibited Assertions — warnings NEVER dropped under budget!).
   - `--profile cuboid` (Frontier LLM, ≤6,000 tokens: Cross-Doc Comparison Matrix + 5-Axis Coverage & Missing-Evidence Map + Opposing Mechanisms/Regime Boundaries + Counterfactual Flip Boundaries + Signpost Separation Rank).
   - Keep `--profile expert` backward-compatible!
   - `crates/onto-core/build.rs` auto-registry from `lenses/*.toml`, `--lens a+b` composition (up to 3 lenses, strongest check level, conflict error on mismatched slot roles, frozen snapshot replay without files), 5 `lens_schema = 2` packs: `finance.toml`, `geopolitics.toml`, `engineering.toml`, `biology.toml`, `strategy.toml` (total 11 builtin packs; 0 domain string literals in `onto-core` verified by unit test!).
   - Keep MCP `g3` strictly at **8 tools** (extend `onto_sim` action with `audit`/`manifold`/`tornado`/`signposts` and `onto_propose` kind with `link_attr`/`hyperlink`/`measurement`/`frame`/`scale`).

---

## 5. Phase S6: Audit-First + Layered 2.5D Single-File HTML Workbench (`onto export --html` + `onto demo --open`)

- **CLI:** `onto export --html <file> [--inquiry ID] [--public] [--obsidian-vault NAME] [--force]` and `onto demo [--open]`.
- **Single-file zero-dependency offline HTML** (`assets/explorer.{html,css,js}` via `include_str!`, `< 130 ms` engine layout+render at 1.5k–5k nodes):
  - **Tab 1 (Default Landing — Audit-First):** Caught Traps & Cross-Doc Numeric Ledger Table (colorblind-safe status pills: `Verified / Signal / Conflict / Regime-Split / Double-Deduction / Missing`) + Coverage/Fill-Rate bar + Source Quote Drawer (`obsidian://open` ONLY when vault-contained).
  - **Tab 2 (Higher-Dimensional Layered Explorer):** Precomputed deterministic orthographic 2.5D Strata (`Macro / Meso / Micro / Unanchored`, Canvas2D, 600-node initial cap + fold counter, zero force-sim lag!) + **PAOHVis Hyperlink Matrix toggle** + dashed/color-coded Opposing-Mechanism & Regime-Boundary arcs + time/regime filter.
  - **Tab 3 (Crux & Interactive What-If Lab):** Crux Split-Screen Battle Cards (`Reading A vs B vs Open C`) + pure-JS `rankWhatIf` sliders (verified to `1e-9` against Rust `score::rank`!).
- **Hard Security:** Strict CSP (`default-src 'none'; base-uri 'none'; form-action 'none'; connect-src 'none'; object-src 'none'; img-src data:; script-src 'sha256-...'; style-src 'sha256-...'`), Unicode-escaped JSON inside inert `<script type="application/json">`, DOM via `textContent` ONLY (zero `innerHTML`), atomic temp-write + rename, safe native opener (Windows `rundll32.exe` percent-encoded `file:///` URI, no shell interpolation), `--public` strips local paths/private notes/pending inbox/speakers.
- **`onto demo [--open]`:** Built-in synthetic teaching pack (zero API keys, zero personal data!) showcasing 4 concrete catches: (1) `net_of` double deduction, (2) opposing mechanism vs regime boundary, (3) `$815B` vs `$815M` multiplier conflict, (4) `Contested` counterfactual corridor!
