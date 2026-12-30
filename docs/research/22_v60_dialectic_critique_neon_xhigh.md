Executive Verdict

Astra 6.3’s blueprint gets three foundational things right: the

```
  P(L∩C∩W)P(L∩C∩W)
```

chain-rule framing for V8-Scale, strict refusal of raw PDF/OCR in read-only inspection, and the parametric tropical two-potential certificate in D4. Beyond those, the blueprint suffers from
five structural defects
that will either miss the real v5.0 gaps (V8-Scale, V6-Saturated, V5-SmallVault), trigger false alarms on messy KR/EN filings, or blow i128 and combinatorial caps on small inputs:

2A fixes downstream string-parsing while missing upstream leg drops, accounting double-negation, FX rounding-quantum holonomy false positives, and the actual Real 6/6 vs Pseudo 1/6 root cause (opaque alias vs. SI-symbol collisions).

2B’s

```
  U(S)=G(S)−t/1200−n/20U(S)=G(S)−t/1200−n/20
```

over predeclared

```
  HH
```

is unimplementable on open-ended vaults (bio1, eng1, geo1, strat1) and contains an outright logic bug (the

```
  4/3<3/24/3<3/2
```

draft-refutation suppression failure).

2C’s fixed-

```
  h=4h=4
```

strict-win bet commits unnecessary power suicide (killing wealth on ties and throwing away 2 of 6 held-out docs) and inherits an unnecessary cross-candidate origin-disjointness constraint that mathematically blocks

```
  m≥2m≥2
```

on 8-doc vaults.

D1 (

```
  UAVUAV
```

diagonalization) and D3 (primal basis enumeration) fail catastrophically on i128 arithmetic and combinatorics
(

```
  (208)=125,970≫4,096(820​)=125,970≫4,096
```

on a single LP;

```
  10451045
```

overflow on a

```
  2×22×2
```

unimodular system), while
D2
and
D4
carry subtle soundness bugs on flow slicing, nonnegative pullbacks, strict tropical edges, and uncertain edge cancellation.

Scope bloat:
Shipping

```
  UAVUAV
```

rational-root anomalies, bespoke pullback cohomology towers, and brute-force basis enumeration violates the engineering leverage frontier under 0 new crates and #![forbid(unsafe_code)].

1. Critique of 2A: Large-World Lifting (V8-Scale & Messy KR/EN Filings)

Astra’s 2A assumes that moving from string parsing to structured leg tuples + a spanning-tree rate forest + local header shadowing + clause-level bound grammar closes V8-Scale safely. Each of the four mechanisms has concrete failure modes on real filings and 60-doc vaults.

1.1 RollupAccount Leg Tuple Transfer

False Positive — Accounting Double-Negation vs. Reversal Ambiguity:

Astra states:
"An explicit algebraic subtraction of

```
  −3−3
```

contributes

```
  +3+3
```

. A positive magnitude marked as a deduction contributes

```
  −3−3
```

when it is

```
  33
```

. Two incompatible encodings force refusal."

Counterexample (EDGAR 10-K / DART 감사보고서):
In Cash Flow and Income Statements, filings routinely print Less: Operating Expenses | (1,250) or 차감: 법인세비용 | -1,250 where the label (Less:/차감:) and the sign ((...)/-) are
redundant annotations of a single subtraction (-1,250)
. Meanwhile, in a Less: Adjustments section whose rows are mostly positive (500, 200), a single row (100) genuinely denotes a credit reversal (+100).

Failure mode:
Interpreting Less: + (1,250) algebraically as -(-1250) = +1250 creates a
false positive
residual of +2,500. Refusing every row that combines a deduction label with parentheses/minus causes a
silent drop
across ~40% of real K-IFRS/US-GAAP tables. Sign resolution cannot be decided per-leg; it requires a
column-level sign-convention certificate
over the enclosing table block (and explicit refusal only when a block mixes conventions without a subtotal witness).

False Positive & Silent Drop — Key Uniqueness vs. Tranche Splits & Recurring Contracts:

Astra states:
"Coalesce copies only when provenance proves the same event and compatible value. Require one active event per key."

Silent Drop Counterexample:
Voucher V-07 is settled in two partial tranches (V-07 Tranche 1 = 300, Tranche 2 = 200) or amended via a net adjustment (V-07 adj: -50). Enforcing "one active event per key" rejects valid multi-tranche partitions.

False Positive Counterexample:
Two distinct monthly fee vouchers (300 each) cite the same master contract ID and appear in the same PDF addendum. Coalescing by (provenance_doc, key_prefix, amount) collapses two distinct obligations into one, fabricating a -300 conservation violation. Conversely, an unlabelled bold subtotal row in flattened text (losing indentation/rules) passes as an extra leg and double-counts the total.

Silent Drop — Upstream Admission Bottleneck:

Carrying the structured leg tuple
alongside
RollupAccount in balance.rs assumes ledger.rs/balance.rs already admitted the leg. In v5.0, transport::rate and fx::convert_at are 1-hop; any 2-hop voucher leg is dropped
before
RollupAccount is assembled. Replacing prose parsing at Compiler::rollup without moving multi-hop unit closure
upstream of
ledger::plan and RollupAccount assembly still silently drops multi-hop legs.

1.2 Multi-Hop Rate Forest

False Positive — Rate-Basis Mixing (IAS 21 / K-IFRS 1021 / ASC 830):

Astra builds one rate graph per guard and verifies chords by multiplicative

```
  H1H1
```

.

Counterexample:
Note 2 of a single FY2025 filing (same entity, same period, same document) quotes Closing rate 1 USD = 1,400 KRW (stock), Average rate 1 USD = 1,350 KRW (flow), and a transaction-date or facility-hedge rate 1 USD = 1,300 KRW. Even if guarded by stock/flow, two vouchers settled on different dates within FY2025 have different spot rates, creating a spurious non-unit chord (1400/1300 != 1) ->
false positive

```
  H1H1
```

anomaly
. Worse, if USD -> EUR is given at Average (0.90) and EUR -> KRW is given at Closing (1,500), there is no chord to catch the mismatch: Astra’s forest composes 1 USD = 1,350 KRW across incompatible rate policies ->
false positive conservation violation
.

False Positive & Soundness Bug — Exact Chords on Rounded FX Quotes + Spanning-Tree Wrapping Inflation:

Counterexample:
Real published FX tables round to 2–4 decimals: USD/EUR = 0.92, EUR/JPY = 163.50, USD/JPY = 150.40. Exact product 0.92 * 163.50 = 150.42 != 150.40 (defect 7521/7520). Treating rates as exact rationals triggers a
100% false positive holonomy violation
on almost every 3-currency table in existence.

Mathematical defect in spanning-tree potentials:
Astra suggests switching to outward interval enclosures for uncertain rates, but
you cannot compute node potentials

```
  pv/pupv​/pu​
```

on a spanning tree of interval rates
: different spanning trees produce strictly different interval widths for the same pair

```
  (u,v)(u,v)
```

(wrapping effect), violating permutation invariance and potentially fabricating or hiding conflicts depending on arbitrary tree root choice. Interval rate conversion must preserve the explicit symbolic/edge path or use all-pairs tightest enclosure via exact interval Floyd–Warshall on

```
  log⁡log
```

-free rational products (intersecting parallel paths, never picking an arbitrary spanning tree).

Soundness Trap — Overdetermined Chords Under SI Intervention:

Suppose the baseline has a consistent triangle 1 A = 2 B, 1 B = 3 C, 1 A = 6 C. Now intervene rate(B->C) := 4. Does A -> C remain 6 (direct edge) or become 8 (2-hop tree path)? Under a spanning-tree forest, the answer depends arbitrarily on which edge was chosen as the tree edge vs. chord. Under intervention, any non-tree chord touching an intervened rate component must either be declared derived (Compiler::bind) or flagged as an
overdetermined intervention ambiguity
(refusal), never silently resolved by tree topology.

1.3 Scoped Verbatim Header Basis Healing

Sibling Leak — Flat-Text Shadowing & Footnote Scope Inversion:

Astra permits an enclosing declaration to be shadowed by a narrower declaration.

Counterexample:
Page 4 has Section 1: Alpha Holdings ("AX"), then an embedded subsidiary table Table 1.2: Apex Logistics ("AX"), followed at page bottom by Footnote 1: AX debt excludes leases (referring to Alpha Holdings). In flat/markdown extraction where table end markers are lost or headings flatten to equal depth, Footnote 1 inherits the shadowed Apex Logistics binding ->
sibling leak
.

Sibling Leak — Korean Universal Legal Pronouns (당사, 연결회사, 지배기업):

In a DART filing bundle containing both a parent report and a subsidiary audit report, both define 당사 ("the Company") locally to different legal entities. If a third reconciliation memo cites the bundle (or cites both documents), Astra’s
"cited cross-reference"
rule either leaks 당사 across the parent/subsidiary boundary or fails to bind. Generic role-pronouns must
never
cross document boundaries via citation alone; cross-document transport requires an explicit entity-ID anchor.

Silent Drop — Cross-Document Paralysis on Multi-Voucher Vaults (V8-Scale):

Astra writes:
"If two sibling headers both introduce AX, a row under the first header may resolve locally to the first sibling. An unqualified AX in a third document remains unresolved. Require a cited cross-reference... to leave the document."

Counterexample:
In a 60-doc deal room, Doc 1 defines Project Orion ("OR") and declares voucher range V-01..V-18; Doc 40 is a rival memo defining Orion Retail ("OR"); Docs 2–19 are the 18 voucher slips printing Account: OR | Voucher V-07
without
an explicit "see Doc 1 §2" string. Under Astra’s rule, the mere presence of rival Doc 40 paralyzes all 18 vouchers ->
0/12 silent drop
. Binding a voucher to Doc 1 should be licensed by
unique joint key-tuple ownership
(short_code, declared_key_series_membership) — i.e., OR + V-07 ∈ K(Doc 1) uniquely identifies Doc 1 iff no rival declaring OR also claims V-07.

Undiagnosed Root Cause of Real 6/6 vs. Pseudo 1/6 — Opaque Alias vs. SI Unit Collision:

Astra prescribes a 0 pp real-pseudo gate without explaining why v5.0 scored 6/6 Real vs. 1/6 Pseudo. Look at Astra’s own worked fixture: eight +2 A, eight +3 B, one +4 C. In deterministic lexers (kr_en_struct / role.rs), single-letter or short opaque tokens (A, C, K, M, S, T, V, W, m, g, s, h)
collide directly with built-in SI units/prefixes
(Ampere, Coulomb, Kelvin, Mega, Siemens, Tesla, Volt, Watt), and casing/3-letter uppercase regexes ([A-Z]{3}) treat real ISO currencies (USD, KRW) differently from opaque symbols (U1, Q9, A).
Fix:
Declared local currency/unit/entity tokens in an active scope must
shadow
built-in SI symbols (or require explicit unit-table membership before SI fallback), and currency recognition must be driven strictly by declared conversion/table headers, never ASCII-length or English-casing heuristics.

1.4 Statement-Bound Lifting & Frozen Partition

```
  KK
```

False Positive — Cross-Sentence Waiver / Carve-Out Blindness:

Clause-level parsing of
"Liquidity must be at least $50M."
lifts Rule::AtLeast(50M). Sentence 2 (or Footnote 4):
"Except during an Acquisition Quarter, when the minimum is $35M."
Missing cross-sentence exception markers (except, subject to, waived, 단,, 예외적으로, 면제) lifts a conditional covenant as unconditional ->
false positive breach
. Any clause within a window containing an unresolved forward/backward exception marker or footnote reference (*, ¹, 주1) must be downgraded to Guarded (refusing unconditional conflict).

False Positive / Inversion — Korean & English Event-of-Default Double Negatives:

Astra’s grammar lifts "X must be >= b" / "X는 b 이상이어야 한다". Real debt covenants routinely state the violation trigger instead:
"An Event of Default occurs if X falls below 100"
/
"X가 100 미만일 경우 기한이익이 상실된다."
A naive comparator extractor sees X < 100 / 미만 and emits Rule::AtMost(100, strict=true) —
inverting the covenant polarity (X < 100 instead of X >= 100)
-> catastrophic
false positive
on every compliant vault! The grammar must explicitly distinguish
obligation modality
(must be, 이상이어야 한다) from
trigger/breach modality
(default if, 위반, 기한이익 상실), negating the comparator (<

```
  ↔↔
```

>=, <=

```
  ↔↔
```

>) under breach modality and refusing unrecognized modality.

Silent Drop & False Positive — Voided Ranges and Variable-Width Keys:

Astra freezes

```
  KK
```

from
"a finite printed range with a single prefix and width"
.

"V-1 through V-18" has start width 1 ("1") and end width 2 ("18") ->
silent drop
.

"V-01 through V-18 (V-09 voided)" -> if V-09 is not excluded from

```
  KK
```

, either a
silent drop
(incomplete partition) if absent, or a
false positive
if an archived V-09 slip remains in the vault alongside a void notice.

2. Critique of 2B: Proof-Only vantage --complement + Priced Silence

2.1 Why

```
  U(S)=G(S)−t/1200−n/20U(S)=G(S)−t/1200−n/20
```

Over Predeclared

```
  HH
```

Fails

Predeclared Finite

```
  HH
```

Does Not Exist on Open-Ended Vaults (bio1, eng1, geo1, strat1):

onto vantage --complement --draft draft.md is a zero-LLM, zero-domain-literal deterministic engine. On bio1 (assay/pathway analysis), eng1 (design trade-off), geo1 (policy/supply chain), or strat1 (strategic memo), there is
no predeclared finite set

```
  HH
```

of mutually exclusive action alternatives
in the input vault or draft.

If you try to synthesize

```
  HH
```

mechanically as {draft_claim, not_draft_claim, unknown},

```
  HH
```

becomes theater.

Worse, Astra writes:
"With no such pairs, unresolved exhaustiveness that could reverse the conclusion, or an empty survivor set, stay silent."
On open-ended vaults, exhaustiveness is almost never provable ->
100% silence
, destroying concise glm-5.4 drafts where legacy vantage --complement already wins 5W/3L.

Empty Survivor Set Paradox:
When a vault contains a genuine Farkas conservation contradiction (e.g., reported total 160 != 157) and the draft blindly repeated 160, the premise set is inconsistent, so the surviving alternative set

```
  HS=∅HS​=∅
```

! Astra’s rule (
"or an empty survivor set, stay silent"
) silences the single highest-value proof in the entire engine unless you redefine

```
  HH
```

over the

```
  2∣O∣2∣O∣
```

repair subsets—which is exponential and has no non-arbitrary prior weights.

Concrete Mathematical Bug — The

```
  4/3<3/24/3<3/2
```

Draft-Refutation Suppression Failure:

Suppose a decision has 4 uniform predeclared alternatives

```
  H={A,B,C,D}H={A,B,C,D}
```

(

```
  wh=1wh​=1
```

). The 4 KB flash draft explicitly commits to

```
  AA
```

, which is
wrong
. A verified kernel proof refutes

```
  AA
```

, leaving

```
  HS={B,C,D}HS​={B,C,D}
```

.

Astra’s realized mass ratio:

```
  W(H)/W(HS)=4/3=1.333<3/2W(H)/W(HS​)=4/3=1.333<3/2
```

.

Result:
Astra’s mandatory

```
  3/23/2
```

gate
suppresses a verified mathematical refutation of the draft’s own stated answer!
Whether refuting the draft’s explicit commitment is valuable has nothing to do with whether 2 or 5 alternatives remain unrefuted.

Clone-Splitting Non-Invariance & Magic-Constant Pathology:

Clone splitting:
Splitting alternative

```
  BB
```

in

```
  H={A,B}H={A,B}
```

into

```
  {B1,B2,B3,B4}{B1​,B2​,B3​,B4​}
```

drops

```
  W(H)/W(HS)W(H)/W(HS​)
```

from

```
  22
```

to

```
  5/4<3/25/4<3/2
```

and

```
  G(S)G(S)
```

from

```
  11
```

to

```
  0.40.4
```

, flipping emit/silence without changing any fact or proof.

Bias against deep proofs:
-t/1200 is uncalibrated to draft length (a 240-token proof pays the same -0.20 penalty on a 4,000-token flash draft as on a 300-token glm-5.4 draft) and strictly penalizes multi-origin Farkas/MUS witnesses (which require citing 4+ spans) relative to shallow 2-span proofs.

Card-stuffing incentive:
-n/20 penalizes two clean 80-token cards (-0.10) twice as much as cramming them into one 160-token mega-card (-0.05).

2.2 Concrete Replacement: Zero-Magic-Constant Epistemic Proof-Delta + Strict Silence Gate (

```
  ΔΔ
```

-Gate)

Why did vantage --complement lose 2W/6L on verbose flash drafts while winning 5W/3L on concise glm-5.4 drafts? Because flash already synthesizes surface facts and caveats across most documents, so injecting unverified heuristic leads / string-unmatched paraphrases causes churn and hedging; glm-5.4 omits load-bearing origins or leaves cross-document math/conflicts uncomputed.

Replace Astra’s

```
  HH
```

and

```
  U(S)U(S)
```

completely with a
domain-agnostic, zero-magic-constant formal proof-delta predicate

```
  Δ(p,D)Δ(p,D)
```

:

Deterministic Draft Footprint Extraction (Zero LLM):

Using the same deterministic scanner as 2A, extract from the draft

```
  DD
```

:

```
  O(D)O(D)
```

: the set of source origin IDs cited, anchored, or quantitatively echoed (unique normalized quantity + scope match) in

```
  DD
```

.

```
  C(D)C(D)
```

: typed explicit commitments in

```
  DD
```

(point values

```
  x=vx=v
```

, bounds

```
  x≥bx≥b
```

, exact tipping/contact thresholds, consistency assertions, or active-version stance claims).

Note:

```
  DD
```

never supplies evidence to the solver; it defines only the coverage/commitment boundary.

Admissible Proof Pool

```
  PP
```

(Includes Non-Numeric Open-Ended Vaults):

Every candidate packet

```
  p∈Pp∈P
```

must pass
independent replay (verify(p) == Ok)
and
support minimality
(no strict subset of

```
  Supp(p)Supp(p)
```

replays

```
  ϕ(p)ϕ(p)
```

) with

```
  ∣Supp(p)∣≥2∣Supp(p)∣≥2
```

:

Numeric/Algebraic Families:
Farkas/MUS contradiction, Multiplicative/Additive Sheaf

```
  H1H1
```

cycle, Parametric Tropical cycle boundary, Exact Tipping/Zonotope crossing, DM/Polytope Counterworld pair + discriminating observable.

Non-Numeric Epistemic Family (for bio1/eng1/geo1/strat1):
Replayed
Scoped Stance/Supersession Contradiction
— two distinct minimal origins

```
  (o1,o2)(o1​,o2​)
```

on the exact same normalized (entity, metric/claim_key, valid_slice) with verified opposite polarity (Support vs Refute) or an active D2 (k, v) supersession/retraction overriding an earlier cited statement. (Zero heuristic "parallax" or checklist tips ever enter

```
  PP
```

.)

Three-Tier Lexicographic Proof-Delta Gate

```
  Δ(p,D)Δ(p,D)
```

(Zero Magic Constants):

A replayed minimal proof

```
  p∈Pp∈P
```

is admissible iff it satisfies at least one exact logical tier:

Tier 1 — Direct Refutation (

```
  C(D)∪{ϕ(p)}⊢⊥C(D)∪{ϕ(p)}⊢⊥
```

):

The replayed conclusion

```
  ϕ(p)ϕ(p)
```

mathematically or bitemporally contradicts an explicit commitment in

```
  DD
```

(wrong computed total/residual, wrong sign/direction, value outside certified interval, wrong first-binding face or tipping point, or asserting a retracted/superseded claim).
Fires even when

```
  Supp(p)⊆O(D)Supp(p)⊆O(D)
```

— rescuing saturated 4 KB flash drafts that read every doc yet miscomputed the joint inference, with no

```
  4/3<3/24/3<3/2
```

failure!

Tier 2 — Uncited Minimal-Origin Discovery (

```
  Supp(p)⊈O(D)Supp(p)⊆O(D)
```

AND

```
  C(D)⊭ϕ(p)C(D)⊨ϕ(p)
```

):

At least one indispensable origin in the minimal witness

```
  Supp(p)Supp(p)
```

is absent from

```
  O(D)O(D)
```

, and

```
  DD
```

has not already asserted

```
  ϕ(p)ϕ(p)
```

.
Fires cleanly on concise glm-5.4 drafts missing a source or cross-doc conflict; automatically stays silent on saturated flash drafts that already cited every origin in

```
  Supp(p)Supp(p)
```

without error!

Tier 3 — Unresolved Counterworld Separation (Non-Identifiability):

```
  pp
```

exhibits two replayed feasible worlds

```
  w+,w−w+​,w−​
```

agreeing on all premises in

```
  O(D)O(D)
```

while straddling a decision threshold or yielding distinct values for a quantity that

```
  DD
```

treated as determinate, plus a verified discriminating observable outside

```
  O(D)O(D)
```

.

Pareto Selection & Strict Silence:

Remove dominated proofs (same formal conclusion

```
  ϕϕ
```

or strict superset support at equal/lower tier).

Strict Silence Rule:
If the filtered set is empty, emit "" (zero tokens, zero boilerplate, zero soft warnings).

Otherwise, emit in strict lexicographic order (Tier 1 < Tier 2 < Tier 3, smallest |Supp(p)|, canonical span order) greedily packing complete verified proof cards until the caller-specified byte/token budget is reached (never truncating a proof mid-witness).

Why this beats Placebo on BOTH strata:

On
clean saturated flash drafts
: Tier 1 is empty (no error), Tier 2 is empty (all minimal origins already cited), Tier 3 is empty

```
    ⟹  ⟹
```

Strict Silence
(eliminating all 6 churn-induced losses).

On
flawed saturated flash drafts
: Tier 1 emits only the surgical refutation witness

```
    ⟹  ⟹
```

fixes the hidden error without essay rewrite churn.

On
concise glm-5.4 drafts
: Tier 1 and Tier 2 fire reliably on both quantitative and open-ended (bio1/eng1/geo1/strat1) vaults without needing an unconstructible

```
  HH
```

.

3. Critique of 2C: Small-Vault align All-In Short-Block Bet (2^4 = 16 >= 10)

3.1 Three Severe Flaws in Astra’s 2C

Unnecessary Tie-Kill Power Suicide (2.48x Self-Inflicted Power Loss):

Astra writes:
"precommit

```
  hh
```

and stake all wealth on each of

```
  hh
```

strict wins. Any tie, loss or unaccounted trial fails the bet... Two unused roots cannot be a retry."

Math check:
Under the conditional null

```
  E[Xs∣Fs−1]≤0E[Xs​∣Fs−1​]≤0
```

for

```
  Xs∈{−1,0,+1}Xs​∈{−1,0,+1}
```

, the pure d=1 multiplier

```
  1+Xs1+Xs​
```

satisfies:

```
  E[1+Xs∣Fs−1]=1+E[Xs∣Fs−1]≤1,E[1+Xs​∣Fs−1​]=1+E[Xs​∣Fs−1​]≤1,
```

with

```
  1+Xs=21+Xs​=2
```

on a win (

```
  +1+1
```

),

```
  11
```

on a tie (

```
  00
```

— wealth preserved!)
, and

```
  00
```

on a loss (

```
  −1−1
```

).

Zeroing wealth on ties (0) and discarding docs 5 & 6 (to fit legacy Calibrator::freeze with

```
  p=2−hp=2−h
```

) throws away massive power on sparse 8-doc vaults where 1–2 docs routinely omit the candidate or tie!

Concrete power comparison
at

```
  P(+1)=0.70P(+1)=0.70
```

,

```
  P(0)=0.25P(0)=0.25
```

,

```
  P(−1)=0.05P(−1)=0.05
```

on an 8-doc vault (2 discovery + 6 held-out):

Astra’s fixed-

```
  h=4h=4
```

strict-win bet:

```
  0.704=24.01%0.704=24.01%
```

(even below Astra’s own V13 20/80 = 25% gate!).

Exact martingale

```
  ∏s=16(1+Xs)∏s=16​(1+Xs​)
```

across all 6 held-out docs (passes whenever

```
  L=0L=0
```

and

```
  W≥4W≥4
```

):

```
  0.706+6(0.705)(0.25)+15(0.704)(0.252)=59.48%0.706+6(0.705)(0.25)+15(0.704)(0.252)=59.48%
```

—

```
  2.48×2.48×
```

the power
at the exact same supermartingale guarantee (

```
  E[Eτ]≤1E[Eτ​]≤1
```

)!

Cross-Candidate Disjointness Self-Contradiction (The

```
  m≥2m≥2
```

Wall):

Astra retains P7 Family::freeze’s rule forbidding origin reuse
across different candidates
(

```
  2+4m≤8  ⟹  m≤12+4m≤8⟹m≤1
```

). Thus testing

```
  m=2m=2
```

candidates is
impossible
in an 8-doc vault!

Statistical error in inheriting P7’s constraint:
e-BH guarantees

```
  FDR≤αFDR≤α
```

under
arbitrary dependence
across candidates

```
  i∈{1,…,m}i∈{1,…,m}
```

via linearity of expectation (

```
  E[FDP]≤αm∑i∈I0E[Ei,τ]E[FDP]≤mα​∑i∈I0​​E[Ei,τ​]
```

). Disjointness is required
only
(a) between discovery origins and test origins, and (b) across sequential blocks

```
  s=1,…,Hs=1,…,H
```

within each candidate’s martingale.

Testing all

```
  mm
```

frozen candidates
synchronously
on the
same 6 held-out blocks
(committing all

```
  mm
```

predictions for block

```
  ss
```

before unsealing block

```
  ss
```

, stopping at a joint stopping time

```
  τ≤6τ≤6
```

adapted to the joint filtration

```
  FsFs​
```

) preserves

```
  E[Ei,τ]≤1E[Ei,τ​]≤1
```

for every

```
  i∈I0i∈I0​
```

, hence exact e-BH FDR control

```
  ≤α≤α
```

for

```
  m∈{1,2,3,4}m∈{1,2,3,4}
```

inside an 8-doc vault!

The Conditioning / Exchangeability Elephant on Natural Observational Vaults:

Astra’s synthetic "assign a fair random binary group at each site" is a simulation toy that Astra admits cannot be applied to real filings (
"In observational strata without such a design, return review-only"
). That means Astra’s 2C
still leaves applied = 0 on real observational 8-doc vaults!

Counterexample (Correlated False Twin):
False bridge Sub_A_Rev <-> Parent_Rev vs. easy control Sub_A_Rev <-> Parent_CapEx. Across 4 disjoint quarterly filings (Q1–Q4), even fully number-masked and order-randomized, Sub_A_Rev shares sign, scale, and margin structure with Parent_Rev, beating Parent_CapEx 4/4 times with probability

```
  ≈1≈1
```

, violating

```
  E[Xs∣Fs−1]≤0E[Xs​∣Fs−1​]≤0
```

.

Sharper observational defense:
Replace fuzzy score-difference tests with
Exact Algebraic Holdout Closure against Matched Structural-Equivalence Rivals
(identical dimension, unit, stock/flow role, sign domain, and discovery-fit score): score

```
  +1+1
```

iff candidate achieves
exact
residual

```
  =0=0
```

(within printed rounding quantum) on a held-out multi-term conservation law while the matched rival fails; score

```
  00
```

if
both
close (neutralizing degenerate zero rows) or
neither
closes; score

```
  −1−1
```

if rival closes and candidate fails. Being "5% closer in magnitude" never scores a win; only exact multi-term algebraic identity does. Still gate observational deployment behind the fixed-look 29-vault audit, but now real 8-doc vaults have a non-vacuous path to valid yield.

3.2 Strictly Better Exact Finite-Sample E-Process: Unified 3-Arm Exact Rational Mixture

Pure d=1 dies permanently on a single typo (

```
  Et=0Et​=0
```

even after 14 wins + 1 loss), forcing Astra to introduce a fragile pre-reveal protocol switch between "all-in" and "P7 mixture". Instead, replace Evidence::update with a
single unified, pre-committed exact dyadic-rational supermartingale
including d = 1:

```
  Etv6  =  58∏s≤t(1+Xs)  +  14∏s≤t ⁣(1+Xs2)  +  18∏s≤t ⁣(1+Xs4).Etv6​=85​s≤t∏​(1+Xs​)+41​s≤t∏​(1+2Xs​​)+81​s≤t∏​(1+4Xs​​).
```

Exact Supermartingale Validity:
Convex combination (

```
  58+14+18=185​+41​+81​=1
```

) of three nonnegative supermartingales starting at

```
  11
```

, with ties (

```
  Xs=0Xs​=0
```

) preserving wealth (*1). Exact optional stopping holds at any bounded joint stopping time

```
  ττ
```

.

Clears e-BH at

```
  α=1/10α=1/10
```

on 8-doc vaults (2 discovery + 6 shared held-out blocks):

```
  W=4,L=0W=4,L=0
```

(any ties):

```
  58(16)+14(8116)+18(625256)=23,6972,048≈11.571≥1085​(16)+41​(1681​)+81​(256625​)=2,04823,697​≈11.571≥10
```

(
passes

```
  m=1m=1
```

).

```
  W=5,L=0W=5,L=0
```

(any ties):

```
  58(32)+14(24332)+18(31251024)=182,5178,192≈22.280≥2085​(32)+41​(32243​)+81​(10243125​)=8,192182,517​≈22.280≥20
```

(
passes

```
  m=2m=2
```

).

```
  W=6,L=0W=6,L=0
```

:

```
  58(64)+14(72964)+18(156254096)=1,419,65732,768≈43.324≥4085​(64)+41​(64729​)+81​(409615625​)=32,7681,419,657​≈43.324≥40
```

(
passes up to

```
  m=4m=4
```

).

Survives Losses on Larger/Noisy Vaults:
If 1 source has an error (

```
  L=1L=1
```

), arm 1 zeroes out, while arms 2 & 3 survive and recover to

```
  11.904>1011.904>10
```

at

```
  W=11,L=1W=11,L=1
```

(and arm 3 sustains optimal growth on moderate-signal

```
  p≈0.65p≈0.65
```

large vaults).

Zero i128 Overflow Across the Entire P7 Cap:
At the maximum P7 horizon of 40 trials per candidate, worst-case denominator is

```
  8⋅440=283≈9.67×10248⋅440=283≈9.67×1024
```

and worst-case numerator is

```
  540≈9.09×1027540≈9.09×1027
```

, both

```
  >1010×>1010×
```

below i128::MAX (

```
  ≈1.7×1038≈1.7×1038
```

).

Zero Protocol-Selection Risk:
One frozen formula handles both 8-doc vaults and 100-doc vaults with no meta-choice.

4. Critique of 2D: Ranking, Mathematical Edge Cases, i128 Traps & Soundness Bugs

4.1 Value-to-Risk Ranking (0 New Crates, #![forbid(unsafe_code)])

Rank
Module
Breakthrough Value / Risk
Verdict
1
D4: Parametric Tropical Cycle + Two Potentials
Highest ratio.
Detects whole-loop regime collapse before any single scalar slack approaches 0; reuses TropicalGraph::analyze; ~250 LOC;

```
  O(V+E)O(V+E)
```

linear replay.
SHIP FULL
(apply 3 math fixes below)
2
D2 (Core): Bitemporal State::at(k, v) + Reconciliation Bridge Lowering
High value / low risk.
Fixes genuine future-leakage and revision-time bugs (Supersede already has effective_date/withdrawal); lowers bridges straight into existing Farkas/Sheaf.
SHIP CORE
(cut bespoke pullback cohomology tower; fix flow slicing & cone signs)
3
D1 (Pruned): Kind::Mul Projection + Interval Chords + Coprime-Base

```
  zTA=0zTA=0
```

Cancellation
High value if pruned / terrible if full.
Reusing sheaf_h1::Kind::Mul + exact row-dependence cancellation powers V8-Scale rates and hidden-factor proofs with zero overflow. Full

```
  UAVUAV
```

+

```
  dd
```

-th roots + McCormick has near-zero real-filing ROI and blows i128.
SHIP PRUNED
(
CUT

```
  UAVUAV
```

diagonalization,

```
  dd
```

-th root refutations, and McCormick)
4
D3: Minimax Sensor LP + Pairwise Complement
Lowest immediate ratio.
Real worlds are constrained polytopes, not unconstrained zonotopes; Astra’s primal basis enumerator explodes at

```
  d=6d=6
```

; longest path to reader discovery over V7’s strong A3p (23W/6L).
DEFER TO WAVE 3
(rip out basis enumerator; use Exact 1D/2D Dual + Existing Simplex)

4.2 Concrete Mathematical Edge Cases, i128 Overflow Traps & Soundness Bugs

D1 Traps

i128 Catastrophic Overflow in

```
  UAVUAV
```

Row-Op Replay (Even on a

```
  2×22×2
```

Unimodular System!):

Take

```
  x2y3=b1x2y3=b1​
```

,

```
  x3y5=b2x3y5=b2​
```

(

```
  det⁡A=1detA=1
```

) with realistic 10-digit coprime filing/SI values

```
  b1=109+7b1​=109+7
```

,

```
  b2=109+9b2​=109+9
```

. Replaying Astra’s elementary row operations computes

```
  b2′′=b15/b23≈1045/1027b2′′​=b15​/b23​≈1045/1027
```

->
150-bit numerator > i128::MAX (

```
  1.7×10381.7×1038
```

) -> instant overflow on

```
  2×22×2
```

!
On a

```
  3×33×3
```

system with single-digit primes

```
  {3,5,7}{3,5,7}
```

, an intermediate multiplier of 46 (well below Astra’s cap of 127) hits

```
  746>2127746>2127
```

. Add Kannan–Bachem intermediate exponent swell on

```
  16×1616×16
```

matrices, and Astra’s exponent cap 127 caps constantly.

Exact Overflow-Free Fix (Pairwise Coprime Base, ~45 LOC pure Rust):
Maintain a pairwise coprime integer base

```
  G={g1,…,gm}G={g1​,…,gm​}
```

(

```
  gp>1gp​>1
```

, computed purely via gcd and exact division on original numerators/denominators, so every

```
  gp≤max⁡∣bk∣gp​≤max∣bk​∣
```

stays within i128 forever). Represent every

```
  bk=∏pgpekpbk​=∏p​gpekp​​
```

as an integer exponent vector

```
  ekek​
```

. Then row-dependence cancellation

```
  ∏kbkzk=1  ⟺  ∀p, ∑kzkekp=0∏k​bkzk​​=1⟺∀p, ∑k​zk​ekp​=0
```

—
pure i128 linear combinations with zero rational explosion!
(And if

```
  dd
```

-th power testing were ever needed, because

```
  GG
```

is pairwise coprime—note

```
  G={4,9}G={4,9}
```

is coprime even though

```
  4=224=22
```

—

```
  ∏pgpep∏p​gpep​​
```

is a

```
  dd
```

-th power iff for every

```
  pp
```

,

```
  gpgp​
```

itself is an

```
  mpmp​
```

-th power where

```
  mp=d/gcd⁡(d,∣ep∣)mp​=d/gcd(d,∣ep​∣)
```

, requiring bisection only on original-scale i128

```
  gpgp​
```

, never on exploded products!)

Epistemic Misuse of Rational-Only Refutation:
Flagging

```
  x2=2x2=2
```

as an algebraic refutation is meaningless on continuous physical/financial measurements; keeping only

```
  zTA=0zTA=0
```

refutations guarantees impossibility over all of

```
  R>0R>0​
```

.

McCormick i128 Overflow & Vacuousness:
For box endpoints at

```
  10111011
```

(like the 4-doc Joule fixture 100,800,000,000), u*U is

```
  10221022
```

; multiplying by a single simplex pivot overflows i128. On unbounded/wide positive variables ([0, 10^9]), McCormick cuts are vacuous anyway. Keep only the trivial 20-line AM-GM check

```
  4xy≤(x+y)24xy≤(x+y)2
```

when exact x+y=s and xy=p coexist.

D2 Traps

Soundness Bug — Stock vs. Flow Slicing Corruption:

Astra partitions valid time at every effective boundary and evaluates statements per slice. A
stock
(Balance Sheet Debt as of 2025-12-31) evaluates at a point; a
flow
(FY2025 Revenue = 100 over [2025-01-01, 2026-01-01)) is an
interval integral
, NOT a constant value on sub-slices! Slicing FY2025 at a mid-year revision boundary 2025-07-01 and intersecting FY2025 = 100 with H1 2025 = 45 on [2025-01-01, 2025-07-01) fabricates a
false positive contradiction (100 != 45)
. Flows may never be projected onto proper sub-intervals without an explicit additive partition law (FY = H1 + H2).

Soundness Bug — Ghost Negative Cells in Affine Pullback

```
  Dz=bDz=b
```

:

Astra tests pullback compatibility via unconstrained equalities

```
  Dz=bDz=b
```

(c^T D = 0, c^T b = 1).

Counterexample:
Vintage 1 reports nonnegative revenue cells

```
  A+B=100A+B=100
```

. Vintage 2 reports subset

```
  B=130B=130
```

. Unconstrained

```
  Dz=bDz=b
```

finds the "valid" point

```
  A=−30,B=130A=−30,B=130
```

and certifies
compatible
, missing a part-exceeds-whole restatement impossibility! Pullbacks over declared nonnegative domains must lower into the
conic Farkas solver
(z_i >= 0), not pure linear equality Dz = b.

D3 Traps

Combinatorial & i128 Blowup in Primal Basis Enumeration:

Astra proposes enumerating up to

```
  (2d+2qd)(d2d+2q​)
```

primal bases with

```
  d=8d=8
```

generators and cap 4,096.

Exact count:
For

```
  d=8,q=2d=8,q=2
```

,

```
  (208)=125,970(820​)=125,970
```

bases —

```
  30×30×
```

over the entire request budget on ONE LP
(out of

```
  137×4=548137×4=548
```

LPs)! Even

```
  d=6,q=2d=6,q=2
```

is

```
  (166)=8,008>4,096(616​)=8,008>4,096
```

. Solving an

```
  8×88×8
```

rational linear system also raises denominators to the 8th power ((10^5)^8 = 10^40 > i128::MAX).

Exact Algorithmic Replacement — Solve the 1D/2D Dual!

For

```
  q≤2q≤2
```

sensors, the dual

```
  min⁡λ∈Qq∑i=1d∣gi−(MSTλ)i∣+ηT∣λ∣minλ∈Qq​∑i=1d​∣gi​−(MST​λ)i​∣+ηT∣λ∣
```

lives in
1D or 2D
regardless of

```
  dd
```

:

```
  q=1q=1
```

:
Exact global optimum is a weighted median over

```
  d+1d+1
```

rational breakpoints

```
  {0}∪{gi/mi}{0}∪{gi​/mi​}
```

in

```
  O(dlog⁡d)O(dlogd)
```

with
zero matrix inversions
!

```
  q=2q=2
```

:
Exact global optimum is an intersection of 2 lines from

```
  d+2d+2
```

lines (for all

```
  d=32d=32
```

WorldProgram symbols: at most

```
  (342)=561(234​)=561
```

```
  2×22×2
```

Cramer solves!). Complementary slackness recovers exact primal

```
  d∗d∗
```

via a single

```
  2×22×2
```

solve, verified by

```
  gTd∗==F(λ∗)gTd∗==F(λ∗)
```

.

Modeling/Soundness Bug — Unconstrained Zonotope Produces Infeasible Counterworlds:

In open-onto, worlds have conservation equalities

```
  Ax=bAx=b
```

and covenant/nonnegativity inequalities

```
  Cx≤hCx≤h
```

. Projecting a box onto

```
  ker⁡(A)ker(A)
```

is a
slice
of a hypercube (constrained polytope), NOT a zonotope

```
  G[−1,1]dG[−1,1]d
```

. Generating counterworlds

```
  z+=d,z−=−dz+​=d,z−​=−d
```

from an unconstrained zonotope violates

```
  Ax=bAx=b
```

or

```
  Cx≤hCx≤h
```

! When constraints are active, bypass the zonotope box completely and call the
existing exact rational simplex solver (kernel/lin.rs)
directly on the two-copy polytope

```
  {(x+,x−):Ax±=b, Cx±≤h, ∣HS(x+−x−)∣≤2η}{(x+​,x−​):Ax±​=b, Cx±​≤h, ∣HS​(x+​−x−​)∣≤2η}
```

maximizing

```
  cT(x+−x−)/2cT(x+​−x−​)/2
```

. Zero new LP engine needed.

D4 Traps

Soundness Bug — Strict Difference Edges Break the Two-Potential Certificate at

```
  t∗t∗​
```

:

Suppose a binding cycle

```
  C∗C∗​
```

contains at least one strict edge (

```
  xv−xu<ae−betxv​−xu​<ae​−be​t
```

, from 2A’s exceeds/초과/미만). At

```
  t=t∗=AC∗/BC∗t=t∗​=AC∗​​/BC∗​​
```

, summing around

```
  C∗C∗​
```

yields

```
  0<00<0
```

—
no strictly feasible potential

```
  π(∗)π(∗)
```

exists at

```
  t∗t∗​
```

!

Fix:
Require

```
  π(0)π(0)
```

to be
strictly feasible
on all strict edges at

```
  t=0t=0
```

(and

```
  ≤≤
```

on non-strict), and

```
  π(∗)π(∗)
```

to satisfy the
closed relaxation

```
  ≤≤
```

on all edges at

```
  t∗t∗​
```

. Then for every

```
  θ∈[0,1)θ∈[0,1)
```

,

```
  (1−θ)π(0)+θπ(∗)(1−θ)π(0)+θπ(∗)
```

is strictly feasible on every strict edge, certifying the entire half-open feasible interval

```
  [0,t∗)[0,t∗​)
```

, while

```
  C∗C∗​
```

refutes

```
  t≥t∗t≥t∗​
```

!

Termination & i128 Traps in Iterative Negative-Cycle Descent:

Zero-contact edge case (

```
  AC=0,BC>0AC​=0,BC​>0
```

):
Produces

```
  tk+1=0tk+1​=0
```

; the loop must halt immediately and emit exact contact

```
  t∗=0t∗​=0
```

(failing at

```
  t>0t>0
```

, or already at

```
  t=0t=0
```

if strict), never re-entering Bellman–Ford with a stalled endpoint.

Bellman–Ford lcm compounding:
Evaluating

```
  ae−be(pk/qk)ae​−be​(pk​/qk​)
```

per edge as independent KRat additions multiplies denominators along paths and overflows i128. Before each Bellman–Ford pass at

```
  tk=pk/qktk​=pk​/qk​
```

, clear the
single common integer denominator

```
  Qk=qk⋅lcme(den(ae),den(be))Qk​=qk​⋅lcme​(den(ae​),den(be​))
```

once and run Bellman–Ford in exact scaled i128 integers (checked add only; overflow -> bracket refusal).

Soundness Bug — Per-Edge Worst-Case Shift Destroys Cycle Cancellation:

Astra’s D4 ends by shifting affine slacks

```
  ai−bit+ciTzai​−bi​t+ciT​z
```

to

```
  ai−bit−∥ci∥1ai​−bi​t−∥ci​∥1​
```

. This is
ONLY
exact for independent explicit slacks on an unclipped box—never for coupled difference edges!

Counterexample:

```
  x2−x1≤2−t+z1x2​−x1​≤2−t+z1​
```

and

```
  x1−x2≤2−t−z1x1​−x2​≤2−t−z1​
```

(

```
  z1∈[−1,1]z1​∈[−1,1]
```

). True cycle sum for every

```
  z1z1​
```

is

```
  (2−t+z1)+(2−t−z1)=4−2t  ⟹  t∗=2(2−t+z1​)+(2−t−z1​)=4−2t⟹t∗​=2
```

. Shifting each edge independently by

```
  −∥ce∥1=−1−∥ce​∥1​=−1
```

gives

```
  (1−t)+(1−t)=2−2t  ⟹  (1−t)+(1−t)=2−2t⟹
```

bogus

```
  t∗=1t∗​=1
```

! Forbid applying per-edge

```
  −∥ce∥1−∥ce​∥1​
```

shifts inside tropical cycles.

5. Converged v6.0 Cut-Line & Sharp Rust Module Plan

5.1 Explicit Cut List (Deleted from Astra’s Blueprint)

CUT
D1 full unimodular

```
  UAVUAV
```

diagonalization,

```
  dd
```

-th root rational-only bisection, and McCormick box relaxations.

CUT
2B predeclared alternative space

```
  HH
```

and magic-constant utility

```
  U(S)=G(S)−t/1200−n/20U(S)=G(S)−t/1200−n/20
```

/ 3/2 mass ratio.

CUT
2C fixed-

```
  h=4h=4
```

tie-killing protocol & separate pre-reveal stratum switch.

CUT
D2 bespoke OffsetBlock/Complex pullback cohomology tower (use standard bridge rows in Farkas/Sheaf on State::at(k, v)).

CUT
D3 primal

```
  (2d+2qd)(d2d+2q​)
```

LP basis enumerator.

5.2 Shared Foundation (Pre-Wave, 100% Pure Synchronous Rust 2024, #![forbid(unsafe_code)])

Module:
crates/onto-core/src/kernel/lin.rs

```rust
/// Single request-wide meter threaded through scan, bind, compile, solve, and replay.
/// Replaces isolated per-call Budget::default() allocations in kernel/bridge.rs.
pub struct RequestMeter {
    pub search_steps_rem: u64,   // 16_000_000 cap
    pub replay_steps_rem: u64,   //  8_000_000 cap
    pub live_scratch_bytes: usize,
    pub max_scratch_bytes: usize, // 32 * 1024 * 1024 cap
}

impl RequestMeter {
    pub fn charge_search(&mut self, steps: u64) -> Result<(), MeterExhausted>;
    pub fn charge_replay(&mut self, steps: u64) -> Result<(), MeterExhausted>;
    pub fn reserve_scratch(&mut self, bytes: usize) -> Result<ScratchGuard, MeterExhausted>;
}
```

Invariant:
Every allocation and solver/verifier step debits RequestMeter before mutating scratch; freed scratch decrements live_scratch_bytes, steps are never refunded; exhaustion returns ObligationStatus::Capped while preserving already-replayed local proofs.

5.3 Wave 1 — Close V8-Scale (0/12 -> >=10/12, 0 pp Real–Pseudo Gap, 0 Sibling Leaks)

Modules:

crates/onto-core/src/ledger.rs, balance.rs, transport.rs

crates/onto-core/src/kernel/kr_en_struct/{fx.rs, scope.rs}

crates/onto-core/src/program.rs, conservation.rs

crates/onto-core/src/kernel/bridge.rs

```rust
// crates/onto-core/src/transport.rs (upstream of ledger::plan & RollupAccount)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RateBasis { Closing, Average, SpotDate(DateKey), Contractual(ScopeId), ExactIdentity }

pub struct RateEdge {
    pub from_unit: UnitId,
    pub to_unit: UnitId,
    pub basis: RateBasis,
    pub lo: KRat,            // exact rounding-quantum lower bound (> 0)
    pub hi: KRat,            // exact rounding-quantum upper bound (>= lo)
    pub invertible: bool,    // false for directed-only fee/tax/quote rules
    pub origin: OriginId,
    pub span: ByteSpan,
}

pub struct RatePathWitness {
    pub edges: Vec<(EdgeId, i8)>, // +1 forward, -1 inverse (only if invertible)
    pub factor_lo: KRat,          // exact product (or intersection across parallel verified routes)
    pub factor_hi: KRat,
    pub basis: RateBasis,
    pub overdetermined_chord: bool, // true => refuse point SI intervention unless edge is causal root
}

// crates/onto-core/src/balance.rs (typed leg tuple replaces presentation-string parsing)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SignEncoding { SignedValue, MagnitudeAdd, MagnitudeDeduct, ColumnRedundantDeduct }

pub struct TypedLeg {
    pub key: PartitionKey,
    pub tranche_idx: u16,              // permits explicit multi-tranche splits under one key
    pub var: VarId,
    pub sign_encoding: SignEncoding,
    pub net_sign: i8,                  // +1 or -1 resolved via table-column homogeneity check
    pub rate_path: Option<RatePathWitness>,
    pub guard: GuardSlice,
    pub support: Vec<OriginId>,
}

// crates/onto-core/src/program.rs (obligation receipt + strictness preservation)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modality { Obligation, BreachTrigger } // BreachTrigger flips < <-> >=, <= <-> >

pub struct BoundRule {
    pub expr: ExprId,
    pub bound: KRat,
    pub at_least: bool,
    pub strict: bool,
    pub guarded_exception: bool,       // true if footnote/waiver/except marker in window => no unconditional conflict
    pub span: ByteSpan,
    pub support: Vec<OriginId>,
}

pub enum ObligationStatus { VerifiedConflict, VerifiedFeasible, Open(MissStage), Capped, InvalidInput }
pub struct ObligationReceipt {
    pub target_id: TargetId,
    pub status: ObligationStatus,
    pub row_manifest: Vec<RowId>,      // every required original row accounted for
    pub dropped_reasons: Vec<(SpanId, MissStage)>,
}
```

Key Fixes Enforced in Wave 1:

Declared-Symbol Shadowing:
Scoped local currencies/entities/units shadow built-in SI symbols (A, B, C, K, M, S, T, V, W), eliminating Real vs Pseudo lexical drift.

Key-Series-Anchored Aliasing:
Cross-document short-code resolution succeeds without sibling leak iff (short_code, declared_key_series_membership) uniquely resolves to one declaring document (blocks rival siblings; refuses generic pronouns like 당사 across docs).

Table-Block Sign Homogeneity:
Resolve Less: (1,250) once per column convention; refuse mixed-sign deduction blocks unless an explicit subtotal witnesses the sign.

Interval-Aware Multi-Hop Rate Closure Upstream:
Build rate paths
before
RollupAccount admission; verify chords via 1 in [prod_lo, prod_hi] (zero false alarms on 2–4 decimal rounded FX quotes); forbid crossing RateBasis.

Strict Inequality Replay in kernel/bridge.rs:
Preserve strict: bool from BoundRule into Farkas/margin checks; verify strict feasibility via positive common margin

```
  m>0m>0
```

and strict infeasibility via verified dual upper bound

```
  m≤0m≤0
```

.

Verification Replay Invariant:
Rebuild every compiled row directly from pinned source ByteSpans; check residual sign on original un-substituted legs, verify every RatePathWitness product & RateBasis uniformity, check strictness on original coordinates, and confirm ObligationReceipt.dropped_reasons.is_empty() before emitting any global feasibility or tipping flag.

Wave 1 Stopping / Abort Criteria:

Historical V8-Scale 12 worlds: >= 10/12 violations, >= 10/12 exact tips, >= 10/12 SI interventions (>= 5/6 Real, >= 5/6 Pseudo), 0/12 clean false alarms.

New V11 48 KR/EN templates: >= 42/48 per task,
0 pp
Real–Pseudo paired gap,
0/192
false alarms on clean & near-miss controls,
0
sibling leaks.

All V1–V10 regressions untouched (G3=0/148, G4=0/54, I2=0/395, 56doc conserve median regression <= 5%, zero writes).

Abort/Pivot:
If a gold-row oracle fails > 2/48, halt parser work and repair kernel/bridge.rs projection first.

5.4 Wave 2 — Close V6-Saturated (

```
  ΔΔ
```

-Gate) + Close V5-SmallVault (3-Arm E-Process) + D2 Core (State::at(k,v))

Modules:

crates/onto-core/src/state.rs (D2 Core bitemporal replay)

crates/onto-core/src/vantage.rs (

```
  ΔΔ
```

-Gate complement)

crates/onto-core/src/kernel/evalue_align.rs, evalue_align/calibration.rs, crates/onto-core/src/align.rs

```rust
// crates/onto-core/src/state.rs (D2 Core)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QuantityKind { StockPoint(DateKey), FlowInterval(DateKey, DateKey) }

impl State {
    /// Replays only complete committed batches <= k, resolves latest Supersede/Withdrawal
    /// visible at k with effective_date <= v. Never slices a FlowInterval across proper sub-intervals.
    pub fn at(events: &[Event], k: BatchOrdinal, v: ValidSlice) -> Result<Self, BitemporalError>;
}

// crates/onto-core/src/vantage.rs (Zero-Magic-Constant Delta-Gate)
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum DeltaTier {
    Tier1DirectRefutation,       // C(D) U {phi(p)} |- bot
    Tier2UncitedMinimalSupport,  // Supp(p) \not\subseteq O(D) and C(D) \not|= phi(p)
    Tier3CounterworldSeparation, // w_+, w_- agree on O(D), disagree on target + sensor outside O(D)
}

pub enum ProofPayload {
    FarkasMus(MusWitness),
    SheafCycle(CycleWitness),
    TropicalBoundary(TropicalWitness),
    TippingContact(TipWitness),
    CounterworldPair(CounterworldWitness),
    ScopedStanceConflict(StanceOrSupersessionWitness), // covers open-ended bio1/eng1/geo1/strat1
}

pub struct VerifiedDeltaCard {
    pub tier: DeltaTier,
    pub payload: ProofPayload,
    pub minimal_support: Vec<OriginId>, // |minimal_support| >= 2, replay-verified minimal
    pub rendered: String,
}

pub fn select_complement_delta(
    draft: &DraftFootprint,
    proofs: &[ProofPayload],
    byte_budget: usize,
    meter: &mut RequestMeter,
) -> Vec<VerifiedDeltaCard>; // empty vec => strict silence ""

// crates/onto-core/src/kernel/evalue_align.rs (Unified 3-Arm Exact Supermartingale)
pub struct UnifiedEProcess {
    pub arm_1: KRat,   // prod (1 + X_s),     weight 5/8
    pub arm_1_2: KRat, // prod (1 + X_s / 2), weight 1/4
    pub arm_1_4: KRat, // prod (1 + X_s / 4), weight 1/8
    pub trials: u16,
}

impl UnifiedEProcess {
    pub fn new() -> Self;
    /// X_s in {-1, 0, +1}. Ties (0) multiply all arms by 1 (preserving wealth).
    pub fn update(&mut self, sign: i8) -> Result<(), OverflowError>;
    /// Exact rational E_t = (5/8)*arm_1 + (1/4)*arm_1_2 + (1/8)*arm_1_4.
    pub fn wealth(&self) -> Result<KRat, OverflowError>;
}

/// Synchronous multi-candidate schedule: discovery origins disjoint from test blocks,
/// test blocks pairwise disjoint across s=1..H, shared synchronously across candidates 1..m.
pub struct SynchronousFamily {
    pub discovery_origins: BTreeSet<OriginId>,
    pub block_origins: Vec<BTreeSet<OriginId>>, // pairwise disjoint & disjoint from discovery
    pub candidates: Vec<CandidateId>,
    pub processes: Vec<UnifiedEProcess>,
}
```

Verification Replay Invariants:

D2 Core:
Reordering batches with ordinal

```
  >k>k
```

produces byte-identical State::at(k, v); withdrawing a Supersede restores predecessor; any flow comparison checks exact interval match or explicit licensed partition bridge (lowering nonnegative cells into Farkas with z >= 0).

```
  ΔΔ
```

-Gate:
Every emitted VerifiedDeltaCard independently passes verify(payload) == Ok, is_support_minimal, and the exact DeltaTier predicate against DraftFootprint; zero unverified text enters render.

Unified Align:
SynchronousFamily replays the entire immutable transcript from scratch, asserts zero overlap between discovery_origins and any block_origins[s], zero overlap between block_origins[s1] and block_origins[s2] (

```
  s1≠s2s1​=s2​
```

), asserts every candidate committed before block

```
  ss
```

unsealing, checks UnifiedEProcess::wealth at the single joint stopping time

```
  ττ
```

, and runs e_bh at

```
  α=1/10α=1/10
```

with post-veto recomputation until every retained

```
  ii
```

satisfies

```
  Ei≥m/(α∣R∣)Ei​≥m/(α∣R∣)
```

.

Wave 2 Stopping / Abort Criteria:

V12 (vantage --complement):
Beats both legacy complement and Placebo on
both
saturated (flash 3–4 KB) AND concise (glm-5.4) strata (p <= 1/120 sign test, >= 90% silence on clean saturated controls, 0 unverified claims, no regression on open-ended bio1/eng1/geo1/strat1).
Abort:
If concise stratum loses to legacy complement, inspect ScopedStanceConflict coverage before shipping.

V13 (align):
Exact finite-sample enumeration confirms

```
  FDR≤0.10FDR≤0.10
```

under both independent and fully correlated candidate streams; >= 25/80 true 8-doc vaults applied (>= 2x Astra’s tie-killing yield on tie-bearing vaults), <= 8/80 null vaults, 0/40 insufficient-root vaults, 0 digit leaks, and separate 29-vault fixed-look 0/29 audit before enabling observational auto-apply.

5.5 Wave 3 — Frontier Algebraic & Active-Measurement Kernels (D4 Full + D1 Pruned + D3 Redesigned)

Modules:

crates/onto-core/src/kernel/tropical.rs (D4 Parametric Tropical)

crates/onto-core/src/kernel/sheaf_h1/{graph.rs, coprime.rs} (D1 Pruned)

crates/onto-core/src/kernel/zonotope_pi/sensor_dual.rs (D3 Exact 1D/2D Dual + 2-Copy Simplex)

```rust
// crates/onto-core/src/kernel/tropical.rs (D4 — Priority #1 in Wave 3)
pub struct ParamEdge {
    pub from: usize,
    pub to: usize,
    pub a: KRat,       // intercept
    pub b: KRat,       // slope (weight = a - b * t)
    pub strict: bool,  // true => x_to - x_from < a - b * t
    pub origin: OriginId,
}

pub struct TropicalRegimeCertificate {
    pub t_star: KRat,
    pub strict_binding: bool,         // true iff >= 1 edge in cycle is strict (feasible on [0, t*))
    pub pot_zero: Vec<KRat>,          // strictly feasible on strict edges at t=0, <= on non-strict
    pub pot_star: Vec<KRat>,          // closed-feasible (<=) on all edges at t=t_star
    pub binding_cycle: Vec<usize>,    // simple cycle edges with sum(b) > 0, sum(a) - sum(b)*t_star == 0
}

pub fn solve_parametric_tropical(
    n_verts: usize,
    edges: &[ParamEdge],
    t_max: KRat,
    meter: &mut RequestMeter,
) -> Result<TropicalRegimeOutcome, TropicalError>; // uses single common-denominator scaled-i128 Bellman-Ford

// crates/onto-core/src/kernel/sheaf_h1/coprime.rs (D1 Pruned — Priority #2 in Wave 3)
pub struct CoprimeBase {
    pub generators: Vec<i128>, // pairwise coprime integers > 1, all <= max input magnitude
}

pub struct MonomialCancellationCertificate {
    pub row_multipliers: Vec<i128>,   // z such that z^T A == 0 (exact integer nullspace vector)
    pub non_zero_base_idx: usize,     // generator index p where sum_k z_k * e_{kp} != 0
    pub net_exponent: i128,           // proves prod b_k^{z_k} != 1 over R_{>0} without multiplying rationals
    pub origins: Vec<OriginId>,
}

// crates/onto-core/src/kernel/zonotope_pi/sensor_dual.rs (D3 Redesigned — Priority #3 in Wave 3)
pub struct SensorRadiusCertificate {
    pub sensor_ids: Vec<SensorId>,    // len <= 2
    pub radius: KRat,                 // exact minimax half-diameter
    pub dual_lambda: Vec<KRat>,       // len == sensor_ids.len() (1D/2D exact dual for unconstrained zonotope)
    pub counterworld_pos: Vec<KRat>,  // feasible world x_+
    pub counterworld_neg: Vec<KRat>,  // feasible world x_- agreeing within +-eta on sensor_ids
    pub straddles_threshold: Option<KRat>,
}

/// Dispatches to O(d log d) 1D dual (q=1), O(d^2) 2x2-Cramer 2D dual (q=2) on unconstrained
/// zonotopes, or existing exact rational simplex on 2-copy polytopes when Ax=b / Cx<=h bind.
pub fn certify_sensor_pair(
    world: &ConstrainedTarget,
    sensors: &[SensorRow],            // 1 or 2 rows
    meter: &mut RequestMeter,
) -> Result<SensorRadiusCertificate, SensorError>;
```

Verification Replay Invariants:

D4:
Replay pot_zero (strict < on strict edges, <= on non-strict), pot_star (<= on all edges at t_star), verify binding_cycle is a closed simple directed cycle with B_C > 0 and A_C - B_C * t_star == 0, and check strict_binding == binding_cycle.iter().any(|e| e.strict). Total replay time

```
  O(V+E)O(V+E)
```

.

D1 Pruned:
Verify z^T A == 0 on original exponent rows; verify pairwise coprimality gcd(g_p, g_q) == 1 of CoprimeBase; verify b_k == prod g_p^{e_{kp}} for each involved row; verify sum_k z_k * e_{kp} != 0 for non_zero_base_idx. Zero i128 overflow possible.

D3 Redesigned:
Independently replay that
both
counterworld_pos and counterworld_neg satisfy
all
original constraints

```
  Ax=b, Cx≤hAx=b, Cx≤h
```

, satisfy

```
  ∣HS(x+−x−)∣≤2η∣HS​(x+​−x−​)∣≤2η
```

, and achieve

```
  12cT(x+−x−)==radius==dual_obj(λ)21​cT(x+​−x−​)==radius==dual_obj(λ)
```

. Reject any candidate whose counterworlds violate constraints or fail exact zero-duality-gap equality.

Wave 3 Stopping / Abort Criteria:

D4:
>= 44/48 exact matches vs. exhaustive simple-cycle oracle on

```
  V≤8V≤8
```

graphs (including strict edges, zero-contact

```
  AC=0AC​=0
```

, ties, and negative slopes), 0/48 false finite tips, 0/32 accepted mutated witnesses.

D1 Pruned:
>= 44/48 exact positive certificates on multiplicative chords, hidden-factor cancellations, and AM-GM cuts; 0/48 false conflicts (including rounded FX quotes and zero factors);
zero
i128 overflows on 10-digit coprime filing inputs.

D3 Redesigned:
>= 44/48 optimal pairs up to ties across

```
  d≤32d≤32
```

symbols with 0 basis-cap truncations on unconstrained

```
  q≤2q≤2
```

benchmarks and 100% constraint-feasible counterworld replay; ship to deal_with_options
only
if blind discovery beats A3p by >= 12/120 net validated discoveries per tier without losing diversity (within 0.02 of A3p). Otherwise retain certify_sensor_pair strictly as an internal diagnostic for Tier-3

```
  ΔΔ
```

-Gate counterworlds.