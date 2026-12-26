# 맥킨지 문제 해결·전략 컨설팅·근거 기반 마케팅 과학의 `open-onto` 적용 연구 보고서

> **작성:** Hydrogen-13 (1차 원전 조사 에이전트) · **작성일:** 2026-12-26  
> **대상 시스템:** `open-onto` (`.`, `#![forbid(unsafe_code)]`, 동기식 단일 바이너리 Rust + 추가 전용 `ledger/events.jsonl` + SQLite FTS5 + TOML 렌즈 `lenses/*.toml`)  
> **목적:** Map Building → Hypothesis Exploration → Ledger & Measurement 전 파이프라인에 대해 맥킨지 문제 해결 방법론·전략 컨설팅 프레임워크·근거 기반 마케팅 과학의 1차 문헌을 검증하고, 사고를 날카롭게 만드는 요소는 `< 20 ms` 로컬 Rust + 선택적 렌즈(`market.toml` · `strategy.toml`)로 번역하며, 사고를 가두는 컨설팅 관성은 배제해요.  
> **출처 검증 원칙:** 아래 모든 서지(원제목, 저자, 출판 연도, 학술지/출판사, DOI/ISBN/URL)는 이번 세션에서 `search_web`으로 1차 확인한 내용만 적었어요. `open-onto` 내부 구조와 규칙(`B1`~`B13`, `causal.rs`, `score.rs`, `lens.rs`, `zoom.rs`, `discover.rs`, `model.rs`)은 저장소 파일을 직접 읽어 확인한 내용만 인용했어요.

---

## 요약: 전략 컨설팅과 마케팅 과학이 `open-onto`에 주는 핵심 교훈

기존 연구 보고서들([01](docs/research/01_nvidia_world_kg_papers.md)~[11](docs/research/11_humanities_epistemology_historiography_hermeneutics.md))이 그래프 검색, 이중 시간 원장, 능동 추론, 다중 스케일 줌, OR/복잡계, 사료 비판을 다루었다면, 전략 컨설팅과 근거 기반 마케팅 과학은 **“불확실한 현실 문제를 누락 없이 쪼개되, 어떤 가설과 실증 법칙으로 시장을 읽고, 무엇으로 인과적 성과를 판정(`Verdict`)할 것인가”**를 다뤄요. 네 가지 실무 결론이 모여요.

1. **구조적 분해(MECE · SCQA)는 맹점 탐지에는 강하지만, 세계를 조기 고정하면 감옥이 돼요:** Barbara Minto의 MECE 논리 트리는 빠진 가지를 비추는 데 탁월하고 SCQA는 대형 모델과 의사결정자의 초점을 단숨에 맞춰 줘요. 반면 Day-1 가설을 섣불리 정답으로 고정하면 확증 편향([Nickerson, 1998](https://doi.org/10.1037/1089-2680.2.2.175))이 생기고, 창발적·순환적 시스템을 억지 MECE 상자에 우겨넣으면 핵심 상호작용이 잘려 나가요.
2. **가치·수요 지도는 직관이 아니라 경험 법칙과 인과 힘으로 그려야 해요:** Ehrenberg-Bass 학파(Sharp, Romaniuk)는 브랜드 성장이 충성도 집착이 아니라 **침투율(Penetration)·정신적/물리적 가용성·카테고리 진입 시점(CEPs)**에서 나온다는 점을 실증했어요. 여기에 **JTBD 4대 진전 힘**(Push+Pull vs Anxiety+Habit), **ODI 기회 점수**, **블루오션 ERRC 가치 곡선**을 더하면 비고객과 대체재 영역까지 수요 지도가 넓어져요.
3. **단기(H1) 지표 제국주의와 선형 깔때기 착각을 깨야 해요:** 맥킨지 **성장의 3지평(H1/H2/H3)**은 단기 효율 지표가 H3 실물옵션을 질식시키는 문제를 경고하고, **소비자 의사결정 여정(CDJ)**과 Reforge **성장 루프(Growth Loops)**는 1차원 깔때기가 아닌 순환 피드백 고리를 보여 줘요.
4. **원장의 `Verdict`는 단순 귀속(Attribution)과 인과적 증분성(Incrementality)을 반드시 갈라 적어야 해요:** 라스트 클릭 상관 귀속은 원래 일어났을 전환(기저선)을 마케팅 공로로 착각하게 만들어요. Geo-Lift 실험과 실험 보정 Bayesian MMM(Google Meridian, Meta Robyn)의 핵심은 **반사실적 대조군 대비 순증분**을 원장에 분리 기록하는 것이에요.

---

## 0. 검증된 1차 문헌 서지 목록

| 분야 | 약칭 | 검증된 원제목 | 저자 | 연도 / 출판사·매체 | 확인된 식별자 (DOI / ISBN / URL) |
|---|---|---|---|---|---|
| 구조적 사고·서사 | **Minto (1985/1996/2009)** | *The Pyramid Principle: Logic in Writing and Thinking* (1996 개정: *The Minto Pyramid Principle: Logic in Writing, Thinking and Problem Solving*) | Barbara Minto | 1985(독립 출간), 1987(국제 보급), 1996, 2002/2009 (Pearson / FT) | ISBN-13: `978-0273710516` (`0273710516`) |
| 맥킨지 문제해결 | **Rasiel (1999)** | *The McKinsey Way: Using the Techniques of the World's Top Strategic Consultants to Help You and Your Business* | Ethan M. Rasiel | 1999 / McGraw-Hill | 단행본 |
| 7단계 문제해결 | **Conn & McLean (2019)** | *Bulletproof Problem Solving: The One Skill That Changes Everything* | Charles Conn, Robert McLean | 2019 / John Wiley & Sons | ISBN-13: `978-1119553021` (eBook `978-1119553038`) |
| 확증 편향 | **Nickerson (1998)** | *Confirmation Bias: A Ubiquitous Phenomenon in Many Guises* | Raymond S. Nickerson | 1998 / *Review of General Psychology*, 2(2), 175–220 | [DOI: 10.1037/1089-2680.2.2.175](https://doi.org/10.1037/1089-2680.2.2.175) |
| 전략 비판 | **Rumelt (2011)** | *Good Strategy Bad Strategy: The Difference and Why It Matters* | Richard P. Rumelt | 2011 / Crown Currency | ISBN-13: `978-0307886231` |
| 성장의 3지평 | **Baghai, Coley, & White (1999/2000)** | *The Alchemy of Growth: Practical Insights for Building the Enduring Enterprise* | Mehrdad Baghai, Stephen Coley, David White | 1999 / 2000 | 단행본 |
| 의사결정 여정 | **Court et al. (2009)** | *The consumer decision journey* | David Court, Dave Elzinga, Susan Mulder, Ole Jørgen Vetvik | 2009 / *McKinsey Quarterly* | [McKinsey Insights URL](https://www.mckinsey.com/capabilities/growth-marketing-and-sales/our-insights/the-consumer-decision-journey) |
| 이중 위험 법칙 | **Ehrenberg, Goodhardt, & Barwise (1990)** | *Double Jeopardy Revisited* | Andrew S. C. Ehrenberg, Gerald G. Goodhardt, T. Patrick Barwise | 1990 / *Journal of Marketing*, 54(3), 82–91 | [DOI: 10.2307/1251818](https://doi.org/10.2307/1251818) |
| 근거 기반 마케팅 | **Sharp (2010)** | *How Brands Grow: What Marketers Don't Know* | Byron Sharp | 2010 / Oxford University Press | ISBN-13: `978-0195573565` |
| 근거 기반 마케팅 2 | **Sharp & Romaniuk (2015/2022)** | *How Brands Grow: Part 2* (2판: *…Including Emerging Markets, Services, Durables, B2B and Luxury Brands*) | Byron Sharp, Jenni Romaniuk | 2015 / 2022 / Oxford University Press | 1판 `978-0195596267` · 2판 `978-0190330026` |
| CEP 측정 | **Romaniuk (2023)** | *Better Brand Health: Measures and Metrics for a How Brands Grow World* | Jenni Romaniuk | 2023 / Oxford University Press | ISBN-13: `978-0190340902` |
| JTBD 이론 | **Christensen et al. (2016a)** | *Competing Against Luck: The Story of Innovation and Customer Choice* | Clayton M. Christensen, Taddy Hall, Karen Dillon, David S. Duncan | 2016 / HarperBusiness | 단행본 |
| JTBD 논문 | **Christensen et al. (2016b)** | *Know Your Customers' 'Jobs to Be Done'* | Clayton M. Christensen, Taddy Hall, Karen Dillon, David S. Duncan | 2016 / *Harvard Business Review*, 94(9), 54–62 | [HBR URL](https://hbr.org/2016/09/know-your-customers-jobs-to-be-done) |
| 4대 진전 힘 | **Moesta & Engle (2020)** | *Demand-Side Sales 101: Stop Selling and Help Your Customers Make Progress* | Bob Moesta, Greg Engle | 2020 / Lioncrest Publishing | ISBN-13: `978-1544509969` |
| ODI 기회 점수 | **Ulwick (2005)** | *What Customers Want: Using Outcome-Driven Innovation to Create Breakthrough Products and Services* | Anthony W. Ulwick | 2005 / McGraw-Hill | ISBN-13: `978-0071408677` |
| 블루오션·ERRC | **Kim & Mauborgne (2005)** | *Blue Ocean Strategy: How to Create Uncontested Market Space and Make the Competition Irrelevant* | W. Chan Kim, Renée Mauborgne | 2005 / Harvard Business School Press | ISBN-13: `978-1591396192` |
| 지역 증분 실험 | **Vaver & Koehler (2011)** | *Measuring Ad Effectiveness Using Geo Experiments* | Jon Vaver, Jim Koehler | 2011 / Google Inc. | [Semantic Scholar CorpusID: 8072928](https://api.semanticscholar.org/CorpusID:8072928) |
| 시계열 지역 실험 | **Kerman, Wang, & Vaver (2017)** | *Estimating Ad Effectiveness using Geo Experiments in a Time-Based Regression Framework* | Jouni Kerman, Peng Wang, Jon Vaver | 2017 / Google Inc. | 기술 보고서 |
| 계층 Bayesian MMM | **Sun et al. (2017)** | *Geo-level Bayesian Hierarchical Media Mix Modeling* | Yunting Sun, Yueqing Wang, Yuxue Jin, David Chan, Jim Koehler | 2017 / Google Inc. | 기술 보고서 |
| 실험 보정 MMM | **Zhang et al. (2024)** · **Meridian** · **Robyn** | *Media Mix Model Calibration With Bayesian Priors* · Google Meridian · Meta Robyn | Yingxiang Zhang, Mike Wurm, Eddie Li, Alexander Wakim, Joseph Kelly, Brenda Price, Ying Liu (Google Research) 외 | 2024 / Google Research · Open Source | [Google Research](https://research.google/pubs/media-mix-model-calibration-with-bayesian-priors/) · [google/meridian](https://github.com/google/meridian) |
| 성장 루프 | **Balfour et al. (2018)** | *Growth Loops are the New Funnels* | Brian Balfour, Casey Winters, Kevin Kwok, Andrew Chen | 2018 / Reforge Blog | [Reforge URL](https://www.reforge.com/blog/growth-loops-are-the-new-funnels) |

---

## 1. 맥킨지 문제 해결과 구조적 지도화 (Map Building & Exploration)

### 1.1 Barbara Minto — 피라미드 원칙, SCQA, 그리고 MECE 논리 트리

Barbara Minto가 맥킨지 내부 훈련에서 출발해 *The Pyramid Principle*(1985/1996)로 정립한 세 도구는 원래 **설득 글쓰기**에서 나왔지만, 문제 공간의 지도(Map)를 짤 때 강력한 구조화 장치로 작동해요.

- **SCQA (Situation – Complication – Question – Answer):**
  - **Situation:** 독자·에이전트가 이미 동의하는 안정된 기준 사실(Grounded Baseline).
  - **Complication:** 그 안정을 깨뜨리는 변화, 모순, 제약 이동, 이상 신호(Tension/Drift).
  - **Question:** Complication에서 자연스럽게 튀어나오는 핵심 물음.
  - **Answer:** 최상위 가설 또는 권고(피라미드의 꼭짓점).
  - **장점:** 대형 추론 모델이나 의사결정자가 수백 개 문장 조각 속에서 길을 잃지 않게 **문제의 인과적 긴장점을 4문단으로 압축**해 줘요.
- **MECE (Mutually Exclusive, Collectively Exhaustive) 이슈·논리 트리:**
  - 한 문제를 **서로 겹치지 않으면서(ME) 전체를 빠짐없이 덮는(CE)** 하위 가지로 분해해요(예: 수익 = 단가 × 수량, 이탈 = 온보딩 이탈 + 활성 후 이탈).
  - **강점 (Blind-Spot Detection):** 완벽한 MECE 트리는 **"아직 근거를 찾지 않았지만 구조상 반드시 존재해야 할 빈 가지"**를 즉시 드러내요. 어떤 가지에 검색 영수증이나 근거 문장이 0건이면, 그곳이 곧 탐색해야 할 미개척 공백이에요.
  - **알려진 실패 모드 (Rigid MECE Trap):** 복잡계나 창발적 문제에서는 분류 축 자체가 고정되어 있지 않아요. 하나의 현상이 두 가지 원인의 교호작용(피드백 루프)에서 나올 때 **서로 배타적인 상자(ME)**를 억지로 강제하면 교차 인과 고리가 잘려 나가고, 초기에 잡은 트리 프레임 바깥의 변칙 신호를 **"트리에 없는 잡음"**으로 버리는 인지적 감옥이 돼요.

### 1.2 가설 주도 문제 해결과 7단계 프로세스

Ethan Rasiel(*The McKinsey Way*, 1999)이 대중화하고 Charles Conn과 Robert McLean이 *Bulletproof Problem Solving*(2019)으로 체계화한 맥킨지 7단계 프로세스(**1. 문제 정의 → 2. 이슈 트리 분해 → 3. 2×2 우선순위 가지치기 → 4. 작업 계획 → 5. 핵심 분석 → 6. 종합 → 7. 피라미드 커뮤니케이션**)의 핵심 규율은 **Day-1 가설(Initial Hypothesis)**과 **바다 끓이기 금지(Do not boil the ocean)**예요.

- **유용한 점:** 자료를 닥치는 대로 다 모으는 대신, 첫날 잠정 가설을 세우고 **그 가설을 깨뜨릴 수 있는 최소한의 핵심 지렛대(Pareto, 백오브엔벨롭 추산, 반증 시험)**만 먼저 쳐내므로 탐색 비용과 시간 낭비를 크게 줄여요.
- **치명적 부작용 (Confirmation Bias & Strategy Theater):** Day-1 가설을 "잠정적 반증 대상"이 아니라 **"증명해야 할 정답"**으로 취급하는 순간, Raymond Nickerson(1998)이 정리한 **확증 편향(Confirmation Bias)**이 발동해요. 가설에 맞는 데이터만 선택적으로 수집하고 반례를 주변부 예외로 쳐내면, 화려한 로직 트리 뒤에 빈약한 근거가 숨어요. Richard Rumelt(*Good Strategy Bad Strategy*, 2011)가 비판했듯, 진단과 정책, 일관된 행동 없이 목표 문구와 템플릿만 나열하는 **"나쁜 전략(fluff / template theater)"**으로 미끄러지기 쉬워요.

### 1.3 성장의 3지평 (Three Horizons of Growth)

Mehrdad Baghai, Stephen Coley, David White가 *The Alchemy of Growth*(1999/2000)에서 제시한 3지평 모델은 포트폴리오를 시간축과 불확실성 성숙도로 세 층에 나눠 동시에 관리하라고 제안해요.

| 지평 | 역할 | 핵심 측정·관리 논리 | 잘못된 관리 시 실패 |
|---|---|---|---|
| **Horizon 1 (H1)** | 현재 핵심 사업 방어·확장 | 현금 흐름, 효율, 단기 ROI, 점유율 방어 | H1 지표로 H2/H3를 채점하면 미래 싹이 전멸함 |
| **Horizon 2 (H2)** | 빠르게 크는 신흥 사업 육성 | 매출 성장률, 고객 획득 효율, 운영 확장성 | 검증 전 과잉 투자하거나 H1 관료제로 질식시킴 |
| **Horizon 3 (H3)** | 미래를 위한 **실물옵션(Options)** 씨앗 | 작은 비용의 파일럿, 핵심 가정 반증 여부, 학습 속도 | 단기 매출(`ROI`) 잣대로 조기 폐기당함 |

- **인식론적 핵심:** H1의 잣대(확정 수익, 예측 정확도)로 H3를 평가하면 탐색 자체가 불가능해져요. 반대로 H3는 **큰 베팅이 아니라 싼 비용으로 불확실성을 깎는 옵션**으로 원장에 기록돼야 해요.

### 1.4 소비자 의사결정 여정 (Consumer Decision Journey, CDJ)

David Court, Dave Elzinga, Susan Mulder, Ole Jørgen Vetvik이 *McKinsey Quarterly*(2009)에 발표한 **CDJ**는 전통적인 1차원 선형 깔때기(Awareness → Consideration → Purchase)를 부정하고 **원형 순환 고리**를 제시했어요.

1. **초기 고려 집합(Initial Consideration Set):** 구매 계기가 열릴 때 머릿속에 떠오르는 소수 브랜드.
2. **능동적 평가(Active Evaluation):** 정보 탐색과 비교 과정에서 **새 후보가 들어오고 기존 후보가 탈락**하며 오히려 고려 집합이 넓어지기도 함.
3. **구매 시점(Moment of Purchase):** 실제 선택 순간(접점 경험이 판단을 뒤집음).
4. **구매 후 경험과 충성도 루프(Post-Purchase & Loyalty Loop):** 사용 경험이 다음 주기의 초기 고려 집합을 직접 바꾸고, 타인의 능동 평가에 구전 근거를 공급함.

---

## 2. 근거 기반 마케팅 과학과 수요 지도화 (Empirical Laws & Causal Ledger)

### 2.1 Ehrenberg-Bass 학파: 이중 위험 법칙, 가용성, CEPs

Byron Sharp(*How Brands Grow*, 2010), Sharp & Romaniuk(*How Brands Grow: Part 2*, 2015/2022), Jenni Romaniuk(*Better Brand Health*, 2023), 그리고 Andrew Ehrenberg, Gerald Goodhardt, Patrick Barwise(*"Double Jeopardy Revisited"*, 1990)가 수십 년의 패널 데이터로 확립한 실증 법칙은 전통적 컨설팅·마케팅의 직관을 정면으로 반박해요.

- **이중 위험 법칙 (Double Jeopardy Law, Ehrenberg et al., 1990):** 시장 점유율이 작은 브랜드는 이중으로 불리해요. **구매자 수(침투율, Penetration)가 훨씬 적을 뿐만 아니라, 그 적은 구매자들의 재구매 빈도(충성도)도 큰 브랜드보다 낮아요.** 반대로 충성도 지표는 카테고리 내 시장 점유율에 의해 거의 결정되며, 브랜드끼리 차별적 충성도 모형을 따로 갖기 어렵다는 것이 경험적 규칙이에요.
- **성장의 핵심 동인 — 침투율과 가벼운 구매자(Light Buyers):** 브랜드는 기존 충성 고객을 쥐어짜는 전략보다 **가끔 사는 가벼운 구매자(Light/Non-buyers)의 침투율**을 넓힐 때 성장해요.
- **정신적 가용성(Mental Availability)과 물리적 가용성(Physical Availability):**
  - *정신적 가용성:* 구매 상황에서 브랜드가 얼마나 쉽고 빠르게 떠오르는가(Salience).
  - *물리적 가용성:* 구매하려는 순간 얼마나 쉽게 찾고 살 수 있는가(유통·노출·마찰 제거).
- **카테고리 진입 시점 (Category Entry Points, CEPs — Romaniuk, 2023):** 소비자가 카테고리 구매를 떠올리게 만드는 구체적 상황 단서(*언제, 어디서, 왜, 누구와* — 예: "아침 출근길에 한 손으로 허기를 달랠 때"). 브랜드가 더 많은 관련 CEP 기억 구조에 연결될수록 정신적 가용성이 커져요.

> **시사점:** *"우리만의 틈새 충성 고객 100명을 깊게 파겠다"*거나 *"단일 핵심 메시지로 차별화하겠다"*는 가설은 Ehrenberg-Bass 기저율(Base-rate) 앞에서 쉽게 무너져요. 탐색과 전략 제안에는 **침투율·CEP 연결 수·물리적 마찰**이라는 현실 기저율이 함께 놓여야 해요.

### 2.2 Jobs to Be Done (JTBD), 4대 진전 힘, 그리고 ODI

- **JTBD (Christensen et al., 2016a, 2016b):** 고객은 인구통계 속성 때문에 제품을 사는 것이 아니라, 특정 맥락에서 **해결하려는 일(Job)의 진전(Progress)**을 위해 제품을 **고용(hire)**하고 기존 대안을 **해고(fire)**해요. 기능적·감정적·사회적 차원이 얽혀 있으며, 진짜 경쟁자는 같은 업종 제품이 아니라 고객이 그 일에 쓰던 엉뚱한 대안(예: 아침 밀크셰이크의 경쟁자는 다른 셰이크가 아니라 바나나·베이글·지루함)일 수 있어요.
- **진전의 4대 힘 (Four Forces of Progress — Moesta & Engle, 2020):** 고객이 기존 상태에서 새 해법으로 전환하는지 여부는 네 가지 인과 힘의 균형으로 결정돼요.
  - **전환 촉진 힘 (`Promotes`):** ① 현재 상황의 **밀어내는 고통(Push of the situation)** + ② 새 해법이 주는 **끌어당기는 매력(Pull of the new solution)**.
  - **전환 억제 힘 (`Inhibits`):** ③ 새 선택지에 대한 **불안·전환 리스크(Anxiety of the new)** + ④ 기존 방식에 묶여 있는 **습관·관성(Habit of the present)**.
  - *핵심:* 아무리 제품 매력(Pull)이 커도 불안(Anxiety)과 습관(Habit)의 합을 넘지 못하면 전환은 일어나지 않아요.
- **결과 주도 혁신 (Outcome-Driven Innovation, ODI — Ulwick, 2005):** 정성적 JTBD를 정량화하기 위해, 고객이 특정 일(Job)을 수행할 때 바라는 **원하는 결과(Desired Outcomes)**를 분해해 **중요도(Importance)**와 **현재 만족도(Satisfaction)**를 조사한 뒤 기회 점수를 계산해요.
  $$\text{Opportunity Score} = \text{Importance} + \max(\text{Importance} - \text{Satisfaction},\, 0)$$
  중요도는 높은데 만족도가 낮은 미충족 영역(Underserved)과, 반대로 고객이 더 이상 돈을 내지 않으려는 과잉 충족 영역(Overserved)을 수치로 갈라내요.

### 2.3 블루오션 전략 캔버스와 ERRC 격자

W. Chan Kim과 Renée Mauborgne(*Blue Ocean Strategy*, 2005)은 기존 경쟁자끼리 피를 흘리며 점유율을 다투는 **레드오션**에서 벗어나, **가치와 비용의 상충관계를 깨는 가치 혁신(Value Innovation)**을 제안해요.

- **전략 캔버스 (Strategy Canvas):** 가로축에 산업이 경쟁하는 핵심 요인들을 놓고, 세로축에 각 요인별 제공 수준을 그려 경쟁자들과 우리 안의 **가치 곡선(Value Curve)**을 한눈에 겹쳐 봐요. 모든 회사의 곡선이 비슷한 높이로 겹쳐 있다면 전형적인 레드오션 수렴 상태예요.
- **ERRC 격자 (Eliminate – Reduce – Raise – Create):**
  - **Eliminate (제거):** 산업이 당연시하지만 고객 가치가 없는 요소는 무엇인가?
  - **Reduce (감소):** 경쟁 과열로 표준 이상 과잉 설계된 요소는 무엇인가?
  - **Raise (증가):** 고객이 참아 넘기던 고통 중 표준 이상으로 끌어올릴 요소는 무엇인가?
  - **Create (창조):** 이 산업이 한 번도 제공하지 않았던 새 가치 요소는 무엇인가?
- **탐색 지평 확장:** 기존 고객 내부만 파지 말고 **비고객(Non-customers 3계층)**과 **대체 산업(Alternative/Substitute industries)**을 함께 살펴야 가치 곡선의 축 자체가 새로 열려요.

### 2.4 인과적 증분성(Incrementality · Geo-Lift · MMM)과 성장 루프(Growth Loops)

- **라스트 클릭 귀속(Last-Click Attribution)의 함정:** 광고를 클릭한 뒤 구매한 사용자에게 전환 공로를 100% 돌리면, 어차피 브랜드 검색으로 살 사람(기존 의도자)에게 쓴 광고비가 가장 효율이 높은 것처럼 보이는 **선택 편향(Selection Bias)**과 **내생성(Endogeneity)** 착시가 생겨요.
- **인과적 증분성 실험 (Geo-Experiments — Vaver & Koehler, 2011; Kerman, Wang, & Vaver, 2017):** 개인 쿠키 추적이 어렵거나 편향이 클 때, 서로 겹치지 않는 지리적 시장(DMA/도시)을 **처치군(Treatment)과 대조군(Control)**으로 나누어 광고비 증감에 따른 **시계열 회귀(Time-Based Regression) 대비 순증분(`iROAS`)**을 추정해요. 즉 *"개입이 없었을 반사실적 세계(Counterfactual) 대비 실제로 얼마나 더 발생했는가"*를 재는 것이 핵심이에요.
- **실험 보정 Bayesian MMM (Sun et al., 2017; Zhang et al., 2024; Google Meridian; Meta Robyn):** 지역 계층형 데이터로 표본 부족을 메우고(Sun et al., 2017), **Geo-실험에서 얻은 인과적 ROAS 사전분포(Priors)로 회귀 모형을 보정**(Zhang et al., 2024; Meridian)하거나, 포화 곡선(Hill)과 이월 효과(Adstock)를 반영해 다채널 한계 효율을 추정해요(Robyn).
- **성장 루프 (Growth Loops — Balfour et al., 2018, Reforge):** 선형 깔때기는 상단 유입을 계속 사 와야 하지만, 성장 루프는 한 코호트의 출력(콘텐츠 생성, 초대, 거래 수수료 재투자)이 다음 코호트의 입력으로 재투입되어 복리로 도는 **닫힌 피드백 고리**예요. 다만 루프가 포화되는 지점이나 유료 루프가 유기적 성장을 잠식(cannibalize)하는지는 반드시 **증분성 대조군 실험**으로 가려야 해요.

---

## 3. 비판적 감사: 무엇을 채택하고, 무엇이 사고를 가두는가

컨설팅과 마케팅 프레임워크는 **잘 쓰면 맹점을 비추는 탐조등**이 되지만, **규율 없이 쓰면 거짓 확신을 찍어 내는 틀**이 돼요.

| 프레임워크 | 시야를 날카롭게 하는 강점 (**채택**) | 사고를 좁히는 컨설팅 관성 (**배제·경계**) |
|---|---|---|
| **MECE 논리 트리** | **미탐색 공백 탐지:** 전체 구조에서 근거·검색이 0건인 빈 가지를 즉시 노출해 누락을 막아요. | **억지 상자 가두기:** 상호작용·피드백·창발이 강한 복잡계(`Complex`)에 고정 배타 분류를 강요하면 다중 원인 연결이 잘려요. |
| **SCQA 서사 구조** | **대형 모델용 프론티어 브리프:** 기준 사실(S)과 긴장(C)을 앞세워 긴 문맥에서 핵심 질문(Q)과 가설(A)을 빠르게 정렬해요. | **결론 선행 편향:** Answer가 먼저 고정되면 반대 근거를 질문 단계로 되돌리지 않고 서사를 정당화하는 데 급급해져요. |
| **Day-1 가설 & 7단계** | **바다 끓이기 방지:** 반증 가능한 핵심 레버를 먼저 정해 무작정 자료를 모으는 낭비를 막아요. | **확증 편향([Nickerson, 1998](https://doi.org/10.1037/1089-2680.2.2.175))·슬라이드 극장([Rumelt, 2011]):** 반증 테스트 없이 유리한 사실만 짜 맞추는 보고서 연극으로 전락해요. |
| **Three Horizons (H1/H2/H3)** | **시간축·위험 분리:** 단기 ROI 지표가 H3 실물옵션 탐색을 죽이지 않게 지평을 분리해요. | **부서 정치화:** H3를 "검증 면제 구역"으로 악용해 반증 기한(`horizon`) 없는 막연한 꿈을 방치할 수 있어요. |
| **Ehrenberg-Bass / CEPs** | **경험 법칙 기저율 점검:** 충성도 만능론·과잉 타기팅 환상을 깨고 실제 시장 침투와 진입 상황(CEP)을 보게 해요. | **단기 효율·메시지 일원화 오독:** 모든 제품 카테고리에 똑같은 광고비 규모 법칙을 기계적으로 적용하면 초기 틈새 탐색을 과소평가할 수 있어요. |
| **JTBD 4대 힘 & ODI** | **인과 힘 균형·기회 점수:** 기능 나열 대신 Push/Pull 대 Anxiety/Habit의 전환 마찰과 미충족 결과(`Importance − Satisfaction`)를 드러내요. | **인터뷰 소표본의 보편화:** 정성 인터뷰 몇 건에서 뽑은 Push/Pull을 전수 데이터처럼 과신하는 오류를 경계해야 해요. |
| **ERRC & 전략 캔버스** | **비고객·대체재 공백 발견:** 동종 경쟁자 비교표에서 벗어나 제거·감소·창조 축을 열어줘요. | **근거 없는 "블루오션" 선언:** ERRC 표만 예쁘게 그리고 실제 고객의 불안(Anxiety)이나 물리적 가용성 검증을 건너뛰는 착각. |
| **Geo-Lift / MMM / Growth Loops** | **인과적 순증분 판정:** 상관 귀속과 반사실적 순증분을 갈라 원장의 학습 품질을 지켜요. | **복잡한 계량 모델에 대한 맹신:** 표본이 작은 초기 단계에서 MMM 사후분포만 믿고 현장 정성/소실험을 멈추는 분석 마비. |

---

## 4. `open-onto` 구체적 번역 설계 (`Map → Exploration → Ledger`, `< 20 ms` 로컬 Rust + 선택적 렌즈)

`open-onto`의 핵심 경계 규칙([ADVERSARIAL_AND_BENCHMARK_v1.0_opus56.md](docs/design/ADVERSARIAL_AND_BENCHMARK_v1.0_opus56.md) §2.4 `B1`~`B13`)에 따라, **`onto-core` 안에는 사업·마케팅 전용 단어(`startup`, `revenue`, `customer`, `moat`, `competitor`, `wedge`, `창업`, `매출`, `고객`, `해자`)를 단 1건도 넣지 않아요(`B1`).** 모든 코어 확장은 과학·공학·정책·일상 의사결정에도 동일하게 성립하는 **도메인 중립 그래프·행렬 연산**으로 구현하고, 시장·전략 어휘와 슬롯 안내만 선택적(opt-in) TOML 렌즈([lenses/market.toml](lenses/market.toml), [lenses/strategy.toml](lenses/strategy.toml))에 담아요(`B2`~`B5`).

### 4.1 (a) MECE 트리 공백 점검 & SCQA 프론티어 도시에 포매터

1. **도메인 중립 계층 트리 공백 점검 (`discover.rs`, `0-LLM`, `< 1 ms`):**
   - `model.rs`의 기존 `LinkFamily::PartOf`와 `LinkFamily::IsA`를 따라 부모–자식 방향 유향 그래프를 훑어 세 가지 구조적 신호를 찾아요(비즈니스 용어 0개):
     - **`PartitionGap` (MECE 완결성 공백):** 같은 부모에 매달린 형제 노드들 중, 근거 문장이 0개이거나 `EpistemicTag::Spark` 상태에만 머문 빈 가지가 있을 때 안내(`Finding`).
     - **`MultiParentOverlap` (상호 배타성 겹침):** 하나의 자식 노드가 서로 다른 두 분해 경로에 동시에 속해 이중 계산(double counting) 위험이 있을 때 안내.
     - **`SingleChildBranch` (단일 가지 분해):** 부모에서 자식이 1개만 달려 있어 실질적 분해나 대안 비교가 열리지 않았을 때 "누락된 형제 축이 있는지 확인" 안내.
   - **반감옥(Anti-Cage) 장치:** `causal::report`에서 `cycles`(피드백 순환)가 발견되거나 `ConflictKind::Contradicts`/`Tension` 비율이 높을 때는 억지 MECE 분할을 강요하지 않고, 오히려 **`RIGID_PARTITION_RISK` ("순환·긴장 국면이므로 상호배타 상자 고정보다 인과 루프 보기를 권해요")**를 띄워요.
2. **SCQA 프론티어 도시에 포매터 (`lens.rs::brief` / `zoom.rs`, `0-LLM`, `< 2 ms`):**
   - `zoom::zoom`의 `macro`·`meso`·`micro` JSON([zoom.rs](crates/onto-core/src/zoom.rs)) 또는 `lens::brief`([lens.rs](crates/onto-core/src/lens.rs))에 `--format scqa` 같은 **표시 전용 포매터**(`B5` 준수, 원장 상태 불변)를 둬서 대형 모델에게 넘길 프론티어 브리프를 결정적으로 조립해요:
     - **S (Situation):** `EpistemicTag::Grounded`로 확인되고 활성 충돌이 없는 안정된 주장 상위 $k$개 + 인용 span 출처 수.
     - **C (Complication):** `Contested` 주장, `causal.cycles`(피드백 고리), `horizon.rs`의 2가지 해석 긴장(`Reading A` vs `Reading B`), 최신 `Supersede` 변동 요약.
     - **Q (Question):** 미해결 `SlotRole::Question` 항목과 `score::rank`의 `unknown_criteria`·순위 겹침(`best_rank != worst_rank`) 지점.
     - **A (Answer / Candidate Theses):** 현재 상위 `option` 후보들의 `[best_rank, worst_rank]` 구간과 연결된 `test` 슬롯 반증 조건(모델 제안은 반드시 `[⚡ Spark / Origin::AgentText]` 표식을 유지).

### 4.2 (b) 4대 힘 균형 뷰 (`Promotes` vs `Inhibits`) over `causal.rs`

- `model.rs`에는 이미 `Polarity::Promotes`와 `Polarity::Inhibits`(`model.rs:251-254`)가 있고, [causal.rs](crates/onto-core/src/causal.rs)의 `causal::report(&state)`(`causal.rs:53-91`)는 `LinkFamily::Causes | DependsOn` 경로를 따라 1~2홉 사슬의 부호(`polarity`), 독립 출처 묶음 수(`clusters`), 최약 고리(`bottleneck`), 반대 검색 영수증(`counter_search`), 그리고 2노드 피드백 순환(`cycles`)을 이미 결정적으로 계산해요.
- 여기에 코어를 100% 중립으로 유지한 채 **`ForceBalance` 요약 뷰**(`causal.rs`에 ~25줄 순수 함수 추가, `< 1 ms`)를 얹어요:
  - 임의의 목표 노드(`dst`)로 모이는 사슬을 `Promotes` 묶음과 `Inhibits` 묶음으로 갈라 각각의 `(사슬 수, 독립 출처 묶음 수, bottleneck 최소값, counter_search 완료 비율)`을 나란히 출력해요.
  - 어느 한쪽 부호만 3개 이상 쌓이고 반대 부호(`Inhibits` 또는 `Promotes`) 경로가 0개이며 `counter_search == false`일 때만 비차단 힌트 **`ONE_SIDED_FORCE_MAP`**을 띄워요.
- **렌즈 연결 (`market.toml`):** 사용자는 `observation` / `claim` 슬롯에 `fields = ["force_side", "job_context"]`를 써서 `Promotes`를 JTBD의 **Push + Pull**로, `Inhibits`를 **Anxiety + Habit**으로 기록하고, `causal.cycles`로 **Reforge 성장 루프**(양의 강화 고리)와 **CDJ 충성도·평가 순환**을 한 그래프에서 읽을 수 있어요.

### 4.3 (c) 가치 곡선 / ERRC 비교 행렬 over `score.rs` + 비고객·대체재 탐색 프롬프트

- [score.rs](crates/onto-core/src/score.rs)의 `score::rank`와 `score::rank_with_weights`(`score.rs:106-120`)는 이미 `Item`(`option`)과 `Criterion`(`HigherBetter`, `LowerBetter`, `AtLeast`, `AtMost`)을 받아 결측 셀을 `[0, weight]` 구간으로 다뤄 `[best_rank, worst_rank]`를 계산해요.
- 여기에 코어 중립 **행렬 형태 진단(Profile Diagnostics, `0-LLM`, `< 2 ms`)**을 얹어요:
  - **동질 수렴 경보 (`CriterionParityConvergence`):** 모든 `option`의 특정 `criterion` 정규화 값 범위가 좁은 띠(예: 분산 또는 최대-최소 차 `< 0.1`)에 몰려 변별력이 사라졌을 때 알려 줘요(전략 캔버스의 레드오션 수렴 탐지 + 과잉 충족 `Reduce`/`Eliminate` 후보 신호).
  - **분기 축 탐지 (`DivergentProfile`):** 다른 모든 기준에서는 평균 이하이거나 비어(`not_applicable`) 있지만 특정 1~2개 기준에서만 상한에 닿은 `option`을 별도로 표시해 **비선형 차별 프로필(Value Curve Divergence)**이 묻히지 않게 해요.
  - **ODI형 격차 우선순위 표현:** 기존 `HigherBetter` 기준 외에 렌즈 `criterion` 필드에 `importance`와 `current_satisfaction`을 `Cell` 수치로 넣으면, 코어의 `Formula` 식(`model.rs:293`, `+ - * /` 산술 — 단 `max` 함수가 없으므로 구간 차분 `importance + (importance - satisfaction)` 또는 조건부 선형식)으로 우선순위를 즉시 비교할 수 있어요.
- **비고객·대체 산업 탐색 (`lenses/market.toml` · `lenses/strategy.toml`의 `[propose]`):**
  - `buckets`에 `non_customer`, `substitute_alternative`, `errc_eliminate_reduce`, `errc_raise_create`, `entry_cue_cep`, `horizon_3_option`을 두어, `onto propose`가 기존 경쟁자 내부 비교만 반복하지 않고 **비고객과 다른 업종 대체재**에서 새 `option`과 `criterion`을 끌어오게 해요.

### 4.4 (d) 증분성(Incrementality) vs 단순 귀속(Attribution) 구분 on `Verdict` / `Forecast` 원장

- **저장소 확인 사실:** 현재 [model.rs](crates/onto-core/src/model.rs)에는 별도의 `Wager` 구조체가 없으며, 대신 예측·실험 약속은 **`Forecast`**(`target`, `p`, `horizon`, `falsify_if`, `model.rs:349`)와 **`SlotRole::Test`** 항목(`metric`, `deadline` 등)이 담당하고, 사후 판정은 **`Verdict`**(`target`, `prediction`, `outcome`, `note`, `model.rs:853`)가 담당해요. 그리고 `calib.rs`가 `Forecast`와 `Verdict`를 짝지어 Brier/ECE를 계산해요.
- 따라서 v0.1~v1.0 구조체 동결 원칙을 깨지 않고 인과적 증분성과 단순 상관을 가르려면 세 가지 경량 장치가 맞물려야 해요:
  1. **대조군 기준선 명시 (`test` 슬롯 + `Forecast.falsify_if`):** `lenses/market.toml`의 `test` 슬롯 필드를 `fields = ["metric", "counterfactual_baseline", "control_unit", "deadline"]`로 정의해, 목표 수치만 적는 대신 *"비노출 대조 지역(또는 무작위 홀드아웃) 대비 순증분 기준"*과 *"단순 기저선과 차이가 없을 때 폐기하는 `falsify_if`"*를 적게 해요.
  2. **인과 등급 태깅 (`Verdict.note` 규약 또는 `ItemField`):** `Verdict`를 기록할 때 근거 성격을 `attribution_observational`(단순 라스트 클릭·전후 비교 상관) vs `counterfactual_experiment`(Geo-Lift, 무작위 대조군 A/B, 실험 보정 MMM)로 구분해 적어요.
  3. **결정적 혼란 위험 안내 (`discover.rs`, `0-LLM`, `< 1 ms`):** `LinkFamily::Causes` 주장이 있거나 `Forecast`가 걸린 대상에 대해 `SearchIntent::Counter` 영수증이 없고 `test` 슬롯에 대조군(`control_unit` / `counterfactual_baseline`) 필드가 비어 있으면, 비차단 경고 **`CORRELATIONAL_ATTRIBUTION_RISK`**를 띄워 "이 `Verdict`는 반사실적 증분성이 아니라 상관 귀속에 기댈 위험이 있음"을 알려 줘요.

### 4.5 선택적 렌즈 초안: `lenses/market.toml` & `lenses/strategy.toml`

아래 두 파일은 [model.rs](crates/onto-core/src/model.rs#L634-L760)의 `Lens::parse` 엄격 규칙(`#[serde(deny_unknown_fields)]`, `B3`의 허용된 `[[check]]` 6종만 사용)을 그대로 통과하도록 설계한 초안이에요.

```toml
# lenses/market.toml — 근거 기반 수요·가용성·4힘·ERRC·증분성 탐색 렌즈
name = "market"
title = "Market & Demand Science (CEP, JTBD 4-Forces, ERRC, Incrementality)"
description = "Ehrenberg-Bass 경험 법칙(침투·CEP), JTBD 4대 진전 힘, ERRC 가치 곡선, 인과적 증분성 검증을 연결해요."
slots = ["option", "criterion", "observation", "claim", "question", "test"]
prompt_hint = "이해관계자 속성 대신 구체적 진입 상황(CEP), Push/Pull vs Anxiety/Habit 마찰, 비고객·대체재, 대조군 기반 증분 지표를 뽑아요."
extract_qualifiers = ["unit", "actor", "place", "valid_from"]
blocks = ["summary", "items", "matrix", "known", "contested", "sources"]

[[slot]]
name = "option"
role = "option"
title = "제안·가치 곡선 후보"
fields = ["errc_action", "cep_triggers", "horizon_tier"]

[[slot]]
name = "criterion"
role = "criterion"
title = "평가·가치 곡선 축"
fields = ["importance", "satisfaction", "metric"]

[[slot]]
name = "observation"
role = "observation"
title = "현장 마찰·4힘 관측"
fields = ["force_side", "job_context", "baseline_rate"]

[[slot]]
name = "test"
role = "test"
title = "증분성·반증 실험"
fields = ["metric", "counterfactual_baseline", "control_unit", "deadline"]

[[check]]
code = "slot_filled"
slot = "test"
level = "warn"

[[check]]
code = "min_clusters"
level = "warn"
min = 2

[[check]]
code = "has_counter_search"
level = "warn"

[[check]]
code = "has_forecast"
level = "info"

[[check]]
code = "has_unit"
level = "warn"

[propose]
slots = ["option", "criterion", "question", "test"]
buckets = [
  "non_customer",
  "substitute_alternative",
  "errc_eliminate_reduce",
  "errc_raise_create",
  "cep_entry_point",
  "counterfactual_test"
]
max_candidates = 8
min_buckets = 3
```

```toml
# lenses/strategy.toml — 구조적 분해(SCQA/MECE 공백)·3지평·성장 루프·가설 검증 렌즈
name = "strategy"
title = "Strategy Framing (SCQA, Tree-Gap, Three Horizons, Growth Loops)"
description = "구조적 분해 공백과 SCQA 프론티어 요약, H1/H2/H3 실물옵션 균형, 순환 성장 루프와 반증 조건을 정렬해요."
slots = ["option", "criterion", "claim", "question", "test", "note"]
prompt_hint = "Day-1 가설을 답으로 고정하지 말고 반증 조건과 함께 적고, H1/H2/H3 지평과 강화/균형 피드백 루프를 구분해요."
extract_qualifiers = ["unit", "actor", "place", "valid_from"]
blocks = ["summary", "items", "matrix", "known", "contested", "sources"]

[[slot]]
name = "option"
role = "option"
title = "전략 안·실물옵션"
fields = ["horizon_tier", "sacrifice", "reversibility"]

[[slot]]
name = "test"
role = "test"
title = "빠른 반증 시험"
fields = ["metric", "counterfactual_baseline", "deadline"]

[[check]]
code = "slot_filled"
slot = "test"
level = "warn"

[[check]]
code = "has_counter_search"
level = "warn"

[[check]]
code = "has_forecast"
level = "warn"

[propose]
slots = ["option", "question", "test"]
buckets = [
  "missing_branch",
  "horizon_3_option",
  "growth_loop_bottleneck",
  "inversion",
  "falsification_probe"
]
max_candidates = 8
min_buckets = 3
```

---

## 5. 통합 구현 및 지연 예산 요약표 (`< 20 ms`, `B1` 준수)

| 구성 요소 (1차 문헌) | `open-onto` 매핑 위치 | `B1` 코어 중립성 | LLM 호출 / 지연 예산 | 비구속(Anti-Cage) 장치 |
|---|---|---|---|---|
| **MECE 트리 공백 점검** (Minto 1985/1996) | `discover.rs` (`PartOf` / `IsA` 그래프 `PartitionGap`, `MultiParentOverlap`, `SingleChildBranch`) | 완전 중립 (그래프 가지·근거 개수만 검사) | 0회 / `< 1 ms` | 순환·긴장 국면에서는 `RIGID_PARTITION_RISK`로 억지 분류 경계 |
| **SCQA 프론티어 도시에** (Minto 1985/1996) | `lens.rs::brief` / `zoom.rs` (`--format scqa` 표시 포매터) | 완전 중립 (`Grounded`·`Contested`·`question`·`option` 정렬) | 0회 / `< 2 ms` | `B5` 준수(표시 전용); 미검증 가설에 `[⚡ Spark]` 표식 강제 |
| **JTBD 4힘 균형 & 성장 루프/CDJ** (Moesta 2020; Court 2009; Reforge 2018) | `causal.rs` (`Polarity::Promotes` vs `Inhibits` `ForceBalance` + `cycles`) + `market.toml` | 완전 중립 (부호 균형·출처 묶음·순환만 계산) | 0회 / `< 1 ms` | 비차단 `ONE_SIDED_FORCE_MAP` 힌트만 출력 |
| **가치 곡선 · ERRC · ODI** (Kim & Mauborgne 2005; Ulwick 2005) | `score.rs` (`CriterionParityConvergence` · `DivergentProfile`) + `market.toml` `[propose]` | 완전 중립 (정규화 점수 분포 편차만 검사) | 조회 시 0회 / `< 2 ms` | 낮은 점수 안을 자동 삭제하지 않고 분기 축만 강조 |
| **Ehrenberg-Bass CEP & 3지평** (Sharp 2010; Romaniuk 2023; Baghai 1999) | `lenses/market.toml` · `lenses/strategy.toml` (`ItemField`, `prompt_hint`, `[propose]` 버킷) | 코어 수정 0줄 (`lenses/*.toml` 전담) | `propose` 시 1회 | `B11` 준수(자동 렌즈 전환 금지, 사용자가 선택) |
| **증분성 vs 귀속 `Verdict` 구분** (Vaver & Koehler 2011; Meridian; Robyn) | `test` 슬롯(`control_unit`, `counterfactual_baseline`) + `Forecast`/`Verdict` + `discover.rs` (`CORRELATIONAL_ATTRIBUTION_RISK`) | 완전 중립 (`SearchIntent::Counter`·대조 필드 유무만 확인) | 0회 / `< 1 ms` | 상관 관측치 입력을 막지 않고 위험 표식만 남김 |
| **배제한 것 (컨설팅 관성)** | Day-1 가설 강제 잠금, 사업 금지어 코어 하드코딩, 복잡한 Bayesian MCMC/회귀 엔진 바이너리 내장 | — | — | 확증 편향 차단 및 `< 20 ms` 단일 동기 바이너리 경계 수호 |
