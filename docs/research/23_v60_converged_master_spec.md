# `open-onto v6.0` Converged Master Specification
*(Cross-Vendor Dialectic Synthesis: `gpt-6.3-astra max` [`21_v60_frontier_breakthrough_astra.md`] × `Gemini 4 Neon xhigh` [`22_v60_dialectic_critique_neon_xhigh.md`])*

## 0. Non-Negotiable Invariants (Preserved From Frozen `v4.1.0` & `v5.2`)
1. **Pure synchronous Rust 2024**, `#![forbid(unsafe_code)]`.
2. **0-byte diff** on root `Cargo.toml`, all 4 crate manifests, and `Cargo.lock` vs frozen `v4.1.0` (**13 direct external workspace dependencies**; note earlier docs casually wrote "14" — audited directly against `Cargo.toml` by Astra §3).
3. **Strictly 8 MCP tools** in `g3` (`onto_view`, `onto_drill`, `onto_compare`, `onto_branches`, `onto_crux`, `onto_sim`, `onto_propose`, `onto_verify`).
4. **0 hardcoded domain/benchmark literals** across `crates/onto-core/src/**`.
5. **Strictly read-only zero-write inspection** (`Store::open_existing_readonly`, zero created/renamed/deleted files, zero sidecar locks).
6. **Zero regression on V1–V10**: `I1` Cost-0 byte parity, `I2 = 0/395`, `G3 = 0/148`, `G4 = 0/54`, `LedgerScale-v2 >= 19/24 (0/30 FP)`, `WorldCode-3D >= 34/40 (0/40 clean FA, 0/40 near-miss FA)`, `56doc conserve <= 424 ms`, `88/88` kernel checks.

---

## 1. Explicit Cut List (Rejected During Cross-Vendor Dialectic)
The following Astra proposals were refuted by `Gemini 4 Neon xhigh` with concrete mathematical counterexamples and are **explicitly excluded** from `v6.0`:
- **CUT:** Full unimodular $UAV$ diagonalization & $d$-th root rational-only bisection (overflows `i128` even on $2 \times 2$ 10-digit coprime systems via $b_1^5/b_2^3 \approx 10^{45} > 2^{127}$; rational-only root refutation is epistemically invalid on continuous measurements) and McCormick box relaxations ($uU \sim 10^{22}$ overflows `i128` on first simplex pivot).
- **CUT:** Predeclared finite alternative space $H$ & magic-constant utility $U(S) = G(S) - t/1200 - n/20$ with $3/2$ mass ratio (`H` does not exist on open-ended vaults `bio1`/`eng1`/`geo1`/`strat1`; $4/3 < 3/2$ bug suppresses verified refutations of the draft's own stated answer; empty survivor set silences Farkas contradictions).
- **CUT:** Fixed-$h=4$ tie-killing all-in protocol & separate pre-reveal stratum switch (2.48× self-inflicted power loss on tie-bearing 8-doc vaults; cross-candidate origin disjointness unnecessarily blocks $m \ge 2$).
- **CUT:** Bespoke `OffsetBlock`/`Complex` pullback cohomology tower (lower bitemporal reconciliation bridges directly into conic Farkas with $z_i \ge 0$ to catch ghost negative cells).
- **CUT:** Primal $\binom{2d+2q}{d}$ LP basis enumerator ($\binom{20}{8} = 125,970 \gg 4,096$ cap on a single LP; unconstrained zonotopes produce constraint-infeasible counterworlds).

---

## 2. Converged 3-Wave Architecture

### Wave 1 — Close `V8-Scale` (`0/12` → `>=10/12` violation, tipping, counterfactual; `0/12` clean FA; `0 pp` real-vs-pseudo gap)
- **Root cause:** Chain-rule failure $P(L \cap C \cap W)$ across (a) upstream admission (`ledger.rs` / `quotient.rs` / `transport.rs`), (b) prose-parsing transfer (`RollupAccount` → `program.rs::rollup`), and (c) statement-bound lifting & strictness projection (`program.rs` + `kernel/bridge.rs`).
- **Delivered components:**
  1. **Scoped verbatim document-header & `Q|basis` healing** (`quotient.rs`) — strictly bounded to verbatim-printed headers/qualifiers in the statement's own source, never inventing unprinted bases or crossing rival siblings.
  2. **Upstream interval-aware rate closure & verbatim rate fallback** (`transport.rs`, `balance.rs`, `ledger.rs`, `program.rs`) — supports verbatim `Q|` / endpoint rate quotes, multi-hop same-basis interval composition (intersecting parallel paths, never arbitrary spanning-tree wrapping; checking `1 in [prod_lo, prod_hi]` so 2–4 decimal rounded FX tables never trigger false holonomy alarms), and forbids crossing `RateBasis`.
  3. **Structured `RollupLeg` transfer** (`balance.rs` + `ledger.rs` + `program.rs::rollup`) — replaces presentation-string `premises.contains(...)` & quote-token re-parsing in `Compiler::rollup` with typed `(measurement, record_key, deducted, rate_measurement, rate_statement)` tuples carried directly from `ledger.rs`, preserving exact leg counts, signs (including column-level deduction awareness without double-negating `Less: (1,250)`), and spaced listed IDs (`VCH 02`).
  4. **Statement-bound lifting with modality & exception guard** (`program.rs` + `kernel/bridge.rs`) — lifts verbatim comparative limits (`>=`, `<=`, `>`, `<`, `at least`, `at most`, `must not exceed`, etc.) with explicit breach-trigger vs obligation modality (`default if X < 100` ⇒ `X >= 100`), downgrading clauses with waiver/exception markers (`except`, `subject to`, `waived`, `단,`) to guarded, and preserving `strict: bool` into `kernel/bridge.rs` (positive-margin feasibility check & exact dual refutation).
  5. **Request-wide `RequestMeter`** (`kernel/lin.rs`) — shared deterministic search/replay/scratch meter threaded through coupled solver & verifier passes.

### Wave 2 — Close `V6-Saturated` (`Δ`-Gate), Close `V5-SmallVault` (Unified 3-Arm E-Process), & Ship D2 Core (`State::at(k, v)`)
1. **Zero-Magic-Constant Three-Tier Proof-Delta Gate (`vantage.rs` `complement` mode):**
   - Extract deterministic `DraftFootprint` (`O(D)` cited/quantitatively echoed origins + `C(D)` explicit numeric/stance commitments).
   - Build verified minimal-support proof pool `P` (`|Supp(p)| >= 2`, independently replayed):
     - Coupled kernel proofs from `kernel::bridge::solve_world` (Farkas/MUS, Sheaf `H^1`, Tropical boundary, Tipping contact, Counterworld pair) + `DraftFinding` refutations + `ScopedStanceConflict` (for non-numeric open-ended vaults `bio1`/`eng1`/`geo1`/`strat1`).
   - **Three-Tier Lexicographic Filter `Δ(p, D)`:**
     - **Tier 1 (`DirectRefutation`):** `C(D) ∪ {φ(p)} ⊢ ⊥` — fires even when `Supp(p) ⊆ O(D)` (surgically rescues flawed saturated 4 KB drafts!).
     - **Tier 2 (`UncitedMinimalSupport`):** `Supp(p) ⊄ O(D)` and `C(D) ⊭ φ(p)` — fires on concise drafts missing a source/conflict; automatically silences saturated drafts that already covered all minimal origins without error!
     - **Tier 3 (`CounterworldSeparation`):** two verified feasible worlds agreeing on `O(D)` that diverge on a target `D` treated as determinate + discriminating observable outside `O(D)`.
   - **Strict Silence:** When filtered set is empty in `--complement` mode, emit `""` (`silent = true`, 0 tokens, zero soft-warning churn!).
2. **Unified 3-Arm Exact Dyadic-Rational Supermartingale + Synchronous Multi-Candidate Family (`kernel/evalue_align.rs` + `align.rs`):**
   $$E_t^{v6} = \frac{5}{8}\prod_{s \le t}(1+X_s) + \frac{1}{4}\prod_{s \le t}\!\left(1+\frac{X_s}{2}\right) + \frac{1}{8}\prod_{s \le t}\!\left(1+\frac{X_s}{4}\right)$$
   - Exact supermartingale under $\mathbb{E}[X_s \mid \mathcal{F}_{s-1}] \le 0$ ($X_s \in \{-1, 0, +1\}$); ties preserve wealth (`×1`); zero `i128` overflow up to 40 trials ($8 \cdot 4^{40} < 10^{25} \ll 1.7 \times 10^{38}$).
   - Passes `m = 1` at `W = 4, L = 0` (`23,697 / 2,048 ≈ 11.571 >= 10`), `m = 2` at `W = 5, L = 0` (`22.280 >= 20`), `m = 4` at `W = 6, L = 0` (`43.324 >= 40`), AND recovers from a loss (`W = 11, L = 1 ⇒ 11.904 > 10`).
   - Synchronous multi-candidate family shares disjoint held-out blocks across candidates `1..m` (exact e-BH FDR control under arbitrary cross-candidate dependence via linearity of expectation), unlocking `m >= 2` on 8-doc vaults while strictly forbidding discovery/test overlap and cross-block reuse.
3. **D2 Core — Bitemporal Replay `State::at(k, v)` (`state.rs`):**
   - Replays strictly complete committed batches `<= k` and resolves latest `Supersede`/`Withdrawal` visible at `k` with `effective_date <= v` (zero future leakage; batch reordering after `k` produces byte-identical state).
   - Enforces `StockPoint` vs `FlowInterval` discipline (never slicing a flow across proper sub-intervals without a licensed additive partition bridge; nonnegative cell pullbacks lowered into conic Farkas $z \ge 0$).

### Wave 3 — Frontier Algebraic & Active-Measurement Kernels (D4 Full + D1 Pruned + D3 Redesigned)
1. **D4 Full — Parametric Tropical Regime Boundary (`kernel/tropical.rs`):**
   - Edge weights $x_v - x_u \le a_e - b_e t$ (or strict `<`), exact first contact $t_* = \min_{C: B_C > 0} A_C / B_C$.
   - Single common-denominator scaled `i128` Bellman-Ford (zero `KRat` lcm compounding), immediate halt on zero-contact ($A_C = 0, B_C > 0 \Rightarrow t_* = 0$), strict-edge two-potential certificate (`pot_zero` strictly feasible at $t=0$, `pot_star` closed-feasible at $t_*$ ⇒ convex interpolation certifies $[0, t_*)$ while cycle $C^*$ refutes $t \ge t_*$). Linear $O(V + E)$ independent verifier.
2. **D1 Pruned — `Kind::Mul` Projection + Pairwise `CoprimeBase` Cancellation + AM-GM Cut (`kernel/sheaf_h1/coprime.rs`):**
   - Exact GCD-factored pairwise coprime base $G = \{g_1, \dots, g_m\}$ (`g_p <= max |b_k|` stays inside `i128` forever!).
   - Proves $\prod_k b_k^{z_k} \ne 1$ over all $\mathbb{R}_{>0}$ whenever $z^T A = 0$ and $\exists p : \sum_k z_k e_{kp} \ne 0$ using pure `i128` linear combinations (zero rational power explosion!).
   - Plus exact AM-GM sum/product contradiction check $4xy \le (x+y)^2$ when $x+y = s$ and $xy = p$ coexist.
3. **D3 Redesigned — Exact 1D/2D Dual Minimax Sensor Design + 2-Copy Polytope Simplex (`kernel/zonotope_pi/sensor_dual.rs`):**
   - Computes exact worst-case indistinguishable half-diameter $\rho(S) = \max_{\|d\|_\infty \le 1, |M_S d| \le \eta} g^T d = \min_\lambda (\|g - M_S^T \lambda\|_1 + \eta^T |\lambda|)$:
     - $q = 1$: exact $O(d \log d)$ sweep over $d + 1$ breakpoints $\{0\} \cup \{g_i/m_i\}$ (zero matrix inversions).
     - $q = 2$: exact $O(d^2)$ intersection over $\binom{d+2}{2} \le 561$ trivial $2 \times 2$ Cramer solves (beats greedy on complementary pairs like $z_1 + z_2, z_2$!).
     - Constrained worlds ($Ax=b, Cx \le h$): dispatches directly to existing exact rational simplex (`kernel/lin.rs`) on the 2-copy polytope $\{(x^+, x^-): Ax^\pm = b, Cx^\pm \le h, |H_S(x^+ - x^-)| \le 2\eta\}$.
   - Zero-trust replay verifies primal-dual equality $\frac{1}{2} c^T(x^+ - x^-) = \rho(S) = \text{dual}(\lambda^*)$ and full constraint feasibility of BOTH counterworlds $x^+, x^-$.
   - Wired into `onto world solve` / `onto_sim` AND Tier-3 `Δ`-Gate counterworlds.

---

## 3. Verification Gates (`V1–V14`)
- **Wave 1 Gate:** Historical `V8-Scale` (`>= 10/12` violation, `>= 10/12` exact tipping, `>= 10/12` counterfactual with `>= 5/6` Real & `>= 5/6` Pseudo, `0/12` clean FA) + `V11` paired real/pseudo (`0 pp` gap, `0` sibling leaks) + `LedgerScale-v2` (`>= 21/24`, `0/30` FP) + `WorldCode-3D` (`>= 34/40`, `0/40` FA).
- **Wave 2 Gate:** `V12` (`V6` `vantage --complement` beats Placebo on BOTH saturated `flash` AND concise `glm-5.4` drafts, `>= 90%` silence on clean saturated controls) + `V13` (exact finite-sample FDR `<= 0.10` enumeration under independent & correlated streams + non-zero 8-doc small-vault yield + `I1`/`I2` parity) + `D2` bitemporal zero-leakage & flow-slicing tests.
- **Wave 3 Gate:** `V14` exhaustive oracle panels (`D4` >= 44/48 exact vs exhaustive simple cycles on $V \le 8$; `D1` >= 44/48 exact & 0 `i128` overflow on 10-digit coprime inputs; `D3` >= 44/48 optimal pairs & 100% constraint-feasible counterworld replay; 0/32 accepted mutated certificates per panel) + full `V1–V10` cross-wave check on `fat LTO` binary.
