# Research Track 13: Higher-Dimensional Cognitive Hypergraphs, Cellular Sheaves, and Topological Cohomology for `open-onto v2.0`

> **Prepared by:** Research Track 13 Subagent · **Date:** 2026-12-26  
> **Target System:** `open-onto v2.0` (`.`, `#![forbid(unsafe_code)]`, 100% synchronous single-binary Rust, append-only `ledger/events.jsonl` + disposable SQLite FTS5, zero GPU / zero ML runtime dependency, `< 100 ms` local execution budget)  
> **Epistemic Tagging:** `[V]` = directly verified in this session from primary bibliographic sources (`search_web`) or by reading `.` source files; `[?]` = analytical runtime estimate or unbenchmarked engineering projection pending `cargo bench`.  
> **Core Mandate:** Capture the genuine algebraic and topological power of **knowledge hypergraphs**, **cellular/lattice sheaves**, and **1D persistent homology** inside deterministic, sub-100ms Rust—while ruthlessly cutting every piece of mathematical theater, dense linear algebra bloat, and neural/GPU dependency.

---

## Executive Summary

Direct inspection of `open-onto v1.1` (`crates/onto-core/src/{model,retrieve,causal,motif,verify,discover}.rs` `[V]`) reveals three structural ceilings that flat 2D graphs cannot cross:

1. **Binary Edge Collapse (`model.rs:743`, `retrieve.rs:44-166` `[V]`):** Every structural relation is forced into a binary `Link { src, dst, family, label, statement }`. Multi-entity joint conditions (*"$A$ and $B$ under Regime $R$ jointly cause $C$"*) are either shattered into lossy pairwise links (losing conjunctive vs. disjunctive semantics) or hidden inside `Statement.support_sets: Vec<Vec<StatementId>>`, invisible to entity-level retrieval. Meanwhile `retrieve.rs::Csr` runs a symmetric passage-weighted bipartite walk (`Sentence ↔ Statement ↔ Entity`) with no role awareness or hyperedge splitting semantics.
2. **Local-Only Contradiction & Sign Ambiguity (`model.rs:298`, `causal.rs:116-350`, `verify.rs` `[V]`):** `Conflict` only captures explicit pairwise `(StatementId, StatementId)` clashes. Qualitative sign propagation in `causal.rs` / `sim.rs` (`compose`) flags opposing paths as `ambiguous` and classifies directed cycles as `Reinforcing` or `Balancing`, but has no **sheaf restriction / coboundary calculus** to separate:
   - **Regime-separated local truths** (compatible inside disjoint context covers),
   - **Direct local clashes** (0-cell / single-edge inconsistency), and
   - **Irreducible local-to-global paradoxes ($H^1 \neq 0$)** where every individual claim is locally grounded (`Standing::Supported`), regimes overlap, yet composing restrictions around a cycle admits no global section.
3. **Local-Only Analogy Without Structural-Hole Localization (`motif.rs:46-160` `[V]`):** Two-round Weisfeiler–Lehman refinement (`bisociate`) detects 2-hop local vertex isomorphism across disjoint inquiries/sources, but cannot detect **mesoscopic topological cavities ($\beta_1 > 0$)**—persistent loops of concepts enclosing a missing bridge or latent variable—nor distinguish hollow multi-fact cycles from a single filled $n$-ary fact.

### The `open-onto v2.0` Zero-Bloat Architectural Thesis

Primary literature from 2011–2026 proves that you do **not** need PyTorch, Neural Sheaf Diffusion, dense $O(N^3)$ SVD, tensor PageRank, or $\beta_{\ge 2}$ Vietoris–Rips complexes to obtain the real inferential power of higher-dimensional topology. Four compact, deterministic, `#![forbid(unsafe_code)]` Rust engines fit cleanly inside `< 30 ms` (worst-case `< 100 ms` on $10^4$-node vaults `[?]`):

| Subsystem | Mathematical Foundation | Primary Sources `[V]` | Target Module | Core Runtime |
|---|---|---|---|---|
| **1. Role-Annotated Cognitive Hypergraph + `HO-PPR`** | $n$-ary incidence CSR $H$, discrete roles $\rho(v,e)$, submodular splitting functions (`AllOf` / `AnyOf` / `Threshold` / `Conditional`), strongly local incidence PPR | Luo et al. (NeurIPS 2025), Lien et al. (WWW 2026), Chodrow & Mellor (2020), Veldt et al. (SIAM Rev. 2022), Liu et al. (WWW 2021), Lee et al. (VLDB 2020) | `onto-core::hyper` + `retrieve.rs` | $O(\text{nnz}(H)\cdot T)$ |
| **2. Two-Tier Discrete Cellular Sheaf Engine** | **Tier A:** $\mathbb{Z}_2$ spanning-forest holonomy ($H^1$ signed frustration) + matrix-free CG sheaf Laplacian $L_{\mathcal{F}}$ harmonic extension; **Tier B:** **Lattice Sheaf Tarski Laplacian** over `Interval` & `Standing` lattices, gated by `RegimeGuard` cover overlap | Hansen & Ghrist (JACT 2019; SIAP 2021), **Ghrist & Riess (HHA 2022)**, Abramsky et al. (NJP 2011; CSL 2015), Huntsman et al. (2024), Zaslavsky (1982) | `onto-core::sheaf` + `verify.rs` | $O(V + E)$ exact ($\mathbb{Z}_2$), $O(k \cdot \text{nnz})$ CG / Tarski |
| **3. Exact 0D/1D Persistent Homology + Minimal-Cycle Witnesses** | Weighted filtration over hyperedge-filled 2-skeleton (preventing fake holes inside $n$-ary facts); Union-Find $\beta_0$ + clearing-optimized $\mathbb{F}_2$ $\beta_1$ + hop-bounded shortest-cycle witnesses | Sizemore et al. (*Nat. Hum. Behav.* 2018), Bauer (*Ripser*, JACT 2021), Dey et al. (SODA 2020), Horton (1987), Kavitha et al. (2009), Burt (1992) | `onto-core::topo` + `discover.rs` | $O(E \log E + K_{\text{top}} \cdot E_{\text{local}})$ |
| **4. Higher-Order Topological Bisociation** | 3-hyperedge $h$-motif fingerprints + incident $\beta_1$ cycle signature + WL hash across disjoint inquiries | Lee, Ko & Shin (PVLDB 2020), Benson et al. (*Science* 2016) | `onto-core::motif` | $O(\sum_e \binom{d_e}{2})$ bounded |

---

## 0. Verified Primary Reference Ledger `[V]`

All bibliographic details (exact titles, authors, venues, years, arXiv IDs, DOIs, and URLs) below were verified via primary-source search during this session.

### 0.1 Higher-Order Knowledge Hypergraphs, Retrieval & Random Walks

| Short Cite | Verified Title | Authors | Year / Venue | Verified Identifier / URL |
|---|---|---|---|---|
| **Benson et al. (2016)** `[V]` | *Higher-order organization of complex networks* | Austin R. Benson, David F. Gleich, Jure Leskovec | 2016 / *Science*, 353(6295), 163–166 | [DOI:10.1126/science.aad9029](https://doi.org/10.1126/science.aad9029) |
| **Gleich, Lim & Yu (2015)** `[V]` | *Multilinear PageRank* | David F. Gleich, Lek-Heng Lim, Yongyang Yu | 2015 / *SIAM J. Matrix Anal. Appl.*, 36(4), 1507–1541 | [DOI:10.1137/140985160](https://doi.org/10.1137/140985160) |
| **Benson, Gleich & Lim (2017)** `[V]` | *The Spacey Random Walk: A Stochastic Process for Higher-Order Data* | Austin R. Benson, David F. Gleich, Lek-Heng Lim | 2017 / *SIAM Review* | [arXiv:1602.02102](https://arxiv.org/abs/1602.02102) · [DOI:10.1137/16M1074023](https://doi.org/10.1137/16M1074023) |
| **Benson (2019)** `[V]` | *Three Hypergraph Eigenvector Centralities* | Austin R. Benson | 2019 / *SIAM J. Math. Data Sci. (SIMODS)* | [arXiv:1807.09644](https://arxiv.org/abs/1807.09644) |
| **Fatemi et al. (2020)** `[V]` | *Knowledge Hypergraphs: Prediction Beyond Binary Relations* | Bahare Fatemi, Perouz Taslakian, David Vázquez, David Poole | 2020 / *IJCAI 2020* | [arXiv:1906.00137](https://arxiv.org/abs/1906.00137) |
| **Chodrow & Mellor (2020)** `[V]` | *Annotated Hypergraphs: Models and Applications* | Philip S. Chodrow, Andrew Mellor | 2020 / *Applied Network Science* | [DOI:10.1007/s41109-020-0252-y](https://doi.org/10.1007/s41109-020-0252-y) |
| **Lee, Ko & Shin (2020)** `[V]` | *Hypergraph Motifs: Concepts, Algorithms, and Discoveries* | Geon Lee, Jihoon Ko, Kijung Shin | 2020 / *PVLDB* (VLDB 2020) | [arXiv:2003.01853](https://arxiv.org/abs/2003.01853) |
| **Takai et al. (2020)** `[V]` | *Hypergraph Clustering Based on PageRank* | Yuuki Takai, Atsushi Miyauchi, Masahiro Ikeda, Yuichi Yoshida | 2020 / *KDD 2020* | [arXiv:2006.08302](https://arxiv.org/abs/2006.08302) |
| **Chodrow, Veldt & Benson (2021)** `[V]` | *Generative hypergraph clustering: from blockmodels to modularity* | Philip S. Chodrow, Nate Veldt, Austin R. Benson | 2021 / *Science Advances* | [arXiv:2101.09611](https://arxiv.org/abs/2101.09611) · [DOI:10.1126/sciadv.abh1303](https://doi.org/10.1126/sciadv.abh1303) |
| **Liu, Veldt et al. (2021)** `[V]` | *Strongly Local Hypergraph Diffusions for Clustering and Semi-supervised Learning* | Meng Liu, Nate Veldt, Haoyu Song, Pan Li, David F. Gleich | 2021 / *The Web Conference (WWW 2021)* | [arXiv:2011.07752](https://arxiv.org/abs/2011.07752) |
| **Veldt, Benson & Kleinberg (2022)** `[V]` | *Hypergraph Cuts with General Splitting Functions* | Nate Veldt, Austin R. Benson, Jon Kleinberg | 2022 / *SIAM Review*, 64(3), 650–685 | [arXiv:2001.02817](https://arxiv.org/abs/2001.02817) · [DOI:10.1137/20M1313627](https://doi.org/10.1137/20M1313627) |
| **Luo et al. (2025)** `[V]` | *HyperGraphRAG: Retrieval-Augmented Generation via Hypergraph-Structured Knowledge Representation* | Haoran Luo, Haihong E, Guanting Chen, Yandan Zheng, Xiaobao Wu, Yikai Guo, Qika Lin, Yu Feng, Zemin Kuang, Meina Song, Yifan Zhu, Luu Anh Tuan | Mar 2025 (arXiv) / **NeurIPS 2025** | [arXiv:2503.21322](https://arxiv.org/abs/2503.21322) |
| **Feng et al. (2025)** `[V]` | *Hyper-RAG: Combating LLM Hallucinations using Hypergraph-Driven Retrieval-Augmented Generation* | Yifan Feng et al. | Apr 2025 / arXiv | [arXiv:2504.08758](https://arxiv.org/abs/2504.08758) |
| **Wang et al. (2025)** `[V]` | *Cross-Granularity Hypergraph Retrieval-Augmented Generation for Multi-hop Question Answering (HGRAG)* | Changjian Wang et al. | Aug 2025 / arXiv | [arXiv:2508.11247](https://arxiv.org/abs/2508.11247) |
| **Lien et al. (2026)** `[V]` | *HyperRAG: Reasoning N-ary Facts over Hypergraphs for Retrieval Augmented Generation* | Wen-Sheng Lien et al. | Feb 2026 / **WWW 2026** | [arXiv:2602.14470](https://arxiv.org/abs/2602.14470) |
| **Wu et al. (2026)** `[V]` | *Knowledge Is Not Static: Order-Aware Hypergraph RAG for Language Models* | Keshu Wu et al. | Apr 2026 / arXiv | [arXiv:2604.12185](https://arxiv.org/abs/2604.12185) |

### 0.2 Cellular Sheaves, Discourse Sheaves, Lattice Sheaves & Cohomological Paradoxes

| Short Cite | Verified Title | Authors | Year / Venue | Verified Identifier / URL |
|---|---|---|---|---|
| **Harary (1953)** `[V]` | *On the notion of balance of a signed graph* | Frank Harary | 1953 / *Michigan Math. J.*, 2(2), 143–146 | [DOI:10.1307/mmj/1028989917](https://doi.org/10.1307/mmj/1028989917) |
| **Zaslavsky (1982)** `[V]` | *Signed Graphs* | Thomas Zaslavsky | 1982 / *Discrete Applied Mathematics*, 4(1), 47–74 | [DOI:10.1016/0166-218X(82)90033-6](https://doi.org/10.1016/0166-218X(82)90033-6) |
| **Abramsky & Brandenburger (2011)** `[V]` | *The Sheaf-Theoretic Structure of Non-Locality and Contextuality* | Samson Abramsky, Adam Brandenburger | 2011 / *New Journal of Physics*, 13, 113036 | [arXiv:1102.0264](https://arxiv.org/abs/1102.0264) · [DOI:10.1088/1367-2630/13/11/113036](https://doi.org/10.1088/1367-2630/13/11/113036) |
| **Abramsky, Mansfield & Barbosa (2012)** `[V]` | *The Cohomology of Non-Locality and Contextuality* | Samson Abramsky, Shane Mansfield, Rui Soares Barbosa | 2011–2012 / QPL / EPTCS | [arXiv:1111.3620](https://arxiv.org/abs/1111.3620) |
| **Curry (2013/2014)** `[V]` | *Sheaves, Cosheaves and Applications* | Justin Curry | 2013 / Ph.D. Thesis (UPenn) | [arXiv:1303.3255](https://arxiv.org/abs/1303.3255) |
| **Abramsky et al. (2015)** `[V]` | *Contextuality, Cohomology and Paradox* | Samson Abramsky, Rui Soares Barbosa, Kohei Kishida, Raymond Lal, Shane Mansfield | 2015 / *CSL 2015* (LIPIcs) | [arXiv:1502.03097](https://arxiv.org/abs/1502.03097) · [DOI:10.4230/LIPIcs.CSL.2015.211](https://doi.org/10.4230/LIPIcs.CSL.2015.211) |
| **Robinson (2017)** `[V]` | *Sheaves are the canonical data structure for sensor integration* | Michael Robinson | 2017 / *Information Fusion*, 36, 208–224 | [arXiv:1603.01446](https://arxiv.org/abs/1603.01446) · [DOI:10.1016/j.inffus.2016.12.002](https://doi.org/10.1016/j.inffus.2016.12.002) |
| **Hansen & Ghrist (2019)** `[V]` | *Toward a Spectral Theory of Cellular Sheaves* | Jakob Hansen, Robert Ghrist | Dec 2019 / *J. Appl. Comput. Topol.*, 3(4), 315–358 | [arXiv:1808.01513](https://arxiv.org/abs/1808.01513) · [DOI:10.1007/s41468-019-00038-7](https://doi.org/10.1007/s41468-019-00038-7) |
| **Hansen & Ghrist (2021)** `[V]` | *Opinion Dynamics on Discourse Sheaves* | Jakob Hansen, Robert Ghrist | 2021 / *SIAM J. Appl. Math.*, 81(5), 2033–2060 | [arXiv:2005.12798](https://arxiv.org/abs/2005.12798) · [DOI:10.1137/20M1341088](https://doi.org/10.1137/20M1341088) |
| **Ghrist & Riess (2022)** `[V]` | *Cellular Sheaves of Lattices and the Tarski Laplacian* | Robert Ghrist, Hans Riess | 2022 / *Homology, Homotopy and Applications*, 24(1), 325–345 | [arXiv:2007.04099](https://arxiv.org/abs/2007.04099) · [DOI:10.4310/HHA.2022.v24.n1.a16](https://doi.org/10.4310/HHA.2022.v24.n1.a16) |
| **Bodnar et al. (2022)** `[V]` | *Neural Sheaf Diffusion: A Topological Perspective on Heterophily and Oversmoothing in GNNs* | Cristian Bodnar, Francesco Di Giovanni, Benjamin Paul Chamberlain, Pietro Liò, Michael M. Bronstein | 2022 / **NeurIPS 2022** | [arXiv:2202.04579](https://arxiv.org/abs/2202.04579) |
| **Gebhart, Hansen & Schrater (2023)** `[V]` | *Knowledge Sheaves: A Sheaf-Theoretic Framework for Knowledge Graph Embedding* | Thomas Gebhart, Jakob Hansen, Paul Schrater | 2023 / **AISTATS 2023** (PMLR 206) | [arXiv:2110.03789](https://arxiv.org/abs/2110.03789) · [PMLR v206](https://proceedings.mlr.press/v206/gebhart23a.html) |
| **Duta et al. (2023)** `[V]` | *Sheaf Hypergraph Networks* | Iulia Duta, Giulia Cassarà, Fabrizio Silvestri, Pietro Liò | 2023 / **NeurIPS 2023** | [arXiv:2309.17116](https://arxiv.org/abs/2309.17116) |
| **Huntsman, Robinson & Huntsman (2024)** `[V]` | *Prospects for inconsistency detection using large language models and sheaves* | Steve Huntsman, Michael Robinson, Ludmilla Huntsman | Jan 2024 / arXiv | [arXiv:2401.16713](https://arxiv.org/abs/2401.16713) |

### 0.3 Topological Data Analysis (TDA), Persistent Homology & Structural Holes

| Short Cite | Verified Title | Authors | Year / Venue | Verified Identifier / URL |
|---|---|---|---|---|
| **Horton (1987)** `[V]` | *A polynomial-time algorithm to find the shortest cycle basis of a graph* | J. D. Horton | 1987 / *SIAM J. Comput.*, 16(2), 358–366 | [DOI:10.1137/0216026](https://doi.org/10.1137/0216026) |
| **Burt (1992)** `[V]` | *Structural Holes: The Social Structure of Competition* | Ronald S. Burt | 1992 / Harvard University Press | Monograph |
| **Edelsbrunner, Letscher & Zomorodian (2002)** `[V]` | *Topological Persistence and Simplification* | Herbert Edelsbrunner, David Letscher, Afra Zomorodian | 2002 / *Discrete Comput. Geom.*, 28, 511–533 | [DOI:10.1007/s00454-002-2885-2](https://doi.org/10.1007/s00454-002-2885-2) |
| **Zomorodian & Carlsson (2005)** `[V]` | *Computing Persistent Homology* | Afra Zomorodian, Gunnar Carlsson | 2005 / *Discrete Comput. Geom.*, 33, 249–274 | [DOI:10.1007/s00454-004-1146-y](https://doi.org/10.1007/s00454-004-1146-y) |
| **Kavitha et al. (2009)** `[V]` | *Cycle bases in graphs: Characterization, algorithms, complexity, and applications* | Telikepalli Kavitha, Christian Liebchen, Kurt Mehlhorn, Dimitrios Michail, Romeo Rizzi, Torsten Ueckerdt, Katharina A. Zweig | 2009 / *Computer Science Review*, 3(4), 199–243 | [DOI:10.1016/j.cosrev.2009.08.001](https://doi.org/10.1016/j.cosrev.2009.08.001) |
| **Patania, Petri & Vaccarino (2017)** `[V]` | *The shape of collaborations* | Alice Patania, Giovanni Petri, Francesco Vaccarino | 2017 / *EPJ Data Science*, 6, 18 | [DOI:10.1140/epjds/s13688-017-0114-8](https://doi.org/10.1140/epjds/s13688-017-0114-8) |
| **Sizemore et al. (2018)** `[V]` | *Knowledge gaps in the early growth of semantic feature networks* | Ann E. Sizemore, Elisabeth A. Karuza, Chad Giusti, Danielle S. Bassett | 2018 / *Nature Human Behaviour*, 2, 742–749 | [DOI:10.1038/s41562-018-0422-4](https://doi.org/10.1038/s41562-018-0422-4) |
| **Aktas, Akbas & Fatmaoui (2019)** `[V]` | *Persistence homology of networks: methods and applications* | Mehmet Emin Aktas, Esra Akbas, Ahmed El Fatmaoui | 2019 / *Applied Network Science*, 4, 61 | [DOI:10.1007/s41109-019-0179-3](https://doi.org/10.1007/s41109-019-0179-3) |
| **Dey, Hou & Mandal (2020)** `[V]` | *Computing Minimal Persistent Cycles: Polynomial and Hard Cases* | Tamal K. Dey, Tao Hou, Sayan Mandal | 2020 / *SODA 2020* | [arXiv:1907.04889](https://arxiv.org/abs/1907.04889) |
| **Bauer (2021)** `[V]` | *Ripser: efficient computation of Vietoris–Rips persistence barcodes* | Ulrich Bauer | Sep 2021 / *J. Appl. Comput. Topol.*, 5, 391–423 | [arXiv:1908.02518](https://arxiv.org/abs/1908.02518) · [DOI:10.1007/s41468-021-00071-5](https://doi.org/10.1007/s41468-021-00071-5) |

---

## 1. Higher-Order Knowledge Hypergraphs & Hypergraph Retrieval

### 1.1 Why Flat 2D Graphs Destroy Epistemic Structure

In `open-onto v1.1` (`crates/onto-core/src/model.rs:743` `[V]`), relational links are strictly binary:

```rust
pub struct Link {
    pub id: LinkId,
    pub src: EntityId,
    pub dst: EntityId,
    pub family: LinkFamily,
    pub label: String,
    pub statement: StatementId,
}
```

As demonstrated formally by **Fatemi et al. (IJCAI 2020, `arXiv:1906.00137` `[V]`)** and empirically across RAG benchmarks in **HyperGraphRAG (Luo et al., NeurIPS 2025, `arXiv:2503.21322` `[V]`)**, **Hyper-RAG (Feng et al., 2025, `arXiv:2504.08758` `[V]`)**, **HGRAG (Wang et al., 2025, `arXiv:2508.11247` `[V]`)**, **HyperRAG (Lien et al., WWW 2026, `arXiv:2602.14470` `[V]`)**, and **Order-Aware Hypergraph RAG (Wu et al., 2026, `arXiv:2604.12185` `[V]`)**, forcing $n$-ary facts ($n \ge 3$) into binary triples fails in four concrete ways:

1. **Clique-Expansion Phantom Triangles (Structural Conflation):** Turning a single 3-ary fact *"Drug $A$ + Enzyme-Inhibitor $B$ jointly cause Toxicity $C$"* into pairwise edges $\{(A,C), (B,C), (A,B)\}$ falsely asserts that $A$ alone causes $C$ and $B$ alone causes $C$. Conversely, three independent pairwise facts $(A,B), (B,C), (A,C)$ become topologically indistinguishable from a single joint event $\{A,B,C\}$.
2. **Reification Bloat & Hop Inflation:** Introducing artificial "event nodes" doubles path lengths (breaking `onto-core::causal`'s 4-hop propagation budget `[V]`) and turns every $n$-ary interaction into a hub node that dilutes PageRank mass symmetrically across all attached entities regardless of semantic role.
3. **Loss of Logical Combinator Semantics (`AND` vs. `OR` vs. `Conditional`):** Real knowledge distinguishes:
   - **Conjunctive (`AllOf` / AND):** $\{A, B\} \xrightarrow{\text{AND}} C$ (e.g., fuel + oxidizer + ignition $\to$ fire; low interest rates + constrained supply $\to$ housing bubble). Cutting *any* required premise breaks the relation.
   - **Disjunctive (`AnyOf` / OR):** $\{A, B\} \xrightarrow{\text{OR}} C$ (alternative causes or substitute mechanisms; already partially modeled at the statement level via `Statement.support_sets: Vec<Vec<StatementId>>` in `model.rs:677` `[V]`, where outer = OR and inner = AND!).
   - **Conditional / Regime-Guarded (`Conditional`):** $A \to C \text{ iff } R$ (relation holds only under boundary condition $R$, e.g., temperature $> 22^\circ\text{C}$, jurisdiction = KR, zero-lower-bound macro regime).
   - **Threshold (`AtLeastK`):** At least $k$ of $m$ indicators fire simultaneously (e.g., diagnostic criteria, multi-signal market regime shift).
4. **Role Symmetry Error:** Standard unweighted hypergraphs treat all vertices inside $e = \{v_1, \dots, v_k\}$ as symmetric peers. **Chodrow & Mellor (2020, `DOI:10.1007/s41109-020-0252-y` `[V]`)** show that real relational hypergraphs are **role-annotated**: every incidence $(v, e)$ carries a discrete role $\rho(v, e) \in \mathcal{R}$ (e.g., `Cause`, `Effect`, `Condition`, `Inhibitor`, `Agent`, `Target`, `Witness`).

### 1.2 Exact Mathematics for Deterministic Hypergraph Retrieval & Motifs

#### (A) Role-Annotated Incidence Representation (No Clique Expansion)
Let a cognitive hypergraph be $\mathcal{H} = (V, E, \rho, \kappa, w, \mathcal{G})$:
- $V$: canonicalized entities (via Union-Find `SameAs`, reusing `state::canonical_entities` `[V]`) plus optionally statements/sentences for cross-granularity incidence (as in **HGRAG**, `arXiv:2508.11247` `[V]`).
- $E$: hyperedges, each backed by a `StatementId` (preserving full byte-span provenance and `Origin::can_be_evidence()` invariants `[V]`).
- $H \in \{0,1\}^{|V| \times |E|}$: sparse binary incidence matrix stored as dual CSR (`v_to_e` and `e_to_v`).
- $\rho(v, e) \in \mathcal{R}$: discrete role tag on each incidence entry $(v, e)$.
- $\kappa(e) \in \{\text{AllOf}, \text{AnyOf}, \text{AtLeastK}(k), \text{Conditional}\}$: combinator semantics.
- $w_e \in \mathbb{R}_{\ge 0}$: derived epistemic reliability weight (e.g., $\log(1 + |\text{independent\_source\_clusters}(e)|)$, zeroed when `CheckOutcome::NotEntailed` or `inactive`, never invented from LLM logits).
- $\mathcal{G}(e)$: `RegimeGuard` specifying where/when hyperedge $e$ applies.

#### (B) Submodular Splitting Functions vs. Lossy Uniform Walks
**Veldt, Benson & Kleinberg (SIAM Review 2022, `arXiv:2001.02817` `[V]`)** proved that how a hyperedge $e$ penalizes splitting its vertices between a retrieved set $S$ and $V \setminus S$ is governed by a **splitting function** $w_e(S)$:
- **All-or-Nothing (`AllOf` / Conjunctive):** $w_e(S) = w_e \cdot \mathbf{1}[0 < |S \cap e| < |e|]$. Submodular! Separating *any* vertex from the hyperedge incurs the full cut cost.
- **Linear / Clique-Equivalent (`AnyOf` / Disjunctive):** $w_e(S) = w_e \cdot \frac{|S \cap e| \cdot |e \setminus S|}{|e| - 1}$. Submodular! Every pair inside $e$ interacts additively.
- **Cardinality-Capped / Threshold ($\delta$-Linear):** $w_e(S) = w_e \cdot \min(|S \cap e|, |e \setminus S|, \delta)$. Submodular for $\delta \ge 1$!

Crucially, **Veldt et al. (2022)** and **Liu, Veldt, Song, Li & Gleich (WWW 2021, `arXiv:2011.07752` `[V]`)** plus **Takai, Miyauchi, Ikeda & Yoshida (KDD 2020, `arXiv:2006.08302` `[V]`)** show that **strongly local hypergraph PageRank / diffusion** can be solved **without ever expanding hyperedges into $O(|e|^2)$ cliques** and **without building $O(N^k)$ multilinear tensors** (contrast **Gleich, Lim & Yu 2015** `[V]` and **Benson, Gleich & Lim 2017** `[V]`, whose exact tensor fixed points are elegant for uniform $k$-tensors but blow up on heterogeneous-arity sparse knowledge graphs!).

#### (C) Deterministic Role- & Combinator-Aware Higher-Order PPR (`HO-PPR`)
In `open-onto v1.1` (`retrieve.rs:119-166` `[V]`), PPR runs 12 power iterations on a symmetric `Csr`. For `v2.0`, replace the pairwise transition with a **2-phase bipartite incidence push ($V \to E \to V$)** that preserves $n$-ary conjunctions and role asymmetry in $O(\text{nnz}(H) \cdot T)$ time:

Given query seed distribution $s \in \Delta^{|V|}$ and teleport probability $\alpha \in (0, 1)$ (default $\alpha = 0.35$–$0.50$, matching `retrieve.rs::PprParams` `[V]`):

1. **Vertex-to-Hyperedge Activation ($p^{(t)} \mapsto q^{(t)} \in \mathbb{R}_{\ge 0}^{|E|}$):**
   For each hyperedge $e$ with incident vertices $e = e_{\text{req}} \cup e_{\text{opt}}$ (where $e_{\text{req}}$ are `Cause`/`Premise`/`Condition` vertices and $e_{\text{opt}}$ are `Effect`/`Target`/`Member` vertices):
   - **Disjunctive (`AnyOf`):** additive activation (standard incidence random walk):
     $$q_e^{(t)} = \frac{w_e}{|e|^\gamma} \sum_{v \in e} \frac{\phi_{\text{out}}(\rho(v, e))}{d_V(v)} \, p_v^{(t)}$$
     where $\gamma \in [0.5, 1.0]$ damps giant passage/document hyperedges (preventing a 50-entity summary paragraph from swamping focused 3-entity causal laws), and $\phi_{\text{out}}(r) > 0$ is the deterministic role weight.
   - **Conjunctive (`AllOf`) / Conditional (`Conditional`):** **soft-conjunctive gating** so a single incidentally matched vertex cannot fire an $n$-ary rule at full strength unless its co-premises also carry mass (or are satisfied by the active `RegimeGuard`!):
     Let $m_e = \frac{1}{|e_{\text{req}}|} \sum_{v \in e_{\text{req}}} \mathbf{1}[p_v^{(t)} > \tau]$ be the active-premise fraction (with floor $\epsilon_{\text{gate}} = 0.15$ so discovery never completely blinds single-seed exploration!). Then:
     $$q_e^{(t)} = \big(\epsilon_{\text{gate}} + (1 - \epsilon_{\text{gate}})\, m_e^\beta\big) \cdot \frac{w_e}{|e|^\gamma} \sum_{v \in e} \frac{\phi_{\text{out}}(\rho(v, e))}{d_V(v)} \, p_v^{(t)}, \quad \beta = 2$$
     *Why this works:* When a query mentions **both** *"enzyme inhibitor"* and *"drug A"*, $m_e = 1.0$, so the conjunctive 3-ary hyperedge fires at $1.0\times$ full gain and surfaces *"Toxicity C"* directly to rank #1. When a query mentions only *"drug A"*, $m_e = 0.5$, dampening conjunctive edges to $0.36\times$ while leaving unconditional binary edges at $1.0\times$—eliminating false multi-entity bleed while preserving recall!
2. **Hyperedge-to-Vertex Distribution ($q^{(t)} \mapsto p^{(t+1)}$):**
   $$p_v^{(t+1)} = \alpha \, s_v + (1 - \alpha) \left( \sum_{e \ni v} \frac{\phi_{\text{in}}(\rho(v, e))}{\sum_{u \in e} \phi_{\text{in}}(\rho(u, e))} \, \hat{q}_e^{(t)} + d_{\text{leak}}^{(t)} \, s_v \right)$$
   where $\hat{q}_e^{(t)}$ is column-normalized against vertex outflow so total probability mass $\sum_v p_v^{(t)} = 1$ is conserved to `< 1e-10` (preserving `retrieve.rs:183`'s exact `mass_conserved_with_dangling_and_withdrawn_nodes` invariant `[V]`).
3. **Hyperedge Ranking Bonus (HyperGraphRAG Dual Retrieval):**
   Unlike flat GraphRAG, `HO-PPR` naturally produces **both** a ranked entity vector $p^\star \in \Delta^{|V|}$ **and** a ranked hyperedge/fact vector $q^\star \in \mathbb{R}_{\ge 0}^{|E|}$ (mirroring Luo et al. 2025's dual entity + hyperedge retrieval `[V]` without a single embedding model!).

#### (D) Hypergraph Motifs ($h$-Motifs) for Higher-Order Structural Analogy
**Lee, Ko & Shin (PVLDB 2020, `arXiv:2003.01853` `[V]`)** prove that the connectivity pattern among any 3 connected hyperedges $(e_i, e_j, e_k)$ partitions into **26 canonical hypergraph motifs ($h$-motifs)** defined solely by the non-emptiness of the 7 Venn regions ($e_i \setminus (e_j \cup e_k)$, $e_i \cap e_j \setminus e_k$, ..., $e_i \cap e_j \cap e_k$).
- **Why this upgrades `onto-core::motif` (`motif.rs` `[V]`):** Currently `motif.rs` hashes only 2-round binary Weisfeiler–Lehman neighborhoods. Augmenting each entity's structural signature with its **7-bit Venn incidence signature across incident hyperedge pairs/triples** (bounded to hyperedge degree $\le 32$ to stay sub-5ms) lets `open-onto` recognize when two completely different domains share an identical *multi-factor interaction motif* (e.g., shared catalyst + dual-inhibitor gate) even when pairwise projections look unrelated!

---

## 2. Cellular Sheaves, Discourse Sheaves & Lattice Sheaves for Epistemic Consistency and Paradox Detection

### 2.1 Cellular Sheaf Formulation (Hansen & Ghrist 2019, 2021; Curry 2013; Robinson 2017)

A **cellular sheaf** $\mathcal{F}$ over a graph (or 1-dimensional incidence complex of a hypergraph) $G = (V, E)$ assigns `[V]`:
- To each vertex $v \in V$, a **vertex stalk** $\mathcal{F}(v)$ (the local state space of claims, polarities, or values at $v$).
- To each edge/hyperedge $e \in E$, an **edge stalk** $\mathcal{F}(e)$ (the shared discourse or constraint space in which incident entities must agree — *"opinion space"* vs. *"discourse space"* in **Hansen & Ghrist, SIAP 2021, `arXiv:2005.12798` `[V]`**).
- To each incidence $v \trianglelefteq e$, a **restriction map** $\mathcal{F}_{v \trianglelefteq e}: \mathcal{F}(v) \to \mathcal{F}(e)$ describing how vertex $v$'s local state translates into relation $e$'s shared space.

For vector-space stalks $\mathcal{F}(v) = \mathbb{R}^{d_v}$, $\mathcal{F}(e) = \mathbb{R}^{d_e}$ with an arbitrary fixed orientation $e = (u \to v)$:

1. **0-Cochains & 1-Cochains:**
   $$C^0(G; \mathcal{F}) = \bigoplus_{v \in V} \mathcal{F}(v), \qquad C^1(G; \mathcal{F}) = \bigoplus_{e \in E} \mathcal{F}(e)$$
2. **Discrete Coboundary Operator $\delta^0: C^0 \to C^1$:**
   $$(\delta^0 x)_e = \mathcal{F}_{v \trianglelefteq e}(x_v) - \mathcal{F}_{u \trianglelefteq e}(x_u)$$
   For an **$n$-ary hyperedge** $e$ with stalk $\mathcal{F}(e)$ (generalizing **Duta et al., NeurIPS 2023, `arXiv:2309.17116` `[V]`**): introduce the hyperedge centroid $\bar{y}_e(x) = \frac{1}{|e|} \sum_{u \in e} \mathcal{F}_{u \trianglelefteq e}(x_u)$ (or explicit edge-stalk variable $y_e$), giving per-incidence discrepancy:
   $$(\delta^0_{\mathcal{H}} x)_{(v, e)} = \mathcal{F}_{v \trianglelefteq e}(x_v) - \bar{y}_e(x)$$
3. **Sheaf Laplacian $L_{\mathcal{F}} = (\delta^0)^\top \delta^0$ (Symmetric Positive Semi-Definite):**
   $$(L_{\mathcal{F}} x)_v = \sum_{e=(u,v)} \mathcal{F}_{v \trianglelefteq e}^\top \big( \mathcal{F}_{v \trianglelefteq e}(x_v) - \mathcal{F}_{u \trianglelefteq e}(x_u) \big)$$
   with **Dirichlet (Epistemic Frustration) Energy**:
   $$\mathcal{E}_{\mathcal{F}}(x) = x^\top L_{\mathcal{F}} x = \|\delta^0 x\|_2^2 = \sum_{e=(u,v)} \|\mathcal{F}_{v \trianglelefteq e}(x_v) - \mathcal{F}_{u \trianglelefteq e}(x_u)\|_2^2$$
4. **Cohomology Groups — Exact Epistemic Meaning:**
   - **$H^0(G; \mathcal{F}) = \ker(\delta^0) = \ker(L_{\mathcal{F}})$ (Global Sections = Global Consensus):** A vector $x \in H^0$ satisfies $(\delta^0 x)_e = 0$ for *every* edge $e$ simultaneously. When $\dim H^0 = 0$ on a connected component with non-trivial restriction maps, **no non-zero globally consistent assignment exists**!
   - **$H^1(G; \mathcal{F}) = C^1(G; \mathcal{F}) / \operatorname{im}(\delta^0)$ (Cohomological Obstruction = Irreducible Paradox):** By discrete Hodge theory (**Hansen & Ghrist 2019** `[V]`), $C^1 = \operatorname{im}(\delta^0) \oplus \ker((\delta^0)^\top)$. Any non-zero inconsistency vector $r = \delta^0 x$ that cannot be driven to zero by modifying node assignments projects onto $\ker((\delta^0)^\top) \cong H^1(G; \mathcal{F})$ — **the harmonic obstruction space**.

### 2.2 Three Breakthroughs That Make Sheaf Cohomology Practical in Zero-GPU Rust

Why have most knowledge-graph papers failed to ship sheaf cohomology in production? Because they assume continuous high-dimensional learned stalks $\mathbb{R}^{64}$ (**Bodnar et al. 2022** `[V]`, **Gebhart et al. 2023** `[V]`, **Duta et al. 2023** `[V]`). For `open-onto v2.0`, three mathematical reductions turn sheaf cohomology into an **exact, sub-10ms, zero-GPU** instrument:

#### Breakthrough 1: Signed Graphs Are Rank-1 $\mathbb{Z}_2$ Cellular Sheaves ($O(V+E)$ Exact $H^1$ Paradox Detection!)
By **Harary (1953)** `[V]`, **Zaslavsky (1982)** `[V]`, and **Hansen & Ghrist (2019)** `[V]`, take scalar stalks $\mathcal{F}(v) = \mathbb{R}$ (or $\mathbb{Z}_2$) and restriction maps $\mathcal{F}_{u \trianglelefteq e} = +1$, $\mathcal{F}_{v \trianglelefteq e} = -\sigma_e$ where $\sigma_e \in \{+1, -1\}$ encodes causal polarity (`Polarity::Promotes` $= +1$, `Polarity::Inhibits` $= -1$ in `model.rs:325` `[V]`) or statement agreement/contradiction (`Supports` $= +1$, `Contradicts` $= -1$ in `model.rs:309,690` `[V]`).
- **Exact Theorem:** On a connected component $C$, a non-trivial global section exists ($\dim H^0(C; \mathcal{F}) = 1$) **if and only if every cycle has positive sign product** ($\prod_{e \in \gamma} \sigma_e = +1$).
- **Holonomy Witness in $O(V + E)$:** Build any maximum-confidence spanning forest $T$ (preferring highest independent source-cluster count!). Assign every vertex a canonical sign $s(v) \in \{+1, -1\}$ along $T$. Then for every non-tree edge $e = (u, v)$:
  $$\text{holonomy}(e) = s(u) \cdot \sigma_e \cdot s(v) \in \{+1, -1\}$$
  - If $\text{holonomy}(e) = +1$: edge $e$ is globally consistent with the tree!
  - If $\text{holonomy}(e) = -1$: **exact $H^1$ obstruction found!** The unique fundamental cycle $C_T(e) = \text{path}_T(u, v) \cup \{e\}$ is an **irreducible frustrated cycle** (equivalent to an All-vs-Nothing cohomological paradox in **Abramsky, Mansfield & Barbosa 2012** `[V]` and **Abramsky et al. 2015** `[V]`, e.g., $A \xrightarrow{+} B \xrightarrow{+} C$ AND $A \xrightarrow{-} C$, or Statement $P \Rightarrow Q \Rightarrow R$ AND $P \perp R$).
- **Immediate upgrade over `open-onto v1.1`:** `causal.rs` currently enumerates directed feedback loops (`Reinforcing` vs. `Balancing`), which misses **undirected multi-path paradoxes** (diamond contradictions: $A \xrightarrow{+} B \xrightarrow{+} D$ vs. $A \xrightarrow{+} C \xrightarrow{-} D$, which is a DAG with *zero* directed cycles, yet has **negative undirected holonomy $-1$**!). The $\mathbb{Z}_2$ cellular sheaf catches BOTH directed and undirected diamond contradictions in a single linear pass!

#### Breakthrough 2: `RegimeGuard` Pullbacks Separate "Context Boundaries" from "True Paradoxes"
A naive global sheaf triggers catastrophic false alarms on real-world knowledge:
- Statement 1: *"Higher interest rates reduce inflation"* (`RegimeGuard`: `macro_regime = demand_pull`, `valid: 1980..2022`).
- Statement 2: *"Higher interest rates increase inflation"* (`RegimeGuard`: `macro_regime = fiscal_dominance / Neo-Fisherian`, `valid: 2023..2026`).

In sheaf theory (**Abramsky & Brandenburger 2011** `[V]`; **Robinson 2017** `[V]`), sections live over **open sets (contexts/regimes)** $U_i$ of a cover, and gluing compatibility is ONLY required on non-empty intersections $U_i \cap U_j \neq \emptyset$!
- Therefore, define a **compatibility predicate** $\text{overlaps}(\mathcal{G}_1, \mathcal{G}_2)$:
  1. Time validity intervals `[valid_from, valid_to]` overlap (treating `None` as unbounded), AND
  2. Every shared qualifier key (`jurisdiction`, `scale`, `regime`, `population`, `temperature_band`, etc.) has intersecting values (exact match or overlapping numeric interval).
- **Exact 3-Way Epistemic Classification:**
  1. **Disjoint Regimes ($\bigcap_{e \in \gamma} \mathcal{G}(e) = \emptyset$):** **NOT a paradox!** Emit an informative `RegimeBoundary` discovery (*"Sign flips between Regime $A$ and Regime $B$"*).
  2. **Overlapping Regimes, Length-2 Cycle (Parallel Edges):** **Direct Local Clash** (`PairwiseClash`, corresponding to `ConflictKind::Contradicts`).
  3. **Overlapping Regimes, Length $\ge 3$ Cycle with Negative Holonomy ($\bigcap_{e \in \gamma} \mathcal{G}(e) \neq \emptyset$ AND $\prod_{e \in \gamma} \sigma_e = -1$):** **True $H^1$ Cohomological Paradox!** Because every individual link may be backed by independent grounded sources, resolving this obstruction forces an explicit epistemic choice:
     - *(a)* Retract/challenge the lowest-evidence edge in the cycle (the **weakest link**),
     - *(b)* Propose an **unmodeled hidden `RegimeGuard` variable** that splits the cycle (abductive discovery!), or
     - *(c)* Split a falsely merged entity (`SameAs` identity error).

#### Breakthrough 3: Cellular Sheaves of Lattices & The Tarski Laplacian (Ghrist & Riess 2022 `[V]`)
This is arguably the highest-leverage finding of Track 13 for `open-onto v2.0`.

In **Ghrist & Riess (*Homology, Homotopy and Applications*, 2022, `arXiv:2007.04099` `[V]`)**, vector-space stalks $\mathbb{R}^d$ are replaced by **complete lattices** $(L_v, \sqsubseteq_v, \wedge, \vee)$, and linear restriction maps are replaced by **order-preserving Galois connections** $(f_{v \trianglelefteq e}, f^*_{v \trianglelefteq e})$ satisfying $f(x) \sqsubseteq y \iff x \sqsubseteq f^*(y)$.

Look at what `open-onto` ALREADY stores (`onto-core/src/units.rs`, `model.rs`, `score.rs` `[V]`):
1. **Quantitative Interval Lattice $\mathcal{I}$:** Closed intervals $[lo, hi]$ ordered by reverse inclusion ($[a,b] \sqsubseteq [c,d] \iff [a,b] \subseteq [c,d]$), with meet $\wedge =$ **interval intersection** ($[a,b] \cap [c,d]$), top $\top = (-\infty, +\infty)$ (`Unknown`), and bottom $\bot = \emptyset$ (**Contradiction!**).
   - Restriction maps are exact affine unit/scaling conversions (`onto-core::units::convert`, e.g., $x_{\text{USD/yr}} = 365 \cdot x_{\text{USD/day}}$ or proportional constraints $c_1 \le \frac{y}{x} \le c_2$), whose Galois adjoint $f^*$ is simply inverse interval mapping!
2. **Belnap 4-Valued Epistemic Lattice $\mathcal{B}_4 = \{\text{Unknown } (\top), \text{True}, \text{False}, \text{Contested } (\bot)\}$:** Meets `True` $\wedge$ `False` $= \bot$ (`Contested`), with monotone propagation across `Supports` (identity) and `Contradicts` (negation swap `True` $\leftrightarrow$ `False`).

The **Tarski Laplacian** $L_T: C^0 \to C^0$ is defined as:
$$(L_T x)_v = x_v \wedge \bigwedge_{e \ni v} \bigwedge_{u \in e \setminus \{v\}} f^*_{v \trianglelefteq e}\big( f_{u \trianglelefteq e}(x_u) \big)$$

By the **Knaster–Tarski Fixed-Point Theorem** (proved for cellular sheaves in **Ghrist & Riess 2022** `[V]`):
- Iterating $x^{(t+1)} = L_T(x^{(t)})$ is **monotonically non-increasing** ($x^{(0)} \sqsupseteq x^{(1)} \sqsupseteq \dots$).
- On finite-height lattices (like $\mathcal{B}_4$) or $\epsilon$-quantized interval lattices, it terminates deterministically at the **exact greatest global section** below the observed data!
- **Exact Obstruction Witness:** If any vertex stalk collapses to $\bot$ (an empty interval $[lo, hi]$ with $lo > hi$, or `True` $\wedge$ `False` $= \bot$), tracking the **provenance witness parent edge** that narrowed each bound gives the **exact minimal chain/cycle of measurements causing the quantitative inconsistency**—for example catching that three individually plausible numeric claims ($A = [10, 12]\text{ MW}$, $B = 2 \cdot A$, $B = [15, 18]\text{ MW}$) have **zero global section** ($[20, 24] \cap [15, 18] = \emptyset$) without running a single matrix solver or LLM call!

#### Complementary Tier: Harmonic Extension & Huntsman–Robinson Consistency Radius
When numeric claims are soft/noisy rather than hard intervals (e.g., continuous scores or local LLM consistency ratings $r_{uv} \in [0, 1]$ as in **Huntsman, Robinson & Huntsman 2024, `arXiv:2401.16713` `[V]`**), we can also solve the **constrained sheaf harmonic extension** on the scalar $\mathbb{R}^1$ sheaf:
- Clamp `Grounded` (`CheckOutcome::Entails`) nodes to their observed values $x_O$, and minimize $\mathcal{E}_{\mathcal{F}}(x_U, x_O) = \|\delta^0 x\|_2^2$ over unverified nodes $x_U$:
  $$L_{\mathcal{F}, UU}\, x_U = -L_{\mathcal{F}, UO}\, x_O$$
- Solved **matrix-free** in Rust via Conjugate Gradient (`CG`, $\le 64$ sparse SpMV iterations on `HyperCsr`, `< 5 ms` for $10^4$ nodes `[?]`).
- The residual energy per edge $r_e = \|(\delta^0 x^\star)_e\|^2$ and total consistency defect $\sqrt{\mathcal{E}_{\mathcal{F}}(x^\star)}$ directly instantiate **Huntsman–Robinson's sheaf consistency radius** `[V]`: local LLM checks on single claims/pairs lift mathematically into a global consistency audit without stuffing the entire vault into an LLM context window!

---

## 3. Topological Data Analysis (TDA), Persistent Homology, and Structural Holes

### 3.1 Epistemic Meaning of Betti Numbers ($\beta_0, \beta_1$) in Knowledge Graphs

**Ronald Burt (1992 `[V]`)** established that bridging **structural holes** between sparsely connected clusters yields disproportionate informational advantage. **Patania, Petri & Vaccarino (2017 `[V]`)**, **Aktas, Akbas & Fatmaoui (2019 `[V]`)**, and most directly **Sizemore, Karuza, Giusti & Bassett (*Nature Human Behaviour*, 2018, `DOI:10.1038/s41562-018-0422-4` `[V]`)** formalized knowledge gaps via **persistent homology**:

| Topological Invariant | Geometric Object | Epistemic Meaning in `open-onto` | Actionable Discovery Output |
|---|---|---|---|
| **$\beta_0$ (`H_0` persistence)** | Connected components across filtration | **Epistemic Silos:** Concept clusters that only merge at very weak evidence weights (or never merge across inquiries). | High-persistence $\beta_0$ pairs that share WL/`h-motif` skeletons $\to$ **Cross-Domain Bisociation Bridge**. |
| **$\beta_1$ (`H_1` persistence)** | 1D loops / cavities not filled by triangles or hyperedges | **Structural Holes / Missing Bridges / Latent Variables:** A ring of strong, well-evidenced links ($A - B - C - D - A$) with an *empty interior*—no direct chord ($A - C$ or $B - D$) and no single joint hyperedge explaining all four! | Emit minimal enclosing loop + top missing chord pairs as `[⚡]` **`StructuralHole` hypothesis prompts** (`discover.rs`). |
| **$\beta_{\ge 2}$ (`H_2+`)** | 3D voids / spheres | *Almost never actionable on sparse KGs.* Exponentially noisier, $O(N^3\text{–}N^4)$ to compute, and minimal cycles are **NP-hard** (**Dey, Hou & Mandal, SODA 2020** `[V]`). | **Explicitly excluded from `open-onto v2.0`.** |

### 3.2 Solving the Two Classic TDA Failure Modes for Knowledge Graphs

#### Fix 1: Hyperedge-Filled 2-Skeleton (Eliminating Fake Holes!)
If a single 4-ary hyperedge $e = \{A, B, C, D\}$ (e.g., *"In Q3 2025, Firm $A$ acquired Startup $B$ using Lender $C$ under Regulator $D$"*) is naively projected to a 4-cycle, standard graph TDA screams *"$\beta_1 = 1$ structural hole!"*—a total false positive.
- **Exact Fix:** Build the **filtered 2-skeleton** $K_t = (V, E_t, F_t)$ from the hypergraph $\mathcal{H}$:
  - **0-simplices:** Canonical entities $V$.
  - **1-simplices (edges):** Every binary link AND every pairwise edge $\{u, v\} \subset e$ for hyperedges $e$ with $|e| \le C_{\max}$ (cap $C_{\max} = 12$ to block giant paragraph hyperedges from creating dense cliques!), assigned filtration time:
    $$\tau(\{u, v\}) = \min_{e \supseteq \{u, v\}} \tau(e)$$
    where the **epistemic filtration weight** $\tau(e) \in [0, 1]$ is either:
    - *Evidence-strength filtration:* $\tau(e) = \frac{1}{1 + \text{independent\_source\_clusters}(e)}$ (strongest multi-source facts enter first; weak hypotheses enter late), OR
    - *Temporal filtration:* $\tau(e) = \text{knowable\_strict}(e)$ (tracks how knowledge holes opened and closed over history, directly echoing **Sizemore et al. 2018** `[V]`!).
  - **2-simplices (filled triangles $F_t$):**
    1. Every triple $\{u, v, w\}$ contained inside a **single** hyperedge $e$ enters at $\tau(e)$ — **automatically filling the interior of every $n$-ary fact so no single hyperedge can ever generate a spurious $\beta_1$ hole!**
    2. Every genuine 3-clique $\{u, v, w\}$ formed by three distinct 1-simplices enters at $\max(\tau_{uv}, \tau_{vw}, \tau_{uw})$ (flag/clique complex 2-skeleton, bounded by enumerating triangles via Chiba–Nishizeki orientation in $O(E \cdot \alpha(G))$ time, where arboricity $\alpha(G)$ is tiny in sparse KGs!).

#### Fix 2: Fast $\mathbb{F}_2$ Clearing + Hop-Bounded Minimal Cycle Witnesses
Abstract persistence diagrams $\{(b_i, d_i)\}$ tell you *"a hole existed from strength $0.25$ to $0.80$"*, which an agent or human cannot act on without knowing **which entities form the rim of the hole**.
1. **Ultra-Fast Persistence Computation (Edelsbrunner–Letscher–Zomorodian 2002 `[V]`; Bauer *Ripser* 2021 `[V]`):**
   - Sort 1-simplices $e_0, \dots, e_{m-1}$ by $(\tau(e), \text{canonical\_id})$.
   - **Pass 1 ($\beta_0$ via Union-Find):** Process edges in order. Every edge that merges two components is a **negative (tree) edge**—it kills a $\beta_0$ class and by **Bauer's clearing lemma** (`arXiv:1908.02518` `[V]`) can **never** be a creator of an essential $H_1$ class! Every edge whose endpoints are already connected is a **positive (cycle-creating) edge** $e^+$ with birth time $b = \tau(e^+)$.
   - **Pass 2 ($\beta_1$ Death Pairing via Sparse $\mathbb{F}_2$ Boundary Reduction):** Sort 2-simplices (triangles) $t_0, \dots, t_{q-1}$ by $(\tau(t), \text{canonical\_id})$. Represent each triangle's boundary $\partial_2(t)$ as a sorted sparse list of its 3 edge indices (dropping any tree edges? Careful: keep all 3 edges in $\partial_2$, then reduce pivot columns using **only** the `low(col)` rightmost edge index via XOR on sorted `Vec<u32>`!).
     - Standard left-to-right column reduction (`Zomorodian & Carlsson 2005` `[V]`): while `low(col)` collides with an existing pivot `pivot_of[low]`, XOR `col ^= reduced[pivot_of[low]]`.
     - If `col` becomes non-empty with final pivot `p = low(col)`, then triangle $t$ **kills** the 1-cycle born at edge $e_p$, recording persistence pair $(\tau(e_p), \tau(t))$!
     - Any positive edge $e^+$ never paired as a pivot has **infinite persistence** $(\tau(e^+), +\infty)$ — an **unfilled structural hole** in the entire vault!
2. **Exact Minimal Cycle Localization (Horton 1987 `[V]`; Kavitha et al. 2009 `[V]`; Dey, Hou & Mandal 2020 `[V]`):**
   - For the **top-$K$** (e.g. $K = 16$) highest-persistence $\beta_1$ creator edges $e^+ = (u, v)$ (prioritizing infinite holes and long-lived cavities $\tau(t) - \tau(e^+) \ge \Delta_{\min}$):
   - Run a **bounded unweighted/weighted BFS** from $u$ to $v$ inside the subgraph $G_{< \tau(e^+)}$ (all edges strictly preceding $e^+$ in filtration order, excluding $e^+$ itself) up to hop limit $L_{\max} = 8$.
   - The resulting shortest path $P(u, v)$ plus $e^+$ is **provably a minimal-length homologous representative cycle** born at $e^+$ (for 1-cycles in the 1-skeleton, a shortest-path loop created by $e^+$ is exact and polynomial-time, avoiding the NP-hardness that **Dey, Hou & Mandal 2020** `[V]` proved only hits $d \ge 2$!).
   - **Chord Extraction (Turning Holes into Hypotheses):** Given minimal loop $[v_0, v_1, \dots, v_{\ell-1}]$ ($\ell \ge 4$, since triangles are filled!), every non-adjacent pair $(v_i, v_j)$ with graph distance $\ge 2$ inside the loop is a **candidate missing bridge / latent variable**. Rank chords by cross-inquiry distance + structural resonance (`motif.rs`) and emit them as `[⚡]` (`EpistemicTag::Spark`) findings!

---

## 4. Concrete Deterministic Rust Data Model & Sub-100ms Algorithms

All designs below adhere strictly to `open-onto`'s hard workspace contracts (`Cargo.toml` & `model.rs` `[V]`):
- `#![forbid(unsafe_code)]`, 100% synchronous, zero external ML/BLAS/GPU dependencies.
- Pure derived computation over append-only `ledger/events.jsonl` (never reads wall clock or RNG; deterministic tie-breaking via `BTreeMap` / canonical IDs).
- Full backward compatibility with `LEDGER_VERSION = 2` (v1/v2 binary `Link` events automatically lift into 2-ary `HyperEdge` views).

### 4.1 Ledger Extensions (`model.rs` Additions — Backward Compatible)

```rust
// New ID in ids!(...) macro:
// HyperLinkId

/// Discrete role of an entity inside an n-ary hyperedge (Chodrow & Mellor, 2020).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HyperRole {
    Cause,      // Premise / driver / input
    Effect,     // Outcome / target / output
    Condition,  // Boundary / regime / catalyst required for relation to hold
    Inhibitor,  // Blocker / negative modulator
    Agent,      // Actor performing relation
    Member,     // Symmetric participant (e.g. co-occurrence, comparison group)
}

/// Splitting / activation semantics (Veldt, Benson & Kleinberg, 2022).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "snake_case")]
pub enum HyperCombinator {
    /// Conjunctive (AND): all Cause/Condition members jointly required.
    AllOf,
    /// Disjunctive (OR): any member activates relation additively.
    AnyOf,
    /// Threshold: at least `min_active` premises must co-activate.
    AtLeast { min_active: u16 },
    /// Conditional: Cause -> Effect holds iff Condition members/RegimeGuard hold.
    Conditional,
}

/// Contextual open set / cover over which a relation or claim is valid.
/// Two claims share a sheaf restriction stalk ONLY when their guards overlap.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RegimeGuard {
    pub valid_from: Option<PartialDate>,
    pub valid_to: Option<PartialDate>,
    /// Canonical lowercase key -> allowed value set (empty = unbounded on that axis).
    /// Examples: {"jurisdiction": ["kr"], "macro_regime": ["demand_pull"]}.
    #[serde(default)]
    pub predicates: BTreeMap<String, BTreeSet<String>>,
}

impl RegimeGuard {
    /// Exact non-empty cover intersection check (U_a ∩ U_b != ∅).
    pub fn overlaps(&self, other: &Self) -> bool {
        // 1. Temporal overlap (None = ±∞)
        let a_lo = self.valid_from.as_ref().and_then(PartialDate::to_start_ts).map(|t| t.0).unwrap_or(i64::MIN);
        let a_hi = self.valid_to.as_ref().and_then(PartialDate::to_end_ts).map(|t| t.0).unwrap_or(i64::MAX);
        let b_lo = other.valid_from.as_ref().and_then(PartialDate::to_start_ts).map(|t| t.0).unwrap_or(i64::MIN);
        let b_hi = other.valid_to.as_ref().and_then(PartialDate::to_end_ts).map(|t| t.0).unwrap_or(i64::MAX);
        if a_lo > b_hi || b_lo > a_hi {
            return false;
        }
        // 2. Predicate cover overlap: any shared axis must share >= 1 value
        for (k, vals_a) in &self.predicates {
            if let Some(vals_b) = other.predicates.get(k) {
                if !vals_a.is_empty() && !vals_b.is_empty() && vals_a.is_disjoint(vals_b) {
                    return false;
                }
            }
        }
        true
    }

    /// Compute the intersection guard U_a ∩ U_b (returns None if empty).
    pub fn intersect(&self, other: &Self) -> Option<Self> {
        if !self.overlaps(other) {
            return None;
        }
        let valid_from = match (&self.valid_from, &other.valid_from) {
            (Some(a), Some(b)) => Some(if a.to_start_ts() >= b.to_start_ts() { a.clone() } else { b.clone() }),
            (Some(a), None) | (None, Some(a)) => Some(a.clone()),
            (None, None) => None,
        };
        let valid_to = match (&self.valid_to, &other.valid_to) {
            (Some(a), Some(b)) => Some(if a.to_end_ts() <= b.to_end_ts() { a.clone() } else { b.clone() }),
            (Some(a), None) | (None, Some(a)) => Some(a.clone()),
            (None, None) => None,
        };
        let mut predicates = self.predicates.clone();
        for (k, vals_b) in &other.predicates {
            predicates
                .entry(k.clone())
                .and_modify(|vals_a| {
                    if vals_a.is_empty() {
                        *vals_a = vals_b.clone();
                    } else if !vals_b.is_empty() {
                        *vals_a = vals_a.intersection(vals_b).cloned().collect();
                    }
                })
                .or_insert_with(|| vals_b.clone());
        }
        Some(Self { valid_from, valid_to, predicates })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HyperMember {
    pub entity: EntityId,
    pub role: HyperRole,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HyperLink {
    pub id: HyperLinkId,
    pub family: LinkFamily,
    pub combinator: HyperCombinator,
    pub members: Vec<HyperMember>,
    pub polarity: Option<Polarity>,
    pub guard: RegimeGuard,
    pub statement: StatementId,
    pub label: String,
}
```

> **Backward Compatibility Lift:** Every legacy binary `Link { src, dst, family, statement }` automatically materializes into the derived hypergraph view as a 2-ary `HyperLink` with `members: [(src, Cause), (dst, Effect)]` (reversed for `DependsOn`), `combinator: HyperCombinator::AllOf`, `polarity: state.link_attrs.get(&link.id).polarity`, and `guard` populated from `statement.valid_from`, `statement.valid_to`, and `statement.qualifiers`! Zero ledger migration required.

### 4.2 Compact Incidence CSR & Submodular Higher-Order PPR (`onto-core::hyper`)

```rust
//! Deterministic dual-CSR hypergraph incidence & submodular Higher-Order PPR.
//! #![forbid(unsafe_code)], zero heap churn in inner loop.

#[derive(Debug, Clone)]
pub struct HyperCsr {
    pub num_vertices: usize,
    pub num_edges: usize,
    // Vertex -> Incident Hyperedges (CSR)
    pub v_offsets: Vec<usize>,
    pub v_edges: Vec<u32>,
    pub v_roles: Vec<HyperRole>,
    // Hyperedge -> Incident Vertices (CSR)
    pub e_offsets: Vec<usize>,
    pub e_verts: Vec<u32>,
    pub e_roles: Vec<HyperRole>,
    // Per-hyperedge metadata
    pub e_combinator: Vec<HyperCombinator>,
    pub e_weight: Vec<f64>,       // Derived from independent source clusters (0 if NotEntailed/inactive)
    pub e_polarity: Vec<i8>,      // +1 Promotes, -1 Inhibits, 0 Unsigned
    pub e_guard_idx: Vec<u32>,    // Index into deduplicated RegimeGuard table
    pub guards: Vec<RegimeGuard>,
}

#[derive(Debug, Clone)]
pub struct HoPprParams {
    pub reset: f64,           // Default: 0.40
    pub max_iter: usize,      // Default: 16
    pub card_gamma: f64,      // Default: 0.75 (damps giant hyperedges)
    pub gate_floor: f64,      // Default: 0.15 (soft-conjunctive floor)
    pub active_thresh: f64,   // Default: 1e-4 (premise activation threshold)
    pub tol: f64,             // Default: 1e-8 (early stop L1 diff)
}

#[derive(Debug, Clone)]
pub struct HoPprResult {
    pub vertex_scores: Vec<f64>,    // Mass-conserved stationary distribution on V
    pub hyperedge_scores: Vec<f64>, // Dual activation score on E (HyperGraphRAG)
    pub iters: usize,
}

fn role_out_weight(r: HyperRole) -> f64 {
    match r {
        HyperRole::Cause | HyperRole::Condition => 1.0,
        HyperRole::Agent | HyperRole::Member => 0.85,
        HyperRole::Effect => 0.65,     // Back-propagation weaker than forward cause
        HyperRole::Inhibitor => 0.75,
    }
}

fn role_in_weight(r: HyperRole) -> f64 {
    match r {
        HyperRole::Effect => 1.25,     // Prefer flowing into consequences/outcomes
        HyperRole::Cause | HyperRole::Member | HyperRole::Agent => 1.0,
        HyperRole::Condition | HyperRole::Inhibitor => 0.8,
    }
}

/// Submodular / soft-conjunctive Higher-Order PPR over bipartite incidence CSR.
/// Complexity: O(max_iter * nnz(H)). Strictly deterministic.
pub fn ho_ppr(
    h: &HyperCsr,
    seeds: &[(usize, f64)],
    query_guard: Option<&RegimeGuard>,
    p: &HoPprParams,
) -> HoPprResult {
    let nv = h.num_vertices;
    let ne = h.num_edges;
    let mut restart = vec![0.0; nv];
    for &(v, w) in seeds {
        if v < nv && w.is_finite() && w > 0.0 {
            restart[v] += w;
        }
    }
    let norm: f64 = restart.iter().sum();
    if norm == 0.0 {
        return HoPprResult { vertex_scores: restart, hyperedge_scores: vec![0.0; ne], iters: 0 };
    }
    for x in &mut restart { *x /= norm; }

    // Precompute regime-filtered edge weights & vertex weighted degrees
    let mut eff_w = vec![0.0; ne];
    let mut e_in_sum = vec![0.0; ne];
    for e in 0..ne {
        if let Some(qg) = query_guard {
            if !h.guards[h.e_guard_idx[e] as usize].overlaps(qg) {
                continue;
            }
        }
        let deg_e = (h.e_offsets[e + 1] - h.e_offsets[e]).max(1) as f64;
        eff_w[e] = h.e_weight[e] / deg_e.powf(p.card_gamma);
        e_in_sum[e] = h.e_roles[h.e_offsets[e]..h.e_offsets[e + 1]]
            .iter()
            .map(|&r| role_in_weight(r))
            .sum();
    }

    let mut v_out_sum = vec![0.0; nv];
    for v in 0..nv {
        let mut s = 0.0;
        for idx in h.v_offsets[v]..h.v_offsets[v + 1] {
            let e = h.v_edges[idx] as usize;
            s += eff_w[e] * role_out_weight(h.v_roles[idx]);
        }
        v_out_sum[v] = s;
    }

    let mut score = restart.clone();
    let mut next = vec![0.0; nv];
    let mut edge_mass = vec![0.0; ne];
    let mut iters = 0;

    for iter in 0..p.max_iter {
        iters = iter + 1;
        edge_mass.fill(0.0);
        next.fill(0.0);
        let mut leaked = p.reset;

        // Phase 1: Vertex -> Hyperedge push
        for v in 0..nv {
            let flow = (1.0 - p.reset) * score[v];
            if flow == 0.0 { continue; }
            if v_out_sum[v] == 0.0 {
                leaked += flow;
                continue;
            }
            for idx in h.v_offsets[v]..h.v_offsets[v + 1] {
                let e = h.v_edges[idx] as usize;
                let w = eff_w[e] * role_out_weight(h.v_roles[idx]);
                if w > 0.0 {
                    edge_mass[e] += flow * (w / v_out_sum[v]);
                }
            }
        }

        // Phase 2: Combinator gating + Hyperedge -> Vertex distribution
        for e in 0..ne {
            let em = edge_mass[e];
            if em == 0.0 || e_in_sum[e] == 0.0 { continue; }
            let slice_v = &h.e_verts[h.e_offsets[e]..h.e_offsets[e + 1]];
            let slice_r = &h.e_roles[h.e_offsets[e]..h.e_offsets[e + 1]];

            let gate = match h.e_combinator[e] {
                HyperCombinator::AnyOf => 1.0,
                HyperCombinator::AllOf | HyperCombinator::Conditional => {
                    let mut req = 0usize;
                    let mut act = 0usize;
                    for (&u, &r) in slice_v.iter().zip(slice_r) {
                        if matches!(r, HyperRole::Cause | HyperRole::Condition) {
                            req += 1;
                            if score[u as usize] > p.active_thresh { act += 1; }
                        }
                    }
                    if req <= 1 {
                        1.0
                    } else {
                        let frac = act as f64 / req as f64;
                        p.gate_floor + (1.0 - p.gate_floor) * frac * frac
                    }
                }
                HyperCombinator::AtLeast { min_active } => {
                    let act = slice_v.iter().filter(|&&u| score[u as usize] > p.active_thresh).count();
                    let frac = (act as f64 / min_active.max(1) as f64).min(1.0);
                    p.gate_floor + (1.0 - p.gate_floor) * frac
                }
            };

            let pass = em * gate;
            leaked += em - pass; // Conserve gated mass back to query seed!
            for (&u, &r) in slice_v.iter().zip(slice_r) {
                next[u as usize] += pass * (role_in_weight(r) / e_in_sum[e]);
            }
        }

        let mut l1_diff = 0.0;
        for v in 0..nv {
            next[v] += leaked * restart[v];
            l1_diff += (next[v] - score[v]).abs();
        }
        std::mem::swap(&mut score, &mut next);
        if l1_diff < p.tol {
            break;
        }
    }

    HoPprResult { vertex_scores: score, hyperedge_scores: edge_mass, iters }
}
```

### 4.3 Two-Tier Cellular Sheaf Consistency & Obstruction Detector (`onto-core::sheaf`)

#### Tier A: Exact $O(V + E)$ $\mathbb{Z}_2$ Cohomological Holonomy + Regime-Aware Obstruction Classifier

```rust
//! Discrete cellular sheaf cohomology & lattice Tarski Laplacian for open-onto v2.0.
//! Zero dense matrices, zero unsafe, deterministic witnesses.

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObstructionKind {
    /// Opposite signs/claims occur on DISJOINT RegimeGuards -> NOT a paradox; regime boundary discovery.
    RegimeBoundary,
    /// Same/overlapping regime, direct 2-edge opposing relation -> ConflictKind::Contradicts.
    DirectPairwiseClash,
    /// Overlapping regime across >= 3 edges with negative holonomy (H^1 != 0) -> irreducible paradox.
    CohomologicalParadox,
    /// Quantitative / Interval lattice stalk collapsed to Bottom (empty intersection) via Tarski Laplacian.
    IntervalInconsistency,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SheafObstruction {
    pub kind: ObstructionKind,
    /// Ordered edge/hyperedge indices forming the minimal obstruction cycle or contradiction chain.
    pub cycle_edges: Vec<u32>,
    /// Entities participating in the cycle/chain.
    pub cycle_entities: Vec<EntityId>,
    /// Backing StatementIds for full provenance auditability.
    pub statements: Vec<StatementId>,
    /// Overlap cover across all edges in the cycle (None iff RegimeBoundary).
    pub shared_regime: Option<RegimeGuard>,
    /// Index of the weakest-evidence edge in the cycle (actionable falsification target).
    pub weakest_edge: u32,
    /// Diagnostic energy or interval gap width.
    pub residual: f64,
}

/// Signed edge projection extracted from active HyperEdges with known Polarity (+1/-1).
pub struct SignedSheafEdge {
    pub edge_id: u32,
    pub u: usize,
    pub v: usize,
    pub sign: i8,               // +1 or -1
    pub confidence: f64,        // independent source cluster count (drives spanning tree priority)
    pub guard: RegimeGuard,
}

/// Exact O((V + E) log E) spanning-forest holonomy detector (Z_2 cellular sheaf H^1).
/// Builds a maximum-confidence spanning forest so non-tree frustrated chords identify
/// the weakest/contested edges closing an inconsistent cycle.
pub fn detect_signed_sheaf_obstructions(
    num_vertices: usize,
    edges: &[SignedSheafEdge],
    max_cycle_hops: usize,
) -> Vec<SheafObstruction> {
    // 1. Sort edges descending by confidence (deterministic tie-break by edge_id)
    let mut order: Vec<usize> = (0..edges.len()).collect();
    order.sort_by(|&a, &b| {
        edges[b].confidence.total_cmp(&edges[a].confidence)
            .then_with(|| edges[a].edge_id.cmp(&edges[b].edge_id))
    });

    // 2. Build maximum-confidence spanning forest with Union-Find
    let mut uf_parent: Vec<usize> = (0..num_vertices).collect();
    let mut tree_adj: Vec<Vec<(usize, usize)>> = vec![Vec::new(); num_vertices];
    let mut chords: Vec<usize> = Vec::new();

    for &ei in &order {
        let e = &edges[ei];
        if e.u == e.v {
            if e.sign < 0 { chords.push(ei); } // Self-inhibiting loop -> direct paradox / balancing self-loop
            continue;
        }
        let ru = uf_find(&mut uf_parent, e.u);
        let rv = uf_find(&mut uf_parent, e.v);
        if ru != rv {
            uf_parent[ru.max(rv)] = ru.min(rv);
            tree_adj[e.u].push((e.v, ei));
            tree_adj[e.v].push((e.u, ei));
        } else {
            chords.push(ei);
        }
    }

    // 3. Root each tree component via BFS to compute canonical vertex potentials s[v] ∈ {+1, -1},
    //    parent pointers, and depths for exact O(cycle_len) LCA path recovery.
    let mut potential = vec![0i8; num_vertices];
    let mut depth = vec![0usize; num_vertices];
    let mut parent_v = vec![usize::MAX; num_vertices];
    let mut parent_e = vec![usize::MAX; num_vertices];
    let mut queue = std::collections::VecDeque::new();

    for root in 0..num_vertices {
        if potential[root] != 0 { continue; }
        potential[root] = 1;
        queue.push_back(root);
        while let Some(curr) = queue.pop_front() {
            for &(nbr, ei) in &tree_adj[curr] {
                if potential[nbr] == 0 {
                    potential[nbr] = potential[curr] * edges[ei].sign;
                    depth[nbr] = depth[curr] + 1;
                    parent_v[nbr] = curr;
                    parent_e[nbr] = ei;
                    queue.push_back(nbr);
                }
            }
        }
    }

    // 4. Test every non-tree chord for Z_2 holonomy != +1 and classify via RegimeGuard intersection
    let mut out = Vec::new();
    for ei in chords {
        let e = &edges[ei];
        let holonomy = potential[e.u] * e.sign * potential[e.v];
        if holonomy > 0 {
            continue; // Globally consistent section agrees across this chord!
        }

        // Recover fundamental tree cycle C_T(e) via LCA walk
        let Some(cycle_eis) = lca_cycle_edges(e.u, e.v, ei, &depth, &parent_v, &parent_e, max_cycle_hops)
        else { continue; };

        // Intersect RegimeGuards along the cycle: U_cycle = ⋂_{c ∈ C_T(e)} U_c
        let mut shared: Option<RegimeGuard> = Some(edges[cycle_eis[0]].guard.clone());
        for &ce in &cycle_eis[1..] {
            shared = shared.and_then(|g| g.intersect(&edges[ce].guard));
        }

        let kind = match (&shared, cycle_eis.len()) {
            (None, _) => ObstructionKind::RegimeBoundary,
            (Some(_), 1..=2) => ObstructionKind::DirectPairwiseClash,
            (Some(_), _) => ObstructionKind::CohomologicalParadox,
        };

        let weakest = *cycle_eis
            .iter()
            .min_by(|&&a, &&b| edges[a].confidence.total_cmp(&edges[b].confidence))
            .unwrap();

        out.push(SheafObstruction {
            kind,
            cycle_edges: cycle_eis.iter().map(|&i| edges[i].edge_id).collect(),
            cycle_entities: vec![], // hydrated from vertex index -> EntityId
            statements: vec![],     // hydrated from edge -> StatementId
            shared_regime: shared,
            weakest_edge: edges[weakest].edge_id,
            residual: 1.0,
        });
    }
    out
}
```

#### Tier B: Lattice Sheaf Tarski Laplacian for Quantitative Intervals (`onto-core::units::Interval`)

```rust
/// Affine positive restriction map along an edge: x_v ∈ [a, b] => scale * x_v + offset ∈ stalk(e).
/// Integrates directly with onto-core::units::Interval (zero external math crate).
#[derive(Debug, Clone, Copy)]
pub struct AffineIntervalConstraint {
    pub edge_id: u32,
    pub src: usize,
    pub dst: usize,
    /// Forward map: dst_interval ⊆ [lo_scale, hi_scale] * src_interval + [lo_off, hi_off]
    pub scale_lo: f64,
    pub scale_hi: f64,
    pub off_lo: f64,
    pub off_hi: f64,
    pub guard_idx: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct LatticeInterval {
    pub lo: f64, // -inf = Top (Unknown)
    pub hi: f64, // +inf = Top (Unknown); lo > hi = Bottom (Contradiction!)
}

impl LatticeInterval {
    pub const TOP: Self = Self { lo: f64::NEG_INFINITY, hi: f64::INFINITY };
    pub fn is_bottom(self) -> bool { self.lo > self.hi + 1e-12 }
    pub fn meet(self, other: Self) -> Self {
        Self { lo: self.lo.max(other.lo), hi: self.hi.min(other.hi) }
    }
}

/// Deterministic Tarski Laplacian fixed-point solver (Ghrist & Riess, HHA 2022).
/// Propagates observed numeric/measure intervals across all regime-overlapping affine
/// constraints until greatest fixed point (global lattice section) or Bottom witness.
/// Complexity: O(max_rounds * |constraints|), typically converges in < 10 rounds (< 1 ms).
pub fn tarski_interval_consistency(
    initial: &[LatticeInterval],
    constraints: &[AffineIntervalConstraint],
    guards: &[RegimeGuard],
    active_guard: Option<&RegimeGuard>,
    max_rounds: usize,
) -> (Vec<LatticeInterval>, Vec<(usize, u32, f64)>) {
    let mut state = initial.to_vec();
    let mut witness_edge = vec![u32::MAX; initial.len()];
    let mut conflicts = Vec::new();

    for _round in 0..max_rounds {
        let mut changed = false;
        for c in constraints {
            if let Some(ag) = active_guard {
                if !guards[c.guard_idx as usize].overlaps(ag) { continue; }
            }
            // Forward restriction f(x_src) -> refine x_dst
            let s = state[c.src];
            if s.lo.is_finite() && s.hi.is_finite() && !s.is_bottom() {
                let fwd = interval_affine_mul_add(s, c.scale_lo, c.scale_hi, c.off_lo, c.off_hi);
                let next_dst = state[c.dst].meet(fwd);
                if next_dst.lo > state[c.dst].lo + 1e-9 || next_dst.hi < state[c.dst].hi - 1e-9 {
                    state[c.dst] = next_dst;
                    witness_edge[c.dst] = c.edge_id;
                    changed = true;
                    if next_dst.is_bottom() {
                        conflicts.push((c.dst, c.edge_id, next_dst.lo - next_dst.hi));
                    }
                }
            }
            // Adjoint (pullback) f^*(x_dst) -> refine x_src (when scale is strictly bounded away from 0)
            let d = state[c.dst];
            if d.lo.is_finite() && d.hi.is_finite() && !d.is_bottom() && c.scale_lo > 1e-12 {
                let inv = interval_affine_inv(d, c.scale_lo, c.scale_hi, c.off_lo, c.off_hi);
                let next_src = state[c.src].meet(inv);
                if next_src.lo > state[c.src].lo + 1e-9 || next_src.hi < state[c.src].hi - 1e-9 {
                    state[c.src] = next_src;
                    witness_edge[c.src] = c.edge_id;
                    changed = true;
                    if next_src.is_bottom() {
                        conflicts.push((c.src, c.edge_id, next_src.lo - next_src.hi));
                    }
                }
            }
        }
        if !changed { break; }
    }
    (state, conflicts)
}
```

#### Tier A.2: Matrix-Free Harmonic Sheaf Extension (Continuous Scalar Scores / Huntsman–Robinson Consistency Radius)
For continuous weighted scalar sheaves ($\mathcal{F}(v) = \mathbb{R}$, $\mathcal{F}_{u \trianglelefteq e} = a_e$, $\mathcal{F}_{v \trianglelefteq e} = b_e$, edge weight $w_e > 0$):
- Never allocate an $N \times N$ dense matrix! Implement a 15-line closure `apply_sheaf_laplacian(&edges, &x, &mut y)`:
  ```rust
  // y = L_F * x in O(|E|)
  y.fill(0.0);
  for e in edges {
      let diff = e.b * x[e.v] - e.a * x[e.u];
      y[e.v] += e.w * e.b * diff;
      y[e.u] -= e.w * e.a * diff;
  }
  ```
- Run preconditioned Conjugate Gradient (Jacobi diagonal preconditioner $D_v = \sum_{e \ni v} w_e \mathcal{F}_{v \trianglelefteq e}^2$) restricted to ungrounded vertices $U$ (`Grounded` vertices clamped to observed $x_O$). Guaranteed convergence in $\le 64$ iterations (`< 5 ms` `[?]`), yielding exact per-edge coboundary residuals $r_e = w_e (\delta^0 x^\star)_e^2$ and global consistency defect $\sqrt{\sum_e r_e}$.

### 4.4 Exact 0D/1D Persistent Homology + Minimal-Cycle Witnessing (`onto-core::topo`)

```rust
//! Exact β_0 (epistemic silos) & β_1 (structural holes) over hyperedge-filled 2-skeleton.
//! Clearing optimization (Bauer, 2021) + hop-bounded minimal cycle witnesses (Horton/Kavitha).

#[derive(Debug, Clone)]
pub struct FilteredEdge {
    pub u: u32,
    pub v: u32,
    pub birth: f64,         // Filtration value (e.g. 1 / (1 + indep_clusters))
    pub from_hyperedge: u32,
}

#[derive(Debug, Clone)]
pub struct FilteredTriangle {
    pub e0: u32, // edge indices into sorted FilteredEdge slice (e0 < e1 < e2)
    pub e1: u32,
    pub e2: u32,
    pub birth: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuralHole {
    pub birth: f64,
    pub death: Option<f64>,       // None => infinite persistence (unfilled cavity)
    pub persistence: f64,         // death - birth (or 1.0 - birth for infinite)
    pub loop_vertices: Vec<u32>,  // Minimal enclosing cycle [v0, v1, ..., vk]
    pub missing_chords: Vec<(u32, u32)>, // Non-adjacent loop pairs = bridge hypotheses
}

/// Sparse F_2 XOR on two strictly-sorted u32 slices (boundary column reduction).
fn xor_sorted(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Less => { out.push(a[i]); i += 1; }
            std::cmp::Ordering::Greater => { out.push(b[j]); j += 1; }
            std::cmp::Ordering::Equal => { i += 1; j += 1; } // 1 + 1 = 0 in F_2
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    out
}

pub fn persistent_structural_holes(
    num_vertices: usize,
    edges: &[FilteredEdge],        // Pre-sorted by (birth, u, v)
    triangles: &[FilteredTriangle],// Pre-sorted by (birth, e2, e1, e0); includes hyperedge interiors
    top_k: usize,
    max_loop_hops: usize,          // Default: 8
) -> (usize, Vec<StructuralHole>) {
    // 1. Pass 1 (β_0): Union-Find separates negative (tree) vs positive (cycle-creating) edges
    let mut uf: Vec<usize> = (0..num_vertices).collect();
    let mut is_positive_edge = vec![false; edges.len()];
    let mut components = num_vertices;
    for (ei, e) in edges.iter().enumerate() {
        let (ru, rv) = (uf_find(&mut uf, e.u as usize), uf_find(&mut uf, e.v as usize));
        if ru != rv {
            uf[ru.max(rv)] = ru.min(rv);
            components -= 1;
        } else {
            is_positive_edge[ei] = true; // Creator of a 1-cycle in H_1
        }
    }

    // 2. Pass 2 (β_1): Sparse F_2 column reduction over 2-simplices (triangles + hyperedge fillings)
    let mut pivot_to_col: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    let mut paired_death: Vec<Option<f64>> = vec![None; edges.len()];

    for tri in triangles {
        let mut col = vec![tri.e0, tri.e1, tri.e2];
        col.sort_unstable();
        while let Some(&low) = col.last() {
            if let Some(prev) = pivot_to_col.get(&low) {
                col = xor_sorted(&col, prev);
            } else {
                // Edge `low` is killed by `tri` at time `tri.birth`
                paired_death[low as usize] = Some(tri.birth);
                pivot_to_col.insert(low, col);
                break;
            }
        }
    }

    // 3. Collect non-trivial β_1 persistence intervals (persistence > 0, or infinite)
    let mut candidates: Vec<(usize, f64, Option<f64>)> = Vec::new();
    for (ei, &pos) in is_positive_edge.iter().enumerate() {
        if !pos { continue; }
        let birth = edges[ei].birth;
        let death = paired_death[ei];
        let pers = match death {
            Some(d) if d > birth + 1e-9 => d - birth,
            Some(_) => continue, // Zero-persistence instant triangle -> ignore!
            None => (1.0 - birth).max(1e-6) + 1.0, // Rank infinite holes highest
        };
        candidates.push((ei, pers, death));
    }
    candidates.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    // 4. Localize minimal enclosing cycles via hop-bounded BFS on G_{< ei} for top_k holes
    let mut holes = Vec::new();
    for (ei, pers, death) in candidates.into_iter().take(top_k) {
        let e = &edges[ei];
        if let Some(loop_verts) = shortest_path_before_edge(num_vertices, &edges[..ei], e.u, e.v, max_loop_hops) {
            if loop_verts.len() >= 4 {
                // Non-adjacent pairs inside the minimal loop are candidate missing chords
                let len = loop_verts.len();
                let mut missing_chords = Vec::new();
                for i in 0..len {
                    for j in (i + 2)..len {
                        if i == 0 && j == len - 1 { continue; }
                        missing_chords.push((loop_verts[i], loop_verts[j]));
                    }
                }
                holes.push(StructuralHole {
                    birth: e.birth,
                    death,
                    persistence: pers,
                    loop_vertices: loop_verts,
                    missing_chords,
                });
            }
        }
    }
    (components, holes)
}
```

### 4.5 Deterministic Sub-100ms Execution Budget `[?]`

Analytical complexity and single-thread release-build (`opt-level = 3, lto = true` as configured in `Cargo.toml` `[V]`) budget estimates on standard laptop hardware (to be empirically validated with `cargo bench` once implemented):

| Algorithm | Time Complexity | Memory Footprint | Small Vault ($10^2 V, 300 E$) `[?]` | Medium Vault ($2\text{k } V, 10\text{k } E$) `[?]` | Large Vault ($10\text{k } V, 50\text{k } E$) `[?]` |
|---|---|---|---|---|---|
| **Dual `HyperCsr` Build** | $O(\text{nnz}(H) \log \text{nnz})$ | $\sim 24\text{ B} \cdot \text{nnz}$ | `< 0.1 ms` | `~ 1.5 ms` | `~ 8 ms` |
| **`HO-PPR` (16 iters)** | $O(16 \cdot \text{nnz}(H))$ | $O(V + E)$ | `< 0.05 ms` | `~ 0.8 ms` | `~ 4 ms` |
| **$\mathbb{Z}_2$ Sheaf Holonomy (`H^1`)** | $O(E \log E + K \cdot L_{\max})$ | $O(V + E)$ | `< 0.05 ms` | `~ 1.0 ms` | `~ 5 ms` |
| **Tarski Interval Sheaf** | $O(R \cdot |C|)$ ($R \le 20$) | $O(V)$ | `< 0.05 ms` | `~ 0.5 ms` | `~ 2 ms` |
| **Matrix-Free CG Sheaf (64 iters)** | $O(64 \cdot E)$ | $5 \cdot 8 V$ bytes | `< 0.1 ms` | `~ 1.5 ms` | `~ 7 ms` |
| **0D/1D Persistence + Top-16 Cycles** | $O(E \log E + |T| \cdot \bar{w}_{\text{col}} + 16 \cdot E_{\text{loc}})$ | $O(E + |T|)$ | `< 0.2 ms` | `~ 4–8 ms` | `~ 25–45 ms` |
| **Total End-to-End Pipeline** | — | `< 15 MB` at 10k nodes | **`< 1 ms`** | **`~ 10–14 ms`** | **`~ 50–71 ms` (< 100 ms)** |

> **Hard Latency Safeguard (Cap Bounds):** On pathological dense vaults, enforce three deterministic circuit breakers: (1) hyperedge clique-filling cap $C_{\max} = 12$ (hyperedges with $> 12$ members participate in `HO-PPR` via bipartite incidence, NEVER expanded into triangles for TDA), (2) triangle enumeration cap $|T|_{\max} = 200{,}000$ (skipping hub vertices with degree $> 256$ during triangle enumeration), and (3) hop cap $L_{\max} = 8$ for minimal cycle localization.

---

## 5. Failure Modes & Anti-Bloat Warnings ("What NOT to Build")

Advanced applied topology attracts **mathematical cargo-culting** faster than almost any other subfield. Below are the **eight concrete traps** where hypergraphs, sheaves, and TDA become bloated, slow, or misleading—and the exact `open-onto v2.0` rule that prevents each one.

### Trap 1: "Sheaf-Washing" (Trivial Stalks & Identity Maps)
- **What goes wrong:** Writing a generic `CellularSheaf<V, E>` abstraction where every vertex stalk is $\mathbb{R}^1$ and every restriction map is the identity $1$. Mathematically, a constant sheaf has $L_{\mathcal{F}} = L_{\text{graph}}$ (ordinary graph Laplacian) and $H^1$ collapses to ordinary undirected cycles—zero new signal, pure code bloat.
- **Anti-Bloat Rule:** Only construct sheaf operators when **non-trivial restriction maps exist**: signed causal/stance polarity (`+1/-1`), `RegimeGuard` projection, unit/affine numeric interval conversions, or explicit `Conflict` negations.

### Trap 2: Clique Expansion of Hyperedges Before TDA or Retrieval
- **What goes wrong:** Converting a 40-entity hyperedge (e.g., a passage or summary table) into $\binom{40}{2} = 780$ binary edges and $\binom{40}{3} = 9{,}880$ triangles explodes memory, destroys `AllOf` conjunctive semantics, and saturates PageRank around noisy long paragraphs.
- **Anti-Bloat Rule:** Keep **bipartite incidence `HyperCsr`** as the sole representation for retrieval (`HO-PPR`). In TDA (`topo.rs`), cap hyperedge 2-simplex filling at $|e| \le C_{\max} = 12$, and treat oversized document-level hyperedges strictly as incidence stars (or coarse-granularity passage hyperedges as in **HGRAG**, `arXiv:2508.11247` `[V]`).

### Trap 3: Full Tensor Multilinear PageRank ($O(N^k)$) & Dense SVD / Eigensolvers
- **What goes wrong:** Implementing **Gleich, Lim & Yu (2015)** `[V]`'s literal 3rd/4th-order tensor contractions or dense $N \times N$ SVD to compute $\ker(L_{\mathcal{F}})$ blows past `< 100 ms` at $N \approx 800$ and forces heavy linear algebra dependencies (`nalgebra` / LAPACK / `faer`) with floating-point rank-threshold fragility.
- **Anti-Bloat Rule:** Use **incidence-push `HO-PPR`** ($O(\text{nnz}(H) \cdot T)$), **exact $\mathbb{Z}_2$ spanning-forest holonomy** ($O(E \log E)$), **Tarski lattice iteration** ($O(R \cdot |C|)$), and **matrix-free Jacobi-CG** (never form dense $L_{\mathcal{F}}$).

### Trap 4: Computing $\beta_2, \beta_3$ or Vietoris–Rips on Text Embeddings
- **What goes wrong:** Building Vietoris–Rips complexes on pairwise cosine distances of text embeddings and computing $\beta_2$ spherical cavities is $O(N^3\text{–}N^4)$, wildly sensitive to embedding drift, and impossible to translate into an actionable hypothesis (and minimal 2-cycles are provably NP-hard per **Dey, Hou & Mandal 2020** `[V]`).
- **Anti-Bloat Rule:** Restrict TDA strictly to **$\beta_0$ (epistemic silos) and $\beta_1$ (minimal-cycle structural holes)** over the **explicit evidence-weighted hypergraph filtration**. Zero embedding-space Vietoris–Rips complexes in `onto-core`.

### Trap 5: False-Positive Paradox Storms from Missing `RegimeGuard` Pullbacks
- **What goes wrong:** Running global signed-sheaf frustration detection across a multi-decade or multi-context vault flags legitimate regime shifts (*"pre-2020 vs. post-2022"*, *"in vitro vs. in vivo"*, *"US law vs. KR law"*) as critical paradoxes, causing alert fatigue and incentivizing users to delete nuanced exceptions.
- **Anti-Bloat Rule:** Every sheaf obstruction check **must** intersect `RegimeGuard` covers along the cycle first. Disjoint covers emit `ObstructionKind::RegimeBoundary` (`Info` / discovery signal), never `Critical` contradiction alerts!

### Trap 6: Neural Sheaf Diffusion / Learned Restriction Maps in `onto-core`
- **What goes wrong:** Adopting **Bodnar et al. (2022)** `[V]` or **Duta et al. (2023)** `[V]`'s neural-network-learned restriction maps introduces gradient training, GPU dependencies, stochasticity, and opaque matrix weights that cannot be audited against `ledger/events.jsonl` or explained to a human researcher.
- **Anti-Bloat Rule:** Keep `onto-core::sheaf` **100% algebraic and deterministic**. Follow the **Huntsman–Robinson (2024, `arXiv:2401.16713` `[V]`)** separation of concerns: if an LLM is used (via `onto-llm`), it only emits local proposals (`HyperLink`, `RegimeGuard`, `Check` entailment) into the human-gated inbox—never modifies sheaf weights behind the scenes.

### Trap 7: Exhaustive Simple-Cycle Enumeration in Dense Subgraphs
- **What goes wrong:** Enumerating all frustrated cycles or all $H_1$ loops grows exponentially ($2^k$) in dense subgraphs (already a known hazard handled via Tarjan SCCs in `causal.rs:247-350` `[V]`).
- **Anti-Bloat Rule:** Extract **only** fundamental spanning-forest frustrated cycles (at most $|E| - |V| + c$ chords, sorted by confidence) and **top-$K$ persistence-ranked minimal cycle witnesses** with strict hop cap $L_{\max} = 8$.

### Trap 8: Conflating Topological Holes ($\beta_1$) with Confirmed Missing Truths
- **What goes wrong:** Treating every $\beta_1$ structural hole as a guaranteed "undiscovered connection" leads to hallucinated bridges across genuinely incompatible concepts (negative space exists for valid reasons!).
- **Anti-Bloat Rule:** Every `StructuralHole` emitted into `onto-core::discover::Finding` is strictly tagged **`EpistemicTag::Spark` (`[⚡]`)** and generates an exploratory search/verification prompt—never auto-admitted into `Standing::Supported` without independent primary evidence (`onto check`).

---

## 6. Phased Integration Plan & Verification Gates for `open-onto v2.0`

To evolve `.` cleanly without breaking any existing v1.1 CLI, MCP, or 8-domain anti-bias E2E test (`crates/onto-cli/tests/eight_domains.rs` `[V]`):

| Phase | Target Files | Deliverable | Required Deterministic Verification Tests |
|---|---|---|---|
| **P1: Hypergraph Core & `HO-PPR`** | `model.rs`, `state.rs`, new `hyper.rs`, `retrieve.rs` | `Event::HyperLink`, `RegimeGuard`, dual `HyperCsr`, v1 `Link` auto-lift, submodular `ho_ppr` | (1) Mass conservation $|\sum p_v - 1| < 10^{-10}$ with gated conjunctive mass; (2) Conjunctive `AllOf` edge outranks partial match iff all premises seeded; (3) 100% replay parity on existing v1.1 ledgers. |
| **P2: Two-Tier Cellular Sheaf Engine** | new `sheaf.rs`, `verify.rs`, `causal.rs` | $\mathbb{Z}_2$ spanning-forest holonomy (`H^1`), `RegimeBoundary` vs `CohomologicalParadox`, Tarski interval sheaf over `units::Interval`, matrix-free CG harmonic extension | (1) Diamond DAG paradox ($A \xrightarrow{+} B \xrightarrow{+} D$ & $A \xrightarrow{+} C \xrightarrow{-} D$) detected as `CohomologicalParadox`; (2) Identical diamond with disjoint `valid_from/to` classified as `RegimeBoundary` (0 false paradoxes); (3) 3-claim circular interval contradiction ($[20,24] \cap [15,18] = \emptyset$) caught by Tarski fixed point with exact witness edge. |
| **P3: Exact 0D/1D TDA & `h-motif` Bisociation** | new `topo.rs`, `motif.rs`, `discover.rs` | Hyperedge-filled 2-skeleton filtration, clearing $\mathbb{F}_2$ $\beta_1$ persistence, bounded minimal-cycle witnesses, 3-hyperedge $h$-motif cross-domain resonance | (1) Single 4-ary hyperedge $\{A,B,C,D\}$ yields $\beta_1 = 0$ (filled interior, no fake hole); (2) Four independent binary links $A-B-C-D-A$ yield $\beta_1 = 1$ with exact minimal 4-cycle and chords $\{(A,C),(B,D)\}$; (3) Benchmark gate: `< 100 ms` total runtime on synthetic $10^4$-node, $5\times 10^4$-hyperedge sparse KG. |

---

## Summary of Key Design Invariants

1. **Higher-order relations stay higher-order:** Never clique-expand into flat 2D pairs; store role-annotated `HyperCsr` with `AllOf` / `AnyOf` / `AtLeast` / `Conditional` splitting semantics.
2. **Paradoxes are cohomological, contexts are covers:** Pairwise clashes, regime boundaries, and $H^1$ frustrated cycles are algebraically distinct objects; `RegimeGuard` intersection separates insight from noise.
3. **Lattices beat dense floats for epistemic integrity:** Ghrist & Riess's **Tarski Laplacian** turns `open-onto`'s existing `Interval` and `Standing` types into an exact, GPU-free cellular sheaf solver with built-in contradiction provenance.
4. **Holes must be witnessed, never mystified:** Cap TDA strictly at $\beta_0$ + hyperedge-filled $\beta_1$ with bounded minimal-cycle extraction, feeding concrete missing-chord `[⚡]` hypotheses directly into the existing `open-onto` exploration loop.
