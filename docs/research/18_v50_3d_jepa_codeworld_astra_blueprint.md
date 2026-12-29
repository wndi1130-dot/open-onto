# open-onto v5.0 | What changes when a measurement, a premise or a mechanism changes?

**Engineering blueprint and proposed falsification protocol** · Rust 2024 · baseline `6ba7926` · companion interface `onto-spearhead v0.3`

The first useful result is a checkable sentence. *Two sources measure different boundaries. With the stated deduction the net is 92, with the stressed deduction it is 87, and the decision changes above 10. Which boundary did the second source use?* A reader must be able to reconstruct each number, reject the bridge, and see precisely which conclusion disappears. Everything below serves that test.

**Status.** Design only. The v4.1 figures are observations in the [frozen report](../benchmarks/v41_empirical_benchmark_report.md) §§1–3. The checkout is `6ba7926f4db997f3837a0489b84912e3a5806539`. A path-limited Git comparison against the report's `eab45d1` found no change under `crates/` or in the two Cargo manifest/lock inputs at the root. The named case details supplied with the request are diagnostic leads. No sealed data, rejected-row log, live proposer, timing trace or independent judge was opened for this design. All v5 results are **unmeasured**. Algebra can prove a conditional implication and a verifier can reject a bad certificate. Neither establishes a human preference, corpus coverage or a latency percentile.

The request fixes V8 and describes six historical losses. I split the two distinct Suite 3 claims into **V2** (selection versus A2) and **V3** (end product versus D0 and A1). V1 is Suite 2, V4 latency, V5 rollups, V6 recovery and V7 alignment. The release decision is the conjunction of all eight gates in §10. Failed, underpowered and unavailable tests all withhold a win.

## 1. Delete before you add

| Keep in v5 | Delete or isolate | Observation that would remove the retained feature |
|---|---|---|
| A partial, typed map between two measured frames and a signed conservation row | A geometry inferred from distances between document embeddings, automatic basis erasure, a second entity canonicalizer | No increase in *auditable* legs on blind ledgers after the simple alias and unit rules |
| A complex of witnessed joint relationships through dimension three, plus a separate consistency operator | Clique filling, a global dense eigendecomposition, interpreting a loop as a contradiction or a cavity as evidence of concealment | A typed missing-leg query recovers the same blind gaps at equal precision |
| Masked prediction of structural roles from independent evidence, with a disable switch | End-to-end neural training on eight documents, synthetic Gaussian padding, claims that whitening proves understanding | No held-out predictive lift or no incremental V1/V2 lift over role counts and motifs |
| Licensed dataflow and exact residuals with interventions on declared mechanisms | Arbitrary source-generated programs, a numerical gain inferred from an arrow, unconstrained causal discovery | A simpler exact threshold calculation solves the same blind cases |
| Paired views, a specific missing observation and a budgeted joint evidence packet | A page of every mention, empty radar filler and lexical distance as the main source of friction | The cleaned deterministic checklist or random disjoint hands win |

The local research starting points are [Track 13 §2](13_hypergraphs_sheaves_cohomology.md) on restrictions and sign consistency, [Track 14 §§2,4,6](14_multiscale_sfc_causal_manifolds.md) on stock, flow, interventions and information, and [Track 17 §§3–4](17_tri_two_role_ideation_and_anti_canonical_synthesis.md) on equalized presentation and two roles. One correction matters. A vector of the form $d x$ already lies in the image of $d$. The obstruction is the part of a **specified target** $b$ outside that image when solving $d x=b$. The JEPA, Graph-JEPA, H-JEPA, LeWorldModel, SIGReg and WorldCoder names below identify design inspirations from the brief. The derivations and cutoffs here specify a small local estimator and interpreter. They make no replication or external benchmark claim.

### 1.1 Source map and actual failure surfaces

All Rust symbol citations below refer to existing definitions under `crates/onto-core/src/` at the pinned revision unless prefixed `CLI/`, which denotes `crates/onto-cli/src/`. Names in the **proposed** interfaces describe future in-memory code. Nothing depends on a new file being present today.

| Current path | Consequence for implementation |
|---|---|
| `CLI/conserve.rs:execute` → `CLI/conserve.rs:report` → `conservation.rs:conserve` | Fetch and verify text, census, bind, grade, fuse, learn residue, calibrate, build shared analysis, run near and check accounts. The normal command never builds a Vantage page or expectation ledger. |
| `conservation.rs:Analysis::new` → `quantity.rs:Index::with_texts`, `conservation.rs:reports`, `facet.rs:candidates`, `contrast.rs:scan`, `balance.rs:analyze_subset` via `balance.rs:analyze`, `horizon.rs:group_values` | The gauge implementation is here in `conservation.rs:exact_cycle`. A shared relation graph already supplies gauge and holes. `conservation.rs:betti1` counts graph cycles before attaching faces. |
| `gates.rs:analysis`, `gates.rs:with_precedents`, `worlds.rs:from_analysis`, `near.rs:from_analysis`, `expect.rs:from_analysis` → `vantage.rs:compute` and `deal.rs:deal` | Multiple perspectives and repairs already exist. `vantage.rs:assemble` exposes a limited selection. Fix evidence identity, selection and coverage before adding scoring. |
| `gates.rs:conditions` lines 401–517, `gates.rs:sentence_census`, `vantage.rs:gate_lines`, `vantage.rs:Page::add` | Another statement ID can suffice for a hit. The first five uncovered samples have no prose-quality screen. Deduplication in the page targets NEXT lines. A repeated quote can consume budget and make an open condition disappear upstream. |
| `deal.rs:deal` lines 415–599, `deal.rs:extract_candidate`, `deal.rs:order_remote_clusters` | Open gates, gauge conflicts, balance findings/residuals and selected expectations supply IDs. One quote survives per candidate. The round-robin skips depleted pools and can spend most slots on remote prose. A pair is easily split. |
| `align.rs:Pair::task`, `align.rs:add_hard_decoys`, `align.rs:audit_tasks`, `align.rs:decoy_gate`, `align.rs:overlay` | A control alongside a real option can be wrongly accepted even when no separate hard tasks were issued. The fallback also matters in V7. |
| `extract.rs:Parser::handle_measure` lines 1610–1686, `extract.rs:parse_window_with_stats`, `units.rs:parse_measure`, `rat.rs:BoxQ::measurement` | A rejected literal is downstream of shape and verbatim checks. Storage, grounded placement and proof eligibility are separate outcomes. |

### 1.2 Non-negotiable execution contract

Use the workspace edition, synchronous safe Rust, `#![forbid(unsafe_code)]`, standard collections, existing serde/JSON and SHA-256 only where already available. Preserve the reported frozen 14-crate policy by comparing actual direct dependency names, features, workspace members and lockfile against the pin. No new dependency, build script, embedding server or inference runtime. No benchmark vocabulary, sector-specific alias, ontology of industry verbs, currency-pair table, issuer suffix or dataset ID in core. The examples in this document are data. Existing unit grammar and typed relation enums remain the interface.

Use a request-local immutable snapshot. A finding carries a scope, snapshot digest, sorted evidence leaves (source digest, byte interval, statement, measurement if applicable, origin and lineage), law and guard references, fine/coarse intervals, premise IDs and a coverage record. Confirm UTF-8 boundaries and quote bytes against the verified normalized source. Apply scope, active status and origin eligibility before deriving any index. Missing text is unknown. A mismatched hash is an error. Untrusted generated text is never a source of a license. Ledger order, historical versions and append-only semantics survive.

Proposed pure interfaces, sketched with Rust types. `Ctx` borrows one analysis and verified source map. A caller cannot obtain a store, a writer or a callback from it.

```rust
struct Frames { slots: Vec<Frame>, arcs: Vec<ArcMap>, laws: Vec<LawRow> }
struct Premises(Vec<PremiseId>);             // sorted, unique, private construction
enum Outcome<T> { Known(T), Unknown(Reason), Incomplete(T, Counts) }
enum Grade { Hard, Fork(PremiseId), Question, Scenario }
struct Witness<T> { value: T, leaves: Vec<LeafId>, uses: Premises, grade: Grade }

trait Inspector {
    fn frames(&self, c: &Ctx<'_>) -> Result<Frames, Fault>;
    fn complex(&self, f: &Frames) -> Outcome<ComplexReport>;
    fn surprise(&self, g: &MaskedGraph) -> Outcome<Vec<Hint>>;
    fn compile(&self, f: &Frames) -> Outcome<WorldProgram>;
    fn replay(&self, p: &WorldProgram, q: &Query) -> Outcome<Trace>;
    fn views(&self, c: &Ctx<'_>, w: &WorldReport) -> Outcome<Vec<Packet>>;
}
```

Suggested internal module boundaries are `transport`, `complex`, `predict`, `program` and `views`, registered in `lib.rs`. Use dense local ordinals after sorting full semantic keys, collision checks on equal digests and stable permutations of witness lists. A generated ID is never a ranking tie-break. Indistinguishable records share a card and retain all leaves. Keep proof, hypothesis, display and timing types separate. The default `conserve` path builds only its current analysis and licensed balance extensions. The exploratory paths share it and request additional stages explicitly.

## 2. Fibered control volumes and signed transport

### 2.1 The base category and its fibers

Start from `quantity.rs:place` and the actual `Slot` tuple. A vertex is
$u=(e,m,t,b,k,p,n,a,c,D,g)$, including entity, metric, exact period or window, basis, quantity kind, denominator, deduction set, arm, cohort, dimension and regime. Retain effective unit, scale, rounding quantum, origin and precise period evidence on the reading. Distinguish a stock at a boundary from a flow over a half-open interval with a specified calendar. No silently intersected windows. Record a projection from a refined scope to a parent only if a witnessed partition or definition licenses it.

The fiber over $u$ consists of admissible values in its coordinate, represented by a rational box plus fine/coarse precision and provenance. A local section selects compatible readings where defined. Only equivalent frames with reversible nonzero conversions form a discrete bundle with invertible transport. A refinement is generally one-way or many-to-one. Keep these as typed partial maps or rows in a diagram of constraints. A signed sum is a map from a product of fibers, never a pairwise equality.

An arc stores source, destination, direction, support, guard, effective window, applicability to records, dimension proof, $a,b$ and premise IDs. A point conversion is $T_{vu}(x)=a x+b$. Composition is $(a_2a_1,a_2b_1+b_2)$, inversion $(1/a,-b/a)$ only if licensed and $a\ne0$. An additive origin shift is legal for absolute coordinates only. For interval coefficients use the hull of four endpoint products plus the offset. A reciprocal interval containing zero yields `ZeroDivisor`. Never assume interval inverses cancel. Given a re-expression $x'_u=h_u(x_u)$, use $T'_{vu}=h_v T_{vu} h_u^{-1}$. Around a loop $H'_u=h_u H_u h_u^{-1}$. Thus identity of *exact* holonomy is invariant to the unit chart. For affine $H(x)=ax+b$, a nonidentity loop can still admit $x=b/(1-a)$. Test feasibility in the observed box before calling it a conflict.

**Evidence compilation.** Parse explicit identities, signed operands, units, typed hyperlinks and active scoped links. Check `model.rs:PrintedLaw::licensed_by`, recheck operator, direction, sign, segment, role and unique referent against the cited bytes. A bag of operand names cannot supply a missing minus sign. Accept a generic surface grammar such as `lhs = term (("+" | "-") term)*` or `lhs = term ("*" | "/") term` with bounded labels tied to unique placed rows. A typed assertion or explicit enumerated reconciliation can supply a structured mapping. Reject an ambiguous role, second candidate or absence of a mapping. Proposed interpretation files are optional scenario inputs, never a source of hard facts. No free-form string evaluation.

| Proposed connection | What licenses it | What blocks it |
|---|---|---|
| Unit conversion | `units.rs:parse_unit` and `rat.rs:unit_scale`, same dimension, exact scale and unchanged definition | Approximate calendar conversion, money treated as dimensionless, volume turned into mass without measured density |
| Basis refinement or change of instrument | Explicit definition that the refinement changes only provenance for this scope, or a measured adjustment with a stated sign | Token containment, an empty basis, an audited adjective or shared issuer alone. Keep reality classes from `facet.rs:reality` separate even under a fork |
| FX | A stated quote of target currency per source currency, matched date/window, rate convention and covered records. Convert once, with the rate leaf attached | A date-free number, wrong effective regime, ambiguous direction, mixing average and closing rates, or two incompatible paths |
| Entity and role | Existing explicit identity, a uniquely scoped printed short-name declaration with no competing expansion, or a separately priced alignment fork | Parent versus part, shared suffix only, conflicting roles, observational agreement or an amount that happens to close a sum |
| Signed control boundary | Printed operands, disjoint record key or partition, common boundary and orientation | Ambiguous subtotal, repeated deduction, overlapping cohorts, gross and net treated as additive peers |

**Path rule.** Use a canonical spanning forest per reversible, exact, compatible block. Store root potentials, validate each chord by composing with the tree potential. Contradictory blocks expose the chord and paths, withhold an arbitrary preferred answer. For partial/refinement maps use a keyed join of direct arcs and at most one intermediate, only in a fixed common guard slice. Retain the first two inequivalent proof alternatives per target and declare ambiguity on disagreement or search saturation. No all-path traversal. A complete witness must use the same compatible guard across *all* its leaves, including activation time. `sheaf.rs:guard_overlap` returning Unknown cannot license a join. Pairwise intersection alone can miss an empty joint intersection.

### 2.2 Premises, I1 and the accounting result

For any derivation $d$ define $P(d)=P_{\rm local}\cup\bigcup_i P(d_i)$. Keys identify a proposition and its endpoints, scope, guard and direction. Count the same proposition once even when used by ten legs. Never combine independent propositions under a single label. Check the union with typed IDs before converting to the existing `assumption_cost: u8`. Preserve `balance.rs:LawPassport::assumption_cost` as distinct document and period transfers, both endpoints from `balance.rs:Frame::link_ends`, inferred count units, header-only dependence, rounding sensitivity, HEIT and overlay uses. The derived proof retains all leaves even if a displayed excerpt is short.

* Zero premises allow a hard result only inside the existing licensed, validated and replayable evidence boundary. Hard conflicts require the existing discharge checks. A parser or new explicit law may add a separately versioned native fact. Compare with legacy results on identical inputs and report each addition.
* One premise yields a named, retractable `Fork`. Two or more keep an explanation and the next question, increment suppression and never count toward verified coverage. No count truncation. In a sorted join keep at most a zero-cost state and separately bounded single-premise states. Pruning an unresolved alternative makes the relevant conclusion incomplete.
* Freeze the native cost-zero serialization before any overlay. Hash the full set again after projecting. Any difference aborts the overlay. Dropping a premise invalidates every descendant, including cards. An intervention always carries a scenario tag, even when all of its input laws are cost zero.

For a control volume $v$, form a signed incidence row with $B_{ve}=+1$ for entry, $-1$ for exit. With opening $S_0$, closing $S_1$, explicitly licensed adjustments $A$, and non-overlapping fluxes $F_e$,

$$r_v=S_1-S_0-\sum_e B_{ve}T_e(F_e)-A.$$

Each internal edge cancels in the system sum after transport into the same chart. A failure of cancellation is a boundary or unit defect. A negative printed leg and a reversal role require one orientation proof, never two negations. For a complete equality, $0\notin r_v$ proves impossibility in the outer enclosure. Replay at coarse precision. If zero returns, charge rounding. Containing zero gives compatibility only, or exact equality when $r_v=[0,0]$. For coupled rows require a joint feasible point or checked infeasibility certificate. For an open sum, write $T=K+U$. A known nonnegative remainder implies $K_{\min}>T_{\max}$ is impossible and $K_{\max}<T_{\min}$ leaves a partial bound. With missing signed legs of unknown range neither inference holds.

Extend `balance.rs:record_plans`, `balance.rs:record_plan` and `balance.rs:Frame::linked_rollup` by emitting candidates into this typed binder *beside* their exact-slot path. Today the record path groups by a cloned slot after mapping entity and summary metric, needs at least three documents and excludes nonempty `per` or `net_of`. The linked path largely requires identity of the other slot coordinates. Keep `balance.rs:rollup_state` for its original nonnegative case. Its `Balanced` branch uses `rat.rs:BoxQ::sign` equal to zero, which also means overlap. Add separate flags for closed, compatible, exact, conditional and signed-incomplete. `balance.rs:Plan::settle` must trace which distinct expected legs were bound even when no comparison ran. Never expand the denominator by counting aliases or silently discard a failed binding.

| Diagnostic case from the brief | Required reconstruction and matched adversary |
|---|---|
| Inventory, 115 readings | Resolve the printed long/short entity if uniqueness is witnessed. Reconcile disjoint voucher IDs, convert 1,000 kg to 1 t exactly, leave kL apart. A more specific weighbridge label needs explicit scope equivalence or one fork. Mirror a voucher, add a subtotal and collide the short name. No extra part is licensed. |
| FX, 120 readings | Only with a witnessed rate and credit role, $(100-10)\,\mathrm{EUR}\times 11/10\,\mathrm{USD/EUR}=99\,\mathrm{USD}$. Share one rate symbol across eligible legs. Invert the date or remove the role and require abstention. |
| Grid, 152 readings | A signed law can yield $100-8=92$ MWh. Meter to settlement also needs its own stated bridge. If the total is already net, a second subtraction is invalid. A missing basis never matches by wildcard. |
| Trial, 154 readings | Treat labels as roles under one population, window and partition. $100=74+16+10$ only when the three outcomes are exclusive and exhaustive. Missing ongoing is a residual question. Overlapping patients or arms stop the sum. Score the original ten expected legs separately from this illustrative equation. |

## 3. Exact topology, weighted sheaves and falsifiable cavities

### 3.1 Which cells exist

Construct a finite ordered simplicial complex $K_g$ per compatible scope and guard. Vertices are typed keys for entities, frames, mechanisms or constraints. A simplex means **joint incidence under one witnessed relation**. A binary relation gives an edge. A jointly witnessed triple gives a face. A four-way joint mechanism gives a tetrahedron. Keep orientation, signs and roles in a parallel incidence table. Insert all nonempty faces of a licensed simplex with inherited provenance and a flag distinguishing derived incidence from an independently asserted claim. No graph clique creates a higher cell. For example, a hyperedge with three inputs and an output licenses joint incidence only if all four roles are actually required under one guard. Alternatives in an OR gate cannot fill a tetrahedron. Larger hyperedges stay as typed factor stars unless explicit smaller projections are licensed. Merge parallel support in the complex while preserving the multigraph for transport. Same vertices with incompatible meanings occupy different guard/relation slices. Report the representation limits.

Index by semantic tuple in increasing dimension. For $k=1,2,3$ set $B_k[v_0\ldots\widehat v_i\ldots v_k,\sigma]=(-1)^i$. Verify $B_{k-1}B_k=0$ by cancelling the two deletions of each pair. For each connected component, reduce the matrices over $\mathbb F_2$ exactly with bit-packed `Vec<u64>` columns. Report the coefficient field explicitly. This gives neither integral torsion nor real-valued sheaf Betti numbers.

$$H_k(K;\mathbb F_2)=\ker B_k/\operatorname{im} B_{k+1},\qquad
\beta_k=n_k-\operatorname{rank}B_k-\operatorname{rank}B_{k+1},\quad k=1,2.$$

```text
for k in [1, 2]:
    image = echelon(columns(B[k+1]))                 # k-chain pivots
    pivots = empty map
    for j in sorted k-cells:
        c, z = B[k][:,j], unit_bit(j)
        while c != 0 and highest(c) in pivots:
            a, t = pivots[highest(c)]
            c ^= a
            z ^= t
        if c != 0: pivots[highest(c)] = (c,z)
        else:
            u = reduce(z, image)
            if u != 0:
                emit_class(z)
                insert_reduced(u, image)
```

Tracking the identity columns guarantees $B_k z=c$. Zero columns form a kernel basis by distinct last coordinates. Seeding the second reduction with boundaries discards precisely the trivial classes. Compare emitted count to the rank formula. For a displayed class independently check $B_kz=0$ and produce a dual cochain $w$ by solving $B_{k+1}^\top w=0,\ z^\top w=1$ over the same field. The latter is impossible for a boundary. Retain row operations to obtain these duals or solve for at most eight displayed classes per component. No shortest-cycle claim. Skip whole oversized components, with counts. Never truncate faces and then report a manufactured void. Missing text or partial coverage limits the claim to the observed complex.

| Fixture | $(n_0,n_1,n_2,n_3)$ | $(r_1,r_2,r_3)$ | $(\beta_1,\beta_2)$ |
|---|---|---|---|
| Three edges only | (3,3,0,0) | (2,0,0) | (1,0) |
| Same triangle with a face | (3,3,1,0) | (2,1,0) | (0,0) |
| All six pairs on four vertices | (4,6,0,0) | (3,0,0) | (3,0) |
| Four jointly witnessed triples, missing common mechanism | (4,6,4,0) | (3,3,0) | (0,1) |
| Identical shell plus a witnessed four-way cell | (4,6,4,1) | (3,3,1) | (0,0) |

For the shell, $z=ABC+ABD+ACD+BCD$. Every edge occurs twice. With no 3-cell, the selector of any one face is a valid dual. A filling kills the class. This is the minimal example of a 3D blind-spot candidate. Promote it to a *question* only when a common typed obligation, independent origins and an observable four-party test exist. Ask for the joint constraint and cite the four faces. Shells lacking such a license remain counts. A larger mod-two cycle may be non-manifold. Check connected support, two incident faces per support edge and a connected cycle at each vertex link before using “closed surface”. No claim about a physical interior follows.

### 3.2 What a loop or a Hodge residual means

Associate compatible cells with stalks of at most four comparable coordinates. Use rational restrictions $R_{\sigma\tau}$ from face to coface, given by coordinate selection and licensed scale maps to a common unit. Check path composition on every diamond. With non-flat transport retain a graph comparison and record its defect. Do not build a cochain differential on that slice. For affine shifts use homogeneous coordinates or keep the offset on the right side. Define

$$ (d_k x)_\tau=\sum_{\sigma\prec\tau}[\tau : \sigma]R_{\sigma\tau}x_\sigma,\qquad
 d_k^*=W_k^{-1}d_k^\top W_{k+1},\qquad
 L_k=d_{k-1}d_{k-1}^*+d_k^*d_k . $$

Use positive diagonal Hodge weights $W_{\sigma}=\min(4,\max(1,o_\sigma))/(1+|P_\sigma|)$ for $o_\sigma$ distinct origins. Weights affect ranking only. Compatible restrictions give $d_{k+1}d_k=0$. The weighted energy is $\langle x,L_k x\rangle_W=\|d_{k-1}^*x\|_W^2+\|d_kx\|_W^2$. This is a discrete exterior derivative and weighted adjoint on observed cells. It requires no embedding in Euclidean space.

For an observed edge offset vector $b$, fit $d_0 x\simeq b$ on fixed training cells. Use at most eight matrix-free gradient steps from zero with step $1/\max(1,\|d_0^\top W_1d_0\|_\infty)$, computed or conservatively upper-bounded by absolute row sums. Report residual and normal-equation defect. Only a converged least-squares residual is orthogonal to the image, and only a closed residual is harmonic. A large diagnostic residual is a hint. Proof requires a replayed constraint. Keep `sheaf.rs:holonomy`, `sheaf.rs:scan_tensions`, `sheaf.rs:tarski_tighten` and `sheaf.rs:coverage_map` as sign, interval and coverage controls.

A nonzero $H_1$ can have perfectly consistent rates $2,3,1/6$. Replacing the last by $1/7$ gives $6/7<1$ on a positive directed upper-bound cycle. Multiply the inequalities to get $x\le(6/7)x$ for $x>0$, a contradiction. Verify via `certify.rs:strict_cycle` even when a face kills the topological loop. Check both orientations and price all premises. A directed cycle of citations calls for an independent root check. A price loop needs executable bid/ask, capacity, timing and fee assumptions to be called arbitrage. Keep all three tests distinct.

## 4. Structural JEPA with an off switch

### 4.1 Prediction task, leak barriers and an implementable estimator

The target is the structural role of a neighbor given another endpoint, a directed relation and local context. Both encoders output the same compact coordinates. The target encoder is fixed. A small fitted predictor learns the conditional mapping inside one vault. This is a joint-embedding predictive **analogue** with graph neighborhoods and two levels (local roles, then boundary structure). It has no pretrained encoder, latent action learner, backpropagation through target features or claim to implement neural H-JEPA. It does not predict prose.

Build a bipartite incidence graph of claims/laws and typed ports. For every licensed binary incidence or bounded hyperedge role, propose one ordered example $(x,r,y)$ per selected pair. Order by canonical content, limit two pairs per hyperedge and collapse equivalent roles from a single origin. No negative sampler is needed. The relation $r$ is the tuple of direction, role and operator class, with a fixed coarse parent (direction and operator). Text, numerical magnitudes, source title, document order, observer, user draft, proposals, generated conclusions and gold outcomes are prohibited features.

For a port $v$ let $z(v)\in[0,1]^{16}$ have these columns in fixed order. Ratios use zero on empty support and a separate support mask. Every count is over distinct typed incidences. Retain one mask per coordinate so an absent role is distinguishable from a known zero.

| Columns | Values |
|---|---|
| 0–3 | One-hot stock, flow, intensive, other |
| 4–7 | Incoming, outgoing, inhibitor and required-input counts, each clipped at eight and divided by eight |
| 8–11 | Fraction of incident laws using additive, product, bound and temporal operators |
| 12–15 | Dimension rank (nonzero unit exponents, capped at four)/4, known compatible-window fraction, independent-origin count capped at four/4, fraction of incident control rows with all required roles bound |

For heterogeneous vertices define “other” and retain masks for unobserved coordinates. Compare only a common, nonempty observed coordinate set fixed per relation stratum. Require at least four varying coordinates after screening. An optional extension substitutes two incidence columns with training-only local Hodge residual rank and shell incidence. Test it separately. Eigenvector sign or rotation is never an identifier.

**Masking protocol.** Partition query families by the connected closure of shared quoted span, mirror, extraction lineage on the same span, duplicate relation and its inverse or derived restatement. Keep all examples sharing an origin document in one fold. Use four balanced folds by decreasing group size and content digest. A giant group may force abstention. For fold $f$, remove held-out groups and all their dependent evidence before constructing the training graph. For feature construction mask the relation family being predicted (including inverse, duplicate and derived edges) for *all* examples of that family in that fold. Build the features once per masked graph, at most eight coarse families. Training pairs are labels from the remaining groups. For testing, resolve endpoint IDs through the frozen projection and use only their surviving neighborhoods. The predictor sees $x,r$ only. Reveal $z_y$ only for scoring. Drop an example if either endpoint has no independent support. Count every drop and record prediction coverage. No shell, normalized frequency, calibration statistic or fitted parameter may have seen a masked edge. A probe that changes just its wording, amounts or number of mirrors must leave the model unchanged.

**Estimator.** Use one context vector $u=[1,z_x]$ of width $p=17$. Fit a multi-output ridge map for the coarse relation on training rows, then a fine map shrunk to the coarse map. With $U$ row-stacked and $Y$ the fixed target embeddings,

$$W_r=\arg\min_W\left(\|U W-Y\|_F^2+\lambda\|W-W_0\|_F^2\right)
=(U^\top U+\lambda I)^{-1}(U^\top Y+\lambda W_0).$$

Use $\lambda=4$, and $W_0=0$ for the coarse fit. For a fine fit use the coarse fit from the same training fold. Prefer coarse if fewer than 32 eligible fine examples. Require 64 coarse training examples and four independent training origins, cap fine models at 16, and require eight eligible held-out examples to report a fold metric. These are proposed defaults, frozen before evaluation. The positive ridge makes the Gram matrix strictly positive definite in exact arithmetic. Solve with fixed-order $LDL^\top$ and triangular solves. No inversion. Reject a nonpositive pivot or failed residual check.

For reproducible ranking, encode inputs on a $2^{-12}$ grid, use checked signed `i128` products and accumulations, round to nearest even at a documented $2^{-32}$ internal grid after each multiply/divide, fix loop order and abort on overflow. Verify $\|(U^\top U+4I)W-(U^\top Y+4W_0)\|_\infty\le 2^{-14}(1+\|U^\top Y+4W_0\|_\infty)$. Floating-point display is separate. The estimator is approximate. Rational proofs never consume its predictions.

Let $s_j^2$ be the training variance of target coordinate $j$, and $J$ the eligible varying columns. Center nothing on the test set. Use the energy

$$E(s_x,r,s_y)=|J|^{-1}\sum_{j\in J}\frac{(z_{yj}-u W_{r,:,j})^2}{\max(s_j^2,1/64)}.$$

Use a within-stratum midrank of out-of-fold energies (at least 32 scores) as salience. Require the upper decile, a distinct origin pair and a specific lost constraint, changed outcome or testable role mismatch for a packet. High energy alone cannot create a link or calibrate an alignment. This score has no posterior-probability interpretation. Example with one supported coordinate for arithmetic only, prediction $1/4$, target $3/4$, variance $1/16$, gives a contribution of 4. An exact repeat contributes zero.

### 4.2 SIGReg-inspired diagnostics and an adversarial comparison

On **training** embeddings evaluate the covariance $C$, active variance ($C_{jj}\ge1/256$), maximum absolute off-diagonal correlation and participation rank $r_{\rm eff}=(\mathrm{tr}\, C)^2/\mathrm{tr}(C^2)$. If total variance is zero, $r_{\rm eff}<3$, or fewer than four columns vary, disable prediction. Remove the later column of a pair with $|\rho|>0.98$ in fixed order and recheck. Require both target and context to pass. Report the same diagnostics on held-out predictions to detect a constant predictor, without refitting.

For a projection diagnostic, center and scale active columns by training means and standard deviations. Derive 16 fixed sign directions from a versioned SHA-256 seed and normalize by $\sqrt{|J|}$. For $t\in\{1/2,1,2\}$ compute

$$D=\frac{1}{48}\sum_{u,t}\left|n^{-1}\sum_i\exp(i t\,u^\top \tilde z_i)-\exp(-t^2/2)\right|^2.$$

For deterministic diagnostics specify integer square root on scaled integers, fixed precision, rational constants for the three reference values and range-reduced fixed-order sine/cosine series (12 terms on $[-\pi/2,\pi/2]$). Mark invalid on overflow. Do not use a platform library transcendental to break a tie. A large $D$ is a distribution warning. Discrete roles need not be Gaussian. Artificially whitening four repeated categories or injecting noise cannot rescue a failed rank test. This diagnostic is not the training loss.

**Kill test.** Freeze folds and compare weighted mean squared prediction error per independent origin against a training-only relation mean, degree/role nearest neighbor, shuffled target and the same ridge without higher-order columns. A model must improve over the better non-shuffled baseline by at least 10% on held-out vaults and beat shuffled targets. Recompute with the identical eligible set, then score missing coverage separately. On eight-document vaults abstention may dominate. The hypothesis is that an atypical role with a retrievable constraint supplies information unavailable from lexical distance. A prompt with the full corpus may already infer it. Only randomized V1/V2 comparisons can distinguish those cases.

## 5. WorldProgram and independently replayable counterfactuals

### 5.1 Compile once, interpret under a declared regime

The existing `sim.rs:evaluate_formula`, `sim.rs:resolved_cells` and `sim.rs:propagate` support cell overrides and qualitative reachability. `scale.rs:audit_stock_flow_bridge` uses a floating tolerance. `scale.rs:audit_vault_covered` provides useful coverage counters. `manifold.rs:sweep_manifold_2d` samples a bounded grid and `manifold.rs:tornado_1d` compares endpoint ranks. Preserve these as exploratory baselines. `worlds.rs:from_analysis` constructs repair alternatives, with a bounded search via `worlds.rs:hitting_sets`. A repair drops suspect evidence. An intervention replaces a declared mechanism. Keep separate IDs, results and budgets.

Proposed closed IR. All arrays have validated lengths, all indices must resolve, each node carries a frame and the support/premises of §2. Every artifact is inert data. Numeric identifiers are local to a versioned canonical program.

```rust
type Var = u32;
enum Op {
    Observe(LeafId, BoxQ),
    Parameter(BoxQ),
    Affine(Vec<(Var, Rat)>, Rat),
    Product(Var, Var),
    Quotient(Var, Var),
    Lag { previous: Var, ticks: u16 },
    Select { guard: GuardId, yes: Var, no: Var },
}
enum Rule {
    Defines { to: Var, op: Op, license: LicenseId },
    Equals(Var, Var), AtMost(Var, Var),
    Needs(GateId, Vec<Var>),
    SignOnly { from: Var, to: Var, sign: i8 },
}
enum Query { Base, Do(Var, BoxQ), Shift(Var, BoxQ), Regime(GuardId, bool) }
struct WorldProgram { schema: u16, frames: Vec<Frame>, rules: Vec<Rule>,
                      order: Vec<Var>, support: Vec<Support>, targets: Vec<Target> }
```

1. Bind active, printed, uniquely resolved operands against `balance.rs:Frame::printed`, `balance.rs:Frame::bridges`, `balance.rs:Frame::tables` and `quantity.rs:trace_bridges`. Refactor these producers to yield licensed rows *before* display truncation. Reuse their native checks. Never parse an English finding back into code. Project cost-one overlays into an explicitly requested premise layer.
2. Type-check dimensions, windows, signs, variable bounds and guard intersections. Allow a dimensioned scalar by making its coefficient an explicit unit-bearing variable and using Product. Addition requires matching frames. Multiplication adds unit exponents, division subtracts them. Convert before composing. Each numeric definition has one owner. Mere equality, an unquantified sign or an open gate remains a check, sign or prerequisite. A directed cause with no measured transfer function cannot be simulated numerically. Inputs must carry a source or scenario license. Treat a controllable root as a parameter whose baseline value is observed, so a cut does not remove its evidence history.
3. Compute strongly connected components with iterative DFS. Topologically order their condensation and keep reverse dependencies. A delayed edge crosses time slices with explicit initial conditions, at most eight ticks. No algebraic self-causation from a lag lacking initial state. A simultaneous linear component can be tested for feasibility. It yields a causal prediction only with a licensed structural direction and a unique solution (verified full-rank elimination for point inputs). Nonlinear feedback, unknown guard, cyclic definition without a unique solution or ambiguous clock gives a typed unknown.
4. Execute the base model first. Record assumed exogenous intervals and measured outcomes separately. `Do(x,I)` cuts only the structural assignment into $x$ and binds $I$. It leaves independent constraints in force. Historical downstream observations remain base checks and comparisons, never fixed counterfactual outcomes. `Shift` changes a declared exogenous input, or runs a labeled sensitivity scenario. `Regime` substitutes only a licensed guard and invalidates dependent nodes. State evolves as $s_{t+1}=F_{g,t}(s_t,u_t)$ using the same exogenous symbols in both runs except for the intervention. Without a specified structural model, common disturbances and a feasible base, label results as stress tests or unresolved. No observational causal identification claim.
5. Evaluate only dirty descendants, then rescan their incident constraints. Use `rat.rs:Rat::new`, `rat.rs:BoxQ::literal`, `rat.rs:BoxQ::mul`, `rat.rs:BoxQ::div` and `rat.rs:BoxQ::meet` with checked reduced `i128` arithmetic. Use a canonical ordered map of at most 32 shared source symbols for affine outputs. Combine like coefficients before taking endpoint extrema. If expression width exceeds the cap, fall back to a marked outer interval. For nonlinear operations the safe delta is $[l'-h,h'-l]$. A common-variable affine delta is tighter. For $y=x-x$ it must be zero. Never call a wide enclosure an exact attainable range.
6. Express linear checks as $A x\le b$ using `certify.rs:Row::bounds` and `certify.rs:Row::equality`. Use `certify.rs:solve_tree` only on its eligible aggregation trees. Otherwise cap `certify.rs:solve_phase1` at its existing 32 variables, 96 rows, 256 pivots. Replay `certify.rs:verify_point` or `certify.rs:verify_dual` against the original rows, checking $y\ge0,\ A^\top y=0,\ b^\top y<0$. A minimal explanation additionally needs `certify.rs:minimize_iis` and `certify.rs:verify_iis`. Respect the existing group/display caps. A witness of feasibility is not an extremum. Never infer a counterfactual value from an arbitrary feasible point. Propagate overflow, width, invalid division and work limits as unknown, never as a successful check.

**Trace.** For every target return base, intervened, delta, changed ancestors, comparison with historical observation, per-row slack $s=b-Ax$, crossed thresholds, premise list, proof references and coverage. A constraint is certainly violated for $\sup s<0$, certainly slack for $\inf s>0$, exactly binding for $s=[0,0]$ and otherwise unresolved at the boundary. Given a scalar stress $t\ge0$ and exact affine slacks $s_i=a_i-b_i t$ with feasible base, the first limiting face is $\min_{b_i>0}a_i/b_i$ in the licensed interval. Report ties and strictness. With uncertain intercepts use outer brackets, and never divide by a slope interval containing zero. For a proven monotone non-affine response use at most 16 exact midpoint tests and return the surviving bracket, stopping on indeterminate sign. A non-monotone sweep can show sample flips only.

### 5.2 Minimal portable replay

Suppose a licensed mechanism defines $y=g-c$, with fixed inputs $g=100$, $c=8$, and an independent requirement $y\ge90$. Intervene on the controllable $c$ with 13. Then $y=92\to87$, $\Delta=-5$, slack $2\to-3$. The tipping **level** is $c=10$, i.e. an **increment** of 2. Equality still passes. If $g\in[99,101]$ is shared, the two boxes become $[91,93]$ and $[86,88]$. Direct interval subtraction gives $[-7,-3]$, but cancellation gives exactly $-5$. Losing the direction license must disable causal language even though the arithmetic can still be checked.

Export canonical JSON on stdout, with rationals as the existing `["n","d"]` decimal strings, positive denominator, canonical reduction, schema, source and program digests, normalized byte ranges, relevant rule DAG, closure of premises, checked base and scenario traces and claimed results. Use sorted arrays with stable ordinals. Reject extra fields, duplicate keys, cycles outside the declared simultaneous blocks, stale bindings and unsupported versions. Never copy a personal path, free-form executable expression or secret into code. The following self-contained Rust 2024 example is the complete arithmetic checker for that one point-valued slice. It deliberately accepts no source code or external files.

```rust
#![forbid(unsafe_code)]
fn main() -> Result<(), &'static str> {
    let (g, c, bound, intervention) = (100_i128, 8_i128, 90_i128, 13_i128);
    let sub = |x: i128, y: i128| x.checked_sub(y).ok_or("overflow");
    let base = sub(g, c)?;
    let after = sub(g, intervention)?;
    let level = sub(g, bound)?;
    let trace = [base, after, sub(after, base)?, sub(base, bound)?,
                 sub(after, bound)?, level, sub(level, c)?];
    if trace != [92, 87, -5, 2, -3, 10, 2] || sub(g, level)? != bound {
        return Err("invalid certificate");
    }
    println!("{trace:?}");
    Ok(())
}
```

The production exporter specializes a fixed safe template with only validated integers, opcodes and indices, includes the reduced-rational primitives and interval checker, and prints source to stdout. No compiler invocation by inspection. The independent interpreter specification below also works without a trusted optimizer.

```text
verify(bundle, supplied_sources):
    validate_schema_limits_and_canonical_numbers(bundle)
    if sources present: check every digest, byte slice, type, role, sign and guard
    otherwise: mark evidence_unverified
    regenerate the dependency order and equation rows from the licensed inputs
    recompute the union of premises for each row
    for pass in [base, scenario]:
        restore shared inputs, apply exactly the named cut or perturbation
        evaluate the ordered operators with canonical checked interval arithmetic
        check all row slacks, duals or feasible points in original coordinates
    recompute difference, binding set, flip bracket and all coverage flags
    reject unless the entire claimed trace matches
    return evidence_verified_and_replayed or arithmetic_only
```

A digest binds a bundle to bytes. It cannot establish a correct semantic reading. Tests must mutate each operand, source span, sign, guard, coefficient, claimed delta, proof group and premise separately. Missing source bytes permit arithmetic-only replay. Keep those cases out of evidence-verified wins.

## 6. What reaches a reader

### 6.1 Evidence identity before page ranking

Use `conservation.rs:census_sources`, `causal.rs:canonical_sources` and the origin logic in `gates.rs:cluster_origins`. Define two keys. The strict evidence key is (canonical source digest, byte range, exact normalized quote, role, stance, guard). A display equivalence key also groups mirrors and equal normalized text across extractor IDs, preserving negation, inequalities, signs, decimal boundaries, percent versus points, units, dates and case-sensitive symbols. Retain all attesters. When identical bytes have conflicting interpretations show one disagreement with two parses. They supply one view. A quotation copied by a second document is a provenance lead, never new parallax.

In `gates.rs:conditions` remove same-evidence hits **before** testing `hits.is_empty()` per condition member. Then group by condition and member. Require a distinct, in-scope, active answer with an explicit disposition or a grounded referent addressing the required predicate. A term match is “mentioned”. Preserve unresolved inhibitors even if other members were answered. Keep contrary answers visible. This changes the gate itself and survives every renderer. Test split observations of the same sentence under two lineages, equal quotes at shifted offsets, a true second sentence in the same document and a denial. Only independent origins count as distinct views.

In `gates.rs:sentence_census` keep denominators, filtered reason totals and raw offsets. Before taking the sample quota, reject Unicode whitespace/punctuation-only spans, Markdown rules, a metadata key followed only by a URI, separators and table label rows with no asserted content. Use structural tests (column syntax, neighboring delimiter and data rows), never a sector stop list. Keep a short CJK assertion, a signed inequality and a value-bearing row with its header. Classify uncertain fragments as raw drill-down only. Run this predicate also at `deal.rs:extract_candidate`. Include the supplied URL, comma, repeated equals and ASCII header cases as regressions, with raw counts conserved.

### 6.2 Discrepancy and next-best view

An observer $i$ sees a guarded projection $Y_i=P_i X+\epsilon_i$ of a common vector of licensed state variables. $P_i$ selects or aggregates coordinates in a declared chart. The observation is a box, with error already included. This is an observation model, with no assumed camera location. A third genuinely independent linear view can lower nullity from one to zero. For example $[1,0,0]$, $[0,1,0]$ and $[1,1,0]$ have rank two. Asking for $[0,0,1]$ adds a dimension. Another copy of the sum adds none. Compute rank increments by checked elimination on local rows of width at most 32.

Join exact frame keys first, then use a one-coordinate-deleted index for entity definition, basis, window, denominator and deduction contrasts. Never compare the numbers when the missing coordinate lacks a licensed map. Emit the first missing bridge with both excerpts. For common scalar images $I=[a,b]$ and $J=[c,d]$ define
$g=\max(0,a-d,c-b)$, and $p=g/(\max(b,d)-\min(a,c))$ for positive span, otherwise zero. Example $[90,92]$ versus $[96,98]$ yields gap 4 and parallax $1/2$. Record the exact sign, coarse survival, unchanged coordinates and lost independence. Numeric parallax is scale invariant for a shared positive unit conversion. Conditional transport keeps the price. Joint inconsistencies invisible pairwise go to the exact row checker. A view whose removal changes a certified threshold or resolves a conflict is actionable. Limit leave-one-origin-out replay to the top eight incident groups, marking the rest untested.

Form at most 32 questions per decision block from missing cut legs, frame differences, active conditions and independently licensed shell closures. Each question names a single observable, possible answers, units, window, required origin, motivating pair and the decision it distinguishes. Example, “For the same settlement window, does the reported 92 MWh already exclude the 8 MWh deduction?” Never ask for an inferred cause. Use at most 12 surviving alternatives from one complete repair component or an explicit scenario list. Do not multiply worlds across components.

With supplied prior $\pi_h$ and complete normalized likelihood rows $L_{ho}=P(o\mid h,q)$ compute $p_o=\sum_h\pi_h L_{ho}$ and
$$I(q)=\sum_{h,o \,:\, \pi_h L_{ho}>0}\pi_h L_{ho}\log_2(L_{ho}/p_o).$$
For a decision target use the same expression after grouping hypotheses by decision and marginalizing the joint table. Exactly two equiprobable regimes giving opposite deterministic replies yield one bit. Identical rows yield zero. A declared rational uniform prior is a scenario. Validate all rows, nonnegative finite entries, common outcome schema and completeness before computing. Keep `manifold.rs:rank_signposts` as a control with its uniform prior and natural-log units. Avoid claiming a calibrated prior from its default.

For a reproducible maximum compare in bits using rational input and outward log enclosures. Reduce a positive argument to $2^k m$ with $1\le m<2$. For $z=(m-1)/(m+1)$ use $2\sum_{j=0}^{11}z^{2j+1}/(2j+1)$ with remaining error at most $2|z|^{25}/(25(1-z^2))$. Bound $\ln 2$ the same way at 2. Use fixed-point directed division and rounding at each operation, with error intervals or Unknown on overflow. If enclosures overlap report an unresolved tie set and select a deterministic representative. A strict lower bound above every other upper bound certifies the best of the enumerated questions. Entropy reduction is distinct from Euclidean volume.

Without calibrated probabilities, partition the feasible hypotheses by possible answers $H_o$ (overlap allowed). Rank by the worst-case number eliminated, $|H|-\max_o |H_o|$, then the number of cross-decision pairs with disjoint answer sets, exact rank gain, independent roots and lower cost. No EIG number then. If worlds are incomplete, label a local discriminating question with no global optimality claim. `crux.rs:lexical_contrast` and `crux.rs:diagnosticity` currently measure lexical difference. Add a separate basis field for the new quantity. Never silently reinterpret the old score.

### 6.3 Complement and six-card dealing

**Vantage.** Keep a whole-corpus audit of definitions, time boundaries, units and denominators, calculation scope and contrary evidence. For the replacement arm implement those five passes inside the engine, returning evidence deltas and explicit coverage holes, with no copied placebo text. For the additive arm leave the original checklist untouched. `vantage.rs:Draft::mentions` or a repeated entity name cannot suppress a finding unless the draft also binds the relevant sides, predicate, polarity and scope. Explicit citations lacking the contrast still need the question. Use one structured candidate per obligation, including the two original spans, bridge or missing coordinate, check, impact, caveat and best observation.

Before `vantage.rs:Page::finish` reserve space for one pivotal decision and one independent cross-document audit if available. Select whole packets with descending priority (verified flip, hard inconsistency, unresolved frame, licensed joint gap, corroborated anomaly, then prose). Within a tier maximize newly covered obligations, then independent origins per rendered token, then query match, capped surprise percentile and semantic digest. Recompute marginal coverage for up to eight packets. Suppress redundant Addressed examples by default. Charge headings, line breaks and omission note with `view.rs:estimated_tokens`. Keep the existing 600 estimated-token ceiling and log actual external tokenizer counts in the experiment. An empty delta is a legitimate result. No metadata filler. Show one global threshold warning and human-readable labels, with IDs in structured drill-down only.

**Deal.** Replace one-ID friction selection with a packet of two disjoint, equalized, verbatim-backed cards that jointly expose a specific hinge. Examples include a boundary plus its deduction, a conversion plus the observation it changes, or two facets on opposite sides of a supported cavity. Preserve the complete shell proof in the private key. A latent outlier requires an independent structural witness. A pair with no discriminating constraint is ineligible even if its words are far apart.

For four hands of six, assign one high-confidence pair to each hand before second pairs. Then choose a complementary pair or two rare structural examples and fill remaining slots with independent observations. Require globally disjoint content keys and no reuse of a leaf through a different packet. Do not split a pair, pad a sparse hand with a duplicate or count a standalone remote card as friction. For hand $h$ and feasible packet $p$, maximize the following integer score greedily in rotating seeded hand order,

$$8\,\mathbf1_{\text{new verified break}}+4\,\mathbf1_{\text{new testable role gap}}
+2\,\min(2,\#\text{new origin roots})+\min(2,\#\text{new mechanisms})
+\mathbf1_{\text{eligible surprise}}-3\,\#\text{repeated mechanisms}.$$

Tie-break using the seed and ordered content digests. Cap packet candidates at 512 and track every exclusion. A second deterministic pass tries one-for-one equal-size swaps that strictly improve the least-covered hand, capped at one sweep. If the primary quotas fail, return a shortfall/fallback count and score it in the experiment. Keep `deal.rs:equalize_quote` and flat plain prose. Hide scores, order cues, generated explanations, topology, labels, machine IDs and source titles from generators. Shuffle the six chosen cards by a precommitted independent seed. The private key binds card hash to original span, packet, premise and replay result. The comparison is selection alone. An explanatory-card variant requires its own matched control.

`motif.rs:bisociate` already ranks rare relation shapes and `motif.rs:false_discovery` estimates a shuffled null. The 32-node exemption in the current filter makes a small-graph return exploratory. Log it as such. Cap the structural comparator at the existing 384 shapes and 20 rounds. For a new profile rebuild inside scope, since graph construction before pair filtering can otherwise let unobserved material influence the null. Never use out-of-scope graph context as training data.

## 7. Two bottlenecks that geometry cannot repair by itself

### 7.1 Recover literal meaning before increasing storage

The pooled denominator is 2,365 emitted observations plus 34 deterministic rows. The baseline stored 1,557, losing 842. v4.0 stored 1,731 and v4.1 stored 1,804. Thus $(1804-1557)/842=29.33\%$. To reach 50% requires **1,978 stored, a net +174**, recovering at least $174/336=51.79\%$ of today's raw failures if all else is fixed. Raw failures are 112, 178 and 46 for the three domains in report order. The other $128+106+25=259$ rejections stay protected. Even perfect recovery of the 336 yields only 2,140 stored or $583/842=69.24\%$ cumulative under this contract. Counting multiple fragments per row would distort this target.

**Triage before writing grammar.** Replay immutable observer outputs, original normalized texts, windows, parser layout, lineage and the 34-row deterministic path. Give each row a stable ID. Produce an exclusive table of first failing stage, raw shape, parser stop, accepted legacy result, recovered value, matched byte spans, precision, type, basis and subsequent placement. Cluster failures by token classes and operator skeletons with amounts and names erased. Use a separately labeled development collection for rule selection. Have blinded readers classify the frozen failures with the grammar locked. If fewer than 174 are uniquely recoverable, record an infeasibility result for V6. Never relax the guards or regenerate model outputs.

**Proposed bounded grammar.** At the existing `extract.rs:component` fall-through use a scanner on fully matched, verbatim substrings. Limit new parsing to 128 tokens, depth four, two numeric endpoints and eight candidate readings. Preserve character-to-byte mapping under typographic normalization. Exceeding a limit returns a typed refusal. The original successful parse takes precedence unless an explicit migration fixture proves an error.

```text
literal := atom | matched_range | center_dispersion | qualified_measure
atom := signed_decimal [exact_exponent] [unit_expr]
matched_range := atom range_separator atom
center_dispersion := atom plus_minus atom
qualified_measure := atom bounded_note
unit_expr := known_atom [power] { ("*" | "/" | middle_dot) known_atom [power] }
```

1. Start with a reject histogram. Candidate additions include scientific notation with a printed exponent, qualified interval endpoints with an explicitly shared unit, and separated scale/denominator typography. Demand a unique full-consumption parse and exact dimension/scale agreement. Reject an ambiguous decimal locale, one-sided censoring without a new bound type, unrelated second magnitude, qualifier that changes a population, guessed multiplier, unbounded recursion and a date/code masquerading as an interval. A printed dispersion is not automatically a confidence bound. Without a licensed uncertainty interpretation, keep its original qualifier or refuse.
2. Share a typed parse among `extract.rs:literal_component`, `extract.rs:quantity`, `units.rs:parse_range`, `units.rs:canonical_unit`, `units.rs:extract_measures_spanned` and `rat.rs:BoxQ::measurement`. Add an exact token-to-quantum route for new formats so the legacy float compatibility check cannot turn a rounded display back into a proof. Cross-check the stored bounds, normalized unit, raw token and inferred denominator on round trip. Distinct parses that normalize to different meanings are rejected.
3. Preserve `extract.rs:contains_bounded_literal`, `extract.rs:record_period`, the outside-window rejection, date provenance and under-keyed quarantine. Keep `RH 50%`, `PD-L1 1-49%`, `€12 Mio`, `5% points` and `5%` inside `15%` refused under the supplied ambiguity conditions. Retain all v4.1 accounting-negative, note, unit, reciprocal and date regressions. Include negatives in Korean and other scripts and a control with two valid independent conflicting sources. Do not solve G3 by globally silencing conflicts.
4. Count a success only when its sole measurement survives the normal ingestion and fold. Report stored, uniquely grounded, exact-proof eligible, under-keyed, quarantined and actually used in a law separately. Keep the 34 deterministic rows fixed and reconcile every ID to exactly one terminal outcome.

### 7.2 Calibrated conditional alignment

**Reconciliation.** The frozen report gives 75+43+85=203 tasks, 10+5+34=49 false choices and 11+3+20=34 real yes answers. `align.rs:Pair::task` creates two options even for a real task. `align.rs:audit_tasks` counts a chosen decoy in either kind. `align.rs:add_hard_decoys` requires a full quota from `align.rs:decoy_quota` and a median difficulty at least as high as the candidate median before inserting separate hard controls. `decoys_issued` counts only the latter. Zero issued is compatible with 49 errors. An empty pool, a quota miss, collisions and a failed difficulty audit all produce different diagnoses. The report alone does not distinguish them per stratum. Likewise, the supplied friction pool counts (0, 1, 1, 2 for grid, customs, pharma and strategy respectively) and >80% remote share must be reproduced from private deal keys before causal attribution.

For each vault and relation log $M$ issued real tasks, $R$ accepted real choices, $D_i,D$ hard issued and answered, separately counted embedded and hard false accepts $V_e,V_h$, abstentions, retractions, digest collisions, pool sizes before/after every filter and difficulty distributions. `align.rs:knockoff_fdp` uses
$$\widehat{\mathrm{FDP}}=(V_e+V_h+1)M/(D\max(R,1)).$$
It returns no estimate at $D=0$ or $M=0$. `align.rs:overlay` uses the decoy gate when $D>0$ and $D\ge M$. Otherwise the current response path subtracts the claim's own trial and tests a one-sided binomial upper bound, then `align.rs:within_budget` checks summed risks. Thus a null estimate alone is not the entire block. A matched median does not prove exchangeability. A count of decoy selections among accepted choices is not a labeled false-merge probability.

**Redesign with two auditable outputs.**

* First build independent entity, measure and basis strata inside `align.rs:tasks`. Before seeing answers, block by relation, protected frame coordinates, sibling role, scope and period availability. Use anchored, unambiguous printed expansion, exact shared keys or explicit equivalence evidence to make a high-specificity candidate tier. Protect `align.rs:deterministic_anchors`, `align.rs:conflicting_choices`, recorded distinctness, negatives and same-document rivalry. A co-occurring bare expansion is insufficient. A confirmed proposition resolved directly by the evidence compiler is reported separately. It does **not** count as a statistical application.
* Build a relation-specific negative bank from independently witnessed incompatible identities, exclusive roles or disjoint defined quantities. `align.rs:distinct_entities` supplies candidates for adjudication. Different magnitudes, generic parentage and a model's “no” are insufficient negative proof. Check both choices on hard tasks. Mask all magnitudes and proxy clues identically with `align.rs:mask_numbers`. Reject identical masked choices, unbalanced context lengths and repeated source-family pairs. Preserve blinded two-option presentation, digest binding and abstention. No external vault contributes trials to this vault.
* Precommit candidate blocks of at most 16 real tasks by structural specificity, log overflow against the original population, and never retry a failed block after seeing outcomes. Demand the existing quota (minimum 20, maximum 32) of distinct controls per block. Within equal relation/role/window bins match sorted masked similarities by selecting the least hard unused control at least as difficult as each required real quantile. Require the entire empirical quantile curve to dominate the real one. Selection without replacement. If the bank fails, remain review-only. Do not synthesize easy negatives, recycle controls, pool classes or shrink $M$ after issuing tasks.
* For automatic application require $R>0$, all issued answers accounted for, $D=D_i\ge M$, successful matching, no digest or overlap errors, and the existing ratio screen on **final surviving** $R$ with full $M$. Recompute after conflicts. Multiple blocks share a preset vault budget $\sum_b\alpha_b\le0.20$. With one block, $M=4,D=20,R=2,V=0$ gives 0.10. With two errors it gives 0.30. A single noisy choice distribution can erase the gain. Keep the old fallback as a reported comparator only for this new mode.
* Add a separate **labeled validation** gate. Freeze the complete selection rule on development data, draw one uniformly sampled applied claim from each independent nonempty validation vault per fixed relation/risk tier, and adjudicate against external ground truth blinded to the score. For $x$ errors in $n$ vaults require the one-sided binomial upper limit $U$ solving $\sum_{j=0}^x {n\choose j}U^j(1-U)^{n-j}=\delta$ (1 for $x=n$ or $n=0$) to be at most 0.05. Use $\delta=0.05/K$ for $K$ prespecified tiers. For one tier, 0/59 gives 0.04951. For three fixed tiers, zero errors in 80 independent qualifying vaults per tier gives about 0.04989 after correction. This estimates vault-balanced selected-claim risk under independent matched vault sampling, not per-vault FDR or a guarantee under drift. Calibration labels are offline qualification, never new task responses. Disable unsupported tiers. Do not tune thresholds on this sample.
* Keep `align.rs:apply_responses` → `align.rs:project` → `align.rs:conditional` as a read-only fork computation. Bind all affected entity substitutions and both link endpoints back to their evidence and premise. Require the before/after `align.rs:cost_zero` digest, fork-only bundles, deterministic retraction and no new hard findings. Reject a stale policy or response set, masked-value leak or unlicensed application. Report evaluated proposals, qualified blocks, applied non-anchor claims, newly checkable laws and actual false merges. A large review queue is not yield.

## 8. Performance and integration

### 8.1 Measure the 56-document process before optimizing it

The 56-document, three-lineage regression is 319.2 ms (v3.1), 518.3 (v4.0), then 561.7/595.2 ms warm p50/p95. The 723.2 cold and 606.6 warm numbers are **one quiet pair**. The 116.6 ms difference is not an additional saving available on a warm run. The separate 50.1 ms read was a synthetic 6.92 MB ledger. None measures the time of a particular analysis function. Against 561.7, reaching 200 requires saving **more than 361.7 ms**, a speedup greater than 2.8085. If the immutable part alone costs 200, the plan fails. If 80 ms is irreducible, the remainder needs more than $481.7/120=4.014$ times acceleration. This arithmetic sets a stop rule for attractive micro-optimizations.

Extend `CLI/commands.rs:timings` on stderr with mutually exclusive spans. Inject a no-op or sampled span sink from the CLI, never write a profile from core. Collect input bytes, roots, anchors, distinct raw literals and cues, slots, rejected placements, conflicts, candidate joins, graph relaxations, solver pivots, analyzed components, output bytes and maximum group occupancy. No source text in telemetry. Compare aligned calls with instrumentation disabled for the release gate.

| Exclusive phase | Proposed p50 allocation | Experiment, triggered by observed cost |
|---|---:|---|
| Spawn, read-only open, prefix verification, fold, source load | 65 ms | `CLI/conserve.rs:source_texts` already reuses verified mirror text but clones strings. Borrow one body per digest and share a checked source manifest across census consumers. Retain full prefix validation. |
| Census, witness lookup, grading, fusion, residue and decoys | 30 ms | `conservation.rs:ledger_witnesses` already partitions by document and offset. Cache folded raw/clause and bounded cue tests from `conservation.rs:grade` by exact source, span and cue. Reuse in `conservation.rs:grade_and_fuse` and `conservation.rs:decoy_calibrate`. Cache remote hits and misses. `conservation.rs:residue` already shares sentence tokens. |
| Quotient, period placement and exact readings | 30 ms | `quotient.rs:Quotient::with_texts` checks support passages before walking headers. Intern `quotient.rs:name_key` and memoize `grounding.rs:context` by digest, evidence span, raw literal and grammar version. Share token sets for `facet.rs:printed`. Preserve source-specific semantics and the existing rational box cache. |
| Gauge, holes, facets, contrasts and slot grouping | 22 ms | Record `conservation.rs:gauge_report` relaxations per pass. Index arcs once and retain original scan order. Skip provably acyclic undirected parts only if certificate/order parity holds. Index `facet.rs:candidates` by exact source and disjoint interval endpoints, then reproduce its first legal pair in canonical order. |
| Balances, tables, transport and proof checks | 27 ms | `balance.rs:Links::members` scans aliases. Build a reverse multimap. Cache descendant membership used by `balance.rs:nested` per active partition. Index original PartOf endpoints once. `balance.rs:Frame::tables` scans all nodes twice per summary. Index by summary metric and cache validated columns by source/block/slot. `balance.rs:Frame::named` already has an index. Keep all proof groups. |
| Near, output formatting, serialization and exit | 16 ms | `near.rs:splits` pairs metrics and entities within period/dimension groups. Intern names, use origin bitsets and emit stable distinct pairs. `near.rs:from_analysis` returns actual items, so omitting pairs changes semantics. Avoid formatting unused human output on JSON requests. |
| **Total design allowance** | **190 ms** | 10 ms reserve. Phase medians are diagnostic budgets. Only whole-process observations pass V4. |

Test optimizations one by one. Prefer request-scoped reuse over a persistent cache. A mirror, modified header, changed period grounding, conflicting choice or changed scope must invalidate the corresponding memo entry. A directed reciprocal edge of one measurement is not an independent cycle. Keep exact multiplication, positive lower bounds and the existing cap of 32 displayed conflicts. Candidate reordering that changes a selected witness fails parity. In particular the conflict loop can remove a suppressed cycle without emitting a visible result. Budget actual iterations, including suppressed ones. No faster path may lower coverage, suppress an expensive proof, invoke the research modules eagerly, or replace a full run by `--brief`.

**Measurement procedure.** Freeze the release compiler, target, LTO, host, CPU power plan, command line, vault, text hashes, snapshot, output mode and stdout sink. Run the original command used for Suite 1 plus full JSON parity. Measure fresh process spawn through EOF and verified exit. Use three independent sessions, each with five warm-ups and 51 balanced, randomized adjacent baseline/candidate pairs per corpus. Record every run and nearest-rank median/p95. Include a one-sided 95% paired interval by resampling adjacent blocks within sessions with a fixed seed and 10,000 resamples. Report cold/no-snapshot separately on prepared copies, no cache construction by inspection. Compare canonical reports with a versioned allowlist for genuine new evidence and trace every difference. Recheck the 100-document sparse corpus and a dense 500-document stress case. A fast partial read fails.

### 8.2 CLI, MCP and one-way companion

Proposed command surface with illustrative argument values, all inspection output on stdout.

```text
onto --dir VAULT --json world check --inquiry Q
onto --dir VAULT --json world run --inquiry Q --do x=13 --unit U
onto --dir VAULT --json world run --inquiry Q --regime r=off
onto --dir VAULT --json world run --inquiry Q --shift x=2 --unit U
onto --dir VAULT world export --inquiry Q --format rust
onto --dir VAULT --json world verify --stdin
onto --dir VAULT vantage --complement DRAFT --budget 600
onto --dir VAULT deal --hands 4 --per-hand 6 --seed S
```

Add the subcommand at `CLI/main.rs:run` and inspection dispatch at `CLI/conserve.rs:execute`. Reuse `CLI/conserve.rs:known_scope` and `CLI/conserve.rs:source_texts`. Resolve typed slot IDs in the requested scope only. Unknown, stale or ambiguous variables, extra fields, invalid decimal/exponent, wrong unit and unsupported limits fail closed. Distinguish successful evaluation with explicit unknown coverage from an invalid request and a rejected proof. For new commands reserve exit 0 for evaluated reports, 2 for invalid requests, 3 for verification failure and 4 for incomplete mandatory verification. Preserve legacy exit codes. A failed law is a valid computed result. No command executes an exported script.

**Eight tools exactly.** Keep `onto_view`, `onto_drill`, `onto_compare`, `onto_branches`, `onto_crux`, `onto_sim`, `onto_propose` and `onto_verify`. Add only a tagged `world` action to `onto_sim` in `CLI/mcp.rs:tools_list`, validate a closed `mode/query` object at `CLI/g3.rs:call` and share the CLI interpreter. Return compact packets through existing view/compare/crux responses when requested. No ninth tool, arbitrary paths, source compilation, server callbacks or new proposal kind. Exercise both supported protocol negotiations and compare names and count. Keep proposal writes separate from all inspection.

**A subtle existing boundary.** `CLI/main.rs:store_or_die` uses `store.rs:Store::open`, which can create a ledger. Existing MCP startup takes this path. `store.rs:Store::load_state_readonly` alone can call `store.rs:Store::offer_snapshot` on a writable handle. For inspection use a lazy reader from `store.rs:Store::open_existing_readonly` and the read-only state path, including MCP startup, dispatch in `CLI/mcp.rs:call_tool` and verification. Prefer a ledger-only reader for operations that need no SQL. For indexed queries forbid on-disk temporary files, sidecars or index initialization. If safe read-only access is unavailable, fail with a stale/unavailable index. Never repair or open a writer because an inspection failed. Open a separate existing writer solely for an explicitly authorized proposal. Preserve the queued proposal semantics.

The current `deal --key-file` branch writes outside the vault. In v5 classify that path as explicit export, move it out of inspection and reject the legacy flag in strict inspection with a migration message. Offer a separate stdout-only private-key view by deterministic replay. Keep blind and keyed outputs on distinct invocations. Test a missing vault, missing SQLite, WAL, torn tail, corrupted prefix, nonexistent snapshot, interrupted stdout, invalid input and read-only filesystem. Assert no create/write/rename/delete operation in an OS trace and no path, digest, length or modification-time change before/after, including lockfiles and temporary directories. A directory diff alone misses transient writes.

**Companion v0.3 proposal.** Consume a versioned, bounded JSON slice of decisions, units, assumptions, interval slacks and evidence digests through stdin. No core dependency on the companion. The generator sees only the blind hand. After generation, the companion may cross-check the immutable trace against `viability-card`. `mitigator-check` still rejects scoring/veto payloads and `judge-exam` remains an independent prerequisite. Separate unavailable, disagreement and checked statuses. A companion cannot edit evidence, approve a bridge or feed evaluation labels back to the estimator. The companion source was outside the inspection scope, so this is a proposed wire contract.

## 9. Time, memory and deterministic stopping

### 9.1 Cost notation and operating envelope

Document count alone cannot bound bytes, multiplicities, joins or output. Let $B$ be bytes read, $M$ placed or candidate readings plus anchors and other indexed records, $J$ typed incidences, $C$ simplices **after closure**, $L$ program nodes plus operand occurrences, $S$ sampled training examples. Include ledger folding and raw text in $B$, and the size of the folded state in resident memory. $Z$ denotes the number of returned or retained witnesses with their payload bytes, $P$ actual candidate pair visits, $R$ candidate lookup incidences including repeated support, and $G$ actually tested graph relaxations. Dictionary operations on interned keys cost $O(\log(2+M+J+C+L))$, abbreviated $\ell$. Long strings are charged by bytes scanned. All bounds count checked fixed-width operations. Rationals terminate on overflow. The following is a reproducible sizing scenario, **not** a measurement or a guarantee for a dense vault.

| Parameter | N=56 | N=100 | N=500 |
|---|---:|---:|---:|
| $B=128$ KiB per document | 7 MiB | 12.5 MiB | 62.5 MiB |
| $M=128N$ | 7,168 | 12,800 | 64,000 |
| $J=32N$ | 1,792 | 3,200 | 16,000 |
| $C=64N$ | 3,584 | 6,400 | 32,000 |
| $L=48N$ | 2,688 | 4,800 | 24,000 |
| $S=\min(16N,4096)$ | 896 | 1,600 | 4,096 |
| Sparse reference $P+R=32M$ | 229,376 | 409,600 | 2,048,000 |
| Dense $M^2$ stress term | 51,380,224 | 163,840,000 | 4,096,000,000 |

Use sorted contiguous ordinals, flat adjacency offsets and per-component scratch, never an $M\times M$ store. Deduplicate on canonical, length-delimited tuples. Bound candidate creation **before** materializing expensive results. Existing full reports keep output-sensitive costs. If strict resource protection is required, fail the full request explicitly at a declared limit. Never allow an incomplete result to pass a release gate.

### 9.2 Algorithm budgets

Each numeric cell below gives **work proxy / resident units** for that row at the envelope above. Proxies expose growth and dominant loops. They are not elapsed milliseconds or allocator measurements. Complexity columns include the additional loops and independent caps. Use $c=256$ cells per component, $w=\lceil c/64\rceil=4$ words, $p=17$, $d=16$, $A=\min(1024,J)$ preselected alignment entries per tier, $K=\min(512,J)$ packets. Constants apply also at N=8. All memory is in addition to the input state and any emitted $Z$.

| Stage and asymptotic time | Auxiliary space | N=56 | N=100 | N=500 |
|---|---|---:|---:|---:|
| Bounded scanner, parse and exact replay $O(B+128M)$ for fixed branches and depth | $O(M)$ results and 128 tokens scratch | 917,504 token slots / 7,168 records | 1,638,400 / 12,800 | 8,192,000 / 64,000 |
| Source pass, normalization, postings, census, grading, fusion, residue, memoized context $O((B+M+R)\ell)$ for bounded context or indexed spans | $O(B+M+R)$ incl. memo keys | 7 MiB + 229,376 visits / 7,168 base keys | 12.5 MiB + 409,600 / 12,800 | 62.5 MiB + 2,048,000 / 64,000 |
| Frame forest, chords, signed rows, direct and two-hop joins, scope gates and parallax pairs $O((M+J+P+R)\ell+Z)$ | $O(M+J+Z)$ streaming | 229,376 visits / 8,960 base keys | 409,600 / 16,000 | 2,048,000 / 80,000 |
| Partitions, facet/near candidate pairs, table joins, origin tests $O((M+J+R+P)\ell+P\lceil N/64\rceil+Z)$ plus reachability below | $O(M+J+M\lceil N/64\rceil+Z)$ | 229,376 word probes / 7,168 words | 819,200 / 25,600 | 16,384,000 / 512,000 |
| Closure, connected components and guard slices $O((C+J)\ell)$ with bounded arity and guard keys | $O(C+J)$ | 3,584 cells / 5,376 entries | 6,400 / 9,600 | 32,000 / 48,000 |
| Exact boundary reduction, representative and dual replay $O(C c w)$ per bounded pass, ≤8 dual solves per component | $O(C+c w)$ | 3,670,016 word XOR scale / 1,024 scratch words | 6,553,600 / 1,024 | 32,768,000 / 1,024 |
| Eight sparse Hodge steps $O(8 C h^2)$ per bounded incidence multiplicity, $h\le4$ | $O(C h^2)$ | 458,752 / 57,344 scalars | 819,200 / 102,400 | 4,096,000 / 512,000 |
| Fold masking and port encoding $O(4\cdot8(C+J+M)\ell)$ sampled one fold at a time | $O(M+J+C+Sd)$ | 114,688 cell visits / 14,336 feature entries | 204,800 / 25,600 | 1,024,000 / 65,536 |
| Ridge fit and scoring $O(4Sp(p+d)+4f p^2(p+d)+S\ell)$ per hierarchy level, $f\le24$ fitted blocks | $O(Sd+fp(p+d))$ | 2,010,624 products / 14,336 latent entries | 3,590,400 / 25,600 | 9,191,424 / 65,536 |
| Covariance and SIGReg diagnostics $O(4S(d^2+16d+48t))$, fixed $t=12$ series terms | $O(d^2+48)$ streaming | 172,032 frequencies / 304 accumulators | 307,200 / 304 | 786,432 / 304 |
| Compile, SCCs, evaluate and propagate affine deltas $O(L\ell+q L a\log(2+a))$, $a\le32$ symbols, $q\le17$ passes per tick | $O(La)$, two time slices | 45,696 node visits / 86,016 coefficient slots | 81,600 / 153,600 | 408,000 / 768,000 |
| Canonical export and fresh replay $O((L+Z)\ell+qLa\log(2+a))$ plus proof checks | $O(La+Z)$ | 2,688 IR items / 86,016 slots | 4,800 / 153,600 | 24,000 / 768,000 |
| Motif shape null $O(3(21m^2 b+J+U\log(2+U)))$, $m\le384$, $b$ largest compared shape, $U\le20{m\choose2}$ | $O(J+mb+U)$ | 1,544,256 pair trials per level / ≤1,470,720 nulls | same cap / same cap | same cap / same cap |
| Complement marginal packing, six-card selection and swap $O((8+24)K\ell)$ with bounded packet features | $O(K+24)$ | 16,384 scores / 536 packet slots | 16,384 / 536 | 16,384 / 536 |
| Alignment matching and audit $O((M+J+A^2)\ell)$ per tier with preindexed masked quotes | $O(M+J+A^2)$ or stream best controls | 1,048,576 probes / ≤1,048,576 pairs | 1,048,576 / same | 1,048,576 / same |

### 9.3 Limits that a document-count table can hide

The following additional bounds apply at **each** of N=56, 100 and 500. They cover the non-streaming kernels and dense exceptions. Record actual $B,M,J,C,L,P,R,G,Z$, saturation and peak resident memory alongside every latency. If a cost below is material, add it to the corresponding row above.

* **Existing conservation.** A cue that misses a local clause may search an entire document. Count bytes actually searched $B_s$ and add $O(B_s)$, worst $O(MB)$, unless an equivalent exact postings lookup has been demonstrated. Charge repeated header/column work too. Cache local component reachability with at most 256 vertices at a time by DFS from each root. Time $O(256(M+J))$, scratch $256\lceil256/64\rceil=1,024$ words. The three proxies are 2,293,760, 4,096,000 and 20,480,000 visits. For bigger components use lazy exact DFS, $O(P(M+J))$ worst time and $O(M+J)$ scratch, or fail a declared full-report limit. Sorted two-hop and family joins can be quadratic, with $O(M^2)$ output. Count every candidate visit in $P$ before filtering. The sparse reference is invalid if a bucket is dense.
* **Gauge.** For $v$ vertices, $e$ edges and $a$ restarts the current multiplicative relaxation costs $O(a v(e+v))$ including predecessor scans with linear marking, plus output. Use linear-time cycle membership flags. $a\le e+1$ since each successful restart removes an edge. $O(v+e)$ scratch. Per 256-vertex, 512-edge block one relaxation scan schedule has at most $2(257)512=263,168$ arc visits. With $e=J$ one 257-pass orientation-pair schedule is 921,088 / 1,644,800 / 8,224,000 visits and stores 3,584 / 6,400 / 32,000 arcs. Multiply by actual restarts. No component cap may silently change legacy coverage.
* **Proof and repair.** Eligibility testing for tree rollups is linear in nodes plus terms, $L=2,688/4,800/24,000$ storage and traversal units. For a dense phase-I tableau with $m\le96,n\le32$, use $O(256m(m+n))$ updates, $O(m(m+n))$ scratch including dual tracking, about 3,145,728 updates and 12,288 entries per solve at each size. Charge every re-solve including IIS minimization, with a maximum of 32 groups and a separate global v5 exploration cap of 128 phase calls. A coupled point elimination costs $O(n^3)$ and $O(n^2)$, 32,768 / 1,024 per block. Replaying one primal or dual costs $O(mn)$ and $O(m+n)$. The repair search keeps the existing 24 suspects, 12 retained worlds and 128 checks. For $b\le128$ verified conflicts a capped transversal update has $O(b\cdot 288(\log 288+12))$ time and $O(288+b)$ scratch per refinement, at most 129 refinements. Do not enumerate subsets or combine independent components. Any limit makes completeness false.
* **World and NBV.** Budget one base and at most 16 additional passes per requested trace, inclusive of dirty reruns, sensitivity steps and origin ablations. At most eight ticks gives 365,568 / 652,800 / 3,264,000 IR visits before the coefficient factor. The 16-step bisection is a separate single-query mode. Stream one block of 32 questions, 12 worlds, four answers. $O(32(12\cdot4\cdot12+12^2\cdot4+32^3))$ per block covers log series, pair tests and checked rank. At all three sizes this is 1,536 likelihood cells and at most 1,048,576 rank updates, with $O(1,536+32^2)$ scratch. Cap at eight blocks per request. Build candidate questions from indexes. Never run an extra full program per unbounded question.
* **Prediction and retrieval.** Bound per-fold rebuilds, including training-only topology if enabled, by 32 times the cost of the corresponding graph pass. The default 16 features require no topology refit. Rebuilding masked contexts is mandatory. For packet generation share indexed candidate visits with the frame pass, keep a size-$K$ heap in $O(P\log(2+K))$ time and $O(K)$ space. For inline comparisons use capped whole spans or exclude the packet and count the exclusion. Do not clip a sign or unit. Use a prebuilt literal trie with failure transitions for overlapping raw masks, $O(B+\text{matches})$ time and $O(B)$ space for a bounded alphabet, retaining the exact boundary checks. Construct alternate choices via keyed postings, no third all-entry loop per pair. Three relation tiers bound the matching charge to three times the stated maximum. A binomial limit via 64 bisections with streaming log recurrence is $O(64n)$ time, $O(1)$ scratch for $n$ labeled vaults.
* **Offline evaluation.** For $v$ independent vaults, $j$ fixed judge-order/drafter/hand records each, cost $O(vj+v)$ for tally and exact sign tails with streaming binomial recurrence, $O(v)$ cluster records. A fixed 10,000 bootstrap draws cost $O(10^4v)$ time, $O(v+10^4)$ storage. At all three document sizes $v=160$ gives 1.6 million sampled indices per contrast. External judging time is a separately authorized evaluation dependency.
* **Denial of service and memory.** Bound UTF-8 field lengths, normalized bytes, distinct keys, raw matches, row widths, shape sizes, incidence degree and result bytes at admission. Reject checked allocation overflow before resizing. For the proposed exploratory profile set a 256 MiB auxiliary ceiling excluding immutable inputs and a 16 MiB serialized-response ceiling. Stream components and reuse buffers. Track capacities and allocator overhead independently. When the budget cannot retain a complete component, emit a reason and denominators. A large path on the existing exact command either finishes intact or exits incomplete. No wall-clock timeout decides mathematical truth.

## 10. Failure-to-victory map and blind decision procedure

### 10.1 Lock the test before looking at answers

The ten Suite 2 vaults, four Suite 3 domains, rejected rows and already described ledger cases are regression targets. They cannot supply new blind evidence after their failures were disclosed. Freeze raw manifests, versions, seeds, task IDs, input hashes, denominator lists, exclusions, policy and failure codes before a separate custodian reveals labels. Use independent lineages of documents across development, calibration and final panels. Exclude mirrors and reskinned templates across splits by provenance and structural fingerprint. A fixed manifest, evaluator and public schema permit later replication without publishing hidden answers. Leave inaccessible data `not_verified`. No adaptive rerun of a revealed panel.

Use **160 independent eight-document vaults** in eight domains (20 each) per preference suite, with a separately reported context-stress stratum at 56, 100 and 500. An independent vault means no shared underlying case, sources or generated parent template. If clustering changes that count, redesign before unblinding. Two drafters per Suite 2 vault and four precommitted hands per Suite 3 arm are repeated measurements. Use at least two qualified judges from families absent from drafting, generation and mitigation, plus an independent blinded human assessment per comparison. Freeze the anti-polish exam and require a one-sided 95% false-accept upper bound ≤0.20, no order flips on the exam and complete trials. Humans use a separate blinded rubric and order-balanced assignment. Report each panel separately.

* **Suite 2.** Give all arms the same corpus, draft, question and output budget. Compare the frozen five-bullet P, old V, cleaned V, full v5 replacement V and P+V. For the additive contrast also measure P plus length-matched neutral evidence and require a positive observed difference. Keep equal overall model context ceilings, avoid truncating P, counterbalance orders, and charge every advice token. Score correct cross-document corrections, novel warranted checks, false assertions and retained coverage of the five concerns. The replacement and additive outcomes are separate.
* **Suite 3.** Keep D0 full corpus unaided, A1 full corpus harsh critic, A2 six random disjoint sentences and A3 six selected cards. Match A2 and A3 on generator, eligible clean sentence universe, format, token-length bands, seed schedule, disjointness, number of roles, mitigation, verification and output limit. Blinded raters see style-normalized proposals and the same evidence access, without arm labels, scores or badges. Preserve raw generations for audit. A1's veto behavior is an endpoint. Never let an A1 veto remove a comparison. Keep set diversity by the frozen v4.1 scorer and add a blinded mechanism-label diversity check $1-\sum_g n_g(n_g-1)/(h(h-1))$ for $h=4$ ideas. A missing slot earns zero pair credit for every affected pair. Report distinct root-mechanism counts and context bytes.
* **Scoring and inference.** Each judge in both orders yields +1 or −1 only on consistent preference, 0 for ties or flips. Invalid treatment output loses that slot, invalid control alone wins it, both invalid or missing judgment yield 0. No replacements. Aggregate within each vault by equal means over judges and planned slots, with one equal-weight human panel vote and one equal-weight combined machine panel vote. A vault win requires positive aggregate. Count zero as a non-win. For diversity require a strictly positive per-vault difference. Record wins, losses, ties, invalids and flips by model and domain. Do not manufacture independent observations by pooling paired judges.
* **Primary family.** Six one-sided comparisons are V vs P, P+V vs P, A3 vs A2, A3 vs D0, A3 vs A1 and A3 vs A2 on set diversity. Use the exact upper binomial tail $\sum_{i=w}^{160}{160\choose i}2^{-160}$ for independent vault wins under the null that each win probability is at most 1/2, and Holm step-down familywise 0.05. For each contrast require ≥96/160 wins. The one-sided tail at 96 is about 0.007001, below even $0.05/6$. Under common independent win probability 0.65 the marginal probability to reach 96 is about 0.92. Joint power is lower. Report exact intervals, a domain-stratified cluster bootstrap on mean margins and all prespecified secondary outcomes. These are directional gates, unlike the historical two-sided pooled p-values. Do not infer success merely from a smaller p-value.

### 10.2 Gates

| Gate and observed baseline | Existing change point and distinguishing intervention | Precommitted pass condition | Failure that still counts |
|---|---|---|---|
| **V1** Suite 2, 5–21, 14 flips in 40, reported pooled $p=0.0025$ | `gates.rs:conditions`, `gates.rs:sentence_census`, `vantage.rs:gate_lines`, `vantage.rs:assemble` and `vantage.rs:Page::finish`. Fix identity before coverage, then select cross-frame and decision packets. | Both replacement and additive primary contrasts pass §10.1. Each has ≥60% consistent decisive preference per machine family and human panel, ≤15% machine order flips, zero junk/self-pairs in the ten regressions and ≤600 estimated tokens per page. Grounded-error rate per planned revision no higher than P. | Additive-only lift, a checklist that wins on coverage, over-suppressed short evidence, correlated judges or too few independent views. |
| **V2** A3 vs A2, 14–10, $p=0.541$, diversity 0.9109 vs 0.9174 | `deal.rs:deal`, `deal.rs:extract_candidate`, `motif.rs:bisociate`. Preserve complete hinge pairs and enforce disjointness. | Both preference and diversity primaries pass. Mean original-scorer diversity gain ≥0.02 over A2, positive human-label diversity gain, ≥80% of planned hands contain a valid hinge pair, ≤25% remote-only card slots, zero repeated cards or provenance leaks. | A2 already covers the mechanisms, an outlier is merely a parser error, or a scarce-pair vault produces short hands. A renamed remote stratum earns nothing. |
| **V3** A3 vs D0, 9–10, $p=1.0$. A3 vs A1, 16–6, $p=0.0525$ | `deal.rs:equalize_quote`, `deal.rs:deal` and `CLI/conserve.rs:execute` plus the companion contract. Preserve blind six-card context and non-veto mitigation. | Both D0 and A1 preference primaries pass. Positive human-only margins against all three controls, ≤15% machine flips, ≥95% top-quartile outlier survival and ≥98% valid non-veto mitigations over all planned A3 slots, zero veto acceptance, median generator input evidence bytes ≤1/20 of D0. | A compact hand drops a global constraint, critics or style leak the arm, two failed JSON slots are silently removed, or an idea survives only by evading feasibility checks. |
| **V4** 56-doc warm p50 561.7 ms | `conservation.rs:conserve`, `quotient.rs:Quotient::with_texts`, `balance.rs:Frame::rollups`, `balance.rs:Frame::tables`, `near.rs:splits`. Apply only measured improvements from §8. | Every session warm full-process p50 <200 ms and p95 ≤250 ms, paired 95% lower bound on saving >0, identical legacy proofs and coverage. N=100 warm conserve and vantage p50/p95 each ≤1.10 times their matched v4.1 baselines. N=500 stress completes within declared memory and reports all omissions. Zero inspection writes. | Prefix checks and output dominate, dense quadratic groups overwhelm memoization, or only a prewarmed in-process microbenchmark wins. |
| **V5** LedgerScale, 3/4 without rollups, fourth 1/10 | `balance.rs:record_plans`, `balance.rs:record_plan`, `balance.rs:Frame::linked_rollup`, `balance.rs:Frame::link_ends`, `balance.rs:Plan::settle`. Bind transport and signed licenses. | On the unchanged four regressions require all four with ≥1 independently replayable native cost-zero rollup each, trial ≥8/10 distinct expected legs, ≥80% gold leg coverage per vault and zero wrong sign, scope, rate or duplicate. On 40 fresh independently constructed matched positive/negative pairs require ≥36 correct positive reconciliations and 40/40 invalid-bridge refusals. | Missing licenses can make the historical target unattainable. A conditional law, a single PartialBoundOk, an unrelated checked balance or a smaller denominator cannot substitute. |
| **V6** 247/842 recovered, G3 0/148 | `extract.rs:Parser::handle_measure`, `extract.rs:component`, `units.rs:parse_measure`, `rat.rs:BoxQ::measurement`. Use the typed fallback and value/quantum replay. | ≥1,978/2,399 stored with ≥174 net correct recoveries, no loss of previously correct rows, 259 protected rejects still rejected, ≥99% correct new readings under blinded full-row review, zero wrong signs/scales and exact 0/148 pooled G3. On a fresh matched set of ≥300 recoverable/reject cases require ≥95% precision and ≥50% recall on eligible recovery, with no drop in planted-conflict recall. | The 336 include inherent ambiguities, a denominator is stolen, or stored recovery merely moves failures into quarantine. Also require ≥80% of recovered correct rows to be usable for a grounded comparison or licensed check. |
| **V7** 203 tasks, 34 real yes, 49 control errors, 0 applied | `align.rs:tasks`, `align.rs:add_hard_decoys`, `align.rs:decoy_gate`, `align.rs:overlay`. Freeze controls and validate selected-claim risk independently. | Preserve the 203-task replay as a diagnostic with no reinterpreted replies. On the same three corpora with fresh digest-bound matched tasks, correctly apply ≥4 of the original 34 semantic candidates across ≥2 vaults and ≥1 newly checkable law, zero erroneous applications or leaks, byte-identical native cost zero. On a fresh 160-vault blind panel require ≥20% recall of gold eligible non-anchor bridges, ≥1 application in ≥60 independent vaults, zero audited false merges and one-sided 95% selected-vault risk upper bound ≤0.05. Each enabled tier must have passed §7.2 independently. | High lexical control difficulty is not matched semantics, local quotas cannot be met, the initial yes cases are all false, or selection bias thins the independent calibration sample. Zero yield is a failure even with zero errors. |
| **V8** WorldCode-3D, no v4.1 equivalent | `conservation.rs:exact_cycle`, `sheaf.rs:scan_tensions`, `balance.rs:Frame::printed`, `sim.rs:evaluate_formula`, `manifold.rs:rank_signposts`. Add the separate complex, interpreter and verifier of §§3–6. | Pass every subtest in §10.3 including unsupported and adversarial cases, measured kernel ceilings and comparison to the strongest simpler baseline. | Empty shells are artifacts of extraction, predictive features leak the held-out edge, an intervention confuses conditioning with causation, or a wide interval produces a spurious flip. |

Define “top quartile” before mitigation using blinded novelty ranks within domain and arm. Missing post-mitigation slots fail survival. Freeze the exact v4.1 diversity scorer or mark the historical comparison unavailable. Human factual review uses cited support and contradictory context, with a second reviewer resolving disagreements blind to arm. Publish all missingness, including the historical 64 planned versus 62 valid ideas and the two missing Role-2 calls as the motivation for intention-to-treat accounting.

### 10.3 WorldCode-3D challenge and mechanism isolation

Prepare 240 independent case families in eight domains, 30 per domain. Use 8, 56, 100 and 500 documents equally overall, rotating 7/8 families per domain-size cell. Keep equation templates and source generators disjoint across development and test. Include unseen names, reversed roles, varying units, decoy tables and deliberately misleading lexical neighbors. A family gives one independent score regardless of its variants. Ground truth is authored before text generation and recomputed by an evaluator that shares neither extraction nor solver code. Include both exact-IR inputs and text-to-program cases. Publish both tracks and require the end-to-end gate.

Each family has a licensed point intervention, a shared-symbol interval stress, a regime switch, a single missing-license twin, a consistent and inconsistent rate loop, an open triangle, an unfilled four-face shell, a filled shell and a pair-only graph. Vary an active constraint and one all-guard intersection. Include a planted best question, a tied choice and an uncalibrated alternative. In interval cases the oracle records independently derived sharp bounds for the supported affine fragment. Nonlinear cases score sound enclosure and explicitly labeled indeterminacy separately. Test temporal carry, singular cycles, division through zero, proof width, missing source bytes and a spurious causal edge. Blind the engine to ground-truth classes.

| Subtest | Release requirement |
|---|---|
| Algebra and counterfactuals | 100% exact supported IR cases and ≥95% of **all** text families with correct sign, rational endpoints, changed targets, binding set and tipping strictness. ≥90% per domain. Zero unsound narrowing or false definitive flips. |
| Topology and transport | All five canonical fixtures and dual certificates correct. Text family shell localization precision ≥95%, recall ≥90%, loop consistency and conflict classification ≥95% each. Zero holes promoted from the pair-only or filled controls. Require correct supporting faces, guard and field. |
| Abstention and replay | 240/240 missing-license twins with no hard result, all overflow/invalid cases fail closed, all accepted certificates replay, 100% of seeded corruptions rejected. Zero writes and identical canonical result after source ID permutation, mirror insertion and unit re-expression modulo provenance and display changes. |
| NBV and predictive contribution | ≥90% correct optimal question or exact tie set on calibrated cases, no EIG under missing likelihoods. Meet §4's predictive gate on ≥60% of held-out families. Wrong-answer and abstention rates count separately. |
| Speed | Release warm kernel p95 ≤20 ms for a ≤256-cell component including reduction and one dual, ≤10 ms for one precompiled ≤512-node affine intervention and trace, 101 samples per fixture per size. Time full extraction, graph construction, compilation and replay separately. A millisecond claim requires measured data. |
| Incremental utility | Compare to exact printed laws plus typed gap counts, existing sign/coverage scans and endpoint sensitivity, tuned only on development. On the same cases require ≥10 percentage points more families with both correct intervention **and** supported cavity, with the lower 95% paired family-bootstrap bound above zero. |

**Ablations.** Freeze a cleaned baseline with §6.1 and complete audit only. Add transport, topology, predictor and executable stress individually, then evaluate the full engine with each removed. Include a degree-preserving shuffled graph, shuffled training targets, a size-matched lexical alternative and a raw full-corpus prompt. Keep token budget and all downstream components constant. Require the full system to beat the cleaned baseline on held-out V1 and V2 paired margins. To retain a ranking feature require a positive leave-one-out margin on at least one of V1 or V2 with a multiplicity-adjusted lower bound above zero and no >2-point loss on the other. Use a separate eight-contrast family (four features × two endpoints), one-sided 99.375% paired cluster-bootstrap lower bounds. If a feature fails, disable it in the next candidate and evaluate that candidate on a fresh lock. Report a useful diagnostic as such even if the synthesis fails.

## 11. Implementation order, tests and reversal

Ship pure transforms behind explicit capability switches. A switch removes a derived result without rewriting input evidence. Keep baseline fixtures and schema readers for all supported ledgers. The release candidate is frozen *after* development ablations, with independent final data withheld.

| Wave | Deliverable and dependencies | First failing test, exit criterion and rollback |
|---|---|---|
| 0. Freeze and instrument | Pin baseline binary, source and task manifests, policy digest, reference outputs, failure taxonomy and phase counters. Separate inspection reader from writer at the CLI and MCP boundaries. | Reproduce the 56-doc distribution and the four junk shapes, duplicate Addressed pair, sparse hand, one refused parse, unsupported bridge and empty-hard-control path. Fail on a created lock or snapshot. If reproduction fails, mark the affected baseline unavailable and retain original semantics. |
| 1. Cheap controls | Fix gate equivalence and sample filtering, plain-text equality and page coverage. Profile and optimize only the measured phases. Preserve the full control for later comparisons. | Extend `crates/onto-core/tests/v41_vantage.rs`, `crates/onto-core/tests/v41_deal_equalizing_lens.rs` and `crates/onto-core/tests/v41_motif_cache_ux.rs`. Compare IDs permuted, mirrors, adversarial budgets, cold/warm parity and dense groups. Keep each optimization only on proof parity and a measured speed benefit. |
| 2. Observation fidelity | Implement the single typed literal representation and scoped, content-addressed evidence identity. Both feed the remaining waves. | Extend `crates/onto-core/tests/v41_parser_recovery.rs`. Run raw rejection accounting, signed exponent, locale, CJK, reciprocal scale, period and positive-conflict tests. Apply V6 on development mirrors. Disable new parse branches independently. |
| 3. Native geometry | Add the frame graph, premise propagation, signed rows, exact charts and path challenger. Keep conditional alignment in a separate read-only overlay. | Extend `crates/onto-core/tests/v41_align_rollup.rs`. Test alias-at-source, alias-at-destination, unknown guard, nested subtotal, repeated credit, reciprocal FX, wrong period, currency separation, coarse/fine reversal and charge union. Revoke each premise and compare the hard digest. Run V5/V7 development gates. Restore native binder on mismatch. |
| 4. Executable slice | Lower only verified rows to the IR. Add typed interventions, trace checker, portable export and one existing MCP action. | Test a common disturbance, base infeasibility, unowned equation, stale certificate, conflicting owner, singular feedback, equality on the tipping face and overflowing rational. Compare to hand-solved fixtures and the simpler endpoint control. Disable simulation without disabling rollups. |
| 5. Incidence evidence | Implement simplicial closure, component admission, dual witnesses, separate sign/affine checks and joint-guard validation. Join a displayed class to source provenance. | Match §3's five rank fixtures, a filled but inconsistent loop, non-manifold class, guard-disjoint faces and oversize shell. A bad dual or incomplete component removes the question. |
| 6. Learned ranking | Add deterministic training-only encoders, fold assignment, baseline scores, projection diagnostics and offline ablations. No path to admission, arithmetic or persistence. | Test a single-origin graph, a duplicated feature, a constant predictor, a withheld inverse edge, permutations and amount substitution. When prediction lacks support, emit the reason and use the cleaned structural baseline. |
| 7. Integrated comparison | Combine verified breaks, gaps and independently useful hints into NBV, complement and deal. Connect the optional companion only by output schema. | Run the frozen blind family, complete V1–V8 and negative controls once. Publish every denominator, blocker, elapsed distribution and paired effect. Keep the candidate experimental on any failed or missing gate. |

**Rust release checks to run during implementation.** Use `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, a locked release build and the real CLI and MCP binary tests. Verify dependency and feature equality, zero added domain vocabulary, strict read paths, canonical serialization, manifest/digest parity and the new exact replay corpus. Compare the current v4.1 report's 561 tests and 76 companion tests as historical counts. A changed count alone is not evidence of equivalence. Require an explicit migration mapping for every removed assertion.

**Result contract.** Every run returns schema and build revisions, input and policy hashes, requested and executed stages, denominator and exclusion tables, cutoffs, premise counts, support spans, unknown reasons, coverage and completion. Keep wall-clock samples and OS-level write traces outside canonical report bytes. A regression report distinguishes a reproducible defect, an unsupported inference and an unavailable evaluation. A result can be mathematically valid on its admitted fragment while failing a coverage or utility gate.

The shortest falsification path is to run the cleaned, whole-corpus audit and correctly paired six-card baseline first. If those solve the small-vault losses, the expensive layers must still demonstrate incremental value. If they fail, the counters distinguish missing evidence, a missing license, a lost packet and an ineffective question. In either case the engine can expose exactly what would change its answer.
