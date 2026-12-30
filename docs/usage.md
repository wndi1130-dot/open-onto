# Command walkthrough

Moved from the README on 2026-12-30. Subcommand names match `crates/onto-cli/src/main.rs`.

## Quick start

```bash
# Build single static binary (Rust 2024, no unsafe, 13 frozen direct workspace deps, bundled SQLite FTS5)
cargo build --release --locked
# Binary: target/release/onto (or target/release/onto.exe on Windows)

# 1. Launch the built-in zero-key teaching workbench (standalone HTML, boteye 7/7 PASS)
onto demo --open

# 2. Audit any local folder of .txt/.md files offline (zero API key)
onto audit ./your-documents --html report.html
```

## Persistent Vault, 3D Code-Worlds, `v5.2` Coupled Proof Solver & MCP Workflow

```bash
# Initialize a personal vault (gitignored by default)
onto --dir .onto-data init

# Open an inquiry under any of 11 domain-agnostic TOML lenses (or add your own .toml)
onto --dir .onto-data ask "Which grid-storage expansion thesis survives real financing constraints?" --lens finance

# Ingest local files, web pages (SSRF-hardened), or human notes
onto --dir .onto-data add ./notes/filing_10k.txt --inquiry <INQ_ID>
onto --dir .onto-data note "FY25 operating income already reflects $18.2B D&A." --inquiry <INQ_ID>

# Compile & audit 3D executable Code-Worlds (strictly read-only, zero-write)
onto --dir .onto-data world check --inquiry <INQ_ID> --json
onto --dir .onto-data world run --shift "var=delta" --inquiry <INQ_ID> --json
onto --dir .onto-data world export --format json --inquiry <INQ_ID> | onto --dir .onto-data world verify --stdin --inquiry <INQ_ID>

# Solve coupled worlds via checked v5.2 exact-rational proof kernels (DM, Farkas, Origin MUS, Sheaf H1, Tropical)
onto --dir .onto-data world solve --inquiry <INQ_ID> --json

# Run Active Evidence Conservation, Higher-Vantage --complement, Value-Masked Align, Motif & Expect
onto --dir .onto-data conserve --inquiry <INQ_ID> --json
onto --dir .onto-data vantage --inquiry <INQ_ID> --complement ./draft.md --json
onto --dir .onto-data align --propose --json > align_tasks.json
onto --dir .onto-data motif --json
onto --dir .onto-data expect --inquiry <INQ_ID> --json

# Deal disjoint format-equalized plain-prose hands (audit key stays strictly outside the vault)
onto --dir .onto-data deal --hands 4 --per-hand 6 --seed run1 --key-file ./deal_key.json

# Compile a budget-bounded evidence + dispute-bundle packet, then enforce Output Conservation
onto --dir .onto-data pack "capex depreciation margin" --budget 4000 --inquiry <INQ_ID> --json > pack.json
onto --dir .onto-data discharge ./draft.md --pack pack.json --json

# Run the dual-protocol stdio MCP server for Claude Code, Codex, or Antigravity (g3 = strictly 8 tools)
onto --dir .onto-data mcp --toolset g3
```

Optional BYOK extraction: set `ONTO_LLM_API_KEY` / `DEEPSEEK_API_KEY` or `OPENAI_API_KEY` to extract 9-field `M|` / `H|` / `F|` records with `Event::Observations` lineage provenance.

## Documentation index (from the v6.0 README)

- [`docs/benchmarks/v60_empirical_benchmark_report.md`](benchmarks/v60_empirical_benchmark_report.md) — `v6.0` sealed empirical benchmark & falsification report (`V1–V14`, `V8-Scale`, `V6-RCT` vs `V6-Legacy`, `V14` frontier algebra, honest ceilings)
- [`docs/reviews/v60_neon_xhigh_review_w12.md`](reviews/v60_neon_xhigh_review_w12.md) & [`docs/reviews/v60_neon_xhigh_review_w3.json`](reviews/v60_neon_xhigh_review_w3.json) — Independent `Gemini 4 Neon xhigh` adversarial code reviews of `v6.0` Waves 1–3 (`0` P0 / `0` P1 in Wave 3; all confirmed findings resolved with regression tests)
- [`docs/research/23_v60_converged_master_spec.md`](research/23_v60_converged_master_spec.md) — Converged `v6.0` master specification (Waves 1–3 + `D1`–`D4` algebraic frontier contracts)
- [`docs/benchmarks/v50_v52_empirical_benchmark_report.md`](benchmarks/v50_v52_empirical_benchmark_report.md) — `v5.0 + v5.2` sealed empirical benchmark report (`V1–V10`, `onto world solve`)
- [`docs/reviews/v50_v52_neon_and_fable52_code_review.md`](reviews/v50_v52_neon_and_fable52_code_review.md) — Independent cross-vendor `v5.0 + v5.2 + v5.2-cli` adversarial code reviews (`Gemini 4 Neon xhigh` + `Claude Fable 5.2 xhigh`) & 12/12 blocker fixes
- [`docs/benchmarks/v41_empirical_benchmark_report.md`](benchmarks/v41_empirical_benchmark_report.md) — `v4.1.0` + `onto-spearhead v0.2.0` sealed empirical report
- [`docs/benchmarks/open_onto_independent_benchmark_viz.html`](benchmarks/open_onto_independent_benchmark_viz.html) — Independent offline HTML benchmark dashboard (`v2.0–v4.1`, `boteye` 7/7 PASS)
- [`docs/research/`](research/) — 23 domain-agnostic research syntheses spanning knowledge cartography, cellular sheaves, stock-flow consistency, ACH, TRI 2-role ideation, 3D Code-Worlds, and `v6.0` algebraic frontier kernels
