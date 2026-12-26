# Research Track 14: Higher-Dimensional Multi-Scale, Stock-Flow, Causal & Counterfactual Engine for `open-onto v2.0`

> **Prepared for:** `open-onto v2.0` (`.`, `#![forbid(unsafe_code)]`, sync zero-bloat Rust workspace `onto-core` / `onto-ingest` / `onto-llm` / `onto-cli`)  
> **Date:** 2026-12-26  
> **Scope:** Primary literature synthesis and concrete zero-unsafe Rust architecture covering (1) Stock-Flow Consistent (SFC) modeling & conservation laws, (2) System Dynamics delays, feedback loops & phase shifts, (3) Pearl–Bareinboim Causal Hierarchy, transportability & counterfactual sensitivity, (4) Micro → Meso → Macro multi-scale coupling & aggregation traps, and (5) Value of Information (VOI / EVOI) & optimal discriminating test selection — bounded by explicit anti-overfitting and anti-fake-precision guardrails.  
> **Verification Legend:** `[V]` directly verified via `search_web` or direct workspace file inspection in this session; `[?]` explicit engineering heuristic, latency estimate, or default threshold proposed for empirical benchmarking.

---

## 0. Executive Synthesis & `open-onto` v1.1 → v2.0 Architectural Delta

Direct inspection of `onto-core` v1.1 (`[V]`: [lib.rs](crates/onto-core/src/lib.rs), [model.rs](crates/onto-core/src/model.rs), [units.rs](crates/onto-core/src/units.rs), [sim.rs](crates/onto-core/src/sim.rs), [causal.rs](crates/onto-core/src/causal.rs), [scenario.rs](crates/onto-core/src/scenario.rs), [crux.rs](crates/onto-core/src/crux.rs), [zoom.rs](crates/onto-core/src/zoom.rs)) confirms that v1.1 already ships a disciplined deterministic kernel: `#![forbid(unsafe_code)]`, SI + custom dimensional arithmetic with closed Moore intervals (`units.rs`), iterative shunting-yard formula evaluation with `VarGrade::{Measured, Cited, Assumed}` (`sim.rs`), iterative Tarjan SCC + signed feedback cycle enumeration (`causal.rs`), one-level TOML what-if overlays (`scenario.rs`), lexical `CruxCard` discrimination (`crux.rs`), and character-budgeted `macro`/`meso`/`micro` packing (`zoom.rs`).

However, five structural blind spots prevent v1.1 from catching the highest-cost analytical failures in macroeconomics, corporate finance/equities, engineering, and systems biology:

| Research Pillar | Verified v1.1 Baseline (`[V]`) | Structural Blind Spot | `open-onto v2.0` Deterministic Rust Primitive | Hard Anti-Overfitting Guard |
|---|---|---|---|---|
| **1. SFC & Conservation** | `units.rs` checks SI + custom `Dim`, Moore `Interval`, string `basis_warning`. | No **Stock vs. Flow vs. Intensive/Ratio** typing; no multi-sector accounting closure ($\sum F = 0$, $\Delta S = F_{\text{in}} - F_{\text{out}} + R$); misses denominator traps. | **`scale.rs` + `units.rs` `QuantityKind`**: typed stock/flow/ratio algebra, `SfcMatrix` Moore-interval conservation audit, Kronmal denominator-trap linter. | Refuse silent ratio averaging; zero-containment `0 ∈ [lo, hi]` interval closure instead of point rounding. |
| **2. Delays, Loops & Phase Shifts** | `causal.rs` finds `CycleKind::{Reinforcing, Balancing, Unsigned}`; `LinkAttr` has only `polarity` & `note`. | Zero **material/information delay** modeling; a delayed `Balancing` loop looks falsely stabilizing instead of oscillatory/bullwhip; no hysteresis/tipping check. | **`dynamics.rs` + `LinkAttrV2`**: typed `DelayAttr`, loop delay-mismatch & Nyquist phase-lag auditor, loop-dominance ambiguity & hysteresis-fold warnings. | Warn qualitatively unless dimensionless elasticity intervals are `Measured`/`Cited`; never invent ODE parameters. |
| **3. Causal Hierarchy & Counterfactuals** | `LinkFamily::Causes` untyped across observational vs interventional; `scenario.rs` runs 1 manual TOML override. | Confuses L1 correlation with L2 `do()` intervention; no backdoor/collider d-separation; no regime transportability; no multi-parameter flip boundaries. | **`dynamics.rs` Bayes-Ball + `manifold.rs` (`sim manifold`)**: PCH L1/L2/L3 tagging, d-separation/collider/ICP auditor, 2D/3D deterministic flip-manifold + Cinelli–Hazlett robustness margin. | **Contested-Corridor Rule**: overlapping Moore intervals emit `Contested`, never razor-sharp flip lines; `L1` links flagged on intervention sweeps. |
| **4. Multi-Scale Coupling** | `zoom.rs` packs text by character budget; `LinkFamily::PartOf` is not numerically audited. | Blind to **Simpson's paradox** mix-shifts, **ecological fallacy**, distributed flux control, Little's Law violations, USL contention, and fan-out tail explosion. | **`scale.rs` `RollupAudit`**: exact rate-vs-mix algebraic decomposition over `PartOf` trees, ecological-gap detector, Little/USL/MCA/Dean–Barroso coupling checks. | Require explicit denominator weights for intensive rollups; block micro extrapolation from macro claims without disaggregated evidence. |
| **5. VOI / EVOI Signpost Selection** | `crux.rs::diagnosticity()` uses lexical word symmetric difference + raw numeric difference. | Cannot rank which **single observation/signpost** maximizes entropy reduction or decision value across competing hypotheses (`H_A` vs `H_B` vs `H_C`). | **`manifold.rs` + `crux.rs` `evoi_rank()`**: interval EIG (Lindley), decision-weighted EVSI/EVPI (Howard/Raiffa), Chernoff flip-manifold separation per cost & lag. | **Coarse-Band Fallback**: uncalibrated priors use ordinal likelihood bands / Manski bounds, emitting `UNVERIFIED_PRIOR_WARNING` instead of fake dollar EVOI. |

**Core Thesis for v2.0:** Higher-dimensional modeling in `open-onto` must **expose where conclusions break** (conservation residuals, Simpson mix-shifts, delay-induced instability, collider bias, counterfactual flip corridors, and highest-leverage discriminating tests) within a `< 20 ms` `[?]` zero-unsafe Rust budget — **never** manufacture false precision out of qualitative or `Assumed` inputs.

---

## 1. Verified Primary-Source Registry

Every reference below was verified via `search_web` during this research session (`[V]`). Only identifiers directly confirmed in returned metadata are listed.

| Track | Short Cite | Verified Primary Title | Authors | Year / Venue | Verified Identifier / URL | Status |
|---|---|---|---|---|---|---|
| **1. SFC** | **Godley & Lavoie (2007/2012)** | *Monetary Economics: An Integrated Approach to Credit, Money, Income, Production and Wealth* | Wynne Godley, Marc Lavoie | 2007 (2nd ed. 2012) / Palgrave Macmillan | [DOI: 10.1057/9780230626546](https://doi.org/10.1057/9780230626546) | `[V]` |
| **1. SFC** | **Caverzasi & Godin (2015)** | *Post-Keynesian stock-flow-consistent modelling: a survey* | Eugenio Caverzasi, Antoine Godin | 2015 / *Cambridge Journal of Economics*, 39(1), 157–187 | [DOI: 10.1093/cje/beu021](https://doi.org/10.1093/cje/beu021) | `[V]` |
| **1. SFC** | **Nikiforos & Zezza (2017)** | *Stock-Flow Consistent Macroeconomic Models: A Survey* | Michalis Nikiforos, Gennaro Zezza | 2017 / *Journal of Economic Surveys*, 31(5), 1204–1239 | [DOI: 10.1111/joes.12221](https://doi.org/10.1111/joes.12221) | `[V]` |
| **1. Finance** | **Ohlson (1995)** | *Earnings, Book Values, and Dividends in Equity Valuation* | James A. Ohlson | 1995 / *Contemporary Accounting Research* | [DOI: 10.1111/j.1911-3846.1995.tb00461.x](https://doi.org/10.1111/j.1911-3846.1995.tb00461.x) | `[V]` |
| **1. Physics** | **Buckingham (1914)** | *On Physically Similar Systems; Illustrations of the Use of Dimensional Equations* | Edgar Buckingham | 1914 / *Physical Review*, 4, 345 | [DOI: 10.1103/PhysRev.4.345](https://doi.org/10.1103/PhysRev.4.345) | `[V]` |
| **1. Bounds** | **Moore (1966)** | *Interval Analysis* | Ramon E. Moore | 1966 / Prentice-Hall (Englewood Cliffs, NJ) | Monograph (*Prentice-Hall Series in Automatic Computation*) | `[V]` |
| **1. Ratios** | **Kronmal (1993)** | *Spurious Correlation and the Fallacy of the Ratio Standard Revisited* | Richard A. Kronmal | 1993 / *JRSS: Series A (Statistics in Society)* | [DOI: 10.2307/2983064](https://doi.org/10.2307/2983064) | `[V]` |
| **2. SD** | **Forrester (1961)** | *Industrial Dynamics* | Jay W. Forrester | 1961 / MIT Press | ISBN-13: `978-0262060004` | `[V]` |
| **2. SD** | **Sterman (1989)** | *Modeling Managerial Behavior: Misperceptions of Feedback in a Dynamic Decision Making Experiment* | John D. Sterman | 1989 / *Management Science*, 35(3), 321–339 | [DOI: 10.1287/mnsc.35.3.321](https://doi.org/10.1287/mnsc.35.3.321) | `[V]` |
| **2. SD** | **Sterman (2000)** | *Business Dynamics: Systems Thinking and Modeling for a Complex World* | John D. Sterman | 2000 / McGraw-Hill | ISBN-13: `978-0072311358` | `[V]` |
| **2. SD** | **Sterman (2001)** | *System Dynamics Modeling: Tools for Learning in a Complex World* | John D. Sterman | 2001 / *California Management Review*, 43(4) | [DOI: 10.2307/41166098](https://doi.org/10.2307/41166098) | `[V]` |
| **2. Loops** | **Richardson (1995)** | *Loop Polarity, Loop Dominance, and the Concept of Dominant Polarity* | George P. Richardson | 1995 / *System Dynamics Review*, 11(1), 67–88 | [DOI: 10.1002/sdr.4260110106](https://doi.org/10.1002/sdr.4260110106) | `[V]` |
| **2. Loops** | **Kampmann (2012)** | *Feedback loop gains and system behavior* | Christian E. Kampmann | 2012 / *System Dynamics Review*, 28(4) | [DOI: 10.1002/sdr.1483](https://doi.org/10.1002/sdr.1483) | `[V]` |
| **2. Shifts** | **Scheffer et al. (2009)** | *Early-warning signals for critical transitions* | Marten Scheffer et al. | 2009 / *Nature*, 461(7260), 53–59 | [DOI: 10.1038/nature08227](https://doi.org/10.1038/nature08227) | `[V]` |
| **3. Causal** | **Pearl (1995)** | *Causal diagrams for empirical research* | Judea Pearl | 1995 / *Biometrika*, 82(4), 669–688 | [DOI: 10.1093/biomet/82.4.669](https://doi.org/10.1093/biomet/82.4.669) | `[V]` |
| **3. Causal** | **Pearl (2009)** | *Causality: Models, Reasoning, and Inference* (2nd ed.) | Judea Pearl | 2009 / Cambridge University Press | [DOI: 10.1017/CBO9780511803161](https://doi.org/10.1017/CBO9780511803161) | `[V]` |
| **3. Causal** | **Pearl (2019)** | *The Seven Tools of Causal Inference, with Reflections on Machine Learning* | Judea Pearl | 2019 / *Communications of the ACM*, 62(3), 54–60 | [DOI: 10.1145/3241036](https://doi.org/10.1145/3241036) | `[V]` |
| **3. Causal** | **Bareinboim et al. (2022)** | *On Pearl's Hierarchy and the Foundations of Causal Inference* | Elias Bareinboim, Juan D. Correa, Duligur Ibeling, Thomas F. Icard | 2022 / *Probabilistic and Causal Inference* (ACM Books), 507–556 | [DOI: 10.1145/3501714.3501743](https://doi.org/10.1145/3501714.3501743) · [causalai.net](https://causalai.net/) | `[V]` |
| **3. Fusion** | **Bareinboim & Pearl (2016)** | *Causal inference and the data-fusion problem* | Elias Bareinboim, Judea Pearl | 2016 / *PNAS*, 113(27), 7345–7352 | [DOI: 10.1073/pnas.1510507113](https://doi.org/10.1073/pnas.1510507113) | `[V]` |
| **3. Collider** | **Elwert & Winship (2014)** | *Endogenous Selection Bias: The Problem of Conditioning on a Collider Variable* | Felix Elwert, Christopher Winship | 2014 / *Annual Review of Sociology*, 40, 31–53 | [DOI: 10.1146/annurev-soc-071913-043455](https://doi.org/10.1146/annurev-soc-071913-043455) | `[V]` |
| **3. Regime** | **Peters et al. (2016)** | *Causal inference by using invariant prediction: identification and confidence intervals* | Jonas Peters, Peter Bühlmann, Nicolai Meinshausen | 2016 / *JRSS: Series B*, 78(5), 947–1012 | [DOI: 10.1111/rssb.12167](https://doi.org/10.1111/rssb.12167) | `[V]` |
| **3. Sens.** | **Cinelli & Hazlett (2020)** | *Making Sense of Sensitivity: Extending Omitted Variable Bias* | Carlos Cinelli, Chad Hazlett | 2020 / *JRSS: Series B*, 82(1), 39–67 | [DOI: 10.1111/rssb.12348](https://doi.org/10.1111/rssb.12348) | `[V]` |
| **4. Scale** | **Robinson (1950)** | *Ecological Correlations and the Behavior of Individuals* | W. S. Robinson | 1950 / *American Sociological Review*, 15(3) | [DOI: 10.2307/2087176](https://doi.org/10.2307/2087176) | `[V]` |
| **4. Scale** | **Blyth (1972)** | *On Simpson's Paradox and the Sure-Thing Principle* | Colin R. Blyth | 1972 / *JASA*, 67(338), 364–366 | [DOI: 10.1080/01621459.1972.10482387](https://doi.org/10.1080/01621459.1972.10482387) | `[V]` |
| **4. Scale** | **Pearl (2014)** | *Comment: Understanding Simpson's Paradox* | Judea Pearl | 2014 / *The American Statistician*, 68(1), 8–13 | [DOI: 10.1080/00031305.2014.876829](https://doi.org/10.1080/00031305.2014.876829) | `[V]` |
| **4. Bio** | **Kacser & Burns (1973)** | *The Control of Flux* | Henrik Kacser, J. A. Burns | 1973 / *Symp. Soc. Exp. Biol.*, 27, 65–104 (1995 retro.) | PMID: `4148886` · [DOI: 10.1042/bst0230341](https://doi.org/10.1042/bst0230341) | `[V]` |
| **4. Bio** | **Fell (1992)** | *Metabolic control analysis: a survey of its theoretical and experimental development* | David A. Fell | 1992 / *Biochemical Journal*, 286(Pt 2), 313–330 | [DOI: 10.1042/bj2860313](https://doi.org/10.1042/bj2860313) | `[V]` |
| **4. Bio** | **Noble (2012)** | *A theory of biological relativity: no privileged level of causation* | Denis Noble | 2012 / *Interface Focus*, 2(1), 55–64 | [DOI: 10.1098/rsfs.2011.0067](https://doi.org/10.1098/rsfs.2011.0067) | `[V]` |
| **4. Systems** | **Little (1961)** | *A Proof for the Queuing Formula: $L = \lambda W$* | John D. C. Little | 1961 / *Operations Research*, 9(3), 383–387 | [DOI: 10.1287/opre.9.3.383](https://doi.org/10.1287/opre.9.3.383) | `[V]` |
| **4. Systems** | **Amdahl (1967)** | *Validity of the single processor approach to achieving large scale computing capabilities* | Gene M. Amdahl | 1967 / *AFIPS SJCC*, 483–485 | [DOI: 10.1145/1465482.1465560](https://doi.org/10.1145/1465482.1465560) | `[V]` |
| **4. Systems** | **Gunther (2008)** | *A General Theory of Computational Scalability Based on Rational Functions* | Neil J. Gunther | 2008 / *arXiv:0808.1431* [cs.PF] | [arXiv:0808.1431](https://arxiv.org/abs/0808.1431) · [DOI: 10.48550/arXiv.0808.1431](https://doi.org/10.48550/arXiv.0808.1431) | `[V]` |
| **4. Systems** | **Dean & Barroso (2013)** | *The Tail at Scale* | Jeffrey Dean, Luiz André Barroso | 2013 / *Communications of the ACM*, 56(2), 74–80 | [DOI: 10.1145/2408776.2408794](https://doi.org/10.1145/2408776.2408794) | `[V]` |
| **5. VOI** | **Lindley (1956)** | *On a Measure of the Information Provided by an Experiment* | Dennis V. Lindley | 1956 / *Annals of Mathematical Statistics* | [DOI: 10.1214/aoms/1177728069](https://doi.org/10.1214/aoms/1177728069) | `[V]` |
| **5. VOI** | **Chernoff (1959)** | *Sequential Design of Experiments* | Herman Chernoff | 1959 / *Annals of Mathematical Statistics* | [DOI: 10.1214/aoms/1177706205](https://doi.org/10.1214/aoms/1177706205) | `[V]` |
| **5. VOI** | **Raiffa & Schlaifer (1961)** | *Applied Statistical Decision Theory* | Howard Raiffa, Robert Schlaifer | 1961 / Harvard Univ. (Wiley Classics reissue) | ISBN-13: `978-0471383499` (orig. `0-87584-017-5`) | `[V]` |
| **5. VOI** | **Howard (1966)** | *Information Value Theory* | Ronald A. Howard | 1966 / *IEEE Trans. Systems Science & Cybernetics*, SSC-2(1), 22–26 | [DOI: 10.1109/TSSC.1966.300074](https://doi.org/10.1109/TSSC.1966.300074) | `[V]` |
| **5. VOI** | **Chaloner & Verdinelli (1995)** | *Bayesian Experimental Design: A Review* | Kathryn Chaloner, Isabella Verdinelli | 1995 / *Statistical Science* | [DOI: 10.1214/ss/1177009939](https://doi.org/10.1214/ss/1177009939) | `[V]` |
| **5. VOI** | **Claxton (1999)** | *The Irrelevance of Inference: A Decision-Making Approach to the Stochastic Evaluation of Health Care Technologies* | Karl Claxton | 1999 / *Journal of Health Economics*, 18(3), 341–364 | [DOI: 10.1016/s0167-6296(98)00039-3](https://doi.org/10.1016/s0167-6296(98)00039-3) | `[V]` |
| **5. VOI** | **Naghshvar & Javidi (2013)** | *Active Sequential Hypothesis Testing* | Mohammad Naghshvar, Tara Javidi | 2013 / *Annals of Statistics* | [DOI: 10.1214/13-AOS1144](https://doi.org/10.1214/13-AOS1144) | `[V]` |
| **5. VOI** | **Strong et al. (2014)** | *Estimating Multiparameter Partial Expected Value of Perfect Information from a Probabilistic Sensitivity Analysis Sample* | Mark Strong, Jeremy E. Oakley, Alan Brennan | 2014 / *Medical Decision Making* | [DOI: 10.1177/0272989X13505910](https://doi.org/10.1177/0272989X13505910) | `[V]` |
| **5. VOI** | **Rainforth et al. (2024)** | *Modern Bayesian Experimental Design* | Tom Rainforth, Adam Foster, Desi R. Ivanova, Freddie Bickford Smith | 2024 / *Statistical Science*, 39(1), 100–114 | [DOI: 10.1214/23-STS915](https://doi.org/10.1214/23-STS915) · [arXiv:2302.14545](https://arxiv.org/abs/2302.14545) | `[V]` |
| **Guard** | **Manski (1990)** | *Nonparametric Bounds on Treatment Effects* | Charles F. Manski | 1990 / *American Economic Review* | [JSTOR: 2006619](https://www.jstor.org/stable/2006619) | `[V]` |
| **Guard** | **Saltelli et al. (2010)** | *Variance based sensitivity analysis of model output* | Andrea Saltelli et al. | 2010 / *Computer Physics Communications* | [DOI: 10.1016/j.cpc.2009.09.018](https://doi.org/10.1016/j.cpc.2009.09.018) | `[V]` |
| **Guard** | **Saltelli (2019)** | *A short comment on statistical versus mathematical modelling* | Andrea Saltelli | 2019 / *Nature Communications* | [DOI: 10.1038/s41467-019-11865-8](https://doi.org/10.1038/s41467-019-11865-8) | `[V]` |

---

## 2. Pillar 1 — Stock-Flow Consistent (SFC) Modeling, Conservation Laws & Denominator Traps

### 2.1 Quadruple-Entry Macro Accounting (Godley & Lavoie 2007/2012; Caverzasi & Godin 2015; Nikiforos & Zezza 2017)

The foundational discipline of Stock-Flow Consistent (SFC) modeling is **closure without black holes**: every financial asset held by one sector is a liability of another, and every monetary flow out of one sector enters another. Formally, an SFC model specifies two coupled matrices across sectors $j \in \{1, \dots, M\}$ (Households, Firms, Banks, Government, Rest-of-World) and instrument/transaction rows $i \in \{1, \dots, R\}$:

1. **Balance-Sheet Matrix** $B(t) \in \mathbb{R}^{R \times M}$ (all entries are **Stocks**, measured at instant $t$):
   - Every financial-instrument row sums horizontally to zero: $\sum_{j=1}^{M} B_{i,j}(t) = 0$ (tangible real capital $K$ is the sole net-worth row with positive sum).
   - Every sector's net worth $V_j(t)$ equals its vertical asset-minus-liability sum.
2. **Transaction-Flow Matrix** $T(t_0, t_1) \in \mathbb{R}^{P \times M}$ (all entries are **Flows**, integrated over period $[t_0, t_1]$):
   - **Horizontal closure (budget & counterpart conservation):** $\sum_{j=1}^{M} T_{i,j} = 0$ for every transaction row $i$ (every expenditure is someone else's receipt).
   - **Vertical closure (sectoral budget constraint):** $\sum_{i=1}^{P} T_{i,j} = 0$ for every sector column $j$ (net lending/borrowing equals change in net financial assets).
3. **Stock-Flow Accumulation & Revaluation Identity** (linking $B$ and $T$):
   $$B_{i,j}(t_1) - B_{i,j}(t_0) = \sum_{k \in \text{in}(i,j)} F_k(t_0, t_1) - \sum_{m \in \text{out}(i,j)} F_m(t_0, t_1) + \text{CG}_{i,j}(t_0, t_1)$$
   where $\text{CG}_{i,j}$ captures holding/capital gains (price revaluations on equities, bonds, FX, or inventory write-downs). **Redundant-equation check:** By Walras-style accounting redundancy, if $M - 1$ balance constraints hold identically, the $M$-th equation is implied automatically — making the residual of the omitted $M$-th equation an exact **numerical checksum** for model bugs (Godley & Lavoie 2007/2012; Nikiforos & Zezza 2017).

### 2.2 Corporate Finance / Equities Clean-Surplus & Physical Conservation Analogues

The identical mathematical grammar governs **corporate valuation** and **physical/biological systems**:

- **Corporate Finance & Equity Analysis (Ohlson 1995):** Clean-surplus accounting enforces $B_t = B_{t-1} + NI_t - D_t$ (Book Equity stock change = Net Income flow minus Net Dividends/Buybacks flow, adjusted for OCI/revaluations). Equally critical are the cash/working-capital/PPE conservation links:
  - $\Delta \text{Cash}_t = \text{CFO}_t + \text{CFI}_t + \text{CFF}_t + \text{FX\_Reval}_t$
  - $\Delta \text{PP\&E}_t = \text{CapEx}_t - \text{Depreciation}_t - \text{Disposals}_t - \text{Impairments}_t$
  - **Equity-analyst failure mode:** Projecting 15% revenue growth while freezing Working Capital and setting $\text{CapEx} < \text{Depreciation}$ silently violates stock-flow conservation (depleting productive capacity while claiming accelerating output).
- **Engineering & Systems Biology Conservation (Buckingham 1914; Kacser & Burns 1973):** Mass balance ($\frac{dM}{dt} = \dot{m}_{\text{in}} - \dot{m}_{\text{out}} + r_{\text{gen}}$), energy balance ($\frac{dE}{dt} = \dot{Q} - \dot{W} + \sum \dot{m} h$), chemical stoichiometry ($\frac{d\mathbf{x}}{dt} = \mathbf{N}\mathbf{v}(\mathbf{x})$ where $\mathbf{N}$ is the stoichiometric matrix and left null-space vectors $\mathbf{c}^T \mathbf{N} = 0$ define conserved moiety pools), and network packet/request conservation (Little's Law $L = \lambda W$).
- **Dimensional Homogeneity (Buckingham 1914):** Every physically or economically meaningful equation $f(q_1, \dots, q_n) = 0$ must be dimensionally homogeneous and reducible to $n - k$ dimensionless $\Pi$-groups. `onto-core/src/units.rs` (`[V]`) enforces SI + custom `Dim` matching on `+`/`-`, but does **not** distinguish a **period-integrated quantity** (e.g., `USD` spent during Q3) from an **instantaneous stock** (`USD` on balance sheet on Sept 30) when both carry custom unit `USD` without `/quarter`!

### 2.3 Flow-vs-Stock and Ratio / Denominator Traps (Kronmal 1993)

Four recurrent category errors survive pure SI dimensional checks and must be first-class static traps in `open-onto v2.0`:

1. **Stock Summation Across Time (`STOCK_SUM_OVER_TIME`):** Adding Q1 inventory + Q2 inventory + Q3 inventory + Q4 inventory (or summing monthly active headcount or balance-sheet cash across 4 quarters) produces a meaningless hybrid of dimension $Q \cdot \text{count}$, whereas summing quarterly revenue (Flow) gives annual revenue.
2. **Flow/Stock Period & Timing Mismatch (`FLOW_STOCK_PERIOD_MISMATCH`):** Dividing a **quarterly flow** by an **ending stock** without annualization (or comparing annualized ROIC computed against beginning invested capital vs. ending invested capital during a rapid CapEx build-out), or comparing a **flow** (`$500M` annual capex) against a **stock** (`$500M` cash balance) as if they had the same temporal persistence.
3. **Numerator/Denominator Scope Parity Trap (`DENOMINATOR_SCOPE_MISMATCH`):** Computing Enterprise Value / Net Income (mixing firm-wide numerator available to debt+equity with equity-only denominator), or Market Cap / EBITDA, or comparing GAAP margin against Non-GAAP adjusted margin across peers.
4. **Kronmal's Fallacy of the Ratio Standard (`UNWEIGHTED_INTENSIVE_ROLLUP`):** Kronmal (1993) proved that regressing or correlating ratios $Y/Z$ against $X/Z$ (sharing a common denominator $Z$, such as per-capita GDP, per-share metrics, or per-employee ratios) induces spurious correlation even when $X, Y, Z$ are completely independent; similarly, averaging intensive ratios $\frac{1}{n}\sum (a_i/b_i)$ instead of weighting by denominator $\frac{\sum a_i}{\sum b_i}$ silently distorts aggregate rates whenever subgroup denominators $b_i$ differ.

---

## 3. Pillar 2 — System Dynamics Delays, Feedback Loops & Phase Shifts

### 3.1 Reinforcing vs. Balancing Loops & Accumulation (Forrester 1961; Sterman 2000, 2001)

In System Dynamics (Forrester 1961; Sterman 2000), every dynamic behavior arises from the interaction of **stocks** (accumulators that decouple inflows from outflows and create inertia/memory) and **feedback loops** classified by net loop polarity:

- **Reinforcing loop (`R`, positive net polarity — even number of `Inhibits` edges):** amplifies perturbations (exponential growth, compounding adoption, debt-deflation spiral, bank run).
- **Balancing loop (`B`, negative net polarity — odd number of `Inhibits` edges):** opposes perturbations and seeks a goal/equilibrium — **only when delays are short relative to adjustment time**.

### 3.2 Material Delays vs. Information Delays & Misperception of Feedback (Sterman 1989, 2000)

`onto-core` v1.1 (`causal.rs`) detects cycles and polarity (`[V]`), but treats all causal edges as **instantaneous**. Sterman (2000, Ch. 11) shows that **two fundamentally different delay types** govern real systems and obey different conservation laws:

1. **Material Delay (conserves physical/financial stock in transit):**
   - **Pipeline (discrete transport) delay** of lag $\tau$: $\text{Out}(t) = \text{In}(t - \tau)$, with in-transit stock $L(t) = \int_{t-\tau}^{t} \text{In}(u)\,du$. Example: semiconductor wafer fab build-out, ocean freight transit, capex construction-in-progress.
   - **$n$-th order Erlang (cascaded exponential) delay** with mean lag $\tau$: modeled as $n$ serial sub-stocks $S_1, \dots, S_n$, each with outflow $S_k / (\tau/n)$. For $n = 1$, impulse response is exponential; as $n \to \infty$, it converges to a pure pipeline delay. Crucially, **material conservation holds**: $\sum_{k=1}^{n} \frac{dS_k}{dt} = \text{In}(t) - \text{Out}(t)$.
2. **Information Delay (does NOT conserve material; updates beliefs/forecasts):**
   - **$n$-th order Exponential Smoothing (`SMOOTH_N`):** $\frac{d\hat{x}}{dt} = \frac{x(t) - \hat{x}(t)}{\tau_{\text{info}}}$. Example: quarterly earnings recognition lag, market perception of inflation, telemetry aggregation window.
   - **Critical distinction:** When a material flow changes abruptly, an **information delay** changes perception without storing physical inventory, whereas a **material delay** traps real units/dollars in the pipeline.
3. **Misperception of Feedback / Supply-Line Blindness (Sterman 1989):** In Sterman's landmark *Management Science* experiment (the Beer Distribution Game), decision-makers systematically underweighted the **supply line** (orders placed but not yet received) when ordering into a multi-stage material delay. The result is deterministic **bullwhip amplification** and persistent damped/explosive oscillation even under a single step change in final demand — purely from lead-time mismatch between decision cadence ($\Delta t_{\text{order}}$) and physical supply-line lag ($\tau_{\text{material}}$).

### 3.3 Loop Dominance Shifts & Phase-Lag Instability (Richardson 1995; Kampmann 2012)

Two mathematical insights directly govern `open-onto`'s v2.0 Loop Auditor:

1. **Phase-Lag Inversion of Balancing Loops:** A balancing loop (`B`) injects an inherent $180^\circ$ ($\pi$ rad) phase reversal from its negative polarity. When serial delays along the loop contribute an additional $180^\circ$ phase lag at frequency $\omega_c$ (for a pipeline delay $\tau$, $\omega_c = \pi / \tau$; for a 3rd-order Erlang chain, phase hits $-180^\circ$ at finite $\omega_c = \sqrt{3}\cdot (3/\tau)$), the balancing correction arrives **in phase** with the disturbance. If the loop's open-loop gain $|K(\omega_c)| \ge 1$, the "stabilizing" balancing loop becomes an **unstable oscillator**. Higher delay order $n \ge 3$ or pure pipeline lag dramatically lowers the gain threshold needed for oscillation.
2. **Loop Dominance Shifts (Richardson 1995; Kampmann 2012):** Real nonlinear systems (e.g., Bass diffusion, logistic growth, Minsky credit cycles) contain coupled `R` and `B` loops sharing state nodes. Static cycle sign alone cannot determine system behavior because **dominant polarity** ($\text{sgn}(\ddot{x}/\dot{x})$ in Richardson 1995; independent loop-set gain contribution to dominant eigenvalues in Kampmann 2012) flips endogenously as stocks approach saturation or capacity limits. Therefore, any state node participating in **both** a `Reinforcing` and a `Balancing` cycle must be audited as a **Loop-Dominance Competition Node**, not labeled statically as "growth" or "mean-reverting."

### 3.4 Tipping Points, Critical Slowing Down & Hysteresis (Scheffer et al. 2009)

Scheffer et al. (2009) established that nonlinear systems with strong reinforcing feedback coupled to a finite threshold exhibit **fold (saddle-node) bifurcations**:

- **Hysteresis (Path-Dependent Irreversibility):** Once a slow control parameter $p$ crosses critical threshold $p_{\text{crit}}^{+}$, the state jumps abruptly from basin $A$ to basin $B$. Reversing $p$ back below $p_{\text{crit}}^{+}$ does **not** restore basin $A$; $p$ must be driven far lower to $p_{\text{crit}}^{-} < p_{\text{crit}}^{+}$ to recover. Examples: liquidity-spiral bank runs, ecosystem eutrophication, SaaS/marketplace two-sided network unraveling, cascading microservice retry storms.
- **Early-Warning Signals (Critical Slowing Down):** Approaching a fold bifurcation, the local recovery rate of the balancing loop approaches zero ($\lambda_{\max} \to 0^-$), causing recovery time from small shocks, lag-1 autocorrelation $\text{AR}(1)$, and variance to rise sharply. In `open-onto v2.0`, `sim manifold` can detect hysteresis deterministically by running **forward and backward parameter sweeps** along the control axis and checking whether the terminal equilibrium differs (`HysteresisLoopDetected`).

---

## 4. Pillar 3 — Causal Hierarchy, SCMs, Transportability & Counterfactual Sensitivity

### 4.1 Pearl's Causal Hierarchy (PCH) & the Causal Hierarchy Theorem (Pearl 1995, 2009, 2019; Bareinboim et al. 2022)

Bareinboim, Correa, Ibeling, & Icard (2022) formalize Judea Pearl's three-layer Causal Hierarchy (PCH) over a Structural Causal Model $\mathcal{M} = \langle \mathbf{U}, \mathbf{V}, \mathcal{F}, P(\mathbf{U}) \rangle$ (exogenous variables $\mathbf{U}$, endogenous variables $\mathbf{V}$, deterministic structural equations $V_i \leftarrow f_i(\mathbf{pa}_i, U_i)$, exogenous distribution $P(\mathbf{U})$):

| Layer | Formal Query | Epistemic Operation | What Data Alone Can Answer |
|---|---|---|---|
| **$\mathcal{L}_1$ (Associational)** | $P(\mathbf{y} \mid \mathbf{x})$ | *Seeing* (conditioning / passive observation) | Observational correlations, time-series co-movement, cross-sectional regressions. |
| **$\mathcal{L}_2$ (Interventional)** | $P(\mathbf{y} \mid \text{do}(\mathbf{x}))$ | *Doing* (graph mutilation replacing $f_X$ with constant $x$) | Randomized experiments (RCTs), A/B tests, or $\mathcal{L}_1$ data **plus** verified graphical identification assumptions. |
| **$\mathcal{L}_3$ (Counterfactual)** | $P(\mathbf{y}_{\mathbf{x}} \mid \mathbf{x}', \mathbf{y}')$ | *Imagining* (Abduction $P(\mathbf{U}|\mathbf{x}',\mathbf{y}')$ → Action $\text{do}(\mathbf{x})$ → Prediction) | Requires structural functional form (or sharp monotonicity/bounds) beyond $\mathcal{L}_2$ distributions alone. |

**Causal Hierarchy Theorem (CHT; Bareinboim et al. 2022):** Across the space of SCMs compatible with a given $\mathcal{L}_1$ distribution, the subset where an $\mathcal{L}_2$ interventional query is uniquely determined from $\mathcal{L}_1$ alone has **Lebesgue measure zero** (and similarly $\mathcal{L}_3$ from $\mathcal{L}_2$). **Architectural consequence for `open-onto v2.0`:** An engine MUST NEVER silently execute an interventional `do(X)` simulation or counterfactual `sim manifold` flip over edges supported only by $\mathcal{L}_1$ observational statements without explicitly flagging an `L1_TO_L2_LEAP` assumption boundary!

### 4.2 Graphical Identifiability, Confounders & Collider Bias (Pearl 1995, 2009; Elwert & Winship 2014)

In any causal DAG $G$ induced by `LinkFamily::Causes` edges:
- **d-Separation & Backdoor Criterion (Pearl 1995, 2009):** A path between $X$ and $Y$ is *blocked* by conditioning set $\mathbf{Z}$ iff it contains (a) a chain $A \to M \to B$ or fork $A \leftarrow C \to B$ with $M, C \in \mathbf{Z}$, or (b) a **collider** $A \to K \leftarrow B$ such that neither $K$ nor any descendant of $K$ is in $\mathbf{Z}$. A set $\mathbf{Z}$ satisfies the Backdoor Criterion for $(X, Y)$ if no node in $\mathbf{Z}$ is a descendant of $X$ and $\mathbf{Z}$ blocks every backdoor path from $X$ to $Y$ (paths entering $X$ via an incoming arrow).
- **Collider Stratification / Endogenous Selection Bias (Elwert & Winship 2014):** Conditioning on a common effect $K$ (or selecting a sample based on survival, funding, IPO status, hospital admission, or top-decile performance — *survivorship bias* is collider conditioning!) **opens** a spurious path between independent causes $A$ and $B$, frequently reversing the true sign of the effect.
- **Mediator Overcontrol:** Conditioning on a post-treatment mediator $M$ ($X \to M \to Y$) blocks part or all of the causal effect of $X$ on $Y$ (and opens collider bias if $M$ and $Y$ share an unmeasured confounder).

### 4.3 Transportability & Regime-Conditional Causality (Bareinboim & Pearl 2016; Peters et al. 2016)

Even a gold-standard $\mathcal{L}_2$ RCT or verified causal link in environment $\pi$ (e.g., ZIRP 2010–2021 equities, US SaaS market, healthy mice) does not automatically hold in target environment $\pi^*$ (e.g., 5% rate regime, Korean B2B market, human clinical cohort):

1. **Selection Diagrams & Transportability (Bareinboim & Pearl 2016):** Augment the causal DAG with selection-mechanism nodes $S_i \to V_i$ denoting every structural mechanism or population distribution that differs between source $\pi$ and target $\pi^*$. An interventional effect $P^*(y \mid \text{do}(x))$ is transportable iff $do$-calculus can separate $Y$ from all $S$-nodes in the mutilated graph (yielding exact reweighting formulas when transportable, or an explicit **non-transportable** proof when an $S$-node directly hits a causal mechanism on the $X \to Y$ pathway).
2. **Invariant Causal Prediction (ICP; Peters, Bühlmann, & Meinshausen 2016):** Direct causal parents of $Y$ exhibit an **invariant conditional distribution** $P^e(Y \mid X_{\text{pa}(Y)})$ across multiple environments/regimes $e \in \mathcal{E}$ (as long as interventions do not directly target $Y$), whereas spurious non-causal predictors shift across regimes. In `open-onto v2.0`, tagging edges and claims with `regime_scope` lets the auditor flag when a causal chain stitches together edges measured in incompatible regimes without invariance support (`REGIME_TRANSPORT_GAP`).

### 4.4 Counterfactual & Omitted-Variable Sensitivity (Cinelli & Hazlett 2020; Manski 1990)

Rather than asserting zero unmeasured confounding (unrealistic) or throwing hands up (useless), Cinelli & Hazlett (2020) formalize **quantitative sensitivity analysis** via the **Robustness Value ($RV_q$)** — the minimum partial $R^2$ strength an unobserved confounder $Z$ would need to explain *both* treatment $X$ and outcome $Y$ to reduce the estimated effect by fraction $q$ (e.g., $q = 1$ flips the effect to zero):
$$RV_{q=1} = \frac{1}{2}\left(\sqrt{f^4 + 4 f^2} - f^2\right), \quad f = \left|\frac{R_{Y \sim X \mid \mathbf{W}}}{\sqrt{1 - R^2_{Y \sim X \mid \mathbf{W}}}}\right|$$
Combined with Manski (1990) nonparametric worst-case bounds (bounding unobserved counterfactuals strictly by their feasible domain $[y_{\min}, y_{\max}]$ without unverified parametric assumptions), this directly inspires `open-onto v2.0`'s **`sim manifold` Robustness Margin**: reporting the **exact normalized parameter distance** from the current baseline to the nearest hypothesis-flip boundary!

---

## 5. Pillar 4 — Multi-Scale Coupling (Micro → Meso → Macro)

Real reasoning continuously jumps across scales (`Micro` component/firm/enzyme/node → `Meso` subsystem/sector/pathway/service → `Macro` economy/portfolio/organism/cluster). Four rigorous cross-domain laws govern when upward/downward scale translation fails:

### 5.1 Ecological Fallacy & Simpson's Paradox (Robinson 1950; Blyth 1972; Pearl 2014)

- **Ecological Fallacy (Robinson 1950):** Aggregate group-level correlations ($r_{\text{macro}}$) can diverge arbitrarily — including reversing sign — from individual-level correlations ($r_{\text{micro}}$). Projecting a macro relationship onto a micro entity (e.g., "sector margin rose 3%, so Firm X's unit margin rose") is invalid without micro-level evidence.
- **Simpson's Paradox & Causal Resolution (Blyth 1972; Pearl 2014):** For an intensive aggregate metric $R^{(t)} = \sum_{i=1}^{k} w_i^{(t)} r_i^{(t)}$ (where $\sum_i w_i^{(t)} = 1$, $w_i^{(t)} = D_i^{(t)} / \sum_j D_j^{(t)}$ is subgroup $i$'s denominator share at state/time $t$), the exact discrete change $\Delta R = R^{(1)} - R^{(0)}$ decomposes algebraically with zero residual into **pure micro rate effect** plus **meso/macro mix-shift effect**:
  $$\Delta R = \underbrace{\sum_{i=1}^{k} \frac{w_i^{(0)} + w_i^{(1)}}{2}\left(r_i^{(1)} - r_i^{(0)}\right)}_{\text{Rate Effect } (\Delta_{\text{rate}})} + \underbrace{\sum_{i=1}^{k} \frac{r_i^{(0)} + r_i^{(1)}}{2}\left(w_i^{(1)} - w_i^{(0)}\right)}_{\text{Mix-Shift Effect } (\Delta_{\text{mix}})}$$
  Whenever every subgroup moves in one direction ($\text{sgn}(r_i^{(1)} - r_i^{(0)}) = s$ for all $i$) while the aggregate reverses ($\text{sgn}(\Delta R) = -s$), $|\Delta_{\text{mix}}| > |\Delta_{\text{rate}}|$ proves a **Simpson Reversal** driven by denominator reallocation. As Pearl (2014) proves, deciding whether to act on disaggregated $r_i$ or aggregate $R$ is **never** a statistical choice — it depends strictly on the causal DAG (whether the stratification variable $Z$ is a **confounder** to adjust for or a **mediator** downstream of the decision!).

### 5.2 Systems Biology — Distributed Flux Control & Downward Causation (Kacser & Burns 1973; Fell 1992; Noble 2012)

- **Metabolic Control Analysis (Kacser & Burns 1973; Fell 1992):** Traditional intuition seeks a single "rate-limiting step" ($C_k^J = 1$, all others $0$). Kacser & Burns proved the **Flux Control Summation Theorem**:
  $$C_i^J = \frac{\partial \ln J}{\partial \ln E_i}, \qquad \sum_{i=1}^{n} C_i^J = 1$$
  In real coupled pathways (biochemical, manufacturing, or organizational), flux control is **distributed** across steps and shifts dynamically when any single enzyme/bottleneck is elevated (improving step $i$ lowers $C_i^J$ and transfers control to downstream steps!). Thus, linear extrapolation of a single local bottleneck improvement overstates macro throughput gain.
- **Biological Relativity / Circular Multi-Scale Causation (Noble 2012):** There is **no privileged level of causation** (neither pure bottom-up reductionism nor pure top-down holism). Macro/meso boundary conditions (e.g., cell membrane voltage, market credit-spread regime, cluster CPU quota) act as **downward constraints** on micro differential equations while micro fluxes integrate upward to modify those very boundary conditions.

### 5.3 Distributed Systems Engineering — Little's Law, Contention & Tail Amplification (Little 1961; Amdahl 1967; Gunther 2008; Dean & Barroso 2013)

Three exact deterministic scaling laws expose naive linear micro-to-macro extrapolation in engineering systems:

1. **Little's Law (Little 1961):** In any stationary queueing system, average concurrency/WIP stock $L$, average arrival throughput flow $\lambda$, and mean sojourn latency $W$ obey $L = \lambda W$ regardless of arrival/service distributions. Any specification claiming $L$, $\lambda$, and $W$ whose Moore intervals fail $L \cap (\lambda \cdot W) \neq \emptyset$ is mathematically inconsistent.
2. **Amdahl's Law (1967) & Universal Scalability Law (Gunther 2008):** Adding $N$ parallel micro workers does not scale throughput linearly. With serial contention fraction $\alpha \in [0, 1]$ and pairwise coherency/synchronization penalty $\beta \ge 0$, macro relative capacity is:
   $$C(N) = \frac{N}{1 + \alpha(N - 1) + \beta N(N - 1)}$$
   When $\beta > 0$, throughput hits a peak at $N^* = \sqrt{\frac{1 - \alpha}{\beta}}$ and then **degrades retrogradely** ($C'(N) < 0$ for $N > N^*$) — a classic micro-to-macro sign flip!
3. **Tail-at-Scale Fan-Out Amplification (Dean & Barroso 2013):** If a macro request fans out to $N$ independent micro leaf services, each with tail-latency exceedance probability $p$ (e.g., $p = 0.01$ at p99), the probability that the macro response hits the tail is:
   $$P_{\text{macro, slow}} = 1 - (1 - p)^N$$
   At $p = 0.01$ and $N = 100$ leaves, $P_{\text{macro, slow}} = 1 - 0.99^{100} \approx 63.4\%$! Summing or averaging micro median latencies completely misses macro p99 collapse.

### 5.4 Macro-to-Micro Equity Analysis Synthesis

In equity & macro analysis, Pillars 1–4 intersect directly:
- **Mix-shift disguise:** Consolidated gross margin rises 150 bps even as every business unit's margin falls 50 bps because higher-margin software grew from 30% to 45% of revenue (exact Simpson decomposition catches this immediately).
- **Rate-regime downward causation (Noble 2012 / Peters et al. 2016):** Micro unit-economics LTV/CAC models calibrated under 0% WACC fail non-linearly when macro funding spreads cross refinancing thresholds (fold bifurcation + transportability break).
- **Supply-line / CapEx lag mismatch (Sterman 1989):** Datacenter/fab/commodity CapEx has 18–36 month material pipeline delays while equity consensus extrapolates 1-quarter spot price flows — creating structural overbuild cycles.

---

## 6. Pillar 5 — Value of Information (VOI / EVOI) & Optimal Discriminating Test Selection

Once `sim manifold` identifies the competing hypotheses $\{H_1, \dots, H_K\}$ and their nearest flip boundaries, the decisive practical question is: **which single cheap, fast observation or experiment (signpost $O_j$) should we run next?**

### 6.1 Expected Information Gain (Lindley 1956; Chaloner & Verdinelli 1995; Rainforth et al. 2024)

Lindley (1956) defined the pure epistemic value of an experiment/observation $O$ with outcome space $\mathcal{Y}$ as the **Expected Information Gain (EIG)** — equivalently the mutual information $I(H; Y \mid O)$ or expected reduction in Shannon entropy between prior $P(H)$ and posterior $P(H \mid y)$:
$$\text{EIG}(O) = H(P(H)) - \mathbb{E}_{y \sim P(Y \mid O)}\big[H(P(H \mid y))\big] = \sum_{y \in \mathcal{Y}} P(y \mid O) \sum_{k=1}^{K} P(H_k \mid y) \log_2 \frac{P(H_k \mid y)}{P(H_k)}$$
Rainforth et al. (2024) synthesize modern Bayesian Experimental Design (BED), highlighting that EIG naturally favors **discriminating observables** where $P(y \mid H_a)$ and $P(y \mid H_b)$ have minimal overlap, and equals $0$ whenever $P(y \mid H_k)$ is identical across hypotheses (formalizing the heuristic comment already in `onto-core/src/crux.rs:31` `[V]`!).

### 6.2 Decision-Theoretic VOI: EVPI & EVSI (Raiffa & Schlaifer 1961; Howard 1966; Claxton 1999; Strong et al. 2014)

Howard (1966) and Raiffa & Schlaifer (1961) proved a crucial distinction: **high entropy reduction is worthless if it never changes the optimal decision.** Let $a \in \mathcal{A}$ be the available actions with payoff $U(a, H_k)$:
- **Expected Value of Perfect Information (EVPI):**
  $$\text{EVPI} = \mathbb{E}_{H}\Big[\max_{a \in \mathcal{A}} U(a, H)\Big] - \max_{a \in \mathcal{A}} \mathbb{E}_{H}[U(a, H)]$$
  EVPI is the hard upper bound on what any research or test is worth. If $\text{EVPI} = 0$, the optimal action is dominant across all plausible hypotheses — stop gathering data and act! (Claxton 1999: arbitrary statistical significance thresholds like $p < 0.05$ are irrelevant when decision payoff dominates.)
- **Expected Value of Sample Information (EVSI)** for imperfect noisy signpost $O_j$ with likelihood table $P(y \mid H_k, O_j)$ and acquisition cost $c_j$:
  $$\text{EVSI}(O_j) = \sum_{y \in \mathcal{Y}} P(y \mid O_j) \max_{a \in \mathcal{A}} \mathbb{E}_{H \mid y}[U(a, H)] - \max_{a \in \mathcal{A}} \mathbb{E}_{H}[U(a, H)]$$
  Net Gain: $\text{ENBS}(O_j) = \text{EVSI}(O_j) - c_j$. Strong, Oakley, & Brennan (2014) further show how **partial EVPI** identifies which *subset* of uncertain parameters (directly corresponding to the axes of `sim manifold`!) drives decision regret.

### 6.3 Active Sequential Hypothesis Discrimination (Chernoff 1959; Naghshvar & Javidi 2013)

When payoffs are not yet monetized (pure scientific/investigative sensemaking), Chernoff (1959) and Naghshvar & Javidi (2013) show that asymptotically optimal sequential test selection picks the experiment $O_j$ maximizing the **worst-case Kullback–Leibler separation** between the leading hypothesis $H^*$ and its closest rival $H' \neq H^*$:
$$D_{\text{Chernoff}}(O_j \mid H^*) = \min_{H' \neq H^*} D_{\text{KL}}\big(P(Y \mid H^*, O_j) \;\|\; P(Y \mid H', O_j)\big)$$
In `open-onto v2.0`, pairing **Chernoff worst-case separation** with **interval EIG** and **cost/lead-time normalization** (`score / (cost_weight * lead_time)`) ranks the exact single signpost that splits the nearest flip-manifold boundary fastest — without requiring monetized utilities when none exist!

---

## 7. Concrete Deterministic Zero-Unsafe Rust Architecture for `open-onto v2.0`

### 7.1 Workspace Integration Principles (Grounded in `onto-core` v1.1 `[V]`)

All v2.0 primitives obey `onto-core`'s invariants:
1. `#![forbid(unsafe_code)]`, **zero new external crates** (uses only `std::collections::{BTreeMap, BTreeSet, VecDeque}`, `serde`, `thiserror`, `toml` already in [Cargo.toml](crates/onto-core/Cargo.toml) `[V]`).
2. **Strict determinism:** `BTreeMap`/`BTreeSet` everywhere; no RNG, no Monte Carlo sampling, no non-deterministic hash iteration, explicit total ordering on floats via `f64::total_cmp`.
3. **Append-only backwards compatibility:** New fields on `LinkAttr`, `Formula`, or new `Event` variants use `#[serde(default)]`, so existing v1.1 `ledger/events.jsonl` files fold cleanly without migration breakage.
4. **Hard compute budgets (`< 20 ms` local sync execution `[?]`):** Bounded graph sizes, capped grid sizes (`<= 41x41` 2D, `<= 17x17x17` 3D), capped simulation horizons (`<= 500` steps), iterative graph traversals (matching `causal.rs`'s iterative Tarjan style `[V]`).

---

### 7.2 Primitive (a): Multi-Scale Rollup & Ecological/Denominator Trap Detector

**Module:** `crates/onto-core/src/scale.rs` (extending `units.rs` with `QuantityKind`).

#### Data Model & Typed Stock/Flow/Intensive Semantics

```rust
use crate::model::{EntityId, StatementId};
use crate::units::{Interval, Quantity, Unit, UnitError};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Distinguishes point-in-time accumulators, period-integrated flows,
/// and non-additive ratios/intensives (Godley & Lavoie 2007; Kronmal 1993).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum QuantityKind {
    /// Instantaneous state S(t): additive across disjoint sub-entities at same `at`,
    /// NEVER additive across time windows.
    Stock { at: String },
    /// Period-integrated flow F(t0..t1): additive across disjoint sub-entities AND
    /// contiguous time windows; has window duration in seconds for normalization.
    Flow { window_start: String, window_end: String, period_secs: u64 },
    /// Intensive ratio N / D (margin, ROE, p99 latency, defect rate):
    /// NEVER directly additive or unweighted-averageable across sub-entities.
    Intensive {
        numerator_kind: Box<QuantityKind>,
        denominator_basis: String, // e.g. "revenue_usd", "invested_capital_avg", "requests"
        denominator_unit: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TypedMeasure {
    pub entity: EntityId,
    pub metric: String,
    pub qty: Quantity,
    pub kind: QuantityKind,
    /// Optional denominator weight for Intensive rollups (must be Stock or Flow > 0).
    pub denominator: Option<Quantity>,
    pub statement: Option<StatementId>,
}

/// Quadruple-entry Godley-Lavoie SFC conservation check using Moore intervals.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SfcFlowEntry {
    pub row_label: String,       // e.g., "CapEx", "Wages", "Interest", "MassFlux_A"
    pub sector: String,          // e.g., "Households", "Firms", "Banks", "Reactor_1"
    pub amount: Quantity,        // signed flow (+inflow, -outflow)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockFlowBridge {
    pub entity: String,
    pub stock_name: String,
    pub stock_t0: Quantity,
    pub stock_t1: Quantity,
    pub inflows: Vec<Quantity>,
    pub outflows: Vec<Quantity>,
    pub revaluation: Option<Quantity>, // holding gains / FX / write-downs
}

#[derive(Debug, Clone, Serialize)]
pub enum ConservationViolation {
    HorizontalRowOpen { row: String, residual: Interval, unit: String },
    VerticalSectorOpen { sector: String, residual: Interval, unit: String },
    StockFlowBridgeBroken {
        entity: String,
        stock: String,
        observed_delta: Interval,
        implied_delta: Interval,
        residual: Interval,
    },
    DimensionMismatch { context: String, error: String },
}
```

#### Deterministic SFC Closure + Multi-Scale Rollup & Trap Algorithms

```rust
/// Checks row-sum = 0, column-sum = 0, and Delta S = Inflows - Outflows + Reval
/// using closed Moore intervals: passes iff 0.0 is contained in the residual interval.
pub fn audit_conservation(
    flows: &[SfcFlowEntry],
    bridges: &[StockFlowBridge],
) -> Vec<ConservationViolation> {
    let mut violations = Vec::new();
    let mut by_row: BTreeMap<&str, Vec<&Quantity>> = BTreeMap::new();
    let mut by_sector: BTreeMap<&str, Vec<&Quantity>> = BTreeMap::new();
    for e in flows {
        by_row.entry(&e.row_label).or_default().push(&e.amount);
        by_sector.entry(&e.sector).or_default().push(&e.amount);
    }

    let sum_qs = |qs: &[&Quantity]| -> Result<Quantity, UnitError> {
        let mut acc = qs[0].clone();
        for q in &qs[1..] {
            acc = acc.calculate('+', q)?;
        }
        Ok(acc)
    };

    for (row, qs) in by_row {
        match sum_qs(&qs) {
            Ok(sum) if !(sum.v.lo <= 0.0 && sum.v.hi >= 0.0) => {
                violations.push(ConservationViolation::HorizontalRowOpen {
                    row: row.into(),
                    residual: sum.v,
                    unit: format!("{:?}", sum.unit.dim),
                });
            }
            Err(e) => violations.push(ConservationViolation::DimensionMismatch {
                context: format!("row:{row}"),
                error: e.to_string(),
            }),
            _ => {}
        }
    }

    for (sector, qs) in by_sector {
        match sum_qs(&qs) {
            Ok(sum) if !(sum.v.lo <= 0.0 && sum.v.hi >= 0.0) => {
                violations.push(ConservationViolation::VerticalSectorOpen {
                    sector: sector.into(),
                    residual: sum.v,
                    unit: format!("{:?}", sum.unit.dim),
                });
            }
            Err(e) => violations.push(ConservationViolation::DimensionMismatch {
                context: format!("sector:{sector}"),
                error: e.to_string(),
            }),
            _ => {}
        }
    }

    for b in bridges {
        let step = (|| -> Result<(Interval, Interval, Interval), UnitError> {
            let obs = b.stock_t1.calculate('-', &b.stock_t0)?;
            let mut net = Quantity {
                v: Interval::new(0.0, 0.0)?,
                unit: b.stock_t0.unit.clone(),
            };
            for q in &b.inflows {
                net = net.calculate('+', q)?;
            }
            for q in &b.outflows {
                net = net.calculate('-', q)?;
            }
            if let Some(rev) = &b.revaluation {
                net = net.calculate('+', rev)?;
            }
            let res = obs.calculate('-', &net)?;
            Ok((obs.v, net.v, res.v))
        })();
        match step {
            Ok((obs, imp, res)) if !(res.lo <= 0.0 && res.hi >= 0.0) => {
                violations.push(ConservationViolation::StockFlowBridgeBroken {
                    entity: b.entity.clone(),
                    stock: b.stock_name.clone(),
                    observed_delta: obs,
                    implied_delta: imp,
                    residual: res,
                });
            }
            Err(e) => violations.push(ConservationViolation::DimensionMismatch {
                context: format!("bridge:{}.{}", b.entity, b.stock_name),
                error: e.to_string(),
            }),
            _ => {}
        }
    }
    violations
}

/// Exact Rate-vs-Mix decomposition detecting Simpson's Paradox across PartOf subgroups.
#[derive(Debug, Clone, Serialize)]
pub struct SimpsonAudit {
    pub macro_t0: f64,
    pub macro_t1: f64,
    pub macro_delta: f64,
    pub rate_effect: f64,
    pub mix_effect: f64,
    pub reversal_detected: bool,
    pub subgroup_uniform_sign: Option<i8>, // Some(+1) or Some(-1) if all subgroups share sign
}

pub struct SubgroupPeriod {
    pub id: EntityId,
    pub rate_t0: f64,
    pub denom_t0: f64,
    pub rate_t1: f64,
    pub denom_t1: f64,
}

pub fn audit_simpson_mix_shift(groups: &[SubgroupPeriod]) -> Result<SimpsonAudit, &'static str> {
    if groups.len() < 2 {
        return Err("need at least 2 subgroups");
    }
    let d0: f64 = groups.iter().map(|g| g.denom_t0).sum();
    let d1: f64 = groups.iter().map(|g| g.denom_t1).sum();
    if !(d0 > 0.0 && d1 > 0.0 && d0.is_finite() && d1.is_finite()) {
        return Err("denominators must be strictly positive and finite");
    }
    let mut macro_t0 = 0.0;
    let mut macro_t1 = 0.0;
    let mut rate_effect = 0.0;
    let mut mix_effect = 0.0;
    let mut all_pos = true;
    let mut all_neg = true;

    for g in groups {
        let w0 = g.denom_t0 / d0;
        let w1 = g.denom_t1 / d1;
        let dr = g.rate_t1 - g.rate_t0;
        let dw = w1 - w0;
        macro_t0 += w0 * g.rate_t0;
        macro_t1 += w1 * g.rate_t1;
        rate_effect += 0.5 * (w0 + w1) * dr;
        mix_effect += 0.5 * (g.rate_t0 + g.rate_t1) * dw;
        if dr <= 0.0 { all_pos = false; }
        if dr >= 0.0 { all_neg = false; }
    }
    let macro_delta = macro_t1 - macro_t0;
    let uniform = if all_pos { Some(1) } else if all_neg { Some(-1) } else { None };
    let reversal = matches!(uniform, Some(1) if macro_delta < 0.0)
        || matches!(uniform, Some(-1) if macro_delta > 0.0);

    Ok(SimpsonAudit {
        macro_t0,
        macro_t1,
        macro_delta,
        rate_effect,
        mix_effect,
        reversal_detected: reversal,
        subgroup_uniform_sign: uniform,
    })
}

/// Multi-scale trap classifier emitted over PartOf rollups and cross-scale claims.
#[derive(Debug, Clone, Serialize)]
pub enum RollupTrap {
    StockSumOverTime { entity: EntityId, metric: String, timestamps: Vec<String> },
    FlowStockPeriodMismatch { entity: EntityId, numerator: String, denominator: String },
    UnweightedIntensiveRollup { parent: EntityId, metric: String, missing_denom_children: Vec<EntityId> },
    DenominatorBasisMismatch { parent: EntityId, bases: Vec<String> },
    SimpsonReversal { parent: EntityId, metric: String, audit: SimpsonAudit },
    EcologicalInferenceGap { macro_entity: EntityId, micro_entity: EntityId, claim: StatementId },
    LittlesLawViolation { entity: EntityId, wip: Interval, implied_lambda_w: Interval },
    UslRetrogradeSaturation { entity: EntityId, current_n: f64, peak_n: f64, alpha: f64, beta: f64 },
    FanoutTailAmplification { entity: EntityId, leaf_p: f64, fanout_n: u32, macro_slow_prob: f64 },
}

/// Deterministic engineering multi-scale checks (Little 1961; Gunther 2008; Dean & Barroso 2013).
pub fn check_littles_law(
    entity: EntityId,
    wip: Quantity,
    arrival_rate: Quantity,
    sojourn_time: Quantity,
) -> Result<Option<RollupTrap>, UnitError> {
    let implied = arrival_rate.calculate('*', &sojourn_time)?;
    let converted = crate::units::convert(implied.v, &implied.unit, &wip.unit)?;
    let overlaps = wip.v.lo <= converted.hi && converted.lo <= wip.v.hi;
    Ok((!overlaps).then_some(RollupTrap::LittlesLawViolation {
        entity,
        wip: wip.v,
        implied_lambda_w: converted,
    }))
}

pub fn check_usl_saturation(entity: EntityId, n: f64, alpha: f64, beta: f64) -> Option<RollupTrap> {
    if beta > 0.0 && alpha >= 0.0 && alpha < 1.0 {
        let peak_n = ((1.0 - alpha) / beta).sqrt();
        if n > peak_n {
            return Some(RollupTrap::UslRetrogradeSaturation { entity, current_n: n, peak_n, alpha, beta });
        }
    }
    None
}

pub fn fanout_tail_prob(leaf_p: f64, fanout_n: u32) -> f64 {
    1.0 - (1.0 - leaf_p.clamp(0.0, 1.0)).powi(fanout_n as i32)
}
```

**Why this works cleanly in `open-onto`:**
- Zero guesswork: `audit_conservation` uses `units.rs`'s existing Moore interval arithmetic (`[V]`) so uncertain cited numbers pass when `0 ∈ [lo, hi]` and fail *only* when an accounting contradiction is provably impossible to reconcile!
- `audit_simpson_mix_shift` runs in $O(k)$ time (`< 5 µs` `[?]`), works across financial segment margins, clinical cohorts, A/B geo-cohorts, and error-rate rollups, and explicitly links back to `dynamics.rs` to ask whether the grouping factor is a confounder or mediator (Pearl 2014).

---

### 7.3 Primitive (b): Typed Stock/Flow/Delay Equations, Counterfactual Flip-Manifold (`sim manifold`) & EVOI Selector

**Module:** `crates/onto-core/src/manifold.rs` (extending `sim.rs` and `crux.rs`).

#### 1. Typed Stock-Flow-Delay System (Compile-Time Unit Checked, Mass Conserving)

```rust
use crate::model::{InquiryId, ItemId, VarGrade};
use crate::units::{Dim, Interval, Quantity, Unit, UnitError, parse_unit};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const MAX_STOCKS: usize = 16;
pub const MAX_SIM_STEPS: usize = 500;
pub const MAX_DELAY_ORDER: u8 = 6;
pub const MAX_GRID_2D: usize = 41; // <= 1,681 cells
pub const MAX_GRID_3D: usize = 17; // <= 4,913 cells

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StockDecl {
    pub name: String,
    pub init: f64,
    pub unit: String,          // e.g. "USD", "MW", "units"
    pub min_bound: Option<f64>, // physical floor, e.g. Some(0.0) for non-negative inventory
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DelayKind {
    /// Pure discrete pipeline delay: conserves material in FIFO queue of `steps` slots.
    MaterialPipeline { lag_steps: usize },
    /// k-th order Erlang cascade (1..=6): conserves material across k sub-stocks.
    MaterialErlang { order: u8, tau_steps: f64 },
    /// k-th order exponential smoothing (1..=6): belief/perception lag, does NOT store material.
    InfoSmooth { order: u8, tau_steps: f64 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowDecl {
    pub name: String,
    pub from_stock: Option<String>, // None = external source boundary
    pub to_stock: Option<String>,   // None = external sink boundary
    /// Safe shunting-yard expr (extends sim.rs; no eval/closures/external calls).
    pub rate_expr: String,
    pub unit: String,               // MUST equal dim(stock) / Time!
    pub delay: Option<DelayKind>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParamDecl {
    pub name: String,
    pub baseline: Interval,
    pub unit: String,
    pub grade: VarGrade, // Measured | Cited | Assumed
}

/// Compile-time dimensional verifier: guarantees every flow attached to a stock S
/// has exact dimension dim(S) * T^-1 (Buckingham 1914; Godley & Lavoie 2007).
pub fn validate_stock_flow_units(
    stocks: &[StockDecl],
    flows: &[FlowDecl],
    dt_unit: &str,
) -> Result<(), UnitError> {
    if stocks.len() > MAX_STOCKS {
        return Err(UnitError::Parse("exceeds MAX_STOCKS (16) anti-overfitting cap".into()));
    }
    let dt_u = parse_unit(dt_unit)?;
    if dt_u.dim.si != [0, 0, 1, 0, 0, 0, 0] || !dt_u.dim.custom.is_empty() {
        return Err(UnitError::Parse("dt_unit must have pure Time dimension".into()));
    }
    let stock_units: BTreeMap<&str, Unit> = stocks
        .iter()
        .map(|s| Ok((s.name.as_str(), parse_unit(&s.unit)?)))
        .collect::<Result<_, UnitError>>()?;

    for f in flows {
        let fu = parse_unit(&f.unit)?;
        // Multiply flow unit by dt_unit and verify exact dimensional match with endpoints.
        let step_q = Quantity { v: Interval::new(1.0, 1.0)?, unit: fu }
            .calculate('*', &Quantity { v: Interval::new(1.0, 1.0)?, unit: dt_u.clone() })?;
        for endpoint in [&f.from_stock, &f.to_stock].into_iter().flatten() {
            let su = stock_units
                .get(endpoint.as_str())
                .ok_or_else(|| UnitError::UnknownVar(endpoint.clone()))?;
            if step_q.unit.dim != su.dim {
                return Err(UnitError::UnitMismatch);
            }
        }
    }
    Ok(())
}
```

#### 2. Counterfactual Flip-Manifold (`sim manifold`) with Contested Corridors & Hysteresis Probe

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AxisSpec {
    pub param: String,
    pub lo: f64,
    pub hi: f64,
    pub steps: usize, // clamped to 2..=MAX_GRID_2D (2D) or 2..=MAX_GRID_3D (3D)
    pub grade: VarGrade,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CellRegime {
    /// Strict dominance: winner's interval strictly dominates all rivals.
    Winner(ItemId),
    /// Overlapping Moore intervals — refuses fake razor-sharp boundary!
    Contested(Vec<ItemId>),
    /// Undefined / infeasible (e.g., unit error or constraint violation).
    Infeasible,
}

#[derive(Debug, Clone, Serialize)]
pub struct FlipBracket {
    pub axis_index: usize,
    pub fixed_coords: Vec<f64>,
    pub from_regime: CellRegime,
    pub to_regime: CellRegime,
    /// Exact bisection bracket [p_lo, p_hi] along `axis_index` where regime transitions.
    pub bracket: Interval,
}

#[derive(Debug, Clone, Serialize)]
pub struct ManifoldReport {
    pub axes: Vec<AxisSpec>,
    pub grid_shape: Vec<usize>,
    pub regimes: Vec<CellRegime>,
    pub regime_area_share: BTreeMap<String, f64>,
    pub flip_brackets: Vec<FlipBracket>,
    /// Cinelli-Hazlett style minimum normalized L2 distance from baseline to nearest non-baseline cell.
    /// `None` if baseline regime holds across the entire swept box.
    pub robustness_margin_norm: Option<f64>,
    /// True if forward vs backward sweep along axis 0 yields distinct terminal regimes (Scheffer 2009).
    pub hysteresis_detected: bool,
    pub precision_warnings: Vec<String>,
}

/// Sweeps a 2D (or 3D) parameter box deterministically, refining every adjacent regime-flip
/// edge via 8-step bisection without ever collapsing overlapping intervals into fake winners.
pub fn sweep_manifold_2d<F>(
    ax0: &AxisSpec,
    ax1: &AxisSpec,
    baseline: (f64, f64),
    mut eval_point: F,
) -> Result<ManifoldReport, String>
where
    F: FnMut(f64, f64) -> CellRegime,
{
    let n0 = ax0.steps.clamp(2, MAX_GRID_2D);
    let n1 = ax1.steps.clamp(2, MAX_GRID_2D);
    if !(ax0.lo < ax0.hi && ax1.lo < ax1.hi && ax0.lo.is_finite() && ax1.hi.is_finite()) {
        return Err("axis bounds must be finite with lo < hi".into());
    }
    let val = |ax: &AxisSpec, i: usize, n: usize| {
        ax.lo + (ax.hi - ax.lo) * (i as f64 / (n - 1) as f64)
    };

    let mut regimes = Vec::with_capacity(n0 * n1);
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for i in 0..n0 {
        let x = val(ax0, i, n0);
        for j in 0..n1 {
            let y = val(ax1, j, n1);
            let r = eval_point(x, y);
            *counts.entry(format!("{r:?}")).or_default() += 1;
            regimes.push(r);
        }
    }

    let base_regime = eval_point(baseline.0, baseline.1);
    let mut min_dist: Option<f64> = None;
    let span0 = ax0.hi - ax0.lo;
    let span1 = ax1.hi - ax1.lo;
    for i in 0..n0 {
        let dx = (val(ax0, i, n0) - baseline.0) / span0;
        for j in 0..n1 {
            let r = &regimes[i * n1 + j];
            if *r != base_regime {
                let dy = (val(ax1, j, n1) - baseline.1) / span1;
                let d = (dx * dx + dy * dy).sqrt();
                min_dist = Some(min_dist.map_or(d, |cur| cur.min(d)));
            }
        }
    }

    // Refine horizontal & vertical flip edges via deterministic 8-iteration bisection.
    let mut flip_brackets = Vec::new();
    for i in 0..n0 {
        for j in 0..n1 {
            let cur = &regimes[i * n1 + j];
            if i + 1 < n0 && regimes[(i + 1) * n1 + j] != *cur {
                let (mut a, mut b) = (val(ax0, i, n0), val(ax0, i + 1, n0));
                let y = val(ax1, j, n1);
                for _ in 0..8 {
                    let mid = 0.5 * (a + b);
                    if eval_point(mid, y) == *cur { a = mid; } else { b = mid; }
                }
                if let Ok(bracket) = Interval::new(a, b) {
                    flip_brackets.push(FlipBracket {
                        axis_index: 0,
                        fixed_coords: vec![y],
                        from_regime: cur.clone(),
                        to_regime: regimes[(i + 1) * n1 + j].clone(),
                        bracket,
                    });
                }
            }
            if j + 1 < n1 && regimes[i * n1 + (j + 1)] != *cur {
                let (mut a, mut b) = (val(ax1, j, n1), val(ax1, j + 1, n1));
                let x = val(ax0, i, n0);
                for _ in 0..8 {
                    let mid = 0.5 * (a + b);
                    if eval_point(x, mid) == *cur { a = mid; } else { b = mid; }
                }
                if let Ok(bracket) = Interval::new(a, b) {
                    flip_brackets.push(FlipBracket {
                        axis_index: 1,
                        fixed_coords: vec![x],
                        from_regime: cur.clone(),
                        to_regime: regimes[i * n1 + (j + 1)].clone(),
                        bracket,
                    });
                }
            }
        }
    }

    let mut precision_warnings = Vec::new();
    for ax in [ax0, ax1] {
        if ax.grade == VarGrade::Assumed {
            precision_warnings.push(format!(
                "ASSUMED_AXIS_COARSE_ONLY: '{}' is Assumed — interpret flip boundary as qualitative corridor, not exact threshold",
                ax.param
            ));
        }
    }
    let total = (n0 * n1) as f64;
    let regime_area_share = counts.into_iter().map(|(k, v)| (k, v as f64 / total)).collect();

    Ok(ManifoldReport {
        axes: vec![ax0.clone(), ax1.clone()],
        grid_shape: vec![n0, n1],
        regimes,
        regime_area_share,
        flip_brackets,
        robustness_margin_norm: min_dist,
        hysteresis_detected: false, // set by forward/backward stateful StockFlow sweep
        precision_warnings,
    })
}
```

#### 3. Optimal Discriminating Signpost / EVOI Ranker (Lindley + Howard + Chernoff)

```rust
/// Supports both calibrated probabilities AND coarse ordinal likelihood bands
/// so qualitative inquiries never have to fabricate 4-decimal numbers.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LikelihoodBand {
    VeryUnlikely, // [0.02, 0.10]
    Unlikely,     // [0.10, 0.30]
    Even,         // [0.40, 0.60]
    Likely,       // [0.70, 0.90]
    VeryLikely,   // [0.90, 0.98]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignpostSpec {
    pub id: String,
    pub observation: String,
    pub cost_units: f64,      // >= 1.0 normalized effort/monetary cost
    pub lead_time_days: f64,  // >= 1.0 delay until signal arrives
    pub calibrated: bool,     // false => emits UNVERIFIED_PRIOR_WARNING, suppresses dollar EVSI
    /// likelihood[outcome_y][hypothesis_k] = P(y | H_k), columns sum to 1.0.
    pub likelihood: Vec<Vec<f64>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SignpostScore {
    pub id: String,
    pub observation: String,
    pub eig_bits: f64,             // Lindley (1956) expected entropy reduction in bits
    pub chernoff_min_kl: f64,      // Chernoff (1959) min pairwise KL separating rival hypotheses
    pub evsi: Option<f64>,         // Howard (1966) EVSI, ONLY populated when payoffs & calibrated=true
    pub priority_index: f64,       // eig_bits / (cost_units.ln_1p() * lead_time_days.sqrt())
    pub warnings: Vec<&'static str>,
}

/// Computes Lindley EIG, Chernoff worst-case pairwise KL, and (when calibrated) Howard EVSI.
pub fn rank_signposts(
    priors: &[f64],
    payoffs: Option<&[Vec<f64>]>, // payoffs[action][hypothesis]
    signposts: &[SignpostSpec],
) -> Result<Vec<SignpostScore>, &'static str> {
    let k = priors.len();
    if k < 2 || (priors.iter().sum::<f64>() - 1.0).abs() > 1e-6 {
        return Err("priors must have >= 2 hypotheses summing to 1.0");
    }
    let entropy = |p: &[f64]| -> f64 {
        p.iter().filter(|&&x| x > 1e-12).map(|&x| -x * x.log2()).sum()
    };
    let h_prior = entropy(priors);
    let base_ev = payoffs.map(|u| {
        u.iter()
            .map(|row| row.iter().zip(priors).map(|(a, p)| a * p).sum::<f64>())
            .fold(f64::NEG_INFINITY, f64::max)
    });

    let mut out = Vec::with_capacity(signposts.len());
    for sp in signposts {
        let mut expected_post_h = 0.0;
        let mut expected_post_ev = 0.0;
        for y_row in &sp.likelihood {
            if y_row.len() != k { return Err("likelihood row width mismatch"); }
            let py: f64 = y_row.iter().zip(priors).map(|(l, p)| l * p).sum();
            if py <= 1e-12 { continue; }
            let post: Vec<f64> = y_row.iter().zip(priors).map(|(l, p)| (l * p) / py).collect();
            expected_post_h += py * entropy(&post);
            if let Some(u) = payoffs {
                let best = u
                    .iter()
                    .map(|row| row.iter().zip(&post).map(|(a, p)| a * p).sum::<f64>())
                    .fold(f64::NEG_INFINITY, f64::max);
                expected_post_ev += py * best;
            }
        }
        // Chernoff min pairwise KL divergence across distinct hypothesis pairs.
        let mut min_kl = f64::INFINITY;
        for a in 0..k {
            for b in 0..k {
                if a == b { continue; }
                let mut kl = 0.0;
                for y_row in &sp.likelihood {
                    let pa = y_row[a].max(1e-9);
                    let pb = y_row[b].max(1e-9);
                    kl += pa * (pa / pb).log2();
                }
                min_kl = min_kl.min(kl);
            }
        }
        let eig_bits = (h_prior - expected_post_h).max(0.0);
        let mut warnings = Vec::new();
        let evsi = match (base_ev, sp.calibrated) {
            (Some(b), true) => Some((expected_post_ev - b).max(0.0)),
            (Some(_), false) => {
                warnings.push("UNVERIFIED_PRIOR_WARNING: dollar EVSI suppressed for uncalibrated bands");
                None
            }
            _ => None,
        };
        let friction = sp.cost_units.max(1.0).ln_1p().max(0.5) * sp.lead_time_days.max(1.0).sqrt();
        out.push(SignpostScore {
            id: sp.id.clone(),
            observation: sp.observation.clone(),
            eig_bits,
            chernoff_min_kl: if min_kl.is_finite() { min_kl } else { 0.0 },
            evsi,
            priority_index: eig_bits / friction,
            warnings,
        });
    }
    out.sort_by(|a, b| b.priority_index.total_cmp(&a.priority_index).then(a.id.cmp(&b.id)));
    Ok(out)
}
```

**CLI Ergonomics (`onto-cli`):**
```text
onto sim manifold --inquiry inq_capex --axes wacc:0.06..0.14:21,utilization:0.55..0.95:21 --json
onto sim manifold --model models/fab_cycle.toml --axes demand_shock:-0.2..0.2:17,lead_time_q:2..8:13 --hysteresis
onto crux --inquiry inq_capex --rank-evoi --signposts signposts.toml
```

---

### 7.4 Primitive (c): Loop Polarity, Causal Hierarchy & Delay-Mismatch Auditor

**Module:** `crates/onto-core/src/dynamics.rs` (extending `causal.rs` and `model.rs::LinkAttr`).

#### Schema Extension (`#[serde(default)]` Backwards-Compatible with v1.1)

```rust
use crate::causal::{Cycle, CycleKind};
use crate::model::{EntityId, LinkId, Polarity};
use crate::units::Interval;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CausalLayer {
    #[default]
    Unclassified,
    /// L1: Passive association, correlation, regression without identification.
    L1Observational,
    /// L2: RCT, natural experiment, verified backdoor/frontdoor, or physical mechanism.
    L2Interventional,
    /// L3: Structural equation with verified functional form / monotonicity.
    L3Counterfactual,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DelayAttr {
    pub kind: crate::manifold::DelayKind,
    /// Mean delay in canonical seconds (stored as Moore interval).
    pub lag_secs: Interval,
}

/// Additive v2.0 extension of `model::LinkAttr`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LinkAttrV2 {
    pub polarity: Option<Polarity>,
    pub note: Option<String>,
    #[serde(default)]
    pub causal_layer: CausalLayer,
    #[serde(default)]
    pub delay: Option<DelayAttr>,
    /// Regime tag for Bareinboim-Pearl transportability & Peters ICP checks (e.g. "ZIRP_2010_2021").
    #[serde(default)]
    pub regime_scope: Option<String>,
    /// Optional dimensionless elasticity interval d(ln Y)/d(ln X).
    #[serde(default)]
    pub elasticity: Option<Interval>,
}
```

#### Loop Polarity, Delay-Mismatch & Exact Bayes-Ball Causal Auditor

```rust
#[derive(Debug, Clone, Serialize)]
pub enum DynamicAuditFinding {
    /// Balancing loop with high delay order (n>=3 or pipeline) or material/info lag asymmetry (Sterman 1989).
    BalancingDelayOscillation {
        cycle_nodes: Vec<EntityId>,
        total_lag_secs: Interval,
        max_delay_order: u8,
        has_pipeline: bool,
        loop_gain_bound: Option<Interval>,
    },
    /// Material supply-line lag >> decision/information cadence (bullwhip risk).
    MaterialInfoLagMismatch {
        cycle_nodes: Vec<EntityId>,
        material_lag_secs: Interval,
        info_lag_secs: Interval,
        ratio_hi: f64,
    },
    /// State node belongs to both Reinforcing and Balancing loops (Richardson 1995; Kampmann 2012).
    LoopDominanceAmbiguity {
        shared_node: EntityId,
        reinforcing_count: usize,
        balancing_count: usize,
    },
    /// Interventional/counterfactual claim relying on L1Observational edges (Bareinboim et al. 2022).
    PchLayerLeap {
        required: CausalLayer,
        weak_links: Vec<LinkId>,
    },
    /// Open backdoor confounding path between treatment X and outcome Y (Pearl 1995).
    UnadjustedConfounder {
        treatment: EntityId,
        outcome: EntityId,
        open_confounders: Vec<EntityId>,
    },
    /// Conditioning on a collider or its descendant opens spurious bias (Elwert & Winship 2014).
    ColliderStratificationBias {
        treatment: EntityId,
        outcome: EntityId,
        conditioned_collider: EntityId,
    },
    /// Chain combines links measured under distinct regime scopes without transport invariance (Bareinboim & Pearl 2016).
    RegimeTransportGap {
        links: Vec<LinkId>,
        regimes: Vec<String>,
    },
}

/// Audits all feedback cycles from `causal::feedback()` for polarity, delay mismatch,
/// open-loop phase instability, and Richardson/Kampmann loop-dominance overlap.
pub fn audit_feedback_dynamics(
    cycles: &[Cycle],
    attrs: &BTreeMap<LinkId, LinkAttrV2>,
) -> Vec<DynamicAuditFinding> {
    let mut findings = Vec::new();
    let mut node_r: BTreeMap<EntityId, usize> = BTreeMap::new();
    let mut node_b: BTreeMap<EntityId, usize> = BTreeMap::new();

    for c in cycles {
        for n in c.nodes.iter().take(c.nodes.len().saturating_sub(1)) {
            match c.kind {
                CycleKind::Reinforcing => *node_r.entry(n.clone()).or_default() += 1,
                CycleKind::Balancing => *node_b.entry(n.clone()).or_default() += 1,
                CycleKind::Unsigned => {}
            }
        }
        let mut tot_lo = 0.0;
        let mut tot_hi = 0.0;
        let mut mat_lo = 0.0;
        let mut mat_hi = 0.0;
        let mut info_lo = 0.0;
        let mut info_hi = 0.0;
        let mut max_order: u8 = 0;
        let mut has_pipeline = false;
        let mut gain_prod: Option<Interval> = Some(Interval { lo: 1.0, hi: 1.0 });

        for lid in &c.links {
            if let Some(a) = attrs.get(lid) {
                if let Some(d) = &a.delay {
                    tot_lo += d.lag_secs.lo;
                    tot_hi += d.lag_secs.hi;
                    match d.kind {
                        crate::manifold::DelayKind::MaterialPipeline { .. } => {
                            has_pipeline = true;
                            mat_lo += d.lag_secs.lo;
                            mat_hi += d.lag_secs.hi;
                        }
                        crate::manifold::DelayKind::MaterialErlang { order, .. } => {
                            max_order = max_order.max(order);
                            mat_lo += d.lag_secs.lo;
                            mat_hi += d.lag_secs.hi;
                        }
                        crate::manifold::DelayKind::InfoSmooth { order, .. } => {
                            max_order = max_order.max(order);
                            info_lo += d.lag_secs.lo;
                            info_hi += d.lag_secs.hi;
                        }
                    }
                }
                gain_prod = match (gain_prod, a.elasticity) {
                    (Some(acc), Some(e)) => acc.times(e).ok(),
                    _ => None,
                };
            }
        }

        if c.kind == CycleKind::Balancing && (has_pipeline || max_order >= 3 || gain_prod.is_some_and(|g| g.lo.abs().max(g.hi.abs()) >= 1.0)) {
            findings.push(DynamicAuditFinding::BalancingDelayOscillation {
                cycle_nodes: c.nodes.clone(),
                total_lag_secs: Interval { lo: tot_lo, hi: tot_hi },
                max_delay_order: max_order,
                has_pipeline,
                loop_gain_bound: gain_prod,
            });
        }
        if mat_hi > 0.0 && info_lo > 0.0 && (mat_hi / info_lo) >= 3.0 {
            findings.push(DynamicAuditFinding::MaterialInfoLagMismatch {
                cycle_nodes: c.nodes.clone(),
                material_lag_secs: Interval { lo: mat_lo, hi: mat_hi },
                info_lag_secs: Interval { lo: info_lo, hi: info_hi },
                ratio_hi: mat_hi / info_lo,
            });
        }
    }

    for (node, r_cnt) in node_r {
        if let Some(&b_cnt) = node_b.get(&node) {
            findings.push(DynamicAuditFinding::LoopDominanceAmbiguity {
                shared_node: node,
                reinforcing_count: r_cnt,
                balancing_count: b_cnt,
            });
        }
    }
    findings
}

/// Deterministic linear-time Bayes-Ball reachability over a causal DAG:
/// returns all nodes d-connected to `start` given conditioning set `z`.
/// Runs in O(|V| + |E|), zero recursion, zero unsafe.
pub fn bayes_ball_reachable(
    parents: &BTreeMap<EntityId, Vec<EntityId>>,
    children: &BTreeMap<EntityId, Vec<EntityId>>,
    start: &EntityId,
    conditioned: &BTreeSet<EntityId>,
) -> BTreeSet<EntityId> {
    // 1. Precompute ancestors of conditioned set Z (needed to open colliders).
    let mut anc_z: BTreeSet<EntityId> = conditioned.clone();
    let mut q: VecDeque<EntityId> = conditioned.iter().cloned().collect();
    while let Some(u) = q.pop_front() {
        for p in parents.get(&u).into_iter().flatten() {
            if anc_z.insert(p.clone()) {
                q.push_back(p.clone());
            }
        }
    }
    // 2. Bayes-Ball BFS: state = (node, arrived_from_child: bool).
    let mut visited: BTreeSet<(EntityId, bool)> = BTreeSet::new();
    let mut reachable: BTreeSet<EntityId> = BTreeSet::new();
    let mut work: VecDeque<(EntityId, bool)> = VecDeque::new();
    work.push_back((start.clone(), true)); // start moving up (to parents) and down (to children)

    while let Some((node, from_child)) = work.pop_front() {
        if !visited.insert((node.clone(), from_child)) {
            continue;
        }
        if !conditioned.contains(&node) && node != *start {
            reachable.insert(node.clone());
        }
        let in_z = conditioned.contains(&node);
        if from_child && !in_z {
            // Pass up to parents and bounce down to children (fork / chain).
            for p in parents.get(&node).into_iter().flatten() {
                work.push_back((p.clone(), true));
            }
            for c in children.get(&node).into_iter().flatten() {
                work.push_back((c.clone(), false));
            }
        } else if !from_child {
            // Arrived from parent:
            if !in_z {
                // Chain continues down to children.
                for c in children.get(&node).into_iter().flatten() {
                    work.push_back((c.clone(), false));
                }
            }
            if anc_z.contains(&node) {
                // Collider (or ancestor of Z): bounces up to parents!
                for p in parents.get(&node).into_iter().flatten() {
                    work.push_back((p.clone(), true));
                }
            }
        }
    }
    reachable
}
```

**How `bayes_ball_reachable` powers backdoor & collider auditing in `< 1 ms` `[?]`:**
- **Backdoor check for `(X, Y)` given `Z`:** Remove outgoing edges of `X` from `children`/`parents` (the mutilated backdoor graph $G_{\underline{X}}$) and check whether `Y` is in `bayes_ball_reachable(X, Z)`. If yes, an **unadjusted backdoor confounder** exists!
- **Collider bias check for conditioning variable `c ∈ Z`:** Compare reachability in $G_{\underline{X}}$ with `Z` vs. `Z \ {c}`. If adding `c` *creates* a newly d-connected path to `Y` where none existed without `c`, flag `ColliderStratificationBias { conditioned_collider: c }`!

---

## 8. Failure Modes & Anti-Overfitting Constraints (Preventing Fake Precision)

As Andrea Saltelli (2019) warns in *Nature Communications*, mathematical models dressed up with high-precision numbers over weak qualitative assumptions suffer from **model hubris** — creating a dangerous illusion of certainty worse than honest qualitative judgment. Equally, Manski (1990) shows that point identification frequently rests on hidden, untestable parametric assumptions, whereas **partial identification bounds** stay truthful.

`open-onto v2.0` enforces **eight deterministic `PrecisionGuard` invariants** directly in Rust so the engine cannot hallucinate rigor:

| # | Failure Mode | Root Mechanism | Hard Deterministic Rust Guardrail (`PrecisionGuard`) |
|---|---|---|---|
| **F1** | **Fake Point Precision on Qualitative Inputs** | User/LLM enters `VarGrade::Assumed` with point scalar `0.1234` and reads off 4-decimal forecast or flip threshold. | **Grade-Gated Width Floor `[?]`:** Any `Assumed` parameter with `hi - lo == 0` is automatically widened (or rejected unless explicitly tagged `point_scenario`) with minimum relative uncertainty band (default `±20%` `[?]`) and triggers `ASSUMED_AXIS_COARSE_ONLY`. |
| **F2** | **Razor-Sharp Flip-Manifold Mirage** | Plotting a single clean curve dividing Hypothesis A from B when underlying criteria intervals overlap by 30%. | **Contested-Corridor Rule:** `CellRegime::Winner(H)` is emitted **only** when $H$'s worst-case score exceeds every rival's best-case score (or strict interval dominance). Overlapping cells emit `CellRegime::Contested(vec![A, B])`, rendering flip boundaries as honest **uncertainty corridors**. |
| **F3** | **Moore Interval Wrapping Explosion** | Naive interval arithmetic in recursive Stock-Flow feedback loops treats $S_t$ and $-k S_t$ as independent variables (Moore 1966 dependency problem), causing interval width to blow up exponentially to $[-\infty, +\infty]$ within 10 steps. | **Vertex/Grid Separation:** Recursive Stock-Flow simulation evaluates deterministic **point trajectories** over swept parameter grid points (and extreme box corners for monotone bounds), **never** blind recursive interval arithmetic inside closed feedback loops. Closed Moore intervals are reserved for algebraic identities (`units.rs`, `SfcMatrix`, single-pass formulas). |
| **F4** | **Overparameterized Toy Simulator** | Sweeping 10 free parameters or authoring a 60-stock macro model inside a lightweight knowledge ledger invites curve-fitting to preconceived narratives (Saltelli 2019). | **Hard Structural Caps:** `MAX_STOCKS = 16`, `MAX_SIM_STEPS = 500`, `sim manifold` restricted to `2` or `3` swept axes (`<= 41x41` 2D / `<= 17x17x17` 3D). If a model has >3 free unmeasured parameters, `onto` refuses manifold projection and directs the user to freeze or measure parameters first. |
| **F5** | **Uncalibrated Dollar-EVOI Hallucination** | Feeding invented LLM probabilities (`0.73` vs `0.27`) into Howard's EVSI formula outputs a seductive `$4.2M` value of research built on air. | **Calibration Gate (`SignpostSpec.calibrated`):** Dollar/utility `evsi` is **strictly `None`** unless both priors and likelihoods come from `Measured`/`Cited` empirical provenance (`calibrated == true`). Uncalibrated qualitative inquiries fall back to ordinal `LikelihoodBand` EIG & Chernoff separation with mandatory `UNVERIFIED_PRIOR_WARNING`. |
| **F6** | **L1-to-L2 Causal Laundering** | Treating observational correlations (`L1`) as interventional levers (`do(X)`) in `sim manifold` or `propagate` (violating Bareinboim et al. 2022 CHT). | **PCH Gate:** Every `sim manifold` intervention axis and `causal::propagate` path checks the minimum `CausalLayer` of traversed edges. Any path containing `L1Observational` or `Unclassified` edges emits `PchLayerLeap` in JSON and CLI output. |
| **F7** | **Simpson / Ratio Blindness in Rollups** | Rolling up segment margins, utilization, or p99 latency via simple unweighted means across `PartOf` hierarchies (Kronmal 1993; Pearl 2014). | **Type-Enforced Intensive Rollup:** `QuantityKind::Intensive` refuses unweighted summation or unweighted averaging at compile/runtime unless every child carries a positive dimensionally-compatible `denominator` weight (else emits `UnweightedIntensiveRollup`). |
| **F8** | **Speculative Tipping-Point False Alarms** | Calling every Reinforcing loop an "imminent collapse" or misreading numerical Euler step instability as physical chaos. | **Numerical Stability Guard:** Explicit Euler integration checks step stability $\Delta t < 0.25 \cdot \tau_{\min}$ `[?]` (auto-substepping or rejecting stiff models instead of displaying solver blow-up as a "tipping point"); `hysteresis_detected` requires a verified steady-state divergence between forward and backward control-parameter sweeps. |

---

## 9. Latency Budget, Module Integration Map & Verification Test Matrix

### 9.1 Latency & Complexity Budget (`#![forbid(unsafe_code)]`, sync single-threaded Rust)

| v2.0 Primitive | Target Module | Asymptotic Complexity | Bounded Max Work | Expected Local Latency `[?]` |
|---|---|---|---|---|
| SFC Matrix + Stock-Flow Bridge Audit | `onto-core/src/scale.rs` | $O(E_{\text{flow}} + B_{\text{bridge}})$ | $\le 1{,}000$ entries | `< 0.5 ms` |
| Simpson Mix-Shift + Little/USL/Fan-Out | `onto-core/src/scale.rs` | $O(k)$ per parent | $\le 500$ `PartOf` nodes | `< 0.2 ms` |
| Bayes-Ball d-Separation / Collider / Backdoor | `onto-core/src/dynamics.rs` | $O(|V| + |E|)$ per query | $\le 2{,}000$ causal edges | `< 0.5 ms` |
| Feedback Loop Polarity + Delay-Mismatch | `onto-core/src/dynamics.rs` | $O(\text{cycles} \cdot L)$ | Reuses `causal::feedback()` | `< 1.0 ms` |
| `sim manifold` 2D Algebraic Sweep + Bisection | `onto-core/src/manifold.rs` | $O(N_0 N_1 + 8 \cdot F_{\text{edges}})$ | $\le 1{,}681$ cells | `1–5 ms` |
| `sim manifold` 2D Stateful Stock-Flow Sweep | `onto-core/src/manifold.rs` | $O(N_0 N_1 \cdot T \cdot S)$ | $21\times 21 \times 100 \times 8$ | `3–15 ms` |
| EVOI / EIG / Chernoff Signpost Ranker | `onto-core/src/manifold.rs` + `crux.rs` | $O(J \cdot |\mathcal{Y}| \cdot K^2)$ | $\le 50$ signposts, $K \le 8$ | `< 0.3 ms` |

### 9.2 Golden Deterministic Verification Suite (for `onto-core/tests/`)

To prevent regressions and prove theoretical fidelity before shipping v2.0, implement eight zero-LLM deterministic property/unit tests:

1. **`sfc_godley_lavoie_sim_closure`:** Encode Godley & Lavoie's baseline `SIM` closed economy (Households, Firms, Government; income, taxes, consumption, $\Delta H$ cash stock) and prove all horizontal/vertical residuals contain `0.0`; perturb one tax outflow by `+1e-3 USD` and assert `HorizontalRowOpen` + `StockFlowBridgeBroken` fire deterministically.
2. **`ohlson_clean_surplus_and_ratio_trap`:** Assert `StockSumOverTime` triggers when summing Q1–Q4 balance-sheet cash, and `UnweightedIntensiveRollup` triggers when averaging segment margins without revenue denominators.
3. **`simpson_reversal_exact_identity`:** Construct a 2-segment equity margin dataset (and classic UC Berkeley admissions table) where both subgroups drop `-2%` while aggregate rises `+3%`; verify `reversal_detected == true` and `|macro_delta - (rate_effect + mix_effect)| < 1e-12`.
4. **`systems_scaling_laws`:** Verify Little's Law contradiction when $L = [10, 12]$, $\lambda = 5\,\text{req/s}$, $W = 4\,\text{s}$; verify Gunther USL retrograde peak at $N^* = \sqrt{(1-\alpha)/\beta}$; verify Dean–Barroso $1 - (1 - 0.01)^{100} \in [0.633, 0.635]$.
5. **`sterman_balancing_delay_oscillation`:** Build a 3rd-order Erlang balancing loop + pipeline material lag (`mat_lag / info_lag >= 3.0`); assert both `BalancingDelayOscillation` and `MaterialInfoLagMismatch` trigger, whereas a zero-delay balancing loop with gain `< 1` stays clean.
6. **`pearl_bayes_ball_backdoor_and_collider`:** Test fork $X \leftarrow C \to Y$ (unadjusted confounder detected; resolved when $C \in Z$), collider $X \to K \leftarrow Y$ (independent when $Z = \emptyset$; `ColliderStratificationBias` triggered when $K \in Z$ or descendant $K' \in Z$), and `L1Observational` chain flagged with `PchLayerLeap`.
7. **`sim_manifold_contested_corridor_and_hysteresis`:** Run `sweep_manifold_2d` on a 2-option model with wide Moore intervals and verify a non-empty `CellRegime::Contested` band separates `Winner(A)` and `Winner(B)`, `robustness_margin_norm` matches analytical distance, and a bistable cubic reinforcing-loop test triggers `hysteresis_detected == true`.
8. **`evoi_anti_fake_precision_gate`:** Verify an uninformative signpost ($P(y|H_A) = P(y|H_B)$) scores `eig_bits == 0.0` and `chernoff_min_kl == 0.0`, a strongly separating cheap/fast signpost ranks `#1`, and setting `calibrated: false` forces `evsi == None` with `UNVERIFIED_PRIOR_WARNING`.
