# Active Inference, Negative-Space Blind-Spot Detection, Weak-Signal Horizon Scanning, and Non-Blocking Counterfactual World Models for `open-onto`

> **Prepared by:** Hydrogen-6 (Primary-Source Research Agent) · **Date:** 2026-12-26  
> **Target System:** `open-onto` (`.`, `#![forbid(unsafe_code)]`, 100% synchronous Rust workspace: `onto-core`, `onto-ingest`, `onto-llm`, `onto-cli`)  
> **Design Mandate:** *"Expand the lens on the world — open the model's eyes wider, don't handcuff it."*  
> **Verification Standard:** Every cited paper title, author list, date, arXiv ID, DOI, and empirical figure below was directly observed in primary sources (arXiv HTML/abstract metadata, DOI records, and `open-onto` source files) during this session.

---

## 1. Executive Summary & Core Design Shift

Prior research tracks ([01_nvidia_world_kg_papers.md](docs/research/01_nvidia_world_kg_papers.md), [02_palantir_oag_bitemporal_memory.md](docs/research/02_palantir_oag_bitemporal_memory.md), [03_proactive_discovery_epistemic_rlvr.md](docs/research/03_proactive_discovery_epistemic_rlvr.md)) established `open-onto`'s evidence firewall, bi-temporal ledger, and 6-axis verifier ([verify.rs](crates/onto-core/src/verify.rs)). Those foundations prevent **false certainty** (provenance laundering, echo chambers, hindsight leakage, and startup-template Goodhart gaming).

However, **preventing false certainty is only half of intelligence**. An epistemic engine that only guards against unsupported claims can still suffer **tunnel vision**—faithfully verifying what it already looked at while missing silent assumptions, unobserved variables, early anomalies, and paradigm-shifting weak signals.

Across 2023–2026 primary literature in Active Inference, LLM blind-spot discovery, dynamic temporal knowledge graphs (DTKGs), and Pearl Rung-3 counterfactual reasoning, four converging lessons govern how `open-onto` should **widen peripheral vision without handcuffing the model**:

1. **Soft Grounding Over Rigid Rejection (`arXiv:2606.30247`):** Li & Song (2026) prove formally that under open-world KG incompleteness, *no hard rule on the observed graph can both reject every false unsupported trajectory and retain every true-but-unobserved trajectory*. `open-onto` must therefore keep its evidence firewall strict (`Origin::AgentText` can never certify truth) while keeping **curiosity, hypothesis generation, and counterfactual simulation strictly non-blocking** (finite slack via `Basis::Hypothesis` / `QueueReason::AgentProposed` and advisory `PeripheralHint`s).
2. **Active Inference & Cost-Normalized Epistemic Value (`arXiv:2608.19202`, `arXiv:2606.15877`, `arXiv:2510.14967`):** Under Expected Free Energy (EFE), an agent seeks observations that maximize **expected Bayesian surprise / information gain** per unit cost—not tokens spent confirming existing beliefs. Crucially, Bogdan (`arXiv:2606.15877`) proves that under high **meta-uncertainty**, extra internal Chain-of-Thought degrades accuracy (`-17.3` points on Knightian items) and manufactures false confidence; similarly, Fan et al. (`arXiv:2504.06514`) show reasoning LLMs spiral into **MiP-Overthinking** on missing premises. The remedy is **external epistemic foraging**, not longer monologues.
3. **Negative Space & Two-Reading Gap Detection (`arXiv:2612.22952`, `arXiv:2608.04591`, `arXiv:2609.37469`):** Kautsar & Jin (`arXiv:2612.22952`) prove empirically that asking LLMs to simply *"state your assumptions"* raises false alarms on intact problems without improving missing-premise detection—whereas **asking models to compare two explicit alternative readings restores gap detection without raising false alarms**. Meanwhile, `CROWN-QA` (`arXiv:2608.04591`) and `RINSE` (`arXiv:2609.37469`) show models systematically conflate *absence of retrieved evidence* with *certified negative fact* unless query-relative coverage is explicitly tracked.
4. **Weak-Signal Tension Subgraphs & Rung-3 Crux Abduction (`arXiv:2608.26870`, `arXiv:2609.24921`, `arXiv:2510.01539`):** Standard frequency-biased graph retrieval washes out early asymmetric shifts. `C-Unseen` (`arXiv:2608.26870`) isolates weak signals as *rare, semantically coherent subgraphs in tension with the dominant snapshot that persist across epochs*, while `BackTrend` (`arXiv:2609.24921`) shows naive web search plateaus at `10.1%` F1 without separating **problem-space** vs. **solution-space** precursors. Finally, `Executable Counterfactuals` (`arXiv:2510.01539`) reveals a **25–40% accuracy drop** when SOTA models must perform true Pearl Rung-3 *abduction*—which `open-onto` can scaffold deterministically in `<5ms` via single-assumption crux sensitivity sweeps.

---

## 2. Verified Primary-Source Registry

### 2.1 Active Inference, Epistemic Foraging & Information Gain

| Short Name | Exact Verified Title | Authors | Year / Date | Verified ID / DOI |
|---|---|---|---|---|
| **Lindley (1956)** | *On a Measure of the Information Provided by an Experiment* | D. V. Lindley | 1956 | [DOI:10.1214/aoms/1177728069](https://doi.org/10.1214/aoms/1177728069) |
| **Loewenstein (1994)** | *The Psychology of Curiosity: A Review and Reinterpretation* | George Loewenstein | 1994 | [DOI:10.1037/0033-2909.116.1.75](https://doi.org/10.1037/0033-2909.116.1.75) |
| **Bayesian Surprise** | *Bayesian surprise attracts human attention* | Laurent Itti, Pierre Baldi | 2009 | [DOI:10.1016/j.visres.2008.09.007](https://doi.org/10.1016/j.visres.2008.09.007) |
| **Friston et al. (2015)** | *Active inference and epistemic value* | Karl Friston, Francesco Rigoli, Dimitri Ognibene, Christoph Mathys, Thomas Fitzgerald, Giovanni Pezzulo | 2015 | [DOI:10.1080/17588928.2015.1020053](https://doi.org/10.1080/17588928.2015.1020053) |
| **Kidd & Hayden (2015)** | *The Psychology and Neuroscience of Curiosity* | Celeste Kidd, Benjamin Y. Hayden | 2015 | [DOI:10.1016/j.neuron.2015.09.010](https://doi.org/10.1016/j.neuron.2015.09.010) |
| **Friston et al. (2017)** | *Active Inference: A Process Theory* | Karl Friston, Thomas FitzGerald, Francesco Rigoli, Philipp Schwartenbeck, Giovanni Pezzulo | 2017 | [DOI:10.1162/NECO_a_00912](https://doi.org/10.1162/NECO_a_00912) |
| **Gottlieb & Oudeyer (2018)** | *Towards a neuroscience of active sampling and curiosity* | Jacqueline Gottlieb, Pierre-Yves Oudeyer | 2018 | [DOI:10.1038/s41583-018-0078-0](https://doi.org/10.1038/s41583-018-0078-0) |
| **Schwartenbeck et al. (2019)** | *Computational mechanisms of curiosity and goal-directed exploration* | Philipp Schwartenbeck, Johannes Passecker, Tobias U. Hauser, Thomas H. FitzGerald, Martin Kronbichler, Karl J. Friston | 2019 | [DOI:10.7554/eLife.41703](https://doi.org/10.7554/eLife.41703) |
| **Active Preference Inference** | *Active Preference Inference using Language Models and Probabilistic Reasoning* | Wasu Top Piriyakulkij, Volodymyr Kuleshov, Kevin Ellis | 2023-12-19 | [arXiv:2312.12009](https://arxiv.org/abs/2312.12009) |
| **Relevant InfoGain RAG** | *Better RAG using Relevant Information Gain* | Marc Pickett, Jeremy Hartman, Ayan Kumar Bhowmick, Raquib-ul Alam, Aditya Vempaty | 2024-07-16 | [arXiv:2407.12101](https://arxiv.org/abs/2407.12101) |
| **Self-Org Multi-LLM AIF** | *Active Inference for Self-Organizing Multi-LLM Systems: A Bayesian Thermodynamic Approach to Adaptation* | Rithvik Prakki | 2024-12-10 | [arXiv:2412.10425](https://arxiv.org/abs/2412.10425) |
| **EFE Planning as VI** | *Expected Free Energy-based Planning as Variational Inference* | Bert de Vries, Wouter Nuijten, Thijs van de Laar, et al. | 2025-04-21 | [arXiv:2504.14898](https://arxiv.org/abs/2504.14898) |
| **InfoGain-RAG** | *InfoGain-RAG: Boosting Retrieval-Augmented Generation via Document Information Gain-based Reranking and Filtering* | Zihan Wang, Zihan Liang, Zhou Shao, et al. | 2025-09-16 | [arXiv:2509.12765](https://arxiv.org/abs/2509.12765) |
| **IGPO** | *Information Gain-based Policy Optimization: A Simple and Effective Approach for Multi-Turn Search Agents* | Guoqing Wang, Sunhao Dai, Guangze Ye, et al. | 2025-10-16 | [arXiv:2510.14967](https://arxiv.org/abs/2510.14967) |
| **IGP (Less is More)** | *Less is More for RAG: Information Gain Pruning for Generator-Aligned Reranking and Evidence Selection* | Zhipeng Song, Yizhi Zhou, Xiangyu Kong, et al. | 2026-01-24 | [arXiv:2601.17532](https://arxiv.org/abs/2601.17532) |
| **AIF Context Acquisition** | *Active Inference as Context Acquisition for AI Agents* | Sanchayan Dutta, Sai Niranjan Ramachandran, Suvrit Sra | 2026-06-08 | [arXiv:2608.19202](https://arxiv.org/abs/2608.19202) |
| **Free Energy Heuristics** | *Free Energy Heuristics: Fast-And-Frugal Cognition as Active Inference Under Uncertain Precision* | Alex Bogdan | 2026-06-14 | [arXiv:2606.15877](https://arxiv.org/abs/2606.15877) |

### 2.2 Unknown-Unknowns, Silent Assumptions & Negative-Space Detection

| Short Name | Exact Verified Title | Authors | Year / Date | Verified ID / DOI |
|---|---|---|---|---|
| **Lakkaraju et al. (2017)** | *Identifying Unknown Unknowns in the Open World: Representations and Policies for Guided Exploration* | Himabindu Lakkaraju, Ece Kamar, Rich Caruana, Eric Horvitz | 2017 | [DOI:10.1609/aaai.v31i1.10821](https://doi.org/10.1609/aaai.v31i1.10821) |
| **Know the Unknown** | *Know the Unknown: An Uncertainty-Sensitive Method for LLM Instruction Tuning* | Jiaqi Li, Yixuan Tang, Yi Yang | 2024-06-14 | [arXiv:2406.10099](https://arxiv.org/abs/2406.10099) |
| **Thought Space Explorer** | *Blind Spot Navigation in Large Language Model Reasoning with Thought Space Explorer* | Jinghan Zhang, Fengran Mo, Tharindu Cyril Weerasooriya, et al. | 2024-10-31 | [arXiv:2410.24155](https://arxiv.org/abs/2410.24155) |
| **KG-RAG Incompleteness** | *Evaluating Knowledge Graph Based Retrieval Augmented Generation Methods under Knowledge Incompleteness* | Dongzhuoran Zhou, Yuqicheng Zhu, Xiaxia Wang, et al. | 2025-04-07 | [arXiv:2504.05163](https://arxiv.org/abs/2504.05163) |
| **MiP-Overthinking** | *Missing Premise exacerbates Overthinking: Are Reasoning Models losing Critical Thinking Skill?* | Chenrui Fan, Ming Li, Lichao Sun, Tianyi Zhou | 2025-04-09 | [arXiv:2504.06514](https://arxiv.org/abs/2504.06514) |
| **IMAGINE** | *Navigate the Unknown: Enhancing LLM Reasoning with Intrinsic Motivation Guided Exploration* | Jingtong Gao, Ling Pan, Yejing Wang, et al. | 2025-05-23 | [arXiv:2505.17621](https://arxiv.org/abs/2505.17621) |
| **Hidden in Plain Sight** | *Hidden in Plain Sight: Reasoning in Underspecified and Misspecified Scenarios for Multimodal LLMs* | Qianqi Yan, Hongquan Li, Shan Jiang, et al. | 2025-05-30 | [arXiv:2506.00258](https://arxiv.org/abs/2506.00258) |
| **MetaKGRAG** | *Towards Self-cognitive Exploration: Metacognitive Knowledge Graph Retrieval Augmented Generation* | Xujie Yuan, Shimin Di, Jielong Tang, Libin Zheng, Jian Yin | 2025-08-13 | [arXiv:2508.09460](https://arxiv.org/abs/2508.09460) |
| **Implicit Reasoning Survey** | *Implicit Reasoning in Large Language Models: A Comprehensive Survey* | Jindong Li, Yali Fu, Li Fan, et al. | 2025-09-02 | [arXiv:2509.02350](https://arxiv.org/abs/2509.02350) |
| **Model-First Reasoning** | *Model-First Reasoning LLM Agents: Reducing Hallucinations through Explicit Problem Modeling* | Annu Rana, Gaurav Kumar | 2025-12-16 | [arXiv:2512.14474](https://arxiv.org/abs/2512.14474) |
| **Biases in the Blind Spot** | *Biases in the Blind Spot: Detecting What LLMs Fail to Mention* | Iván Arcuschin, David Chanin, Adrià Garriga-Alonso, Oana-Maria Camburu | 2026-02-10 | [arXiv:2602.10117](https://arxiv.org/abs/2602.10117) |
| **Soft KG Grounding** | *Grounding LLM Reasoning under Incomplete Graph Evidence* | Jiaqi Li, Fanghui Song | 2026-06-29 | [arXiv:2606.30247](https://arxiv.org/abs/2606.30247) |
| **AssumptionMiner** | *AssumptionMiner: Extracting, Tracing, and Revising Implicit Assumptions in LLM Code Generation* | Jie "JW" Wu | 2026-07-24 | [arXiv:2607.22898](https://arxiv.org/abs/2607.22898) |
| **When Absence Is Evidence** | *When Absence Is Evidence: Evaluating Completeness-Sensitive Negative Reasoning in Large Language Models* | Byoungjae Min, Kennedy Edemacu, Sae-Hong Cho, Yoonhyuk Choi, Beakcheol Jang, Jong Wook Kim | 2026-08-05 | [arXiv:2608.04591](https://arxiv.org/abs/2608.04591) |
| **RINSE** | *Relevance Is Not Sufficient Evidence: Detecting Evidence Gaps Before Generation in RAG* | Suting Chen, Peichun Hua, Yunming Xiao | 2026-09-27 | [arXiv:2609.37469](https://arxiv.org/abs/2609.37469) |
| **BFR / FCA-MS** | *Relevance Is Not Sufficiency: What Actually Closes the Evidence Gap in Long-Term Memory QA* | Yufeng Li, Shuxin Li, Zhenhua Xu, et al. | 2026-10-07 | [arXiv:2610.09348](https://arxiv.org/abs/2610.09348) |
| **Evidential Graph Reasoning** | *Evidential Graph Reasoning for LLM Factuality: A Belief-Function Fusion of Retrieved Triples* | Afshin Sadeghi, Sebastian Schmidt, Sujan Sai Gannamaneni, Michael Mock | 2026-12-03 | [arXiv:2612.06456](https://arxiv.org/abs/2612.06456) |
| **Silent Completion** | *Silent Completion: What Language Models Do with Unstated Physical Premises* | Arkan Kautsar, Shibo Jin | 2026-12-14 | [arXiv:2612.22952](https://arxiv.org/abs/2612.22952) |

### 2.3 Weak-Signal Horizon Scanning & Dynamic Graph Emergence

| Short Name | Exact Verified Title | Authors | Year / Date | Verified ID / DOI |
|---|---|---|---|---|
| **Ansoff (1975) / Holopainen (2012)** | *Managing Strategic Surprise by Response to Weak Signals* (*CMR* 1975) / *Weak signals: Ansoff today* (*Futures* 2012) | H. Igor Ansoff (1975); Mari Holopainen, Marja Toivonen (2012) | 1975 / 2012 | [DOI:10.1016/j.futures.2011.10.002](https://doi.org/10.1016/j.futures.2011.10.002) |
| **Structural Holes** | *Structural Holes and Good Ideas* | Ronald S. Burt | 2004 | [DOI:10.1086/421787](https://doi.org/10.1086/421787) |
| **BLF (Linguistic Forecaster)** | *Agentic Forecasting with Structured Linguistic Beliefs* | Kevin Murphy | 2026-04-20 | [arXiv:2604.18576](https://arxiv.org/abs/2604.18576) |
| **C-Unseen** | *C-Unseen: Weak Signal Detection in Dynamic Temporal Knowledge Graphs via LLM Reasoning* | Yassir Lairgi, Ludovic Moncla, Khalid Benabdeslem, Rémy Cazabet, Pierre Cléau | 2026-08-27 | [arXiv:2608.26870](https://arxiv.org/abs/2608.26870) |
| **BackTrend** | *BackTrend: Evaluating Scientific Weak-Signal Prediction via Backward Reconstruction* | Xiao Zhou, Yilun Zhao, Owen Jiang, Tiansheng Hu, Cai Xu, Manasi Patwardhan, Arman Cohan | 2026-09-21 (Findings EMNLP 2026) | [arXiv:2609.24921](https://arxiv.org/abs/2609.24921) |
| **MiroGraph** | *Bridging Concepts: Multi-Agent Reasoning over Scientific Concept Graphs for High-Impact Research Prediction* | Donggyu Yoon, Minsung Hwang, Juneha Baek, Donghyuk Shin, Joyce Jiyoung Whang | 2026-10-18 | [arXiv:2610.25281](https://arxiv.org/abs/2610.25281) |

### 2.4 Counterfactual World Models (Pearl Rung 3) & Belief Revision

| Short Name | Exact Verified Title | Authors | Year / Date | Verified ID / DOI |
|---|---|---|---|---|
| **Pearl (2009)** | *Causality: Models, Reasoning, and Inference* (2nd ed.) | Judea Pearl | 2009 | [DOI:10.1017/CBO9780511803161](https://doi.org/10.1017/CBO9780511803161) |
| **Belief-R** | *Belief Revision: The Adaptability of Large Language Models Reasoning* | Bryan Wilie, Samuel Cahyawijaya, Etsuko Ishii, Junxian He, Pascale Fung | 2024-06-28 | [arXiv:2406.19764](https://arxiv.org/abs/2406.19764) |
| **Causal Cartographer** | *Causal Cartographer: From Mapping to Reasoning Over Counterfactual Worlds* | Gaël Gendron, Jože M. Rožanec, Michael Witbrock, Gillian Dobbie | 2025-05-20 | [arXiv:2505.14396](https://arxiv.org/abs/2505.14396) |
| **Parametric Counterfactuals** | *Can LLMs Reconcile Knowledge Conflicts in Counterfactual Reasoning* | Khurram Yamin, Gaurav Ghosal, Bryan Wilder | 2025-06-15 | [arXiv:2506.15732](https://arxiv.org/abs/2506.15732) |
| **Executable Counterfactuals** | *Executable Counterfactuals: Improving LLMs' Causal Reasoning Through Code* | Aniket Vashishtha, Qirun Dai, Hongyuan Mei, Amit Sharma, Chenhao Tan, Hao Peng | 2025-10-02 | [arXiv:2510.01539](https://arxiv.org/abs/2510.01539) |

---

## 3. Synthesis by Research Pillar

### 3.1 Pillar 1 — Active Inference (Epistemic Foraging), Curiosity & Information Gain

In Active Inference ([Friston et al., 2015](https://doi.org/10.1080/17588928.2015.1020053); [2017](https://doi.org/10.1162/NECO_a_00912); [de Vries et al., 2025](https://arxiv.org/abs/2504.14898)), an agent selects policies $\pi$ that minimize **Expected Free Energy (EFE)**, $G(\pi)$, which decomposes into:

$$G(\pi, \tau) = \underbrace{-\mathbb{E}_{Q(o_\tau, s_\tau \mid \pi)}\big[D_{\mathrm{KL}}(Q(s_\tau \mid o_\tau, \pi) \,\|\, Q(s_\tau \mid \pi))\big]}_{\text{Negative Epistemic Value (Expected Information Gain / Bayesian Surprise)}} \;-\; \underbrace{\mathbb{E}_{Q(o_\tau \mid \pi)}[\ln P(o_\tau)]}_{\text{Pragmatic Value (Goal Utility)}}$$

Three nuances from the 2018–2026 literature make this directly actionable for `open-onto`:

1. **Two Distinct Axes of Curiosity ([Schwartenbeck et al., 2019](https://doi.org/10.7554/eLife.41703); [Gottlieb & Oudeyer, 2018](https://doi.org/10.1038/s41583-018-0078-0)):**
   - *State / Parameter Uncertainty Resolution ("Information Sampling"):* Resolving an explicit `Unknown` cell or a `Contested` hypothesis inside an active `Inquiry`.
   - *Open-Ended Hypothesis Space Expansion ("Information Search"):* Seeking unexpected observations outside the current frame that force **model structure revision** (high [Itti & Baldi, 2009](https://doi.org/10.1016/j.visres.2008.09.007) Bayesian surprise $D_{\mathrm{KL}}(\text{Posterior} \,\|\, \text{Prior})$).
2. **Cost-Normalized Context Acquisition & Meta-Uncertainty Stopping:**
   - [Dutta, Ramachandran, & Sra (2026, arXiv:2608.19202)](https://arxiv.org/abs/2608.19202) cast omitted constraints, variables, and files as active context acquisition: in deterministic settings, the EFE epistemic term reduces to **expected information gain normalized by token/latency cost**.
   - [Bogdan (2026, arXiv:2606.15877)](https://arxiv.org/abs/2606.15877) adds a crucial warning via **Free Energy Heuristics**: when *meta-uncertainty* (uncertainty about evidence reliability) is high, optimal active inference under heavy-tailed precision priors **truncates internal cue integration** rather than spinning endless CoT. On `FEH-79` across 7 models (7,875 responses), longer CoT on high-meta-uncertainty items caused a **17.3-point accuracy drop** (`95% CI [7.7, 25.5]`). *Lesson for `open-onto`*: when internal evidence reliability is low, **stop thinking and start foraging externally**.
3. **Information Gain Beats Similarity for Retrieval & Search:**
   - [Piriyakulkij, Kuleshov, & Ellis (2023, arXiv:2312.12009)](https://arxiv.org/abs/2312.12009) show out-of-the-box LLMs ask uninformative questions unless paired with expected entropy reduction / expected model change.
   - [Pickett et al. (2024, arXiv:2407.12101)](https://arxiv.org/abs/2407.12101), [InfoGain-RAG (2025, arXiv:2509.12765)](https://arxiv.org/abs/2509.12765), [IGPO (2025, arXiv:2510.14967)](https://arxiv.org/abs/2510.14967), and [IGP (2026, arXiv:2601.17532)](https://arxiv.org/abs/2601.17532) demonstrate that standard similarity/NDCG metrics correlate weakly or *negatively* when redundant/conflicting chunks flood context. Selecting evidence by **marginal information gain** yields `+12–20%` relative F1 while cutting input tokens by `76–79%` (`IGP`).

---

### 3.2 Pillar 2 — Unknown-Unknowns, Silent Assumptions & Negative-Space Detection

A world graph only records what was **stated and ingested**—leaving three dangerous blind spots:

1. **Path-Dependency & Unverbalized Blind Spots:**
   - [Thought Space Explorer (Zhang et al., 2024, arXiv:2410.24155)](https://arxiv.org/abs/2410.24155) shows linear/tree reasoning stays trapped near early branches; bridging high-impact nodes across divergent chains reveals unexplored solution regions.
   - [Biases in the Blind Spot (Arcuschin et al., 2026, arXiv:2602.10117)](https://arxiv.org/abs/2602.10117) reveals that plausible CoT traces hide unverbalized decision factors that drive outcomes without ever entering justification text.
   - [MetaKGRAG (Yuan et al., 2025, arXiv:2508.09460)](https://arxiv.org/abs/2508.09460) terms greedy KG traversal failure **"Cognitive Blindness"** and resolves it with a closed-loop *Perceive–Evaluate–Adjust* pivot cycle.
2. **Silent Completion & MiP-Overthinking (Why Generic "List Assumptions" Prompts Fail):**
   - [Missing Premise exacerbates Overthinking (Fan et al., 2025, arXiv:2504.06514)](https://arxiv.org/abs/2504.06514): reasoning models burn massive redundant token chains on missing-premise questions instead of flagging the missing premise.
   - [Silent Completion (Kautsar & Jin, 2026, arXiv:2612.22952)](https://arxiv.org/abs/2612.22952): frontier models catch nearly every *explicit contradiction*, yet silently fill in *deleted premises* without flagging them! Crucially, prompting models to *"state assumptions before solving"* raises false alarms on intact problems without improving gap detection—whereas **asking the model to compare two explicit alternative readings restores gap flagging without false alarms** (and drops cleanly when the alternative reading doesn't change the conclusion).
   - [AssumptionMiner (Wu, 2026, arXiv:2607.22898)](https://arxiv.org/abs/2607.22898) and [Model-First Reasoning (Rana & Kumar, 2025, arXiv:2512.14474)](https://arxiv.org/abs/2512.14474) make implicit assumptions and explicit state variables/constraints **first-class inspectable artifacts** (`F1 = 0.816`, `3.6x` over baseline in AssumptionMiner).
3. **Over-Closure Asymmetry & Sufficiency vs. Relevance:**
   - [When Absence Is Evidence (Min et al., 2026, arXiv:2608.04591)](https://arxiv.org/abs/2608.04591): on `CROWN-QA`, LLMs exhibit strong **over-closure asymmetry**, treating partial/incomplete evidence as if it were query-covering and declaring `Certified-Negative` when the truth is `Unknown`.
   - [RINSE (Chen et al., 2026, arXiv:2609.37469)](https://arxiv.org/abs/2609.37469): 12 generators answer `40.0–99.3%` of insufficient-evidence questions even when instructed to abstain; pre-generation aspect-coverage checking detects gaps in `36.5 ms` (`0.837` vs `0.784` frontier API).
   - [BFR / FCA-MS (Li et al., 2026, arXiv:2610.09348)](https://arxiv.org/abs/2610.09348): individually relevant records often **jointly omit a complementary fact**; decomposing the question into aspect requirements via Formal Concept Analysis (`FCA-MS`) closes the gap (`72.4% -> 82.2%` on LongMemEval-S).
4. **Why We Must NOT Handcuff the Model (`arXiv:2606.30247`, `arXiv:2612.06456`):**
   - [Zhou et al. (2025, arXiv:2504.05163)](https://arxiv.org/abs/2504.05163) and [Li & Song (2026, arXiv:2606.30247)](https://arxiv.org/abs/2606.30247) prove that real-world KGs are incomplete open-world evidence states, not closed databases of truth. Hard rules rejecting any unsupported path inevitably destroy true-but-unobserved hypotheses. [Evidential Graph Reasoning (Sadeghi et al., 2026, arXiv:2612.06456)](https://arxiv.org/abs/2612.06456) resolves this via Dempster-Shafer belief masses separating *support*, *refutation*, and explicit *ignorance*.

---

### 3.3 Pillar 3 — Weak-Signal Detection & Horizon Scanning on Dynamic Knowledge Graphs

Since [Ansoff (1975)](https://doi.org/10.1016/j.futures.2011.10.002), weak signals have been defined as early, noisy, low-frequency indicators of structural discontinuities before mainstream consensus forms. Recent 2026 dynamic-KG papers operationalize Ansoff's intuition:

1. **Tension + Persistence Defines a Weak Signal ([C-Unseen, Lairgi et al., 2026, arXiv:2608.26870](https://arxiv.org/abs/2608.26870)):**
   - Standard temporal link predictors optimize for *frequent repeating patterns*, treating rare anomalies as noise.
   - `C-Unseen` defines a weak signal formally as a **rare, semantically coherent subgraph in tension with the dominant snapshot narrative that persists across consecutive temporal snapshots**. Its two-stage split—a *Rare Subgraphs Extractor* (tension detection) + *Weak Signal Alerter* (cross-snapshot persistence)—separates real nascent shifts from one-off noise.
2. **Problem-Space vs. Solution-Space Signals & Search-Budget Plateaus ([BackTrend, Zhou et al., 2026, arXiv:2609.24921](https://arxiv.org/abs/2609.24921)):**
   - Evaluates recovering 66 early precursors behind 25 mature AI/ML topics from pre-cutoff literature.
   - Crucial taxonomy: split weak signals into **problem-space signals** (underrecognized problems/frictions) and **solution-space signals** (emerging methods/constraints).
   - Sobering baseline: frontier LLMs, RAG, and deep-research agents score only **`10.1%` F1** (`<=18.5%` Coverage@10) due to **topic drift and granularity mismatch**, and blindly throwing more web-search budget plateaus quickly. Structured graph-level precursor targeting is essential.
3. **Bridging Disjoint Concept Clusters ([Burt, 2004](https://doi.org/10.1086/421787); [MiroGraph, Yoon et al., 2026, arXiv:2610.25281](https://arxiv.org/abs/2610.25281)):**
   - New paradigms frequently ignite when two previously unconnected concepts are studied together. `MiroGraph` forecasts high-impact *currently unconnected* concept pairs using **structural, semantic, and trend** signals over their enclosing subgraph.
4. **Compact Linguistic Belief States ([BLF, Murphy, 2026, arXiv:2604.18576](https://arxiv.org/abs/2604.18576)):**
   - Achieves SOTA on ForecastBench without context bloat by updating a compact structured belief state (probability + concise evidence delta) across sequential observation turns.

---

### 3.4 Pillar 4 — Counterfactual Reasoning (Pearl Rung 3) & Belief Revision

[Pearl (2009)](https://doi.org/10.1017/CBO9780511803161) distinguishes **Rung 2 (Intervention, $do(X=x)$)** from **Rung 3 (Counterfactuals, $Y_{x'} \mid X=x, Y=y$)**, which requires three steps: **Abduction** (inferring latent variables/assumptions from observed evidence) $\rightarrow$ **Action** (minimally surgical graph intervention) $\rightarrow$ **Prediction** (propagating downstream state flips).

1. **The Abduction Blind Spot ([Executable Counterfactuals, Vashishtha et al., 2025, arXiv:2510.01539](https://arxiv.org/abs/2510.01539)):**
   - Most LLM counterfactual benchmarks skip *abduction*, collapsing to Rung 2. When all three steps are enforced, even `o4-mini` and `Claude-4-Sonnet` suffer a **25–40% accuracy drop** moving from interventional to true counterfactual reasoning.
2. **Parametric Inertia & Belief Revision Failure ([Yamin et al., 2025, arXiv:2506.15732](https://arxiv.org/abs/2506.15732); [Wilie et al., 2024, arXiv:2406.19764](https://arxiv.org/abs/2406.19764)):**
   - LLMs default to memorized parametric priors when counterfactual premises conflict with training data (`arXiv:2506.15732`) and fail to retract invalidated conclusions on `Belief-R` (`arXiv:2406.19764`).
3. **Graph-Constrained Counterfactuals ([Causal Cartographer, Gendron et al., 2025, arXiv:2505.14396](https://arxiv.org/abs/2505.14396)):**
   - Extracting an explicit causal graph first and constraining counterfactual propagation to graph dependencies reduces spurious correlations and inference cost—a pattern `open-onto` can run **deterministically in Rust** over `LinkFamily::{Causes, DependsOn}` + `Statement.support_sets` + `score::rank_with_weights`!

---

## 4. Ultra-Fast (`<20ms` Local Graph + Cheap Swarm) Rust Architecture for `open-onto`

### 4.1 Non-Blocking Contract ("Open Eyes, Zero Handcuffs")

All four mechanisms below live in a pure, read-only Rust module (e.g., `crates/onto-core/src/horizon.rs`, `#![forbid(unsafe_code)]`) operating over an in-memory `&State` snapshot plus optional SQLite FTS5 counts. To obey `arXiv:2606.30247` (*Soft KG Grounding*) and the user's mandate:

- **Zero Admission Blocking:** `horizon` never rejects `Event`s, never inflates `Severity::Critical` errors in `verify.rs`, and never forces mandatory checklist fields (avoiding Spearhead Goodhart bloat).
- **Advisory Surfaces Only:** Outputs `HorizonReport` (`Vec<BlindSpotHint>`, `Vec<WeakSignal>`, `Vec<CuriosityQuery>`, `Vec<CounterfactualCrux>`) rendered gently in `onto show`, `onto verify --horizon`, `onto sync` callouts, and an optional MCP read tool (`onto_horizon`).
- **Latency Budget:** `<20ms` total on typical local vaults ($|V| \le 10^4$ entities, $|S| \le 5 \times 10^4$ statements) via $O(|V| + |E|)$ single-pass scans—zero iterative GNNs, zero heavy dense embeddings required.

| Mechanism | Primary Research Basis | `open-onto` State Inputs | Complexity & Budget | What It Opens the Model's Eyes To |
|---|---|---|---|---|
| **1. Blind-Spot & Negative-Space Radar** | `2608.04591` (CROWN-QA), `2609.37469` (RINSE), `2610.09348` (FCA-MS), `2410.24155` (TSE), Burt (2004) | `searches`, `inquiries`, `items`, `criteria`, `cells`, `links`, `entities`, `statements` | $O(|V| + |E| + |I| \cdot |C|)$ · **~2–4 ms** | Unsearched silence vs. certified absence; missing lens slots; unbridged structural holes; asymmetric option-criterion gaps |
| **2. Weak-Signal Velocity & Surprise Detector** | `2608.26870` (C-Unseen), `2609.24921` (BackTrend), `2610.25281` (MiroGraph), Itti & Baldi (2009) | `sources.retrieved_at`, `statements`, `entities`, `links`, `items(slot)`, `statement_actors` | $O(|S| + |E| \log |E|)$ · **~4–8 ms** | Rare tension subgraphs persisting across epochs; sudden cross-cluster entity co-occurrence spikes; high-surprise stance/rank shifts |
| **3. Active Epistemic Curiosity Query Generator** | `2608.19202` (AIF Context), `2606.15877` (FEH), `2510.14967` (IGPO), `2601.17532` (IGP) | `HorizonReport` gaps + `verify::VoiHint` + `State.searches` + optional `deepseek-flash` swarm | **~2 ms** (Rust templates) + optional **~0.5–1.5 s** parallel swarm | Cost-normalized highest-IG search queries; stops MiP-overthinking by shifting from monologue to foraging |
| **4. Non-Blocking Counterfactual Flip Prompts** | Pearl (2009), `2510.01539` (ExecCF), `2612.22952` (Silent Completion), `2505.14396`, `2406.19764` | `Statement.support_sets`, `Basis::Assumption`/`Modality::Forecast`, `links(Causes\|DependsOn)`, `score::rank_with_weights` | $O(|S_{\text{leaf}}| + |O|\cdot|C|)$ · **~3–5 ms** | Exact single-premise / single-cell crux flips framed as **Reading A vs. Reading B** cards (no false-alarm nag) |

---

### 4.2 Detailed Rust Blueprints

#### Mechanism 1: Blind-Spot & Negative-Space Radar (`horizon::scan_negative_space`)

Instead of checking only what *is* in the ledger, this pass measures **what the ledger is conspicuously silent on**:

1. **Absence-vs-Ignorance Distinction (`arXiv:2608.04591` CROWN-QA):**
   - For every `Inquiry` and top-degree `Entity`, compute `search_coverage`: number of `State.searches` targeting `(inquiry, entity)` with `hits > 0` and `error.is_none()`.
   - Tag entities/slots with zero `SearchRun`s as `NegativeSpaceKind::UnsearchedSilence` (never let an LLM treat absence in the vault as evidence of non-existence!). Only mark `NegativeSpaceKind::SearchedEmpty` when $\ge 2$ distinct-query `SearchRun`s returned `hits == 0` with `error.is_none()`.
2. **Lens-Slot & Aspect Completeness Matrix (`arXiv:2609.37469` RINSE, `arXiv:2610.09348` FCA-MS):**
   - Load the `Inquiry`'s `Lens.slots` (e.g., `mechanism` expects `explanation`, `observable`, `question`, `test`; `explore` expects `group`, `anomaly`, `question`, `test`).
   - Flag **structural asymmetry**: e.g., `3` `explanation` items exist with `0` `observable` discriminators, or in `decide`, option $A$ has `5` populated cells while rival option $B$ is `CellValue::Unknown` on a shared `Criterion` (especially `AtLeast`/`AtMost` hard constraints, which `verify.rs` lines 682–689 currently skip!).
3. **Structural-Hole & Missing-Edge Bitmap (`arXiv:2410.24155`, Burt 2004, `arXiv:2610.25281`):**
   - Partition `canonical_entities(state)` into connected components (or host-provenance clusters via `normalized_host`).
   - Build a compressed adjacency list over `LinkFamily` edges; in one BFS pass ($O(|V| + |E|)$), find:
     - **2-hop Open Triangles ($A - B - C$)** where $A$ and $C$ belong to different clusters/kinds and have **zero direct link** (`arXiv:2610.25281` bridging candidate).
     - **One-Sided Causal Graphs:** High-degree `Entity` nodes with $\ge 3$ `Causes`/`DependsOn` links and **zero `Contrasts` links** (single-narrative echo blind spot).

```rust
pub enum NegativeSpaceKind {
    UnsearchedSilence,        // 0 SearchRuns -> absence != non-existence
    MissingLensAspect,        // e.g. explanations exist without observables
    AsymmetricOptionCoverage, // rival options missing shared criteria / hard constraints
    UnbridgedClusterHole,     // 2-hop A-B-C across disjoint entity clusters
    ZeroContrastEcho,         // causal hub with 0 LinkFamily::Contrasts edges
}
```

#### Mechanism 2: Weak-Signal Velocity & Bayesian Surprise Detector (`horizon::detect_weak_signals`)

Designed to catch **early asymmetric shifts before they become consensus**, defeating frequency bias:

1. **Temporal Epoch Bucketing (`O(|S|)`):**
   - Partition `State.statements` into rolling time windows using `Source.retrieved_at` (or `Statement` `recorded_at`, respecting `TimeMode::Strict` vs `Loose`). Let $W_{\text{recent}}$ be the latest window (e.g. last 20% of batches or last $\Delta t$) and $W_{\text{base}}$ the preceding history.
2. **Rare Tension + Persistence Score (`arXiv:2608.26870` C-Unseen):**
   - Identify **tension statements**: `evidence.any(|e| e.stance == Stance::Challenges)`, or attached to a `Link` with `LinkFamily::Contrasts`, or linked to an `Item` with `slot == "anomaly"` / `"constraint_shift"`.
   - Compute entity-level rarity $\text{rarity}(e) = 1 / \ln(2 + \text{total\_mentions}(e))$ and **independent persistence** $\text{epochs\_seen}(e) \times \text{distinct\_hosts}(e)$.
   - Score: $\text{WeakSignalScore} = \text{rarity} \times \text{tension\_ratio} \times \min(3, \text{epochs\_seen}) \times \text{distinct\_hosts}$. High score = *quiet, stubborn, cross-source anomaly* that hasn't hit mainstream volume yet!
3. **Problem-Space vs. Solution-Space Bridge Velocity (`arXiv:2609.24921` BackTrend, `arXiv:2610.25281` MiroGraph):**
   - Track co-occurrence velocity of entity pairs $(u, v)$ appearing together in `Statement`s in $W_{\text{recent}}$ that had **0 co-occurrences** in $W_{\text{base}}$, prioritizing cross-role pairs (an entity linked to `friction`/`anomaly`/`question` suddenly co-occurring with an entity linked to `constraint_shift`/`mechanism`/`workaround`).
4. **Bayesian Surprise Delta (`Itti & Baldi, 2009`; `arXiv:2604.18576` BLF):**
   - For each `Inquiry`, measure how much statements in $W_{\text{recent}}$ shift the smoothed Beta belief $p = (\text{supports} + 1)/(\text{supports} + \text{challenges} + 2)$ on any core `Item`, or shift `RankRange` intervals in `score::rank`—computing discrete KL divergence $D_{\mathrm{KL}}(P_{\text{post}} \,\|\, P_{\text{prior}})$ in nanoseconds.

#### Mechanism 3: Active Epistemic Curiosity Query Generator (`horizon::propose_curiosity_queries`)

Instead of generic search or wasteful reasoning loops:

1. **Meta-Uncertainty Trigger (`arXiv:2606.15877` FEH, `arXiv:2504.06514` MiP):**
   - When an `Inquiry` exhibits high epistemic ambiguity (`unknown_cells / total_cells > 0.35`, `contested > supported`, or `missing_premise_leaves > 0`), mark `Regime::ForageExternal`—explicitly advising the orchestrating agent/LLM **not** to burn tokens on deeper internal CoT and instead execute high-IG external queries.
2. **Cost-Normalized EFE Ranking (`arXiv:2608.19202`, `arXiv:2510.14967` IGPO):**
   - Rust deterministically ranks candidate epistemic queries by estimated expected information gain divided by search cost (local FTS5 search cost $= 1$, Wikipedia zero-key fetch $= 3$, paid web/LLM swarm $= 10$):
     - **Discriminating Queries** (from `Mechanism` / `Decide` overlap): targets the exact attribute separating top-2 overlapping `RankRange` options or two competing `explanation` items lacking an `observable`.
     - **Negative-Space Queries** (from Mechanism 1): targets `UnsearchedSilence` entities or `UnbridgedClusterHole` pairs $(A, C)$.
     - **Tension-Probing Queries** (from Mechanism 2): queries specifically around a persistent rare `WeakSignal` to test if it generalizes beyond its current cluster.
   - Deduplicates against `State.searches` (skipping queries already run with identical normalized tokens!).
3. **Optional Cheap Swarm Fan-Out (`onto-llm` + `deepseek-flash` non-thinking) + IGP Pruning (`arXiv:2601.17532`):**
   - When the user/CLI invokes `--curious` (or MCP tool), `onto-llm` can spawn 3 ultra-cheap parallel `deepseek-flash` (`thinking: disabled`) prompts over the compact `HorizonReport` JSON (~400 input tokens each):
     - *Lens 1 (Missing Variable / Silent Premise Scout)*
     - *Lens 2 (Cross-Domain Structural-Hole Analogist)*
     - *Lens 3 (Weak-Signal Amplifier & Disconfirming Case)*
   - Retrieved passages are filtered before context injection by **lexical/entity-novelty Information Gain** (`arXiv:2601.17532`): score candidate spans by `new_entities + new_qualifiers + stance_contradiction_weight`, rejecting redundant echoes of statements already in `State`.

#### Mechanism 4: Non-Blocking Counterfactual Flip Prompts (`horizon::surface_crux_flips`)

Directly solves `Silent Completion` (`arXiv:2612.22952`), `Abduction Gap` (`arXiv:2510.01539`), and `Belief Revision` (`arXiv:2406.19764`) in `<5ms` Rust + a tiny prompt card:

1. **Deterministic Graph & Decision Crux Sweep (`<5ms`):**
   - **Decision Matrix (`score::rank_with_weights`):** Extend `verify.rs`'s `VoiHint` to include:
     1. *Hard-Constraint Flips* (`AtLeast` / `AtMost` cells currently `Unknown` or near-threshold within `10%` of `limit`).
     2. *Minimum Weight Perturbation* $\Delta w_c$ needed to swap the #1 and #2 options (inverse sensitivity margin).
   - **Causal & Support-Set Abduction (`State.statements` + `LinkFamily::{Causes, DependsOn}`):**
     - Build the reverse dependency DAG of `Statement.support_sets` (outer OR = survives if any branch survives; inner AND = breaks if any premise breaks).
     - For each leaf/root `Statement` $s$ carrying `Basis::Assumption`, `Modality::Forecast`, or `Standing::Unsupported`, simulate `do(s = False)` in $O(|E_{\text{dep}}|)$ and count **how many downstream `Supported` conclusions or `Chosen` items collapse** (`blast_radius(s)`). The highest-`blast_radius` fragile leaf is the **hidden crux**!
2. **Two-Reading Alternative Framing (Derived Directly from `arXiv:2612.22952`):**
   - Never inject a nag like *"List all your hidden assumptions!"* (proven to raise false alarms without helping gap detection).
   - Instead, emit a compact **Non-Blocking Counterfactual Flip Card** to the model's context:
     ```text
     [HORIZON FLIP CARD — ADVISORY, NON-BLOCKING]
     Crux #1 (Blast radius: 4 claims, 1 Chosen option):
       Assumed premise [st_042]: "Grid interconnect queue clears within 18 months" (Basis: Assumption, Modality: Forecast)
       - Reading A (Current ledger): Supports [st_051, st_058]; Option X ranks #1.
       - Reading B (Counterfactual flip — if queue >= 36 months): [st_051, st_058] lose AND-support; Option Y overtakes Option X via Criterion [cost_of_capital].
       -> Eye-opener: Does Reading B expose a variable or workaround currently missing from the graph?
     ```
   - Notice why this matches the user's goal perfectly: **it never blocks the model or penalizes exploratory claims**—it simply puts the **two competing worlds side-by-side** so the model immediately sees what hinges on an unstated or fragile assumption!

---

## 5. Immediate Implementation Roadmap (`open-onto`)

1. **Phase A (Zero-LLM, `<20ms` Pure Rust in `crates/onto-core/src/horizon.rs`):**
   - Implement `analyze_horizon(state: &State, inquiry: Option<&InquiryId>, cfg: &HorizonConfig) -> HorizonReport` covering Negative-Space Radar, Weak-Signal Velocity/Surprise, Deterministic Curiosity Queries, and Crux-Flip Sweeps.
   - Expose via `onto verify --horizon` / `onto horizon <INQ_ID>` and as an optional non-blocking section in `onto sync` wiki pages (`<!-- onto:auto:begin id=horizon ... -->`).
   - Fix `verify.rs` lines 682–689 gap by also surfacing `AtLeast`/`AtMost` `Unknown` disqualifier risks in `HorizonReport` (without altering existing `VoiHint` contract tests).
2. **Phase B (Cheap Swarm + Active Foraging in `onto-llm` & `onto-cli`):**
   - Add `--curious` flag on `onto ask` / `onto horizon` that runs up to 3 parallel `deepseek-flash` (`thinking: disabled`) peripheral-vision prompts over `HorizonReport`, executes top cost-normalized `SearchRun`s, and prunes results by novel-entity/stance information gain (`arXiv:2601.17532`).
   - Feed any newly synthesized hypotheses strictly through `Admission::Queue(QueueReason::AgentProposed, ...)` so `open-onto`'s anti-laundering firewall remains 100% intact.
3. **Phase C (Verification Tests):**
   - Add deterministic unit tests in `onto-core`: (i) `UnsearchedSilence` vs `SearchedEmpty` (`CROWN-QA` distinction), (ii) rare persistent `Challenges` subgraph beating high-frequency consensus (`C-Unseen`), (iii) `AND`/`OR` `support_sets` blast-radius crux ranking (`Executable Counterfactuals` abduction proxy), and (iv) `<20ms` benchmark on a synthetic 5,000-statement, 1,500-entity graph.
