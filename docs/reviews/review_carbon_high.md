근거 표기 범례:
[V] 1차 출처(arXiv 논문·공식 API 문서·crates.io) 직접 검증 · [V2] 설계 명세의 결정론적/논리적 귀결 및 교차 검증 · [?] 서빙/워크로드 의존 실측 필요 가설

0. 핵심 수정 권고 요약 (BLOCKER / REDESIGN / KEEP)

등급
영역
대상 항목
냉정한 진단 및 필수 조치 요약
BLOCKER
onto-llm
deepseek-flash(1214) 기본 Thinking 모드 함정
공식 API에서 deepseek-flash(DeepSeek-V4.1-Flash-1214)는
thinking: enabled(effort high)가 기본값
이에요 [V][
1
][
2
]. 요청에 {"thinking": {"type": "disabled"}}를 명시하지 않으면 대량 추출 시 사고 토큰 비용·지연이 폭증하며, 비사고 모드에서는 temperature/top_p가 무시(1.0 고정)돼요 [V][
1
].
BLOCKER
wiki.rs
Windows CRLF·인간 영역 잠금·자동 승격의 상호 모순
.(Windows)에서 \r\n 변환만으로 1바이트 해시 롤백이 오작동해요 [V2]. 또한 과거 해시와 비교하면 사용자의 정당한 human 블록 편집까지 롤백되며, 무(無)LLM 코어(onto-core)에서 자유 텍스트 편집을 구조화 Statement로 "자동 승격"하는 것은 불가능해요 [V2].
BLOCKER
verify.rs
verbatim_quote 단순 공백 정규화의 대량 오탐 & LLM 로케이터 불신
한글 NFC/NFD, 스마트 따옴표, 마크다운 표 파이프(|)/링크 구문 때문에 단순 공백 정규화는 정상 인용을 대거 거부해요 [V2]. 또한 LLM은 바이트 오프셋(locator)을 정확히 세지 못하므로 Rust가 매칭 위치로부터 역산해야 해요 [V2].
BLOCKER
verify.rs / ingest
순환 인용 차단의 2대 우회 구멍 (볼트 복붙 & MCP 에코)
사용자가 wiki/*.md 문단을 개인 노트에 복붙해 origin: vault로 재수집하거나, 외부 에이전트가 onto_read_inquiry로 읽은 추론을 onto_propose_statement로 재제출하면 자기강화 루프가 열려요 [V2].
REDESIGN
store.rs / model.rs
슬롯 키 없는 양시간(Bi-temporal) stale 처리 불능
MemStrata 후속 검증(arXiv:2608.20685, arXiv:2610.10265)이 입증했듯, 정규화된 슬롯 키나 supersedes 링크 없이는 새 사실이 들어와도 결정론적으로 구(舊) 주장을 stale로 닫을 수 없어요 [V][
3
][
4
].
REDESIGN
store.rs
JSONL + SQLite 이중 쓰기 경합 & 리플레이 비결정성
CLI와 onto mcp가 동시에 돌 때 파일 락 없는 이중 쓰기는 원장을 깨뜨려요 [V2]. events.jsonl 단일 진실 원장 + .onto/write.lock + SQLite ledger_byte_offset 증분 따라잡기(catch-up)로 단일화해야 해요 [V2]. (LLM 판정 결과도 반드시 이벤트로 기록해야 리플레이가 일치해요 — TOKI, arXiv:2606.06240 [V][
5
].)
REDESIGN
store.rs
CJK 2-gram FTS5의 1음절 누락·혼용어 경계·스니펫 오염
2-gram 사전 토큰화만 쓰면 "금", "칩", "엔" 같은 1음절 명사가 증발하고 snippet()에 쪼개진 바이그램이 노출돼요 [V2]. 또한 임베딩 없는 정적 2-hop PPR은 허브 노드로 빨려 들어가요(CatRAG, arXiv:2602.01965 [V][
6
]).
REDESIGN
onto-ingest
htmd 단독 HTML→MD 변환 시 웹 보일러플레이트 오염
htmd는 메뉴·푸터·쿠키 배너를 제거하지 않아요 [V][
7
]. 순수 Rust Readability 구현체인 dom_smoothie로 본문을 먼저 발라낸 뒤 htmd로 넘겨야 해요 [V][
8
].
REDESIGN
model.rs (Inquiry, Link)
decide(비교표)와 인과 루프(sign)에 치우친 스키마 비대칭
Inquiry 최상위에 비교표(criteria, matrix_cells)만 박혀 있고 나머지 4개 모드 슬롯이 없으며, Link.pred에 학습·기술 분석용 is_a/part_of가 빠져 있어요 [V2]. 세분화된 패치 이벤트 + 대칭형 모드 렌즈로 고쳐야 해요.
REDESIGN
워크스페이스 전반
스웜 구현 시 인터페이스 드리프트 유발 요소 절제
onto-core 비동기 제거, rmcp 버전 드리프트 방어, 64토큰 수동 패딩 제거, Docling/Crawl4AI 훅의 stdin 파이프 단순화 후 contract.rs를 먼저 동결해야 스웜 병렬 코딩이 한 번에 붙어요 [V2].
KEEP
아키텍처 코어
순수 오프라인 onto-core 격리 + 4종 인식론 구분 + 부재 원장(SearchAbsence) + 인간 주권 마커 철학
observation | inference | assumption | hypothesis 분리, "덜 검색함 ≠ 시장 공백"을 구분하는 SearchAbsence, 세계 지식과 내 숙달도를 분리하는 Verdict, 무네트워크 결정론 코어 분리는 기존 오픈소스 LLM 위키들(nashsu, synthadoc, jonex 등)을 압도하는 핵심 설계예요 [V] [V2][
9
][
10
].

1. 레퍼런스 & 관련 논문(2024–2026) · Rust 크레이트 교차 검증

1.1 기존 인용 논문·모델 전제 중 교정이 필요한 항목

DeepSeek 1214 (deepseek-flash = DeepSeek-V4.1-Flash-1214) API 동작 및 캐싱 전제 [V]

모델 및 비사고(Non-thinking) 전환:
2026년 12월 14일 배포된 DeepSeek-V4.1-Flash-1214는 공식 API에서 deepseek-flash 식별자로 서빙돼요 [V][
2
][
11
]. 핵심 함정은
기본값이 thinking: enabled(기본 effort high)
라는 점이에요 [V][
1
]. 대량 추출 호출에서 반드시 요청 JSON 최상위(OpenAI SDK 경유 시 extra_body)에 "thinking": {"type": "disabled"}를 넣어야 하며, 비사고 모드에서는 top_p가 1.0으로 고정되고 temperature/presence_penalty/frequency_penalty 설정이 무시돼요 [V][
1
][
12
].

64-토큰 블록 정렬의 실효성 한계:
DeepSeek 디스크 컨텍스트 캐시가 64토큰 저장 단위를 쓰고 히트 시 입력 단가가 피크 $0.30→$0.006/1M(오프피크 $0.15→$0.003/1M)으로 1/50까지 떨어지는 것은 사실이에요 [V][
2
][
13
]. 하지만 공식 문서 자체가 "100% 캐시 히트를 보장하지 않는다"고 명시하고 있고 [V][
13
], V4 계열에서 실질 캐시 바닥이 256토큰 단위로 작동한다는 실측 의문도 제기돼 있어요 [?][
14
]. 무엇보다 Rust 쪽에 DeepSeek 전용 BPE 토크나이저를 싣지 않는 한 정확한 64토큰 배수 패딩은 불가능하며, tools 배열이나 선행 시스템 메시지가 1바이트만 달라져도 프리픽스 매칭이 깨져요 [V][
15
].
수동 64토큰 패딩 로직은 버리고, "정적 시스템 프롬프트 + 고정 출력 지시문을 첫 메시지에 바이트 불변으로 고정하고 가변 원문은 항상 마지막 user 메시지에 둔다"는 규칙만 지키면 충분해요
[V2].

MemStrata (arXiv:2606.26511, 2608.20685, 2610.05343)의 숨은 전제와 Stale, Misattributed, or Late (arXiv:2610.10265) [V]

MemStrata가 LLM 재랭킹 없이 구(舊) 사실 오류를 ~0%로 낮춘 비결은 양시간 타임스탬프 자체 때문이 아니라,
정규화된 (subject, relation, object) 튜플의 결정론적 대체(supersession) 규칙
때문이에요 [V][
16
]. 실제로 MemStrata 후속 논문(arXiv:2608.20685, 2026-08)은 실제 GitHub 이슈 수정 707건 중
오직 ~18%만 깨끗한 단일 슬롯 원자적 전이
임을 솔직히 밝혔어요 [V][
3
].

더 나아가 UC 버클리 연구진의
Stale, Misattributed, or Late: Where Personal Memory Fails Before Generation (arXiv:2610.10265, 2026-10)
은 양시간 저장소의 진짜 실패 지점이 검색 랭커가 아니라
새 주장을 올바른 기존 슬롯에 묶는 '키 할당(Key Assignment)'
임을 증명했어요(개방 도메인 LongMemEval에서 슬롯 병합 재현율이 0.062 이하로 추락하며, 과소 병합은 stale 값을 살려두고 과잉 병합은 유효한 현재 값을 덮어씀) [V][
4
][
17
]. 현재 open-onto의 Statement는 자유 텍스트 중심이라 결정론적 stale 처리가 작동하지 않으므로 보완이 필수예요 [V2].

arXiv:2611.04473 (
Treating the Symptom, Missing the Cause
, Gogleva et al., 2026-11) [V]

mechanism 모드의 근거로 아주 잘 골랐어요. 다만 논문의 핵심 실험(Probe 3 vs Probe 3a)을 정확히 반영해야 해요: LLM 에이전트는 경쟁 가설을 구분할 결정적 증거를
91%의 세션에서 이미 수집하고도 45~65% 오진
하는데, 원인은 증거 부족이 아니라
"동일한 개입/관측 조건 아래 각 경쟁 가설이 어떤 상반된 결과를 예측하는지 대조표(contrastive prediction)를 미리 세우지 못하기 때문"
이에요 [V][
18
][
19
]. 따라서 Inquiry.competing_explanations의 expected_observables를 가설별 자유 문자열 목록으로 두면 실패 모드가 재현되며,
공유 observable_name에 대해 가설별 예측값을 대조
하도록 데이터 구조를 고쳐야 해요 [V2].

arXiv:2408.02442 (
Let Me Speak Freely?
) + 2026년 주장 추출 논문 2편 보강 [V]

2단계 추출 채택 근거로 2408.02442(EMNLP 2024)[
20
] 외에 꼭 반영해야 할 2026년 연구가 두 편 있어요:

Lost in Formatting (Ravikumar et al., EACL 2026 Long Paper)
: 정보 추출(IE)에서 정보량이 동일한 출력 포맷만 바꿔도 F1 점수가
40% 이상 요동
친다는 대규모 실험 결과예요 [V][
21
].

CoRefact: Compute-Efficient Claim Extraction from Prose, Tables, and Everything in Between (arXiv:2612.15725, 2026-12-09)
: Claimify(arXiv:2502.10855, ACL 2025 — 모호한 문장은 억지 추출 대신 기권해야 한다는 핵심 원칙 제시 [V][
22
][
23
])를 포함한 기존 7개 추출기가 '평문 산문'만 가정해
표·리스트·산문이 혼합된 실무 문서에서 상호참조(coreference)가 깨지고 토큰을 낭비
하는 문제를 짚었어요 [V][
24
]. onto-llm 추출 프롬프트에
"마크다운 표의 행·열 헤더와 상위 불릿의 주어·단위·기준일을 풀어서 독립 주장으로 탈맥락화(decontextualize)하고, 해석이 모호하면 추출을 기권(abstain)하라"
는 두 규칙을 직접 심어야 해요 [V2].

HippoRAG 2 (arXiv:2502.14802, ICML 2025) 및 정적 그래프 PPR의 함정 [V]

HippoRAG 2는 패시지 노드를 개체 그래프에 결합해 PPR을 돌리는 구조예요 [V][
25
][
26
]. 그러나
CatRAG: Breaking the Static Graph (arXiv:2602.01965, ACL 2026 Findings)
는 고정 전이 확률을 쓰는 PPR이 고차수 허브 노드로 빨려 들어가는
Static Graph Fallacy(허브 편향)
때문에 다중 홉 근거 사슬 전체를 복원하지 못함을 증명했어요 [V][
6
][
27
]. 게다가 2026년 12월 21일 공개된
Are We Done with Multi-Hop RAG? (arXiv:2612.35738)
는 개체명이 드러난 질의에서는 복잡한 그래프 PPR이 어휘/밀집 검색 대비 실익이 거의 없고, 명명되지 않은 직렬 다중 홉에서만 이점이 남는다는 점을 보였어요 [V][
28
][
29
].

따라서 onto-core의 2-hop PPR은 무거운 반복 행렬 연산 대신
FTS5 상위 시드 Statement → 연결된 EntityRef(차수 패널티

```
  1deg(e)deg(e)​1​
```

적용) → 인접 Statement로 이어지는 결정론적 2-스텝 이분 그래프 확산
으로 단순화·정규화하는 편이 훨씬 정확하고 빨라요 [V2].

추가 반영해야 할 누락 레퍼런스 2편 [V]

TOKI: A Bitemporal Operator Algebra for Contradiction Resolution in LLM-Agent Persistent Memory (arXiv:2606.06240, 2026-06)
: 쓰기 경로에 LLM 판정기가 개입할 때
판정 결과를 키와 함께 감사 행(audit row)으로 로깅하지 않으면 리플레이 불일치·신념 드리프트 스큐·감사 소실이 필연적으로 발생함
을 수학적으로 증명했어요 [V][
5
]. events.jsonl 리플레이 결정론의 직접적인 이론적 기반이에요.

Zep / Graphiti (arXiv:2501.13956, 2025-01)
: 에피소드 기준 시각(

```
  treftref​
```

= SourceRevision.published_at)을 앵커로 삼아 본문의 상대 시간("작년 4분기", "지난달")을 절대 유효 시간(valid_from/valid_to)으로 변환하는 파이프라인 규칙을 차용해야 해요 [V][
30
].

1.2 오픈소스 LLM 위키 및 Rust 크레이트 검증 (2026-12 기준)

LLM 위키 생태계 대조 [V]
: Karpathy의 llm-wiki.md Gist(2026-04)[
31
] 이후 nashsu/llm_wiki(Tauri GUI 앱)[
9
][
32
], nvk/llm-wiki(멀티 런타임 에이전트 스킬, v1.0.0에서 불변 리비전·각주/위키링크 린트 게이트 --fail-on 도입)[
33
], axoviq-ai/synthadoc(Python, 모순 탐지 + HITL 리뷰 큐)[
9
][
34
], yuezhiai/jonex(Python/TS + Docker + LightRAG 엔터프라이즈 플랫폼)[
10
]가 나와 있어요. 이들은 대부분 LLM이 마크다운을 직접 덮어쓰거나 무거운 Python/Docker 스택을 요구해요 [V][
10
][
31
]. open-onto의
단일 바이너리 순수 Rust + 인간 영역 바이트 잠금 + 결정론적 원문 대조 + 5초 미만 오프라인 민감도 엔진
은 확실한 독자 영역이에요 [V2].

Rust 크레이트 선정 및 주의사항 [V]
:

rusqlite (v0.43.x, features = ["bundled"])
: SQLite 3.54+ 및 FTS5가 내장되어 시스템 의존성이 0이에요 [V][
35
]. #![forbid(unsafe_code)]는 크레이트 로컬 속성이므로 onto-core에 선언해도 rusqlite의 안전한 래퍼 API 호출은 전혀 문제없어요 [V][
36
]. 단, C 콜백 기반 커스텀 FTS5 토크나이저 등록은 unsafe가 필요하므로 피해야 해요 [V2].

dom_smoothie (v0.18.x, MIT) + htmd (v0.8.x, Apache-2.0)
: 웹 HTML 수집 시 htmd만 쓰면 내비게이션·광고·푸터가 전부 마크다운에 딸려 들어가요 [V][
7
].
dom_smoothie(Readability.js 순수 Rust 포트)로 본문 HTML과 발행일/제목을 추출한 뒤 htmd로 변환
하고, 본문 추출 길이가 너무 짧을 때(표 위주 페이지 등)만 원문 htmd 변환으로 폴백하세요 [V] [V2][
8
]. (
주의:
article_scraper 크레이트는 GPL-3.0-or-later 라이선스이므로 Apache-2.0인 open-onto에 절대 의존성으로 넣으면 안 돼요 [V][
37
]!)

reqwest (v0.13.x) + texting_robots (v0.2.2) + governor
: reqwest는 0.12와 0.13 혼용으로 인한 이중 컴파일이 잦으므로 워크스페이스 루트에서 0.13 + rustls로 단일 고정하고 [V][
38
][
39
], robots.txt는 3,400만 건 검증된 순수 Rust texting_robots를 쓰면 깔끔해요 [V][
40
][
41
].

rmcp (v3.17.0) vs 자체 경량 stdio JSON-RPC
: 공식 SDK rmcp는 v3.17.0(Apache-2.0)까지 성숙했지만 2026년 한 해 동안 0.16 → 1.4 → 3.17로 메이저 API가 급변했어요 [V][
42
][
43
][
44
].
DeepSeek 1214 스웜에게 rmcp 매크로 코드를 짜게 하면 구버전 문법 환각으로 컴파일 실패 루프에 빠질 확률이 매우 높아요
[V2]. v0.1은 노출 도구가 딱 6개뿐이고 stdio 전송만 쓰므로, serde_json 기반
180줄 미만의 자체 stdio JSON-RPC 2.0 디스패처
로 작성하는 편이 의존성(tokio 매크로 충돌·비동기 !Sync 브리지)도 줄고 스웜 원샷 컴파일 성공률이 훨씬 높아요 [V2].

2. 데이터 모델 · 검증 · 위키 동기화 결함 적발 (실제 깨질 9대 버그)

결함 1 [BLOCKER]: Windows CRLF · 인간 영역 바이트 잠금 · 자동 승격의 3중 충돌

깨지는 시나리오 (. 기준) [V2]
:

Obsidian이나 Git/편집기가 Windows에서 저장하며 human 블록 내부 줄바꿈을 \n → \r\n으로 바꾸면 바이트 해시가 즉시 불일치해요.

만약 해시 잠금을 "이전 컴파일 시점 DB에 저장해 둔 해시"와 비교하면,
사용자가 Obsidian에서 자기 human 블록에 정당하게 메모를 추가한 뒤 재컴파일할 때마다 롤백이 발동해 컴파일이 영구 차단
돼요!

반대로 4절 wiki.rs 명세처럼 "컴파일된 블록 내부의 편집을 자동 승격(auto-promotion)"하려 해도, LLM이 없는 결정론적 onto-core는 사용자가 고친 자연어 문단에서 qualifiers나 evidence를 파싱해 Statement를 만들 수 없어요.

사용자가 실수로 <!-- onto:human:end --> 닫는 주석을 지운 상태에서 컴파일러가 덮어쓰면 그 아래 내용이 증발할 수 있어요.

Windows NTFS에서 Obsidian이 파일을 열어둔 순간 다른 드라이브 임시 폴더에서 rename하거나 잠금 재시도 없이 덮어쓰면 os error 5 (Access Denied)가 터져요.

수정 설계
:

불변량 재정의:
컴파일 직전 디스크의 대상 .md 파일을 먼저 파싱해 모든 human 블록(id -> raw_slice)을 추출해요. 닫히지 않은 태그나 중복 id가 있으면
즉시 컴파일 거부(Err(BrokenHumanRegion))
해요. 새 마크다운을 메모리에서 렌더링할 때 디스크에서 읽은 raw_slice를 1바이트도 가공하지 않고 그대로 재삽입한 뒤, 최종 출력 버퍼에서 다시 파싱한 human 블록이 디스크 원본과 바이트 단위로 100% 일치할 때만 저장해요.

컴파일 블록 사용자 편집 보호 (자동 승격 대체):
파일 하단 주석(<!-- onto:compiled-sha256=... -->)과 현재 디스크의 컴파일 영역(인간 영역 제외, \r\n→\n 정규화 후) 해시가 다르면 사용자가 컴파일 영역을 직접 수정한 거예요. 이때 덮어쓰지 말고
수정된 섹션을 자동으로 새 <!-- onto:human:begin id="edit-<ulid>" --> 블록으로 감싸 보존한 뒤 inbox에 "사용자 위키 직접 수정 감지 — Statement 반영 필요" 항목만 큐잉
하세요. 데이터 유실 0%, LLM 의존성 0%로 해결돼요.

동일 디렉터리 원자적 교체:
반드시 대상 파일과 같은 폴더(wiki/.onto_tmp_<ulid>)에 쓴 뒤 sync_all() 후 rename하며, Windows 파일 공유 잠금 대비 25ms 간격 최대 5회 재시도를 넣으세요.

결함 2 [BLOCKER]: verbatim_quote 검증 오탐·과탐 및 LLM 바이트 로케이터 환각

깨지는 시나리오 [V2]
:

LLM이 출력하는 byte/line locator는 거의 항상 틀려요(특히 멀티바이트 UTF-8 한글에서 글자 수와 바이트 수를 혼동함).

PDF/웹에서 추출된 한글 NFD 자모 분리, \u{00A0}(NBSP), 스마트 따옴표(“”), 마크다운 표 구분자(| A | 10% | → LLM 인용 "A 10%"), 마크다운 링크([보고서](url) → "보고서") 때문에 단순 공백 압축 매칭은 실제 원문에 있는 인용도 30% 이상 거부해요.

반대로 숫자 검증을 문서 전체 텍스트 대상으로 돌리면, 다른 문단에 우연히 등장한 같은 숫자 때문에 단위/맥락이 틀린 환각 주장이 통과돼요.

수정 설계
:

LLM에게는 verbatim_quote 문자열만 받고
locator(byte_start..byte_end, line_start..line_end)는 verify.rs가 매칭 성공 시 직접 계산해 채워 넣으세요
.

매칭기는
NFKC 유니코드 정규화 + 따옴표/대시 통일 + 마크다운 인라인 서식(*, _, `, |, [label](url)→label) 제거와 동시에 각 정규화 문자의 원본 바이트 인덱스를 배열(Vec<usize>)로 유지
해 정확한 원본 오프셋을 역산해야 해요.

숫자·날짜 교차 대조는 문서 전체가 아니라
매칭된 verbatim_quote 앞뒤 ±300바이트 로컬 윈도우
안에서만 검사하세요. 단위 환산이 필요한 주장은 원문 수치 그대로인 observation을 먼저 만들고 이를 depends_on으로 참조하는 inference로 분리시키면 검증기가 단순·완벽해져요.

결함 3 [BLOCKER]: 순환 인용 차단의 2대 우회 구멍 (볼트 복붙 & MCP 에코 챔버)

깨지는 시나리오 [V2]
:

wiki/ 디렉터리 자체는 막았지만, 사용자가 wiki/macro.md의 LLM 생성 문단을 자기 노트(vault/my_memo.md)에 복사해 붙여넣거나 Obsidian 볼트 루트를 통째로 ingest하면 LLM 출력물이 독립 근거로 세탁돼요.

외부 에이전트(Claude Code, Codex)가 onto_read_inquiry로 읽은 모델 hypothesis를 살짝 바꿔 onto_propose_statement나 onto_ingest_text로 다시 넣으면 근거 수가 부풀려져요.

수정 설계
:

모든 컴파일 위키 페이지 프론트매터에 onto_generated: true를 넣고, 수집기가 이 마커가 있는 파일을 만나면
<!-- onto:human:begin --> 내부 블록만 추출
하고 컴파일 본문은 버려요. 또한 새로 수집되는 vault | note 텍스트가 기존 모델 생성 Statement.text와 문자 5-gram Jaccard 유사도 ≥ 0.80이면 자동으로 순환 인용 의심 플래그를 세워 inbox로 격리하세요.

SourceOrigin을 ExternalWeb | ExternalFile | HumanNote | AgentProposal로 분리하고,
외부 교차 검증 카운트(independent_evidence_count)에는 ExternalWeb | ExternalFile(서로 다른 lineage_cluster_id)만 합산
하도록 verify.rs에 불변량을 못 박으세요.

결함 4 [REDESIGN]: JSONL 원장과 SQLite 인덱스 간 동기화 깨짐

깨지는 시나리오 [V2]
: onto mcp가 켜진 상태에서 터미널로 onto ingest를 실행하면 events.jsonl 동시 append로 JSON 줄이 뒤섞이거나, JSONL 기록 직후 SQLite 반영 전 크래시 시 영구 불일치가 발생해요. 또한 SQLite 재빌드(rebuild) 시 LLM을 다시 부르면 TOKI(arXiv:2606.06240)가 증명한 리플레이 불일치가 터져요 [V][
5
].

수정 설계
:

모든 쓰기는 .onto/ledger.lock OS 파일 배타 잠금을 잡은 뒤 events.jsonl에 단일 개행 JSON으로 append + sync_data()를 먼저 수행해요.

LLM의 추출·모순 판정·교차도메인 필터 결과는
그 자체가 확정된 이벤트 페이로드
로서 events.jsonl에 기록되어야 하며, store::rebuild_sqlite()는 오직 events.jsonl만 순차 폴딩해 0회 네트워크/LLM 호출로 동일한 SQLite 상태를 복원해야 해요.

SQLite meta 테이블에 applied_byte_offset: u64를 저장하고, 모든 커맨드 진입 시 파일 길이와 다르면 applied_byte_offset부터 증분 리플레이(catch-up)를 자동 수행하세요.

결함 5 [REDESIGN]: CJK 2-gram FTS5의 1음절 증발·혼용어 파손·스니펫 오염·쿼리 인젝션

깨지는 시나리오 [V2]
:

한국어/한자 1음절 핵심어("금", "은", "칩", "엔", "원", "법")가 순수 2-gram 토크나이저에서 길이 부족으로 색인 누락돼요.

"H100칩", "금리3.5%"를 문자 단위 2-gram으로 그냥 자르면 영문/숫자 토큰이 깨져요.

토큰화된 문자열에서 FTS5 snippet()을 호출하면 "거시 시경 경제" 같은 기괴한 문자열이 출력돼요.

사용자 검색어에 -(예: DeepSeek-1214, non-GAAP), :, "가 들어가면 FTS5가 이를 컬럼 연산자(NOT 또는 column:term)로 해석해 런타임 SQL 에러를 내요!

수정 설계
:

FTS5 가상 테이블을 CREATE VIRTUAL TABLE statements_fts USING fts5(stmt_id UNINDEXED, scope UNINDEXED, text_display UNINDEXED, text_index, tokenize='unicode61');로 구성해 표시용 원문과 색인용 토큰 컬럼을 분리하세요.

순수 Rust 함수 segment_cjk_mixed(s: &str) -> String: 연속된 CJK 음절 런(run)과 비-CJK 런을 분리한 뒤, CJK 런은
길이가 1이면 unigram 그대로, 길이가 2 이상이면 overlapping 2-gram + 전체 어절 원형
을 공백으로 이어 붙이고, 비-CJK 런은 소문자 영숫자 토큰으로 보존해요.

검색 질의도 똑같이 segment_cjk_mixed를 거친 뒤
모든 토큰을 큰따옴표("token")로 감싸 이스케이프
해서 FTS5 구문 에러를 원천 차단하세요.

결함 6 [REDESIGN]: depends_on 사이클 및 t_known 단일 타임스탬프의 시점 누수

깨지는 시나리오 [V2]
:

추론 S1과 S2가 직간접적으로 서로를 depends_on 참조하면 t_known 최대값 전파와 역방향 AND/OR 트리 탐색이 무한 재귀로 뻗어요.

2024년에 발표된 재무제표를 2026년 오늘 수집했을 때 known_at 하나만 있으면 "2024년 시장이 알았던 시점(public_at)"과 "내 위키가 알게 된 시점(ingested_at)"이 뒤섞여 백테스트와 시점 검증이 깨져요.

수정 설계
: depends_on 추가 시 인메모리/SQLite 부모 그래프에 대해
DFS 사이클 탐지
를 강제해 순환 의존을 거부하고, 시간을 valid_from? / valid_to? / public_at?(출처 published_at 기반, 파생 시 max) / ingested_at(원장 기록 시각)으로 명확히 분리하세요.

결함 7 [REDESIGN]: 저비용 LLM의 qualifiers 오염 및 슬롯 대체(stale) 키 부재

깨지는 시나리오 [V] [V2]
: 저비용 모델은 빈 qualifier에 "N/A", "none", "general" 같은 더미 문자열을 채워 필터링을 망가뜨리고, 어떤 두 Statement가 같은 지표의 구버전/신버전인지 연결 고리가 없어 영원히 active로 공존해요 (arXiv:2610.10265[
4
]).

수정 설계
: Qualifiers 역직렬화 시 더미 문자열(none/n/a/null/unknown/빈 문자열)을 자동 None 처리하고, Statement에 선택적
about_entity_id: Option<EntityId>
,
metric_or_slot: Option<String>
,
supersedes: Vec<StatementId>
를 추가하세요. 동일 (scope, about_entity_id, metric_or_slot)에 더 최신 valid_from을 가진 검증된 observation이 들어오면 결정론적으로 inbox에 대체(supersession) 후보를 띄우거나 자동 stale 마킹할 수 있어요.

결함 8 [REDESIGN]: IdentityEvent (reversible = true) 취소 시 동치류 깨짐

깨지는 시나리오 [V2]
: A same_as B 병합 시 기존 레코드의 ID를 덮어쓰면 되돌릴 수 없고, A same_as B + B same_as C + A distinct_from C가 들어오면 추이적 모순이 생겨요.

수정 설계
: 원본 EntityId는 절대 덮어쓰지 않고, SQLite 투영 시 활성 same_as 간선들로
결정론적 Union-Find(사전순 최소 ID를 대표값으로 선택)
를 구성하되, 같은 컴포넌트 내에 distinct_from 쌍이 존재하면 해당 마지막 병합 이벤트를 보류(contested)하고 inbox로 올려야 해요.

결함 9 [REDESIGN]: 거대 단일 Inquiry 레코드 스냅샷으로 인한 원장 비대화 및 덮어쓰기 충돌

깨지는 시나리오 [V2]
: 비교표 셀 하나 바꿀 때마다 전체 Inquiry JSON을 append하면 원장이 급격히 커지고 동시 수정 시 변경이 유실돼요.

수정 설계
: Inquiry 상태 변경을 세분화된 이벤트(InquiryCreated, InquiryModeSet, InquiryQuestionUpserted, InquiryExplanationUpserted, InquiryCriterionUpserted, InquiryCellUpserted, InquiryFrictionUpserted, InquiryMasteryRecorded)로 분리하고 읽기 시점에 폴딩하세요.

3. 딥시크 1214 스웜 병렬 구현 적합성 및 절제 (정확한 Rust 고정 계약)

3.1 스웜 투입 전 쳐내야 할 과설계 5가지 (v0.1 Cut List)

onto-core 내부 async 전면 금지
: onto-core는 100% 동기(Synchronous) 함수만 노출하세요. 스웜이 Send + Sync + 'static과 !Sync인 rusqlite::Connection 사이에서 헤매는 사고를 원천 봉쇄해요 [V2][
45
].

onto-ingest ↔ onto-llm 형제 의존성 금지
: 두 크레이트는 서로를 절대 use하지 못하고 오직 onto-core만 바라보게 하세요. 파이프라인 조립은 최상위 onto-cli에서만 수행하면 스웜 3개 조(core, ingest, llm)가 충돌 없이 병렬 컴파일돼요 [V2].

Docling / Crawl4AI 전용 플러그인 러너 삭제
: 외부 도구는 docling foo.pdf | onto ingest - --uri file://foo.pdf --title "..." 표준 입력(stdin) 파이프로 받으면 코드 20줄로 모든 외부 파서와 호환돼요 [V2].

rmcp 거대 매크로 대신 180줄 자체 stdio JSON-RPC 서버 채택
: 메이저 버전 드리프트(0.16 vs 1.4 vs 3.17)로 인한 스웜 환각을 막고 컴파일 속도를 2배 높여요 [V] [V2][
42
][
43
].

위키 컴파일 블록 자유 편집의 자동 Statement 파싱 삭제
: 앞서 설계한 human 블록 자동 격리 보존 + inbox 큐잉으로 대체하세요 [V2].

3.2 코딩 시작 전 동결(Freeze)할 onto-core 핵심 타입 & 트레이트 계약

스웜 각 워커에게 작업을 쪼개 주기
전에
아래 계약을 먼저 리포지토리에 커밋하고 cargo check가 통과하는 스켈레톤 상태에서 병렬 구현을 시작하세요.

```rust
// crates/onto-core/src/model.rs
#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// 스웜 간 ID 혼동 방지를 위한 Newtype (내부 포맷: "src_<ulid>", "stm_<ulid>" 등)
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SourceRevId(pub String);
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct StatementId(pub String);
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EntityId(pub String);
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct LinkId(pub String);
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct InquiryId(pub String);
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EventId(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceOrigin {
    ExternalWeb,
    ExternalFile,
    HumanNote,
    AgentProposal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceRevision {
    pub id: SourceRevId,
    pub origin: SourceOrigin,
    pub uri: String,
    pub title: String,
    pub published_at: Option<DateTime<Utc>>,
    pub retrieved_at: DateTime<Utc>,
    pub content_sha256: String,
    pub lineage_cluster_id: Option<String>, // 정규화 URI 해시 또는 SimHash 클러스터
    pub raw_rel_path: String,
    pub license_hint: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatementKind {
    Observation,
    Inference,
    Assumption,
    Hypothesis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatementStatus {
    Active,
    Contested,
    Retracted,
    Stale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stance {
    Supports,
    Challenges,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextLocator {
    pub byte_start: usize,
    pub byte_end: usize,
    pub line_start: usize,
    pub line_end: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceSpan {
    pub source_revision_id: SourceRevId,
    pub locator: TextLocator, // LLM이 아닌 verify.rs가 계산해 채움!
    pub verbatim_quote: String,
    pub stance: Stance,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Qualifiers {
    pub condition: Option<String>,
    pub exception: Option<String>,
    pub unit: Option<String>,
    pub as_of: Option<String>,
    pub applies_to: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DepKind {
    NecessaryAnd,
    FacilitatorOr,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dependency {
    pub target_id: StatementId,
    pub dep_kind: DepKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Author {
    Human,
    Model(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Statement {
    pub id: StatementId,
    pub scope: String,
    pub kind: StatementKind,
    pub text: String,
    pub about_entity_id: Option<EntityId>, // 결정론적 stale/supersession 키 구성용
    pub slot_name: Option<String>,         // 예: "api_input_price_peak", "policy_rate"
    pub qualifiers: Qualifiers,
    pub valid_from: Option<DateTime<Utc>>,
    pub valid_to: Option<DateTime<Utc>>,
    pub public_at: Option<DateTime<Utc>>,  // 세계 공개 시점 (시점 누수 방지)
    pub ingested_at: DateTime<Utc>,        // 장부 기록 시점
    pub evidence: Vec<EvidenceSpan>,
    pub depends_on: Vec<Dependency>,
    pub supersedes: Vec<StatementId>,
    pub author: Author,
    pub status: StatementStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Predicate {
    Causes,
    Requires,
    Limits,
    SubstitutesFor,
    Supports,
    Contradicts,
    IsA,      // 학습/개념 계층용 추가
    PartOf,   // 시스템/아키텍처 구성용 추가
    Mentions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Link {
    pub id: LinkId,
    pub src_id: EntityId,
    pub dst_id: EntityId,
    pub pred: Predicate,
    pub raw_relation: Option<String>, // EDC 패턴: 원문 동사구 보존
    pub sign: Option<i8>,             // 인과/증감일 때만 Some(1 | -1), 구조 관계는 None
    pub scope: String,
    pub statement_id: StatementId,
    pub valid_from: Option<DateTime<Utc>>,
    pub valid_to: Option<DateTime<Utc>>,
    pub ingested_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CognitiveMode {
    Explore,
    Mechanism,
    Opportunity,
    Learn,
    Decide,
}

// 대조적 예측(arXiv:2611.04473 반영): 동일 observable_slot에 대한 가설별 예측값 대조
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompetingExplanation {
    pub id: String,
    pub label: String,
    /// key: 관측/실험 슬롯 이름, value: 이 가설이 참일 때 기대되는 대조적 관측 결과
    pub predicted_observables: BTreeMap<String, String>,
    pub supporting_statements: Vec<StatementId>,
    pub challenging_statements: Vec<StatementId>,
    pub status: StatementStatus,
}

// 모든 상태 전이의 유일한 원장 레코드 포맷 (ledger/events.jsonl 1줄 = 1 LedgerEnvelope)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LedgerEnvelope {
    pub event_id: EventId,
    pub at: DateTime<Utc>,
    pub prev_hash: Option<String>,
    #[serde(flatten)]
    pub event: LedgerEvent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event_type", content = "payload", rename_all = "snake_case")]
pub enum LedgerEvent {
    SourceIngested(SourceRevision),
    StatementAppended(Statement),
    StatementStatusChanged {
        id: StatementId,
        new_status: StatementStatus,
        reason: String,
        by: Author,
    },
    EntityUpserted(EntityRef),
    IdentityRecorded(IdentityEvent),
    IdentityReverted { target_event_id: EventId, reason: String },
    LinkAppended(Link),
    InquiryCreated {
        id: InquiryId,
        title: String,
        question: String,
        scope: String,
        mode: CognitiveMode,
    },
    InquiryPatch(InquiryPatchEvent), // 셀·기준·가설·기회마찰·학습체크 단위 세분화 패치
    SearchAbsenceRecorded(SearchAbsence),
    VerdictRecorded(Verdict),
}
```

그리고 크레이트 경계 트레이트 2개만 딱 고정하면 돼요:

```rust
// 1) crates/onto-ingest/src/lib.rs -> onto-core 타입만 참조
pub struct RawCapturedDoc {
    pub origin: onto_core::model::SourceOrigin,
    pub uri: String,
    pub title: String,
    pub published_at: Option<chrono::DateTime<chrono::Utc>>,
    pub markdown_body: String, // dom_smoothie + htmd 정제 완료 본문
    pub raw_bytes: Vec<u8>,    // raw/ 저장용 불변 원본
}

pub trait SourceFetcher {
    fn fetch(&self, target: &str) -> Result<RawCapturedDoc, IngestError>;
}

// 2) crates/onto-llm/src/lib.rs -> onto-core 타입만 참조 (검증 전 후보 구조체 반환!)
pub struct CandidateStatementDraft {
    pub kind: onto_core::model::StatementKind,
    pub text: String,
    pub about_entity_name: Option<String>,
    pub slot_name: Option<String>,
    pub qualifiers: onto_core::model::Qualifiers,
    pub verbatim_quote: String,
    pub stance: onto_core::model::Stance,
    pub links: Vec<CandidateLinkDraft>,
}

pub trait CandidateExtractor {
    fn extract_candidates(
        &self,
        scope: &str,
        doc_title: &str,
        doc_published_at: Option<chrono::DateTime<chrono::Utc>>,
        markdown_chunk: &str,
    ) -> Result<Vec<CandidateStatementDraft>, LlmError>;
}
```

핵심 포인트:
onto-llm은 절대 Statement나 TextLocator를 직접 생성하지 못하고 오직 CandidateStatementDraft만 반환해요. 이걸 onto-core::verify::verify_and_promote()에 통과시켜야만 정식 Statement가 될 수 있도록
타입 시스템 수준에서 우회를 불가능하게
막는 거예요 [V2].

3.3 CLI 및 MCP 서버(onto mcp) 고정 계약 (6 Tools)

CLI 최소 커맨드 세트 (onto-cli)
:

onto start "<주제 또는 질문>" [--from <path|url>...] [--mode auto|explore|mechanism|opportunity|learn|decide] [--scope <slug>] (첫 1분 원스톱 진입점)

onto ingest <path|url|-> --scope <slug> [--origin external_file|human_note] [--no-llm]

onto search "<query>" [--scope <slug>] [--hops 0|2] [--json]

onto inquiry <show|whatif|mode> ...

onto inbox [--limit 10] [--accept <id> | --reject <id>]

onto compile [--scope <slug>] / onto lint [--fail-on warning|error]

onto mcp (stdio JSON-RPC 2.0 서버 실행 —
주의:
stdout에는 순수 JSON-RPC 프레임만 출력하고 모든 로그(tracing)는 반드시 stderr로만 보내도록 강제하지 않으면 MCP 프로토콜이 즉시 깨져요! [V2])

MCP 6대 도구 입출력 계약 고정
:

onto_search: { query: String, scope?: String, include_2hop?: bool, limit?: usize } → { hits: [{ statement_id, scope, kind, status, text, qualifiers, quotes, score }] }

onto_read_inquiry: { inquiry_id: String } → { inquiry_view, active_statements, open_questions, anomalies }

onto_matrix_whatif: { inquiry_id: String, weight_overrides?: Map<String, f64>, cell_overrides?: [{ option_id, criterion_id, numeric_value }] } → { ranking, flip_points, unknown_cells, latency_us }

onto_inbox: { scope?: String, limit?: usize } → { items: [{ inbox_id, reason, severity, target_ids, suggested_action }] }

onto_propose_statement: { scope: String, kind: StatementKind, text: String, source_revision_id?: String, verbatim_quote?: String, qualifiers?: Qualifiers, depends_on?: Vec<Dependency> } → verify.rs 즉시 통과 시 { accepted: true, statement_id } (단, origin = AgentProposal 또는 검증된 기존 SourceRevision 매칭 필수; 충돌/미검증 추론은 { accepted: false, queued_inbox_id, reason })

onto_ingest_text: { scope: String, title: String, uri: String, text: String, origin: "external_file" | "human_note" | "agent_proposal" } → { source_revision_id, content_sha256 }

4. 숨은 도메인 편향 최종 점검 & "첫 1분" 제로샷 작동 보완안

4.1 아직 남아 있는 구조적 도메인 편향 3곳 제거

Inquiry의 decide(비교표) 편향 해소 → 대칭형 5-렌즈 슬롯화 [V2]

현재 Inquiry 구조체에는 criteria와 matrix_cells만 1급 필드로 정의되어 있어 opportunity(창업·공모전 빈틈 발굴)와 learn(새 분야 고속 학습) 모드가 껍데기만 남을 위험이 커요.

InquiryView 안에 5개 모드의 경량 구조체를 대칭적으로 정의하세요:

explore: competing_taxonomies: Vec<TaxonomyGroup>, unclassified_anomalies: Vec<StatementId>

mechanism: competing_explanations: Vec<CompetingExplanation> (predicted_observables 대조 맵 포함)

opportunity: friction_cards: Vec<FrictionCard> ({ observed_friction: StatementId, current_workaround, why_unsolved, changed_constraint: Option<StatementId>, cheapest_convex_test })

learn: mastery_items: Vec<MasteryCard> ({ entity_id, user_prediction_tested: bool, failed_counterexamples: Vec<String>, expert_contested_zone: Vec<StatementId>, next_transfer_prompt })

decide: criteria: Vec<Criterion>, matrix_cells: Vec<MatrixCell>

중요:
다섯 슬롯 모두 원본 데이터를 복제하지 않고 동일한 StatementId / EntityId 풀을 참조하기만 해요. 따라서 처음엔 explore로 자료를 던져 넣다가 10분 뒤 onto inquiry mode <id> opportunity나 decide로 전환해도 그동안 쌓인 근거가 손실 없이 즉시 새 렌즈로 재컴파일돼요!

Link.pred와 Link.sign의 거시경제·공급망 편향 해소 [V2]

모든 링크에 sign: +1 | -1 | 0을 강제하면 "Rust Arc<Mutex<T>>는 내부 가변성 패턴의 일종이다"나 "이 논문은 Transformer 아키텍처를 확장한다" 같은 기술·학습 관계에 억지로 mentions + sign: 0을 붙이게 돼요.

앞서 model.rs 계약에 반영한 것처럼
IsA, PartOf를 코어 술어에 추가하고 raw_relation: Option<String>으로 도메인 고유 동사구를 보존하며, sign을 Option<i8>로 완화
하면 거시경제 인과 루프(Causes, Some(-1))와 CS 개념 트리(IsA, None)가 둘 다 자연스럽게 표현돼요.

SearchAbsence의 경쟁사/독점 탐색 편향 완화 [V2]

부재 원장(SearchAbsence)은 창업 경쟁사 조사뿐 아니라 학습("반례 탐색 안 해봄"), 거시경제("반대 진영 데이터 미확인"), 기술("벤치마크 재현 실패 사례 미검색")에도 똑같이 강력한 무기예요. 필드 이름을 slot_label 대신 범용적인
target_gap_label + absence_kind: Option<"competitor" | "counterexample" | "disconfirming_evidence" | "primary_source">
로 열어두면 5개 모드 전체에서 "덜 찾아본 것 vs 실제로 없는 것"을 구분해 줘요.

4.2 아무 주제나 "첫 1분 만에" 매끄럽게 돌아가는 콜드스타트 설계 (Minute-1 UX)

설정 파일부터 짜게 하면 개인 도구는 3일 만에 안 쓰게 돼요 [V2]. 아래 3단 무설정 흐름을 onto start 한 방으로 묶으세요:

Zero-Config 부트스트랩 (0~5초):

.나 임의 폴더에서 onto.toml 없이도 DEEPSEEK_API_KEY(또는 OPENAI_API_KEY) 환경변수만 있으면 즉시 기본 라우팅(deepseek-flash, thinking: disabled, 일일 하드 캡 $0.50)으로 동작하고,
심지어 API 키가 아예 없어도(--no-llm 자동 폴백)
원문 스냅샷 해싱 + CJK FTS5 색인 + Inquiry 생성 + 인간 메모 영역이 포함된 초기 Obsidian 위키 골격(wiki/<scope>/index.md)이 0.1초 만에 생성돼야 해요.

단일 커맨드 onto start (5~25초):

예: onto start "온디바이스 음성 에이전트 창업 아이템 검증" --from ./idea.md https://...

자동 슬러그 생성 → 소스 수집(dom_smoothie → htmd → raw/) → 2단계 후보 추출(산문+표 탈맥락화) → verify.rs 원문 대조·오프셋 계산 → 통과한 Statement만 원장 기록 → 미사용 근거에서 열린 질문(open_questions) 3개와 가장 싼 다음 반증 행동(next_test) 1개 도출 → wiki/<scope>/index.md 컴파일 완료!

Obsidian 즉시 열람 & 무충돌 루프 (25~60초):

생성된 wiki/<scope>/index.md 상단에 이미 <!-- onto:human:begin id="scratchpad" --> 영역이 기본 마련되어 있어서, 사용자는 첫 1분 안에 Obsidian을 열고 바로 자기 생각·가설·반론을 적기 시작할 수 있고 다음 onto ingest나 onto compile을 돌려도 내 글은 1바이트도 침범당하지 않아요.

1
deepseek.com
2
deepseek.com
3
arxiv.org
4
arxiv.org
5
arxiv.org
6
aclanthology.org
7
web2md.org
8
crates.io
9
github.com
10
github.com
11
deepseek.com
12
deepseek.com
13
deepseek.com
14
reddit.com
15
deepseek.com
16
arxiv.org
17
arxiv.org
18
arxiv.org
19
arxiv.org
20
semanticscholar.org
21
aclanthology.org
22
arxiv.org
23
core.today
24
arxiv.org
25
arxiv.org
26
memorypapers.org
27
huggingface.co
28
arxiv.org
29
arxiv.org
30
arxiv.org
31
unabyss.com
32
github.com
33
skillsllm.com
34
github.com
35
github.com
36
lobehub.com
37
crates.io
38
github.com
39
github.com
40
crates.io
41
reddit.com
42
crates.io
43
crates.io
44
crates.io
45
github.com
"TOKI" bitemporal agent memory arxiv
"Breaking the Static Graph: Context-Aware Traversal" CatRAG arxiv
"rmcp" crates.io model context protocol rust
"HippoRAG 2" arxiv
"reqwest" crates.io "0.12" OR "0.13"
"texting_robots" OR "robotstxt" crates.io rust
"rusqlite" crates.io "0.37" OR "0.38" OR "0.39"
"Claimify" arxiv claim extraction
site:api-docs.deepseek.com "thinking" "deepseek-flash" "disabled" OR "reasoning_effort"
site:api-docs.deepseek.com "deepseek-flash" OR "context caching" 64
"DeepSeek" "1214" OR "deepseek-flash" cache 64 tokens
"Lost in Formatting: How Output Formats Skew LLM Performance" arxiv OR acl
"htmd" OR "dom_smoothie" crates.io html markdown rust
"dom_smoothie" crates.io latest version
"synthadoc" OR "jonex" wiki rust llm
"rusqlite" crates.io latest version fts5 trigram
"2611.04473" arxiv
"MemStrata" arxiv OR github
"Stale, Misattributed, or Late: Where Personal Memory Fails Before Generation" arxiv
site:api-docs.deepseek.com/news/news261214 OR site:api-docs.deepseek.com "1214"
"CoRefact: Compute-Efficient Claim Extraction" arxiv
"Graphiti" "bi-temporal" arxiv knowledge graph
"Karpathy" "llm-wiki" OR "nashsu/llm_wiki" OR "nvk/llm-wiki"
"2408.02442" arxiv
"nvk/llm-wiki" github
"yuezhiai/jonex" OR "axoviq-ai/synthadoc" github