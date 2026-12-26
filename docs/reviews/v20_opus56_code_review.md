# open-onto v2.0.0 — Independent Read-Only Adversarial Code Review (Opus 5.6)

- **Reviewer:** Claude Opus 5.6 (independent read-only adversarial code review)
- **Scope:** `git diff 741eba5..HEAD` + all new `v2.0` modules (`hyper.rs`, `sheaf.rs`, `scale.rs`, `dynamics.rs`, `manifold.rs`, `export_html.rs`, `assets/explorer.*`, `lenses/*.toml`, `.github/workflows/ci.yml`)
- **Initial Verdict:** **BLOCK** (0 Critical, 6 High `H1–H6`, 15 Medium, 6 Low) — all High blockers (`H1–H6`) and core Medium/Low items resolved in the subsequent verification pass below.

---

## Original Opus 5.6 Report (Verbatim)

### Critical
None found.

### High
1. **H1. `--public` leaks private notes.** `crates/onto-cli/src/export_html.rs:187-265, 527-547`
   - Cause: The `HumanNote`/`AgentText` filter (`:154-173`) covers only the ledger and graph. Alerts, quotes, crux cards, what-if and signposts use the unfiltered state, and `commands.rs:646-660` passes that state straight in.
   - Scenario: Two human notes linked by `Contradicts` embed both note texts as `reading_a` and `reading_b` (`crux.rs:127-128`).
   - Fix: Build one redacted `State` before any computation. Test with conflicting private notes.
2. **H2. `M|` can store wrong values as verified measurements.** `crates/onto-core/src/extract.rs:687-719`
   - Partial parse: `1억 5,000만원` stored as 50,000,000 KRW; `$10 mln` stored as 10 USD.
   - Wrong text checked: accepts literals appearing only in the LLM-written claim (e.g., `$815B` over `$815M` quote).
   - No boundaries: substring match allows `5%` against `15%`.
   - Fix: Check quote only with token boundaries, require full-literal span coverage, support 조/억/만 chains.
3. **H3. `audit-draft` confirms numbers for the wrong subject.** `crates/onto-core/src/view.rs:921-930`, `tokens` at `:125-130`
   - Cause: Single shared stopword or numeric token (`was`, `815m`) counts as subject overlap.
   - Fix: Exclude numeric tokens and stopwords; require substantive entity/metric/subject overlap.
4. **H4. Entities of different kinds still merge.** `crates/onto-core/src/extract.rs:1056-1088`
   - Cause: The `concept`-with-context exception bypasses `KindMatch::Different`.
   - Fix: Remove the cross-kind exception so distinct kinds never auto-merge.
5. **H5. The HTML What-If lab can show a different winner than Rust.** `export_html.rs:713-716`, `assets/explorer.js:20-65`
   - Cause: Drops `is_rating` flag (`(v-1)/4`), formula cells become unknown, partial/unknown hard constraints don't widen worst rank, equal `LowerBetter` scores 1 instead of 0.
   - Fix: Export resolved cells + `is_rating`, port exact Rust `score::rank_with_weights` rules, add parity tests for all 4 cases.
6. **H6. CSP blocks the whole workbench after a CRLF checkout (non-blocking).** `export_html.rs:722-737`
   - Cause: Raw `include_str!` hashes differ from browser LF-normalized inline hashes on Windows CRLF checkouts.
   - Fix: Normalize to LF before hashing and embedding, and add `.gitattributes` `eol=lf` for assets.

### Medium
- `commands.rs:264-291, 313` & `extract.rs:577-593`: Don't queue events that fail `check_event` in truncated windows; count unique inputs in `HyperLink`.
- `lens.rs:156-176`, `scale.rs:17`: Wire `StockFlowConsistent` accurately or return `Unknown` when no stock-flow anchors exist.
- `extract.rs:179-217`: Remove hardcoded domain host literals (`bis.org`, etc.), use whole-word matching (`non-randomized` != `Randomized`).
- `horizon.rs:154-165, 366`: Scale rounding half-digit by multiplier (`$3.1B` vs `$3.14B`); use `Measurement.period`.
- `view.rs:737-775, 837-848`: Word-boundary estimate markers (`est`/`약`), decimal-aware clause split, convert `%` operands in arithmetic checks.
- `extract.rs:600-636`: Emit `BadLine` when conditional `HyperLink` clauses fail to resolve.
- `hyper.rs:314-324`: Count only `Cause`/`Agent` toward `AllOf`/`AtLeast` gates (not `Inhibitor`).
- `sheaf.rs:404-413, 237-246`: Guard pruning and relation-family separation in holonomy checks.
- `dynamics.rs:111-127, 200-203`: Include `HyperLink`s in causal DAG construction.
- `lens.rs:180, 238`: Scope formulas and expectations to the active inquiry.
- `manifold.rs:427`: Perfectly separating signpost tests should not score `0.0`.
- `export_html.rs:290, 635`: Require `Asserted` + `Grounded` for `verified` badge; use `signal` for local folder rows.
- `g3.rs:52-65`: Return error on unknown inquiry in `audit`/`tornado`/`signposts`.

### Low
- `scale.rs:352, 433-552`: `powf` for large fan-out; avoid junction loops & relative path collisions in `audit_local_files`.
- `export_html.rs:730-735`: Single-pass template substitution so literal `__ONTO_JS__` cannot corrupt JSON.
- `ci.yml`: Trigger on `main` and `master`, add `--locked` to tests.

### Verified Clean by Opus 5.6
- `#![forbid(unsafe_code)]` in every crate root and `build.rs`; zero new external crates; zero non-test `.unwrap()`/`.expect()`.
- Ledger replay/write validation split and schema 6 single shared projection path clean.
- JSON script escaping sound; zero `innerHTML`; zero external URLs.
- MCP `g3` exposes exactly 8 tools and `onto_propose` always queues.
- Lens `Unknown` maps cleanly to `Info`.

---

## Resolution & Verification Log (Post-Review Fix Pass)

All six High findings (`H1–H6`) plus the reported Medium/Low integrity findings were fixed and verified on `onto 2.0.0`:

| ID | Resolution | Regression Verification |
|---|---|---|
| `H1` | Added `redact_public_state` in `crates/onto-cli/src/export_html.rs` to strip `HumanNote`/`AgentText` sources, statements, conflicts, links, hyperlinks, measurements, frames, pending queue, episodes, and speakers before any alert/crux/what-if/signpost computation. | `opus56_h1_public_export_redacts_conflicting_human_notes_from_crux_and_alerts` PASS |
| `H2` | Added full compound Korean currency chain parsing (`1억 5,000만원`, `3조 2,000억 5,000만원`) and `mln`/`bln` in `units.rs`; restricted `M|` verification in `extract.rs` to cited source quotes only, with token boundaries and full-literal span coverage. | `opus56_h2_measurement_quote_only_boundaries_and_korean_compound_chains` PASS |
| `H3` | Added stopword + numeric-token exclusion (`subject_tokens`) and span-based confirmation in `view.rs`; added word-boundary estimate markers (`est`, `약`), decimal-aware sentence splitting, and `%`-aware inline arithmetic checks. | `opus56_h3_audit_draft_blocks_stopword_wrong_subject_confirmation_and_pct_math` PASS |
| `H4` | Removed the `concept`-with-context cross-kind bypass in `extract.rs::link_existing_entities` so distinct entity kinds never auto-merge. | `opus56_h4_concept_with_context_never_merges_into_different_kind` PASS |
| `H5` | Exported `sim::resolved_cells` and `is_rating` in `export_html.rs`; ported full Rust `score::rank_with_weights` rules (ratings, formulas, equal `LowerBetter`, unknown/partial hard constraints, pairwise scale-shift bounds) into `assets/explorer.js`. | `opus56_h5_h6_js_whatif_parity_ratings_formulas_constraints_and_single_pass_template` PASS (`< 1e-9` in Node.js) |
| `H6` | Normalized `\r\n` to `\n` before SHA-256 CSP hashing & embedding, switched template substitution to single-pass scanning, and added `.gitattributes` `eol=lf` for `crates/onto-cli/assets/*`. | `exported_html_csp_sha256_hashes_match_embedded_style_and_script_exactly` + `opus56_h5_h6_...` PASS |
| Medium/Low | Removed hardcoded domain host literals in `extract.rs::infer_frame` + guarded `non-randomized`; prevented invalid events from queuing in truncated windows (`commands.rs`); excluded `Inhibitor` from `HyperCsr` input gates (`hyper.rs`); lifted `HyperLink`s into `dynamics.rs`; scaled rounding intervals by multiplier + used `Measurement.kind` dates + capped large conflict buckets (`horizon.rs`); scoped inquiry checks (`lens.rs`, `g3.rs`); used `powf`, symlink skip, and relative path labels (`scale.rs`); fixed perfectly separating Chernoff score (`manifold.rs`); required `Asserted` + `Grounded` for `verified` badges (`export_html.rs`); triggered CI on `main`/`master` with `--locked` (`.github/workflows/ci.yml`). | `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, **281 passed / 0 failed**, release `onto.exe` (14.70 MiB) PASS |

