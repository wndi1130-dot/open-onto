# Independent Adversarial Code Review — `open-onto v4.0.0` (`Fable 5.2`)

- **Reviewer:** Independent frontier reviewer (`Fable 5.2`, read-only audit of full uncommitted `v4.0.0` diff before `v4.0.0-freeze`).
- **Initial Verdict:** `BLOCK` (`4` High, `3` Medium, `6` Low findings).
- **Post-Remediation Status:** All `H1–H4`, `M1–M3`, and `L5` fixed and verified with dedicated regression tests before `v4.0.0-freeze`.

## Findings & Remediation Trace

| ID | Severity | Location | Concrete Failure Mode Found by Fable 5.2 | Fix Applied & Verification |
|---|---|---|---|---|
| **H1** | High | `crates/onto-core/src/grounding.rs:698-709, :883-888` | Under `Period: FY 2023-24`, a hard-wrapped sentence (`Revenue reached \$5.0B\nin FY 2022-23`) split line 1 as the quote; `document_date` did not check `!near.dated`, allowing stale `PeriodVia::DocHeader` grounding. | Required `!near.dated` in the `DocHeader` branch of `locate()` and added `relative_time` check on the rest of the quote line in `document_date()`. Added regression test `fable52_h1_wrapped_paragraph_date_blocks_doc_header_grounding`. |
| **H2** | High | `crates/onto-core/src/units.rs:441-457`, `rat.rs:494-502` | Compound Korean currency (`3조 2,000억원`, `1억 5,000만원`) parsed to `3.2e12` in `parse_measure`, but `decimal_token` returned `("3", 0)` yielding `[2.5, 3.5]` KRW in `BoxQ` and overwriting the float value. | Returned `None` from `decimal_token` whenever `korean_compound_currency` matches (`Stop::Unlicensed`), AND added a universal soundness guard in `BoxQ::literal` requiring `parse_measure`'s `[lo, hi]` to lie inside the exact unscaled box. Added regression test `fable52_h2_compound_korean_currency_never_corrupts_exact_box`. |
| **H3** | High | `crates/onto-core/src/balance.rs:236-285` | Nested `part_of` (`X -> A -> Group` + `X -> Group`) double-counted `X` in `Σ parts <= whole`, certifying false Cost-0 `"Parts of ..."` Tensions; financial unobserved offsets (`-50`) were assumed non-negative. | Added transitive descendant filtering over `partitions` to drop nested parts already covered by a parent part; priced `AtMost` at Cost 1 (`unobserved parts are assumed non-negative`) for currency/dimensionless/signed financial metrics, preserving Cost 0 only for physically non-negative SI quantities. Added regression test `fable52_h3_nested_part_of_and_financial_unobserved_parts_emit_zero_cost0_tensions`. |
| **H4** | High | `crates/onto-core/src/balance.rs:297-320, :342-371` | Accounting parentheses `(1,204)` parse as negative (`-1,204`), so `Gross 10,000 / Returns (1,204) / Net 8,796` and bridge outflows `(40)` double-negated (`10,000 - (-1,204)`) into false Cost-0 Tensions. | Detected `fine.hi.n < 0` on deduction and `outflow` legs, switched term sign to `+1` (and omitted negative `outflow` from `nonnegative`), and priced residual conflicts under an explicit Cost-1 signed-contra premise. Added regression test `fable52_h4_parenthesized_deduction_and_outflow_emit_zero_tensions`. |
| **M1** | Medium | `crates/onto-core/src/facet.rs:25-50` | `reality()` missed inflected markers (`estimated`, `projected`, `forecasted`, `budgeted`, `targets`) and digit+`e`/`f` suffixes (`2025E`, `2026F`), allowing forecast-vs-actual Forks. | Expanded `reality()` token lock to all inflections and digit+`e`/`f` suffix tokens. Added regression test `fable52_m1_inflected_and_suffixed_estimates_stay_reality_separated`. |
| **M2** | Medium | `crates/onto-cli/src/conserve.rs:356-360` | `conserve --brief --json` omitted Cost-0 balance findings present in human `--brief` output. | Included `"balances"` in `conserve --brief --json` whenever Cost-0 balance findings are non-empty (preserving strict `v30_cli` backward-compat keys when empty). Added regression test `fable52_m2_conserve_brief_json_includes_cost0_balance_tensions`. |
| **M3** | Medium | `crates/onto-core/src/worlds.rs:981-984` | Shared sequential `MAX_CHECKS = 128` across components made later components order-dependent. | Replaced with order-independent equal per-component share `MAX_CHECKS / comps.len()` bounded by the global `MAX_CHECKS` ceiling. |
| **L5** | Low | `crates/onto-core/src/vantage.rs:317` | Token cap was enforced via `debug_assert!` only. | Added release-mode loop clamping rendered lines to stay strictly `<= cap`. |

## Deferred Low Findings (Documented Honestly)
- `L1` (`balance.rs:1257` direct interval check for `AtMost > 31` parts): kept bounded by `MAX_VARS` so `unknown_width` stays conservatively auditable (`c8_wide_proof_is_visible_as_unchecked_and_never_as_a_world`).
- `L2` (`conserve.rs:332-340` empty-pack `discharge` exit 0 + stderr `NOT CHECKED`): preserved for `v3.0` CLI compatibility.
- `L3` (`worlds.rs:816` unmatched `--threshold`), `L4` (`vantage.rs` verbatim radar coverage), `L6` (`frontier.rs` dark-doc fallback indexing): tracked for `v4.1`.

## Invariants Verified by Fable 5.2
- `#![forbid(unsafe_code)]` across all 4 crates: **PASS**
- `g3` MCP surface frozen at exact 8 tools (`0` new MCP tools): **PASS**
- `Gate` strictly `{Open, Addressed, OutOfScope}` (zero `Met`): **PASS**
- Zero blended scalar collapse-risk score: **PASS**
- Fork / Reversal never reach mandatory `discharge` (`exit 5`): **PASS**
- `vantage` strictly read-only (`&State`, `<= 600` tokens): **PASS**
- Zero `HashMap` / `HashSet` / `panic!` across core `v4.0` modules: **PASS**

---

## Wave 2 Independent Adversarial Review — Breakthrough Modules (`near`, `align`, `expect`, `worlds`, `quotient`, `quantity`, `balance`, `onto-cli`)

- **Initial Independent Verdict:** `BLOCK` (4 High, 7 Medium findings)
- **Remediation Status:** All 4 High (`H1–H4`) and 7 Medium (`M1–M7`) findings fixed and verified on host (`cargo fmt --all -- --check`: `0`, `cargo clippy --workspace --all-targets -- -D warnings`: `0`, `cargo test --workspace --locked`: **501 passed / 0 failed**, `cargo build --release --locked`: `19,587,072 B`, SHA-256 `783ADA0BA8CB731B63A1528F1D5E542334B42627CBC3A719D7F9DED07164B4AA`).

| ID | Severity | Location | Root Cause | Fix & Verification |
|---|---|---|---|---|
| **H1** | High | `align.rs` | Negative controls had 1 candidate vs 2 for real tasks (cardinality leak), and decoy ranking preferred foreign entities over same-entity sibling slots. | Enforced equal `2`-candidate closed choice cardinality across all tasks (marking both IDs as decoys on negative controls) and flipped decoy preference to same-entity sibling slots first. |
| **H2** | High | `align.rs` | Abstentions (`candidate_id: null`) incremented calibration `trials`, and `apply_responses` calibrated claims using the batch containing the claim itself. | Removed abstentions from `CalibrationTable::record` (denominator = accepted choices only) and applied leave-one-out (`trials.saturating_sub(1)`) in `apply_responses` so no claim counts as evidence for itself. |
| **H3** | High | `quotient.rs` | Removing the free-text `context` veto merged homonyms with completely disjoint disambiguation glosses (`US state` vs `country in the Caucasus`) at Cost-0. | Restored a targeted Cost-0 veto whenever two non-empty `context` strings in a merge group share zero content tokens, while preserving paraphrase merges (`marine propulsion` / `marine battery pack`). |
| **H4** | High | `quantity.rs`, `balance.rs` | Agreeing synonym flow legs (`F4`) collapsed distinct metric labels into a Cost-0 bridge based on interval overlap. | Tracked `merged_legs` on `Bridge` and attached a Cost-1 premise whenever a bridge merges 2+ synonym slots (suppressing multi-assumption combinations). |
| **M1** | Medium | `align.rs` | Masking left touching currency/percent/scale/parenthetical clues (`$▢`, `▢%`, `(▢)`, `▢ billion`), space-separated `▢ ▢ ▢` group counts, and spelled numerals (`twelve`, `삼십억`, `三十億`). | Collapsed consecutive whitespace-separated `▢` runs first, scrubbed touching currency/percent/scale/parenthetical clues, masked English spelled numerals to `▢`, and refused CJK/Korean spelled numerals (skipping unreleasable entries without failing the vault). |
| **M2** | Medium | `onto-cli/src/conserve.rs`, `main.rs` | `onto align --propose --json` emitted `decoy_ids` in the same default JSON as blind inputs. | Omitted `decoy_ids` from default `--propose` output; moved audit keys behind explicit `--audit-keys`. |
| **M3** | Medium | `expect.rs` | Comparative current-period sentences naming only a prior year (`Cargo reached 62 kg, up from 51 kg in 2023.`) were skipped as prior-only (`Silent`), and search only checked abbreviated quotient keys. | Marked sentences with more non-period numbers than prior-period tokens as `OutOfReach` instead of `Silent`, and included surface metric spellings in `query_terms`. |
| **M4** | Medium | `expect.rs` | Multi-year disagreements on the same `(speaker, entity, metric, counterparty)` series were counted as independent trials in `speaker_skew`. | Deduplicated trials per `(speaker, entity, metric, counterparty)` ignoring period. |
| **M5** | Medium | `expect.rs` | Attribution cue matched negated (`not driven by rate`) and multi-driver (`driven by rate and volume`) phrases. | Guarded attribution cue matches against preceding negations and adjacent conjunctions. |
| **M6** | Medium | `worlds.rs` | Unbounded `hitting_sets` and `cover` DP plans could blow up exponentially on adversarial inputs. | Added hard fail-closed caps (`MAX_DECISION_CONFLICTS = 256`, `MAX_COVER_PLANS = 512` returning `Stop::Limit`). |
| **M7** | Medium | `near.rs` | Clean single documents emitted quadratic `M(M-1)/2` `MetricSplit` items. | Restricted `MetricSplit` emission to pairs involving an open gap or disjoint source documents (`0` noise on clean single docs). |
