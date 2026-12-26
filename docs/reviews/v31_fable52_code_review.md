# `open-onto v3.1.0` — Independent Adversarial Code Review (Fable 5.2) & Resolution Log

- **Reviewer:** Claude Fable 5.2 (independent read-only adversarial audit)
- **Initial Verdict:** `BLOCK` — Critical 0, High 5 (`H1–H5`), Medium 7 (`M1–M7`), Low 7, plus 1 live `G3` single-document replay catch (`therm1` `1,450 kg/m^2` vs. `14.2 kN/m^2`).
- **Post-Fix Verification:** All 5 High, all 7 Medium, key Lows, and the live `G3` dimensional bug resolved with **17 new failing-first regression tests** (`395 passed / 0 failed` + `3/3` compile-fail doctests, `0` clippy warnings, `fmt --check` PASS, `0` new external crates).

---

## Resolution Summary

| ID | Severity | Location | Finding | Resolution |
|---|---|---|---|---|
| **G3-live** | High (live) | `conservation.rs` | `stock` measurements with `per_denominator = "m^2"` (`1,450 kg/m^2` vs. `14.2 kN/m^2`) formed a bogus `"m 2"` ratio vertex and bypassed `dim_product` when the endpoint had `dim = None`. | Restricted `Ratio` edges to `slot.kind == "intensive"`, rejected physical-unit `per` tokens (`units::parse_unit` with non-dimensionless `Dim`), and enforced dimensional parity across parallel `Ratio` edges (`skipped_dimension`). |
| **H1** | High | `grounding.rs:97-111, 133-142, 462-473` | Double-spaced prose sentences parsed as `Ruling::Gap` table rows and auto-filled years from adjacent prose. | Required `Ruling::Gap` cells to hold numeric literal + unit only (rejecting multi-word prose sentences). |
| **H2** | High | `grounding.rs:328-362, 510-514` | Wrapped multi-line sentence under `## FY2024 Results` allowed `Heading` grounding when line 2 held `in 2023`. | Extended section date scan downward to paragraph end (stopping at blank line, new list item, table row, or heading) and upward through unfinished lines. |
| **H3** | High | `grounding.rs:127-130, 154-163` | CJK wide-character space-aligned tables shifted column alignment by char count vs. display width. | Computed both character-count and East Asian display-width columns; accept `Ruling::Gap` header only when both resolve to the same column, else `None`. |
| **H4** | High | `period.rs:310-317, 381-385, 511`, `horizon.rs:127-136` | `"Fiscal Q3 2025"`, `"the 2025 fiscal year"`, `"FY2024 and 2025"`, `"FYE 2025"`, and `Q\|year\|FY2025` leaked into civil `2025`. | Parsed fiscal variants as `Cal::Fiscal` (and marked ambiguous `"FY2024 and 2025"` continuations ungrounded for civil); routed `Q\|year\|` through `period::parse`. |
| **H5** | High | `quotient.rs:37-57, 346-360` | Comparison operators and signs stripped (`Adults <65` == `Adults ≥65`, `Top 10%` == `Top 10`, `-40°C` == `40°C`). | Preserved `<`, `>`, `≤`, `≥`, post-digit `%`, and numeric leading signs in `name_key`. |
| **M1** | Medium | `pack.rs:253-264` | Switching to `best_single_bundle` skipped remaining `Tension` bundles before admitting `Distinction`s. | Re-ran `take_all(Tension, usize::MAX)` after `best_single_bundle` selection prior to `Distinction` admission. |
| **M2** | Medium | `quantity.rs:123-129`, `horizon.rs:322` | Undated `"up 12% year over year"` vs. `"up 8% year over year"` entered `Atemporal` and falsely conflicted. | Excluded change-clause measurements (`states_change`, excluding `"up to"` limits) from `Atemporal`. |
| **M3** | Medium | `units.rs:820, 814-831, 312` | `"100 USD 200 EUR"` parsed `[100 USD, 200 USD]`; `"-JPY 5.7T"` lost sign; `"USD-JPY 157.0"` parsed `JPY 157`. | Restricted `code_before` to `*at >= consumed`, preserved leading sign on `-JPY`, and blocked hyphen/space currency-pair prefixes. |
| **M4** | Medium | `quantity.rs:162-170, 188-199` | Under-keyed quarantine dropped other documents' readings on the same slot, and missed column-dated under-keyed tables. | Quarantined per `(source, slot)` (preserving cross-document conflicts B vs. C) and included column-dated single-source under-keyed tables. |
| **M5** | Medium | `quotient.rs:303-327, 441-444` | `(EP)` expanded `EPS`; single-doc acronyms applied globally across unrelated docs. | Matched exact acronym token (`EPS != EP` while keeping `gdp == GDP`), and required vault-unique acronyms to be defined by `>= 2` independent sources or have every consuming document write the long form. |
| **M6** | Medium | `grounding.rs:454, 510-514` | Relative phrases (`"In the prior year, ..."`) under `## FY2024 Results` grounded to `FY2024`. | Blocked `Heading` grounding when quote contains relative time phrases (`prior/previous/last/next/following year`, `a year earlier`). |
| **M7** | Medium | `grounding.rs:492-501` | Quote spanning both header and row could fall back to `Quote` accepting another column's year when column resolution failed. | Prevented fallback to arbitrary header-row years on incomplete column matches. |
| **Lows** | Low | `period.rs`, `pack.rs:982`, `quotient.rs:177-212` | `2450.08` parsed as date; `"FY 12.5%"` parsed as `FY2012`; `d1_s1` substring-matched `d1_s12`; missing change verbs (`improved`, `lifted`, `further`, `higher`). | Rejected decimal dates & `%`-suffixed fiscal years; exact statement-ID boundary match in `pack.rs`; added missing change verbs. |
