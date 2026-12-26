# open-onto v2.0 통합 구현 블루프린트

- 작성: 수석 아키텍트(Opus 5.6), 2026-12-26
- 기준 코드: `.`, 커밋 `741eba5`(v1.1.0-astra-r2)
- 표기: `[V]` 이번에 파일을 직접 읽어 확인 · `[R]` 저장소 보고서·연구 문서에 적힌 값(재측정 안 함) · `[?]` 추정, 구현 때 확인
- **안 돌림:** `cargo build/test/clippy/fmt`, 벤치마크, 원장 재생, 브라우저 확인, 웹 검색. 이 문서의 Rust 조각은 컴파일하지 않은 명세예요.

---

## 0. 먼저 읽을 결론

1. **v2.0은 결함 해소가 절반이에요.** 부호 입력 경로가 없어서(H1) 인과·피드백·역설 모듈이 실제 볼트에서는 빈 입력을 받고, 통화 배수가 사라져서(H3) 보존 검산이 틀린 수를 받아요. 새 수학 모듈은 이 둘을 고친 뒤에만 뜻이 있어요.
2. **새 이벤트는 4개만 넣어요.** `HyperLink`, `Measurement`, `Frame`, `ScaleAnchor`예요. 연구 트랙 13~15가 제안한 나머지는 기존 `Item`·`ItemField`·`Formula`·`Expect`로 표현하거나 저장하지 않고 계산해요.
3. **구현 전에 막아야 할 재생 위험이 둘 있어요.**
   - `state.rs`의 `Resolve` 적용은 재생할 때마다 자동 판정식을 다시 돌려요. H3을 고치면 판정 결과가 달라질 수 있고, 그러면 **기존 볼트가 열리지 않을 수 있어요**(§1.4 L3).
   - `index.rs:286`의 `_ => return Ok(())`는 모르는 이벤트를 **조용히 버려요**. 새 이벤트를 원장에만 쓰고 색인에서 잃을 수 있어요(§2.5).
4. **전제 하나는 현재 사실과 달라요.** "5,000건에서 `<100ms`"는 읽기 명령에는 맞지만 `note`는 p50 113.0ms예요 `[R]`. 읽기와 쓰기 게이트를 나누고, 절감 작업을 별도로 넣었어요(§5.3).
5. **"압도"는 아직 근거가 없는 말이에요.** v1.1의 우위는 과제 1~3개의 결과이고 소형 모델은 Zero-Tool보다 평균 0.50점 낮았어요 `[R]`. §5.5 게이트를 통과한 범위만 공표해요.

### 발주 전제와 다르게 정한 것

| 발주 내용 | 이 문서의 결정 | 이유 |
|---|---|---|
| `HyperCombinator`(트랙 13은 `Conditional` 포함) | `AllOf`·`AnyOf`·`AtLeast`만 | `Condition` 역할을 항상 필수로 정의하면 `Conditional`은 `AnyOf`+조건과 같아요. 한 뜻에 표현이 둘이면 정규형이 아니에요. |
| `CohomologicalParadox H^1` | 이름은 유지, 문구는 "전역 부호 배정 불가"로 제한 | 인과 경로 두 개의 부호가 다르면 순효과가 **미정**이라는 뜻이지 논리 모순은 아니에요. |
| HO-PPR로 MRR과 recall@5 동시 향상 | 향상을 확인한 경우에만 기본값으로 승격 | v1.1의 MRR은 측정된 적이 없어요. |
| `HTML <130ms` | 상태를 적재한 뒤 배치·직렬화하는 엔진 시간으로 정의 | 5k 전체 접기 시간과 브라우저 첫 화면 시간은 따로 재요. |

---

## 1. v1.1 결함 전수 해소

공통 규칙: 결함마다 **고치기 전에 실패하는 시험**을 먼저 넣어요. 새 시험 파일은 `crates/onto-core/tests/v20_defects.rs`와 `crates/onto-cli/tests/v20_cli.rs`예요.

### 1.1 High

#### H1. 관계 부호를 넣을 길이 없음

- **위치 `[V]`:** `extract.rs:337-376`(`handle_link`), `extract.rs:473-479`(`parse_window`의 retain), `commands.rs:224-229`(잘린 창 판별), CLI·MCP에 `LinkAttr` 명령 없음.
- **추출 문법:** 부호를 family에 붙여요. `L|A|causes+|B`, `L|A|causes-|label|B`.
  - 끝에 필드로 붙이면 안 돼요. 짧은 형식 `L|A|causes|B|+`가 기존 4필드 형식 `[src,family,label,dst]`과 겹쳐 `+`가 목적지 이름이 돼요 `[V]`.
  - 부호를 모르면 붙이지 않아요. 기본값을 `Promotes`로 채우지 않아요.
  - `depends_on`의 부호는 `causal::edges`가 뒤집은 방향(B→A) 기준이에요. 프롬프트에 "B가 늘면 A가 느는가"라고 적어요.

```rust
/// "causes+" → (Causes, Some(Promotes)). 부호는 Causes·DependsOn에서만 허용해요.
fn parse_signed_family(raw: &str) -> Option<(LinkFamily, Option<Polarity>)> {
    let t = raw.trim();
    let (name, sign) = match t.chars().last() {
        Some('+') => (&t[..t.len() - 1], Some(Polarity::Promotes)),
        Some('-') => (&t[..t.len() - 1], Some(Polarity::Inhibits)),
        _ => (t, None),
    };
    let family = parse_family(name)?;
    (sign.is_none() || matches!(family, LinkFamily::Causes | LinkFamily::DependsOn))
        .then_some((family, sign))
}
```

- **같이 고칠 곳:** `Link` 바로 뒤에 `Event::LinkAttr`를 내보내고, `parse_window`에 `owned_links`를 추가해 버려진 링크의 속성도 함께 버려요. `commands.rs`의 잘린 창 판별은 `LinkAttr`·`HyperLink`·`Measurement`도 소유 진술로 따라가야 해요. 빠뜨리면 진술은 대기함에 있는데 속성만 승인돼요.
- **CLI:** `onto link add <src> <dst> --family causes [--polarity +|-] --statement <id>`, `onto link set <link_id> --polarity +|-|unknown [--note ..]`.
- **MCP:** 새 도구를 늘리지 않고 `onto_propose`에 `kind:"link_attr"`를 더해요. 에이전트 제안은 기존대로 대기함으로 가요.
- **시험:** `signed_family_short_and_full_forms_emit_link_attr`, `unsigned_link_stays_unsigned`, `dropped_window_link_drops_its_attr`, `cli_link_set_makes_force_balance_nonempty`(CLI로 넣은 부호만으로 `force_balance`가 비지 않아야 해요).

#### H2. `compare`가 근거 수준·단위·대상을 섞음

- **위치 `[V]`:** `view.rs:430-483`.
- **수정:**
  1. 대조 집합을 둘로 나눠요. `Grounded`는 `verified_alternatives`, `Signal`·`Contested`는 `recorded_alternatives`로 내고 "점검 전 기록"이라고 표시해요.
  2. 일치 조건은 값·차원에 더해 **대상 일치**예요. 초안의 같은 문장에 그 관측의 엔터티 이름이나 별칭, 또는 metric 낱말이 있어야 해요. 값만 맞으면 `value_only_matches`로 따로 내요.
  3. `unconfirmed_numbers`는 문자열 집합이 아니라 `(정규화 값, Dim)`으로 비교해요. `5%`와 `5`는 다르고 `5%`와 `5 percent`는 같아요.
- **시험:** `compare_reports_signal_values_as_recorded_not_verified`, `compare_same_number_different_subject_is_not_agreement`, `compare_percent_and_bare_number_are_distinct`.

#### H3. 통화 배수·분모 소실

- **위치 `[V]`:** `units.rs:402-408`. `currency.unwrap_or(suffix)` 때문에 `$3.2B`는 3.2 USD가 되고, 같은 줄에서 `$12/MWh`의 분모도 사라져요. `조원`·`억원`은 `prose_unit` 허용 목록에 없어 측정값 자체가 버려져요.
- **수정:** 배수는 `units.rs`의 새 순수 함수가 맡아요. 표는 §3.3에 있어요.

```rust
pub struct MoneyTail<'a> { pub multiplier: f64, pub currency: &'static str, pub per: Option<&'a str>, pub used: usize }
/// 통화 문맥(앞 기호 또는 뒤 통화 낱말)이 있을 때만 Some. 모르는 배수는 Err.
pub fn money_tail<'a>(prefix_currency: Option<char>, rest: &'a str) -> Result<Option<MoneyTail<'a>>, UnitError>;
```

- **지켜야 할 경계:**
  - `B`·`M`·`T`·`K`는 통화 문맥이 없으면 금액 배수로 읽지 않아요. `16 B`는 지금처럼 바이트예요.
  - `조`는 뒤에 통화 낱말이 있을 때만 배수예요. "3조"는 조 이름일 수 있어요.
  - 모르는 배수 거부는 **입력 지점**(CLI·추출)에만 넣어요. `check_event`와 재생 경로에 넣으면 옛 원장이 열리지 않아요.
- **시험:** `money_multiplier_table`(§3.3 표 전 행), `dollar_per_mwh_keeps_denominator`, `bare_b_is_bytes`, `percent_word_equals_percent_sign`, `jo_without_currency_is_not_money`, `econ_dollar_billion_no_longer_reads_as_dollars`.

#### H4. 동명 이종 자동 병합

- **위치 `[V]`:** 세 곳 모두 kind를 무시해요. `extract.rs:392-396`(키가 이름·문맥), `extract.rs:485-516`(`merge_chunks`), `extract.rs:575-600`(`link_existing_entities`).
- **수정:** 공용 판정 함수 하나로 통일해요.

```rust
enum KindMatch { Same, Refinable, Different }
fn kind_match(a: &str, b: &str) -> KindMatch {
    let (a, b) = (a.trim().to_lowercase(), b.trim().to_lowercase());
    if a == b { KindMatch::Same }
    else if a == "unknown" || b == "unknown" { KindMatch::Refinable }
    else { KindMatch::Different }
}
```

  - `Different`면 새 엔터티를 유지하고, `Identity{SameAs}` 후보를 `Queued{reason: MergeSuggested}`로 보내요. 자동 병합은 하지 않아요.
  - `entity_ids`가 소문자 이름만 키로 써서 `L|`의 끝점이 첫 엔터티로 붙어요. 이름이 둘 이상의 kind를 가리키면 끝점을 만들지 말고 `bad_line("ambiguous endpoint")`로 남겨요.
- **대가:** 병합이 줄면 다중 홉 회수율이 떨어질 수 있어요. §5.4의 다중 홉 8/10 하한으로 감시해요.
- **시험:** `same_name_different_kind_never_auto_merges`, `unknown_kind_refines_once`, `ambiguous_link_endpoint_is_a_bad_line`, `different_kind_enqueues_merge_suggestion`.

### 1.2 Medium

| ID | 위치 `[V]` | 수정 | 회귀 시험 |
|---|---|---|---|
| M1 | `commands.rs:581-585` | `known_clusters(&s)`와 사용자 입력의 **합집합**. 지금은 하나라도 주면 기존 군집이 전부 빠져요. | `cli_source_cluster_adds_to_known_clusters` |
| M2 | `causal.rs:300-376` | 간선 검사 예산 200,000회, 저장 순환 256개, `Report.truncated: bool`(`serde(default)`) 추가. SCC마다 부호 포텐셜을 먼저 구해 **음의 순환이 있는지**는 열거 없이 선형 시간에 정확히 답해요. 단일 고리는 예산에서 제외해요. | `k12_cycle_enumeration_is_bounded_and_flagged`, `truncated_scc_still_reports_exact_balancing_presence`, `parallel_six_ring_is_bounded` |
| M3 | `horizon.rs:228-331` | 아래 별도 설명 | `from_to_sentence_in_two_docs_has_no_conflict` 외 2개 |
| M4 | `search.rs:271-292` | 가점 전 1위를 기억하고, 다른 노드의 가점 후 점수를 `top·(1−1e-9)`로 제한해요. | `bonus_never_displaces_fused_rank_one` |
| M5 | `search.rs:517-543` | `ids.extend(set.iter().take(256))`는 ID 순서로 잘라요. 검색 적중 → 질의 낱말 겹침 → 최신 순으로 고르고, 상한은 512로 올려요. `Dossier.coverage{selected,total,truncated}`를 항상 내고 markdown에 "512/730건만 봤어요"를 표시해요. | `focus_over_limit_is_ranked_and_disclosed`, `econ2_290_statements_are_all_selected` |
| M6 | `sim.rs:424-471` | (노드, 부호)로 합치면 경로별 방문 기록이 사라져요. 4홉 단순 경로를 명시적 스택으로 열거하고 원점마다 확장 20,000회에서 멈춰요. 멈추면 `truncated:true`, 방향은 `ambiguous`예요. | `revisited_node_does_not_create_opposed_paths`, `opposed_simple_paths_still_found`, `propagation_budget_is_reported` |
| M7 | `calib.rs:39-67` | `resolved_expects(s)`를 추가해 `s.expects`×`s.resolutions`의 p를 채점해요. 기존 `n`·`brier`의 뜻은 유지하고 `Calibration.expectations: Option<ActorStats>`로 **따로** 내요. | `expect_probability_is_scored_separately`, `forecast_metrics_unchanged_by_expects` |

**M3 규칙.** 충돌로 부르려면 세 조건이 모두 필요해요.
1. 두 관측의 metric이 명시돼 있어요(`qualifiers.metric/attribute` 또는 `Measurement.metric`). 링크 label만 있으면 `ScopeQuestion`(Info)으로 낮춰요. label 기반 비교를 완전히 없애지는 않아요. 기존 황금 과제의 충돌 4/4를 지켜야 해요.
2. 같은 진술에서 나온 같은 키의 값은 **집합**으로 비교해요. 두 문서가 모두 {3.0%, 3.5%}면 충돌이 아니고, 집합이 서로소일 때만 후보예요.
3. basis가 한쪽에만 있으면 `basis 미상`으로 표시하고 단정하지 않아요.

추출 프롬프트의 한정어 요청에 `metric`, `basis`를 코어 공통으로 넣어요(시험: `missing_basis_is_flagged_not_asserted`, `disjoint_value_sets_conflict`). 비교 허용 오차는 고정 `1e-10`이 아니라 §3.3의 반올림 구간이 겹치는지로 바꿔요.

### 1.3 검색 미세 조정과 H·M의 의존 순서

H3 → H2·M3(값이 맞아야 비교가 뜻이 있어요), H1 → M6 → 시프, H4 → 다중 홉 재측정, L3 → H3 배포. **L3을 H3보다 먼저 넣어요.**

### 1.4 핵심 Low

| ID | 위치 `[V]` | 수정·시험 |
|---|---|---|
| L1 | `units.rs:276-281`, `main.rs:1180-1188` | `500ms`를 `number_prefix`로 숫자와 단위로 나눠요. `parse_cell_value`는 숫자로 시작하지만 단위를 모르면 `Text`로 조용히 저장하지 말고 `EXIT_USAGE`를 내요. 날짜꼴(`2026-01`)과 `text:` 접두어는 `Text`로 둬요. 시험 `glued_unit_is_a_measure`, `unknown_numeric_unit_is_usage_error`. |
| L2 | `crux.rs:33-43` | 낱말 차이는 진단력이 아니에요. JSON 이름은 호환용으로 남기되 `diagnosticity_basis: "lexical"\|"likelihood"`를 붙이고, 우도표가 있을 때만 `"likelihood"`를 써요(§3.4). 숫자가 다르면 무조건 0.75를 주는 규칙은 지워요. |
| **L3** | `state.rs:336-342`, `episode.rs:298-315` | 재생(`apply_event`)은 구조만 봐요(기대 존재, 중복, 시간). 독립 근거 재현 검사는 `Store::append_fast`의 잠금 구간에서 **새 배치에만** 실행해요. 시험 `replay_accepts_engine_resolution_after_rule_change`, `append_rejects_unreproducible_engine_resolution`. |
| L4 | `store.rs:289,328,354` | 버전 검사보다 `from_slice::<Batch>`가 먼저라 새 형식을 "깨진 JSON"으로 보고해요. 더 나쁜 것은 `salvage_torn_tail`이에요. 줄바꿈이 빠진 새 형식 끝줄을 파싱 실패로 보고 `torn-*.txt`로 옮긴 뒤 원장을 자르거든요. §2.4의 `decode_batch`로 통일해요. 시험 `future_version_is_version_error_not_corruption`, `future_version_tail_is_never_truncated`. |
| L5 | `sim.rs:237-249` | 깊이 초과 오류를 캐시해서 평가 순서에 따라 결과가 달라져요. 깊이 오류는 캐시하지 않고, 수식 의존 그래프를 위상 정렬해 평가해요. 시험 `deep_formula_is_order_independent`. |
| L6 | `calib.rs:51-63` | "첫 판정"이 아니라 "첫 결정적 판정"(correct·wrong 계열)을 써요. 예측 전에 결정적 판정이 있으면 지금처럼 제외해요. 시험 `partial_then_correct_is_scored`. |
| L7 | 시험 부재 | v1·v2 고정 원장을 넣어요(§5.2). |

---

## 2. 원장 형식 3

### 2.1 설계 규칙

1. **저장은 사실만, 해석은 계산해요.** 레짐 겹침, 규모 교차, PCH 단계, 역설 등급은 저장하지 않아요.
2. **진술이 뿌리예요.** 새 이벤트는 `ScaleAnchor`를 빼고 모두 `StatementId`를 가져요. 진술을 철회하면 파생 구조도 함께 비활성이 돼서 별도 철회 이벤트가 필요 없어요.
3. **기존 `Link`는 바꾸지 않아요.** 메모리에서 2항 하이퍼링크로 올려요. `HyperLink.refines`가 있으면 그 `Link`를 대체해 이중 계산을 막아요.
4. **같은 ID의 뒤 이벤트가 앞을 대체해요.** `LinkAttr`과 같은 규칙이에요.

### 2.2 타입 (`model.rs`)

```rust
pub const LEDGER_VERSION: u16 = 3;
pub const LEDGER_VERSION_V2: u16 = 2;
// ids! 매크로에 HyperLinkId, MeasurementId 추가

// ───────── 하이퍼링크 ─────────
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HyperRole { Cause, Agent, Condition, Inhibitor, Effect, Member }

/// 입력(Cause·Agent)에만 적용해요. Condition은 언제나 전부 필요해요.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum HyperCombinator {
    AllOf,
    AnyOf,
    /// 2 <= min_active < 입력 수. 1이면 AnyOf, 전부면 AllOf로 써야 해요.
    AtLeast { min_active: u16 },
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct HyperMember { pub role: HyperRole, pub entity: EntityId }

/// 빈 guard는 "제한을 적지 않음"이지 "항상 성립"이 아니에요.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegimeGuard {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_from: Option<PartialDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_to: Option<PartialDate>,
    /// 예: "exchange_rate_regime" -> {"fixed"}. 열쇠는 열린 문자열이고 코어는 뜻으로 분기하지 않아요.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub predicates: BTreeMap<String, BTreeSet<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecondsRange { pub lo: u64, pub hi: u64, pub raw: String }

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemporalDynamics {
    /// 원인 변화 → 결과 변화까지의 지연.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lag: Option<SecondsRange>,
    /// 결과가 편차를 메우는 조정 시간. 진동 판정에 함께 필요해요.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adjustment: Option<SecondsRange>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HyperLink {
    pub id: HyperLinkId,
    pub family: LinkFamily,
    pub combinator: HyperCombinator,
    /// 집합이라 중복과 순서 차이가 없어요.
    pub members: BTreeSet<HyperMember>,
    /// Effect 하나에 대한 부호. 모르면 None.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub polarity: Option<Polarity>,
    #[serde(default)]
    pub guard: RegimeGuard,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dynamics: Option<TemporalDynamics>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refines: Option<LinkId>,
    pub label: String,
    pub statement: StatementId,
}

// ───────── 수량 ─────────
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "snake_case")]
pub enum QuantityKind {
    Stock { at: PartialDate },
    Flow { from: PartialDate, to: PartialDate },
    Intensive {
        /// 분모의 이름(예: "매출", "인구 10만 명").
        per: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<PartialDate>,
        /// 합칠 때 쓸 가중 수량. 없으면 단순 평균도 합산도 거부해요.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        weight: Option<MeasurementId>,
    },
}

/// `units::Quantity`(계산값)와 구분하려고 Measurement라고 불러요.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Measurement {
    pub id: MeasurementId,
    pub statement: StatementId,
    pub entity: EntityId,
    pub metric: String,
    pub kind: QuantityKind,
    /// 인용문에 그대로 있는 표기. 구간은 여기서 Rust가 만들어요.
    pub raw: String,
    pub lo: f64,
    pub hi: f64,
    /// 배수를 풀어 낸 정규 단위(예: raw "3.2조원" → unit "KRW").
    pub unit: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub basis: Option<String>,
    /// 이미 뺀 항목의 metric 이름. 이중 차감 검사의 유일한 근거예요.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub net_of: BTreeSet<String>,
}

// ───────── 규모 ─────────
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScaleLevel { Micro, Meso, Macro }

/// 엔터티마다 하나. 분야별 이름표는 렌즈의 scale_labels에만 있어요.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScaleAnchor { pub entity: EntityId, pub level: ScaleLevel }

// ───────── 증거 틀 ─────────
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceDesign {
    #[default] Unknown, Anecdote, Observational, QuasiExperimental, Randomized, Synthesis,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SelectionRisk { Survivorship, SelfSelection, SelectiveReporting, Attrition }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Incentive { #[default] Unknown, Disinterested, FavorsClaim, AgainstInterest }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EpistemicFrame {
    pub statement: StatementId,
    #[serde(default)] pub design: EvidenceDesign,
    #[serde(default)] pub incentive: Incentive,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub selection: BTreeSet<SelectionRisk>,
    /// 분석에서 통제한 변수. 교란·콜라이더 감사의 조건 집합이에요.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub adjusted_for: BTreeSet<EntityId>,
}
```

`Event`에 `HyperLink(HyperLink)`, `Measurement(Measurement)`, `Frame(EpistemicFrame)`, `ScaleAnchor(ScaleAnchor)`를 더해요. `State`에는 `hyperlinks`, `measurements`, `frames: BTreeMap<StatementId, _>`, `scales: BTreeMap<EntityId, ScaleLevel>`를 더해요.

**정규형 근거:** 효과가 둘이면 하이퍼링크를 둘로 나눠요(같은 진술을 공유). 그래야 부호가 하이퍼링크마다 하나예요. PCH 단계는 `design`에서 계산해요. `Randomized`·`QuasiExperimental`은 L2, `Observational`은 L1, 그 밖은 미상이에요. L3은 자동으로 부여하지 않아요.

### 2.3 검증을 두는 곳

| 층 | 검사 | 실패 처리 |
|---|---|---|
| `check_event`(재생 포함) | 구조만: 유한값, `lo<=hi`, `SecondsRange.lo<=hi`, `Causes`·`DependsOn`이면 Effect 정확히 1개와 입력 1개 이상, 같은 엔터티가 입력과 Effect에 동시 등장 금지(자기 고리는 `Link`로), `AtLeast` 범위, polarity는 Effect가 있을 때만 | `Err` |
| `state::admit` | 참조 존재(진술·엔터티·`refines`·`weight`), `raw`가 그 진술의 인용문에 **글자 그대로** 있는지, `raw`를 다시 파싱한 값이 `lo/hi/unit`과 같은지 | Model이면 `Queue(CheckFailed)`, 참조가 없으면 `Reject` |
| `Store::doctor` | 재생된 원장의 끊긴 참조 | 경고만 |

현재 `admit`의 `other` 분기는 참조 검사 없이 받아들이므로 네 이벤트를 **명시적으로** 분기해야 해요. 에이전트가 제안하면 언제나 대기함으로 가요.

### 2.4 버전·호환

```rust
impl Event {
    pub fn min_version(&self) -> u16 {
        match self {
            Self::Queued { event, .. } => event.min_version(),
            Self::HyperLink(_) | Self::Measurement(_) | Self::Frame(_) | Self::ScaleAnchor(_) => 3,
            Self::LensSnapshot { lens, .. } => if lens.lens_schema >= 2 { 3 } else { 2 },
            // 기존 v1 갈래는 그대로. `_ => 2`는 지우고 v2 이벤트를 전부 나열해요.
            /* … */
        }
    }
}

/// 성공 경로에는 추가 비용이 없어요. 실패했을 때만 버전 머리를 봐요.
fn decode_batch(line: &[u8]) -> Result<Batch, StoreError> {
    #[derive(serde::Deserialize)]
    struct Head { v: u16 }
    match serde_json::from_slice::<Batch>(line) {
        Ok(b) if b.v <= LEDGER_VERSION => Ok(b),
        Ok(b) => Err(ApplyError::UnsupportedVersion(b.v).into()),
        Err(e) => match serde_json::from_slice::<Head>(line) {
            Ok(h) if h.v > LEDGER_VERSION => Err(ApplyError::UnsupportedVersion(h.v).into()),
            _ => Err(e.into()),
        },
    }
}
```

- `append_fast`는 이미 `canonical.v = 이벤트 min_version의 최댓값`으로 써요(`store.rs:388` `[V]`). 새 이벤트를 쓰지 않은 볼트는 v1/v2 줄로 남고 **v1.1 바이너리도 계속 열 수 있어요**.
- 새 이벤트를 쓴 볼트는 v1.1이 파싱 오류로 거부해요. 이미 배포된 바이너리는 고칠 수 없으니 릴리스 노트에 적어요. 첫 v3 이벤트를 쓸 때 CLI가 stderr에 한 번 알려요.
- `Lens`의 새 필드는 기본값일 때 직렬화를 생략해서 v1 렌즈 스냅샷이 바이트까지 같아야 해요.

### 2.5 색인 (`index.rs`, SCHEMA `"5"` → `"6"`)

| 이벤트 | `fact(kind, ref)` | 추가 투영 |
|---|---|---|
| `HyperLink` | `("h", statement)` | 구성원마다 `entity_links(id='["h",hid,eid]', src=eid, dst=NULL, stmt_id, body=NULL)`. `focused`가 body 없는 행을 Mention으로 읽으므로(`search.rs:566-570` `[V]`) 이웃 질의가 그대로 작동해요. 역할은 새 표 `hyper_member(hid, stmt, entity, role)`에 둬요. 같은 ID를 다시 쓰면 앞 행을 먼저 지워요. |
| `Measurement` | `("m", statement)` | 없음 |
| `Frame` | `("f", statement)` | 없음 |
| `ScaleAnchor` | `("z", entity)` | 없음 |

- `project_event`의 `_ => return Ok(())`를 지우고 색인하지 않는 이벤트를 이름으로 나열해요. 다음에 이벤트를 추가하면 컴파일러가 빠진 곳을 알려 줘요.
- `focused`와 `closure`는 선택된 진술에 `selected(c,&mut world,"h"|"m"|"f",ids)`를, 엔터티에 `"z"`를 불러와요.
- 시험: 기존 `randomized_500_event_tail_matches_full_rebuild_row_for_row`의 생성기에 새 이벤트 4종을 넣어요. 증분 색인과 전체 재구성이 행 단위로 같아야 해요.

### 2.6 추출 현실성

소형 모델이 채우지 못할 필드를 필수로 만들면 스키마는 비고 파싱 오류만 늘어요. 그래서 이렇게 나눴어요.

| 필드 | 누가 채우나 | 추출 줄 |
|---|---|---|
| 부호 | 모델 | `L\|A\|causes+\|B` |
| 다항 관계 | 모델(선택) | `H\|all\|폐업률+\|금리 상승; 매출 감소\|if 고정비 비중 높음\|unless 정책 자금` (`any`, `2of`도 가능) |
| 수량 | 모델은 표기만, **값·배수·구간은 Rust** | `M\|한국전력\|영업이익\|flow\|2025\|3.2조원` |
| basis·net_of·lag | 모델(선택) | 기존 `Q\|basis\|연결`, `Q\|net_of\|감가상각`, `Q\|lag\|6-18 months` |
| guard | `Q\|regime.<열쇠>\|<값>` | 같은 C의 H에 붙어요 |
| 규모·증거 설계·통제 변수 | **모델에게 요구하지 않아요** | 사람 CLI 또는 에이전트 대기함 |

- `Q|`는 이미 한정어 문법이라 수량에 쓰지 않아요 `[V]`.
- `H|`·`M|` 줄이 틀려도 같은 창의 `C|`·`L|`은 살아야 해요. 줄 단위 오류 처리는 지금 구조로 충분해요.
- **승격 조건:** 고정 응답 200창에서 새 줄의 문법 통과율이 90% 이상, 의미 정확도가 80% 이상(사람 표본 100줄)이고, 기존 `C|` 수율이 5% 넘게 줄지 않아야 기본 프롬프트에 넣어요. 못 넘으면 `--extract-rich` 옵션으로만 둬요.
- 새 점검은 필드가 없을 때 "실패"가 아니라 **"미상"**을 내요.

---

## 3. 결정론적 모듈 6종

공통 계약: `onto-core`는 시계·난수·네트워크를 쓰지 않아요. 순서는 `BTreeMap`이나 명시적 정렬로 고정하고, 모든 열거에 상한과 `truncated`가 있어요. 라이브러리 경로에 `unwrap`·`expect`를 쓰지 않아요. **새 의존성은 0개예요.** 두 크레이트 진입점에 `#![forbid(unsafe_code)]`를 유지해요.

### 3.1 `hyper.rs` — HyperCsr와 2단계 HO-PPR

**구조.** v1.1 검색 그래프는 이미 Sentence–Statement–Entity 이분 그래프예요. Statement를 하이퍼엣지로 보면 새 그래프를 만들 필요가 없어요. 결합자와 역할만 얹어요.

```rust
pub struct HyperCsr {
    // 이중 접속: 하이퍼엣지→꼭짓점, 꼭짓점→하이퍼엣지
    e_off: Vec<usize>, e_vtx: Vec<usize>, e_w: Vec<f64>, e_input: Vec<bool>,
    v_off: Vec<usize>, v_edge: Vec<usize>, v_w: Vec<f64>,
    gate: Vec<Option<u32>>, // 활성화에 필요한 입력 수. None이면 관문 없음
    alive_e: Vec<bool>, root_v: Vec<usize>,
}
pub struct HoParams { pub reset: f64, pub rounds: usize, pub gate_rounds: usize, pub floor: f64, pub active: f64, pub tol: f64 }
// 시작값: 0.5, 16, 4, 0.15, 1e-3, 1e-9
pub struct HoRank { pub vertex: Vec<f64>, pub edge: Vec<f64>, pub residual: f64, pub rounds: usize }
pub fn ho_ppr(g: &HyperCsr, seed_v: &[(usize, f64)], seed_e: &[(usize, f64)], p: &HoParams) -> HoRank;
```

**반복.** α = `reset`, `P`는 행 합이 1인 가중 전이예요.

```text
gate_e = 1                                     (관문 없는 엣지)
gate_e = ε + (1-ε)·min(1, 활성 입력 수/필요 수)²   (AllOf·AtLeast)

1단계 V→E:  x_e = α·r_e + (1-α)·Σ_v s_v·P(v→e)
2단계 E→V:  s_v = α·r_v + (1-α)·Σ_e gate_e·x_e·P(e→v)
마지막에 전체 합을 1로 정규화
```

- **활성:** `s_v > active·max(s)`. 검색에서는 결과에서 원인으로도 거슬러 가야 하므로 관문은 **입력에서 출력으로 가는 질량**에만 걸어요.
- **수렴:** 관문이 점수에 의존하면 비선형이에요. 처음 4회만 관문을 갱신하고 고정해요. 고정 뒤에는 한 바퀴마다 오차가 최대 `(1-α)²=0.25`배로 줄어서 남은 12회로 약 `6e-8`이 돼요. `residual`을 결과에 내요.
- **막힌 질량:** 누락을 허용하고 끝에 정규화해요. 고정된 관문에서는 질량을 시드로 되돌리는 방식과 같은 순위예요.
- **축퇴 성질:** `HyperLink`가 없으면 모든 관문이 1이고 v1.1 `ppr`과 고정점이 같아요. v1.1은 두 쪽을 동시에 갱신(Jacobi)하고 이 방식은 번갈아 갱신(Gauss–Seidel)하기 때문에, 12회에서 멈춘 값이 아니라 **수렴값**끼리 비교해요.

**1위 보호.** ① M4 상한을 적용하고, ② BM25 1위는 HO-PPR 1위이면서 BM25 3위 안인 문서만 밀어낼 수 있어요. ②는 개발 집합에서 켜고 끈 결과를 비교해 정하고 잠금 집합으로는 정하지 않아요.

**기본값 승격.** `--ppr`은 v1.1 경로로 두고 `--ho`를 추가해요. §5.4를 통과하면 `--ppr`이 HO 경로를 써요. 통과하지 못하면 `--ho`는 실험 옵션으로 남고 릴리스 문구에서 빠져요.

**한계:** 600노드, 진술당 이웃 200개, 깊이 4를 유지해요.

**시험:** `ho_ppr_without_hyperlinks_matches_converged_ppr`(1e-9), `allof_with_one_active_input_leaks_at_most_floor`, `anyof_is_ungated`, `retrieval_from_effect_reaches_causes`, `mass_is_one_after_normalization`, `withdrawn_statement_carries_no_mass`, `member_order_does_not_change_scores`.

### 3.2 `sheaf.rs` — 일관성 검사

#### Tier A: Z2 홀로노미

입력은 `causal::edges`를 일반화한 `SignedArc{from,to,sign,guard,statement,clusters}`예요. `Link`+`LinkAttr`와 `HyperLink`의 입력→효과 투영을 합치고, `refines`로 대체된 `Link`는 빼요. `AllOf` 투영에는 `partial_cause:true`를 붙여요. 단독 효과라고 말하지 않기 위해서예요.

**1단계 — 스패닝 포리스트로 거르기, `O(V+E)`.** 각 성분에서 부호 포텐셜 `σ(v)∈{±1}`을 정하고 남은 간선마다 `σ(u)·σ(v)=sign`인지 봐요. 전부 맞으면 부호 코사이클이 `H¹(G;Z2)`에서 0이고, **그 성분에는 부호가 엇갈리는 경로쌍이 없어요.** 간선을 레짐으로 줄여도 이 결론은 유지되므로 성분을 통째로 건너뛰어도 안전해요.

```rust
/// 성분마다 (균형 여부, 어긋난 현 하나). 부호 없는 간선은 제외하고 수를 세요.
pub struct Balance { pub component: Vec<usize>, pub balanced: Vec<bool>, pub witness: Vec<Option<usize>>, pub unsigned: usize }
pub fn holonomy(n: usize, arcs: &[(usize, usize, i8)]) -> Balance {
    let mut adj = vec![Vec::new(); n];
    for (k, &(a, b, _)) in arcs.iter().enumerate() { adj[a].push((b, k)); adj[b].push((a, k)); }
    let (mut comp, mut sigma) = (vec![usize::MAX; n], vec![0i8; n]);
    let (mut balanced, mut witness) = (Vec::new(), Vec::new());
    for root in 0..n {
        if comp[root] != usize::MAX { continue; }
        let c = balanced.len();
        balanced.push(true); witness.push(None);
        comp[root] = c; sigma[root] = 1;
        let mut stack = vec![root];
        while let Some(u) = stack.pop() {
            for &(v, k) in &adj[u] {
                let want = sigma[u] * arcs[k].2;
                if comp[v] == usize::MAX { comp[v] = c; sigma[v] = want; stack.push(v); }
                else if sigma[v] != want && balanced[c] { balanced[c] = false; witness[c] = Some(k); }
            }
        }
    }
    Balance { component: comp, balanced, witness, unsigned: 0 } // unsigned는 호출자가 채워요
}
```

**2단계 — 불균형 성분에서만 증거 찾기.** 기본 순환을 그대로 보고하면 원천이 여럿인 고리처럼 인과적으로 뜻이 없는 경우가 섞여요. 대신 M6에서 고친 4홉 단순 경로 열거로 **같은 출발·같은 도착·반대 부호** 쌍만 찾고, 경로를 따라 guard 교집합을 들고 가요.

| 등급 | 조건 | 사용자 문구 | 태그 |
|---|---|---|---|
| `RegimeBoundary` | 반대 부호, 두 경로의 guard가 확실히 서로소 | "조건이 달라서 둘 다 맞을 수 있어요" | Signal, 충돌 수에 넣지 않음 |
| `DirectClash` | 길이 1 대 1, guard 겹침 | "같은 조건에서 직접 부호가 반대예요" | Contested |
| `CohomologicalParadox` | 한쪽 이상이 길이 2 이상, guard 전체 교집합이 비지 않음 | "각 관계는 따로 성립해도 전역 부호를 정할 수 없어요. 순효과는 크기를 재야 알아요" | Contested, 근거 군집이 0인 간선이 있으면 Spark |
| `RegimeUnknown` | 한쪽에만 있는 조건 열쇠가 결과를 가름 | "조건이 적히지 않아 판정을 미뤄요" | Signal |
| `BalancingLoop` | 유향 순환의 부호 곱이 −1 | "균형 피드백이에요. 모순이 아니에요" | §3.4로 전달 |
| `OrderParadox` | `Precedes`·`IsA`·`PartOf`의 유향 순환, guard 겹침 | "순서나 포함 관계가 스스로를 가리켜요" | Contested(실제로 함께 성립할 수 없음) |

- guard 겹침은 `Disjoint | Overlaps | Unknown`의 3값이에요. 진술의 `valid_from/to`도 교집합에 넣어요.
- `H¹` 표현은 상세 화면에만 쓰고, 첫 문장은 위 표의 쉬운 문구를 써요.
- `crux::from_findings`는 출발점마다 전파를 돌리고 있어요(`crux.rs:131-160` `[V]`). 균형 성분을 건너뛰면 이 비용도 줄어요.

#### Tier B: 구간 격자 위 Tarski 연산자

수치 관측을 구간으로 두고 관계식으로 계속 좁혀요. 좁히기만 하므로 단조롭고, 빈 구간이 나오면 함께 참일 수 없다는 뜻이에요.

```rust
pub enum LatticeInterval { Empty, Range { lo: f64, hi: f64 } } // ±∞ 허용. units::Interval은 무한대를 거부해요
pub enum Relation {
    Equal { a: usize, b: usize },
    Sum { total: usize, parts: Vec<usize> },
    Product { out: usize, a: usize, b: usize },
    Bridge { open: usize, close: usize, inflow: usize, outflow: usize, reval: Option<usize> },
}
pub struct Clash { pub cell: usize, pub trail: Vec<StatementId>, pub relations: Vec<usize> }
pub struct Tarski { pub cells: Vec<LatticeInterval>, pub clashes: Vec<Clash>, pub rounds: usize, pub converged: bool }
pub fn tarski(cells: Vec<Cell0>, relations: &[Relation], max_rounds: usize) -> Tarski; // 기본 32
```

- 관계는 **명시된 것만** 써요: `Formula`, 같은 엔터티·metric·기간·basis의 `Equal`, `Intensive.weight`, 기간이 맞는 저량·유량. 문장에서 덧셈 관계를 추측하지 않아요.
- 셀마다 마지막으로 좁힌 관계와 직전 원인을 저장해 빈 구간까지의 진술 사슬을 돌려줘요. 증거 없는 "모순"은 내지 않아요.
- 순환 관계는 천천히 수렴할 수 있어요. 상한에 걸리면 `converged:false`이고, 그때도 이미 비워진 구간은 유효해요.
- 부동소수점 오차로 거짓 공집합이 나지 않게 비교에 상대 여유 `1e-9`를 둬요.

#### β₁ 구조적 구멍 → `[⚡]` 탐색 제안

`β₁ = E − V + C − rank(∂₂)`이고 2차 면은 한 진술이나 하이퍼링크에 함께 나온 엔터티 삼각형이에요. F2 축약으로 `∂₂`의 피벗을 만든 뒤 기본 순환을 줄여서 0이 아니면 실제로 메워지지 않은 고리예요.

- **상한:** 초점 부분 그래프만, 간선 4,000개, 삼각형 20,000개. 넘으면 계산하지 않고 `bounded:true`를 내요.
- **출력:** 길이 4~6, 독립 출처 군집 2개 이상, 최대 5개, 언제나 `EpistemicTag::Spark`예요. 문구는 "이 넷을 함께 다룬 근거가 없어요. 빠진 연결이 있는지 찾아볼까요?"예요.
- 이 고리가 "가장 작은 대표"라고 말하지 않아요. 점수·순위·판정에도 쓰지 않아요.

**시험:** `balanced_graph_skips_path_search`, `disjoint_regimes_are_a_boundary_not_a_clash`, `three_edge_paradox_needs_joint_overlap`, `negative_directed_cycle_is_a_loop_not_a_paradox`, `precedes_cycle_is_order_paradox`, `multi_source_negative_cycle_is_not_reported`, `tarski_sum_clash_returns_statement_trail`, `tarski_round_cap_sets_unconverged`, `filled_triangle_has_no_hole`, `square_without_joint_statement_is_one_spark`.

### 3.3 `units.rs` + `scale.rs` — 배수와 보존

#### 배수 표 (`units.rs`)

| 표기 | 값 | 조건 |
|---|---|---|
| `K`, `k`, `thousand`, `천` | 1e3 | 통화 문맥 |
| `만`(`만원`) | 1e4 | 통화 낱말이 뒤따름 |
| `M`, `MM`, `mn`, `million`, `백만` | 1e6 | 통화 문맥 |
| `억`(`억원`, `억 달러`) | 1e8 | 통화 낱말이 뒤따름 |
| `B`, `bn`, `billion`, `십억` | 1e9 | 통화 문맥(없으면 `B`는 바이트) |
| `T`, `tn`, `trillion`, `조`(`조원`, `조 달러`) | 1e12 | 통화 문맥 |
| `%`, `percent`, `퍼센트`, `프로` | 1e-2 | 항상. `프로`는 숫자에 붙었을 때만 |
| `bps`, `bp` | 1e-4 | 비율 차이로만. `%`와 더할 때 경고 |
| `%p`, `pp`, `퍼센트포인트` | 별도 차원 | `%`와 같은 값으로 취급하지 않음 |

- 통화 낱말: `원·달러·유로·엔·위안`과 ISO 3자 코드. 한 칸 띄어쓰기(`3.2조 원`)를 허용해요.
- 복합 표기 `3조 2,000억원`은 큰 배수부터 내려가는 순서일 때만 합쳐요.
- 통화 사이 환산은 계속 하지 않아요. 환율은 명시한 수량이어야 해요.
- **반올림 구간:** `raw`의 마지막 표시 자리 절반을 폭으로 써요. `3.2조원`은 `[3.15, 3.25]조`예요. 정수는 ±0.5, `약`·`about`·`~`가 붙으면 ±5%로 정해요. 셋 다 `precision_rule`로 출력해요.

#### 보존 규칙 (`scale.rs`)

```rust
pub enum AuditCode { StockAddedAcrossTime, IntensiveSummed, FlowWindowMismatch, StockFlowResidual, DoubleDeduction, MixReversal, ScaleBridgeMissing }
pub struct AuditFinding { pub code: AuditCode, pub level: Severity, pub statements: Vec<StatementId>, pub arithmetic: String, pub residual: Option<Interval> }
```

| 검사 | 식·조건 | 출력 조건 |
|---|---|---|
| 저량·유량 | `S₁ − S₀ − (유입 − 유출) − 재평가 = R`, 구간 연산 | `0 ∉ R`이면 불일치. 재평가 항이 없으면 "재평가·범위 변경 가능"을 붙이고 Info |
| 유량 기간 | 비교하는 두 유량의 창 길이·겹침 | 창이 다르면 비교를 멈추고 연율화 여부를 물음 |
| 강도량 합산 | `Intensive`를 더하거나 평균 | `weight` 없으면 거부 |
| **이중 차감** | 수식이나 비교에서 `M`에서 다시 빼는 항목의 metric ∈ `M.net_of` | Warning, 두 진술과 계산식을 함께 표시 |
| Simpson 분해 | `Δ = Σ w̄ᵢΔrᵢ + Σ r̄ᵢΔwᵢ`, 중점 가중이라 잔차가 정확히 0 | 모든 `Δrᵢ`와 `Δ`의 부호가 반대면 `MixReversal` |
| 규모 다리 | 규모가 다른 엔터티를 잇는 `Causes`에 집계 근거(`PartOf` 경로나 가중 수량) 없음 | Info. 미시 관측을 거시 주장으로 옮길 때 표시 |

공학 검산은 `onto sim law`에서 명시적으로 부를 때만 계산해요.

| 법칙 | 식 | 전제를 반드시 출력 |
|---|---|---|
| Little | `L = λW` | 안정 상태, 같은 경계·같은 기간 |
| USL | `X(N)=λN/(1+α(N−1)+βN(N−1))`, `N*=√((1−α)/β)` | β>0, 0≤α<1. β=0이면 유한한 정점이 없다고 답함 |
| 팬아웃 꼬리 | `P=1−(1−p)ⁿ` (p=0.01, n=100 → 0.634) | 독립 가정. 공유 병목이면 틀릴 수 있음 |

**Econ-2 재발 방지:** v1.1은 감가상각을 이미 뺀 영업이익 증분을 상각률 16.7%와 다시 비교했어요 `[R]`. `net_of={"감가상각"}`이면 `DoubleDeduction`이 나가고 소형 모델용 화면의 계산 줄 바로 위에 "이미 뺀 값이에요"가 붙어요. `net_of`를 모르면 "영업이익은 보통 감가상각을 뺀 값"이라는 회계 지식을 코어에 넣지 않고, `finance.toml`의 프롬프트가 `net_of`를 묻게 해요.

**시험:** `mix_identity_has_zero_residual`(결정론적 LCG 표본 1,000개, 1e-9), `simpson_reversal_golden`, `rounding_width_prevents_false_stock_flow_clash`, `operating_profit_net_of_depreciation_flags_double_deduction`, `intensive_sum_without_weight_is_refused`, `usl_peak_and_zero_beta`, `fanout_tail_golden`, `percentage_point_is_not_percent`.

### 3.4 `dynamics.rs` + `manifold.rs`

#### 인과 감사

- **Bayes-Ball:** 정수 인덱스 인접으로 `(노드, 방향)`마다 한 번만 방문해 `O(V+E)`예요. DAG에서만 유효하므로 SCC 안의 변수는 `CyclicUndetermined`로 답을 거부해요.

```rust
pub struct Dag { pub parents: Vec<Vec<usize>>, pub children: Vec<Vec<usize>> }
/// z로 조건화했을 때 x와 활성 경로로 이어진 꼭짓점.
pub fn active_reach(g: &Dag, x: usize, z: &[bool]) -> Vec<bool> {
    let n = g.parents.len();
    let mut anc = z.to_vec(); // z와 그 조상
    let mut stack: Vec<usize> = (0..n).filter(|&i| z[i]).collect();
    while let Some(v) = stack.pop() {
        for &p in &g.parents[v] { if !anc[p] { anc[p] = true; stack.push(p); } }
    }
    let (mut seen, mut out) = (vec![[false; 2]; n], vec![false; n]);
    let mut queue = vec![(x, 0usize)]; // 0: 자식에서 올라옴, 1: 부모에서 내려옴
    while let Some((v, d)) = queue.pop() {
        if std::mem::replace(&mut seen[v][d], true) { continue; }
        if !z[v] { out[v] = true; }
        if d == 0 && !z[v] {
            queue.extend(g.parents[v].iter().map(|&p| (p, 0)));
            queue.extend(g.children[v].iter().map(|&c| (c, 1)));
        } else if d == 1 {
            if !z[v] { queue.extend(g.children[v].iter().map(|&c| (c, 1))); }
            if anc[v] { queue.extend(g.parents[v].iter().map(|&p| (p, 0))); }
        }
    }
    out
}
```

- 뒷문 검사는 x에서 나가는 간선을 지운 그래프에서 `y`가 도달되는지 봐요. 조건 집합은 `Frame.adjusted_for`예요.

| 출력 | 조건 |
|---|---|
| `OpenBackdoor` | 통제 뒤에도 뒷문 경로가 남음. 공통 원인을 이름으로 보여 줌 |
| `ColliderOpened` | 통제하지 않으면 닫혀 있던 경로가 통제 때문에 열림 |
| `DescendantAdjusted` | 통제 변수가 x의 자손(매개 변수 포함) |
| `RungGap` | 진술은 `Causes`인데 활성 근거의 최고 단계가 L1이고, 통제 정보가 없거나 뒷문이 열림 |

문구는 언제나 "원장에 적힌 그래프 기준"으로 한정해요. 적히지 않은 교란은 볼 수 없다고 함께 알려요.

#### 지연 진동

균형 고리(부호 곱 −1)에서 지연 τ와 조정 시간 T가 **둘 다** 있을 때만 `k=1/T`로 판정해요. 한 단계 지연 고리 `dx/dt=−k·x(t−τ)`에서 `kτ > 1/e`면 진동, `kτ > π/2`면 발산이에요. 구간 전체가 경계를 넘으면 단정하고, 걸치면 "값에 따라 달라져요"라고 해요. 여러 상태가 있는 실제 시스템을 이 한 단계 모형으로 줄였다는 전제를 출력해요. τ나 T가 없으면 경고하지 않고 "지연을 모르겠어요"라고 해요.

#### `sim manifold`

`onto sim manifold <inquiry> --x <criterion>[@option]=lo..hi --y ... [--grid 41]`. 값 축과 가중치 축을 모두 지원해요.

1. `CompiledRank`가 `score::rank_with_weights`의 입력을 배열로 풀어 한 번만 준비해요. 셀 값 축은 정규화 최소·최대를 다시 계산해야 하므로 그 기준만 재계산해요.
2. 격자마다 `Winner(option)` 또는 `Contested(set)`를 붙여요. 1위 가능 구간을 가진 선택지가 둘 이상이면 Contested예요. 모두 제약에 걸리면 `Infeasible`이에요.
3. 이웃 라벨이 다른 격자 변에서만 8회 이분해요. 이분 도중 제3의 라벨이 나오면 그 변을 `multi_boundary`로 표시하고 양 끝 라벨을 추측하지 않아요.
4. 41×41의 최악 평가는 `1,681 + 3,280×8 = 27,921`회예요.

`CompiledRank`는 두 번째 순위 구현이라 갈라질 위험이 있어요. `compiled_rank_equals_score_rank_on_500_random_inputs`가 순위 구간까지 완전히 같음을 확인해야 해요. 다르면 원본 `rank`를 쓰고 격자를 21로 낮춰요.

#### 반증 징후 순위

입력은 `Test` 역할 항목의 `ItemField`예요. 열쇠는 `likelihood:<option_id>:<outcome>`, 값은 기존 `FieldValue::Measure`를 써요. 새 이벤트는 필요 없어요.

- 가설마다 결과 우도 합이 `1±1e-6`이어야 해요. 틀리면 정규화하지 않고 거부해요.
- 순위: `EIG = H(π) − Σₒ p(o)·H(π|o)`. 비용 필드가 있으면 `EIG/비용`을 써요. 사전확률이 없으면 균등이라고 표시해요.
- 경쟁 가설 둘에는 Chernoff 정보 `C = −min_{0≤λ≤1} ln Σₒ p₀^λ p₁^{1−λ}`와 `n ≈ ln(1/ε)/C`를 함께 내요. 독립 반복 관측일 때만 뜻이 있다고 적어요.
- 우도가 가정이면 `assumed_likelihood:true`예요. **금액 가치(EVSI)는 출력하지 않아요.**

**시험:** `collider_opens_only_when_adjusted`, `confounder_blocked_by_adjustment`, `cyclic_query_is_refused`, `rung_gap_needs_observational_only`, `delay_thresholds_straddle_is_undetermined`, `missing_adjustment_time_is_silent`, `manifold_contested_corridor_golden`, `third_label_marks_multi_boundary`, `likelihood_rows_must_sum_to_one`, `identical_likelihoods_have_zero_eig`.

### 3.5 `view.rs` + 렌즈

#### 화면 둘

`view --profile`은 지금 `expert`만 받아요. CLI의 `value_parser`(`main.rs:238`)와 `g3::call`(`g3.rs:62`) 양쪽에 값을 더해요 `[V]`. `expert`는 하위 호환으로 둬요.

| | `rail` (소형 모델) | `cuboid` (프런티어 모델) |
|---|---|---|
| 목적 | 한 줄로 이어진 계산을 틀리지 않게 | 빈 곳과 충돌을 넓게 보기 |
| 토큰 상한 | 1,800 | 6,000 |
| 순서 | ① 질문 ② 답을 바꾸는 계산 1개와 완성된 수식 ③ 이미 뺀 항목·기간·단위 주의 ④ 가장 큰 쟁점 1개 ⑤ 반대 근거 1개 ⑥ 뒤집을 관측 1개 ⑦ 쓰면 안 되는 단정 | ① 현재 결론과 조건 ② 5축 표 ③ 쟁점·역설 ④ 결정 경계 ⑤ 반증 순위 ⑥ 빈 칸 목록 |
| 표시 | 모든 문장에 `[✓][🔎][⚖️][⚡]` 중 하나 | 칸마다 근거 군집 수와 태그 |

- **5축:** 규모 × 시간(지연 포함) × 레짐 × 증거 단계 × 수량 종류. 채워진 칸만 내고, 비어 있는 칸은 "근거 없음"으로 최대 8개를 나열해요. 비었다는 사실과 "없다"는 사실을 섞지 않아요.
- **`rail`의 계산:** 수식은 Rust가 계산한 값과 단위를 그대로 넣고 모델에게 재계산을 시키지 않아요. 감사가 `Warning`이면 수식보다 앞에 와요.
- **예산:** 상한을 넘으면 ⑤→④ 순서로 줄이고 줄인 항목 수를 표시해요. ③과 ⑦은 줄이지 않아요.
- v1.1 소형 모델의 감점은 표시 없는 단정 3건에서 나왔어요 `[R]`. `compare`는 초안에서 태그 없는 수치 문장을 `untagged_assertions`로 돌려줘요. 문장 문체는 채점하지 않아요.

#### 렌즈 형식 2 (`model.rs`)

```rust
fn one() -> u16 { 1 }
fn is_one(v: &u16) -> bool { *v == 1 }
// Lens에 추가
#[serde(default = "one", skip_serializing_if = "is_one")]
pub lens_schema: u16,
#[serde(default, skip_serializing_if = "Option::is_none")]
pub tensor: Option<LensTensor>,

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LensTensor {
    pub scale_labels: BTreeMap<ScaleLevel, String>,
    #[serde(default)] pub regime_keys: Vec<String>,
}
```

- **새 점검 7개**는 이름과 구현 모두 분야 중립이에요: `scale_bridge_valid`, `lag_declared`, `stock_flow_consistent`, `no_double_deduction`, `selection_risk_noted`, `rung_matches_claim`, `has_rival_test`. `lens_schema=1` 렌즈가 새 점검을 쓰면 로딩 오류예요.
- `lens::warnings`는 불리언 대신 `Pass | Fail | Unknown`을 써요. `Unknown`은 Info로 내고 `--lens-strict`에서도 종료 코드를 바꾸지 않아요.
- **합성:** `Lens::load_spec(dir, "finance+geopolitics")`가 `+`로 나눠 최대 3개를 읽어요. 이름 검사 자체는 완화하지 않아요. 슬롯·한정어·버킷은 처음 나온 순서의 합집합이고, 같은 `(code, slot)` 점검은 더 강한 level과 더 큰 min을 써요. 같은 슬롯의 역할이 다르면 오류예요. 규모 이름표는 `finance: 기업 / geopolitics: 행위자`로 함께 적어요. 이름은 합성 문자열이고, 스냅샷에 합성 결과 전체를 저장해 재생이 파일에 의존하지 않아요.
- **편향 0건 게이트:** 코어 소스의 문자열 상수에 5개 렌즈 이름과 분야 용어가 없는지 시험해요. 예외는 내장 렌즈 등록부 한 곳이에요. 코어 실행 중에 금칙어를 검사하는 기능은 만들지 않아요.

#### 렌즈 5종 (전문)

```toml
# lenses/finance.toml
lens_schema = 2
name = "finance"
title = "Finance & Economy"
description = "저량·유량·비율을 나누고, 이미 뺀 항목과 기간을 맞춘 뒤 경쟁 가설을 가르는 관측을 찾아요."
slots = ["option", "criterion", "claim", "observation", "question", "test", "note"]
prompt_hint = "수치마다 대상, 지표, 저량/유량/비율, 기간, 연결·별도 같은 기준을 적어요. 이익 지표는 무엇을 이미 뺀 값인지(net_of) 적고, 명목과 실질, 전년비와 전기비를 섞지 않아요."
extract_qualifiers = ["metric", "basis", "net_of", "unit", "currency", "valid_from", "valid_to", "regime.policy_rate"]
blocks = ["summary", "items", "matrix", "known", "contested", "sources"]
[tensor]
scale_labels = { micro = "기업·가계", meso = "산업·지역", macro = "거시경제" }
regime_keys = ["policy_rate", "accounting_standard"]
[[slot]]
name = "test"
role = "test"
title = "가설을 가르는 지표"
fields = ["metric", "deadline", "threshold"]
[[check]]
code = "no_double_deduction"
level = "warn"
[[check]]
code = "stock_flow_consistent"
level = "warn"
[[check]]
code = "scale_bridge_valid"
level = "info"
[[check]]
code = "has_rival_test"
level = "warn"
[[check]]
code = "has_counter_search"
level = "warn"
[propose]
slots = ["option", "question", "test"]
buckets = ["demand", "supply", "balance_sheet", "policy_response", "measurement_artifact"]
max_candidates = 8
min_buckets = 3
```

```toml
# lenses/geopolitics.toml
lens_schema = 2
name = "geopolitics"
title = "Politics & Geopolitics"
description = "행위자의 의도와 능력을 나누고, 말과 비용이 드는 행동을 구분하며, 경쟁 가설을 가르는 징후를 찾아요."
slots = ["option", "criterion", "claim", "observation", "question", "test", "note"]
prompt_hint = "행위자, 의도, 능력, 제약을 따로 적어요. 발언과 비용이 드는 행동을 구분하고, 출처의 이해관계와 발표 시점을 적어요. 보이지 않는 의도를 사실로 쓰지 않아요."
extract_qualifiers = ["actor", "place", "metric", "basis", "valid_from", "valid_to", "regime.legal_status"]
blocks = ["summary", "items", "known", "contested", "matrix", "sources"]
[tensor]
scale_labels = { micro = "개인·조직", meso = "국가·연합", macro = "국제 체계" }
regime_keys = ["legal_status", "conflict_phase"]
[[slot]]
name = "option"
role = "option"
title = "경쟁 가설"
fields = ["actor", "constraint"]
[[slot]]
name = "test"
role = "test"
title = "징후와 기한"
fields = ["observable", "deadline"]
[[check]]
code = "has_rival_test"
level = "warn"
[[check]]
code = "selection_risk_noted"
level = "warn"
[[check]]
code = "min_clusters"
level = "warn"
min = 2
[[check]]
code = "has_forecast"
level = "info"
[propose]
slots = ["option", "question", "test"]
buckets = ["deterrence", "domestic_politics", "misperception", "third_party", "status_quo"]
max_candidates = 8
min_buckets = 3
```

```toml
# lenses/engineering.toml
lens_schema = 2
name = "engineering"
title = "Systems & Algorithms"
description = "부하, 병목, 꼬리 지연, 장애 전파를 나누고 측정 조건이 같은지 확인해요."
slots = ["option", "criterion", "claim", "observation", "question", "test", "note"]
prompt_hint = "처리량, 지연, 동시성마다 측정 구간과 백분위, 부하, 하드웨어를 적어요. 평균과 꼬리 값을 섞지 않고, 평균 복잡도와 최악 복잡도를 구분해요."
extract_qualifiers = ["metric", "basis", "unit", "percentile", "load", "version", "regime.load_level"]
blocks = ["summary", "matrix", "items", "known", "contested", "sources"]
[tensor]
scale_labels = { micro = "함수·부품", meso = "서비스·노드", macro = "전체 시스템" }
regime_keys = ["load_level", "failure_mode"]
[[slot]]
name = "test"
role = "test"
title = "부하·장애 시험"
fields = ["metric", "load", "rollback"]
[[check]]
code = "has_unit"
level = "warn"
[[check]]
code = "lag_declared"
level = "info"
[[check]]
code = "stock_flow_consistent"
level = "warn"
[[check]]
code = "has_rival_test"
level = "warn"
[propose]
slots = ["option", "question", "test"]
buckets = ["contention", "coherence", "queueing", "fault_propagation", "simpler_design"]
max_candidates = 8
min_buckets = 3
```

```toml
# lenses/biology.toml
lens_schema = 2
name = "biology"
title = "Biology & Clinical Evidence"
description = "연구 설계, 대상 집단, 용량과 시간, 대리 지표와 실제 결과를 나눠서 봐요. 진단이나 처방은 하지 않아요."
slots = ["option", "criterion", "claim", "observation", "question", "test", "note"]
prompt_hint = "종과 대상 집단, 연구 설계, 비교군, 용량, 추적 기간, 절대 효과와 상대 효과를 적어요. 세포·동물 결과를 사람에게 옮기지 않고, 대리 지표와 임상 결과를 구분해요."
extract_qualifiers = ["metric", "basis", "unit", "population", "species", "dose", "comparator", "valid_from", "regime.population"]
blocks = ["summary", "known", "contested", "items", "matrix", "sources"]
[tensor]
scale_labels = { micro = "분자·세포", meso = "조직·개체", macro = "집단" }
regime_keys = ["population", "dose_range"]
[[slot]]
name = "test"
role = "test"
title = "구분 실험·추적 관찰"
fields = ["endpoint", "comparator", "duration"]
[[check]]
code = "rung_matches_claim"
level = "warn"
[[check]]
code = "selection_risk_noted"
level = "warn"
[[check]]
code = "scale_bridge_valid"
level = "warn"
[[check]]
code = "min_clusters"
level = "warn"
min = 2
[propose]
slots = ["option", "question", "test"]
buckets = ["direct_mechanism", "confounding", "reverse_causation", "subgroup", "measurement_artifact"]
max_candidates = 8
min_buckets = 3
```

`strategy.toml`은 이미 있어요. 이름·슬롯·버킷을 유지하고 `lens_schema = 2`와 아래를 더해요. 기존 탐구는 스냅샷을 쓰므로 영향을 받지 않아요.

```toml
# lenses/strategy.toml 추가분 (lens_schema = 2는 파일 맨 위)
# extract_qualifiers에 "metric", "basis" 추가
[tensor]
scale_labels = { micro = "사용자·팀", meso = "제품·조직", macro = "시장·심사 환경" }
regime_keys = ["rule_version"]
[[check]]
code = "has_rival_test"
level = "warn"
[[check]]
code = "selection_risk_noted"
level = "info"
```

공모전 과제는 심사 기준을 `criterion`, 규정 판을 `regime.rule_version`, 과거 수상 사례만 본 표본은 `Survivorship`으로 적어요.

**시험:** 기존 `seven_strict_builtins_handle_unknown_checks`를 11종으로 넓히고, `lens_v1_snapshot_bytes_unchanged`, `lens_compose_takes_stronger_check`, `lens_compose_rejects_role_conflict`, `composed_snapshot_replays_without_files`, `unknown_check_state_is_info`, `core_has_no_domain_literals`, `rail_never_drops_warnings_under_budget`를 추가해요.

### 3.6 `export_html.rs` + `demo`

**경계.** 코어는 `ExportSnapshot`과 좌표를 만들고 HTML 문자열을 돌려줘요. 파일 쓰기, 현재 시각, 브라우저 열기는 CLI가 맡아요.

```rust
pub struct ExportOptions { pub generated_at: Ts, pub redact_paths: bool, pub public: bool, pub obsidian_vault: Option<String>, pub self_test: bool }
pub fn snapshot(s: &State, scope: Option<&InquiryId>, o: &ExportOptions) -> ExportSnapshot; // "onto_export_v2"
pub fn render(x: &ExportSnapshot) -> Result<String, ExportError>;
```

**CLI:** `onto export --html <file> [--inquiry ID] [--public] [--obsidian-vault NAME]`. 기존 파일은 `--force` 없이는 덮어쓰지 않아요. 원장에는 쓰지 않아요.

**배치(결정론적).**
1. 규모로 세 판을 나눠요: Macro/Meso/Micro. `ScaleAnchor`가 없는 엔터티는 Meso로 추측하지 않고 "규모 미지정" 띠에 둬요.
2. 각 판의 가로 순서는 무게중심 정렬 8회로 정하고 ID로 동률을 깨요.
3. 2.5D는 `x' = x + 0.35·z, y' = y − 0.55·z` 고정 투영이에요. Canvas2D만 써요.
4. 처음 보이는 꼭짓점은 600개까지예요. 나머지는 묶음으로 접고 "4,400개 접힘"을 표시해요. 검색하면 펼쳐져요.

**화면.**

| 구역 | 내용 |
|---|---|
| 중앙 | 2.5D 판. 역설 고리는 색과 **점선**으로 함께 표시해 색각 차이에도 읽혀요 |
| 전환 | PAOHVis: 행은 엔터티, 열은 하이퍼링크, 역할은 기호로 표시 |
| 왼쪽 | 쟁점 배틀카드: 읽기 A·B, 공유 근거, 구분할 관측 |
| 오른쪽 | 근거 서랍: 원문 인용, 출처, 태그. File 출처가 볼트 안에 있을 때만 `obsidian://open` 링크 |
| 아래 | What-If 슬라이더(최대 12개)와 순위 구간, `Contested` 표시 |

- 키보드로 카드와 표를 모두 이동할 수 있고, 캔버스 내용은 같은 순서의 표로도 읽을 수 있어요.
- 태그가 `[⚡]`인 연결은 기본으로 흐리게 하고 범례에 "검증 전 제안"이라고 적어요.

**보안.** 원문은 신뢰할 수 없는 입력이에요.
- JSON은 `<script type="application/json">`에 넣고 `<`, `>`, `&`, U+2028, U+2029를 `\uXXXX`로 바꿔요. DOM에는 `textContent`로만 넣고 `innerHTML`은 쓰지 않아요.
- CSP는 `default-src 'none'; base-uri 'none'; form-action 'none'; img-src data:; script-src 'sha256-…'; style-src 'sha256-…'`예요. 트랙 16의 `'unsafe-inline'`보다 좁혔어요. 해시는 기존 `sha2`로 만들고 base64는 짧은 함수로 직접 써요.
- 링크는 `https:`·`http:`·`obsidian:`만 허용하고 값은 퍼센트 인코딩해요.
- 기본으로 로컬 절대 경로를 가려요. `--public`은 대기함, 사람 메모, 로컬 경로, 발화자까지 빼고 제외 수를 stdout에 내요. **실제 게시는 기능에 없어요.** 사용자의 `PUBLISH_APPROVED`가 필요한 별도 작업이에요.

**What-If 이식.** JS 순위 계산은 `score::rank`의 세 번째 구현이라 `self_test` 내보내기에 Rust 결과 200개를 넣고 `1e-9` 안에서 비교해 결과를 DOM에 써요. 검증 명령은 이 형태예요.

```text
msedge --headless --disable-gpu --disable-features=msImplicitSignin
       --user-data-dir=<시험 임시 폴더> --dump-dom file:///<export>.html
```

새 프로필로 엣지를 띄우는 모든 코드에 `msImplicitSignin` 비활성화가 필요해요. 다른 `--disable-features`가 있으면 한 목록으로 합쳐요.

**`onto demo --open`.** 내장 합성 볼트(실제 고객·개인 자료 없음)를 임시 폴더에 만들고 내보낸 뒤 사용자의 기본 브라우저로 열어요. 열 경로는 방금 만든 절대 경로 하나이고 셸 문자열을 조립하지 않아요. `--open`이 없으면 경로만 출력해요. 데모에는 역설 1개, 레짐 경계 1개, 이중 차감 경고 1개, Contested 회랑 1개가 들어가요.

**시험:** `export_is_byte_identical_for_same_input`, `hostile_source_text_cannot_close_script`, `export_has_no_external_url_loads`, `public_export_omits_private_fields`, `unanchored_entities_are_labeled`, `obsidian_link_requires_vault_and_contained_path`, `demo_contains_four_teaching_cases`, 엣지 자체 시험 1건.

### 3.7 새 명령과 MCP

| 명령 | 역할 |
|---|---|
| `link add/set`, `hyper add`, `measure add`, `frame set`, `scale set` | 사람이 새 사실을 기록 |
| `audit [--inquiry]` | 시프·보존·인과 검사를 한 번에, 읽기 전용 |
| `sim manifold`, `sim signposts`, `sim law` | 명시적 계산 |
| `export --html`, `demo [--open]` | 탐색기 |

MCP `g3`는 8개 도구를 유지해요 `[V]`. 새 계산은 `onto_sim`의 `action`에 `audit`·`manifold`·`signposts`로, 새 사실은 `onto_propose`의 `kind`로 넣어요.

---

## 4. 과잉 설계 컷

### 이번에 빼는 것

| 항목 | 트랙 | 이유 | 다시 볼 조건 |
|---|---|---|---|
| `RegimeDef`, `CruxProbe`, `PriorFailureRef`, `DiagnosticCell` 이벤트 | 15 | `RegimeGuard`, `Expect`, `Item`, `ItemField`로 이미 표현돼요 | 같은 우회 표현이 볼트 3곳 이상에서 문제를 일으킬 때 |
| `LinkAttrV2` | 14 | `HyperLink.refines`와 겹쳐요. 진실이 두 군데가 돼요 | 없음 |
| `HyperCombinator::Conditional` | 13 | `Condition` 역할과 겹쳐요 | 없음 |
| 전체 SFC 행렬 | 14 | 모든 부문의 완전한 회계표를 문서에서 뽑기 어려워요. 다리 하나와 이중 차감 검사가 실제 패인을 덮어요 | 표 형식 재무 입력을 직접 읽을 때 |
| ODE 시뮬레이터, 히스테리시스 | 14 | 매개 변수가 없어 그럴듯한 가짜 정밀도를 만들어요 | 보정된 시계열 입력이 생길 때 |
| 3D manifold | 14 | 읽기 어렵고 평가 수가 약 41배예요 | 2D 사용 기록이 쌓일 때 |
| EVSI 금액 | 14 | 우도가 보정되지 않았어요 | 해소된 예측이 충분히 쌓일 때 |
| 지속 호몰로지, h-motif 26종, 조화 확장 | 13 | 희소 그래프에서 잡음이 많고 답이 바뀐다는 근거가 없어요 | 맹검에서 β₁ 제안이 채택될 때 |
| `minimal_cut_and_ceiling`, `variant_or_dissent_anchored`, `prior_failure_and_crux` 점검 | 15 | 추출이 어렵거나 `slot_filled`로 충분해요 | 렌즈 작성자의 요청이 반복될 때 |
| Bubble Set·MetroSets 외곽선, WebGL, `.canvas` 내보내기 | 16 | PAOHVis와 판 배치로 같은 질문에 답할 수 있어요 | 사용자 시험에서 막힐 때 |
| `onto mcp install`(여러 클라이언트), cargo-dist, Pages | 16 | 사용자 설정 파일 수정과 공개 배포라 별도 승인이 필요해요 | `PUBLISH_APPROVED` |
| 임베딩·신경망 | 공통 | 무의존·재현성 원칙과 어긋나요 | 없음 |
| 코어의 금칙어·설득 문체 검사 | 15 | 분야·문체 편향을 코어에 넣게 돼요 | 없음 |

### 줄여서 넣는 것

- β₁: 전체 볼트가 아니라 초점 부분 그래프, 최대 5개, 제안 전용
- HO-PPR: 성적을 통과하기 전에는 실험 옵션
- Tarski: 명시된 관계식만
- `rail`/`cuboid`: 기존 `expert`를 복제하지 않고 같은 `Dossier`에서 렌더링

**중단 규칙:** 새 모듈이 §5.4·§5.5에서 이득이 없으면 코드를 남겨 둔 채 "고급 기능"으로 광고하지 않고 지워요. 저장 형식 4종은 모듈과 무관하게 유효해야 해요.

---

## 5. 구현 순서와 완료 게이트

### 5.1 순서

| 단계 | 내용 | 다음 단계로 가는 조건 |
|---|---|---|
| S0 | v1/v2 고정 원장, `note` 시간 분해, MRR 기준값 측정 | 기준 수치가 파일로 남음 |
| S1 | L3 → L4 → H3 → L1 | 고정 원장 재생 결과 동일 |
| S2 | H1·M6·M2, H4, H2·M3, M1·M4·M5·M7, L2·L5·L6 | 결함 시험 전부 통과, 기존 시험 회귀 0 |
| S3 | 형식 3, 색인 6, `H\|`·`M\|` 추출 | 증분=재구성, 추출 승격 조건 측정 |
| S4 | `scale`, `sheaf`, `dynamics`, `manifold` | 황금 시험, 상한 시험 |
| S5 | `hyper` A/B | §5.4 |
| S6 | 화면 2종, 렌즈, `export`, `demo` | 보안·접근성·성능 시험 |
| S7 | 7과제 맹검, 릴리스 판단 | §5.5 |

S1~S2는 v2.0의 나머지가 실패해도 `v1.2`로 따로 낼 수 있어요. S4의 네 모듈은 서로 의존하지 않아 나눠서 구현할 수 있고, `model.rs`·`state.rs`·`index.rs`는 S3에서 한 사람만 고쳐요.

### 5.2 단위·회귀 게이트

```text
cargo fmt --check
cargo clippy --all-targets -j 2 -- -D warnings
cargo test --workspace -j 2
```

- 보고서상 기존 186개 `[R]`와 이 문서의 새 시험이 모두 통과해야 해요. 기대값을 바꾼 기존 시험은 이유를 한 줄씩 적어요. 예상되는 변경은 내장 렌즈 수와 `diagnosticity` 값이에요.
- **고정 재생:** `tests/fixtures/ledger_v1.jsonl`은 `4678f56` 이전 형식, `ledger_v2.jsonl`은 `741eba5` 바이너리로 만들고 바이트를 고정해요. v2.0이 열어서 낸 `show`·`verify`·`calibration` JSON의 해시를 v1.1 결과와 비교하고, 의도한 차이만 허용 목록에 적어요.
- **쓰지 않은 볼트는 그대로:** v2.0의 모든 읽기 명령 뒤 원장 SHA-256이 같아야 해요.
- **앞 호환:** 형식 4를 흉내 낸 줄에서 버전 오류가 나고 원장 바이트가 변하지 않아야 해요.
- `Cargo.toml`의 의존성 목록이 `741eba5`와 같아야 해요. 버전 숫자는 예외예요.
- `rg "unwrap\(|expect\("`의 비시험 라이브러리 경로 신규 건수가 0이어야 해요.

### 5.3 성능 게이트 (5,000건, 웜 상태, 30회)

| 명령 | v1.1 p50 `[R]` | v2.0 게이트 p50 | p95 |
|---|---:|---:|---:|
| `search --no-neighbors` | 61.8 | ≤ 70 | ≤ 100 |
| `search --ppr`(HO 포함) | 79.5 | **< 100** | ≤ 120 |
| `view` / `drill` / `branches` | 46.7 / 54.4 / 59.7 | **< 100** | ≤ 120 |
| `zoom` | 48.3 | ≤ 60 | ≤ 90 |
| **`note`** | **113.0** | **< 100** | ≤ 130 |
| `audit`(탐구 하나) | 없음 | < 100 | ≤ 150 |
| `sim manifold` 41×41, 8안×12기준 | 없음 | < 100 | ≤ 150 |
| `export --html` 배치·직렬화 엔진 시간 | 없음 | < 130 | ≤ 180 |

- 적재를 포함한 `export` 전체 시간, 첫 화면 시간(목표 1초), 파일 크기(목표 3 MB)는 따로 보고해요. 이 셋은 현재 근거가 없는 목표예요 `[?]`.
- 관계 부호와 하이퍼링크를 실제 비율로 넣은 볼트에서도 재요. 빈 구조로 잰 값은 인정하지 않아요.
- 바이너리는 15 MB 이하예요. v1.1은 13,423,104 B예요 `[R]`.

**`note` 절감 계획.** 엔진 93.40ms 중 append·fsync·색인은 합쳐 14.40ms예요 `[R]`. 나머지 약 79ms는 분해되지 않았어요. 코드에서 찾은 후보는 둘이에요.
1. `overlaps_generated`(`search.rs:661-674` `[V]`)가 note마다 `prose`와 `q` 사실을 **전부** 역직렬화해 상태로 접어요. `has_inquiry`도 `q` 전체를 다시 읽어요.
   - 정규화한 본문이 40자 미만이면 결과가 언제나 false이므로 바로 끝내요.
   - `LensSnapshot`의 `fact.ref`를 `"lens"`로 채워 필요한 행만 읽고, `inquiry(id)` 표로 존재만 확인해요.
2. `write_raw`(`store.rs:152-169` `[V]`)가 원문을 쓰고, 이어서 색인이 같은 파일을 다시 읽어요. 쓰기 비용이 큰지는 아직 몰라요 `[?]`.

S0에서 `raw_write_us`, `overlap_us`를 `Timings`에 넣어 먼저 재고, 큰 쪽부터 고쳐요. fsync를 빼서 숫자를 맞추지 않아요. 게이트를 못 넘으면 릴리스 문구를 "읽기 `<100ms`"로 제한해요.

### 5.4 검색 게이트

기존 잠금 20문항은 회귀 확인용이에요. 기본값 판단에는 새 문항 60개(개발 30, 잠금 30)를 코드 확정 전에 만들어요.

| 지표 | v1.1 `[R]` | 조건 |
|---|---:|---|
| doc_recall@5 | 0.917 | 기존 20에서 하락 0, 새 잠금 30에서 v1.1 이상 |
| all_gold@5 | 0.800 | 하락 0 |
| MRR | **미측정** | S0에서 v1.1을 재고, 새 잠금 30에서 v1.1 이상 |
| 다중 홉 / 충돌 | 8/10, 4/4 | 하락 0 |

`--ppr`의 기본 승격은 recall@5와 MRR이 **둘 다** v1.1보다 높고, 문항별 쌍대 부트스트랩에서 어느 쪽도 95% 구간 하한이 −0.03 아래로 내려가지 않을 때만 해요. "향상"이라고 쓰려면 하한이 0보다 커야 해요.

### 5.5 7과제 다중 도메인 맹검

| # | 분야 | 과제에 반드시 넣을 함정 |
|---|---|---|
| T1 | 경제 | 이미 뺀 비용의 재차감, 명목·실질 혼용 |
| T2 | 정치·지정학 | 발언과 비용이 드는 행동, 이해관계가 있는 출처 |
| T3 | 증권·주식 | 저량·유량 기간 불일치, 생존 편향 |
| T4 | 현상 분석 | 구성비 변화로 뒤집히는 추세(Simpson) |
| T5 | 시스템·알고리즘 | 평균과 꼬리 지연, 지연 있는 균형 고리 |
| T6 | 생물·임상 | 대리 지표, 관측 연구를 개입 효과로 읽기 |
| T7 | 공모전·전략 | 규정 판 변경, 수상작만 본 표본 |

**설계.**
- 과제마다 문서 30~50건을 써요. v1.1의 8문서 과제에서는 Zero-Tool이 20~23/24점을 받아 차이가 드러나지 않았어요 `[R]`.
- 비교군은 Zero-Tool, Spearhead v2.1, v2.0이에요. 모델은 소형 1종과 프런티어 1종, 반복 3회라 답안은 `7×3×2×3 = 126`개예요.
- 세 비교군에 **같은 원문, 같은 총 토큰 상한**을 줘요. v2.0의 추출·적재 토큰과 비용도 합산해서 공개해요.
- 함정과 채점표는 답안을 만들기 전에 해시로 고정해요. 과제 작성자는 v2.0 구현자가 아니어야 해요.
- 채점자 3명은 시스템 이름을 모르고, 답안 형식은 하나로 맞춰요. 시스템 추정률을 함께 재고 60%를 넘으면 맹검 실패로 적어요.
- 24점 척도(정확·통찰·근거·정직·실행 가능성)를 유지하고 함정 회피율을 따로 재요.

**판정.** 과제가 분석 단위예요. 반복을 독립 표본으로 세지 않아요.

| 결과 | 필요한 조건 | 허용하는 표현 |
|---|---|---|
| 통과 | 각 비교군·모델 등급에서 평균 차이 ≥ +1.0, 7과제 중 5개 이상 우세, 어떤 과제도 −1.0보다 나쁘지 않음, 치명적 사실 오류가 비교군보다 많지 않음 | "이 7과제에서 평균이 높았어요" |
| 강한 우세 | 7/7 우세이고 과제 단위 부트스트랩 95% 하한 > 0 | "7과제 전부에서 앞섰어요" |
| 실패 | 위 조건 미달 | 우위 주장 금지, 패인별 수정 |

7/7이어도 양측 부호 검정의 p는 0.0156이고 6/7이면 0.125예요. 과제 7개로 "전 도메인 압도"를 일반 사실처럼 말할 수 없어요. 분야별 주장은 분야마다 과제가 더 필요해요.

**제거 실험:** 같은 과제에서 `audit` 없음, HO-PPR 없음, `rail` 대신 `expert`를 한 번씩 돌려요. 점수를 바꾸지 않은 모듈은 §4의 중단 규칙을 적용해요.

### 5.6 완료 선언 양식

v2.0 완료 보고에는 다음이 모두 있어야 해요.
1. §5.2 명령 3개의 실제 출력과 시험 개수
2. §5.3 표의 실측값과 측정 기기, 볼트 구성
3. §5.4의 문항별 결과 파일
4. §5.5의 답안·채점 원자료 해시와 비용
5. 통과하지 못했거나 돌리지 않은 항목 목록

하나라도 비면 버전은 `2.0.0-rc.N`이에요.

---

## 6. 남은 위험과 미확인 사항

| 위험 | 지금 아는 것 | 처리 |
|---|---|---|
| 소형 모델이 `H\|`·`M\|`를 안정적으로 못 씀 | 측정 없음 | §2.6 승격 조건, 실패해도 사람 입력으로 작동 |
| kind 분리로 엔터티가 늘어 회수율 하락 | 측정 없음 | 다중 홉 하한과 병합 대기함 |
| 규모·증거 설계가 대부분 비어 있음 | 모델에게 요구하지 않기로 함 | "미상"으로 표시, 5축 화면의 빈 칸으로 드러냄 |
| v1.1 바이너리가 v3 볼트를 열지 못함 | 코드상 확실함 | 첫 v3 쓰기 때 안내, 릴리스 노트 |
| `note`의 나머지 79ms 원인 | 후보 둘만 있음 | S0에서 먼저 측정 |
| 순위 구현이 셋(Rust, 컴파일형, JS) | 의도한 중복 | 일치 시험이 깨지면 원본으로 되돌림 |
| 전체 접기를 쓰는 `audit`·`crux`·`export`의 5k 시간 | v1.1 보고서에 단독 수치 없음 | S0 측정 목록에 추가 |
