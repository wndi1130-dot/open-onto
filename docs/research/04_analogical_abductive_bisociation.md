# Analogical Reasoning, Cross-Domain Bisociation, Abductive Discovery, and Eye-Opening Ideation for `open-onto`

> **Prepared by:** Hydrogen-4 (Primary-Source Research Agent) · **Date:** 2026-12-26  
> **Target System:** `open-onto` (`.`, Rust workspace `onto-core` / `onto-ingest` / `onto-llm` / `onto-cli`)  
> **Guiding Design Principle:** *"Do not cage or suffocate the model—open its eyes wider."*  
> **Objective:** Synthesize verified primary research (2023–2026 + cognitive foundations) on (1) structural analogy, cross-domain mechanism transfer, and bisociation, (2) abductive reasoning over incomplete knowledge graphs, and (3) modern LLM scientific ideation frameworks—specifically isolating **what expands creative vision and cross-domain insight** versus **what induces safe, homogenized slop**—and translate these findings into fast (`<20 ms`), zero-cage Rust + multi-LLM mechanisms for `open-onto`.

---

## Executive Summary

Most automated "critic" harnesses unintentionally **shrink** an LLM's field of view: rigid checklists, typicality-biased preference tuning, popularity heuristics, and naive self-critique push models toward safe, intra-domain clichés—a pathology now empirically documented as the **Artificial Hivemind** ([arXiv:2510.22954](https://arxiv.org/abs/2510.22954)) and **Inventive Homogeneity** ([arXiv:2509.21043](https://arxiv.org/abs/2509.21043)).

Primary research from 2023–2026 proves an asymmetric design truth: **epistemic rigor belongs at claim promotion (`Standing::Supported`), never as a muzzle on hypothesis generation (`Basis::Hypothesis`)**. What actually widens a model's eyes is:
1. **Stripping surface domain vocabulary down to relational/functional skeletons** (Gentner structure-mapping, Hope/Sternlicht purpose–mechanism schemas, *YARN*, *DishCOVER*, *AR*): forcing cross-domain structural transfer boosted solution diversity by **90%–173%** and novel solutions from **1.6% to >50%** ([arXiv:2605.11258](https://arxiv.org/abs/2605.11258)).
2. **Rewarding distant bisociation over high-citation safety** (Koestler bisociation, *SciMuse*): human experts rated high-citation-predicted concept pairs **1.94σ lower** in interest than *random* cross-domain pairs ([arXiv:2405.17044](https://arxiv.org/abs/2405.17044)).
3. **Closing the deductive–abductive loop over incomplete graphs** (*AbductiveKGR*, *CtrlHGen*, *DARK*, *InAbHyD*): generating parsimonious latent causes for surprising observations and validating them against structural graph constraints rather than unconstrained prose.
4. **Replacing single-point "best answer" prompts with Verbalized Sampling and cross-provider divergence** (*Verbalized Sampling*, *Kombine*, *LiveIdeaBench*): unlocking **1.6x–2.1x** output diversity without retraining ([arXiv:2510.01171](https://arxiv.org/abs/2510.01171)), while escaping single-provider bias (**2.3x** higher property reuse within the same model provider, [arXiv:2509.21043](https://arxiv.org/abs/2509.21043)).

For `open-onto`, this yields **four zero-cage, `<20 ms` Rust + multi-LLM subsystems** that turn accumulated `State` into an active perceptual telescope rather than a bureaucratic gatekeeper:
1. `onto-core::motif` — **Relational Motif Skeleton & Cross-Inquiry Structural Resonance (`<5 ms`)**
2. `onto-core::bisociate` — **Far-Domain Bisociation & Facet Recombination Index (`<10 ms`)**
3. `onto-core::abduce` — **Incomplete-World Abductive Gap & Latent-Cause Proposer (`<15 ms`)**
4. `onto-llm` Horizon Dispatch — **Verbalized Tail Sampling, Cross-Provider Lenses, and Anti-Hivemind Novelty Contrast**

---

## 1. Structural Analogy, Cross-Domain Mechanism Transfer, and Bisociation

### 1.1 Primary Literature Synthesis

| Theory / Paper | Primary Authors & Year | Verified Source | Core Mechanism | Empirical / Key Verified Finding |
|---|---|---|---|---|
| **Structure-Mapping Theory** | Gentner (1983) | *Cognitive Science* 7(2), [DOI:10.1207/s15516709cog0702_3](https://doi.org/10.1207/s15516709cog0702_3) | Analogies map *relational systems* (especially higher-order causal predicates) rather than object attributes (**Systematicity Principle**). | Establishes why surface-attribute similarity blocks distant transfer while shared relational topology unlocks insight. |
| **Bisociation** | Koestler (1964) | *The Act of Creation* (Hutchinson / Macmillan, 1964) | Routine thinking operates inside one associative "matrix"; creative leaps intersect two **previously unrelated matrices of thought**. | Defines cross-domain discovery as structural collision across independent frames, distinct from intra-domain optimization. |
| **Problem Schemas (Purpose–Mechanism)** | Hope, Chan, Kittur, & Shahaf (2017) | *KDD '17*, [DOI:10.1145/3097983.3098038](https://doi.org/10.1145/3097983.3098038); [arXiv:1706.05585](https://arxiv.org/abs/1706.05585) | Decomposes products/patents into **purpose** (goal/problem) and **mechanism** (how it works) vectors, decoupling function from surface nouns. | Distant analogies retrieved via purpose–mechanism schemas significantly improved human creative ideation over standard IR baselines. |
| **Fine-Grained Functional Facets** | Hope, Tamari, Kang, Hershcovich, Chan, Kittur, & Shahaf (2021 / CHI '22) | *CHI '22*, [DOI:10.1145/3491102.3517434](https://doi.org/10.1145/3491102.3517434); [arXiv:2102.09761](https://arxiv.org/abs/2102.09761) | Scales functional-aspect decomposition across large repositories to support faceted analogical search. | Demonstrates that indexing ideas by functional facets unlocks cross-domain retrieval where keyword search fails. |
| **Emergent Analogical Reasoning** | Webb, Holyoak, & Lu (2023) | *Nature Human Behaviour* 7, 1526–1541, [DOI:10.1038/s41562-023-01659-w](https://doi.org/10.1038/s41562-023-01659-w); [arXiv:2212.09196](https://arxiv.org/abs/2212.09196) | Evaluates LLMs on zero-shot Raven's matrices, letter-string analogies, and story mapping. | Frontier LLMs exhibit strong emergent analogical pattern mapping without task-specific training. |
| **Analogical Prompting** | Yasunaga, Chen, Li, Pasupat, Leskovec, Liang, Chi, & Zhou (2023 / ICLR 2024) | [arXiv:2310.01714](https://arxiv.org/abs/2310.01714) | Instructs the LLM to self-generate relevant analogous problems and solutions in-context *before* solving the target problem. | Outperformed 0-shot CoT and manual few-shot CoT on GSM8K, MATH, Codeforces, and BIG-Bench without manual exemplars. |
| **Thought Propagation (TP)** | Yu, He, & Ying (2023) | [arXiv:2310.03965](https://arxiv.org/abs/2310.03965) | Proposes and solves a graph/set of analogous problems, then propagates reusable strategies/results to amend the target solution. | **+12%** absolute gain in Shortest-path Reasoning, **+13%** human preference in Creative Writing, **+15%** LLM-Agent Planning completion. |
| **Semantic Structure-Mapping** | Musker, Duchnowski, Millière, & Pavlick (2024) | [arXiv:2406.13803](https://arxiv.org/abs/2406.13803) | Maps rich semantic words to abstract letter/character sequences to test compositional structure-mapping vs memorization. | LLMs match humans on several conditions but diverge on semantic distractors due to fragile compositional representations. |
| **Concept Vectors & Abstraction Limits** | Opiełka, Rosenbusch, & Stevenson (2025) | [arXiv:2503.03666](https://arxiv.org/abs/2503.03666) | Uses RSA to probe internal attention heads for invariant Concept Vectors (CVs) vs Function Vectors. | Invariant CVs exist for concrete relations (e.g., "antonym"), but **no invariant linear CVs appear for abstract relational concepts** (e.g., "previous"/"next"). |
| **Curious Case of Analogies** | Lee, Song, Yoon, Park, & Kang (2025) | [arXiv:2511.20344](https://arxiv.org/abs/2511.20344) | Mechanistic probing of proportional and story analogies across transformer layers. | Relational info propagates in mid-upper layers, but models fail when aligning high-level relations to **novel entities** without explicit scaffolding. |
| **CHIMERA** | Sternlicht & Hope (2025) | [arXiv:2505.20779](https://arxiv.org/abs/2505.20779) | Extracts structured scientific recombination instances (blending concepts/methods/mechanisms across fields) into a 28,000+ entry KB. | Fine-tuned extraction + KB training generates cross-disciplinary directions rated inspiring by human researchers. |
| **DishCOVER** | Mizrahi, Shani, Stanovsky, Jurafsky, & Shahaf (2025 / TACL) | [arXiv:2504.20643](https://arxiv.org/abs/2504.20643) | Maps text ideas into **structured trees**, performs **minimal edit-distance recombination** across trees, and decodes back to text. | Significantly outperformed GPT-4o on novelty and diversity while maintaining high coherence and practical feasibility. |
| **BioSpark** | Kang, Lin, Chen, Hong, Martelaro, & Kittur (2025 / CHI '25) | [arXiv:2503.09838](https://arxiv.org/abs/2503.09838) | Creativity support tool bridging biological mechanisms to engineering problems via "Sparks", trade-off analysis, and interactive Q&A. | Shows retrieval alone is insufficient; transfer requires explicit mechanism–trade-off scaffolding. |
| **Kombine (Combinatorial Creativity)** | Schapiro et al. (2025) | [arXiv:2509.21043](https://arxiv.org/abs/2509.21043) | Benchmarks 35 LLMs vs humans on associations, analogies, and conceptual **blends** across random entity pairs. | Reveals an **abstraction bottleneck**: LLMs score **10–16 percentage points lower** on blends than associations/analogies, show **inventive homogeneity** (1 in 5 concepts reused; **14x** higher reuse in blends; **2.3x** higher within same provider), and humans/LLMs occupy **disjoint semantic spaces**. |
| **YARN** | Khojasteh, Jiang, De Giorgis, van Harmelen, & Ilievski (2026) | [arXiv:2603.29997](https://arxiv.org/abs/2603.29997) | Modular neurosymbolic pipeline: LLM decomposes narratives into **4 operationalized levels of abstraction**, then executes symbolic structural mapping. |Explicit LLM abstraction + symbolic structural alignment consistently outperforms end-to-end LLM baselines. |
| **Analogical Reasoning in Science (AR)** | Shen, Druckmann, & Zou (2026) | [arXiv:2605.11258](https://arxiv.org/abs/2605.11258) | Forces LLMs to retrieve/construct cross-domain analogies grounded in **shared relational structure** before proposing biomedical solutions. | Boosted solution diversity by **90%–173%**, raised novel solutions from **1.6% to >50%**, yielded **~13x** distributional gain in perturbation prediction and **$\rho = 0.729$** brain-interaction correlation. |

### 1.2 Core Takeaways for Eye-Opening Architecture
* **Why LLMs Miss Far Analogies Alone:** Mechanistic probing ([arXiv:2503.03666](https://arxiv.org/abs/2503.03666), [arXiv:2511.20344](https://arxiv.org/abs/2511.20344)) shows LLMs struggle with pure relational invariants and binding abstract relations to unfamiliar entities. Left to token statistics, they gravitate toward surface synonyms inside the same domain.
* **Why Externalizing Structure Unlocks Vision:** Every high-performing system (*Hope et al.*, *DishCOVER*, *YARN*, *AR*) separates **(a) de-nouned relational/functional abstraction** from **(b) graph/tree structural alignment**, then feeds the aligned cross-domain frame back to the LLM. That doesn't restrict the LLM—it hands the LLM a **lens** across unrelated subgraphs it would never connect on its own.

---

## 2. Abductive Reasoning over Knowledge Graphs & Incomplete World Models

### 2.1 Primary Literature Synthesis

| Paper / Framework | Primary Authors & Year | Verified Source | Core Mechanism | Empirical / Key Verified Finding |
|---|---|---|---|---|
| **Abductive Commonsense Reasoning (ART)** | Bhagavatula, Le Bras, Choi, et al. (2019 / ICLR 2020) | [arXiv:1908.05739](https://arxiv.org/abs/1908.05739) | Formalizes abductive NLI/NLG as *inference to the most plausible explanation* between two non-adjacent observations (20k+ contexts). | Demonstrates that reading between observations requires causal world-model hypothesis generation, not surface token matching. |
| **AbductiveKGR & RLF-KG** | Bai, Wang, Zheng, Guo, Liu, & Song (2023 / ACL 2024) | [arXiv:2312.15643](https://arxiv.org/abs/2312.15643) | Formulates **complex logical hypothesis generation** on KGs; trains via **Reinforcement Learning from Knowledge Graph (RLF-KG)** to minimize discrepancy between hypothesis consequences and observed entities. | Pure supervised training mimics syntax without generalizing to unseen observations; RLF-KG forces hypotheses to actually *explain* observed entity sets even over incomplete KGs. |
| **An Incomplete Loop** | Liu, Neubig, & Andreas (2024 / COLM 2024) | [arXiv:2404.03028](https://arxiv.org/abs/2404.03028) | Maps instruction-following (deduction), few-shot ICL (induction), and rule-explanation (abduction) across GPT and Llama models. | Reveals **dissociation**: models can induce from examples without being able to abduce the rule, and can abduce useful descriptions yet fail to deductively execute them. |
| **CtrlHGen** | Gao, Bai, Zheng, Sun, Zhang, Li, Song, & Fu (2025) | [arXiv:2505.20948](https://arxiv.org/abs/2505.20948) | Solves hypothesis space collapse and reward oversensitivity in KG abduction via **sub-logical decomposition** + **smoothed Dice/Overlap semantic rewards**. | Enables controllable multi-condition hypothesis generation without collapsing the candidate space. |
| **DARK** | Gao, Bai, Huang, Fu, Sun, & Song (2025 / WWW 2026) | [arXiv:2510.11462](https://arxiv.org/abs/2510.11462) | Unifies deductive query answering and abductive hypothesis generation via a **Masked Diffusion Model** with **self-reflective denoising** and simultaneous query/conclusion masking. | Bidirectional deduction $\leftrightarrow$ abduction achieved SOTA on FB15k-237, WN18RR, and DBpedia50 by using deduction internally to verify abductive candidates. |
| **InAbHyD (Occam's Razor)** | Sun & Saparov (2025) | [arXiv:2509.03345](https://arxiv.org/abs/2509.03345) | Evaluates inductive/abductive hypothesis parsimony under **incomplete world models** (synthetic programmable worlds). | Even frontier LLMs with ICL or RLVR systematically struggle to find **parsimonious (Occam's razor)** explanations as world-model complexity grows. |
| **Wiring the 'Why' (Survey)** | Salimi, Adim, Parnian, Alighardashi, Siavoshani, & Rohban (2026) | [arXiv:2604.08016](https://arxiv.org/abs/2604.08016) | Unifies LLM abductive reasoning into two distinct stages: **Hypothesis Generation** (bridging epistemic gaps) and **Hypothesis Selection** (explanatory evaluation). | Highlights the gap between surface answer accuracy and genuine explanatory mechanics, calling for explicit explanatory-virtue scoring. |

### 2.2 Core Takeaways for Incomplete World Models
* **Why Abduction Needs Structural Scaffolding:** *An Incomplete Loop* ([arXiv:2404.03028](https://arxiv.org/abs/2404.03028)) and *InAbHyD* ([arXiv:2509.03345](https://arxiv.org/abs/2509.03345)) show LLMs neither spontaneously produce minimal parsimonious causes nor reliably close the loop between explaining an anomaly and deducing its testable consequences.
* **How Graph Topology Helps Without Caging:** *DARK* ([arXiv:2510.11462](https://arxiv.org/abs/2510.11462)) and *CtrlHGen* ([arXiv:2505.20948](https://arxiv.org/abs/2505.20948)) show the clean division of labor: let the **graph** surface unexplained observations (tensions, anomalies, missing premises) and score parsimony/coverage of candidate explanations, while the **LLM** proposes diverse latent entities and causal mechanisms (`Basis::Hypothesis`, `QueueReason::AgentProposed`).

---

## 3. Modern LLM Ideation & Discovery Frameworks (2023–2026): What Opens Eyes vs. What Produces Safe Slop

### 3.1 Primary Literature Audit

| System / Study | Primary Authors & Year | Verified Source | Architectural Pattern | What Increased Novelty & Insight | What Caused Safe/Boring or Flawed Outputs |
|---|---|---|---|---|---|
| **SciMON** | Wang, Downey, Ji, & Hope (2023 / ACL 2024) | [arXiv:2305.14259](https://arxiv.org/abs/2305.14259) | Retrieves cross-paper "inspirations" and iteratively updates drafts against retrieved prior art to **maximize novelty**. | Iterative contrastive refinement against retrieved literature pushed ideas beyond surface summaries. | Unassisted GPT-4 generated ideas with **low technical depth and low novelty**. |
| **ResearchAgent** | Baek, Jauhar, Cucerzan, & Hwang (2024) | [arXiv:2404.07738](https://arxiv.org/abs/2404.07738) | Academic citation graph + **entity-centric knowledge store** mining shared concepts across papers + multi-agent `ReviewingAgents`. | Cross-paper shared-entity store seeded cross-pollination; structured peer-style criteria improved clarity and validity. | Over-reliance on human-preference-aligned reviewers risks normalizing unconventional leaps toward reviewer tastes. |
| **SciMuse** | Gu & Krenn (2024) | [arXiv:2405.17044](https://arxiv.org/abs/2405.17044) | 58M-paper KG + GPT-4 generating >4,400 personalized ideas evaluated by >100 research group leaders. | **24.9%** of AI+KG ideas scored 4 or 5/5 for scientific interest; graph features predicted expert-perceived interestingness. | **Critical finding:** concept pairs selected for **high predicted citations scored 1.94σ lower in interest than random pairs**. Optimizing for popularity/consensus makes ideas boring! |
| **The AI Scientist (v1)** | Lu, Lu, Lange, Foerster, Clune, & Ha (2024) | [arXiv:2408.06292](https://arxiv.org/abs/2408.06292) | End-to-end idea $\to$ code $\to$ experiment $\to$ plot $\to$ LaTeX $\to$ automated reviewer (<$15/paper). | Closed-loop empirical execution grounded ideation in real experimental feedback. | Rigid **human-authored code templates** constrained the structural search space to incremental variations. |
| **The AI Scientist-v2** | Yamada, Lange, Lu, Hu, Lu, Foerster, Clune, & Ha (2025) | [arXiv:2504.08066](https://arxiv.org/abs/2504.08066) | Removes human templates; uses **Best-First Tree Search (BFTS)** via Experiment Manager + VLM figure loop. | Template removal + tree branching enabled genuine open-ended search (first fully AI paper accepted at an ICLR workshop). | Open-ended search without tight grounding had lower per-run success rate and occasional overclaimed novelty. |
| **Human vs. AI NLP Ideation** | Si, Yang, & Hashimoto (2024) | [arXiv:2409.04109](https://arxiv.org/abs/2409.04109) | Blind study of >100 NLP researchers comparing human vs RAG-AI vs AI+Human-Rerank proposals. | AI ideas were judged **significantly more novel ($p < 0.05$)** than human expert ideas! | AI scored slightly lower on feasibility, **LLM self-evaluation failed**, and unguided generation suffered from **low conceptual diversity**. |
| **IdeaSynth** | Pu, Feng, Grossman, Hope, Dalvi Mishra, Latzke, Bragg, Chang, & Siangliulue (2024) | [arXiv:2410.04025](https://arxiv.org/abs/2410.04025) | Decomposes ideas into **facet nodes** (problem, solution, evaluation, contribution) on a canvas for branching & recomposition + literature feedback. | Lab ($N=20$) & deployment ($N=7$) studies showed broader alternative exploration and richer specification than strong LLM baselines. | Monolithic single-draft prompting traps users in premature commitment to one framing. |
| **Chain-of-Ideas (CoI)** | Li et al. (2024) | [arXiv:2410.13185](https://arxiv.org/abs/2410.13185) | Organizes retrieved papers as a **chronological/progressive evolutionary chain** + *Idea Arena* pairwise Elo evaluation (~$0.50/idea). | Modeling *how ideas evolved sequentially* allowed LLMs to extrapolate the next frontier move cleanly. | Dumping unstructured flat RAG chunks into context blurs the frontier and induces derivative mashups. |
| **LiveIdeaBench** | Ruan, Wang, Hong, Wang, Liu, & Sun (2024) | [arXiv:2412.17596](https://arxiv.org/abs/2412.17596) | Evaluates 40+ models on **single-keyword minimal prompts** across 1,180 keywords & 22 scientific domains (Guilford's divergent thinking). | **Critical finding:** divergent scientific creativity is **poorly predicted by general intelligence benchmarks** (e.g., `QwQ-32B-preview` matched `claude-3.7-sonnet:thinking`). | Over-conditioning on dense context or optimizing solely for convergent reasoning benchmarks hides divergent talent in smaller/diverse models. |
| **The Virtual Lab** | Swanson, Wu, Bulaong, et al. (2025) | *Nature*, [DOI:10.1038/s41586-025-09442-9](https://doi.org/10.1038/s41586-025-09442-9) | PI agent coordinates cross-disciplinary specialist agents (chemist, CS, critic) in team + individual meetings; experimentally validated. | Explicit role separation across disciplines surfaced non-obvious wet-lab + ML computational pipelines (novel SARS-CoV-2 nanobodies). | Single-persona monolithic prompting misses cross-disciplinary constraints and tool synergies. |
| **Artificial Hivemind** | Jiang et al. (2025) | [arXiv:2510.22954](https://arxiv.org/abs/2510.22954) | *Infinity-Chat* (26K open-ended queries, 31,250 human ratings). | Exposes both **intra-model repetition** and **inter-model homogeneity** across different model providers, plus miscalibration of LM judges on idiosyncratic preferences. | Optimizing reward models / LM judges for "average" consensus penalizes idiosyncratic, eye-opening ideas. |
| **Human Thought Homogenization** | Sourati, Ziabari, & Dehghani (2025) | [arXiv:2508.01491](https://arxiv.org/abs/2508.01491) | Cross-disciplinary synthesis of cognitive science, linguistics, and AI homogenization. | Shows centralized single-model reliance flattens reasoning diversity and marginalizes non-dominant cognitive frames. | Uniform stylistic/reasoning priors erase cognitive edge cases where breakthroughs originate. |
| **Verbalized Sampling (VS)** | Zhang, Yu, Chong, Sicilia, Tomz, Manning, & Shi (2025) | [arXiv:2510.01171](https://arxiv.org/abs/2510.01171) | Training-free inference method: ask the model to **verbalize a set of candidate responses with their probabilities** (recovering pre-training tail variance). | Improved diversity by **1.6x–2.1x** (up to 2–3x) **without degrading accuracy or safety**; larger models gained even more. | Standard "give me one answer" prompting collapses onto the **typicality-biased mode** baked in by RLHF annotators. |

### 3.2 Synthesis: The Eye-Opening vs. Caging Matrix

| Design Choice | What Cages the Model (Avoid) | What Opens the Model's Eyes (Build) |
|---|---|---|
| **Prompting & Sampling** | Single-shot "give the best answer" $\to$ RLHF typicality mode collapse ([arXiv:2510.01171](https://arxiv.org/abs/2510.01171)). | **Verbalized Tail Sampling** (5 hypotheses + explicit probabilities, forcing low-probability tail exploration) + **Analogical Prompting / TP** ([arXiv:2310.01714](https://arxiv.org/abs/2310.01714), [arXiv:2310.03965](https://arxiv.org/abs/2310.03965)). |
| **Graph & Retrieval Selection** | High-citation / high-cosine-similarity neighbors $\to$ predictable, boring ideas (-1.94σ interest, [arXiv:2405.17044](https://arxiv.org/abs/2405.17044)); flat RAG dump ([arXiv:2410.13185](https://arxiv.org/abs/2410.13185)). | **Distant Bisociation** (high structural/relational overlap $\times$ low lexical/cluster overlap) + **Chronological Chain-of-Ideas** showing *frontier trajectory*. |
| **Critique & Filtering** | LLM self-scoring / rigid checklist rubrics during ideation ([arXiv:2409.04109](https://arxiv.org/abs/2409.04109), [arXiv:2510.22954](https://arxiv.org/abs/2510.22954)). | **Contrastive Novelty Check** against retrieved prior `Statement`s (*SciMON*, [arXiv:2305.14259](https://arxiv.org/abs/2305.14259)) + **human / multi-provider reranking**; keep `Basis::Hypothesis` free from `Supported` gates until promotion. |
| **Model Routing** | Using one single frontier model for everything $\to$ 2.3x higher conceptual reuse ([arXiv:2509.21043](https://arxiv.org/abs/2509.21043)). | **Cross-Provider Cognitive Diversity**: pair distinct families (DeepSeek + Gemini + Codex/Human) because divergent ideation doesn't scale linearly with convergent intelligence ([arXiv:2412.17596](https://arxiv.org/abs/2412.17596)). |

---

## 4. Zero-Cage Rust + Multi-LLM Blueprint for `open-onto`

Inspecting [model.rs](crates/onto-core/src/model.rs) and [state.rs](crates/onto-core/src/state.rs) shows `open-onto` already possesses the exact primitives needed for eye-opening discovery **without adding any domain-specific rules or rigid rubrics**:
* `Entity { id, name, kind, context, aliases }` + `Identity` (equivalence classes)
* `Link { id, src, dst, family: LinkFamily, label, statement }` where `LinkFamily` already includes **`Analogous`**, **`Causes`**, **`DependsOn`**, **`Precedes`**, **`Contrasts`**, **`PartOf`**, **`IsA`**, **`Related`**!
* `Statement { basis: Basis, modality: Modality, qualifiers, valid_from, valid_to, support_sets }` where `Basis::Hypothesis` and `Basis::Assumption` are first-class citizens distinct from `Basis::Reported`.
* `InquiryOpen { lens }`, `Item { slot, text, parent, statements }`, `Cell { value: CellValue::Unknown | ... }`, `Queued { reason: QueueReason::AgentProposed, ... }`, `SearchRun`, and `Verdict`.

Below are **four concrete, `<20 ms`, zero-cage mechanisms** ready to implement across `onto-core` and `onto-llm`.

---

### Mechanism 1: `onto-core::motif` — Relational Motif Skeletons & Cross-Inquiry Resonance (`<5 ms` Rust)

**Theoretical Anchor:** Gentner's Systematicity ([1983](https://doi.org/10.1207/s15516709cog0702_3)), Hope et al.'s Purpose–Mechanism schemas ([arXiv:1706.05585](https://arxiv.org/abs/1706.05585)), *CHIMERA* ([arXiv:2505.20779](https://arxiv.org/abs/2505.20779)), *YARN* ([arXiv:2603.29997](https://arxiv.org/abs/2603.29997)).

**Why it opens eyes:** Models rarely notice that an optimization bottleneck in *battery thermal management* has the exact same causal-dependency motif as a queue-scheduling bottleneck in *distributed consensus*, because zero domain nouns overlap.

**Deterministic Rust Design (`<5 ms` over 10k entities/links):**
1. **De-Nouned Ego-Motif Extraction:** For each canonical entity $u$ (resolved through `IdentityRelation::SameAs` union-find) in `State`, extract its 1-hop and 2-hop **typed relational signature** using only `LinkFamily` + edge direction + role degree (ignoring `Entity.name`, `Entity.kind`, and `Link.label`):
   * Example canonical motif hash (2-hop WL-style tuple):  
     `M(u) = sorted_bag( (dir_1, LinkFamily_1, dir_2, LinkFamily_2, cycle_flag) )`  
     e.g., an entity $X$ participating in `A --Causes--> X`, `B --Causes--> X`, `X --DependsOn--> C`, and `A --Contrasts--> B` maps to a domain-stripped structural signature `[(in,Causes), (in,Causes), (out,DependsOn), (pair,Contrasts)]` (*"competing-causes bottleneck"*).
2. **Optional Mechanism-Verb Normalization (At Ingest, 1 small LLM field):** During `onto-ingest` entity/link extraction, optionally emit a 2–3 word domain-agnostic relational role in `Statement.qualifiers["motif_role"]` (e.g., `"feedback_damping"`, `"threshold_gate"`, `"proxy_decoupling"`, `"resource_contention"`). Core never branches on specific strings—it just hashes them into an inverted index `BTreeMap<u64, Vec<(InquiryId, EntityId)>>`.
3. **Instant Cross-Inquiry Illumination:** Whenever `InquiryOpen` or `onto query` runs on Domain B, Rust hashes active Domain B subgraphs and looks up matching motif buckets in **other** `InquiryId`s where **lexical token overlap (`Jaccard(tokens_A, tokens_B)`) is near zero** (`< 0.08`).
4. **Output (Pure Advisory Context, Zero Cage):** Injects up to 3 *"Structural Echoes from Distant Inquiries"* into the LLM's context—showing *why* Domain A's topology resembles Domain B's, inviting the model to see a cross-domain transfer without forcing it to adopt any template.

---

### Mechanism 2: `onto-core::bisociate` — Far-Domain Bisociation & Facet Recombination (`<10 ms` Rust)

**Theoretical Anchor:** Koestler's Bisociation (1964), *SciMuse* ([arXiv:2405.17044](https://arxiv.org/abs/2405.17044) — high-citation pairs underperform random by 1.94σ), *DishCOVER* ([arXiv:2504.20643](https://arxiv.org/abs/2504.20643)), *IdeaSynth* ([arXiv:2410.04025](https://arxiv.org/abs/2410.04025)), *AR* ([arXiv:2605.11258](https://arxiv.org/abs/2605.11258)).

**Why it opens eyes:** Standard RAG retrieves the *closest* documents (reinforcing tunnel vision). Bisociation deliberately pairs **structurally compatible but semantically distant** subgraphs/facets.

**Deterministic Rust Design (`<10 ms`):**
1. **Cluster & Semantic Distance:** Partition `State` into source/inquiry clusters (e.g., by `InquiryId` or connected component over non-`Analogous` links). Compute graph distance $d_{\text{graph}}(A, B)$ and lexical token dissimilarity $1 - \mathrm{Jaccard}(A, B)$.
2. **Bisociation Score (Structural Match $\times$ Domain Distance):**
   $$\mathrm{BisocScore}(u \in A, v \in B) = \mathrm{Sim}_{\text{motif}}(u, v) \times \bigl(1 - \mathrm{Jaccard}_{\text{lex}}(A, B)\bigr) \times \mathbf{1}[\text{no direct Link}(u, v)]$$
   Notice this explicitly *penalizes* obvious same-cluster pairs and *rewards* structural isomorphism across unrelated domains!
3. **Facet Recombination Prompts (*IdeaSynth* + *DishCOVER*):** Over `Item` nodes (`slot`: e.g., `"explanation"`, `"workaround"`, `"constraint_shift"`, `"option"`), sample top-K distant pairs $(i_A, i_B)$ sharing a `motif` or `ConstraintShift` pattern. Emit them as a **composable pair suggestion** for the LLM to synthesize a `Link { family: LinkFamily::Analogous, ... }` + a new `Basis::Hypothesis` `Statement` queued under `QueueReason::AgentProposed`.
4. **Zero-Constraint Rule:** Bisociation results are *inspirational sparks* (like *BioSpark* [arXiv:2503.09838](https://arxiv.org/abs/2503.09838)); the LLM is free to reject any spark as a false analogy and state why.

---

### Mechanism 3: `onto-core::abduce` — Incomplete-World Abductive Gap & Latent-Cause Proposer (`<15 ms` Rust)

**Theoretical Anchor:** Peirce / *ART* ([arXiv:1908.05739](https://arxiv.org/abs/1908.05739)), *AbductiveKGR / RLF-KG* ([arXiv:2312.15643](https://arxiv.org/abs/2312.15643)), *CtrlHGen* ([arXiv:2505.20948](https://arxiv.org/abs/2505.20948)), *DARK* ([arXiv:2510.11462](https://arxiv.org/abs/2510.11462)), *InAbHyD* ([arXiv:2509.03345](https://arxiv.org/abs/2509.03345)), *Incomplete Loop* ([arXiv:2404.03028](https://arxiv.org/abs/2404.03028)).

**Why it opens eyes:** When data is sparse or contradictory, models either hallucinate confident answers or say "insufficient data" and stop. Abduction treats **surprising gaps** as invitations to hypothesize *what hidden cause or missing link would make the observed graph coherent*.

**Deterministic Rust Design (`<15 ms`):**
1. **Trigger Detection (Surprising / Incomplete Subgraphs):** Deterministically scan `State` for three high-value abductive triggers:
   * **Causal Orphans / Anomalies:** Entities with `Stance::Challenges` or `Standing::Contested` outcomes where connected `LinkFamily::Causes` predecessors don't account for the observed effect (or where two `Reported` statements imply $X \to Y$ and $\neg Y$ simultaneously).
   * **Broken Transitive Chains:** $A \xrightarrow{\text{Causes}} B$ and $C \xrightarrow{\text{DependsOn}} D$ co-occurring across multiple `Source`s with high mutual information, but missing the intermediate bridge $B \to C$.
   * **High-Uncertainty Decision Cells:** `CellValue::Unknown` cells widening `RankRange` (`max_score - min_score`) in `decide` inquiries.
2. **Parsimony-Budgeted Explanatory Templates (Occam's Razor Scaffold, fixing *InAbHyD*):** Because LLMs fail to enforce Occam's razor alone ([arXiv:2509.03345](https://arxiv.org/abs/2509.03345)), Rust emits the **minimal unsolved explanatory frame** (e.g., *"Given observed $O_1, O_2$ and known conflict $C_1$, propose $\le 2$ latent variables $H$ with `LinkFamily::Causes` edges that entail $O_1, O_2$ and resolve $C_1$, PLUS 1 falsifiable `Verdict` prediction or `SearchRun` query to test $H$"*).
3. **Closed-Loop Bidirectional Check (inspired by *DARK* + *Incomplete Loop*):** When the LLM returns candidate hypotheses (`Basis::Hypothesis`, `QueueReason::AgentProposed`), Rust immediately checks structural consistency against `State` (does $H$ contradict any `IdentityRelation::DistinctFrom` or `ValidFrom/ValidTo` timeline, and does it actually connect the disconnected observation set?) and translates `SearchRun` queries into non-blocking retrieval tasks—closing the deductive–abductive loop ([arXiv:2404.03028](https://arxiv.org/abs/2404.03028)) without ever rejecting wild-but-consistent hypotheses!

---

### Mechanism 4: `onto-llm` Horizon Dispatch — Verbalized Tail Sampling & Cross-Provider Cognitive Diversity

**Theoretical Anchor:** *Verbalized Sampling* ([arXiv:2510.01171](https://arxiv.org/abs/2510.01171)), *Artificial Hivemind* ([arXiv:2510.22954](https://arxiv.org/abs/2510.22954)), *Kombine* ([arXiv:2509.21043](https://arxiv.org/abs/2509.21043)), *LiveIdeaBench* ([arXiv:2412.17596](https://arxiv.org/abs/2412.17596)), *SciMON* ([arXiv:2305.14259](https://arxiv.org/abs/2305.14259)), *Si et al.* ([arXiv:2409.04109](https://arxiv.org/abs/2409.04109)).

**Why it opens eyes:** Standard single-shot generation samples the RLHF typicality mode, and single-provider pipelines multiply reuse by 2.3x ([arXiv:2509.21043](https://arxiv.org/abs/2509.21043)).

**Multi-LLM Dispatch Design:**
1. **Verbalized Tail Sampling (`onto-llm` prompt mode for `explore` / `opportunity` / `mechanism`):** Instead of *"Propose the best explanation/idea"*, prompt:  
   > *"Generate 5 structurally distinct hypotheses/mechanisms explaining these gaps, sampled across the probability distribution—include at least 2 low-probability (`p < 0.15`), non-consensus mechanisms imported from distant fields, stating each candidate's `(mechanism_skeleton, prior_probability, falsifiable_observable)`."*  
   Directly implements [arXiv:2510.01171](https://arxiv.org/abs/2510.01171) (+1.6x–2.1x diversity, zero extra training).
2. **Cross-Provider Parallel Divergence (Beating *Kombine* 2.3x Homogeneity):** Dispatch the *same* compact `(Motif Resonance + Bisociation Sparks + Abductive Gap)` packet to **2–3 distinct model families** (e.g., DeepSeek + Gemini + Codex/Human) in parallel. Because *LiveIdeaBench* ([arXiv:2412.17596](https://arxiv.org/abs/2412.17596)) proved divergent creativity is uncorrelated with single-axis intelligence scores, fast/cheap diverse models widen the conceptual frontier dramatically.
3. **Contrastive Novelty Check (Never Blind Self-Scoring):** Per *Si et al.* ([arXiv:2409.04109](https://arxiv.org/abs/2409.04109)), never let the generating LLM grade its own creativity. Instead, run a fast Rust BM25/motif overlap check (*SciMON*-style, [arXiv:2305.14259](https://arxiv.org/abs/2305.14259)) against existing `Statement`s in `State`, highlight *which part is genuinely new vs already known*, and surface the **non-redundant union** to the user (or `Verdict` test queue).
4. **Two-Phase Separation (Open Eyes First, Verify Before Promotion):**
   * **Horizon / Ideation Phase:** Outputs enter as `Basis::Hypothesis` / `QueueReason::AgentProposed` with **zero rubric penalties**—no corpse-autopsy quotas, no forced contrarian tone, no rejection of speculative leaps.
   * **Promotion Phase (`Standing::Supported`):** Only when a user or test converts a `Hypothesis` into an empirical investigation (`SearchRun` + `Evidence` + blinded `CheckOutcome::Entails` + `Verdict`) do strict provenance and calibration gates apply.

---

## 5. Summary Implementation Roadmap in `open-onto`

| Module | File Target | Latency Budget | Core Deliverable |
|---|---|---|---|
| `onto-core::motif` | `crates/onto-core/src/motif.rs` | `< 5 ms` | Domain-stripped 1–2 hop `LinkFamily` + `motif_role` WL hash index + cross-inquiry low-lexical resonance query. |
| `onto-core::bisociate` | `crates/onto-core/src/bisociate.rs` | `< 10 ms` | Cross-cluster `BisocScore` pairing structurally aligned / lexically distant `Entity` & `Item` facets; emits `LinkFamily::Analogous` candidates. |
| `onto-core::abduce` | `crates/onto-core/src/abduce.rs` | `< 15 ms` | Detects `Contested` causal orphans, broken transitive paths, and `Unknown`-widened `RankRange`; emits parsimony-bounded explanatory frames + `SearchRun`/`Verdict` hooks. |
| `onto-llm` Horizon | `crates/onto-llm/src/lib.rs` | Async / Parallel | Verbalized Tail Sampling prompt wrapper, cross-provider parallel dispatch, and Rust-assisted contrastive novelty diffing against `State`. |

---

## Verified Primary Sources Index

1. Gentner, D. (1983). *Structure-Mapping: A Theoretical Framework for Analogy*. Cognitive Science, 7(2), 155–170. [DOI:10.1207/s15516709cog0702_3](https://doi.org/10.1207/s15516709cog0702_3)
2. Koestler, A. (1964). *The Act of Creation*. Hutchinson (London) / Macmillan (New York).
3. Hope, T., Chan, J., Kittur, A., & Shahaf, D. (2017). *Accelerating Innovation Through Analogy Mining*. KDD '17. [DOI:10.1145/3097983.3098038](https://doi.org/10.1145/3097983.3098038) · [arXiv:1706.05585](https://arxiv.org/abs/1706.05585)
4. Bhagavatula, C., Le Bras, R., Choi, Y., et al. (2019). *Abductive Commonsense Reasoning*. ICLR 2020. [arXiv:1908.05739](https://arxiv.org/abs/1908.05739)
5. Hope, T., Tamari, R., Kang, H., Hershcovich, D., Chan, J., Kittur, A., & Shahaf, D. (2021). *Scaling Creative Inspiration with Fine-Grained Functional Aspects of Ideas*. CHI '22. [DOI:10.1145/3491102.3517434](https://doi.org/10.1145/3491102.3517434) · [arXiv:2102.09761](https://arxiv.org/abs/2102.09761)
6. Webb, T., Holyoak, K. J., & Lu, H. (2023). *Emergent Analogical Reasoning in Large Language Models*. Nature Human Behaviour, 7, 1526–1541. [DOI:10.1038/s41562-023-01659-w](https://doi.org/10.1038/s41562-023-01659-w) · [arXiv:2212.09196](https://arxiv.org/abs/2212.09196)
7. Wang, Q., Downey, D., Ji, H., & Hope, T. (2023). *SciMON: Scientific Inspiration Machines Optimized for Novelty*. ACL 2024. [arXiv:2305.14259](https://arxiv.org/abs/2305.14259)
8. Yasunaga, M., Chen, X., Li, Y., Pasupat, P., Leskovec, J., Liang, P., Chi, E. H., & Zhou, D. (2023). *Large Language Models as Analogical Reasoners*. ICLR 2024. [arXiv:2310.01714](https://arxiv.org/abs/2310.01714)
9. Yu, J., He, R., & Ying, R. (2023). *Thought Propagation: An Analogical Approach to Complex Reasoning with Large Language Models*. [arXiv:2310.03965](https://arxiv.org/abs/2310.03965)
10. Bai, J., Wang, Y., Zheng, T., Guo, Y., Liu, X., & Song, Y. (2023). *Advancing Abductive Reasoning in Knowledge Graphs through Complex Logical Hypothesis Generation*. ACL 2024. [arXiv:2312.15643](https://arxiv.org/abs/2312.15643)
11. Liu, E., Neubig, G., & Andreas, J. (2024). *An Incomplete Loop: Deductive, Inductive, and Abductive Reasoning in Language Models*. COLM 2024. [arXiv:2404.03028](https://arxiv.org/abs/2404.03028)
12. Baek, J., Jauhar, S. K., Cucerzan, S., & Hwang, S. J. (2024). *ResearchAgent: Iterative Research Idea Generation over Scientific Literature with Large Language Models*. [arXiv:2404.07738](https://arxiv.org/abs/2404.07738)
13. Gu, X., & Krenn, M. (2024). *Generating Interesting Scientific Ideas using Knowledge Graphs and LLMs: Evaluations with 100 Research Group Leaders* (SciMuse). [arXiv:2405.17044](https://arxiv.org/abs/2405.17044)
14. Musker, S., Duchnowski, A., Millière, R., & Pavlick, E. (2024). *Semantic Structure-Mapping in LLM and Human Analogical Reasoning*. [arXiv:2406.13803](https://arxiv.org/abs/2406.13803)
15. Lu, C., Lu, C., Lange, R. T., Foerster, J., Clune, J., & Ha, D. (2024). *The AI Scientist: Towards Fully Automated Open-Ended Scientific Discovery*. [arXiv:2408.06292](https://arxiv.org/abs/2408.06292)
16. Si, C., Yang, D., & Hashimoto, T. (2024). *Can LLMs Generate Novel Research Ideas? A Large-Scale Human Study with 100+ NLP Researchers*. [arXiv:2409.04109](https://arxiv.org/abs/2409.04109)
17. Pu, K., Feng, K. J. K., Grossman, T., Hope, T., Dalvi Mishra, B., Latzke, M., Bragg, J., Chang, J. C., & Siangliulue, P. (2024). *IdeaSynth: Iterative Research Idea Development Through Evolving and Composing Idea Facets with Literature-Grounded Feedback*. [arXiv:2410.04025](https://arxiv.org/abs/2410.04025)
18. Li, L., Xu, W., Guo, J., Zhao, R., Li, X., Yuan, Y., Zhang, B., Jiang, Y., Xin, Y., Dang, R., Zhao, D., Rong, Y., Feng, T., & Bing, L. (2024). *Chain of Ideas: Revolutionizing Research Via Novel Idea Development with LLM Agents*. [arXiv:2410.13185](https://arxiv.org/abs/2410.13185)
19. Ruan, K., Wang, X., Hong, J., Wang, P., Liu, Y., & Sun, H. (2024). *Evaluating LLMs' Divergent Thinking Capabilities for Scientific Idea Generation with Minimal Context* (LiveIdeaBench). [arXiv:2412.17596](https://arxiv.org/abs/2412.17596)
20. Opiełka, G., Rosenbusch, H., & Stevenson, C. E. (2025). *Analogical Reasoning Inside Large Language Models: Concept Vectors and the Limits of Abstraction*. [arXiv:2503.03666](https://arxiv.org/abs/2503.03666)
21. Kang, H., Lin, D. C., Chen, Y.-Y., Hong, M. K., Martelaro, N., & Kittur, A. (2025). *BioSpark: Beyond Analogical Inspiration to LLM-augmented Transfer*. CHI 2025. [arXiv:2503.09838](https://arxiv.org/abs/2503.09838)
22. Yamada, Y., Lange, R. T., Lu, C., Hu, S., Lu, C., Foerster, J., Clune, J., & Ha, D. (2025). *The AI Scientist-v2: Workshop-Level Automated Scientific Discovery via Agentic Tree Search*. [arXiv:2504.08066](https://arxiv.org/abs/2504.08066)
23. Mizrahi, M., Shani, C., Stanovsky, G., Jurafsky, D., & Shahaf, D. (2025). *Cooking Up Creativity: Enhancing LLM Creativity through Structured Recombination* (DishCOVER). TACL. [arXiv:2504.20643](https://arxiv.org/abs/2504.20643)
24. Sternlicht, N., & Hope, T. (2025). *CHIMERA: A Knowledge Base of Scientific Idea Recombinations for Research Analysis and Ideation*. [arXiv:2505.20779](https://arxiv.org/abs/2505.20779)
25. Gao, Y., Bai, J., Zheng, T., Sun, Q., Zhang, Z., Li, J., Song, Y., & Fu, X. (2025). *CtrlHGen: Controllable Logical Hypothesis Generation for Abductive Reasoning in Knowledge Graphs*. [arXiv:2505.20948](https://arxiv.org/abs/2505.20948)
26. Swanson, K., Wu, W., Bulaong, N. L., et al. (2025). *The Virtual Lab of AI agents designs new SARS-CoV-2 nanobodies*. Nature. [DOI:10.1038/s41586-025-09442-9](https://doi.org/10.1038/s41586-025-09442-9)
27. Sourati, Z., Ziabari, A. S., & Dehghani, M. (2025). *The Homogenizing Effect of Large Language Models on Human Expression and Thought*. [arXiv:2508.01491](https://arxiv.org/abs/2508.01491)
28. Sun, Y., & Saparov, A. (2025). *Do Language Models Follow Occam's Razor? An Evaluation of Parsimony in Inductive and Abductive Reasoning* (InAbHyD). [arXiv:2509.03345](https://arxiv.org/abs/2509.03345)
29. Schapiro, S., Jagadish, A. K., Gladstone, A., Liu, Q. E., Shashidhar, S., Black, J., Moon, R., Hakkani-Tur, D., Ji, H., Stevenson, C. E., Varshney, L. R., Beaty, R. E., Griffiths, T. L., & Evans, J. A. (2025). *Measuring Combinatorial Creativity in Large Language Models and Humans* (Kombine). [arXiv:2509.21043](https://arxiv.org/abs/2509.21043)
30. Zhang, J., Yu, S., Chong, D., Sicilia, A., Tomz, M. R., Manning, C. D., & Shi, W. (2025). *Verbalized Sampling: How to Mitigate Mode Collapse and Unlock LLM Diversity*. [arXiv:2510.01171](https://arxiv.org/abs/2510.01171)
31. Gao, Y., Bai, J., Huang, Y., Fu, X., Sun, Q., & Song, Y. (2025). *Unifying Deductive and Abductive Reasoning in Knowledge Graphs with Masked Diffusion Model* (DARK). WWW 2026. [arXiv:2510.11462](https://arxiv.org/abs/2510.11462)
32. Jiang, L., Chai, Y., Li, M., Liu, M., Fok, R., Dziri, N., Tsvetkov, Y., Sap, M., Albalak, A., & Choi, Y. (2025). *Artificial Hivemind: The Open-Ended Homogeneity of Language Models (and Beyond)*. [arXiv:2510.22954](https://arxiv.org/abs/2510.22954)
33. Lee, T., Song, M., Yoon, C., Park, J., & Kang, J. (2025). *The Curious Case of Analogies: Investigating Analogical Reasoning in Large Language Models*. [arXiv:2511.20344](https://arxiv.org/abs/2511.20344)
34. Khojasteh, M., Jiang, Y., De Giorgis, S., van Harmelen, F., & Ilievski, F. (2026). *Enhancing Structural Mapping with LLM-derived Abstractions for Analogical Reasoning in Narratives* (YARN). [arXiv:2603.29997](https://arxiv.org/abs/2603.29997)
35. Salimi, M., Adim, S., Parnian, D., Alighardashi, N., Siavoshani, M. J., & Rohban, M. H. (2026). *Wiring the 'Why': A Unified Taxonomy and Survey of Abductive Reasoning in LLMs*. [arXiv:2604.08016](https://arxiv.org/abs/2604.08016)
36. Shen, A., Druckmann, S., & Zou, J. (2026). *Unlocking LLM Creativity in Science through Analogical Reasoning*. [arXiv:2605.11258](https://arxiv.org/abs/2605.11258)
