아첨 없이 냉정하게 짚을게요. 전체 철학(Immutable Raw → Append-only Epistemic Ledger → Disposable Projection, 인간 영역 주권, onto-core의 순수 오프라인 격리)은 2026년 말 기준 최신 연구 흐름과 정확히 맞닿아 있어요.
하지만 현재 초안 그대로 DeepSeek 1214 스웜에 넘기면, 1) onto-core 병목과 타입 드리프트, 2) Windows/Obsidian 파일 동기화·JSONL 크래시, 3) 구식 전제(2-stage 강제, 64토큰 패딩)와 Inquiry God-Object 편향 때문에 v0.1이 첫 주 안에 망가질 가능성이 매우 높아요.

근거 수준 표기:
[V] 1차 출처(arXiv 원문·crates.io/docs.rs·공식 문서) 직접 검색 검증 · [V2] 표준 스펙·알고리즘·OS/SQLite/Obsidian 동작 원리 기반 검증 · [?] 1차 출처 미확인·실측 필요

핵심 수정 권고 요약 (BLOCKER / REDESIGN / KEEP)

등급
대상 영역
핵심 문제 요약
v0.1 필수 처방
근거
BLOCKER
onto-core / 워크스페이스 경계
onto-core에 전체 로직 ~75%가 몰려 스웜 병목 발생 + 순수 코어라면서 engine.rs에 LLM이 필요한 Cross-Domain Ping 반증 필터가 혼입됨
Phase 0에서 onto-types(순수 스키마·트레이트, ~300 LOC)를 별도 크레이트로 동결 후 병렬 구현. LLM 필터는 onto-cli 오케스트레이터로 이동
[V2]
BLOCKER
events.jsonl ↔ SQLite 동기화
CLI와 onto mcp 동시 쓰기 시 JSONL torn write/인터리빙 발생 + 모델이 "가변 스냅샷"과 "append-only 이벤트"로 혼재됨
std::fs::File::lock()(Rust 1.89+ 안정화) 단일 라이터 락 + EventEnvelope{seq, id, ts, payload} 명시 + SQLite는 last_applied_seq 체크포인트 재생 전용으로 고정
[V][
1
], [V2]
BLOCKER
wiki.rs 인간 영역 잠금 & auto-promotion
① 인간 블록이 wiki/에만 있으면 wiki/는 disposable이 아님(삭제 시 영구 유실) ② auto-promotion은 취약한 역파싱 지옥 ③ Windows fs::rename은 Obsidian 점유 시 SharingViolation 실패
① 컴파일 시 인간 블록을 ledger에 HumanBlockSnapshot 이벤트로 미러링 ② auto-promotion
v0.1 삭제
, 컴파일 영역 수정 시 덮어쓰기 중단+충돌 분리 ③ 개행 정규화·코드펜스 파서·Windows rename 재시도
[V2]
BLOCKER
데이터 모델 스키마 결함
Link.src_id/dst_id가 Entity/Statement 미구분, Inquiry에 options 필드 누락, depends_on 순환 시 t_known 무한 루프, SearchAbsence MCP 기록 툴 누락
NodeRef enum 도입, depends_on 쓰기 시 DAG 사이클 차단, Inquiry에서 도메인/모드별 필드 분리(ModeArtifact), onto_record_absence 추가
[V2]
REDESIGN
onto-llm 추출 전략 & 64토큰 정렬
arXiv:2408.02442 근거 2-stage 강제는 2026년 Structure Tax(2610.12056) 연구로 구식화. Rust에서 토크나이저 없이 64토큰 배수 정렬은 과설계
1-stage reasoning-first JSON
(인용→근거→분류 순서)을 기본으로 전환, 64토큰 패딩 삭제하고
정적 prefix 불변 규칙
만 강제, extra_body는 TOML 설정화
[V][
2
],[
3
],[
4
]
REDESIGN
verify.rs 매처 & 순환 인용 차단
단순 공백 정규화 substring 매처는 PDF/HTML 서식 때문에 오거부(false reject) 폭증. 숫자 존재 체크만으론 부정어/방향성 반전(Soundness) 미탐. 경로 기반 위키 차단은 복붙으로 우회됨
2단계 인용 매처(정규화 exact → fuzzy window + 원문 스팬 치환), MatchQuality/Warn 등급 분리, 컴파일 위키 shingle 지문 저장으로 복붙 순환 인용 감지
[V][
5
],[
6
], [V2]
REDESIGN
CJK 2-gram FTS5 & PPR 검색
2-gram 단독은 1글자·한영 경계(AI에이전트)·bag-of-bigrams 오탐·snippet() 깨짐 유발. 정적 PPR은 고차수 허브(AI, 금리)로 쏠림(CatRAG)
스크립트 경계 분리 + 3자 이상 인접 phrase/NEAR 변환 + UNINDEXED 원문 분리 + EntityRef.aliases 인덱스 주입 + PPR 차수 감쇠(1/deg^α)
[V][
7
],[
8
],[
9
]
REDESIGN
Inquiry / Link 숨은 도메인 편향
Inquiry가 비교표(criteria, matrix_cells) 중심 God-Object, Link.pred에 substitutes_for/limits/sign 등 공급망·CLD 잔재 잔존
Progressive Formalization: Inquiry 경량 코어 + 선택적 ModeArtifact, Link.pred 범용 7술어 + emergent label, API 키 없이도 도는 Minute-1 원샷 UX
[V2]
REDESIGN
onto-ingest & onto mcp 크레이트
htmd 단독 변환은 웹 네비바/푸터 노이즈 폭탄. rmcp v3.5.0은 최신이나 3.x 브레이킹 체인지로 DeepSeek 스웜이 옛 API로 환각할 위험 높음
dom_smoothie(Readability) → htmd 2단 파이프라인 적용. v0.1 MCP는 serde_json 순수 stdio JSON-RPC(~250 LOC) 권장(향후 rmcp 교체 가능하게 핸들러 분리)
[V][
10
],[
11
],[
12
]
KEEP
진실 계층·reversible 정체성·mechanism 대조
raw/ 불변 스냅샷, IdentityEvent(reversible=true) + contested 보류(2610.10265 실증과 일치), mechanism의 경쟁가설-예측관측 대조(2611.04473 적중), 결정론적 What-If
핵심 강점이므로 유지하되, 경쟁가설↔관측 Statement 링크를 구조적으로 완성
[V][
13
],[
14
]

1. 레퍼런스 · 2024–2026 논문 & Rust 크레이트 교차 검증

1.1 스펙에 인용된 전제 중 교정·업데이트가 필요한 4가지

arXiv:2408.02442 ("Let Me Speak Freely?") 기반 2-stage 강제 → 2026년 후속 연구로 수정 필요 [V]

2408.02442(Tam et al., EMNLP 2024)가 JSON-mode에서 추론 하락을 보고한 건 사실이지만, 논문 자체 분석에서도 주원인이 "답(answer) 키가 추론(reason) 키보다 앞에 놓였기 때문"이었고 2단계 NL-to-Format 변환 역시 소형 모델에서 변환 오류를 유발했어요[
15
],[
16
].

특히 2026년 10월 발표된 **Structure Tax (arXiv:2610.12056, Kumar et al., AACL-IJCNLP 2026)**는 구조화 출력의 성능 하락이 포맷 자체의 본질적 세금이 아니라
필드 순서(answer-first vs reasoning-first)
때문임을 증명했고, 근거·추론 필드를 앞세운 스키마는 자유 텍스트와 동등하거나 오히려 calibration이 우수함을 보였어요[
2
],[
17
]. EACL 2026 **Lost in Formatting**도 동일 정보 포맷 간 편차를 확인했어요[
16
].

교정:
v0.1 기본 추출은
1-stage reasoning-first JSON
(verbatim_quote → context_note → kind → claim_text 순서)으로 두어 호출 수·지연·비용을 절반으로 줄이고, JSON 파싱 실패 시에만 1회 repair 호출을 붙이세요.

DeepSeek 1214 (DeepSeek-V4.1-Flash-1214) 파라미터 및 64-token 정렬 오해 [V]

2026-12-14 공개된 DeepSeek-V4.1-Flash-1214(공식 별칭 deepseek-flash, 1M 컨텍스트, 384K 출력, 오프피크 input miss $0.15/1M, cache hit $0.003/1M, output $0.60/1M, 피크 2배)는 실존하며 가성비 선택 자체는 타당해요[
18
],[
19
],[
20
].

함정 A (Thinking 토글 편차):
DeepSeek 공식 API는 기본값이 thinking ON이며 extra_body: {"thinking": {"type": "disabled"}}로 꺼야 하지만, 서드파티 서버리스 호스트(예: DigitalOcean 등) 실측에서는 off 스위치가 없거나 reasoning_effort 허용값이 달라 400 오류가 발생해요[
21
],[
22
]. onto-llm 코드에 DeepSeek 전용 extra_body를 하드코딩하지 말고 onto.toml의 프로바이더별 extra_body 테이블로 주입하세요.

함정 B (64-token 블록 정렬 과설계):
DeepSeek 디스크 캐시가 64토큰 블록 단위인 건 맞지만[
3
],[
23
], Rust 바이너리에 DeepSeek 토크나이저를 얹어 강제로 64배수 패딩을 맞출 필요가 없어요. 자동 prefix 캐시는
일치하는 최장 64토큰 블록 경계까지 자동 히트
하므로, 타임스탬프·랜덤 ID·동적 예시를 앞쪽에 절대 넣지 않고
정적 시스템 프롬프트+스키마를 바이트 단위로 불변 고정
하는 규칙만으로 충분해요[
4
].

MemStrata (2606.26511, 2608.20685)의 한계와 놓친 결정적 반론 arXiv:2610.10265 [V]

MemStrata는 (subject, relation, object) 결정론적 supersession으로 stale-fact 오류를 ~0%로 낮췄지만, 본인들 후속 논문(2608.20685, 2026-08)에서 실제 변화 중 깔끔한 단일값 원자 전이는 **약 18%**뿐이라고 범위를 한정했어요[
24
],[
25
].

스펙이 놓친 UC Berkeley의 **Stale, Misattributed, or Late (arXiv:2610.10265, 2026-10)**는 더 치명적인 사실을 밝혔어요: 오픈 도메인에서
LLM 키 할당기의 병합 재현율(merge recall)은 0.062(6.2%) 이하
이며,
거짓 병합(false merge)은 최신 사실을 조용히 삭제
해 버려요[
14
].

시사점:
onto가 IdentityEvent를 reversible=true로 두고 충돌 시 자동 덮어쓰기 대신 contested로 띄운 설계는 완벽하게 옳아요 (KEEP). v0.1에서 자동 supersedes는 "동일 정규화 URI의 신규 SourceRevision"처럼 100% 결정론적인 경우에만 허용하세요.

HippoRAG 2 (2502.14802)의 정적 PPR → CatRAG (2602.01965)의 "Static Graph Fallacy" [V]

HippoRAG 2(ICML 2025)는 passage+phrase 이중 그래프와 PPR로 멀티홉 검색을 개선했지만[
26
],[
27
], **Findings of ACL 2026 CatRAG (arXiv:2602.01965)**는 정적 전이 확률 PPR이 고차수 허브 노드(예: AI, 미국, 금리)로 랜덤 워크를 빨아들이는 **Static Graph Fallacy(의미 표류)**를 일으킨다고 밝혔어요[
7
],[
28
],[
29
].

교정:
onto-core의 2-hop PPR 전이 가중치에 **허브 차수 감쇠(1 / deg(v)^α, 기본 α=0.5)**와 쿼리 scope 보너스를 반드시 넣으세요.

1.2 스펙이 놓친 2025–2026 필수 논문 및 오픈소스 6선

CoRefact (arXiv:2612.15725, 2026-12-09) — Claimify의 실전 대체재 [V]

스펙이 인용한 Claimify(2502.10855, ACL 2025)는 순수 산문 전제에 3단계+다수결 구조라 토큰 비용이 크고, 한국어 주어 생략 문맥에서 취약해요[
30
],[
31
],[
32
]. 2026년 12월 나온 CoRefact는
산문·표(Table)·목록(List)이 혼재된 문서에서 표 헤더/행 공지시(coreference)를 해소
하면서 Claimify 대비 훨씬 적은 토큰으로 동급 이상 성능을 달성해요[
33
],[
34
]. 재무표·벤치마크표·공모전 심사표를 다룰 onto 프롬프트는 CoRefact 방식으로 설계하세요.

DeepTRACE (arXiv:2509.04499, ICLR 2026) & From Fluent to Verifiable (arXiv:2602.13855, 2026-02) [V]

DeepTRACE는 현행 딥리서치 에이전트조차 논쟁 주제에서 한쪽으로 치우치고 인용 정확도가 40~80%에 불과함을 보였어요[
5
],[
35
].

2602.13855는 **Provenance Coverage(출처 텍스트 존재 여부)**와 **Provenance Soundness(인용문이 실제로 그 주장을 논리적으로 뒷받침하는지)**를 엄격히 분리했어요[
36
],[
6
]. 현재 verify.rs는 Coverage만 검사하므로 2절에서 보완책을 제시할게요.

CLAIMWRITER (arXiv:2608.28643, 2026-08, Salesforce AI Research) [V]

원문 사실 추출 → 아웃라인 매핑 → 소스 링크된 주장 집합에서 섹션 컴파일을 수행해 환각을 2.6~4.5배 줄이고, **소스 변경 시 해당 섹션만 국소 갱신(localized revision)**하는 패턴을 검증했어요[
37
],[
38
]. wiki.rs의 증분 재컴파일 기준 레퍼런스로 삼기 좋아요.

WriTrace (arXiv:2612.21949, 2026-12-14) [V]

인간-LLM 공동 작성 시 원문·콘텐츠맵·초안 3자 간 매개 격차를 줄이는 인터페이스로, 핵심 원문 커버리지를 39% 높였어요[
39
],[
40
]. Obsidian 인간 편집과 컴파일 위키의 경계를 나눌 때 참고할 최신 HCI 근거예요.

Zep / Graphiti (arXiv:2501.13956) & A-MEM (arXiv:2502.12110, NeurIPS 2025) [V]

Graphiti의
에피소드(원문) / 엔티티 / 커뮤니티 3계층 이중시간(valid_time vs ingestion/tx_time)
모델은 onto의 시간축 설계 혼동을 바로잡는 교과서예요[
41
],[
42
]. A-MEM은 새 노트가 기존 노트의 컨텍스트 링크를 진화시키는 Zettelkasten 패턴을 정식화했어요[
43
].

실전 LLM Wiki & 로컬 검색 오픈소스 검증 (synthadoc, tobi/qmd, Karpathy llm-wiki, nashsu/llm_wiki, nvk/llm-wiki, jonex) [V]

언급하신 프로젝트 모두 2026년 실존 확인됐어요[
44
],[
45
],[
46
],[
47
],[
48
].

특히 **synthadoc**의 1,985페이지 검색 벤치마크가 중요해요:
BM25 단독은 의역(paraphrased) 쿼리 top-5 재현율이 48%에 불과한 반면 하이브리드(벡터 결합)는 70%로 뛰었고, 중국어(CJK)는 키워드 검색 유지가 유리
했어요[
49
]. 또한 wiki_epoch 기반 쿼리 캐시 무효화와 CLAUDE.md/AGENTS.md 동시 생성 패턴은 실용적이에요[
50
],[
48
].
tobi/qmd
(32k stars) 역시 로컬 BM25를 기본 빠른 경로로 두고 필요 시 의미 검색으로 확장하는 2단 전략을 써요[
51
],[
52
].

시사점:
v0.1은 순수 Rust FTS5+PPR로 가볍게 가되,
의역/한영 교차 취약점(recall ~48%)을 인정하고 EntityRef.aliases 인덱스 주입 + SearchIndex trait 분리
로 v0.2 하이브리드 확장 길을 열어둬야 해요.

(참고: 인용하신 arXiv:2611.04473 "Treating the Symptom, Missing the Cause"(2026-11), AutoSchemaKG(2505.23628), EDC(2404.03868), Co-STORM(2408.15232), Selenite(2310.02161)은 모두 1차 원문과 스펙의 맥락이 정확히 일치함을 확인했어요 [V][
13
],[
53
],[
54
],[
55
],[
56
].)

1.3 Rust 크레이트 최신 생태계 검증 (2026년 12월 기준)

용도
권장 크레이트 및 확인 버전
판단 & 주의사항
근거
SQLite + FTS5
rusqlite = { version = "0.43", features = ["bundled"] }
최신 v0.43.0 확인. #![forbid(unsafe_code)]는 본인 크레이트에만 적용되므로 rusqlite 사용에 문제없음. 단 Windows 빌드 시 C 컴파일러(cc/MSVC) 필요
[V][
57
],[
58
]
웹 본문 추출
dom_smoothie = "0.20" + htmd = "0.8"
htmd v0.8.1(2026-12) 단독 사용 금지!
네비바/광고/푸터가 그대로 변환됨. 순수 Rust Readability 포팅 dom_smoothie(MIT, C 무의존)로 본문 추출 후 htmd로 GFM 테이블 포함 변환
[V][
11
],[
12
]
HTTP 클라이언트
reqwest = { version = "0.13", features = ["json"] }
v0.13.5부터
rustls가 기본 TLS 백엔드
로 변경됨(native-tls 불필요, Windows 교차 컴파일 깔끔)
[V][
59
],[
60
]
robots.txt
robotstxt = "0.3" 또는 texting_robots = "0.2"
직접 파싱 금지. robotstxt v0.3.0은 Google 파서 순수 Rust 포팅(Apache-2.0, 무의존성), texting_robots v0.2.2는 Crawl-Delay 지원
[V][
61
],[
62
],[
63
]
프로세스 파일 락
std::fs::File::lock() (표준 라이브러리)
Rust 1.89부터 안정화!
fs2/fs4 크레이트나 unsafe 없이 크로스플랫폼 파일 잠금 가능
[V][
1
],[
64
]
MCP stdio 서버
v0.1은 무의존성 serde_json JSON-RPC 2.0 직접 구현
(vs rmcp = "3.5")
공식 rmcp v3.5.0(MCP 2026-07-28 지원)은 성숙했으나
3.x 브레이킹 체인지와 proc-macro 문법
때문에 DeepSeek 1214 스웜이 옛 0.x/1.x 코드로 환각해 컴파일 실패할 확률이 매우 높음. 툴 6~7개 stdio 서버는 ~250줄 직접 구현이 스웜 성공률·바이너리 크기 면에서 압도적으로 안전(단
stdout에 println! 절대 금지
, 모든 로그는 stderr!)
[V][
65
],[
66
],[
67
],[
10
]
로컬 임베딩/벡터
fastembed v8.0.0 / sqlite-vec 0.1.10-alpha.4 →
v0.1 제외
ONNX 런타임/모델 다운로드 및 alpha C 확장은 v0.1 경량성 파괴. trait 경계만 유지
[V][
68
]

2. 데이터 모델 · 검증 · 위키 동기화 결함 적발

결함 1 [BLOCKER]: Append-only JSONL ↔ SQLite 동기화 및 동시 쓰기 크래시 [V2]

CLI + MCP 동시 쓰기 torn write:
사용자가 터미널에서 onto ingest를 돌리는 동안 Claude Code/Codex가 onto mcp를 통해 onto_propose_statement를 호출하면, 두 프로세스가 ledger/events.jsonl 끝에 동시에 append하면서 JSON 라인이 섞이거나 크래시 시 반쪽 줄이 남아요. SQLite의 WAL 모드는 events.jsonl을 보호해 주지 않아요.

스냅샷 레코드 vs 이벤트 로그 혼재:
2절의 6대 레코드는 status나 revision, matrix_cells를 가진
가변 상태 모델
인데, 저장소는 **append-only events.jsonl**로 적혀 있어요. 상태가 바뀔 때 전체 레코드를 덮어쓸지, 델타 이벤트를 쌓을지 명세가 비어 있어 스웜 구현 시 100% 충돌해요.

수정안:

.onto/write.lock에 std::fs::File::lock()으로 단일 라이터 직렬화[
1
].

모든 쓰기는
EventEnvelope { seq: u64, event_id: Ulid, recorded_at: DateTime<Utc>, actor: Actor, payload: EventPayload }
1줄로 직렬화 → write_all + sync_data()(fsync) 순서로 원장 기록.

SQLite projection_meta(last_applied_seq, last_byte_offset)를 두고,
모든 읽기/쓰기 전 JSONL 끝 미완성 줄(trailing partial line) 검증 + last_applied_seq 이후 이벤트만 단일 SQLite 트랜잭션으로 멱등 재생
하세요. 그러면 JSONL-SQLite 불일치가 원천 차단돼요.

결함 2 [BLOCKER]: wiki/ Disposable 모순 · auto-promotion 폭탄 · Windows/Obsidian 엣지케이스 [V2]

"Disposable Projection" 모순:
<!-- onto:human:begin --> 내용이 wiki/*.md에만 존재한다면 wiki/를 지우고 재생성(onto rebuild)하는 순간
인간이 쓴 노트가 전부 영구 증발
해요.

auto-promotion of edits inside compiled blocks (과설계 폭탄):
사용자가 컴파일된 Markdown 문장이나 표 셀을 자유롭게 고친 걸 LLM 없이 역파싱해 Statement + qualifiers + evidence 이벤트로 승격하는 건 불가능해요. 조금만 줄바꿈/포맷이 바뀌어도 오파싱으로 원장이 오염돼요.

Obsidian + Windows(.) 실전 장애 4종:

Live Preview HTML 주석 실종:
Obsidian Live Preview에서는 <!-- onto:human:begin -->가 보이지 않거나 빈 줄처럼 보여 사용자가 실수로 지우거나, 주석 바깥에 글을 쓰는 일이 빈번해요.

코드 펜스 오파싱:
인간 노트 안에 ```html\n<!-- onto:human:end -->\n``` 같은 예시를 쓰면 단순 문자열 검색 파서가 거기서 블록을 조기 종료해 뒷부분을 날려버려요.

1바이트 해시 잠금 + CRLF/Linter 오탐:
Windows Git autocrlf나 Obsidian Linter가 \n을 \r\n으로 바꾸거나 후행 공백을 제거하면 매번 롤백돼요.

Windows std::fs::rename 실패:
Linux와 달리 Windows에서는 Obsidian·Obsidian Sync·OneDrive·Defender가 파일을 잠깐만 열어도 MoveFileExW가 ERROR_ACCESS_DENIED (5) / SharingViolation (32)로 깨져요.

수정안:

인간 블록 원장 미러링:
onto compile / onto sync 시작 시 wiki/*.md의 모든 인간 블록을 파싱해, 내용이 바뀌었으면 ledger/events.jsonl에 HumanBlockCaptured { page_key, block_id, markdown, sha256 } 이벤트를 먼저 기록하세요. 이제 wiki/를 통째로 지워도 100% 복구되는 진짜 disposable projection이 돼요.

auto-promotion은 v0.1에서 완전 삭제하세요.
대신 Frontmatter에 onto_compiled_sha256을 기록하고, 컴파일 직전
컴파일 영역(인간 블록 제외)의 해시가 변했으면 절대 덮어쓰지 않고
해당 파일만 스킵 + wiki/_conflicts/<page>.md 생성 + onto inbox 경고로 처리하세요.

파서 & 잠금 규칙:
코드 펜스(``` / ~~~) 상태를 추적하는 상태 머신으로 마커를 파싱하고, 마커가 짝이 안 맞으면 해당 파일 덮어쓰기를 즉시 중단하세요. 바이트 해시 비교는 컴파일러 출력 전후(파싱한 원문 문자열이 개행 정규화 후 100% 보존되었는지) 내부 무결성 검증에만 쓰고, 파일 쓰기 전 (mtime, len) 재확인(TOCTOU 방어) + Windows rename 3회 지수 백오프 재시도를 넣으세요.

결함 3 [BLOCKER]: 6대 데이터 모델의 구조적 누락 및 타입 오류 [V2]

Link의 untyped src_id / dst_id:
causes, substitutes_for는 엔티티 간 관계인데 supports, contradicts는 명제(Statement) 간 관계예요. src_id: String에 엔티티 ID와 명제 ID를 섞으면 PPR과 역방향 추적에서 타입 오류가 반드시 발생해요. → **NodeRef enum (Entity(EntityId) | Statement(StatementId))**으로 강타입 분리하세요.

Inquiry에 options 필드 누락:
matrix_cells가 option_id를 참조하는데 정작 Inquiry에 선택지(options) 목록 자체가 빠져 있어요.

mechanism 모드의 대조 연결 단절:
arXiv:2611.04473의 핵심은 "어느 관측 증거가 어느 경쟁 가설의 예측을 지지/기각하는가"인데[
13
], 현재 competing_explanations의 expected_observables가 Statement와 연결되지 않는 평면 문자열이에요.

Statement.qualifiers 5필드 과밀:
저가 LLM(deepseek-flash)에 매번 { condition, exception, unit, as_of, applies_to } 5개 구조화 필드를 강요하면 대부분 null이거나 자유 서술이 제각각 들어가 결정론적 비교가 불가능해요. → v0.1은
condition: Option<String>, as_of: Option<String>, unit: Option<String> 3개
로 축소하세요.

lineage_cluster_id 구현 공백 & SearchAbsence 기록 경로 누락:
lineage_cluster_id 생성 알고리즘이 미정이면 스웜이 dead field로 방치해요(v0.1은 canonical_uri 정규화 + 텍스트 5-shingle MinHash/SimHash 유사도 ≥ 0.85 결정론적 클러스터링으로 고정). 또 onto-ingest에 검색 엔진이 없는데 MCP 툴 목록에 onto_record_absence가 빠져 있어 SearchAbsence를 아무도 못 채워요.

결함 4 [BLOCKER]: t_known 전파 사이클 무한 루프 & 시간축 3원 혼동 [V2]

DAG 사이클 크래시:
LLM이 제안한 depends_on에 S1 → S2 → S1 같은 순환 의존이 섞이면 max over derivation chain 재귀가 스택 오버플로우/무한 루프에 빠져요. verify.rs에서 depends_on 추가 시 DFS 도달 가능성 검사로
사이클을 쓰기 시점에 거부
해야 해요.

시간축 3종 혼동:
valid_time(세상에서 참인 기간), known_at(외부에 공개/관측된 시점 — 백테스팅/look-ahead 방지용), recorded_at(내 원장에 기록된 트랜잭션 시점)을 분리해야 해요[
42
]. 웹페이지·개인 메모의 절반 이상은 published_at이 없으므로, known_at은 Option<DateTime<Utc>> + known_at_basis (Published | RetrievedFallback | HumanAuthored)로 표기해야 과거 복기가 오염되지 않아요.

결함 5 [REDESIGN]: CJK 2-gram FTS5의 실전 깨짐 5종 [V] / [V2]

SQLite FTS5 내장 trigram이 2글자 CJK(금리, 한은, 주가, 특허)를 못 찾아 CJK 2-gram 프리토크나이징을 택한 판단은 맞아요[
8
]. 하지만 단순 2-gram은 아래 5가지에서 깨져요:

1글자 쿼리 0건:
"금", "칩", "핵", "원" 검색 실패 → 1글자 CJK 쿼리는 LIKE '%x%' 폴백 분기 필수[
8
].

한/영 혼용 경계 파괴:
"AI에이전트", "HBM3E수율", "Fed금리"에서 스크립트 경계를 안 자르면 "AI", "HBM3E", "Fed"가 통째로 묻혀 검색 0건이 돼요(실제 2026년 오픈소스 Hermes Agent 버그 #54242와 동일[
9
]). →
Unicode Script Boundary(Latin/Digit ↔ Hangul/Han/Kana) 기준 분리
후 Latin/Digit은 원형 유지, CJK 연속 구간만 2-gram 생성하세요.

Bag-of-bigrams 오탐 폭증:
"삼성전자"를 삼성 성전 전자 OR/AND로 찾으면 문서 앞쪽의 "삼성"과 뒤쪽의 "전자"가 떨어져 있어도 히트돼요. → **3글자 이상 CJK 토큰은 FTS5 인접 phrase("삼성 성전 전자")**로 쿼리 변환하세요.

snippet() / highlight() 출력 파괴:
프리토크나이징된 텍스트("반도 도체 체가")에 FTS5 snippet()을 걸면 깨진 문자열이 반환돼요. → FTS5 테이블에 raw_text UNINDEXED와 search_tokens 컬럼을 분리하고, 스니펫 하이라이팅은 raw_text에서 Rust로 수행하세요.

한↔영 교차 검색 단절:
영어 논문("Federal Reserve")을 한국어("연준")로 못 찾아요. → 인덱싱 시 해당 Statement에 연결된
EntityRef.aliases를 search_tokens 끝에 함께 주입
하면 v0.1에서도 임베딩 없이 교차 검색이 작동해요.

결함 6 [REDESIGN]: verify.rs 매처의 과다 거짓 거부 · Soundness 공백 · 순환 인용 구멍 [V] / [V2]

Verbatim Quote 거짓 거부(False Reject):
PDF나 htmd 출력에는 **볼드**, 스마트 따옴표(“”), 비분리 공백(\u{00A0}), 하이픈 줄바꿈(compu-\nter), Markdown 표 파이프(|)가 섞여 있어요. 공백 정규화만 하는 매처는 LLM이 **를 떼거나 따옴표를 "로 바꾼 정상 인용의 상당수를 거부해요.

처방:
① Canonical Exact (NFKC + 따옴표/대시 통일 + 마크다운 강조/링크 기호 스트립 + 공백 축약) → ② 실패 시
문자/토큰 슬라이딩 윈도우 Fuzzy Alignment (유사도 ≥ 0.90)
통과 시 MatchQuality::Fuzzy를 찍고
원본 바이트 오프셋과 실제 원문 스팬으로 치환
해 저장하세요.

Provenance Coverage vs Soundness 공백:
DeepTRACE와 2602.13855가 경고하듯, 원문에 인용문과 숫자 "15%"가 존재해도(Coverage 통과), 원문의 *"15% 감소"*를 *"15% 증가"*로 뒤집거나 조건절("단, 보조금 제외 시")을 잘라먹으면(Soundness 실패) 통과해 버려요[
5
],[
6
].

처방:
결정론적 검증 결과를 Verified | VerifiedWithWarning(reasons) | Rejected 3단계로 나누고, 부정어/방향어(not/never/감소/증가/제외/미만/이상) 불일치 시 VerifiedWithWarning으로 inbox에 표시하세요. decide 매트릭스 셀이나 contested 해소 같은 고중요도 주장에만 선택적으로 1회 LLM entailment(Soundness) 체크를 거세요.

순환 인용 차단의 복붙 구멍:
wiki/ 경로 문자열만 막으면, 사용자가 위키 내용을 개인 메모로 복붙하거나 외부 에이전트가 위키를 요약해 onto_ingest_text로 재주입할 때 100% 뚫려요. 반면 wiki/ 안의 인간 블록은 1차 메모인데 경로 차단 시 인용이 막혀요.

처방:
① 컴파일된 위키 영역의 문단별 5-shingle 해시를 .onto/index.sqlite에 저장해 두고, 새 입력이 컴파일 위키 문단과 70% 이상 겹치면 CircularWikiOverlap 경고/거부 ② wiki/ 내부의 human 블록은 origin: HumanBlock으로 명시적 구분 허용.

3. DeepSeek 1214 스웜 병렬 구현 적합성, 절제 & v0.1 고정 계약

3.1 왜 현재 4크레이트 구조는 스웜 구현 시 드리프트하는가 [V2]

부하 불균형 & 직렬 병목:
현재 onto-core에 전체 코드의 ~75%(모델+원장+SQLite+FTS5+PPR+검증+5대 모드+매트릭스+What-If+Impact Diff+위키 컴파일러+린터)가 몰려 있어요. DeepSeek 1214 워커 1명이 onto-core를 다 짜면 컨텍스트 후반부 품질 저하("dumb zone")가 오고, 여러 워커가 동시에 onto-core를 고치면 타입 충돌이 끝없이 나요.

아키텍처 경계 위반:
onto-core는 네트워크/LLM 무의존이라면서 engine.rs 스펙에 *"Cross-Domain Ping (... + 1 cheap LLM falsification filter)"*가 들어 있어요.

스웜 병렬화 해결책 — onto-types 분리 (5크레이트) + Phase 0 선(先)동결:

```text
Phase 0 (리드/인간이 먼저 작성·컴파일 통과 후 파일 잠금 — 스웜 수정 금지):
  crates/onto-types/   # 순수 serde struct/enum, ID newtype, Error, 핵심 Trait (~300 LOC, 0 로직)

Phase 1 (DeepSeek 1214 워커 5~6명 완전 병렬 실행 — 상호 의존 0!):
  Worker A: onto-core/src/{ledger.rs, sqlite.rs, fts_cjk.rs}   (저장소·체크포인트·CJK FTS5)
  Worker B: onto-core/src/{verify.rs, graph.rs}                (매처·사이클/t_known·차수감쇠 PPR)
  Worker C: onto-core/src/{matrix.rs, inbox.rs, wiki.rs}       (What-If·Impact Diff·위키 컴파일러)
  Worker D: onto-ingest/                                       (robots.txt·HTTP·dom_smoothie+htmd·로컬파일)
  Worker E: onto-llm/                                          (OpenAI 호환 클라이언트·reasoning-first 프롬프트·예산 캡·Mock)

Phase 2 (통합 워커 1~2명):
  Worker F: onto-cli/                                          (clap CLI·오케스트레이션·순수 stdio MCP·크로스도메인 E2E 테스트)
```

3.2 v0.1에서 과감히 자를(CUT / DEFER) 과설계 목록

항목
판정
이유
대체 방안 (v0.1)
컴파일 블록 내 인간 수정 auto-promotion
CUT
역파싱 취약, 데이터 오염 1순위
컴파일 영역 해시 드리프트 감지 → 덮어쓰기 중단 + _conflicts/ 보존
64토큰 배수 패딩/정렬 로직
CUT
토크나이저 의존성 불필요[
3
]
정적 System Prompt 불변 고정 + 가변 입력 후치
강제 2-stage 추출 파이프라인
DEFER
2610.12056 근거 불필요한 2배 비용/지연[
2
]
1-stage reasoning-first JSON + 실패 시 1회 JSON repair
onto-ingest 내장 외부 CLI 훅(Docling/Crawl4AI)
CUT
OS별 경로/서브프로세스 버그 폭증
Unix 파이프 지원 (docling a.pdf | onto ingest --stdin --uri ...)
rmcp v3.5.0 SDK 의존
DEFER (권장)
3.x API 변경으로 스웜 환각 위험 높음[
10
]
serde_json 기반 순수 stdio JSON-RPC 2.0 (~250 LOC), 내부 핸들러 분리
5개 모드별 거대 전용 엔진
SIMPLIFY
v0.1 코드량 폭발 + 도메인 편향 유발
공통 그래프/명제 엔진 1개 + ModeArtifact 태그 유니온 + 모드별 Markdown 렌더러

3.3 v0.1에서 반드시 고정할 Rust 타입 · 트레이트 · CLI/MCP 계약 (onto-types)

아래 계약을 Phase 0에서 crates/onto-types/src/lib.rs로 컴파일 고정한 뒤 스웜에 배포하세요.

```rust
// crates/onto-types/src/lib.rs  (#![forbid(unsafe_code)])
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// 1. 강타입 ID (ULID 문자열 래퍼 — Entity/Statement/Source 혼동 원천 차단)
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SourceId(pub String);
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct StatementId(pub String);
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EntityId(pub String);
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct LinkId(pub String);
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct InquiryId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "type", content = "id", rename_all = "snake_case")]
pub enum NodeRef {
    Entity(EntityId),
    Statement(StatementId),
    Source(SourceId),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "id", rename_all = "snake_case")]
pub enum Actor {
    Human,
    Model(String),
    Agent(String),
}

// 2. Append-Only 원장 단일 봉투 (JSONL 1줄 = EventEnvelope 1개)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventEnvelope {
    pub seq: u64,
    pub event_id: String,            // ULID
    pub recorded_at: DateTime<Utc>,  // transaction time (t_tx)
    pub actor: Actor,
    pub payload: EventPayload,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum EventPayload {
    SourceAdded(SourceRevision),
    StatementUpserted(Statement),
    StatementStatusChanged {
        id: StatementId,
        status: StatementStatus,
        reason: String,
    },
    EntityUpserted(EntityRef),
    IdentityLinked(IdentityEvent),
    LinkAdded(Link),
    InquiryUpserted(Inquiry),
    AbsenceRecorded(SearchAbsence),
    VerdictRecorded(Verdict),
    HumanBlockCaptured {
        page_key: String,
        block_id: String,
        markdown: String,
        sha256: String,
    },
}

// 3. 핵심 6대 도메인 레코드 (결함 교정 반영)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceRevision {
    pub id: SourceId,
    pub origin: SourceOrigin,           // Web | File | Note | Stdin | HumanBlock
    pub uri: String,                    // 정규화된 URI 또는 상대 경로
    pub title: String,
    pub published_at: Option<DateTime<Utc>>,
    pub retrieved_at: DateTime<Utc>,
    pub content_hash: String,           // SHA-256 (정제 텍스트 기준)
    pub lineage_cluster_id: String,     // 근사 중복 클러스터 ID (SimHash/URL 기반)
    pub raw_rel_path: String,           // raw/ 내 정제 텍스트 경로 (인용 오프셋 기준!)
    pub raw_original_path: Option<String>, // 원본 HTML 등 (보존용)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceOrigin { Web, File, Note, Stdin, HumanBlock }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Statement {
    pub id: StatementId,
    pub scope: String,                  // 기본값 "general" (자유 태그)
    pub kind: StatementKind,            // Observation | Inference | Assumption | Hypothesis
    pub text: String,
    pub qualifiers: Qualifiers,         // v0.1 경량 3필드
    pub valid_from: Option<String>,     // ISO-8601 부분 날짜 허용 ("2026-Q3", "2026-12-01")
    pub valid_to: Option<String>,
    pub known_at: Option<DateTime<Utc>>,
    pub known_at_basis: KnownAtBasis,   // Published | RetrievedFallback | HumanAuthored | Derived
    pub entity_ids: Vec<EntityId>,      // 검색 별칭 주입 + 그래프 앵커용!
    pub evidence: Vec<EvidenceRef>,
    pub depends_on: Vec<DependencyRef>,
    pub status: StatementStatus,        // Active | Contested | Retracted | Stale
    pub verify_warnings: Vec<String>,   // Soundness/부정어/퍼지매칭 경고 보존
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatementKind { Observation, Inference, Assumption, Hypothesis }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatementStatus { Active, Contested, Retracted, Stale }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KnownAtBasis { Published, RetrievedFallback, HumanAuthored, Derived }

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Qualifiers {
    pub condition: Option<String>,
    pub as_of: Option<String>,
    pub unit: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceRef {
    pub source_id: SourceId,
    pub byte_range: Option<(usize, usize)>, // verify.rs가 원문에서 확정한 바이트 스팬
    pub verbatim_quote: String,
    pub stance: Stance,                 // Supports | Challenges
    pub match_quality: MatchQuality,    // Exact | Normalized | Fuzzy | Unverified
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stance { Supports, Challenges }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchQuality { Exact, Normalized, Fuzzy, Unverified }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyRef {
    pub target_id: StatementId,
    pub dep_kind: DepKind,              // NecessaryAnd | FacilitatorOr | Premise (범용!)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DepKind { NecessaryAnd, FacilitatorOr, Premise }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityRef {
    pub id: EntityId,
    pub canonical_name: String,
    pub entity_kind: EntityKind,        // Actor | Concept | Artifact | Variable | Event
    pub scope: Option<String>,          // None이면 global, Some(s)면 scoped 동음이의어 분리
    pub definition: Option<String>,
    pub aliases: Vec<Alias>,            // 한/영 교차 FTS5 검색의 핵심!
    pub external_ids: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind { Actor, Concept, Artifact, Variable, Event }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alias { pub lang: String, pub name: String }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentityEvent {
    pub mention_a: EntityId,
    pub mention_b: EntityId,
    pub relation: IdentityRelation,     // SameAs | AnalogTo | DistinctFrom
    pub basis: String,
    pub reversible: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IdentityRelation { SameAs, AnalogTo, DistinctFrom }

// 4. 범용 Link (도메인 잔재 제거 + emergent label)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Link {
    pub id: LinkId,
    pub src: NodeRef,
    pub dst: NodeRef,
    pub pred: LinkPred,
    pub label: Option<String>,          // AutoSchemaKG/EDC식 자유 술어 보존 (예: "substitutes_for")
    pub polarity: Option<i8>,           // +1 | -1 (인과/영향 관계일 때만 선택 사용)
    pub scope: String,
    pub statement_id: StatementId,      // 필수 출처 명제!
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkPred {
    Causes, Enables, Constrains, Supports, Contradicts, PartOf, RelatedTo
}

// 5. 경량 Inquiry + 점진적 구조화(Progressive Formalization)용 ModeArtifact
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Inquiry {
    pub id: InquiryId,
    pub title: String,
    pub question: String,
    pub scope: String,
    pub mode: CognitiveMode,
    pub statement_ids: Vec<StatementId>,
    pub open_questions: Vec<OpenQuestion>,
    pub artifact: ModeArtifact,         // 필요할 때만 붙는 모드별 구조!
    pub revision: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CognitiveMode { Explore, Mechanism, Opportunity, Learn, Decide }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenQuestion {
    pub id: String,
    pub text: String,
    pub priority: u8,
    pub resolved_by: Option<StatementId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "artifact_kind", rename_all = "snake_case")]
pub enum ModeArtifact {
    None,
    Mechanism { hypotheses: Vec<CompetingHypothesis> },
    Opportunity {
        friction: Vec<StatementId>,
        workarounds: Vec<StatementId>,
        changed_constraints: Vec<StatementId>,
        next_test: Option<String>,
    },
    Learn {
        concept_ids: Vec<EntityId>,
        transfer_prompts: Vec<String>,
    },
    Decide {
        options: Vec<DecisionOption>,   // 기존 스펙에서 누락됐던 필수 필드!
        criteria: Vec<Criterion>,
        cells: Vec<MatrixCell>,
        accepted_option_id: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompetingHypothesis {
    pub id: String,
    pub label: String,
    pub expected_observables: Vec<ObservableExpectation>,
    pub status: HypothesisStatus,       // Leading | Viable | Refuted | Untested
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObservableExpectation {
    pub text: String,
    pub matched_statement_ids: Vec<(StatementId, Stance)>, // 2611.04473 대조 검증 핵심!
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HypothesisStatus { Leading, Viable, Refuted, Untested }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionOption { pub id: String, pub name: String, pub note: Option<String> }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Criterion {
    pub id: String,
    pub name: String,
    pub unit: Option<String>,
    pub weight: f64,
    pub direction: CriterionDir,        // HigherBetter | LowerBetter | Constraint
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CriterionDir { HigherBetter, LowerBetter, Constraint }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatrixCell {
    pub option_id: String,
    pub criterion_id: String,
    pub numeric_value: Option<f64>,     // 결정론적 What-If 계산용
    pub display_value: String,
    pub statement_id: Option<StatementId>,
    pub state: CellState,               // Observed | Inferred | Unknown | Contested
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CellState { Observed, Inferred, Unknown, Contested }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchAbsence {
    pub inquiry_id: InquiryId,
    pub slot_label: String,
    pub query: String,
    pub lang: String,
    pub source_kind: String,
    pub hits: u32,
    pub relevant_found: u32,
    pub searched_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Verdict {
    pub target: NodeRef,
    pub action: String,                 // "accept" | "reject" | "predict" | "mastered" | "missed"
    pub prediction: Option<String>,
    pub outcome: Option<String>,
    pub notes: Option<String>,
    pub at: DateTime<Utc>,
}
```

크레이트 간 고정 트레이트 3개 (onto-types/src/traits.rs)

```rust
// 1. onto-core가 구현 (동기, 오프라인, 100% 결정론적)
pub trait KnowledgeStore {
    fn append_event(&mut self, actor: Actor, payload: EventPayload) -> Result<EventEnvelope, OntoError>;
    fn sync_projection(&mut self) -> Result<u64, OntoError>; // JSONL -> SQLite 증분 재생
    fn search(&self, query: &SearchQuery) -> Result<Vec<SearchHit>, OntoError>; // FTS5 + CJK + PPR
    fn get_source_text(&self, id: &SourceId) -> Result<String, OntoError>;
    fn get_inquiry(&self, id: &InquiryId) -> Result<Option<Inquiry>, OntoError>;
    fn list_inbox(&self, limit: usize) -> Result<Vec<InboxItem>, OntoError>;
}

// 2. onto-ingest가 구현 (비동기 네트워크/파일 전처리)
#[async_trait::async_trait]
pub trait Ingestor: Send + Sync {
    async fn fetch_url(&self, url: &str) -> Result<IngestedDocument, OntoError>;
    fn read_local(&self, path: &std::path::Path) -> Result<IngestedDocument, OntoError>;
    fn from_text(&self, title: &str, uri: &str, origin: SourceOrigin, text: &str) -> IngestedDocument;
}

// 3. onto-llm이 구현 (BYOK OpenAI 호환 + MockLlmProvider)
#[async_trait::async_trait]
pub trait LlmProvider: Send + Sync {
    fn model_id(&self) -> &str;
    /// Reasoning-first 1-stage 추출 (근거 원문 인용 -> 해석 -> 주장/엔티티/링크 후보)
    async fn extract_candidates(&self, req: ExtractionRequest) -> Result<ExtractionOutput, OntoError>;
    /// Cross-Domain Ping 반증 필터 등 단발성 저비용 JSON 판정
    async fn falsify_link(&self, req: FalsificationRequest) -> Result<FalsificationResult, OntoError>;
    fn spent_usd(&self) -> f64;
}
```

고정 CLI & MCP 계약 (onto-cli)

CLI 서브커맨드 (총 8개로 절제):

onto init [--dir <path>] — raw/, ledger/, wiki/, .onto/, onto.toml.example, AGENTS.md/CLAUDE.md 생성

onto add <url-or-path> [--scope <tag>] [--no-llm] — 수집 + (API 키 있으면) 추출 + 결정론적 검증 + 위키 증분 컴파일
원샷

onto note "<text>" [--scope <tag>] [--title <t>] — API 키 없이도 1초 만에 인간 관찰/가설 기록 + 컴파일

onto search "<query>" [--scope <tag>] [--hops 2] [--json] — CJK 2-gram FTS5 + 차수감쇠 PPR 검색

onto inquiry <new|show|whatif|mode> ... — 문제 상태 조회/생성/결정론적 What-If 민감도 계산

onto inbox [--limit 10] [--json] — 고신호 항목(철회/충돌/순위 반전/드리프트/교차 도메인 후보) 출력

onto compile [--rebuild] — HumanBlockCaptured 미러링 + 증분 Obsidian 위키 컴파일 + 린터 요약

onto mcp — stdio JSON-RPC 2.0 서버 실행 (로깅은 반드시 stderr로만 출력!)

MCP 툴 계약 (7개 — 누락됐던 SearchAbsence 추가):

읽기 전용 4개: onto_search, onto_read_inquiry, onto_matrix_whatif, onto_inbox

쓰기/제안 3개 (전부 verify.rs 관문 통과 필수): onto_ingest_text, onto_propose_statement,
onto_record_absence

4. 숨은 도메인 편향 최종 점검 & 첫 1분(Minute-1) 제로마찰 보완안

4.1 여전히 남아 있는 도메인 편향 잔재 4가지 [V2]

Inquiry = 비교표(Decision Matrix) 편향:
현재 스펙의 Inquiry는 criteria, matrix_cells, goal, constraints, accepted_decision이 최상위 필수 슬롯처럼 자리 잡고 있어요. 사용자가 *"Transformer MLA 어텐션 구조 공부"*나 *"일본 엔캐리 트레이드 역사 정리"*를 시작하면 전체 필드의 70%가 쓸모없는 빈 껍데기가 돼요. → 위 3.3의
ModeArtifact 태그 유니온
으로 분리하면, 탐색·학습·메커니즘 모드에서 비교표 잔재가 완전히 사라져요.

Link.pred의 공급망·시스템다이내믹스 잔재:

substitutes_for(희토류·소재 대체재 분석의 흔적)와 limits(공급망 병목의 흔적), 그리고 모든 엣지에 강제된 sign: +1 | -1 | 0(거시경제/CLD 인과루프 잔재)가 코어 enum에 박혀 있어요.

반면 모든 학문·학습의 기본 관계인 part_of(구성/분류)가 빠져 있어요.

→ 3.3처럼 **Causes | Enables | Constrains | Supports | Contradicts | PartOf | RelatedTo + 선택적 label: Option<String> + 선택적 polarity: Option<i8>**로 바꾸면, 공급망(label: "substitutes_for"), 주식(polarity: Some(-1)), 기술 학습(PartOf) 모두 억지 매핑 없이 자연스럽게 표현돼요.

depends_on의 전략 컨설팅 이슈트리 편향:
necessary_and | facilitator_or만 두면, 일상적인 기술 학습의 "선행 개념(premise)"이나 일반 추론의 근거 연결을 강제로 AND/OR 논리 게이트에 끼워 맞춰야 해요. → DepKind::Premise를 기본값으로 추가하고, NecessaryAnd / FacilitatorOr는 decide 역방향 분석을 원할 때만 쓰도록 완화하세요.

감사(Audit) 과잉 문법:
SearchAbsence, lineage_cluster_id, qualifiers 5필드는 금융·실사·공모전 조사에서는 강력하지만, 독서 메모·아이디어 스케치에서는 마찰이 돼요. **모든 감사 필드는 백그라운드 자동화 또는 선택 부착(opt-in)**으로 숨기고, 사용자 앞단에는 절대 강요하지 마세요.

4.2 아무 주제나 첫 1분 만에 매끄럽게 돌아가는 Minute-1 UX 설계 [V2]

API 키 0원 / 오프라인 첫 30초 동작 보장:

```bash
onto init
onto note "금리 인하 사이클에서 중소형 바이오의 임상 자금조달 비용이 줄어든다" --scope bio-macro
onto add ./paper.md --no-llm
onto search "금리 바이오"
```

LLM API 키를 설정하기 전에도 수집 → 원장 기록 → CJK 검색 → Obsidian 위키 컴파일이 100% 돌아가야 개인 사용자와 오픈소스 기여자가 첫 1분 안에 이탈하지 않아요.

Mode-Lazy & Scope-Optional 기본값:
onto add <url> 실행 시 --scope를 안 주면 "inbox"(또는 LLM이 제안한 기존 유사 scope)로 자동 분류하고, Inquiry도 사용자가 문제를 구조화하고 싶을 때 onto inquiry new로 승격하세요. 처음부터 5대 모드 중 하나를 고르라고 강요하지 마세요.

진입 시 AGENTS.md / CLAUDE.md 자동 생성 (synthadoc 패턴[
48
]):
onto init이 루트에 AGENTS.md와 CLAUDE.md를 함께 깔아 두어, 사용자가 Antigravity·Claude Code·Codex를 열자마자 별도 설정 없이 onto mcp를 통해 읽고 제안하는 워크플로우가 즉시 연결되게 하세요.

바로 착수하기 전 실행 체크리스트 (우선순위 순)

오늘(Phase 0):
onto-types 크레이트를 먼저 만들고 위 3.3 스키마·트레이트를 컴파일 고정(cargo check -p onto-types).

Phase 0.5 (테스트 픽스처 3종 고정):
스웜을 풀기 전에 도메인 편향 차단 검증용 골든 픽스처 3개(① 창업/공모전 기획서 ② 거시경제/실적 표 포함 기사 ③ AI 논문/한국어 학습 노트)와 MockLlmProvider 응답 JSON을 tests/fixtures/에 미리 박아 두세요.

Phase 1 (DeepSeek 1214 스웜 병렬 투입):
onto-types를 읽기 전용으로 잠그고 5개 워커를 병렬 투입한 뒤, 모든 워커의 완료 조건을 cargo clippy -- -D warnings && cargo test 통과로 고정하세요.

실측 필요 [?]:
DeepSeek 1214(deepseek-flash, non-thinking vs reasoning_effort="low")에서 한국어+영어 혼합 표 문서의 1-stage reasoning-first JSON 추출 정확도와 인용문 fuzzy 매칭률은 골든 픽스처 3종으로 첫 프로토타입 직후 반드시 정량 측정(목표: 인용 매칭 ≥ 92%, JSON 파싱 성공 ≥ 98%)해서 프롬프트를 조정하세요.

1
stackoverflow.com
2
arxiv.org
3
deepseek.com
4
leonecloud.com
5
arxiv.org
6
epistamate.com
7
arxiv.org
8
agensi.io
9
github.com
10
vercel.app
11
crates.io
12
outl.app
13
arxiv.org
14
arxiv.org
15
arxiv.org
16
semanticscholar.org
17
openreview.net
18
qveris.ai
19
morphllm.com
20
munderdiffl.in
21
digitalocean.com
22
deepseekai.guide
23
arxiv.org
24
arxiv.org
25
arxiv.org
26
arxiv.org
27
emergentmind.com
28
aclanthology.org
29
semanticscholar.org
30
arxiv.org
31
core.today
32
reddit.com
33
arxiv.org
34
arxiv.org
35
iclr.cc
36
arxiv.org
37
arxiv.org
38
arxiv.org
39
arxiv.org
40
opentrain.ai
41
arxiv.org
42
getzep.com
43
arxiv.org
44
unabyss.com
45
github.com
46
github.com
47
github.com
48
github.com
49
github.com
50
github.com
51
hellogithub.com
52
github.com
53
scribd.com
54
arxiv.org
55
arxiv.org
56
arxiv.org
57
lobehub.com
58
lib.rs
59
github.com
60
ianwwagner.com
61
crates.io
62
lib.rs
63
crates.io
64
medium.com
65
github.com
66
crates.io
67
dev.to
68
arewelearningyet.com
"HippoRAG 2" arxiv
"tobi/qmd" github search engine markdown
"Stale, Misattributed, or Late" arxiv personal memory 2026
"Claimify" arxiv claim extraction
"WriTrace" arxiv 2026
"File::lock" rust stabilized version OR "fs4" crate
"Karpathy" "llm-wiki" OR "llm wiki"
"DeepSeek" "1214" OR "deepseek-flash" API cache 64 token
"synthadoc" OR "jonex" wiki LLM github
"From Fluent to Verifiable" "Claim-Level Auditability" arxiv 2026
"Selenite" sensemaking LLM arxiv OR CHI
"rmcp" rust crate MCP SDK official
"Zep" "Graphiti" temporal knowledge graph arxiv 2025
"nashsu/llm_wiki" OR "nvk/llm-wiki" github
"EDC" "Extract, Define, Canonicalize" arxiv
"rusqlite" site:crates.io OR site:lib.rs 2026
"Co-STORM" arxiv sensemaking
"dom_smoothie" rust crate readability 2026
"texting_robots" OR "robotstxt" rust crate site:crates.io OR site:lib.rs
"fastembed" OR "sqlite-vec" rust crate 2026
"2610.12056" arxiv "Structure Tax"
"2611.04473" arxiv
"DeepTRACE" arxiv 2026 OR "A-MEM" arxiv 2025
"A-MEM" "Agentic Memory" arxiv 2025
"CLAIMWRITER" "Redesigning and Auditing Deep Research Writing" arxiv 2026
"2408.02442" arxiv format restrictions LLM
"CatRAG" "Breaking the Static Graph" arxiv id
"sqlite fts5" trigram 2-character CJK limitation OR bigram
"deepseek" "64" token prefix cache OR "deepseek-flash" "thinking" parameter API 2026
"MemStrata" arxiv OR github
"2612.15725" arxiv "CoRefact"
"AutoSchemaKG" arxiv
"rusqlite" crate latest version 2025 2026 bundled fts5
"htmd" rust crate HTML to markdown latest version
"DeepSeek" "64-token" OR "64 tokens" prefix cache "api-docs.deepseek.com"
"reqwest" crate latest version 2026 rustls