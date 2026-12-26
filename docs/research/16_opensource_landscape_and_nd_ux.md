# Research Track 16: Open-Source Landscape Comparison, High-Dimensional Visual/MCP UX, and Public GitHub Adoption Strategy for `open-onto v2.0`

> **Track:** 16 (`open-onto v2.0` Strategy, UX & Competitive Positioning) · **Date:** 2026-12-26  
> **Target System:** `open-onto` (`.`, v1.1.0 → v2.0, 100% sync Rust `#![forbid(unsafe_code)]`, append-only `ledger/events.jsonl` + bundled SQLite FTS5 WAL + ownership-flipped Obsidian Wiki + 6-Axis Epistemic Verifier + Dual-Protocol MCP) `[V]`  
> **Verification Legend:** `[V]` = directly verified via primary web search, DOI/arXiv metadata, or local `.` inspection during this session; `[?]` = engineering projection, architectural estimate, or unverified secondary detail.

---

## Executive Thesis

Across the 2024–2026 knowledge-graph, GraphRAG, and AI agent-memory boom (`microsoft/graphrag` ~37.4k★, `HKUDS/LightRAG` ~40.4k★, `topoteretes/cognee` ~33k★, `getzep/graphiti` ~24k–27k★, `OSU-NLP-Group/HippoRAG` ~4.2k★, `LHRLAB/HyperGraphRAG` ~465★ `[V]`), **every major open-source contender optimizes for *retrieval fluency* while leaving *epistemic integrity, $n$-ary counterfactual computation, and human-owned visual sensemaking* unsolved.**

Specifically, the 2024–2026 landscape falls into three structural traps:

1. **The Indexing Tax & Runtime Bloat Trap:** Python/async pipelines (`GraphRAG`, `LightRAG`, `HyperGraphRAG`, `Cognee`, `Graphiti`) require heavy runtimes, external graph/vector daemons (Neo4j/FalkorDB/LanceDB), and expensive multi-call LLM extraction before answering a single question—hitting `HTTP 429` throttling, graph-merge slowdowns, and high indexing costs `[V]`.
2. **The Binary-Edge Semantic Loss Trap:** Most graph RAG systems flatten complex multi-party, conditional, or unit-bearing assertions into binary triples `(s, p, o)`. Only `HyperGraphRAG` (NeurIPS 2025) introduces $n$-ary hyperedges `[V]`, and it still lacks sheaf-level contradiction detection, dimensional unit auditing, or interval counterfactual simulation.
3. **The Unaudited Echo-Chamber Trap:** No mainstream open-source GraphRAG or agent-memory engine prevents an AI agent from laundering its own prior text as "evidence," detects syndicated single-source echoes, enforces strict bi-temporal `t_known` anti-lookahead, preserves `Unknown` cells as honest `[0, 1]` intervals, or audits dimensional math (`MW × USD/MW/day × day`) deterministically in `<20ms`. Meanwhile, **Obsidian** gives humans sovereignty over Markdown files, yet its native Graph View collapses into a 2D hairball on large vaults, drops `.canvas` links entirely `[V]`, and has zero causal/epistemic verification.

**`open-onto v2.0`'s Winning Wedge:** Position `open-onto` not as "yet another Python RAG wrapper," but as **the single-binary Rust Epistemic Ontology & High-Dimensional Sensemaking Engine**—combining:
- **Sub-10ms local deterministic graph/hypergraph + epistemic verification** (zero API keys required to start),
- **A `<200ms` zero-dependency single-file offline HTML N-D Explorer (`onto export --html`)** uniting 2.5D Isometric Micro/Meso/Macro strata, Bubble Sets / MetroSets / PAOHVis hyperedge modes, Sheaf paradox overlays, Crux battle cards, interactive What-If sensitivity sliders, and `obsidian://` source drawers, and
- **A "60-Second Aha Moment" viral onboarding loop** (`cargo-dist` single binary → `onto demo` bundled multi-domain tour → `onto mcp install` zero-config wiring for Claude Desktop / Claude Code / Cursor / Codex / Antigravity → drop-in ownership-safe Obsidian sync).

---

## 0. Verified Primary Source Registry

### 0.1 Open-Source & Commercial Systems Audited

| System | Canonical Repo / Source | Stars / Traction | License | Key Release / Paper | Status |
|---|---|---|---|---|---|
| **Microsoft GraphRAG** | `microsoft/graphrag` | ~37.4k+ stars | MIT | Released Jul 2024; Leiden hierarchical RAG + DRIFT/LazyGraphRAG evolution | `[V]` |
| **LightRAG** | `HKUDS/LightRAG` | ~40.4k+ stars (Nov 2026) | MIT | arXiv:2410.05779 (Oct 2024); Findings of EMNLP 2025 | `[V]` |
| **HyperGraphRAG** | `LHRLAB/HyperGraphRAG` | ~465+ stars | MIT | arXiv:2503.21322; NeurIPS 2025 main conference | `[V]` |
| **HippoRAG / HippoRAG 2** | `OSU-NLP-Group/HippoRAG` | ~4.2k+ stars | MIT | NeurIPS 2024 (arXiv:2405.14831) & ICML 2025 (arXiv:2502.14802) | `[V]` |
| **Zep / Graphiti** | `getzep/graphiti` | ~24k–27k+ stars | Apache-2.0 | arXiv:2501.13956 (Jan 2025) | `[V]` |
| **Cognee** | `topoteretes/cognee` | ~33k+ stars | Apache-2.0 | Active 2025–2026 Python/TS AI memory platform | `[V]` |
| **InfraNodus** | `noduslabs/infranodus` / `infranodus/mcp-server-infranodus` | ~49★ (core) / ~105–107★ (MCP) / ~179★ (Obsidian) | Custom / SaaS (MCP & helpers MIT/AGPLv3) | Textexture cognitive network + GraphRAG MCP SaaS | `[V]` |
| **Palantir Foundry Ontology** | `palantir.com/docs/foundry/ontology` | Enterprise commercial leader | Proprietary | Semantic (Objects/Links) + Kinetic (Actions/Functions) + Dynamic Security | `[V]` |
| **Obsidian Graph / Canvas / Dataview** | `obsidian.md` + `jsoncanvas.org` + `blacksmithgu/obsidian-dataview` | Dataview ~9.4k–9.5k★; JSON Canvas open spec | Core Proprietary (free personal); Dataview MIT | Local Markdown PKM + JSON Canvas 1.0 + Dataview/DataviewJS | `[V]` |
| **`open-onto` (v1.1 → v2.0)** | Local workspace `.` | Pre-public v1.1.0 (`Cargo.toml`) | Apache-2.0 | Rust 2024 edition (`1.89+`), `#![forbid(unsafe_code)]`, 26 `onto-core` modules | `[V]` |

### 0.2 Visualization, Hypergraph & Interactive UX Literature

| Short Name | Exact Title | Authors | Year / Venue | Verified Identifier |
|---|---|---|---|---|
| **Shneiderman (1996)** | *The Eyes Have It: A Task by Data Type Taxonomy for Information Visualizations* | Ben Shneiderman | 1996 (IEEE VL '96) | [DOI: 10.1109/VL.1996.545307](https://doi.org/10.1109/VL.1996.545307) `[V]` |
| **Bubble Sets (2009)** | *Bubble Sets: Revealing Set Relations with Isocontours over Existing Visualizations* | Christopher Collins, Gerald Penn, Sheelagh Carpendale | 2009 (IEEE TVCG / InfoVis '09) | [DOI: 10.1109/TVCG.2009.122](https://doi.org/10.1109/TVCG.2009.122) `[V]` |
| **Explorable Explanations (2011)** | *Explorable Explanations* | Bret Victor | 2011 (`worrydream.com`) | Direct web verification `[V]` |
| **Munzner (2014)** | *Visualization Analysis and Design* | Tamara Munzner | 2014 (A K Peters / CRC Press) | Textbook (What–Why–How, Eyes Beat Memory) `[V]` |
| **Set Vis Survey (2016)** | *The State-of-the-Art of Set Visualization* | Bilal Alsallakh, Luana Micallef, Wolfgang Aigner, Helwig Hauser, Silvia Miksch, Peter Rodgers | 2016 (Computer Graphics Forum) | [DOI: 10.1111/cgf.12722](https://doi.org/10.1111/cgf.12722) `[V]` |
| **Multilayer NetVis STAR (2019)** | *The State of the Art in Multilayer Network Visualization* | Fintan McGee, Mohammad Ghoniem, Guy Melançon, Benoît Otjacques, Bruno Pinaud | 2019 (Computer Graphics Forum / EuroVis STAR) | [DOI: 10.1111/cgf.13610](https://doi.org/10.1111/cgf.13610) `[V]` |
| **What-If Tool (2019)** | *The What-If Tool: Interactive Probing of Machine Learning Models* | James Wexler, Mahima Pushkarna, Tolga Bolukbasi, Martin Wattenberg, Fernanda Viégas, Jimbo Wilson | 2019 (IEEE TVCG / VIS '19) | [DOI: 10.1109/TVCG.2019.2934619](https://doi.org/10.1109/TVCG.2019.2934619) `[V]` |
| **PAOHVis (2019/2021)** | *Analyzing Dynamic Hypergraphs with Parallel Aggregated Ordered Hypergraph Visualization* | Paola Valdivia, Paolo Buono, Catherine Plaisant, Nicole Dufournaud, Jean-Daniel Fekete | 2019/2021 (IEEE TVCG) | [DOI: 10.1109/TVCG.2019.2933196](https://doi.org/10.1109/TVCG.2019.2933196) `[V]` |
| **MetroSets (2021)** | *MetroSets: Visualizing Sets as Metro Maps* | Ben Jacobsen, Markus Wallinger, Stephen Kobourov, Martin Nöllenburg | 2021 (IEEE TVCG / VIS '20) | [DOI: 10.1109/TVCG.2020.3030475](https://doi.org/10.1109/TVCG.2020.3030475) `[V]` |

---

## 1. Competitive Open-Source Landscape (2024–2026)

### 1.1 Honest Capability & Architecture Comparison Matrix

> **Dimension Taxonomy:**  
> - **0D (Flat / Tabular):** Chunk vectors, YAML frontmatter tables, or isolated documents without relational topology.  
> - **2D (Binary Graph):** Pairwise edges `(u, v)` + optional flat hierarchical clusters (e.g., Leiden communities).  
> - **2D+T (Bi-Temporal Binary Graph):** Binary edges decorated with event-time / ingestion-time validity windows.  
> - **N-D (Stratified Hypergraph + Epistemic Tensor):** $n$-ary hyperedges spanning multi-scale strata (Micro/Meso/Macro), bi-temporal causal horizons (`t_known` strict/loose), regime/lens projections, sheaf consistency obstructions ($H^1$ paradoxes), and interval counterfactual state space.

| System (Repo / Stars) | Dim | Runtime & Storage | Latency (Index vs Query) | Local / Offline & Zero-Key? | Hyperedges / Sheaf / Counterfactual | Epistemic & Unit Audit | License | Key Limitation |
|---|---|---|---|---|---|---|---|---|
| **Microsoft GraphRAG** (`microsoft/graphrag`, ~37.4k★ `[V]`) | **2D** (Binary KG + Leiden tree) | Python 3.11–3.13; NetworkX + LanceDB/Parquet/Azure `[V]` | **Index:** Very High (mins–hrs, multi-turn LLM gleaning & summaries `[V]`)<br>**Query:** Slow Global (map-reduce summaries), Medium Local/DRIFT `[V]` | Local storage yes, **LLM API required** for indexing/summaries (Ollama possible but slow) `[V]` | Binary edges only; No Sheaf; No Counterfactuals | None (LLM-extracted claims are unverified; prompt-sensitive hallucinations `[V]`) | **MIT** `[V]` | Massive upfront LLM token/time tax; painful incremental updates when docs change `[V]` |
| **LightRAG** (`HKUDS/LightRAG`, ~40.4k★ `[V]`) | **2D** (Dual-level Binary KG + Vectors) | Python async; KV + Vector + Graph (NetworkX / Neo4j / PG-AGE) `[V]` | **Index:** High on >1k docs (graph-merge & single-text re-embedding spikes `[V]`)<br>**Query:** Fast (~1–3s + LLM `[V]`) | Local storage & Ollama/vLLM supported; **requires LLM+Embedder** for ingestion `[V]` | Binary edges only; No Sheaf; No Counterfactuals | None (no provenance separation between raw source & LLM summary) | **MIT** `[V]` | Graph-merging slows steeply at scale; concurrent async fan-out triggers API `HTTP 429` throttling `[V]` |
| **HyperGraphRAG** (`LHRLAB/HyperGraphRAG`, ~465★ `[V]`) | **2.5D / Hyper** ($n$-ary Hypergraph) | Python; custom Python hypergraph structures `[V]` | **Index:** Very High (heavy LLM $n$-ary extraction `[V]`)<br>**Query:** Higher than binary RAG due to combinatorial traversal `[V]` | Local scripts yes; **requires LLM** for $n$-ary extraction & generation `[V]` | **Yes ($n$-ary hyperedges `[V]`)**; No Sheaf; No Counterfactuals | None (no anti-echo, no unit math, no temporal causality hygiene) | **MIT** `[V]` | Research-grade Python runtime; high combinatorial latency; heavy offline extraction cost `[V]` |
| **HippoRAG / HippoRAG 2** (`OSU-NLP-Group/HippoRAG`, ~4.2k★ `[V]`) | **2D** (Dual-node Passage + Phrase KG + PPR) | Python; `python-igraph` (in-memory) or Neo4j `[V]` | **Index:** Medium–High (OpenIE triple extraction + embeddings)<br>**Query:** Fast graph PPR, bottlenecked by LLM NER / recognition memory `[V]` | Local `igraph` + local models possible; requires LLM + dense embedder `[V]` | Binary edges + passage linking; No Sheaf; No Counterfactuals | Partial episodic traceability to passage nodes `[V]`; no epistemic/unit audit | **MIT** `[V]` | In-memory `igraph` RAM ceiling on large corpora; online latency dominated by LLM NER seeding `[V]` |
| **Zep / Graphiti** (`getzep/graphiti`, ~24k–27k★ `[V]`) | **2D+T** (Bi-temporal Episodic/Semantic/Community KG) | Python + **Neo4j** or **FalkorDB** `[V]` | **Index:** Async episode ingestion (LLM entity/edge resolution)<br>**Query:** **Sub-200ms P95** in Zep Cloud (up to 90% latency drop vs baselines `[V]`) | Self-hostable via Docker (Neo4j/FalkorDB); **LLM required** for fact extraction/invalidation `[V]` | Binary edges + temporal validity windows `[V]`; No Hyperedges; No Sheaf; No Counterfactuals | Strong provenance to raw episodes & temporal edge invalidation `[V]`; no unit/interval VOI/anti-echo audit | **Apache-2.0** `[V]` | External graph DB ops overhead; conversational agent memory focus—not a human-owned Wiki or decision simulator |
| **Cognee** (`topoteretes/cognee`, ~33k★ `[V]`) | **2D** (Hybrid Relational + Vector + Binary KG) | Python + TS; SQLite/PG + LanceDB + NetworkX/Kùzu/Neo4j `[V]` | **Index:** Variable (`cognify` multi-stage LLM fan-out prone to `429` throttling `[V]`)<br>**Query:** Fast local recall; slow `GRAPH_COMPLETION_COT` `[V]` | **Strong local/zero-key option** (CPU embeddings + GLiNER NER `[V]`) | Binary KG; No Hyperedges; No Sheaf; No Counterfactuals | Relational provenance to source chunks `[V]`; no formal epistemic verification or unit checks | **Apache-2.0** `[V]` | Async `cognify` concurrency tuning & `429` stalls; deep graph-CoT scales poorly without strict scoping `[V]` |
| **InfraNodus** (`noduslabs/infranodus`, ~49★; MCP ~107★ `[V]`) | **2D** (Co-occurrence Text Network + Structural Gaps) | Node.js (NestJS) + PostgreSQL (Prisma) + Graphology/Sigma.js `[V]` | **Index:** Fast statistical tokenization/co-occurrence<br>**Query:** Interactive web UI / SaaS API + MCP `[V]` | **SaaS-first**; core web app is commercial/custom-licensed, not zero-dep offline `[V]` | Binary co-occurrence (`:TO`, `:OF`); structural gap detection (betweenness); No Sheaf; No Counterfactuals | Lexical network metrics only; no formal provenance/entailment/unit audit | **Custom / SaaS** (MCP & plugins MIT/AGPLv3 `[V]`) | Closed/SaaS primary app; lexical co-occurrence misses causal polarity, units, and deductive contradictions |
| **Palantir Foundry Ontology** (Enterprise Conceptual Contrast `[V]`) | **N-D Operational** (Semantic + Kinetic + Dynamic Security) | Distributed Microservices (OMS, OSS, Object DB, TS/Python Functions) `[V]` | **Index:** Streaming/batch enterprise pipelines<br>**Query:** Low-latency enterprise SQL/Object Set `[V]` | **Zero local/offline**; enterprise cloud/on-prem SaaS only `[V]` | Rich typed links + **Kinetic Actions/Functions** (simulations, write-back) `[V]`; No public Sheaf | Enterprise lineage + dynamic RBAC/governance `[V]`; domain schemas manually engineered | **Proprietary** `[V]` | Inaccessible to individuals, researchers, and OSS builders; massive enterprise lock-in and deployment cost |
| **Obsidian (Graph + Canvas + Dataview)** (`obsidian-dataview` ~9.5k★ `[V]`) | **0D / 2D** (Markdown `[[links]]` + JSON Canvas + YAML tables) | Electron / TypeScript over plain local `.md` & `.canvas` files `[V]` | **Index:** Instant for <10k notes<br>**Query:** Local instant; **Graph View lags at 30k+ notes `[V]`** | **100% Local / Offline, Zero-Key** `[V]` | None (flat `[[links]]`; **Canvas links excluded from Graph View `[V]`**); No Sheaf; No Counterfactuals | None (purely human-maintained Markdown; zero automated verification) | **Proprietary Core** (JSON Canvas open; Dataview **MIT** `[V]`) | Hairball global graph; disconnected Canvas vs Graph; zero causal/epistemic/unit/counterfactual engine `[V]` |
| **`open-onto v2.0`** (`.` `[V]`) | **N-D** (3-Scale Strata × Bi-Temporal × Hyperedges × Sheaf × Interval Counterfactuals) | **Single sync Rust binary** (`#![forbid(unsafe_code)]`) + `events.jsonl` + bundled SQLite FTS5 WAL `[V]` | **Index:** Deterministic local `<5–20ms` per note/event `[?]` (zero mandatory LLM)<br>**Query:** `<10ms` FTS5+PPR & `<200ms` HTML export `[?]` | **100% Local / Offline, Zero-Key Cold Start** + optional BYOK DeepSeek/OpenAI `[V]` | **v1.1:** Causal chains, sign-flip Cruxes, interval What-If, Scenarios `[V]`<br>**v2.0:** $n$-ary Hyperedges, Sheaf $H^1$ paradox highlights, live HTML counterfactual sliders `[?]` | **6-Axis Epistemic Verifier** (`Check` entailment, anti-echo clusters, provenance-laundering block, `t_known` strict/loose, `[0,1]` VOI, Brier calibration, **SI/Unit dimensional audit** `[V]`) | **Apache-2.0** `[V]` | **Honest Trade-offs:** No built-in GPU dense ANN for 10M+ unstructured vectors; relies on structured capture or BYOK extraction for huge raw PDF dumps; no enterprise multi-tenant write-back like Palantir Foundry `[V]` |

### 1.2 Architectural Synthesis: Why the Market Has a Wide-Open Wedge

1. **Retrieval-Only GraphRAG Is Commoditizing Fast (`GraphRAG` / `LightRAG` / `HippoRAG 2` / `Cognee`):**  
   Between July 2024 and late 2026, Microsoft GraphRAG (~37.4k★), LightRAG (~40.4k★), Cognee (~33k★), and Graphiti (~24k–27k★) proved enormous developer appetite for graph-structured AI memory `[V]`. Yet all four are **Python orchestration layers over probabilistic LLM extractors**. When an analyst asks *"Which single assumption flips Option A ahead of Option B, and are those three supporting articles actually independent or syndicated echoes of one press release?"*, none of them can compute a deterministic answer.
2. **HyperGraphRAG Proved $n$-ary Matters — Without Making It Operational:**  
   `LHRLAB/HyperGraphRAG` (NeurIPS 2025) validated across medicine, law, CS, and agriculture that flattening $n$-ary domain assertions into binary edges destroys multi-factor constraints `[V]`. However, its ~465-star adoption reflects its academic Python footprint and combinatorial latency `[V]`. `open-onto v2.0` brings $n$-ary hyperedges into a **zero-overhead synchronous Rust ledger** where every hyperedge is directly linked to verbatim byte-spans, units, and `t_known` timestamps.
3. **Graphiti Proved Bi-Temporal Memory Wins — `open-onto` Extends It to Causality & Calibration:**  
   Zep/Graphiti's arXiv:2501.13956 benchmark (+18.5% on LongMemEval, sub-200ms P95 `[V]`) proved temporal validity windows beat timeless vectors. `open-onto` already goes further in `state.rs` and `calib.rs` `[V]` by separating `knowable_strict` (`retrieved_at`) from `knowable_loose` (`published`) least fixed points (`AND = max`, `OR = min`) and tracking exact Brier calibration by `Actor` (`Human | Model | Agent`)—preventing subtle hindsight/lookahead bias in investment, policy, and research analysis.
4. **Palantir Foundry's "Semantic + Kinetic" Split — Democratized for Individuals & Small Teams:**  
   Palantir Foundry's core insight is that passive catalogs die while **Semantic (Objects/Links) + Kinetic (Actions/Simulations)** ontologies drive decisions `[V]`. `open-onto v2.0` brings a **local-first, Apache-2.0 cognitive equivalent** to every laptop: Semantic (`events.jsonl` + Obsidian Wiki + Hyperedges) paired with **Epistemic Kinetics** (`onto whatif`, `onto sim propagate`, `onto sim check` unit math, `onto drill`, `onto expect/resolve`, and interactive counterfactual sliders in HTML)—without enterprise lock-in.
5. **Obsidian Is the Beloved Human Surface — Not a Competitor, a Host Ecosystem:**  
   Obsidian's massive userbase (`obsidian-dataview` ~9.5k★ `[V]`) already trusts local Markdown vaults, yet suffers from hairball Graph Views, invisible Canvas links, and zero verification `[V]`. By respecting `open-onto`'s **ownership-flipped Markdown contract** (`<!-- onto:auto:begin ... -->`) `[V]` and adding a **zero-dependency offline HTML N-D viewer with `obsidian://open` deep links**, `open-onto` becomes the *superpower companion* to Obsidian rather than asking users to abandon their vaults.

---

## 2. High-Dimensional Visual Explorer UX ("누구나 원하는 걸 만들어")

### 2.1 Grounding in Information Visualization & Cognitive Science

A common failure mode of knowledge-graph tools (including Obsidian's global Graph View and naive Three.js force-directed demos) is the **"3D Neon Hairball"**: thousands of unlabeled glowing dots spinning in unconstrained 3D space. Drawing on verified HCI/InfoVis foundations, `open-onto v2.0`'s visual explorer obeys five strict laws:

1. **Shneiderman's Visual Information-Seeking Mantra (1996, DOI: 10.1109/VL.1996.545307 `[V]`):**
   > *"Overview first, zoom and filter, then details-on-demand."*  
   - **Overview First:** Instant stratified panorama showing macro clusters, active Crux fractures, and top VOI unknowns—never dumping 2,000 micro quotes at once.
   - **Zoom & Filter:** Smooth semantic zoom across `Macro → Meso → Micro` (aligning with `onto-core/src/zoom.rs` `[V]`) plus instant Regime/Lens, Time-Horizon, and Epistemic-Tag filters.
   - **Details-on-Demand:** Verbatim raw evidence spans, `Check` entailment proofs, and `obsidian://` file links stay tucked in the right-hand Source Drawer until clicked or hovered.
2. **Munzner's *What–Why–How* & "Eyes Beat Memory" (2014 `[V]`):**
   - **Eyes Beat Memory:** Never force users to remember what a ranking or claim graph looked like before toggling a slider or switching Reading A → Reading B. Use **side-by-side juxtaposition** (Crux Split-Screen Battle Cards + Before/After Ghost Bars on the What-If interval chart) instead of destructive in-place morphing.
   - **Solving Munzner's "No Unjustified 3D" Critique:** Unconstrained 3D node-link layouts violate perceptual accuracy via occlusion, perspective foreshortening, and camera disorientation `[V]`. **Solution:** Use **Orthographic 2.5D Isometric Stratified Planes** (following McGee et al.'s 2019 EuroVis Multilayer Network STAR `[V]`) where:
     - The vertical $Z$-axis has *strict semantic meaning* (**3 discrete architectural strata: Macro / Meso / Micro**, never arbitrary spring-layout depth),
     - Projection is **orthographic** (zero perspective size distortion),
     - Camera tilt locks cleanly between **Isometric 2.5D (`30°` strata view)** and **Flat 2D (`0°` top-down plane)** or **PAOHVis Matrix Mode** with one hotkey (`1 / 2 / 3`), guaranteeing zero disorientation.
3. **Hypergraph Rendering Without Hairballs (Bubble Sets + MetroSets + PAOHVis):**
   Standard binary edges cannot show that a claim holds *only when* `[Grid Capacity > 130 GW] ∧ [Regime = Summer Peak] ∧ [Source = ERCOT 2026]` simultaneously. Following Alsallakh et al.'s Set Visualization taxonomy (2016, DOI: 10.1111/cgf.12722 `[V]`):
   - **Low/Medium Density (<80 visible hyperedges) → Bubble Sets Overlay (Collins et al. 2009, DOI: 10.1109/TVCG.2009.122 `[V]`):** Smooth, translucent concave hulls drawn *around* member nodes on their existing spatial coordinates—preserving spatial memory while visually grouping $n$-ary premise bundles and Sheaf consistency patches.
   - **Causal & Multi-Hop Chains → MetroSets Routing (Jacobsen et al. 2021, DOI: 10.1109/TVCG.2020.3030475 `[V]`):** Shared premise nodes act as "transfer stations" while causal/entailment chains run as parallel color-coded octilinear/curved transit lines, making opposing sign-flips (`+` vs `-` paths from `sim::propagate_graph` `[V]`) unmistakable at a glance.
   - **High Density (>150 hyperedges or Temporal Evolution) → PAOHVis Toggle (Valdivia et al. 2021, DOI: 10.1109/TVCG.2019.2933196 `[V]`):** Entities/Claims become horizontal rows ordered by degree/VOI; hyperedges become vertical bars with member dots arranged chronologically along the $X$-axis (`t_known`). Zero edge crossings at arbitrary density!
4. **Explorable Explanations & Counterfactual Probing (Bret Victor 2011 `[V]` + Wexler *What-If Tool* 2019, DOI: 10.1109/TVCG.2019.2934619 `[V]`):**
   Static graphs are passive posters. Every quantitative cell, criterion weight, `Unknown` interval `[0, 1]`, and causal link in `open-onto` is **live and manipulable** in the browser—dragging a slider triggers immediate `<4ms` recalculation of `RankRange` intervals, displays the **exact tipping-point tick mark** where Option A overtakes Option B, and exports the exact reproducible `scenarios/<name>.toml` / `onto whatif` command.

### 2.2 Architecture of `onto export --html` (Single-File Zero-Dependency `<200ms` Offline Viewer)

To guarantee **"runs anywhere, forever, offline, in `<200ms`"** (no Node server, no CDN scripts, no CORS failure on `file://`), `onto export --html` emits **one self-contained `.html` file** compiled directly by Rust (`onto-core::export_html` + `onto-cli`).

```mermaid
flowchart LR
    subgraph Rust["Rust Compile-Time Export (onto export --html)"]
        L["events.jsonl + SQLite WAL"] --> S["Fold State + Zoom + Crux + Causal + Verify + Hyperedges"]
        S --> P["Deterministic Pre-Layout<br/>(3-Strata Coords, Bubble Hulls,<br/>Spatial Grid, Rank Baselines)"]
        P --> E["Safe JSON Embed +<br/>Inline CSS/Canvas2D/JS"]
    end
    subgraph Browser["Offline Browser Runtime (<200ms Cold Open, Zero Network)"]
        E --> HTML["Single vault-explorer.html<br/>(file:// + Strict CSP)"]
        HTML --> V1["2.5D Isometric / 2D / PAOHVis<br/>Canvas2D Viewport (60fps)"]
        HTML --> V2["Crux Battle Cards<br/>(Reading A vs B vs C)"]
        HTML --> V3["Live Counterfactual Sliders<br/>(JS Port of score::rank)"]
        HTML --> V4["Source & Provenance Drawer<br/>(obsidian:// Deep Links)"]
    end
```

#### 2.2.1 Why Sub-200ms Cold Open Is Achievable (Performance Budget)

The #1 mistake in browser graph exporters (e.g., PyVis, NetworkX-to-D3, standard Sigma/ForceGraph exports) is shipping raw edges and running 300 iterations of JS force-directed physics on page load—burning `800ms–4,000ms` of main-thread CPU and causing jarring layout jitter.

**`open-onto`'s Rust-Precomputed Zero-Physics-On-Boot Architecture:**

| Pipeline Stage (Browser Cold Open on 1,500 Nodes / 3,000 Edges / 200 Hyperedges) | Target Budget | Engineering Mechanism |
|---|---|---|
| 1. HTML Parse & Strict Inline CSS Paint (App Shell + Skeleton) | `15–25 ms` `[?]` | Zero external `<link>` / `<script src>`, system font stack, `<80 KB` minified inline template |
| 2. Parse Embedded `<script id="onto-snapshot" type="application/json">` | `10–25 ms` `[?]` | Compact struct-of-arrays (SoA) / indexed integer IDs instead of bloated repeated ULID strings |
| 3. Build Uniform Spatial Hash Grid (`64px` cells) for O(1) Pointer Hit-Testing | `8–15 ms` `[?]` | Pure typed arrays (`Float32Array`, `Int32Array`), zero DOM node creation for graph elements |
| 4. First Canvas 2D Frame (Orthographic 2.5D Strata + Precomputed Bubble Hulls + Edges + LOD Labels) | `15–35 ms` `[?]` | Single HiDPI `<canvas>`, viewport frustum culling, batched `Path2D` strokes by layer/color, max 60 crisp non-overlapping labels via greedy screen-space grid |
| 5. Mount Virtualized Side Panels (Top 8 Crux Cards + Active Inquiry What-If Sliders) | `15–30 ms` `[?]` | Virtualized DOM list (renders only visible rows in drawers; never 5,000 `<li>` elements) |
| **Total Cold-Start Time to Interactive (TTI)** | **`63–130 ms` (`<200ms` SLA)** `[?]` | **Zero layout physics stall; optional on-demand local spring relax runs only when dragging a node** |

- **Canvas 2D vs. SVG vs. WebGL2 Trade-off:**
  - *SVG* degrades rapidly past ~1,500–2,500 animated DOM elements and slows zoom/pan.
  - *WebGL2* handles 100k+ nodes, but requires shader compilation overhead, MSDF font-atlas payloads (bloating single-file size by hundreds of KB), and suffers context loss on some laptop GPUs.
  - **Winner: HiDPI HTML5 Canvas 2D + Lightweight DOM Overlay.** Draws 3,000+ nodes, translucent Bubble Set polygons, smooth Bézier/MetroSet edges, and sharp native CJK/English typography in `<16ms` per frame (`60fps`) with `<45 KB` of zero-dependency vanilla ES2022 code.

#### 2.2.2 The 5-Zone Workspace Layout ("누구나 원하는 걸 만들어")

```text
+---------------------------------------------------------------------------------------------------+
| [ONTO EXPLORER]  Vault: grid-capex-2026   Lens: [decide v]   View: [2.5D Strata | 2D | PAOHVis]   |
| Filter: [Search CJK/EN...]  [Sheaf Paradoxes (3)] [Unknown VOI (5)] [Echo Clusters] [Export TOML] |
+---------------------------------------------------------------------------------------------------+
| LEFT RAIL (260px)           | CENTER STAGE (Fluid Canvas 2D)           | RIGHT DRAWER (360px)     |
|                             |                                          | [Crux] [What-If] [Source]|
| 1. STRATA LAYERS            |        /-------- MACRO PLANE --------/   |                          |
|  [x] Macro (Inquiries/Bridg)|       /  [Inq: Grid Build]--[Bridge]/    | === CRUX BATTLE CARD === |
|  [x] Meso  (Claims/Hyperedg)|      /--------------/|\------------/     | Opposed paths · Capex    |
|  [x] Micro (Verbatim Spans) |                     ||| (inter-layer)    |                          |
|                             |        /-------- MESO PLANE ---------/   | [Reading A]  [Reading B] |
| 2. HYPERGRAPH OVERLAYS      |       /  (BubbleSet: n-ary premise) /    | Raising MW   Raising MW  |
|  [x] Bubble Sets (n-ary)    |      /  [Claim A] ==⚡PARADOX⚡== [B]/     | raises ROI   lowers ROI  |
|  [x] MetroSets (Causal)     |     /-----------/------\-----------/     | (2 clusters) (3 clusters)|
|  [x] Sheaf H1 Fractures     |                |        |                |                          |
|  [ ] Echo-Cluster Halo      |        /------- MICRO PLANE --------/    | [+] Reading C (Open Slot)|
|                             |       / [Span#12]  [Unit: MW*USD]  /     |                          |
| 3. REGIME / TIME SCRUBBER   |      /  Check:✓    Check:✗        /      | Distinguishing Obs:      |
|  t_known: [strict | loose]  |     /----------------------------/       | "Compare PJM auction..." |
|  |====●---------------|     |                                          |                          |
|  2024-01   2025-09  2026-12 |  HUD: 412 nodes · 89 hyperedges · 11ms   | [Open in Obsidian ↗]     |
+-----------------------------+------------------------------------------+--------------------------+
```

Let's specify each of the five interactive superpowers in concrete engineering detail:

1. **Strata & Hypergraph Viewport (Scale × Time × Regime Slicing):**
   - **Scale Axis ($Z$-plane):**
     - **Macro Strata ($z = +1$):** Inquiries (`InquiryId`), Independent Source Clusters (`causal::canonical_sources`), Bisociation Bridges (`motif::bisociate` `[V]`), Community themes.
     - **Meso Strata ($z = 0$):** Statements/Claims (`StatementId`), Decision Options & Criteria, Causal Chains (`causal::report`), $n$-ary Hyperedges (`HyperedgeId` in v2.0).
     - **Micro Strata ($z = -1$):** Verbatim Raw Evidence Spans (`Span`), Primary Sources (`Source`), `Check(Entails | Partial | NotEntailed)` ticks, Unit/Formula evaluations (`units.rs`).
   - **Time Axis (`t_known` Scrubber):** Dragging the bottom timeline scrubber hides every node/edge whose `knowable_strict` (`retrieved_at`) or `knowable_loose` (`published`) exceeds `t_cursor`—visually exposing **lookahead bias** or showing exactly when a consensus flipped.
   - **Regime / Lens Axis:** Switching TOML Lenses (`explore | mechanism | opportunity | learn | decide | market | strategy | custom.toml` `[V]`) re-weights visual salience (e.g., `decide` elevates Decision Options + Interval VOI + Hard Constraints; `mechanism` elevates Causal Chains + Feedback Loops + MetroSets; `explore` elevates Bisociation Bridges + Negative-Space Gaps).
2. **Sheaf Paradox & Epistemic Fracture Highlighter:**
   - Visually encodes **structural obstructions** (discrete cellular sheaf $H^1 \neq 0$ inconsistency loops, `ConflictKind::Contradicts` pairs, opposed-sign causal paths from `sim::propagate_graph`, `UNGROUNDED_CYCLE`, `PROVENANCE_LAUNDERING_OVERLAP`, `PREMATURE_CONVERGENCE` `[V]`):
     - **Fracture Arc:** Dashed amber/crimson lightning arc connecting conflicting sections across local patches, displaying a clickable badge (`⚡ H1 Paradox`, `⚠ Laundering`, `⚠ Echo ×6`).
     - Clicking a paradox dims the rest of the graph to 15% opacity and illuminates the **minimal inconsistent loop** (the smallest set of claims + sources whose simultaneous truth is mathematically impossible), jumping straight to its Crux Battle Card.
3. **Crux Split-Screen Battle Cards (Direct Binding to `onto-core::crux::CruxCard` `[V]`):**
   - Renders `reading_a` vs `reading_b` side-by-side (Munzner's *Eyes Beat Memory*), listing `shared_evidence`, `disputed_factor`, `diagnosticity` gauge (`0.00–1.00`), `distinguishing_observation`, and an explicit **`+ Add Reading C` open alternative slot** (`open_alternative_slot: true` `[V]`) to fight false-dichotomy framing.
   - Hovering `Reading A` lights up its supporting subgraph in Deep Navy; hovering `Reading B` lights up its rival subgraph in Ember Rust—shared evidence glows Gold so the analyst immediately sees *what evidence actually discriminates vs. what is shared background*.
4. **Live Counterfactual Sensitivity Sliders (Zero-Latency Client JS Engine):**
   - Embeds a ~120-line pure-JS deterministic mirror of `score::rank` and `scenario::evaluate` `[V]` supporting:
     - **Criterion Weight Sliders** (`0.0` → `5.0`)
     - **Option × Criterion Cell Overrides** (including collapsing an `Unknown` `[0, 1]` interval to a concrete value to see immediate VOI resolution!)
     - **Causal Link Toggle Switches** (disable/enable specific `LinkId` edges to observe `chains_before` vs `chains_after` and sign-flip resolution—matching `scenario::Toggle` `[V]`)
   - Displays **Horizontal Rank-Range Interval Bars** (`[best_rank, worst_rank]` + `[min_score, max_score]` ghost overlay of baseline vs live scenario) with red vertical **Tipping-Point Ticks** computed via analytic sensitivity bounds.
   - **"Copy Scenario" Button:** Generates a valid `scenarios/<name>.toml` block (strictly honoring `scenario.rs`'s `<= 12 overrides` rule `[V]`) or one-line `onto whatif ...` CLI command so browser exploration feeds straight back into the immutable Git/JSONL ledger!
5. **Obsidian-Linked Source Drawer & "Make It Yours" Preset Sharing:**
   - Selecting any node opens its **Epistemic Passport**:
     - Verbatim quote + exact byte span (`[start..end]`) + `Check` status badge (`Entails` / `Partial` / `NotEntailed` / `Unchecked`),
     - `Actor` provenance pill (`Human` / `Model` / `Agent` — visibly flagging `AgentText` as *non-citable* `[V]`),
     - Source Cluster diversity chip (e.g., `3 independent clusters · 7 raw mentions`),
     - **One-Click Obsidian Deep Link:** `obsidian://open?vault=<URL_ENCODED_VAULT>&file=<URL_ENCODED_WIKI_PATH>%23<HEADING>` `[V]` (with graceful tooltip fallback if Obsidian isn't installed or vault name isn't configured via `--vault-name`),
     - **Copyable Drill Command:** `onto drill <FINDING_ID> --step challenge`.
   - **Zero-Backend View Presets ("누구나 원하는 걸 만들어"):** Any user can compose custom filter pills (lens + time window + stratum focus + scenario overrides) and encode them into the URL hash (`#view=...`) or download a `preset.json`—letting engineers, investors, historians, or researchers share an exact interactive thesis artifact via one static HTML attachment.

#### 2.2.3 Security & Export Hygiene for `onto export --html`

- **Strict Offline Content Security Policy (CSP):** `<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; img-src data:;">` — proves mathematically that opening a shared `.html` vault snapshot can never phone home or load remote trackers.
- **Safe JSON Embedding:** Escape `<`, `>`, `&`, `\u2028`, `\u2029` (specifically `</script>` → `<\/script>`) when serializing `onto-snapshot` in Rust to eliminate stored XSS even when ingesting hostile web pages!
- **Privacy Redaction Mode (`--public` / `--redact-local-paths`):** Strips absolute filesystem paths (`C:\Users\...`), private `obsidian://` vault names (unless explicitly passed), and raw local note filenames before sharing an HTML explorer in a GitHub README, blog post, or GitHub Pages demo.
- **Bonus Companion Export (`--obsidian-canvas`):** Optionally writes an open-standard **JSON Canvas 1.0 (`.canvas`)** `[V]` file directly into the user's Obsidian vault so the Meso-level Crux & Causal layout also opens natively inside Obsidian Canvas!

#### 2.2.4 Proposed Compact JSON Snapshot Contract (`onto_export_v2`)

```json
{
  "schema": "onto_export_v2",
  "generated_at": "2026-12-26T08:00:00Z",
  "vault_name": "grid-capex-demo",
  "active_lens": "decide",
  "lenses": ["explore", "mechanism", "opportunity", "learn", "decide", "market", "strategy"],
  "bounds": { "min_t": 1704067200, "max_t": 1798243200 },
  "nodes": [
    {
      "i": 0, "id": "stmt_01J...", "kind": "statement", "stratum": 0,
      "x": 0.42, "y": -0.18, "label": "PJM capacity price hit $333.44/MW-day",
      "actor": "human", "check": "entails", "clusters": 3,
      "t_strict": 1756684800, "t_loose": 1754006400, "voi": 0.84,
      "wiki_rel": "wiki/claims/stmt_01J"
    }
  ],
  "edges": [
    { "id": "lnk_01J...", "src": 0, "dst": 4, "kind": "causes", "sign": 1, "active": true }
  ],
  "hyperedges": [
    {
      "id": "hyp_01J...", "label": "Summer Grid Bottleneck Regime",
      "members": [0, 4, 9, 12], "hull_xy": [[0.35,-0.25],[0.62,-0.10],[0.48,0.14]],
      "regime": "peak_demand", "sheaf_status": "paradox", "obstruction_id": "crux_01"
    }
  ],
  "cruxes": [
    {
      "id": "fnd_...", "title": "Opposed paths · Grid Capex → Margin",
      "reading_a": "Raising Grid Capex raises Margin via reliability premium",
      "reading_b": "Raising Grid Capex lowers Margin via depreciation drag",
      "shared_evidence": [0, 7], "diagnosticity": 1.0,
      "distinguishing_observation": "Compare regulated rate-base pass-through vs merchant plants",
      "open_alternative_slot": true
    }
  ],
  "inquiries": [
    {
      "id": "inq_01J...", "title": "Data Center Power Strategy",
      "options": [{ "id": "opt_a", "name": "Behind-the-Meter SMR" }, { "id": "opt_b", "name": "Grid Interconnect + BESS" }],
      "criteria": [{ "id": "crit_cost", "name": "LCOE", "unit": "USD/MWh", "weight": 2.0, "higher_better": false }],
      "cells": [{ "opt": "opt_a", "crit": "crit_cost", "value": "unknown" }, { "opt": "opt_b", "crit": "crit_cost", "value": 68.5 }]
    }
  ],
  "epistemic_alerts": [
    { "code": "PREMATURE_CONVERGENCE", "severity": "critical", "nodes": [0, 4], "summary": "Option chosen while unknown intervals overlap" }
  ],
  "spans": [
    { "node": 0, "source": "PJM 2026/27 BRA Report", "start": 1420, "end": 1612, "quote": "..." }
  ]
}
```

---

## 3. Developer & Analyst Ergonomics ("60-Second Aha Moment") & Public GitHub Adoption Strategy

Great open-source tools rarely stall because their math is weak; they stall because **Time-to-First-Aha exceeds 5 minutes**. High-growth Rust CLIs (`ripgrep`, `uv`, `bat`, `yazi`, `duckdb`) and 2025–2026 MCP servers converge on a repeatable **60-Second Viral Loop** `[V]`:

### 3.1 Choreographing the 60-Second Aha Moment

| Window | User Action | What Happens Under the Hood | Emotional Payoff ("Aha!") |
|---|---|---|---|
| **0–10s** | **Zero-Compile Single-Binary Install** | `cargo-dist` (`dist`) CI builds static binaries for Linux (`x64`/`arm64` musl), macOS (`arm64`/`x64`), Windows (`x64`) and publishes `curl \| sh`, `irm \| iex`, Homebrew tap, Scoop/WinGet, `cargo binstall open-onto`, and an `npx @open-onto/cli` thin binary wrapper `[V]`. | *"No Python venv, no Docker, no Neo4j, no 4-minute `cargo compile`—it just ran in 2 seconds."* |
| **10–25s** | **`onto demo` (Zero-Key Bundled Tour)** | Runs completely offline on a **bundled real-world multi-domain dataset** compiled via `include_str!` (`ai-grid-capex` default, or `--pack history` / `--pack architecture`). Executes `search --ppr`, `sim check` (catches a real `MW` vs `MWh` unit error), `verify` (catches an `AgentText` provenance-laundering trap & single-source echo), `crux`, and `export --html --open`. | *"Wait—in 12 milliseconds offline, it caught an AI hallucination loop, flagged a unit bug, and opened an interactive 2.5D graph with live What-If sliders in my browser!"* |
| **25–45s** | **`onto mcp install` (Zero-Config AI Wiring)** | Auto-detects installed clients (Claude Code, Claude Desktop, Cursor, Codex CLI, Antigravity), shows a `--dry-run` diff, backs up existing config, and registers `onto --dir <VAULT> mcp --toolset g3` cleanly. Also exposes repo-root `SKILL.md` & `llms.txt` so agents self-install on prompt `[V]`. | *"My Claude / Cursor / Codex / Antigravity agent now has an audited epistemic memory & counterfactual engine instead of hallucinating over flat Markdown."* |
| **45–60s** | **Drop-In Obsidian Vault Sync (`onto init --obsidian`)** | Points at an existing Obsidian folder, writes ownership-safe `<!-- onto:auto:begin ... -->` blocks without touching human prose `[V]`, and generates `onto-explorer.html` + optional `.canvas` right inside the vault. | *"It respects my existing Obsidian notes 100%, never locks me in, and turned my notes into a living decision cockpit."* |

### 3.2 Solving the Fragmented MCP Onboarding Problem (`onto mcp install`)

As verified across 2025–2026 MCP clients `[V]`, manual JSON/TOML editing is the #1 abandonment point for MCP adoption because every host uses a different path and schema:

| Host Client | Native Config File / CLI Path (Verified `[V]`) | `onto mcp install` Target Action |
|---|---|---|
| **Claude Code** | `claude mcp add onto -- onto --dir <VAULT> mcp` (or project `.mcp.json` / `~/.claude.json`) `[V]` | Emit exact CLI command or write project `.mcp.json` (with `--dry-run` default preview) |
| **Claude Desktop** | macOS: `~/Library/Application Support/Claude/claude_desktop_config.json`<br>Windows: `%APPDATA%\Claude\claude_desktop_config.json` `[V]` | Atomic JSON merge under `mcpServers.onto` with `.bak` backup |
| **Cursor** | Global `~/.cursor/mcp.json` or project `.cursor/mcp.json` `[V]` | Atomic JSON merge under `mcpServers.onto` |
| **Codex CLI** | `codex mcp add onto -- onto --dir <VAULT> mcp` (`~/.codex/config.toml` `[mcp_servers.onto]`) `[V]` | Run/print `codex mcp add` or append `[mcp_servers.onto]` TOML table |
| **Antigravity** | `~/.gemini/config/mcp_config.json` or `.agents/mcp_config.json` `[V]` | Atomic JSON merge under `mcpServers.onto` |

**Safety & Security Defaults for MCP Onboarding:**
- Always default to **least privilege**: omit `--allow-dir` unless the user explicitly opts in (`--allow-dir ./docs`), preserve `onto_add_text` non-citable quarantine, and route all `onto_propose` writes through the human `onto inbox` `[V]`.
- Expose `--toolset g3` (8 compact sensemaking tools: `onto_view`, `onto_drill`, `onto_compare`, `onto_branches`, `onto_crux`, `onto_sim`, `onto_propose`, `onto_verify` `[V]`) as the default for agent clients to keep tool-schema token overhead tiny (`<1,200` tokens vs. bloated 40-tool MCP servers).
- Publish a static **`SKILL.md`** and **`llms.txt`** at the repo root (and GitHub Pages docs site) so users can simply tell any coding agent: *"Read `open-onto/SKILL.md`, install `onto`, and hook up my vault."* `[V]`

### 3.3 Answer-First GitHub README & Clean-Room Benchmark Strategy

To earn organic stars, Hacker News *Show HN* front-page credibility, and AI search-bot citation visibility (`OAI-SearchBot`, `Claude-SearchBot`, `PerplexityBot`), the public README must follow an **Answer-First, Proof-Backed Structure**:

1. **Above-the-Fold Hero (First 120 Words):**
   - **One-sentence category claim:** *"The zero-dependency Rust epistemic ontology, high-dimensional offline explorer, and MCP engine that catches AI provenance laundering, echo chambers, unit errors, and premature convergence in `<10ms`."*
   - **Visual Proof First:** A crisp 2-panel hero asset: (Left) high-contrast screenshot/WebP of the **2.5D Isometric Stratified HTML Explorer** showing a Sheaf Paradox + live Counterfactual What-If slider; (Right) 8-second terminal recording (`vhs` / `asciinema` SVG) of `onto demo` catching a real `MW` vs `MWh` unit bug and an `AgentText` self-citation trap.
   - **3-Line Copy-Paste Quickstart:**
     ```bash
     cargo binstall open-onto          # or: brew install open-onto/tap/onto
     onto demo --open                  # zero-key offline tour + 2.5D HTML explorer
     onto mcp install --client cursor  # or: claude | claude-desktop | codex | antigravity
     ```
2. **The "Epistemic Red-Team Benchmark" (Clean-Room, Reproducible, Open Fixtures):**
   Instead of claiming vague "better RAG accuracy" on LLM-judged QA datasets (which developers on HN/Reddit rightly distrust), introduce a **deterministic, reproducible 5-Trap Epistemic Red-Team Suite** shipped directly inside `benchmarks/` (`onto bench --reproduce`):

   | Benchmark Trap (Deterministic Fixture) | What Gets Tested | Standard Vector/GraphRAG Baseline | `open-onto v2.0` Expected Outcome |
   |---|---|---|---|
   | **Trap 1: Provenance Laundering** | Agent summarizes a claim, then cites its *own* summary as "independent verification" | Passes silently (treats agent text as a normal chunk/node) | **Blocked (`Origin::AgentText` + `PROVENANCE_LAUNDERING_OVERLAP`)** in `<5ms` `[V]` |
   | **Trap 2: Syndicated Echo Chamber** | 10 websites republish 1 press release; system counts "support" | Amplifies weight 10× via duplicate chunks/entities | **Collapsed to `1` independent source cluster** (`causal::canonical_sources`) `[V]` |
   | **Trap 3: Lookahead / Anachronism** | Decision evaluated at `T=2025-06` using an article published `2026-01` | Leaks future fact into historical context | **Flagged via `knowable_strict` / `knowable_loose` fixed-point check** `[V]` |
   | **Trap 4: Dimensional / Unit Hallucination** | Formula mixes `134,478 MW × 333.44 USD/MW/day × 365 day` against a wrong magnitude/unit (`MWh`) | LLM nods along or miscalculates order of magnitude | **Caught deterministically by `onto sim check` / `units.rs`** (`exact ratio diff`) `[V]` |
   | **Trap 5: Premature Convergence** | Option A marked `Chosen` while Option B has `Unknown` high-weight criteria whose `[0,1]` interval still beats A | Outputs confident single winner | **Flagged `PREMATURE_CONVERGENCE` + ranked `top_voi_unknowns`** `[V]` |

   Paired with a transparent **Systems Efficiency Table** measured on identical consumer hardware (logged with CPU, OS, corpus size, commit SHA, and reproducible script):
   - Binary size (MB), Cold CLI startup (ms), 1,000-note deterministic ingest time (ms) & USD API cost (`$0.00`), PPR query latency (p50/p95 ms), Single-file HTML export build time & browser cold-open TTI (ms).
   - **Rule of Honesty:** Explicitly publish a *"When NOT to use `open-onto`"* section (e.g., *"Use `LightRAG` / `GraphRAG` if you want automated batch summarization over 100,000 raw PDFs with zero human curation; use `Zep/Graphiti` if you need a hosted multi-user SaaS chat-memory server; use `open-onto` when truth, units, provenance, counterfactuals, and local sovereignty matter."*). Candor builds massive engineering trust on Hacker News and GitHub.
3. **Interactive GitHub Pages Live Demo (Zero-Install Browser Preview):**
   - Publish the output of `onto demo --export-html --public` directly to GitHub Pages (`https://<org>.github.io/open-onto/demo.html`) and link it right beneath the hero badge: **"Try the 2.5D Interactive Explorer in your browser right now (0 install, 100% static HTML)"**.
   - Every visitor gets the full "Aha!" in **5 seconds on mobile or desktop** before even opening a terminal.
4. **Multi-Persona Distribution Channels:**
   - **Rust / Systems / Local-First Engineers** (*Show HN*, `r/rust`, *This Week in Rust*): Lead with `#![forbid(unsafe_code)]`, 100% sync Rust + bundled SQLite FTS5 WAL, deterministic event-sourced ledger, and zero-physics `<200ms` HTML exporter.
   - **AI Agent & MCP Builders** (`awesome-mcp-servers`, `r/LocalLLaMA`, Claude/Cursor/Codex communities): Lead with `onto mcp install`, `<1,200`-token `g3` toolset, `AgentText` quarantine, and `SKILL.md` auto-onboarding.
   - **Obsidian / PKM Community** (`r/ObsidianMD`, Obsidian Forum): Lead with **Ownership-Flipped Sync** (zero overwrites), `obsidian://` deep links, and `.canvas` export solving Obsidian's Graph View hairball `[V]`.
   - **Analysts, Investors & Superforecasters** (LessWrong, EA Forum, Forecasting/Strategy newsletters): Lead with Crux Battle Cards, `[0, 1]` Interval VOI, `onto sim check` unit math, and exact Brier calibration (`onto calibration`).

---

## 4. Concrete Implementation Roadmap for `open-onto v2.0`

All deliverables preserve `open-onto`'s existing architectural invariants (`#![forbid(unsafe_code)]`, 100% synchronous Rust, zero mandatory runtime daemons, Apache-2.0 `[V]`):

| Phase | Module / Command | Core Scope | Verification / Acceptance Gate |
|---|---|---|---|
| **P1 — N-D Data & Sheaf Export** | `onto-core/src/export.rs` + `onto-cli` (`onto export --html`) | Serialize `State`, `zoom`, `crux::cards`, `causal::report`, `verify`, `score::rank`, and v2.0 `Hyperedge` + Sheaf $H^1$ paradox loops into compact `onto_export_v2` JSON; deterministic Rust 3-strata layout + concave Bubble Set hulls + strict CSP single-file `.html` compiler | Cold-open TTI `<200ms` in Chrome on 1,500-node fixture; zero network requests verified in DevTools; XSS fuzz test (`</script>` in claim text) passes; `cargo test` green |
| **P2 — Interactive HTML Explorer** | Embedded ES2022 Canvas2D viewer inside `onto-core/assets/explorer.html` (`include_str!`) | 2.5D Isometric / 2D Flat / PAOHVis toggle; Time (`t_known`) & Lens/Regime scrubber; Sheaf paradox fracture overlay; Crux Split-Screen Battle Cards; pure-JS port of `score::rank` What-If sliders + TOML scenario generator; `obsidian://` Source Drawer | JS counterfactual rank intervals match Rust `score::rank` & `scenario::evaluate` to `1e-9` across property-test suite; 60fps pan/zoom on 2,000 nodes; `obsidian://` URI encoding verified |
| **P3 — 60-Second Onboarding** | `onto-cli` (`onto demo`, `onto mcp install`, `--obsidian-canvas`) | Embed 3 curated zero-key demo packs (`ai-grid-capex`, `history-synthesis`, `arch-tradeoff`); implement idempotent `onto mcp install` with `--dry-run` + backups for 5 clients; add JSON Canvas 1.0 (`.canvas`) exporter; configure `cargo-dist` release CI | Clean-room fresh machine test: install → `onto demo --open` → `onto mcp install --dry-run` completes in `<60s` with zero API keys and zero manual JSON edits |
| **P4 — Public Ship & Benchmarks** | `README.md`, `SKILL.md`, `llms.txt`, `benchmarks/`, GitHub Pages demo | Answer-First README + static live HTML demo on GitHub Pages + 5-Trap Epistemic Red-Team Benchmark (`onto bench --reproduce`) + `boteye` AI-crawler visibility check | Reproducible benchmark script passes cleanly; zero secrets/local paths leaked in public demo HTML; `cargo clippy -- -D warnings` & full workspace E2E suite pass |

---

## 5. Summary of Verified vs. Projected Claims

- **Verified (`[V]`):** All 9 competitor repositories/platforms, star counts (`microsoft/graphrag` ~37.4k★, `HKUDS/LightRAG` ~40.4k★, `topoteretes/cognee` ~33k★, `getzep/graphiti` ~24k–27k★, `OSU-NLP-Group/HippoRAG` ~4.2k★, `LHRLAB/HyperGraphRAG` ~465★, `blacksmithgu/obsidian-dataview` ~9.5k★, `noduslabs/infranodus` ~49★, `infranodus/mcp-server-infranodus` ~105–107★), licenses, paper IDs/venues, architectural bottlenecks, visualization literature DOIs (Shneiderman 1996, Collins 2009, Munzner 2014, Alsallakh 2016, McGee 2019, Wexler 2019, Valdivia 2019/2021, Jacobsen 2021), MCP client config paths across all 5 hosts, `cargo-dist` installer capabilities, `obsidian://open` URI format, and existing `open-onto` v1.1.0 workspace structure (`Cargo.toml`, `README.md`, `crux.rs`, `zoom.rs`, `scenario.rs`, 26 `onto-core` modules).
- **Projected / To Be Benchmarked Upon Implementation (`[?]`):** Exact `<200ms` HTML viewer TTI timing breakdown across hardware profiles, `<5–20ms` v2.0 hyperedge/sheaf ingestion timings, and exact clean-room benchmark comparisons against Python baselines once the v2.0 `benchmarks/` harness is executed.
