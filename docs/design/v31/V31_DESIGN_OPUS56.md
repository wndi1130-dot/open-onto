# Open-Onto v3.1 design: typed periods, comparison quotient, distinction bundles

Base: `c17c42b` (v3.0.0). Read-only study. **No Rust here was compiled or run**; code blocks are specifications.
Counts come from regex searches over the real OOS-v3.0 ledgers and stored replies.

## 0. What the evidence says (including corrections to the brief)

| # | Finding | Evidence | Consequence |
|---|---|---|---|
| E1 | **Sixth cause, larger than the header loss: code-prefixed money is thrown away.** | 394 reply `M` rows carry `JPY 5.7T` / `EUR 1.84B` style literals. Ledger rows with such a prefix: **0** (the one `raw` naming a code is the rate `1.0815 USD/EUR`). `parse_measure` strips only `$ € ₩ ¥ £` (`units.rs:600-606`). | Fix first (P1) |
| E2 | The scanner misreads the same text. | By `units.rs:774-868`, `JPY 400B` is scanned as 400 **bytes**; `JPY 5.7T` is not seen. | Census and discharge are blind to JPY/EUR |
| E3 | v3.0 already merges FY into CY. | `st_01MASD6G40R2SWWNPVQEKW1FRD_m1`: `at:"2025"`, grounded, cue "global FY2025 shipment share is 18.9%". `has_digit_token` finds `2025` inside `FY2025`. | Soundness bug, not only a recall gap |
| E4 | "112 lost to headers" (sov1) is too high. | 416 = 252 undated + 51 dated but ungrounded + 113 indexed. 61 of the 112 ungrounded rows are also undated, so headers explain **at most 51**. | Erased FY and other formats matter too |
| E5 | 56% of periods are absent, not lost. | 1,171 of 2,082 reply rows say `unknown`. | Column fill (1.4), explicit atemporal state (1.5) |
| E6 | CTRL is not trap-free. | It is another *question* over the *same* vault. `SOV_CTRL` lists "556.8T end-CY2025 vs 548.0T end-FY2025" as a false alarm. Replies write these as `stock\|2025\|JPY 556.8T` and `stock\|FY2025\|JPY 548.0T`. | "0 on CTRL" is a question-conditional property; a naive FY-vs-CY fork breaks it |
| E7 | therm1's four Q1 bundles are all false. | "Cumulative yield" 57.3 / 50.0 / 100.0 / 64.7 / 52.0 are different process stages in one table; the stage is missing from the record. | The reported 4/4 discharge rested on false conflicts; 1.6 removes them |

These causes overlap and must not be added up. Reply rows include retries and overlapping windows.

## 1. Period algebra

### 1.1 Types (new file `onto-core/src/period.rs`, no new crate)

```rust
pub enum Cal { Civil, Fiscal }                          // all: Debug, Clone, PartialEq, Eq, PartialOrd, Ord
pub enum Part { Year, Half(u8), Quarter(u8), Month(u8), Day(u8, u8) }
pub struct Cell { pub cal: Cal, pub year: i32, pub part: Part }
pub enum Period { At(Cell), Over(Cell, Cell) }          // instant = end of cell | closed window
pub struct Parsed { pub period: Period, pub rest: String } // rest: "f", "baseline", "+200"
pub struct DateToken { pub span: std::ops::Range<usize>, pub period: Period }

pub fn parse(raw: &str) -> Option<Parsed>;
pub fn date_tokens(text: &str) -> Vec<DateToken>;       // the only date scanner in the kernel
impl Period { pub fn key(&self) -> String; }
```

`PartialDate` is **unchanged**. `state.rs:173-203` rejects a measurement whose `at/from/to` does not parse, so
writing `FY2025` there would make v3.0 binaries refuse the whole ledger.

### 1.2 Normal forms

| Input | `Period` | `key()` |
|---|---|---|
| `2025`, `CY2025`, `CY25` | `Over(Civil 2025)` | `2025` (same as v3.0) |
| `2026-Q2`, `Q2 CY2026` | `Over(Civil 2026-04, 2026-06)` | `2026-04..2026-06` |
| `end-CY2025`, `Dec 31, 25`, `2025-12-31` | `At(Civil day)` | `2025-12-31` |
| `FY25`, `FY 2025`, `fiscal (year) 2025`, `2025年度`, `2025 회계연도` | `Over(Fiscal 2025)` | `FY2025` |
| `Q1 FY2026` | `Over(Fiscal 2026 Q1)` | `FY2026-Q1` |
| `end-FY25` | `At(Fiscal 2025)` | `end-FY2025` |
| `FY2026f`, `FY2026 baseline` | `Over(Fiscal 2026)`, `rest` kept | `FY2026`; `rest` is appended to `Slot.basis` |
| `FY2024/25`, `FY2028 onward`, `2026-04..unknown`, `Year-1`, `24h`, `annual` | `None` | not indexed; raw text kept, counted |

Two-digit years use the POSIX pivot (00-68 → 20yy) and are read only after `CY`/`FY`, or in a `Mon D, yy` date.

**Lemma 1 (no conflation).** Every fiscal key contains `FY`; no civil key does. `Slot` equality compares the key, so
`FY2024` and `CY2024` never share a slot. Fiscal keys also give `PartialDate(key).to_*_ts() == None`, so `bridges`,
`audit_mix_shift` and `direction_check` skip them instead of guessing a fiscal start. v3.1 never converts fiscal
labels to civil dates, even when a document states the mapping (`Mar 31, 26 (End-FY25)`).

### 1.3 Storage: one additive field

```rust
// model.rs, Measurement. Old binaries ignore it; absent = v3.0 behaviour.
#[serde(default, skip_serializing_if = "Option::is_none")]
pub period_note: Option<PeriodNote>,

pub struct PeriodNote {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub raw: String,   // text as given; parsed on read, so a better parser needs no re-extraction
    pub via: PeriodVia,
}
pub enum PeriodVia { Quote, Column { start: u32, end: u32 }, Heading { start: u32, end: u32 },
                     Unwritten, Undated, Atemporal }
```

`at/from/to` keep every ISO-representable value. The note is written only for the 8+-field `M` layout, and omitted
when the period is ISO and quote-grounded. `LEDGER_VERSION` stays 4. `Measurement::period()` becomes the single
reader for `quantity::period_key`, `horizon::measurement_period` and `conservation::stated_period`.

### 1.4 Grounding

Let `L` be the literal's occurrences inside the evidence span and `p` the period the model states. Use the first
rule that applies:

1. **Column.** `L` is on a table line (≥2 cells separated by `|`, tab or ≥2 spaces). Walk up to the first blank line.
   Take the nearest line whose cell *overlaps the literal's character columns* (characters, not bytes) and holds a
   date token, plus directly adjacent header lines. `D` = those tokens. `p` is grounded iff `p ∈ D`. If the model is
   silent and `D` is one period (or instants printed as aliases of one column), the kernel **fills** it, preferring
   the civil day. A fixed line window would fail: BoJ rows sit up to about 17 lines below their header.
2. **Quote.** The quote holds date tokens. Keep v3.0's rule (all bounds written in the quote; the number's own clause
   wins), but per calendar: civil bounds are searched in `civil_view(quote)`, where fiscal tokens are blanked and
   `CY25`/`Dec 31, 25` are expanded; fiscal bounds are compared with fiscal tokens. Two retags, only when one token
   matches: `p = 2025` with only `FY2025` printed becomes `FY2025`; a **stock** given a window (`2025`, `FY2025`) whose
   quote prints that year's instant (`end-FY2025`) takes the instant.
3. **Heading.** The quote has no date token. Search the nearest heading within 4 non-blank lines above (starts with
   `#`, ends with `:`, or touches a `---`/`===` rule). It grounds a **stated** `p` iff it has exactly one date token and
   that token equals `p`. It never fills a silent period.
4. Otherwise `Unwritten` (`period_grounded = false`), as in v3.0.

If a literal appears in several columns (`-0.50 -0.50 -0.50`), `D` is the union: the value is printed under each of
those headers, so each claim is true.

**Lemma 2 (`period_shift` still catches rubber stamps).** Every rule requires a token equal to `p` in the text. A
`period_shift` twin is planted only if the old year occurs exactly once (`twins.rs:162`). After the edit the old year
occurs nowhere, so a reply repeating it is ungrounded whether the edit hit the quote, a column header or a heading.
The real risk is choosing the *wrong* header; the column-overlap and single-token conditions address that.

### 1.5 Atemporal is asserted, never inferred from a missing field

`Atemporal` ⇔ the model is silent **and** the quote, column and nearest heading hold no date token. A silent model
with a date nearby gives `Undated`: skipped and counted. A legacy record with no date and no note stays skipped.

| Use | Atemporal with atemporal | Atemporal with dated |
|---|---|---|
| Value conflict | yes, across sources, after 1.6 | **never** |
| Ratio cycle (gauge) | only if all facts come from one source | **never** |
| Growth, stock-flow bridge, partition sum, mix shift | never | **never** |
| Distinction bundle (section 3) | yes | only if both state different non-empty `basis` (nameplate vs audited) |

Atemporal slots use `period = ""`; `label()` must print `undated` rather than `()`.

In `numeric_conflicts` an undated record spans `(i64::MIN, i64::MAX)` and overlaps every date. Add `period_class:
String` to `MeasureKey`: `""` for civil, the exact key for fiscal, `"atemporal"` for atemporal. Records marked
`Undated` or `Unwritten` are not added. Prose year inference (`horizon.rs:103`) must use `date_tokens`, so `FY2025` in a
sentence no longer becomes calendar 2025.

### 1.6 Under-keyed slots

If **one source** gives ≥2 pairwise disjoint values for one **atemporal or undated** key from different statements, a
row dimension is missing from the record. Quarantine the key: no conflict, no gauge edge, no bundle; add
`skipped_underkeyed`. The rule is structural (it names no metric) and needs a known source, so the source-less
statements in `v30_conservation.rs` are unaffected. **It hides a true self-contradiction inside one undated
document**, so the counter must be printed.

### 1.7 Instant ratios

Debt/GDP at `end-CY2025` joins a stock at that instant with a flow over the year. When binding a ratio edge whose
period is `At(I)`: try the exact period first (v3.0). Only if that finds nothing, accept a **flow** whose window ends at
`I` in the same calendar (`2025` ends at `2025-12-31`; `FY2025` at `end-FY2025`). Two candidates (annual and Q4) →
`skipped_ambiguous`. A ratio over a window never binds to an instant: that would guess average vs closing.

## 2. Entity and metric quotient

### 2.1 Keys are functions, so equivalence is automatic

`canonical_entities` is also used by admission, verify, causal and others, so it stays untouched. Add
`quotient.rs::Quotient`, used only by `quantity`, `horizon`, `conservation` and `pack`.

```rust
impl Quotient {
    pub fn from_state(s: &State) -> Self;
    /// (comparison entity, metric key) of one record.
    pub fn home(&self, m: &Measurement) -> (EntityId, String);
}
```

- `name_key`: lowercase alphanumeric tokens, leading `the` removed, **`+` and `#` kept** (`C++ ≠ C`). No legal-suffix
  or alias list.
- **Acronyms** come only from verbatim evidence quotes of the form `Long Form (ABC)`. `ABC` has 2-8 characters with ≥2
  capitals. Each capital must match, in order, the first letter of a word in the long form; only words starting in
  lowercase may be skipped. `Bank of Japan (BoJ)` passes; `revenue (EEA)`, `Veridian (VRDN)` and `(Global)` fail.
  An acronym with two different long forms in the vault expands nowhere.
- `key(e) = expand(name_key(e.name))`, and the same for metrics (`WAM`). Equality of a function's value is an
  equivalence relation, so A~B~C with A≁C is impossible.
- **Re-homing** (per record; entities are not merged): if the entity name contains the metric key as a phrase and the
  remainder, minus edge words that start in lowercase, equals the key of an existing entity, use that entity. Real rows:
  `Nominal GDP of Japan | nominal GDP` → `Japan`; `BoJ JGS holdings | JGS holdings` → `BoJ`.
- Join key classes with the `SameAs` classes. If a joined class contains a `DistinctFrom` pair or two different known
  entity kinds, dissolve that class back to its `canonical_entities` classes.

### 2.2 Ratio phrases

`decompose(metric_raw, per) -> Option<(numerator, denominator)>` runs on **raw** text, because `normalized` deletes
`/` and `%`. Only for dimensionless intensive records:

| Form | Condition | Result |
|---|---|---|
| `X as (a) %/percent/share/fraction of Y` | `per` absent or `key(per) = key(Y)` | `(X, Y)` |
| `X to Y`, `X-to-Y`, `X/Y`, each with optional `ratio` | **`per` stated and `key(per) = key(Y)`** | `(X, Y)` |
| `[X] share of Y` | same as the first row | `(Y, total Y)`; `X`, if present, is added to `basis` |
| anything else | | unchanged |

- `gross debt/GDP change`: `Y = "GDP change"` ≠ `per = "GDP"` → unchanged. `wafer-to-shipped_yield` and `die-to-die …`
  have no matching `per` → unchanged. No list of forbidden words is needed.
- `share of Y` must not bind to the same entity's own `Y` as denominator, as `conservation.rs:986-1001` does today.
  The distinct `total Y` vertex prevents a false cycle.
- Clean `per` before keying: drop a date token equal to the record's own period (`CY25 GDP` → `GDP`) and a
  parenthetical that parses as a measure (`… billings ($59.9B)`). Keep a date token for a *different* period.
- For new 8+-field rows, a `%` value tagged stock/flow is stored as intensive. `pp` and `bps` are not touched.
- **Known loss:** a ratio on "General Government" does not bind to GDP on "Japan". Borrowing a denominator from
  another entity would be a guess.

### 2.3 `~anchor`: two observers naming one printed number differently

For metric keys μ ≠ ν, let `A(μ,ν)` be the census anchors where one lineage says μ and another says ν, each bound to
exactly one anchor. Merge iff **all** hold:

1. `A(μ,ν)` contains ≥2 anchors with ≥2 distinct values;
2. no lineage uses both μ and ν for the same entity (that observer is telling them apart);
3. no coordinate (entity, period, basis, per, net_of) has disjoint values under μ and ν;
4. μ and ν are each other's only candidate, so merges form a matching and cannot chain.

**Lemma 3.** By (3), a merge creates no value conflict on the data that licensed it. It can only add cycles.
`stage_yield` / `cumulative_yield` at 100.0% fails (1), because the literal appears twice in that row and has no unique
anchor. It also fails (2), and fails (3) at 88.5 vs 57.3. This step needs source text, so callers with a `Store` pass it
in. **Build it last, and only if P1-P5 leave measurable fragmentation.**

## 3. `pack.rs` and discharge (O9)

### 3.1 Distinction bundles

Add `enum BundleKind { #[default] Tension, Distinction }` and a `kind` field on `WitnessBundle` (serde default, skipped
when `Tension`, so old packet JSON loads unchanged). `WitnessBundle::new` keeps its signature and yields `Tension`;
`.into_distinction()` sets the kind and recomputes `tokens`. The forks at `pack.rs:323-372` become distinctions.

A **family** is one (comparison entity, metric key, dimension). Two slots in a family are *distinct readings* iff:

- **D1** their values are disjoint (posture is the exception, below);
- **D2** a recorded field differs: `per`, `basis` (including scenario `rest`), `net_of`, or calendar;
- **D3** their periods are equal; **or** both are windows with the same year number in different calendars **and the
  family holds no instant reading**; **or** the atemporal/dated row of 1.5 applies. **Different instants are a time
  series, never a distinction.** The stock/flow tag cannot decide this: replies tag `Nominal GDP` as `stock`;
- **D4** they come from different sources, or the difference is the calendar;
- **D5** neither slot is quarantined (1.6) or grounded only by a heading.

Emit **one bundle per family**, not one per pair: ≤6 sides, one per distinct separator value, ranked by number of
sources, then latest period, then id. With exactly two slots, title and arithmetic keep the v3.0 wording. For three or
more: `Different scopes of <quantity>, not a contradiction: 251.0% (…); 154.0% (net of …); …`

| Case in the brief | Mechanism |
|---|---|
| numerator / denominator | `net_of` / `per` after 2.2 |
| fiscal vs calendar | D3, windows only |
| nameplate vs audited | `basis`, atemporal/dated row |
| perimeter written in the *name* ("MOF Central Government Total Debt") | only if a `part_of` link joins the entities, or one quote contains both values. Name similarity alone would also pair 10Y and 30Y yields |
| alleged / stayed / binding | same family and definition, values may be **equal**, and `statement_separator` finds different stated qualifiers. The lens must request the qualifier; the kernel holds no legal vocabulary |

Numeric forks do **not** cover ANTI_T3, which is mostly non-numeric. That trap depends on qualifier extraction.

### 3.2 Admission to a packet

- `Tension`: unchanged (any side retrieved).
- `Distinction`: **every** side retrieved, **and** the query shares a token with the family's metric key; at most 3 per
  packet, still inside the existing half-budget limit.

**Proved for CTRL:** a family not fully retrieved yields nothing, and 556.8T/548.0T yields nothing once either is
recorded as an instant (retag in 1.4, then D3). **Not proved:** a quote that prints no instant, and `ANTI_CTRL` (91.8% of
developers vs 84.6% of GMV) if both are recorded as plain `share`. Those are release gates (section 5), not theorems.

### 3.3 Discharge

- `Tension` keeps today's check, except that a separator which parses as a period matches any date token with the same
  `Period` (`fiscal 2025` satisfies `FY2025`).
- `Distinction`: for each stated string `q`, `T(q)` = its tokens minus tokens shared by all sides. Require all of `T(q)`
  if it has ≤2 tokens, otherwise any 2; if `T(q)` is empty, require `q` itself. Today a long `per` phrase must be
  repeated word for word, which forces a pointless second pass.
- Sides with equal value intervals (posture) may share one number in the draft.
- This still proves presence only: a draft that swaps two labels passes. Keep that sentence in the doc comment.

### 3.4 Writer prompt and Pass-2

- Add `conserve --brief`: conflicts and findings only, without counts, silent-field totals, holes or `note:` lines.
- The CLI already returns 0 when nothing is undischarged and `EXIT_VERIFY` otherwise. **The unconditional Pass-2 is in
  the harness** (`run_oos_v30_pipeline.py`), not in Rust: run it only on `EXIT_VERIFY`, and stop pasting
  `conserve_human[:5000]` into Pass-1.
- `revision_request` starts with: "Edit in place. Add at most one sentence per item. Do not restate the draft."

## 4. Patch plan

Each step compiles alone, begins with the failing tests named, and can be reverted alone.

| Step | File | Change | Failing tests first |
|---|---|---|---|
| **P1** | `units.rs` | `strip_code_prefix` (below), used in `parse_measure` and `extract_measures_spanned`; `raw` and `start` include the code. Move the body of `money_tail` to a private function taking the code; its public signature stays | `code_prefixed_money_is_money`: `JPY 5.7T`→5.7e12 JPY; `EUR 1.84B`→1.84e9 EUR; `JPY 400B/quarter`→`JPY/quarter`; `JPY 400B` is never bytes; `USD/JPY 157.0` is a rate, not JPY |
| **P2** | `period.rs` (new), `lib.rs` | 1.1-1.2, pure functions | one row per line of table 1.2; `parse(key(p)) == p` |
| **P3** | `model.rs` | `PeriodNote`, `PeriodVia`, `Measurement::period()`; check the 20 `Measurement {` matches in 8 files and add `period_note: None` to literals | v1-v4 fixtures re-serialize byte-identically |
| | `extract.rs` | grounding 1.4 in `handle_measure`; `period_grounded_in` stays public and becomes calendar-aware; prompt allows `FY2025`, `Q1 FY2026`, `end-FY2025`, `2026-Q2`; `%` rule from 2.2 | `fy_is_not_cy`; `column_header_grounds_its_own_column_only`; `stock_takes_the_printed_instant`; `period_shift_in_header_unbinds` |
| **P4** | `quantity.rs` | `period_key` reads `Measurement::period()`; `valid_from` fallback only without a note; atemporal slots; `skipped_underkeyed`; `label` | `atemporal_never_meets_dated`; `one_table_two_stages_is_not_a_conflict` |
| | `horizon.rs` | `period_class`; prose years through `date_tokens`; quarantine from 1.6 | `fy2025_prose_is_not_calendar_2025` |
| | `conservation.rs` | instant-ratio binding (1.7); `growth_base` compares years within one calendar; replace `p.get(..4)` at 2113; exclude atemporal slots from holes, partitions and growth; report the new counter | `closing_flow_binds_instant_ratio`; `annual_and_q4_is_ambiguous` |
| **P5** | `quotient.rs` (new), `lib.rs` | 2.1-2.2; used in `Index::build`, `numeric_conflicts`, `RelationGraph::build` | `acronym_needs_initials`; `ambiguous_acronym_expands_nowhere`; `rehoming_needs_an_existing_entity`; `distinct_from_dissolves`; `gdp_change_is_not_gdp` |
| **P6** | `pack.rs` | section 3 | `one_family_one_bundle`; `two_instants_are_a_series`; `instant_in_family_blocks_calendar_fork`; `partial_retrieval_admits_no_distinction`; `old_packet_json_loads` |
| | `onto-cli/src/conserve.rs` | `--brief` | `brief_has_no_counts` |
| **P7** | `quotient.rs`, callers with a `Store` | 2.3, only if P1-P5 leave fragmentation | `stage_and_cumulative_never_merge` |
| Harness | `run_oos_v30_pipeline.py` | 3.4, second bullet | n/a |

```rust
/// `JPY 5.7T` -> ("JPY", "5.7T"); a sign may follow the code. `before` is the text left of `s`.
fn strip_code_prefix<'a>(before: &str, s: &'a str) -> Option<(&'static str, &'a str)> {
    if before.ends_with(|c: char| c.is_alphanumeric() || c == '/') {
        return None;
    }
    let word = s.get(..3).filter(|w| w.bytes().all(|b| b.is_ascii_uppercase()))?;
    let code = currency_word_code(word)?;
    let rest = &s[3..];
    let rest = rest.strip_prefix([' ', '\u{a0}']).unwrap_or(rest);
    let digits = rest.strip_prefix(['+', '-']).unwrap_or(rest);
    digits.starts_with(|c: char| c.is_ascii_digit()).then_some((code, rest))
}
```

**Out of scope, to be counted rather than guessed:** units from table captions (`JPY trillion`), row labels as a slot
field, fiscal-to-civil conversion, denominators borrowed from another entity.

**Cost.** Each step is linear in text or records, or a map lookup; pairwise work happens only inside a family. Measure
`pack` and `conserve` before and after; neither was timed here.

## 5. Compatibility and falsification

**Compatibility.** Ledger v1-v4 load and re-serialize unchanged; the new fields are optional and the version stays 4.
*Findings* on old vaults may change on purpose in four places: currency codes in prose are now read, fiscal prose
years are no longer calendar years, under-keyed slots are quarantined, and P5 merges names. Old vaults do **not**
regain FY periods or JPY rows, because v3.0 dropped them on write. Re-parse the stored replies
(`oos_runs/extract_v30/results_oos_v30_*.jsonl`) into fresh vaults; this needs no model call.

| Gate, on re-parsed OOS-v3.0 replies | v3.0 | v3.1 must show |
|---|---|---|
| Existing tests, `fmt --check`, `clippy -D warnings` | 342 tests (from the brief; not run here) | all pass |
| Code-prefixed rows that pass the quote check and are stored | 0 | ≥95%; list each remaining rejection |
| Records with civil `at` whose only matching year token is fiscal | ≥1 (E3) | **0** |
| Stored `FY…` rows whose period text is lost | all | **0** (parsed, or raw text kept) |
| False therm1 "cumulative yield" bundles | 4 | **0** |
| Distinction bundles on the 3 CTRL questions | not measured | **0**; any other number blocks release |
| Bundle for 556.8T vs 548.0T, any question | not measured | none |
| Hand-checked precision of all emitted bundles | therm1 Q1: 0/4 | ≥90%, with the full list published |
| `period_shift` twins on header tokens, old reply replayed | not covered | 100% ungrounded |
| sov1 rows indexed | 113/416 | report the number; no target, so nobody tunes to it |

**The design is wrong if** a reader judges any merged entity or metric pair to be different, if P1 raises CTRL
`Tension` bundles, or if gauge conflicts rise while their hand-checked precision falls.

**Do P1-P4 first.** They repair data that v3.0 discards or mislabels. P6 without them would build distinctions from
the same thin, partly false index.

**Limits on what a score can show.** OOS-v3.0 has now been read trap by trap, so it is a development set: a gain there
is not out-of-sample evidence, and v3.1 needs a new sealed corpus. The v3.0 report gives r(words, rubric) = 0.845;
`O_v30` was truncated on 6/6 Q1 answers and `Z` on none. Equalize output limits, and report truncation and length next
to every score, before crediting or blaming the engine.
