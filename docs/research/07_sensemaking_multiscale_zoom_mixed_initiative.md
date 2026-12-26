# Human-AI Sensemaking, Multi-Scale Semantic Zoom, Mixed-Initiative Proactivity, and Perspective Shifting for `open-onto`

> **Prepared by:** Hydrogen-7 (Primary-Source Research Agent) · **Date:** 2026-12-26  
> **Target System:** `open-onto` (`.`, `#![forbid(unsafe_code)]`, 100% synchronous Rust + append-only `ledger/events.jsonl` + SQLite FTS5 WAL + ownership-flipped Obsidian Wiki + MCP)  
> **Design Mandate:** Make `open-onto` feel like a **blazingly fast wide-angle telescope + ambient radar** that opens both human and model eyes wider—not a slow, bureaucratic form-checker that cages exploration.  
> **Integrity Policy:** Every paper title, author list, year, venue, DOI/arXiv ID, and empirical metric below was directly verified via arXiv/DataCite/CrossRef APIs or primary-source inspection during this research session.

---

## Executive Thesis: Two Hemispheres — "Wide-Aperture Explorer + Silent Honest Compass"

Two empirical truths from 2021–2026 HCI and LLM research resolve the apparent tension between **speed/openness** and **epistemic rigor**:

1. **Bureaucratic friction kills exploration and flow, while premature single-answer convergence blinds both humans and models.**
   - *Buçinca et al.* ([DOI: 10.1145/3449287](https://doi.org/10.1145/3449287)) proved that forcing deliberate friction reduces overreliance, **but** generates the *lowest user satisfaction*.
   - *Luminate* ([arXiv:2310.12953](https://arxiv.org/abs/2310.12953)) and *Artificial Hivemind* ([arXiv:2510.22954](https://arxiv.org/abs/2510.22954)) show that standard linear LLM interfaces pull users rapidly into a narrow, homogenized tunnel.
   - *PITCH* ([arXiv:2610.25896](https://arxiv.org/abs/2610.25896)) shows that LLMs deciding live when to intervene chime in **prematurely 46.4% of the time** (dropping timing accuracy from 57.8% retrospective to **19.0% live**), with **93%** of reasoning traces citing mere relevance while ignoring waiting/timing cost.
2. **Yet removing all structure causes "epistemic incompleteness" and ungrounded reframing failure.**
   - *Kaur, Lyu, & Shah* ([arXiv:2602.15259](https://arxiv.org/abs/2602.15259)) show that when users face *unknown unknowns*, purely reactive tools stay blind—proactivity is an **epistemic necessity**, provided it is **behaviorally grounded**.
   - *Shin et al.* (CHI '25, [arXiv:2503.01631](https://arxiv.org/abs/2503.01631)) proved in an $N=280$ experiment that **generic LLM "problem reframing" yields zero quality gain** and lowers agency for less-experienced users. Reframing only works when grounded in **explicit dimensional matrices** (*Luminate*, *Selenite*), **cross-disciplinary/analogical structure mapping** (*DiscipLink*, *BioSpark*, *AbstractExplorer*), or **user-steered multi-perspective deliberation** (*Perspectra*).

**Architectural Conclusion for `open-onto`:** Separate **Aperture (Exploration)** from **Calibration (Verification)** into two asymmetric hemispheres:
- **Hemisphere A — Wide-Aperture Explorer (Zero-Cage, Sub-10ms Local Fast Path):** Unchained divergent ideation (*CreativeDC*), instant **3-scale Semantic Zoom** (`Macro Panorama` ↔ `Meso Mechanism/Matrix` ↔ `Micro Verbatim Span`, zero Mem0/Zep token bloat), cross-lens perspective rotation, and non-blocking ambient radar sparks.
- **Hemisphere B — Silent Honest Compass (Non-Coercive Epistemic Tagging):** Quietly tags every node (`VerbatimVerified | DerivedSupported | SpeculativeSpark | AgentTextOnly`), runs background/on-demand `Check` entailment and bi-temporal checks, and **only pauses** (*Morae*-style) at irreversible promotion/decision forks (`onto inbox` / `Chosen` with overlapping `RankRange`).

---

## 0. Verified Primary Source Registry

| Short Name | Exact Verified Title | Authors | Year / Venue | Verified Identifier |
|---|---|---|---|---|
| **Engelbart (1962)** | *Augmenting Human Intellect: A Conceptual Framework* | D. C. Engelbart | 1962 (SRI / AFOSR-3223) | [DOI: 10.21236/ad0289565](https://doi.org/10.21236/ad0289565) |
| **Horvitz (1999)** | *Principles of mixed-initiative user interfaces* | Eric Horvitz | 1999 (ACM CHI '99) | [DOI: 10.1145/302979.303030](https://doi.org/10.1145/302979.303030) |
| **Pirolli & Card (2005)** | *The Sensemaking Process and Leverage Points for Analyst Technology as Identified Through Cognitive Task Analysis* | Peter Pirolli, Stuart K. Card | 2005 (Int. Conf. Intelligence Analysis, Vol. 5, pp. 2–4) | [MITRE Proceedings PDF](https://analysis.mitre.org/proceedings/Final_Papers_Files/206_Camera_Ready_Paper.pdf) |
| **Buçinca et al. (2021)** | *To Trust or to Think: Cognitive Forcing Functions Can Reduce Overreliance on AI in AI-assisted Decision-making* | Zana Buçinca, Maja Barbara Malaya, Krzysztof Z. Gajos | 2021 (PACMHCI / CSCW) | [DOI: 10.1145/3449287](https://doi.org/10.1145/3449287) · [arXiv:2102.09692](https://arxiv.org/abs/2102.09692) |
| **Threddy (2022)** | *Threddy: An Interactive System for Personalized Thread-based Exploration and Organization of Scientific Literature* | Hyeonsu B. Kang, Joseph Chee Chang, Yongsung Kim, Aniket Kittur | 2022 (ACM UIST '22) | [DOI: 10.1145/3526113.3545660](https://doi.org/10.1145/3526113.3545660) · [arXiv:2208.03455](https://arxiv.org/abs/2208.03455) |
| **Sensecape (2023)** | *Sensecape: Enabling Multilevel Exploration and Sensemaking with Large Language Models* | Sangho Suh, Bryan Min, Srishti Palani, Haijun Xia | 2023 (ACM UIST '23) | [DOI: 10.1145/3586183.3606756](https://doi.org/10.1145/3586183.3606756) · [arXiv:2305.11483](https://arxiv.org/abs/2305.11483) |
| **Graphologue (2023)** | *Graphologue: Exploring Large Language Model Responses with Interactive Diagrams* | Peiling Jiang, Jude Rayan, Steven P. Dow, Haijun Xia | 2023 (ACM UIST '23) | [DOI: 10.1145/3586183.3606737](https://doi.org/10.1145/3586183.3606737) · [arXiv:2305.11473](https://arxiv.org/abs/2305.11473) |
| **Synergi (2023)** | *Synergi: A Mixed-Initiative System for Scholarly Synthesis and Sensemaking* | Hyeonsu B. Kang, Tongshuang Wu, Joseph Chee Chang, Aniket Kittur | 2023 (ACM UIST '23) | [DOI: 10.1145/3586183.3606759](https://doi.org/10.1145/3586183.3606759) · [arXiv:2308.07517](https://arxiv.org/abs/2308.07517) |
| **Selenite (2024)** | *Selenite: Scaffolding Online Sensemaking with Comprehensive Overviews Elicited from Large Language Models* | Michael Xieyang Liu, Tongshuang Wu, Tianying Chen, Franklin Mingzhe Li, Aniket Kittur, Brad A. Myers | 2024 (ACM CHI '24) | [DOI: 10.1145/3613904.3642149](https://doi.org/10.1145/3613904.3642149) · [arXiv:2310.02161](https://arxiv.org/abs/2310.02161) |
| **Luminate (2024)** | *Luminate: Structured Generation and Exploration of Design Space with Large Language Models for Human-AI Co-Creation* | Sangho Suh, Meng Chen, Bryan Min, Toby Jia-Jun Li, Haijun Xia | 2024 (ACM CHI '24) | [DOI: 10.1145/3613904.3642400](https://doi.org/10.1145/3613904.3642400) · [arXiv:2310.12953](https://arxiv.org/abs/2310.12953) |
| **CoQuest (2024)** | *How AI Processing Delays Foster Creativity: Exploring Research Question Co-Creation with an LLM-based Agent* | Yiren Liu, Si Chen, Haocong Cheng, Mengxia Yu, Xiao Ran, Andrew Mo, Yiliu Tang, Yun Huang | 2024 (ACM CHI '24) | [DOI: 10.1145/3613904.3642698](https://doi.org/10.1145/3613904.3642698) · [arXiv:2310.06155](https://arxiv.org/abs/2310.06155) |
| **PaperWeaver (2024)** | *PaperWeaver: Enriching Topical Paper Alerts by Contextualizing Recommended Papers with User-collected Papers* | Yoonjoo Lee, Hyeonsu B. Kang, Matt Latzke, Juho Kim, Jonathan Bragg, Joseph Chee Chang, Pao Siangliulue | 2024 (ACM CHI '24) | [DOI: 10.1145/3613904.3642196](https://doi.org/10.1145/3613904.3642196) |
| **DiscipLink (2024)** | *DiscipLink: Unfolding Interdisciplinary Information Seeking Process via Human-AI Co-Exploration* | Chengbo Zheng, Yuanhao Zhang, Zeyu Huang, Chuhan Shi, Minrui Xu, Xiaojuan Ma | 2024 (ACM UIST '24) | [DOI: 10.1145/3654777.3676366](https://doi.org/10.1145/3654777.3676366) · [arXiv:2408.00447](https://arxiv.org/abs/2408.00447) |
| **RAPTOR (2024)** | *RAPTOR: Recursive Abstractive Processing for Tree-Organized Retrieval* | Parth Sarthi, Salman Abdullah, Aditi Tuli, Shubh Khanna, Anna Goldie, Christopher D. Manning | 2024 (ICLR '24) | [arXiv:2401.18059](https://arxiv.org/abs/2401.18059) |
| **AsyncLM (2024)** | *Asynchronous LLM Function Calling* | In Gim, Seung-seob Lee, Lin Zhong | 2024 | [arXiv:2412.07017](https://arxiv.org/abs/2412.07017) |
| **AbstractExplorer (2025)** | *AbstractExplorer: Leveraging Structure-Mapping Theory to Enhance Comparative Close Reading at Scale* | Ziwei Gu, Joyce Zhou, Ning-Er (Nina) Lei, Jonathan K. Kummerfeld, Mahmood Jasim, Narges Mahyar, Elena L. Glassman | 2025 (ACM UIST '25) | [DOI: 10.1145/3746059.3747773](https://doi.org/10.1145/3746059.3747773) |
| **Lee et al. (2025)** | *The Impact of Generative AI on Critical Thinking: Self-Reported Reductions in Cognitive Effort and Confidence Effects From a Survey of Knowledge Workers* | Hao-Ping (Hank) Lee, Advait Sarkar, Lev Tankelevitch, Ian Drosos, Sean Rintel, Richard Banks, Nicholas Wilson | 2025 (ACM CHI '25) | [DOI: 10.1145/3706598.3713778](https://doi.org/10.1145/3706598.3713778) |
| **Drosos et al. (2025)** | *"It makes you think": Provocations Help Restore Critical Thinking to AI-Assisted Knowledge Work* | Ian Drosos, Advait Sarkar, Xiaotong (Tone) Xu, Neil Toronto | 2025 | [arXiv:2501.17247](https://arxiv.org/abs/2501.17247) |
| **Shin et al. (2025)** | *No Evidence for LLMs Being Useful in Problem Reframing* | Joongi Shin, Anna Polyanskaya, Andrés Lucero, Antti Oulasvirta | 2025 (ACM CHI '25) | [arXiv:2503.01631](https://arxiv.org/abs/2503.01631) |
| **BioSpark (2025)** | *BioSpark: Beyond Analogical Inspiration to LLM-augmented Transfer* | Hyeonsu B. Kang, David Chuan-En Lin, Yan-Ying Chen, Matthew K. Hong, Nikolas Martelaro, Aniket Kittur | 2025 | [arXiv:2503.09838](https://arxiv.org/abs/2503.09838) |
| **Inkspire (2025)** | *Inkspire: Supporting Design Exploration with Generative AI through Analogical Sketching* | David Chuan-En Lin, Hyeonsu B. Kang, Nikolas Martelaro, Aniket Kittur, Yan-Ying Chen, Matthew K. Hong | 2025 | [arXiv:2501.18588](https://arxiv.org/abs/2501.18588) |
| **Perspectra (2025)** | *Perspectra: Choosing Your Experts Enhances Critical Thinking in Multi-Agent Research Ideation* | Yiren Liu, Viraj Shah, Sangho Suh, Pao Siangliulue, Tal August, Yun Huang | 2025 | [arXiv:2509.20553](https://arxiv.org/abs/2509.20553) |
| **CodeZoom (2025)** | *Code Semantic Zooming* | Jinsheng Ba, Sverrir Thorgeirsson, Zhendong Su | 2025 | [arXiv:2510.06452](https://arxiv.org/abs/2510.06452) |
| **Artificial Hivemind (2025)** | *Artificial Hivemind: The Open-Ended Homogeneity of Language Models (and Beyond)* | Liwei Jiang et al. | 2025 | [arXiv:2510.22954](https://arxiv.org/abs/2510.22954) |
| **CreativeDC (2025)** | *Enhancing Diversity of LLM-Generated Educational Tasks* | Manh Hung Nguyen, Sebastian Tschiatschek, Adish Singla | 2025 | [arXiv:2512.23601](https://arxiv.org/abs/2512.23601) |
| **Morae (2025)** | *Morae: Proactively Pausing UI Agents for User Choices* | Yi-Hao Peng, Dingzeyu Li, Jeffrey P. Bigham, Amy Pavel | 2025 (ACM UIST '25) | [arXiv:2508.21456](https://arxiv.org/abs/2508.21456) |
| **Zep / Graphiti (2025)** | *Zep: A Temporal Knowledge Graph Architecture for Agent Memory* | Preston Rasmussen, Pavlo Paliychuk, Travis Beauvais, Jack Ryan, Daniel Chalef | 2025 | [arXiv:2501.13956](https://arxiv.org/abs/2501.13956) |
| **Mem0 (2025)** | *Mem0: Building Production-Ready AI Agents with Scalable Long-Term Memory* | Prateek Chhikara, Dev Khant, Saket Aryan, Taranjeet Singh, Deshraj Yadav | 2025 | [arXiv:2504.19413](https://arxiv.org/abs/2504.19413) |
| **Kaur, Lyu, & Shah (2026)** | *Knowing Isn't Understanding: Re-grounding Generative Proactivity with Epistemic and Behavioral Insight* | Kirandeep Kaur, Xingda Lyu, Chirag Shah | 2026 | [arXiv:2602.15259](https://arxiv.org/abs/2602.15259) |
| **Contexty (2026)** | *Contexty: Capturing and Organizing In-situ Thoughts for Context-Aware AI Support* | Yoonsu Kim, Chanbin Park, Kihoon Son, Saelyne Yang, Juho Kim | 2026 | [arXiv:2604.11067](https://arxiv.org/abs/2604.11067) |
| **CanvasConvo (2026)** | *Conversations in Space: Non-Linear LLM Interaction in Everyday Use* | Rifat Mehreen Amin, Alperen Adatepe, Daniela Fernandes, Daniel Buschek, Andreas Butz | 2026 | [arXiv:2605.15848](https://arxiv.org/abs/2605.15848) |
| **ProActor (2026)** | *ProActor: Timing-Aware Reinforcement Learning for Proactive Task Scheduling Agents* | Lei Ding, Bin He, Chenguang Wang, Yang Liu | 2026 | [arXiv:2605.24900](https://arxiv.org/abs/2605.24900) |
| **VisCanvas (2026)** | *VisCanvas: A Node-Based Interface for Exploratory Visualization Authoring with LLMs* | Yuki Ueno, Bretho Danzy, Zhuojun Jiang, Chris Bryan | 2026 | [arXiv:2607.21886](https://arxiv.org/abs/2607.21886) |
| **Live Tables (2026)** | *Understanding the Role of AI-Enabled Live Tables in Scholarly Sensemaking* | Yudong Huang, John Strus, Mark Roman Miller | 2026 (ACM UIST '26) | [DOI: 10.1145/3830398.3830689](https://doi.org/10.1145/3830398.3830689) |
| **Proactive AI (2026)** | *Proactive AI: From Turns to Replannable Dialogue Timelines* | Zijie Yang | 2026 | [arXiv:2610.05159](https://arxiv.org/abs/2610.05159) |
| **PITCH (2026)** | *When Should AI Chime In? Benchmarking Timely Contribution of Proactive Agents in Multi-Party Chat* | Ruotong Wang, Brian S. Yu, Xinyi Zhou, Joseph Chee Chang, Pao Siangliulue, Jonathan Bragg, Liwei Jiang, Amy X. Zhang | 2026 | [arXiv:2610.25896](https://arxiv.org/abs/2610.25896) |

---

## 1. LLM-Augmented Sensemaking & Information Foraging Loops

### 1.1 Foundational Cognitive Loop (Engelbart 1962 → Pirolli & Card 2005)
- **Engelbart (1962, [DOI: 10.21236/ad0289565](https://doi.org/10.21236/ad0289565)):** Framed computing not as replacement automation, but as an **H-LAM/T** system (*Human using Language, Artifacts, Methodology, in which he is Trained*) whose purpose is to increase human capability to grasp complex situations through externalized symbols, trails, and multi-view structuring.
- **Pirolli & Card (2005):** Formalized intelligence sensemaking via cognitive task analysis as two coupled bidirectional loops:
  1. **Information Foraging Loop:** *External Data → Shoebox → Evidence File* (searching, filtering, extracting snippets/leads with minimal friction).
  2. **Sensemaking Loop:** *Schema → Hypotheses → Presentation* (building mental models/schemas, testing competing explanations, and cycling back to forage when anomalies break the schema).
  - **Key Leverage Point:** Analysts lose the most time and insight at the **interface between foraging and schema formation**—either drowning in unorganized raw snippets or locking onto a single premature schema too early.

### 1.2 Why Linear Chat Fails Sensemaking — And What CHI/UIST 2022–2026 Found
Across seven landmark UIST/CHI systems, a consistent empirical pattern emerges:

1. **Non-Linear Spatialization & Bidirectional Foraging–Sensemaking (*Sensecape*, *Graphologue*, *CanvasConvo*, *VisCanvas*):**
   - *Sensecape* (UIST '23, [arXiv:2305.11483](https://arxiv.org/abs/2305.11483)) demonstrated that linear chat forces users to scroll and re-prompt instead of building hierarchical knowledge; externalizing **multilevel abstraction** on a canvas enabled users to explore **more topics** and switch fluidly between foraging and sensemaking.
   - *Graphologue* (UIST '23, [arXiv:2305.11473](https://arxiv.org/abs/2305.11473)) converted linear LLM text into interactive entity-relation diagrams in real time so users can branch context-specific queries directly off diagram nodes.
   - *CanvasConvo* (2026, [arXiv:2605.15848](https://arxiv.org/abs/2605.15848), 5-day field deployment, $N=24$) proved that **chat and canvas are complementary, not mutually exclusive**: users kept linear chat for active turn-taking while using the synchronized spatial canvas for **overview, revisitation, and branching alternatives**.
   - *VisCanvas* (2026, [arXiv:2607.21886](https://arxiv.org/abs/2607.21886), $N=20$) confirmed that node-based branching/merging supports **more diverse data interactions** than chat without increasing cognitive load.

2. **Show Dimensions & Criteria Upfront—Not One Premature Answer (*Selenite*, *Luminate*, *Live Tables*):**
   - *Selenite* (CHI '24, [arXiv:2310.02161](https://arxiv.org/abs/2310.02161), 3 studies) solved the sensemaking cold-start problem by eliciting a **comprehensive overview of options and criteria** upfront, then adapting dynamically as the user reads—significantly accelerating information processing and comprehension.
   - *Luminate* (CHI '24, [arXiv:2310.12953](https://arxiv.org/abs/2310.12953), $N=14$ professional writers) showed that standard chat induces **rapid premature convergence** on 1–2 answers; generating a **structured design space (dimensions/axes first)** lets users sweep across the latent space before narrowing.
   - *AI-Enabled Live Tables* (UIST '26, [DOI: 10.1145/3830398.3830689](https://doi.org/10.1145/3830398.3830689)) reinforce tabular cross-source comparison as a core sensemaking primitive—directly validating `open-onto`'s `Item`/`Criterion`/`Cell` matrix (`score.rs`), *provided* it runs rapidly on-demand rather than acting as a mandatory gate.

3. **In-Flow Threading & Cognitive Trace Capture (*Threddy*, *Synergi*, *PaperWeaver*, *Contexty*):**
   - *Threddy* (UIST '22, [arXiv:2208.03455](https://arxiv.org/abs/2208.03455)) and *Synergi* (UIST '23, [arXiv:2308.07517](https://arxiv.org/abs/2308.07517)) show that scholars want **mixed-initiative thread expansion** right inside their reading flow (user supplies seeds → graph/LLM expands threads-and-subthreads → user prunes/customizes), broadening perspectives and curiosity.
   - *PaperWeaver* (CHI '24, [DOI: 10.1145/3613904.3642196](https://doi.org/10.1145/3613904.3642196)) enriches alerts by **contextualizing new incoming items against what the user already collected**—turning passive notifications into relational insight.
   - *Contexty* (2026, [arXiv:2604.11067](https://arxiv.org/abs/2604.11067), $N=12$) shows that capturing lightweight in-situ user snippets (without interrupting flow) and letting users inspect/organize them yielded **78.1% preference** for snippet-grounded AI responses and higher authorship/control.
   - *CoQuest* (CHI '24, [arXiv:2310.06155](https://arxiv.org/abs/2310.06155), $N=20$) found that **breadth-first** exploration was rated more creative and trustworthy at completion, while **depth-first** felt more creative mid-task—and parallel multi-option visibility gave users stronger sense of control.

---

## 2. Multi-Scale Semantic Zoom & Hierarchical Context Views (Without Token Bloat)

### 2.1 Empirical Lessons on Semantic Zoom Granularity
Recent HCI systems converge on **3–4 explicit zoom strata** as the sweet spot for human+LLM sensemaking:
- **CanvasConvo (2026, [arXiv:2605.15848](https://arxiv.org/abs/2605.15848)):** Uses four semantic zoom levels—`Cluster` → `Minimal` → `Compact` → `Full`—so users inspect global topology without loading every verbatim message.
- **CodeZoom (2025, [arXiv:2510.06452](https://arxiv.org/abs/2510.06452), $N=26$ within-subjects):** Inserts an intermediate semantic abstraction layer (pseudocode) between natural-language intent and raw code; matched Claude Code on usability while **>90% of participants reported greater control over design decisions**.
- **AbstractExplorer (UIST '25, [DOI: 10.1145/3746059.3747773](https://doi.org/10.1145/3746059.3747773)):** Applies Gentner's **Structure-Mapping Theory** to enable comparative close reading at scale—aligning shared relational schemas across documents so users zoom from cross-paper structural patterns straight down to aligned verbatim excerpts.
- **RAPTOR (ICLR '24, [arXiv:2401.18059](https://arxiv.org/abs/2401.18059)):** Demonstrates computationally that organizing text into a **recursive multi-level abstraction tree** (leaf chunks ↔ clustered summaries) lets inference-time retrieval pull macro themes and micro facts simultaneously (+20% absolute accuracy with GPT-4 on QuALITY).

### 2.2 Avoiding the 600k-Token Memory Bloat Trap
As documented in [02_palantir_oag_bitemporal_memory.md](docs/research/02_palantir_oag_bitemporal_memory.md), duplicating abstractive summaries onto every entity node causes massive index and context bloat (*Mem0* [arXiv:2504.19413](https://arxiv.org/abs/2504.19413) benchmarked Zep at >600k tokens vs 7k–14k tokens for selective extraction, while *HippoRAG 2* [arXiv:2502.14802](https://arxiv.org/abs/2502.14802) showed that losing raw sentences collapses exact QA F1 to `6.6`).

**`open-onto`'s Zero-Bloat 3-Scale Zoom Architecture (Pure Rust + SQLite, `< 10 ms`):**
Instead of storing bloated LLM prose per node, `open-onto` derives three crisp views **on demand** directly from its existing `State` + SQLite FTS5/PPR graph:

| Zoom Scale | Cognitive Role | Exact Payload Contents (Deterministic Rust Assembly) | Target Token Budget | Latency Target |
|---|---|---|---|---|
| **L1: Macro Panorama** (`--scale macro`) | Wide-angle telescope & blind-spot radar | Community clusters (label propagation), cross-cluster **Structural Holes / Swanson ABC bridges**, active `Contested` tensions, `temporal` drift alerts, and top-3 `VoiHint` unknown cells | `400 – 1,200` tokens | `< 5 ms` |
| **L2: Meso Mechanism & Matrix** (`--scale meso`) | *Luminate* / *Selenite* / *AbstractExplorer* workspace | Filtered `Inquiry` option×criterion `[lo, hi]` interval matrix, `LinkFamily` causal/analogous subgraphs, lens slot groupings (`explanation`, `observable`, `constraint_shift`), and `PaperWeaver`-style similarity links to user's existing notes | `800 – 2,500` tokens | `< 10 ms` |
| **L3: Micro Verbatim Span** (`--scale micro`) | Forensic ground-truth inspection | Rust-sliced verbatim `Sentence` ±1 neighbor from `raw/`, exact `Span`, `SourceId` + `retrieved_at`/`published`, and `CheckOutcome` badge (`Entails \| Partial \| NotEntailed`) | `300 – 1,500` tokens | `< 2 ms` |

---

## 3. Proactive Mixed-Initiative AI, Timing & Cognitive Friction

### 3.1 When Proactivity Helps vs. When It Cages & Exhausts
- **Expected-Utility Interruption Calculus (Horvitz, CHI '99, [DOI: 10.1145/302979.303030](https://doi.org/10.1145/302979.303030)):** An agent should interrupt *only* when $\mathbb{E}[\text{Value of Action}] > \text{Cost of Interruption}$ under uncertainty about user attention and goal. Most modern LLM tools ignore the interruption cost completely.
- **The Cognitive Forcing Trade-off (Buçinca et al., 2021, [arXiv:2102.09692](https://arxiv.org/abs/2102.09692), $N=199$):** Forced analytical pauses reduced AI overreliance, **but users rated those friction-heavy interfaces lowest in satisfaction**, and benefits skewed toward high-Need-for-Cognition users.
- **Generative AI Effort Drop & Conditional Provocations (Lee et al., CHI '25, [DOI: 10.1145/3706598.3713778](https://doi.org/10.1145/3706598.3713778); Drosos et al., 2025, [arXiv:2501.17247](https://arxiv.org/abs/2501.17247)):** While high confidence in GenAI lowers self-reported critical scrutiny, *Drosos et al.* show that concise textual **provocations** (critiques, hidden risks, alternative perspectives) restore metacognitive reflection—**depending on 5 dimensions**: *task urgency, task importance, user expertise, provocation actionability,* and *user responsibility*.
  - **Implication:** High-urgency / early-divergent foraging = **zero blocking friction** (ambient sparks only); high-importance / convergence = **concise actionable provocation**.

### 3.2 Four 2025–2026 Timing & Agency Breakthroughs
1. **PITCH (2026, [arXiv:2610.25896](https://arxiv.org/abs/2610.25896)):** Across 384 candidate interventions and 1,091 human judgments (15 models, 28 configurations), LLMs asked to decide live when to chime in dropped from **57.8%** retrospective accuracy to **19.0% live**, interrupting **prematurely 46.4%** of the time; **93%** of model justifications cited *relevance* while ignoring *whether waiting is better*.
   - **Rule:** Relevance alone NEVER justifies interrupting a live turn.
2. **Proactive AI — Replannable Dialogue Timelines (Yang, 2026, [arXiv:2610.05159](https://arxiv.org/abs/2610.05159)) & ProActor (Ding et al., 2026, [arXiv:2605.24900](https://arxiv.org/abs/2605.24900)):**
   - Treat candidate proactive sparks as **revisable queued state**, not immediate interrupts. Before surfacing any queued radar spark, re-evaluate it against the latest context: if the user already covered it or shifted inquiries, **silently withdraw or re-rank it**. Model intervention suitability over **opportunity windows**, not hard triggers.
3. **Epistemic–Behavioral Coupling (Kaur, Lyu, & Shah, 2026, [arXiv:2602.15259](https://arxiv.org/abs/2602.15259)):**
   - *Epistemic incompleteness* (unknown unknowns) makes proactivity necessary—users cannot query what they do not know exists. Yet unconstrained proactivity causes attention scatter. Ground interventions in **gap severity** (e.g., high-VOI unknown, cross-cluster structural hole, or direct contradiction) *and* **low-intrusion delivery** (peripheral radar card, not modal dialog).
4. **Morae — Pause Only at Genuine Choice Forks (Peng et al., UIST '25, [arXiv:2508.21456](https://arxiv.org/abs/2508.21456)):**
   - Instead of halting every micro-step or silently bulldozing preferences, pause *only* when a fork reveals competing equally-viable options or value trade-offs. In `open-onto`, that exact condition already exists mathematically in `score.rs`: **`RankRange` overlap on `Chosen` or `MergeScenario` promotion**.
5. **AsyncLM — Non-Blocking Interrupt Execution (Gim et al., 2024, [arXiv:2412.07017](https://arxiv.org/abs/2412.07017)):**
   - Eliminating synchronous wait-locks during tool execution yielded **1.6x–5.4x end-to-end latency reduction**. In `open-onto`, heavy LLM checks (`Check`, entity linking, web fetches) must run out-of-band or post-return so read/zoom/search tools remain instantaneous.

---

## 4. Breaking Cognitive Fixation & Perspective / Frame Shifting

### 4.1 The Two Failure Modes: Artificial Hivemind & Ungrounded "Reframing"
1. **Artificial Hivemind (*Jiang et al.*, 2025, [arXiv:2510.22954](https://arxiv.org/abs/2510.22954)):** Across 26,000 open-ended queries (*Infinity-Chat*, 31,250 human annotations), LLMs suffer both **intra-model repetition** and **inter-model homogeneity**—even different models converge onto identical clichés, and LLM judges miscalibrate on idiosyncratic human preferences.
2. **Generic LLM Problem Reframing Fails Empirically (*Shin et al.*, CHI '25, [arXiv:2503.01631](https://arxiv.org/abs/2503.01631)):** In an $N=280$ controlled experiment comparing free-form LLM use, direct frame generation, and structured reframing prompting, **none improved problem-frame quality**—and LLM use **widened the competence gap** while reducing perceived agency among less experienced participants.
   - **Critical takeaway for `open-onto`:** Asking an LLM *"give me a fresh perspective"* inside a vacuum just produces shiny Artificial Hivemind clichés.

### 4.2 What Actually Expands Aperture Empirically
Four validated mechanisms overcome both fixation and ungrounded reframing:

1. **Decouple Divergent Expansion from Convergent Constraints (*CreativeDC*, 2025, [arXiv:2512.23601](https://arxiv.org/abs/2512.23601); *Luminate*, CHI '24, [arXiv:2310.12953](https://arxiv.org/abs/2310.12953)):**
   - Mixing verification constraints into generation causes early mode collapse. Separating Stage 1 (**unconstrained design-space / axis exploration**) from Stage 2 (**evidence & constraint filtering**) produced **~1.6x more distinct high-utility outputs** in *CreativeDC*.
2. **Structure-Anchored Cross-Domain Analogical Transfer (*BioSpark*, 2025, [arXiv:2503.09838](https://arxiv.org/abs/2503.09838); *Inkspire*, 2025, [arXiv:2501.18588](https://arxiv.org/abs/2501.18588); *AbstractExplorer*, UIST '25, [DOI: 10.1145/3746059.3747773](https://doi.org/10.1145/3746059.3747773)):**
   - *BioSpark* overcame surface inspiration by pairing taxonomic breadth with explicit **transfer cards** (`Sparks`: underlying mechanism → domain mapping; `Trade-offs`: pros/cons; `Q&A`: elaboration), yielding higher idea count, higher creative quality, and broader analogical diversity.
3. **Cross-Disciplinary Terminology Expansion (*DiscipLink*, UIST '24, [arXiv:2408.00447](https://arxiv.org/abs/2408.00447)):**
   - Rather than rephrasing the same prompt, generate exploratory questions **from adjacent disciplines' vocabularies**, automatically expanding search queries with their native terms so retrieval breaks out of single-field jargon traps.
4. **User-Steered Multi-Perspective Deliberation (*Perspectra*, 2025, [arXiv:2509.20553](https://arxiv.org/abs/2509.20553), $N=18$):**
   - Letting the user `@-mention` distinct domain lenses in parallel threads alongside a live argument map significantly increased **critical-thinking depth, interdisciplinary replies, and revision frequency** compared to standard linear/group chat.

---

## 5. Concrete Architecture for `open-onto`: "Wide-Aperture Explorer + Silent Honest Compass"

Grounded directly in `open-onto`'s existing crates ([model.rs](crates/onto-core/src/model.rs), [store.rs](crates/onto-core/src/store.rs), [verify.rs](crates/onto-core/src/verify.rs), [wiki.rs](crates/onto-core/src/wiki.rs), [mcp.rs](crates/onto-cli/src/mcp.rs), and [lenses/](lenses/explore.toml)):

### 5.1 Design Principle: Zero-Cage Hemisphere Split
| Dimension | Hemisphere A: **Wide-Aperture Explorer** (Default Read/Explore Path) | Hemisphere B: **Silent Honest Compass** (Background / Promotion Path) |
|---|---|---|
| **Goal** | Open eyes wide, surface blind spots & cross-domain sparks, maximize insight per millisecond | Keep truth boundaries honest without nagging or blocking flow |
| **Constraints on Model/User** | **Zero mandatory rubrics, zero blocking modals, zero word bans** | Non-blocking epistemic tags (`ProvenanceTag`, `Standing`, `RankRange`); pauses *only* at `onto inbox` / `Chosen` |
| **Latency Budget** | **< 10 ms** pure Rust (SQLite FTS5 + CSR PPR + label-prop communities + structural holes) | Asynchronous / post-ingest (`Check`, contradiction scan, remote fetch) |
| **LLM Mode** | Optional fast/unleashed exploration (`CreativeDC` Stage 1, `thinking: disabled` or user's reasoning model) | Blinded micro-payload `Check` (`03` Spec) — isolated from generating context |

### 5.2 Four Fast-Path Capabilities to Add

#### 1. `onto zoom` / MCP `onto_zoom` — Multi-Scale Semantic Telescope
Extend [store.rs](crates/onto-core/src/store.rs) and [mcp.rs](crates/onto-cli/src/mcp.rs) with a single high-speed read tool `onto_zoom(query_or_inquiry, scale = "macro" | "meso" | "micro" | "auto", budget_tokens = 1500)`:
- **`macro` (World Panorama):** Pure-Rust graph summary (< 5 ms):
  1. Top active community clusters (from incremental label propagation in [02_palantir_oag_bitemporal_memory.md](docs/research/02_palantir_oag_bitemporal_memory.md) Spec 4) — *no per-node LLM summaries*.
  2. Top-3 **Structural-Hole / Swanson ABC Bridges** (unconnected clusters sharing an intermediate `EntityId` or `LinkFamily::Analogous` / `Contrasts`).
  3. Open **Epistemic Gaps**: `Contested` claims, `temporal` supersessions, and top-3 `VoiHint` unknown cells (`verify.rs`).
- **`meso` (Mechanism, Dimensions & Matrix):** *Selenite* + *Luminate* + *AbstractExplorer* view:
  - Renders the `Inquiry` `Option × Criterion` `[lo, hi]` matrix, active `Link` neighborhoods grouped by `LinkFamily`, and *PaperWeaver*-style `"how this connects to your existing notes"` links.
- **`micro` (Verbatim Forensic Span):**
  - Rust-sliced verbatim `Sentence` ±1 neighbor, exact `Span`, `SourceId`, `retrieved_at`, and `CheckOutcome` badge.
- **`auto` (Telescope Strip):** Packs `40% macro + 40% meso + 20% micro` into one compact payload (`~1,200` tokens) so an LLM agent sees both **the whole sky and the exact ground quote** in **one** fast call instead of 8 sequential `onto_search`/`onto_read` round-trips.

#### 2. Ambient Sidecar Radar (`onto_radar` / Obsidian `<!-- onto:auto:begin id=radar -->`)
Operationalizes *PITCH*, *Proactive AI* (`arXiv:2610.05159`), *Kaur et al.* (`arXiv:2602.15259`), and *Drosos et al.* (`arXiv:2501.17247`):
- **Non-Interrupting Peripheral Delivery:** Never inject blocking prompts or modal rejections during `onto_search`, `onto_add_text`, or `onto_propose`. Instead, attach a compact, optional `radar` sidecar array (`<= 3` items, `<= 1` line each) to MCP responses and compile an `<!-- onto:auto:begin id=radar -->` callout in Obsidian (`wiki.rs`).
- **Replannable & Self-Pruning Queue:** Every queued radar spark stores `(target_entities, gap_kind, created_at, expires_on_touch)`. Before rendering:
  1. If the user already added a `Statement`/`Link` resolving that entity pair or gap, **auto-withdraw** the spark (zero stale nagging).
  2. Suppress sparks whose gap value falls below an **opportunity-window threshold** (`VoiHint.max_rank_swing == 0` and non-bridging).
- **Context-Aware Provocation Tags:** Each spark carries an actionable 1-click hook (e.g., `[Bridge: A ↔ B via C]`, `[Blind Spot: criterion X unknown on top option]`, `[Counter-Lens: try mechanism/inversion]`), respecting *Drosos et al.*'s actionability criterion.

#### 3. Grounded Multi-Lens Perspective Rotator (`onto refract` / `lenses/*.toml`)
Solves *Shin et al.*'s (`arXiv:2503.01631`) finding that ungrounded LLM reframing fails, by tying perspective shifts to `open-onto`'s TOML lenses and real graph neighborhoods:
- Add **3 cross-cutting perspective lenses** alongside `explore`, `mechanism`, `opportunity`, `learn`, `decide`:
  - `lenses/inversion.toml` (*Failure modes, missing prerequisites, falsifiers, second-order side effects*)
  - `lenses/analogy.toml` (*Structural isomorphism across distant domains — BioSpark-style `mechanism_transfer` + `trade_off` + `mismatch_limit`*)
  - `lenses/scale.toml` (*10x smaller / 10x larger / 10-year temporal shift — constraint_shift + invariant*)
- **2-Stage `CreativeDC` + `DiscipLink` Execution (`onto refract <topic_or_inquiry>`):**
  - *Stage 1 (Diverge — Zero Epistemic Gate):* Expand queries with cross-lens/cross-disciplinary vocabulary (*DiscipLink*) and surface 3–5 orthogonal axes/hypotheses (*Luminate* + *CreativeDC* Stage 1) tagged `SpeculativeSpark` (never rejected!).
  - *Stage 2 (Anchor — Silent Compass):* Pure Rust FTS5 + bipartite PPR immediately attaches **what in the user's ledger supports, contradicts, or leaves unknown** each spark—turning abstract reframing into grounded discovery in `< 10 ms` local lookup.

#### 4. Fast-Path Ergonomics & Latency Hygiene (*AsyncLM* + *Contexty*)
- **Zero-Wait Ingest & Note Capture (*Contexty*):** Keep `onto note` / `onto_add_text` / `onto_add_source` instantaneous; defer optional LLM `Check` or entity extraction to an explicit/async background queue so human/agent flow is never blocked waiting on an LLM judge.
- **Explicit Divergence-Safe Proposals (`onto_propose`):** Allow `onto_propose` to carry `kind: "spark" | "claim"` so agents can rapidly log bold exploratory hypotheses (`SpeculativeSpark`) into the canvas/wiki without pretending they are verified facts—preserving `Origin::AgentText.can_be_evidence() == false` purely as an **honest label**, never as a muzzle on imagination.

---

## 6. Synthesis Matrix: Fixing "Slow & Suffocating" Using Verified HCI Evidence

| Current Friction / Risk | Verified Primary Evidence | `open-onto` Mechanism & Exact Target |
|---|---|---|
| **Slow multi-hop chat/tool loops** & context bloat | *AsyncLM* (`2412.07017`), *Mem0* (`2504.19413`), *RAPTOR* (`2401.18059`) | Single-call `onto_zoom(auto)` (`<10 ms` pure Rust CSR+FTS5, `~1.2k` tokens); lazy community cards only; async `Check` |
| **Tunnel vision / Artificial Hivemind** | *Luminate* (`2310.12953`), *Artificial Hivemind* (`2510.22954`), *CreativeDC* (`2512.23601`) | 2-stage `onto refract`: unchained axis/lens divergence (`SpeculativeSpark`) before `verify.rs` convergence |
| **Generic "reframe" prompts feel hollow** | *Shin et al.* (`2503.01631`, $N=280$), *BioSpark* (`2503.09838`), *DiscipLink* (`2408.00447`), *Perspectra* (`2509.20553`) | Grounded lens rotation (`inversion`, `analogy`, `scale` TOML lenses) + PPR ledger anchoring + `@-lens` parallel threads |
| **Premature interruption & modal fatigue** | *PITCH* (`2610.25896`), *Buçinca* (`2102.09692`), *Proactive AI* (`2610.05159`), *Morae* (`2508.21456`) | Self-pruning ambient `radar` sidecar (`mcp.rs` + `wiki.rs`); hard pause *only* at `MergeScenario` / `Chosen` with overlapping `RankRange` |
| **Losing user's in-situ insights** | *Contexty* (`2604.11067`, 78.1% pref), *Threddy* (`2208.03455`) | Ownership-flipped Obsidian notes (`wiki.rs`) + zero-friction `onto note` / `onto_add_text` wired into PPR seeds |
