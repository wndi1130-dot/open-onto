# open-onto v2.0.0 — Release Engine, Retrieval & Adversarial Benchmark Report

All figures below were measured directly on the compiled release binary (`onto 2.0.0`, Rust 2024, `#![forbid(unsafe_code)]`, `opt-level = 3`, `lto = true`, `codegen-units = 1`, `strip = true`, Windows x86_64) after resolving all `H1–H6` findings from the independent Opus 5.6 code review.

## 1. Build & Test Verification

| Gate | Result |
|---|---|
| `cargo fmt --all -- --check` | **PASS** (0 diffs) |
| `cargo clippy --workspace --all-targets -- -D warnings` | **PASS** (0 errors, 0 warnings) |
| `cargo test --workspace` | **281 passed / 0 failed / 0 ignored** |
| Release binary size (`onto.exe`) | **14.70 MiB** (`15,411,200` bytes; <= 15 MiB budget) |
| External crates added in `v2.0.0` | **0** (14 frozen workspace dependencies) |
| `unsafe` blocks across workspace + `build.rs` | **0** (`#![forbid(unsafe_code)]`) |
| Warm CLI spawn (`onto --help`, 5 runs) | **14.3 ms** p50 / **14.3 ms** p95 |

---

## 2. Scale, Latency & Concurrency (Bench 1)

Measured warm p50 / p95 latencies across synthetic SQLite WAL + JSONL vaults of `N = 100`, `1,000`, and `5,000` grounded statements (each with entity links and measurements):

| Operation | N = 100 (p50 / p95) | N = 1,000 (p50 / p95) | N = 5,000 (p50 / p95) |
|---|---:|---:|---:|
| Cold index build + search | 53.8 ms | 187.6 ms | 992.9 ms |
| `search --no-neighbors` | 22.1 / 24.5 ms | 21.0 / 23.3 ms | **26.6 / 27.6 ms** |
| `search --ppr` | 23.6 / 31.3 ms | 28.1 / 28.8 ms | **43.5 / 45.4 ms** |
| `search --ho` (hypergraph PPR) | 25.1 / 38.1 ms | 52.5 / 56.0 ms | **90.6 / 95.3 ms** |
| `note` incremental write | 40.8 / 43.7 ms | 38.7 / 41.2 ms | **37.3 / 40.0 ms** (`< 100 ms` target) |
| `view --profile rail` | 27.8 / 28.4 ms | 92.6 / 99.3 ms | **128.1 / 128.3 ms** |
| `view --profile cuboid` | 29.4 / 30.4 ms | 95.5 / 95.6 ms | **127.3 / 128.4 ms** |
| `audit` (sheaf + scale + dynamics) | 21.2 / 21.6 ms | 67.6 / 68.0 ms | **166.1 / 166.5 ms** |
| `export --html` (offline workbench) | **32.5 / 33.3 ms** (110 KB) | 546.7 / 550.8 ms (617 KB) | 4,066.4 / 4,097.1 ms (2.85 MB)* |
| `crux` | 23.3 / 23.8 ms | 475.0 / 480.5 ms | 3,755.6 / 3,856.7 ms* |

*\*Honest bottleneck note:* On real 8-document domain vaults (150–310 statements), `export --html` completes in `26–90 ms`. On the synthetic `N = 5,000` dense-cycle stress vault (5,000 statements with 5,000 cyclic links over 150 nodes), `crux::cards` runs 4-hop sign propagation across all 150 nodes (`3.76 s`), accounting for ~92% of `export --html` wall time.

### Concurrency, Recovery & MCP `g3`
- **8-way concurrent `onto note` writes:** `251.6 ms` total wall time, **0 failed exits**, 8/8 ledger lines intact.
- **Torn-tail recovery:** Appending a truncated JSON line to `ledger/events.jsonl` is rejected by read-only `Store::open_existing` without mutation, cleanly salvaged by `onto doctor` (`exit 0`, 8/8 surviving lines), and verified clean (`onto verify --json`, `exit 0`). Complete future-version lines (`v > 3`) are rejected without truncation (`L4` verified by regression test).
- **MCP `--toolset g3` + UTF-8 BOM:** `26.3 ms` for 5 JSON-RPC calls (initialize, `tools/list`, `onto_view --profile cuboid`, `onto_sim audit`, `onto_branches`), **strictly 8 tools**, `0` BOM parse errors.

---

## 3. Multi-Hop Retrieval Evaluation (Bench 3)

Evaluated on the 20-query multi-hop, cross-domain motif, and conflict benchmark (`doc_01.txt..doc_12.txt`, Schema 6 clean index rebuild in `270.0 ms`):

| Retrieval Mode | Mean Doc Recall@5 | Mean MRR@5 | All-Gold@5 |
|---|---:|---:|---:|
| `bm25_only` (`--no-neighbors`) | 0.7000 | 0.8292 | 7 / 20 |
| `bipartite_ppr` (`--ppr`, default) | **0.8917** | 0.8125 | **15 / 20** |
| `ho_ppr` (`--ho`, opt-in) | 0.7583 | **0.8333** | 9 / 20 |

**Honest promotion decision:** On vaults containing only binary links (zero `HyperLink` records), `--ppr` achieves higher multi-hop recall (`0.8917` vs `0.7583`), while `--ho` preserves FTS rank-1 (`0` displacements) and achieves higher `MRR@5` (`0.8333`). Per our pre-registered promotion gate, `--ppr` remains the default graph retrieval mode and `--ho` remains an opt-in flag (or fused with `--ppr` on hyperedge-rich multi-domain vaults).

---

## 4. Adversarial, Security & Zero-Key Audits (Bench 5)

| Check | Outcome |
|---|---|
| `L1` glued unit mismatch (`500ms` vs `KRW` criterion) | Rejected (`exit 2`, ledger byte-identical) |
| `A16` / `A19` (`NaN`, `Inf`, `-Inf`, `1e999`, inverted interval) | Rejected (`exit 2`, ledger byte-identical) |
| `A8` untrusted vault `onto.toml` credential/endpoint redirect | Blocked (vault config ignored for credentials/URLs) |
| `H2` `audit-draft` post-draft verification gate | Deterministic mismatches, wrong-subject `value_only_matches`, unmarked estimates, `%`-aware arithmetic, `net_of` double-deduction, surrogate leap (`30.9 ms`) |
| HTML Workbench security (`export --html --public`) | Raw `<script>alert('xss')</script>` escaped (`\u003c`), LF-normalized SHA-256 CSP over `<style>` and `<script>`, 0 external URLs, `--public` strips `HumanNote`/`AgentText` (including conflicting notes from crux/alerts) and drops `obsidian_vault` (`26.5 ms`) |
| JS/Rust What-If parity (`rankWhatIf` vs `score::rank_with_weights`) | Verified in Node.js to `< 1e-9` across numeric cells, ratings (`(v-1)/4`), live formula cells, equal `LowerBetter`, and unknown hard constraints |
| Built-in zero-key `onto demo` | Generates standalone 49.9 KB workbench catching all 4 concrete traps in **`26.8 ms`** |
| Zero-key local folder `onto audit <folder> --html` | `strat1` (9 files): **`35.6 ms`**; `econ2` (9 files, **491 normalized measures, 15 unit spreads**): **`38.5 ms`**; `bio1` (9 files): **`80.2 ms`** |
