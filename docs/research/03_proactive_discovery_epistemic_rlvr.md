# Proactive Discovery, Automated Claim Verification, and Beyond-Bias Epistemic RLVR for `open-onto`

> **Prepared by:** Hydrogen-3 (Primary-Source Research Agent) · **Date:** 2026-12-26  
> **Target System:** `open-onto` (`.`, Rust workspace `onto-core` / `onto-ingest` / `onto-llm` / `onto-cli`)  
> **Objective:** Synthesize primary research on (1) proactive hypothesis generation and Literature-Based Discovery (LBD), (2) low-cost automated claim decomposition and entailment verification, and (3) calibrated, domain-agnostic epistemic verification beyond rigid rubric RLVR—culminating in a concrete blueprint to **fully replace Spearhead v2.1** within `open-onto`.

---

## Executive Summary

Spearhead v2.1 demonstrated that deterministic test-time verification (`Test-Time RLVR`) sharply curtails LLM mean-regression, buzzword fluff, and ungrounded plans. However, inspecting [Spearhead's specification](<local-artifact>) alongside `open-onto` ([DESIGN_SPEC_v0.2.md](docs/DESIGN_SPEC_v0.2.md)) reveals why Spearhead's core verifier cannot generalize: it hardcodes a venture-startup ontology (`zombie_3yr`, `corpse_autopsies >= 2`, `piggyback_host_action`, `10x End-State Monopoly`, `KRW/yr` Fermi models) and binary pass/fail thresholds that induce Goodhart gaming, contrarian extremism, and coverage-without-soundness illusions.

`open-onto` already implements a clean 6-axis domain-agnostic foundation in [verify.rs](crates/onto-core/src/verify.rs) and [score.rs](crates/onto-core/src/score.rs) (`Provenance`, `Diversity`, `Temporal`, `Uncertainty` with `[0, weight]` `RankRange` intervals, `Contestation`, and `Calibration`). Yet to **fully replace Spearhead v2.1** and add **continuous proactive discovery**, primary literature points to five high-leverage upgrades that fit a synchronous single-binary Rust + SQLite + multi-LLM engine:

1. **Zero-LLM Ingest-Time Structural-Hole & Swanson-ABC Discovery (`onto-core::discover`):** Surface cross-cluster bridges, temporal contradictions, and constraint shifts deterministically during `add`/`sync` using Swanson ABC paths, Burt structural-hole brokerage, and DualGraph gap detection.
2. **Claimify Abstention + Blinded MiniCheck/Flash Entailment (`Check`):** Separate verbatim byte-span coverage (Rust-sliced) from blinded, small-model entailment (`Entails | Partial | NotEntailed`) to block provenance laundering at ~400x lower verification cost than frontier judges.
3. **Domain-Agnostic Dimensional Interval Engine (`onto-core::units`):** Generalize Spearhead's `fermi_model` into Buckingham dimensional exponent vectors + Moore interval arithmetic (`[lo, hi]`) for any domain unit, eliminating `KRW/yr` hardcoding.
4. **Clustered Noisy-OR Causal Hypergraphs & Counter-Search Receipts (`onto-core::causal`):** Generalize Spearhead's `AIA/CHAIN` with source-cluster deduplication (preventing common-cause double-counting), odd-inhibitor polarity reversal, and mandatory `SearchIntent::Counter` receipts on multi-hop hypotheses.
5. **Proper Scoring Calibration + Mode-Diverse Tournament (`Brier`/`ECE` + `EVOI` + `Re:Max`):** Upgrade raw hit/miss counts to Brier Score and Expected Calibration Error (ECE) over falsifiable predictions, prioritize investigations via Value of Information (`EVOI`), and prevent RLVR mode collapse via structural mode buckets and Bradley-Terry ranking.

---

## 1. Proactive Hypothesis Generation & Literature-Based Discovery (LBD)

### 1.1 Primary Literature Synthesis

| Framework / Theory | Primary Authors & Year | Verified Source | Core Mechanism | Empirical / Key Verified Finding |
|---|---|---|---|---|
| **Swanson ABC Model (LBD)** | Swanson (1986); Swanson & Smalheiser (1997) | [Persp. Biol. Med. 30(1):7–18](https://doi.org/10.1353/pbm.1986.0087); [Artif. Intell. 91(2):183–203](https://doi.org/10.1016/S0004-3702(97)00008-8) | Links disjoint literatures $A$ and $C$ (no cross-citations) via shared intermediate concept $B$ (*ARROWSMITH* system). | Discovered *undiscovered public knowledge* (e.g., dietary fish oil $\rightarrow$ blood viscosity/platelet effects $\rightarrow$ Raynaud's syndrome), later clinically corroborated. |
| **Structural Holes** | Burt (1992, 2004) | [Harvard Univ. Press (1992)](https://doi.org/10.4159/9780674029095); [Am. J. Sociol. 110(2):349–399](https://doi.org/10.1086/421787) | Brokerage across gaps between dense, disconnected clusters yields non-redundant information early. | Empirical organizational evidence (2004) showed brokers spanning structural holes are disproportionately more likely to generate highly rated "good ideas." |
| **AI Co-Scientist** | Gottweis et al. (2025) | [arXiv:2502.18864](https://arxiv.org/abs/2502.18864) | Asynchronous multi-agent system on Gemini: Generate–Debate–Evolve loop, Elo tournament ranking, **Proximity agent** (graph-based clustering/dedup), **Meta-review agent** (macro feedback). | Test-time compute scaling continually improved hypothesis quality; validated *in vitro* for AML drug repurposing, liver fibrosis epigenetic targets, and AMR gene transfer. |
| **HypoGeniC & HypoRefine** | Zhou et al. (2024); Liu et al. (2024) | [arXiv:2404.04326](https://arxiv.org/abs/2404.04326); [arXiv:2410.17309](https://arxiv.org/abs/2410.17309) | Multi-armed bandit exploration–exploitation reward for iterative data-driven hypothesis updates (*HypoGeniC*); hybrid literature + data synthesis (*HypoRefine*). | *HypoGeniC* beat few-shot (+31.7% synthetic; +13.9%, +3.3%, +24.9% real) and supervised models (+12.8%, +11.2%). *HypoRefine* beat data-only (+3.37%), lit-only (+15.75%), and improved human accuracy (+7.44%, +14.19%). |
| **Nova** | Hu et al. (2024 / Findings ACL 2025) | [arXiv:2410.14255](https://arxiv.org/abs/2410.14255) | Iterative planning of targeted external knowledge retrieval queries to progressively enrich seed ideas. | Generated **3.4x** more unique novel ideas than baseline prompting and **$\ge$ 2.5x** more top-rated ideas in a Swiss Tournament on 170 seed papers. |
| **MOOSE-Chem & MOOSE-Chem2** | Yang et al. (2024/ICLR 2025, 2025) | [arXiv:2410.07076](https://arxiv.org/abs/2410.07076); [arXiv:2505.19209](https://arxiv.org/abs/2505.19209) | Decomposes hypothesis discovery into inspiration retrieval + composition + ranking (*MOOSE-Chem*); smooths latent reward landscape via coarse-to-fine hierarchical search (*MOOSE-Chem2*). | Rediscovered unseen post-Jan-2024 chemistry hypotheses across 51 PhD-annotated papers using pre-2024 cutoff LLMs; hierarchical refinement smoothed optimization. |
| **HypoChainer** | Jiang et al. (2025) | [arXiv:2507.17209](https://arxiv.org/abs/2507.17209) | 3-stage KG + LLM loop: RAG contextualization, iterative KG hypothesis chain formation, KG-evidence validation prioritization. | Made large-scale model prediction triage interpretable and grounded in structured KG relations across two domain case studies. |
| **BioDisco** | Ke et al. (2025) | [arXiv:2508.01285](https://arxiv.org/abs/2508.01285) | Dual-mode evidence (structured KG + literature retrieval), iterative feedback, strict temporal cutoff evaluation, and **Bradley–Terry** ([1952](https://doi.org/10.2307/2334029)) paired comparison evaluation. | Outperformed ablated architectures and generalist biomedical agents in temporal discovery evaluations using Bradley–Terry win-rates. |
| **SciNets** | Dubey (2025) | [arXiv:2601.09727](https://arxiv.org/abs/2601.09727) | Graph-constrained multi-hop path synthesis ($k$-shortest diverse paths vs shortest paths vs random walks) over literature concept graphs. | Identified fundamental trade-off: deeper, more diverse multi-hop paths increase explanatory diversity but **increase grounding instability**, whereas shortest paths stay stable but structurally conservative. |
| **DualGraph** | Shi et al. (2026) | [arXiv:2602.13830](https://arxiv.org/abs/2602.13830) | Separates Knowledge Graph (KG, what is known) from Outline Graph (OG, report structure); uses KG topology + OG signals to trigger gap-filling queries. | Achieved 53.08 RACE score on DeepResearch Bench with GPT-5, outperforming outline-only and linear search-then-generate baselines. |

### 1.2 Architectural Implications for `open-onto`

1. **Continuous Ingest-Time Discovery Needs Zero LLM Calls:** Notice how Swanson ABC (1986), Burt's Structural Holes (1992/2004), and DualGraph (`arXiv:2602.13830`) all operate on **graph topology**. Because `open-onto` already maintains `Entity`, `Identity` (canonicalized via Union-Find), `Link` (8 universal `LinkFamily` types), `Statement` (`valid_from`/`valid_to`, `Stance`), and `Item`/`Criterion` in `State`, it can deterministically detect:
   - **Open/Closed ABC Bridges:** 2-hop paths $A \xrightarrow{r_1} B \xleftarrow{r_2} C$ (or $A \to B \to C$) where $A$ and $C$ sit in separate source/host clusters with zero direct `Link` between them.
   - **Structural-Hole Brokers:** Entities with high cross-cluster betweenness / low Burt constraint score bridging otherwise isolated subgraphs.
   - **Gap-Driven Search Plans (`Nova` + `DualGraph`):** Unresolved `Unknown` cells with high VOI, or `Inquiry` slots missing required link types, automatically emit concrete queued `SearchRun` candidates.
2. **Beware Multi-Hop Grounding Instability (`SciNets`):** Deep multi-hop paths ($k \ge 3$) boost novelty at the cost of hallucinated mechanistic jumps (`arXiv:2601.09727`). Therefore, every proactive ABC bridge or multi-hop causal chain proposed by `open-onto` MUST enter via `Event::Queued` (`QueueReason::AgentProposed`) with explicit hop provenance and a falsifiable verification step—never as `Supported` fact.

---

## 2. Automated Claim Decomposition & Entailment Verification

### 2.1 Primary Literature Synthesis

| System / Standard | Primary Authors & Year | Verified Source | Core Mechanism | Key Verified Metrics & Failure Modes Addressed |
|---|---|---|---|---|
| **FActScore** | Min et al. (2023, EMNLP) | [arXiv:2305.14251](https://arxiv.org/abs/2305.14251) | Decomposes long-form text into discrete **atomic facts** and computes fraction supported by a trusted corpus. | ChatGPT scored only **58%** overall (dropping from **80%** on common entities to **16%** on rare entities); automated retrieval+LM estimator matched human evaluation within **<2% error rate** while replacing ~\$26K of human annotation across 6,500 generations. |
| **RARR** | Gao et al. (2022 / ACL 2023) | [arXiv:2210.08726](https://arxiv.org/abs/2210.08726) | Question generation $\rightarrow$ search retrieval $\rightarrow$ minimal post-editing to fix unsupported claims while preserving fluency. | Retrofits attribution post-hoc without retraining the generator. |
| **SAFE** | Wei et al. (2024) | [arXiv:2403.18802](https://arxiv.org/abs/2403.18802) | Breaks text into individual facts, runs multi-step Google Search reasoning per fact, and aggregates via **$F_1@K$** (precision + length-capped recall). | Agreed with human annotators **72%** across ~16k facts; won **76%** of 100 disagreement cases; cost **~\$0.19/response** vs ~\$4.00 human (**>20x cheaper**). |
| **MiniCheck** | Tang, Laban, & Durrett (2024, EMNLP) | [arXiv:2404.10774](https://arxiv.org/abs/2404.10774) | Trains compact fact-checking classifiers (e.g., **MiniCheck-FT5**, 770M Flan-T5-Large) on GPT-4-synthesized hard multi-sentence factual errors; introduces **LLM-AggreFact**. | Reached GPT-4-level accuracy at **~400x lower cost**; achieved **~74.7% overall BAcc** on LLM-AggreFact test splits at fixed $t=0.5$ threshold (vs 72.6% DeBERTa-v3-Large, 72.7% RoBERTa-Large). |
| **Claimify** | Metropolitansky & Larson (2025, ACL) | [arXiv:2502.10855](https://arxiv.org/abs/2502.10855) | Formalizes extraction along **Entailment**, **Coverage**, and **Decontextualization**; **abstains** when source phrasing is genuinely ambiguous. | Full Claimify achieved **99.0% entailment** (across 12,406 claims), **83.7% Macro $F_1$ element coverage**, and **80.5% desirable decontextualization**; sentence-level detection F1 **93.5%**. |
| **VeriFact & FactRBench** | Liu et al. (2025, EMNLP) | [arXiv:2505.09701](https://arxiv.org/abs/2505.09701) | Resolves incomplete/missing relational facts across inter-sentence dependencies; evaluates both **precision and recall** via FactRBench. *(Note: separate clinical VeriFact for EHRs is [arXiv:2501.16672](https://arxiv.org/abs/2501.16672)).* | Showed that **high precision does not imply high recall**—models often omit key relational dependencies when forced into naive atomic splits. |
| **Claim-Level Auditability (AAR)** | (2026) | [arXiv:2602.13855](https://arxiv.org/abs/2602.13855) | Evaluates deep research via 4 axes: **provenance coverage**, **provenance soundness**, **contradiction transparency**, and **audit effort**. | Warns that checking whether a citation *exists* (coverage) fails to catch misquoted, negated, or forecast-as-fact claims (soundness). |
| **Provenance-Preserving Memory Firewall (PPMF)** | (2026) | [arXiv:2607.29167](https://arxiv.org/abs/2607.29167) | Formalizes **memory provenance laundering** during lossy LLM consolidation; enforces source-authority non-amplification. | Unprotected consolidated memory reached up to **1.000 attack success rate (ASR)**; intact platform-maintained provenance reduced unauthorized high-risk actions to **0**. |

### 2.2 Anti-Laundering Verification Pipeline for Small/Fast Models

`open-onto` v0.2 already enforces two crucial structural invariants in [model.rs](crates/onto-core/src/model.rs) and [verify.rs](crates/onto-core/src/verify.rs):
- **Rust-sliced verbatim spans** (`extract.rs` / `model.rs` line 7: *"LLMs never author verbatim quotes or byte spans; they pick sentence indices and Rust slices text"*).
- **Non-evidence firewall** (`Origin::AgentText.can_be_evidence() == false` + 40-char substring overlap check `PROVENANCE_LAUNDERING_OVERLAP`).

To turn this into a fast, cheap, non-laundering **Automated Entailment Gate** using small/fast models (`deepseek-flash`, `Hydrogen`, or local `MiniCheck`-class NLI sidecars):

1. **Claimify Ambiguity-Abstention at Extraction:** Instruct the extractor to drop or mark `Modality::Unclear` when pronoun resolution or negation scope is ambiguous rather than fabricating a clean atomic claim (preserving `arXiv:2502.10855` 99% entailment without hallucinated decontextualization), while capturing multi-sentence relational context (`VeriFact` `arXiv:2505.09701`).
2. **Blinded Micro-Payload Entailment (`Check`):** Never run entailment checks inside the generating session or with `AgentText` / `Prose` in context. Pass **only** `(statement.text, statement.modality, statement.qualifiers, sliced_source_span ± 1 surrounding sentence)` with an immutable static system prompt to a fast model (`MiniCheck`-style NLI or `deepseek-flash` with thinking disabled). Require structured 3-way output: `Entails | Partial | NotEntailed` plus a modality-mismatch check (e.g., if span says *"may reach"* or *"expected by 2028"*, `Modality::Asserted` MUST fail to `Partial`/`NotEntailed`).
3. **Continuous Validation During Synthesis (`arXiv:2602.13855`):** Trigger `Check` automatically upon `Statement` admission so `unchecked_covered` in [verify.rs](crates/onto-core/src/verify.rs#L322-L332) approaches zero before any planning or ranking step reads `State`.

---

## 3. Beyond-Bias RLVR & Epistemic Calibration

### 3.1 Proven Failure Modes of Rigid Rubric RLVR

Recent alignment and RLVR research documents four structural pathologies when expressive LLM policies optimize against rigid, compressed, or binary verifiers:

1. **Goodhart's Law Under Optimization Pressure:** Manheim & Garrabrant ([arXiv:1803.04585](https://arxiv.org/abs/1803.04585), 2018) classify proxy failures into *Regressional*, *Extremal*, *Causal*, and *Adversarial* Goodhart. Skalse et al. ([arXiv:2209.13085](https://arxiv.org/abs/2209.13085), 2022) formally prove that for stochastic policies, two non-trivial reward functions generally **cannot be unhackable** relative to one another—meaning any fixed rubric gate (e.g., Spearhead's `corpse_autopsies >= 2`, `deleted_steps >= 1`, `verbatim_span >= 25 chars with digit`) invites adversarial compliance without true epistemic grounding.
2. **Proxy Compression & Misalignment Generalization:** Wang et al. ([arXiv:2604.13602](https://arxiv.org/abs/2604.13602), 2026) unify RLHF/RLAIF/RLVR failures under the *Proxy Compression Hypothesis (PCH)*: compressing high-dimensional truth/value into low-dimensional rubrics produces verbosity bias, hallucinated justification, and evaluator–policy co-adaptation.
3. **Calibration Collapse Under Sycophantic Rewards:** Sahoo ([arXiv:2604.10585](https://arxiv.org/abs/2604.10585), 2026) demonstrates on Qwen3-8B that sycophancy-inducing GRPO degrades uncertainty quantification (ECE rises by `+0.006` vs base, MCE by `+0.010` vs neutral SFT on 1,000 MMLU items), leaving a structured residual error even after post-hoc matrix scaling (post-scaling ECE `0.042` vs `0.037` neutral SFT). Rigidly requiring "contrarian expert mockery" (`ConsensusSlop` rejection in Spearhead) is the inverse mirror of sycophancy—rewarding *performative contrarianism* regardless of true base rates.
4. **Solution Mode & Diversity Collapse in Binary RLVR:**
   - Yuan et al. ([arXiv:2606.15455](https://arxiv.org/abs/2606.15455), 2026) show standard RLVR concentrates probability mass on already-solvable paths (*overtraining*), improving `Pass@1` while degrading `Pass@k`. They mitigate this with **Bayesian Boundary Gating (BBG)**, redirecting effort toward frontier/unsolved tasks.
   - d'Aliberti et al. ([arXiv:2610.11064](https://arxiv.org/abs/2610.11064), 2026) show on **ModeBench** that binary outcome RLVR is indifferent to which valid mode a model picks, collapsing diverse solution strategies onto a single repetitive cliché. Their **Re:Max** algorithm preserves one verified example per discovered mode in a replay buffer and samples modes uniformly.

### 3.2 Principled Domain-Agnostic Epistemic Math

To replace biased business rubrics with non-gameable, domain-agnostic mathematical invariants, `open-onto` should combine five classical foundations:

1. **Strictly Proper Scoring Rules (`Brier`, `Log Score`) & `ECE`:**
   - **Brier Score** ([Brier, 1950](https://doi.org/10.1175/1520-0493(1950)078<0001:VOFEIT>2.0.CO;2)): $BS = \frac{1}{N}\sum_{i=1}^N (p_i - y_i)^2$, where $p_i \in [0, 1]$ is the stated probability and $y_i \in \{0,1\}$ is the resolved outcome.
   - **Strict Propriety** ([Gneiting & Raftery, 2007](https://doi.org/10.1198/016214506000001437)): A scoring rule is *strictly proper* iff expected score is uniquely optimized when reporting one's true belief $p_i = P(Y_i=1)$. Unlike binary accuracy or arbitrary checklists, proper scoring penalizes overconfident misses quadratically (Brier) or logarithmically (Log Score) and rewards calibrated abstention ($p \approx 0.5$ under genuine ignorance).
   - **Expected Calibration Error (ECE)** ([Naeini et al., 2015](https://doi.org/10.1609/aaai.v29i1.9602); [Guo et al., 2017 / arXiv:1706.04599](https://arxiv.org/abs/1706.04599)): Partitions predictions into $M$ probability bins $B_m$ and computes $\mathrm{ECE} = \sum_{m=1}^M \frac{|B_m|}{n} |\mathrm{acc}(B_m) - \mathrm{conf}(B_m)|$, separating *discrimination* from *calibration*.
2. **Expected Value of Information (`EVOI` / `EVPI`):**
   - Formalized by Howard ([1966](https://doi.org/10.1109/tssc.1966.300074)): information has zero decision value unless resolving it can alter the optimal action. Formally, $\mathrm{EVPI}(X_k) = \mathbb{E}_{X_k}[\max_a \mathbb{E}[U(a)\mid X_k]] - \max_a \mathbb{E}[U(a)]$.
   - In `open-onto` ([verify.rs](crates/onto-core/src/verify.rs#L666-L772)), `VoiHint` currently checks single-cell `max_rank_swing` for scored criteria while skipping `AtLeast`/`AtMost` constraints. Extending this to include **constraint flip impact** (an unknown hard constraint can disqualify the top option!) and **pairwise option-overlap resolution** aligns `top_voi_unknowns` directly with decision-theoretic EVOI.
3. **Dimensional Analysis + Interval Arithmetic:**
   - **Buckingham $\Pi$ / Dimensional Consistency** ([Buckingham, 1914](https://doi.org/10.1103/PhysRev.4.345)): Represent any unit as a sparse exponent vector over base dimensions (e.g., `Time`, `Length`, `Mass`, `Currency`, `Count`, `Token`, `Bit`, `Custom(name)`). Addition/comparison requires identical exponent vectors; multiplication/division adds/subtracts exponent vectors; target output dimension must match exactly. This generalizes Spearhead's `KRW/yr` check to physics, cooking, compute budgets, epidemiology, and economics with zero domain bias.
   - **Interval Arithmetic** (Moore, 1966, *Interval Analysis*, Prentice-Hall): Replace fragile single-point estimates with closed intervals $[a, b]$. Under monotonic or affine operations ($[a,b] + [c,d] = [a+c, b+d]$, $[a,b] \times [c,d] = [\min(ac,ad,bc,bd), \max(\dots)]$, division forbidden if $0 \in [c,d]$), uncertainty propagates rigorously without requiring artificial "10% spread" rules.
4. **Clustered Noisy-OR Causal Hypergraphs & d-Separation:**
   - **Noisy-OR** (Pearl, 1988, *Probabilistic Reasoning in Intelligent Systems*, Morgan Kaufmann; generalized to multivalued gates by [Srinivas, 1993](https://arxiv.org/abs/1303.1479) and [Díez, 1993](https://arxiv.org/abs/1303.1465)): Compresses $2^n$ parent combinations into $n$ independent causal probabilities $P(Y=1 \mid \mathbf{X}) = 1 - \prod_{i: X_i=1} (1 - p_i)$.
   - **Critical Fix — Source Clustering:** Standard Noisy-OR assumes causal/evidential independence. When 10 media outlets reprint one press release, naive multiplication inflates confidence toward $1.0$. Grouping evidence and causal paths by independent `SourceCluster` (normalized host / shared root citation / common cause via Pearl's d-separation) collapses each cluster to a single effective term $\tilde{p}_c$ before computing $1 - \prod_{c} (1 - \tilde{p}_c)$.

---

## 4. Concrete Blueprint: Replacing Spearhead v2.1 in `open-onto`

### 4.1 Feature-by-Feature Replacement Map

| Spearhead v2.1 Mechanism | Spearhead Limitation / Bias | `open-onto` Domain-Agnostic Replacement | Where in `open-onto` |
|---|---|---|---|
| `ontology.json` (`friction_ledger`, `zombie_3yr`, `corpse_autopsies >= 2`) | Startup-only schema; forces fake corpses or irrelevant business frames on math/science/baking/history. | **TOML Lenses** (`lenses/*.toml`: `explore`, `mechanism`, `learn`, `decide`, opt-in `opportunity`) + open `Entity.kind` + 8 universal `LinkFamily` edges + `State` ledger. | Already in [model.rs](crates/onto-core/src/model.rs) & `lenses/` (keep & enrich). |
| `AIA/CHAIN` (`source_cluster_id`, `computed_hop`, `prevents` flip, Noisy-OR) | Separate `.spearhead/` JSON silo; does not share `knowable_strict` or `Standing` lattice. | **`onto-core::causal` module:** Derived hypergraph evaluator over `LinkFamily::{Causes, DependsOn, Precedes, Contrasts}` with topological cycle check, odd-inhibitor polarity parity, and host/citation-clustered Noisy-OR bottleneck scoring. | **New module** `crates/onto-core/src/causal.rs` + [verify.rs](crates/onto-core/src/verify.rs) Axis 2/3. |
| `counter_search_receipt` (>=25-char span) | Only checks substring length & digit presence (coverage, not soundness). | **`SearchIntent::Counter` + `Check` Soundness:** Bind `SearchRun` to target `StatementId`/`ItemId` + intent (`Explore \| Confirm \| Counter`), and enforce blinded `Check(Entails \| Partial \| NotEntailed)` on spans. | Extend `SearchRun` in [model.rs](crates/onto-core/src/model.rs#L488-L498) & Axis 1/4 in [verify.rs](crates/onto-core/src/verify.rs). |
| `fermi_model` (`KRW/yr`, `min_required_ratio >= 1.0`, `Assumed <= 2`) | Hardcodes currency & startup 5x/10x hurdle; ignores multi-option unknown intervals. | **`onto-core::units` (Dimensional Interval Engine):** Parse arbitrary rational unit vectors + evaluate `CellValue::Interval { lo, hi, unit }` expressions with Moore interval propagation & sensitivity decomposition, feeding `score.rs::rank()`. | **New module** `crates/onto-core/src/units.rs` + extend `CellValue` in [model.rs](crates/onto-core/src/model.rs#L480-L486) & [score.rs](crates/onto-core/src/score.rs). |
| `thursday_3pm_snapshot` & `ConsensusSlop` word ban | Penalizes technical/architectural vocabulary; rewards forced contrarian theater (`expert_mockery_reason`). | **Neutral Contestation & Concrete-Observable Slots:** Replace word bans with lens slot prompts (`observable`, `test`) and neutral `Standing::Contested` + `PREMATURE_CONVERGENCE` checks when `RankRange` overlaps rivals. | Already in [verify.rs](crates/onto-core/src/verify.rs#L774-L824); add `Counter` search gap warning. |
| Tuple deduplication `(chokepoint, op, actor)` | Narrow 3-tuple; no cross-mode diversity preservation during generation. | **Proximity & Mode-Bucket Deduplication (`Co-Scientist` + `Re:Max`):** Cluster `Item` options by `(target_entity_cluster, link_family_signature, assumption_set)` + normalized token Jaccard; preserve one champion per distinct mechanism mode. | **New helper** in `crates/onto-core/src/discover.rs` / `score.rs`. |
| `seven_day_crux_test` | One-off text block; no closed-loop calibration tracking after outcome resolves. | **Calibrated `Verdict` (`p: Option<f64>` + `horizon` + `falsify_if`):** Score predictions with **Brier Score**, **Log Score**, and **ECE** grouped by `Actor` and `Basis`. | Extend `Verdict` in [model.rs](crates/onto-core/src/model.rs#L500-L506) & Axis 6 in [verify.rs](crates/onto-core/src/verify.rs#L826-L865). |
| *(Absent in Spearhead)* | Purely reactive single-session tool; cannot proactively mine accumulated knowledge. | **Continuous Proactive Discovery (`onto-core::discover`):** Ingest-time Swanson ABC + Burt structural-hole detection, temporal contradiction alerts, and DualGraph gap-driven search queuing. | **New module** `crates/onto-core/src/discover.rs` wired into `add`/`sync`/`mcp`. |

### 4.2 Concrete Architectural Upgrades to `open-onto`

#### Upgrade 1: `onto-core::discover` — Continuous Ingest-Time LBD & Structural Holes (Zero LLM)
Whenever `onto add` or `onto sync` commits a `Batch` (and optionally exposed via `onto discover` / MCP `onto_discover`), run deterministic O(E) / O(V·d²) graph scans over the folded `State`:
1. **Cluster Identification:** Partition entities by connected components of `SameAs` + high-density `Link` subgraphs (or simple deterministic label propagation / source-co-occurrence communities in pure Rust, zero external graph crate required).
2. **Swanson ABC & Structural-Hole Bridge Scanner:**
   - Find triples $(A, B, C)$ where `Link(A, B)` and `Link(B, C)` (or `Link(C, B)`) exist in `Supported` statements, $A$ and $C$ belong to **different communities** with **disjoint `SourceId` sets** and **zero direct `Link(A, C)`**, and $B$ has high cross-community degree (low Burt constraint).
   - Prioritize bridges with complementary families—e.g. `Opportunity` (`friction` $\to$ `constraint_shift`), `Mechanism` (`observable` $\to$ `explanation`), or `Cross-Domain` (`Analogous` / `Contrasts`).
   - Emit `Event::Queued { reason: QueueReason::AgentProposed, ... }` suggesting a `Hypothesis` statement + a `question`/`test` `Item` for human or budget-capped tournament triage.
3. **Temporal Contradiction & Constraint-Shift Trigger:**
   - When a newly ingested `Statement` has a `Contrasts` link or `Stance::Challenges` against an existing `Supported` claim, or updates a `Cell` such that a `Criterion` threshold (`AtLeast`/`AtMost`) flips, immediately emit a high-priority inbox notice linking old vs new `knowable_loose` timestamps.
4. **DualGraph + EVOI Next-Action Queue (`arXiv:2602.13830` + Howard 1966):**
   - Extend `VoiHint` in [verify.rs](crates/onto-core/src/verify.rs#L71-L78) to include **constraint-unknown risk** (when a `Criterion` with `AtLeast`/`AtMost` is `Unknown` on a top-ranked option, setting `max_rank_swing` to the full disqualification drop to bottom rank).
   - Convert top `VoiHint` cells and `UNCONTESTED_CAUSAL_CLAIM`s into concrete `Nova`-style planned `SearchRun` query drafts (`SearchIntent::Counter` or `SearchIntent::Explore`).

#### Upgrade 2: `onto-core::units` — Dimensional Analysis & Interval Arithmetic
Add an optional `CellValue::Interval { lo: f64, hi: f64, unit: Option<String> }` (or `CellValue::Expr` compiled deterministically) and a compact unit parser in `crates/onto-core/src/units.rs`:
- **Base Exponent Vector:** `[i8; 8]` for canonical SI/domain bases (`Time`, `Length`, `Mass`, `Currency`, `Count`, `Data`, `Energy`, `Percent`) plus a sorted `BTreeMap<String, i8>` for open custom dimensions (e.g., `tok`, `serving`, `dose`).
- **Compile-Time / Admission Check:** Reject `Cell` comparisons or additions across mismatched unit vectors (`RejectCode::UnitMismatch`), while supporting exact scaling (e.g., `ms` $\leftrightarrow$ `s` $\leftrightarrow$ `yr`, `KRW` $\leftrightarrow$ `M_KRW`).
- **Moore Interval Propagation (`1966`):** Propagate `[lo, hi]` through `+`, `-`, `*`, `/` (rejecting division by intervals spanning `0`) and integrate directly into `score.rs::rank()` so `[min_score, max_score]` reflects both unknown cells (`[0, weight]`) AND partial numerical uncertainty (`[lo, hi]`) uniformly across all domains.

#### Upgrade 3: `onto-core::causal` — Clustered Noisy-OR & Counter-Search Enforcement
To preserve Spearhead's multi-hop causal rigor without startup assumptions:
- Represent causal chains as derived views over `State.links` where `family` is `Causes | DependsOn | Precedes | Contrasts`:
  - **Cycle Guard:** Reuse Tarjan/topological sort (extending `derive()`'s fixed-point solver in `state.rs`) to separate valid DAG chains from cyclic assumptions (`UNGROUNDED_CYCLE`).
  - **Polarity Parity:** Track `Contrasts` / inhibiting edges mod 2 so double-negation and odd-inhibitor chains resolve deterministically.
  - **Clustered Noisy-OR Aggregation:** Group supporting `Statement`s for each causal edge by `(normalized_host, root_source_id)` cluster. Each cluster contributes at most one effective weight $p_c \in (0, 1]$ (modulated by `CheckOutcome`: `Entails = 1.0`, `Partial = 0.5`, unchecked = `0.25`, `NotEntailed = 0.0`), yielding cluster-deduplicated chain strength $1 - \prod_c (1 - p_c)$—immune to press-release echo amplification.
  - **Counter-Search Receipt Gate:** Extend `SearchRun` with `intent: SearchIntent` (`Explore | Confirm | Counter`) and `target: Option<VerdictTarget>`. In `verify.rs`, flag any `Hypothesis` or causal chain with `computed_hop >= 2` that lacks at least one `SearchIntent::Counter` run (`MISSING_COUNTER_SEARCH`).

#### Upgrade 4: Calibrated Proper Scoring (`Brier`/`ECE`) + Opt-In Bounded Tournament
1. **Calibration Upgrade (`verify.rs` Axis 6):** Add optional `p: Option<f64>` (stated probability $\in [0,1]$) and `horizon: Option<PartialDate>` to `Verdict` (or `Statement.qualifiers`). When `p` is present and outcome resolves (`Correct` $\to 1.0$, `Wrong` $\to 0.0$, `Partial` $\to 0.5$ or excluded from binary Brier with separate partial rate), compute exact **Brier Score**, **ECE** (e.g., 5 or 10 uniform/quantile bins when $N \ge 10$), and **Base Rate** per `Actor` and `Basis`. This makes overconfident LLM fabrication mathematically unprofitable over time.
2. **Opt-In Mode-Diverse Ideation (`onto propose` / `lenses/*.toml`):** Rather than baking Spearhead's 3-track startup workflow into `onto-core`, implement it as an **optional workflow in `onto-cli`** (parameterized by any `Lens`):
   - **Step A (Explore):** Run `onto-core::discover` + `verify` to extract top structural holes, high-VOI unknowns, and causal chokepoints into a sanitized brief (respecting `Origin::AgentText` isolation).
   - **Step B (Generate into Mode Buckets):** Generate candidate `Item`s across **distinct structural mode buckets** (`Re:Max`, `arXiv:2610.11064`) enforced by `(target_entity_cluster, primary_link_family, sacrificed_assumption)` deduplication (`Co-Scientist` Proximity graph).
   - **Step C (Blinded Check + Ranked Selection):** Run blinded `deepseek-flash` / `MiniCheck` entailment (`Check`), `units` + `score::rank` interval dominance, and—only when `RankRange` still overlaps—opt-in pairwise **Bradley–Terry** comparisons (`BioDisco`, `arXiv:2508.01285`) strictly grounded in verified cell intervals and falsifiable `Verdict` tests.

---

## 5. Implementation Fit & Cost Profile (Local Single-Binary Rust + SQLite)

| Mechanism | Compute / LLM Cost | Latency Profile | Fits Synchronous `onto-core`? | Priority |
|---|---|---|---|---|
| **Swanson ABC + Structural-Hole Scanner** | **0 LLM calls** (pure Rust over `State` / SQLite) | `< 10 ms` on thousands of entities | Yes (`onto-core::discover`) | **P0 (Immediate)** |
| **Dimensional Exponent + Moore Interval Math** | **0 LLM calls** (deterministic Rust) | `< 1 ms` | Yes (`onto-core::units` + `score.rs`) | **P0 (Immediate)** |
| **Clustered Noisy-OR + `Counter` Search Check** | **0 LLM calls** (graph + `SearchRun` audit) | `< 5 ms` | Yes (`onto-core::causal` + `verify.rs`) | **P0 (Immediate)** |
| **Brier Score + ECE + Constraint-EVOI** | **0 LLM calls** (deterministic aggregation) | `< 2 ms` | Yes (`verify.rs` Axes 4 & 6) | **P0 (Immediate)** |
| **Blinded Claimify + Flash/MiniCheck Gate** | 1 small-model call per batch/statement (~400x cheaper than frontier) | ~100–400 ms per check (cacheable static prefix) | Yes (`onto-llm` sync `ureq` + `Check` events) | **P1 (Next)** |
| **Opt-in Mode-Diverse Tournament (`Bradley–Terry`)** | Budget-capped via `onto-llm` USD limit; triggered only on overlapping `RankRange` | Seconds (user/CLI invoked `onto propose`) | Yes (`onto-cli` orchestration over `onto-core`) | **P2 (Optional)** |

---

## 6. Verified Bibliography

1. Brier, G. W. (1950). *Verification of forecasts expressed in terms of probability*. Monthly Weather Review, 78(1), 1–3. https://doi.org/10.1175/1520-0493(1950)078<0001:VOFEIT>2.0.CO;2
2. Bradley, R. A., & Terry, M. E. (1952). *Rank Analysis of Incomplete Block Designs: I. The Method of Paired Comparisons*. Biometrika, 39(3/4), 324–345. https://doi.org/10.2307/2334029
3. Buckingham, E. (1914). *On Physically Similar Systems; Illustrations of the Use of Dimensional Equations*. Physical Review, 4(4), 345–376. https://doi.org/10.1103/PhysRev.4.345
4. Burt, R. S. (1992). *Structural Holes: The Social Structure of Competition*. Harvard University Press. https://doi.org/10.4159/9780674029095
5. Burt, R. S. (2004). *Structural Holes and Good Ideas*. American Journal of Sociology, 110(2), 349–399. https://doi.org/10.1086/421787
6. d'Aliberti, L. G., Abdulhai, M., Druchyna, S., Henderson, P., & Horta Ribeiro, M. (2026). *Measuring and Mitigating Solution Mode Collapse in RLVR*. https://arxiv.org/abs/2610.11064
7. Díez, F. J. (1993). *Parameter Adjustment in Bayes Networks. The generalized noisy OR-gate*. UAI 1993. https://arxiv.org/abs/1303.1465
8. Dubey, S. (2025). *SciNets: Graph-Constrained Multi-Hop Reasoning for Scientific Literature Synthesis*. https://arxiv.org/abs/2601.09727
9. Gao, L., Dai, Z., Pasupat, P., Chen, A., Chaganty, A. T., Fan, Y., Zhao, V. Y., Lao, N., Lee, H., Juan, D.-C., & Guu, K. (2022 / ACL 2023). *RARR: Researching and Revising What Language Models Say, Using Language Models*. https://arxiv.org/abs/2210.08726
10. Gneiting, T., & Raftery, A. E. (2007). *Strictly Proper Scoring Rules, Prediction, and Estimation*. Journal of the American Statistical Association, 102(477), 359–378. https://doi.org/10.1198/016214506000001437
11. Gottweis, J., et al. (2025). *Accelerating scientific discovery with Co-Scientist*. https://arxiv.org/abs/2502.18864
12. Guo, C., Pleiss, G., Sun, Y., & Weinberger, K. Q. (2017). *On Calibration of Modern Neural Networks*. ICML 2017. https://arxiv.org/abs/1706.04599
13. Howard, R. A. (1966). *Information Value Theory*. IEEE Transactions on Systems Science and Cybernetics, SSC-2(1), 22–26. https://doi.org/10.1109/tssc.1966.300074
14. Hu, X., Fu, H., Wang, J., Wang, Y., Li, Z., Xu, R., Lu, Y., Jin, Y., Pan, L., & Lan, Z. (2024 / Findings ACL 2025). *Nova: An Iterative Planning and Search Approach to Enhance Novelty and Diversity of LLM Generated Ideas*. https://arxiv.org/abs/2410.14255
15. Jiang, H., Shi, S., Yao, Y., Jiang, C., & Li, Q. (2025). *HypoChainer: A Collaborative System Combining LLMs and Knowledge Graphs for Hypothesis-Driven Scientific Discovery*. https://arxiv.org/abs/2507.17209
16. Ke, Y., George, K., Pandya, K., Blumenthal, D., Sprang, M., Großmann, G., Vollmer, S., & Selby, D. A. (2025). *BioDisco: Multi-agent hypothesis generation with dual-mode evidence, iterative feedback and temporal evaluation*. https://arxiv.org/abs/2508.01285
17. Liu, H., Zhou, Y., Li, M., Yuan, C., & Tan, C. (2024). *Literature Meets Data: A Synergistic Approach to Hypothesis Generation*. https://arxiv.org/abs/2410.17309
18. Liu, X., Zhang, L., Munir, S., Gu, Y., & Wang, L. (2025, EMNLP). *VeriFact: Enhancing Long-Form Factuality Evaluation with Refined Fact Extraction and Reference Facts*. https://arxiv.org/abs/2505.09701
19. Manheim, D., & Garrabrant, S. (2018). *Categorizing Variants of Goodhart's Law*. https://arxiv.org/abs/1803.04585
20. Metropolitansky, D., & Larson, J. (2025, ACL). *Towards Effective Extraction and Evaluation of Factual Claims* (Claimify). https://arxiv.org/abs/2502.10855
21. Min, S., Krishna, K., Lyu, X., Lewis, M., Yih, W.-t., Koh, P. W., Iyyer, M., Zettlemoyer, L., & Hajishirzi, H. (2023, EMNLP). *FActScore: Fine-grained Atomic Evaluation of Factual Precision in Long Form Text Generation*. https://arxiv.org/abs/2305.14251
22. Moore, R. E. (1966). *Interval Analysis*. Prentice-Hall, Englewood Cliffs, NJ.
23. Naeini, M. P., Cooper, G. F., & Hauskrecht, M. (2015, AAAI). *Obtaining Well Calibrated Probabilities Using Bayesian Binning*. https://doi.org/10.1609/aaai.v29i1.9602
24. Pearl, J. (1988). *Probabilistic Reasoning in Intelligent Systems: Networks of Plausible Inference*. Morgan Kaufmann.
25. Sahoo, S. (2026). *Calibration Collapse Under Sycophancy Fine-Tuning: How Reward Hacking Breaks Uncertainty Quantification in LLMs*. https://arxiv.org/abs/2604.10585
26. Shi, Z., Ma, M., Yao, Z., Yang, F., Zhang, J., Han, D., Rühle, V., Lin, Q., Rajmohan, S., & Zhang, D. (2026). *A Tale of Two Graphs: Separating Knowledge Exploration from Outline Structure for Open-Ended Deep Research*. https://arxiv.org/abs/2602.13830
27. Skalse, J., Howe, N. H. R., Krasheninnikov, D., & Krueger, D. (2022). *Defining and Characterizing Reward Hacking*. https://arxiv.org/abs/2209.13085
28. Srinivas, S. (1993). *A Generalization of the Noisy-Or Model*. UAI 1993. https://arxiv.org/abs/1303.1479
29. Swanson, D. R. (1986). *Fish Oil, Raynaud's Syndrome, and Undiscovered Public Knowledge*. Perspectives in Biology and Medicine, 30(1), 7–18. https://doi.org/10.1353/pbm.1986.0087
30. Swanson, D. R., & Smalheiser, N. R. (1997). *An interactive system for finding complementary literatures: A stimulus to scientific discovery*. Artificial Intelligence, 91(2), 183–203. https://doi.org/10.1016/S0004-3702(97)00008-8
31. Tang, L., Laban, P., & Durrett, G. (2024, EMNLP). *MiniCheck: Efficient Fact-Checking of LLMs on Grounding Documents*. https://arxiv.org/abs/2404.10774
32. Wang, X., et al. (2026). *Reward Hacking in the Era of Large Models: Mechanisms, Emergent Misalignment, Challenges*. https://arxiv.org/abs/2604.13602
33. Wei, J., Yang, C., Song, X., Lu, Y., Hu, N., Huang, J., Tran, D., Peng, D., Liu, R., Huang, D., Du, C., & Le, Q. V. (2024). *Long-form factuality in large language models* (SAFE). https://arxiv.org/abs/2403.18802
34. Yang, Z., et al. (2024 / ICLR 2025). *MOOSE-Chem: Large Language Models for Rediscovering Unseen Chemistry Scientific Hypotheses*. https://arxiv.org/abs/2410.07076
35. Yang, Z., et al. (2025). *MOOSE-Chem2: Exploring LLM Limits in Fine-Grained Scientific Hypothesis Discovery via Hierarchical Search*. https://arxiv.org/abs/2505.19209
36. Yuan, S., Chen, J., Zheng, J., Li, M., Feng, L., Wang, D., Xiang, T., Liu, T., & An, B. (2026). *Understanding Diversity Collapse in RLVR via the Lens of Overtraining*. https://arxiv.org/abs/2606.15455
37. Zhou, Y., Liu, H., Srivastava, T., Mei, H., & Tan, C. (2024). *Hypothesis Generation with Large Language Models* (HypoGeniC). https://arxiv.org/abs/2404.04326
38. *From Fluent to Verifiable: Claim-Level Auditability for Deep Research Agents* (2026). https://arxiv.org/abs/2602.13855
39. *Memory Provenance Laundering in LLM Agents: A Non-Amplification Firewall for Persistent Memory* (2026). https://arxiv.org/abs/2607.29167
