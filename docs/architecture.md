# Architecture

Moved from the README on 2026-12-30.

| Crate | Responsibility | Guarantees |
|---|---|---|
| `onto-core` | Append-only JSONL ledger v1–v4 (`model.rs`, `observe.rs`, `store.rs`) + bitemporal `State::at(k,v)` (`state.rs`) + SHA-256 binary snapshot (`snapshot.rs`), CJK/English FTS5 + hypergraph PPR (`text.rs`, `index.rs`, `search.rs`, `hyper.rs`), typed periods & whole-quote grounding (`period.rs`, `grounding.rs`, `quotient.rs`), 9-field extraction & units (`extract.rs`, `units.rs`, `quantity.rs`), Active Evidence Conservation & open-world rollups (`conservation.rs`, `balance.rs`, `ledger.rs`, `role.rs`, `transport.rs`, `pack.rs`, `twins.rs`), 3D executable Code-Worlds (`program.rs`, `predict.rs`, `complex.rs`, `rat.rs`), **checked exact-rational `v6.0` Frontier Super-Kernel (`kernel/{lin [RequestMeter], dm_decomp, farkas_repair, sheaf_h1 [coprime + AM-GM], origin_mus, zonotope_pi [sensor_dual + 2-copy simplex], tropical [parametric + two potentials], evalue_align [unified 3-arm + SynchronousFamily], kr_en_struct, dream_lib, bridge [frontier]}.rs`)**, Higher-Vantage `Δ`-Gate (`vantage.rs`, `gates.rs`, `worlds.rs`), Near-Miss Funnel (`near.rs`), Value-Masked Knockoff+ & Synchronous E-Value Alignment (`align.rs`), Equalizing-Lens Blind Dealer (`deal.rs`), Rarity/FDR Motif (`motif.rs`), Expectation Ledger (`expect.rs`), and Obsidian compiler (`wiki.rs`) | 100% sync, `#![forbid(unsafe_code)]`, 0 hardcoded domain literals, bundled SQLite FTS5 |
| `onto-ingest` | SSRF-hardened sync HTTP fetcher (`ureq`, blocking loopback, RFC1918, CGNAT, link-local, ULA, NAT64), `robots.txt`, `dom_smoothie` HTML→Markdown extractor, zero-key Wikipedia search | 100% sync, `#![forbid(unsafe_code)]` |
| `onto-llm` | OpenAI-compatible BYOK client with atomic pre-call USD budget reservation, response-size cap, cost-multiplier guards, configurable `extra_body`, and deterministic `MockLlm` | 100% sync, `#![forbid(unsafe_code)]` |
| `onto-cli` | `clap` CLI (`demo`, `audit`, `world check|run|export|verify|solve`, `predict`, `conserve`, `vantage`, `align`, `deal`, `motif`, `expect`, `twins`, `pack`, `discharge`, `audit-draft`, `export`, `view`, `crux`, `sim`, `whatif`, `verify`, `sync`, `doctor`, `mcp`), standalone offline HTML workbench (`export_html.rs`, SHA-256 CSP, `boteye` 7/7 PASS), dual-protocol stdio MCP (`g3` = strictly 8 tools) | 100% sync, `#![forbid(unsafe_code)]` |

## 11 Domain-Agnostic Composable Lenses
All domain framing lives in plain TOML files under [`lenses/`](../lenses/) — zero domain logic is compiled into Rust:
`explore.toml`, `mechanism.toml`, `opportunity.toml`, `learn.toml`, `decide.toml`, `market.toml`, `strategy.toml`, `finance.toml`, `geopolitics.toml`, `engineering.toml`, and `biology.toml`.

## Original overview paragraph

`open-onto` turns scattered filings, research papers, technical specs, and competing claims into an **append-only evidence ledger (`ledger/events.jsonl` + SHA-256-verified `.onto/state.bin`)**, compiles licensed equations into **checked exact-rational 3D executable worlds (`onto world check | run | export | verify | solve`)**, runs **Active Evidence Conservation (`onto conserve`, `onto vantage`, `onto align`, `onto expect`, `onto twins`, `onto pack`, `onto discharge`)**, deals **format-equalized disjoint blind hands (`onto deal`)** for anti-canonical discovery, and exports **ownership-safe Obsidian Markdown** plus a **standalone offline HTML workbench (`boteye` 7/7 PASS)** — without hardcoding any domain ontology into Rust.
