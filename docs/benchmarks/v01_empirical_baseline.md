# `open-onto` v0.1.0 Empirical Baseline Benchmark Report

Measured on `target\release\onto.exe` (git tag `v0.1.0-baseline`, commit `099bae3`) using `benchmarks/v0.1\run_v01_bench.ps1` and live DeepSeek V4.1 Flash (`rev 1214`, Hive pool) via `ds-fast.exe swarm`.

## 1. Ledger Scale & Rebuild Latency (`[V]`)

| Statements (`N`) | `events.jsonl` | `index.sqlite` | `search` cold | `search` warm | Single `note` write | `verify` | `sync` |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 100 | 83.9 KB | 116 KB | 462.0 ms | 465.5 ms | 935.0 ms | 73.6 ms | 344.3 ms |
| 1,000 | 833.0 KB | 620 KB | 1,089.1 ms | 383.8 ms | 1,032.9 ms | 126.1 ms | 308.8 ms |
| 5,000 | 4,180.5 KB | 2,660 KB | 1,420.0 ms | 576.5 ms | 1,383.4 ms | 501.1 ms | 213.2 ms |

### Root Causes Observed in Code (`[V]`)
1. **$O(N_{stmt} \times N_{link})$ Quadratic Rebuild (`store.rs:302-323`)**: `populate()` scans `state.links.values().filter(|l| &l.statement == sid)` TWICE for every statement (`50,000,000` iterations at `N=5,000`) and deletes/rebuilds ALL SQLite FTS5 rows on every single write instead of incremental `applied_bytes` tail indexing.
2. **Full Ledger Fold on Every Read-Only Open (`store.rs:51-52`)**: `Store::open()` deserializes the entire `events.jsonl` even for read-only `onto search`, causing `576.5 ms` warm search latency at `N=5,000` when SQLite FTS5 itself takes `<5 ms`.

## 2. Multi-Process Concurrency & Crash Recovery (`[V]`)
- **8 Concurrent `onto note` Writers**: `0` failures, `8/8` lines intact in `ledger/events.jsonl`, total wall `1,486.7 ms`.
- **Torn-Tail Crash Simulation** (84-byte truncated partial JSON appended to `events.jsonl`): `onto doctor` returned `exit 0` (`doctor: clean`), quarantined exact `84` bytes into `ledger/torn-84.txt`, and preserved `8/8` valid ledger records.

## 3. Live Web Ingestion (`dom_smoothie`) Across 8 Diverse Domains (`[V]`)

| Domain | Live URL | Exit | Latency | Extracted `.txt` Bytes |
|---|---|---:|---:|---:|
| Startup / SaaS | `en.wikipedia.org/wiki/Software_as_a_service` | 0 | 1,522 ms | 49,472 B |
| Macro / Semi | `en.wikipedia.org/wiki/TSMC` | 0 | 1,334 ms | 141,742 B |
| AI / Paper | `arxiv.org/abs/2501.13956` (Zep/Graphiti) | 0 | 701 ms | 2,358 B |
| History | `en.wikipedia.org/wiki/Byzantine_Empire` | 0 | 2,598 ms | 289,723 B |
| Mathematics | `en.wikipedia.org/wiki/Bayes%27_theorem` | 0 | 1,324 ms | 61,657 B |
| Baking | `en.wikipedia.org/wiki/Sourdough` | 0 | 1,398 ms | 102,432 B |
| Music Theory | `en.wikipedia.org/wiki/Counterpoint` | 0 | 1,469 ms | 52,673 B |
| Korean Macro | `ko.wikipedia.org/wiki/기준금리` | 0 | 1,573 ms | 5,005 B |

## 4. Live DeepSeek 1214 Extraction Quality & Real-World Defects (`[V]`)
Tested `EXTRACTION_SYSTEM_PROMPT` against the **first 40 sentences** of all 8 live fetched pages (`max_tokens=2048`, `ds-fast.exe swarm --provider hive --model flash`, rev `1214`):

| Domain | Status | Output Tokens | Reasoning Tokens | `C` | `Q` | `E` | `L` | Other |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| `ai_arxiv` | ok | 1,293 | 704 | 8 | 4 | 7 | 2 | 0 |
| `korean_macro` | ok | 1,657 | 22 | 16 | 3 | 13 | 6 | 0 |
| `history` | ok (retried) | 2,910 | 2,048 | 12 | 12 | 19 | 8 | 0 |
| `macro_semi` | ok (retried) | 3,043 | 2,048 | 19 | 14 | 16 | 13 | 0 |
| `music` | ok (retried) | 3,463 | 2,048 | 31 | 0 | 23 | 12 | 0 |
| `baking` | ok (retried) | 6,135 | 2,048 | 36 | 1 | 44 | 17 | 0 |
| `math` | fail (`F-PARTIAL`) | 8,361 | 4,409 | 19 | 8 | 15 | 2 | 2 |
| `startup_saas` | fail (`F-PARTIAL`) | 8,982 | 3,561 | 29 | 5 | 15 | 2 | 1 |

### Critical Empirical Extraction Bugs Discovered (`[V]`)
1. **~100% Live Graph Link Drop (`L|` 4-field vs 5-field grammar mismatch)**: Prompt specifies 5 fields `L|<src>|<family>|<label>|<dst>`, yet DeepSeek 1214 emitted 4 fields `L|<src>|<family>|<dst>` on virtually EVERY link (`L|Zep|contrasts|MemGPT`, `L|Graphiti|part_of|Zep`). Current `extract.rs` silently rejects all 4-field `L|` lines as `BadLine`, producing an almost empty live knowledge graph!
2. **Forward-Referenced Entities in `L|` Dropped**: Live model frequently emits `L|A|causes|B` one line BEFORE `E|B|...` or omits `E|` for secondary entities. Single-pass `extract.rs` drops those links.
3. **Output Token Truncation on Real Articles**: Even 40 sentences (out of 50KB–290KB live pages) overflowed `max_tokens=2048` in 6/8 domains and failed 2/8. Real ingestion requires **15–20 sentence sliding-window chunking** + `max_tokens >= 4096` + cross-chunk entity canonicalization.
4. **Provider Config Blocked (`onto.toml` unwired)**: `onto-llm` hardcodes `api.deepseek.com` / `api.openai.com` and ignores `onto.toml` and `DEEPSEEK_BASE_URL` / custom OpenAI-compatible endpoints (e.g., Hive/Superlinked/Local vLLM/Ollama/OpenRouter).

## 5. Live MCP Stdio Protocol Test (`[V]`)
- `server/discover` (`2026-07-28`, `resultType: "complete"`, `supportedVersions`), `tools/list` (7 tools), `onto_propose` (queued, `auto_accepted: false`), `onto_verify` all succeeded live (`939.2 ms` total for 6 JSON-RPC calls).
- **Windows BOM Bug Found (`[V]`)**: Line 1 (`initialize`) failed with `-32700 parse error` because Windows PowerShell stdin prepended UTF-8 BOM (`\u{FEFF}`) and `onto-cli/src/mcp.rs` did not strip leading `\u{FEFF}`.
- **CLI UX Roughness Found (`[V]`)**: `onto init <path>` fails unless `--dir <path>` precedes `init`; `verify --json` fails unless `--json` precedes `verify` (global flag only, confusing ergonomics).
