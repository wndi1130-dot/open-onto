# `open-onto` (`onto`) — v0.2 Finalized Technical Specification (Post 3-Way Review)

> **Date:** 2026-12-26 · **Path:** `.` · **License:** Apache-2.0 · **Min Rust:** 1.89 (`std::fs::File::lock`, `#![forbid(unsafe_code)]` across workspace; bundled SQLite C library via `rusqlite`).  
> **Review Panel Incorporated:** `Claude Opus 5.6 xhigh` · `Gemini 4 Carbon High (AIS)` · `Gemini 4 Neon Extra High (AIS)`.

## 1. Key Changes From v0.1 After 3-Way Paper & Reference Audit

| Area | v0.1 Draft | v0.2 Finalized (Post 3-Way Review) | Verified Basis |
|---|---|---|---|
| **Evidence & Self-Auth Guard** | `Observation`, `wiki/` path block only, agent auto-accept | `Basis::Reported \| Inference \| Assumption \| Hypothesis` + `Modality` + `speaker`; `Origin::AgentText` has `can_be_evidence() == false`; MCP proposals ALWAYS queue to inbox; separate `Check(Entails\|Partial\|NotEntailed)` | `arXiv:2607.29167` (Memory Provenance Laundering), `arXiv:2602.13855` (Coverage vs Soundness) |
| **LLM Extraction & Caching** | 2-stage JSON + verbatim quote copy + manual 64-tok padding | **1-stage line-oriented sentence-ID selection** (`C\|12-13\|asserted\|speaker\|text`, `Q\|k\|v`, `E\|name\|kind`, `L\|src\|family\|label\|dst`); Rust slices exact verbatim `Span`; `deepseek-flash` explicit `{"thinking":{"type":"disabled"}}` configurable via `onto.toml`; immutable static system prefix (no manual 64-tok padding) | `arXiv:2610.12056` (Structure Tax), `arXiv:2612.15725` (CoRefact), `arXiv:2502.10855` (Claimify), DeepSeek official docs |
| **Ledger ↔ SQLite Sync** | Unspecified mutable snapshots vs JSONL | 1 JSONL line = 1 `Batch` transaction (`fsync` commit point), dedicated `ledger/.lock` (`std::fs::File::lock` R/W), torn-tail salvage to `ledger/torn-<ts>.txt`, SQLite `applied_bytes` catch-up replay with 0 LLM calls | `arXiv:2606.06240` (TOKI), SQLite WAL / Rust 1.89 `File::lock` |
| **`t_known` & Cycles** | Simple `max` over `depends_on` | `support_sets: Vec<Vec<StatementId>>` (outer OR = `min`, inner AND = `max`), least fixed-point solver (`None` for unsupported cycles); dual strict (`retrieved_at`) vs loose (`published`) modes | `arXiv:2610.05732` (PACMI), `arXiv:2610.25123` (Tether) |
| **Wiki Ownership** | `<!-- onto:human:begin -->` + fragile auto-promotion | **Flipped ownership:** tool ONLY owns `<!-- onto:auto:begin id=... -->` ... `<!-- onto:auto:end -->`; everything outside is human-owned & backed up as `Event::HumanText`! Code-fence aware parser; if human edits inside an auto block, move edited copy outside + queue inbox notice; Windows same-dir tmp+rename with retry | `agent-wiki-core#183`, `arXiv:2608.28643` (CLAIMWRITER), `arXiv:2612.21949` (WriTrace) |
| **Search & CJK Indexing** | Statements-only CJK 2-gram + static PPR | Index **BOTH raw source sentences AND statements** (`WiCER arXiv:2605.07068`); NFC normalization + script-boundary splitting + CJK 2-gram + trailing 1-char (`기준금리` → `기준 준금 금리 리`) + always double-quoted FTS5 queries + entity alias expansion; 1-hop entity-neighbor boost with hub degree damping `1/sqrt(deg)` (full iterative PPR deferred per `CatRAG 2602.01965` & `2612.35738`) | `arXiv:2605.07068` (WiCER), `arXiv:2607.26497`, `arXiv:2602.01965` (CatRAG), `curio-rss#345` |
| **Zero Domain Bias** | 5-mode Rust enum, supply-chain `Link.pred` + `sign`, comparison-heavy `Inquiry` | **TOML Lenses (`lenses/*.toml`)**, open `Entity.kind: String`, 8 universal `LinkFamily` (`IsA, PartOf, Causes, DependsOn, Precedes, Contrasts, Analogous, Related`) + free `label`, universal `Item(slot)` + granular `Inquiry` events, interval-valued What-If (`RankRange`, `Unknown` = `[0,1]`), zero-key Wikipedia `Search` default, **8-domain anti-bias test suite** (contest, macro/rates, AI, history, math, sourdough baking, music theory, health)! | `VerbaOnto arXiv:2612.09365`, `arXiv:2611.04473`, `arXiv:2610.10265` |
| **Crates & Sync Boundary** | Mixed async/sync, `htmd` alone, undecided MCP | **100% synchronous** `onto-core`, `onto-ingest` (`ureq 3`, `dom_smoothie` Readability+Markdown, SSRF private-IP/localhost/`file://` block), `onto-llm` (`ureq 3` OpenAI-compatible + `MockLlm`), `onto-cli` (`clap`, lightweight stdio JSON-RPC 2.0 MCP supporting BOTH legacy `initialize` AND `2026-07-28` `server/discover`, stderr-only logging). Zero GPL/AGPL code copied. | `dom_smoothie`, `rusqlite 0.43` (`bundled`), `ureq 3`, MCP `2026-07-28` spec |

## 2. Parallel DeepSeek 1214 Swarm Build Lanes (Zero Interface Drift)

- **Phase 0 (Lead Freeze — Read-Only for Swarm):** `Cargo.toml`, `crates/onto-core/src/{model.rs, ports.rs}`, `lenses/*.toml`, compiled clean with `cargo check`.
- **Phase 1 (Parallel DeepSeek 1214 Swarm — Disjoint Files):**
  - Lane A: `crates/onto-core/src/{text.rs, extract.rs}` (NFC/LF normalize, sentence splitter, quote finder, CJK 2-gram + script-boundary indexer & safe quoted FTS5 compiler, CoRefact/line-oriented parser)
  - Lane B: `crates/onto-core/src/{state.rs, score.rs}` (event fold, reversible Union-Find Identity with distinct clash guard, AND/OR least-fixed-point `knowable_at`, self-auth-proof `admit`, `diff`, interval What-If `rank` + constraint pruning)
  - Lane C: `crates/onto-core/src/store.rs` (dedicated `ledger/.lock` via `File::lock`, atomic `Batch` append + `sync_data`, torn-tail salvage, SQLite WAL + FTS5 catch-up replay indexing BOTH source sentences and statements + entity aliases + hub-damped neighbor boost)
  - Lane D: `crates/onto-core/src/wiki.rs` (code-fence-aware `<!-- onto:auto:begin/end -->` reader/renderer, `HumanText` skeleton backup, preservation of user edits inside auto blocks, safe Windows filenames, same-dir atomic write + retry, structural linter)
  - Lane E: `crates/onto-ingest/src/lib.rs` (SSRF-safe sync HTTP `ureq` fetcher, size cap, redirects check, `dom_smoothie` Markdown extraction + local file/stdin reader, zero-key MediaWiki/Wikipedia `Search` provider)
  - Lane F: `crates/onto-llm/src/lib.rs` (sync OpenAI-compatible BYOK client with configurable `extra_body` e.g. DeepSeek non-thinking, hard USD budget cap, CoRefact-style table+prose extraction prompt, `MockLlm` deterministic test provider)
- **Phase 2 (Assembly & End-to-End Integration):**
  - Lane G: `crates/onto-cli/src/{main.rs, mcp.rs}` (full CLI: `ask`, `add`, `note`, `search`, `show`, `inbox`, `sync`, `whatif`, `verify`, `doctor`, `mcp` + dual-protocol stdio JSON-RPC 2.0 MCP supporting `initialize` & `server/discover`) + 8-domain anti-bias E2E test suite!

## 3. Surpassing Spearhead RLVR Without Inheriting Its Bias (`onto-core::verify`)

Spearhead v2.1's deterministic RLVR verifier (`spearhead_verify`) was a major leap over unconstrained LLM prose, but carries **6 structural biases** that fail on domain-agnostic inquiry:

1. **Startup/VC Worldview Hardcoding:** Forces `friction_ledger`, `zombie_3yr >= 1`, `corpse_autopsies >= 2`, `incumbent_named`, `piggyback_host_action`, `deleted_steps >= 1`, `10x End-State Monopoly`, and `fermi_model (KRW/yr)` into the verifier itself — meaningless for math, history, science, baking, music theory, or personal learning.
2. **Goodhart / Checkbox-Gate Gaming:** Binary pass/fail rules (`overall_pass: true`, `corpses >= 2`, `Assumed <= 2`) incentivize LLMs to fabricate shallow corpses, manufacture fake contrarianism, or mislabel unknowns as `Cited` to flip the gate green.
3. **Contrarian Extremism Bias:** Rejecting consensus without `expert_mockery_reason` (`ConsensusSlop`) and banning abstract vocabulary penalizes well-grounded science, clinical safety, and architectural foundations.
4. **Coverage-Only Span Illusion (`arXiv:2602.13855`):** Checking `verbatim_span` (>=25 chars with a digit) verifies substring *coverage*, not *soundness* (negation truncation, forecast-as-fact, and hearsay flattening still pass).
5. **No Epistemic Time, Absence, or Interval Rank Propagation:** No `AND=max / OR=min` `knowable_at` hindsight-leakage guard, no `SearchRun` absence calculus, no `Unknown = [0,1]` multi-option interval rank propagation (Spearhead requires worst-case Fermi ratio bounds per candidate rather than cross-option unknown intervals).
6. **Zero Real-World Calibration Loop:** Once `overall_pass: true`, Spearhead never tracks whether predictions turned out right or wrong over time.

**`open-onto`'s 6-Axis Domain-Agnostic Epistemic Verifier (`onto-core::verify` + `onto verify`)** replaces biased binary business gates with non-gameable, continuous epistemic diagnostics over pure `State`:

1. **Coverage vs. Soundness Separation:** Reports exact byte-span coverage separately from independent `Check(Entails | Partial | NotEntailed)` soundness and flags `Origin::AgentText` self-certification attempts.
2. **Independence & Anti-Echo Diversity:** Computes effective independent source/host support per inquiry, detecting **Single-Source Echo Clusters** and **Circular / Ungrounded Support** (`knowable_strict == None` in the least fixed-point lattice).
3. **Temporal Causality Hygiene:** Checks `Causes` / `Precedes` links against derived `knowable_strict` / `knowable_loose` timestamps (`t(src) <= t(dst)`) to flag hindsight leakage and backdated model inferences.
4. **Honest Uncertainty & Interval VOI (Anti-Goodhart):** Preserves `Unknown` cells as `[0, 1]` intervals with pairwise score-difference bounds (including multi-criterion scale shifts and unknown hard constraints), ranks unknowns by rank-swing and weight-impact (`top_voi_unknowns`), and audits `Modality` (`Asserted` vs `Forecast`/`Opinion`/`Unclear`) & `SearchRun` coverage!
5. **Neutral Contestation & Anti-Premature-Convergence:** Reports `Contested` claims neutrally (never requiring fake "expert mockery"), checks whether any counter-search `SearchRun` was logged, and flags `Accepted` options whose `RankRange` still overlaps rival options.
6. **Empirical Real-World Calibration (`Verdict` Track Record):** Aggregates historical `Verdict` outcomes (`Correct`/`Wrong`/`Partial`/`Obsolete`/`Unverifiable`) by `Actor` and `Basis` for closed-loop real-world accuracy tracking.

Optional startup-wedge lenses (`lenses/opportunity.toml`) remain purely opt-in TOML data — never hardcoded into the core verifier.
