# `open-onto v3.1.0` — Converged Master Specification (Opus 5.6 × Fable 5.2 Synthesis)

Base: `v3.0.0` (`c17c42b`) · Rust 2024 · `#![forbid(unsafe_code)]` · 14 frozen crates (0 new dependencies) · Ledger `v4` backward-compatible.

## 0. Hard Invariants & What Was Killed
- **Killed from initial brainstorm (per Fable 5.2 + Opus 5.6):**
  - `~anchor` cross-lineage metric equivalence classes (killed: `found.first()` on duplicate cells like `| Step 1 | 100.0% | 100.0% |` falsely merges `stage_yield ~ cumulative_yield` and erases `Contested` drift).
  - 8-document `pack`-only writer replacement (killed: 45% census residual means hiding raw docs loses information when docs fit in context; packs augment docs at small N and replace full text only at true context-overflow scale).
  - Arbitrary `## FY2024` heading override when the cited sentence contains any year/date token (killed: Fable counterexample `## FY2024 Results` + `"In 2023, ..., revenue was $5.0B"`).
- **Hard invariants:**
  1. `PartialDate` is unchanged; `LEDGER_VERSION` remains `4`; all v1–v4 ledgers and v3.0 packet JSON load and round-trip without error.
  2. Fiscal (`FY2024`) and civil (`2024` / `CY2024`) keys are strictly disjoint (`FY` always appears in fiscal keys and never in civil keys).
  3. Zero hardcoded domain dictionaries, zero new external crates, zero `unsafe`, MCP `--toolset g3` strictly 8 tools.

---

## 1. Patch `P1` — ISO Currency-Code Prefixes (`crates/onto-core/src/units.rs`)
- **Problem:** `394` real `M|` rows (`JPY 5.7T`, `EUR 1.84B`, `USD 12.9B`) were dropped (`0` stored) because `parse_measure` only stripped `$ € ₩ ¥ £`, and `extract_measures_spanned` misparsed `JPY 400B` as `400 bytes` and missed `JPY 5.7T`.
- **Fix:** Add `strip_code_prefix(before, s)` supporting uppercase 3-letter ISO currency codes already recognized by `currency_word_code` (`USD`, `EUR`, `JPY`, `KRW`, `CNY`, `GBP`, `CHF`, `AUD`, `CAD`, etc.) when NOT preceded by alphanumeric or `/` (so `USD/JPY 157.0` stays a rate, never `JPY`!). Wire into BOTH `parse_measure` AND `extract_measures_spanned` (including `raw` & byte span start covering the currency code; `JPY 400B/quarter` -> `JPY/quarter`; `JPY 400B` is NEVER bytes!).

## 2. Patch `P2` + `P3` — Typed Calendar/Fiscal/Quarter Period Algebra & Safe Grounding (`period.rs`, `model.rs`, `extract.rs`)
- **New pure module `crates/onto-core/src/period.rs`:**
  - `Cal::{Civil, Fiscal}`, `Part::{Year, Half(u8), Quarter(u8), Month(u8), Day(u8, u8)}`, `Cell { cal, year, part }`, `Period::{At(Cell), Over(Cell, Cell)}`, `Parsed { period, rest }`, `DateToken { span, period }`.
  - `parse(raw) -> Option<Parsed>` & `date_tokens(text) -> Vec<DateToken>` & `Period::key(&self) -> String` & `Period::year(&self) -> i32`.
  - Normal forms: `2025`/`CY2025`/`CY25` -> `2025`; `2026-Q2`/`Q2 CY2026` -> `2026-04..2026-06`; `end-CY2025`/`Dec 31, 25`/`2025-12-31` -> `2025-12-31`; `FY25`/`FY 2025`/`fiscal year 2025`/`2025年度`/`2025 회계연도` -> `FY2025`; `Q1 FY2026` -> `FY2026-Q1`; `end-FY25` -> `end-FY2025`; trailing qualifier `rest` (`f`, `p`, `baseline`, `target`) preserved and folded into `Slot.basis` when non-empty.
  - Unparseable/open expressions (`FY2024/25`, `FY2028 onward`, `Year-1`, `24h`, `annual`) return `None` (raw text preserved in `PeriodNote`, counted, never guessed).
- **Additive storage (`crates/onto-core/src/model.rs`):**
  - Add optional `#[serde(default, skip_serializing_if = "Option::is_none")] pub period_note: Option<PeriodNote>` on `Measurement` (`PeriodNote { raw: String, via: PeriodVia }`, `PeriodVia::{Quote, Column { start, end }, Heading { start, end }, Unwritten, Undated, Atemporal}`).
  - Add `Measurement::period_info(&self)` as the single reader for `quantity`, `horizon`, and `conservation`.
- **Safe grounding (`crates/onto-core/src/extract.rs`):**
  1. **Quote (calendar-aware!):** If the whole cited quote holds ANY `date_tokens(quote)`:
     - Header/Column fallback is **STRICTLY DISABLED** (Fable `H1`: closes `## FY2024 Results` + `"In 2023, ..., revenue was $5.0B"`!).
     - Civil bounds check `civil_view(quote)` (fiscal tokens blanked so `FY2025` NEVER grounds civil `2025` — fixes Opus `E3`!).
     - Fiscal bounds match fiscal tokens in `quote`.
     - Safe single-token retags: if model wrote civil `2025` and the quote ONLY prints `FY2025`, retag cleanly to `FY2025`; if a `Stock` got window `2025`/`FY2025` and quote prints `end-CY2025`/`end-FY2025` for that same year, take the instant (`At`).
  2. **Column (table lines only, when `date_tokens(quote)` is empty!):** Walk up from literal line to first blank line; find nearest header line (`|` / tab / `>=2` spaces) whose cell overlaps the literal's **character columns** and holds date token(s) `D`. Stated `p` is grounded iff `p ∈ D`; if model was silent (`unknown`) and `D` resolves to one unique period (or instant alias), fill it (`PeriodVia::Column`).
  3. **Heading (strictly when `date_tokens(quote)` is empty and not a dated column!):** Nearest enclosing heading within 4 non-blank lines above (`#`, trailing `:`, or `---`/`===`, **never H1/line 0 document title**), **ONLY when it has exactly 1 date token**, **ONLY when intervening lines between heading and quote contain 0 conflicting date tokens** (Fable `H3` period-pure!), and **NEVER fills a silent period** (only grounds an explicitly stated `p` matching that single heading token -> `PeriodVia::Heading`).
  4. **Atemporal (`PeriodVia::Atemporal`):** Model was silent (`unknown`) AND quote + column + nearest heading contain ZERO date tokens. If model was silent but a date sits nearby, mark `PeriodVia::Undated` (skipped). If model stated a period not grounded by 1–3, mark `PeriodVia::Unwritten` (`period_grounded = false`).
  5. **Percentage normalization:** For 8+-field `M|` rows, a `%` literal tagged `stock`/`flow` is stored as `Intensive` (`pp` and `bps` untouched).

## 3. Patch `P4` — Narrow Atemporal Slots, Under-Keyed Quarantine, Instant Ratios & Period Cue Fix (`quantity.rs`, `horizon.rs`, `conservation.rs`)
- **Atemporal (`period = ""`) admission (`quantity.rs` — Fable Rule A + Opus §1.5):**
  - Admit `period = ""` ONLY if ALL hold:
    - `A0`: `via == PeriodVia::Atemporal` (never `Unwritten` or `Undated`!).
    - `A1`: `kind != "flow"` AND `per` is NOT a year/base-period token (`!looks_like_period(&per)` — blocks Fable's `"12% vs 2023"` bogus `"2023"` metric & fake N1 hole!).
    - `A2`: Canonical `(entity, metric)` has **NO dated reading anywhere in the vault** (recorded for dated/atemporal basis-fork checks separately if both have distinct non-empty `basis`, never merged into conflicts/gauge!).
  - Atemporal slots NEVER participate in: growth edges, stock-flow bridges, partition/complement sums, mix shift, or cross-document value conflicts with dated slots!
  - Atemporal gauge cycles ONLY run when ALL legs in the cycle come from **one single source document** (`A3`).
- **Under-keyed quarantine (`skipped_underkeyed`, Opus §1.6):**
  - If **one single source document** produces `>= 2` pairwise disjoint values for one atemporal/undated `(entity, metric, dim, basis, per, net_of)` key from different statements (e.g., `therm1` CoWoS-L stage table where `stage` was omitted), quarantine that key (`0` false conflicts, `0` false bundles) and report `skipped_underkeyed` explicitly!
- **Instant-ratio binding (`conservation.rs`, Opus §1.7):**
  - For a ratio at `At(I)` (e.g., `2025-12-31` or `end-FY2025`), try exact period first; if none, accept a unique closing `flow` whose window ends at `I` in the same calendar (`2025` -> `2025-12-31`, `FY2025` -> `end-FY2025`). Two candidates -> `skipped_ambiguous`.
- **Period cue & growth-base fixes (`conservation.rs`, `horizon.rs`):**
  - Fix `conservation.rs:2111` (`p.get(..4)` -> extract actual 4-digit year from `period::parse(p)` so `FY2024` checks `"2024"`, not `"FY20"`!).
  - Fix `growth_base` (`conservation.rs:1119`): compare years ONLY within the same calendar (`Civil` vs `Civil`, `Fiscal` vs `Fiscal`; `FY2023` on `FY2024` is a fiscal growth edge, NOT a metric named `"fy2023"`!).
  - In `horizon.rs`: add `period_class: String` (`""` civil / exact fiscal key / `"atemporal"`) to `MeasureKey`; pass prose year inference through `period::date_tokens` so `"FY2025"` in prose is NEVER treated as calendar `2025`!

## 4. Patch `P5` — Safe Read-Time Entity & Ratio-Phrase Quotient (`crates/onto-core/src/quotient.rs`)
- Read-only `Quotient::from_state(s)` used ONLY by `quantity`, `horizon`, `conservation`, `pack` (`state::canonical_entities` stays untouched!).
- **`name_key`:** Lowercase alphanumeric tokens, strip leading `"the"`, preserve `+`, `#`, and operator minus (`N-1 != N+1`, `C++ != C`, `C# != C`) while unifying `Vektor-G900` == `Vektor G900` (word-digit/word-word hyphens when no opposite-sign twin exists!).
- **Document-grounded `(ACR)` acronyms (`E1–E3`):**
  - Extract `Long Form (ABC)` ONLY from verbatim supporting quotes (`2..=8` chars, `>= 2` capitals, ordered initialism match; lowercase connector words may be skipped).
  - **Vault-unique:** if two distinct normalized long forms define `ABC` anywhere in the vault, `ABC` expands NOWHERE!
  - **Structural-link veto (Fable `E3`):** Join key classes with `SameAs` classes, but if a merged class contains a `DistinctFrom` pair, conflicting non-empty `kind`/`context`, OR any pair joined by `part_of`, `is_a`, or `contrasts`, dissolve that class back to `canonical_entities`! (Guarantees `Veridian` parent NEVER merges with `Veridian Store` subsidiary!)
- **Per-record re-homing (no entity merge):** If entity name contains metric key as a phrase and the remainder (minus lowercase edge words) equals an existing entity's key (`"Nominal GDP of Japan" | "nominal GDP"` -> `"Japan"`), re-home that measurement record.
- **Ratio-phrase decomposition (`decompose(metric_raw, per, clause)` — Opus §2.2 + Fable Rule R):**
  - Only on dimensionless intensive records whose clause holds `<= 1` number and **no change-direction word** (`twins::DIRECTIONS` / `rose`, `fell`, `increased`, `decreased`, `cut`, `grew`, `up`, `down` — blocks `"rose by 0.5% of GDP"` colliding with level `"2.0% of GDP"`!).
  - Clean `per`: strip own-period date token (`CY25 GDP` -> `GDP`) and parenthetical measure (`billings ($59.9B)` -> `billings`).
  - `X as (a) %/percent/pct/share/fraction of Y` (when `per` absent or `key(per) == key(Y)`) -> `(X, Y)` (if `Y` is NOT a vault entity name; if `Y` IS an entity name, keep `total Y` so it never triggers bogus `PopulationMismatch`!).
  - `X to Y` / `X-to-Y` / `X/Y` [ratio] (ONLY when `per` stated and `key(per) == key(Y)`) -> `(X, Y)`.
  - `[X] share of Y` -> `(Y, total Y)` (`X` added to `basis`).
  - In `conservation.rs` `gauge`: when looking up denominator `from`, try exact `basis` first, then fall back to empty `basis` (so `"Net debt as % of GDP"` binds to `"GDP"` cleanly!).

## 5. Patch `P6` — Tension-First Ranked Bundles, Distinction Bundles, Discharge & Twins (`pack.rs`, `conserve.rs`, `twins.rs`)
- **Bundle priority & ranking (`pack.rs` — Fable M4 bugfix!):**
  1. Generate **Tensions FIRST** (value conflicts, gauge conflicts, necessity findings, explicit contradictions) and **Distinctions LAST**, so a Distinction NEVER shadows a real Tension on the same statement pair!
  2. Rank bundles (**Tensions before Distinctions**, then pair-coverage descending, then deterministic `id`) BEFORE the `MAX_BUNDLES = 512` truncation!
- **Distinction bundles (`BundleKind::Distinction`, Opus §3.1–3.2):**
  - One bundle per `(entity, metric, dim)` family (`<= 6` sides), requiring `D1..D5` (disjoint values, recorded field differs in `per`/`basis`/`net_of`/calendar, same period OR same-year FY-vs-CY window ONLY when family holds NO instant reading OR atemporal-vs-dated with distinct non-empty `basis`, distinct sources or calendar, neither quarantined nor heading-only).
  - Admitted to `compile_packet` ONLY when **every** side is retrieved AND query shares a token with the family's metric key; capped at `<= 3` distinctions per packet!
- **Discharge (`O9`, Opus §3.3 + Fable nested-name fix):**
  - Match period separators via `period::parse` equivalence (`"fiscal 2025"` satisfies `FY2025`).
  - For Distinctions, match distinguishing tokens `T(q)` (tokens not shared by all sides); sort separators longest-first and mark consumed character spans in draft text so `"Veridian Store"` NEVER also discharges `"Veridian"`!
  - Update `revision_request` prefix: `"Edit in place. Add at most one sentence per item. Do not restate the draft."`
- **CLI (`crates/onto-cli/src/conserve.rs`):** Add `--brief` flag to `onto conserve` (prints only active conflicts & findings, omitting silent-field totals and noise notes).
- **Twins (`crates/onto-core/src/twins.rs`, Fable G4):** Add `TwinOp::FyCySwap` (`FY2025 <-> CY2025`) and `TwinOp::HeaderPeriodShift` (mutates single-token table/section header dates) so `G4` is directly measurable!
