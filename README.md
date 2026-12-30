<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/brand/hero-dark.svg">
  <img src=".github/brand/hero-light.svg" alt="open-onto. Every claim tied to the quote behind it. Five ledger rows on the left; four are joined by solid lines to highlighted quotes in source documents, and one has only a broken amber line that ends at an empty socket." width="100%">
</picture>

# open-onto

[![CI](https://github.com/wndi1130-dot/open-onto/actions/workflows/ci.yml/badge.svg)](https://github.com/wndi1130-dot/open-onto/actions/workflows/ci.yml)

When you research from many filings, papers and specs, numbers drift apart and claims lose track of where they came from. `onto` is a command-line tool that keeps every source, quote and claim in an append-only ledger on your disk, then checks the numbers against each other and checks your draft against the evidence. It runs offline without an API key, and it can also serve the ledger to an AI coding agent over MCP.

[Command walkthrough](docs/usage.md) · [Results and limits](docs/results.md) · [Architecture](docs/architecture.md) · [Full v6.0 report](docs/benchmarks/v60_empirical_benchmark_report.md) · [한국어](README.ko.md)

## What it does

| | |
|---|---|
| Ledger | Append-only `ledger/events.jsonl` with a SHA-256-checked snapshot in `.onto/state.bin` |
| Number checks | `onto conserve` accounts for every number: conflicts, decoys, omissions and holes |
| Draft checks | `onto pack` builds the evidence an answer must address; `onto discharge` exits with code 5 if the draft leaves a dispute open |
| Offline report | `onto demo` and `onto audit` write a single standalone HTML file |
| Agent access | `onto mcp` runs an MCP (Model Context Protocol) server over stdio; `--toolset g3` exposes 8 tools |
| Domains | 11 plain TOML lenses in [`lenses/`](lenses/); no domain rules are compiled into Rust |
| Code | Rust 2024, `#![forbid(unsafe_code)]`, 13 direct external dependencies, bundled SQLite |

The latest CI run on `main` (December 30, 2026) passed 820 tests on Windows and 821 on Ubuntu, with zero failures.

Three measured results from the v6.0 report, all taken on a Windows x86_64 release build:

- On 40 WorldCode-3D test worlds with a planted violation, `onto` caught 34, and it raised no false alarm on the 80 clean and near-miss controls.
- On the LedgerScale-v2 set it found 19 of the 24 planted cases, all 19 correct, and flagged none of the 30 negative cases.
- `onto conserve` on a 56-document vault finished in 371.2 ms by its own `--timing` output.

The setup behind each number, and the cases it still misses, are in [docs/results.md](docs/results.md).

## Getting started

You need a Rust toolchain. `Cargo.toml` declares `rust-version = "1.89"`, and CI builds with stable on Ubuntu and Windows.

```bash
cargo build --release --locked
# the binary is target/release/onto (onto.exe on Windows)
```

See it work on built-in synthetic data. This writes an HTML workbench and opens it in your browser:

```bash
onto demo --open
```

Check a folder of your own `.txt`, `.md`, `.csv` or `.tsv` files for duplicate files and numbers that disagree:

```bash
onto audit ./your-documents --html report.html
```

Keep a persistent vault and ask a question against it:

```bash
onto --dir .onto-data init
onto --dir .onto-data ask "Which grid-storage expansion thesis survives real financing constraints?" --lens finance
onto --dir .onto-data add ./notes/filing_10k.txt --inquiry <INQ_ID>
onto --dir .onto-data conserve --inquiry <INQ_ID> --json
```

Check a draft against the evidence it has to cover:

```bash
onto --dir .onto-data pack "capex depreciation margin" --budget 4000 --inquiry <INQ_ID> --json > pack.json
onto --dir .onto-data discharge ./draft.md --pack pack.json --json
```

Serve the vault to Claude Code, Codex or another MCP host:

```bash
onto --dir .onto-data mcp --toolset g3
```

LLM extraction is optional and bring-your-own-key: set `ONTO_LLM_API_KEY`, `DEEPSEEK_API_KEY` or `OPENAI_API_KEY`. Every other command, including world checks, blind dealing and alignment, is in the [command walkthrough](docs/usage.md).

## How it works

```mermaid
flowchart LR
  S[Files, web pages, notes] --> A[onto add / note]
  A --> L[(Append-only ledger)]
  L --> C[conserve: number checks]
  L --> P[pack: evidence to cover]
  P --> D[discharge: draft check]
  L --> H[HTML workbench]
  L --> M[MCP server]
```

Web pages come in through a client hardened against SSRF (server-side request forgery): it blocks loopback and private network addresses and respects `robots.txt`. Inspection commands such as `onto world check` read the ledger without writing to it.

## Limits

- On small corpora it does not beat a plain LLM. In a controlled test on 8-document vaults, drafts written with `onto vantage --complement` won 16 and lost 19 decided pairs (45.7%, p = 0.736), which is statistical parity, because 8 documents already fit in one context window.
- On 60-document multi-facility worlds it detected 6 of 12 planted violations. Cases that need an unextracted exchange rate or an implicit join across documents fail closed instead of raising a guess.
- The comparison tests were scored by LLM judges from two model families, without human blind grading. Most world and kernel tests use synthetic cases.
- The workspace crate version is still `4.1.0`; `v6.0` is the release name used in commits and reports.

## Learn more

- [docs/usage.md](docs/usage.md): every command from the original quick start, plus the old documentation index
- [docs/results.md](docs/results.md): the full v4.1 to v6.0 results table and where it falls short
- [docs/architecture.md](docs/architecture.md): what each of the four crates does
- [docs/benchmarks/](docs/benchmarks/), [docs/reviews/](docs/reviews/), [docs/research/](docs/research/): reports, independent code reviews and research notes

## License

Licensed under the [Apache License, Version 2.0](LICENSE). Personal vaults (`.onto-data/`, `raw/`, `ledger/`, `wiki/`, `onto.toml`) are excluded via `.gitignore`.

<sub>Made by [Gwijebi](https://wndi1130-dot.github.io/).</sub>
