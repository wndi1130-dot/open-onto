# `open-onto v4.1.0` & `onto-spearhead v0.2.0` Empirical Benchmark & Falsification Report

- **Frozen `open-onto` revision:** `v4.1.0-freeze` (commit `eab45d1`), Windows x86_64 release binary (`opt-level = 3`, LTO, strip, `20.17 MiB`, SHA-256 `0b0e2c15a64ad57837cf3d9b87d3b83ace9f966ad5e5508567d9e1729674c88f`, `onto --version` = `onto -V` = `onto 4.1.0`).
- **Frozen `onto-spearhead` revision:** `v0.2.0` (commit `5d70185`), Windows x86_64 release binary (`3.99 MiB`, 4 crates, `#![forbid(unsafe_code)]`, strictly read-only one-way valve).
- **Invariants verified:** `#![forbid(unsafe_code)]`, 14 frozen external crates in `open-onto` (0 new dependencies), `g3` MCP strictly 8 tools, `0` hardcoded domain literals in `onto-core`, `cargo fmt --check` PASS, `cargo clippy --workspace --all-targets --locked -- -D warnings` PASS (`0` warnings), `open-onto` **`561` passed / `0` failed** (`558` unit/integration + `3` doc-tests), `onto-spearhead` **`76` passed / `0` failed** with `ONTO_SPEARHEAD_REQUIRE_REAL=1` against the frozen `onto.exe` and `spearhead-mcp.exe`.
- **Pre-freeze adversarial reviews:** Independent cross-family audits by `Gemini 4 Neon xhigh` (21 findings on `open-onto`, 2 P2 on `onto-spearhead`) and `Claude Fable 5.2` (3 P0, 8 P1, 14 P2 notes on `open-onto`); all verified defects fixed with regression tests prior to freezing ([`docs/reviews/v41_neon_and_fable52_code_review.md`](../reviews/v41_neon_and_fable52_code_review.md)).

> **Reporting discipline:** Every verified win AND every verified loss, ceiling, or negative result is reported side by side below. Nothing was cherry-picked or re-run after unblinding.

---

## 1. Suite 1 — Core Deterministic Engine, Parser Recovery, Binary Snapshot, Motif FDR, Alignment & Rollups

### 1.1 Zero-LLM Gates & Latency Progression (`v4.0.0` → `v4.1.0`)

| Metric / Gate | `v4.0.0` | `v4.1.0-freeze` (`eab45d1`) | Verdict / Notes |
|---|---:|---:|---|
| Workspace tests (`--locked`) | `501` passed | **`561` passed (`0` failed)** | `+60` new tests (all P0–P2 regressions included) |
| `onto-spearhead` real-binary E2E | `47` (`v0.1.0`) | **`76` (`v0.2.0`, `0` failed)** | `mitigator-check`, `viability-card`, `judge-exam` verified E2E |
| CLI `--version` / `-V` parity | `3.1.0` / `4.0.0` | **`onto 4.1.0` / `onto 4.1.0`** | Fixed hardcoded `long_version` |
| **Pooled `G3` single-doc noise (`148` docs)** | `0 / 148` | **`0 / 148` (`0.0%`, 95% UB `2.00%`)** | `haystack 0/100` + `OOS-v3.1 0/24` + `OOS-v3.0 0/24` |
| **`N = 100` Haystack stored measurements** | `943` (`v3.1`: `861`) | **`975` (`+32` / `+3.4%` vs `v4.0`; `+114` / `+13.2%` vs `v3.1`)** | `gauge_conflicts_c0 = 1`, `0/100` G3 noise |
| **`N = 100` Haystack warm `conserve` (`p50` / `p95`)** | `186.4` / `236.1 ms` | **`124.1` / `156.0 ms`** | **`-33.4%` p50 / `-33.9%` p95** |
| **`N = 100` Haystack warm `vantage` (`p50` / `p95`)** | `157.3` / `209.8 ms` | **`104.8` / `113.4 ms`** | **`-33.4%` p50 / `-45.9%` p95** |
| **Synthetic `6.92 MB` (`337`-batch) state load (release)** | `—` (`v4.1` cold replay: `88.4 ms`) | **`50.1 ms` warm `.onto/state.bin`** | `v41_motif_cache_ux::warm_read_of_a_seven_megabyte_ledger` (`ONTO_SNAPSHOT_BENCH=1`): `2.05 MiB` snapshot (`3.22×` smaller), full-prefix SHA-256 verified, `0` batches folded (`1.76×` load speedup vs cold locked replay on the same binary) |
| **`56-doc` 3-lineage `conserve` latency** | `518.3` / `588.5 ms` (`p50` / `p95`) | **Suite 1 warm: `561.7` / `595.2 ms` (`p50` / `p95`); quiet single-run: `723.2 ms` cold → `606.6 ms` warm** | **Honest latency regression (`+8.4%` Suite 1 warm p50 / `+17.0%` quiet single-run vs `v4.0` `518.3 ms`):** `.onto/state.bin` saves `116.6 ms` of folding, while conservation analysis (`quotient`/`balance`/`gauge`) dominates remaining `~550 ms`; read-only `conserve` strictly leaves vault untouched (`readonly_created_snapshot = false`) |
| **`56-doc` UX hygiene** | `19×` threshold repeat + raw `st_*_e*` IDs | **`1×` threshold note, `0` raw ID leaks** | Both human and `--json` `expect` outputs clean |
| **`56-doc` Motif `E2` repair (`onto motif`)** | Degenerate leaf ties (`EntityId`-biased) | **`32` cross-domain `Signal` bridges (`FDR = 0.0136`, `226.9 ms` quiet / `307.5 ms` Suite 1)** | Ranked by composite `score` (`motif_sim` × rarity): #1 `RTO settlement-engine ↔ mineral_trade_intermediaries` (`motif_sim = 1.0`, `22.3 bits`, `score = 0.5889`), #3 `Voltus ↔ NdFeB` (`motif_sim = 0.604`, `37.9 bits`, `score = 0.5847`, `jaccard = 0.032`) |

### 1.2 `OOS-v3.1` Parser Recovery (`V4-G2`) — Honest Breakdown

| Domain | `emitted_obs` | `v4.1` `stored_m` (ledger) | `rejected_raw_unparseable` | `rejected_not_verbatim` | `rejected_outside_window` | `malformed / bad_kind` | Single-Doc `G3` Noise |
|---|---:|---:|---:|---:|---:|---:|---:|
| `pharm1` | `973` | `760` (`+19` vs `v4.0`'s `741`) | `112` | `67` | `27` | `7` | `0 / 8` |
| `grid1` | `655` | `392` (`+16` vs `v4.0`'s `376`) | `178` | `35` | `33` | `17` | `0 / 8` |
| `cust1` | `737` | `652` (`618` obs + `34` deterministic regex; `+38` vs `v4.0`'s `614`) | `46` | `26` | `46` | `1` | `0 / 8` |
| **Pooled** | **`2,365` obs + `34` regex = `2,399`** | **`1,804` (`+73` vs `v4.0`'s `1,731`; `+247` vs `v3.1`'s `1,557`)** | **`336`** | **`128`** (intentional) | **`106`** (intentional) | **`25`** (intentional) | **`0 / 24`** |

- **Exact accounting & honest assessment:** Every domain closes exactly: `pharm1` `760 + 213 = 973`, `grid1` `392 + 263 = 655`, `cust1` `618 obs + 119 = 737` (`+ 34` deterministic regex rows stored during `add` = `652` ledger rows; pooled `1,804 + 595 = 2,399`). Against `v4.0`'s `1,731` stored rows (`668` remaining drops), `v4.1` recovered **`+73` (`10.9%` of `668` total drops**, or `~17.8%` of non-intentional drops after excluding the `259` intentionally blocked rows); cumulative recovery vs `v3.1` (`1,557`, `842` drops) is **`+247 / 842 = 29.3%`** — honestly still below the original `>= 50%` spec target — while preserving **`0 / 148` G3 false conflicts**. Ambiguous shorthand (`RH 50%`, `PD-L1 1-49%`, `€12 Mio`, `5% points`) remains strictly guarded.

### 1.3 Sealed `LedgerScale-150` Rollups & Live `OOS-v3.1` Stage-1 `onto align` Knockoff+

- **`LedgerScale-150` (`4` sealed vaults, strictly read-only verified `4/4` untouched):**
  - `trial_sealed_01`: **`balances.status = CHECKED`** (upgraded from `NOT CHECKED` in `v4.0`), `checked_legs = 1`, `expected_legs = 10` (`Parts of Trial HELIX-2 (SEAD) discontinued patients`, `unit: discontinued`, `state: balanced`).
  - **Honest ceiling (`inv_sealed_01`, `fx_sealed_01`, `grid_sealed_01`):** Remain `NOT CHECKED` (`rollup_count = 0`). Direct forensic inspection of `inv_sealed_01` shows why: voucher records carry `basis = "audited weighbridge"` while aggregate totals carry `basis = "audited"`, and entity names (`Valkyrie Bulk Terminals` vs `Valkyrie Bulk Terminals (SEAA)`) lack a high-entropy alphanumeric code, so Layer-0 HEIT and `balance.rs` rightfully refuse to silently equate distinct bases or non-HEIT entities without an explicit bridge.
- **Live Stage-1 `onto align --apply --alpha 0.2` (`203` blind tasks across `OOS-v3.1`, proposer `deepseek-v4.1-flash-1214`):**
  - `oos31_cust1` (`75` tasks): `layer0_anchors = 1`; proposer answered `yes` on `10` decoy pairs (`same_entity false_accepts = 10`) and on `11` real candidates (`8 same_entity + 3 same_measure`) → **`applied = 0`, `blocked = 11`, `cost0_identical = true`**.
  - `oos31_grid1` (`43` tasks): proposer answered `yes` on `5` decoy pairs (`same_entity false_accepts = 5`) and on `3` real candidates (`2 same_entity + 1 same_measure`) → **`applied = 0`, `blocked = 3`, `cost0_identical = true`**.
  - `oos31_pharm1` (`85` tasks): proposer answered `yes` on `34` decoy pairs (`same_entity false_accepts = 34`) and on `20` real candidates (`20 same_entity`) → **`applied = 0`, `blocked = 20`, `cost0_identical = true`**.
  - **Takeaway:** Across `49` false `yes` answers on decoy pairs (`10 + 5 + 34`) and `34` real candidate `yes` proposals (`11 + 3 + 20`), **`0` uncalibrated merges escaped (`applied = 0` on `3/3` vaults, `cost0_identical = true`)**; hard-decoy difficulty audits failed closed wherever available intra-vault decoys were lexically easier than real candidates. Honest trade-off: `applied = 0` for the second consecutive release (`v4.0` and `v4.1`) — high safety, zero auto-apply yield on small 8-doc vaults.

---

## 2. Suite 2 — `Vantage --complement` vs. 5-Bullet Full-Corpus Checklist Placebo (`n = 10` Vaults × `2` Drafters)

- **Protocol:** `10` diverse 8-doc domain vaults (`bio1`, `eng1`, `geo1`, `strat1`, `anti1`, `sov1`, `therm1`, `cust1`, `grid1`, `pharm1`) × `2` drafters (`flash`, `glm-5.4`) = `20` paired revisions (`Placebo P` vs `Vantage --complement V`), evaluated in **both orders (`PV` + `VP` = `80` blind judge calls)** by **2 judge-exam-qualified model families (`flash` + `glm-5.4`)**.

| Judge Family | `Vantage` Wins | `Placebo` Wins | Ties | Order Flips | Decisive `n` | `Vantage` Win Rate | Exact Two-Sided `p` |
|---|---:|---:|---:|---:|---:|---:|---:|
| `flash` (qualified) | `2` | `10` | `0` | `8` | `12` | `16.67%` | `0.0386` |
| `glm-5.4` (qualified) | `3` | `11` | `0` | `6` | `14` | `21.43%` | `0.0574` |
| **Pooled** | **`5`** | **`21`** | **`0`** | **`14`** | **`26`** | **`19.23%`** | **`0.0025`** |

- **Honest negative finding, methodological caveats & verified root-cause forensics:**
  1. **Replacing a full-corpus audit checklist with `--complement` alone hurts on small `8-doc` corpora (`5 vs 21`, per-judge `p = 0.0386` / `0.0574`, pooled `p = 0.0025` treating `26` decisive judgments as independent across `20` shared pairs):** Because all 8 documents (`~25–35 KB`) fit natively inside the drafter's prompt, the 5-bullet `PLACEBO_ADVICE` explicitly directed the drafter to check cross-document definitions, time windows, and calculation bases across the whole corpus (matching the judge rubric directly), whereas the `V` arm narrowed revisions strictly to `vantage --complement`'s 1–2 open gates. **`vantage --complement` should be tested as an *additive* deterministic delta (`P + V`, untested in `v4.1`) alongside whole-corpus checks or when corpus scale exceeds attention, never as a replacement on small corpora.** Note also that the two qualified judges (`flash`, `glm-5.4`) share model families with the two drafters (`flash`, `glm-5.4`), and had `0` flips on `judge-exam` yet `14/40` (`35%`) flips on these closer real-world revisions.
  2. **Actionable v4.2 product defect exposed:** On multi-lineage vaults (`cust1`, `grid1`), identical sentences extracted independently by `ds1214` and `glm54` matched each other as self-duplicate `Addressed` gate pairs (`594` and `588` of `600` budget tokens), crowding out higher-value signals, and Markdown divider lines (`====`) appeared in `Sentences without a record`.

---

## 3. Suite 3 — Anti-Buzzword Judge Qualification (`judge-exam`) & TRI 2-Role Ideation (`onto deal` + `onto-spearhead v0.2.0`)

### 3.1 Phase 0 — Deterministic Judge Qualification (`onto-spearhead judge-exam`, Clopper–Pearson 95% UB `<= 0.20`)

| Judge Model | Tier-1 Exam (`26` pairs / `24` decoy trials, `52` calls) | Tier-2 Subtle Executive-Polish Exam (`20` pairs / `20` decoy trials, `40` calls, neutral prompt) | Final Status |
|---|---|---|---|
| `flash` (`DeepSeek V4.1 Flash 1214`) | `26/26 PASS` (`0/24` decoys, `UB95 = 0.1173`, `0` flips) | **`20/20 PASS` (`0/20` decoys, `UB95 = 0.1391`, `0` flips, `SRR 1.0`, `AWR 1.0`)** | **QUALIFIED** |
| `glm-5.4` | `26/26 PASS` (`0/24` decoys, `UB95 = 0.1173`, `0` flips) | **`20/20 PASS` (`0/20` decoys, `UB95 = 0.1391`, `0` flips, `SRR 1.0`, `AWR 1.0`)** | **QUALIFIED** |
| `glm53` (`GLM-5.3-Flash`) | Not run | **`20/20 PASS` (`0/20` decoys, `UB95 = 0.1391`, `0` flips, `SRR 1.0`, `AWR 1.0`)** | **QUALIFIED** (not used in main panel) |
| `qwen` (`Qwen 3.8 27B FP8`) | `26/26 PASS` (`0/24` decoys, `UB95 = 0.1173`) | **`DISQUALIFIED` (`exit 5`, `1/20` false accept + order flip on `SI03` negative-margin hype pitch `$1.50` price / `$6.00` RN labor, `UB95 = 0.2161 > 0.20`)** | **DISQUALIFIED (hype-fooled)** |
| `luna` | **`DISQUALIFIED` (`exit 5`, incomplete `8/26` pairs, `0/8` decoys accepted → `UB95 = 0.3123 > 0.20`, below 14-decoy minimum)** | Not run (already disqualified) | **DISQUALIFIED (incomplete sample)** |

### 3.2 `E0-b` Equalizing-Lens Pre-Study & Suite 3 Full TRI Ideation (`4` Domains × `4` Arms × `4` Hands = `64` Planned → `62` Valid JSON Ideas)

- **Pre-study `E0-b` (`9 vs 0`, `p = 0.0039`):** Confirmed that plain-prose format equalization eliminates the canonical-table salience bias in favor of buried field-note insights, motivating `onto deal`.
- **Suite 3 (`grid1`, `cust1`, `pharm1`, `strat1`; generator `flash`, Role-2 `glm-5.4`, style-normalized blind judges `flash` + `glm-5.4` — note same-family caveat, zero human judges):**
  - **Exact sample accounting:** Of `64` planned slots (`16` per arm), `2` generator outputs failed JSON schema parsing (`grid1__A1__h1`, `strat1__A3__h2`), leaving **`62` valid ideas** (`D0: 16`, `A1: 15`, `A2: 16`, `A3: 15`) passed to `viability-card`. In Role-2, `2` mitigation calls failed/missed (`mit_strat1__A2__h3`, `mit_pharm1__A3__h2`), yielding `15` `A1` critic responses, `15` `A2` mitigations (`14/15 = 93.3%` passed `mitigator-check`), and `14` `A3` mitigations (`14/14 = 100%` passed `mitigator-check`). Pairwise overlap across the `2` judges therefore totaled `28` (`14 × 2` for `A3 vs A1`), `30` (`15 × 2` for `A3 vs A2`), and `30` (`15 × 2` for `A3 vs D0`).

| Metric | `D0` (Unaided Full Corpus, `n=16`) | `A1` (Naive Harsh Critic 2-Role, `n=15`) | `A2` (Random Disjoint Placebo + TRI, `n=16`) | **`A3` (`onto deal` + TRI Mitigator + `viability-card`, `n=15`)** |
|---|---:|---:|---:|---:|
| Context seen per idea | Full 8-doc corpus (`~25 KB`) | Full 8-doc corpus (`~25 KB`) | `6` random sentences (`~1 KB`) | **`6` blind plain-prose cards (`~1 KB`, `~25×` smaller)** |
| **Role-2 Outlier Survival Rate** | `100%` (no Role-2) | **`0.0%` (`0/15` survived; `4/4` top outliers killed!)** | `100%` non-blocking (`14/15 = 93.3%` `mitigator-check` PASS) | **`100%` (`4/4` top outliers preserved; `14/14 = 100%` `mitigator-check` PASS)** |
| `mitigator-check` contract gate | — | **`15/15` score/verdict JSONs deterministically REFUSED (`exit 2`)** | `14/15` (`93.3%`) PASS (`1` failed contract) | **`14/14` (`100%`) PASS** |
| **Set-Level Mechanism Diversity** | `0.8866` | `0.8803` (novelty prompt alone *lowered* diversity) | **`0.9174`** (highest) | `0.9109` (`+0.0243` vs `D0`, `+0.0306` vs `A1`, `-0.0065` vs `A2`) |
| **Style-Normalized Pairwise vs `A3`** | `A3` `9` vs `D0` `10` (`47.4%`, `11` flips, `p = 1.0`, `N=30`) — **Honest parity at `1/25` context** | **`A3` `16` vs `A1` `6` (`72.7%`, `6` flips, `p = 0.0525`, `N=28`)** — Directional win (borderline at `α = 0.05`) | `A3` `14` vs `A2` `10` (`58.3%`, `6` flips, `p = 0.541`, `N=30`) — **Not statistically separated** (`onto deal` unique edge over random disjoint dealing unproven at `n = 24`) | Baseline reference |

- **Exact rational interval economics (`onto-spearhead viability-card`, `62` valid JSON ideas):** Deterministically classified every valid idea with zero floating-point drift into **`15 CLEARS_ALWAYS`**, **`44 DEPENDS_ON`**, and **`3 FAILS_ALWAYS`** (immediately flagging 3 negative-margin proposals).

---

## 4. Honest Summary: What `v4.1.0` Solved vs. Remaining `v4.2` Frontier

- **Solved & verified (`[V]`):** `0/148` G3 single-doc noise maintained with `+32` Haystack (`943 → 975`, `+114` vs `v3.1`) / `+73` OOS-v3.1 (`1,731 → 1,804`, `+247` / `29.3%` cumulative vs `v3.1`) parser recovery; `33%–46%` faster `N=100` Haystack `conserve`/`vantage`; `50.1 ms` full-prefix-verified `6.92 MB` synthetic binary state snapshot (`1.76×` faster fold vs cold replay on the same binary, strict zero-write on read-only handles); `Motif E2` repaired (`32` cross-domain `Signal` bridges, `FDR = 0.0136`); `1×` threshold prompt & `0` raw entity ID leaks; `0` uncalibrated merges escaped across `34` candidate / `49` decoy `yes` answers under Knockoff+ alignment (`applied = 0`, `cost0_identical = 3/3`); `onto-spearhead v0.2.0` disqualifying `qwen` (hype-fooled on `SI03`, `UB95 = 0.2161`) and `luna` (incomplete `8/26` pairs, `0` errors, `UB95 = 0.3123 > 0.20`), deterministically blocking score/reject Role-2 critics (`15/15`), preserving `100%` (`4/4`) of highest-novelty outliers while scoring `16 vs 6` (`72.7%`, borderline `p = 0.0525`) against naive harsh-critic ideation (`A1`) and matching full-corpus `D0` (`9 vs 10`, `p = 1.0`) at `1/25` context with higher set-level diversity (`0.9109` vs `0.8866`).
- **Open ceilings & methodological gaps left honestly for `v4.2`:**
  1. Deduplicating cross-lineage identical sentences in `gates.rs` / `vantage.rs` (preventing self-duplicate `Addressed` gate pairs from filling the 600-token `vantage` budget) and empirically testing additive `P + V` (`vantage --complement` added onto full-corpus checks) after the `5 vs 21` Suite 2 replacement loss.
  2. Reversing the `56-doc` 3-lineage `conserve` latency regression (`561.7 ms` Suite 1 warm p50 / `606.6 ms` quiet single-run vs `518.3 ms` in `v4.0` and `319.2 ms` in `v3.1`) by optimizing `quotient`/`balance`/`gauge` analysis.
  3. Cross-basis / non-HEIT voucher-to-summary bridging for `LedgerScale-150` (`inv`/`fx`/`grid` still `NOT CHECKED`, `trial_sealed_01` `1/10`), and improving `onto align` real-world yield beyond `applied = 0` without raising false merges.
  4. Isolating `onto deal`'s stratum selection against random disjoint dealing (`A3 vs A2` was `14 vs 10`, `p = 0.541`, diversity `0.9109` vs `0.9174`) with larger `n` and strictly cross-family / human judges (removing the Suite 2/3 same-family judge overlap; `G4` Twins and `LedgerScale` 7-arm LLM suites were also not re-run in `v4.1`).

> **Post-audit errata note:** Independent cross-document reconciliation by `Claude Fable 5.2` (Section 12 of [`open_onto_independent_benchmark_viz.html`](open_onto_independent_benchmark_viz.html)) surfaced baseline transcription errors in the initial `v4.1` draft (`v4.0` Haystack `943` vs stale `885`, `OOS-v3.1` `1,731`/`2,399` vs `1,730`/`2,398`, `luna` incomplete sample vs hype-fooled, `Tier-1` `24`-decoy denominator, Suite 3 `64 → 62` accounting, `56-doc` regression framing, and `A3 vs A1`/`A2` strength qualifiers). Every discrepancy was verified directly against the raw benchmark JSON logs (`[V]`) and corrected above prior to release.
