# Chief Builder Order — `open-onto` v1.0 ("Wide-Aperture Eye-Opening World-Ontology + Blazing-Fast Local Engine")

## [GOAL]
Evolve `.` from `v0.1.0` (`099bae3`, 145 passing tests) into **`open-onto v1.0`** — an ultra-fast, single-binary, domain-agnostic Rust World-Ontology, Proactive Discovery, and Honest Epistemic Engine that:
1. **Opens the model's eyes wider instead of caging it (Hemisphere 1 — Wide-Aperture Explorer):** Breaks lexical keyword tunnel vision via de-nouned relational motif hashing + cross-domain bisociation (`motif_sim * (1 - lexical_jaccard)`), negative-space / weak-signal / counterfactual `Reading A vs Reading B` horizon radar, single-call `<10 ms` 3-scale Semantic Zoom (`Macro Panorama ↔ Meso Matrix ↔ Micro Verbatim Spans`), and two-phase **Diverge-Then-Tag** ideation (`Verbalized Sampling` + `CVT-MAP-Elites` Spark Island Archive + Non-Blocking Epistemic Tagging Lattice `[Spark]` → `[Signal]` → `[Contested]` → `[Grounded]` — NEVER suppressing unverified wild sparks at generation time!).
2. **Feels instantaneous during interactive use (Speed-First Core):** Eliminates the v0.1 bottlenecks measured in `docs/benchmarks/v01_empirical_baseline.md` (`N=5,000` warm `search` `357 ms` → `< 45 ms` CLI / `< 15 ms` in-process; `single_note_write` `1,502 ms` → `< 80 ms` CLI / `< 25 ms` in-process; `< 15 ms` pure-Rust `motif`/`bisociate`/`horizon`/`zoom`; thinking-OFF parallel-friendly chunked extraction).
3. **Acts as a Silent Honest Compass capable of superseding Spearhead v2.1 without inheriting its startup/contrarian bias (Hemisphere 2 — Honest Grounding):** Domain-agnostic dimensional + Moore interval math (`units`), polarity + independent source-cluster causal chains + symmetric `SearchIntent::Counter` (`causal`), blinded automated entailment check (`entail`), pre-registered `Forecast` + Brier calibration (`calib`), lightweight `scenarios/*.toml` named `whatif` (`scenario`), working TOML Lenses v2 with opt-in `--lens-strict`, and zero self-certification (`Origin::AgentText.can_be_evidence() == false`).

## [PRIMARY REFERENCES IN REPO — READ BEFORE CODING]
Use these exact repo files as your design & contract baseline (reconciling Fable's Rule-0 Rust types with Opus's security/anti-bloat cuts and Tracks 04–07 eye-opening mechanisms):
1. `docs/design/CONTRACT_v1.0_fable.rs` — **Rule 0** type/event compatibility contract (read first!).
2. `docs/design/DESIGN_SPEC_v1.0_fable.md` — Detailed module layout, `Store` incremental index, `extract` 2-pass, `Lens v2`.
3. `docs/design/ADVERSARIAL_AND_BENCHMARK_v1.0_opus56.md` — Security threat model (vault `onto.toml` API-key exfiltration block!), FTS5 OR fix, Core↔Lens `B1..B13` hard CI boundaries, minimal `scenarios/*.toml`, anti-hub G1..G7, Bench 1–6 criteria.
4. `docs/benchmarks/v01_empirical_baseline.md` — Measured v0.1 numbers & defects (`N=5,000` 1,502ms write / 357ms search, 4-field `L|` 50% drop, reasoning-token truncation, Windows MCP UTF-8 BOM).
5. `docs/research/04_analogical_abductive_bisociation.md`, `05_quality_diversity_openended_discovery.md`, `06_active_inference_negative_space_weak_signals.md`, `07_sensemaking_multiscale_zoom_mixed_initiative.md` — Eye-opening mechanisms (`motif`, `bisociate`, `horizon`, `zoom`, `CVT-MAP-Elites` Spark Islands, non-blocking soft tagging, `Silent Completion` Reading A vs B, `When Absence Is Evidence`).

## [HARD BOUNDARIES — NON-NEGOTIABLE]
1. **Zero `unsafe` & Offline Dependencies:** Keep `#![forbid(unsafe_code)]` across every crate, 100% synchronous Rust 2024, zero external daemons, and **DO NOT add any new crates to `Cargo.toml` that are not already in `Cargo.lock`** (sandbox has no network access).
2. **Rule 0 (100% v0.1 Test & Ledger Compatibility):** Do NOT add fields to existing v0.1 public structs (`Source`, `Statement`, `Verdict`, `Prose`, `InquiryOpen`, `LlmConfig`, `LlmReply`) that existing tests construct with exhaustive struct literals! Put ALL new data into new `Event` variants, `State` default fields, or new enum variants (`Standing::Superseded`, `CellValue::Measure`, etc.). ALL 145 existing tests MUST continue to compile and pass untouched! (Also keep default MCP `tools/list` at 7 tools for existing tests; expose expanded v1 tools via `onto mcp --toolset v1`).
3. **Security Hard Gate (Opus 5.6 A8/A20):** Vault-local `onto.toml` MUST NEVER configure `llm.base_url` or `llm.api_key_env` (prevents API key exfiltration when opening an untrusted repo!). Load LLM endpoints & keys ONLY from user-global config (`%APPDATA%\open-onto\config.toml` on Windows / `~/.config/open-onto/config.toml` on Unix) or explicit env vars (`ONTO_LLM_BASE_URL`, `ONTO_LLM_MODEL`, `ONTO_LLM_API_KEY`, `DEEPSEEK_API_KEY`, `OPENAI_API_KEY`, `ONTO_LLM_EXTRA_BODY`). Never print or log API keys.
4. **Core ↔ Lens Hard CI Boundary (`B1..B13`):**
   - ZERO startup/business vocabulary (`startup`, `revenue`, `customer`, `moat`, `competitor`, `wedge`, `창업`, `매출`, `고객`, `해자`) in `crates/onto-core/src/**` (excluding tests).
   - Lenses are pure TOML data; lenses NEVER alter Core `State`, admission, `score::rank()`, or calibration (prove via byte-identical test across all 5 lenses + no lens!).
   - `Origin::AgentText.can_be_evidence() == false` ALWAYS; expand copy-paste laundering detection (`verify.rs`) across ALL origins (`File`, `HumanNote`, `Web`, plus lens prompt text) and wire `Event::Prose` emission in `sync`!
5. **Eye-Opening Zero-Cage Principle (Crucial!):**
   - NEVER suppress or drop bold/unverified ideas in `discover`, `motif`, `bisociate`, `horizon`, `diverge`, or `refract` just because they lack 2 verified sources! Instead, tag EVERY spark/finding honestly on the **Non-Blocking Epistemic Lattice**: `Spark` (`[⚡]`, unverified leap) · `Signal` (`[🔎]`, partial grounding/motif) · `Contested` (`[⚖️]`, Reading A vs B / counter-evidence) · `Grounded` (`[✓]`, primary span + `Check(Entails)`).
   - `Event::Queued` + `Origin::AgentText` protects the truth ledger without stifling perception or creativity!

## [CORE ALGORITHMS & MODULES TO IMPLEMENT / OPTIMIZE]

### A. Speed & Storage Hot Path (`onto-core/src/store.rs`, `text.rs`, `retrieve.rs`)
1. **Zero-Fold Read Path + Incremental `append_fast`:**
   - Single SQLite connection per operation (`PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL;` on the rebuildable `.onto/index.sqlite`; keep `sync_data()` on `ledger/events.jsonl`!).
   - Store `(applied_bytes, tail_sha256, schema_version)` in SQLite `meta`. On read-only paths (`open_existing`, `search`, `zoom`), if ledger length & tail hash match, **DO NOT fold `events.jsonl` at all** — serve straight from SQLite!
   - Replace the $O(N^2)$ `state.links.values().filter(...)` in `populate()` with an $O(N)$ index, AND implement true incremental tail catch-up (`applied_bytes..len`) updating FTS5 + graph tables in ONE SQLite transaction (using exact FTS5 external-content delete semantics when updating rows).
   - Prove **row-for-row equivalence** between incremental indexing and `rebuild_index()` over a randomized 500-event sequence test!
   - Fix `text::compile_query()` from implicit FTS5 `AND` to **OR + BM25** (with exact-phrase bonus) so natural-language queries actually return hits; add `--timing` flag printing stage-by-stage ms breakdown!
2. **Bipartite CSR Personalized PageRank (`HippoRAG 2`) + RRF (`onto-core/src/retrieve.rs`):**
   - Pure-Rust CSR graph over `Sentence ↔ Statement ↔ Entity` (`d = 0.5`, `w_p = 0.05`, node specificity `s_i = 1 / max(1, |P_i|)`, 12 iterations with dangling-node mass returned to restart vector, `alive[]` bitmask + `root[]` Union-Find canonicalization).
   - Fuse BM25 + PPR via Reciprocal Rank Fusion (`k = 60`). Expose via `--ppr` flag in `onto search` and `onto zoom`, and benchmark BM25 vs 1-hop vs Bipartite PPR on a real multi-hop test suite!

### B. Real-World Ingestion, Extraction & Ergonomics (`extract.rs`, `onto-ingest`, `onto-llm`, `onto-cli`)
1. **2-Pass Flexible Extraction (`extract.rs`):**
   - Accept BOTH 4-field `L|<src>|<family>|<dst>` (defaulting `label = family`) AND 5-field `L|<src>|<family>|<label>|<dst>`.
   - 2-pass parser: resolve `E|` declarations across the full reply before linking `L|` (preserving `kind` & `context` even when `L|` precedes `E|`, auto-creating minimal entity only when genuinely undeclared).
   - Claimify ambiguity-abstention instruction + 1 concrete 4-field example in `EXTRACTION_SYSTEM_PROMPT`.
2. **Chunked Thinking-OFF Extraction & Secure Multi-Provider Config (`onto-llm`, `onto-cli`):**
   - Implement adaptive **18-sentence sliding-window chunking (2-sentence overlap)** with `max_output_tokens >= 4096` floor, thinking-OFF `extra_body` (`{"thinking":{"type":"disabled"}}` default for DeepSeek), reasoning-token & truncation (`finish_reason == "length"`) detection + `LlmRun` logging + cross-chunk entity canonicalization!
   - User-global LLM config loader (`%APPDATA%\open-onto\config.toml` / `~/.config/open-onto/config.toml`) + env overrides (`ONTO_LLM_*`, `DEEPSEEK_*`, `OPENAI_*`); vault `onto.toml` only reads non-credential settings (`http`, `max_budget_usd`, default `lens`), explicitly rejecting/ignoring vault `base_url` and `api_key_env`!
3. **Binary Rejection + `--published` + Pre-1900 Dates + CLI/MCP Ergonomics:**
   - Reject binary PDF/HWP/PNG/ZIP files cleanly with actionable message (`onto add file.pdf --text extracted.txt` storing raw binary SHA-256 + clean UTF-8 text!).
   - Support `--published <YYYY[-MM[-DD]]>` on `add`/`note` and HTML meta-date extraction; extend `PartialDate` to `-9999..=9999` + `to_start_ts()`.
   - Strip leading UTF-8 BOM (`\u{FEFF}`) on MCP stdin (`mcp.rs`); wire `onto_propose`'s `inquiry` arg; add `init [PATH]`, global `--json`, `merge`, `challenge`, `supersede`, `forecast` CLI commands!

### C. Hemisphere 1 — Wide-Aperture Eye-Opening Modules (`motif.rs`, `bisociate`, `horizon.rs`, `discover.rs`, `zoom`, `diverge`/`refract`/`propose`)
1. **`onto-core::motif` (`< 10 ms` pure Rust — Anti-Keyword-Bias Cross-Domain Engine):**
   - De-noun entity/claim subgraphs into 1–2 hop Weisfeiler-Lehman relational motif hashes over `(LinkFamily, Polarity, ConstraintRole)`.
   - Score cross-inquiry / cross-cluster structural analogies by **`motif_sim * (1.0 - lexical_jaccard)`** so high structural isomorphism with ZERO overlapping keywords rises to the top!
   - Command: `onto motif [--inquiry <ID>]` / `onto bridges` + MCP `onto_bridges`.
2. **`onto-core::horizon` (`< 15 ms` pure Rust — Peripheral Vision, Negative Space & Counterfactual Flips):**
   - **Negative-Space Radar:** Separates unsearched silence from searched emptiness (`SearchReceipt`), flags `AtLeast`/`AtMost` unknowns, zero-contrast echo hubs, and empty lens angles.
   - **Weak-Signal & Anomaly Detector:** Surfaces rare `Challenges`/`Contrasts`, numeric conflicts on same entity/unit, constraint flips, and cross-cluster shifts.
   - **Counterfactual Flip Cards (`Reading A vs. Reading B`):** Computes `AND`/`OR` `support_sets` blast radius and decision-weight cruxes so the user sees which single hidden assumption flips the top conclusion.
   - **Epistemic Curiosity Queue:** Ranks highest information-gain discriminating search queries when uncertainty is high.
   - Command: `onto horizon [--inquiry <ID>]`.
3. **`onto-core::discover` + Non-Blocking Spark Island Archive (`CVT-MAP-Elites` niches):**
   - Combines deterministic detectors (numeric conflict, constraint flip/VOI, G1..G7 anti-hub Swanson ABC, cross-domain motifs, negative space) into a unified non-blocking **Spark Archive** tagged with `EpistemicTag::{Spark, Signal, Contested, Grounded}` across behavioral niches (`axis` / `bucket`), so weird high-upside analogies NEVER get killed by consensus!
   - `onto add` emits a compact **0-LLM 3-line ambient radar** (`< 10 ms`, suppressible via `--quiet`).
   - Command: `onto discover [--inquiry <ID>]`.
4. **3-Scale Semantic Zoom (`onto zoom` + MCP `--toolset v1` `onto_zoom`, `onto_neighbors`, `onto_evidence`, `onto_bridges`, `onto_scenario`):**
   - Single `< 10 ms` call returning Macro Panorama (clusters, motifs, negative space, weak signals) ↔ Meso Matrix (options/criteria/causal chains/Reading A vs B) ↔ Micro Spans (Rust-sliced verbatim quotes) within a crisp ~1.2k-token budget!
5. **Two-Phase Diverge-Then-Tag Ideation (`onto diverge` / `onto refract` / `onto propose`):**
   - `onto refract <inquiry> [--axes inversion,analogy,scale,mechanism,stakeholder]` / `onto propose <inquiry>`:
     - Phase 1 (Diverge): Unformatted, critic-free **Verbalized Tail Sampling** prompt over the 3-scale Zoom + cross-domain motifs + negative space (no rigid pipe handcuffs during ideation; works cleanly with `MockLlm` in offline tests and any OpenAI-compat LLM live!).
     - Phase 2 (Tag & Archive): Deterministic Rust SimHash dedup + optional bare-topic cliché contrast + non-blocking `EpistemicTag::Spark` queuing (`Origin::AgentText`, `Event::Queued`) with optional 1-step `onto harden` hints (missing unit check, counter-search query, falsifiable test template).

### D. Hemisphere 2 — Silent Honest Compass (`units.rs`, `causal.rs`, `entail.rs`, `calib.rs`, `scenario.rs`, `Lens v2`)
1. **`onto-core::units`:** Buckingham dimensional vectors (SI 7 + per-currency dims + custom dims) + Moore interval `[lo, hi]` arithmetic (`+ - * /`, `DivByZeroInterval`, `UnitMismatch`) + `basis` qualifier comparison warning (e.g. consumption vs generation) + integration with `CellValue::Measure` and `score.rs::rank()`.
2. **`onto-core::causal`:** `Polarity::{Promotes, Inhibits}` via `Event::LinkAttr`, max 2-hop chains, independent source-cluster counting (`canonical_sources` deduplicating `www.`, identical SHA/copies, notes), feedback-cycle preservation (not discarded!), and symmetric `SearchIntent::Counter` check (`B8`).
3. **`onto-core::entail` (`onto check --auto`):** Blinded micro-payload `(claim, modality, qualifiers, Rust-sliced quote ± 1 sent)` + Claimify abstention + deterministic numeric precheck + queued model verdicts (human judgment ALWAYS takes precedence!).
4. **`onto-core::calib` + `verify --reverify`:** Pre-registered `Forecast` (`p`, `horizon`, `falsify_if`) scored with exact Brier score + sample size `N` + base rate; `verify --reverify` recomputes historical inquiry verification deterministically against current rules.
5. **`onto-core::scenario` (`scenarios/*.toml`):** Named `whatif` file (`[[set]]`, `[[weight]]`, `[[link]]`, max 12 overrides, depth 1, max 5 per inquiry, explicit error on missing IDs, 0 bytes written to ledger!).
6. **Working TOML Lenses v2 (`lenses/*.toml` + `verify --lens-strict`):** Activate `[[slot]]`, `[[check]]`, `prompt_hint`, `not_applicable: <reason>` honest abstention, and 1-page brief rendering while passing CI tests `B1..B13`!

## [VERIFY — MACHINE EXIT CRITERIA]
Use `<local-config-path>` on PATH if needed (`$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"`).
Before completing, YOU MUST actually run and pass ALL of the following:
1. `cargo fmt --all -- --check` → exit 0
2. `cargo clippy --workspace --all-targets -- -D warnings` → exit 0 (zero warnings)
3. `cargo test --workspace` → exit 0 (ALL 145 original tests preserved & passing + comprehensive new tests covering: incremental==full rebuild over 500 random events, PPR vs 1-hop vs BM25 multi-hop, `motif`/`bisociate` zero-keyword-overlap analogy, `horizon` negative-space & counterfactual flip, `units` Buckingham+Moore+`basis`, `causal` polarity+clusters+counter-search+cycles, `entail` blinded check, `calib` Brier, `scenario` TOML, `Lens v2` & Core↔Lens `B1..B13` CI gates, vault `onto.toml` key-exfiltration block, Windows BOM MCP, `--toolset v1`, Spark Lattice non-blocking + anti-self-certification!)
4. `cargo build --release` → exit 0 (evaluate `opt-level = 3` vs `"s"` for speed + binary size)
5. Measure real warm timings on a fresh temp vault at `N = 100, 1,000, 5,000` (5 warm iterations each, discarding cold AV run) for `search`, `search --ppr`, `note` (`append_fast`), `zoom`, `motif`, `horizon`, `discover`, `verify` — and write the exact measured before/after report to **`docs/benchmarks/v10_astra_build_report.md`** (required artifact).

## [TIME BUDGET]
This is a major, high-craft algorithmic & architectural upgrade — you have up to 45–60 minutes (`--effort persistent`). Prioritize algorithmic elegance, real measured speed, clean zero-warning Rust, and thorough tests over rushing. If anything genuinely blocks, finish all independent modules, leave the workspace compiling & passing all tests, and report exact remaining gaps cleanly.
