# 경영과학·OR·전략·시스템 사고·조직 의사결정학 1차 문헌 조사 및 `open-onto` 적용 설계

> **작성:** Hydrogen-11 (Primary-Source Research Agent) · **작성일:** 2026-12-26  
> **대상 시스템:** `open-onto` (`.`, `#![forbid(unsafe_code)]`, 동기식 Rust + 불변 원장 `ledger/events.jsonl` + SQLite FTS5 + TOML 렌즈)  
> **설계 원칙:** 탐색과 기록을 가두는 관료적 체크리스트가 아니라, <20 ms 로컬 연산과 비강제적 렌즈만으로 **“지도 그리기(Map) → 원장·단계적 행동·학습(Ledger/Action)”**을 잇는 가벼운 의사결정 조향 장치를 설계해요.  
> **출처 검증 원칙:** 아래 모든 논문·도서의 제목, 저자, 출판 연도, 학술지/출판사, DOI/ISBN/URL은 이번 세션에서 웹 검색(`search_web`)으로 1차 서지 정보를 직접 확인한 항목만 적었어요. `open-onto` 내부 구조는 저장소 문서([README.md](README.md), [lenses/](lenses), [DESIGN_SPEC_v1.0_fable.md](docs/design/DESIGN_SPEC_v1.0_fable.md), [CONTRACT_v1.0_fable.rs](docs/design/CONTRACT_v1.0_fable.rs))를 직접 읽어 확인한 내용에 한정해요.

---

## 0. 핵심 요약 (Executive Synthesis)

앞선 연구 문서들이 `open-onto`의 **근거 방화벽, 이중 시간 원장, 약한 신호 탐지, 3단계 의미 줌**을 세웠다면, 경영과학(Management Science)·운영연구(OR)·전략·시스템 사고·조직 의사결정학의 1차 문헌은 **“불확실한 세계에서 무엇을 계산하고, 언제 계산을 멈추고 작은 실험을 던져야 하는가”**를 다뤄요. 다섯 갈래 문헌에서 모이는 실무 결론은 네 가지예요.

1. **국면이 다르면 풀잇법도 달라요 (Cynefin · OODA):** 인과가 분석 가능한 `Complicated` 국면에서는 기준·가중치·구간 민감도(`whatif`, MCDA)가 먹히지만, 인과가 사후에만 드러나는 `Complex` 국면에서 성급한 단일 최적화를 돌리면 오판이 커져요. 이때는 **병렬적·안전실패(safe-to-fail) 탐침**을 던져 패턴을 본 뒤 증폭하거나 접어야 해요.
2. **국소 최적화는 전체 병목과 피드백 지연을 악화시켜요 (Forrester · Meadows · Goldratt):** 지연(delay)과 피드백 고리가 있는 시스템에서 비병목 구간의 숫자를 깎는 개입(Meadows `#12` 매개변수 조정)은 재고와 혼란만 키워요. 단일 제약(병목)을 먼저 찾고 나머지를 병목에 종속(Subordinate)시키며, 정보 흐름(`#6`)·규칙(`#5`)·목표(`#3`) 수준의 레버리지와 구분해 봐야 해요.
3. **선형 외삽 대신 예정 요소와 핵심 불확실성의 분기 세계를 비교해요 (Wack · Schwartz · Simon · Weick):** 제한된 합리성 아래에서는 정답 하나를 맞히려 들기보다 **예정 요소(predetermined elements)**와 **핵심 불확실성(critical uncertainties)**을 갈라 서로 다른 미래 세계(2×2 시나리오)를 만들고, 조직이 작고 싼 실패 징후에 민감하게 반응(HRO)하도록 오리엔테이션(온톨로지)을 계속 고쳐 써야 해요.
4. **주어진 선택지만 채점하지 말고 가치에서 새 대안과 실물옵션을 뽑아요 (Keeney · Dixit & Pindyck · Bowman & Hurry):** 기준표가 이미 주어진 대안만 비교하는 도구에 머물면 창의적 선택지를 놓쳐요. 근본 가치(Value-Focused Thinking)에서 출발해 새 대안을 생성하고, 비가역적 큰 베팅 대신 **작은 탐색 옵션(1단계 반증 시험 + 행사/철회 조건)**으로 쪼개 원장에 기록해야 행동과 검증(`Verdict`)이 연결돼요.

---

## 1. 1차 문헌 검증 목록 (Verified Primary-Source Registry)

| 분야 | 약칭 | 검증된 원제목 | 저자 | 연도 / 매체·출판사 | 확인된 식별자 (DOI / ISBN / URL) |
|---|---|---|---|---|---|
| 복잡성·국면 | **Kurtz & Snowden (2003)** | *The new dynamics of strategy: Sense-making in a complex and complicated world* | Cynthia F. Kurtz, David J. Snowden | 2003 / *IBM Systems Journal*, 42(3), 462–483 | [DOI: 10.1147/sj.423.0462](https://doi.org/10.1147/sj.423.0462) |
| 복잡성·국면 | **Snowden & Boone (2007)** | *A Leader's Framework for Decision Making* | David J. Snowden, Mary E. Boone | 2007 / *Harvard Business Review*, 85(11), 68–76, 149 | PMID: `18159787` |
| 시스템 사고 | **Meadows (1999)** | *Leverage Points: Places to Intervene in a System* | Donella H. Meadows | 1999 / Sustainability Institute | [HTML](https://donellameadows.org/archives/leverage-points-places-to-intervene-in-a-system/) · [PDF](https://donellameadows.org/wp-content/userfiles/Leverage_Points.pdf) |
| 시스템 사고 | **Meadows (2008)** | *Thinking in Systems: A Primer* (ed. Diana Wright) | Donella H. Meadows | 2008 / Chelsea Green Publishing | ISBN-13: `978-1603580557` |
| 시스템 동학 | **Forrester (1961)** | *Industrial Dynamics* | Jay W. Forrester | 1961 / MIT Press | LCCN: `61-17871` · ISBN-13: `978-0262060004` |
| 시스템 동학 | **Forrester (1971)** | *Counterintuitive Behavior of Social Systems* | Jay W. Forrester | 1971 / *Technology Review*, 73(3), 52–68 (reprint: *Simulation*) | [DOI: 10.1177/003754977101600202](https://doi.org/10.1177/003754977101600202) |
| 제약이론 | **Goldratt & Cox (1984)** | *The Goal: A Process of Ongoing Improvement* | Eliyahu M. Goldratt, Jeff Cox | 1984 / North River Press | ISBN-10: `0884270602` (rev. `978-0884270614`) |
| 제약이론 | **Goldratt (1990)** | *What Is This Thing Called Theory of Constraints and How Should It Be Implemented?* | Eliyahu M. Goldratt | 1990 / North River Press | ISBN-13: `978-0884270850` (pb `978-0884271666`) |
| 조직 의미형성 | **Weick (1995)** | *Sensemaking in Organizations* | Karl E. Weick | 1995 / SAGE Publications | ISBN-13: `978-0803971761` (pb `978-0803971776`) |
| 고신뢰 조직 | **Weick & Sutcliffe (2001/2007/2015)** | *Managing the Unexpected* (1st: *Assuring High Performance…*; 2nd: *Resilient Performance…*; 3rd: *Sustained Performance…*) | Karl E. Weick, Kathleen M. Sutcliffe | 2001, 2007, 2015 / Jossey-Bass · Wiley | 1판 `978-0787956271` · 2판 `978-0787996499` · 3판 `978-1118862414` |
| 제한된 합리성 | **Simon (1955)** | *A Behavioral Model of Rational Choice* | Herbert A. Simon | 1955 / *The Quarterly Journal of Economics*, 69(1), 99–118 | [DOI: 10.2307/1884852](https://doi.org/10.2307/1884852) |
| 제한된 합리성 | **Simon (1957)** | *Models of Man: Social and Rational* | Herbert A. Simon | 1957 / John Wiley & Sons | 단행본 (수리 논문집) |
| 인공물 과학 | **Simon (1969/1996)** | *The Sciences of the Artificial* (3rd ed. 1996) | Herbert A. Simon | 1969, 1996 / MIT Press | 3판 ISBN-13: `978-0262193740` (pb `978-0262691918`) |
| 절차적 합리성 | **Simon (1978)** | *Rationality as Process and as Product of Thought* | Herbert A. Simon | 1978 / *American Economic Review* (Nobel Lecture) | 학술지 논문 |
| 적응·OODA | **Boyd (1976)** | *Destruction and Creation* | John R. Boyd | 1976 / 미출간 에세이 | [Semantic Scholar CorpusID: 9984185](https://api.semanticscholar.org/CorpusID:9984185) |
| 적응·OODA | **Boyd (1995)** | *The Essence of Winning and Losing* | John R. Boyd | 1995 / 브리핑 슬라이드 | [PDF Archive](https://slightlyeastofnew.com/wp-content/uploads/2020/12/The-Essence-of-Winning-and-Losing.pdf) |
| 시나리오 기획 | **Wack (1985a)** | *Scenarios: Uncharted Waters Ahead* | Pierre Wack | 1985 / *Harvard Business Review*, 63(5), 73–89 | HBR 1985 Sept–Oct |
| 시나리오 기획 | **Wack (1985b)** | *Scenarios: Shooting the Rapids* | Pierre Wack | 1985 / *Harvard Business Review*, 63(6), 139–150 | HBR 1985 Nov–Dec |
| 시나리오 기획 | **Schwartz (1991)** | *The Art of the Long View* | Peter Schwartz | 1991 / Doubleday Currency | ISBN-13: `978-0385267311` (pb `978-0385267328`) |
| 실물옵션 | **Dixit & Pindyck (1994)** | *Investment under Uncertainty* | Avinash K. Dixit, Robert S. Pindyck | 1994 / Princeton University Press | [DOI: 10.1515/9781400830176](https://doi.org/10.1515/9781400830176) |
| 실물옵션 전략 | **Bowman & Hurry (1993)** | *Strategy through the Option Lens: An Integrated View of Resource Investments and the Incremental-Choice Process* | Edward H. Bowman, Dileep Hurry | 1993 / *Academy of Management Review*, 18(4), 760–782 | [DOI: 10.5465/amr.1993.9402210157](https://doi.org/10.5465/amr.1993.9402210157) |
| 다기준 의사결정 | **Keeney & Raiffa (1976)** | *Decisions with Multiple Objectives: Preferences and Value Trade-Offs* | Ralph L. Keeney, Howard Raiffa | 1976 / John Wiley & Sons (Cambridge 재간) | 재간 ISBN-13: `978-0521438834` (pb) |
| 가치 중심 사고 | **Keeney (1992)** | *Value-Focused Thinking: A Path to Creative Decisionmaking* | Ralph L. Keeney | 1992 / Harvard University Press | ISBN-13: `978-0674931978` (hc) · `978-0674931985` (pb) |

---

## 2. 복잡성과 국면 분류 (Complexity & Domain Regime Classification)

### 2.1 Cynefin 프레임워크 (Kurtz & Snowden 2003; Snowden & Boone 2007)

Cynefin(웨일스어로 '서식지·관습'이라는 뜻)은 의사결정 상황을 정답 하나가 아니라 **인과관계의 성질**에 따라 다섯 영역으로 나눠요. 핵심은 “모든 문제에 같은 분석 도구와 지휘 방식을 쓰면 안 된다”는 점이에요.

| 영역 | 인과관계와 지식 상태 | 의사결정 리듬 | 적합한 도구·행동 | 전형적 실패 함정 |
|---|---|---|---|---|
| **Simple → Clear** | 인과가 누구에게나 명백함 (`known knowns`) | **Sense – Categorize – Respond** | 표준 절차(SOP), 규칙 기반 분류, 모범 사례 적용 | **안일함의 벼랑(Complacency):** 변화한 현실을 옛 틀에 우겨 넣다가 `Chaotic`으로 급추락 |
| **Complicated** | 인과가 존재하지만 전문가·분석이 필요함 (`known unknowns`) | **Sense – Analyze – Respond** | 다기준 분석(MCDA), 구간 민감도, 전문 조사, 시뮬레이션 | **분석 마비(Analysis Paralysis):** 전문가 의견과 모델 수치만 계속 모으다 결정 시점을 놓침 |
| **Complex** | 인과가 사후(retrospect)에만 보이며 행위자 상호작용으로 창발함 (`unknown unknowns`) | **Probe – Sense – Respond** | **작고 병렬적인 안전실패(safe-to-fail) 탐침**을 던져 패턴을 관찰한 뒤 성공 패턴은 증폭하고 실패 패턴은 억제 | **지휘·통제 회귀:** 사전 예측표와 확정 일정표를 강요하다 조기 수렴해 깨짐 |
| **Chaotic** | 인과가 전혀 잡히지 않는 급변·위기 상태 (`unknowables`) | **Act – Sense – Respond** | 즉시 출혈을 멈추고 질서를 세운 뒤 안정의 틈을 감지해 `Complex`·`Complicated`로 옮김 | **마비 또는 독단 고착:** 위기가 가라앉은 뒤에도 비상 명령 방식을 풀지 않음 |
| **Disorder** | 어느 영역에 속하는지조차 불명확하고 이해관계자마다 자기 틀을 주장 | 문제를 쪼개 하위 요소별로 위 네 영역에 배정 | 쟁점 분해, 합의가 아니라 **어느 부분이 분석 대상이고 어느 부분이 실험 대상인지** 가름 | 모든 사안을 자기가 익숙한 영역(대개 `Complicated`나 `Simple`)으로만 취급 |

### 2.2 분석적 최적화 vs 안전실패 병렬 탐침의 경계

`open-onto` 같은 도구가 빠지기 쉬운 함정은 **`Complex` 문제를 `Complicated`처럼 다루는 오류**예요. 기준 가중치와 점수표를 아무리 정교하게 계산해도, 인과 구조 자체가 미지이거나 행위자 반응에 따라 바뀐다면 점수표 1등이 현장에서 깨져요. 반대로 인과와 단위가 잘 잡힌 `Complicated` 문제에 무조건 실험부터 하라고 요구하면 비용과 시간이 낭비돼요.  
따라서 의사결정 엔진은 “정답을 낼지, 탐침을 낼지”를 국면 신호로 구분해야 해요. `Complicated`에서는 **최적화·민감도 분석(`whatif`)**을 쓰고, `Complex`에서는 서로 다른 가설을 시험하는 **작은 병렬 safe-to-fail 탐침(실패해도 원장·시스템 전체가 망가지지 않는 반증 가능 실험)**을 우선 제시해야 해요.

---

## 3. 시스템 동학, 개입 지렛대, 병목 이론 (Systems Dynamics, Leverage & TOC)

### 3.1 Jay Forrester의 시스템 동학과 반직관적 거동 (1961, 1971)

Jay Forrester는 *Industrial Dynamics*(1961)와 *"Counterintuitive Behavior of Social Systems"*(1971)에서 다중 피드백 고리(양의 강화 고리 + 음의 균형 고리), 저량(stock)과 유량(flow), 그리고 **시간 지연(delay)**이 얽힌 복잡계는 직관적 국소 처방과 반대로 움직인다고 보였어요.
- **원인과 결과의 시공간 분리:** 원인이 가까운 시점의 증상으로 나타나지 않고, 다른 지점이나 뒤늦은 시점에 부작용으로 터져요.
- **국소 개선의 역효과:** 지연이 긴 균형 고리에 파라미터를 세게 당기면 진동(oscillation)이 커지고, 당장 편한 완화책은 장기 저량(역량·신뢰·현금 완충)을 깎아 시스템 전체를 나쁘게 만들어요.

### 3.2 Donella Meadows의 12단계 시스템 개입 지렛대 (1999, 2008)

Donella Meadows는 *Leverage Points: Places to Intervene in a System*(1999)과 *Thinking in Systems*(2008)에서 시스템에 개입하는 지점을 **효과가 작은 곳(12번)부터 큰 곳(1번)까지** 12단계로 정리했어요.

| 등급 (낮음→높음) | 개입 지점 (Meadows 1999 원순서) | 의미와 예시 |
|---|---|---|
| **12** | 상수·매개변수·숫자 (`Constants, parameters, numbers`) | 세율, 보조금 비율, 임계치 미세 조정. 가장 많이 쓰지만 구조가 그대로면 효과가 작음 |
| **11** | 완충재·안정화 저량의 크기 (`Buffers and other stabilizing stocks`) | 재고, 현금 보유고, 대기열 크기. 늘리면 안정되지만 물리적으로 바꾸기 어렵고 둔감해질 수 있음 |
| **10** | 물질적 저량·유량 구조 (`Structure of material stocks and flows`) | 도로망, 공장 배치, 인구 구조. 일단 깔리면 수명이 길어 바꾸기 어렵지만 파급이 큼 |
| **9** | 지연 시간의 길이 (`Lengths of delays`) | 변화 속도에 맞춘 피드백 지연 단축/완화. 너무 느리면 진동, 너무 빠르면 과잉 반응 |
| **8** | 음의 피드백 고리의 강도 (`Strength of negative feedback loops`) | 목표 이탈을 억제하는 교정력(감사, 냉각 장치, 감시와 제재의 실효성) |
| **7** | 양의 피드백 고리의 증폭률 (`Gain around driving positive feedback loops`) | 복리, 네트워크 효과, 붕괴 가속. 증폭을 늦추는 것이 고리를 꺾는 것보다 레버리지가 큼 |
| **6** | **정보 흐름의 구조 (`Structure of information flows`)** | **누가 어떤 정보를 언제 보는가.** 비용이 싸면서도 행동 변화를 크게 일으키는 고레버리지 지점 |
| **5** | **시스템의 규칙 (`Rules of the system`)** | 유인, 처벌, 접근 권한, 제약 조건. 누가 규칙을 만드는가에 따라 판이 바뀜 |
| **4** | **자기조직화·진화 권한 (`Power to add, change, or self-organize structure`)** | 새 규칙·새 부품·새 다양성을 스스로 실험하고 붙이는 능력 |
| **3** | **시스템의 목표 (`Goals of the system`)** | 시스템 전체가 최적화하려는 목적 함수 자체가 바뀜 |
| **2** | **패러다임·사고틀 (`Mindset or paradigm`)** | 목표·규칙·지연이 모두 거기서 흘러나오는 암묵적 전제 |
| **1** | **패러다임을 넘어서는 힘 (`Power to transcend paradigms`)** | 어떤 패러다임도 절대 진리가 아님을 알고 상황에 따라 틀을 갈아끼우는 유연성 |

*Thinking in Systems*(2008)에서는 이를 바탕으로 **정보 흐름 복원, 규칙 재설계, 시간 지연 인식**이 값비싼 물리적·숫자적 처방보다 적은 비용으로 시스템을 바꾼다는 점을 사례로 풀었어요.

### 3.3 Eliyahu Goldratt의 제약이론(TOC)과 5단계 집중 과정 (1984, 1990)

Goldratt(*The Goal*, 1984; *What Is This Thing Called Theory of Constraints*, 1990)은 어떤 시스템이든 목표 달성(산출량·처리량, throughput)을 막는 **단 하나의(또는 극소수의) 제약·병목(constraint)**이 존재하며, 비병목 자원을 아무리 100% 가동해도 시스템 산출은 늘지 않고 재공품(WIP)과 혼란만 쌓인다고 보였어요. 그의 **5단계 집중 과정(Five Focusing Steps)**은 다음과 같아요.
1. **제약 식별 (Identify):** 전체 흐름을 막는 단 하나의 병목을 찾아요.
2. **제약 활용 (Exploit):** 추가 투자 없이 그 병목이 낭비·유휴 시간 없이 최대 효율로 일하게 해요.
3. **나머지 종속 (Subordinate):** 비병목 단계들이 병목의 속도에 맞춰 일하게 속도를 낮추고 우선순위를 재정렬해요(국소 최적화 금지).
4. **제약 격상 (Elevate):** 2·3단계로도 부족할 때만 자원을 투입해 병목 용량을 키워요.
5. **반복 및 관성 경계 (Repeat / Prevent Inertia):** 병목이 해소되면 제약은 **다른 곳으로 이동**해요. 옛 병목용 규칙이 새 제약을 막지 않도록 1단계로 돌아가요.

**종합 시사점:** Meadows의 `12번(숫자 깎기)`과 Goldratt의 `국소 최적화 경계`는 같은 문제를 다른 언어에서 짚어요. 병목이 아닌 곳의 파라미터를 10% 개선하는 제안은 점수를 깎아야 하고, 반대로 병목 자체의 정보 흐름(`#6`)이나 제약 활용(`Exploit`)·규칙(`#5`)을 건드리는 제안은 높은 지렛대로 표시돼야 해요.

---

## 4. 전략적 예측, 제한된 합리성, 조직적 의미형성

### 4.1 Karl Weick: 조직적 의미형성(1995)과 고신뢰 조직 HRO (2001–2015)

Karl Weick은 *Sensemaking in Organizations*(1995)에서 조직이 먼저 완벽한 사실을 안 뒤 합리적으로 선택하는 것이 아니라, **행동과 해석을 엮어 현실을 만들어 가는 과정(sensemaking)**에 있다고 보았어요. Weick이 정리한 의미형성의 일곱 속성은 **정체성 기반, 회고적(retrospective), 행위-창출(enactive), 사회적, 지속적, 추출된 단서(cues) 중심, 정확성보다 그럴듯함(plausibility) 우선**이에요.  
문제는 “그럴듯함(plausibility)”이 위기 상황에서 조기 확신과 집단 맹점으로 이어진다는 점이에요. 그래서 Weick & Sutcliffe(*Managing the Unexpected*, 2001/2007/2015)는 항공모함 비행갑판·원자력 발전소 같은 **고신뢰 조직(HRO)**이 어떻게 치명적 실패를 피하는지 **다섯 가지 마음챙김(mindfulness) 원칙**으로 정리했어요.
1. **실패에 대한 집착 (Preoccupation with Failure):** 작은 이상 징후를 사소한 잡음으로 덮지 않고 시스템 결함의 단서로 다뤄요.
2. **단순화 거부 (Reluctance to Simplify):** 복잡한 현실을 성급한 한 줄 요약이나 단일 범주로 접지 않고 이견·맥락 차이를 남겨요.
3. **현장 운영에 대한 민감성 (Sensitivity to Operations):** 추상적 보고서·KPI만 보지 않고 실제 현장 단서와 작동 상태를 따라가요.
4. **회복탄력성에 대한 헌신 (Commitment to Resilience):** 모든 오류를 미리 막는 데만 기대지 않고, 오류가 났을 때 빠르게 국소화하고 즉흥 대응·복구하는 역량을 길러요.
5. **전문성 존중 (Deference to Expertise):** 위기 순간에는 직급이 아니라 해당 문제를 가장 잘 아는 현장 전문가에게 판단 권한이 옮겨가요.

### 4.2 Herbert Simon의 제한된 합리성과 John Boyd의 OODA 루프

- **Herbert Simon (1955, 1957, 1978, 1996):** *"A Behavioral Model of Rational Choice"*(1955)와 *Models of Man*(1957)에서 무한한 정보·계산 능력을 가정하는 고전적 경제인 대신, 인지·시간·정보 제약을 안고 **만족화(satisficing)**를 수행하는 **제한된 합리성(bounded rationality)**을 정식화했어요. 1978년 노벨상 강연(*"Rationality as Process and as Product of Thought"*)에서는 결과만 따지는 **실질적 합리성(substantive rationality)**보다 탐색·계산 절차의 질을 다루는 **절차적 합리성(procedural rationality)**을 강조했고, *The Sciences of the Artificial*(1969/1996)에서는 설계(design)를 “내부 환경(제한된 계산 자원)이 외부 환경 목표에 적응하는 인공물 만들기”로 봤어요.
- **John Boyd (1976, 1995):** 에세이 *"Destruction and Creation"*(1976)에서 괴델의 불완전성 정리·하이젠베르크·열역학 제2법칙을 끌어와, 닫힌 개념 체계는 현실과 어긋나며 엔트로피가 커지므로 기존 정신 모형을 조각내어(**Destruction/분석**) 새 패턴으로 다시 묶어야(**Creation/합성**) 살아남는다고 논증했어요. 최종 브리핑 *"The Essence of Winning and Losing"*(1995)에 담긴 공식 **OODA 루프(Observe–Orient–Decide–Act)**에서 중심 무게추는 속도가 아니라 **Orient(오리엔테이션: 유전·문화·이전 경험·새 정보·파괴와 창조가 만나는 정신 모형/온톨로지)**예요. **무엇을 관찰(Observe)하고 무엇을 선택지(Decide)로 떠올릴지 자체가 `Orient`의 지배를 받기 때문**이에요.

**`open-onto`에 주는 교훈:** `open-onto`의 원장·그래프·렌즈는 바로 사용자의 **외부화된 `Orient` 장치**예요. 만약 온톨로지가 한 번 정해진 스키마에 갇혀 `Supersede`·`Conflict`·렌즈 전환을 막는다면 `Orient`가 굳어져 관찰과 결정이 함께 눈이 멀어요.

### 4.3 Pierre Wack (1985) & Peter Schwartz (1991)의 시나리오 기획

Royal Dutch/Shell의 시나리오 기획을 개척한 Pierre Wack(*"Scenarios: Uncharted Waters Ahead"*, *"Scenarios: Shooting the Rapids"*, 1985 HBR)과 이를 체계화한 Peter Schwartz(*The Art of the Long View*, 1991)는 **선형 예측(단일 추세선 외삽)의 실패**를 짚었어요.
- **Wack (1985a, 1985b):** 1973년 오일 쇼크 전후 사례를 통해, 좋은 시나리오는 “미래를 맞히는 수정구슬”이 아니라 경영자의 **정신 모형(mental model)을 재조정**해 구조적 단절을 알아보게 하는 도구라고 설명했어요. 핵심 작업은 미래를 **예정된 요소(predetermined elements: 이미 파이프라인에 있어 거의 확실히 일어날 변화)**와 **핵심 불확실성(critical uncertainties: 향방이 열려 있고 파급이 큰 변수)**으로 가르는 것이에요.
- **Schwartz (1991):** 초점 질문, 구동력(driving forces), 예정 요소, 핵심 불확실성을 뽑아 **서로 다른 2×2(또는 소수의) 구별되는 미래 세계**를 짜고, 각 세계에서 의사결정을 미리 **예행연습(rehearsing the future)**하며 조기 경보 지표(signposts)를 붙이는 절차를 제시했어요.

### 4.4 실물옵션 이론과 가치 중심 다기준 의사결정 (MCDA · VFT)

- **실물옵션 (Dixit & Pindyck 1994; Bowman & Hurry 1993):** *Investment under Uncertainty*(1994)는 투자가 **비가역적(irreversible)**이고 불확실성이 크며 시점을 미룰 수 있을 때, 단순 순현재가치(NPV > 0)만으로 즉시 전액 투입하면 **기다림의 옵션 가치(option value of waiting)**를 잃는다고 수학적으로 보였어요. Bowman & Hurry(1993)는 이를 전략에 옮겨, 작은 초기 자원 투입을 일회성 비용이 아니라 불확실성이 걷힌 뒤 확대(exercise)·유지·철회(abandon)할 수 있는 **그림자 옵션(shadow options)과 단계적 선택 사슬(incremental-choice process)**로 해석했어요.
- **다기준 의사결정(MCDA)과 가치 중심 사고(VFT) (Keeney & Raiffa 1976; Keeney 1992):** Keeney & Raiffa(1976)는 다목적 효용·트레이드오프 분석의 고전을 세웠고, 이후 Keeney는 *Value-Focused Thinking*(1992)에서 기존 **대안 중심 사고(alternative-focused thinking: 주어진 A·B·C 중 점수 1등 고르기)**의 한계를 지적했어요. 의사결정의 진짜 레버리지는 **근본 목적(fundamental objectives)과 수단 목적(means objectives)을 먼저 명료히 세운 뒤, 그 가치를 더 잘 만족하는 *새로운* 대안을 설계해 내는 것**에 있어요.

---

## 5. `open-onto` 아키텍처로의 구체적 번역 (Map → Ledger/Action, `<20 ms` 로컬 Rust + 렌즈)

[DESIGN_SPEC_v1.0_fable.md](docs/design/DESIGN_SPEC_v1.0_fable.md)와 [CONTRACT_v1.0_fable.rs](docs/design/CONTRACT_v1.0_fable.rs)에서 확인된 `open-onto` v1.0의 핵심 불변식을 훼손하지 않으면서 위 문헌들을 이식할 수 있어요.

### 설계 경계 (먼저 지킬 것)
- **코어 분야 중립 불변식 (`I16`):** `onto-core` 안에 경영·스타트업·OR 전용 하드코딩 단어나 필수 체크박스를 넣지 않아요.
- **구조체 동결 & 파생값 비저장 (`I7`):** v0.1 구조체에 필드를 추가하지 않고, 파생 지표(Cynefin 국면, 병목, 시나리오 순위 변화)는 원장 이벤트로 저장하지 않고 `<20 ms` 순수 함수로 매번 계산해요.
- **제안 방화벽 (`I4`, `I5`):** 대안·탐침 생성은 `Origin::AgentText` + `Queued`로만 들어가며 사람 승인 전까지 순위나 standing을 바꾸지 않아요.
- **비관료적 개방성:** 아래 지표들은 기본값이 **관찰·경고(advisory)**이고, 특정 프로젝트에서 관문으로 쓰고 싶을 때만 사용자가 렌즈 TOML에서 `level = "gate"`로 올려요.

### 5.1 (a) Meadows 개입 지렛대 등급 + Goldratt 병목 식별 (`ItemField` + `causal` + `discover`)

1. **코어는 그대로, 렌즈 `ItemField`로 지렛대 태깅:**
   - v1.0 계약의 `Event::ItemField { item, key, value }`와 렌즈 `[[slot]] fields`를 그대로 쓰면 `onto-core`를 1줄도 뜯지 않고 개입/대안 항목에 `leverage_tier`(예: `1..=12` 또는 4계층 `parameter` / `feedback` / `info_rule` / `goal_paradigm`)와 `target_node`를 달 수 있어요.
   - `discover()`가 쓰는 일반 규칙 하나만 렌즈 선택 점검(`[[check]]`)으로 얹을 수 있어요: 어떤 대안의 `ItemField`가 `leverage_tier = 12 (parameter)`에만 몰려 있고 상위 계층(`info_rule`, `goal_paradigm`) 대안이 0개면 **`LEVERAGE_FLATNESS`** 안내(info/warn)를 띄워 시야를 넓혀 줘요.
2. **Goldratt 병목 + Forrester 지연/순환 연결 (`causal.rs` + `discover.rs`):**
   - `DESIGN_SPEC_v1.0_fable.md` §4.3의 `causal`은 이미 인과 사슬 강도(곱), **가장 약한 엣지(병목)**, Tarjan 순환(피드백 고리)을 매번 결정적으로 계산해요.
   - 여기에 `discover`가 대안의 개입 대상(`target_node` / 연결 링크)이 **사슬의 가장 약한 엣지(병목)나 지연/순환 고리 밖의 비병목 엣지**만 건드리는지 O(E)로 대조하면, **`NON_BOTTLENECK_SUBOPTIMIZATION`** 힌트를 `0-LLM`, `<1 ms`로 띄울 수 있어요. (Forrester의 지연 경보도 링크/주장의 `valid_from`·`horizon` 차이로 가볍게 짚을 수 있어요.)

### 5.2 (b) Cynefin 국면 지표 (`Cynefin Regime Indicator`: 최적화 vs 안전실패 탐침)

Cynefin을 사용자가 매번 수동 분류하게 만들면 피로해져요. 대신 `State` + `Derived` + `score::rank()` 결과에서 **완전 결정적·0-LLM·`<1 ms`**로 국면 신호(`RegimeHint`)를 파생하고, `verify`·`discover`·위키 `summary`에 조용히 표시해요.

| 관측 가능한 원장 신호 (모두 기존 계산값) | 추정 Cynefin 국면 | 권장 행동 (비차단 안내) |
|---|---|---|
| 출처 다양성 ≥ 2, `Contested` 비율 낮음, `Unknown` 칸 적음, 구간 겹침 없음 | **Clear / Complicated** | `onto whatif` · 가중치 민감도 · MCDA 최적화 적합 (다만 `counter_search` 영수증으로 `Clear`의 안일함 경계) |
| `Unknown` 칸 다수 또는 `ConstraintFlip`/`HighEvoiUnknown` 존재, 구간 폭이 넓어 순위가 겹침, 출처 간 `Contested`·`Tension` 공존, `StructuralHole` 존재 | **Complex** | 단일 최적해 선택 시 **`PREMATURE_CONVERGENCE` / `COMPLEX_OPTIMIZATION_RISK`** 경고 → **병렬 safe-to-fail `test` 탐침** 여러 개 생성 권장 |
| `StalePremise` 다발, 최근 짧은 기간 내 `Supersede`/`Conflict` 급증, 인과 사슬 전제 붕괴 | **Chaotic / Transition** | 장기 예측·점수표 중단 → 즉시 손실 제한·현장 단서(`observation` 슬롯) 확보(**Act–Sense–Respond**) |
| 핵심 엔티티 미병합(`MergeCandidate`), 기준(`Criterion`) 정의 충돌, 출처가 한 묶음(`EchoCluster`)에만 몰림 | **Disorder** | 점수 비교 전에 문제 분해(`split`), 용어/엔티티 정리(`merge`), 독립 출처 검색 우선 |

이 구조는 Weick의 **단순화 거부(Reluctance to Simplify)**와 **실패 집착**을 그대로 구현해요. 즉, 구간이 겹치고 근거가 부딪히는 `Complex` 국면에서 모델이 억지로 1등 하나를 찍지 않게 브레이크 대신 **“지금은 계산 구간이 아니라 탐침 구간이에요”**라는 나침반을 띄워요.

### 5.3 (c) Wack/Schwartz 예정 요소 vs 핵심 불확실성 2×2 시나리오 행렬 (`scenarios/*.toml` + `scenarios/<id>.jsonl`)

`DESIGN_SPEC_v1.0_fable.md` §3.4에서 델타 원장 샌드박스는 `scenarios/<id>.jsonl`로 정의돼 있어요. 여기에 Wack(1985) & Schwartz(1991)의 **선형 외삽 탈피**를 얹으려면, 중첩 시나리오 없이 **선언적 `scenarios/*.toml` 행렬 명세**를 두는 편이 깔끔해요.

- **구조 예시 (`scenarios/policy_2x2.toml`):**
  - `predetermined`: 모든 세계에 공통으로 깔리는 예정 요소 주장/델타 ID 목록 (예: 이미 확정된 규제 시행일, 물리적 납기).
  - `axes = [axis_a, axis_b]`: 서로 독립인 핵심 불확실성 2축 (`low` / `high` 상태).
  - `worlds` (4개: `w_00`, `w_01`, `w_10`, `w_11`): 각 세계가 주 원장에 얹는 평탄한(flat) 델타 파일(`scenarios/<world_id>.jsonl`) 또는 인라인 셀/가정 오버라이드.
- **`<15 ms` 로컬 평가 (`onto scenario matrix scenarios/policy_2x2.toml`):**
  - 주 원장 `State`의 얇은 사본에 `predetermined` + 각 세계의 델타(4회)를 순차 적용해 `score::rank()`를 4번 돌리면 수십 개 기준·선택지 규모에서 몇 밀리초 안에 끝나요(색인 미접촉, 중첩 없음).
  - 출력 분류(0-LLM):
    1. **강건한 대안 (Robust):** 4개 세계 모두에서 상위권 / 제약 통과.
    2. **조건부·헤지 대안 (Contingent / Option-Bearing):** 특정 세계에서는 1위지만 다른 세계에서 제약 탈락 → 1단계 탐색 후 분기 신호(`signpost`)에 따라 전환할 후보.
    3. **단일 세계 취약 베팅 (Fragile Single-World Bet):** 기본 시나리오(1개 세계)에서만 이기고 나머지 3개 세계에서 무너지는 안(선형 외삽의 함정).

### 5.4 (d) Keeney 가치 중심 대안 생성 & 실물옵션 단계별 시험 설계 (`lenses/*.toml` + `propose`)

기존 `lenses/*.toml`의 `[propose]` 버킷(`inversion`, `analogy`, `scale`, `mechanism`, `stakeholder`)은 아이디어 폭을 넓혀 주지만, “주어진 대안 채점기”에서 “행동 설계기”로 넘어가려면 두 버킷과 한 체크를 렌즈 차원에서 더할 수 있어요.

1. **`value_focused` 제안 버킷 (Keeney 1992):**
   - `onto propose`의 브리핑(A단계, 0-LLM)에 현재 `Criterion` 목록과 `HighEvoiUnknown`·`ConstraintFlip` 칸을 넣어 주고, 모델에게 “기존 `option`을 평가하지 말고, **가장 점수 손실이 큰 제약/가치 기준을 정면으로 푸는 *새* `option` 후보**를 내라”고 지시해요.
   - `decide.toml`과 v1.0 `plan.toml`이 이미 갖는 `sacrifice` 필드(“이 안을 택하면 무엇을 포기하는가”)는 Keeney & Raiffa(1976)의 **가치 트레이드오프 명시**와 정확히 맞물려요.
2. **`real_option` 제안 버킷 & 단계별 탐침 설계 (Dixit & Pindyck 1994; Bowman & Hurry 1993):**
   - 비가역적 비용이 큰 `option`이 `Complex` 국면에 놓이면, `propose`가 이를 **Stage-1 탐침(작은 `test` 슬롯 항목: `metric`, `threshold`, `deadline`, `max_cost`) + Stage-2 행사/철회 조건(`Forecast.falsify_if`)** 짝으로 쪼개어 제안하게 해요.
   - `lenses/strategy_or.toml` (초안 예시 — 코어 수정 없이 `lenses/` 폴더에 추가 가능):

```toml
name = "strategy_or"
title = "Strategy & OR (Regime, Leverage, 2x2 Scenarios, Real Options)"
description = "Cynefin 국면 구분, Meadows 개입 지렛대·TOC 병목, 가치 중심 대안 생성과 실물옵션 단계별 탐침을 묶어요."
slots = ["option", "criterion", "observation", "question", "test"]
prompt_hint = "인과 고리·지연·단일 병목·예정 요소 대 핵심 불확실성·비가역 비용·반증 지표를 뽑아요."
extract_qualifiers = ["unit", "actor", "place", "valid_from"]
blocks = ["summary", "discover", "matrix", "tests", "known", "contested", "sources"]

[[slot]]
name = "option"
role = "option"
title = "대안·개입"
fields = ["leverage_tier", "sacrifice", "snapshot", "reversibility"]

[[slot]]
name = "test"
role = "test"
title = "안전실패 탐침 (Stage-1 옵션)"
fields = ["metric", "threshold", "deadline"]

[[check]]
code = "units"
level = "warn"

[[check]]
code = "counter_search"
level = "warn"

[[check]]
code = "kill_test"
level = "warn"
slot = "option"

[[check]]
code = "sacrifice"
level = "info"

[propose]
slots = ["option", "test", "question"]
buckets = ["value_focused", "real_option", "bottleneck_leverage", "inversion", "stakeholder"]
max_candidates = 8
min_buckets = 3
```

### 5.5 (e) Boyd OODA + Weick HRO 폐쇄 루프 통합

위 조각들이 돌아가는 전체 흐름은 Boyd의 **OODA**와 Weick의 **HRO**가 `open-onto` 원장 위에서 만나는 1회전이에요.
- **Observe (민감성·실패 집착):** `add`/`note` + 원문 바이트 구간 인용(`Sensitivity to Operations`) + `onto counter` 반대 검색(`Preoccupation with Failure`).
- **Orient (개방된 온톨로지·단순화 거부):** `discover()`가 `Cynefin` 국면·병목·순환·`StructuralHole`을 20 ms 안에 비추고, `Supersede`·`Conflict`·다중 렌즈 전환으로 정신 모형을 굳히지 않아요(Boyd의 *Destruction and Creation*).
- **Decide (가치 중심·2×2 강건성·옵션 분해):** `Complicated`면 `whatif`·2×2 시나리오 행렬로 강건안을 고르고, `Complex`면 `value_focused` / `real_option` 버킷으로 병렬 Stage-1 `test` 탐침을 큐에 올려 사람이 승인해요.
- **Act & Calibrate (행동에서 원장 환류로):** 탐침 결과와 기한 만료(`VerdictDue`)를 `onto verdict`로 기록하고 `calib` (Brier / ECE)로 행위자·예측 모델의 실제 보정도를 쌓아요.

---

## 6. 채택 vs 경량 축소 vs 배제 요약표 (`<20 ms` 비구속 원칙)

| 이론·기법 (1차 출처) | `open-onto`에서의 구체적 모습 | LLM 호출 / 지연 예산 | 비구속(Anti-Cage) 장치 |
|---|---|---|---|
| **Cynefin (Kurtz & Snowden 2003; Snowden & Boone 2007)** | 원장/구간 통계로 파생하는 `RegimeHint` (`Clear/Complicated` vs `Complex` vs `Chaotic` vs `Disorder`) | LLM 0회, `< 1 ms` | 사용자에게 강제 입력을 묻지 않고 조언 태그만 표시 |
| **Meadows (1999, 2008) · Forrester (1961, 1971)** | `ItemField` 선택 필드 `leverage_tier` + `causal`의 Tarjan 순환·지연 경고 | LLM 0회, `< 2 ms` | 코어(`onto-core`) 비오염, 렌즈가 켰을 때만 `LEVERAGE_FLATNESS` 안내 |
| **Goldratt TOC (1984, 1990)** | `causal` 최약 엣지(병목)와 개입 대상 불일치 탐지 (`NON_BOTTLENECK_SUBOPTIMIZATION`) | LLM 0회, `< 1 ms` | 비병목 개선안을 삭제하지 않고 병목 우선순위 힌트만 제공 |
| **Wack (1985) · Schwartz (1991)** | `scenarios/*.toml` 2×2 세계 행렬 + 4회 `score::rank()` 비교(Robust vs Fragile) | LLM 0회, `< 15 ms` | 중첩 시나리오·자동 병합 없음; 기존 flat `scenarios/<id>.jsonl` 재사용 |
| **Keeney VFT (1992) · Real Options (Dixit & Pindyck 1994; Bowman & Hurry 1993)** | `[propose]` 버킷 `value_focused`, `real_option` + `test` 슬롯(`metric`/`threshold`/`deadline`) | `propose` 시 1회 (평상시 0회) | 제안은 전부 `AgentText` + `Queued`; 비가역 대안을 강제 금지하지 않고 옵션 분해안만 제시 |
| **Weick HRO (1995–2015) · Boyd OODA (1976, 1995) · Simon (1955–1996)** | 원문 인용 강제, `Contested`/구간 보존, `Supersede`·`verdict`·`calib` 환류 | 조회 0회, `< 5 ms` | 만족화(`satisficing`) 기반 3건 힌트 상한, 분석 마비 방지 |
| **배제한 것 (OR 복잡화 함정)** | 전체 시스템 동학 미분방정식 솔버 내장, 블랙-숄즈 연속 실물옵션 PDE, 다계층 효용함수 가중치 강제 인터뷰 | — | 로컬 단일 바이너리 `<20 ms` 예산과 도메인 무관성·비강제 탐색 원칙에 위배 |
