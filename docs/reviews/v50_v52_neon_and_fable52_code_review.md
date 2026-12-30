# `open-onto v5.0 + v5.2` Independent Cross-Vendor Adversarial Code Reviews

Before shipping `open-onto v5.0` (Wave A + Wave B + Wave C + upgraded `vantage.rs`) and the unified `v5.2` Super-Kernel (`onto_core::kernel` `P1–P9`), the complete repository was independently audited by two distinct frontier model families:

1. **Gemini 4 Neon (`xhigh`)** — Reviewed full architecture diff, `v5.0` Wave A/B/C modules, `v5.2` Super-Kernel (`rat`, `farkas_repair`, `sheaf_h1`, `evalue_align`, `dream_lib/storage/store`), `Owners::norm_texts` caching, crate lock, and MCP toolset.
2. **Claude Fable 5.2 (`xhigh`)** — Directly inspected all 83 source/test files across `crates/onto-core`, `crates/onto-cli`, `crates/onto-ingest`, and `crates/onto-llm`.

---

## 1. `v5.2` Super-Kernel (`onto_core::kernel` `P1–P9`) Verdict

- **Gemini 4 Neon (`xhigh`):** **0 BLOCKERs** across `kernel/rat.rs`, `farkas_repair.rs`, `sheaf_h1.rs`, `evalue_align.rs`, `dm_decomp.rs`, `origin_mus.rs`, `zonotope_pi.rs`, `tropical.rs`, `kr_en_struct.rs`, and `dream_lib/storage/store.rs`.
- **Claude Fable 5.2 (`xhigh`):** **0 BLOCKERs** in exact checked rational arithmetic (`i128/i128`) and `GoldenStore`.
- **Hardening applied from suggestions (`S1`, `S2`):**
  - `kernel/dream_lib/storage/store.rs`: Added `MAX_BYTES` check in `publish()`, orphan `.golden.*.tmp` sweep under lock in `commit_atomic()`, and ASCII `"verify"` token in `Scratch::new`.
  - `kernel/origin_mus/origins.rs`: Moved `#[cfg(test)] mod tests;` to the bottom of the file so production-code literal guards (`v1.rs`, `v20_lens.rs`) scan 100% of production code.

---

## 2. `v5.0` Wave A/B/C Blockers Identified & Resolved (`7/7`)

| # | Reviewer | File / Symbol | Confirmed Defect | Verified Fix & Regression Guard |
|---|---|---|---|---|
| **B1** | Neon xhigh | `ledger.rs` (`Owners::same_owner`) | Loose prefix/root matching could conflate sibling parenthesized qualifiers (`Plant (North)` vs `Plant (South)`). | Replaced with `O(E+I+L)` precomputed `forbidden` pairs (`DistinctFrom`, `PartOf`, `IsA`, `Contrasts`, `PartOf` siblings, `ext_id` clashes) + exact normalized name / unique uppercase code linking with document co-print witness. Also cut 56-doc `balance_ms` `9.8×` (`528.7 ms → 53.9 ms`). |
| **B2** | Neon xhigh | `role.rs` (`bind_with_parents`) | `RecordKey::occurrence` blocked cross-quote corroboration of the same role across distinct sentences. | Added `same_role()` ignoring `occurrence` + bounded non-adjacent-digit matching while preserving `!keys(fields[0], &[]).is_empty()` guard against child voucher masking. Added 2-quote corroboration regression test. |
| **B3** | Neon xhigh | `ledger.rs` (`listing()`) | Prose punctuation and `"less than"` could bleed across range/deduction tokens. | Rewrote `listing()` with delimiter tokenization (`,`, `;`, `(`, `)`, `/`), adjacency-bound `through`/`to`/`less`/`minus`/`deduct` reset across punctuation, rejecting `"less than"`. Added 4 counterexample regression tests. |
| **B4** | Neon xhigh | `vantage.rs` (`intervals_overlap`, `num_tok`) | `.max(1.0)` tolerance floor collapsed sub-unit/nanoscale intervals; raw `x.num_tok == y.num_tok` could mismatch unit-scaled values. | Replaced floor with relative `1e-12 * scale`, removed `num_tok` shortcut, switched to exact `BoxQ::meet` + `effective_unit` (`ppm`/`ppb`/count-unit bucketing), same-period/CY-FY guard on `both_named_basis`, draft-independent `best` pair selection (`h7` monotonicity), and zeroed `tokens_used` when silent. Added nanoscale regression test. |
| **B5** | Neon xhigh | `align.rs` (`Trial::closed`) | `None` or `BoxQ::meet` error failed open instead of closed; unguarded nomination push & `.unwrap()` in `suffix_pairs`. | Made `Trial::closed()` fail-closed (`Err(())`), guarded `nominations.push` with `task.is_real()`, removed `.unwrap()`. |
| **B6** | Neon xhigh | `ledger.rs` (`cross_check`) | Could bridge incomparable `Stock` vs `Flow` kinds or mismatched `net_of` qualifiers without an explicit subtraction law. | Enforced strict `cand.k.kind == k.kind`, exact `net_of` preference, and unique subtraction-law proof before bridging empty/non-empty `net_of`. |
| **B7** | Fable 5.2 xhigh | `onto-cli/src/main.rs` (`cmd_doctor`) | Opening read-only prevented `cmd_doctor` from executing `salvage_torn_tail()` on a torn ledger tail. | Restored `store_or_die(dir)` in `cmd_doctor` while keeping all inspection commands (`conserve`, `vantage`, `align`, `world`, `verify`, `inbox`) strictly read-only zero-write (`ro_zero_write = true`). Also hardened `conserve::world_inputs` with `symlink_metadata().is_file()`, 64 MiB cap, and case-insensitive SHA-256 verification (`S11`). |

---

## 3. Post-Fix Verification & `v5.2-cli` Follow-Up Review (`5/5` BLOCKERs Resolved)

- After resolving all 7 `v5.0` blockers (`r10`), `cargo fmt --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, and the full workspace test suite passed with `0` warnings and `0` failures, and the exact `Cargo.toml` `fat LTO` release binary passed all `V1–V10` verification gates (`G3 = 0/148`, `G4 = 0/54`, `LedgerScale-v2 = 19/19`, `WorldCode-3D = 34/40`, `56doc conserve = 344.71 ms`).
- The subsequent `v5.2-cli` bridge (`crates/onto-core/src/kernel/bridge.rs`, `onto world solve`, and MCP `onto_sim { action: "world", mode: "solve" }`) underwent an independent `Gemini 4 Neon xhigh` adversarial review that verified all 4 structural invariants (`#![forbid(unsafe_code)]`, 8 MCP tools, 0 domain literals, strictly read-only zero-write) and identified **5 mathematical soundness BLOCKERs**, all resolved with regression tests (`r12`):
  1. **Nonlinear/lagged/unresolved-guard drop soundness:** Dropping `Op::Product`/`Quotient`/`Lag` or absent `Op::Select` guards now sets `has_partial = true` so `solve_world` never emits `"consistent"` or `"empty"` on incomplete linearizations.
  2. **CNF origin provenance in `origin_mus`:** Modeled statement-level corroboration as logical OR (`Why::Any`) and distinct required licensing statements as logical AND (`Why::All`) so corroborated facts produce true minimal cores and valid omission witnesses.
  3. **Stance filtering & per-observation attribution:** Filtered `ev.stance == Stance::Supports`, canonicalized all leaf/premise origins through `causal::canonical_sources`, and matched `Op::Observe` by exact measurement ID / bounds rather than merging unrelated leaves on the same variable.
  4. **Tropical multi-origin preservation:** Keyed tropical document IDs by full sorted origin sets and omitted synthetic `"background"` strings on background axioms.
  5. **Subset soundness & scaled normalization in `sheaf_h1` / `tropical`:** Normalized scaled 1-term and 2-term difference rows, anchored unary equalities in `sheaf_h1`, tracked `dropped_rows`, and emitted `"subset_consistent"` / `"subset_feasible"` whenever any component row was outside the solver's fragment. Also included interval-observed variables as structural sensor pins in `dm_decomp` so `blind_spots` / `recommended_sensors` report only unmeasured variables.
