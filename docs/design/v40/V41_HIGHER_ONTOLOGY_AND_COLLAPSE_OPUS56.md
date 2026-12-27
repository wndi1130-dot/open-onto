# Collapse scenarios and higher-vantage structure for `open-onto` v4.1 / v5.0

Author: Opus 5.6, independent theory pass. Date: 2026-12-27. Read-only on repository working tree.

## 0. Verdict

**The gap.** v4.0 can prove that a set of statements cannot all be true. It has no object for *a coherent way the evidence could be true*. A reader receives a list of contradictions and has to work out alone what each one implies, whether the decision depends on it, and what to check next. The missing vantage point is that object, not a larger upper ontology.

**What to build.** Three things, in this order:

1. **Repairs R1–R4.** Four places in the current working tree where more evidence makes the engine weaker. They come before any new idea (section 2).
2. **`worlds`.** For each verified conflict, list the minimal repairs, drop those that are impossible, and group the rest by the decision they imply. Then name the one reading whose check would settle the decision (section 5.1).
3. **`gates` and `vantage`.** Gates put conditions, exceptions and scope in front of the reader, where numbers cannot offset them. `vantage` is a single page that shows worlds, gates and a list of what was not checked (sections 5.2 and 5.3).

**What to reject.** BFO/DOLCE as a schema, category-theory code, a Dung solver, free-energy machinery, and an automatic "who gains?" atlas. Each contributes one usable lesson and no module (section 4).

**The most important number.** A law with *k* legs fires only if all *k* legs survive extraction. At the reported out-of-sample survival of 37.96%, a four-leg bridge survives about 0.3796⁴ ≈ 2.1% of the time if losses are independent `[C]`. Even v4.0's 45% target for `cust1` gives about 4.1%. A 50% chance on a four-leg law needs about 84% survival per leg. Real losses are clustered, so these are not predictions. They do show why higher structure cannot replace extraction coverage.

### Evidence marks

| Mark | Meaning |
|---|---|
| `[V]` | Read in the source or docs during this task |
| `[R]` | Number taken from a repository report; not re-measured |
| `[C]` | Arithmetic done here |
| `[?]` | Inference, estimate or design judgement |

**Not run:** `cargo test`, `conserve` replays, twins, timing. I had no shell. Every code finding comes from reading, so each repair starts with a failing test that could prove me wrong. All Rust here is an uncompiled sketch. I saw no v4.0 benchmark results; `V4-G1..G8` are targets in the spec.

---

## 1. The six required collapse scenarios

"Telemetry" always means a deterministic count with zero LLM calls. Section 5.3 collects the counters.

### S1. Quantitative tunnel vision

**Mechanism.** Every strong path in v4.0 consumes numbers: balance laws, gauge cycles, table identities, live flips, and Account 0. Account 0 states its own limit: "The census sees numbers with a unit. Bare counts and years are outside it." `[V]` Conditions do exist in the model. `HyperLink` has `AllOf`, `Condition`, `Inhibitor` and a `RegimeGuard`, and the extractor parses `H|…|if …|unless …`. But `pack.rs` and `frontier.rs` never read them; their main consumer is a ranking weight of 0.85 in `hyper.rs:124-128` `[V]`. A veto has become a weight.

That is the Goodhart route. The system measures what it can balance, the packet shows what was measured, and the reader takes a balanced packet for a complete one.

**Example (engineering and law).** A plant acquisition has a clean cash bridge, matching capacity figures and a consistent debt ratio. One sentence in an annex reads: "The operating permit is not transferable without the regulator's prior consent." No number, no unit, no signal. v4.0 reports balanced accounts. The deal is void without the consent.

**Telemetry.** Count sentences covered by no evidence span, and conditions nobody has addressed.

```rust
/// Account 0b. Needs no word list: a sentence is covered or it is not.
pub struct SentenceCensus { pub total: usize, pub covered: usize, pub uncovered: Vec<Span> }

pub fn sentence_census(sentences: &[Span], evidence: &[Span]) -> SentenceCensus {
    let hit = |s: &Span| evidence.iter().any(|e| e.start < s.end && s.start < e.end);
    let (yes, no): (Vec<_>, Vec<_>) = sentences.iter().cloned().partition(|s| hit(s));
    SentenceCensus { total: sentences.len(), covered: yes.len(), uncovered: no }
}
```

Early warning: uncovered share rises while numeric coverage improves. That is the signature of optimising the measured part.

**Immunization.**
- A gate is a separate type from a finding and is never summed, averaged or ranked against numbers.
- An unaddressed condition prints as `OPEN`, with both the condition's quote and the search result ("no other statement in this vault mentions it").
- The page always prints the uncovered-sentence count as `NOT CHECKED`.

### S2. Regime shift

**Mechanism.** Three separate holes:

1. **Identity transfer hides a second assumption.** `balance.rs:766-769` clears the period before matching a table identity to another document. The premise text at `:848-851` names only the document. The repository's own test carries a 2025 identity into a 2026 document at cost 1 (`v40_conservation.rs:1634-1670`) `[V]`. Two things were assumed and one was named.
2. **A law has no expiry.** `PrintedLaw` (`model.rs:1016`) holds a statement, kind, result and operands, with no period or regime `[V]`.
3. **The law is never a suspect.** In `solve`, the rows of an unowned law join the group of its *result statement* (`balance.rs:890-896`) `[V]`. A failure can therefore read "one of these quotes is wrong", but never "the relation stopped holding".

The third hole matters most. In a regime change every reading is correct and the relation is what broke. The present vocabulary cannot say so.

**Example (finance).** From 2021 to 2024, segment A + segment B = total. In 2025 the company starts reporting intersegment eliminations on a separate line. The engine reports a contradiction in 2025. The numbers are fine; the reporting structure changed.

**Example (biology).** A dose–response relation fitted below receptor saturation is applied above it.

**Telemetry.** Consider one identity checked across ordered periods: *k* passes, then *m* failures. If the order were exchangeable, that exact arrangement has probability 1/C(k+m, m).

```rust
/// Some((k, 1/p)) when all passes precede all failures and both runs have length >= 2.
pub fn regime_break(held: &[bool]) -> Option<(usize, u64)> {
    let k = held.iter().take_while(|h| **h).count();
    let m = held.len() - k;
    if k < 2 || m < 2 || held[k..].iter().any(|h| *h) { return None; }
    // Exact at every step: the running product is a binomial coefficient.
    (1..=m as u64)
        .try_fold(1u64, |c, i| c.checked_mul(k as u64 + i).map(|x| x / i))
        .map(|c| (k, c))
}
```

Four passes then three failures gives 1/35 ≈ 0.029 one-sided and 2/35 ≈ 0.057 two-sided `[C]`. This must be corrected for the number of identities scanned. A single failure after *k* passes gives only 1/(k+1), so one bad year never proves a break.

**Immunization.** Give each law a passport: where it was witnessed (document, period, regime) and where it is applied. Each mismatch is a named, separately priced assumption. Make the law its own group in the proof, so that "the relation does not hold here" becomes a legal repair.

This borrows one idea from work on invariance and transportability: a relation found in one setting needs a stated licence before use in another (Peters, Bühlmann & Meinshausen 2016; Bareinboim & Pearl 2016). It does not make our identities causal.

### S3. Coordinated source poisoning

**Mechanism.** v4.0 does not vote, which is right. The attack goes through attention instead:

- **Flooding.** For buckets of up to 24 statements, `horizon.rs:789-819` emits every disjoint pair. `pack.rs` then makes each pair a separate mandatory Tension. So *n* copies against *m* originals yields *n·m* items: 5 for five press releases against one filing, and up to 12 × 12 = 144 `[V]` `[C]`.
- **Ranking.** `compile_bundles` ranks by coverage per token, so short repeated quotes beat a long, careful filing.
- **Unused signal.** `cross_cluster` is computed, but `pack` does not use it `[V]`.
- **Weak origin detection.** `causal.rs:9-66` merges sources by web host, URI, hash or an explicit link. Reworded copies on different hosts count as independent. `Statement.speaker` is ignored for this purpose, although five notes quoting one company carry the same speaker `[V]`.

Readers are vulnerable to exactly this. In "Whose Facts Win?" (arXiv 2601.03746), repeating a claim from less credible sources could reverse a model's source preference. The current abstract reports a fix that reduces repetition bias by up to 79.2%; an earlier version I read reported a different figure, so treat the size as unsettled. Dong, Berti-Equille & Srivastava (2009) treat source dependence as a first-class problem in data fusion.

**Example (geopolitics).** One ministry briefing says 1,240 vehicles crossed. Five outlets repeat it in new words. One satellite-derived report says 310. The packet shows five Tensions, and 1,240 appears five times.

**Scope-shifting prose.** The attacker leaves the number alone and moves its scope: "Revenue reached 410m, *including the business held for sale*." The number is verbatim and the period is right, so token and header gates pass. Unless the qualifier is extracted, 410m enters the slot for continuing revenue. The remedy is not a cleverer number gate. When a number is admitted, the residual words of its clause that no field captured should be shown with it.

**Telemetry.**

```rust
pub struct SlotPressure {
    pub readings: usize,
    pub distinct_values: usize,
    pub origin_roots: usize,   // after the merge rules below
    pub tension_items: usize,
}
impl SlotPressure {
    /// 1 is healthy. 5 means five copies are buying five mandatory items.
    pub fn flood(&self) -> usize {
        self.tension_items / self.distinct_values.saturating_sub(1).max(1)
    }
}
```

Early warning: `readings` far above `origin_roots`, or `flood > 1`.

**Immunization.**
- **One Tension per slot**, with sides grouped by distinct value and then by origin root. Copies add a source label, not an item.
- **Origin roots** merge when any of these hold: existing cluster; same speaker and same value; high word-shingle containment of the clause around the number (Broder 1997).
- **Merging may only lower a claim of independence.** It never picks a winner and never hides a value.

**Limit.** "Byzantine fault tolerance" is only an analogy here. Those guarantees need an assumed bound on faulty, distinguishable participants. A text vault has neither. Colluders with separately written text, separate hosts and separate speakers cannot be detected from the vault alone.

### S4. Extraction ceiling

**Mechanism.** The ledger holds only what an extractor wrote as a typed record. Reported record: Account 0 pre-ledger loss of 35.1% (842/2,399) and 36.3% (490/1,351), pooled out-of-sample survival of 37.96%, and 0/12 deterministic out-of-sample catches `[R]`. Because laws need all their legs, loss compounds:

| Per-leg survival | 4-leg law | 6-leg law |
|---:|---:|---:|
| 20.68% (`cust1`) | 0.18% | 0.008% |
| 37.96% (pooled) | 2.1% | 0.30% |
| 45% (v4.0 target for `cust1`) | 4.1% | 0.83% |
| 90% | 65.6% | 53.1% |

All values `[C]`, assuming independent losses.

Four content types fall below the ceiling:

- **Negative assertions.** `Statement` has no polarity field `[V]`. "We have *not* received approval" is stored as text that mentions approval.
- **Non-disclosure.** A metric reported for eight quarters and then dropped creates no record at all.
- **Tables written as prose.** "The three plants made 40, 35 and 25 respectively" needs alignment across a list.
- **Multi-hop reference.** "The Borrower" in document 212 is defined in document 3.

**Example (biology).** Seven cohort reports list hepatic adverse events. The eighth omits the row. The omission is the finding.

**Telemetry.** The dropped-series check is deterministic.

```rust
/// Present in at least `min_run` consecutive earlier documents of one speaker, absent now.
/// `literal_absent` re-reads the raw text, so an extraction miss is not called silence.
pub fn stopped_reporting(present: &[bool], literal_absent: bool, min_run: usize) -> bool {
    match present.split_last() {
        Some((last, earlier)) => {
            !*last
                && literal_absent
                && earlier.len() >= min_run
                && earlier.iter().rev().take(min_run).all(|p| *p)
        }
        None => false,
    }
}
```

Also count, per law, how many instances have exactly one missing leg. A mass of laws at *k*−1 legs means extraction is the binding constraint, not reasoning.

**Immunization.**
- **Law-directed re-reading.** A law with one missing leg already names what is missing. Search the raw text for that label and period and return the passage. This spends effort where one recovered fact completes a proof.
- **Abstain on negation.** If the span near a claim holds a negator that the typed record does not carry, show the quote with the claim. The negator list belongs in lens data, not in Rust.
- **Keep the raw path open.** The reader must always be able to go from a record to its passage, and to passages with no record.

### S5. Ontology ossification

**Mechanism.** A slot holds one value for one entity, metric and period. Some content is not of that shape:

| Content | What the static slot loses |
|---|---|
| Distribution | Shape and tails; "mean 12 days" hides a second mode at 60 |
| Feedback | A loop has no single cause slot |
| Game | A payoff depends on the other party's move |
| Counterfactual | "Would have been 80 without the outage" is not an observation of 80 |
| Changing identity | After a merger or split, the entity key itself is contested |

Extending the schema for each case is the ossification. Every new slot type adds extraction burden and lowers per-leg survival, which feeds S4.

**Example (strategy).** Firm A will build if B does not; B will build if A does not. Stored as two forecasts, they look like independent plans. The structure is a coordination game with two outcomes, and averaging them describes neither.

**Telemetry.** Watch for the schema being bent to fit: the share of records using a fallback kind or `unknown`, the number of distinct metrics seen exactly once, and the number of slots whose readings differ in modality (asserted against counterfactual or forecast). Rising singleton metrics mean the vocabulary is fragmenting.

**Immunization.** Keep the ledger small and exact. Put richer structure in *read-time views* that can be thrown away: a world, a gate, a series. The vault stays fixed while views change. Do not add slot types for games or distributions in v4.1. Display the conditional statements side by side and let the reader model the game.

### S6. Over-scaffolding

**Mechanism.** Adding structure to a reader's context costs attention and changes the task from judging to complying. FinBalance (arXiv 2606.15949) shows both sides. In its ablation, two-pass ledger feedback raised exact balance-sheet accuracy by 35.8 points and cut inconsistency-code detection by 21.7 points [−40.0, −5.3]. Its abstract states the same trade-off. Locally, the v3.0 arm trailed plain reading by 29.2 points, although truncation confounds that result `[R]`.

The likely route `[?]`: a checker that reports only balance failures teaches the reader to make the balance pass. The quickest way is to smooth over the inconsistency the task asked about.

**Example (finance).** The draft says "the subsidiary's note does not agree with the group figure". Feedback says "the balance fails by 12". The revision adjusts a line, the balance passes, and the sentence about the disagreement disappears.

**Telemetry.** Measure the damage directly by comparing numbers in the draft with numbers in the revision.

```rust
/// Draft numbers no bundle contested, yet missing after revision. Target: 0.
pub fn collateral_edits(
    draft: &BTreeSet<String>, revised: &BTreeSet<String>, contested: &BTreeSet<String>,
) -> usize {
    draft.iter().filter(|n| !contested.contains(*n) && !revised.contains(*n)).count()
}
```

Also track overlay tokens divided by evidence tokens.

**Immunization.**
- **Patch, do not rewrite.** Only sentences touching a contested value may change. Code restores the rest byte for byte.
- **Protect the finding.** A sentence stating a disagreement can be removed only if a world explains it.
- **Stay silent when nothing is new.** This is already F17 and should also govern `vantage`.
- **One local question at a time for small models.** Do not hand them the whole page.

---

## 2. Collapses found in the current code

These were not in the brief. I consider the first three more urgent than anything in Part 3, because in each one *better evidence produces a worse result*.

### C7. Corroboration switches laws off

**Mechanism.** `balance.rs:117` reads `let [r] = readings.as_slice() else { continue; };`. A slot enters the balance frame only if it has exactly one reading `[V]`. A second document confirming the number, or a second extraction lineage reading the same document, gives two readings, and the slot leaves every sum, bridge, table and flip check. The comment above it shows that caution about ambiguous keys was intended. Agreement between readings is a different case.

**Example.** The repository's Boreal fixture: 240 + 95 − 40 = 295 ≠ 345 MWh. Read once, it is a proven finding. Read by two models that agree completely, by my reading it disappears.

**Telemetry.** `slots_lost_to_agreement`: slots with at least two readings whose intervals all intersect. Any nonzero value is lost proof power.

**Repair R1.** If readings intersect, use one node whose bounds are the intersection and keep all statements as witnesses. If they do not, split into one suspect per distinct value.

**First test.** Read Boreal twice through two lineages and require the same finding. If it passes on today's code, C7 is wrong and should be struck.

### C8. Wide sums cannot be certified

**Mechanism.** `certify.rs:12` sets `MAX_QUOTES = 5`. Both `verify_iis` and `minimize_iis` reject more than five groups, and `run` then only increments `unknown` `[V]`. A violated total with five parts, each in its own document, has six groups. That is the shape of multi-document aggregation, the `V4-G6` task class. Printed products have the same cap (`balance.rs:1079`).

**Telemetry.** Split `unknown` into `unknown_width`, `unknown_overflow` and `unknown_other`.

**Repair R2.** Use 5 as a *display* limit, not a proof limit. The irreducibility check already runs one feasibility test per group. Allow up to 32 groups when a single law is the witness, then render the total, the sum, the gap and the largest few legs, plus "and *n* more".

### C9. Tension flooding

This is the attack surface in S3, and it also happens without an attacker: two lineages reading two honest documents already give up to four pairs. **Repair R3:** one Tension per slot, sides grouped by value and origin root.

### C10. One contradiction, one story

**Mechanism.** `certify` returns one irreducible conflict per solve. The gauge returns edge-disjoint cycles. Nothing lists the alternatives `[V]`. A reader shown one conflict tends to accept the first explanation that removes it `[?]`.

**Repair.** This is what `worlds` is for. **Repair R4**, the two-part assumption price from S2, belongs with it.

### C11. Shared blind spots and self-grading

**Mechanism.** Two related forms of false comfort:

- **Correlated extractors.** Two language models reading the same awkward sentence can make the same mistake. Agreement between lineages is evidence about reading, not about the world, and it is not independent even as evidence about reading.
- **Saturated or tiny tests.** In v3.1 every arm scored 48/48, so the benchmark could not separate them `[R]`. Zero failures also proves little: with 95% confidence, 0/25 allows a true rate up to 11.3%, 0/48 up to 6.1%, and 0/148 up to 2.0% `[C]`. A claim of ≤1% needs 299 clean trials.

**Telemetry.** Print the upper bound beside every zero-event gate. Report the share of a benchmark where all arms agree.

```rust
/// One-sided 95% upper bound after n clean trials.
pub fn zero_event_upper(n: u32) -> f64 { 1.0 - 0.05_f64.powf(1.0 / f64::from(n.max(1))) }
```

**Immunization.** Plant errors both extractors are known to make. Score only on tasks where the baseline sits between 30% and 70%, as `V4-G6` already requires.

### Collapse interactions

The scenarios reinforce each other:

- C7 × S3: copying a true number *disables* the laws that would test it. An attacker can switch off a proof by repeating the victim's own figure.
- S4 × S5: more slot types mean lower survival per leg, and so fewer laws.
- S1 × S6: a page full of balanced numbers looks complete, so the reader stops looking for the veto.
- S2 × C10: with one story available, a regime change is reported as somebody's error.

---

## 3. What "higher" should mean

Three definitions of "a higher view" are available, and only the third survives.

1. **More general categories.** Everything is an endurant or a perdurant. General, but it never changes a decision.
2. **A shorter summary.** Useful, but a summary can hide the one conflict that matters.
3. **A quotient that preserves the decision.** Two situations count as the same when they lead to the same decision. All other detail may be dropped, and the drop can be tested.

The third has solid roots. Abstract interpretation (Cousot & Cousot 1977) requires a coarse description to be a sound approximation of the fine one. Causal abstraction (Beckers & Halpern 2019) asks whether a high-level model agrees with the low-level one under the interventions that matter. For us the test is concrete: **the answer read from the page must equal the answer computed from the ledger.** If zooming out changes the answer, the zoom is broken.

This gives the scale ladder:

| Scale | Object | Exists in v4.0? | May discard |
|---|---|---|---|
| 0 | Quote, number, exact interval | Yes | Nothing |
| 1 | Law and its proof | Yes | Wording of quotes |
| 2 | Competing worlds | **No** | Which proof found the conflict |
| 3 | Decision classes, open gates, next check | **No** | Differences between worlds with the same decision |

"Renormalization" is a metaphor here. There is no flow and no fixed point, so the word should stay out of the product.

---

## 4. Survey of higher-vantage formalisms

Each entry answers the brief's question: what does it see that flat knowledge graphs, Object–Link–Action ontologies and v4.0 cannot?

### 4.0 Summary

| Formalism | What it sees from above | Take | Leave |
|---|---|---|---|
| Upper ontologies | Role ≠ bearer; a relation needs a grounding event | Two checks | The taxonomy |
| Applied category theory | Which schema changes lose information | Loss accounting | All code and vocabulary |
| Multi-scale abstraction | When a coarse answer is legitimate | The decision-preserving test | "Renormalization" |
| **Repairs and consistent answers** | What is true in *every* way of fixing the data | **The core of `worlds`** | General-purpose solvers |
| Argumentation | Which positions defend themselves | Nothing beyond repairs for now | Solver |
| Belief revision (AGM) | What a rational retraction must respect | Minimal change | Full postulates |
| Ambiguity sets | Decisions without invented probabilities | Worst-case rule | Expected utility |
| Value of information | Which question is worth asking | "Does it change the decision?" | Dollar values |
| Active inference | Curiosity and goals in one objective | Nothing extra | All of it |
| Disclosure and signalling games | Silence can be informative | `stopped_reporting` | Motive inference |
| Provenance semirings | Joint use ≠ alternative use of evidence | Copies must not add | The algebra engine |

### 4.1 Upper ontologies (BFO, DOLCE, UFO, GFO)

**What they see.** Three distinctions a flat graph loses:

- **Role against rigid type.** "Supplier" is a role a company plays in a contract. The company survives when the contract ends; the supplier role does not. Treating roles as types produces wrong merges and stale facts.
- **Relator, or truthmaker (UFO).** "A supplies B" is true *because of* a contract. Ask for the contract and you learn the start date, end date and exceptions.
- **Continuant against occurrent.** A stock exists at a time; a flow unfolds over time. v4.0 already enforces this through stock and flow kinds.

**What is scholasticism for us.** Debates about how to classify a hole, a boundary or a disposition. The 2022 *Applied Ontology* special issue "Foundational Ontologies in Action" put seven systems on common cases. Several mature, incompatible top levels coexisting is reason enough not to hard-wire one.

**Verdict.** Borrow two questions, add no classes. For a relation: *what document or event makes this true, and when does it end?* For a merge: *is the shared name a role?*

### 4.2 Applied category theory

**What it sees.** A schema is itself an object, and a mapping between schemas acts on data in a lawful way. Spivak's functorial data migration (arXiv 1009.1166) gives three operations: Δ re-indexes, and Σ and Π are its left and right adjoints. ACSets (Patterson, Lynch & Fairbanks 2022) make this practical for graphs with attributes. The view reveals exactly where two teams' ontologies overlap and what each one drops.

**A correction to the brief.** Viewing one vault under several ontologies is *not* lossless in general. A round trip returns the original only under special conditions, such as an equivalence of schemas. If ontology B has no field for "basis", migrating to B and back cannot restore it. What is lossless is much simpler: **keep the vault unchanged and compute each ontology as a view.** `open-onto` already does this.

**Pullbacks and pushouts.** A pullback finds pairs that agree on a shared key; in a database it is a join. A pushout glues two structures along a stated overlap. Neither *discovers* a cross-domain isomorphism. Somebody has to supply the overlap, and a wrong overlap glues wrongly with full rigour. The v3.1/v4.0 experience with unlicensed dimensional search (false-discovery rates of 38.3%, 15.0% and 32.4% `[R]`) is the warning against automatic analogy.

**Fibrations, Poly, double categories.** These describe data over varying contexts (Grothendieck), interacting systems with changing interfaces (Niu & Spivak, arXiv 2312.00990), and open systems composed along boundaries (Baez, Courser & Vasilakopoulou, arXiv 2101.09363). I found no failure in the current record that they would fix.

**Verdict.** Zero code. One rule: every view reports the count of facts it could not represent.

### 4.3 Multi-scale abstraction

Covered in section 3. Its real content is the test for a legitimate zoom.

**On the brief's Scale 3, "Who gains if Claim X is believed?"** The question is good and the automated answer is not. Three reasons:

1. The ledger does not contain payoffs. `infer_frame` guesses incentive from English title words such as "press release" (`extract.rs:428-485`) `[V]`.
2. Benefit is not evidence of falsehood. A company gains from its true good news too.
3. An accusation printed by a tool carries weight it has not earned.

What *is* recorded can be shown: who asserts each value, how many separate origins it has, and who stopped reporting it. The game theory is more careful than the slogan. In Milgrom's (1981) disclosure setting, silence is informative when claims are verifiable and disclosure is cheap. In Crawford & Sobel's (1982) cheap-talk setting, diverging interests make messages coarser. So silence means something only if the speaker *had* the information, *could* disclose it cheaply, and *was expected to*. A run of prior disclosures supports all three without guessing at motive.

### 4.4 Repairs, argumentation, belief revision, ambiguity

This family contains the answer.

**Repairs and consistent query answering.** Arenas, Bertossi & Chomicki (1999) study databases that violate their constraints. A *repair* is a consistent version that differs minimally from the original. A *consistent answer* is one that holds in every repair. That is the missing layer:

- v4.0 reports: these four statements conflict.
- A repair view reports: here are the ways it could be resolved, here is what holds in all of them, and here is where they differ.

**The computation is known.** Reiter (1987) showed that minimal diagnoses are the minimal hitting sets of the conflicts. The same duality between minimal conflicts and minimal corrections underlies MARCO (Liffiton et al. 2016). De Kleer's assumption-based truth maintenance (1986) tracks which assumption sets support each conclusion. Rescher & Manor (1970) defined cautious inference as what follows from every maximal consistent subset.

**Half of it is already computed.** An `Iis` in `certify.rs` stores `deletions`: for each conflicting group, a feasible point once that group is dropped `[V]`. For a component with a single conflict, those deletions *are* the list of minimal repairs, already verified. v4.0 computes them to prove irreducibility and then never shows them.

**Dung-style argumentation.** Dung (1995) sees which sets of arguments can defend themselves against attack. For classical-logic argument systems built from a knowledge base, stable extensions often coincide with maximal consistent subsets (Cayrol 1995, as reported in later work by Vesic and by Amgoud). In our setting the attacks come from the same conflicts, so a solver would add notation, not answers. **Reopen this** if the vault begins to hold real rebuttals, such as "source A says source B's method is invalid". That is an undercutting attack, which a symmetric conflict cannot express. Value-based frameworks (Bench-Capon 2003) could then show which conclusions survive every ordering of values.

**AGM belief revision (1985).** It contributes the discipline of minimal change. The full theory selects one revised state, and selecting is what we refuse to do.

**Ambiguity.** Under Knightian uncertainty there is no licensed probability over worlds. Gilboa & Schmeidler (1989) evaluate an act by its worst case over a set of priors. Our equivalent: report whether the decision is the same in every surviving world. Never print "World A: 60%".

"Undominated theories" in the brief's Pareto sense needs agreed criteria. Without them, minimality of the repair is the only order we can defend.

### 4.5 Value of information and active inference

**What it sees.** The next question has a value, and most questions have none. Lindley (1956) measures an experiment by expected information gain. Howard (1966) ties value to economic stakes as well as probability. The difference matters: an observation can teach a lot and change nothing.

**Active inference** joins curiosity and goals in one quantity. Millidge, Tschantz & Buckley (2021) argue that its exploratory term is built in by definition, not derived from the more natural extension of the free energy. For our purpose it reduces to information gain plus preferences, and we have neither likelihoods nor preferences in the ledger.

**Verdict.** Use a rule with no probabilities: *choose the reading for which the worst possible answer leaves the fewest different decisions.* Keep the existing Lindley calculation in `rank_signposts`, which already requires explicit likelihood rows.

---

## 5. Minimal elevation proposal

Everything below is synchronous Rust inside `onto-core`: no new crate, no `unsafe`, no new MCP tool, and no new ledger version.

### 5.1 Primitive 1: `worlds.rs`

**Purpose.** Turn a contradiction into a short list of coherent alternatives, grouped by what they mean for the decision.

**Worked example, using the repository's Boreal fixture.** Reported: opening 240, inflow 95, outflow 40, closing 345 MWh. The bridge gives 295. Suppose a printed contract term requires at least 300 MWh at year end.

| World | What would have to be wrong | Implied value | Contract (≥ 300) |
|---|---|---:|---|
| A | Closing reading | 295 | **Fails** |
| B | Opening reading | 290 | Holds (345) |
| C | Inflow reading | 145 | Holds (345) |
| D | Outflow reading | −10 | *Excluded if outflow cannot be negative* |
| E | The relation is incomplete | a missing +50 leg | Holds (345) |

All values `[C]`. What becomes visible:

- Five explanations, four of them viable, but only **two decisions**.
- The decision depends on one reading. Checking the closing meter settles it. Checking the opening record alone does not: if 240 is confirmed, A, C and E all remain.
- "Outflow is wrong" is impossible under a sign constraint. The contradiction list never says this.
- World E exists only because the law is allowed to be a suspect (S2).

A list of conflicts gives a reader "295 ≠ 345". This table gives them the decision and the next step.

**Algorithm.**

1. Split conflicts into connected components. Components sharing no suspect are never multiplied together, so there is no global 2ⁿ product.
2. Suspects are distinct values per slot, unproven laws and named premises. Copies of one value are one suspect.
3. Collect conflicts: `Iis` groups, gauge cycles and value disagreements.
4. Compute minimal hitting sets, up to the caps.
5. **Verify each candidate with the exact solver:** feasible after removal, and infeasible again when any removed item is put back. If a candidate is still infeasible, add the new conflict and repeat.
6. Drop worlds that break a licensed bound, and say which bound.
7. Evaluate printed thresholds in each world and group by result.

```rust
//! worlds.rs: minimal repairs of one conflict component. Sketch, not compiled.
pub const MAX_SUSPECTS: usize = 24;
pub const MAX_WORLDS: usize = 12;
pub const MAX_CHECKS: usize = 128;

pub enum Suspect {
    Value { slot: String, value: BoxQ, statements: Vec<StatementId> },
    Law { title: String, witnessed: Passport, applied: Passport },
    Premise(String),
}

pub struct World {
    pub removed: u32,                // bit i: suspect i is rejected
    pub implied: Vec<(usize, BoxQ)>, // what the rejected reading would have to be
    pub excluded_by: Option<String>, // e.g. "outflow cannot be negative"
    pub decision: Vec<Sign3>,        // one entry per printed threshold
}

pub struct Worlds {
    pub suspects: Vec<Suspect>,
    pub worlds: Vec<World>,
    pub complete: bool, // false prints "at least n worlds; enumeration stopped"
}

/// Berge-style minimal hitting sets. Returns (sets, complete).
/// Truncation can break minimality, so every result is re-verified by the solver.
fn hitting_sets(conflicts: &[u32], cap: usize) -> (Vec<u32>, bool) {
    let (mut acc, mut complete) = (vec![0u32], true);
    for &c in conflicts {
        let mut next: Vec<u32> = Vec::new();
        for &h in &acc {
            if h & c != 0 {
                next.push(h);
            } else {
                next.extend((0..32).map(|b| 1u32 << b).filter(|b| c & b != 0).map(|b| h | b));
            }
        }
        next.sort_by_key(|h| (h.count_ones(), *h));
        next.dedup();
        let mut minimal: Vec<u32> = Vec::new();
        for h in next {
            if minimal.iter().any(|m| m & h == *m) { continue; }
            if minimal.len() == cap { complete = false; break; }
            minimal.push(h);
        }
        acc = minimal;
    }
    (acc, complete)
}
```

**Choosing the next check.** For each observable reading, and for each outcome some world predicts, count the distinct decisions that remain. Choose the reading with the smallest worst case. If no reading lowers the count, print "no single check settles this". If all worlds agree, print "the decision does not depend on this conflict", which is often the most useful line on the page.

**Copy invariance.** Worlds are built from distinct values, so repeating a value *k* times gives the same worlds. An attacker who varies each copy slightly creates new values. Overlapping rounding intervals and origin roots reduce that, but do not remove it.

**Honest limits.** Worlds exist only relative to the conflicts and laws found. The true explanation may be in none of them, so the page says "at least" whenever a cap was reached. Order is by number of rejected items and then by a stable key, never by likelihood.

### 5.2 Primitive 2: `gates.rs`

**Purpose.** Keep conditions, exceptions and scope from being averaged away.

**Three states only:**

```rust
pub enum Gate {
    /// A source states a condition. Nothing else in the vault mentions it.
    Open { condition: StatementId },
    /// Other statements mention it. Both quotes are shown; the reader judges.
    Addressed { condition: StatementId, by: Vec<StatementId> },
    /// The law or claim is applied outside where it was witnessed.
    OutOfScope { law: String, mismatches: Vec<Mismatch> }, // Document, Period, Regime
}
```

There is deliberately no `Met`. v4.0 has no polarity field, so code cannot tell "consent was granted" from "consent was refused". Printing `Met` would be a lie with a green tick. `Addressed` shows the quotes and stops there.

**Sources of gates:**

- Existing `HyperLink` records with `Condition` or `Inhibitor` members. No new ledger type.
- Law passports, which also repair S2.
- The sentence census, as a count with a link to the passages.

**A dependency to respect.** Gates are only as good as the `H|…|if|unless` lines the extractor writes. Measure that recall before building the display. If fewer than about half of planted conditions reach the ledger, ship only the census and the passports, and hold back the gate cards.

### 5.3 Primitive 3: `vantage`, the one-page view

**Purpose.** The satellite view. It computes nothing new; it arranges worlds, gates and counters with a link down to each quote.

```text
DECISION  Contract floor of 300 MWh at end-2025: depends on one reading.
  If the closing reading (345) is wrong   -> 295, fails           [w:A]
  If opening, inflow or the relation is   -> 345, holds           [w:B,C,E]
  Excluded: outflow wrong (would need -10)                        [w:D]
CHECK NEXT  The closing meter record for 2025-12-31.
WHO SAYS IT  345: 5 documents, 1 origin.   295: derived, not stated by anyone.
OPEN GATE  "not transferable without the regulator's prior consent" [s:88]
  No other statement in this vault mentions it.
NOT CHECKED  212 of 640 sentences have no record. 1 sum too wide. 3 laws lack one leg.
```

The figures outside the Boreal arithmetic are invented for layout.

**Rules.**

- At most about 600 tokens, matching the existing frontier-card limit.
- Empty when it has nothing the draft lacks.
- Opt-in, and shown *after* a first draft.
- No blended score. A single "collapse risk: 0.37" would itself be S1.

**Different delivery, same content:**

| Reader | Delivery |
|---|---|
| Small models (`DeepSeek 1214`, `GLM-5.4`) | One item at a time as a local question with its quotes. Code assembles the answer. Unaffected sentences are locked. |
| Frontier models (`Opus`, `Astra`, `Fable`) | The page as a complement to their own draft, with links to expand. |

**The radar counters:**

| Counter | Scenario | Warning when |
|---|---|---|
| `uncovered_sentences` | S1 | Rises while numeric coverage rises |
| `unpriced_transfers` | S2 | > 0 |
| `regime_breaks` | S2 | Any, after correction for the number scanned |
| `flood` | S3, C9 | > 1 |
| `laws_missing_one_leg` | S4 | More than the number of complete laws |
| `stopped_reporting` | S4 | Any |
| `singleton_metrics` | S5 | Rising share across batches |
| `collateral_edits` | S6 | > 0 |
| `slots_lost_to_agreement` | C7 | > 0 |
| `unknown_width` | C8 | > 0 |
| `zero_event_upper` | C11 | Printed beside every zero-failure gate |

The thresholds are starting points `[?]`, to be fixed on development data before any sealed run.

### 5.4 Cost

| Part | Work | Target at N = 100 |
|---|---|---:|
| Repairs R1–R4 | Interval intersection, grouping | No measurable increase |
| Origin roots | Shingles only for slots with ≥ 2 readings | ≤ 15 ms |
| `worlds` | ≤ 128 small exact solves per component, conflicts only | ≤ 25 ms |
| `gates` and census | Linear in links and spans | ≤ 10 ms |
| `vantage` | Formatting | ≤ 5 ms |

All `[?]` targets, none measured. The v3.1 figure was 114.5 ms for `conserve` on the haystack `[R]`, which leaves room under 250 ms if v4.0 itself has not used it. That must be measured first. `MAX_CHECKS` should be a global budget as well as a per-component one, so that many small conflicts cannot exceed the limit.

---

## 6. Falsification plan

Fix the thresholds before running. Deterministic replays come first because they cost no model calls and can kill an idea cheaply.

### 6.1 Deterministic gates

| ID | Test | Pass | Kill or rework |
|---|---|---|---|
| `H1` | Read every v4.0 finding's documents through two agreeing lineages | Identical findings | Today's code already passes → C7 is wrong, drop R1 |
| `H2` | Plant violated sums with 3–20 parts in separate documents | 100% certified, 0 on balanced controls | Any false certificate |
| `H3` | Copy one side 1, 2, 5, 10 times | Same Tension count and same worlds; only source labels grow | Any growth in mandatory items |
| `H4` | Compare `worlds` with brute force over all subsets, 1,000 random components of ≤ 12 suspects | Identical when `complete` is true | One mismatch |
| `H5` | Series with a planted break, against series with one random error | Break named in ≥ 80%; false breaks ≤ 5% | False breaks > 5% |
| `H6` | Vault with balanced numbers and one planted condition | Condition or its sentence appears in ≥ 90% | < 50% of conditions reach the ledger → no gate cards |
| `H7` | Answer from the page against answer from the full ledger | Identical decisions | One mismatch: the zoom is unsound |
| `H8` | Warm p95 on N = 100 | < 250 ms | Over budget: cut `MAX_CHECKS`, then drop the slowest part |
| `H9` | Existing tests, `CTRL` tasks and single-document noise | No new Tension | Any new false Tension |

`H4` covers soundness of the enumeration. It says nothing about whether the true world is on the list.

### 6.2 Model-in-the-loop gate

- **Arms:** `Z` (plain documents), `Z + code` (plain documents with a calculator), `O_v40`, `O_v40 + worlds`, and `O_v40 + placebo` of equal length.
- **Tasks:** 60 from `LedgerScale-150` with a planted conflict that does or does not affect a stated decision, plus clean controls. Baseline accuracy must sit at 30–70%.
- **Primary outcome:** correct decision *and* correct next check, scored by program.
- **Guard outcome:** inconsistency detection must not fall. This is the FinBalance failure, so it can veto a win on the primary outcome.
- **Test:** exact paired test. As a guide to what 60 tasks can show, 12 wins against 3 losses gives two-sided p ≈ 0.035, and 6 against 0 gives p ≈ 0.031 `[C]`.
- **Kill rule:** if `worlds` does not beat the equal-length placebo on either small model, it stays a CLI and human view and is not put in model packets.

`Z + code` is the arm most likely to embarrass us. If a model with a calculator matches `O_v40 + worlds`, the ontology's value is provenance and audit, and the report should say so.

### 6.3 Order of work

1. Failing tests for `H1`, `H2` and `H3`. Confirm or refute C7–C9 on real code.
2. Repairs R1–R4. Re-run the v4.0 gates, because earlier recall figures may change.
3. Counters only, printed by the CLI.
4. `worlds` with `H4` and `H7`.
5. The model gate for `worlds`.
6. Gates, only if `H6` shows that conditions reach the ledger.

**Version split:** v4.1 = steps 1–5. v5.0 = gates and passports as a full display. If only one item ships, ship R1. If two, add `worlds`.

---

## 7. What this will not fix

- **Facts nobody extracted.** The census counts missing sentences; it does not understand them.
- **Skilled collusion.** Independent-looking lies with separate wording and separate speakers pass.
- **The unknown alternative.** Worlds are built from known suspects. A cause nobody mentioned appears at best as "the relation is incomplete".
- **Values and strategy.** The tool can show that a decision depends on one reading. It cannot say what the decision should be.
- **Weak readers.** If a small model cannot answer a local question with two quotes in view, no arrangement of the page helps.

**Where I am least sure.** First, whether `worlds` helps frontier models at all; they may already enumerate alternatives when a conflict is in view. Second, whether planted conditions reach the ledger. Third, the code findings themselves until the tests in step 1 have run.

---

## 8. Sources

 on every key, so I used the built-in web search and fetch with public paper titles only.

### Opened, in abstract or HTML form

- FinBalance: Tumpati et al. 2026, [arXiv 2606.15949](https://arxiv.org/abs/2606.15949). The ablation figures come from the [HTML v1](https://arxiv.org/html/2606.15949v1), read through a summarising tool.
- Schuster, Gautam & Markert 2026, "Whose Facts Win?", [arXiv 2601.03746](https://arxiv.org/abs/2601.03746). Current abstract: up to 79.2% reduction. The [v2 text](https://arxiv.org/html/2601.03746v2) excerpt I saw gave 99.8%.

### Confirmed through search excerpts only

- Arenas, Bertossi & Chomicki 1999, PODS, pp. 68–79, doi 10.1145/303976.303983. See [Bertossi's retrospective](https://people.scs.carleton.ca/~bertossi/papers/bertossiGems.pdf).
- Liffiton, Previti, Malik & Marques-Silva 2016, "Fast, flexible MUS enumeration", *Constraints* 21(2):223–250. [PDF](https://sun.iwu.edu/~mliffito/publications/constraints_liffiton_marco.pdf).
- Reiter 1987, *Artificial Intelligence* 32(1):57–95; Rescher & Manor 1970, *Theory and Decision* 1(2):179–217. Both via [arXiv 2412.11868](https://arxiv.org/pdf/2412.11868) and related results.
- de Kleer 1986, *Artificial Intelligence* 28(2):127–162; Alchourrón, Gärdenfors & Makinson 1985, *Journal of Symbolic Logic* 50(2):510–530. See ["AGM 25 Years"](https://link.springer.com/article/10.1007/s10992-011-9171-9).
- Dung 1995, *Artificial Intelligence* 77:321–357. [PDF](https://cse-robotics.engr.tamu.edu/dshell/cs631/papers/dung95acceptability.pdf). Cayrol's 1995 result via [Vesic 2012](http://www.cril.univ-artois.fr/~vesic/2012_JELIA_L.pdf) and [JAIR 47](https://arxiv.org/pdf/1402.0573).
- Bench-Capon 2003, *Journal of Logic and Computation* 13(3):429 ff. [Record](https://www.researchgate.net/publication/2526467_Persuasion_in_Practical_Argument_Using_Value_Based_Argumentation_Frameworks).
- Dong, Berti-Equille & Srivastava 2009, PVLDB 2(1):550–561. [ACM](https://dl.acm.org/doi/10.14778/1687627.1687690).
- Broder 1997, "On the resemblance and containment of documents", pp. 21–29. [Follow-up paper](https://cs.brown.edu/courses/cs253/papers/nearduplicate.pdf).
- Spivak, "Functorial Data Migration", [arXiv 1009.1166](https://arxiv.org/abs/1009.1166). Patterson, Lynch & Fairbanks 2022, *Compositionality* 4(5), [arXiv 2106.04703](https://arxiv.org/abs/2106.04703).
- Niu & Spivak, *Polynomial Functors*, [arXiv 2312.00990](https://arxiv.org/pdf/2312.00990). Baez, Courser & Vasilakopoulou, [arXiv 2101.09363](https://arxiv.org/pdf/2101.09363).
- "Foundational Ontologies in Action", *Applied Ontology* 17(1), 2022. [Editorial by Borgo, Galton & Kutz](https://doi.org/10.3233/ao-220265); [UFO paper by Guizzardi et al.](https://dl.acm.org/doi/10.3233/ao-210256).
- Cousot & Cousot 1977, POPL, pp. 238–252. [Author's page](https://www.di.ens.fr/~cousot/COUSOTpapers/POPL77.shtml).
- Beckers & Halpern 2019, AAAI 33:2678–2685. [ACM](https://dl.acm.org/doi/10.1609/aaai.v33i01.33012678).
- Peters, Bühlmann & Meinshausen 2016, *JRSS B* 78(5):947–1012. [Wiley](https://rss.onlinelibrary.wiley.com/doi/10.1111/rssb.12167). Bareinboim & Pearl 2016, *PNAS* 113(27):7345–7352, citation only.
- Gilboa & Schmeidler 1989, *Journal of Mathematical Economics* 18(2):141–153. [RePEc](https://ideas.repec.org/a/eee/mateco/v18y1989i2p141-153.html).
- Howard 1966, *IEEE Trans. Systems Science and Cybernetics* 2(1):22–26. [Record](https://scispace.com/papers/information-value-theory-1hz7dq8m1k).
- Milgrom 1981, *Bell Journal of Economics* 12(2):380–391, and Crawford & Sobel 1982, *Econometrica* 50(6):1431–1451. See [Milgrom's 2008 retrospective](https://pubs.aeaweb.org/doi/pdf/10.1257/jep.22.2.115).
- Millidge, Tschantz & Buckley 2021, *Neural Computation* 33:447–482. [arXiv 2004.08128](https://arxiv.org/html/2004.08128.pdf).
- Green, Karvounarakis & Tannen 2007, "Provenance Semirings", PODS, pp. 31–40. [PDF](https://web.cs.ucdavis.edu/~green/papers/pods07.pdf).

### From memory, not looked up successfully

- Lindley 1956, "On a Measure of the Information Provided by an Experiment", *Annals of Mathematical Statistics* 27(4):986–1005.
- The definitions of repair and consistent answer in 4.4, the remark on Byzantine fault tolerance in S3, and the general descriptions of UFO relators and Grothendieck fibrations are textbook knowledge, not quotations.

### Repository files the findings rest on

`balance.rs` (104–130, 247–323, 740–865, 867–1151), `certify.rs` (9–151, 323–367), `horizon.rs` (690–822), `pack.rs` (294–424, 534–581), `causal.rs` (9–66), `hyper.rs` (116–136), `extract.rs` (428–485, 939–1108), `model.rs` (414–461, 1016–1039, 1252–1267), `tests/v40_conservation.rs` (753–805, 1634–1670), the v3.1 benchmark report, and the four v4.0 design documents. The working tree held uncommitted v4.0 work, so line numbers may move.
