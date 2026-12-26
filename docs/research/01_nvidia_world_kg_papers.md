# NVIDIA Research & Open-Source Architectures for World-Ontology, Proactive Discovery, and Calibrated Reasoning (`open-onto`)

> **Research Track 01 (Primary-Source Verification Survey)**  
> **Target System:** `open-onto` (`onto`) — Local-first, domain-agnostic Rust (`#![forbid(unsafe_code)]`) auto-ontology, immutable JSONL ledger, SQLite FTS5 index, ownership-flipped Obsidian wiki, and 6-axis epistemic verifier (`crates/onto-core`, `onto-ingest`, `onto-llm`, `onto-cli`).  
> **Verification Standard:** Every title, first author, affiliation, year, arXiv ID, repository URL, and empirical figure below was directly verified against primary sources (arXiv API/HTML, official GitHub repositories, and NVIDIA technical documentation) on 2026-12-25. Non-NVIDIA papers explicitly specified in the research brief are labeled with their exact academic/industrial affiliations.

---

## 1. Executive Summary

Across NVIDIA's 2024–2026 research and open-source stack—spanning `NVIDIA/auto-ontology`, `NVIDIA/context-aware-rag`, `HybridRAG`, `Cosmos-Reason1`, `Nemotron 3`, `NeMo-RL`, and `NeMo-Gym`—alongside adjacent academic GraphRAG and KG-world-model breakthroughs (`G-Retriever`, `SubgraphRAG`, `KG-R1`, `GraphAgents`, `arXiv:2503.21232`), three architectural themes emerge directly relevant to `open-onto`:

1. **Deterministic Verification Gates Must Precede & Wrap Probabilistic LLM Reasoning:** In `NVIDIA/auto-ontology`, semantic links inferred by embeddings + LLMs are **never persisted unless confirmed by actual data execution**, human-certified definitions are **never overwritten by re-compilation**, and the answering agent cannot hallucinate schema objects or ungrounded numbers because `run_sql`/`submit` enforce catalog/provenance checks before and after generation.
2. **Budget-Bounded, Schema-Agnostic Subgraph Retrieval Beats Naive Chunking or Unbounded Expansion:** `HybridRAG` proves dual Vector + Graph retrieval outperforms either alone; `G-Retriever` formalizes size-bounded connected subgraph extraction as Prize-Collecting Steiner Tree (PCST) optimization; `SubgraphRAG` achieves flexible `K`-budgeted retrieval with lightweight parallel triple-scoring + directional distance encoding; and `KG-R1` replaces brittle multi-module LLM pipelines with a single agent calling 4 schema-agnostic graph primitives.
3. **Verifiable Rewards & Generative Selection Reveal Critical Judge Failure Modes:** `Nemotron 3 Nano` and `Nemotron-Cascade` show that unified multi-environment RLVR, $O(N)$ circular pairwise GenRM comparison with position-swapping, and explicit tool-hallucination calibration (`No-Tools` vs `With-Tools` DPO) dramatically stabilize reasoning. Crucially, however, `Scaling Generative Verifiers` (`arXiv:2511.13027`) proves empirically that even frontier LLM judges (e.g., GPT-5 high-thinking) suffer a **"Style vs. Validity" gap**—falsely accepting 7 of 48 flawed proofs even with ground-truth hints and 5x majority voting—validating `open-onto`'s strict ban on `Origin::AgentText` self-certification and its insistence on deterministic `Check` + real-world `Verdict` calibration.

---

## 2. Verified Primary-Source Catalog

### 2.1 Knowledge Graphs, Auto-Ontology & GraphRAG Systems

| System / Paper | Exact Title (or Repo) | First Author + et al. & Affiliation | Year | Primary ID / URL |
|---|---|---|---|---|
| **NVIDIA Auto-Ontology** | *Auto Ontology* (`NVIDIA/auto-ontology`, Apache-2.0) | NVIDIA Corporation & Affiliates | 2026 | [github.com/NVIDIA/auto-ontology](https://github.com/NVIDIA/auto-ontology) |
| **NVIDIA Context-Aware RAG** | *NVIDIA Context Aware RAG* (`NVIDIA/context-aware-rag`, Apache-2.0) | NVIDIA Corporation & Affiliates | 2024–2025 | [github.com/NVIDIA/context-aware-rag](https://github.com/NVIDIA/context-aware-rag) |
| **HybridRAG** | *HybridRAG: Integrating Knowledge Graphs and Vector Retrieval Augmented Generation for Efficient Information Extraction* | Bhaskarjit Sarmah (BlackRock), Benika Hall, Rohan Rao, Sunil Patel (NVIDIA), Stefano Pasquali, Dhagash Mehta (BlackRock) | 2024 (ICAIF '24) | [arXiv:2408.04948](https://arxiv.org/abs/2408.04948) |
| **NVIDIA GraphRAG Blog (PyG + cuGraph)** | *Boosting Q&A Accuracy with GraphRAG Using PyG and Graph Databases* (+ `rapidsai/cugraph`) | NVIDIA Technical Blog / RAPIDS AI | 2025 | [developer.nvidia.com/blog/...](https://developer.nvidia.com/blog/boosting-qa-accuracy-with-graph-rag-using-pyg-and-graph-databases/), [rapidsai/cugraph](https://github.com/rapidsai/cugraph) |
| **G-Retriever** *(academic, PyG/NVIDIA ecosystem)* | *G-Retriever: Retrieval-Augmented Generation for Textual Graph Understanding and Question Answering* | Xiaoxin He, Yifei Sun, Xavier Bresson, Bryan Hooi (NUS), Yann LeCun (NYU / Meta AI), et al. | 2024 | [arXiv:2402.07630](https://arxiv.org/abs/2402.07630) |
| **SubgraphRAG** *(non-NVIDIA academic)* | *Simple Is Effective: The Roles of Graphs and Large Language Models in Knowledge-Graph-Based Retrieval-Augmented Generation* | Mufei Li, Siqi Miao, Pan Li (Georgia Institute of Technology; ICLR) | 2024 | [arXiv:2410.20724](https://arxiv.org/abs/2410.20724) |
| **KG-R1** *(non-NVIDIA academic)* | *Efficient and Transferable Agentic Knowledge Graph RAG via Reinforcement Learning* | Junhong Lin, Shicheng Liu, Jinyeop Song, Julian Shun (MIT / MIT CSAIL), Song Wang (UVA/UCF), Yada Zhu (IBM Research) | 2025 | [arXiv:2509.26383](https://arxiv.org/abs/2509.26383) |
| **GraphAgents** *(non-NVIDIA academic)* | *GraphAgents: Knowledge Graph-Guided Agentic AI for Cross-Domain Materials Design* | Isabella A. Stewart, Tarjei Paule Hage, Yu-Chuan Hsu, Markus J. Buehler (MIT) | 2026 | [arXiv:2602.07491](https://arxiv.org/abs/2602.07491) |

### 2.2 World Models & Semantic Knowledge Graphs

| System / Paper | Exact Title | First Author + et al. & Affiliation | Year | Primary ID / URL |
|---|---|---|---|---|
| **Cosmos WFM Platform** | *Cosmos World Foundation Model Platform for Physical AI* | NVIDIA (Niket Agarwal et al.) | 2025 | [arXiv:2501.03575](https://arxiv.org/abs/2501.03575) |
| **Cosmos-Reason1** | *Cosmos-Reason1: From Physical Common Sense To Embodied Reasoning* | NVIDIA (Alisson Azzolini et al.) | 2025 | [arXiv:2503.15558](https://arxiv.org/abs/2503.15558) |
| **Cosmos-Predict2.5 / Transfer2.5** | *World Simulation with Video Foundation Models for Physical AI* | NVIDIA (Arslan Ali et al.) | 2025 | [arXiv:2511.00062](https://arxiv.org/abs/2511.00062) |
| **KGs as World Models** *(non-NVIDIA academic)* | *Knowledge Graphs as World Models for Semantic Material-Aware Obstacle Handling in Autonomous Vehicles* | Ayush Bheemaiah, Seungyong Yang (AIEA Lab, UC Santa Cruz) | 2025 | [arXiv:2503.21232](https://arxiv.org/abs/2503.21232) |

### 2.3 Verifiable Rewards (RLVR), Generative Judges, Calibration & Test-Time Scaling

| System / Paper | Exact Title | First Author + et al. & Affiliation | Year | Primary ID / URL |
|---|---|---|---|---|
| **NVIDIA Nemotron 3 (Family)** | *NVIDIA Nemotron 3: Efficient and Open Intelligence* | NVIDIA (Aaron Blakeman et al.) | 2025 | [arXiv:2512.20856](https://arxiv.org/abs/2512.20856) |
| **Nemotron 3 Nano** | *Nemotron 3 Nano: Open, Efficient Mixture-of-Experts Hybrid Mamba-Transformer Model for Agentic Reasoning* | NVIDIA (Aaron Blakeman et al.) | 2025 | [arXiv:2512.20848](https://arxiv.org/abs/2512.20848) |
| **Nemotron 3 Super** | *Nemotron 3 Super: Open, Efficient Mixture-of-Experts Hybrid Mamba-Transformer Model for Agentic Reasoning* | NVIDIA (Aakshita Chandiramani et al.) | 2026 | [arXiv:2604.12374](https://arxiv.org/abs/2604.12374) |
| **Nemotron-Cascade** | *Nemotron-Cascade: Scaling Cascaded Reinforcement Learning for General-Purpose Reasoning Models* | Boxin Wang, Chankyu Lee, ..., Wei Ping (NVIDIA) | 2025 | [arXiv:2512.13607](https://arxiv.org/abs/2512.13607) |
| **Scaling Generative Verifiers** | *Scaling Generative Verifiers For Natural Language Mathematical Proof Verification And Selection* | Sadegh Mahdavi, Branislav Kisacanin, ..., Igor Gitman (NVIDIA, UBC, Inst. for AI R&D of Serbia) | 2025 | [arXiv:2511.13027](https://arxiv.org/abs/2511.13027) |
| **AceReason-Nemotron** | *AceReason-Nemotron: Advancing Math and Code Reasoning through Reinforcement Learning* | Yang Chen, Zhuolin Yang, ..., Wei Ping (NVIDIA) | 2025 | [arXiv:2505.16400](https://arxiv.org/abs/2505.16400) |
| **AceReason-Nemotron 1.1** | *AceReason-Nemotron 1.1: Advancing Math and Code Reasoning through SFT and RL Synergy* | Zihan Liu, Zhuolin Yang, ..., Wei Ping (NVIDIA) | 2025 | [arXiv:2506.13284](https://arxiv.org/abs/2506.13284) |
| **AIMO-2 / OpenMathReasoning** | *AIMO-2 Winning Solution: Building State-of-the-Art Mathematical Reasoning Models with OpenMathReasoning dataset* | Ivan Moshkov, Darragh Hanley, ..., Igor Gitman (NVIDIA) | 2025 | [arXiv:2504.16891](https://arxiv.org/abs/2504.16891) |
| **ER-PRM** | *Entropy-Regularized Process Reward Model* | Hanning Zhang (UIUC), Shizhe Diao, Pavlo Molchanov (NVIDIA), et al. | 2024 | [arXiv:2412.11006](https://arxiv.org/abs/2412.11006) |
| **HelpSteer3-Preference** | *HelpSteer3-Preference: Open Human-Annotated Preference Data across Diverse Tasks and Languages* | Zhilin Wang, Jiaqi Zeng, ..., Oleksii Kuchaiev (NVIDIA) | 2025 | [arXiv:2505.11475](https://arxiv.org/abs/2505.11475) |
| **HelpSteer3 (Feedback & Edit)** | *HelpSteer3: Human-Annotated Feedback and Edit Data to Empower Inference-Time Scaling in Open-Ended General-Domain Tasks* | Zhilin Wang, Jiaqi Zeng, ..., Oleksii Kuchaiev (NVIDIA) | 2025 | [arXiv:2503.04378](https://arxiv.org/abs/2503.04378) |
| **HelpSteer2 & SteerLM** | *HelpSteer2* & *SteerLM: Attribute Conditioned SFT as an (User-Steerable) Alternative to RLHF* | Zhilin Wang / Yi Dong et al. (NVIDIA) | 2023–2024 | [arXiv:2406.08673](https://arxiv.org/abs/2406.08673), [arXiv:2310.05344](https://arxiv.org/abs/2310.05344) |
| **NeMo RL & NeMo Gym** | *NeMo RL* & *NeMo Gym* (open-source post-training & trajectory eval harnesses) | NVIDIA-NeMo | 2025–2026 | [NVIDIA-NeMo/RL](https://github.com/NVIDIA-NeMo/RL), [NVIDIA-NeMo/Gym](https://github.com/NVIDIA-NeMo/Gym) |

---

## 3. Architectural Deep-Dive by Research Pillar

### 3.1 Pillar A: Knowledge Graphs, Auto-Ontology & GraphRAG

#### A1. `NVIDIA/auto-ontology` — Governed Semantic Compilation + Deterministic Pre-Execution Gates
NVIDIA's `auto-ontology` (ranked #1 on BEAVER and #2 on BIRD-Interact per project benchmarks) separates **ontology drafting** from **certification** and **answering**:
- **Six-Question Ontology Schema:** Every ontology element maps to one of six roles: `Concept` (term + synonyms), `Mapping` (schema/column binding), `Relationship` (declared + data-confirmed inferred links), `Metric` (reusable reviewed formula/SQL), `Lineage` (exact source attribution), and `Certification` (human-reviewed lock). It exports/imports via **Apache Ossie YAML**.
- **Deterministic Profiling Before LLM Drafting:** Before calling any `REASONING` model, deterministic passes sample up to 1,000 rows, flag key candidates (`distinct_ratio >= 0.95`), probe low-cardinality distinct values, detect always-NULL columns, and group schema clones into *term families*.
- **Data-Confirmed Semantic Linking:** Candidate cross-table links proposed by `EMBED + LLM` are **only persisted if an actual probe/join returns at least one row** (`semantic_fk_validation_enabled`). Furthermore, semantic compilation skips already-defined terms so **human edits are never clobbered** by subsequent automatic runs.
- **Constrained ReAct Answering Loop (`retrieve` -> `run_sql` -> `submit`):**
  - `retrieve` returns matched concepts, attributes, definitions, and `find_join_path` bridges (bounded by `MAX_TABLES_PER_RETRIEVE = 6`, `MAX_COLUMNS_PER_TABLE = 25`, `MAX_OBSERVATION_CHARS = 8000`).
  - `run_sql` and `submit` deterministically **reject any table/column not already surfaced by `retrieve`**, enforce a `FANOUT_CHECK` (catching aggregate inflation caused by joins on non-unique sampled keys) and `EMPTY_RESULT_CHECK` (probing individual filters when a query returns zero rows), and guard against cached constant answers (`SELECT NULL AS total`).
  - Optional post-execution `ANSWER_SYNTHESIS` checks cited figures in the final text against executed rows; if contradicted, it forces one retry before falling back to deterministic `column = value` output.

#### A2. `NVIDIA/context-aware-rag` & `HybridRAG` (`arXiv:2408.04948`)
- **Batch-Incremental Lexical Graph Construction (`context-aware-rag`):** Decouples ingestion and retrieval into separate pipelines. Documents arrive out-of-order with `(doc_index, doc_meta)` and are grouped into fixed-size, duplicate-checked batches (`doc_id // batch_size`). Full batches asynchronously compile partial subgraphs that merge into a unified lexical + entity graph, tagged with `stream-id` for channel isolation.
- **Multi-Strategy Retrieval + Planner:** Exposes `VectorRAG`, `GraphRAG`, `COT`, `Foundation-RAG` (`FRAG`), `GnnRetrievalFunc` (`gnn_retrieval.py`), and `adv_graph_retrieval` (`Planner`), which decomposes complex queries into iterative `<execute>` calls over `chunk_search`, `chunk_filter`, `entity_search`, and `chunk_reader`.
- **Dual-Channel Fusion (`HybridRAG`):** Co-authored by BlackRock and NVIDIA on complex financial earnings transcripts, `HybridRAG` executes both VectorRAG (chunk similarity) and GraphRAG (triplet subgraph traversal) per query and fuses both contexts into generation, outperforming either retrieval path alone on both retrieval accuracy and answer faithfulness.

#### A3. Subgraph Extraction & Schema-Agnostic Agentic Traversal (`G-Retriever`, `SubgraphRAG`, `KG-R1`, `GraphAgents`)
- **Prize-Collecting Steiner Tree Subgraph Budgeting (`G-Retriever`, `arXiv:2402.07630`):** Rather than retrieving fixed $k$-hop neighborhoods that explode context budgets, `G-Retriever` assigns descending prizes $\text{prize}(n) = k - i$ to the top-$k$ query-similar nodes/edges and solves:
  $$S^* = \arg\max_{S \subseteq G,\, S\text{ connected}} \sum_{n \in V_S}\text{prize}(n) + \sum_{e \in E_S}\text{prize}(e) - |E_S|\cdot C_e$$
  where edge cost $C_e$ acts as a hard knob controlling subgraph compactness while preserving connectivity (and splitting high-prize edges $P_e > C_e$ via virtual nodes so standard positive-cost PCST solvers apply). NVIDIA's March 2025 PyG + `cuGraph` GraphRAG blueprint uses this pattern for multi-hop Q&A.
- **Parallel Triple Scoring + Directional Distance (`SubgraphRAG`, `arXiv:2410.20724`):** Replaces heavy end-to-end GNN+LLM fine-tuning with a lightweight MLP scoring candidate triples in parallel while encoding **directional structural distance** from query seed entities. Subgraph size $K$ scales dynamically to the downstream LLM's context capacity, enabling small 8B models to deliver grounded explanations without fine-tuning.
- **Minimal Schema-Agnostic KG Primitives (`KG-R1`, `arXiv:2509.26383`):** Instead of brittle planner/querier/responder LLM chains coupled to one ontology, a single RL-trained agent interacts with any KG through just four bidirectional traversal primitives: `get_head_relations(entity)`, `get_tail_relations(entity)`, `get_head_entities(entity, relation)`, and `get_tail_entities(entity, relation)` inside `<think>...</think><search>...</search>` turns—achieving higher accuracy with fewer tokens and zero-shot transfer to unseen KGs.
- **Exploitative vs. Exploratory Traversal Modes (`GraphAgents`, `arXiv:2602.07491`):** Separates agent roles (decomposition, retrieval, parameter extraction, traversal) and explicitly alternates between **exploitative graph search** (targeting high-priority constraints) and **exploratory graph search** (surfacing cross-domain latent bridges to generate novel hypotheses).

---

### 3.2 Pillar B: World Models & Semantic Knowledge Graphs

#### B1. `Cosmos-Reason1` (`arXiv:2503.15558`) & `Cosmos` (`arXiv:2501.03575`, `arXiv:2511.00062`)
While Cosmos's 2B–14B video diffusion/autoregressive world models (`Cosmos-Predict2.5`, `Cosmos-Transfer2.5`) target Physical AI pixel/video simulation, **`Cosmos-Reason1` contributes three transferable symbolic/epistemic design principles**:
1. **Capability-Oriented Ontology (Not Process-Coupled):** Section 2.1 explicitly organizes physical common sense around *capabilities* rather than embodiment-specific procedures across three axes and 16 subcategories:
   - **Space:** Relationship (perspective-aware), Plausibility, Affordance, Environment.
   - **Time:** Actions (goal decomposition & completion), Order, Causality, Camera, Planning.
   - **Fundamental Physics:** Attributes, States, Object Permanence, Mechanics, Electromagnetism, Thermodynamics, **Anti-Physics** (detecting physically impossible/contradictory transitions).
2. **System 1 vs. System 2 Dual-Mode Reasoning:** Fast intuitive pattern recognition paired with deliberate long-CoT reasoning for plausibility, action-effect prediction, and physical constraint enforcement.
3. **Two-Dimensional Capability $\times$ Embodiment Matrix:** Separates abstract world invariants (rows) from agent/domain instantiations (columns), ensuring domain-agnostic generalization—structurally analogous to `open-onto`'s domain-agnostic core + pluggable TOML lenses.

#### B2. Knowledge Graphs as Semantic World Models (`arXiv:2503.21232`)
Bheemaiah & Yang (UC Santa Cruz) demonstrate in CARLA that raw perceptual sensors fail when physical properties are latent (e.g., mistaking a plastic bag for a rigid hazard or vice versa). Augmenting observation streams with a **semantic attribute KG** encoding latent causal properties (`density`, `malleability`, `elasticity`) resolves conflicting sensor observations—producing **+13.3% emergency stops on conflicting cases** and **+6.6% lane-change success**. For an epistemic engine like `open-onto`, the lesson is clear: **retrieval graphs must store invariant causal/operational attributes alongside entity names so conflicting claims can be resolved structurally, not only lexically.**

---

### 3.3 Pillar C: Verifiable Rewards (RLVR), Generative Judges & Test-Time Scaling

#### C1. Multi-Environment & Cascaded RLVR (`Nemotron 3 Nano` `2512.20848`, `Nemotron-Cascade` `2512.13607`, `AceReason` `2505.16400` / `2506.13284`)
- **Unified Multi-Environment RLVR (`Nemotron 3 Nano` Sec. 3.2):** Mixing verifiable environments simultaneously prevents catastrophic degradation of non-target skills. Notably, Nemotron 3 Nano verifies **9K JSON structured-output tasks** strictly by schema adherence (`1` if valid, `0` otherwise), **22K coding tasks** capped at 50 unit tests, **12K multi-doc long-context tasks** ($\ge 5$ docs up to 32k tokens), and **~1.7K stateful workplace/banking tool-use tasks** verified by **comparing post-action database state against ground truth**—not by grading prose. Tasks where the SFT model already hits 100% pass rate are filtered out.
- **Cascaded Domain-Wise RL (`Nemotron-Cascade`):** When verifier latencies differ by orders of magnitude (microsecond symbolic math vs. slow sandboxed code execution vs. RM scoring), running an RLHF alignment pre-step followed by **cascaded fast-to-slow RLVR stages** avoids straggler bottlenecks while preserving or improving earlier-domain scores.
- **Granular Thinking Budgets & Tool-Hallucination Calibration (`Nemotron 3 Nano` App. C):** Explicitly supports Reasoning ON/OFF + token budget caps. Appendix C defines **Tool Hallucination Rate** (calling any tool when none is declared) and shows that small-scale DPO ($\le 10\text{k}$ samples across `No-Tools` vs `With-Tools` regimes) suppresses hallucinated tool invocations to near-zero.

#### C2. Generative Selection, O(N) Pairwise Judges & The "Style vs. Validity" Failure Mode
- **Generative Selection (`AIMO-2` `2504.16891`):** Generating candidate solutions with Tool-Integrated Reasoning (TIR) and selecting winners via **GenSelect** (comparative tournament reasoning) significantly outperforms majority voting.
- **O(N) Circular GenRM + Position Swapping (`Nemotron 3 Nano` Sec. 3.3):** Comparing all $\binom{N}{2}$ pairs is $O(N^2)$ (120 calls for $N=16$). NVIDIA cuts this to **$O(N)$ circular comparisons** $(r_1, r_2), (r_2, r_3), \dots, (r_N, r_1)$, runs each pair **twice in swapped positions** to cancel positional bias, combines pointwise scores $s_i \in [1,5]$ with a ranking tiebreaker $s_i \leftarrow s_i + (3.5 - s_r)$, and applies **Group Relative Length Control** so reasoning traces don't bloat just to impress judges.
- **Critical Warning from `Scaling Generative Verifiers` (`arXiv:2511.13027`):**
  1. Combining **GenSelect knockout tournaments + LLM-as-a-Judge** achieves the highest scaling accuracy across millions of test-time tokens.
  2. **Prompt sensitivity** in LLM-as-a-Judge is high (though RL reduces variance).
  3. **The Style-vs-Validity Trap:** Even **GPT-5 (high thinking)** falsely judged **7 out of 48 flawed USAMO 2025 proofs** as valid, and **neither ground-truth solution hints nor 5x majority voting eliminated those false positives**. Worse, RL-trained judges improved proof-style metrics without improving final-answer validity—rewarding polished rhetoric over deductive soundness.
- **Multi-Attribute & Process Signals (`HelpSteer2/3`, `SteerLM`, `ER-PRM` `2412.11006`, `NeMo-Gym`):**
  - `HelpSteer3` (`2503.04378`) shows inference-time **Draft $\to$ Feedback $\to$ Edit** loops scale open-ended quality (reaching 92.7 on Arena Hard).
  - `ER-PRM` (`2412.11006`) derives step-level process rewards under KL/entropy regularization (+2–3% on MATH best-of-N).
  - `NVIDIA-NeMo/Gym` introduces `ng_trajectory` standardized rollout logs, **`gym eval reverify`** (recomputing rewards deterministically from stored trajectories without re-running inference), and **Switchyard** for A/B routing evaluation.

---

## 4. Engineering Synthesis for `open-onto` (Local-First Rust + SQLite + Multi-LLM)

`open-onto` is a pure-Rust (`#![forbid(unsafe_code)]`), synchronous, single-binary engine built on an append-only `ledger/events.jsonl`, SQLite FTS5 (`rusqlite`), interval decision analysis (`score.rs`), dual `t_known` fixed-point causality (`state.rs`), a 6-axis verifier (`verify.rs`), and BYOK LLM clients (`onto-llm`). Below is the strict triage of what to **Adopt**, **Adapt**, or **Skip**.

### 4.1 Adopt Directly (High ROI in Pure Rust / SQLite / BYOK)

1. **Data-Confirmed Link Admission & Empty-Filter Probing (from `NVIDIA/auto-ontology`):**
   - *Where in `open-onto`:* `crates/onto-core/src/state.rs` (`admit`) & `store.rs` / `mcp`.
   - *Mechanism:* When an LLM proposes a `SameAs` link, causal `support_set`, or entity-attribute edge, hold it in `inbox` / unconfirmed state until a deterministic check (FTS5 co-occurrence, shared source span, or user certification) confirms non-empty grounding. Never overwrite `Event::HumanText` or human-certified terms during `onto sync` (already aligned with `wiki.rs` ownership flipping—extend this explicitly to inferred graph edges).
2. **Retrieval-Gated Tool/Claim Submission + Numeric Provenance Check (from `NVIDIA/auto-ontology`):**
   - *Where in `open-onto`:* `crates/onto-cli` MCP server (`onto_propose`, `onto_add_text`) & `verify.rs`.
   - *Mechanism:* Mirror `auto-ontology`'s `run_sql`/`submit` gate: reject any agent proposal referencing `SourceId`s, `ItemId`s, or numeric figures that were not returned in the current session's `onto search`/`show` observations or directly backed by a `SpanRef` in SQLite. Add a lightweight post-synthesis numeric provenance audit to `verify.rs` alongside `PROVENANCE_LAUNDERING_OVERLAP`.
3. **Budget-Bounded PCST Subgraph Context Packing (from `G-Retriever` `arXiv:2402.07630`):**
   - *Where in `open-onto`:* `crates/onto-core/src/text.rs` / `state.rs` (context builder for `onto ask` and MCP `onto_context`).
   - *Mechanism:* Instead of dumping flat top-$k$ FTS5 hits into BYOK prompts, assign node/claim prizes from BM25/FTS5 scores (`k - i`), assign edge costs $C_e$ proportional to token length, and run a fast greedy/exact Rust PCST approximation over the local adjacency graph (nodes = items/claims/sources; edges = `support_sets` & `SameAs` equivalence classes). This guarantees connected multi-hop evidence within an exact token budget $K$.
4. **4-Primitive Schema-Agnostic Graph Explorer + Exploit/Explore Modes (from `KG-R1` & `GraphAgents`):**
   - *Where in `open-onto`:* `crates/onto-cli` MCP tools & proactive discovery engine.
   - *Mechanism:* Expose four minimal deterministic MCP/CLI traversal calls (`incoming_relations(id)`, `outgoing_relations(id)`, `supporting_sources(stmt_id)`, `bridge_candidates(domain_a, domain_b)`). During continuous ingestion, alternate between **Exploit mode** (resolving high-VOI `top_voi_unknowns` in `score.rs`) and **Explore mode** (surfacing cross-lens structural holes).
5. **$O(N)$ Circular Pairwise GenSelect with Position-Swapping + Length Control (from `Nemotron 3 Nano` & `Scaling Generative Verifiers`):**
   - *Where in `open-onto`:* `crates/onto-llm` & `onto ask` / hypothesis ranking.
   - *Mechanism:* When comparing $N$ competing hypotheses or extractions via BYOK LLMs, replace $O(N^2)$ comparisons with $O(N)$ circular pairs $(h_i, h_{i+1})$ evaluated in both orders $(A,B)$ and $(B,A)$ with a conciseness penalty, **and never treat a GenSelect win as `Check(Entails)`**—use it strictly for candidate triage prior to deterministic `onto check` / human review (`2511.13027` Style-vs-Validity protection).
6. **Trajectory Replay & Offline Re-Verification (`reverify`) (from `NVIDIA-NeMo/Gym`):**
   - *Where in `open-onto`:* `ledger/events.jsonl` + `onto verify`.
   - *Mechanism:* Because `open-onto` already logs immutable events (`SearchRun`, `Statement`, `Check`, `Verdict`), implement `onto verify --reverify` to re-score historical inquiries whenever `verify.rs` rules or lens TOML weights change—with zero new LLM API calls.

### 4.2 Adapt Lightly (Algorithmic Simplification for Local Rust)

| Source Mechanism | Why Full Version Doesn't Fit | Lightweight Rust Adaptation for `open-onto` |
|---|---|---|
| **SubgraphRAG** (`2410.20724`) MLP triple scorer | Requires PyTorch/GPU embeddings | Replace MLP with a deterministic 3-feature linear scorer in Rust: `(FTS5 BM25 score, directional hop distance from query seeds, independent-host count)`. |
| **HybridRAG** (`2408.04948`) Vector + Graph | Relies on external Milvus/Neo4j | Fuse SQLite FTS5 BM25 (lexical/semantic chunks) + in-memory Rust adjacency traversal over `support_sets` & `SameAs` via Reciprocal Rank Fusion (RRF). |
| **Cosmos-Reason1** (`2503.15558`) 16-subcat ontology + Anti-Physics | Vision-language robotics focus | Encode domain-agnostic epistemic invariants in a default `lenses/` taxonomy (*Spatial/Structural*, *Temporal/Causal*, *Physical/Quantitative Bounds*, plus explicit *Anti-Plausibility / Counter-Example* probes). |
| **Context-Aware RAG** (`doc_id // batch_size`) | Async Python microservices + MinIO | Use deterministic content-hash batching in `onto-ingest` to incrementally compile partial entity-claim links into the WAL without re-indexing unchanged notes. |
| **HelpSteer3** (`2503.04378`) Draft $\to$ Feedback $\to$ Edit | Trained 70B models | Run a bounded 1-step `Propose -> Counter-Evidence Audit -> Revise` prompt loop in `onto-llm` strictly inside the existing pre-call USD budget cap. |

### 4.3 Skip / Out-of-Scope (Massive GPU / Enterprise Infra)

- **Distributed RLVR / GRPO Weight Training (`NeMo-RL`, `Nemotron 3`, `Nemotron-Cascade`, `AceReason`, `ER-PRM`):** Requires multi-node H100/GB200 clusters, Megatron-LM, Ray, and vLLM rollout engines. `open-onto` consumes external BYOK inference endpoints and calibrates via deterministic verification + `Verdict` tracking, not weight updates.
- **GPU Graph Analytics (`rapidsai/cugraph`, `cuGraph-PyG`):** Built for billion-edge CUDA graphs; personal/research Obsidian vaults ($10^3$–$10^6$ claims/edges) run in sub-millisecond memory in pure Rust (`petgraph`/CSR adjacency lists) without CUDA dependencies.
- **Heavy Multi-Service Stacks (`Postgres + pgvector + Neo4j + ArangoDB + Milvus + Next.js + FastAPI` in `auto-ontology` / `context-aware-rag`):** Violates `open-onto`'s single-binary, zero-daemon, `#![forbid(unsafe_code)]`, offline-capable SQLite architecture.
- **Video Diffusion World Simulation (`Cosmos-Predict2.5`, `Cosmos-Transfer2.5`):** Continuous pixel/video generation has no role in symbolic/epistemic knowledge management.

---

## 5. Empirical Failure Modes & Mitigations Mapped to `open-onto`

| Failure Mode (Observed in Primary Sources) | Primary Evidence | Mitigation for `open-onto` |
|---|---|---|
| **Judge "Style vs. Validity" Illusion** | `arXiv:2511.13027`: GPT-5 accepted 7/48 flawed USAMO proofs even with hints & 5x majority vote; RL improved style, not answer validity. | Keep `Origin::AgentText` strictly non-certifying; require atomic `Check(Entails \| Partial \| NotEntailed)` against primary `SpanRef`s + empirical `Verdict` calibration. |
| **Hallucinated Schema / Unretrieved Entities** | `NVIDIA/auto-ontology`: Agents invent plausible table/column names or pre-execution numbers. | Gate `onto_propose` & synthesis so referenced IDs/numbers must appear in prior `onto search`/`show` tool outputs or raw `SpanRef`s. |
| **Join Fanout & Aggregate Inflation** | `NVIDIA/auto-ontology`: Joining on repeated keys multiplies counts/sums silently. | In `score.rs` / `state.rs`, deduplicate evidence chains by underlying root `SourceId` / host (anti-echo) before aggregating support weights. |
| **Positional Bias & Verbosity Bloat in Pairwise Judges** | `Nemotron 3 Nano` Sec. 3.3: Raw pairwise GenRM shows positional preference and reward-driven response lengthening. | Always swap pair order `(A,B)` & `(B,A)` in `onto-llm` comparative ranking and penalize unsupported verbosity. |
| **Tool Hallucination Under Constrained Modes** | `Nemotron 3 Nano` App. C: Models emit tool calls even when tools are disabled. | Enforce strict JSON/tool-schema validation in `onto-llm` and reject unexpected tool invocations deterministically. |
| **Conflicting Sensor / Source Claims** | `arXiv:2503.21232`: Raw observations conflict without latent causal attributes. | Store causal/material attributes on entities and surface conflicts explicitly as `Contested` rather than silently overwriting earlier records. |
| **Context Explosion on Multi-Hop Graphs** | `G-Retriever` (`2402.07630`) & `SubgraphRAG` (`2410.20724`): Naive $k$-hop expansion overflows context & induces hallucination. | Bound retrieved context via PCST edge-cost budgeting or $K$-capped directional distance + BM25 triple scoring. |
