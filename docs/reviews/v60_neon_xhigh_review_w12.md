Final Pre-Ship Adversarial Audit — open-onto v6.0 (Wave 1 + Wave 2)

Verdict: NO-SHIP.
There are
9 BLOCKER
,
3 MAJOR
, and
1 MINOR
concrete bugs across the diff, including a broken kernel certificate seal, an i128 overflow inside documented limits, an FDR soundness violation in apply_synchronous_evalue, bitemporal state leakage/wrong resurrection in State::at, H2 grounding violations, and multiple false-positive Cost-0 hard contradictions on clean inputs.

BLOCKER Findings

1. BLOCKER — Broken EValue certificate seal + panicking arithmetic on externally constructed UnifiedEProcess

Location:
crates/onto-core/src/kernel/evalue_align/calibration.rs:14, crates/onto-core/src/kernel/evalue_align/unified.rs:24-38, 89-93, 103-105

Bug:
EValue(Rat) was widened to EValue(pub(super) Rat), while UnifiedEProcess exposes
all
fields as pub (pub e: Rat, pub arms: [Rat; 3], pub wins: u16, pub eligible: u16, etc.) alongside pub fn e_value(&self) -> EValue { EValue(self.e) }. Any external caller can directly forge arbitrary (including negative or arbitrarily large) EValues bypassing Calibrator::freeze and all supermartingale checks, and can trigger an arithmetic overflow panic in step().

Counterexample:

```rust
// 1. Forge arbitrary (or negative) EValue bypassing the kernel seal:
let fake = UnifiedEProcess {
    alpha: Rat::new(1, 20).unwrap(),
    arms: [Rat::ONE; 3],
    e: Rat::integer(1_000_000), // or Rat::integer(-10), breaking EValue >= 0
    maximum: Rat::ONE,
    first_crossing: None,
    wins: u16::MAX, losses: 0, ties: 0, skipped: 0, eligible: 0, origin_count: 0,
};
let forged_ev: EValue = fake.e_value(); // passes e_bh() with zero evidence
let _ = fake.step(1, 1, true, 1);       // PANICS at `next.wins += 1` (line 91)
```

Minimal fix:
Make all fields of UnifiedEProcess private (expose read-only getters e(), wins(), losses(), ties(), eligible(), arms(), maximum(), first_crossing(), skipped(), origin_count(), alpha(), updating align.rs:3200-3206 to call them), and replace next.wins += 1 / next.losses += 1 / next.ties += 1 with checked_add(1).ok_or(Stop::Overflow)?.

2. BLOCKER — i128 overflow inside stated MAX_SYNC_BLOCKS = 40 / MAX_SYNC_CANDIDATES = 16 limits

Location:
crates/onto-core/src/kernel/evalue_align/unified.rs:11-12, 18, 75-88, 267-278

Bug:
The doc comment bounds only the denominator (

```
  8⋅440=283≪2127−18⋅440=283≪2127−1
```

), overlooking that placing w0 = 5 * 2^{37} over common denominator

```
  283283
```

produces an odd numerator:

```
  N40=5⋅2120+340⋅241+540>5⋅2120≈2122.32N40​=5⋅2120+340⋅241+540>5⋅2120≈2122.32
```

leaving a multiplicative headroom of only

```
  ⌊(2127−1)/N40⌋=25⌊(2127−1)/N40​⌋=25
```

before i128::MAX. Any comparison or multiplication with an odd factor

```
  ≥26≥26
```

(coprime to

```
  283283
```

, so gcd pre-reduction cannot help) returns Err(Stop::Overflow).

Counterexamples:

SynchronousFamily::select_ebh(): design.alpha = Rat::new(3, 20)? (0.15), candidates = 1..=16, 40 included blocks where candidates 1..=9 win all 40 blocks and 10..=16 lose all 40. At rank

```
  k=9k=9
```

, the e-BH threshold is

```
  m/(αk)=16/((3/20)⋅9)=320/27m/(αk)=16/((3/20)⋅9)=320/27
```

(

```
  gcd⁡(283,27)=1gcd(283,27)=1
```

). Checking

```
  E40≥320/27E40​≥320/27
```

multiplies

```
  N40⋅27>135⋅2120>2127−1=i128::MAX  ⟹  N40​⋅27>135⋅2120>2127−1=i128::MAX⟹
```

Err(Stop::Overflow).

UnifiedEProcess::step(): alpha = Rat::new(27, 10_000_000_000_000)?, 40 wins. After 39 wins

```
  E39≈3.44×1011<1/α≈3.70×1011E39​≈3.44×1011<1/α≈3.70×1011
```

, so first_crossing is still None entering block 40; next.e.cmp_checked(Rat::ONE.div(self.alpha)?) computes

```
  N40⋅27>i128::MAX  ⟹  N40​⋅27>i128::MAX⟹
```

Err(Stop::Overflow).
(Additionally, if Rat::cmp_checked does not pre-divide by gcd(self.d, other.d), self.maximum.max(next.e) overflows at block 25 for all

```
  αα
```

, since

```
  N25⋅D24>5⋅2126>i128::MAXN25​⋅D24​>5⋅2126>i128::MAX
```

.)

Minimal fix:
Either (a) implement exact 256-bit widening comparison in Rat::cmp_checked (pure u128 64-bit limb cross-multiply, zero unsafe, infallible for valid Rat) and ensure e_bh compares e_i against m / (alpha * k) via cmp_checked (never e_i.mul(alpha)), or (b) reduce MAX_SYNC_BLOCKS to a bound where

```
  NtNt​
```

leaves full headroom for cmp_checked and e_bh (e.g.,

```
  ≤24≤24
```

if cmp_checked lacks gcd, or

```
  ≤30≤30
```

with gcd).

3. BLOCKER — Post-hoc conflict pruning of the e-BH rejection set violates finite-sample

```
  FDR≤αFDR≤α
```

Location:
crates/onto-core/src/align.rs:3171-3209

Bug:
apply_synchronous_evalue runs family.select_ebh() to obtain rejection set

```
  RR
```

of size

```
  k=∣R∣k=∣R∣
```

(where every

```
  i∈Ri∈R
```

satisfies

```
  Ei≥mαkEi​≥αkm​
```

), and then drops selected candidates via !conflict_anchor && !conflict_active in ascending cid order to produce a smaller admitted set

```
  R′⊂RR′⊂R
```

(

```
  ∣R′∣<k∣R′∣<k
```

)
without re-verifying

```
  Ei≥mα∣R′∣Ei​≥α∣R′∣m​
```

. Because e-BH's FDR proof requires cancelling

```
  kk
```

against the denominator

```
  ∣R∣=k∣R∣=k
```

, shrinking the denominator while keeping a false discovery inflates

```
  FDPFDP
```

by up to

```
  k/∣R′∣k/∣R′∣
```

.

Counterexample (exact UnifiedEProcess):

Let

```
  m=10m=10
```

,

```
  α=1/4α=1/4
```

(0.25), 3 blocks, and

```
  (S1,S2,S3)∈{−1,+1}3(S1​,S2​,S3​)∈{−1,+1}3
```

uniform i.i.d. Rademacher.

Candidates 1..=4

```
  ∈H0∈H0​
```

have signs

```
  X(1)=(S1,S2,S3)X(1)=(S1​,S2​,S3​)
```

,

```
  X(2)=(−S1,S2,S3)X(2)=(−S1​,S2​,S3​)
```

,

```
  X(3)=(S1,−S2,S3)X(3)=(S1​,−S2​,S3​)
```

,

```
  X(4)=(−S1,−S2,S3)X(4)=(−S1​,−S2​,S3​)
```

. Each is an exact conditional null martingale (

```
  E[Xs(i)∣Fs−1]=0E[Xs(i)​∣Fs−1​]=0
```

), and their 3-win events are pairwise disjoint, each with probability

```
  1/81/8
```

and

```
  E3=3117512≈6.088E3​=5123117​≈6.088
```

.

Candidates 5..=10

```
  ∈H1∈H1​
```

win all 3 blocks deterministically (

```
  E3=3117/512E3​=3117/512
```

), and each conflicts with candidates 1..=4 (or conflicts with anchors).

With probability

```
  4⋅18=124⋅81​=21​
```

, one null

```
  i∈{1..=4}i∈{1..=4}
```

attains

```
  E3=6.088≥T7=10(1/4)⋅7=407≈5.714E3​=6.088≥T7​=(1/4)⋅710​=740​≈5.714
```

, so e_bh selects

```
  R={i,5..=10}R={i,5..=10}
```

(

```
  ∣R∣=7∣R∣=7
```

,

```
  FDP(R)=1/7FDP(R)=1/7
```

).

apply_synchronous_evalue admits cid = i (lower ID) and drops 5..=10 via conflict_active (or conflict_anchor), leaving

```
  R′={i}R′={i}
```

with

```
  FDP(R′)=1FDP(R′)=1
```

.

Resulting finite-sample FDR is

```
  12⋅1+12⋅0=0.50=2α>α=0.2521​⋅1+21​⋅0=0.50=2α>α=0.25
```

.

Minimal fix:
Reject anchor-conflicting candidates upfront before freezing/running e-BH. After select_ebh(), resolve mutual conflicts in descending e order (tie-break ascending cid) to obtain a conflict-free subset

```
  R′R′
```

, then run a fixed-point shrink: repeatedly drop any

```
  i∈R′i∈R′
```

with

```
  Ei<mα∣R′∣Ei​<α∣R′∣m​
```

until every remaining

```
  i∈R∗i∈R∗
```

satisfies

```
  Ei≥mα∣R∗∣Ei​≥α∣R∗∣m​
```

(at the fixed point,

```
  FDP(R∗)≤αm∑i∈H0Ei  ⟹  E[FDP(R∗)]≤αFDP(R∗)≤mα​∑i∈H0​​Ei​⟹E[FDP(R∗)]≤α
```

).

4. BLOCKER — State::at leaks future statements, wrongly resurrects superseded statements, and leaves st.supersedes unpruned

Location:
crates/onto-core/src/state.rs:719-763

Bug:

Line 721 (if rec.withdrawn && rec.effective.is_none() { return true; }) unconditionally retains every withdrawal without effective, even when the supersession it withdraws had eff > valid_at and was dropped.

Lines 751-762 prune statements, measurements, links, hyperlinks, laws, frames, conflicts against future_stmts, but omit st.supersedes.

Counterexamples:

Let

```
  T1<T2<T3<T4T1​<T2​<T3​<T4​
```

, s1.valid_from = T1, s2.valid_from = T1, s3.valid_from = T3.

Batch 1 (T1): insert s1, s2, and Supersede { old: s1, new: Some(s2), effective: Some(T1), withdrawn: false }.

Batch 2 (T3): insert s3, and Supersede { old: s1, new: Some(s3), effective: None, withdrawn: false }.

Batch 3 (T4): Supersede { old: s1, new: Some(s3), effective: None, withdrawn: true } (withdraws only (s1, s3)).

Calling State::at(&batches, known_at = T4, valid_at = T2) keeps rec_s2, drops rec_s3 (

```
  T3>T2T3​>T2​
```

),
keeps
rec_s3_withdraw (line 721), and deletes s3 from st.statements. st.supersedes[s1] ends with [rec_s2(withdrawn=false), rec_s3_withdraw(new=Some(s3), withdrawn=true)], leaking deleted future statement s3 into valid_at = T2 and wrongly resurrecting s1 if inactive() inspects history.last() despite (s1, s2) never being withdrawn.

s1.valid_from = T3, s2.valid_from = T3, Supersede { old: s1, new: Some(s2), effective: Some(T1), withdrawn: false } at T1. At (known_at = T3, valid_at = T2), s1 and s2 are deleted from st.statements, while st.supersedes[s1] remains with dangling references to both deleted statements.

Minimal fix:
For each old in st.supersedes, resolve per-rec.new pairs: retain a non-withdrawn record with eff <= valid_at iff no subsequent withdrawn: true record for the same rec.new (with effective.is_none() or eff <= valid_at) cancels it—dropping both cancelled records and orphaned withdrawals. Then inside if !future_stmts.is_empty(), also prune st.supersedes:

```rust
st.supersedes.retain(|old, h| {
    if future_stmts.contains(old) {
        return false;
    }
    h.retain(|r| r.new.as_ref().is_none_or(|n| !future_stmts.contains(n)));
    !h.is_empty()
});
```

5. BLOCKER — Unbounded .contains() currency inference turns dimensionless counts (unit = "1") into currency

Location:
crates/onto-core/src/quotient.rs:736-752

Bug:
ev.quote.contains(&pre) || ev.quote.contains(&post) performs a raw substring search without token boundaries.

Counterexample:
Statement with st.qualifiers["currency"] = "USD", quote "Ordered 5 widgets at USD 500" (or "Shipped 5 batches costing 25 USD"), and count measurement m = { raw: "5", unit: "1", metric: "widgets" }. pre = "USD 5" matches inside "USD 500" (and post = "5 USD" matches inside "25 USD"), silently rewriting m's effective unit from "1" to "USD" ($5 instead of 5 widgets).

Minimal fix:
Require token boundaries on both ends of pre and post (reuse contains_bounded_literal or verify neither preceding nor following char is ASCII alphanumeric / . / , followed by a digit).

6. BLOCKER — Basis healing overwrites explicit unprinted m.basis (e.g. "forecast", "pro forma") with document header doc_basis -> false-positive Cost-0 conflicts (+ whole-document bleed)

Location:
crates/onto-core/src/quotient.rs:773-870, 1242-1261

Bug:

Line 810 (if (basis.is_none() || !basis_ok) && has_header_or_q_basis) fires whenever an explicit m.basis is not verbatim printed (!basis_ok), replacing m.basis in healed_basis (and at line 1242) with doc_basis (e.g., "actual" or "gaap").

In the same block, when m.basis.is_none() && per.is_none(), line 773 initializes basis_ok = true (None.is_none_or(...) == true), skipping line 777's local header/context walk so Step 1 checks Q|basis only against ev.quote.

Step 3 (lines 845-865) scans the entire document body (std::iter::once(body.as_str())), directly violating line 812's (never whole-document bleed) invariant.

Counterexamples:

Document src1 has header Monthly Pack | Basis: Actual (doc_basis["src1"] = "actual"), line 20 "Actual revenue: 100 USD." (m1.basis = Some("actual")), line 21 "Fcst revenue: 120 USD." (m2.basis = Some("forecast")). Because "forecast" is abbreviated "Fcst", basis_ok = false, so line 810 overwrites m2's basis with "actual" and sets basis_ok = true. m1 (100 USD) and m2 (120 USD) collide in the same "actual" slot ->
false-positive Cost-0 hard conflict
on a clean document.

Document with no Basis: header, page 1 GAAP revenue 100 USD (m.basis = None, erroneous Q|basis = "Non-GAAP"), page 10 footnote "We do not report Non-GAAP metrics": Step 3 matches "Non-GAAP" on page 10 and stamps "non-gaap" (as printed) onto page 1's GAAP figure.

Minimal fix:

Gate line 810 on (basis.is_none() || basis_is_range_clause) && has_header_or_q_basis (never overwrite an explicit non-range m.basis).

Trigger line 777's local context/header passage walk also when basis.is_none() && st.qualifiers.contains_key("basis").

Delete Step 3 (lines 845-865) whole-document bleed.

7. BLOCKER — parse_statement_bound & Compiler::statement_bounds: polarity inversions, H2 ungrounded st.text, dropped bounds, and truncated scales/rates

Location:
crates/onto-core/src/program.rs:1366-1484, 1686-1795

Bugs & Counterexamples:

Negated "below" flips polarity:
st.text = "Acme Corp payload mass must not fall below 801 t.", actual = 900 t (compliant). before = "acme corp payload mass must not fall" does not end with "not" or '!', so mark = "below" returns Some((Comparison::Lt, "801", "t")) (mass < 801 t) ->
false-positive Cost-0 violation
on 900 t, while silently passing a real breach 500 t.

Global breach_trigger flips positive covenants:
st.text = "Acme Corp payload mass must be >= 801 t; failure constitutes an event of default.", actual = 900 t (compliant). low.contains("event of default") sets breach_trigger = true, inverting >= to Comparison::Lt (mass < 801 t) ->
false-positive Cost-0 violation
.

Non-default triggers become hard constraints:
st.text = "If Acme Corp cash falls below 100 USD, dividends are suspended.", actual = 500 USD (healthy). breach_trigger = false, mark = "falls below" emits Cost-0 hard rule cash < 100 USD ->
false-positive Cost-0 violation
.

H2 violation (ungrounded st.text):
Line 1717 parses LLM-authored st.text without ever verifying the bound, number, unit, or absence of waivers in st.evidence (e.quote). Quote "Acme Corp mass is monitored quarterly (waived for Q1)" with hallucinated st.text = "Acme Corp mass >= 801 t" synthesizes a Cost-0 hard rule.

Early break drops second bound; 2-token scan drops scales/denominators:

"Acme Corp mass must be >= 500 t and <= 800 t" hits if found.is_some() { break; } (line 1478) after >= and ignores <= (likewise "default if >= 800 t or <= 200 t").

"Acme Corp cash must be >= 50 USD million" or "Acme Corp emissions must be <= 50 t per year" reads only ("50", "USD") / ("50", "t"), producing a

```
  106×106×
```

wrong bound (>= 50 USD) or applying a rate bound to a mass slot (<= 50 t).

Minimal fix:

Parse bounds strictly from verbatim supporting e.quote passages (not ungrounded st.text), checking waivers across both e.quote and st.text.

Add explicit negated-minimum phrases ("must not fall below", "shall not fall below", "must not drop below", "never falls below" -> Ge), reject any match preceded in its clause by negation words (not, never, cannot, no) unless matched by an explicit negated phrase, restrict breach_trigger inversion strictly to immediate trigger syntax (default/breach if <clause>), and refuse bare conditional "if ... below / falls below" without a breach/default trigger.

Remove if found.is_some() { break; } (deduplicating overlapping spans such as falls below/below by match end offset) so multi-bound statements return None.

Inspect parts.next() after raw_unit: reject if followed by a magnitude word (thousand, million, billion, trillion, k, m, bn) or rate connector (per, /).

8. BLOCKER — verbatim_currency_rate uses inactive statements, trusts ungrounded st.text / non-adjacent .contains(), and hallucinates FX rates from years, table numbers, and zeros

Location:
crates/onto-core/src/transport.rs:241-313

Bugs & Counterexamples:

Missing inactive check (line 241):
for st in s.statements.values() never checks crate::state::inactive(s, &st.id). If st1 ("1.10 USD/EUR") was superseded by st2 ("1.12 USD/EUR"), verbatim_currency_rate sees both and aborts with Err(Stop::Ambiguous) (or applies a retracted rate if there is no replacement).

Years / table numbers / zeros parsed as FX rates (lines 260-303):

Supporting quote "In 2024 EUR/USD fluctuated widely." (or "See Table 2 EUR/USD summary"): tokens.windows(2) yields ("2024", "EUR/USD"), passing all checks and returning Rate = 1/2024 USD/EUR -> converts 100 EUR to $0.049 USD ->
false-positive Cost-0 balance contradiction
on a clean vault.

Supporting quote "0 EUR/USD exposure": fine_raw = [-0.5, 0.5] straddles zero, so directed(fine_raw, true)? (line 299) immediately returns Err(Stop::DivisionByZero) and aborts the entire search even if another statement holds a valid rate (while "0 USD/EUR exposure" returns Rate = [-0.5, 0.5]).

H2 violation + non-adjacent .contains() (lines 255-289):
st.text is both scanned and accepted in verbatim, trusting ungrounded LLM text. Even on quotes, e.quote = "Q1 EUR/USD hedging reviewed; fee was 105 USD" with qualifier "rate 1 EUR/USD" passes q.contains("1") && q.to_ascii_uppercase().contains("EUR/USD") ("1" inside "Q1", "EUR/USD" elsewhere) to fabricate rate 1 EUR/USD.

Minimal fix:

Skip statements where crate::state::inactive(s, &st.id).

Scan
only
supporting e.quote passages (not st.text or qualifiers), verify token-bounded adjacency of num_tok and unit_tok, require explicit rate evidence (e.g., decimal literal or preceding @/=/at/rate cue; reject bare 4-digit years 1900..=2100), and skip non-positive intervals (if fine_raw.lo.n <= 0 || coarse_raw.lo.n <= 0 { continue; }) instead of propagating DivisionByZero out of the loop.

9. BLOCKER — ledger.rs: net_of silently drops unindexed deductions (and can invert positive legs), and strip_consolidated / cited_consolidated merges incompatible bases

Location:
crates/onto-core/src/ledger.rs:643-651, 707-725, 791-806, 900-910

Bugs & Counterexamples:

net_of drops unindexed deductions / inverts positive legs (lines 707-725):

Total revenue 800 USD with n.m().net_of = ["CN-01 and withholding tax"], list.expected = {"inv-01", "inv-02", "cn-01"}, INV-01 = 600, INV-02 = 400, CN-01 = 100, unextracted withholding tax 100 (600 + 400 - 100 - 100 = 800, clean vault). identifiers("CN-01 and withholding tax") returns {"cn-01"}

```
  ⊆⊆
```

list.expected, silently discarding "and withholding tax" and asserting Total = 600 + 400 - 100 = 900 != 800 ->
false-positive Cost-0 contradiction
.

Likewise net_of = ["returns on INV-01"] returns {"inv-01"}

```
  ⊆⊆
```

list.expected, inserting "inv-01" into list.minus and
negating
positive leg INV-01.

strip_consolidated fires without "consolidated" and matches incompatible basis tails (lines 643-651, 791-806, 900-910):

k.period = "2024", k.basis = "ifrs 2024" (no "consolidated"), cited leg src.basis = "ifrs pro forma" (or "ifrs 2023" / "ifrs adjusted"). strip_consolidated("ifrs 2024", "2024") returns "ifrs" != k.basis; src.basis.strip_prefix("ifrs") is Some(" pro forma") (starts with ' '), facet::reality matches ("" == "") -> cited_consolidated = true, summing an "ifrs pro forma" leg into an "ifrs 2024" total. The same occurs for k.basis = "gaap consolidated" vs src.basis = "gaap pro forma" / "gaap adjusted".

Minimal fix:

Accept a net_of item only if stripping its matched record ID token(s) leaves no conjunctions/prepositions (and, plus, on, from, for, of, see) or unrecognized content words (allowing at most optional known record-label prefixes like credit, note, voucher, ticket, memo).

Return Option<String> from strip_consolidated, yielding Some(...)
only
when k.basis.split_whitespace().any(|w| w == "consolidated"); in cited_consolidated and line 906, match src.basis == k_core_basis (or an explicit standalone/entity-scope suffix), not an unrestricted strip_prefix(k_core_basis) tail.

MAJOR Findings

10. MAJOR — clean_limits misses violated constraints sharing dependencies in the same connected component

Location:
crates/onto-core/src/program.rs:928-935

Bug:
touches = cone.contains(&oa) || cone.contains(&ob) only tests whether the top-level endpoints (oa, ob) of other lie in cone(c), ignoring any violated constraint whose derived endpoint depends on a variable in cone(c) (as well as multi-hop couplings in the same connected component).

Counterexample:
Leaf x = 100, leaf z = 50, derived sum_xz = x + z (150), observed total = 200, violated balance law other = Rule::Equals(sum_xz, total) (holds == Some(false)), inequality c = Rule::AtMost(x, limit_120) (holds == Some(true)). cone(c) = {x, limit_120} contains neither sum_xz nor total, so touches == false, emitting a tipping point on x (crosses at 120, delta +20) even though x participates directly in a hard contradiction.

Minimal fix:
Compute the undirected connected component of c by closing comp over exec.base_constraints (whenever Self::dependencies(d, &prog.guard_values, [oa, ob]) intersects comp, union it into comp), then reject c if any variable in comp is in base.stops or conflict_vars, or any constraint intersecting comp has holds != Some(true).

11. MAJOR — reported_levels() collapses inverted verbatim rate Op::Parameter to the arithmetic midpoint of the reciprocal interval, breaking exact closure

Location:
crates/onto-core/src/program.rs:1007-1018, 1935-1944

Bug:
For a verbatim currency rate with rate.measurement.is_none() and rate.inverse == true, balance_law stores the already inverted interval rate.fine in Op::Parameter(rate.fine) and multiplies via Op::Product(v, rv). reported_levels() then collapses Op::Parameter to rate.fine.mid(), which is the arithmetic mean of

```
  [1/u,1/l][1/u,1/l]
```

rather than

```
  1/mid([l,u])1/mid([l,u])
```

.

Counterexample:
Clean rollup Leg = 112 EUR, verbatim rate 1.12 EUR/USD (inverse = true), Total = 100 USD. fine_raw = [1.115, 1.125] = [223/200, 9/8], rate.fine = [8/9, 200/223], rate.fine.mid() = 1792/2007 != 25/28 = 1/1.12. Under reported_levels(), Leg * rv = 112 * 1792/2007 = 200704/2007 = 100 + 4/2007 != 100, so Rule::Equals evaluates to Some(false) and suppresses reported_scenario tipping points on an exactly closing vault.

Minimal fix:
Store the un-inverted raw_fine: BoxQ on Rate and emit Op::Parameter(rate.raw_fine) with Op::Quotient(v, rv) when rate.inverse is true (mirroring the rate.measurement.is_some() branch), so reported_levels() collapses rv to exact 1.12 and 112 / 1.12 == 100 closes with zero residual.

12. MAJOR — canonical_number_tokens drops minus signs before currency symbols (-$345 -> "345") and strips non-thousands commas ("7,80" -> "780")

Location:
crates/onto-core/src/vantage.rs:200-268

Bugs & Counterexamples:

raw = "-$345", draft "Net income was $345.": at i = 0 ('-'), bytes[1] = b'$' is not a digit so '-' is skipped; at i = 2 ('3'), '$' is not in glued_before, so canonical_number_tokens("-$345") returns {"345"} (violating covers_raw's stated invariant keeping -345 distinct from 345) and falsely marks the sign-inverted draft figure as covered.

s = "7,80%" (European decimal comma) or "10,20": core.replace(',', "") strips all commas without verifying 3-digit thousands grouping (contradicting the line 241 comment), turning "7,80" into "780".

Minimal fix:
Handle an optional currency prefix ($, €, £, ¥) between a leading sign (-/−/+) and the first digit (or include currency symbols preceded by a sign in sign capture), and require commas in core to appear only in the integer part with valid thousands grouping (int_p.split(',').enumerate().all(|(idx, g)| if idx == 0 { (1..=3).contains(&g.len()) } else { g.len() == 3 })).

MINOR Finding

13. MINOR — Dimensionless unit "1" rendered verbatim as " 1" in tipping-point lines

Location:
crates/onto-core/src/vantage.rs:2240-2254

Bug & Counterexample:
For a dimensionless cost-0 leaf (l.unit == "1"), unit.is_empty() is false, so unit_suffix becomes " 1", rendering "Tipping point — leverage ratio crosses constraint at 3.5 1 (delta 0.5 1) [s1].".

Minimal fix:
Change if unit.is_empty() to if unit.is_empty() || unit == "1".

Sound Modules / Subcomponents

crates/onto-core/src/extract.rs:
Sound.
Two-token <amount> <ISO>

```
  ↔↔
```

<ISO> <amount> currency reordering replaces raw_lit with the exact token-bounded verbatim substring found in e.quote, preserving H2 with no panic or hallucination path.

crates/onto-core/src/balance.rs:
Sound
in isolation (RollupLeg plumbing and optional rate measurement propagation are consistent; the inverted-rate midpoint issue is in program.rs + transport.rs).

crates/onto-core/src/state.rs (temporal_kind, check_temporal_query):
Sound
(strictly separates StockPoint vs FlowInterval and refuses sub-interval/interior-point slicing and inverted dates; only State::at has Blocker #4).

crates/onto-core/src/kernel/evalue_align.rs:
Sound
(re-export only).