# open-onto v3.0.0 — Independent Adversarial Code Review (Fable 5.2) & Resolution Log

- **Reviewer:** Claude Fable 5.2 (independent read-only adversarial audit)
- **Initial Verdict:** `BLOCK` — Critical 0, High 2 (`H1`, `H2`), Medium 3 (`M1`, `M2`, `M3`), Low 18
- **Post-Fix Status:** All 2 High (`H1`, `H2`), all 3 Medium (`M1`, `M2`, `M3`), and 4 high-impact Lows (`growth_base` year range, `PopulationMismatch` dedup, `horizon::numeric_conflicts` `period_grounded`, `pack::Draft::number` narrowest-interval matching) fixed with dedicated regression tests and full workspace verification (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace --locked`, `cargo build --release --locked`).

---

## Resolution Summary

| ID | Severity | Location | Finding | Resolution | Regression Test |
|---|---|---|---|---|---|
| **H1** | High | `scale.rs:166-176`, `scale.rs:217-232`, `conservation.rs:1631-1680` | When both `net` and gross `inflow`/`outflow` existed on a bridge, `scale.rs` placed `net` in `inflow` while still subtracting `outflow`, and `bridge_holes` computed `open + inflow + net - outflow`. | When `b.legs.contains_key("net")`, ignore `inflow` and `outflow` in `audit_bridges`, `audit_chains` (zero outflow cell), and `bridge_holes` (`close = open + net [+ reval]`). | `net_change_with_gross_flows_does_not_double_subtract_outflow` |
| **H2** | High | `crates/onto-cli/src/conserve.rs:193-199` | Unscoped `onto pack` admitted `sentence` hits without checking `h.origin.is_some_and(\|o\| o.can_be_evidence())`, letting `Origin::AgentText` into `"Evidence for:"`. | Enforced `h.origin.is_some_and(\|o\| o.can_be_evidence())` on `sentence` hits in `packet()`. | `agent_text_excluded_from_unscoped_pack_evidence` |
| **M1** | Medium | `crates/onto-core/src/lens.rs:173` | `stock_flow_consistent` checked `coverage.any()` (which includes `mix_decompositions`), falsely passing when zero stock-flow bridges ran. | Restricted pass gate to `coverage.stock_flow_bridges + coverage.chained_bridges > 0`. | `mix_only_vault_does_not_pass_stock_flow_consistent` |
| **M2** | Medium | `crates/onto-core/src/quantity.rs:47-77` | Fallback to `st.valid_from`/`st.valid_to` bypassed `period_grounded` because statement date qualifiers are not verified against supporting quotes. | Required `st.evidence.iter().any(\|e\| extract::period_grounded_in(&e.quote, &m.raw, &fallback))` before accepting statement-level fallback dates. | `ungrounded_statement_valid_from_does_not_bypass_period_grounding` |
| **M3** | Medium | `crates/onto-core/src/conservation.rs:2059-2069` | Fallback to `s.observations.get(&m.statement)` did not check `b.measurements.contains(&m.id)`, attributing later human-added measurements to an earlier model lineage. | Added `.filter(\|b\| b.measurements.contains(&m.id))` before inheriting `b.model_family`. | `human_added_measurement_on_observed_statement_keeps_unattributed_lineage` |
| **L-growth** | Low | `crates/onto-core/src/conservation.rs:1119-1132` | `per = "1000"` parsed as year `1000` in `growth_base()`. | Restricted leading year in `growth_base()` to `1500..=2500`. | `per_1000_is_not_parsed_as_growth_base_year` |
| **L-dedup** | Low | `crates/onto-core/src/conservation.rs:1866-1925` | Exact 2-part complement mismatch emitted duplicate `PopulationMismatch` findings. | Deduplicated pair mismatch emission per whole slot. | `two_part_complement_mismatch_emits_once` |
| **L-horizon** | Low | `crates/onto-core/src/horizon.rs:471-475` | `numeric_conflicts` did not skip `!m.period_grounded` measurements. | Added `!m.period_grounded` guard in `numeric_conflicts`. | Covered by `v30_conservation.rs` |
| **L-pack** | Low | `crates/onto-core/src/pack.rs:672-679` | First-overlap matching in `Draft::number` could consume a narrow draft number against a wide bundle value first. | Matched narrowest overlapping interval first (`min_by`). | Covered by `v30_conservation.rs` |

---

## Verbatim Fable 5.2 Review Output

> **판정: BLOCK** — Critical 0건, High 2건, Medium 3건이에요. High 두 건은 각각 몇 줄짜리 수정이라, 고친 뒤 그 diff와 시험만 다시 보면 돼요.
>
> - **검증 한계:** Bash가 거부돼 `git diff`, `cargo fmt --check`, `cargo clippy`, `cargo test`는 모두 안 돌렸어요. 아래는 전부 작업 트리를 직접 읽고 추적한 결과예요.
> - **전제 불일치:** HEAD가 곧 `23af0df`이고 v3.0 작업은 전부 미커밋이라 `23af0df..HEAD` diff는 비어 있어요. 그래서 작업 트리를 리뷰했고, v2.0 원본은 볼 수 없었어요.
> - **파일 수정:** 없어요.
>
> ### High
> - **H1 (`scale.rs:169-170`, `scale.rs:218-223`, `conservation.rs:1635-1648`):** 순증감(`net`)과 유출(`outflow`)이 함께 적히면 재고·흐름 식이 이중 계산됨. `legs`에 `net`이 있으면 세 곳 모두 `inflow`/`outflow`를 식에서 빼야 함.
> - **H2 (`conserve.rs:193-197`):** `onto pack`의 "Evidence for:"에 `Origin::AgentText` 문장이 출처 확인 없이 들어감. 문장 분기에 `h.origin.is_some_and(|o| o.can_be_evidence())` 추가 필요.
>
> ### Medium
> - **M1 (`lens.rs:173`, `scale.rs:152-154`):** `coverage.any()`에 `mix_decompositions`가 포함되어 믹스 분해만 돌아도 `stock_flow_consistent`가 PASS로 나옴. `stock_flow_bridges + chained_bridges > 0`만 봐야 함.
> - **M2 (`quantity.rs:62-69`):** 측정값에 자체 기간이 없으면 문장의 `valid_from`/`valid_to`로 대체해 기간 근거 확인이 우회됨.
> - **M3 (`conservation.rs:2059-2067`):** `lineage: None`일 때 `o.measurements.contains(&m.id)`를 확인하지 않고 원래 모델의 계보로 대체함.
>
> ### Confirmed Clean by Reviewer
> - Public export redaction (`conserve()` runs on redacted state), CSP LF-normalized SHA-256 hashing, Twin isolation (`twins`/`discharge` never open the store), `crux` 2-bit sign DP (verified against exhaustive enumeration over 400 random graphs), `gauge_conflict` Bellman-Ford + cycle extraction, `grade_and_fuse` permutation invariance (120 permutations), `checked_add` conservation balance, ledger `v1..v4` backward compat + `v > 4` refusal, `ObservationBlock` binding & proposal/queue refusal, and `M|` 5..9-field backward compatibility.
