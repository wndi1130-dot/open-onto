# open-onto v3.0 | Deterministic Rust kernel specification

**Status** Proposed implementation contract. Baseline `23af0df95846b78fea49f1710b9cf23b57cb43f3`, product v2.0.0, ledger v3. Performance and rubric values below distinguish historical measurements from release gates. This document changes no implementation.

## 1. Decisions and evidence

A source can be read many times. Give each model one attributable observation, each family at most one vote per field, and each independent source cluster at most one world position per comparable question. Keep the complete audit trail. Only a verified, unambiguous interpretation can enter the world graph. A proposed follow-up never counts as evidence.

`Cargo.toml:1-35` declares four members, 13 direct external workspace dependency entries, Rust 2024, MSRV 1.89 and the release profile. The “14 frozen” figure is the release report's label. Freeze the actual manifests, features and lock graph. Add no crate, build dependency, proc macro, service or tokenizer. Keep `#![forbid(unsafe_code)]` at crate roots (`crates/onto-core/src/lib.rs:1-37`). Add `fusion.rs`, `holes.rs` and `pack.rs` there as modules. Keep storage in `store.rs`, presentation and model I/O in `onto-cli`. Core computation takes an immutable snapshot and injected text, with no clock, random seed, model, global cache or network access.

Paths below use `core/` for `crates/onto-core/src/`, `cli/` for `crates/onto-cli/src/` and `bench/` for `docs/benchmarks/`. Line numbers refer to the baseline. Rust blocks specify declarations and signatures, with function bodies omitted. Use `model::*`, sibling types and `std::collections::{BTreeMap, BTreeSet, BinaryHeap}`. Derive `Debug, Clone` on records, `Eq, PartialEq, Ord, PartialOrd` on discrete keys, and serde traits on wire types. Fieldless enums serialize in snake case. Reject unknown fields on new inputs only. Keep typed IDs transparent as in `core/model.rs:20-56`.

| Baseline evidence | Consequence |
|---|---|
| `bench/v20_engine_benchmark_report.md:3-15,21-41` reports 281 passes, 14.70 MiB, warm p50/p95 of 3,755.6/3,856.7 ms for crux and 4,066.4/4,097.1 ms for HTML at 5,000 statements, 5,000 links and 150 vertices | Compare both CLI paths against the same frozen vault. Optimize all callers of the card kernel. |
| `bench/v20_multidomain_benchmark_report.md:12-26,44-52,81-98,102-111,124-129` reports 91.1% single-domain trap recall, 3.64/4 Frontier quantitative rigor, 852 accepted measures after stricter validation and 77.5% Frontier R2 trap recall vs 89.2% for two full passes | Preserve literal admission. Evaluate minority recall, complete bundles and signposts separately. R2 changed retrieval depth and validation together. Budget and blinding remain confounders. |
| `core/view.rs:104-123,210-229` builds a focused view and reuses horizon findings. `core/hyper.rs:42-78,108-146` uses soft incidence gates | Full-ledger fusion precedes any query selection. A missing top hit or a low walk score supplies no negative evidence. Preserve ordinary search, profiles and HO-PPR defaults. |

The data flow is `validated fold → observation cells → witness join → independent world cells → missing legs and closed bundles → budgeted context`. Existing commands retain their v2 inputs unless explicitly opted in. Derived alerts, votes, proofs and packs never become new ledger facts automatically.

## 2. Ledger v4 and provenance

### 2.1 One optional event per extraction batch

`core/model.rs:139-168,257-319,706-739,875-905` already has byte spans, an atomic batch, a tagged event, per-window run logs and supporting quotes. Preserve every old struct literal and tag. Set `LEDGER_VERSION = 4`, add `LEDGER_VERSION_V3 = 3` and add only `Event::Observations(ObservationBlock)` with minimum 4. Use one model per block. The existing `Actor::Model { id }` and `LlmRun.model` retain the exact provider model string.

```rust
pub struct ObserverId(pub String);
pub struct FamilyId(pub String);
pub struct Digest(pub String); // exactly 64 lowercase hex digits
pub struct ObservationBlock {
    pub observer_id: ObserverId,
    pub model_family: FamilyId,
    pub spans: Vec<ObservedSpan>,
}
pub struct ObservedSpan {
    pub run: u32,
    pub span_hash: Digest,
    pub rows: Vec<RowRef>,
}
pub struct RowRef(pub u32, pub Vec<u32>, pub u16); // statement, parts, drop mask
pub struct RowId(pub BatchId, pub u32);            // batch, statement offset
pub struct Binding {
    pub observer_id: ObserverId, pub model_family: FamilyId, pub model: String,
    pub source: SourceId, pub text_sha256: Digest, pub span: Span, pub span_hash: Digest,
    pub statement: StatementId, pub parts: Vec<Part>, pub dropped: u16,
    pub payload_hash: Digest,
}
pub enum Part { Measure(MeasurementId), Link(LinkId), Hyper(HyperLinkId), Frame }
pub type Bindings = BTreeMap<RowId, Binding>;

pub fn span_hash(text_sha256: &Digest, span: Span) -> Result<Digest, FusionError>;
pub fn bind_batch(before: &State, batch: &Batch) -> Result<Bindings, ApplyError>;
```

Add `State.observations: Bindings` with empty default (`core/model.rs:1596-1648`). A binding is a derived index. Only the block travels on disk. All indices are zero-based positions in the **final** `Batch.events` array before its last block. `run` points to an extract `LlmRun`. Each tuple points to an accepted `Statement` and sorted unique indices of its accepted `Measurement`, `HyperLink`, `Frame`, `Link` and associated `LinkAttr` events. Bind an attribute through its link. One statement and its parts belong to exactly one row. A frame is keyed by statement. A row with no parts can still report a textual claim.

`span_hash = SHA256(b"onto.span.v1\0" || hex_decode(text_sha256) || start.to_be_bytes() || end.to_be_bytes())`, using existing `sha2`. Hash normalized text identity, not the URI, observer, prompt or quote spelling. Require `0 ≤ start < end`, UTF-8 boundaries, and exact source re-slicing. Identical normalized copies share a span. Compare the full tuple on every hash match. Distinct tuples with one digest are a hard error. Use versioned domain prefixes, big-endian fixed integers and length-prefixed UTF-8 fields/arrays for all other IDs. Never serialize a native pointer, `usize`, debug string or unordered map into an ID.

On disk the delta is one observer/family header, one digest per distinct (run, span), small integer reference arrays and masks. No copied prompts, outputs, evidence strings, embeddings, repeated observer fields on facts or derived scores. Existing fact bytes remain the baseline cost of one extraction. For `R` rows, `P` part references and `S` groups, measure the extra bytes against the same batch without its block. A compact JSON acceptance bound is `512 + 128S + 32R + 12P` bytes with safe ASCII identifiers of at most 64 bytes, u32 offsets and u16 masks. Zero bytes of metadata on untagged batches. Do not claim compression of the original statement payload.

### 2.2 Writer, replay and recovery

1. Extend opt-in extraction at `cli/main.rs:398-412,935-971` and `cli/commands.rs:126-185,201-253,254-317`. Preserve ordered window joins. Collect statement-to-run provenance **before** `merge_chunks` and entity relinking. Use the window's owned start rule at `core/extract.rs:993-1062`. Keep `parse_window` unchanged for callers. A traced sibling records a per-claim bit for a failed or dummy field, in axis order from `3. A bad claim resets its parent. An unattached bad line stays a run diagnostic. Never log raw bad lines in the block.
2. Preserve `state::admit`, exact quote validation, truncation queues and rejection paths (`core/state.rs:835-884,987-1036`). Only an `Ok` extract run may bind accepted facts. Exclude queued, rejected, abstained, failed and truncated material, even after later queue resolution. Keep the original `LlmRun` diagnostics for those windows. Build final offsets after attachments, rejections and remaps. Sort groups by `(run, span_hash)` and rows by statement offset. Omit an empty block. Never infer a missing observer from timestamps, adjacent runs or a model-authored qualifier.
3. Validate one top-level final block, matching model actor/run/source, window containment and ownership, exactly one nonempty supporting source span per bound statement, part ownership and full coverage of eligible accepted facts. Reject dangling, forward-to-block, duplicate, cross-statement, queued or nested block references, undeclared mask bits, reused bound IDs and malformed digests. Require `1..=4096` rows per block, at most 64 parts per row and 16 MiB per tagged line. A writer reaching a limit fails before append. Unchanged historical limits apply to old lines. Reject block creation through generic `admit` and proposal paths. Only the extraction assembler can produce one.
4. `core/state.rs:15-42,195-221,436-483` applies batches and can overwrite records by ID. Preflight the whole tagged batch against the pre-state. Build bindings from immutable event contents, apply all ordinary events to a trial state, install bindings and swap only on success. `apply_event` alone rejects a block without batch context. Record `payload_hash` over the original claim fields, bound evidence and typed parts including polarity, excluding later support/attachment history. At read time resolve just those fields and references again. A changed source, replaced fact, missing original support or edited polarity invalidates that binding. Additional evidence never inherits its provenance. Retractions, supersession and human checks remain live filters.
5. Extend `core/store.rs:385-446` under its existing writer lock. Canonicalize with `max(Event::min_version)` as today. Validate the same canonical slice for both projection and write, including existing `Resolve` write checks, trial-fold tagged batches in order and check the actual source bytes before `write_all`. Use one JSONL line, one sync and the existing SQLite transaction/stamp. Never rewrite an old line. Preserve historical `Resolve` replay rules. When reading, forbid the new tag below v4 without retroactively tightening old tags. Keep recursive `Queued::min_version` and reject any queued observation at validation.
6. `core/index.rs:9,98-117,305-332` uses schema 6. Validate local block shape in `project`, skip its fact projection like `LlmRun`, and advance the checkpoint. Bump the cache schema to **7** with a max-ledger-version marker so an older schema-6 reader cannot treat a v4 checkpoint as its own (`core/store.rs:214-240`). Rebuild from JSONL on mismatch. Full replay validates context. Never use `index::closure` for provenance. A v2 binary can still read a pure v1–v3 vault. For rollback after v4 writes, retain the complete vault and use a pre-upgrade snapshot for v2.
7. Preserve `UnsupportedVersion` for all `v > 4`, including unknown event tags and unterminated complete lines (`core/store.rs:300-352,514-529`). Distinguish complete invalid JSON objects from true unexpected EOF before repair. A syntactically complete invalid block is corruption, never a torn tail. Only the explicit repair path may back up and truncate a genuinely incomplete suffix. A failed sync/commit has ambiguous durability. Reopen, verify the batch ID and bytes, and rebuild before any retry. Identical present bytes mean success, different bytes for that ID mean corruption.

New read operations use `Store::snapshot_checked(&self) -> Result<State, StoreError>` under `lock_ledger` (15 s bound), enforcing complete newline-terminated batches and folding without salvage. `open_existing` can maintain derived SQLite files and `load_state` itself calls salvage (`core/store.rs:82-109,129-150,246-299,354-374`). Use the new method for analysis after open. Release the lock before reading immutable text by digest (`core/store.rs:178-205`). Verify its SHA-256 once per blob. The guarantee is no ledger, queue or source mutation by analysis. Existing MCP server initialization remains separate.

| Owner and scope | State | Transition | Failure | Recovery | Cleanup | Required evidence |
|---|---|---|---|---|---|---|
| Store, one tagged append | Prepared → Locked → Validated → Synced → Indexed | Preflight, project, append, sync, stamp, commit | Busy, invalid, short write, uncertain sync | Check durable batch and suffix under lock, rebuild derived index | RAII file guard and transaction rollback | Concurrent writer, crash at each boundary, no duplicate binding |
| Snapshot reader | Locked → Folded → Verified → Released | Fold a single prefix, drop guard, check blobs, derive | Busy, missing bytes, hash mismatch, corrupt line | Report typed error or quarantined row and recompute from a fresh snapshot | Drop all request-local maps on return | Read-only byte comparison, stale-source and tail cases |

## 3. `fusion.rs` | Observers and evidence

### 3.1 API and canonical cells

```rust
pub enum FusionError {
    UnknownInquiry, InvalidBinding, ObserverConflict, HashCollision,
    InvalidLimit, Overflow, DuplicateId, InvalidPolicy, InvalidSnapshot,
}
pub enum Axis { Polarity, Magnitude, Unit, Basis, NetOf, Subgroup, Period, Conditions }
pub enum Grade { Unbound, Quoted, Verified }
pub enum Exclusion {
    Legacy, MissingText, Stale, InvalidSpan, Inactive, Challenged, Syntax,
    AmbiguousAnchor, AmbiguousEntity, IntraFamily, Incomplete, Unsupported,
}
pub enum Slot {
    Measure(EntityId, String),
    Relation(String, EntityId, EntityId),
    Hyper(String, EntityId, Vec<(HyperRole, EntityId)>),
    Claim(EntityId, String),
}
pub struct CellKey { pub span_hash: Digest, pub slot: Slot }
pub struct AtomId(pub RowId, pub u16); // 0 for claim, 1.. for ordered parts
pub struct Number { pub lo: f64, pub hi: f64 } // finite, canonical base scale
pub enum ValueKey { Symbol(String), Set(Vec<String>), Range(Number) }
pub struct Atom {
    pub id: AtomId, pub key: CellKey, pub fields: BTreeMap<Axis, ValueKey>,
    pub grade: Grade, pub excluded: Option<Exclusion>,
}
pub struct Score { pub num: u64, pub den: u64 } // den == 0 means unavailable
pub struct AxisScore {
    pub axis: Axis, pub discord: Score, pub families: u32, pub abstained: u32,
}
pub enum Decision { Verified(AtomId), Contested(Vec<AtomId>), Quarantined }
pub struct Trap {
    pub key: CellKey, pub witness: AtomId, pub k_models: u32,
    pub families: u32, pub rivals: Vec<AtomId>, pub contested: bool,
}
pub struct Cell {
    pub key: CellKey, pub members: Vec<AtomId>, pub scores: Vec<AxisScore>,
    pub delta_obs: Score, pub decision: Decision, pub traps: Vec<Trap>,
}
pub struct Fusion {
    pub atoms: BTreeMap<AtomId, Atom>, pub cells: Vec<Cell>, pub world: World,
    pub excluded: BTreeMap<Exclusion, u64>, pub incomplete: bool,
}
pub fn fuse(s: &State, texts: &BTreeMap<Digest, String>, scope: Option<&InquiryId>)
    -> Result<Fusion, FusionError>;
pub fn separate(s: &State, atoms: &BTreeMap<AtomId, Atom>, cells: &[Cell])
    -> Result<World, FusionError>;
```

Keep `Number` out of derived `Ord`. Reject NaN, infinities, overflow, reversed bounds and invalid scale, canonicalize negative zero to zero, and compare endpoints with `total_cmp`. For discrete keys encode numeric endpoints as their canonical IEEE-754 bits, big-endian. Use numeric comparisons for interval sweeps. Use checked u128 intermediates and checked narrowing throughout. Wire scores are exact fractions. Any displayed basis points use floor division. Resolve all equalities by canonical key, then smallest ID, never iteration arrival order.

* **Who.** A locally configured, versioned alias table maps a concrete model string to exactly one stable observer and family. Example v1 entries are `deepseek → deepseek`, `glm-5.4 → glm`, `glm-5.3 → glm`, `qwen → qwen`, `gpt-oss → gpt-oss` and `luna → luna`. Aliases and repeated windows of one model share an ID. A deployment using Luna as a wrapper must register its actual underlying family or abstain. The ledger records that choice. Reject incompatible mappings within a snapshot. Family labels are declared correlations, never proof of independence. No vote from an unattributed v1–v3 row. Report legacy counts and allow a read-only legacy audit separately.
* **Where.** Precompute active scope membership, latest human-preferred checks, canonical entity roots and identity clashes (`core/state.rs:488-550,603-624`). Reject missing roots or clashing equivalences. Resolve normalized entity names only if kind and context give one root. Use NFC, trim, collapse whitespace and lowercase text keys, preserving unit case and source byte offsets (`core/text.rs:10-28,59-117`). Do not stem, fuzzy-match or merge homonyms. Skip inactive, challenged, out-of-scope, non-reported, AgentText and `NotEntailed` rows. A `Partial` check caps grade at Quoted. Missing or stale raw text sets `incomplete`, quarantines the row and cannot prove a gap.
* **What.** Emit one slot per typed part. Use canonical subject and metric for measures, directed family and endpoints for links, family, effect and sorted cause/agent roles for hyperedges. Reverse `DependsOn` for travel while preserving its family. For claim-only rows require explicit subject and metric or predicate. Keep frame metadata on its parent. Do not count a claim twice for a slot already represented by a part. Key a cell by exact normalized span and slot. Alternative multi-sentence ranges may meet on a single sentence only when the same unique sentence independently contains every required anchor. Recompute its digest for the cell, retain the original range on the binding. Ambiguous overlapping ranges remain separate. Never form a transitive overlap cluster.
* **Which occurrence.** If one quoted slot describes several periods, cohorts or quantities, align each reading to a unique source clause using literal and subject offsets. Split on sentence boundaries, semicolons and table row breaks, never inside a numeric literal. Use the verified clause subspan as the cell anchor when it disambiguates. If repeated values still permit several alignments, emit `AmbiguousAnchor` and no vote. Do not put asserted polarity, value, period, subgroup, `net_of`, gate or conditions in the slot key. Doing so would hide disagreement.

### 3.2 A witness must bind one complete reading

`core/extract.rs:197-222,393-434,437-462,569-605,656-710,764-867` slices evidence in Rust, verifies bounded literals, parses whole measures and attaches qualifiers. Factor those checks into shared pure helpers. A parsed `Q` alone carries no verification guarantee. Use a separate conservative verifier for v4.

| Grade | Computable requirements | Axis vote weight |
|---|---|---|
| Unbound | Missing exact support, invalid source, unsupported payload or failed parser | 0 |
| Quoted | Exact nonempty supporting slice and unique slot, syntactically valid interpretation, at least one field lacks local verification | 1 on explicit well-formed fields only |
| Verified | Quoted plus one unambiguous binding of subject, predicate, all applicable fields and scope in the same source clause | 4 |

Use an explicit field grammar, versioned with the scoring policy. Tokenize maximal Unicode alphanumeric/underscore words and maximal numeric/unit literals. Normalize whitespace for token comparison only. Match entity and metric as complete phrases or a uniquely resolved registered alias. A measurement requires a unique bounded `raw` token sequence, full `parse_measure` or exactly one full-extent spanned fallback, matching parsed bounds and unit, and no competing subject or literal binding. Check signs, glued prefixes, currency suffixes and Korean multipliers. `5%` inside `15%`, `500` inside `500ms` and a number on another subject fail. Use `core/units.rs:189-235,500-532,741-839` and the rounding/scale policy of `core/horizon.rs:154-206,366-409`. Convert only matching dimensions and compatible semantics. Preserve percentage, percentage-point, naked ratio, currency and `per` distinctions. Approximate conversions with unknown precision stay Quoted.

Normalize period to explicit inclusive UTC bounds by kind, combining claim and measurement dates only if consistent. Match the actual date tokens in the clause. A subgroup needs an explicit labelled group or a verified table heading in that same slice. For `net_of` match a bounded cue (`net of` or `after deducting`) followed by the exact sorted deduction terms. `gross` must have its own cue. A blank field is unknown. A role or guard requires explicit arguments, `if` and `unless` scopes, negation and gate (`all`, `any` or `at least k`). Bind `raises/increases` and `lowers/decreases` only between the unique directed arguments. Reject ambiguous negation, mixed gates, unresolved dates or omitted cues. The initial grammar accepts these forms and exact structured `key=value` clauses. Unsupported languages or prose remain Quoted until fixture-backed rules exist.

Represent `Conditions` by a sorted, length-framed signature of combinator, k, roles, condition/inhibitor roots, guard predicate sets, dates and lag/adjustment ranges (`core/model.rs:326-437`). Validate at most 16 members, role distinctness and thresholds again after canonicalization (`core/state.rs:108-189`). `Basis` includes stock/flow/intensive kind, accounting basis and surrogate target. A whole reading falls below Verified if a required field is missing, malformed, contradicted, or only justified by another row. Required fields include all cues seen in the source clause for that slot. Other absent fields carry a distinct unknown marker. An empty guard means unstated. Never fill an applicant's missing qualifiers from its competitors.

### 3.3 Observer obstruction and the asymmetric witness lattice

For each cell and axis, reduce duplicates by `(observer_id, normalized value)`, keeping the strongest grade. Within each family take the strongest grade present on that axis. If strongest votes disagree, abstain on that axis and record `IntraFamily`. Equal categorical votes collapse. Comparable numeric votes collapse by nonempty interval intersection. Keep the actual rows for the join. A trace bit, dummy, omission or absence of the entire model output is an abstention, never a negative value. Map malformed `M` to magnitude and unit, malformed `H` to conditions and polarity, malformed `L` to polarity and malformed `Q` to its field or all qualifier fields if the key is unknown.

Let `P_a` contain unordered pairs of **different** families with an explicit comparable vote on axis `a`. Unit disagreements are categorical. Magnitude pairs require the same dimension and unit semantics. Before comparison widen each canonical interval on both sides by `10^-6 × max(1, |lo|, |hi|)`, once per vote, with finite checked bounds. This per-vote tolerance defines v3 comparison and permits a strict interval sweep. Intersecting closed intervals agree. For other axes compare complete canonical symbols or sets. Unknowns never agree or disagree.

```text
D_a = sum over P_a of w_i w_j [votes incompatible]       w ∈ {1,4}
T_a = 16 |P_a|
axis_discord_a = D_a / T_a
lambda = [5, 5, 5, 2, 4, 4, 3, 4] in Axis declaration order
δ_obs(cell) = sum_a lambda_a D_a / sum_a lambda_a T_a
```

The common maximum weight in the denominator keeps a single Quoted rival against one Verified reading at 1/4 on that axis. Two Quoted rivals reach only 1/16. A zero denominator yields `None` in interpretation and `{num:0,den:0}` on the wire. Report the vector, family counts, score and abstentions. Define a high singularity as `δ_obs ≥ 1/3` or any available axis ≥ 1/2 with no unique Verified resolution. Evaluate comparisons by cross multiplication. This is weighted disagreement, not a calibrated probability of error.

Compute categorical disagreement without pair enumeration. For weights in a group let `pairs(W) = ((Σw)² − Σw²)/2`. Subtract the sum for equal-value buckets from the total. For each comparable dimension sort intervals by lower endpoint, advancing a second sorted upper-end cursor while `hi < current.lo`. Multiply the expired weight sum by the current weight. Each disjoint pair is counted once. Compute denominators by `n(n−1)/2` per comparable bucket. Counts and arithmetic are checked, including empty buckets.

**Order and join.** For one cell let `U` be the finite set of actual eligible witness atoms. Define `x ≼ y` iff `x = y` or `grade(x) < grade(y)`. Equal-grade distinct readings are incomparable. Use the lattice of lower sets `L = Down(U)` ordered by inclusion, bottom `∅`, top `U`, join union and meet intersection. Inject a witness as its principal lower set. Union is associative, commutative and idempotent. A Verified principal set absorbs every weaker vote, regardless of count. The lower closure is a mathematical order, never evidence that a weaker atom was reported. Store only the maximal frontier plus the independent provenance log. Merge frontiers by greatest grade and union on a tie. Never materialize quadratic lower sets.

* No Verified maximum gives `Quarantined` even after unanimous agreement. Keep dissent and counts in diagnostics only.
* If all Verified maxima have identical discrete signatures and a common numeric intersection, choose the smallest actual atom ID as the citation and retain all supporters. Carry the common bounds for comparisons. Otherwise return `Contested` with every maximal ID. Testing one joint intersection prevents overlap chains from bridging incompatible endpoints. Never construct a new fact by joining fields from different witnesses.
* For each distinct complete Verified reading count distinct registered model IDs supporting **that verified reading**, before the family cap. Emit a **Verified Minority Trap Alert** for `k_models ∈ {1,2}` when an independent family offers a different explicit interpretation, or at least two independent otherwise well-formed families omit a source-verified qualifier. Count no syntax drops for this omission test. Flag rare unopposed readings separately as `thin_verified` in audit. Keep conflicting Verified minorities flagged as contested and out of world inference. Return one sorted representative rival per family through a shared cell index, at most two inline. A lure unsupported by source bytes cannot win.
* Example for a single comparable polarity axis: one Verified `+`, two Quoted `−` families and a malformed fourth yield `D=8, T=48, δ_obs=1/6`. The positive atom wins and triggers a one-model trap even below the high-score threshold. Changing one rival to Verified produces a contested cell. Repeating either GLM sibling without changing its family's reading adds no voting mass.

### 3.4 What the bicomplex separates

Fix a semantic slot. Index observations by family and source-context (document, span). For categorical data encode readings as indicator vectors over F₂. On the observed product grid let `C⁰⁰` be readings, `C¹⁰` family edges within one context, `C⁰¹` comparable context edges within a family and `C¹¹` rectangles with all four entries. Both differentials take endpoint differences. On each filled square both orders sum the same four corners, so `d_obs d_ctx = d_ctx d_obs` and the total differential squares to zero over F₂. Missing corners define no rectangle. Scores are weighted measurements on this grid. The order-theoretic join is nonlinear. Compute world residuals on its accepted projection, never by subtracting two scores or treating the join as a linear differential. No dense grid, pair list or rectangle allocation is required.

### 3.5 Independent world obstructions

```rust
pub enum WorldKind { DirectClash, IntervalClash, ExplicitContradiction, Holonomy }
pub struct ForestNode {
    pub node: u32, pub parent: Option<u32>, pub via: Option<AtomId>, pub parity: bool,
}
pub struct WorldProof {
    pub kind: WorldKind, pub key: Digest, pub witnesses: Vec<AtomId>,
    pub chord: Option<(u32, u32, AtomId)>,
}
pub struct World {
    pub forest: Vec<ForestNode>, pub proofs: Vec<WorldProof>,
    pub direct: Score, pub numeric: Score, pub cycles: Score,
    pub local_conflicts: u64, pub incomparable: u64,
}
pub fn expand_proof(world: &World, index: usize) -> Result<Vec<AtomId>, FusionError>;
```

Build an allowlist of selected **parts** with their bindings. Selecting one measurement never admits its sibling link. Group by `causal::canonical_sources` from `core/causal.rs:9-74`, including digest copies, same hosts and explicit SameCluster. This conservative independence rule can reduce recall on one publisher. Require different source roots for every cross-document witness. Process only active, verified, surviving parts. Untagged or quarantined rows have no route into these computations.

1. Use the semantic slot without its span plus exact kind, basis, subgroup, `net_of`, denominator semantics, period bounds and full regime signature as the comparison key. Require known matching applicable scopes. For quantities require a known period, a compatible dimension and matching currency. An explicitly time-invariant definition can use a separate timeless key. Unspecified bounds, unknown guards and mismatched bases go to diagnostics. Apply `guard_overlap` (`core/sheaf.rs:19-59`) as an additional veto. Even though two empty guards can return `Overlaps`, they supply no affirmative evidence of equal regime. Require either explicit matching regime or explicitly verified unconditional wording for signed comparisons. Disjoint regimes are boundaries. Conservative v3 exact strata defer partially overlapping regimes.
2. Collapse each root within a key. Opposite signs or an empty within-root interval meet yield one local inconsistency, excluded from the cross-root test. Preserve explicitly identified transitions as separate ordered positions. A multi-valued statement without position alignment is incomparable (`core/horizon.rs:412-436,514-545`). With at least two remaining roots a sign bucket clashes iff both signs occur. An interval bucket clashes iff `max(lo) > min(hi)` after the defined widening. The two extremal roots certify an empty meet in one dimension. Ties use smallest root and atom IDs. Emit one proof per key. Recheck explicit `ConflictKind::Contradicts` edges only for two uniquely selected, comparable, independent statement endpoints. Deduplicate by ordered pair. They are a separate proof list, outside the sign and numeric denominators.
3. For holonomy use only known signed directed relations in one exact regime, then forget direction **for the parity test only**. Keep parallel arcs and `DependsOn` orientation in provenance. Suppress a binary edge only when its active selected refinement is in this scope. Model a gated hyperedge as a single vertex named by its full input/gate signature joined to its effect. Never infer that each input alone suffices. Use a signed graph 1-cochain `b` with 0 for promotes, 1 for inhibits. The cellular coboundary is `(dσ)(u,v) = σ(u) xor σ(v)`. A nonzero class `[b] ∈ H¹_world = C¹/im d` obstructs global sign potentials on this graph (no filled 2-cells). It does not by itself establish a direct causal contradiction.
4. First run `sheaf::holonomy` on each root/regime's incident vertices only (`core/sheaf.rs:99-150`). Exclude an internally unbalanced component as local. On the remaining union build a deterministic breadth-first forest, smallest vertex first and adjacency sorted by endpoint, root and atom ID. Assign root potential 0 and propagate tree bits. Each non-tree edge has residual `b_e xor σ_u xor σ_v`. Store one chord and shared parent references per residual 1. Its tree path closes a negative cycle. Every such cycle uses at least two roots because each retained local component was balanced. Recover actual statement IDs by climbing both endpoints to the common ancestor on demand. Forest indices are globally unique across strata. Emit one proof ID per chord, keeping direct-clash overlap explicit in the proof metadata through shared atom IDs. A negative cycle or opposed multi-hop mechanisms require a discriminator. Only one-hop matched opposite claims receive `DirectClash` (`core/sheaf.rs:421-464`).
5. Define `δ_world = (direct, numeric, cycles)` as clashing/comparable sign keys, empty/comparable interval keys and nonzero/all fundamental residuals of the retained forest. Report the basis and zero denominators. The count of nonzero coordinates depends on the specified forest. The existence of a nonzero class is invariant. Keep `sheaf::scan_tensions` and `tarski_tighten` as separate optional diagnostics, respecting `truncated`, `converged` and explicit relation limits (`core/sheaf.rs:374-398,559-583`). Never use their bounded scans to certify completeness.

**Cost contract.** Let N count input facts, incidences, histories, bounded field tokens and produced atoms, and L the distinct normalized source bytes read. Verify each source once, tokenize once, and index sentence/clause offsets. Cap per-atom matching at 8 KiB, 32 qualifiers, 16 hypermembers and 256 bytes per normalized key. Oversize material is unsupported with a count. Fixed aliases bound the v1 observer vocabulary. Intern fields and cache roots, active flags, latest checks and slot lookups once. Use source-keyed adjacency, sorted runs, disjoint interval sweeps and extrema instead of cross-products. Forest work is linear after sorting. `fuse` costs `O(L + N log N)` time and `O(L + N)` space including the text map. With text indexed the kernel is `O(N log N)`. Return shared proof references. Expanding paths costs additional time proportional to path length with stored depths. The bound excludes ledger construction, full legacy audits, signpost ranking and pack optimization. In particular `core/scale.rs:182-227` can compare many flow pairs. Calling that code inside a cell loop would defeat this bound.
