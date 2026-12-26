# open-onto v2.0 | File-by-file Rust implementation plan

Base `741eba5` (v1.1.0-astra-r2). Paths below use `core/` = `crates/onto-core/src/`, `cli/` = `crates/onto-cli/src/`. All new rates, counts and timings are acceptance targets.
Implement in order. Freeze replay and failing review cases first, then land storage, extraction, bounded algorithms, lenses and export. Keep Rust 2024 / 1.89, Apache-2.0, synchronous execution and `#![forbid(unsafe_code)]` in every crate root and build script. No new dependencies.

## 1. Ledger, projection and review fixes

Map all 18 findings in `docs/reviews/v11_opus56_code_review.md` §§2–3. Line anchors refer to the base revision.

- **Low · version** — `core/model.rs:14,255` set `LEDGER_VERSION = 3`. Extend `Event::min_version` for new records, schema-2 `LensSnapshot` and new `Expect/Resolve/Episode` writes. Recurse through `Queued`. Preserve v1/v2 minima for unchanged shapes. Omit new default fields on legacy serialization.
- `core/store.rs:289,328,354,388` share `decode_batch` across catch-up, tail validation and fold. Inspect header before typed decode, reject versions outside 1..=3 without truncation. Preserve historical v2 audit records. `append_fast` computes max event minimum before writing, so a constant bump alone fails.
- **Low · v1 replay test** — commit literal pre-v2 JSONL in `crates/onto-core/tests/fixtures/ledger_v1.jsonl` and v2 with queued approvals and engine resolution. In `tests/v20_replay.rs` compare IDs, evidence, standing, rank, search and pending state across fold, rebuild, reopen and mixed append. Assert original byte prefix unchanged and v4 refused.
- **M1** — `cli/commands.rs::execute` union `--source-cluster` with `episode::known_clusters` in a sorted set. Move canonical serialization after locked preflight in `Store::append_fast`. Fill from the registration prefix including concurrent earlier writes. At `state::apply_event(Expect)` reconstruct that union for old omissions. `episode::auto_resolve` re-root IDs and expand labels after merges. Never exclude all future sources.
- **Low · Resolve** — split `episode::validate_resolution` into immutable replay checks (existing Expect, time, uniqueness, actor and evidence shape) and writer-only `matches_candidate`. Enforce the latter in `state::admit` AND locked preflight for nonhumans. Preserve human decisions. Store rule revision and evidence IDs for new automated outcomes. Replay never reruns today's matcher.
- **M7 + Low · partial** — `core/calib.rs::resolved` filter to binary verdicts strictly after each forecast before selecting earliest by (time, ledger order). Append one (registering actor, p, outcome) per resolved Expect ID. Exclude pending, invalid or predated pairs. Reuse `pair_forecasts`, `summarize` and Murphy residual. Never feed calibration into `derive` or rank.
- **H3** — `core/units.rs::{atom,parse_unit,number_prefix,parse_measure,extract_measures,observations}` share `scan_measure -> Result<(Measure,Span),UnitError>`. Longest exact currency suffix, validated comma groups, finite scale applied once. Preserve raw lexeme. Map K/M/B/T to 10³/10⁶/10⁹/10¹² only in currency position, 만원/억원/조원 to KRW × 10⁴/10⁸/10¹² and percent/% to 0.01. Keep SI prefixes and distinct currencies. Reject unknown attached multipliers.
- **Low · 500ms** — `cli/main.rs::parse_cell_value` after formula/rating/unknown/finite number branches route numeric prefixes, currency and intervals through full-consumption `parse_measure`. Never fall back to Text on malformed quantities. `cmd_cell` and `state::admit(Cell)` check dimensions before append. Both `500ms` and `500 ms` against KRW → rc 2, unchanged ledger.
- **M3** — `core/horizon.rs::{MeasureKey,numeric_conflicts}` share `observation_key` with compare. Key by canonical subject, normalized metric, dimension, basis and role (level/from/to). Require compatible periods and regimes. Prefer typed quantities, then explicit qualifiers, then unique legacy relation/product input. Pair transitions by role, deduplicate witnesses. Keep differing scopes in `scope_contrasts`.
- **H2** — `core/view.rs::compare` resolve draft subject/metric per clause via unique name/alias and metric spans. Compare all scoped active observations via `discover::tag` and `units::convert`, relative tolerance 1e-9 with unit floor. Grounded mismatches retain citations. Return Signal matches/conflicts separately as unchecked. Ambiguous keys stay unconfirmed. Account by byte span so `5%` is consumed once and another entity's 5 cannot confirm it.
- **H4** — `core/extract.rs::{parse_lines,Parser::ensure_entity,ensure_endpoint,merge_chunks,link_existing_entities,remap_entities}` replace name-only maps with normalized (name, kind, context) keys and per-claim candidate lists. Reject ambiguous endpoints. Across documents require unique matching known kind and nonempty context or verified shared ID with compatible kind. Respect DistinctFrom.
- Separate person/place Jordan throughout. For plausible contextless matches queue `Event::Identity` with `IdentityRelation::SameAs` and `ProposalKind::Merge`. No canonical join before approval. Split `tests/v11.rs::extract_documents_preserve_context_and_rewrite_mentions` into explicit water-context rewrite and contextless pending/accept/reject cases. Recheck retrieval on the original replies.
- **H1** — `core/extract.rs::Parser::handle_link` keep four/five fields, accept `L|src|family|label|dst|+` (also `-`, `?`). Emit Link then LinkAttr with matching LinkId. `causal::edges` reads Promotes/Inhibits, reverses DependsOn once. No implicit positive signs. Wire H records below into the same report, balance and propagation.
- `cli/main.rs::Cmd::LinkAttr` + `cli/commands.rs::execute` add `onto link-attr <id> --polarity promotes|inhibits|unknown`. `cli/mcp.rs::{legacy_tools,tools_list,tool_propose}` extend `onto_propose` with mutually exclusive statement or `{link_id,polarity,note?}` schemas before parsing text. Queue only, keep eight g3 tools. Validate live references again on `cmd_inbox` acceptance. Protect human overrides.
- **M6** — `core/sim.rs::propagate_graph` use path-local [dense_id;5] and length through four hops. Merge by destination/sign only after expansion. Require two simple, opposite, guard-compatible witnesses for `crux.rs::from_findings` sign_flip. A balancing loop alone yields zero. Preserve unknown signs as ambiguous.
- **M2** — `core/causal.rs::{components,feedback,report_for}` keep iterative SCCs. Sort adjacency by IDs. Share a request budget across starts and Crux origins, 32,768 inspected arcs, 128 cycles, 4,096 chains and 4,096 propagation paths. Charge rejected steps too. Stop deterministically and propagate `truncated,reasons` through Report, Dossier, zoom, discover, commands::radar and MCP. Incomplete scans cannot certify absence.
- **M4** — `core/search.rs::{graph_rank,diversify}` pin the live pre-bonus RRF winner, cap other boosted scores below it via `next_down()`, retain stable tie order and source quotas on the tail. Test dual rank-1 vs dual rank-21 and measure MRR before/after.
- **M5** — `Store::focused` replace unordered 257/24 sampling and silent 256/80 take with ranked hits then stable scoped fill. Return `FocusStats{eligible,selected,closure_added,truncated,reasons}`. Count distinct eligible statements before caps. Thread via `view::{context,expert,Dossier::markdown,compare}` and `cli/g3.rs::{dossier,display,call}`. Report 256/290 and 256/266 before support closure.
- **Low · diagnosticity** — `core/crux.rs::{diagnosticity,CruxCard}` name the token-distance heuristic `lexical_contrast`, document numeric floor 0.75. Keep a compatibility accessor. Label mixed `view::branches` scores `priority_heuristic`. Never present 0.931 as calibrated evidence value.
- **Low · depth** — `core/sim.rs::Evaluator::{cell,resolve}` validate the effective override dependency DAG iteratively with gray/black marks and cached subtree heights. Reject cycles or >32 cells independently of traversal order. Cache only complete values. Test cold/warm 32 and 33 in both orders.

## 2. Persistent data and extraction that reaches the engine

`core/model.rs` add ID newtypes through `ids!`, serde-tagged Event variants and ordered State maps. Use these wire shapes (optional fields default absent).

```rust
enum Gate { AllOf, AnyOf, AtLeast(u8), Conditional }
struct Guard { regime: Option<String>, from: Option<PartialDate>, to: Option<PartialDate> }
struct Context { scale: Option<(u8,u8)>, lag_days: Option<(u32,u32)>, guard: Guard }
struct HyperLink { id: HyperId, statement: StatementId, inputs: Vec<EntityId>, conditions: Vec<EntityId>,
                   output: EntityId, gate: Gate, polarity: Option<Polarity>, ctx: Context }
struct LinkContext { link: LinkId, ctx: Context }
enum QuantityKind { Stock, Flow, Intensive }
struct MeasureFact { id: MeasureId, statement: StatementId, subject: EntityId, metric: String, kind: QuantityKind,
                     raw: String, period: Option<String>, basis: Option<String>, denominator: Option<String> }
```

- `Event::{HyperLink,LinkContext,MeasureFact}` → `State::{hyperlinks,link_contexts,measures}` use BTreeMap keyed by respective IDs. Add `Event::ClaimBundle` with one Statement and typed child vectors only, no embedded Events. Compile raw measurements to `units::Quantity` on validation and once per projection. Record actor/time per fact. Reject invalid dates, nonfinite values, duplicate members, dangling references, impossible gates or arity >16.
- `core/state.rs::{check_event,admit,apply,apply_event}` validate statements and endpoints against ordered trial state. Keep actor and provenance on approved proposals. Validate whole groups under writer lock before bytes. `core/index.rs::{reset,project_event,selected,closure}` bump SCHEMA "5"→"6", rebuild derived tables transactionally.
- Index fact kinds `h,m` by statement and `lc` by link. Add `incidence(hid,role,eid,stmt,ord)` keyed (hid,ord), indexes (eid,hid),(stmt,hid). Hydrate via batched `json_each` in focused reads, including all member entities. Keep legacy kind `a` for LinkAttr. Apply identical projections on accepted `Resolved`. No ledger rewrite.

### Exact few-shot wire contract

`core/extract.rs::EXTRACTION_SYSTEM_PROMPT` retain C/E and legacy Q/L. Ask for one cited atomic claim, then its E rows in order. Use 1-based E positions local to C. Keep the generic grammar in core. Inject these domain examples from `crates/onto-cli/assets/extraction_examples.txt` in `extract_source`. The first two rows specify syntax and are never emitted. Copy literals, never compute multipliers. Emit H only for stated effects and one typed Q per explicit observation. No prose, empty fields or pipes inside fields.

```text
H|inputs|gate|output|sign|scale|lag_days|regime
Q|kind|subject|metric|literal|period|basis|denominator
C|1|asserted|-|At high load, level-0 heat and friction jointly raise level-1 wear after 2 to 4 days.
E|heat|concept
E|friction|concept
E|wear|concept
H|1,2|all|3|+|0>1|2..4|high_load
C|2|asserted|-|Under cooling, level-0 airflow reduces level-1 wear after one day.
E|airflow|concept
E|wear|concept
H|1|all|2|-|0>1|1|cooling
C|3|asserted|-|At 2025-12-31 A held $815B cash on a consolidated basis.
E|A|org
Q|S|1|cash|$815B|2025-12-31|consolidated|?
C|4|asserted|-|In 2025 A spent $12M/year.
E|A|org
Q|F|1|spending|$12M/year|2025|?|?
C|5|asserted|-|In 2025 A had a loss rate of 5% of sales.
E|A|org
Q|I|1|loss_rate|5%|2025|?|sales
Q|metric|loss_rate
```

- `Parser::feed` routes exactly three Q fields to `handle_qualifier`, eight to `handle_quantity` for S/F/I, and eight H fields to `handle_hyper`. Reserve S/F/I in the typed format. A three-field record remains a legacy qualifier in legacy replay. Flag truncated reserved rows in v3. Invalid arity → BadLine, never silently reinterpret malformed typed Q. Keep legacy `Q|basis|...`, `Q|valid_from|...`, `Q|valid_to|...`. Scope metric qualifiers to single-measure claims.
- Inputs are comma-separated E positions. Gates `all`, `any`, `k2` (general k1..k16), `if` (first input cause, rest required conditions). Signs `+`, ASCII `-`, `?`, scale 0..4 source>target, nonnegative integer day or inclusive lo..hi, regime snake_case. Unknown optional values use `?`. Period is PartialDate or inclusive date..date. Require literal in cited span after whitespace normalization.
- Supply ordinal definitions or selected lens labels, one positive, one negative and one abstention example. Use `?` for unsupported scale, direction, delay, regime, period or denominator. Never infer level from entity type. Preserve explicit zero lag. Skip untyped quantities. Treat period flow totals separately from rates. Missing periods/weights disable dependent arithmetic.
- `Parser::finish_claim` reset references on every C including invalid C. Flush before advancing and at EOF in `parse_lines`. Preserve invalid E positions as holes to prevent index shifts. Resolve IDs only after all E rows. Single-input H → Link(Causes) + LinkAttr + LinkContext. Multi-input H → one HyperLink. Deduplicate equivalent L/H, quarantine conflicting signs. Never expand AND into independent causes.
- `parse_window` filter children by owned statement and surviving LinkId. `merge_chunks/remap_entities` rewrite H inputs, conditions, output and Q subject in window order. `cli/commands.rs::extract_source` admit parent before children. Rejected parents drop children with diagnostics. Queue truncated/dependent records together as a ClaimBundle, validate and project atomically on approval.
- Keep `onto-ingest/src/lib.rs::{read_local_file,extract_html_to_markdown,with_sidecar}` and normalized UTF-8 evidence spans. Inject `&dyn Llm` into extraction worker for `onto-llm/src/lib.rs::MockLlm`. Preserve `OpenAiCompatLlm::complete_ex`, finish reason, cost and prompt digest. Keep two workers, 18 sentences/12 KB, two overlap, 4096+ output tokens. On length only, bisect once within budget and replace original window, never double-commit.
- Log H/Q attempted, valid, unknown by field, admitted, queued, rejected and truncated per `LlmRun.detail`. Expose signed/eligible counts in view. If no signed inputs report insufficient evidence. A known opposing fixture must yield both sides through add → reopen → view, with no hand-inserted attributes.

## 3. Bounded Rust algorithms

Register five public modules in `core/lib.rs`. Use dense u32 IDs in stable order, reusable Vec scratch, checked size arithmetic and typed errors. Research 13 §§4.2–4.3 supply the incidence and parity models. Research 14 §7 supplies the conservation and sweep models. Build one focused snapshot per request. No dense N² matrix, graph crate, daemon or unsafe fast path.

- **core/hyper.rs** — `HyperCsr` with `v_off,e_off,v_to_e,e_to_v` each `Vec<u32>`, `roles: Vec<Role>` and `gates: Vec<Gate>` with separate input/condition/output ranges. `build` takes live canonical facts and lifts binary links once. `activate` evaluates gates against explicit active premises per round. Unknown guards cannot authorize a causal conclusion.
- `search.rs::Neighborhood::expand` batch-fetch incident IDs per frontier. Route `graph_rank` to `hyper::ho_ppr` only with H data. Freeze eligible gates from seeds/reachable premises before iteration. Split outgoing mass over eligible binary neighbors and hyperedges, accumulate once per edge and transfer to output. Return stranded mass to normalized restart. Preserve `retrieve::ppr` on legacy snapshots.
- Use reset 0.5, ≤12 passes, 4 hops, fanout 200, 600 nodes, 4,096 incidences, O(12(V+I+E)). Skip whole oversized edges. `view::expert` passes explicit seeds from matched entities to a new `causal::report_active` shared with `report_for`. Require all conjuncts or the threshold in the same context. It consumes each activated joint witness once, unions supporting clusters and counts one target-side contribution. No single-input path proof from a joint gate.
- **core/sheaf.rs** — `signed_obstructions(&Slice)->Scan<Obstruction>` where `Obstruction{kind,edge_ids,guard,statements}`. Partition by regime and date breakpoints, ≤32 distinct active sets. Per slice use parity union-find plus spanning forest on underlying undirected signed edges, + = 0, − = 1. A chord with inconsistent XOR gives a nonzero graph H¹ class over F₂. Reconstruct ordered tree path + chord.
- Require common intersection over the entire witness. Run a separate context-free forest for candidate boundary witnesses, intersect their guards and classify empty intersections as RegimeBoundary and parallel direct contradictions separately. Exclude unknown signs and unactivated joint gates. Cap 64 witnesses and 32,768 edge visits across slices. Complexity O(E α(V) + witness length) per slice. Never equate a bare topological hole with a contradiction.
- `tighten` uses a work queue of dimension-compatible affine interval restrictions, outward rounding, intersection and predecessor IDs. Empty intersection → numeric witness. At 8,192 relaxations return incomplete. Fixed-point consistency alone gives no global satisfiability guarantee.
- **core/scale.rs** — `FlowEntry{tx:String,account:EntityId,measure:MeasureId,side:Side}` with In/Out. `Bridge` stores opening/closing MeasureIds, signed flow and adjustment vectors. `audit_conservation` bucket by unit, period, scope and basis. Each closed transfer sums to zero. Check `close − open − Σ(signed amounts) − adjustments` contains zero. Integrate rates once with exact duration. Missing legs → incomplete. Flag duplicate transaction deductions, incompatible net/gross basis and stock sums over time.
- `rollup` requires aligned periods and disjoint members. Intensive result = Σ(w·x)/Σw with positive denominator. `audit_simpson_mix_shift` split Δ into Σ(mean share·Δrate) + Σ(mean rate·Δshare). Report reversals, unbridged scale jumps and mean/tail mismatch. No guessed weights.
- **core/dynamics.rs** — `Delay{min_days:u32,max_days:u32,kind:DelayKind}` (material/info), `CausalLayer`, `audit_feedback_dynamics` reuse SCC witnesses, multiply signs, sum checked lags and flag horizon shortfall, material/info lag ratio ≥3 and delayed balancing risk. Avoid stability claims from signs. `bayes_ball_reachable` visit (node,direction) with ancestors of observations. Require DAG or explicit time unroll. Block observational→intervention leaps.
- **core/manifold.rs** — `AxisSpec{option:ItemId,criterion:ItemId,lo:f64,hi:f64,steps:u8}`, `CellRegime::{Winner,Contested,Infeasible,Unknown}`, `FlipBracket`, `sweep_manifold_2d`. Reuse `sim::resolved_cells` and `score::rank_with_weights` on immutable overrides. Unique feasible lower bound above all rival uppers wins. Mark overlap contested. Sample ≤41² cells, refine adjacent winner flips by eight bisections, report normalized distance to sampled boundary and bracket width.
- For stateful sweeps cap 21² × 100 steps × 8 stocks, fixed-step simultaneous updates with lag queues. Compare forward/backward continuations at identical inputs only after convergence. `rank_signposts` computes EIG = H(prior) − E[H(posterior)]. EVSI requires calibrated probabilities and utilities. Missing priors → unavailable.
- `cli/main.rs::{Cmd,SimAction}` add `sheaf <query> [--inquiry ID]`, `sim manifold <file>` and `sim audit <file>`. `cli/commands.rs::execute` dispatch sheaf before line 420 full fold. Parse strict TOML audit/sweep inputs with measure IDs, axes, delay and adjustment references. `core/verify.rs::verify` and `view::expert` surface cited findings. Keep full sweeps and export off interactive reads.
- `search.rs::Store::focused` + `index.rs::closure` bound support traversal, identity, conflict, inquiry and pending lookups by indexed IDs. Replace all-fact scans with endpoint indexes and current membership tables. Limit 512 closure statements, 2,000 causal edges and 8,192 numeric comparisons. Omitted dependencies force unknown. Lookup `fnd_` via indexed witness IDs instead of `view::context` full fold.
- **N=5,000 budget** in ms, process/open 22 + index/FTS 20 + graph 22 + focused fold 12 + bounded analysis 14 + output 6 = 96. Instrument `store::Timings` and `cli/commands.rs::timings`. Require zero ledger folds on clean index. Surface every limit. Never improve latency by silently dropping results.

## 4. Data-only lens packs

- `core/model.rs::Lens` add `lens_schema: u8` default 1, `tensor: Option<TensorConfig>`, and default-empty per-pack metadata in snapshots. Strict `TensorConfig` has unique `active_axes: Vec<Axis>`, `scale_labels: [String;5]`, `default_regime_kind: String`, optional `anti_slop_forbidden_terms: Vec<String>`. Reject unknown keys, schema >2 or 0, v2 keys in v1, bad slots and checks.
- `crates/onto-core/build.rs` generate a sorted stem/TOML registry from regular `../../lenses/*.toml` into OUT_DIR using std, rebuild on directory and file changes. `Lens::{load_from_dir,builtin}` replace hardcoded match lists with registry lookup. Keep explicit directory precedence, validated names and unknown-load errors. No domain identifiers or branching in core Rust source.
- `core/lens.rs::compose` split `finance+strategy` before single-name validation. Reject empty/traversal parts. Set composed schema to the maximum input version. Stable left-to-right dedup and union slots, fields, qualifiers, axes, blocks, buckets and hints. Reject conflicting slot roles. Namespace titles, scale labels, regime defaults and forbidden terms by pack. For (code,slot) use strongest Off < Info < Warn < Gate and max minima. Use tightest candidate cap and reject impossible bucket minima.
- `cli/main.rs::cmd_ask` store composed `LensSnapshot`. `commands::extract_source` use the same resolver for unscoped defaults. `wiki.rs` and `verify.rs` replace direct builtin reads with `lens::for_inquiry` snapshot-first. `cmd_verify` emit gates as Critical (exit 5), promote warnings with existing `--lens-strict` and alias `--strict-lens`. Preserve neutral admission and ranking.
- `Lens::parse` and `lens::warnings` share a typed registry. Keep six existing checks. Dispatch `scale_bridge_valid, lag_and_expiry_consistent, causal_rung_hygiene` to scale/dynamics. For `minimal_cut_and_ceiling, protective_barrier_guarded` test single-member removal and binding minima or uncovered protected outcomes.
- Use typed `Event::ItemField` values (`FieldValue::Ref` for IDs, Text for enums) for evidence tier, bias, linchpin, hypothesis, relation and probe. Implement `epistemic_independence, selection_bias_audit, variant_or_dissent_anchored, ach_diagnosticity_rank, prior_failure_and_crux` via independent clusters, counter receipts, dissent links, inconsistent+absent counts and changed-parameter/control evidence. Missing inputs report insufficient evidence.

```toml
# lenses/finance.toml minimal valid schema-2 fixture
lens_schema = 2
name = "finance"
title = "Expectations and evidence"
description = "Check the scope and independence of reported figures."
slots = ["variant_thesis", "criterion", "option"]
prompt_hint = "Copy each measurement with its period and accounting basis."
extract_qualifiers = ["metric", "basis", "unit", "valid_from", "valid_to", "segment"]
[tensor]
active_axes = ["scale", "lag", "mechanism", "epistemic", "regime"]
scale_labels = ["unit_economics", "product_sku", "reportable_segment", "consolidated_entity", "value_chain_macro"]
default_regime_kind = "operating_regime"
[[check]]
code = "epistemic_independence"
level = "warn"
```

Use research 15 §3.1–3.5 for slot definitions, labels and proposals. Add metric/basis to all existing packs and keep existing strategy slots, tests and buckets.

| File in lenses/ | Required focus and distinguishing check |
|---|---|
| finance.toml | Expectations, variant thesis, filing basis, value capture and denominator audit |
| geopolitics.toml | Competing hypotheses, dissent and least-inconsistent ACH ordering |
| engineering.toml | Binding ceiling, fault cut, fanout tail and interlock coverage |
| biology.toml | Endpoint hierarchy, scale bridges, confounding and selection evidence |
| strategy.toml | Extend SCQA, horizons and growth loops with friction, prior failure, barrier and falsifiable crux |

## 5. One offline HTML file

- `cli/main.rs::{Cmd,run}` route `onto export --html [--out onto.html] [--inquiry ID] [--public]` and `onto demo --open` to new `cli/export_html.rs::{snapshot,layout,render,write_atomic,open_local}`. Use research 16 §2.2 with a stricter 130ms gate. Demo uses embedded synthetic signed diamond, quantities and two scored options, no vault, API key or model.
- Export folds a consistent local snapshot once. Sort IDs, intern strings and emit `onto_export_v2` arrays for entities, citations, directed incidences, ranks, guards, time, lens, H¹ witnesses and Crux. Omit raw source files, paths and secrets. Public mode allowlists display fields and removes quotes/private identifiers. Preview counts before sharing.
- `layout` group by stratum 0..4 and connected component, stable ID tie breaks, two barycentric passes. Serialize quantized (x,y,z), hulls, label priorities and PAOHVis row/column orders. Canvas 2D uses (x−0.5y, 0.5y−z), flat toggle, viewport culling, 64px hit grid and ≤60 labels. No layout simulation at boot.
- `crates/onto-cli/assets/explorer.{html,css,js}` embedded with `include_str!`. PAOHVis shows entity rows and hyperedge columns with role marks and conditional gates. Highlight paradox arcs with signed path and shared context. Select a witness to open two readings, shared evidence, disputed factor and distinguishing observation. Virtualize the drawer, mount eight cards initially.
- ES2022 `rankWhatIf` runs locally on slider input once per animation frame. Port rating normalization, weights, directions, hard limits, uncertainty, ties and rank bounds from `score.rs`. Export validated formula opcodes and unit scales, interpret with bounded stack and DAG order. Compare with `scenario::evaluate`. Never eval source expressions or mutate ledger. Label scenarios as conditional.
- `render` put CSP meta before assets. Hash exact LF-normalized JS and CSS bytes with existing sha2 plus tested standard Base64. Use `default-src 'none'; script-src 'sha256-{js}'; style-src 'sha256-{css}'; base-uri 'none'; form-action 'none'; connect-src 'none'; object-src 'none'`. No inline handlers, remote fonts, CDN, runtime fetches or user URLs.
- Serialize JSON once inside inert `<script type="application/json" id="onto-snapshot">`. Unicode-escape <, >, &, U+2028/2029. Parse textContent, render with textContent/canvas only. No innerHTML. Assemble trusted segments once, no recursive template substitution.
- Write sibling create-new temp, flush/sync then rename. Open only the canonical completed .html with native opener argv (`open` on macOS, `xdg-open` on Linux, `rundll32.exe url.dll,FileProtocolHandler` with a percent-encoded local file URI on Windows), no shell interpolation. On launcher error retain file and print path. Test paths with spaces and Hangul.
- **Boot target** — cold file navigation to first painted usable controls via second requestAnimationFrame, p95 <130ms at 1,500 nodes/3,000 links/200 H. Budget shell 20, JSON 20, grid 12, frame 35, controls 25, margin 18 ms. At 5,000 use precomputed overview plus deferred per-component JSON, report full-detail latency separately.

## 6. Release tests and benchmarks

| Flow | State | Transition | Failure | Recovery | Owner and cleanup | Proof required |
|---|---|---|---|---|---|---|
| append_fast | trial → synced → indexed | lock, validate, append, stamp | reject before append or stale projection | catch up at stamped offset, salvage torn tail | Store drops writer guard and transaction | mixed replay and Bench 1 |
| extract_source | requested → parsed → admitted/queued | ordered window join and commit | timeout, malformed, length | one bounded split for length, retain failure log | scoped threads joined by CLI | Bench 2 and no orphan children |
| write_atomic | staged → published → opened | sync, rename, optional launch | incomplete file or opener error | discard owned temp or retain complete path | CLI reaps launcher with timeout, browser user-owned | failure injection and Bench 5 |

Target **≥270 passing workspace tests** from 186 reported, retain prior coverage and add ≥84 independent tests. No ignored failures. Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo build --release`. Require all exit 0, zero warnings and zero first-party unsafe blocks.

| New test file under crates/ | Minimum | Golden assertions |
|---|---:|---|
| onto-core/tests/v20_replay.rs | 8 | v1/v2/v3, future refusal, stale writer, atomic reject, approval projection, changed matcher |
| onto-core/tests/v20_review.rs | 18 | Every H/M/Low counterexample above. Include complete digraph K12 and 10⁶ parallel ring paths, 3→3.5 twice, 5% vs 5 percent, $815B ≠ $815M, $1.2T = $1,200B, 1조원 = 10,000억원, p=.8 true Brier=.04 |
| onto-core/tests/v20_extract.rs | 10 | Legacy Q/L, bad arity, missing parent, overlap, remap, uncertain sign, valid zero lag, unsupported literal, Korean multiplier, typed round-trip |
| onto-core/tests/v20_graph.rs | 10 | Single lift, AND partial/full, OR, k-of-n, guards, dangling restart, mass error <1e-10 per pass, odd diamond vs disjoint dates, positive cycle, empty [20,24]∩[15,18] with witness |
| onto-core/tests/v20_math.rs | 14 | Closed SFC vs +0.001 leak, net double deduction, stock/flow units, weighted ratio, Simpson identity <1e-12, horizon, delayed loop, fork, collider descendant, layer refusal, contested band, flip bracket, hysteresis, zero EIG/uncalibrated EVSI |
| onto-core/tests/v20_lens.rs | 8 | All 11 packs, v1 defaults, ten checks, invalid keys, role conflict, composition order, frozen replay, source-domain scan with external word list |
| onto-cli/tests/v20_cli.rs | 10 | MockLlm and real binary replay, signed balance, sign_flip, link edit, queued MCP approval, scope limits, audit, manifold, strict gates and sheaf |
| onto-cli/tests/v20_html.rs | 6 | Deterministic snapshot, escaped closing tag, CSP hashes, public redaction, demo opener stub, Rust What-If vectors |

Implement `crates/onto-cli/tests/bench_v20.rs` with a release-binary `std::process::Command` runner, fixed inputs, deadlines, exit codes and JSONL metrics. Keep authorized live runs separate from offline tests. Run gates on locked inputs, same machine, release binary, saved revision/flags and raw samples. Missing runs remain unverified. Use `docs/benchmarks/v11_empirical_benchmark_report.md` for 1/3/4/5, v10 report §2 and `docs/design/ADVERSARIAL_AND_BENCHMARK_v1.0_opus56.md` for omitted Bench 2 and adversarial thresholds.

1. **Bench 1** — N=100/1,000/5,000, original and H-enriched sparse fixtures (1 joint edge and 2 quantities per 5 statements, fixed seed 1214). Five warmups then 50 fresh processes per command, warm OS cache, spawn through stdout drain and exit. Report p50/p95, sample counts, truncation, cold/rebuild separately. At 5k require p95 <100ms each for search --no-neighbors, search --ppr, view and sheaf. Prior p50 61.8/79.5/46.7 ms, sheaf new. Require 8/8 concurrent notes, 84-byte torn-tail doctor+verify and five BOM RPCs.
2. **Bench 2** — replay eight domains × first 40 sentences, then separately run authorized DeepSeek 1214 product `add --extract`, reasoning off, temperature zero where supported, three runs on frozen held-out H/Q passages. Preserve 22/22 legacy windows, zero truncation, ≥85/100 correct edges, causes precision ≥80%, blind entailment precision ≥93% (Wilson lower bound ≥88%). Report recall, spend and rejections.
   Require **>90% first-pass parse separately for H and typed Q** per run (valid unique rows / all attempted rows including malformed and duplicates). Also require >90% correct persisted coverage per explicit field and S/F/I class over ≥100 gold opportunities each (sign, scale, lag, regime, kind, normalized value/unit), omissions and unknowns count as misses. Require ≥95% precision, zero invented signs on abstention controls, nonzero signed balance on eligible fixtures. Report retries separately. Frozen v1 replies alone cannot pass.
3. **Bench 3** — replay unchanged `v10_extract_results.jsonl` for 12 documents and locked 20 questions. Match rounded doc_recall@5 ≥.917, term_recall@5 ≥.533, all_gold@5 ≥16/20 with ≥8/10 multihop, ≥4/6 motif, 4/4 conflicts. Require MRR@5 ≥ remeasured 741eba5 and zero bonus-only top-1 displacement.
4. **Bench 4** — recover both basis mismatches (19/31 and 9/3 weeks), zero raw ULIDs. On planted corpus ≥11/12 numeric, 0/6 false, 6/6 constraint flips, ≥9/12 bridges at ≥75% precision. Shuffled false discovery ≤.20. Replay Econ-2 net-of-depreciation double subtraction and Econ-3 KRW multipliers. Report old unsigned vs fresh extraction separately.
5. **Bench 5** — rerun A8/A16/A17/A19/A20/A25, B1–B13, PJM 0.273% vs 8.106%, unknown lenses and hostile HTML. In offline Chrome over 30 cold opens assert boot gate, zero outbound requests or CSP violations, inert injected markup, keyboard-accessible cards and JS/Rust scores within 1e-9 with identical rank/disqualification sets across 1,000 seeded scenarios.
