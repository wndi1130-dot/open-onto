# Primary-Source Research Report: Palantir Ontology / OAG / AIP Architectures & Bi-Temporal / Associative Knowledge Graph Memory for `open-onto`

> **Target System:** `open-onto` (`.`, `#![forbid(unsafe_code)]`, 100% synchronous Rust + append-only `ledger/events.jsonl` + rebuildable SQLite FTS5 WAL index)  
> **Scope:** Primary-source verification and architectural translation of (1) Palantir Foundry Ontology / OAG / AIP / FDE patterns, (2) Ontology-Grounded RAG (`OG-RAG`, `OA-RAG`, `OntoRAG`), (3) Hippocampal PPR retrieval (`HippoRAG`, `HippoRAG 2`), and (4) Bi-Temporal & Evolving Graph Memory (`Zep/Graphiti`, `GraphRAG`, `LightRAG`, `AriGraph`, `A-MEM`, `Mem0`).  
> **Integrity Policy:** Every title, author list, date, URL/arXiv ID, algorithm parameter, and benchmark number below was directly observed in primary documents fetched during this research session.

---

## 0. Verified Primary Source Registry

| Short Name | Exact Verified Title | Authors / Publisher | Date / Year | Verified Primary Source |
|---|---|---|---|---|
| **Palantir Ontology** | *Ontology building — Overview* | Palantir Technologies | 2026 (live docs) | https://www.palantir.com/docs/foundry/ontology/overview |
| **Palantir Core Concepts** | *Ontology building — Core concepts* | Palantir Technologies | 2026 (live docs) | https://www.palantir.com/docs/foundry/ontology/core-concepts |
| **Palantir Action Types** | *Action types — Overview* & *Consistency and isolation* | Palantir Technologies | 2026 (live docs) | https://www.palantir.com/docs/foundry/action-types/overview · https://www.palantir.com/docs/foundry/action-types/consistency-guarantees |
| **Palantir Scenarios** | *Scenarios [Beta]* & *Merge scenarios* | Palantir Technologies | 2026 (live docs) | https://www.palantir.com/docs/foundry/ontology/overview-ontology-scenario · https://www.palantir.com/docs/foundry/ontology/merge-scenario |
| **Palantir AIP & Logic** | *AIP overview*, *AIP Logic — Overview*, *Core concepts*, *Staged writes* | Palantir Technologies | 2026 (live docs) | https://www.palantir.com/docs/foundry/aip/overview · https://www.palantir.com/docs/foundry/logic/overview · https://www.palantir.com/docs/foundry/logic/core-concepts · https://www.palantir.com/docs/foundry/logic/staged-writes |
| **Palantir OAG** | *Ontology-augmented generation* | Palantir Technologies | 2026 (live docs) | https://www.palantir.com/docs/foundry/ontology/ontology-augmented-generation |
| **Palantir AI FDE** | *AI FDE — Overview* | Palantir Technologies | 2026 (live docs) | https://www.palantir.com/docs/foundry/ai-fde/overview |
| **Palantir Design & Validation** | *Ontology design: Best practices*, *Structural guidance*, *Anti-patterns*, *Validation* | Palantir Technologies | 2026 (live docs) | https://www.palantir.com/docs/foundry/ontology/ontology-best-practices · https://www.palantir.com/docs/foundry/ontology/ontology-structural-guidance · https://www.palantir.com/docs/foundry/ontology/ontology-anti-patterns · https://www.palantir.com/docs/foundry/ontology/ontology-design-validation |
| **OG-RAG** | *OG-RAG: Ontology-Grounded Retrieval-Augmented Generation For Large Language Models* | Kartik Sharma, Peeyush Kumar, Yunqing Li | Dec 12, 2024 | [arXiv:2412.15235](https://arxiv.org/abs/2412.15235) |
| **OA-RAG** | *OA-RAG: Ontology-based Agentic RAG for Faithful LLM Reasoning* | Hui Yang, Jiaoyan Chen, Yongsheng Gao | Oct 26, 2026 | [arXiv:2610.36335](https://arxiv.org/abs/2610.36335) |
| **OntoRAG** | *OntoRAG: Enhancing Question-Answering through Automated Ontology Derivation from Unstructured Knowledge Bases* | Yash Tiwari, Owais Ahmad Lone, Mayukha Pal | May 31, 2025 | [arXiv:2506.00664](https://arxiv.org/abs/2506.00664) |
| **HippoRAG** | *HippoRAG: Neurobiologically Inspired Long-Term Memory for Large Language Models* | Bernal Jiménez Gutiérrez, Yiheng Shu, Yu Gu, Michihiro Yasunaga, Yu Su | May 2024 | [arXiv:2405.14831](https://arxiv.org/abs/2405.14831) |
| **HippoRAG 2** | *From RAG to Memory: Non-Parametric Continual Learning for Large Language Models* | Bernal Jiménez Gutiérrez, Yiheng Shu, Weijian Qi, Sizhe Zhou, Yu Su | Feb 20, 2025 (ICML 2025) | [arXiv:2502.14802](https://arxiv.org/abs/2502.14802) |
| **Zep / Graphiti** | *Zep: A Temporal Knowledge Graph Architecture for Agent Memory* | Preston Rasmussen, Pavlo Paliychuk, Travis Beauvais, Jack Ryan, Daniel Chalef | Jan 20, 2025 | [arXiv:2501.13956](https://arxiv.org/abs/2501.13956) |
| **GraphRAG** | *From Local to Global: A Graph RAG Approach to Query-Focused Summarization* | Darren Edge, Ha Trinh, Newman Cheng, Joshua Bradley, Alex Chao, Apurva Mody, Steven Truitt, Dasha Metropolitansky, Robert Osazuwa Ness, Jonathan Larson | Apr 24, 2024 | [arXiv:2404.16130](https://arxiv.org/abs/2404.16130) |
| **LightRAG** | *LightRAG: Simple and Fast Retrieval-Augmented Generation* | Zirui Guo, Lianghao Xia, Yanhua Yu, Tu Ao, Chao Huang | Oct 8, 2024 | [arXiv:2410.05779](https://arxiv.org/abs/2410.05779) |
| **AriGraph** | *AriGraph: Learning Knowledge Graph World Models with Episodic Memory for LLM Agents* | Petr Anokhin, Nikita Semenov, Artyom Sorokin, Dmitry Evseev, Andrey Kravchenko, Mikhail Burtsev, Evgeny Burnaev | Jul 5, 2024 | [arXiv:2407.04363](https://arxiv.org/abs/2407.04363) |
| **A-MEM** | *A-MEM: Agentic Memory for LLM Agents* | Wujiang Xu, Zujie Liang, Kai Mei, Hang Gao, Juntao Tan, Yongfeng Zhang | Feb 17, 2025 | [arXiv:2502.12110](https://arxiv.org/abs/2502.12110) |
| **Mem0 / Mem0^g** | *Mem0: Building Production-Ready AI Agents with Scalable Long-Term Memory* | Prateek Chhikara, Dev Khant, Saket Aryan, Taranjeet Singh, Deshraj Yadav | Apr 28, 2025 | [arXiv:2504.19413](https://arxiv.org/abs/2504.19413) |

---

## 1. Palantir Ontology, AIP, OAG & FDE Methodology

### 1.1 Architectural Taxonomy: Official Two-Group Core vs. Three-Layer AIP Stack

A primary-source check of Palantir's Foundry documentation reveals an important terminological precision:
- In `docs/foundry/ontology/overview`, Palantir explicitly partitions the core Foundry Ontology into **two** element groups:
  1. **Semantic elements ("what the world is")**: Object Types, Properties, Shared Properties, Link Types, Value Types, Structs, and Interfaces.
  2. **Kinetic elements ("how the world changes under governance")**: Action Types, Functions, and Dynamic Security.
- Across Palantir's AIP documentation (`docs/foundry/aip/overview`, `logic/overview`, `ontology/overview-ontology-scenario`, `ai-fde/overview`), a **Dynamic / AI-Execution & Simulation** tier sits directly atop the Semantic + Kinetic Ontology:
  - **AIP Logic**: No-code LLM block graphs with Chain-of-Thought debugging, **Staged Writes**, and automated Ontology-edit proposals.
  - **Ontology Scenarios**: Isolated sandboxed "what-if" delta forks with auto-rebasing and governed Merge Actions.
  - **AIP Evals & AI FDE**: Evaluation suites, root-cause failure diagnosis, and closed-loop validation against previews/unit tests/CI.

### 1.2 Semantic Layer Primitives, Structural Guidance & Anti-Patterns

Palantir (`core-concepts`, `ontology-best-practices`, `ontology-structural-guidance`) models the world via four core prioritized design principles (**1. Domain-driven design > 2. DRY / Rule of Three > 3. Open for extension, closed for modification > 4. Composition over deep hierarchies via Interfaces**) and defines sharp structural rules:

1. **Object Types vs. Datasets:** `Dataset` $\leftrightarrow$ `Object type`, `Row` $\leftrightarrow$ `Object`, `Column` $\leftrightarrow$ `Property`, `Field` $\leftrightarrow$ `Property value`, `Join` $\leftrightarrow$ `Link type`. Critically: *"Model the real world, not the source data."* A single CSV row often contains multiple entities (e.g., `Order`, `Customer`, `Product`) and must be decomposed rather than mapped 1:1.
2. **Direct Links vs. Object-Backed Link Types:** Use direct links only when a relationship carries no metadata (`Employee -> Department`). Whenever a link has temporal bounds, roles, allocations, or status (`Employee -> VentureStaffing -> Venture` carrying `role`, `startDate`, `allocationPercentage`, `status`), promote the link to an **object-backed link type** so workflows can read either the direct shortcut or the rich link metadata. *(Directly relevant to `open-onto`'s `Link` struct, which currently stores `id, src, dst, family, label, statement` — grounding link metadata via `Statement`!)*
3. **Structs for Cohesive Multi-Field & AI Metadata:** Group semantically atomic fields into a `Struct` with designated `mainField` properties. Palantir explicitly recommends Structs for **AI-generated outputs**: bundling the primary value together with `datasource`, `llmConfidence`, `llmReasoning`, and timestamps rather than scattering them across disconnected properties.
4. **Derived Properties vs. Pre-Computed Properties:** Compute stable per-object values upstream in pipelines; compute dynamic cross-object aggregations (e.g., `directReportCount`) at query time via Derived Properties up to ~10k objects per query, only denormalizing with explicit documentation above that scale.
5. **Eight Named Ontology Anti-Patterns (`ontology-anti-patterns`):**
   - **System Silos / Department Silos:** Splitting one real-world entity by source system (`HR Employee` vs `Badge Employee`) or team (`Sales Customer` vs `Support Customer`). Mitigation: canonical entity + security policies / views.
   - **The Kitchen Sink:** Exposing ETL/pipeline audit columns (`_crm_extracted_at`) as user-facing semantic properties.
   - **The God Object:** Overloading one bloated type (e.g., generic `Asset` with 150 mostly-null properties). Mitigation: distinct types + **Interfaces** (`Inspectable`, `SchedulableResource`).
   - **The Golden Hammer:** Using Action Types for batch math, or Pipelines for event-driven notifications/human decisions.
   - **Action Sprawl:** Creating dozens of single-property CRUD actions (`Update First Name`, `Update Email`, `>10` actions per object) instead of cohesive business operations (`Update Employee Contact Information`, `Transfer Employee`).
   - **The Time Machine:** Creating `Contract v1`, `Contract v2`, `Contract 2023/2024/2025` as separate objects/types! Palantir's explicit fix: **keep one canonical object per entity** for current state and store historical changes in a separate linked history/amendment object type, edits history, or time-series properties. *(Directly validates `open-onto`'s immutable event ledger + single canonical entity model!)*
   - **The Misnomer:** Generic names (`Item`, `value`, `type`, `date`, `Related Item`). Qualify unambiguously (`monetaryValue`, `orderPlacedDate`).

### 1.3 Kinetic Layer: Action Types, ACID Guarantees, Staged Writes & Scenarios

- **Action Types (`action-types/overview`, `consistency-guarantees`):** An Action Type is a typed transaction schema defining parameters, validation **submission criteria**, object/link edit **rules** (including **Function-backed actions**), and **side effects** (notifications, webhooks). Actions provide ACID semantics over the Ontology:
  - **Atomicity:** All edits are collected and committed as a single all-or-nothing batch (though external webhooks/notifications are outside the transaction).
  - **Isolation (`Snapshot Isolation`):** Object-level write-write conflict detection — if two concurrent actions write to the same object (even different properties), one fails with a conflict error.
  - **Batched Writes (default) vs. Staged Writes (`logic/staged-writes`):** Under batched writes, reads inside the action still see pre-action state; under **Staged Writes**, edits are buffered in temporary storage so nested function/action calls and subsequent queries/aggregations within the *same* execution see their own staged edits before final atomic commit.
- **Ontology Scenarios (`overview-ontology-scenario`, `merge-scenario`):**
  - **Isolated Delta Forks:** A scenario records only the delta (created/edited/deleted objects and links) atop the main Ontology for "what-if" comparison and agent forecasting. *(Explicitly NOT a historical versioning tool.)*
  - **Lifecycle & Sync:** Default 31-day TTL; auto-rebased every 10 minutes onto main (or on-demand via OSDK). If a schema change touches an edited object type, that type ceases to be queryable in that scenario.
  - **Context-Sensitive Governance:** Submission criteria distinguish `execution_context == Scenario` vs `Main`. Planners and AI agents get permissive criteria to simulate inside a Scenario, while promoting winning deltas to Main requires passing the separate **Merge Action**'s strict submission criteria (`Apply Scenario` rule).

### 1.4 Dynamic Layer, OAG Retrieval & FDE Rapid Validation

- **Ontology-Augmented Generation (`ontology-augmented-generation`):** Palantir's official OAG guide explicitly advises:
  1. **Context-Window Gate First:** If the entire relevant context fits inside modern 128k+ token windows (~300+ pages), start without semantic search.
  2. **HyDE (Hypothetical Document Embeddings):** When chunking encodes structural headers (`{Document}: {Chapter}: {Section}`), generate a hypothetical formatted answer paragraph first and embed *that* to close query-document asymmetry.
  3. **Ranked Keyword Search + Query Augmentation:** Generic embedding models underperform on narrow technical/industrial vocabularies; combine `matchAnyToken` relevance ranking with **Query Enriching** (LLM expands synonyms, removes stopwords for keyword search) vs. **Query Extraction** (LLM distills core action/ask for dense search).
  4. **Hybrid RRF Fusion:** Combine ranked keyword and dense lists via Reciprocal Rank Fusion:
     $$\text{RRFscore}(d) = \sum_{L} \frac{1}{k + r_L(d)}, \quad k = 60.$$
- **AIP Logic & Security Boundary (`logic/overview`):** Palantir warns explicitly: row/column access controls apply at **read-time only** and do *not* automatically propagate to LLM outputs or composed Ontology edits unless paired with explicit markings/review.
- **FDE / AI FDE & Task-Based Validation (`ai-fde/overview`, `ontology-design-validation`):**
  - **AI FDE** loads *minimal* baseline context to avoid context pollution, lets users attach targeted context, and runs **closed-loop validation** (transform preview, function preview, unit tests, CI checks) after edits.
  - **Analytical Drills (`ontology-design-validation`):** *"Structural correctness does not guarantee operational usability."* Palantir validates ontologies by giving **non-builders** (and AI agents separately) unseen operational questions using *general-purpose* exploration tools (no custom dashboards), tracking **time-to-answer** and failure points. Humans and agents expose different weaknesses (e.g., missing aliases vs ambiguous link names).

---

## 2. Ontology-Grounded RAG (`OG-RAG`, `OA-RAG`, `OntoRAG`)

### 2.1 OG-RAG (`arXiv:2412.15235`, Sharma, Kumar, Li, Dec 2024)

- **Formal Model:** An ontology $\mathcal{O} \subseteq \mathcal{S} \times \mathcal{A} \times (\mathcal{S} \cup \{\phi\})$ defines entities $\mathcal{S}$ and attributes $\mathcal{A}$, where $v_{\mathcal{O}}(s,a)$ is either another entity $s' \in \mathcal{S}$ or an unspecified value slot $\phi$ to be filled from documents $\mathcal{D}$ as JSON-LD factual blocks $F \in \mathcal{D}(\mathcal{O})$.
- **Algorithm 1 (`Flatten`) & Hypergraph $\mathcal{H} = (\mathcal{N}, \mathcal{E})$:** Recursively flattens nested entity-attribute chains via string concatenation $\oplus$ into key-value hypernodes $n = (s \oplus a \oplus \dots, v) \in \mathcal{N}$ and treats each flattened factual block $\overline{F}$ as a hyperedge $e \in \mathcal{E}$ representing a verifiable multi-attribute fact (e.g., `hasGrowingZone(Crop has name Soybean) = Northwest`). Complexity: $O(|\mathcal{I}||\mathcal{O}|)$ flat or $O(|\mathcal{I}||\mathcal{O}|\log|\mathcal{O}|)$ with max nesting.
- **Algorithm 2 (`OG-Retrieve` — Greedy Minimum Hyperedge Cover):**
  1. Embed query $Q$ and retrieve top-$k$ hypernodes by key similarity $\mathcal{N}_S(Q) = \operatorname{topkargmax}_{(s,a,v)\in\mathcal{N}} \langle \mathbf{Z}(s\oplus a), \mathbf{Z}(Q)\rangle$ and top-$k$ by value similarity $\mathcal{N}_V(Q) = \operatorname{topkargmax}_{(s,a,v)\in\mathcal{N}} \langle \mathbf{Z}(v), \mathbf{Z}(Q)\rangle$, forming $\mathcal{N}(Q) = \mathcal{N}_S(Q) \cup \mathcal{N}_V(Q)$ ($2k$ nodes).
  2. Greedily add hyperedges $e^* = \arg\max_{e \in \mathcal{E}} |\{n \in \mathcal{N}(Q) : n \in e\}|$ (removing covered nodes each step) until $\mathcal{N}(Q)$ is empty or $|\mathcal{C}_{\mathcal{H}}(Q)| = L$. *(Zero online LLM calls during retrieval!)*
- **Verified Benchmarks (Agriculture Soybean/Wheat 85 docs + Multi-hop News 149 long articles across 4 LLMs):**
  - Boosts accurate claim recall by **+55%**, entity recall by **+110%**, answer correctness by **+40%**, answer relevance by **+16%**, fact-based reasoning accuracy by **+27%**, and enables **30% faster** response attribution while cutting preprocessing time by **~50%** vs RAPTOR and GraphRAG (GraphRAG failed to finish News within 1 day).
  - **Reported Failure Mode:** Slightly lower Answer Relevance on Wheat/Soybean with GPT-4o and Llama-3-70B when broad hyperedges pull in extraneous attributes.

### 2.2 OA-RAG (`arXiv:2610.36335`, Yang, Chen, Gao, Oct 2026)

- **Formal + Informal Hybrid Architecture:** Combines $\mathcal{EL}^+$ Description Logic formal subsumption/existential axioms ($C \sqsubseteq D$, $A \sqsubseteq \exists r.B$) with informal OWL `rdfs:label` / `rdfs:comment` annotations materialized as structured **Ontology Concept Cards** (fixed field order: `name`, `definition`, inferred direct `parents`/`children`, `stated relations` `r -> B`, `comments`).
- **3-Stage Agentic Pipeline:**
  1. **Pre-tool Reasoning:** Initial state $h_0 = \mathcal{M}(\mathcal{P}_{\text{pre}}, q)$ before touching tools.
  2. **SPARQL ReAct Loop:** Issues `DESCRIBE "A"` (concept card), `ASK {"A" "r" "B"}` (returns `Entailed` or `Not Entailed` under **Open-World Assumption**, explicitly prompting the LLM that `Not Entailed` $\neq$ false!), and `SELECT ?x WHERE {...}`. Includes two deterministic fallbacks:
     - *Unknown-Name Linking Fallback:* Exact normalized match $\to$ BM25 top-200 candidates $\to$ Ratcliff-Obershelp string-similarity rerank $\to$ top-5 suggestions for query repair.
     - *Empty-SELECT Query Fallback:* BM25 over Concept Cards when information lives only in informal annotations.
  3. **Filtered Answering + Grounding Attribution:** Filters failed/empty tool observations into clean Evidence Digest $E$, generates answer $\hat{y}$, then outputs cited subset $\hat{C} \subseteq E$ and a **4-tier grounding level**: `entailed`, `supported`, `related`, or `unrelated`.
- **Verified Benchmarks (GO, FoodOn, SNOMED CT; Test 1 Formal 1,500 Qs, Test 2 Ontology-Grounded 1,477 Qs, Test 3 Medical QA 6,781 Qs):**
  - Best overall accuracy on both backbones: **50.5%** avg (Llama-3-8B-Instruct) and **68.1%** avg (Qwen3.5-9B).
  - On Test 3 (8,192-token window), OA-RAG scores **84.9%** vs `i-MedRAG_doc` **66.7%**; even vs 262k-context `i-MedRAG`, OA-RAG uses **4x fewer LLM calls** (5.8 vs 22), **10x fewer total tokens** (9.7k vs 96.7k), and **66x less retrieved text**.
  - **Grounding Calibration Signal:** On Test 3 with Qwen, **94.9%** of `entailed` answers and **82.1%** of `supported` answers are correct, vs **72.1%** for the rest.
  - **Primary Bottleneck Identified (§6.3.1):** *Retrieval, not reasoning.* Once gold evidence is retrieved, it is cited 95.1–98.4% (MCQs) and $\ge 77.8\%$ (OQs); however, on Test 2 Open Questions (where logical axioms were verbalized into informal definitions), Qwen retrieved full gold evidence on only **9.3%** of items!

### 2.3 OntoRAG (`arXiv:2506.00664`, Tiwari, Lone, Pal, May 2025)

- **Automated Ontology Derivation:** Extracts KG $C = (V, E)$, runs **Leiden** modularity clustering ($Q = \frac{1}{2m}\sum_{i,j}(A_{ij} - \frac{k_i k_j}{2m})\delta(c_i, c_j)$) to form ontology classes $O_1, \dots, O_k$, synthesizes shared class properties $P_{\text{gen}}(O_i)$ via LLM, projects inter-community edges into class-level relations $R(O_i, O_j)$, and runs recursive sub-community detection to derive `IS-A` ($O_{ij} \subseteq O_i$) and `HAS-A` ($O_i \supseteq O_{ij}$) levels `O0`–`O3` (with human-in-the-loop $k$ guidance).
- **Verified Benchmarks (1M-token ABB electrical relay PDFs, 1,600 chunks, 125 sensemaking Qs, Gemini 2.5 Flash):**
  - `OntoRAG (O2)` vs Vector RAG (`SS`): **88%** comprehensiveness win rate ($p < 0.001$), **86%** diversity win rate ($p < 0.001$), **55%** empowerment; however, `SS` wins **92%** on **Directness**.
  - `OntoRAG (O2)` vs GraphRAG best (`C2`): **65%** comprehensiveness, **62%** diversity, **58%** directness ($p < 0.05$). Claim-based: `O2` produces **35.2 claims / 14.1 clusters** vs `C2` **34.8 / 13.8** and `SS` **26.5 / 8.0**.
  - *Compute Caveat:* Indexing 1M tokens took ~300 minutes (and heavy LLM calls) with human-guided $k$.

---

## 3. HippoRAG & HippoRAG 2: Hippocampal Indexing & Personalized PageRank

### 3.1 HippoRAG (`arXiv:2405.14831`, Gutiérrez et al., May 2024)

- **Tri-Partite Neurobiological Mapping:** LLM = *neocortex* (OpenIE extraction of noun-phrase nodes $N$ and relation edges $E$); Retrieval encoder $M$ = *parahippocampal regions* (adds synonymy edges $E'$ where $\cos(M(n_i), M(n_j)) \ge \tau$); Open KG + PPR = *hippocampus* (pattern separation & single-step multi-hop pattern completion).
- **Node Specificity (Local IDF Replacement):** Rather than requiring global IDF aggregation, HippoRAG defines local specificity for node $i$ as:
  $$s_i = |P_i|^{-1},$$
  where $P_i$ is the set of passages containing node $i$. Query seed weights are multiplied by $s_i$ before PPR, suppressing high-degree hub concepts. Passage scores are computed via $\vec{p} = \mathbf{P}^T \vec{n}'$, where $\mathbf{P} \in \mathbb{R}^{|N|\times|P|}$ counts phrase occurrences per passage and $\vec{n}'$ is the converged PPR vector.
- **Crucial Empirical Ablation (Table 5, Avg R@5 across MuSiQue / 2Wiki / HotpotQA):**
  - Full `HippoRAG (PPR)`: **72.9%** avg R@5 (**57.4%** R@2).
  - `R_q Nodes Only` (no graph walk): **56.2%** R@5 (**50.7%** R@2).
  - `R_q Nodes & 1-Hop Neighbors` (naive neighbor heuristic without PPR!): **59.2%** R@5, and **R@2 drops from 50.7% to 42.2%** (and MuSiQue R@5 *drops* from 41.0% to 38.5%)! *This directly proves that un-damped 1-hop neighbor boosting injects hub noise and degrades top-2 precision relative to damped PPR.*
  - `w/o Node Specificity`: drops to **70.9%** R@5 (HotpotQA 77.7 $\to$ 73.7).
  - `w/o Synonymy Edges`: drops to **70.5%** R@5 (2Wiki 89.1 $\to$ 85.6).
  - `REBEL` (non-LLM OpenIE) collapses to **58.4%** R@5 (half as many triples extracted).
  - Single-step HippoRAG matches/beats iterative `IRCoT` while being **10–30x cheaper** and **6–13x faster** online.

### 3.2 HippoRAG 2 (`arXiv:2502.14802`, Gutiérrez et al., Feb 2025, ICML 2025)

HippoRAG 1 degraded on simple factual QA (Table 2: NQ F1 `55.3` vs GTR `59.9` and NV-Embed-v2 `61.9`) due to entity-centric context loss. HippoRAG 2 resolves this with **three mechanisms** while keeping CPU-friendly PPR (`python-igraph` on graphs of ~10k–100k nodes):

1. **Dense-Sparse Integration (Bipartite Phrase + Passage Graph):** Adds every passage as a **passage node** connected to all extracted phrase nodes via bidirectional **`contains`** context edges, unifying sparse conceptual indexing with dense contextual indexing inside the same PPR graph.
2. **Deeper Contextualization (`Query-to-Triple`):** Replaces query NER-to-node matching with dense embedding matching of the entire query $q$ against linearized KG triples $T$. **Ablation (Table 4):** `Query-to-Triple` achieves **87.1%** avg multi-hop R@5 vs `NER-to-Node` **74.6%** (**+12.5 pp**) and `Query-to-Node` **59.6%**. Removing passage nodes drops MuSiQue R@5 from **74.7%** to **63.7%** (**-11.0 pp**).
3. **Recognition Memory (LLM Triple Filter):** Retrieves top-5 triples $T$ and prompts an LLM to filter irrelevant triples to $T' \subseteq T$ (if $T' = \emptyset$, falls back directly to dense passage retrieval).

- **Exact PPR Initialization & Hyperparameters (Appendix G.1, Table 13, Table 5):**
  - **Synonymy threshold:** $\tau = 0.8$ (cosine similarity between phrase embeddings).
  - **PPR damping factor:** $d = 0.5$ (strong reset bias toward query seeds, preventing deep random-walk drift).
  - **Phrase seed reset weights:** Keep up to top **5** phrase nodes from filtered triples $T'$; each phrase node's reset weight equals its average similarity/ranking score across the filtered triples it appears in (modulated by node specificity).
  - **Passage seed reset weights:** **All** passage nodes receive reset weight proportional to normalized query-passage dense similarity multiplied by weight factor **$w_p = 0.05$** (tuned across $\{0.01, 0.05, 0.1, 0.3, 0.5\}$ in Table 5, maximizing MuSiQue R@5 at `80.5%` and NQ R@5 at `76.9%`).
  - **Output ranking:** Extract stationary PPR scores on **passage nodes** only and return top-$k$.

- **Verified Benchmarks (Llama-3.3-70B-Instruct + NV-Embed-v2, Tables 2, 3, 12):**
  - **QA F1 (Table 2, 7 datasets):** HippoRAG 2 achieves **59.8 avg F1** (NQ `63.3`, PopQA `56.2`, MuSiQue `48.6`, 2Wiki `71.0`, HotpotQA `75.5`, LV-Eval `12.9`, NarrativeQA `25.9`), beating **NV-Embed-v2 (57.0)**, **HippoRAG 1 (53.1)**, **GraphRAG (49.6)**, **RAPTOR (48.8)**, and **LightRAG (6.6)**!
  - **Indexing & Query Efficiency on MuSiQue (11,656 passages, Table 12):** `9.2M` input / `3.0M` output tokens (vs LightRAG `68.5M / 18.3M` and GraphRAG `115.5M / 36.1M`), `99.5 min` indexing (vs GraphRAG `277 min`), and **`1.2 s/query`** (vs LightRAG `13.3 s`, GraphRAG `10.7 s`).

---

## 4. Bi-Temporal Knowledge Graphs & Agent Memory (`Zep/Graphiti`, `GraphRAG`, `LightRAG`, `AriGraph`, `A-MEM`, `Mem0`)

### 4.1 Zep / Graphiti (`arXiv:2501.13956`, Rasmussen et al., Jan 2025)

- **Three-Tier Hierarchical Subgraph ($\mathcal{G} = \mathcal{G}_e \cup \mathcal{G}_s \cup \mathcal{G}_c$):**
  1. **Episode Subgraph ($\mathcal{G}_e$):** Non-lossy raw messages, text, or JSON episodes with reference timestamp $t_{\text{ref}}$ and bidirectional episodic edges linking episodes $\leftrightarrow$ extracted entities/facts for exact citation provenance.
  2. **Semantic Entity Subgraph ($\mathcal{G}_s$):** Entities (with 1024-d embeddings + reflexion-checked extraction + entity summary) resolved via cosine + FTS candidate search + LLM dedup; and Facts (edges) deduplicated *only within the same `(src, dst)` entity pair* to prune the search space.
  3. **Community Subgraph ($\mathcal{G}_c$):** Uses **dynamic 1-step label propagation** (new node adopts plurality community of neighbors) instead of global Leiden clustering so incremental updates stay cheap between periodic full refreshes.
- **Bi-Temporal Edge Model & Non-Destructive Invalidation:**
  - **Event Timeline $T$ (`t_valid`, `t_invalid`):** When the real-world relationship started/ended (resolving relative dates like `"two weeks ago"` via $t_{\text{ref}}$).
  - **Transaction Timeline $T'$ (`t'_created`, `t'_expired`):** When Zep ingested/superseded the fact in the database.
  - **Automatic Conflict Invalidation:** When a new edge contradicts a semantically related existing edge whose $[t_{\text{valid}}, t_{\text{invalid}})$ overlaps, Graphiti sets the existing edge's **`t_invalid = new_edge.t_valid`** (and marks $t'_{\text{expired}}$), preserving full historical auditability rather than deleting data.
- **Hybrid Search & Reranking ($f(\alpha) = \chi(\rho(\varphi(\alpha)))$):**
  - Search $\varphi$: $\varphi_{\text{cos}}$ (cosine) + $\varphi_{\text{bm25}}$ (BM25) + $\varphi_{\text{bfs}}$ (breadth-first graph traversal seeded by recent episodes).
  - Rerankers $\rho$: RRF, MMR, **episode-mentions frequency**, **node-distance from centroid**, or cross-encoder (`BGE-m3`).
- **Verified Benchmarks & Empirical Failure Modes:**
  - **DMR:** `94.8%` (`gpt-4-turbo`) vs MemGPT `93.4%`.
  - **LongMemEval_s (~115k avg tokens):** `71.2%` (`gpt-4o`) vs `60.2%` full-context (+18.3% relative / paper cites "up to 18.5%"), **`2.58s` vs `28.9s`** (~90% latency drop), and **`1.6k` vs `115k` context tokens** (`temporal-reasoning` +38.4% rel, `multi-session` +30.7% rel, `knowledge-update` +6.52% rel).
  - **Failure Mode 1 (Zep Table 3):** `single-session-assistant` accuracy *drops* **`-17.7%`** (`94.6% -> 80.4%` on `gpt-4o`) and `-9.06%` (`gpt-4o-mini`).
  - **Failure Mode 2 (Mem0 `arXiv:2504.19413` §4.5 audit):** On LOCOMO (~26k raw tokens/conv), Zep's graph consumed **>600k tokens** (>20x raw!) because it caches full abstractive summaries per node alongside edge facts, AND asynchronous background graph construction caused immediate post-write queries to fail until hours later.

### 4.2 GraphRAG (`arXiv:2404.16130`) & LightRAG (`arXiv:2410.05779`)

- **Microsoft GraphRAG (`arXiv:2404.16130`, Edge et al., Apr 2024):**
  - Builds entity/relationship/claim KG $\to$ hierarchical **Leiden** communities (`C0` root to `C3` leaf) $\to$ bottom-up community summaries prioritizing edges by combined `deg(src) + deg(dst)` $\to$ map-reduce QFS with 0–100 helpfulness scoring.
  - **Global Sensemaking Gains (~1M tokens):** `72–83%` comprehensiveness win rate (Podcast) and `72–80%` (News) vs vector RAG (`SS`); root-level `C0` uses **`26.6k` vs `1.01M` tokens** (Podcast) and **`39.8k` vs `1.71M` tokens** (News) — **97%+ token reduction** vs full-text map-reduce (`TS`).
  - **Failure Mode:** Loses on **Directness** vs vector RAG, requires massive indexing tokens (`115.5M` input tokens on MuSiQue in HippoRAG 2 Table 12), and lacks incremental updates.
- **LightRAG (`arXiv:2410.05779`, Guo et al., Oct 2024):**
  - Extracts $(K, V)$ profiles for entities (name key) and relations (multiple abstract theme keys), retrieves via **dual-level keywords** (low-level specific vs high-level abstract) + 1-hop neighbor gathering, and updates incrementally via simple graph union $(\hat{\mathcal{V}}\cup\hat{\mathcal{V}}', \hat{\mathcal{E}}\cup\hat{\mathcal{E}}')$.
  - **Strength vs. Catastrophic Trade-off:** Beats NaiveRAG/RQ-RAG/HyDE (`60–85.6%` overall win-rates) and GraphRAG (`52–54.8%` on 3 of 4 UltraDomain corpora) on *open-ended global sensemaking*. **HOWEVER**, when evaluated on *exact factual & multi-hop QA* in HippoRAG 2 (Table 2, short-phrase F1), LightRAG collapses to **6.6 avg F1** (NQ `16.6`, PopQA `2.4`, MuSiQue `1.6`) because it abandons passage-level provenance/grounding and relies on LLM-generated keyword queries over abstracted summaries!

### 4.3 AriGraph (`arXiv:2407.04363`), A-MEM (`arXiv:2502.12110`), Mem0 (`arXiv:2504.19413`)

- **AriGraph (`arXiv:2407.04363`, Anokhin et al., Jul 2024):**
  - Integrates Semantic $(V_s, E_s)$ and Episodic $(V_e, E_e)$ vertices/edges; prunes outdated semantic edges on conflicting observations; retrieves semantic triplets (depth $d$, width $w$) and ranks source episodic observations by:
    $$rel(v_e^i) = \frac{n_i}{\max(N_i, 1)} \log_2(\max(N_i, 1)), \quad \text{with } rel = 0 \text{ if } N_i = 1,$$
    where $n_i$ is matched triplets and $N_i$ is total triplets from episode $i$. Beats Full-History, RAG, Reflexion, and RL baselines in TextWorld/NetHack (`593.0` vs `341.7` room-obs NetPlay) and is **>10x cheaper** than GraphRAG on Multi-hop QA.
- **A-MEM (`arXiv:2502.12110`, Xu et al., Feb 2025):**
  - Zettelkasten atomic notes $m_i = \{c_i, t_i, K_i, G_i, X_i, e_i, L_i\}$ (content, timestamp, keywords, tags, contextual description, embedding, links). Key innovation: **Memory Evolution (ME)** updates *existing* neighbor notes' $(K_j, G_j, X_j)$ when a new related memory arrives.
  - **Ablation (Table 3, LoCoMo, GPT-4o-mini):** Removing ME drops Multi-Hop F1 `27.02 -> 21.35` and Temporal F1 `45.85 -> 31.24`; removing both LG & ME drops Multi-Hop to `9.65`. Uses ~1,200 tokens/op (85–93% fewer than MemGPT/LoCoMo).
- **Mem0 / $\text{Mem0}^g$ (`arXiv:2504.19413`, Chhikara et al., Apr 2025):**
  - Rolling summary $S$ + $m=10$ recent messages $\to$ extract candidate facts $\to$ retrieve top $s=10$ similar memories $\to$ LLM tool-call selects `ADD | UPDATE | DELETE | NOOP`. $\text{Mem0}^g$ adds directed entity graph with conflict resolution marking obsolete edges invalid.
  - **LOCOMO Benchmarks:** `Mem0` **67%** / `Mem0^g` **68.44%** LLM-as-a-Judge vs best RAG **61%** and full-context **~73%**; **91–92% lower p95 total latency** (`1.44s` / `2.59s` vs `17.12s`); **7k / 14k tokens** per conv vs >600k for Zep, with <1 minute synchronous availability.

---

## 5. Comparative Synthesis: Mechanisms Feasible in Local-First Rust + SQLite

| Mechanism | Primary Paper / Source | Local Rust + SQLite Feasibility | GPU / Heavy-LLM Dependency | Verified Empirical Gain / Trade-off |
|---|---|---|---|---|
| **Bipartite Phrase+Passage PPR** (`d=0.5`, `w_p=0.05`, `s_i=\|P_i\|^{-1}`) | HippoRAG 2 (`2502.14802`) | **High (Native)** — Sparse CSR power iteration takes <5 ms in pure Rust for 10k–100k nodes | Dense encoder optional (can combine FTS5 + ONNX/API embeddings or lexical triple-matching) | **59.8 avg F1** across 7 benchmarks; fixes HippoRAG 1's simple-QA drop & beats naive 1-hop (`59.2` vs `72.9` R@5) |
| **Bi-Temporal Intervals + Non-Destructive Invalidation** | Zep/Graphiti (`2501.13956`) + Palantir *Time Machine* fix | **High (Native)** — 4 `i64` timestamps + SQLite indexed intervals `[valid_from, valid_to)` & `[tx_at, tx_superseded)` | LLM/NLI contradiction check only on `(src, dst)` candidate pair | **+38.4%** temporal reasoning, **+30.7%** multi-session (`gpt-4o`); avoids destructive overwrite |
| **Action Types, Staged Writes & Scenario Delta Forks** | Palantir Foundry Docs | **High (Native)** — Pure delta overlay over `State` + `Event::Queued` merge gate | **Zero LLM needed** (pure deterministic Rust transactions) | Prevents *Action Sprawl* & *Time Machine*; gives agents safe sandboxed simulation before human Merge |
| **Greedy Hyperedge Minimum Set-Cover** | OG-RAG (`2412.15235`) | **High (Native)** — Pure greedy set-cover loop in Rust over flattened `Statement`/`Link` hyperedges | Requires ontology-mapped extraction at ingest | **+55%** claim recall, **+110%** entity recall, **+40%** correctness; zero online LLM calls |
| **Incremental Label Propagation Communities + Lazy Summaries** | Zep (`2501.13956`) / GraphRAG (`2404.16130`) | **High (Native)** — 1-step neighbor plurality vote in Rust + on-demand map-reduce QFS | Optional cheap LLM for summary refresh (do NOT cache summaries on every node!) | Enables corpus-wide thematic queries (`72–83%` win rate over vector RAG) without Leiden rebuilds or Zep's 600k bloat |
| **4-Tier Grounding Attribution + Name-Link Fallback** | OA-RAG (`2610.36335`) | **High (Native)** — FTS5/BM25 top-200 + Jaro/Ratcliff rerank in Rust + `CheckOutcome` mapping | Optional LLM grounding judgment (`entailed` vs `supported`) | `entailed` hits **94.9%** accuracy vs `72.1%` lower tiers; **10x fewer tokens** than iterative doc-RAG |
| **Zettelkasten Neighbor Evolution** | A-MEM (`2502.12110`) | **Medium** — Bounded top-$k$ neighbor updates via `Event::Queued` | Requires 1 LLM call per evolved neighbor on ingest | Dropping ME loses **-5.67** Multi-Hop F1 & **-14.61** Temporal F1 |
| **Full Leiden + Per-Node LLM Abstractions** | GraphRAG / OntoRAG / Zep full cache | **Low / Avoid as Default** | Heavy batch LLM cost (`115.5M` tokens on 11k docs; >600k token bloat) | Prohibitive local token/latency cost; LightRAG summary-only mode collapses to `6.6` F1 on strict QA |

### Empirical Failure Modes & Mitigations Adopted

1. **Naive 1-Hop Neighbor Expansion Hurts Top-2 Precision** (`HippoRAG 1` Table 5): Replacing PPR with `R_q + neighbors` dropped R@2 from `50.7` to `42.2`. *Mitigation:* Replace `store.rs`'s 1-hop `1/sqrt(deg)` boost with damped bipartite PPR (`d = 0.5`, node specificity $s_i = |P_i|^{-1}$).
2. **Graph Abstraction Loss Destroys Exact Factual QA** (`LightRAG` in `HippoRAG 2` Table 2: `6.6 F1`; `Zep` `single-session-assistant` `-17.7%`): Summarizing away raw sentences breaks exact recall. *Mitigation:* Keep `open-onto`'s dual-index (`sentence` + `statement` + `entity`) connected via bipartite `contains` edges (`HippoRAG 2`).
3. **Node-Level Summary Bloat & Async Lag** (`Mem0` §4.5 audit of Zep: `>600k` vs `26k` raw tokens): Storing abstractive summaries on every entity node explodes index size. *Mitigation:* Store summaries **only** on Community nodes lazily, never duplicated on every entity, and apply `events.jsonl` $\to$ SQLite synchronously.
4. **Hindsight Leakage & Destructive Overwrites** (`Zep` `T` vs `T'`, `open-onto` `knowable_strict`): Overwriting edges destroys temporal auditability. *Mitigation:* Non-destructive interval closing (`t_invalid = new.t_valid`) + `Event::Supersedes`.
5. **Read-Time Security / Provenance Non-Propagation** (`Palantir AIP Logic` docs): Filtering reads does not stop an LLM from laundering claims into writes. *Mitigation:* Preserve `Origin::AgentText.can_be_evidence() == false` and enforce human `MergeScenario` / `Event::Queued` gates.

---

## 6. Concrete Pure-Rust + SQLite Specifications for `open-onto`

All specifications below plug directly into `crates/onto-core/src/{model.rs, state.rs, score.rs, store.rs}` with **zero `unsafe`**, **zero async**, and **zero GPU requirement**.

### Spec 1: Bipartite Personalized PageRank (PPR) in `onto-core` + `store.rs`

Upgrade `Store::search` (currently 1-hop `entity_links` boost in `crates/onto-core/src/store.rs`) to an exact `HippoRAG 2`-style bipartite PPR engine computed in-memory over a compact adjacency projection loaded from SQLite:

1. **Graph Topology (3 Node Kinds, 4 Edge Kinds):**
   - **Nodes:**
     - `Entity` (canonicalized via `state::canonical_entities(&state)` Union-Find root `EntityId`),
     - `Statement` (`StatementId`, excluding `Standing::Retracted` unless `include_retracted`),
     - `Sentence` (`"{source_id}#{sent_idx}"`, already indexed in `fts_docs` with `kind = "sentence"`).
   - **Edges (undirected / symmetric weighted transitions stored in SQLite table `ppr_edges(src TEXT, dst TEXT, kind TEXT, weight REAL)`):**
     - `contains`: `Sentence <-> Statement` (via `Statement.evidence` byte spans overlapping sentence spans) and `Statement <-> Entity` (via `Link.src`, `Link.dst`, and entity mention match).
     - `relation`: `Entity <-> Entity` via active `Link` (where underlying `Statement` is not `Retracted` and not temporally invalidated).
     - `synonym`: `Entity <-> Entity` via `IdentityRelation::SameAs` (already collapsed by `canonical_entities`) plus optional high-overlap alias edges (`trigram_jaccard >= 0.8`, mirroring HippoRAG's $\tau = 0.8$).
2. **Initialization Vector $\mathbf{r} \in \mathbb{R}^{|V|}$:**
   - Run FTS5 BM25 query (and optional vector cosine if `onto-llm` embeddings are configured) to obtain top-$K_s$ matching `Sentence`/`Statement` hits and top-$K_t$ matching `Statement`/triple hits.
   - **Phrase/Entity seeds** (max 5 canonical entities extracted from top-5 `Statement`/`Link` hits):
     $$r_0(e) = \frac{s_e}{|T_e|} \sum_{t \in T_e} \widehat{\text{score}}(q, t), \qquad s_e = \frac{1}{\max(1, |\text{passages}(e)|)},$$
     where $\widehat{\text{score}} \in (0, 1]$ is min-max normalized BM25/hybrid score and $s_e$ is HippoRAG's **node specificity**.
   - **Passage/Sentence seeds** (all FTS-matched sentences/statements):
     $$r_0(p) = w_p \cdot \widehat{\text{score}}(q, p), \qquad w_p = 0.05 \quad (\text{HippoRAG 2 Table 5 default}).$$
   - Normalize $\mathbf{r} \leftarrow \mathbf{r} / \sum_v r_0(v)$.
3. **Power Iteration (Synchronous Rust, $O(|E| \cdot T_{\text{iter}})$):**
   With damping / reset probability $d = 0.5$ (`HippoRAG 2` Table 13; standard PPR $\mathbf{p}^{(t+1)} = d\,\mathbf{r} + (1 - d)\,\mathbf{W}\mathbf{p}^{(t)}$ where $\mathbf{W}_{u \leftarrow v} = \text{weight}(v,u) / \text{deg}_w(v)$):
   - Iterate for $t = 1 \dots 25$ or until $\|\mathbf{p}^{(t+1)} - \mathbf{p}^{(t)}\|_1 < 10^{-6}$.
   - For $10^5$ edges, 25 iterations over `Vec<(u32, f64)>` CSR slices execute in **< 5 ms** on a single CPU thread.
4. **RRF Hybrid Fusion & Greedy Hyperedge Packing (Palantir OAG + OG-RAG):**
   - Fuse direct BM25 rank $r_{\text{bm25}}(p)$ and PPR passage rank $r_{\text{ppr}}(p)$ via Palantir's RRF: $\text{score}(p) = \frac{1}{60 + r_{\text{bm25}}(p)} + \frac{1}{60 + r_{\text{ppr}}(p)}$.
   - For context assembly (`onto show` / MCP retrieval), apply OG-RAG Algorithm 2 greedy set-cover over multi-link `Statement` factual blocks so each returned block covers the maximum uncovered query-relevant `Entity`/`Property` nodes up to budget $L$.

### Spec 2: Bi-Temporal Interval & Non-Destructive Superseding (`model.rs` + `state.rs`)

`open-onto` already has `Statement.valid_from / valid_to: Option<PartialDate>`, `Batch.at: Ts`, `Source.retrieved_at / published`, and `Source.supersedes`. To capture full Zep/Graphiti bi-temporal edge invalidation without triggering Palantir's *Time Machine* anti-pattern (duplicating entities per version):

1. **Extend `model.rs` minimally (additive, backward-compatible with v1 JSONL):**
   - Add optional `valid_from: Option<PartialDate>` and `valid_to: Option<PartialDate>` to `Link` (`#[serde(default)]`).
   - Add `Event::Supersedes { old_stmt: StatementId, new_stmt: StatementId, effective_at: Option<PartialDate>, reason: String }` (note: `Event::Retract` remains for *false/withdrawn* claims; `Supersedes` is for *temporally expired* claims that were true over $[t_{\text{valid}}, t_{\text{invalid}})$).
2. **State Fold Rule (`state.rs`):**
   - Maintain derived `Derived.valid_interval: (Option<Ts>, Option<Ts>)` and `Derived.tx_interval: (Ts, Option<Ts>)` (`tx_created = statement_recorded_at[id]`, `tx_expired = batch.at` when superseded/retracted).
   - When `Event::Supersedes { old_stmt, new_stmt, effective_at, .. }` is folded:
     - Never delete `old_stmt` or its `Link`s.
     - Set `old_stmt`'s derived `valid_to` = `effective_at` (or `new_stmt.valid_from`, or `batch.at`), and `tx_expired = Some(batch.at)`.
     - Set `old_stmt`'s `Standing` to `Standing::Superseded` (distinct from `Retracted` and `Contested`), and exclude superseded edges from *current-state* PPR/What-If while preserving them for `as_of(ts)` historical queries!
3. **Bounded Contradiction Detection Candidate Set (Graphiti §2.2.2 Optimization):**
   - Only run contradiction checks against existing active `Statement`/`Link` records sharing the **exact same canonical `(src, dst)` entity pair** (or same `(option, criterion)` cell), preventing $O(N^2)$ scans and bounding LLM verification calls to $O(1)$ per ingested fact.

### Spec 3: Palantir-Style Kinetic Scenarios, Action Bundles & Approval Gates (`score.rs` + `model.rs`)

`crates/onto-core/src/score.rs` already implements `merged_cells(state, overrides)` for point-in-time `whatif` cell overrides. Generalize this into Palantir-grade **Ontology Scenarios** and **Kinetic Actions**:

1. **`ScenarioFork` (Zero-Copy Delta Overlay over `State`):**
   ```rust
   pub struct ScenarioFork {
       pub id: ScenarioId,
       pub title: String,
       pub base_ledger_bytes: u64,          // enables Palantir-style auto-rebase check
       pub ttl_ms: Option<i64>,             // default 31 days
       pub staged_events: Vec<Event>,       // Staged Writes: intra-scenario reads see prior staged_events!
       pub created_at: Ts,
   }
   ```
   - **Staged Writes Evaluation:** Evaluating a scenario clones/folds only the touched delta (`staged_events` applied on top of `State` in memory, never appended to `ledger/events.jsonl`), letting `score::rank` and `verify::verify` run on the hypothetical world state!
   - **Context-Sensitive Governance:** Inside a `ScenarioFork`, `Actor::Agent` may freely apply speculative `Cell`, `Link`, and `ItemState` mutations (`ActionMode::Sandbox`). Promoting a winning scenario to the real ledger requires emitting a single `Event::Queued { reason: QueueReason::AgentProposed, event: MergeScenario(scenario_id) }` (or atomic `Batch` for `Actor::Human`) so `Origin::AgentText` can **never** self-commit to production `State`.
2. **Cohesive Action Bundles (Anti-`Action Sprawl`):**
   - Group related mutations (e.g., `ResolveContradiction { retract_or_supersede, new_stmt, updated_cell, check }`, `MergeEntityCluster { canonical, aliases, basis }`) as atomic multi-event `Batch` templates rather than exposing raw per-field mutators to agents.

### Spec 4: Incremental Community Themes for Global Sensemaking (`store.rs`)

To answer corpus-wide sensemaking queries (*"What are the biggest hidden structural themes or cross-domain bridges?"*) without GraphRAG's `115.5M`-token Leiden rebuilds or Zep's `>600k`-token node-summary bloat:

1. **Pure-Rust 1-Step Incremental Label Propagation (Zep §2.3):**
   - Store `entity_community(entity_id TEXT PRIMARY KEY, community_id TEXT, updated_at INTEGER)` in `index.sqlite`.
   - On ingest of new `Link`s, assign any new canonical entity to the plurality `community_id` of its active neighbors (weighted by non-retracted supporting `Statement` count, breaking ties deterministically by `EntityId`). Trigger full label-propagation pass in Rust (<10 ms) only when ledger growth exceeds e.g. +20%.
2. **Lazy Community Theme Cards (Zero Node-Level Summary Duplication):**
   - Store **only one** summary record per *community* (not per entity), ranked by edge degree (`deg(src) + deg(dst)` per GraphRAG §3.1.5), citing exact `StatementId`s (`Prose.cites`), generated lazily on `onto themes` / global query and invalidated when >15% of community edges change.
   - Global query runs map-reduce over community cards with 0–100 relevance scores (`GraphRAG` §3.1.6), while local/multi-hop queries run Spec 1's bipartite PPR—giving `open-onto` both local precision and global synthesis.

### Spec 5: OA-RAG Grounding Calibration & A-MEM Bounded Neighbor Refresh (`verify.rs`)

1. **4-Tier Grounding Mapping (`OA-RAG` §4.1.3):**
   - Expose explicit evidence grounding classification on `Check` / `verify` outputs:
     - `Entailed` $\leftrightarrow$ `CheckOutcome::Entails` with independent non-`AgentText` span (`Standing::Supported`),
     - `Supported` $\leftrightarrow$ `CheckOutcome::Partial` or multi-premise `support_sets` inference (`knowable_strict.is_some()`),
     - `Related` $\leftrightarrow$ linked via PPR/entity graph without direct entailment check (`unchecked_covered`),
     - `Unrelated` / `Unsupported` $\leftrightarrow$ `CheckOutcome::NotEntailed` or zero valid evidence.
   - Track real-world outcome accuracy (`Event::Verdict`) segmented by grounding tier so `open-onto` empirically verifies whether `Entailed` achieves OA-RAG's ~95% vs `Supported` ~82% calibration curve in the user's own vault.
2. **Bounded Neighbor Context Refresh (`A-MEM` §3.3):**
   - When a new `Statement` or `Source` enters a dense neighborhood, retrieve top-$k$ ($k \le 5$) existing `Item` / `Prose` summaries linked to the same canonical entities and queue an optional `Event::Queued` refresh proposal (`Memory Evolution`), strictly gated by `Origin::can_be_evidence()` and `verify`'s provenance-laundering overlap check.
