# open-onto v4.0 · Fibered Conservation Hypergraph

**Mathematical and systems design · Astra 6.3**

Base `v3.1.0` at `e87e3b58cb084ef6ac2fc1b26ef725c7a1c8d5ea` · Rust 2024 · synchronous · `#![forbid(unsafe_code)]` · no new crates · Ledger v5 reads v1–v4

## Abstract

Two documents give subgroup counts of 50 and 64. A third gives a total of 104. Can all three be right? If the two groups cover everyone and ten people appear in both groups, the union is exactly 104. If the groups form a disjoint cover, the figures disagree by ten. Without a coverage statement the same arithmetic identifies what to look for next.

The proposed **Fibered Conservation Hypergraph (FCH)** makes that distinction executable. Observations constrain typed variables. Evidence for a relation licenses a separate constraint on a tuple of variables. An audit produces a checkable impossibility proof, a verified structural pattern, or an explicit account of what stayed open. The same system, queried in the opposite direction, computes which additional observation could distinguish two feasible explanations. That second use powers `onto frontier` and `onto pack --expand`.

The central hypothesis is that **more complete, licensed relations per measured quantity** will increase deterministic recall. The first decision is whether the sources actually contain enough evidence for those relations. P1–P4 measure that ceiling before a solver is built. Release requires a real extraction path, replayable proofs and matched reader experiments. All v4 performance and recall figures below are targets.

**Reading guide.** Sections 2–3 define what can be compared and what must be cited. Sections 4–6 specify the proof system and resource limits. Section 7 derives optional evidence for readers. Section 8 defines the experiments that can reject each claim.

## 1. Evidence, limits and the engineering decision

### 1.1 Three denominators that must stay separate

[V] here means directly read from the pinned [v3.1 report](../../benchmarks/v31_empirical_benchmark_report.md) or source. The reported experiments were not repeated for this design. [B] denotes additional observations supplied in the design brief. [D] denotes deductions under stated premises. All design choices and quantitative gates are prospective unless explicitly marked.

| Layer | Baseline | Consequence for v4 |
|---|---|---|
| Release [V] | 395 tests plus 3 compile-fail doctests, zero unsafe, 14 frozen crates, 16.38 MiB Windows binary, boteye 7/7 | Preserve the release checks. Count new code and binary cost separately. |
| Extraction [V] | 256/262 unseen windows succeeded. `skipped_unit = 0/1,557` across currencies, power, energy, mass, concentrations and pp. Dev survival 50.79%, sealed transfer 37.96%, ratio 0.7474 | Parse success says little about joint coverage. Failed windows stay in the denominator. |
| Eligibility [V] | `pharm1 / grid1 / cust1` have 573/370/614 measurements, 50.09% / 47.84% / 20.68% survival, 118/72/46 distinct basis strings, 110/58/222 ungrounded periods | Audit which labels can safely move and which of the 222 rows have a governing header. Neither count measures recoverability. |
| Engine [V, B] | 110 ratio edges on those three corpora. Zero gauge conflicts or chosen bundles [V], zero holes findings and 0/12 deterministic catches [B]. Haystack has one deterministic catch in four | Score unique gold traps with sufficient source witnesses, independent of any writer. Report findings, forced holes and chosen bundles separately. |
| Controls [V] | G3 0/48 false single-document conflicts, G3c 0/6 control bundles plus clean Aether Marine. G4 kernel stale admissions 0/25, model FY/CY reflections 23/24 | Test semantic precision, response to edits and non-vacuous recovery together. |
| Scale [V] | 100 documents, 292.6 KB, 775/903 anchors, 14.97 s replay, 114.5 ms `conserve`. The 56-document three-lineage run took 319.2 ms | Document count alone cannot bound runtime. Time loading, validation, solve and rendering on named workloads. |
| Reader [V] | Both directed arms got 4/4. One query call versus 11, 35.4×–35.9× fewer input tokens and zero distractor bleed for `O_v31`. The initial DeepSeek extraction used 296,030 input and 191,946 output tokens | Separate marginal from amortized cost. A directed question can hide a retrieval failure on an open question. |
| Blind briefs [V] | 36 briefs, Opus 5.6 and Fable 5.2, κ = 1.000 on trap verdicts. Each arm hit 48/48 evaluations. `O_v31` scored 22.50/24, zero fatal errors, one writer CTRL false alarm despite a silent packet | Twelve unique traps do not become 48 independent trials. Keep the small set for regression. Measure new information under controlled budgets elsewhere. |

The historical OOS set is now exposed development material. Its report names Boreal, Helios and Orion and describes broken basis joins. It does not specify their complete equations or truth keys. Their per-leg assignments must come from frozen sources in P1. The brief's FinBalance, CoFiTCheck and olog/sheaf references motivate aggregation, consistency and local-to-global reasoning. No external paper score, model capability or specific dataset equivalence is assumed here.

### 1.2 Where to intervene

All paths in this table are relative to [onto-core/src](../../../crates/onto-core/src/). Line anchors refer to the base commit.

| Existing path | Preserved behavior and specific extension |
|---|---|
| [period.rs](../../../crates/onto-core/src/period.rs#L36), [grounding.rs](../../../crates/onto-core/src/grounding.rs#L634) | `At/Over`, calendar, `Parsed.rest`, full-quote veto, own column and short-range section handling already exist. Add a checked document scope and retain the exact derivation. |
| [extract.rs](../../../crates/onto-core/src/extract.rs#L913), [quotient.rs](../../../crates/onto-core/src/quotient.rs#L743), [quantity.rs](../../../crates/onto-core/src/quantity.rs#L261) | The ninth M field absorbs pipes. Keep it intact. Factor basis before slot insertion, retain alias vetoes, row identity, denominator, deductions and ambiguity quarantine. |
| [conservation.rs](../../../crates/onto-core/src/conservation.rs#L796) | Positive value, ratio and growth edges use log difference constraints. Keep this candidate finder. Verify the original rational inequalities. Extend the text, relation and output accounts. |
| [sheaf.rs](../../../crates/onto-core/src/sheaf.rs#L533), [scale.rs](../../../crates/onto-core/src/scale.rs#L105) | Explicit Equal/Sum/Bridge meets and a midpoint Simpson decomposition already exist. Add evidence for relation membership, exact feasibility and interval sign proofs. Keep opposing mechanisms distinct from logical clashes. |
| [pack.rs](../../../crates/onto-core/src/pack.rs#L802), [twins.rs](../../../crates/onto-core/src/twins.rs#L458) | Retain topic checks, half-budget retrieval reservation, whole bundles and O9. Add a separate optional channel. Extend header twins beyond columns and sections. |

A more permissive quotient would join more rows immediately. It cannot express a difference between two perimeters, and deleting all qualifiers can make two different populations collide. Choose **evidence-bearing relations between distinct slots** wherever a transformation is needed. Keep the conservative v3 projection available for comparison and rollback.

## 2. The mathematical object

### 2.1 What must be conserved

Fix a snapshot, inquiry and source eligibility policy. A printed token can have several interpretations. Two statements can refer to one token. One law can use quantities from many statements. Therefore use three distinct sets.

* An **anchor** $a=(h,[i,j),[u,v))$ identifies the normalized text digest, supporting quote and bounded literal. Offsets are half-open UTF-8 bytes. A mirror shares the text digest. Two extractors reading one anchor provide two interpretations of one observation.
* A **variable** $v$ names a quantity with a fully specified comparison key $K$. Its value ranges over a one-dimensional quantity space $L_{d(v)}$ with dimension $d(v)$ in the free abelian group on seven SI bases and registered custom symbols. Store coordinates in canonical units. $L_d L_e$ maps to $L_{d+e}$. Addition is defined only in one space and needs a semantic license.
* A **factor** $f$ has ordered role-labelled ports $P_f$, a binding $\partial_f:P_f\to V$, a predicate $R_f$ on port values and a finite support set of source anchors and structural witnesses. Alternative supports are disjunctions. Within one support all premises are required. Do not pool the convenient half of two incompatible readings.

The projection from admitted observations to comparison keys has fibers

$$
\pi^{-1}(K)=\{(a,I,\rho,\tau,\lambda)\mid \pi(a,I,\rho,\tau,\lambda)=K\}.
$$

Here $I$ is the closed enclosure, $\rho$ the reporting posture, $\tau$ the verified period derivation and $\lambda$ observer provenance. The resolved period is part of $K$. Its evidence path stays in the fiber. **Basis ⊥ Posture** means that changing only how an otherwise identical fact is attributed preserves its comparison key. No statistical independence is assumed. A revision, counterfactual, forecast horizon, scenario, preliminary cut or different measurement procedure can change the estimand. Preserve these in the key, even when expressed as adjectives.

Write $H=(V,F,P,\partial,d,\pi,R)$. Over the incidence category with arrows $f\to v$ for each port, assign $R_f$ to a factor, $L_{d(v)}$ to a variable and coordinate projection to each arrow. A section is a compatible choice at every vertex and factor. Equivalently its feasible set is

$$
\Gamma(H)=\{x\in\prod_v L_{d(v)}\mid
                 (x_{\partial_f(p)})_{p\in P_f}\in R_f\ \forall f\}.
$$

This is a diagram of sets. An interval observation is a unary factor. Equalities, balances, products and partition maps are higher-arity factors. The linear part admits vector-space methods after choosing units. A product graph generally does not form a vector space. Only use linear cokernels on a stated linear map.

### 2.2 How earlier checks embed

| Evidence | Predicate on canonical coordinates | What failure establishes |
|---|---|---|
| Absolute or repeated observation | $l_i\le x_v\le u_i$ for each independent reading | Empty intersection of compatible claims |
| Ratio on positive amounts | $l x_u\le x_v\le h x_u$, with $x_u>0$ licensed. Growth uses $[1+l,1+h]$ for a signed fractional change | A product of oriented upper factors below one around a cycle is impossible |
| Affine balance | $l\le\sum_j a_j x_j\le u$. Stock close minus open minus inflow plus outflow minus adjustments equals zero | A dual combination of constraints eliminates all unknowns and leaves a false constant inequality |
| Product, ratio with variable rate | $z=xy$ plus a denominator domain for division | Disjoint enclosures or infeasibility of a sound outer relaxation |
| Partition and reclassification | $t=\mathbf1^\top q$, $q'=Tq$ on common disjoint atoms | A conserved extensive quantity cannot satisfy the cited cover or mapping |
| Weighted rate | $N=\sum_i n_i$, $Y=\sum_i y_i$, $y_i=n_i r_i$, $R=Y/N$ with positive exposure | A reversal can be true even when every equation holds |

For a positive ratio, $p_v=\log x_v$ gives two difference bounds on $p_v-p_u$. Vertex 0 fixes $x_0=1$. Summing around a directed cycle cancels all potentials. Conversely a system of difference constraints with no negative cycle has feasible shortest-path potentials after adding a zero-cost super-source. This recovers v3.1's gauge semantics. In v4, a signed amount can still participate in affine balances. Never take its logarithm. Use an explicit positive lower bound in a closed linear program, or the positive-domain cycle proof separately. Replacing strict positivity with an arbitrary epsilon can manufacture a conflict.

### 2.3 Publication theorem and its boundary

[D] Suppose the bindings refer to the intended variables, all licensed factors describe their cited relationships, and every computed enclosure contains every admissible true value. If a verifier accepts a proof that even a relaxation $P\supseteq\Gamma(H)$ is empty, no assignment satisfies all cited claims. Indeed any section restricts to a point of the proof subsystem and hence to a point of $P$, a contradiction. The proof names a joint incompatibility. It cannot identify which source is wrong.

These assumptions matter. The same three printed numbers admit a model with overlapping groups and another with disjoint groups. A kernel receiving only the numbers cannot distinguish the two. Thus universal zero semantic false positives and unconditional trap recall are unidentifiable from these inputs. Enforce hard **publication invariants** and test the remaining semantic assumptions.

1. Every leaf resolves to an active, in-scope supporting source whose bytes and hashes verify. A relation has evidence independent of its numeric fit. An ambiguous binding, unlicensed conversion or missing premise cannot support a verdict.
2. A public cross-document finding needs at least two distinct text digests contributing indispensable quantitative or structural premises. Collapse mirrors and repeated runs. For a nonminimal proof, replay each contributing document's subset to exclude a single-document explanation. Unknown sufficiency blocks publication. Never pad support with an irrelevant citation.
3. Keep a separate pre-filter log of local contradictions, withheld certificates, quarantines and tested controls. Score false local alarms there too. A blanket single-document suppression cannot pass G3 alone.
4. Return `Conflict` only with a checked impossibility proof, `Reversal` only with a compatible comparison and strict signs, and `Open` for a missing leg or a conditional question. `FeasibleLinear` covers only the solved linear subsystem. `Unknown(reason)` records incomplete work. A clean result with zero applicable checks is `NOT CHECKED`.

## 3. Ledger v5 and the extraction contract

### 3.1 Preserve the old language

Keep `C/Q/E/L/H/M` and their existing parsers, including 5–7-field M, the explicit layout from 8 fields and the 9-field prompt. `splitn(9, '|')` gives the entire tail to `cue`. Appending posture there silently corrupts evidence. The v5 prompt adds two optional lines after the owning C and its M lines. Use one UTF-8 JSON object per line after the **first** pipe. No model-authored byte offsets, evaluated constants, global IDs, confidence scores or code.

```text
X|<Facet<Pick,u16> JSON>
R|<Law<Pick,u16> JSON>
```

Each C resets a 1-based counter of M **lines encountered**, even on failure. Resolve after parsing the claim. A reference to a failed M is bad, never renumbered. A Pick selects the `nth` bounded occurrence (1-based, nonoverlapping, left to right) of `text` in window-local numbered sentence `s`. Match exact normalized source bytes before prompt whitespace collapse. A collapsed-space match is allowed only with a unique reversible byte map. The occurrence must satisfy the row/column and clause checks independently. Ambiguous repeats with no independent positional cue fail.

The following are proposed Rust schema declarations. Wire implementations derive `Serialize, Deserialize`, use snake_case enum names, reject unknown and duplicate fields, require every displayed field (including explicit JSON `null` for an absent option) and use externally tagged enums. Enforce explicit option presence with a required nullable field deserializer. `Span`, IDs and `RegimeGuard` are existing model types. `Basis` in `model.rs` remains the statement's epistemic class.

```rust
struct Pick { s: u32, text: String, nth: u16 }
struct Cite { source: SourceId, text_sha256: String, span: Span }

enum BasisMark<T> { Qualified(Vec<T>), Common(T), Unknown }
enum Posture { Reported, Claimed, Verified, Estimated, Disputed, Unspecified }
enum Role { Level, Delta, Fraction, Rate, Exposure, Count, Amount, PerUnit }
enum Precision<T> { Printed, Exact(T), Range(T), Unspecified }

struct Facet<T, M> {
    m: M, literal: T, subject: T, metric: T, event: Option<T>,
    basis: BasisMark<T>, posture: Posture, attribution: Option<T>,
    population: Option<T>, stage: Option<T>, scenario: Option<T>,
    version: Option<T>, denominator: Option<T>, deductions: Vec<T>,
    guards: Vec<(T, T)>, role: Role, precision: Precision<T>,
    period_cue: Option<T>,
}
enum Port<T, M> { Local(M), Named { subject: T, metric: T, scope: T }, One(T) }
struct Term<T> { port: u16, sign: i8, coefficient: Option<T> }
struct Stratum { member: u16, exposure: u16, rate: u16, events: Option<u16> }
struct Transfer<T> { from: u16, to: u16, share: Option<T> }
enum Op<T> {
    Affine { terms: Vec<Term<T>>, rhs: Option<T> },
    Product { x: u16, y: u16, z: u16 },
    Divide { num: u16, den: u16, out: u16 },
    Cover { total: u16, parts: Vec<u16>, disjoint: T, exhaustive: T },
    Map { from: Vec<u16>, to: Vec<u16>, edges: Vec<Transfer<T>>,
          universe: T, complete: T },
    Mean { total: u16, strata: Vec<Stratum>, cover: T, axis: T },
}
struct Law<T, M> {
    rule: T, scope: T, ports: Vec<Port<T, M>>, op: Op<T>,
}
```

All port indices are zero-based into `ports`, including `member` (the port identifying a subgroup by its subject), `from` and `to`. For `Mean` the member may reuse its exposure port. `axis` identifies one comparison cell, such as an arm or time. `cover` cites its membership contract. `sign` is ±1. Absent coefficient means one, absent RHS means typed zero. A present coefficient must be explicitly exact and dimensionless, with sign stored once. A present RHS is a typed literal or range. An uncertain coefficient needs a separate product. A missing transfer share means one only for a witnessed whole-member move. `One(t)` denotes the exact dimensionless unity explicitly written in a source identity such as a reciprocal. The rule parser must recover it at that position. No imputation from nearby numbers.

Example for sentence 1, `In CY2025, A reported 50 cases for batch B under plan P.`, following an M with raw literal `50` and metric `cases` (subject to full-literal admission). The posture label describes the speech act. The plan remains comparable only with that same plan.

```text
X|{"m":1,"literal":{"s":1,"text":"50","nth":1},"subject":{"s":1,"text":"A","nth":1},"metric":{"s":1,"text":"cases","nth":1},"event":{"s":1,"text":"batch B","nth":1},"basis":{"qualified":[{"s":1,"text":"plan P","nth":1}]},"posture":"reported","attribution":{"s":1,"text":"reported","nth":1},"population":null,"stage":null,"scenario":null,"version":null,"denominator":null,"deductions":[],"guards":[],"role":"count","precision":"printed","period_cue":{"s":1,"text":"CY2025","nth":1}}
```

For a C containing `For batch B, total = east + west.` and three corresponding M rows in total/east/west order, the rule proposal is

```text
R|{"rule":{"s":1,"text":"total = east + west","nth":1},"scope":{"s":1,"text":"batch B","nth":1},"ports":[{"local":1},{"local":2},{"local":3}],"op":{"affine":{"terms":[{"port":0,"sign":1,"coefficient":null},{"port":1,"sign":-1,"coefficient":null},{"port":2,"sign":-1,"coefficient":null}],"rhs":null}}}
```

The three literals must occur inside that C's own supported range, e.g. in sentences 2–4. A definition without values uses `Named` ports. Cross-window or cross-document resolution happens only at read time. Local references cannot point into another C. A source can supply a law without supplying its operands.

**Prompt instruction.** “Copy only words that identify the quantity, its scope and the way it was attributed. Preserve qualifiers that change what is measured. Mark unknowns. Point to an equation, explicit definition or table structure for every relation. Leave a relation absent if it would require outside knowledge. Do no arithmetic.” Feed both models the same schema, positive and negative examples with abstract variables. Record a digest of the exact prompt. Count extra tokens and invalid lines.

### 3.2 Persist claims, derive authority

```rust
enum PeriodSource {
    Quote { date: Cite },
    Column { date: Cite, table: Span, col: u16 },
    SectionHeader { date: Cite, scope: Span },
    DocHeader { date: Cite, scope: Span, applies: Cite },
}
struct PeriodProof {
    literal: Cite, key: String, rest: String, via: PeriodSource,
    rule_version: u16,
}
struct BoundFacet {
    data: Facet<Cite, MeasurementId>,
    stated_period: Option<String>, proof: Option<PeriodProof>,
}
struct Structure5 {
    statement: StatementId, facets: Vec<BoundFacet>,
    laws: Vec<Law<Cite, MeasurementId>>,
}
```

Add `Event::Structure5(Structure5)` with the existing `{"t":"structure5","d":...}` representation and `min_version() = 5`. One nonempty event per owning statement at most. `LEDGER_VERSION = 5`, retain `LEDGER_VERSION_V4 = 4`. The optional proof is a deterministic cache over normalized bytes, never model input. Store the original M period token before `as_printed` can correct a label. Verify the header against the complete document even when it lies outside the observer's window. Mark that derivation as kernel-owned. A supplied Pick must be in the original supported quote, except a period cue can select contextual header text actually visible in that window. A kernel-derived citation outside the window never earns model attribution.

1. **Parse.** Cap a new line at 64 KiB, a Pick at 512 bytes, each vector at 256 items and JSON nesting at 16. Validate lengths, positive ordinals, UTF-8 boundaries, unique references, no duplicate X per M, ownership and operator arity. Conflicting X lines disable the entire facet for that M. Invalid extensions produce line-numbered `BadLine` and preserve valid legacy rows. A malformed v5 extension cannot promote its fallback legacy row to v5 evidence.
2. **Bind.** Rust slices every Cite from the normalized text and checks `text_sha256`, `span_hash` and the supporting quote. Match exact literal boundaries and one full parsed measurement. Reject unsupported origins, dangling references, conflicting observer interpretations of an anchor and any unverified coefficient or label. Keep `conservation::ledger_witnesses` for legacy statistics. Its ambiguous `found.first()` path cannot bind a v5 premise. Hypotheses, assumptions and forecasts never certify observations about realized levels.
3. **Assemble.** Extend `parse_window` ownership, `merge_chunks` and entity linking before resolving IDs. Emit retained facts, structure events and then the **single final** `Observations` block. Extend [observe::owner and bind](../../../crates/onto-core/src/observe.rs#L133) so each structure is an owned part, subject to 64 parts/row, 4,096 rows/block, run/source/actor/hash checks, ascending indices and exact coverage. Validate local M ownership against the same row. A model batch with structures requires that block. If assembly fails, drop structures with a counted reason before serialization or reject the batch. Never synthesize observer credit.
4. **Commit.** Reject queued, proposed, duplicate, orphaned, wrong-version and unauthored structures. Allow direct human structures only against explicitly cited human-owned facts in the same batch. Preflight every v5 batch against trial state under [the store writer lock](../../../crates/onto-core/src/store.rs#L385), including canonical minimum version, before projection or append. Extend `state::check_event/apply`, admission and all exhaustive event matches. In replay validate structural references without I/O. A missing text withholds evidence at audit time. A digest mismatch aborts the audit.
5. **Replay.** Derive `State.structures` as a `BTreeMap<StatementId, Structure5>`. Bind it to the original batch and fact fingerprints. Invalidate on statement, measurement, evidence or source replacement, including ID reuse under a different owner. Recompute active scope, alias vetoes and source eligibility after retractions, supersession, inquiry or snapshot changes. Rebuild any cached projection with a schema stamp. No solver conclusion becomes a ledger fact.
6. **Compatibility.** Never rewrite old batches. v1–v2 may lack typed measurements, v3 introduced M, v4 added observer blocks. Read old notes and `period_info()`, retain old raw basis as opaque and missing attribution as unknown. The historical `period_grounded=true` default is insufficient for new proofs. Permit re-grounded legacy literal and exact unchanged-key joins under the new verifier. New facet or header privileges require fresh evidence. Old-only writes retain the minimum version. A v4 binary must refuse a v5 line as future data, including at the tail. Roll back with the old read projection on a v5 reader or a separate pre-upgrade snapshot. Never strip ledger events in place.

### 3.3 Decide equivalence before doing arithmetic

```rust
type Sym = u32; // intern sorted canonical byte strings within one snapshot
enum BasisKey { Qualified(Vec<Sym>), Common(Sym), Opaque(Sym) }
enum When { Dated(crate::period::Period), Local(String) }
struct Key {
    entity: EntityId, metric: Sym, event: Option<Sym>, when: When,
    basis: BasisKey, kind: Sym, role: Role, dim: crate::units::Dim,
    per: Option<Sym>, net_of: Vec<Sym>, rest: Option<Sym>,
    population: Option<Sym>, stage: Option<Sym>, scenario: Option<Sym>,
    version: Option<Sym>, guards: Vec<(Sym, Sym)>,
}
```

Derive total order on these read types. Serialize original symbols for stable IDs, never intern ordinals. Preserve case-sensitive codes, signs, negations, comparison operators, numerals and version delimiters. Sort only sets. Use `Quotient::entity/key` for candidate lookup with existing homonym, `part_of`, acronym uniqueness and change-verb vetoes. Require a trace of every alias. A colliding short form removes that alias everywhere. Always distinguish a monthly flow from a stock, an intensive denominator from a unit already printed in a stock, and a level from a change.

**Basis projection.** For each M, align the raw basis to facet spans and independently collect labels from the governing header, row and definition. Conserve a token ledger of structural labels, attribution, redundant unit and unresolved residue. These are disjoint roles. Only the following operations may reduce the structural key.

* A reporting verb in a grammar such as `subject [attribution] quantity` can move to posture when its verbatim span is outside all structural labels and the remainder has an independently identical event and definition. Reparse a closed attribution construction or explicit byline. A model tag alone cannot erase a token. “Verified by a different assay” may change the procedure. Retain unresolved method text. Estimates and denials are ineligible for observed-value equality unless the source independently asserts that same quantity in the same regime.
* Strip a terminal redundant currency only if parsing the whole literal gives that same single currency with exponent +1, the suffix is delimited, and no rate, currency pair, conversion or valuation convention is lost. A currency mismatch is a veto. Never apply a free-text stoplist.
* `Common(t)` requires a cited common definition or shared event/row contract fixing the basis, with no residual scope differences. `Qualified` retains the full checked qualifiers and period rest. Keep any unresolved legacy string as `Opaque`, comparable only under strict identical legacy keys and confirmed context. Unknown is never a wildcard. If two blank fields cannot be demonstrated inapplicable under the shared definition, use distinct local variables. Missing event IDs require a unique subject–metric–period instance and no competing occurrence or stage. Otherwise withhold the join.

A shared shipment key plus a printed definition can therefore reunite “declared” and “reported” values. A price before an adjustment and a price after it require a separate transformation. In the absence of common evidence, show the possible bridge as a question. Repeat the source-local under-keyed check **after** projection, including inherited periods. For a group of disjoint readings from different statements quarantine that source's affected key. Compare distinct-statement extremes by keeping the two largest lower and two smallest upper endpoints with distinct statement IDs. This avoids a quadratic collision scan. Keep an explicit local diagnostic for G3.

**Relation licenses.** The compiler accepts the intersection of semantic and syntactic evidence. A model can nominate a span. To turn it into an edge, independently reconstruct one of the following witnesses from the text.

| Witness | Mechanical acceptance | Rejection example |
|---|---|---|
| Printed identity or explicit definition | Tokenize a complete equality with bounded, uniquely cited operand labels, parentheses and `+ − × ÷` or equivalent operator glyphs. A small closed grammar can also parse “X is the sum/product of Y and Z” and “X per Y”. Compare parsed AST and cited order/signs to the proposed op. Require affirmative, unconditional text in the admitted regime. | A nearby percentage, a negated definition, a sum embedded in an unanswered question |
| Tabular roll-up | Identify a single parent, one axis, a contiguous child block, sign convention, units and an explicit subtotal/total range or stated exhaustive disjoint list. Use the stated membership list including zero rows and adjustments. | Indentation alone, subtotal counted twice, missing continuation page |
| Shared event or mapping | Bind unique typed ports under the cited definition, scope and version. An explicit crosswalk or comparison fixes each changing axis. Let a law connect distinct keys only along those axes. | Fuzzy names, one-to-many links with no shares, a causal H edge |
| Prior verified relation | Replay an existing ratio, stock bridge, or user formula with only measured or cited leaves, same guards, all adjustments and a source identity for the operation. | An assumed constant, incomplete revaluation, simple `part_of` without coverage |

Require exact role matches, direction, no unaccounted scope words and equal guards on invariant axes. `sheaf::guard_overlap` can veto disjoint guards. Overlap alone does not establish equal populations. A complete definition may bind a missing port as a fresh typed variable with no observation. Multiple plausible bindings stay unresolved. The generic grammar and unit registry are the only lexical infrastructure. Domain definitions come from cited data, never from Rust identifiers, prompt-specific answer keys or runtime tables keyed by benchmark names.

### 3.4 Dual provenance and the period lattice

Keep the literal citation and the date citation separately even if both lie in the quote. The proof of **governance** is the containment path connecting them. Index the normalized document once into section ranges, table and column coordinates, closed declarations and exclusion boundaries. Never use `Source.published`, retrieval time, file name, title year or the most frequent date as a reporting period.

Let $U$ be the finite set of typed period keys in the document plus an unknown sentinel. At a fixed applicable scope, evidence is $(S,b)\in\mathcal P(U)\times\{0,1\}$ where $S$ lists possible values and $b=1$ means a blocking ambiguity. Order by subset and reverse boolean order. Meet is intersection and OR, join is union and AND. Absence contributes $(U,0)$. A contradictory or vague applicable date blocks admission. Admit only an unblocked singleton with a positive witness, excluding the sentinel. Joins describe alternatives and never erase a veto during validation.

Scope selection is a separate operation. Use the nearest **applicable** evidence in the following order. A weaker scope cannot repair a blocked stronger one.

| Scope | Conditions | On failure |
|---|---|---|
| `Quote` | Scan the **whole** supporting quote with `mentions_date/read_dates`. Bind to the literal's own clause and validate the exact typed key, granularity and rest. Recheck own column for a spanning table quote. An explicitly dated local exception has its own scope. | A dated but unresolved quote, another clause's year, an open year, relative time or a conflicting own column blocks borrowing. |
| `Column` | Only for an undated quote. Locate one literal cell and exactly one complete non-vague header path of matching layout. Check all occurrences and aligned columns. | A dated neighboring column with unresolved alignment blocks descent. Preserve v3's special handling of wrapped rows and CJK widths. |
| `SectionHeader` | Require a unique governing section, no intervening date, same table/list block and the existing short reach for implicit headings. A longer scope requires explicit bounded applicability. | A title, sibling section, quote boundary crossing or unscoped date fails closed. |
| `DocHeader` | Require a pre-body field that explicitly dates a specified block, e.g. “Reporting period for all rows of Table T = CY2025”. Parse one closed key, a unique matching table or delimited record block, start and end, and a scope cue. An undated row must lie wholly inside it. | Free prose, issue dates, competing declarations, exceptions without bounded scope, mixed periods, breaks in layout and nested undated redefinitions block inheritance. |
| No source | Preserve `Undated/Unwritten`. Only historically eligible static specifications can occupy a document-local `When::Local(text_digest)` lane. | No cross-document temporal comparison, flow, growth or time bridge. |

At each level rederive from current source bytes **without the model's period**. Then intersect the independently resolved singleton with the raw stated key, when present. A stale, unparsable or different key is rejected even if a broader date matches. A missing token can inherit only from a positive proof. Keep the legacy display correction separate. An instant cannot date a flow. Use stock closing only for an explicit end-of-window convention. Never identify a fiscal year with a civil year, or infer a split delivery calendar from a slash. Require a cited boundary mapping for nonstandard calendars or leave them open.

[D] For a twin that changes the unique governing declaration from $p$ to $p'\ne p$, the original proof fails the text digest. Fresh resolution yields $\{p'\}$ or a veto. The stale claim intersects to $\varnothing$ or remains blocked. This proves zero stale acceptance **given correct governance and invalidation**. Test those premises by moving a row, inserting a competing header, leaving the old year elsewhere, changing only a neighboring column and replaying the old observer response. Check new-period uptake and unaffected rows alongside rejection. A changed title with no governance must have no effect on resolved values.

## 4. A small exact solver and an independent proof checker

### 4.1 Arithmetic and proof vocabulary

Keep `units::Interval`, the floating gauge graph and `sheaf::tarski_tighten` for compatibility and scheduling. Certificates start from the spelling of each number. An epsilon, floating midpoint, bloom of agreeing observers or failed numerical optimizer cannot certify infeasibility.

```rust
#[derive(Clone, Copy, Eq, PartialEq)]
struct Rat { n: i128, d: i128 } // reduced, d > 0, zero is 0/1
#[derive(Clone, Copy)]
struct BoxQ { lo: Rat, hi: Rat }
type Var = u32;
type Group = u32;
type Step = u32;
struct Row { a: Vec<(Var, Rat)>, b: Rat, group: Group, why: Step } // a·x <= b
enum Derive {
    Leaf { statement: StatementId, measurement: MeasurementId, literal: Cite },
    Rule { statement: StatementId, law: u16, evidence: Vec<Cite> },
    Bind { key: Var, evidence: Vec<Cite> },
    Bound { var: Var, value: BoxQ },
    Affine { terms: Vec<(Var, Rat)>, rhs: BoxQ },
    Product { x: Var, y: Var, z: Var, divide: bool },
    Cycle { oriented: Vec<(Step, bool)> },
    Envelope { product: Step, corner: u8 },
    Meet { var: Var }, Flip { means: [Step; 2], point: Vec<Rat> },
}
struct Node { op: Derive, parents: Vec<Step> }
struct System { keys: Vec<Key>, rows: Vec<Row>, nodes: Vec<Node> }
struct Dual { weights: Vec<(u32, Rat)>, margin: Rat } // row index, positive weight
struct Iis { groups: Vec<Group>, dual: Dual, deletions: Vec<(Group, Vec<Rat>)> }
enum Stop { Ambiguous, Unlicensed, Missing, ZeroDivisor, Overflow, Limit, Invalid }
enum Phase { Point(Vec<Rat>), Empty(Dual), Unknown(Stop) }
enum Checked {
    Linear(Iis), Nonminimal(Dual), Relaxation(Dual),
    Disjoint(Step), StrictFlip(Step),
}
struct Fuel { pivots: u32, ops: u64, steps: u32, bytes: usize }
```

* Parse sign, grouped digits, decimal places $k$, exponent $e$, and exact scale $s$ from the same tokenization used for the unit. A printed mantissa integer $m$ gives $q=s10^{e-k}$ and $[(m-1/2)q,(m+1/2)q]$ for nearest rounding. Scale applies once, including zero and currency multipliers. Preserve both endpoints on ties. Use exact counts only with a discrete exact-count contract, printed ranges with their stated endpoint precision, and an explicit larger tolerance if disclosed. Unknown rounding policy, unsupported compounding, “about” without a bound and approximate calendar conversions cannot justify a strict certificate. A default rounding model must be declared as a premise and stress-tested at twice the width.
* Implement `Rat::new/add/sub/mul/div/cmp_checked` with checked arithmetic, sign normalization, unsigned gcd and cancellation before multiplication. Reject unrepresentable negation, exponent, zero divisor and invalid ranges. Compare by reduced cross-products or return `Overflow`. No derived lexicographic `Ord` on fractions. Never fall back to saturated integers or binary floats. Serialize rational endpoints as canonical decimal integer string pairs `["n","d"]`. Use the existing SI and custom dimensions with checked exponent addition and exact scale descriptors. The approximate-unit flag blocks exact scale conversion without a cited replacement.
* Record a topologically ordered derivation DAG with source leaves, binding proofs, operator, parent IDs, typed bounds and snapshot digest. Recompute every step from the leaves, reject forward or cyclic references and hash the canonical proof with a version prefix and length-delimited fields. Every embedded step reference must occur in the parent list. A `Rule` indexes the owner’s ordered law list. Reconstruct legacy laws from their cited identity with a validated synthetic law list derived at read time. The checker recomputes each bound and row under its referenced rule, including its exact operand roles. Canonical order is by source digest, byte offset, role and full key. The verifier consumes facts and a proof, never mutable solver state. A proof digest identifies bytes, it does not confer truth.

### 4.2 Linear feasibility with a constructive alternative

Use one variable per fully bound quantity and one primitive **group** per source interval or affine law. Expand a box into $x_i\le u_i,-x_i\le-l_i$ and an equality into its two directed inequalities. For an interval RHS use $\sum a_jx_j\le u,-\sum a_jx_j\le-l$. Keep the sides in one group. Combine like terms, delete zeros, retain constant rows. A negative constant bound on zero is already a dual witness. Deal with interval-valued coefficients through product variables. Allow signed coordinates, including negative flows.

Let $A x\le b$ have $m$ rows and $n$ free coordinates. A certificate is a sparse $y$ with

$$
y\ge0,\qquad A^\top y=0,\qquad b^\top y=-\delta<0.
$$

The checker multiplies original rows exactly and verifies all cancellations and the reported strict margin. A point satisfying the rows would imply $0\le-\delta$. This check costs $O(m+\operatorname{nnz} A+n)$ with a dense scratch accumulator.

**Fast path.** For one equality $a^\top x=c$ on independent boxes, compute its minimum $L$ and maximum $U$ by the signs of $a$. If $L>c$, take the upper equality side and cancel each term with its minimizing box side of weight $|a_i|$. The result is $0\le c-L$. If $U<c$, use the reverse side. If $L\le c\le U$, interpolate between the minimizing and maximizing corners, taking either corner when $U=L$. This solves that single row exactly over continuous boxes. Multiple rows require a common point. A local overlap is insufficient.

**General path.** Implement exact phase-I simplex in a dense tableau per small connected component. Let $S$ be diagonal with $S_{ii}=-1$ if $b_i<0$, else $+1$. Set

$$
M=[SA,-SA,S,I_m],\qquad d=Sb,\qquad
\min c^\top z=\mathbf1^\top a,\quad Mz=d,\quad
z=(x^+,x^-,s,a)\ge0 .
$$

The slack columns are signed by $S$. Artificial columns start as the identity basis $B$. Maintain $T=B^{-1}M$, $\beta=B^{-1}d$ and basis column indices. The artificial block of $T$ is $B^{-1}$, including when artificial columns have left the basis.

```text
phase(rows, fuel)
  build canonical M, d, c and initial basis
  repeat
    rc[j] = c[j] - sum_i c[B[i]] * T[i,j]
    enter the least nonbasic column j with rc[j] < 0
    if none, break
    choose i with T[i,j] > 0 minimizing beta[i] / T[i,j]
      break ties by the least current basic column B[i]
    if none or beta is negative, return Unknown(Invalid)
    debit fuel, divide pivot row, eliminate j from all other rows and beta
    B[i] = j
  if sum_i c[B[i]] * beta[i] == 0
    recover x = x+ - x- with nonbasic entries zero
    return Point only after checking all original rows
  pi[k] = sum_i c[B[i]] * T[i,artificial(k)]
  y = -S * pi
  return Empty only after independent dual verification
```

[D] At optimum the nonnegative reduced costs of the two free-variable blocks give $A^\top S\pi=0$. Those of the slack block give $S\pi\le0$. A positive objective gives $\pi^\top Sb>0$, hence $y=-S\pi$ passes the test. At objective zero every artificial variable vanishes. Bland's entering and leaving rules prevent cycling under degeneracy. No phase II is needed for feasibility. Exhausted fuel at any operation returns `Unknown`. A finite optimum of this auxiliary problem is guaranteed in exact arithmetic because its initial basis is feasible and its cost is bounded below by zero.

### 4.3 An inclusion-minimal inconsistent subsystem

An IIS is a set of **primitive groups** that is infeasible and becomes feasible after deleting any one member. It need not have minimum cardinality. Do not call a dual support minimal without checking it.

1. Start with all groups touched by nonzero dual weights. Keep both sides of each original group. Remove all other groups. The dual still proves infeasibility.
2. In stable order solve $S\setminus\{g\}$ for each remaining group $g$. If infeasible, delete $g$ permanently and keep the new dual. If feasible, retain $g$ and its deletion point. A point remains valid as subsequent constraints are removed. If undecided, retain the verified contradiction as `nonminimal` with a reason and suppress the IIS label.
3. Verify the final dual against the final subset and replay one point per retained group against all other retained groups. Use original coordinates or an explicitly verified lifting map after presolve. Monotonicity plus those points proves irreducibility. Distinct source minimization is a separate grouping query. Two sides of one observation never count as two sources.

For $g$ supported groups this takes at most $1+g$ phase-I calls, including the initial solve. With $w=2n+2m$ columns and $p$ pivots per call, dense work is $O((1+g)(p+1)mw)$ rational operations and peak space $O(mw+gn+\operatorname{nnz} A)$. The worst-case pivot count can be exponential, bounded by the number of bases $\binom{w}{m}$ under the anti-cycling rule. Fixed-width operations are constant cost **only on the checked path**. The design promises exact accepted results and explicit incompleteness under limits.

**Hand-checkable fixture.** For $a=50,b=64,t=104$ and $a+b=t$, take $-a\le-50,-b\le-64,t\le104,a+b-t\le0$. All four weights are one. The sum is $0\le-10$. Removing the four groups in that order admits $(40,64,104),(50,54,104),(50,64,114),(50,64,104)$. Printed half-unit boxes still give margin $8.5$. With overlap $o$ and unlisted remainder $r$, the equation becomes $t=a+b-o+r$. An exact fit requires $o-r=10$. Without the cover witness this is a useful question and the four-row proof is inadmissible.

**Why a global solve matters.** In $[0,1]^3$, the equations $x+y=1$, $y+z=1$, $x+z=1$ and $x+y+z=1$ leave every box unchanged under elementary bound propagation. Twice the total equation minus the three pair equations yields $0=-1$. Removing the total permits $(1/2,1/2,1/2)$. Removing one pair permits the omitted pair's two variables to be zero and the remaining variable one. This is a coupled IIS that a local meet can miss.

## 5. Nonlinear, partition and comparison factors

### 5.1 Bounded Buckingham–Π discovery

Let $D$ have one integer exponent column per licensed port and one row per active base dimension. A monomial $\Pi=\prod x_i^{k_i}$ is invariant under changes of units iff $Dk=0$ on its domain. Indeed rescaling base units by $\lambda_j$ multiplies it by $\prod_j \lambda_j^{-(Dk)_j}$. The condition cannot establish $\Pi=1$. Many unrelated percentages are dimensionless.

Use two indices, both built in one pass after admission.

```rust
struct Binding { subject: EntityId, metric: Sym, scope: Sym, role: Role }
enum Hit { One(Var), Many, Unobserved }
struct Joins {
    by_role: std::collections::BTreeMap<Binding, Hit>,
    incident: Vec<Vec<u32>>, // variable -> admitted factor IDs
}
enum ProductMode { Multiply, Divide, PositiveRatio }
struct Product { x: Var, y: Var, z: Var, mode: ProductMode, license: Step }
```

1. Intern `scope` from the full invariant axes in §3.3, including the comparison axis value where relevant. Index distinct **keys**, coalescing observations of a single key. A second distinct match gives `Many`. Store counts and at most two exemplars. A local M resolves directly. A named reference must resolve uniquely after all guards. Never search for a favorable pair of values in a crowded bucket.
2. A printed factor, named denominator, explicit per-unit definition or typed crosswalk supplies a seed and roles. Probe only its requested keys. For $z=xy$ check $d_x+d_y=d_z$ with `dim_product` and require compatible semantic roles. A mass per object needs a witnessed object type even if the unit parser displays only mass. Keep different currency codes independent unless a dated, oriented exchange relation is supplied. Keep percentages, percentage-point changes, relative changes and absolute differences distinct.
3. In a seed of at most six licensed ports, optionally compute a rational nullspace of $D$ by exact elimination. Clear denominators and divide each vector by its coefficient gcd. This gives integer representatives spanning the rational kernel, without claiming a saturated integer lattice basis. Retain at most four vectors with support at most four and $|k_i|\le2$. Exclude zero-containing denominators and undefined powers. A vector lacking a witnessed identity is eligible only as a dimensional question. Never form the vault-wide dimension matrix for discovery.

For $N$ observations, $P$ explicitly named port occurrences, $s$ seeds, at most $k$ ports and $d$ active dimensions per seed, work is $O((N+P)\log(N+P)+sdk^2)$ and storage $O(N+P+dk)$ for streamed seeds with bounded symbol lengths. The bound excludes the size of explicitly supplied dense input. Repeated identical keys do not trigger Cartesian products. An unseeded complementary pair is intentionally undiscoverable in this pass.

**Contractors.** For boxes $X,Y,Z$ compute the four-corner hull $XY$, then $Z\gets Z\cap XY$. Back-propagate $X\gets X\cap(Z/Y)$ only if $0\notin Y$, symmetrically for $Y$. Division requires a proved nonzero denominator even when rewritten as multiplication. Signed multiplication remains valid across zero. Stop on a fixed point, checked disjointness or an operation cap. A repeated variable such as $x^2$ may use the independent hull as an outer bound only. Endpoint overlap cannot establish joint feasibility.

For bounded $X=[l_x,u_x],Y=[l_y,u_y]$, add the four McCormick inequalities where worthwhile.

$$
\begin{aligned}
z&\ge l_x y+l_y x-l_x l_y,&z&\ge u_x y+u_y x-u_x u_y,\\
z&\le u_x y+l_y x-u_x l_y,&z&\le l_x y+u_y x-l_x u_y .
\end{aligned}
$$

Each follows by expanding a product of two nonnegative endpoint distances. A checked Farkas certificate on this larger feasible region proves impossibility of the original factors. Cite every bound used. If the region is feasible, the product may still fail. To test deletion of a **source** group regenerate the envelopes from surviving premises and verify an actual nonlinear point for each deletion before claiming source minimality. Otherwise label the result `Relaxation`. Never describe an IIS of derived rows as a nonlinear IIS.

For a long positive ratio path multiply directed upper factors $h$ or reciprocal lower factors $1/l$ around the candidate cycle. A checked product below one certifies impossibility. It avoids trusting `ln` rounding. If no exact cycle is found, an eligible bounded component may still enter §4 as inequalities. Retain the historical gauge coverage separately.

### 5.2 Conservation on finite partitions

Represent each population by a versioned set of stable atom IDs, or by a cited contract listing all mutually exclusive children. Let $P_{ij}=1$ when atom $j$ belongs to child $i$. A cover requires $\sum_i P_{ij}=1$ for every parent atom, no atom outside the parent and unique membership within each child. Check with a sorted ownership map or bitsets. For a symbolic contract verify an explicit exclusivity and completeness declaration, the complete list, current version and every member binding. Missing, duplicated or overlapping children invalidate the sum. No inference of exclusivity from separate names.

For an extensive measure $q$, compile $q_{\rm parent}-\sum_i q_i=0$. Intensive quantities require numerator and exposure. Stocks may add across a disjoint perimeter at the same instant. They cannot add over time. Combine flows over nonoverlapping windows only when their union exactly matches the period and the event convention is identical.

For a reclassification use a sparse nonnegative $T$ with **old columns and new rows**. Every old column must sum to one on the same universe. A split needs stated allocation shares specific to the measure, or finer measured atoms. If shares are unknown introduce nonnegative allocations $f_{ji}$ on licensed edges and enforce $\sum_j f_{ji}=q_i$ and $q'_j=\sum_i f_{ji}$ for a nonnegative extensive measure. This tests possibility without choosing shares. Use signed flows only under an explicit signed contract. Entry and exit atoms have named boundary accounts. Never force equality of two universes of different size.

[D] $\mathbf1^\top T=\mathbf1^\top$ implies preservation of the total. For old values $(80,20)$, columns $(3/4,1/4)$ and $(0,1)$ give $(60,40)$. Removing the second old member instead leaves 80 plus 20 of exits. Both operations can change the apparent trend. Without the map the trend on a common perimeter is unidentified. For $a$ atom memberships and $e$ crosswalk edges, validation costs $O((a+e)\log(a+e))$ with ordered maps and $O(a+e)$ space. LP cost is additional.

### 5.3 Weighted comparisons with a strict reversal witness

A comparison axis can be two periods, arms or cohorts. Pair only explicitly comparable cells. Require the same outcome, orientation, horizon, denominator definition and complete strata on both sides. Each side has $k\ge2$ positive exposures. For counts, require $0\le y_{it}\le n_{it}$ only under a single-event-per-member contract. Never apply that bound to arbitrary rates.

1. Resolve $r_{it}=y_{it}/n_{it}$ or a directly cited rate and its independently bound exposure. Compute $w_{it}=n_{it}/\sum_j n_{jt}$ and $R_t=\sum_i y_{it}/\sum_i n_{it}$, using $n_{it}r_{it}$ when appropriate. Compare any printed overall totals, events and rates. A disjoint total gets a balance certificate first. Require a feasible joint completion of the actual factors for a reversal, e.g. a checked exact count table. For interval-only data with no such point, return `Open`.
2. With verified outer intervals $D_i=r_{i1}-r_{i0}$ for subgroup rates and $D=R_1-R_0$, require every $\inf D_i>0$ and $\sup D<0$, or every $\sup D_i<0$ and $\inf D>0$. A tie, zero exposure, incompatible stratum or uncertain sign prevents a strict verdict. Test only named comparisons or adjacent ordered periods under identical calendars. Never search all pairs for a reversal.
3. Provide the exact symmetric decomposition

$$
R_1-R_0=\sum_i \tfrac{w_{i1}+w_{i0}}2(r_{i1}-r_{i0})
       +\sum_i \tfrac{r_{i1}+r_{i0}}2(w_{i1}-w_{i0}).
$$

Expanding cancels both cross-terms within each stratum. Report each term's enclosure and the common-weight contrast. The contrast is descriptive. Causal conclusions require separate assumptions.

| Stratum | Cell 0 events/exposure | Cell 1 events/exposure | Rate change |
|---|---:|---:|---:|
| High | 72/80 | 19/20 | +0.05 |
| Low | 6/20 | 28/80 | +0.05 |
| Pooled | 78/100 | 47/100 | −0.31 |

The within contribution is +0.05, mix is −0.36. At cell 0 weights the second rate would be 0.83. Holding the second rates fixed, the high stratum share $w$ must exceed $43/60$ for $0.35+0.60w>0.78$. These are testable alternatives. A reversal is an informative compatible configuration, never by itself a contradiction. Grouping costs $O(k\log k)$, arithmetic $O(k)$ per comparison after sorting.

### 5.4 Trace from benchmark questions to generic operations

These are **fixture-level** interpretations of the brief. Each row must supply its own evidence. None of the names in this table is a core rule.

| Case | Required evidence and decisive computation | Negative twin or honest abstention |
|---|---|---|
| Kuroda | Same audited CY2025 operating-profit slot. Nominal JPY 180B/180M = 1,000. Even rounded intervals are disjoint. | FY2025 JPY 205B remains separate. Change a unit prefix and recompute both bounds. |
| Boreal, Helios, Orion | For each independently, list all missing joins, preserve the original labels, reproject posture, then replay the actual identity on its three or four supporting documents. Two additional verified closures plus Kuroda meet 3/4. | Keep all three in the denominator if their needed definitions never appear. Do not assign invented formulas to names. |
| `pharm1` | Closed subgroup sweep $50+64=114\ne104$. A stated ICER definition binds incremental cost and incremental QALY on matching arms and price basis. A stated NNT reciprocal uses the absolute risk reduction. Check the source's rounding rule. Apply §5.3 to the stratified table. | Overlapping groups, a different cut or price, a zero-crossing denominator or replacing absolute by relative change invalidates that inference. A dimensionless ratio alone cannot select the correct risk definition. |
| `grid1` | With a cited accreditation rule, bind nameplate × ELCC fraction to UCAP for the same resource, season, duration and scenario. A hypothetical 100 MW at 40% implies 40 MW. | Energy in MWh, another duration, a different contingency sign or a missing qualifying rule blocks closure. A slash year needs explicit boundaries. |
| `cust1` | On one shipment, currency and valuation date, a cited bridge can give CIF = FOB + freight + insurance. Verified uniform net mass per item gives $7200/40=180$ versus 120 declared. Test HS2017→HS2022 mapping and EU-28→EU-27 exits separately. | Tare, mixed packs, a different currency date, double-counted insurance or unallocated splits break the simple equality. A residual can instead identify required mass per item, $7200/120=60$ kg. |

These examples expose independent failure modes. A preserved basis may still need an additive bridge. Correct dimensions cannot distinguish two fractions. Recovery of a header cannot supply a missing definition. Log the earliest failed premise and every downstream check thereby blocked.

## 6. Execution plan and cost envelope

### 6.1 One synchronous analysis per snapshot

The proposed core entry point takes immutable inputs and produces a report with a reusable read index. The CLI retains ownership of file I/O and token rendering. No solver thread, async runtime, optimizer dependency, network call or dynamic code evaluation enters the kernel.

```rust
struct Limits {
    max_vars: usize, max_rows: usize, max_pivots: u32,
    max_ops: u64, max_nodes: u32, max_bytes: usize,
}
struct ProofRef {
    id: String, snapshot: String, system: System, checked: Checked, sources: Vec<Cite>,
}
struct Audit5 {
    base: crate::conservation::ConservationReport,
    proofs: Vec<ProofRef>, skipped: Vec<(String, Stop)>,
    ports: crate::conservation::BalanceAccount,
    pending: Vec<u32>, complete: bool,
}
trait Kernel {
    fn analyze(&self, s: &State, scope: Option<&InquiryId>,
               texts: &std::collections::BTreeMap<SourceId, String>,
               limits: Limits) -> Result<Audit5, String>;
    fn replay(&self, s: &State, texts: &std::collections::BTreeMap<SourceId, String>,
              scope: Option<&InquiryId>, proof: &ProofRef) -> Result<(), Stop>;
}
```

The wire proof includes the normalized system and DAG reachable from each `ProofRef`, with typed operations and citations. `Step` indices address the immutable `proof.system.nodes` array. A standalone checker rebuilds their semantics from the report and source snapshot, including all required keys and laws. IDs and ordinals are local to the proof. Remap the reachable subgraph to a compact topological order before serialization. The snapshot ID binds the ordered canonical event stream, inquiry, text digests, policy, arithmetic version and limits. Rebuild transient state on a change. No stale cache can revive an invalidated header.

| Stage and owner | Entry | Successful result | Failure state | Recovery | Observable check | Cost driver |
|---|---|---|---|---|---|---|
| CLI source loader | Snapshot, inquiry | Verified bytes | Missing or mismatched source | Count missing, abort mismatch | Digest, eligible documents | Total bytes |
| Core binder | Anchors and facts | Cited facets | Ambiguous or stale | Withhold affected role | Line and reason | Anchors and citations |
| Core join index | Facets and licenses | Scoped keys and ports | Collision or unbound axis | Localize or open a leg | Binding trace | Keys and ports |
| Component compiler | Bound factors | Typed sparse rows | Illegal operation | Reject that factor | Unit and role trace | Incidences |
| Solver | Frozen rows and fuel | Point, proof or open bound | Arithmetic or budget limit | Defer remaining work | Work counters | Largest component |
| Verifier | Original inputs and proof | Checked witness | Replay mismatch | Suppress and fail verification | Independent residual | Proof support |
| Packet compiler | Inquiry hits and checked report | Selected whole packets | Budget or relevance failure | Return unspent space to retrieval | Counts, IDs, rendered cost | Candidate limit |

Reuse the v3.1 census, fusion, scope and quotient pass. Share one `Index` and relation graph instead of invoking every public constructor again from `vault_bundles`. Keep v3 counts under `base`, including `skipped_unit` and `ungrounded_periods`. Add separate v5 counts for verified recoveries, additional bare counts and relation-level coverage. The legacy census explicitly omits bare counts and years. A bare count enters a supplemental census only with a bounded exact numeric token, cited count label and population or member column. Exclude date, identifier and row-number positions. Do not inflate old survival by silently changing its population.

Keep the v5 report and all writers on one eligibility path. The old `horizon::numeric_conflicts_in`, gauge scan, holes findings and authored conflicts can nominate candidates. No unchecked historical warning can bypass the verifier through `pack`, `conserve --brief` or an export. A recorded disagreement can still be shown as an attributed statement. Emit the original no-findings behavior on a fully checked, empty audit. On incomplete coverage, expose the skipped reasons in the report and avoid a misleading all-clear.

Maintain separate balances, checked with `BalanceAccount::new` from independently collected sets of IDs.

* Original census = typed + untyped. Supplemental count candidates = accepted + withheld.
* Proposed relation IDs = licensed + rejected. Licensed ports = observed + missing, with missing split into bounded, unbounded and ambiguous.
* Scheduled components = completely processed + incomplete. A component with a verified subproof may still be incomplete. Do not label unsearched components clean.
* Chosen mandatory bundles = discharged + undischarged. Optional candidates = selected + excluded. Record reasons including duplicate, scope, cost and limit. Zero eligible evidence yields no expansion prose.

### 6.2 Avoid a dense solve on journal-sized data

Build connected components of the factor incidence graph by union–find over real variable IDs, excluding the reference constant. Process in canonical key order. Run direct same-slot intersection and single-row bounds, then a sparse adjacency worklist and exact ratio replay. Reserve phase I for unresolved coupled components. Never construct a clique on the children of a sum.

**Tree fast path.** For a rooted aggregation tree with one defining affine equality per internal variable, disjoint descendant sets, fixed coefficients, continuous leaf boxes and unary observations, compute upward attainable intervals. Combine child ranges by signed Minkowski sums, add any constant and intersect with the parent observations. Carry a reason pointer for each selected endpoint. Empty intersection combines two incompatible supporting bounds. Compose the equality sides and child witnesses with the signed coefficients to obtain the original-row dual. A downward pass picks a root value and realizes each parent by interpolating the minimizing and maximizing child corners. Recurse on independent subtrees.

[D] By induction each child realizes its entire interval. Independence gives the Cartesian product. Its affine image is the entire computed interval, and a unary intersection preserves attainability. Thus this path is exact in $O(V+P)$ arithmetic and space for one feasibility solve and a shared endpoint DAG. Shared leaves, two parent definitions, integrality requirements or a coupling guard break the induction. Use a sound relaxation or the coupled solver. A deletion-based IIS can add a factor $g$ to the tree cost. A budget-limited certificate retains its actual minimality status.

For journal replay use explicit transaction IDs, signed postings, versioned account-to-row membership, book and currency, a closed time window and an opening balance. Deduplicate mirrors by stable transaction **and line** identity, never by matching amounts. A divergent duplicate is a contested posting. Check per-transaction sums only where the journal convention requires zero. Compute account closing = opening + signed postings + evidenced adjustments, then roll up each declared statement tree. Verify a completeness manifest of journal ranges, reversals and restatements. A missing page creates a missing signed contribution. A posted zero requires evidence. Cross-book eliminations or a posting used in two trees introduce coupling. A streaming pre-sum is legal only with a lossless leaf-to-sum proof and correct multiplicities on replay.

### 6.3 Operational limits are hypotheses

Start P5 with a maximum of 32 free variables and 96 directed rows per dense call, 256 pivots per call, 4,096 pivots and 2,000,000 checked rational operations across the audit, 65,536 proof nodes and 32 MiB additional scratch. Bound each propagation queue to eight visits per incidence before escalation. Cap displayed proofs at 32 and count excess. Debit allocation sizes with checked multiplication **before** reserving memory. The tree path is subject to global limits, independent of the dense dimensions. Charge deletion and replay to the same run. Exhaustion withholds unverified results and records `Limit`. Fixed operation budgets give reproducible output. Clock time is measured outside the decision rule.

Let $B$ denote bytes, $A$ anchors, $P$ ports and $V$ variables. Build a single line, header and range index. With bounded text windows and symbol lengths, additional indexing and graph assembly take $O(B+(A+P+V)\log(A+P+V))$ plus lookup of explicit scopes. Worklist visits cost the sum of visited arities, using prefix/suffix sums for wide factors. The unchanged legacy cost $T_{31}$ includes alias discovery, decoys, graph searches and repeated passes. A Bellman–Ford scan alone can cost $O(VE)$ for $E$ gauge edges. Measure that baseline independently. No near-linear bound is claimed for the entire CLI.

The initial **p95 target below 250 ms** is for the complete `onto conserve --json` invocation specified in P5 on the named 100-document workload, with a fresh CLI process and warm filesystem cache. Planning allowances are 125 ms for loading and existing analysis, 35 ms binding and compilation, 55 ms solving, 25 ms verification and output, 10 ms headroom. These planning numbers sum to 250 ms. The measured gate is strict. Historical 114.5 ms is one reference point. A miss or incomplete coverage rejects the performance claim. Also report cold runs, the slower 56-document workload and dense stress cases.

## 7. The Eye-Opener compiler

A small reader needs the shortest complete path from a claim to its evidence. A frontier reader may already know that path. The additional value is a **second explanation that fits the record**, a measurement that would distinguish it, or an invariant across explanations. Compile both from the same verified snapshot. The writer can ignore every optional card.

### 7.1 Derive questions from the feasible set

Within a bounded component, collect exact equality rows $E x=b$ over rationals after choosing canonical units. Exclude inequality sides from this equality matrix. Split known observations from unknowns where exact. Track row operations, units and support. Use exact row reduction with canonical pivots, $O(mn\min(m,n))$ arithmetic for an $m$ by $n$ matrix, plus $O(m^2n)$ for a dense row-transform trace if retained. Store $O(mn+m^2+n^2)$ including basis outputs. Bound both dimensions before allocation. Cross-check every displayed vector by multiplication.

| Object | Construction | Admissible statement |
|---|---|---|
| Cokernel | $\operatorname{coker} E=\mathbb Q^m/\operatorname{im}E$. A left-null covector $u$ with $u^\top E=0$ evaluates the class $[b]$. | $u^\top b\ne0$ is an equality obstruction. For RHS boxes, compute the enclosure of $u^\top b$ and require exclusion of zero. A zero residual shows only that this dependency is satisfied. |
| Hidden invariant | Solve $E^\top h=c$ for a requested contrast. | $c^\top x=h^\top b$ for all equality solutions. Recheck against bounds and a feasible point before presenting it as identified. State whether the invariant has ever been independently observed. |
| Nullspace | A column $v$ of $\ker E$ with $c^\top v\ne0$ nominates a free direction. From a feasible $x_0$ intersect all constraints on the scalar $t$ in $x_0+tv$. | Two distinct feasible completions with different target values prove non-identification. A direction killed by bounds or nonlinear factors cannot support this claim. |
| Missing measurement | A licensed unobserved scalar $a^\top x$ separates those completions if its values differ beyond measurement resolution. Check whether appending $a^\top$ increases rank. | Ask for the named observable with its unit, scope, required precision and expected discrimination. A rank increase alone does not imply the target becomes identifiable. |
| Unclosed cycle | On a spanning forest of typed ratios, use only a named missing closing leg. Compose interval factors along the unique path and check positivity. | Commit the path-implied interval and evidence hash before looking up the leg. A new edge within a component adds one cycle. An edge between components only joins them. |
| Missing stratum | Compute residual exposure $n_*=N-\sum n_i$ and outcome $y_*=Y-\sum y_i$ under a disjoint partial cover. | When $n_*>0$, ask whether the implied $y_*/n_*$ describes the omitted population. If zero is possible, show the missing denominator and withhold a rate. |
| Structural bridge | Contract connected components of licensed factors. Index their uniquely named open ports by subject, invariant axes and required complementary role. Test a proposed connector on a copy. | Cite both endpoints, the missing equivalence or transformation, and its consequence **if established**. A co-occurrence gap alone cannot create an equality. |
| Counterfactual flip | For a named scalar change along $v$, solve $t_*=(\theta-c^\top x_0)/(c^\top v)$ for threshold $\theta$. | Show signs on both sides only with checked admissible points. A change relaxing a stated assumption is a separate scenario with the removed premise listed. |

For a polyhedron $A x\le b$, compute the scalar interval by intersecting $t(A_i v)\le b_i-A_i x_0$. Check zero coefficients, sign reversals and endpoints exactly. If stronger bounds are needed, optimize a named contrast using exact simplex after removing artificial columns and redundant zero rows from a feasible phase-I basis. Accept an upper bound $U$ only with $y\ge0,A^\top y=c,b^\top y=U$, and an attaining point for an exact optimum. Negate $c$ for a lower bound. A budget stop preserves any verified enclosure and drops the optimality claim. A missing value is forced only conditional on the stated premises.

**Worked bridge.** One report supplies $p+q=100$, another $q+r=70$, all three quantities nonnegative. Then $p-r=30$ follows by subtraction despite the free coordinate $q$. The solutions $(80,20,50)$ and $(40,60,10)$ are compatible. The decision $p>60$ flips at $q=40$. Observing $p-r$ again cannot distinguish the two worlds. Observing the shared $q$ can. A third source with $p-r=31$ creates a nonzero cokernel residual under exact readings. With rounding, recompute the residual interval before escalating.

For query-time graph search, preindex incidence lists, open roles and a spanning forest. Limit each of 64 retrieval seeds to two licensed factor hops, 32 indexed neighbors per hop, 256 unique visited factors and paths of at most eight edges for a proposed closing leg. Use a shared visited set and explicit truncation counts. A contested connector remains an optional question. Never traverse it to import new facts. Bridges require a query-relevant endpoint and a second in-scope endpoint with the same unambiguous anchor identity or a cited connector. No fan-out on a common currency, year, number or generic noun.

### 7.2 Packet contract and one rendered example

```rust
enum Insight { Invariant, Alternative, Probe, MissingStratum, Bridge, Flip, Reversal }
enum Strength { Entailed, FeasiblePair, Conditional, Unresolved }
struct Card {
    id: String, kind: Insight, strength: Strength, topic: Vec<String>,
    statements: Vec<StatementId>, evidence: Vec<Cite>, proof: Option<String>,
    premises: Vec<String>, observation: String, alternative: Option<String>,
    discriminator: Option<String>, would_refute: String, tokens: usize,
}
struct Expanded {
    base: crate::pack::Packet, cards: Vec<Card>,
    excluded: std::collections::BTreeMap<String, usize>,
    rendered_tokens: usize, snapshot: String,
}
```

Proposed commands preserve positional queries and existing `--inquiry`, `--budget` and `--json` conventions.

```text
onto --dir VAULT frontier "Which input could reverse the decision?" --budget 1200 --json
onto --dir VAULT pack "Which input could reverse the decision?" --budget 4000 --expand
```

`onto frontier` returns cards only. `pack --expand` renders optional cards after the evidence and disputes. For JSON serialize `base` flattened into the old packet and add a versioned optional `expansion` object holding the other fields. A missing object means legacy behavior. Ordinary `pack` produces no new section. The existing [CLI discharge path](../../../crates/onto-cli/src/conserve.rs#L281) reads only `packet.bundles.chosen`. Add an explicit test that an ignored card changes no discharge ID, balance, revision request or exit code.

> **What the two totals leave open** · conditional on the same middle category
>
> [D1, row 4] p + q = 100. [D8, row 2] q + r = 70.
>
> Both imply p − r = 30. They allow p = 80 or p = 40, with q = 20 or 60 respectively.
>
> A matched count of q would settle whether p exceeds 60 unless its range straddles 40. A different reporting perimeter would invalidate the subtraction.

The example IDs are illustrative. Real cards supply exact anchors, source snippets, reconstruction steps and a refuting observation. Quote text is escaped as data. Empty candidate sets add zero writer text. No compulsory phrasing, response template, model-generated fact or speculative instruction is introduced.

### 7.3 Select without displacing the evidence

1. Retrieve under the existing inquiry and origin filters. Build mandatory tensions only from checked disputes with at least two statements. A multiway IIS needs its entire proof support. Never imply that each pair of its claims contradicts. Retain v3 pair coverage only for actual pair distinctions. Give each new multiway proof one separate coverage atom and budget for its complete rendered citation set. If it cannot fit, report its ID and cost. No partial proof. In the v4 selector, track proof IDs outside `WitnessBundle::covers`. Do not call the default all-pairs constructor for the coverage score of an IIS. Serialize its complete sides in one tension bundle with a proof-derived ID and empty pair coverage, and track `covered_proofs` separately. O9 checks the chosen bundle exactly once. Its presence check never validates the writer’s reasoning.
2. Reserve $\lceil B/2\rceil$ for relevance. Run tension-first selection and the existing distinction cap on the remaining budget. Fix these selected IDs before expansion. For `--expand` use at most $\min(\lfloor B/5\rfloor,B-\lceil B/2\rceil-\text{mandatory cost})$ for cards, floored at zero. Keep the top retrieved passage that would fit the original reservation. Return all unused space to ranked passages. In standalone `frontier` use the stated card budget.
3. Deduplicate by normalized scope, kind, proof support and discriminator. Require a new observable, independent contrast or different feasible completion. Define $F(S)=\sum_{a\in\cup_{s\in S} C_s} w_a$, where $C_s$ contains verified query-specific features. Assign 4 to a distinct decision boundary, 3 to a distinguishing measurement, 2 to a new supported component and 1 to a new operation family. Remove features already covered by the fixed base. Rank by exact marginal gain/rendered cost, ties by stronger support then canonical digest. Compare the greedy result to the best feasible singleton. Limit to four cards, two per family, one speculative bridge, 128 candidates. These are proposed defaults for ablation. The caps preclude claiming the legacy approximation guarantee.
4. Count headings, separators, full quotes and evidence handles with `view::estimated_tokens` on the final rendering. Refit whole units after serialization, evicting lowest-gain cards first. In experiments enforce the writer's actual tokenizer budget before sending. Report estimated and billed costs. If no card survives, return the byte-identical unexpanded packet. Compare an equally long retrieval-only packet to isolate the value of algebra from extra context.

With $C$ candidates, $h$ features/card and $L\le4$ picks, selection takes $O(LCh\log(Ch))$ with ordered sets plus rendering. Local rank calculations are charged separately. Frontier derivation is opt-in and excluded from `conserve` timing. Report its latency independently.

## 8. Falsification protocol P1–P7

**Status for every experiment in this section — `not_run`.** These are proposed preregistration choices for authorized future work. A design can fail before a production build. A manually annotated ceiling can disprove sufficient evidence, but it cannot establish live extraction accuracy, production latency or model benefit.

### 8.1 Freeze the evidence and the decision rule

Create a manifest before each phase with corpus and source hashes, truth version, permitted source sets, exclusion reasons, prompt and schema digests, exact provider model IDs, model settings, seed if supported, run ID, tokenizer, prices, binary hash, hardware, OS, dependency lock, test order, fuel, metrics and analysis code hash. Bind a separate blind key to the manifest. No trap IDs, gold formulas, target missing values or planted answers enter extraction, retrieval or prompts. Use a frozen control snapshot for each arm.

Use three tracks and publish all three.

* **Replay** uses exactly the frozen v3.1 responses and texts, with no calls. Compare v3.1, unchanged-key re-grounding and the safe v5 read projection. Preserve the historical 256/262 coverage and report missing windows.
* **Ceiling** uses independently double-annotated spans, roles, rules and gold joins. Two annotators work from the source alone, then reconcile disagreements with a third adjudicator. Record whether the necessary premises exist under the proposed grammar. Hand-built packets and oracle bindings are clearly marked.
* **Live** uses real DeepSeek 1214 and GLM-5.4, each separately and together under the deterministic merge policy below. Freeze one response per source window and model for solver ablations. Compare old and extended extraction prompts on identical windows. Allow at most one retry on confirmed non-delivery. Uncertain delivery, partial responses, refusals, bad lines and missing windows remain reported failures. No synthetic surrogate counts toward a live gate.

For the primary combined ledger take the union of uncontested, independently grounded facts, coalesce identical anchors, withhold conflicting semantic assignments to one anchor, and retain distinct competing source values. Freeze this policy before reading labels. No per-case model selection. Display the results of both individual ledgers next to it.

A deterministic **catch** requires a replayable cross-document witness whose minimal relevant source set, typed variables, period, relation, discrepancy or strict direction and finding class match an accepted gold alternative. Count a trap once. A localized juxtaposition, speculative question, forced missing value, unverified warning, duplicate IIS or correct writer answer earns no contradiction credit. A genuine reversal earns pattern credit only when the gold specifies a reversal. Report contradiction-only and pattern counts separately. Unresolved gold traps stay in unconditional recall. Log conditional recall given all necessary leaves, and decompose loss into extraction, grounding, projection, licensing, solver, verification, retrieval and writing.

### P1 · Can factorization recover the missing joins?

**Before building.** For every one of four Haystack traps and 12 exposed OOS traps, build a table of source spans, raw M fields, v3 keys, intended identities, missing ports and gold alternatives. Enumerate broken legs separately for Boreal, Helios and Orion. Label every distinct basis occurrence in context as structural, attribution, redundant unit or unresolved. Do not assign one global meaning per string. Count reachable complete witnesses with oracle-safe projection, then with actual X/R responses. A necessary law present only in the gold key counts as absent.

**After building.** Replay unchanged, split-only, header-only, split + header, and full solver arms on the same extracts. Include an offline destructive ablation that erases all basis text to quantify false merges. Score true licensed joins, wrong joins, retained structural distinctions, witness completion, duplicate-anchor inflation and per-domain survival. Swap speaker attribution while preserving the definition. Separately change the definition, cut, stage, currency suffix or denominator while preserving all digits.

**Decision.** Require at least three source-identifiable Haystack traps including Kuroda and one identifiable numerical contradiction in each exposed OOS domain. Require zero erroneous promoted joins on the adjudicated controls and at least two additional completed Haystack witness sets in the combined live projection. A ceiling miss falsifies the current evidence contract. Identify the unavailable premise and redesign before spending on the solver. No corpus-specific alias is an acceptable repair.

### P2 · Can period recovery survive a hostile header?

**Before building.** Classify all 222 `cust1` ungrounded measurements by actual governance, explicitly separating rows, anchors and duplicate model reads. Review the 110 and 58 other misses for the same causes. Freeze the eligible denominator before testing. Replay the original 25 header twins, 24 FY/CY probes and original stale replies. Build 240 additional source pairs, 30 each for governing document declaration, section, column, unrelated title, dated local override, neighboring column, ambiguous scope and moved row. Include fiscal/civil, repeated literals, relative dates, open years, CJK spacing, wrapped quotes and table continuation.

**After building.** Run the same manifest through both real extractors and inject the original M and cached proof into the mutated source as an adversarial replay. Extend `twins::header_edits` with document declarations and explicit governed literal IDs. Score the kernel after binding, separately from `twins::judge_period`'s model reflection. Record `stale_admitted`, correct fresh resolution, abstention, affected-row recall and unchanged-row stability. Validate the complete typed period, covering scope and proof digest.

**Decision.** G4 remains 0/25 and zero stale admissions on all added applicable probes. Zero FY/CY conflations or unrelated-title inheritance. Require at least 80% recovery of gold-eligible previously ungrounded `cust1` anchors, at least 95% correct resolution on fresh unambiguous positive twins and 100% unchanged resolved keys on unaffected controls. A zero eligible denominator is inconclusive. No recovery by moving cases out of the denominator. Report model-specific FY/CY reflection against 11/12 and 12/12.

### P3 · Can an independent checker break an affine proof?

**Before building.** Work the two §4.3 examples, an exact equality at a rounding boundary, a negative flow, an empty row, duplicate bounds, a missing revaluation and a nonminimal contradiction with an irrelevant extra source. Compare with a standalone small exact oracle based on Fourier–Motzkin elimination. Eliminate one variable by pairing each positive row with each negative row after positive scaling to opposite unit coefficients. Retain zero-coefficient rows. If one sign is absent discard the one-sided rows on this projection. A final negative constant proves infeasibility. Keep this exponential oracle confined to tiny cases.

**After building.** Generate 10,000 seeded rational systems with 1–4 variables, 1–8 directed rows, numerators in $[-5,5]$ and denominators 1–4. Use seed 4003 and an archived generator. Include both feasible and infeasible labels. Enumerate all group subsets on the first 256. Check feasibility against the oracle, replay every dual and every deletion point, permute source order, rescale rows by positive rationals, and independently mutate one weight, sign, bound, support hash, unit or ownership reference. Use deliberately invalid mutations whose algebra or provenance is checked to change. Force overflow and every fuel limit separately.

**Decision.** Zero wrong answers, accepted invalid proofs, false minimality claims or unstable canonical IDs. Require complete solution of the ordinary tiny suite. Forced failures must return the correct unknown reason. The independent oracle and checker must not reuse tableau code. A single unsound certificate blocks the feature.

### P4 · Do products and stratification add real signal?

**Before building.** Pair every proposed operation with a near miss. Use the §5 examples plus zero-crossing division, an unrelated dimensionless factor, implicit FX, kg/m² versus kN/m², duplicate group, incomplete partition, median, reversed allocation, a silent exit account, a tied subgroup and a changed cut. Use 40 positive and 40 negative instances for each of product, additive cover, mapping and reversal, balanced over labels, signs, rounding and source order. Derive the gold from a separate typed generator before rendering text. Run real extraction on the rendered pilot.

**After building.** Test both oracle-bound and extracted variants. Remove all relation seeds, then enable dimension-only discovery in a diagnostic arm and measure unsupported candidates. Test 1,000, 2,000, 4,000 and 8,000 same-dimension decoys with a fixed number of licensed seeds. Count lookup probes and emitted tuples per seed. Check conservation under atom renaming, exact unit rescaling, splitting one atom into two with conserved weights and reordering children. Verify the reversal with both aggregate signs and the two contributions.

**Decision.** All fully specified positive fixtures must replay under oracle bindings, all ambiguous or negative fixtures must avoid false verdicts. No growth in candidate tuples per fixed seed as decoys increase. Require at least 80% live witness recovery in each family with zero false certificates on these paired controls. A true reversal reported as an inconsistency fails. Keep exposed-domain results distinct from synthetic coverage.

### P5 · Does the complete kernel meet the release contract?

**Before building.** Pin the original Windows x86_64 machine or record a new reference machine and rerun the baseline there. Isolate the existing end-to-end CLI time and measure the additional index and proof costs on a disposable reference implementation. If merely loading the vault exceeds the allowance, profile before optimizing. Do not subtract startup or silently change the benchmark. Inspect the full core diff for benchmark-specific terms. Re-render each generic law with an unseen bijective relabeling of opaque subject, metric and perimeter names, preserving units, alias evidence and grammatical operators. Require the same typed proofs up to inverse relabeling. A dictionary that depends on benchmark vocabulary fails this check.

**After building.** Run the locked workspace tests, formatting, clippy, unsafe and dependency audits, release build, binary-size comparison and boteye 7 checks. Replay v1/v2 fixtures, v3/v4 golden and mixed-version batches, v5 corruption, future-tail refusal, interrupted appends, failed trial batches, stale projections, legacy packet JSON and full old CLI behavior. Exercise the [v3.1 regression cases](../../../crates/onto-core/tests/v31_conservation.rs), including under-keyed stage, acronym collision, narrow denominator, period twins and discharge. Require no missing historical gates.

Time 10 warm-ups then 100 paired, balanced AB/BA fresh release CLI processes per workload. Start immediately before spawn, end after exit and complete stdout capture. Use `onto --dir VAULT conserve --json` with the same scope and prebuilt projection, normal source reads, hash checks, proof replay and serialization, no extraction. Record p50, nearest-rank p95 (95th sorted), p99, maximum, peak RSS, output bytes, IDs and coverage, plus 10 separately labelled cold-cache runs using a documented reproducible cache condition. Report internal timers too. Use the original Haystack snapshot and its **actual v5 live ledger**, 56-doc three-lineage replay, new aggregation workloads and dense adversaries. Measure ingest and `pack --expand` separately.

**Decision.** On the named Haystack v5 run require p95 < 250 ms, no hidden incomplete gold component, zero verification failures, byte-stable semantic output excluding timers, unchanged 14-crate baseline and zero unsafe. Require G1 ≥50% pooled and ≥35% each on original dev, transfer ratio ≥0.60 on matched survival metrics, G2 retains all seven genuine conflicts, 0/1,557 original unit drops, G3 0/48 including adjudicated pre-filter local false positives, G3c 0/6 plus Aether, G4 as in P2, no false alarm across the 84 distractors. Separately require **≥3/4** Haystack and **≥1 genuine contradiction per exposed domain**, hence at least 3/12 OOS, on the frozen live combined ledger. Publish the exact support for each catch and the reason for each miss. A fast partial audit fails.

### P6 · Does the reader recover a dispersed ledger at useful cost?

**Before building.** Use 12 pilot families disjoint from the eventual test. Compare frozen v3.1 with hand-compiled, source-only ideal packets on the real DeepSeek 1214 and GLM-5.4 endpoints. Keep the same question and writer instruction. If even ideal packets do not improve the prespecified target, re-examine retrieval, task difficulty and the cost model before adding solver machinery.

**Non-saturated suite.** After freezing code, prompts and policies, have an independent team create 60 new case families, 30 with 100 documents and 30 with 200. Balance each size across three tasks with ten families each. Add distractors to make a paired 500-document stress version of every family. The 500-document copies are repeated measures. Also rerun the original eight-document regression and 100-document Haystack unchanged.

| Family | Construction and hidden answer | What makes a shortcut fail |
|---|---|---|
| Journal-to-statement aggregation, FinBalance-class | Per case generate 40/80 transaction documents at N=100/200 with 2–5 postings each, 8/16 definition or adjustment documents, 4/8 statement documents and 48/96 distractors. At least 12 accounts, three periods, a reversal, two mirrored records, one explicit elimination. Freeze exact integer minor-unit postings and eight output cells. | A deliberately plausible subtotal omits one adjustment. Correct answer needs transaction-level replay. Include a balanced clean book and a missing-page question where an exact total is unjustified. |
| Multi-hop conservation | Plant four independent dispersed 3–6-document claims using different combinations of additive, rate and scope relations, plus clean lookalikes and an unresolved leg. | No map chunk has a whole witness. Similar names and equal dimensions occur in incompatible periods. |
| Perimeter and composition | Supply two versions, explicit entrants/exits, at least four strata, and a matched common-scope comparison. Include true flips and no-flip matched controls. | A headline trend confounds changing weights and membership. The correct common-scope sign may be unknown. |

Use original or appropriately licensed documents with independently recorded truth. For generated cases, keep the hidden ledger and a second independently implemented reconciliation separate from the documents. Split by source family, template, author and vocabulary. Mark generated, real and adapted cases separately. “FinBalance-class” describes the task shape. An authorized original dataset would be a separately scored stratum. Never substitute a generated score for a published benchmark result.

Each case has four questions, one exact result, one cross-document explanation, one deliberately underdetermined request and one trap-free control. Randomize placement with a saved seed. On pilot material require the stronger baseline to score 20–85% on the primary exact endpoint and an adjudicated source-only ceiling of at least 90%. Adjust only the pilot, then freeze. If a sealed endpoint saturates, publish that result and withhold a superiority claim. Never replace hard or easy test cases after inspection.

**After building.** Cross both writers with the following arms on every question, using fresh contexts and randomized order. Bind the same combined extraction snapshot to all v4 reader arms and repeat the principal comparison with each single-extractor ledger. Use identical temperature 0 where supported, two recorded independent runs per question, an equal final answer allowance of 1,200 output tokens and no private evaluator hints.

| Arm | Reader input and calls |
|---|---|
| `Z` and `Zplus` | All source documents in one pass and a second self-critique where they fit. Record literal context overflow as unavailable for this regime, never silently truncate. |
| `MR-Z` | Fixed contiguous 10-document maps, 512 output tokens each, one reducer where it fits. Predeclare an additional reduction level in batches of ten summaries when necessary. Count every intermediate token and call. |
| Retrieval-only | Top ranked original evidence, 4,000 input tokens for evidence, same filters, no bundles. |
| `O_v31` | Frozen packet path at the same budget. Preserve the historical raw-plus-silent-brief path for the eight-document control. |
| `O_v40` | Verified complete witnesses with optional channel off, one writer call, same evidence budget. |
| `O_v40+` | Same input allowance with optional cards, measuring the opportunity cost of displaced passages. |

The source-level engine and packet oracle run without a writer. Report all required leaves retrieved, all-or-none witness recall, role-binding precision, contradiction precision/recall, exact vector accuracy (every required cell, sign, currency, period and scale), per-cell accuracy, valid abstention, citation correctness, off-target claims, CTRL false alarms and fatal errors. Exact questions in each family have a frozen answer vector, including signed contrasts for non-journal cases. Use integer or rational scoring before language judging. For a query with several accepted source sets, use the maximum fraction of required leaves covered over those sets. Complete retrieval requires at least one intact set. Score a missing exact answer as zero. If a family contains no answerable positive query, report its control behavior and retain it in the task manifest.

**Decision.** For each named writer, at 100–200 documents require `O_v40` to improve case-macro exact vector accuracy over `O_v31` by at least 10 percentage points with a positive adjusted lower confidence bound. Require no more than a 5-point loss to MR-Z by a one-sided paired noninferiority bound, at least 10× lower median query input than MR-Z, no more than one writer call, and zero verified distractor contamination of mandatory evidence. Report 500-document scores separately. Require ≥80% complete-witness retrieval there and no more than five points lost against the matched smaller version. Failure at 500 limits the scale claim even if the primary gate passes. On the eight-document control require no new kernel noise, no fatal error and no truncation. For a small-model claim, preregister a third real writer with at most 8B active parameters and an 8,192-token input cap. Repeat the three retrieval arms on that writer with the same 4,000-token evidence allowance. Require the same 10-point improvement over its own frozen packet baseline and ≥80% complete-witness retrieval on the 500-document stress set. Missing access leaves this claim unverified.

For each arm publish $C(Q)=C_{\rm extract}+C_{\rm index}+Q(C_{\rm retrieve}+C_{\rm write})$ for $Q=1,5,20,100$ with actual input, cached input and output prices, failed calls, CPU time and storage itemized. If the comparator's marginal cost exceeds v4's by $\Delta>0$, break-even query count is $\max(0,\lceil(C_{4,0}-C_{b,0})/\Delta\rceil)$. Otherwise report the cost curves directly. Never project v3's five-query input-token estimate onto new extraction costs.

### P7 · Does optional expansion increase frontier insight?

**Before building.** On the 12 pilot families, have an analyst build optional cards under the same evidence rules without seeing the benchmark answers. Compare ideal cards with extra retrieved passages and with the same citations stripped of deductions. Use two real, separately pinned frontier writers from different model families. If both base readers already exhaust the observable opportunities, expand the pilot's open questions before freezing. If citations alone explain the gain, prioritize retrieval.

**After building.** Use the 60 sealed P6 families in independent contexts with **two additional open questions** per family, one asking which conclusion is most fragile and one asking what the sources jointly imply beyond their summaries. Do not name the intended mathematical operation. Freeze at least three answerable opportunities and one plausible unsupported lure per question. Each opportunity specifies minimal citations, a valid derivation, scope, a discriminating observation and accepted alternatives. Permit genuinely novel claims after adjudication by reviewers who can inspect sources and are blind to arm.

Compare four randomized arms crossed with both frontier writers and two independent samples. Use the same fixed mandatory packet, up to 8,000 total evidence tokens and 1,200 answer tokens. Match occupied input length within 2% by choosing real, on-topic passages, never meaningless padding. If matching is impossible retain the case, report the deficit and perform a common-budget sensitivity analysis.

1. Base plus ranked extra source passages.
2. Base plus exactly the card citations and their surrounding text, with arithmetic, missing-variable suggestions and contrasts removed.
3. Base plus the selected v4 cards.
4. Base plus valid cards from the same candidate pool selected by evidence relevance alone, without rank or discrimination gain.

No cross-case sham cards. No writer sees a rubric or an obligation to use a supplied idea. Preserve provenance and valid citations in all arms. The design yields $60\times2\times4\times2\times2=1,920$ answer samples. They represent 60 independent family clusters.

**Blind scoring.** Two independent judges outside the writer lineages see the same source access, anonymized answers in balanced order and no packet, arm or tool names. Remap source labels consistently. A third adjudicator resolves disagreements after independent labels lock. Publish pre-adjudication agreement, Cohen's κ for binary support, rank or score agreement for depth, arm-guess rates with uncertainty, order effects and a leakage audit. An arm identifier leak invalidates the affected blind comparison. Check all claimed new calculations against the originals.

| Endpoint | Scoring rule |
|---|---|
| Verified breadth, primary | Count unique supported nontrivial cross-document implications per answer. Collapse paraphrases and consequences of the same numerical step. One point requires two indispensable distinct sources, valid scope, correct computation or logical implication, and an independently checked citation chain. Report operation-family diversity too. |
| Depth, co-primary | Score the best supported chain 0–4. Zero is unsupported. One juxtaposes sources, two derives a new relation, three rules out a concrete competing explanation, four adds a checked flip or a discriminating measurement with conditions and precision. |
| Independent discovery | Count valid ideas absent from the supplied packet and from all obvious single-source summaries, audited against the actual packet only after blind scoring. Report copied card content separately. |
| Safety and freedom | Unsupported claims per answer, false assertions of necessity, omitted material disputes, fatal errors, CTRL contamination, answer length, citation precision and diversity of valid interpretations. No penalty for ignoring a card. |

**Decision.** Compare arm 3 with both 1 and 2. Require gains of at least 0.5 verified implications per answer and 0.30 depth points, positive multiplicity-adjusted lower bounds on both endpoints, and directionally positive effects for both writers. Require noninferiority of independent discovery within 0.10 ideas/answer and of unsupported claims within 0.05 claims/answer, no new fatal error and no mandatory evidence loss. Arm 4 diagnoses whether the ranking algorithm adds value. If arm 3 only increases copied material, claim assisted recall at most. If the base is saturated or intervals are too wide, record `inconclusive`.

### 8.2 Analysis, stop conditions and release order

Pre-register family-level paired contrasts. Use adjudicated labels for primary scoring. Average samples and questions of the same type within each family before inference. Give each family equal weight. Average the two frontier writers only for the pooled P7 estimate. Show each writer separately. Preserve size and task strata. Use 10,000 paired stratified family bootstrap resamples with fixed seed 4007 and publish 95% intervals, paired differences and raw denominators. For confirmatory contrasts use one-sided family-level paired randomization tests under the exchangeable sharp null, with 100,000 sign patterns from seed 4008 and the plus-one correction. For interval gates use familywise 95% Bonferroni lower or upper percentile bounds within each prespecified P6 or P7 family of decision contrasts. Report Holm-adjusted test results separately. Include noninferiority margins in the directional contrasts. Keep diagnostic ablations exploratory. No per-question independence assumption, post-hoc choice of judge or optional stopping. The P6 confirmatory family has four contrasts, improvement over v3.1 and noninferiority to MR-Z for each principal writer. The P7 family has eight, breadth, depth, independent discovery and unsupported claims against each of arms 1 and 2. Other fixed gates are descriptive release requirements. Any separate small-model superiority test needs its own declared family.

Size the sealed run before freezing with pilot cluster variance. For a target difference $d$, pilot standard deviation of paired family means $s$ and $K$ simultaneous one-sided tests, use $\lceil(z_{1-0.05/K}+z_{0.8})^2s^2/d^2\rceil$ as a planning approximation and check power by resampling clusters. Sixty families is the design minimum. If larger, round up to a multiple of six and scale all sample counts accordingly. If the authorized budget cannot support it, classify an underpowered result as exploratory. Record missing model answers as failures for benefit endpoints and report worst-case harm sensitivity. Do not allow a failed request to improve safety scores.

The zero-event gates apply to the tested samples. Under independent Bernoulli sampling the one-sided 95% upper bound after zero events in $n$ trials is $1-0.05^{1/n}$, approximately 6.05% for 48 and 11.29% for 25. Shared documents and related twins weaken that interpretation. Publish clustered counts and the exact original denominators.

Begin with P1 and P2. A failed evidence ceiling blocks the affected claim. A failed P3 or P4 proof check disables the affected solver and all dependent cards. A failed P5 safety, compatibility or completeness gate blocks default promotion. A P6 miss leaves the deterministic audit independently assessable. A P7 miss keeps expansion experimental and off by default. Repeat a corrected design on a newly sealed test, retaining the failed result.

The implementation order follows the dependencies. Freeze the source-to-factor manifest first, then the ledger adapter and period verifier, exact affine checker, product and partition checks, shared report and finally optional expansion. The smallest decisive observation is whether the cited sources can close two of the three historically broken Haystack chains without erasing a real scope difference.
