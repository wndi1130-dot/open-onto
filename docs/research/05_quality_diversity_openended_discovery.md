# Quality-Diversity, Evolutionary Discovery, and Anti-Mode-Collapse Exploration for `open-onto`

> **Prepared by:** Hydrogen-5 (Primary-Source Research Agent) · **Date:** 2026-12-26  
> **Target System:** `open-onto` (`.`, Rust workspace `onto-core` / `onto-ingest` / `onto-llm` / `onto-cli`, `#![forbid(unsafe_code)]`)  
> **Design Mandate:** *"This must open the model's eyes wider, NOT suffocate/handcuff it."* — Replace narrow, premature rubric rejection with **Quality-Diversity (QD) archives**, **divergent-then-convergent separation**, and **non-blocking epistemic tagging** that preserves wild stepping stones alongside strict grounding.

---

## Executive Summary

A convergence of empirical evidence across evolutionary program search (2023–2025), Quality-Diversity (QD) optimization (2011–2024), and LLM alignment/creativity scaling (2025–2026) proves a core architectural lesson: **applying strict verification rubrics, rigid schemas, or critic-heavy consensus *during* ideation systematically blinds models and collapses discovery.**

Specifically, primary literature demonstrates four mechanisms behind this "narrowing of the eyes":
1. **Typicality Bias & Artificial Hivemind ([arXiv:2510.01171](https://arxiv.org/abs/2510.01171), [arXiv:2510.22954](https://arxiv.org/abs/2510.22954)):** Preference alignment and LLM-as-a-judge rubrics systematically favor familiar, prototypical outputs, causing both intra-model repetition and inter-model convergence onto identical clichés.
2. **Format-Induced Diversity Collapse ([arXiv:2505.18949](https://arxiv.org/abs/2505.18949)):** Strict role markers, JSON/template skeletons, and rigid structural tokens constrain the latent output space and trigger semantic collapse that persists even at high sampling temperatures.
3. **Multi-Agent Structural Coupling ([arXiv:2604.18005](https://arxiv.org/abs/2604.18005)):** Authority personas and dense all-to-all multi-agent debate act as "semantic black holes," pulling bold outliers back into safe consensus.
4. **Premature Scalar Elimination ([DOI: 10.1162/EVCO_a_00025](https://doi.org/10.1162/EVCO_a_00025), [arXiv:1504.04909](https://arxiv.org/abs/1504.04909)):** Single-score optimization destroys weird, half-baked "stepping stones" before they can cross-pollinate into breakthroughs.

To give `open-onto` wide-angle vision without sacrificing epistemic rigor, this report synthesizes 21 primary sources into four non-blocking Rust + cheap-swarm mechanisms built directly atop [model.rs](crates/onto-core/src/model.rs), [state.rs](crates/onto-core/src/state.rs), and [verify.rs](crates/onto-core/src/verify.rs):
1. **Idea/Hypothesis Island Archive (`CVT-MAP-Elites` + `FunSearch`/`AlphaEvolve` Islands):** Protect orthogonal sparks in behavioral niches so half-baked ideas never compete against grounded consensus claims.
2. **Non-Blocking Epistemic Tagging Lattice:** Tag every spark honestly (`[⚡ Unverified Spark]` → `[🔎 Partial Signal]` → `[⚖️ Contested / Wild]` → `[✓ Grounded]`) without deleting or blocking unverified sparks from creative cross-pollination.
3. **Two-Phase Diverge-Then-Converge Pipeline (`Verbalized Sampling` + `CreativeDC` + Anti-Coupling):** Run parallel, unformatted, critic-free cheap-swarm tail sampling first, then ingest and tag deterministically in Rust.
4. **Bandit-Routed Heterogeneous Exploration (`ShinkaEvolve` + `CodeEvolve`):** Allocate cheap-swarm budget via UCB/Thompson sampling toward `(model, lens, island)` arms that discover genuinely novel *and* learnable/promotable sparks.

---

## 1. Evolutionary & Program/Idea Discovery (2023–2025)

Modern LLM-driven discovery systems overcome single-shot model limits not by tightening prompts into rigid checklists, but by embedding LLMs as **mutation and crossover operators inside diverse, multi-island evolutionary archives**.

### 1.1 Primary Literature Synthesis

| System / Paper | Primary Authors & Year | Verified Source | Core Discovery Mechanism | Key Verified Finding / Metric |
|---|---|---|---|---|
| **EvoPrompting** | Chen, Dohan, & So (2023) | [arXiv:2302.14838](https://arxiv.org/abs/2302.14838) | Uses LMs as adaptive mutation and crossover operators combined with soft prompt-tuning for code-level Neural Architecture Search (NAS). | Discovered novel GNN architectures outperforming SOTA on **21 of 30** CLRS algorithmic reasoning tasks at comparable model size. |
| **QDAIF** (*Quality-Diversity through AI Feedback*) | Bradley et al. (2023) | [arXiv:2310.13032](https://arxiv.org/abs/2310.13032) | Applies LMs both to mutate candidates and to evaluate qualitative quality and behavioral diversity axes inside a MAP-Elites grid for open-ended text domains. | Covered significantly more of the qualitative search space with high-quality samples than non-QD baselines, with human evaluation confirming AI-feedback alignment. |
| **FunSearch** | Romera-Paredes et al. (2024, *Nature*) | [DOI: 10.1038/s41586-023-06924-6](https://doi.org/10.1038/s41586-023-06924-6) | Evolves functions using an LLM + automated evaluator over a **10-island** program database; samples high-scoring programs as few-shot prompts; **resets the weaker half of islands every 4 hours** and re-seeds from survivors. | Discovered new mathematical constructions for the cap set problem and improved online bin-packing heuristics beyond human-designed baselines. |
| **Rainbow Teaming** | Samvelyan et al. (2024) | [arXiv:2402.16822](https://arxiv.org/abs/2402.16822) | Formulates adversarial prompt discovery as a Quality-Diversity archive across behavioral dimensions (risk category × attack style), mutating prompts to populate empty/weak cells. | Automatically uncovered a broad, high-effectiveness suite of diverse adversarial prompts without extensive human annotation. |
| **Darwin Gödel Machine (DGM)** | Zhang, Hu, Lu, Lange, & Clune (2025) | [arXiv:2505.22954](https://arxiv.org/abs/2505.22954) | Replaces impossible formal proof-of-benefit with **Darwinian open-ended evolution** over an **archive tree of self-modifying coding agents**, empirically validated on benchmarks. | Self-rewrote tools, context management, and peer-review logic, raising SWE-bench from **20.0% → 50.0%** and Polyglot from **14.2% → 30.7%**. |
| **AlphaEvolve** | Novikov et al. (2025, Google DeepMind) | [arXiv:2506.13131](https://arxiv.org/abs/2506.13131) | Autonomous evolutionary coding agent pairing an LLM ensemble (fast Flash-tier breadth + Pro-tier analytical depth) with **MAP-Elites + island population databases** and automated evaluators. | Found a 48-scalar-multiplication algorithm for $4 \times 4$ complex matrices—first improvement over Strassen in **56 years**—plus data-center, hardware-circuit, and LLM-training speedups. |
| **ShinkaEvolve** | Lange, Imajuku, & Cetin (2025, Sakana AI) | [arXiv:2509.19349](https://arxiv.org/abs/2509.19349) | Solves sample inefficiency via (1) exploration–exploitation parent sampling, (2) **code novelty rejection-sampling**, and (3) **bandit-based LLM ensemble selection**. | Discovered a new SOTA solution for the canonical **Circle Packing** benchmark in only **150 samples** (orders of magnitude fewer evaluations). |
| **CodeEvolve** (+ **OpenEvolve** benchmark) | Assumpção, Ferreira, Campos, & Murai (2025) | [arXiv:2510.14150](https://arxiv.org/abs/2510.14150); see also [arXiv:2511.20987](https://arxiv.org/abs/2511.20987) | Integrates inspiration-based crossover, meta-prompting, and depth-based refinement atop a **CVT-MAP-Elites** archive, island search, and weighted LLM ensemble; evaluates against open-source *OpenEvolve* (Sharma, 2025) and *ShinkaEvolve*. | Matched or surpassed AlphaEvolve on **5 of 9** benchmark problems and outperformed OpenEvolve and ShinkaEvolve on **6 of 9** under matched conditions. |

### 1.2 Architectural Lessons for Discovery Systems

1. **Speed + Depth Ensembles Beat Single-Model Perfection (`AlphaEvolve` + `CodeEvolve`):** Using fast, cheap models (Flash-class / small open models) to generate high-volume mutations while reserving deeper models for synthesis or cross-island inspiration keeps exploration wide and affordable.
2. **Archive Trees Outperform Linear Hill-Climbing (`DGM`):** Maintaining a branching archive of diverse agents/ideas (rather than overwriting a single `best` state) lets a dead-end branch stay harmless while another ancestor spawns a breakthrough.
3. **Novelty Filtering Prevents Redundant Compute (`ShinkaEvolve`):** Rejecting near-duplicate mutations *before* expensive evaluation preserves compute for genuine exploration without censoring semantically distinct ideas.

---

## 2. Quality-Diversity (MAP-Elites) & Open-Ended Exploration

Why do conventional evaluation pipelines kill good ideas early? Because **stepping stones rarely score well on the final target metric when first born.**

### 2.1 Primary Literature Synthesis

| Theory / Algorithm | Primary Authors & Year | Verified Source | Core Mechanism | Why It Opens Eyes Instead of Caging |
|---|---|---|---|---|
| **Novelty Search** | Lehman & Stanley (2011) | [DOI: 10.1162/EVCO_a_00025](https://doi.org/10.1162/EVCO_a_00025) | Abandons objective fitness pressure and rewards behavioral novelty relative to an archive of prior behaviors. | Proved that objective-driven search gets trapped in deceptive local optima; searching for behavioral novelty discovers stepping stones unreachable by direct optimization. |
| **MAP-Elites** | Mouret & Clune (2015) | [arXiv:1504.04909](https://arxiv.org/abs/1504.04909) | Discretizes a behavioral/phenotypic feature space into cells (niches) and retains the highest-performing **elite per cell**, illuminating the entire space rather than returning one winner. | Weird, half-baked, or orthogonal solutions only compete inside their *own* behavioral niche—never wiped out by an early dominant cliché. |
| **Quality Diversity (QD) Framework** | Pugh, Soros, & Stanley (2016) | [DOI: 10.3389/frobt.2016.00040](https://doi.org/10.3389/frobt.2016.00040) | Formalizes QD algorithms as maximizing both local quality within niches and global archive coverage across behavioral descriptors. | Transforms search from "pick the single safest bet" to "illuminate every distinct way a problem could be solved." |
| **CVT-MAP-Elites** | Vassiliades, Chatzilygeroudis, & Mouret (2016) | [arXiv:1610.05729](https://arxiv.org/abs/1610.05729) | Replaces exponential Cartesian grids with a **Centroidal Voronoi Tessellation (CVT)** partitioning a high-dimensional feature space into a fixed, controllable number $k$ of well-spread Voronoi regions. | Scales MAP-Elites to high-dimensional semantic/behavioral descriptors with $O(k)$ memory and trivial nearest-centroid lookup—ideal for pure Rust. |
| **POET** (*Paired Open-Ended Trailblazer*) | Wang, Lehman, Clune, & Stanley (2019) | [arXiv:1901.01753](https://arxiv.org/abs/1901.01753) | Co-evolves diverse environmental challenges alongside agent solutions and enables **cross-environment solution transfer**. | Demonstrated **fortuitous stepping-stone transfer**: a solution evolved in one niche unexpectedly unlocks a previously unsolvable challenge in another niche. |
| **Open-Endedness for ASI** | Hughes et al. (2024, *ICML*) | [arXiv:2406.04268](https://arxiv.org/abs/2406.04268) | Defines open-endedness formally relative to an observer via two axes: **Novelty** (unpredictable over time) and **Learnability** (comprehensible given prior context). | Gives `open-onto` an exact stopping/retention criterion: keep sparks that are *surprising* to the current graph yet *connectable* (learnable) rather than random noise. |

### 2.2 The "Stepping-Stone Survival" Principle

In `open-onto`, an unverified cross-domain analogy (`LinkFamily::Analogous`) or speculative mechanism (`Basis::Hypothesis`) has **low immediate epistemic score** simply because nobody has gathered `Evidence` spans for it yet. If a verifier rejects or hides low-grounding hypotheses at admission time, `open-onto` destroys the exact stepping stones that `POET` and `MAP-Elites` prove are necessary for non-obvious discovery. The cure is architectural: **evaluate fitness *within* behavioral/epistemic niches, never across incompatible stages of maturity.**

---

## 3. Anti-Mode-Collapse & Divergent Inference-Time Scaling (2025–2026)

Recent 2025–2026 LLM studies directly explain *why* tightly prompting or debating aligned models produces narrow, repetitive ideas—and provide lightweight, training-free fixes.

### 3.1 Empirical Evidence Against Premature Caging

| Paper | Primary Authors & Year | Verified Source | Root Cause Diagnosed | Verified Empirical Result / Remedy |
|---|---|---|---|---|
| **The Price of Format** | Yun, An, Wang, Peng, & Shang (2025, *EMNLP Findings*) | [arXiv:2505.18949](https://arxiv.org/abs/2505.18949) | Structured templates, role markers, and special formatting tokens constrain the model's latent output manifold during inference. | Format-induced **diversity collapse persists even under high-temperature sampling**; minimal formatting produces the highest output variability for open-ended generation. |
| **Verbalized Sampling (VS)** | Zhang, Yu, Chong, Sicilia, Tomz, Manning, et al. (2025) | [arXiv:2510.01171](https://arxiv.org/abs/2510.01171) | Post-training preference data suffers from **typicality bias** (proven via Bradley–Terry modeling on equal-correctness pairs: annotators systematically favor higher-likelihood, familiar phrasing). | Training-free prompting to **verbalize a probability distribution over multiple diverse candidates** recovers **1.6×–2.1× creative diversity** without sacrificing accuracy or safety. |
| **Artificial Hivemind** | Jiang et al. (2025, *NeurIPS Oral*) | [arXiv:2510.22954](https://arxiv.org/abs/2510.22954) | Tested across **26K** open-ended queries (*Infinity-Chat*) and 31K+ human annotations: aligned models exhibit severe **intra-model repetition** AND **inter-model homogeneity**, amplified by typicality-biased reward/judge models. | Proves that asking "one strong aligned model" (or letting one judge score open-ended ideation) converges on the same generic narrative across model families. |
| **CreativeDC** (*Enhancing Diversity of LLM-Generated Educational Tasks*) | Nguyen, Tschiatschek, & Singla (2025) | [arXiv:2512.23601](https://arxiv.org/abs/2512.23601) | Merging creative ideation with structural constraint checking in one prompt causes premature convergence onto safe clichés. | **Two-Phase Diverge-Then-Converge prompting**—(1) unconstrained creative space exploration, then (2) mapping ideas to formal constraints—produced roughly **1.6× more distinct, high-utility outputs** with zero loss in correctness. |
| **Diversity Collapse in Multi-Agent LLM Systems** | Chen et al. (2026, *ACL Findings*) | [arXiv:2604.18005](https://arxiv.org/abs/2604.18005) | Identifies **structural coupling**: (a) stronger aligned models show a *compute efficiency paradox* (higher quality, diminishing marginal diversity), (b) authority/critic personas suppress semantic diversity, (c) dense communication networks accelerate collapse. | Flat, decoupled exploration without authoritative critics or dense all-to-all chat preserves exploration breadth. |
| **CreativityNeuro** | Schapiro, Park, Sosa, & Varshney (2026) | [arXiv:2607.01433](https://arxiv.org/abs/2607.01433) | Standard instruction tuning collapses weights toward average semantic clusters. | Data-free contrastive weight steering improved Divergent Association Task (DAT) by up to **+14 human percentile points** and significantly boosted originality/surprise ($N=720$ human evaluation) while reducing mode collapse. |

### 3.2 Synthesis: Why Two-Phase Separation Solves the Verification vs. Creativity Paradox

Combining [arXiv:2505.18949](https://arxiv.org/abs/2505.18949), [arXiv:2510.01171](https://arxiv.org/abs/2510.01171), [arXiv:2512.23601](https://arxiv.org/abs/2512.23601), and [arXiv:2604.18005](https://arxiv.org/abs/2604.18005) yields an unmistakable design rule for `open-onto`:
- **NEVER enforce strict JSON schemas, authority critic personas, dense inter-agent consensus, or `Supported` evidence gates during Phase 1 (Divergence).** Doing so triggers format collapse (`2505.18949`), structural coupling (`2604.18005`), and typicality collapse (`2510.01171`).
- **ALWAYS separate Divergent Exploration from Non-Blocking Epistemic Tagging.** Let cheap, heterogeneous workers explore freely in plain prose/lists with Verbalized Sampling (`2510.01171`), then let deterministic Rust (`onto-core`) + blinded small-model extractors map those sparks into `State` with honest epistemic tags—preserving *both* wild insight and ironclad provenance.

---

## 4. Concrete Blueprint for `open-onto`: Eye-Opening Non-Blocking Discovery (Rust + Cheap Swarm)

`open-onto` already cleanly separates ledger ingestion from derived judgment in [model.rs](crates/onto-core/src/model.rs) (`Basis::Hypothesis`, `Modality`, `Origin::AgentText`, `Event::Queued`, `LinkFamily`) and [verify.rs](crates/onto-core/src/verify.rs). Below are **four concrete, `#![forbid(unsafe_code)]` Rust + cheap-swarm mechanisms** that widen exploration without polluting grounded truth.

### Mechanism 1: Idea/Hypothesis Island Archive (`CVT-MAP-Elites` + `FunSearch` Islands)

Add a pure-Rust derived/ledger-backed module `crates/onto-core/src/archive.rs` (or extend `discover.rs`) managing an **Idea Island Archive** over `Basis::Hypothesis` statements and `Item` candidates:

1. **Multi-Island Isolation (`FunSearch` + `AlphaEvolve`):**
   - Partition exploratory sparks across $M$ isolated islands (e.g., $M = 6$–$8$, seeded by different `Lens` frames, model families, or disjoint graph sub-clusters) so one charismatic idea cannot monopolize context across the whole workspace.
   - Store island membership and lineage (`parent: Option<ItemId>`) using existing `Item.parent` ([model.rs](crates/onto-core/src/model.rs#L440)) and `Statement.qualifiers` (`island`, `niche_key`, `epistemic_tag`).
2. **CVT-MAP-Elites Behavioral Niches (`arXiv:1610.05729`):**
   - Instead of ranking all hypotheses on one scalar rubric, map each candidate onto a low-cost **behavioral descriptor vector** computed deterministically in Rust from `State`:
     - `mechanism_axis`: dominant `LinkFamily` profile (`Causes` vs `Analogous` vs `Contrasts` vs `DependsOn`)
     - `graph_distance`: minimum hop distance from current `Supported` core (distinguishing local tweaks from cross-cluster leaps)
     - `lens_slot`: `Item.slot` (e.g., `anomaly`, `constraint_shift`, `counterexample`, `explanation`)
     - `novelty_bucket`: deterministic SimHash / token-trigram Jaccard distance against existing archive centroids
   - Maintain a small fixed number of CVT centroids ($K \approx 32$–$64$ in pure Rust) so **a wild cross-domain analogy (`[⚡ Unverified Spark]`) only competes against other cross-domain analogies in its own niche**—never evicted by a boring, well-cited incremental claim.
3. **Periodic Cross-Pollination & Stagnant-Island Reset (`FunSearch` + `POET`):**
   - On migration ticks, sample 1 elite from an *orthogonal* niche/island as a cross-pollination seed (`POET` stepping-stone transfer).
   - If an island generates zero novel niches over $N$ iterations, archive its duplicates and re-seed from an under-explored boundary niche.

### Mechanism 2: Non-Blocking Epistemic Tagging Lattice (Honest Status, Zero Premature Suppression)

Keep `Origin::AgentText.can_be_evidence() == false` intact in [model.rs](crates/onto-core/src/model.rs#L204-L206) so agent sparks **never** launder themselves into facts—yet **never block or reject them from the exploration archive**:

| Epistemic Tag | Deterministic Condition in `onto-core` (`verify.rs` / `state.rs`) | Allowed Role in `open-onto` |
|---|---|---|
| **`[⚡ Unverified Spark]`** | `Basis::Hypothesis` (or `Event::Queued { reason: QueueReason::AgentProposed }`) with `0` external `Evidence` spans (`Origin::can_be_evidence()`). | **Protected in Island Archive.** Visible to exploration, cross-pollination, and `SearchRun` gap generation; excluded from `decide` final ranking scores (`RankRange`). |
| **`[🔎 Partial Signal]`** | Has $\ge 1$ `Source` span with `CheckOutcome::Partial` (or unchecked span), or bridges a verified Swanson $A \to B \to C$ structural hole across `Supported` claims. | Eligible for targeted `EVOI` follow-up queries and cross-island breeding; flagged with uncertainty intervals in `score.rs`. |
| **`[⚖️ Contested / Wild]`** | `Standing::Contested` (both `Supports` and `Challenges` evidence) OR high novelty distance + active counter-evidence. | **Never auto-dropped.** Preserved as a high-information dialetic anchor; emits `SearchIntent::Counter` / discriminating observable prompts. |
| **`[✓ Grounded]`** | `Standing::Supported` + `CheckOutcome::Entails` from independent `SourceCluster`s with no unresolved `Contrasts` cycle. | Fully admitted to `decide` ranking, causal Noisy-OR chains, and `Prose` citation rendering. |

### Mechanism 3: Two-Phase Diverge-Then-Converge Swarm (`Verbalized Sampling` + `CreativeDC` + Anti-Coupling)

Implement `onto diverge` (in `onto-cli` + `onto-llm`) as an explicit two-phase pipeline that directly operationalizes [arXiv:2505.18949](https://arxiv.org/abs/2505.18949), [arXiv:2510.01171](https://arxiv.org/abs/2510.01171), [arXiv:2512.23601](https://arxiv.org/abs/2512.23601), and [arXiv:2604.18005](https://arxiv.org/abs/2604.18005):

1. **Phase 1 — Uncaged Divergence (Parallel, Unformatted, Critic-Free):**
   - Fan out independent prompts to **heterogeneous cheap models** (e.g., DeepSeek-1214, Gemini Flash, Qwen/GLM/Kimi via `onto-llm` / parallel batch worker) with **zero inter-agent chat** and **zero authority/critic personas** (preventing `2604.18005` structural coupling).
   - Use **minimal plain-text formatting** (preventing `2505.18949` format collapse—no JSON schema or rigid slot template inside the creative prompt!).
   - Apply **Verbalized Sampling (`arXiv:2510.01171`)**: ask each worker to sample *5–8 distinct hypotheses spanning the probability distribution (including explicit low-probability / weird tail angles, $p < 0.15$) along with subjective probabilities and one concrete way each could surprise an expert*.
   - Seed each worker with a **different** minimal stimulus: one structural hole $(A, B, C)$ from `State` + one random orthogonal stepping stone from a distant CVT-MAP-Elites island (`POET`).
2. **Phase 2 — Deterministic Mapping & Blinded Tagging (Converge Without Killing):**
   - In pure Rust, run fast **novelty deduplication** (`ShinkaEvolve` style: SimHash / normalized token Jaccard against existing archive items) so identical clichés collapse cheaply *without* touching genuine outliers.
   - Pass surviving raw sparks through a lightweight extractor + blinded verifier (`Check`) to attach **non-blocking epistemic tags** (`[⚡ Unverified Spark]`, `[🔎 Partial Signal]`, `[⚖️ Contested / Wild]`, `[✓ Grounded]`) and insert them into their CVT-MAP-Elites island cells via `Event::Queued` / `Basis::Hypothesis`.
   - Enforce strict convergence gates (`Supported` + `CheckOutcome::Entails` + `VoiHint`) **only** when the user explicitly enters `decide` / execution planning (`CreativeDC` Stage 2).

### Mechanism 4: Bandit-Routed Exploration & Observer-Relative Hygiene (`ShinkaEvolve` + `Hughes et al. 2024`)

Add a tiny pure-Rust **Multi-Armed Bandit scheduler** (`UCB1` or `Discounted Thompson Sampling`, <80 lines of `#![forbid(unsafe_code)]` Rust) over exploration arms `(model_id, lens_name, prompt_strategy)`:
- **Reward Signal = Novelty $\times$ Learnability (`arXiv:2406.04268`):** An arm gets rewarded when its outputs (a) occupy an empty or under-explored CVT-MAP-Elites niche (**Novelty**) *and* (b) can be linked to existing `Entity`/`Link` nodes or promoted from `[⚡ Unverified Spark]` → `[🔎 Partial Signal]` / `[✓ Grounded]` (**Learnability**).
- **Zero-Cost Safeguard:** Pure boilerplate or disconnected nonsense scores 0 on learnability; repetitive clichés score 0 on novelty. The bandit automatically shifts cheap-swarm tokens toward the models and angles that keep opening new, connectable horizons.

---

## 5. Implementation Fit & Cost Profile (`onto-core` + Cheap Swarm)

| Mechanism | Compute / LLM Cost | Latency Profile | `open-onto` Placement | Priority |
|---|---|---|---|---|
| **CVT-MAP-Elites Island Archive + SimHash Novelty Filter** | **0 LLM calls** (pure Rust `#![forbid(unsafe_code)]`) | `< 5 ms` over thousands of items | `crates/onto-core/src/archive.rs` (new) + `model.rs` `qualifiers` | **P0** |
| **Non-Blocking Epistemic Tag Lattice (`⚡/🔎/⚖️/✓`)** | **0 LLM calls** (derived fold in `state.rs`/`verify.rs`) | `< 2 ms` | `crates/onto-core/src/verify.rs` + `wiki.rs` rendering | **P0** |
| **Phase-1 Unformatted Verbalized Sampling Swarm (`onto diverge`)** | Cheap parallel workers (`Flash` / `DeepSeek-1214`), decoupled | ~1–3 s parallel batch | `crates/onto-llm/src/lib.rs` + `onto-cli/src/main.rs` | **P1** |
| **UCB1 Bandit over `(model, lens, island)` Exploration Arms** | **0 LLM calls** (deterministic Rust over ledger outcomes) | `< 1 ms` | `crates/onto-core/src/archive.rs` + `onto-cli` | **P1** |

---

## 6. Verified Bibliography (Primary Sources)

1. Assumpção, H., Ferreira, D., Campos, L., & Murai, F. (2025). *CodeEvolve: an open source evolutionary coding agent for algorithmic discovery and optimization*. https://arxiv.org/abs/2510.14150
2. Bradley, H., Dai, A., Teufel, H., Zhang, J., Oostermeijer, K., Bellagente, M., Clune, J., Stanley, K., Schott, G., & Lehman, J. (2023). *Quality-Diversity through AI Feedback* (QDAIF). https://arxiv.org/abs/2310.13032
3. Brown, D., He, J., Jenne, H., Kvinge, H., & Vargas, M. (2025). *Even with AI, Bijection Discovery is Still Hard: The Opportunities and Challenges of OpenEvolve for Novel Bijection Construction*. https://arxiv.org/abs/2511.20987
4. Chen, A., Dohan, D. M., & So, D. R. (2023). *EvoPrompting: Language Models for Code-Level Neural Architecture Search*. https://arxiv.org/abs/2302.14838
5. Chen, N., Tong, Y., Yang, Y., He, Y., Zhang, X., Zou, Q., et al. (2026, Findings of ACL). *Diversity Collapse in Multi-Agent LLM Systems: Structural Coupling and Collective Failure in Open-Ended Idea Generation*. https://arxiv.org/abs/2604.18005
6. Hughes, E., Dennis, M., Parker-Holder, J., Behbahani, F., Mavalankar, A., Shi, Y., Schaul, T., & Rocktäschel, T. (2024, ICML). *Open-Endedness is Essential for Artificial Superhuman Intelligence*. https://arxiv.org/abs/2406.04268
7. Jiang, L., Chai, Y., Li, M., Liu, M., Fok, R., Dziri, N., Tsvetkov, Y., Sap, M., Albalak, A., & Choi, Y. (2025, NeurIPS Oral). *Artificial Hivemind: The Open-Ended Homogeneity of Language Models (and Beyond)*. https://arxiv.org/abs/2510.22954
8. Lange, R. T., Imajuku, Y., & Cetin, E. (2025). *ShinkaEvolve: Towards Open-Ended And Sample-Efficient Program Evolution*. https://arxiv.org/abs/2509.19349
9. Lehman, J., & Stanley, K. O. (2011). *Abandoning Objectives: Evolution Through the Search for Novelty Alone*. Evolutionary Computation, 19(2), 189–223. https://doi.org/10.1162/EVCO_a_00025
10. Mouret, J.-B., & Clune, J. (2015). *Illuminating search spaces by mapping elites* (MAP-Elites). https://arxiv.org/abs/1504.04909
11. Nguyen, M. H., Tschiatschek, S., & Singla, A. (2025). *Enhancing Diversity of LLM-Generated Educational Tasks* (`CreativeDC`). https://arxiv.org/abs/2512.23601
12. Novikov, A., Vũ, N., Eisenberger, M., Dupont, E., Huang, P.-S., Wagner, A. Z., et al. (2025). *AlphaEvolve: A coding agent for scientific and algorithmic discovery*. https://arxiv.org/abs/2506.13131
13. Pugh, J. K., Soros, L. B., & Stanley, K. O. (2016). *Quality Diversity: A New Frontier for Evolutionary Computation*. Frontiers in Robotics and AI, 3:40. https://doi.org/10.3389/frobt.2016.00040
14. Romera-Paredes, B., Barekatain, M., Novikov, A., Balog, M., Kumar, M. P., Dupont, E., Ruiz, F. J. R., Ellenberg, J. S., Wang, P., Fawzi, O., Kohli, P., & Fawzi, A. (2024). *Mathematical discoveries from program search with large language models* (FunSearch). Nature, 625, 468–475. https://doi.org/10.1038/s41586-023-06924-6
15. Samvelyan, M., Raparthy, S. C., Lupu, A., Hambro, E., Markosyan, A. H., Bhatt, M., Mao, Y., Jiang, M., Parker-Holder, J., Foerster, J., Rocktäschel, T., & Raileanu, R. (2024). *Rainbow Teaming: Open-Ended Generation of Diverse Adversarial Prompts*. https://arxiv.org/abs/2402.16822
16. Schapiro, S., Park, C. F., Sosa, F., & Varshney, L. R. (2026). *CreativityNeuro: Steering Language Model Weights to Improve Divergent Thinking and Reduce Mode Collapse*. https://arxiv.org/abs/2607.01433
17. Vassiliades, V., Chatzilygeroudis, K., & Mouret, J.-B. (2016). *Using Centroidal Voronoi Tessellations to Scale Up the Multi-dimensional Archive of Phenotypic Elites Algorithm* (CVT-MAP-Elites). https://arxiv.org/abs/1610.05729
18. Wang, R., Lehman, J., Clune, J., & Stanley, K. O. (2019). *Paired Open-Ended Trailblazer (POET): Endlessly Generating Increasingly Complex and Diverse Learning Environments and Their Solutions*. https://arxiv.org/abs/1901.01753
19. Yun, L., An, C., Wang, Z., Peng, L., & Shang, J. (2025, Findings of EMNLP). *The Price of Format: Diversity Collapse in LLMs*. https://arxiv.org/abs/2505.18949
20. Zhang, J., Hu, S., Lu, C., Lange, R., & Clune, J. (2025). *Darwin Godel Machine: Open-Ended Evolution of Self-Improving Agents*. https://arxiv.org/abs/2505.22954
21. Zhang, J., Yu, S., Chong, D., Sicilia, A., Tomz, M. R., Manning, C. D., et al. (2025). *Verbalized Sampling: How to Mitigate Mode Collapse and Unlock LLM Diversity*. https://arxiv.org/abs/2510.01171
