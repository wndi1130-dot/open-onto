# open-onto v3.0: Evidence Conservation

Author: Opus 5.6, 2026-12-26. Status: theory and test plan. Nothing here has been compiled, run or tested on swarm data.

Markers: `[V]` read or derived in this session. `[B]` background knowledge, not re-opened. `[?]` inference or judgment.

---

## 0. Result

**The theory in one sentence.** Every number in the source, every leg a stated relation needs, and every distinction handed to the writer must end up in a named account, and the kernel refuses to report when the accounts do not add up.

| Balance | Must equal | Leftover account |
|---|---|---|
| Text | numeric literals found by the Rust scanner | typed by someone + **residue** (said by the document, typed by no one) |
| Relation | legs required by a stated ratio, share or net-of relation | filled + **holes** (required, not supplied) |
| Output | distinctions compiled for the writer | discharged in the draft + **undischarged** |

This is the fifth principle the mandate asked for. Model disagreement can only show what at least one model saw. Balancing against the document itself can show what every model missed.

### What happened to the four seeds

| Seed | Verdict | Reason |
|---|---|---|
| 1. Bicomplex, H¹_obs vs H¹_world | **H¹_obs killed. H¹_world kept with a new meaning.** | H¹_obs is zero by construction (T1). On the world side, dim H¹ counts how many independent checks the ledger can fail (T2). |
| 1b. Observer split as trap detector | **Demoted to an empirical question** | It cannot see shared blind spots (T5). Tested in P2. |
| 2. Witness lattice | **Kept, sharpened** | "Verbatim quote" is too weak: a real quote can be attached to the wrong number. Dominance needs a *discriminating* witness (T4) and a measured false-accept rate. |
| 3. Negative-space closure | **Half killed** | An omitted subgroup cannot be detected from aggregates alone (T7). Unfilled legs of a *stated* relation can. |
| 4. Submodular crux compilation | **Repaired** | Over single quotes the objective is not submodular (T9). It becomes so over complete bundles. The method itself is not new. |

### Corrections to the mandate's premises

1. **The cause of the -1.0 gap is not established.** `Zplus56` differs from `O_v20r2_56` in two ways: it sees more context and it gets a second pass. On Small, the three axes the report prints explain only 0.17 of the 1.00 gap (grounding 4.00/4.00, crux 3.83/4.00, honesty 4.00/4.00). The other 0.83 sits in causal depth, quant rigor and signposts, which that table omits. P8 separates the two causes. `[V]`
2. **The +6.7 pp recall lead is Small-tier only.** On Frontier, v2.0 trails `Zplus56` by 11.7 pp (77.5% vs 89.2%). `[V]`
3. **v2.0's conservation kernels are not wired in.** `tarski_tighten` (`sheaf.rs:568`), `audit_stock_flow_bridge` (`scale.rs:38`) and `audit_simpson_mix_shift` (`scale.rs:103`) are called only from tests. `[V]`
4. **An unrun check can read as a pass.** The lens check `stock_flow_consistent` (`lens.rs:156-177`) returns `Pass` when `audit_vault` finds nothing, but `audit_vault` never emits `StockFlowResidual` or `StockAddedAcrossTime`. `[V]`
5. **The extraction prompt never asks for a denominator.** The `M|` grammar (`extract.rs:31`) names the last field `net_of`. For intensive measures the parser stores that field as `per`, defaulting to `"unit"` (`extract.rs:817-823`). No audit reads `per` afterwards. `[V]`
6. **Qualifiers are unverified.** The numeric literal is checked against the quote (`extract.rs:764-780`). `metric`, `basis`, `net_of` and all `Q|` values are not. `net_of`, `kind` and `per` are also missing from the conflict key (`horizon.rs:139-144`). `[V]`

Items 3 to 6 are cheap to fix and should be fixed before any v3.0 score is credited to theory.

---

## 1. Definitions and theorems

### 1.1 Objects

- **Anchor** `a = (doc, start, end)`: the byte span of a numeric literal found by `units::extract_measures_spanned`. The full set, the **census**, needs no model.
- **Lineage** `λ`: a model vendor family. The six named models form four lineages: DeepSeek, GLM (two), Qwen, OpenAI (two). Votes and panels count lineages, not models.
- **Field** `f`: one of `entity, metric, kind, period, basis, net_of, per, polarity`.
- **Witness** `w = (a, f, value, cue, λ)`: a claim by one lineage that field `f` of anchor `a` has this value, licensed by a verbatim cue string.
- **Clause**: a sentence segment bounded by `,` `;` `|` or the sentence end (commas inside numbers excluded).

**Grade of a witness**, computed by Rust:

| Grade | Condition |
|---|---|
| Absent | cue is nowhere in the document |
| Remote | cue is in the document, outside the anchor's clause |
| Local | cue is in the anchor's clause, and that clause holds other anchors |
| Discriminating | cue is in the anchor's clause, and that clause holds only this anchor |

**Why anchors matter.** The value interval of an anchor is a function of the document, not of the model. All observers therefore share one coordinate system, and no fuzzy alignment between model outputs is needed. Observers can differ only in *which* anchors they type and *how*.

### 1.2 T1: observer cohomology is empty

**Theorem.** Let observers assign data `x_i` to the same object. Their pairwise disagreement `c_ij = x_j - x_i` equals `δ⁰x`, so its class in H¹ is zero, for any coefficient sheaf. If every observer reads every document and coefficients are constant, the observer nerve is a full simplex, and the total cohomology of the bicomplex equals that of the world factor.

**Proof.** H¹ is a quotient by `im δ⁰`, and `c` lies in `im δ⁰`. A full simplex is contractible, so the product with the world complex has the world's cohomology. ∎

**Consequence.** What varies between observers is a dispersion, not an obstruction. v3.0 calls it **split** and makes no topological claim about it. The same argument corrects `docs/research/13...md:192`: a residual of the form `δ⁰x` never has a harmonic component.

### 1.3 T2: world cohomology counts the checks

Some statements are natively about pairs: "margin is 25% of revenue", "up 12% on last year". These are edge data and need not come from vertex values, so T1 does not apply.

Build the **relation graph** `G`. Vertices are positive quantities plus a reference vertex `⋆`. An absolute value is an edge from `⋆`. A ratio or growth rate is an edge between two quantities. Each edge carries an interval for `ln(x_v / x_u)`.

**Theorem.**
1. The ledger is consistent iff the associated difference-constraint graph has no negative cycle.
2. If `G` is a forest, it is always consistent. No audit of these relations can ever fire.
3. With point labels, the number of independent consistency conditions is `β₁ = |E| - |V| + c = dim H¹(G; ℝ)`.
4. A new edge raises `β₁` by one iff its endpoints were already connected.

**Proof.** (1) Standard for difference constraints. (2) Set the root to 0 and pick any value in each interval outward. (3) Consistent label vectors form `im δ⁰`, of dimension `|V| - c`. (4) Immediate from the formula. ∎

**Meaning.** `β₁` is the ledger's *capacity to be proven wrong*. A pairwise numeric conflict is the special case of two parallel edges from `⋆`.

**Example.** Document A: operating income 30. Document B: revenue 100. Document C: "margin 25%".
- Denominator unknown: 3 edges, 4 vertices, `β₁ = 0`. Nothing can be checked.
- Denominator = revenue: 3 edges, 3 vertices, `β₁ = 1`. The implied ratio [0.294, 0.307] misses [0.245, 0.255], so there is a conflict.

A missing denominator costs exactly one check. This is the link between seeds 1 and 3.

This is not the persistent homology that the v2.0 spec rejected. It is one subtraction on a graph of stated relations, not a filtration over co-occurrence.

### 1.4 T3: separating observer error from world conflict

For a field set `K`, let `key_K(a)` be the anchor's values on `K`. A conflict is a pair of anchors from different source clusters with equal keys and disjoint intervals.

**Theorem.** With anchors fixed, adding fields to `K` can only remove conflicts. With `K` fixed, adding anchors can only add conflicts.

**Proof.** A finer key gives a finer partition, so fewer pairs share a block. More anchors give a superset of pairs. ∎

**Attribution rule.**
- **Observer artifact**: some field has Discriminating witnesses with different values on the two anchors.
- **World conflict**: all fields are attested on both sides and equal.
- **Provisional**: otherwise. The unresolved fields are listed, and each one is a probe.

This does the job seed 1 wanted from two cohomology groups. One minority qualifier is enough to dissolve a false conflict.

### 1.5 T4: fusion without votes

The ledger state is a set of witnesses, and fusion is set union. The verdict for `(a, f)` looks at the highest grade present:

| Highest grade | One compatible value | Incompatible values |
|---|---|---|
| Discriminating | **Held** | **Contested** |
| Local | **Provisional** | **Contested** |
| Remote or Absent | **Quarantined** | **Quarantined** |
| none | **Silent** | n/a |

Lineage counts are displayed but never decide.

**Theorem.**
1. The result does not depend on observer order or duplication.
2. A Discriminating witness from any single observer is never lost: its verdict is Held or Contested.
3. An observer that says nothing changes nothing.
4. Majority acceptance violates (3). If each observer independently reports a trap with probability `p < ½`, majority recall is at most `exp(-2m(½-p)²)`.

**Proof.** (1) Union is associative, commutative and idempotent. (2) By the table. (3) Union with the empty set. (4) Adding silent observers raises the quorum. The bound is Hoeffding's. ∎

At `m = 5, p = 0.2`: majority recall is 5.8%, union recall is 67.2%. The core error in majority voting here is reading silence as a "no".

**Held does not mean true.** It means one value has a cue tied to one number and nothing equally strong opposes it.

**The price of union: decoy calibration.** Union accumulates false positives, so their rate must be measured without labels.
1. For each proposed witness, build a decoy by moving it to another anchor in the same document (rotate by half the document's anchors). Build a second, harder decoy by moving it to another anchor in the same sentence.
2. `α̂_f` = (1 + decoys graded Local or better) / (decoys tried). Take the larger of the two estimates.
3. With `U_f` proposals and `T_f` accepted, estimated false share is at most `α̂_f · U_f / T_f`.

This assumes wrong bindings pass the grader about as often as decoys do. That assumption is testable (P6) and may fail. The idea is borrowed from target-decoy search in proteomics `[B]`.

### 1.6 T5: the ceiling of any ensemble

**Theorem.** Let `β` be the share of traps on which every observer is silent. Any fusion rule that sees only observer outputs has trap recall at most `1 - β`.

**Proof.** On those traps the outputs are the same as if the trap were absent, so no function of them can tell. ∎

This is not hypothetical. In a study of 15,600 10-K filings read by four LLMs, about one in twenty filings that all four marked negative did state a qualifying threshold, and the sampled misses traced to rules the models shared ([arXiv 2611.37296](https://arxiv.org/abs/2611.37296)) `[V, abstract]`. A swarm sharing v2.0's prompt shares its missing denominator field.

### 1.7 Residue: what the document said and nobody typed

The residue operator reads the document, so T5 does not bound it.

**Definition.** For anchor `a`, let `ctx(a)` be the tokens and adjacent token pairs in its sentence. Let `filled(a)` be the fields with a Local or better witness from any lineage. Over the corpus:
- `n_t`: anchors with `t` in context. `n_tf`: those that also have `f` filled.
- Rule `t ⇒ f` is admissible if it is supported by at least 3 documents.
- `b_f`: overall fill rate of field `f`.

For each unfilled `f`:

`score(a, f) = max over admissible t of [ WilsonLower(n_tf, n_t) - b_f ]`

**In words.** Elsewhere in this corpus, when "net of" sits near a number, someone fills `net_of`. Here it sits near a number and nobody did.

**No hardcoding.** The cue vocabulary is learned from the swarm's own successes. The kernel contains no word list.

**Limit.** If no observer ever fills `f`, no rule for `f` exists. The kernel must then print `f: NOT OBSERVABLE`, not "no issues".

### 1.8 T7: what can and cannot be said about missing legs

**Impossibility theorem.** For any aggregate rates `0 < R₀ < R₁ < 1` there is a two-subgroup population in which both subgroup rates *fall* while the aggregate rises as observed.

**Proof.** Choose `R₁ < a₁ < a₀ < 1` and `0 < b₁ < b₀ < R₀`. Set `w₀ = (R₀-b₀)/(a₀-b₀)` and `w₁ = (R₁-b₁)/(a₁-b₁)`. Both lie in (0,1) and reproduce the aggregates. ∎ (Example: 0.40 to 0.45 overall, with subgroups 0.80 to 0.70 and 0.30 to 0.20, and shares 0.2 to 0.5.)

So "a Simpson reversal may be hidden here" is true of *every* aggregate and carries no information. The kernel must never emit it.

**What can be computed.** Once one subgroup is stated, the rest is arithmetic. With aggregate `R`, subgroup rate `r` and share `w`:
- Complement rate: `(R - w·r) / (1 - w)`. A result entirely outside [0,1] proves the numbers do not describe the same population.
- Share unknown: `w ≤ min(R/r, (1-R)/(1-r))`.

**Worked example, public data.** Lecanemab ARIA-E: 12.6% overall, 32.6% in APOE4 homozygotes, who were 141 of 898 treated patients `[V, secondary sources]`. Without the share, the kernel commits to "homozygote share at most 38.9%" after rounding. With 15.7%, the complement is [8.81%, 8.94%]. The actual figure for the other patients is 67/757 = 8.85%.

**Holes.** A hole is an unfilled leg of a relation that some witness *states*. The kernel emits three kinds:

| Hole | Licensed by | Status |
|---|---|---|
| Unbound denominator | an intensive measure with no `per` | finding |
| Unreconciled net-of | a `net_of` item with no measure for that item | finding |
| Missing share or complement | a stated subgroup rate and aggregate | finding |

A fourth kind, "peers report this metric and this entity does not", is a pattern and not a relation. It may trigger a probe but is never shown as a finding.

**Commit, then probe.** Before any Wave-2 call, the kernel writes the hole's feasible interval to the ledger, computed from T2 (shortest paths) or the formulas above. In the T2 example the denominator must lie in [115.7, 124.5].
- Value found inside: hole closed.
- Value found outside: denominator or population mismatch, which is itself a trap candidate.
- Nothing found: hole stays open and is reported.

The model cannot steer this, because the prediction is fixed before it is asked. Probes are ranked first by whether closing them raises `β₁`.

### 1.9 T8: a lower bound on what everyone missed

Split lineages into two panels. Let `both`, `only_A`, `only_B` be witness counts.

**Theorem.** Suppose the panels detect independently given the item, with item-specific probabilities `p_k` and `q_k`. Then, in expectation, `E[only_A]·E[only_B]/E[both] ≤ E[missed by both]` **iff** `p` and `q` are non-negatively correlated across items.

**Proof.** With `P = Σp`, `Q = Σq`, `S = Σpq` and `N` items, the inequality `(P-S)(Q-S) ≤ S(N-P-Q+S)` reduces to `PQ ≤ NS`, which is `Cov(p,q) ≥ 0`. ∎

Extra dependence between panels inflates `both` and only lowers the bound. So it can prove *incompleteness*, never completeness. It breaks when panels specialise in different items.

**Its record is mixed.** A recent study calls its own evidence for such intervals modest and shows silent failures ([arXiv 2611.41784](https://arxiv.org/abs/2611.41784)) `[V, abstract]`. open-onto has an unusual advantage: for numeric anchors the scanner knows the true total, so the bound can be checked before it is trusted (P5). It ships only if it passes.

### 1.10 T9: compiling cruxes

**Proposition.** Trap evidence is conjunctive. If a crux needs quotes `a` and `b` together, then `f({a}) = f({b}) = 0` and `f({a,b}) = 1`. Gains increase, so `f` is not submodular over quotes, and greedy selection sees zero gain everywhere.

**Repair.** Make the unit a **bundle**: both quotes, the field that separates them, the arithmetic line, and what would flip the reading. Let `f(S)` be the number of distinct reading-pairs separated by the chosen bundles. This is a coverage function, so it is monotone submodular. Charge each bundle its full token cost.
- Greedy by gain per token, compared with the best single bundle, is at least `½(1-1/e) ≈ 0.316` of optimal `[B]`.
- The kernel also computes an instance-specific upper bound and prints the achieved ratio.
- Price: quotes shared between bundles are charged twice, so the optimum is relative to that cost.

There are no tunable weights. "Optimal" here refers to this objective, not to rubric score.

**Discharge.** After drafting, a compiled crux is discharged if one paragraph contains both values (matched by value and unit) and the separating qualifier. The undischarged list goes to a second pass. `Zplus56` revises with no such list. Two passes at 43% context cost about 267 KB of input, against 620 KB for `Zplus56`.

### 1.11 Why this resists gaming

| Shortcut | Why it fails |
|---|---|
| Emit more witnesses | they need a cue in the right clause, and decoy rates rise |
| Dump the sentence into a field | the cue then covers several anchors, so the grade drops to Local |
| Copy text into the claim | claim text never counts as filling a field |
| Agree with other models | agreement has no effect on verdicts |
| Report fewer problems | the census is fixed by the document, so residue grows |

---

## 2. Falsifiable predictions

**Rules.**
- I searched the repository for the swarm extractions, did not find them, and have not seen any results.
- Before anyone opens the outputs, someone blind to them must map all 56 traps (28 single-domain, 28 cross-domain) to anchors and lock the map by SHA-256.
- 975 = 195 windows × 5, so I assume five models `[?]`. Use lineages throughout.
- **Primary: P1 and P3.** The rest are secondary. "Prior" is my own probability that the prediction survives.

### P1. Fusion gains recall at acceptable cost (prior 0.60)
- **Statistic:** `ΔR` = trap recall of union at Local or better, minus recall of the best single model. Exact McNemar test over 56 traps. Also audited precision on 100 sampled witnesses per arm.
- **Null:** `ΔR = 0`.
- **Keep:** at least 6 net traps gained (10.7 pp) with p < 0.05, and precision loss at most 10 pp.
- **Kill:** gain under 5 pp, or precision loss over 10 pp. The swarm is then not worth its cost.
- **Note:** beating *majority* is nearly guaranteed by construction and must not be reported as evidence.

### P2. Split marks traps (prior 0.45)
- **Statistic:** `S(a) = max over f, λ of -ln π(λ,f)`, over lineages that filled `f` at `a` while another lineage was silent or incompatible. `π(λ,f)` is that lineage's own fill rate, so habitual silence is not mistaken for signal. AUC of trap anchors against non-trap anchors from the same document, matched on sentence length and numbers per sentence.
- **Null:** AUC = 0.50 (standard error about 0.039 with 56 traps).
- **Keep:** AUC at least 0.65, and at least 0.05 above sentence length alone.
- **Kill:** AUC under 0.60, or a 95% lower bound at or below 0.50.

### P3. Residue finds what other models missed (prior 0.55)
- **Needs:** no labels and no new calls.
- **Statistic:** hold out one lineage. Positives are `(a, f)` pairs filled at Local or better *only* by it. Negatives are pairs nobody filled, same field and document. Score with rules learned from the other lineages only. Average AUC over fields and lineages.
- **Null:** AUC = 0.50, confirmed by rotating the filled fields.
- **Keep:** at least 0.70. **Kill:** under 0.60, in which case the fifth principle has no working detector.
- **Warning sign:** a likelihood-based omission detector fell from 0.764-0.825 to 0.591-0.624 AUROC after adjusting for paraphrase ([arXiv 2611.25539](https://arxiv.org/abs/2611.25539)) `[V, abstract]`.

### P4. The shared prompt blinds every lineage to denominators (prior 0.85)
- **Applies only if** the swarm used `EXTRACTION_SYSTEM_PROMPT` unchanged.
- **Statistic:** share of `intensive` records whose last field is a real denominator, not empty and not a net-of item.
- **Keep:** at most 5% in every lineage, with near-zero split on the field. Adding one explicit `per` field to the grammar then raises it to at least 40% on the same windows (needs new calls).
- **Kill:** at least 20% in two or more lineages under the old prompt.

### P5. The unseen bound holds where truth is known (prior 0.70)
- **Statistic:** per document, `only_A·only_B/(both+1)` for numeric anchors, taking the minimum over the three 2-vs-2 lineage splits. Compare with the true count of census anchors nobody typed.
- **Keep:** bound at or below truth in at least 90% of documents with `both ≥ 5`, and pooled ratio of bound to truth between 0.1 and 1.
- **Kill:** pooled ratio above 1 (invalid) or below 0.1 (useless). Do not ship T8.

### P6. Decoys predict real false positives (prior 0.50)
- **Statistic:** audited false share of 100 accepted witnesses, stratified by field, minus the estimate `α̂·U/T`.
- **Keep:** difference at most 10 pp. **Kill:** more than 10 pp. Union must then not be shown without human audit.

### P7. Denominators create checks (prior 0.50)
- **Statistic:** `β₁(G) - β₁(G without ratio edges)` on the 56-document ledger.
- **Expected:** near 0 for v2.0, since `per` is unbound.
- **Keep:** at least 15 once denominators are filled. **Kill:** under 10. The relation graph then has too little to check and should not ship.

### P8. What closes the -1.0 gap (priors: second pass 0.60, compilation 0.35)
- **Design:** {v2.0 packet, compiled bundles} × {one pass, second pass with undischarged list}, on 10 tasks (7 Mode A, 3 Mode B), both tiers, two blind judges.
- **Statistic:** the two main effects on rubric total and trap recall, paired by task.
- **Kill seed 4:** compilation adds under 0.5 points *and* under 3 pp recall. Keep only the second pass.
- **Note:** three Mode B tasks alone cannot reach significance. A 3-0 sweep has a two-sided sign-test p of 0.25.

**Run order:** P4 (first half), P5, P3 and the v2.0 half of P7 need no labels and no new calls. Then P1, P2, P6. Then the parts needing new calls.

---

## 3. Kernel operators

All are pure functions with no new crates, no `unsafe`, no clock and no randomness. Complexities are derived. **Timings are not measured**, so the millisecond target is a goal to benchmark.

| # | Operator | Input | Output | Complexity |
|---|---|---|---|---|
| O1 | `census` | normalized document | anchors with clause ids | O(bytes) |
| O2 | `grade_and_fuse` | anchors, witnesses | verdict per `(anchor, field)` | O(W log W) |
| O3 | `decoy_rate` | anchors, witnesses | `α̂_f`, estimated false share | O(W) |
| O4 | `residue` | anchors, filled fields | scored `(anchor, field, token)` | O(Σ\|ctx\| · \|F\|) |
| O5 | `holes` | fused measures | holes with committed intervals | O(M log M) + shortest paths |
| O6 | `gauge_conflict` | relation graph | one inconsistent cycle, or none | O(V·E) worst case, stops early |
| O7 | `unseen_lower_bound` | panel counts | bound, or refusal | O(1) |
| O8 | `compile` | bundles, budget | chosen bundles, achieved ratio | O(B² · s), B capped at 512 |
| O9 | `discharge` | draft, chosen bundles | undischarged list | O(draft + bundles) |

At N = 5,000: O4 touches about 5,000 × 120 × 8 ≈ 5 million counters. O6 has a worst case near 50 million relaxations. O8 must not call `crux::cards`, which took 3.76 s on the 5,000-statement stress vault.

**Balance check.** `census = typed + untyped`, `legs = filled + holes` and `compiled = discharged + undischarged` are verified before output. A mismatch is an `Err`, not a warning.

### Core arithmetic (not compiled)

```rust
use crate::units::{Interval, UnitError};

/// T7. Rate in the rest of the population, exact at the box corners
/// because the expression is monotone in each argument.
pub fn complement_rate(
    whole: Interval,
    share: Interval,
    part: Interval,
) -> Result<Interval, UnitError> {
    if share.lo < 0.0 || share.hi >= 1.0 {
        return Err(UnitError::Parse("share must lie in [0, 1)".into()));
    }
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for r in [whole.lo, whole.hi] {
        for w in [share.lo, share.hi] {
            for p in [part.lo, part.hi] {
                let x = (r - w * p) / (1.0 - w);
                lo = lo.min(x);
                hi = hi.max(x);
            }
        }
    }
    Interval::new(lo, hi)
}

/// T8. Refuses when the panels overlap too little.
pub fn unseen_lower_bound(both: u32, only_a: u32, only_b: u32) -> Option<f64> {
    (both >= 5).then(|| f64::from(only_a) * f64::from(only_b) / (f64::from(both) + 1.0))
}

/// `lo <= ln(x_to / x_from) <= hi`, asserted by `statement`.
pub struct GaugeEdge {
    pub from: usize,
    pub to: usize,
    pub lo: f64,
    pub hi: f64,
    pub statement: usize,
}

/// T2. `Ok(None)` = consistent. `Ok(Some(c))` = statements on one inconsistent cycle.
pub fn gauge_conflict(n: usize, edges: &[GaugeEdge]) -> Result<Option<Vec<usize>>, String> {
    const EPS: f64 = 1e-9;
    if edges.iter().any(|e| {
        e.from >= n || e.to >= n || !e.lo.is_finite() || !e.hi.is_finite() || e.lo > e.hi
    }) {
        return Err("edge has an unknown vertex or an invalid interval".into());
    }
    let mut dist = vec![0.0f64; n];
    let mut pred: Vec<Option<(usize, usize)>> = vec![None; n];
    let mut touched = None;
    for _ in 0..n {
        touched = None;
        for (k, e) in edges.iter().enumerate() {
            for (u, v, w) in [(e.from, e.to, e.hi), (e.to, e.from, -e.lo)] {
                if dist[u] + w < dist[v] - EPS {
                    dist[v] = dist[u] + w;
                    pred[v] = Some((u, k));
                    touched = Some(v);
                }
            }
        }
        if touched.is_none() {
            return Ok(None);
        }
    }
    let Some(mut v) = touched else {
        return Ok(None);
    };
    let broken = || "predecessor chain is broken".to_string();
    for _ in 0..n {
        v = pred[v].ok_or_else(broken)?.0; // n steps back lands on the cycle
    }
    let start = v;
    let mut cycle = Vec::new();
    loop {
        let (u, k) = pred[v].ok_or_else(broken)?;
        cycle.push(edges[k].statement);
        v = u;
        if v == start {
            break;
        }
    }
    cycle.reverse();
    Ok(Some(cycle))
}
```

Run `gauge_conflict` per connected component to get one witness per component.

**First tests to write:** the 30 / 100 / 25% example must conflict, and must not when the denominator is unbound. The lecanemab complement must contain 8.85%. Shuffling or duplicating witnesses must not change any verdict. Adding a silent observer must not change any verdict.

**Schema.** Witnesses need two additive fields, `cue` and `lineage`, plus a separate `per` field in the `M|` grammar. The existing 975 extractions have no `cue`, so grade them by matching the value's own tokens and report how often that fails.

---

## 4. Where this fails

**Global rule:** `NOT CHECKED` and `PASS` are different words everywhere in the output.

| Failure | Automatic signal | Response |
|---|---|---|
| No observer ever fills a field (shared prompt gap) | fill rate is 0 in all lineages | print `NOT OBSERVABLE`; forbid "no issues" for that field |
| Qualifier lives in a table header or footnote | over 30% of a field's witnesses are Remote | report the field as non-local; probe with the header included |
| Cue is paraphrased ("D&A" for "depreciation") | Absent rate differs sharply between lineages | show the quarantine list; never drop it |
| **Right cue, wrong meaning** ("unlike income net of D&A") | **none** | only a human audit catches it; state this next to every Held count |
| Decoys are easier than real errors | P6 difference above 10 pp | withdraw the false-share estimate |
| Panels specialise in different items | census ratio above 1 | suppress the unseen bound |
| Two entities or metrics wrongly merged | a cycle passes through a vertex with several surface names | downgrade the conflict to Provisional |
| Zero, negative or additive quantities | excluded from the relation graph | print the number skipped; route sums to `tarski_tighten` once it is wired |
| Small corpus | fewer than 3 supporting documents per rule | print `residue rules learned: 0`; likely on 8-document tasks |
| Korean particles split token statistics | rules per language far below English | report per language; treat Korean residue as weak |
| Token budget too small | achieved ratio under 0.6 | print the ratio and the bundles left out |
| Rubric ceiling | baseline is already at 23.5/24 | judge v3.0 on trap recall and fatal errors, not prose score |

**Outside the theory entirely:** traps that need outside knowledge, sources that are wrong but consistent with each other, and omissions that no document hints at. T7 shows the last cannot be fixed by better mathematics.

---

## 5. Against prior art

No single ingredient here is new. I ran a limited set of web searches and found no system that combines them. That is weak evidence of novelty, not proof. The Exa search tool was down (HTTP 402), so the built-in web search was used.

| Approach | What it does | What v3.0 adds | Where it remains better |
|---|---|---|---|
| **GraphRAG** ([2404.16130](https://arxiv.org/abs/2404.16130)) `[V]` | One LLM builds the graph; "gleaning" asks the same model whether it missed entities | Misses are measured against a census, not by asking the model | Corpus-wide thematic summaries |
| **Palantir OAG** `[B]` | Grounds generation in a curated enterprise ontology with typed objects and actions | Works with no prior ontology; reports what is missing | Governance, live operational data, access control |
| **Conformal factuality** ([2402.10978](https://arxiv.org/abs/2402.10978), [2406.09714](https://arxiv.org/abs/2406.09714)) `[search excerpts]` | Filters claims with a statistical guarantee, given labelled calibration data | Needs no labels; addresses omissions, not only false claims | Real guarantees. Decoy estimates are weaker |
| **Self-consistency, majority vote** `[B]` | Picks the most common answer | Silence is not a vote; one well-tied witness survives | Closed questions where most samples are right |
| **Cross-model disagreement** ([2603.25450](https://arxiv.org/abs/2603.25450)) `[V, abstract]` | A second model's surprise flags errors; 0.75 AUROC on MMLU | Residue covers cases where all models agree in error | Simpler, already tested. P2 is close to this work |
| **Multi-agent debate** `[B]` | Models argue toward agreement | No conversation, so no conformity pressure; replayable | Open-ended reasoning |
| **Sheaves with LLMs** ([2401.16713](https://arxiv.org/abs/2401.16713)) `[V, abstract]` | LLM consistency ratings combined globally with sheaf theory | Edge data comes from parsed numbers, not LLM ratings; T1 says which part is empty | Non-numeric contradictions |
| **Submodular context selection** ([2606.20047](https://arxiv.org/abs/2606.20047), [2512.25052](https://arxiv.org/abs/2512.25052)) `[search excerpts]` | Greedy selection under a token budget | Selects complete bundles, then checks the draft used them | General retrieval |
| **open-onto v2.0** `[V]` | One extractor; audits explicit statements | Many extractors, a census, holes, wired kernels, discharge | Simpler, cheaper, already benchmarked |

**The most defensible claim to originality** is the pairing of three things: a model-free census as the fixed total, omission rules learned from the swarm's own successes, and intervals committed before each probe.

---

## 6. Build order

1. **Fix the plumbing.** Separate `per` and `net_of`; put `kind`, `net_of` and `per` in the conflict key; make unrun checks say `NOT CHECKED`; wire the three unused kernels. Re-run v2.0 as the honest baseline.
2. **Run the free tests** on the existing extractions: P4, P5, P3, and the v2.0 half of P7.
3. **Build only what survives.** O1, O2 and O3 first. O4 only if P3 passes, O7 only if P5 passes, O6 only if P7 passes.
4. **Run P8** before writing any claim about the -1.0 gap.

If P1 and P3 both fail, v3.0 should ship as step 1 plus the second-pass discharge check, without the swarm.
