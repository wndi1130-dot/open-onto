# open-onto v1.0 설계 명세 (Fable 안)

- 작성: 2026-12-26 · 기준선: v0.1.0 (`099bae3`, 시험 145개) · 부속: `CONTRACT_v1.0_fable.rs` (같은 폴더, 타입 계약 전문)
- 표시: `[V]` 이번 작업에서 파일을 직접 읽어 확인 · `[?]` 확인 못 함 · `안 돌림` 실행하지 않음

---

## 0. 먼저 볼 것

### 0.1 결론

1. **v0.1 구조체는 얼리고, 새 정보는 전부 새 이벤트 20종으로 넣어요.** 기존 시험이 `Statement { .. }`·`Verdict { .. }`·`LlmConfig { .. }`를 필드 전부 적어 만들기 때문에 필드를 하나만 늘려도 145개가 컴파일되지 않아요. `#[serde(default)]`는 원장 호환만 풀어 줘요.
2. **속도 목표는 O(N²) 수정만으로는 못 맞춰요.** 크기와 무관한 약 400 ms가 따로 있어요(0.3절 3번). 그래서 P0의 첫 일은 구간별 계측이고, 그다음이 "읽기는 SQLite만, 쓰기는 꼬리만" 구조예요.
3. **발견 엔진은 LLM 0회짜리 순수 함수 `discover()` 하나예요.** 데몬 없이 쓰기 명령과 MCP 응답에 얹혀서 "쌓일수록 스스로 제안"을 만들어요. 모델이 낸 제안은 전부 `AgentText` + `Queued`라 사람이 승인하기 전에는 근거가 되지 못해요.
4. **Spearhead의 강점 6가지는 분야 이름이 없는 점검 10종으로 옮기고, 창업 편향과 강제 역발상은 뺐어요.** 켜고 끄는 것은 렌즈 TOML이 해요.
5. **병렬 구현은 "레인끼리는 타입만 오가고 함수 호출은 없다"는 규칙 하나로 묶어요.** A0(계약 동결) → A 7레인 + B 8레인 동시 → C(조립·배선).

### 0.2 확인 상태

| 항목 | 상태 |
|---|---|
| 필수 자료 6종, 소스 11개 파일 | `[V]` 읽음 |
| `cargo fmt --check` · `clippy` · `test` | `안 돌림` (이 작업에는 셸 도구가 없어요) |
| 벤치 재측정 | `안 돌림` |
| 계약 파일 컴파일 | `안 돌림` |
| 논문 수치(`d=0.5`, `w_p=0.05`, `k=60` 등) | 조사 보고서 3종에서 옮김. 1차 논문과 다시 대조하지 않음 `[?]` |
| `.` 수정 | 없음. 쓴 파일은 `out\` 안 2개뿐 |
| Spearhead 봉인 경로 | 열지 않음. 비봉인 `SKILL.md`만 읽음 |

### 0.3 발주 전제와 어긋난 사실

| # | 발주문·기준선의 전제 | 실제 `[V]` | 설계에 준 영향 |
|---|---|---|---|
| 1 | 기준선 표: `verify` 73.6/126.1/501.1 ms, `sync` 344.3/308.8/213.2 ms | 원자료 `v01_empirical_results.json`에는 verify 19/13.5/17 ms, sync 17.7/12.6/17.2 ms이고 **종료 코드가 2**예요. 벤치가 `verify --json`처럼 플래그를 뒤에 붙여서 사용법 오류로 끝난 값이에요. 표의 숫자가 나온 원자료는 디스크에서 못 찾았어요 `[?]` | v0.1의 verify·sync 규모별 지연은 **다시 재야 해요**. 이 명세는 그 두 숫자를 목표 근거로 쓰지 않아요 |
| 2 | `search_warm < 30ms` | 위 종료 코드 2 실행이 곧 "아무것도 안 하는 프로세스"의 벽시계 시간이에요: 13–19 ms. 벤치는 `Process.Start`부터 `WaitForExit`까지를 재요 | 열기 + 질의에 남는 시간은 11–17 ms뿐이에요. 목표를 "엔진 시간"과 "프로세스 벽시계" 둘로 나눠요(2.0절) |
| 3 | 느린 원인 = O(N²) `populate` + 읽기 때 전체 fold | 따뜻한 검색이 N=100(83.9 KB)에서 465.5 ms, N=1,000에서 383.8 ms, N=5,000에서 576.5 ms예요. **N과 거의 무관한 약 400 ms**가 있어요. 원인은 확인 못 했어요 `[?]`. 후보: 프로세스 한 번에 SQLite 연결을 3–4번 열고 닫음(`store.rs:73-75`, 매번 `journal_mode=WAL` 설정 → `-wal`/`-shm` 파일 생성·삭제), 원장 전체를 두 번 읽음(`store.rs:170`, `:210`) | 계측 없이 구조만 바꾸면 목표를 놓칠 수 있어요. 2.0절이 P0의 첫 단계예요 |
| 4 | `#[serde(default)]`로 호환 | 시험이 구조체를 리터럴로 만들어요(`verify.rs:1245`, `:1319`, `onto-llm/src/lib.rs:652` 등) | 구조체 필드 추가 금지. 0.1절 1번 |
| 5 | `--json`·`--dir`를 어디에 붙여도 되게 | `criterion` 하위 명령이 자기 `--dir`(방향)을 써요. 시험이 `criterion <inq> <item> --dir lower`를 호출해요(`eight_domains.rs:542`) | `--json`만 `global = true`. 데이터 폴더는 `init [PATH]` 위치 인자와 새 전역 `--data-dir`로 풀어요 |
| 6 | MCP에 도구 4개 추가 | `mcp.rs:626`이 `assert_eq!(tools.len(), 7)`이에요 | 기본 도구 묶음은 7개 그대로. `onto mcp --toolset v1`이 11개를 내요 |
| 7 | "`L\|`에서 앞서 참조한 엔티티가 버려진다" | `ensure_endpoint`(`extract.rs:361`)가 선언 안 된 끝점을 kind `unknown`으로 자동 생성해요. 실측의 링크 소실은 전부 4필드 거부(`extract.rs:319-321`) 때문이에요 | 진짜 결함은 "뒤늦게 온 `E\|`와 중복되고 kind·context를 잃는 것"이에요. 2패스는 이것을 고쳐요 |
| 8 | `support`가 작성자를 바꾼다 (BEFORE_AFTER #4) | 이미 고쳐져 있어요(`state.rs:38-43`, 처음 기록한 사람·시각 유지). `sync` 파싱 오류 종료 코드(#10)도 일부 고쳐져 있어요 | 다시 고치지 않고 회귀 시험만 더해요 |
| 9 | `max_tokens`만 올리면 잘림 해결 | 실측 8건 중 4건이 추론 토큰 2,048(= 한도 전부)이었어요. 추론 끄기가 그 경로에 닿지 않았어요 | `extra_body`가 실제로 전달되게 하고 추론 토큰을 감지해요(2.3절) |
| 10 | `onto.toml`을 읽기만 하면 됨 | `init`이 써 주는 틀에 `extract_max_output_tokens = 2048`이 들어 있어요(`main.rs:351`). 그대로 읽으면 기존 작업 공간에서 잘림 결함이 되살아나요 | 4096 미만이면 4096으로 올리고 경고해요 |

### 0.4 리드가 정할 것 (권고 포함)

| # | 결정 | 권고 | 이유 |
|---|---|---|---|
| D1 | MCP 기본 도구 수 | 7개 유지 + `--toolset v1`(11개) | 기존 시험을 건드리지 않아요. 대안은 `mcp.rs:626`의 7을 11로 고치는 것 |
| D2 | 새 크레이트 `onto-app` | 추가 | CLI와 MCP가 같은 유스케이스를 따로 구현 중이에요(`published: None`이 `main.rs:590`·`:750`, `mcp.rs:392`·`:423` 네 군데). 한 곳으로 모아요 |
| D3 | `encoding_rs` 의존성 (CP949·EUC-KR) | 추가 | 한국어 옛 문서가 깨져요. 순수 Rust, unsafe 없이 쓸 수 있어요. PDF 본문 추출은 v1.0에서 하지 않고 큰 소리로 거부만 해요 |
| D4 | SQLite 저널 방식 | 측정으로 결정 (후보: WAL+NORMAL / TRUNCATE+NORMAL) | 0.3절 3번. 색인은 다시 만들 수 있으니 손상 감지 + 자동 재구축이 전제예요 |
| D5 | v0.1 기준선 재측정 | A1 첫날 | 0.3절 1번 |

---

## 1. 제1원칙 선별표

### 1.1 원칙 네 개

| | 원칙 | 걸러내는 것 |
|---|---|---|
| P-1 | **원장만 진실이에요.** 색인·위키·요약·발견 결과는 전부 원장에서 다시 만들 수 있어야 해요 | 저장되는 LLM 요약, 덮어쓰는 갱신 |
| P-2 | **모델은 제안만 하고 사람이 승인해요.** 모델이 쓴 글은 근거가 아니에요 | 자동 병합, 자동 무효화, 모델의 자기 승인 |
| P-3 | **판단은 LLM 0회의 결정적 순수 함수예요.** LLM에는 좁은 입력으로 좁은 일만 시켜요 | 질의 시점 LLM 필터, LLM이 만든 스키마 |
| P-4 | **로컬 단일 바이너리·SQLite·동기 코드에 붙는 것만 넣어요.** 측정으로 이득이 안 보이면 넣지 않아요 | GPU, 벡터 DB, 데몬, 학습 |

### 1.2 그대로 채택

| 기법 (출처) | open-onto에서의 모습 | 위치 |
|---|---|---|
| HippoRAG 2 개인화 PageRank + 구절 노드 | `문장 ↔ 주장 ↔ 엔티티` 그래프, 재시작 0.5, 구절 씨앗 가중 0.05, 엔티티 특이도 `1/\|P_i\|` | 3.1 |
| RRF `k=60` | BM25 순위와 PPR 순위를 순위만으로 합침. 점수 눈금 보정이 필요 없어요 | 3.1 |
| Zep/Graphiti 이중 시간·비파괴 무효화 | 주장은 지우지 않고 `Supersede` 이벤트로 닫아요. 유효 시간과 기록 시간을 따로 봐요 | 3.2 |
| KG-R1 작은 도구 4개 | `onto_neighbors` · `onto_evidence` · `onto_bridges` · `onto_scenario` | 3.3 |
| Swanson ABC, Burt 제약 | 서로 다른 출처 묶음에만 있는 A–B, B–C를 잇는 다리 찾기, 구조적 구멍 찾기 | 4.1 |
| Buckingham 차원 + Moore 구간 | 단위가 안 맞으면 비교하지 않아요. 숫자는 구간으로 들고 다녀요 | 4.2 |
| 출처 묶음별 Noisy-OR | 같은 글을 베낀 열 군데는 한 표로 세요 | 4.3 |
| Claimify 기권, MiniCheck식 작은 입력 | 판정하기 어려우면 기권하고, 검증 모델에는 주장과 인용 구간만 줘요 | 4.4 |
| Brier, ECE | 예측을 판정과 맞춰 봐요 | 4.6 |
| NVIDIA: 데이터로 확인된 링크만, 조회한 것만 제출, 숫자 출처 확인 | 링크는 반드시 주장 하나에 매여요. MCP 제안은 그 세션에서 조회한 ID만 인용할 수 있어요. 숫자는 인용 구간에 있어야 해요 | 3.3, 4.2 |
| NeMo-Gym `reverify` | `verify --reverify`: 원장에서 다시 계산해 지난 도장과 비교해요 | 4.6 |
| OA-RAG: 열린 세계 | `NotEntailed`는 "거짓"이 아니라 "이 근거로는 뒷받침 안 됨"이에요 | 4.4 |

### 1.3 줄여서 채택

| 기법 | 원래 모습 | 줄인 모습 | 이유 |
|---|---|---|---|
| G-Retriever PCST | 정확한 PCST + GNN + 소프트 프롬프트 | 토큰 예산 안의 탐욕 근사만. 후보가 예산 안에 다 들어가면 알고리즘을 건너뛰어요 | 정확한 풀이는 NP-hard이고, 수십 개 노드에서는 탐욕과 차이가 작아요 |
| Palantir 객체·링크·액션 타입 | 사용자가 타입과 액션을 정의 | 엔티티 kind는 자유 문자열, 링크는 8개 패밀리, 액션은 고정된 이벤트 | 스키마 관리가 일이 되면 혼자 쓰는 도구에서는 버려져요 |
| Palantir Scenario | 분기·중첩·자동 리베이스 | 파일 하나짜리 델타. 중첩 없음, 병합은 사람 승인 | 3.4 |
| Zep 커뮤니티·에피소드 서브그래프 | 3층 그래프 + 커뮤니티 요약 | 출처 묶음(source cluster) 하나만 | 요약을 저장하지 않아요(P-1) |
| A-MEM 기억 진화 | 새 기억이 옛 기억을 LLM으로 고쳐 씀 | 병합·무효화 "후보"를 0-LLM으로 찾아 큐에 넣음 | P-2 |
| OG-RAG 하이퍼그래프 | 별도 하이퍼엣지 색인 | 이미 있는 `support_sets`가 하이퍼엣지예요 | 새로 만들 것이 없어요 |
| EVOI | 분포 적분 | 5점 격자에서 순위가 뒤집히는 비율 × 가중치 몫 | 결정적이고 설명할 수 있어요 |
| Re:Max 모드 버킷 | 학습된 다양성 보상 | 렌즈가 축을 정하고 버킷마다 후보 1개 | 학습이 없어요 |
| 검증 앙상블 | 여러 모델 다수결 | 기본 1표, `--votes 3` 선택 | 비용 |

### 1.4 뺌

| 뺀 것 | 이유 |
|---|---|
| **Palantir Action Sprawl** (속성 하나마다 액션, 사용자 정의 액션, 웹훅 부작용) | 새 CLI 동사는 9개, MCP 도구는 11개가 상한이에요. 필드 값은 `ItemField` 이벤트 하나로 다 받아요. 동사 하나가 한 묶음의 일을 끝내요 |
| **Palantir Time Machine** (`계약 v1`, `계약 2024`처럼 버전마다 객체) | 엔티티는 하나로 두고 시간은 주장의 유효 구간에 넣어요. 3.2절의 점검이 잡아요 |
| **Mem0·Zep식 노드별 LLM 요약** | 저장된 요약은 낡고 불어나요. 요약이 필요하면 그때 원장에서 결정적으로 렌더해요 |
| 임베딩·벡터 DB·GPU | BM25 + 그래프로 시작해요. 임베딩은 측정으로 필요가 보이면 P2에서 포트로 붙여요 |
| 커뮤니티 탐지(Leiden)·GraphRAG 커뮤니티 요약 | 색인 시점 LLM 비용이 크고 결과가 비결정적이에요 |
| LLM이 스키마를 만드는 자동 온톨로지 | 타입이 조용히 늘어나요. NVIDIA에서도 사람 검수 단계를 뒀어요 |
| 데몬·백그라운드 작업·파일 감시 | 발견은 쓰기 명령과 MCP 응답에 얹어요 |
| 강화학습(KG-R1 정책 학습, RLVR) | 도구 모양만 가져와요 |
| 질의 시점 LLM 필터(HippoRAG 2의 인식 기억) | 30 ms 목표와 양립하지 않아요 |
| Spearhead의 창업 전용 필수 칸(좀비 3년, 실패 사례 2건 이상, 목요일 오후 3시), 강제 역발상, 단일 `overall_pass` | 4.7절 |
| 자동 병합·자동 무효화·자동 삭제 | P-2. 시나리오와 큐 파일도 스스로 지우지 않아요 |

### 1.5 그래프 잡음 차단 규칙 (숫자 상한)

| 규칙 | 값 | 적용 지점 |
|---|---|---|
| 주장 없는 링크 금지 | 링크마다 `statement` 필수(v0.1 그대로) | `admit` |
| `related` 패밀리 가중 | 0.3 | PPR 엣지 |
| kind가 `unknown`인 엔티티 가중 | 0.5 | PPR 엣지 |
| 허브에서 퍼뜨리지 않음 | 차수 200 초과 | PPR |
| PPR로만 잡힌 결과 | 최고 점수의 2% 이상, 결과의 절반 이하 | RRF 융합 |
| ABC 다리의 중간 노드 | 차수 50 이하 | `discover` |
| 인과 경로 | 4단계, 200개 | `causal` |
| 쓰기 뒤 보여 주는 발견 | 3건 | CLI, MCP |
| 문서 간 엔티티 자동 연결 | 이름 열쇠와 kind가 모두 같고 kind가 `unknown`이 아닐 때만. 나머지는 큐 | 2.2 |

---

## 2. P0 — v0.1 실측 결함 해소

### 2.0 계측 먼저 (A1의 첫 작업)

1. `Store`에 `Timings`를 넣고 `ONTO_TIMINGS=1`이면 표준 오류에 한 줄 JSON을 써요. 구간: `open_conn` · `schema` · `tail_check` · `catch_up` · `fts` · `graph` · `render` · `ledger_append` · `fsync` · `index_tx`.
2. v0.1 코드에 같은 계측만 넣은 가지에서 N=100/1,000/5,000을 재서 약 400 ms가 어디서 나오는지 확정해요. 이 결과가 D4를 정해요.
3. 통과 기준은 둘이에요. 둘 다 30회 중앙값이에요.

| 기준 | N=5,000 `search` (따뜻함) | N=5,000 `note` |
|---|---|---|
| G-엔진: 계측 구간 합 | ≤ 12 ms | ≤ 60 ms |
| G-벽시계: 프로세스 전체 | < 30 ms | < 80 ms |

빈 원장에서 잰 프로세스 바닥이 18 ms를 넘는 기계에서는 G-벽시계를 "바닥 + 엔진"으로 적어 보고하고 판단은 리드가 해요. 바닥은 Rust 코드로 줄일 수 없어요.

### 2.1 저장소와 색인 (`store.rs` + 새 `index.rs`)

**진단 `[V]`**

| 결함 | 위치 |
|---|---|
| 주장마다 링크 전체를 두 번 훑음, O(주장 × 링크) | `store.rs:304`, `:317` |
| 쓸 때마다 색인을 전부 지우고 다시 만듦 | `store.rs:274` `sync_index` |
| 열 때마다 원장 전체를 두 번 읽고 fold | `store.rs:170`, `:210` |
| 검색이 `load_state()` + `derive` 전체를 돌림 | `store.rs:379` |
| 연결을 열 때마다 `journal_mode=WAL` 설정 | `store.rs:73-75` |
| `SameAs` 하나를 받을 때마다 `State` 전체 복제 | `state.rs:471-472` |

**구조**

```
store.rs  원장 입출력, 잠금, 꼬리 복구, 원문 파일      ← 진실
index.rs  SQLite 투영. Batch를 받아 자기 표만 고치는 IndexFold  ← 다시 만들 수 있음
```

- 읽기 경로는 `State`를 만들지 않아요. `open_existing` → 연결 1개 → `meta.applied_bytes == 원장 길이` 그리고 `meta.tail_fp == 마지막 4 KB의 sha256` 확인 → 질의.
- 뒤처져 있으면 `applied_bytes`부터 끝까지만 한 줄씩 읽어 `IndexFold`에 넣어요. `IndexFold`의 상태는 SQLite 표 자체라 `State`가 필요 없어요.
- 색인이 없거나 `index_version`이 다르거나 SQLite가 손상 오류를 내면 0부터 따라잡아요. 그것이 곧 재구축이에요.
- 프로세스 하나에 연결 하나예요. 읽기 경로는 스키마 생성도 pragma 쓰기도 하지 않아요.

**스키마 v2**

```sql
CREATE TABLE meta(k TEXT PRIMARY KEY, v TEXT NOT NULL) WITHOUT ROWID;
  -- index_version=2, applied_bytes, tail_fp
CREATE TABLE doc(id INTEGER PRIMARY KEY, kind TEXT NOT NULL, ref_id TEXT NOT NULL,
                 source_id TEXT, body TEXT NOT NULL, tokens INTEGER NOT NULL, UNIQUE(kind, ref_id));
  -- kind: statement | sentence | entity | human_text
CREATE VIRTUAL TABLE doc_fts USING fts5(body, content='doc', content_rowid='id' /* 토크나이저는 v0.1 그대로 */);
  -- doc의 INSERT/DELETE/UPDATE 트리거 3개. 삭제와 갱신은 FTS5 'delete' 명령으로 옛 행을 빼요
CREATE TABLE edge(a INTEGER NOT NULL, b INTEGER NOT NULL, kind INTEGER NOT NULL, w REAL NOT NULL,
                  via TEXT NOT NULL, PRIMARY KEY(a, b, kind, via)) WITHOUT ROWID;
CREATE INDEX edge_b ON edge(b);
  -- kind 0 Contains(문장–주장)  1 Mentions(주장–엔티티)  2 Relation(엔티티–엔티티, 이웃 조회·인과용)
CREATE TABLE stmt(id TEXT PRIMARY KEY, doc_id INTEGER, basis INTEGER, modality INTEGER, by_human INTEGER,
                  recorded_at INTEGER, valid_from INTEGER, valid_to INTEGER,
                  check_outcome INTEGER, check_by_human INTEGER,
                  retracted_at INTEGER, superseded_at INTEGER, superseded_by TEXT) WITHOUT ROWID;
CREATE TABLE stmt_ev(statement TEXT, source TEXT, stance INTEGER, sent_lo INTEGER, sent_hi INTEGER,
                     PRIMARY KEY(statement, source, sent_lo, stance)) WITHOUT ROWID;
CREATE INDEX stmt_ev_src ON stmt_ev(source);
CREATE TABLE stmt_sup(statement TEXT, set_no INTEGER, premise TEXT,
                      PRIMARY KEY(statement, set_no, premise)) WITHOUT ROWID;
CREATE INDEX stmt_sup_p ON stmt_sup(premise);
CREATE TABLE src(id TEXT PRIMARY KEY, origin INTEGER, published_end INTEGER, published_trusted INTEGER,
                 retrieved_at INTEGER, text_sha TEXT, cluster TEXT) WITHOUT ROWID;
CREATE TABLE sent(source TEXT, idx INTEGER, s INTEGER, e INTEGER, doc_id INTEGER, h INTEGER,
                  PRIMARY KEY(source, idx)) WITHOUT ROWID;
CREATE INDEX sent_h ON sent(h);      -- 정규화한 문장의 64비트 해시: 출처 묶음·복사 세탁 후보 찾기
CREATE TABLE ent(id TEXT PRIMARY KEY, canon TEXT NOT NULL, doc_id INTEGER, name_key TEXT NOT NULL,
                 kind TEXT) WITHOUT ROWID;
CREATE INDEX ent_key ON ent(name_key);  CREATE INDEX ent_canon ON ent(canon);
CREATE TABLE ident(id TEXT PRIMARY KEY, a TEXT, b TEXT, relation INTEGER, by_human INTEGER) WITHOUT ROWID;
CREATE TABLE conflict(a TEXT, b TEXT, kind INTEGER, PRIMARY KEY(a, b)) WITHOUT ROWID;
CREATE TABLE item(id TEXT PRIMARY KEY, inquiry TEXT, slot TEXT) WITHOUT ROWID;
CREATE TABLE queue(proposal TEXT PRIMARY KEY, reason INTEGER, event_json TEXT NOT NULL,
                   resolved INTEGER) WITHOUT ROWID;
```

엣지는 **원래 엔티티**에 걸고, 읽을 때 `ent.canon`으로 접어요. 병합을 되돌려도 엣지를 다시 쓸 필요가 없어요.

**검색 결과의 standing을 색인만으로 정확히 내는 법**

- `stmt`·`stmt_ev`·`stmt_sup`·`src`·`conflict`에는 계산된 값이 아니라 **원재료**만 넣어요.
- 결과로 나온 주장들의 전제를 따라가 닫힌 집합을 모으고(`stmt_sup`), 그 위에서 `state::solve(nodes)`를 돌려요. `state::derive`도 같은 `solve`를 쓰게 바꿔요. 풀이기가 하나라서 두 경로가 갈라질 수 없어요.
- 결과 10건의 전제 집합은 보통 수십 개예요.

**빠른 쓰기 경로**

```
append_fast(batches):
  잠금 → 꼬리 확인(마지막 줄만) → 색인 따라잡기
       → 이벤트마다 check_event(순수) → 원장에 덧붙이고 sync_data
       → 같은 Batch를 IndexFold에 넣고 applied_bytes·tail_fp까지 한 트랜잭션으로 커밋 → 잠금 해제
```

- 승인 판정은 `admit_light(view: &dyn FactView, …)`가 해요. `FactView`는 `admit`이 실제로 읽는 것만 가진 좁은 창이에요: `source_origin` · `has_statement` · `has_entity` · `has_item` · `identity_clash`. `State`와 색인이 둘 다 구현해요. 기존 `admit(state, …)`은 시그니처 그대로 두고 안에서 `admit_light`를 불러요. 규칙이 한 벌이에요.
- 같은 배치 안에서 방금 만든 출처·주장을 참조하는 경우는 `BatchOverlay`가 덮어 보여 줘요.
- `append_batch(&self, &Batch) -> Result<State, _>`는 그대로 남겨요(= `append_fast` + `load_state`). 기존 호출부와 시험이 써요. 새 코드는 `append_fast`만 써요.
- `note`는 쓰고 나서 전체 `verify`를 돌리지 않아요. 새 글에 대한 복사 세탁 확인(2.4절)만 해요.
- `write_raw`는 원문과 정규화 글이 같으면 파일을 하나만 써요(동기화 1회 절약).

**정확성 장치**

| 시험 | 내용 |
|---|---|
| `index_equals_fold` (속성 시험) | 임의 원장을 임의 지점에서 끊어 여러 번에 나눠 따라잡은 색인이, `State`에서 한 번에 만든 기준 투영 `index::image_from_state`와 표 단위로 같아요 |
| `solve_closure_equals_derive` | 색인에서 모은 전제 집합 위의 `solve` 결과가 `derive(state)`의 같은 주장 값과 같아요 |
| `read_open_does_not_fold` | 읽기 경로에서 원장을 읽은 바이트가 4 KB 이하예요(계측 카운터로 확인) |
| `append_touches_only_tail` | 주장 1건을 쓸 때 색인에서 바뀐 행 수가 N과 무관해요 |
| `torn_tail_recovery` (기존) | 그대로 통과. 복구는 쓰기 가능한 `open`에서만 하고 꼬리만 읽어요 |
| `crash_between_append_and_index` | 원장만 쓰고 죽은 상태에서 다음 열기가 따라잡아요 |
| `corrupt_index_rebuilds` | 색인 파일을 망가뜨리면 다음 열기가 다시 만들어요 |

`populate`는 버리지 않고 O(N) 한 번 훑기로 고쳐서 `image_from_state`(시험의 기준 답과 `rebuild_index`)로 남겨요.

### 2.2 추출 (`extract.rs`, `text.rs`, 조립은 `onto-app`)

**2패스 파서**

```
1패스: 줄을 종류별로 모아요. E| 줄은 순서와 무관하게 먼저 엔티티 표에 올려요.
2패스: C| → Q| → L| 순으로 풀어요. L| 끝점은 엔티티 표에서 찾고, 없을 때만 unknown으로 만들어요.
```

- `L|` 문법은 두 가지를 다 받아요.

```
L|<src_entity_name>|<family>|<dst_entity_name>            4필드. label은 family 이름
L|<src_entity_name>|<family>|<label>|<dst_entity_name>    5필드. v0.1 그대로
```

- 새 프롬프트는 4필드를 표준으로 가르쳐요. 기존 시험 `prompt_mentions_grammar`가 찾는 문자열 `C|<sent_range>`, `Q|<key>`, `E|<name>`, `L|<src_entity_name>`, `is_a`는 그대로 둬요.
- 패밀리에 별칭 `prevents`를 더해요. `causes` + `LinkAttr { polarity: Inhibits }`로 풀려요. `LinkFamily` enum은 바꾸지 않아요.
- 주장이 언급한 엔티티는 `Mention` 이벤트로 남겨요. 링크가 없어도 그래프에 붙어요.
- `parse_lines(reply, sents, src, text, id_prefix)`의 시그니처와 기존 11개 시험의 기대(이벤트 순서, 나쁜 줄 7개, `L before any C` 등)는 그대로예요. 새 동작은 `parse_lines_v2`에 두고, `parse_lines`는 기존 기대가 유지되는 범위에서 그것을 불러요. 4필드 허용이 기존 기대와 부딪히는 시험이 있는지는 A2가 실패하는 시험을 먼저 써서 확인해요 `[?]`.

**18문장 창**

| 항목 | 값 |
|---|---|
| 창 크기 / 겹침 / 걸음 | 18 / 2 / 16 문장 |
| 문장 번호 | 문서 전체 번호 그대로. 창마다 다시 매기지 않아요 |
| 소유 규칙 | 범위의 시작 문장이 그 창의 앞 16문장 안에 있는 주장만 그 창 것이에요. 마지막 창은 전부 가져요. 소유가 아닌 줄은 조용히 버려요 → 정확히 한 번씩 나와요 |
| 시스템 프롬프트 | 모든 창에서 바이트까지 같아요(캐시 적중). 창마다 다른 것은 사용자 메시지 머리 `LENS/HINT/QUAL/DOC/OWN`뿐이에요 |
| `max_output_tokens` | `max(4096, 설정값)` |
| 잘렸을 때 | 그 창의 결과를 버리고 반으로 나눠 다시(깊이 2까지). 그래도 잘리면 `LlmRun { status: Truncated }`를 남기고 그 범위는 "추출 안 됨"으로 보고해요 |
| 병렬 | `std::thread::scope`, 프로필의 `max_parallel`(기본 4). 결과는 창 번호 순으로 합쳐서 결정적이에요 |
| 재개 | 창마다 `LlmRun { kind: Extract, window }`를 남겨요. 다시 돌리면 `Ok`인 창은 건너뛰어요. ID는 `{접두}c{창번호}_s{n}`이라 다시 내도 같아요 |
| 알려진 한계 | 경계를 3문장 이상 넘어가는 근거 범위는 한 창에 다 보이지 않아 잡지 못해요 |

**창 사이·문서 사이 엔티티 합치기** (`extract::merge_chunks`, 순수 함수)

- 이름 열쇠 `name_key` = NFC 정규화 → 소문자 → 공백 접기.
- 같은 문서 안: 이름 열쇠가 같고 kind가 같거나 한쪽이 `unknown`이면 한 엔티티예요. kind가 서로 다르면 따로 둬요(동음이의).
- 문서 사이: 새 엔티티 이벤트를 만들고 **`Identity { SameAs }` 이벤트로 잇어요.** ID를 재사용하지 않아요. 나중에 사람이 갈라놓을 수 있어야 하니까요.

| 조건 | 처리 |
|---|---|
| 이름 열쇠와 kind가 같고 kind ≠ `unknown` | 규칙 행위자(`Actor::Model { id: "rule:entity_name_kind/1" }`)의 `SameAs`를 바로 받아요. 그 열쇠의 가장 오래된 엔티티에 별 모양으로 붙여요 |
| 이름 열쇠만 같음 | `Queued { reason: MergeSuggested }` |
| 이름이 다름 | 아무것도 안 해요. 이웃이 많이 겹치면 `discover`가 `MergeCandidate`로 알려요 |

- 사람의 `Distinct`는 규칙이 만든 `SameAs`를 이겨요(`canonical_entities`에 우선순위 추가, A3).
- 보고에는 받은 것·큐에 간 것·거부된 것의 수를 다 적어요. v0.1은 적용 오류를 삼켰어요.

### 2.3 LLM 설정과 예산 (`onto-llm`, `onto-app/config.rs`)

**우선순위** (위가 이겨요)

```
명령 플래그 > ONTO_LLM_<ROLE>_* > ONTO_LLM_* > onto.toml > 예전 from_env()(DEEPSEEK_API_KEY / OPENAI_API_KEY)
onto.toml 위치:  --config > ONTO_CONFIG > <데이터 폴더>/onto.toml
환경 변수:  ONTO_LLM_PROVIDER · BASE_URL · MODEL · API_KEY · MAX_OUTPUT_TOKENS · BUDGET_USD · EXTRA_BODY(JSON)
역할:  EXTRACT · CHECK · PROPOSE
```

**`onto.toml`** (주소와 모델 이름은 자리 표시예요. 키 값은 파일에 절대 적지 않아요)

```toml
[llm]
default = "main"
extract_max_output_tokens = 4096        # 4096보다 작으면 4096으로 올리고 경고

[llm.roles]
extract = "swarm"
check   = "swarm"
propose = "main"

[llm.budget]
per_run_usd = 0.50
per_day_usd = 3.00
total_usd   = 50.00

[llm.provider.swarm]
base_url    = "https://<endpoint>/v1"
model       = "<model-id>"
api_key_env = "DEEPSEEK_API_KEY"         # 변수 이름만
price_input_per_1m = 0.0
price_cached_input_per_1m = 0.0
price_output_per_1m = 0.0
max_output_tokens = 8192
timeout_secs = 120
max_parallel = 4
[llm.provider.swarm.extra_body]          # 요청 본문에 그대로 합쳐요. 추론 끄기 키는 공급자 문서로 확인 [?]
```

`[store]` 절은 v1.0에서도 읽지 않아요. 읽기 시작하면 기존 작업 공간이 다른 폴더를 보게 될 수 있어요. `doctor`가 "무시됨"이라고 알려 줘요.

**타입**

```rust
// onto-llm/src/profile.rs
#[derive(Debug, Clone, Deserialize)]
pub struct ProviderProfile { /* 위 TOML 표의 열쇠 그대로, 가격·한도는 #[serde(default)] */ }
pub enum Role { Extract, Check, Propose }
pub struct LlmSettings { pub default: String, pub roles: BTreeMap<Role, String>,
                         pub providers: BTreeMap<String, ProviderProfile>,
                         pub budget: BudgetCaps, pub extract_max_output_tokens: u32 }
/// 순수 함수. 환경 조회를 주입받아요.
pub fn resolve(s: &LlmSettings, role: Role, cli: &CliOverrides,
               env: &dyn Fn(&str) -> Option<String>) -> Result<Resolved, ConfigError>;

// onto-llm/src/budget.rs
pub struct BudgetCaps { pub per_run_usd: Option<f64>, pub per_day_usd: Option<f64>, pub total_usd: Option<f64> }
impl BudgetLedger {
    pub fn open(path: &Path, caps: BudgetCaps) -> Result<Self, BudgetError>;
    pub fn reserve(&self, role: Role, model: &str, max_micro_usd: u64, now: Ts) -> Result<ReservationId, BudgetError>;
    pub fn settle(&self, id: ReservationId, actual_micro_usd: u64, usage: &LlmUsage) -> Result<(), BudgetError>;
    pub fn totals(&self, now: Ts) -> SpendTotals;
}
pub struct BudgetedLlm<L: Llm> { /* inner + Arc<BudgetLedger> + role */ }   // Llm을 구현하는 감싸개
```

- 환경 조회를 클로저로 주입하는 이유: Rust 2024에서 `std::env::set_var`가 unsafe라서 `#![forbid(unsafe_code)]` 아래에서는 시험이 환경 변수를 바꿀 수 없어요.
- `LlmConfig` · `LlmRequest` · `LlmReply`는 건드리지 않아요. `OpenAiCompatLlm`의 메모리 내 한도와 기존 15개 시험도 그대로예요. 영구 한도는 `BudgetedLlm`이 바깥에서 더해요.
- `Llm::complete_ex`(기본 구현 있음)가 `LlmUsage { reasoning_tokens, finish_reason, cost_micro_usd }`를 함께 돌려줘요.
- 지출 장부는 `ledger/spend.jsonl`에 예약 줄과 정산 줄을 덧붙여요. 호출 전에 예약하고 호출 뒤에 정산해요. 정산 없이 타임아웃을 넘긴 예약은 최대 금액을 쓴 것으로 쳐요. 죽었다 살아나도 한도가 초기화되지 않아요.
- 가격이 0인데 한도가 설정돼 있으면 "한도가 작동하지 않는다"고 경고해요.
- 잘림 판정: `finish_reason == "length"`이거나, 추론 토큰이 한도의 절반 이상인데 본문이 비었으면 `Truncated`예요. 메시지에 "이 프로필에 추론 끄기 설정이 없어요"를 적어요.

### 2.4 검증·위키·MCP·CLI

| # | 결함 `[V]` | 고침 | 소유 | 먼저 쓸 실패 시험 |
|---|---|---|---|---|
| 1 | 복사 세탁 축이 빈 말뭉치를 봐요. `sync`가 `Event::Prose`를 한 번도 안 써요 | 말뭉치 = ① LLM이 쓴 서술(`ask`·`propose`의 답 → 만들 때 `Prose`로 기록) ② `AgentText` 출처 본문 ③ 큐에 있거나 거부된 제안 글 ④ 추출된 주장 글 ⑤ 지금 위키 자동 블록을 다시 렌더한 글(`VerifyAux.rendered`로 전달). ⑤는 원장에 쓰지 않아요. 쓸 때마다 요약 블록 전체를 적으면 원장이 O(N²)로 불어나요 | A4, C | `laundering_catches_pasted_wiki_block` |
| 2 | 같은 글 찾기가 느리고 좁아요 | 문장 해시(`sent.h`)로 후보를 찾고 기존 `shares_substantial_substring(…, 40)`으로 확정해요. 겹치면 두 출처에 `SourceLink { SameCluster }`를 걸어 독립 근거로 세지 않아요 | A4, A1 | `overlap_links_sources_into_one_cluster` |
| 3 | `published`가 늘 `None` (`main.rs:590`, `:750`, `mcp.rs:392`, `:423`) | `add --published`, `note --published`, MCP 인자, HTML 메타 자동 추정(`onto_ingest::published_hint`). 기록은 `SourceMeta`로. 에이전트가 넣은 날짜는 느슨한 시각 계산에 쓰지 않아요 | A7, C | `published_from_meta_tag`, `agent_date_not_trusted` |
| 4 | 1900년 이전 연도 거부 (`model.rs:84`) | `[-]YYYY[-MM[-DD]]`, −9999..=9999, 천문학적 연도. `to_start_ts` 추가 | A0 | `partial_date_before_1900`, `partial_date_bce` |
| 5 | `merge`·`challenge`·`supersede` 명령 없음 | `onto merge <a> <b>` · `onto split <a> <b>` · `onto challenge <주장> --by <주장\|출처:문장범위> [--kind]` · `onto supersede <옛> [<새>] --effective <날짜> --reason <글>` | C | `cli_merge_then_split_roundtrip` 등 |
| 6 | `add --inquiry`가 `--extract` 없이는 무시됨 | `AttachSource`로 출처를 탐구에 붙여요 | C | `add_inquiry_without_extract_attaches` |
| 7 | `inbox accept`에 탐구를 줄 수 없고 MCP `onto_propose`의 `inquiry`가 버려짐 | `ProposalMeta.inquiry`에 저장하고, 승인 fold가 주장을 그 탐구에 붙여요. `inbox accept --inquiry`는 덮어써요 | A0, C | `accepted_proposal_lands_in_inquiry` |
| 8 | MCP가 BOM에서 파싱 오류, 읽기 오류에서 종료 (`mcp.rs:535`) | 바이트 단위 `read_until(b'\n')`, 첫 줄의 `\u{feff}` 제거, 잘못된 UTF-8은 그 줄만 오류 응답, 줄 길이 상한 | C | `mcp_strips_bom`, `mcp_survives_bad_utf8` |
| 9 | `init <dir>` 안 됨, `verify --json` 안 됨 | `init [PATH]`, `--json`을 `global = true`, 새 전역 `--data-dir` | C | `init_positional_path`, `json_flag_after_subcommand` |
| 10 | PDF를 글로 읽음, CP949 깨짐 | PDF는 매직 바이트로 알아보고 큰 소리로 거부. CP949·EUC-KR은 `encoding_rs`로 풀어요(D3) | A7 | `pdf_refused_loudly`, `cp949_decoded` |
| 11 | 값이 하나뿐이면 `LowerBetter`가 0점 (`score.rs:83`) | 범위가 퇴화하면 방향과 무관하게 1.0 | A3 | `single_value_lower_better_scores_one` |
| 12 | 실패한 검색도 "찾아봤다"로 셈 | `failed_search_runs`를 따로 세요 | A4 | `failed_search_not_counted_as_looked` |
| 13 | VOI가 제약 기준을 건너뛰고, 탐침마다 `State`를 복제 (`verify.rs:909`) | `rank`의 덮어쓰기 인자를 써요. 제약 기준 포함 | A4 | `voi_includes_constraints` |
| 14 | 선택지 슬롯 이름이 `"option"`으로 박혀 있음 (`score.rs:17`, `verify.rs:644`) | `Lens::role_of(slot) == SlotRole::Option`. 렌즈가 없으면 v0.1과 같아요 | A3, A4 | `custom_option_slot_is_ranked` |
| 15 | 사람이 한 확인보다 나중에 온 모델 확인이 이김 | 사람 확인이 먼저, 같은 쪽 안에서는 최신 | A3 | `human_check_outranks_later_model_check` |

---

## 3. P1 핵심

### 3.1 그래프 검색: PPR + RRF (`retrieve.rs`)

**그래프.** 노드는 문장·주장·엔티티 세 종류, PPR이 쓰는 엣지는 `Contains`(문장–주장)와 `Mentions`(주장–엔티티) 둘이에요. 링크는 따로 엣지를 두지 않아요. 링크를 실은 주장이 양 끝 엔티티를 언급한다는 사실로 이미 들어가 있어요. 무방향이고, 엔티티는 대표로 접어요.

**씨앗**

1. BM25로 주장·문장 문서 상위 20개를 뽑아요.
2. 엔티티 씨앗: 상위 5개 주장이 언급한 엔티티 + 이름이 질의와 맞은 엔티티. 가중 = 정규화한 BM25 × 특이도 `1/|P_i|` (`|P_i|` = 그 엔티티를 언급한 출처 묶음 수). 상위 5개만 써요.
3. 구절 씨앗: 1의 모든 문서. 가중 = 정규화한 BM25 × 0.05.
4. 합이 1이 되게 정규화해요.

**계산.** `p ← d·r + (1−d)·W·p`, `d = 0.5`.

| 경로 | 방식 |
|---|---|
| 기준 구현 (MCP 서버, `discover`, 시험) | 메모리의 CSR 위에서 거듭제곱 반복. 25회 이하, L1 변화 1e-6 미만이면 멈춰요 |
| CLI 한 번 실행 | 전방 밀어내기(forward push). 씨앗 주변만 색인에서 그때그때 읽어요. 잔여 기준 1e-4 × 차수, 밀어내기 2,000회 상한. 재시작이 0.5라 질량이 한 단계마다 절반씩 줄어요 |

그래프 전체를 프로세스마다 읽으면 그것만으로 목표 시간을 넘겨요. 그래서 CLI는 밀어내기를 써요. 시험 `push_matches_power_iteration`이 두 방식의 상위 10개가 같은지 봐요.

**융합.** `점수(x) = Σ 1 / (60 + 순위_목록(x))`를 BM25 목록과 PPR 목록에 대해 더해요. 1.5절의 잡음 규칙을 적용해요.

**호환.** `Store::search(query, limit, include_neighbors)` 시그니처는 그대로예요. `false`면 v0.1과 같은 BM25 순서, `true`면 융합이에요. v0.1의 1-hop 가산 코드(`store.rs:432-445`)는 지워요. `eight_domains`의 검색 단언이 순서에 기대는지는 A1이 첫날 확인해요 `[?]`.

### 3.2 이중 시간과 비파괴 무효화

| 축 | 구간 | 어디서 오나 |
|---|---|---|
| 유효 시간 | `[valid_from, valid_to)` | 주장의 `valid_from`·`valid_to`(기존 필드). `to_start_ts`와 `to_end_ts + 1ms`. `valid_to`가 비어 있고 무효화됐으면 `Supersede.effective`로 닫아요. 주장을 다시 쓰지 않고 파생해요 |
| 기록 시간 | `[tx_at, tx_superseded)` | 처음 기록된 배치 시각, 무효화나 철회가 기록된 배치 시각 |

- `onto supersede`는 `Supersede { old, new, effective, reason }`을 덧붙여요. 옛 주장과 근거는 그대로 남아요.
- `Standing::Superseded`를 더해요. 우선순위는 `Retracted > Superseded > 나머지`예요.
- 무효화된 주장을 전제로 쓴 주장은 알 수 있는 시각 계산에서는 그대로 세되 `STALE_PREMISE`를 달아요. 조용히 무너뜨리지 않아요.
- `--as-of <유효일> [--known-at <기록일>]`: "그날 기준으로, 그날까지 알던 것". `visible_as_of`가 판정해요. 과거 시점 보기는 출력에 표시가 붙고 위키 자동 블록에는 쓰이지 않아요. 위키는 늘 지금이에요.
- 무효화 후보는 0-LLM으로 찾아요: 같은 엔티티 + 같은 한정어 열쇠 + 더 새로운 시점 + 다른 값. 후보는 `Queued { reason: SupersedeSuggested }`로만 가요. **자동 적용은 없어요.**
- 무효화 취소는 `withdrawn: true`인 같은 이벤트예요.

**Time Machine 막기.** 이름이 버전·연도 꼬리만 다른 엔티티(`X v2`, `X 2024`, `X (2023)`)를 `VERSIONED_ENTITY`(정보)로 알리고 병합을 권해요. 추출 프롬프트에도 "버전과 연도는 엔티티 이름이 아니라 `Q|valid_from`에"를 넣어요.

### 3.3 예산 안에 담기와 도구 4개

**`retrieve::pack`**

1. 문맥 창 관문: 후보 전체의 토큰 합이 예산 이하면 그대로 다 줘요.
2. 아니면 탐욕 PCST: 융합 상위 24개가 상(prize), 노드 글의 토큰 수가 비용이에요. 가장 큰 상에서 시작해서 "더해지는 상 ÷ 드는 토큰"이 가장 큰 노드(또는 2단계 이내 연결 경로)를 예산이 찰 때까지 붙여요. 덩어리는 3개까지예요.
3. 출력은 근거 먼저예요: 주장 글, standing, 출처 제목과 날짜, 원문 인용. 그다음 관계. 무효화·철회된 것은 `as_of` 없이는 넣지 않아요.
4. 토큰 수는 결정적 추정기 `text::est_tokens`로 세서 `doc.tokens`에 넣어 둬요.

**MCP 도구 (`--toolset v1`에서만 보여요)**

| 도구 | 입력 | 출력 |
|---|---|---|
| `onto_neighbors` | `entity` 또는 `statement`, `family?`, `limit ≤ 25`, `as_of?` | 한 단계 이웃. 링크·주장 ID, standing |
| `onto_evidence` | `statement` | 원문 인용과 위치, 출처 정보, 확인 등급, 전제, 충돌, 무엇으로 대체됐는지 |
| `onto_bridges` | `inquiry?` 또는 `entity?`, `kinds?`, `limit ≤ 10` | `discover`의 발견과 다음 행동 |
| `onto_scenario` | `op: open \| stage \| eval \| diff \| list \| propose_merge` | 3.4절. 병합 승인은 없어요 |

- `onto_search`에 선택 인자 `budget_tokens`(꾸러미 반환)와 `as_of`를 더해요.
- v1 묶음의 응답에는 새 발견 상위 3건이 `hints`로 붙어요. 기본 7개 묶음의 응답 모양은 바뀌지 않아요.
- **조회한 것만 제출.** 서버가 세션 동안 돌려준 ID를 기억해요. v1 묶음의 `onto_propose`는 그 세션에서 본 적 없는 출처나 문장을 인용하면 `RejectCode::NotRetrieved`로 거부해요.

### 3.4 시나리오 (`scenario.rs`)

- 파일 하나가 델타 하나예요: `scenarios/<id>.jsonl`. 첫 줄은 머리(제목, 만든 시각, 만든 이, 그때의 원장 길이와 꼬리 해시), 그 뒤는 `Batch` 줄이에요. 주 원장과 잠금이 따로예요.
- 전역 플래그 `--scenario <id>`가 쓰기를 그 파일로 돌려요. 샌드박스 안에서는 에이전트의 쓰기도 큐를 거치지 않고 바로 들어가요. 실제가 아니니까요. 관문은 병합에 있어요.
- `scenario::eval(base, staged)`는 **지금의** 주 원장 `State` 복제본에 델타를 적용해요. `scenario::diff`는 standing 변화, 탐구별 순위 변화, 새로 생기거나 사라진 발견을 내요. 색인은 건드리지 않아요.
- 병합(`onto scenario merge <id>`, 사람만): 한 잠금 아래 배치 둘을 써요. ① 원래 행위자 이름으로 모든 이벤트를 `Queued { reason: ScenarioMerge }` ② 사람 이름으로 각각 `Resolved` + `ScenarioMerged` + `Approval`. 누가 제안했고 누가 승인했는지가 남아요. `--only`·`--except`로 일부만 받을 수 있어요.
- 만든 뒤 주 원장이 바뀌었으면 병합할 때 지금 상태로 승인 판정을 다시 해요. 거부된 것은 보고하고 조용히 버리지 않아요.
- 안 하는 것: 중첩, 시나리오 위의 시나리오, 자동 리베이스, 시나리오 안 전문 검색, 자동 삭제. 31일이 지나면 `SCENARIO_STALE`(정보)만 띄워요. `scenario drop`은 파일을 `scenarios/.dropped/`로 옮겨요.

---

## 4. 발견·제안 엔진과 Spearhead 대체

### 4.1 `discover` (LLM 0회)

```rust
pub fn discover(state: &State, derived: &BTreeMap<StatementId, Derived>,
                ext: &BTreeMap<StatementId, DerivedExt>, causal: &CausalReport,
                aux: &DiscoverAux, o: &DiscoverOpts) -> Vec<Finding>;
```

`FindingId`는 `sha256(종류 | 정렬한 구성원 ID)`의 앞 16자예요. 같은 발견은 늘 같은 ID라 `FindingAck`가 계속 붙어요. 발견 자체는 원장에 쓰지 않아요(P-1).

| 종류 | 찾는 법 | 다음 행동 |
|---|---|---|
| `AbcBridge` | A와 C를 함께 언급한 주장이 없고, 중간 B가 있고, A–B와 B–C의 근거가 **겹치지 않는 출처 묶음**에서 왔을 때. 점수 = Σ_B `1/ln(2 + 차수 B)` × 약한 쪽 강도. 2단계에서 모자라면 3단계까지 | A와 C로 검색 |
| `StructuralHole` | Burt 제약 `c_i = Σ_j (p_ij + Σ_q p_iq·p_qj)²`이 낮고 차수 3 이상인 엔티티, 그리고 범위 안 두 묶음 사이에 엣지가 0인 틈 | 두 묶음의 대표 엔티티로 검색 |
| `ConflictCandidate` | 같은 엔티티 쌍에 반대 극성의 인과 링크, 또는 같은 엔티티·같은 한정어·겹치는 유효 구간에서 구간이 안 겹치는 숫자 | 확인, `challenge` |
| `SupersedeCandidate` | 3.2절 | `supersede` |
| `ConstraintFlip` | 제약 기준 칸의 구간이 한계에 걸치거나 값이 없고, 통과 여부를 바꾸면 1위가 바뀔 때 | 그 칸 측정 |
| `HighEvoiUnknown` | 모르는 칸·넓은 구간 칸을 5점 격자로 흔들어 순위가 뒤집히는 비율 × 가중치 몫 | 그 칸 측정 |
| `StalePremise` | 무효화·철회된 전제에 기대는 주장 | 다시 확인 |
| `VerdictDue` | `Forecast.horizon`이 지났는데 판정이 없음 | 판정 기록 |
| `MissingCounterSearch` | 일정 단계 이상의 인과 사슬이나 1위 선택지에 `Receipt { intent: Counter }`가 없음 | `onto counter` |
| `EchoCluster` | 지지 근거가 2개 이상인데 전부 한 출처 묶음 | 독립 출처 검색 |
| `MergeCandidate` | 이름 열쇠가 같은데 안 이어진 엔티티, 또는 이웃 자카드 0.6 이상 | `merge` |
| `SlotGap` | 렌즈 슬롯에 항목이 0개 | 항목 추가 |

커뮤니티 탐지는 쓰지 않아요. "서로 다른 문헌"을 출처 묶음으로 정의하면 Swanson의 원래 조건과 같고 결정적이에요.

**데몬 없이 "쌓일수록 스스로"**

| 계기 | 범위 | 비용 |
|---|---|---|
| `add --extract`, `sync`, `inbox accept` 뒤 | 그 배치가 건드린 엔티티의 2단계 이웃만(색인 조회) | 20 ms 상한. 새 발견 3건을 출력 |
| MCP v1 도구 응답 | 같음 | `hints`로 3건 |
| `onto discover [--inquiry]` | 전체 | fold 1회 |
| 위키 탐구 쪽의 `discover` 블록 | 그 탐구 | `sync` 때 |

`note`는 80 ms 목표 때문에 기본으로는 델타 탐색을 돌리지 않아요(`[discover] on_note = false`). 이미 보여 준 발견은 `.onto/findings.seen.json`(다시 만들 수 있는 캐시)로 걸러요.

### 4.2 `units` — 차원과 구간

- `Dim { si: [i8; 7], custom: BTreeMap<String, i8> }`. 통화(`USD`, `KRW`)와 세는 단위(`명`, `건`, `req`)는 각자 독립 차원이에요. **환율 변환은 하지 않아요.** `USD`와 `KRW`를 더하면 차원 불일치예요.
- 단위 식 문법: `항 (('*' | '·' | '/') 항)*`, `항 = 접두어? 기호 ('^' 정수)?`. SI 접두어, 시간·에너지·부피 등 기호 60여 개, 한국어 별칭(원·명·개·건·시간·분·초·일·주·월·년), 수 배수(만·억·k·M·B). `월`과 `년`은 근사 표시가 붙어요. 섭씨·화씨처럼 영점이 다른 단위는 같은 단위끼리의 비교만 받아요.
- 구간 산술은 Moore 규칙이에요. 0을 품은 구간으로 나누면 `DivByZeroInterval`이에요.
- `eval(expr, vars, out)`은 더하기·빼기마다 차원을 맞춰 보고 결과 차원이 출력 단위와 같은지 확인해요. 변수마다 "그 변수만 흔들었을 때의 폭 ÷ 전체 폭"을 민감도로 내요. 가정(`Assumed`) 변수의 몫이 0.6을 넘으면 `ASSUMPTION_DOMINATED`예요.

**`score::rank()`에 넣는 법**

1. `CellValue::Measure { lo, hi, unit }`을 `Criterion.unit`으로 바꿔요. 차원이 다르면 그 칸을 `Unknown`으로 취급하고 `UNIT_MISMATCH`를 내요. 조용히 비교하지 않아요.
2. 정규화 범위는 그 기준의 모든 구간 끝점의 최소·최대로 고정해요. 그러면 각 선택지 점수가 자기 칸에 대해 단조라서 끝점 조합만 보면 범위가 정확해요.
3. 제약: `AtLeast { limit }`에서 `hi < limit`이면 탈락, `lo ≥ limit`이면 통과, 걸치면 양쪽을 다 계산해서 순위 범위에 반영해요.
4. `Formula` 이벤트는 순위 계산 때 평가돼 `Measure`가 돼요.
5. 숫자 칸이 주장을 인용하면 그 숫자가 주장의 인용 구간에 있어야 해요(`1,200`과 `1.2k`는 같다고 봐요). 없으면 `NUMBER_NOT_IN_SPAN`이에요.

`rank`·`rank_with_weights`의 시그니처와 기존 9개 시험은 그대로예요.

### 4.3 `causal` — 사슬, 병목, 반대 검색

- 엣지: `Causes`(극성은 `LinkAttr`, 기본 촉진), `DependsOn`(방향 뒤집어서), `Precedes`(순서 제약으로만). **`Contrasts`는 억제가 아니에요.**
- 엣지 강도: 근거 주장을 `canonical_sources`의 출처 묶음으로 나눠요. 묶음 c의 값 `q_c`는 그 묶음 안 주장 중 최댓값이고, `강도 = 1 − Π_c (1 − q_c)`예요.

| 확인 등급 | 값 | | 양태 | 계수 |
|---|---|---|---|---|
| 사람이 뒷받침 확인 | 0.9 | | 단정 | 1.0 |
| 모델이 뒷받침 확인 | 0.8 | | 추정·전망 | 0.6 |
| 부분 | 0.5 | | 가정 | 0.3 |
| 확인 안 함 | 0.3 | | | |
| 뒷받침 안 됨·철회·무효화 | 0 | | 다툼 있음(`Contested`) | × 0.5 |

  이 값들은 **이름 붙인 사전값이지 측정한 확률이 아니에요.** 그래서 출력 이름이 `strength`예요. 판정이 쌓이면 4.6절에서 맞는지 봐요. 양태 변형 이름은 `model.rs`의 `Modality`에 맞춰요.
- 사슬 강도는 엣지 강도의 곱, 병목은 가장 약한 엣지, 극성은 억제 엣지 수의 홀짝, 단계 수는 선언이 아니라 계산한 경로 길이예요.
- 순환은 Tarjan으로 찾아 따로 보고하고 사슬 곱에서 빼요.
- `onto counter <대상>`: 렌즈와 언어에 맞춘 틀로 반대 검색어를 결정적으로 만들고(`<A> <C> 반례`, `<A> does not cause <C>`, `criticism`, `실패 사례`) 검색 포트를 돌려 `Receipt { intent: Counter }`를 남겨요. **결과 0건 + 오류 없음은 "찾아봤는데 없었다"는 유효한 영수증이에요.** 오류는 찾아본 것이 아니에요.

### 4.4 눈가림 자동 확인 `onto check --auto` (`entail.rs`)

| 단계 | 내용 |
|---|---|
| 대상 | 직접 근거가 있고 사람 확인이 없는 주장. `--inquiry`, `--limit`, `--budget-usd` |
| 기권 (LLM 전) | 지시어로 시작하고 엔티티 언급이 없는 등 스스로 서지 못하는 주장은 호출하지 않고 `Abstained`로 남겨요 |
| 입력 | 주장 글, 양태, 화자, 한정어, **인용 구간과 앞뒤 한 문장**. 이것뿐이에요 |
| 안 주는 것 | 출처 제목·주소·도메인, 탐구, 렌즈, 다른 주장, 추출한 모델 이름, standing. 문체와 권위가 판정을 끌고 가지 못하게 해요 |
| 숫자 사전 확인 (0-LLM) | 주장의 숫자가 구간에 없으면 모델 답과 무관하게 최대 `Partial` |
| 출력 한 줄 | `V\|entails\|partial\|not_entailed\|abstain` 중 하나 + 양태·화자·숫자 각각 `y/n` |
| 결정 | 기본 1표. `--votes 3`이면 다수결이고 갈리면 `Partial`. 기권이면 `Check`를 쓰지 않아요 |
| 기록 | `Check`(행위자 = 모델) + `LlmRun { kind: Check }`. 사람 확인이 늘 이겨요 |
| 같은 모델 | 추출한 모델과 확인하는 모델이 같으면 `SAME_MODEL_CHECK`(정보) |

시스템 프롬프트는 고정(`CHECK_SYSTEM_PROMPT`)이라 캐시가 맞고, 주장 하나의 입력은 150–400 토큰쯤이에요 `[?]`.

### 4.5 렌즈 v2와 `onto propose`

**렌즈 TOML** (새 열쇠는 전부 선택이에요. 기존 `opportunity.toml`·`decide.toml`은 고치지 않아도 읽혀요)

```toml
name = "plan"
title = "계획"
description = "무엇을 할지, 무엇이 막는지, 무엇으로 틀렸음을 알지"
slots = ["option", "criterion", "question", "test", "observation"]
prompt_hint = "행동·제약·측정 가능한 결과를 뽑아요."
extract_qualifiers = ["unit", "actor", "place", "deadline"]
blocks = ["summary", "discover", "matrix", "tests", "known", "contested", "sources"]

[[slot]]
name = "option"
role = "option"
title = "안"
fields = ["sacrifice", "snapshot"]

[[slot]]
name = "test"
role = "test"
title = "반증 시험"
fields = ["metric", "threshold", "deadline"]

[[check]]
code = "counter_search"
level = "warn"
min_hops = 2

[[check]]
code = "kill_test"
level = "gate"
slot = "option"

[propose]
slots = ["option", "test"]
buckets = ["mechanism", "actor", "timeframe"]
max_candidates = 6
min_buckets = 3
```

**점검 어휘 (코어에 구현된 10개. 렌즈는 켜고 끄고 등급만 정해요)**

| `code` | 통과 조건 | 기본 등급 |
|---|---|---|
| `units` | 단위 불일치와 `ASSUMPTION_DOMINATED`가 없음 | warn |
| `counter_search` | 대상마다 반대 검색 영수증이 1건 이상 | warn |
| `kill_test` | 대상 슬롯의 항목마다 `test` 역할 자식이 있고 `metric`·`threshold`·`deadline`이 채워짐 | off |
| `sacrifice` | 선택지마다 `sacrifice` 필드, 또는 다른 선택지보다 나쁜 기준이 1개 이상 | off |
| `snapshot` | 선택지마다 `snapshot` 필드(누가·언제·어디서의 구체 장면) | off |
| `mode_diversity` | 제안 후보가 `min_buckets`개 이상의 버킷에 걸침 | warn |
| `unknowns_listed` | 값 없는 칸마다 질문 항목이 있음 | info |
| `premise_fresh` | `StalePremise`가 없음 | warn |
| `two_sources` | 핵심 주장이 출처 묶음 2개 이상에서 뒷받침됨 | warn |
| `prediction` | 1위 선택지에 `Forecast`가 있음 | off |

`gate`로 올린 점검이 실패하면 `onto verify --inquiry`가 종료 코드 5를 내요. 모르는 `code`는 렌즈 로딩 오류예요. 코어에는 분야 낱말이 없어요.

**렌즈가 끌고 가는 네 곳:** 추출(`prompt_hint`, `extract_qualifiers`가 사용자 메시지 머리로) · 발견(`SlotGap`, 점검) · 제안(`[propose]`) · 위키(`blocks`, 슬롯 제목). 탐구를 열 때 `LensSnapshot`으로 그때의 렌즈를 원장에 남겨서, 렌즈 파일이 바뀌어도 옛 탐구가 그대로 재현돼요.

**`onto propose --inquiry <id>`**

| 단계 | 내용 | LLM |
|---|---|---|
| A. 브리핑 | 발견 상위 N건 + 예산 안 꾸러미 + 빈 슬롯 + 이미 있는 항목의 겹침 서명 | 0 |
| B. 생성 | 아래 줄 문법으로만 답하게 해요 | 1 |
| C. 정리 | 브리핑에 없던 ID 인용은 떼고 표시. 겹침 서명(대표 엔티티 ID + 내용어 5개 + 슬롯)의 자카드가 0.7 이상이면 버려요. 버킷마다 1개. 버킷 수가 모자라면 빠진 버킷을 알려 한 번만 다시 물어요. 그래도 모자라면 `MODE_COLLAPSE` | 0 |
| D. 확인 | 후보가 인용한 주장에 4.4절의 눈가림 확인 | 선택 |
| E. 기록 | 답 원문은 `Source { origin: AgentText }`와 `Prose`로. 후보마다 `Queued { reason: AgentProposed }` + `ProposalMeta` | 0 |

```
P|<slot>|<bucket>|<글>|<근거 ID들, 쉼표>      후보
A|<P 번호>|<필드 이름>|<값>                    렌즈가 정한 필드(sacrifice, snapshot …)
F|<P 번호>|<확률 0..1>|<기한>|<틀렸다고 볼 조건>
X|<P 번호>|<지표>|<문턱>|<기한>|<시험 설명>    반증 시험 항목
R|<P 번호>|<설명>                              산문. 근거가 아니에요
```

사람은 `inbox accept`로 받아요(`--run <id>`로 한 번에). 승인 전까지 어떤 후보도 순위나 standing에 영향을 주지 않아요. 반대 관점은 **입장을 강제하지 않고 "찾아봤다는 영수증"을 요구**하는 것으로 바꿨어요.

### 4.6 보정 (`calib.rs`)과 재검증

- `Forecast`를 같은 대상의 `Verdict`와 짝지어요. 판정 뒤에 기록된 예측은 버려요.
- Brier = `평균 (p − 결과)²`. ECE는 10칸이고 표본이 10개 미만이면 값을 내지 않아요. 행위자별·모델별로 내요.
- 확인 등급의 보정: 모델이 `Entails`라고 한 것 중 나중에 사람이 뒤집은 비율(`model_check_overturn_rate`). 이 값이 4.3절 사전값을 고칠 근거예요.
- `verify --stamp`가 `VerifyStamp`(원장 길이, 꼬리 해시, 보고서 해시, 규칙 버전)를 남기고, `verify --reverify`가 원장에서 다시 계산해 마지막 도장과 비교해요. 다르면 무엇이 달라졌는지 내요.
- `Approval`: 승인 명령의 표준 입력이 터미널이었는지와 에이전트 표식 환경 변수의 **이름**을 남겨요. 셸을 쥔 에이전트가 사람인 척 승인하는 것을 완전히 막을 수는 없어요. 그래서 감사 기록을 남기고 `SELF_APPROVAL_SUSPECTED`를 띄워요.

### 4.7 Spearhead v2.1 대체표

| Spearhead | v1.0 | 기본 |
|---|---|---|
| `fermi_model` 단위 검사 | `units` + `Formula` (4.2) | warn |
| AIA/CHAIN, `source_cluster_id` Noisy-OR, `prevents` 홀짝, `computed_hop` | `causal` (4.3) | 늘 계산 |
| `counter_search_receipt` | `Receipt { intent: Counter }` + `counter_search` | warn |
| `seven_day_crux_test`, 정량 폐기 기준 | `test` 역할 항목(지표·문턱·기한) + `Forecast.falsify_if` + `kill_test`. 7일은 렌즈가 정해요 | off |
| `sacrificed_metric` | `sacrifice` | off |
| 튜플 중복 제거 | 겹침 서명 자카드 (4.5 C) | 늘 |
| `thursday_3pm_snapshot` | `snapshot` 필드. 요일과 시각은 없어요 | off |
| `friction_ledger` | `observation` 역할 슬롯 | 렌즈 선택 |
| `zombie_3yr`, `corpse_autopsies ≥ 2` | 코어에서 뺌. `opportunity` 렌즈에 선택 슬롯 `prior_attempt`로만, 최소 개수 없음 | — |
| 강제 역발상 | 뺌 | — |
| `overall_pass` 단일 관문 | 렌즈가 `gate`로 올린 점검만 종료 코드 5 | — |
| SHA-256 고정 의식 | `VerifyStamp` + `--reverify` | 선택 |
| 한 세션 안에 갇힘 | 원장이 남고 `discover`가 탐구를 가로질러 봐요 | — |

---

## 5. 병렬 구현 분할 (DeepSeek 1214 스웜)

### 5.1 규칙

1. **레인끼리는 A0가 얼린 타입만 오가요. 다른 레인이 새로 만드는 함수는 부르지 않아요.** 부를 수 있는 것은 v0.1에 이미 있는 pub 함수(`derive`, `rank_with_weights`, `canonical_entities` 등)뿐이에요. 조립은 Wave C의 `onto-app`이 해요.
2. 파일 하나에 주인 하나예요. 아래 표에 없는 파일은 아무도 고치지 않아요.
3. 모듈 파일의 **타입 선언부는 A0 것**이에요. 레인은 그 아래 구현만 써요. 타입을 바꿔야 하면 멈추고 리드에게 계약 변경을 요청해요.
4. 자리만 채운 함수 금지([Q1]). A0는 타입만 두고 함수는 두지 않아요.
5. 레인마다 실패하는 시험을 먼저 쓰고, 끝낼 때 `cargo fmt --check` · `cargo clippy --all-targets -- -D warnings` · `cargo test` 결과를 보고해요. 라이브러리 경로에 `unwrap`·`expect` 없음, 빌드는 `-j 2`.
6. 코드 검수는 하우스 규칙대로 네온 xhigh, 병합은 리드가 해요.

### 5.2 Wave A0 — 계약 동결 (한 사람, 순서대로)

| 파일 | 일 |
|---|---|
| `onto-core/src/model.rs` | `CONTRACT_v1.0_fable.rs` 1–5절: 새 이벤트 20종, enum 변형 추가, `Lens` 확장, `State` 새 필드, `PartialDate` 범위, `Event::min_version` |
| `onto-core/src/ports.rs` | `LlmUsage`, `Llm::complete_ex`(기본 구현), `Clock` |
| `onto-core/src/state.rs` | `apply_event`의 새 가지(넣기만), `check_event` 분리. 그 뒤 A3에게 넘겨요 |
| `verify.rs:784`, `wiki.rs:411`·`:457`, `score.rs:52` | 새 변형 때문에 깨지는 `match`에 가지 한 줄씩 |
| `onto-core/src/lib.rs` + 새 모듈 파일 9개 | `pub mod` 줄과 타입 선언부만: `index` `retrieve` `units` `causal` `discover` `scenario` `calib` `entail` `propose` |
| 작업 공간 `Cargo.toml` | `encoding_rs`(D3 승인 시) |

끝 조건: 기존 145개 통과 + 새 fold 시험(이벤트마다 1개) + v0.1 원장 표본을 읽어 같은 `State`가 나오는 시험.

핵심 계약(전문은 계약 파일):

```rust
pub const LEDGER_VERSION: u16 = 2;          // 읽을 수 있는 최고 버전
// Batch.v = 그 배치 이벤트들의 min_version 중 최댓값. v0.1 이벤트만 있으면 1
pub enum Event { /* v0.1의 19개 그대로 */
    EvidenceAdd{..}, SupportAdd{..}, Mention{..}, Supersede(..), Conflict(..), LinkAttr(..),
    SourceMeta(..), SourceLink(..), AttachSource{..}, LensSnapshot{..}, ItemField{..}, Formula(..),
    Receipt(..), Forecast(..), LlmRun(..), ProposalMeta(..), FindingAck{..}, ScenarioMerged(..),
    Approval(..), VerifyStamp(..) }
// Standing += Superseded            CellValue += Measure { lo, hi, unit }
// QueueReason += MergeSuggested | SupersedeSuggested | ConflictSuggested | ScenarioMerge
// RejectCode  += UnitMismatch | NotRetrieved | InvalidInterval | InvalidProbability
pub trait FactView { fn source_origin(&self, id: &SourceId) -> Option<Origin>;
    fn has_statement(&self, id: &StatementId) -> bool; fn has_entity(&self, id: &EntityId) -> bool;
    fn has_item(&self, id: &ItemId) -> bool; fn identity_clash(&self, a: &EntityId, b: &EntityId) -> bool; }
```

### 5.3 Wave A(P0 라이브러리)와 Wave B(새 코어 모듈) — 15레인 동시

| 레인 | 소유 파일 | 내용 | 절 |
|---|---|---|---|
| A1 | `onto-core/src/store.rs`, `index.rs`, `onto-core/tests/index_equiv.rs` | 계측, 스키마 v2, `IndexFold`, 읽기 경로, `append_fast`, 밀어내기 PPR용 이웃 조회 | 2.0, 2.1 |
| A2 | `onto-core/src/extract.rs`, `text.rs` | 2패스, 4·5필드, 창 나누기, `merge_chunks`, `name_key`, `est_tokens` | 2.2 |
| A3 | `onto-core/src/state.rs`, `score.rs` | `solve`, `derive_ext`, `canonical_sources`, `visible_as_of`, `admit_light`, 사람 `Distinct` 우선, 구간 순위, 2.4의 #11·#14·#15 | 2.1, 3.2, 4.2 |
| A4 | `onto-core/src/verify.rs` | `verify_with(state, scope, &VerifyAux)`, 세탁 말뭉치, 렌즈 점검 10종, 2.4의 #12·#13 | 2.4, 4.5 |
| A5 | `onto-core/src/wiki.rs` | 새 블록(`discover`, `tests`), `Superseded`·`Measure` 표시, 렌즈 `blocks` 순서 | 4.5 |
| A6 | `onto-llm/src/lib.rs`, `profile.rs`, `budget.rs` | 프로필, `resolve`, 지출 장부, `complete_ex`, 추론 토큰 | 2.3 |
| A7 | `onto-ingest/src/lib.rs`, `meta.rs`, `decode.rs` | `published_hint`, PDF 거부, CP949 | 2.4 |
| B1 | `onto-core/src/units.rs` | 차원, 단위 파서, 구간, `eval` | 4.2 |
| B2 | `onto-core/src/retrieve.rs` | CSR, `ppr`, `rrf`, `pack` | 3.1, 3.3 |
| B3 | `onto-core/src/causal.rs` | 엣지 강도, 사슬, 순환 | 4.3 |
| B4 | `onto-core/src/discover.rs` | 발견 12종 | 4.1 |
| B5 | `onto-core/src/calib.rs` | Brier, ECE, 짝짓기 | 4.6 |
| B6 | `onto-core/src/entail.rs` | 입력 만들기, 사전 확인, 답 해석, 결정 | 4.4 |
| B7 | `onto-core/src/propose.rs` | 브리핑, 줄 해석, 겹침 제거, 버킷 | 4.5 |
| B8 | `onto-core/src/scenario.rs` | `eval`, `diff`, 파일 형식 해석 | 3.4 |

- 레인 사이 의존은 타입뿐이에요. 예: B4는 `CausalReport` **타입**을 받고 `causal_report` **함수**는 부르지 않아요. 부르는 쪽은 C예요.
- A3의 `score.rs`는 B1의 `units::convert`가 필요해요. 이것이 규칙 1의 유일한 예외라서 **B1을 A3보다 먼저 병합**해요. A3은 그 전까지 구간 순위를 뺀 나머지를 해요.

### 5.4 Wave C — 조립과 배선

**C-a (동시, A·B 병합 뒤)**

| 레인 | 소유 파일 | 내용 |
|---|---|---|
| C1 | `onto-app/Cargo.toml`, `src/lib.rs`, `src/config.rs` | 새 크레이트, `onto.toml` 읽기, 우선순위 |
| C2 | `onto-app/src/ingest_uc.rs` | `add`·`note`·추출 조립(창 병렬, 엔티티 합치기, `published`, 재개) |
| C3 | `onto-app/src/query_uc.rs` | 검색, 꾸러미, 이웃, 근거, 과거 시점 보기 |
| C4 | `onto-app/src/curate_uc.rs` | `merge`·`split`·`challenge`·`supersede`, 수신함, `Approval` |
| C5 | `onto-app/src/discover_uc.rs` | `discover`, `propose`, `counter`, `check --auto`, `calib`, `verify_with` 조립 |
| C6 | `onto-app/src/scenario_uc.rs` | 시나리오 파일, 병합 |
| C7 | `lenses/plan.toml`, `lenses/opportunity.toml`, `lenses/decide.toml`, `onto-core/tests/lenses_load.rs` | 렌즈 v2. 기존 두 파일은 새 열쇠만 더해요 |

**C-b (동시, C-a 병합 뒤)**

| 레인 | 소유 파일 | 내용 |
|---|---|---|
| C8 | `onto-cli/src/main.rs` | 새 동사 9개(`merge` `split` `challenge` `supersede` `discover` `propose` `counter` `scenario` `calib`), 새 플래그, 전역 `--json`, `init [PATH]`. 본문은 `onto-app` 호출뿐 |
| C9 | `onto-cli/src/mcp.rs` | BOM, `--toolset v1`, 도구 4개, 조회 관문, `hints` |
| C10 | `onto-cli/tests/v1_*.rs`, `crates/onto-bench/` | 끝에서 끝 시험, Rust 벤치 실행기(기준 2.0절) |

### 5.5 레인 발주문에 들어갈 것

```
1. 계약 파일 전문 + 이 명세에서 자기 절
2. 소유 파일 목록, 그 밖은 읽기만
3. 먼저 쓸 실패 시험 이름(2.1, 2.4의 표)
4. 금지: 구조체 필드 추가, 타입 선언부 수정, 다른 레인의 새 함수 호출, unwrap/expect, 자리 채우기 함수
5. 보고: 고친 파일, fmt·clippy·test 결과 원문, 못 한 것
```

---

## 6. 하위 호환과 불변식 점검표

### 6.1 원장 호환

| 규칙 | 확인 방법 |
|---|---|
| v0.1의 19개 이벤트는 태그·필드·직렬화가 한 글자도 안 바뀌어요 | `v01_ledger_roundtrip`: v0.1 원장 표본을 읽고 다시 써서 바이트가 같아요 |
| 새 정보는 새 태그로만 들어와요. v0.1 원장에는 그 태그가 없으니 읽기는 자동으로 돼요 | `v01_ledger_folds_to_same_state` |
| 새 구조체 안의 선택 필드는 `#[serde(default)]` | 계약 파일 |
| `Batch.v`는 필요한 최소 버전이에요. v0.1 이벤트만 쓰는 동안은 v0.1 바이너리도 그 원장을 읽어요 | `batch_version_is_minimal` |
| v2 배치가 하나라도 들어가면 v0.1 바이너리는 큰 소리로 실패해요(`state.rs:21`의 버전 관문, 또는 모르는 태그의 역직렬화 오류). 조용히 건너뛰지 않아요 | v0.1 바이너리로 실제 확인은 `안 돌림` `[?]` |
| `onto doctor`가 첫 v2 배치의 위치를 알려 줘요. 되돌리려면 그 앞까지가 v0.1과 호환돼요 | `doctor_reports_first_v2_offset` |
| 색인은 `index_version`이 다르면 다시 만들어요. 원장은 건드리지 않아요 | `old_index_is_rebuilt` |
| 옛 `onto.toml`: `extract_max_output_tokens = 2048`은 4096으로 올리고, `[store]`는 무시해요 | `old_toml_floor_applies` |

### 6.2 컴파일 호환 (145개 시험)

| 규칙 | 근거 `[V]` |
|---|---|
| 필드를 더하지 않는 구조체: `Source` `Statement` `Evidence` `Check` `Entity` `Identity` `Link` `InquiryOpen` `Item` `Criterion` `Cell` `SearchRun` `Verdict` `Prose` `HumanText` `Batch` `LlmConfig` `LlmRequest` `LlmReply` `IngestConfig` | 시험이 리터럴로 만들어요 |
| 예외는 `Lens`뿐이에요 | 리터럴이 `model.rs`의 `builtin` 안에만 있어요. `Eq`는 유지해요 |
| `State`에 필드 추가는 괜찮아요 | `#[derive(Default)]` (`model.rs:605`), 기존 필드 21개 |
| enum 변형을 더하면 고칠 곳: `Event` → `state.rs:30` / `Standing` → `verify.rs:784`, `wiki.rs:411` / `CellValue` → `score.rs:52`, `wiki.rs:457` | 빠짐없는 `match` |
| 시그니처를 유지하는 함수: `Store::open` `append_batch` `load_state` `rebuild_index` `search`, `parse_lines`, `apply`, `derive`, `admit`, `rank`, `rank_with_weights`, `verify`, `render_inquiry`, `LlmConfig::from_env`, `handle_request_with_policy` | 기존 호출부와 시험 |
| 트레이트에 더하는 메서드는 기본 구현을 가져요 | `MockLlm` |

### 6.3 동작 호환

| 면 | 규칙 |
|---|---|
| CLI | 기존 명령·플래그·종료 코드(0/2/3/4/5/6)는 그대로. `--dir`는 전역으로 만들지 않아요(`criterion --dir` 때문). 새 것은 더하기만 해요 |
| JSON 출력 | 열쇠를 더하기만 해요. 없애거나 뜻을 바꾸지 않아요 |
| MCP | 기본 묶음은 7개, 이름과 응답 모양 그대로. `onto_resolve`는 어느 묶음에도 없어요 |
| 위키 | `<!-- onto:auto -->` 블록 밖은 건드리지 않아요. 새 블록은 기존 방식대로 뒤에 붙어요 |
| 검색 | `include_neighbors = false`는 v0.1과 같은 순서 |
| 순위 | 구간이나 단위를 안 쓰는 탐구의 순위는 v0.1과 같아요. 예외 하나: 값이 하나뿐인 `LowerBetter`가 0 → 1.0 (결함 수정, 보고에 명시) |

### 6.4 불변식

| # | 불변식 | 지키는 곳 | 시험 |
|---|---|---|---|
| I1 | 원장은 덧붙이기만 해요. 고치거나 지우는 코드 경로가 없어요 | `store.rs` | `ledger_is_append_only` |
| I2 | 색인은 원장의 함수예요 | `index.rs` | `index_equals_fold` |
| I3 | 읽기 명령은 원장을 접지 않아요 | `store.rs` | `read_open_does_not_fold` |
| I4 | `AgentText`는 근거가 될 수 없어요 | `admit_light` | 기존 + `agent_text_never_evidence_v2` |
| I5 | 에이전트의 쓰기는 전부 큐로 가요. 예외는 시나리오 안뿐이고, 거기서 나올 때 다시 큐를 거쳐요 | `admit_light`, `scenario_uc` | `scenario_merge_requeues_agent_events` |
| I6 | 인용과 위치는 Rust가 문장 번호에서 잘라요. 모델이 쓰지 않아요 | `extract.rs` | 기존 |
| I7 | standing·알 수 있는 시각·대표 엔티티·발견·강도는 계산값이고 저장하지 않아요 | 전반 | `no_derived_fields_in_events` |
| I8 | 병합·무효화·충돌·철회는 덧붙이는 이벤트이고 되돌릴 수 있어요 | `state.rs` | `merge_then_split_roundtrip`, `supersede_then_withdraw` |
| I9 | 자동으로 받는 것은 이름·kind가 같은 `SameAs` 하나뿐이에요. 나머지 병합·무효화·충돌은 사람이 승인해요 | `ingest_uc` | `only_exact_sameas_is_auto` |
| I10 | 출처 묶음 하나는 한 표예요 | `causal`, `verify`, `discover` | `ten_copies_count_once` |
| I11 | 차원이 다른 숫자는 비교하지 않아요 | `score.rs` | `mismatched_units_become_unknown` |
| I12 | 검증 모델은 출처 이름과 주소를 보지 못해요 | `entail::build_payload` | `payload_has_no_source_identity` |
| I13 | 키 값은 어떤 파일·로그·이벤트에도 없어요. 변수 이름만 있어요 | `profile.rs`, `Approval` | `no_secret_in_outputs` |
| I14 | 지출은 죽었다 살아나도 한도를 넘지 못해요 | `budget.rs` | `stale_reservation_counts_as_spent` |
| I15 | 코어는 시계·네트워크·환경 변수를 읽지 않아요 | `onto-core` | 코드 검수(금지어 검색) |
| I16 | 코어에 분야 낱말이 없어요 | `onto-core` | `core_has_no_domain_words` (금지 낱말 목록 검색) |
| I17 | 같은 원장이면 같은 출력이에요. 병렬 추출도 창 번호 순으로 합쳐요 | 전반 | `parallel_extract_is_deterministic` |

---

## 7. 상태가 있는 흐름 ([E16] 7칸 표)

| 대상과 범위 | 상태 | 전이 | 실패 | 복구 | 소유권과 정리 | 근거 |
|---|---|---|---|---|---|---|
| **색인 따라잡기** (`index.rs`, 열기마다) | 없음 / 최신 / 뒤처짐 / 버전 다름 / 손상 | 뒤처짐 → 꼬리만 적용 → 최신. 없음·버전 다름·손상 → 0부터 적용 → 최신 | 적용 중 죽음, 원장이 색인보다 짧음(누가 잘라냄), 꼬리 지문 불일치 | 트랜잭션이 통째로 되돌아가 뒤처짐으로 남아요. 원장이 짧거나 지문이 다르면 0부터 다시 | 쓰기 잠금을 쥔 프로세스만 고쳐요. 읽기 프로세스는 뒤처진 것을 보면 잠금을 잡고 따라잡거나, 못 잡으면 그대로 답하고 "뒤처짐" 표시 | 2.1, `crash_between_append_and_index` |
| **지출 장부** (`budget.rs`, LLM 호출마다) | 예약 없음 / 예약됨 / 정산됨 / 낡은 예약 | 없음 → 예약(한도 확인) → 호출 → 정산 | 한도 초과, 호출 실패, 호출 중 죽음 | 초과면 호출 없이 오류. 호출 실패면 0으로 정산. 죽으면 낡은 예약이 최대 금액으로 남아요 | 파일 잠금 아래 덧붙이기만. 지우지 않아요. `onto doctor`가 낡은 예약 합계를 보여 줘요 | 2.3, `stale_reservation_counts_as_spent` |
| **창 추출** (`ingest_uc`, 문서마다) | 대기 / 실행 중 / 됨 / 잘림 / 실패 | 대기 → 실행 → 됨. 잘림 → 반으로 나눠 대기(깊이 2까지) | 잘림, 통신 오류, 예산 초과, 프로세스 죽음 | 됨인 창은 `LlmRun`이 남아 있어 다시 돌릴 때 건너뛰어요. ID가 결정적이라 중복이 안 생겨요 | 창 결과는 전부 모인 뒤 번호 순으로 한 배치에. 중간 결과는 메모리에만 | 2.2, `extract_resume_skips_done_windows` |
| **시나리오** (`scenario_uc`, 파일마다) | 열림 / 쌓임 / 병합 제안됨 / 병합됨 / 버림 / 낡음 | 열림 → 쌓임 → (에이전트) 병합 제안 → (사람) 병합됨. 어느 때든 버림. 31일 뒤 낡음(표시만) | 주 원장이 그 사이 바뀜, 일부 이벤트 거부, 병합 중 죽음 | 병합할 때 다시 판정하고 거부 목록을 보고. 병합의 두 배치는 한 잠금 아래 쓰고, 첫 배치만 남으면 큐에 걸려 있을 뿐이라 안전해요 | 파일은 만든 쪽이 써요. 스스로 지우지 않아요. `drop`은 옮기기만 해요 | 3.4, `scenario_merge_survives_crash` |

---

## 8. 안 돌린 것과 모르는 것

| 항목 | 상태 | 누가 언제 |
|---|---|---|
| 모든 `cargo` 명령, 벤치, 계약 파일 컴파일 | `안 돌림` | A0가 계약을 옮기며 |
| 약 400 ms의 원인 | `[?]` 가설만 | A1 첫날 (2.0) |
| 기준선 표의 verify·sync 숫자의 출처 | `[?]` | A1 첫날 재측정 (D5) |
| 4필드 `L|` 허용이 기존 11개 추출 시험과 부딪히는지 | `[?]` | A2가 실패 시험으로 |
| `eight_domains`의 검색 단언이 순서에 기대는지 | `[?]` | A1 |
| v0.1 바이너리가 v2 원장에서 어떻게 실패하는지 | `[?]` | C10 |
| 추론 끄기 `extra_body` 키 이름 | `[?]` | A6이 공급자 문서로 |
| 논문 파라미터 | `[?]` 보고서 인용 | 구현 전 B2·B3이 원문 대조 |
| 목표 수치(12 ms, 60 ms, 150–400 토큰) | 목표이지 측정값이 아님 | C10 |
| 4.3절 강도 사전값 | 이름 붙인 가정 | 판정이 쌓인 뒤 4.6 |
