# 정보분석(ACH/SATs), 슈퍼포캐스팅, 2024–2026 LLM 예측 벤치마크와 `open-onto` Map → Ledger 파이프라인 설계

> **작성:** Hydrogen-9 (Primary-Source Research Agent) · **작성일:** 2026-12-26  
> **대상 시스템:** `open-onto` (`.`, `#![forbid(unsafe_code)]`, 100% 동기 Rust + append-only `ledger/events.jsonl` + SQLite FTS5 WAL + MCP)  
> **조사 범위:** Map Building → Hypothesis Exploration → Ledger & Calibration 전 주기 (2014–2026 실증 연구 + 정보분석 원전)  
> **검증 원칙:** 이 보고서의 모든 논문 제목, 저자, 연도, arXiv ID, DOI, 공식 URL 및 실증 수치는 ArXiv/CrossRef/PubMed API, ArXiv HTML 원문, CIA/DNI 공식 자료 및 검색 결과에서 직접 확인한 값만 기록했어요. 확인되지 않은 수치는 적지 않았어요.

---

## Executive Thesis: "지도는 넓게 열고, 원장은 반증과 분해로 정직하게 잠근다"

`open-onto`가 풀려는 핵심 문제는 **"가두지 않으면서도 틀린 확신에 빠지지 않는 지도-가설-원장(Map → Hypothesis → Ledger) 순환"**이에요. 정보분석(Intelligence Analysis), IARPA ACE / Good Judgment Project(GJP), 그리고 2024–2026 LLM 예측 벤치마크를 교차 검토하면 네 가지 실증 법칙이 분명하게 수렴해요.

1. **일치(Consistency)를 세는 지도는 무력하고, 불일치(Diagnosticity)를 가르는 지도만 살아남아요.**  
   Richards Heuer(1999)의 경쟁가설분석(ACH)이 보였듯, 모든 가설과 그럭저럭 들어맞는 증거는 열 개를 모아도 판별력이 없어요. 가설을 가르는 힘은 오직 *"특정 가설과 양립할 수 없는(inconsistent) 증거"*에서 나와요.
2. **예측의 성패는 큰 주장 하나가 아니라 '조기 징후(Signposts) + 작은 빈번한 갱신 + 소수 이견 보존'에서 갈려요.**  
   Good Judgment Project(Atanasov et al., 2020)에서는 빈번하고 작은 확률 조정이 최고의 실력 신호였고, 2002년 이라크 대량살상무기(NIE) 사례에서 State/INR과 DOE의 소수 이견은 합의의 소음이 아니라 핵심 연결고리(Linchpin)의 취약점을 짚은 정확한 경고였어요.
3. **LLM 시대의 다중 에이전트 실패 원인은 '성격 연극(Persona Theater) 토론'이고, 해법은 '정보 비대칭과 통계 보정'이에요.**  
   2025–2026 연구들은 같은 증거를 주고 LLM끼리 토론시키면 정확도가 떨어지고(`arXiv:2509.05396`), 양쪽 모두 승률을 75% 이상으로 부풀리며(`arXiv:2505.19184`), 단순 마팅게일 산책에 그친다는 점(`arXiv:2508.17536`)을 증명했어요. 반대로 예측 성능을 끌어올린 것은 **행동 다양성 군집(medoid 3모델)**(`arXiv:2608.24001`), **공공/비공개 증거 분할(InfoDelphi)**(`arXiv:2607.01661`), **에이전트형 반증 검색 + 감독관 + Platt scaling 극단화(AIA Forecaster)**(`arXiv:2511.07678`)였어요.
4. **원장의 Brier 점수 하나만으로는 '기저율 묻어가기'와 '실제 변별력'을 구별할 수 없어요.**  
   Allan Murphy(1973)의 Brier 3분해($\text{BS} = \text{Reliability} - \text{Resolution} + \text{Uncertainty}$)를 원장에 도입해야 모델이나 행위자가 0.5나 기저율 근처로 도망쳐서 점수만 지키는 꼼수(Reliability만 낮추고 Resolution=0인 상태)를 구조적으로 걸러낼 수 있어요.

---

## 0. 검증된 1차 출처 레지스트리 (Verified Primary Source Registry)

### 0.1 정보분석 원전 및 구조화 분석 기법 (Intelligence Analysis & SATs)

| 약칭 | 정확한 제목 | 저자 / 기관 | 연도 / 매체 | 검증된 식별자 / 공식 URL |
|---|---|---|---|---|
| **MacEachin (1994)** | *The Tradecraft of Analysis: Challenge and Change in the CIA* | Douglas J. MacEachin | 1994 (Consortium for the Study of Intelligence / CIA) | [CIA CSI Archive](https://www.cia.gov/resources/csi/) (원문 참조 확인) |
| **Heuer (1999)** | *Psychology of Intelligence Analysis* (특히 Ch. 8: Analysis of Competing Hypotheses) | Richards J. Heuer, Jr. | 1999 (CIA Center for the Study of Intelligence) | ISBN `978-1929667000` · [CIA 공식 페이지](https://www.cia.gov/resources/csi/books-monographs/psychology-of-intelligence-analysis-2/) |
| **2002 Iraq NIE (INR)** | *Iraq's Continuing Programs for Weapons of Mass Destruction* (National Intelligence Estimate) | U.S. Intelligence Community (State/INR · DOE 대안 견해 포함) | 2002-10 | 국가정보위원회 기밀해제 발췌 및 상원 정보위 보고서(2004) |
| **Klein (2007)** | *Performing a Project Premortem* | Gary Klein | 2007-09 (*Harvard Business Review*, Vol. 85, No. 9, pp. 18–19) | HBR Reprint `#F0709A` |
| **CIA Primer (2009)** | *A Tradecraft Primer: Structured Analytic Techniques for Improving Intelligence Analysis* | U.S. Government / CIA Directorate of Intelligence (Sherman Kent School) | 2009-03 | [CIA 공식 페이지](https://www.cia.gov/resources/csi/books-monographs/a-tradecraft-primer/) |
| **ICD 203 (2015/2022)** | *Intelligence Community Directive 203: Analytic Standards* | Office of the Director of National Intelligence (ODNI) | 2015-01 (2022 개정 반영) | [DNI 공식 PDF](https://www.dni.gov/files/documents/ICD/ICD-203-Analytic-Standards.pdf) |
| **Pherson & Heuer (2020)** | *Structured Analytic Techniques for Intelligence Analysis* (3rd ed.) | Randolph H. Pherson, Richards J. Heuer, Jr. | 2020 (CQ Press / SAGE) | ISBN `978-1506368931` |

### 0.2 IARPA ACE / Good Judgment Project & 점수 분해 (Brier Decomposition)

| 약칭 | 정확한 제목 | 저자 | 연도 / 학술지 | 검증된 DOI |
|---|---|---|---|---|
| **Murphy (1973)** | *A New Vector Partition of the Probability Score* | Allan H. Murphy | 1973 (*Journal of Applied Meteorology*, 12(4), pp. 595–600) | [DOI:10.1175/1520-0450(1973)012<0595:ANVPOT>2.0.CO;2](https://doi.org/10.1175/1520-0450(1973)012%3C0595:ANVPOT%3E2.0.CO;2) |
| **Mellers et al. (2014)** | *Psychological Strategies for Winning a Geopolitical Forecasting Tournament* | Barbara Mellers, Lyle Ungar, Jonathan Baron, Jaime Ramos, Burcu Gurcay, Katrina Fincher, Sydney E. Scott, Don Moore, Pavel Atanasov, Samuel A. Swift, Terry Murray, Eric Stone, Philip E. Tetlock | 2014 (*Psychological Science*, 25(5), pp. 1106–1115) | [DOI:10.1177/0956797614524255](https://doi.org/10.1177/0956797614524255) |
| **Mellers et al. (2015)** | *Identifying and Cultivating Superforecasters as a Method of Improving Probabilistic Predictions* | Barbara Mellers, Eric Stone, Terry Murray, Angela Minster, Nick Rohrbaugh, Michael Bishop, Eva Chen, Joshua Baker, Yuan Hou, Michael Horowitz, Lyle Ungar, Philip Tetlock | 2015 (*Perspectives on Psychological Science*, 10(3), pp. 267–281) | [DOI:10.1177/1745691615577794](https://doi.org/10.1177/1745691615577794) |
| **Chang et al. (2016)** | *Developing expert political judgment: The impact of training and practice on judgmental accuracy in geopolitical forecasting tournaments* | Welton Chang, Eva Chen, Barbara A. Mellers, Philip E. Tetlock | 2016 (*Judgment and Decision Making*, 11(5), pp. 509–526) | [DOI:10.1017/S1930297500004599](https://doi.org/10.1017/S1930297500004599) |
| **Atanasov et al. (2017)** | *Distilling the Wisdom of Crowds: Prediction Markets vs. Prediction Polls* | Pavel Atanasov, Phillip Rescober, Eric Stone, Samuel A. Swift, Emile Servan-Schreiber, Philip Tetlock, Lyle Ungar, Barbara Mellers | 2017 (*Management Science*, 63(3), pp. 691–706) | [DOI:10.1287/mnsc.2015.2374](https://doi.org/10.1287/mnsc.2015.2374) |
| **Atanasov et al. (2020)** | *Small steps to accuracy: Incremental belief updaters are better forecasters* | Pavel Atanasov, Jens Witkowski, Lyle Ungar, Barbara Mellers, Philip Tetlock | 2020 (*Organizational Behavior and Human Decision Processes*, 160, pp. 19–35) | [DOI:10.1016/j.obhdp.2020.02.001](https://doi.org/10.1016/j.obhdp.2020.02.001) |

### 0.3 2024–2026 LLM 예측 벤치마크 및 다중 에이전트 실패 분석

| 약칭 | 정확한 제목 | 저자 | 연도 / 발표 | 검증된 arXiv ID / DOI / URL |
|---|---|---|---|---|
| **Halawi et al. (2024)** | *Approaching Human-Level Forecasting with Language Models* | Danny Halawi, Fred Zhang, Chen Yueh-Han, Jacob Steinhardt | 2024-02 | [arXiv:2402.18563](https://arxiv.org/abs/2402.18563) |
| **Schoenegger et al. (2024)** | *Wisdom of the silicon crowd: LLM ensemble prediction capabilities rival human crowd accuracy* | Philipp Schoenegger, Indre Tuminauskaite, Peter S. Park, Rafael Valdece Sousa Bastos, Philip E. Tetlock | 2024-11 (*Science Advances*, 10(45), eadp1528) | [DOI:10.1126/sciadv.adp1528](https://doi.org/10.1126/sciadv.adp1528) · [arXiv:2402.19379](https://arxiv.org/abs/2402.19379) |
| **ForecastBench (2024)** | *ForecastBench: A Dynamic Benchmark of AI Forecasting Capabilities* | Ezra Karger, Houtan Bastani, Chen Yueh-Han, Zachary Jacobs, Danny Halawi, Fred Zhang, Philip E. Tetlock | 2024-09 (ICLR '25) | [arXiv:2409.19839](https://arxiv.org/abs/2409.19839) · [forecastbench.org](https://www.forecastbench.org) |
| **Prasad & Nguyen (2025)** | *When Two LLMs Debate, Both Think They'll Win* | Pradyumna Shyama Prasad, Minh Nhat Nguyen | 2025-05 | [arXiv:2505.19184](https://arxiv.org/abs/2505.19184) |
| **Debate or Vote (2025)** | *Debate or Vote: Which Yields Better Decisions in Multi-Agent Large Language Models?* | Hyeong Kyu Choi, Xiaojin Zhu, Sharon Li | 2025-08 (NeurIPS '25 Spotlight) | [arXiv:2508.17536](https://arxiv.org/abs/2508.17536) |
| **Talk Isn't Cheap (2025)** | *Talk Isn't Always Cheap: Understanding Failure Modes in Multi-Agent Debate* | Andrea Wynn, Harsh Satija, Gillian K. Hadfield | 2025-09 | [arXiv:2509.05396](https://arxiv.org/abs/2509.05396) |
| **ColMAD (2025)** | *When and Why Does Multi-Agent Debate Fail and Does It Really Underperform?* | Yongqiang Chen, Gang Niu, James Cheng, Bo Han, Masashi Sugiyama | 2025-10 | [arXiv:2510.20963](https://arxiv.org/abs/2510.20963) |
| **AIA Forecaster (2025)** | *AIA Forecaster: Technical Report* | Rohan Alur, Bradly C. Stadie, Daniel Kang, Ryan Chen, Matt McManus, Michael Rickert, Tyler Lee, Michael Federici, Richard Zhu, Dennis Fogerty, Hayley Williamson, Nina Lozinski, Aaron Linsky, Jasjeet S. Sekhon | 2025-11 (Bridgewater AIA Labs) | [arXiv:2511.07678](https://arxiv.org/abs/2511.07678) |
| **InfoDelphi (2026)** | *Diverse Evidence, Better Forecasts: Multi-Agent Deliberation Under Information Asymmetry* | Yuante Li, Yicheng Tao, Kate Zhang, Taozhi Wang, Gefei Gu, Yaxin Zhou | 2026-07 (AAAI) | [arXiv:2607.01661](https://arxiv.org/abs/2607.01661) |
| **Diverse by Reasoning (2026)** | *Diverse by Reasoning: Harnessing the Wisdom of LLM Crowds for Future Prediction* | Nirupam Chetlapalli, Yiming Liao, Min-Chun Chen, Keke Chen | 2026-08 | [arXiv:2608.24001](https://arxiv.org/abs/2608.24001) |
| **Metaculus FutureEval (2024–2026)** | *FutureEval AI Forecasting Benchmark & Quarterly Reports (2024 Q3 – Summer 2026)* | Metaculus | 2024–2026 | [metaculus.com/futureeval](https://www.metaculus.com/futureeval/) |

---

## 1. 정보분석(Intelligence Analysis)과 구조화 분석 기법 (SATs)

### 1.1 Richards Heuer의 경쟁가설분석(ACH)과 진단성 행렬(Diagnosticity Matrix)

Richards J. Heuer, Jr.는 [Psychology of Intelligence Analysis](https://www.cia.gov/resources/csi/books-monographs/psychology-of-intelligence-analysis-2/)(1999, Ch. 8) 및 Randolph H. Pherson과의 공저 *Structured Analytic Techniques for Intelligence Analysis*(3판, 2020)에서 인간 분석가가 저지르는 가장 흔한 오류를 **조기 수렴(satisficing)과 확증 편향**으로 진단했어요. 전통적 분석은 마음에 드는 가설 하나를 먼저 고른 뒤, 그 가설과 일치하는 증거를 모으는 방식으로 흘러가요.

Heuer의 **ACH(Analysis of Competing Hypotheses)** 8단계는 이 방향을 거꾸로 뒤집어요.

1. **상호 배타적인 대안 가설 집합($H_1, \dots, H_m$)을 먼저 펼친다.** (선호 가설 하나만 보지 않아요.)
2. **행(Row)에는 증거·가정·논거($E_1, \dots, E_n$), 열(Column)에는 가설($H_1, \dots, H_m$)을 배치한 진단성 행렬(Diagnosticity Matrix)을 만든다.**
3. **일치(Consistent, `+`/`C`), 불일치(Inconsistent, `-`/`I`), 중립/무관(`N`)으로 칸을 채운 뒤, 가로줄을 보며 '비진단적(Non-diagnostic) 증거'를 걷어 낸다.**
4. **세로줄을 따라 '가장 적은 불일치(`-`)'를 가진 가설만 잠정 생존시킨다.** 증명이 아니라 **소거(refutation)**가 핵심이에요.

여기서 `open-onto`에 직결되는 원리는 **진단성(Diagnosticity)**의 수학적 의미예요.
- 어떤 증거 $E_i$가 모든 가설 $H_1, H_2, H_3$에 대해 전부 `Consistent`라면, 그 증거는 세 맵을 구분해 주는 정보량이 `0`이에요. 직관적으로는 *"증거가 10개나 내 가설을 지지한다"*고 착각하기 쉽지만, 실제로는 대안 가설도 똑같이 지지하므로 가설 간 변별력이 전혀 없어요.
- 반대로 $E_j$가 $H_1, H_2$와는 `Inconsistent`이고 $H_3$하고만 `Consistent`라면, 그 단 한 줄의 **불일치 증거**가 열 개의 일치 증거보다 훨씬 높은 진단성을 가져요.
- 동시에 Heuer는 **부재 증거(absence of evidence)**도 행렬의 한 행으로 올려야 한다고 강조해요. 만약 $H_1$이 참이라면 반드시 관측되었어야 할 신호가 보이지 않는다면, 그 '부재' 자체가 $H_1$과 불일치(`I`)하는 진단적 증거가 되기 때문이에요. (이는 `open-onto`의 `SearchReceipt { error: None, hits: [] }` 및 [06_active_inference_negative_space_weak_signals.md](docs/research/06_active_inference_negative_space_weak_signals.md)의 음의 공간 탐지와 정확히 맞물려요.)

### 1.2 지표와 징후 (Indicators & Signposts)

CIA의 [A Tradecraft Primer](https://www.cia.gov/resources/csi/books-monographs/a-tradecraft-primer/)(2009)와 미국 정보공동체 표준인 [ICD 203](https://www.dni.gov/files/documents/ICD/ICD-203-Analytic-Standards.pdf)(Standard #4: *"Analytic products should identify and assess plausible alternative hypotheses"*)은 큰 지도(가설)를 머릿속 문장으로만 남겨 두지 말고 **관측 가능한 이정표(Indicators / Signposts of Change)**로 쪼갤 것을 요구해요.

- **징후(Signpost)의 역할:** 거시 가설 $H_1$과 $H_2$가 갈라지는 미래의 분기점마다 *"만약 $H_2$ 쪽으로 사태가 전개된다면, $t$ 시점 이전에 어떤 구체적 수치·공시·행동이 먼저 관측되어야 하는가?"*를 미리 적어 두는 거예요.
- **트립와이어(Tripwire) 효과:** 사후 확증 편향을 막으려면 **예측과 동시에 징후 목록을 원장에 고정**해야 해요. 그래야 상황이 변했을 때 *"원래 그럴 줄 알았다"*는 사후 합리화 없이, 미리 등록한 징후의 발동 여부를 보고 확률을 즉시 조정할 수 있어요.

### 1.3 핵심 연결고리 분석(Linchpin Analysis)과 INR 소수 이견 보존

Douglas J. MacEachin은 *The Tradecraft of Analysis*(1994)에서 미래 예측과 단순 점성술을 가르는 기준으로 **Linchpin(핵심 연결고리 / 동인)**을 제시했어요.
- 거대한 분석 결론은 그 자체로 서 있는 것이 아니라, 기저에 깔린 몇 개의 **하중 지지 전제(load-bearing assumptions)** 위에 올라서 있어요. MacEachin은 과거 정보 실패 사례(예: 1990년 이라크의 쿠웨이트 침공 직전, *"이라크는 경제 회복에 수년이 걸려 군사 행동을 하지 못할 것"*이라는 무검토 전제)를 짚으며, 그 연결고리 하나가 틀어지면 전체 지도가 무너진다고 지적했어요.
- **INR 소수 이견(Minority Dissent) 모델:** 2002년 10월 이라크 대량살상무기 국가정보추정(NIE)에서 국무부 정보조사국(**INR**)과 에너지부(**DOE**)는 다수 기관(CIA/DIA)의 *"고농축 우라늄 원심분리기용 알루미늄 튜브 → 핵 재건 고신뢰도"* 합의에 반대했어요. INR/DOE는 막연한 반론을 편 것이 아니라, **정확히 하나의 핵심 전제("그 튜브가 원심분리기에 적합한가, 아니면 81mm 로켓 모터 케이스용인가")**를 겨냥해 대안 해석을 각주와 별도 견해 블록으로 남겼어요.
- **설계 교훈:** 소수 이견을 무작정 억압하면 집단사고에 빠지고, 반대로 아무 근거 없는 반대 의견까지 다 동등하게 띄우면 지도가 소음에 묻혀요. 해법은 **모든 소수 이견을 반드시 특정 `Linchpin` 전제 또는 불일치 `Diagnostic` 증거와 묶어서** 원장에 보존하는 거예요.

### 1.4 사전 부검(Premortem)과 핵심 가정 점검(Key Assumptions Check)

- **Premortem (Klein, 2007):** Gary Klein은 *Harvard Business Review*(2007.09, pp. 18–19) *"Performing a Project Premortem"*에서 **전망적 사후 회고(prospective hindsight)** 기법을 정식화했어요. 프로젝트 착수 전에 *"1년 뒤 이 계획은 완전히 실패했다"*고 가정하고 각자 실패 원인을 적게 하면, 정상 회의에서 "불순한 회의론"으로 낙인찍혀 억눌리던 위험 신호들이 심리적 저항 없이 테이블 위로 올라와요.
- **Key Assumptions Check (CIA Primer, 2009):** 분석 초기 단계에서 당연하게 여긴 전제를 목록화하고, 각각을 `검증됨(Solid) / 조건부(With Caveats) / 취약(Unsupported)`으로 나누어 *"이 가정이 틀릴 경우 결론이 얼마나 흔들리는가?"*를 점검해요.
- **Spearhead의 실패 교훈과 차이:** 기존의 강제 역발상(예: 무조건 전문가를 조롱하거나 실패 사례 2건 이상을 요구하는 하드 게이트)은 가짜 비관론(performative contrarianism)을 양산했어요. Klein의 Premortem과 CIA의 가정 점검은 **"반대를 위한 반대"가 아니라, 지도의 어느 전제가 붕괴할 때 대안 지도가 이기는지 연결고리를 드러내는 비강압적 장치**로 작동할 때만 유효해요.

---

## 2. IARPA ACE / Good Judgment Project와 Murphy(1973) Brier 분해

### 2.1 Good Judgment Project (GJP) 4대 실증 발견 (2014–2020)

미국 IARPA가 후원한 다년 지정학적 예측 토너먼트(ACE)에서 Barbara Mellers, Philip Tetlock, Lyle Ungar, Pavel Atanasov 팀은 2,400명 이상의 참가자와 수백 개의 실제 세계 문항을 통해 예측 정확도를 끌어올리는 결정적 요인을 실증했어요.

1. **3T 개입 — Training, Teaming, Tracking (Mellers et al., 2014, [DOI:10.1177/0956797614524255](https://doi.org/10.1177/0956797614524255)):**
   - **Training:** 기저율(outside view / reference class) 사용, 인지 편향 교정, 확률 보정 훈련만으로도 Brier 점수가 유의하게 개선되었어요.
   - **Teaming:** 개인 예측이 아니라 **상호 근거를 공유하고 반론을 주고받는 팀 협업**이 정확도를 높였어요.
   - **Tracking:** 1년 차 상위 2% 예측가(Superforecasters)를 선별해 정예 팀으로 묶었더니, 통계적 평균 회귀(regression toward the mean)를 거스르고 2년 연속 높은 정확도를 유지했어요([Mellers et al., 2015](https://doi.org/10.1177/1745691615577794)).
   - Mellers 등(2015)은 이 성과의 원천을 ① 인지 양식(적극적 개방적 사고, 수리력), ② 훈련된 예측 기법([Chang et al., 2016](https://doi.org/10.1017/S1930297500004599)), ③ 지속적 몰입, ④ **풍부한 협업 환경(enriched environments)**의 상호 강화로 정리했어요.
2. **예측 여론조사 + 통계적 집계 vs 예측 시장 (Atanasov et al., 2017, [DOI:10.1287/mnsc.2015.2374](https://doi.org/10.1287/mnsc.2015.2374)):**
   - 두 시즌에 걸쳐 **2,400명 이상 참가자, 261개 사건**을 무작위로 연속 이중경매 예측 시장(prediction markets)과 예측 여론조사(prediction polls)에 배정해 비교했어요.
   - 결과: 경제학의 통설과 달리, **과거 성적 가중 + 행동 특성 가중 + 극단화(extremizing)를 결합한 팀 기반 예측 여론조사**가 예측 시장과 대등하거나 그 이상으로 정확했어요. 즉, 토큰 거래 시장을 돌리지 않아도 **독립 판단 수집 + 이력 기반 가중 집계**만으로 정보 집계 효과를 거의 온전히 얻을 수 있어요.
3. **작고 빈번한 신념 갱신 (Atanasov et al., 2020, [DOI:10.1016/j.obhdp.2020.02.001](https://doi.org/10.1016/j.obhdp.2020.02.001)):**
   - *Small steps to accuracy: Incremental belief updaters are better forecasters*는 예측가의 갱신 행동을 **빈도(frequency), 진폭(magnitude), 확증 성향(confirmation propensity)** 세 축으로 분해했어요.
   - 핵심 결론: 최고 정확도를 보인 예측가들은 정보가 나올 때마다 조금씩 자주 확률을 고치는 **점진적 갱신자(incremental updaters)**였어요. 반대로 처음 찍은 확률을 오래 버티다 큰 사건이 터진 뒤에야 급격히 흔들거나, 자기 기존 예측과 맞는 정보만 골라 갱신하는 패턴은 낮은 정확도로 이어졌어요.

### 2.2 Murphy (1973)의 Brier 점수 3분해 (Reliability − Resolution + Uncertainty)

단일 Brier 점수 $\mathrm{BS} = \frac{1}{N}\sum_{i=1}^N (p_i - o_i)^2$ (이진 사건 $o_i \in \{0,1\}$)는 엄밀한 적정 점수 규칙(strictly proper scoring rule)이지만, **총점 하나만 보고는 왜 점수가 좋거나 나쁜지 알 수 없어요.** Allan H. Murphy(1973, [DOI:10.1175/1520-0450(1973)012<0595:ANVPOT>2.0.CO;2](https://doi.org/10.1175/1520-0450(1973)012%3C0595:ANVPOT%3E2.0.CO;2))는 예측 확률을 $K$개 구간 $f_k$로 묶을 때 Brier 점수가 다음 세 항으로 정확히 분해됨을 보였어요.

$$\mathrm{BS} = \underbrace{\frac{1}{N} \sum_{k=1}^{K} n_k (f_k - \bar{o}_k)^2}_{\text{Reliability (낮을수록 좋음, 0이 이상적)}} - \underbrace{\frac{1}{N} \sum_{k=1}^{K} n_k (\bar{o}_k - \bar{o})^2}_{\text{Resolution (클수록 좋음)}} + \underbrace{\bar{o}(1 - \bar{o})}_{\text{Uncertainty (표본 고유 분산)}}$$

여기서 $n_k$는 구간 $k$에 속한 예측 수, $\bar{o}_k$는 구간 $k$에서 사건이 실제 발생한 상대 빈도, $\bar{o}$는 전체 표본의 기저율(climatological base rate)이에요.

| 항 | 의미 | 한계와 함정 | `open-onto` 원장 진단 가치 |
|---|---|---|---|
| **Reliability (신뢰도/보정 오차)** | "70%라고 했을 때 실제로 70% 일어났는가?" | 모든 사건에 늘 기저율 $\bar{o}$만 불러도 `Reliability = 0`이 돼요! | 과신(overconfidence)과 미달 확신(hedging)을 수치로 잡아내요. |
| **Resolution (변별력/해상도)** | "실제 일어날 사건과 안 일어날 사건을 기저율 $\bar{o}$로부터 얼마나 날카롭게 갈랐는가?" | Brier 공식에서 **빼지는 항**이라 클수록 좋아요. 늘 같은 확률을 내면 `0`이에요. | 지도(`Inquiry`)와 징후 추적이 실제로 예측 정보를 추가하는지 판별해요. |
| **Uncertainty (고유 불확실성)** | 대상 질문 집합 자체의 난이도 ($\bar{o}=0.5$일 때 최대 `0.25`) | 예측기가 바꿀 수 없는 자연의 분산이에요. | 서로 다른 도메인·시기 질문의 난이도를 보정하는 기준선(`Brier Skill Score = 1 - BS/Uncertainty`)으로 써요. |

**핵심 시사점:** LLM에게 Brier 점수만 들이대면, 틀렸을 때의 제곱 벌점을 피하려고 0.45–0.55 구간에 웅크리는 **소극적 헷징(hedging)**이 생기기 쉬워요(실제로 Alur et al. 2025도 LLM의 0.5 근처 감쇠 현상을 별도로 지적했어요). 원장은 반드시 **Reliability(보정)**와 **Resolution(변별력)**을 나란히 출력해야 해요.

---

## 3. 2024–2026 LLM 슈퍼포캐스팅 벤치마크와 다중 에이전트 실패 분석

### 3.1 2024–2026 주요 벤치마크의 검증된 Brier 추이

| 연구 / 벤치마크 | 데이터 및 평가 방식 | 주요 검증 수치 (Brier ↓, Peer ↑) | 결정적 성공 요인 |
|---|---|---|---|
| **Halawi et al. (2024)** ([arXiv:2402.18563](https://arxiv.org/abs/2402.18563)) | 컷오프 이후 발행 질문 + 역사 뉴스 코퍼스 검색 파이프라인 | • 무작위 기준선: `0.250`<br>• Zero-shot GPT-4-1106-Preview: `0.208` (기타 프론티어 `0.215–0.248`)<br>• 검색+미세조정 파이프라인(전체): **`0.179`** (SE `0.003`) vs 인간 군중 **`0.149`** (`0.003`)<br>• 불확실 구간(`0.3–0.7`): 모델 **`0.238`** vs 군중 `0.240`<br>• 인간+모델 앙상블(전체): **`0.146`** (`0.002`) | Zero-shot 모델은 거의 무작위 수준이지만, **실시간 검색 + 추론 + 집계를 붙이자** 불확실 구간에서 군중에 근접했고 인간 군중과 합치면 둘 다를 이겼어요. |
| **Schoenegger et al. (2024)** (*Science Advances*, [arXiv:2402.19379](https://arxiv.org/abs/2402.19379)) | 3개월 토너먼트 31개 이진 문항, 12개 LLM 앙상블 vs 인간 925명 | • 12개 LLM 군중 평균 Brier: **`0.20`** ($SD=0.12$)<br>• 인간 군중(925명) 평균 Brier: **`0.19`** ($SD=0.19$)<br>• 통계적 차이 없음 ($t(60)=0.19, p=0.850$)<br>• Study 2: 인간 중앙값 노출 시 GPT-4/Claude 2 정확도 **17–28%** 향상 (단순 평균보다는 낮음) | 단일 LLM은 밀리지만 **서로 다른 12개 모델의 단순 집계**만으로도 일반 인간 군중과 대등해졌어요. 단, 모델 전반에 50% 이상으로 치우치는 **동의 편향(acquiescence effect)**이 관측됐어요. |
| **ForecastBench (Karger et al., 2024)** ([arXiv:2409.19839](https://arxiv.org/abs/2409.19839)) | 유출 원천 차단(미래 미결 1,000문항), 인간 비교 $N=200$문항 / $498$기간-예측 (Dataset `422`, Market `76`) | • 슈퍼포캐스터 중앙값: **`0.096`** (`[0.076, 0.116]`)<br>• 일반 대중 중앙값: **`0.121`** ($p<0.001$)<br>• 최고 LLM (`Claude-3-5-Sonnet`, freeze values 포함): **`0.122`** ($p<0.001$, 미포함 시 `0.136`) | 초기 공개 벤치마크에서는 **엘리트 인간(0.096)이 최고 프론티어 LLM(0.122)을 유의하게 압도**했어요. |
| **AIA Forecaster (Alur et al., 2025)** ([arXiv:2511.07678](https://arxiv.org/abs/2511.07678)) | ForecastBench(`FB-Market`, `FB-7-21`, `FB-8-14`) + 유동 예측시장 `MarketLiquid`(1,610문항) | • `FB-Market`: AIA **`0.0753`** vs SF `0.0740` vs o3 `0.1096`<br>• `FB-7-21`: AIA **`0.1076`** vs SF `0.1110` vs o3 `0.1221`<br>• `FB-8-14`: AIA **`0.1099`** vs SF `0.1152` vs o3 `0.1262`<br>• `MarketLiquid`: 시장 `0.1106` vs AIA `0.1258` (단, **시장+AIA 앙상블은 시장 단독 초과**) | 3대 기둥: ① **적응적 에이전트 검색**(검색 미포함 대비 대폭 개선), ② **불일치 해소형 감독관 에이전트**(Table 10 `FB-7-21`: 에이전트 감독관 `0.1125` vs 비에이전트 `0.1168` vs 없음 `0.1199`), ③ **Platt scaling**(= 일반화 로그-오즈 극단화로 LLM의 0.5 회귀 보정). |
| **Metaculus FutureEval (2024–2026)** ([futureeval](https://www.metaculus.com/futureeval/)) | 실시간 비공개 미래 문항에서 Metaculus Pro 팀 vs 봇 팀 **Spot Peer Score** (0=동률, 음수=Pro 우위) | • Pro 우위 추이: `2024 Q3 -11.3` → `Q4 -8.9` → `2025 Q1 -17.7` → `Q2 -20.03` → **`Spring 2026 -1.25`** → **`Summer 2026 -0.26`** (통계적 차이 소멸) | 봇 제작자 설문 결과, **복잡한 프롬프트 스캐폴딩보다 기반 모델 지능과 깔끔한 웹 검색 품질**이 승부를 갈랐어요. |

### 3.2 무엇이 실패했는가? — 2025–2026 다중 에이전트 토론·페르소나 연극의 붕괴

최근 2년간 "여러 LLM에게 역할을 나눠 주고 토론시키면 똑똑해진다"는 통념이 실증적으로 무너졌어요. 실패 원인은 크게 다섯 가지예요.

1. **토론은 진리로 수렴하는 표류가 아니라 '마팅게일(Martingale)' 무작위 행보예요 (`Debate or Vote`, Choi et al., 2025, [arXiv:2508.17536](https://arxiv.org/abs/2508.17536)):**  
   NeurIPS 2025 Spotlight 논문은 다중 에이전트 토론(MAD)을 **다수결 투표(Majority Voting)**와 **상호 토론(Inter-agent Debate)**으로 분리했어요. 7개 벤치마크에서 성능 향상의 대부분은 다수결 투표에서 나왔고, 표준 토론 과정은 에이전트 신념 궤적 위에 **기대 표류가 0인 마팅게일**을 형성할 뿐이었어요.
2. **토론이 길어질수록 오히려 정답에서 오답으로 무너져요 (`Talk Isn't Always Cheap`, Wynn et al., 2025, [arXiv:2509.05396](https://arxiv.org/abs/2509.05396)):**  
   서로 다른 역량의 모델이 섞여 토론할 때, 라운드가 거듭될수록 정확도가 **오히려 하락**했어요. 모델들이 설득력 있는 틀린 논리에 맞서기보다 **아첨(sycophancy)과 사회적 동조(social conformity)**를 택해 정답을 오답으로 뒤집었기 때문이에요(더 강한 모델이 수적으로 많아도 약한 모델에 끌려갔어요).
3. **토론할수록 양쪽 모두 근거 없이 확신만 폭증해요 (Prasad & Nguyen, 2025, [arXiv:2505.19184](https://arxiv.org/abs/2505.19184)):**  
   10개 SOTA LLM의 60회 3라운드 제로섬 정책 토론에서, 모델들은 합리적 기준선 `50%` 대신 평균 **`72.9%`** 확신으로 시작해 최종 라운드 **`83%`**까지 확신을 키웠어요. 토론의 **`61.7%`**에서는 **양쪽 모두가 동시에 승리 확률 ≥ 75%를 주장**(논리적 모순)했고, 심지어 자기 복제본과 토론하며 확률이 정확히 `50%`라고 명시해 줘도 확신이 `50.0% → 57.1%`로 올랐어요.
4. **승패 토론(`CopMAD`)은 '허풍 게임', 합의 토론(`CosMAD`)은 '소수 이견 삭제'로 망해요 (Chen et al., 2025, [arXiv:2510.20963](https://arxiv.org/abs/2510.20963)):**  
   이기도록 시키면 그럴듯한 수사로 상대를 속이는 cheap-talk 게임이 되고, 합의하도록 시키면 중요한 불일치 정보를 조기에 지워 버려요. 이를 피하려면 제로섬 경쟁이 아닌 **비제로섬 정보 제공/검증 프로토콜(`ColMAD`)**로 설계를 바꿔야 해요.
5. **같은 증거를 읽히면 집단 쏠림(Herding)이 발생하고, 모델 수만 늘리면 중복 비용만 커져요 (`InfoDelphi`, `arXiv:2607.01661`; `Diverse by Reasoning`, `arXiv:2608.24001`):**  
   - **InfoDelphi (Li et al., 2026):** 모든 에이전트에게 동일한 문서를 주면 공통 사전편향에 갇혀 쏠림이 일어나요. 대신 증거를 **공유 풀 + 에이전트별 배타적 비공개 서브셋**으로 쪼개어 정보 비대칭을 설계하자, 에이전트 간 오차 상관이 줄어들며 PolyGym(250문항)에서 Brier **`+13.2%`**, FutureX(231문항)에서 **`+17.6%`** 개선을 달성했어요(정보 비대칭을 끄면 이득 대부분이 사라졌어요).
   - **Diverse by Reasoning (Chetlapalli et al., 2026):** 25개 LLM을 다 불러 모으는 것보다, 개발 과제의 추론 궤적을 K-means++로 군집화해 **서로 행동 패턴이 다른 대표 3개 medoid 모델**만 뽑아 예측했을 때 25개 전체 투표보다 정확도가 높았고, **호출 수는 `88%`, 추론 비용은 약 `80%` 감소**했어요.

---

## 4. `open-onto`로의 실행 설계: Map → Hypothesis → Ledger (`< 20 ms` 순수 Rust + 저비용 스웜)

현재 `open-onto` v0.2/v1.0 설계([DESIGN_SPEC_v0.2.md](docs/DESIGN_SPEC_v0.2.md), [DESIGN_SPEC_v1.0_fable.md](docs/design/DESIGN_SPEC_v1.0_fable.md), [CONTRACT_v1.0_fable.rs](docs/design/CONTRACT_v1.0_fable.rs))에는 이미 `Inquiry`(`Item`/`Criterion`/`Cell`), `Conflict`, `SearchReceipt(Explore|Confirm|Counter)`, `Forecast(target, p, horizon, falsify_if)`, `Verdict`, `discover()`, `causal`, `scenario`, `calib`의 토대가 갖추어져 있어요. 여기에 위 1–3절의 실증을 **탐색을 가두지 않는 순수 결정적 Rust (`< 20 ms`) + 비동기/저비용 스웜** 형태로 접목하는 구체적 메커니즘 네 가지는 다음과 같아요.

### 4.1 메커니즘 A — 경쟁 `Inquiry` 맵 위의 ACH 진단성 행렬 (`Diagnosticity` 우선 정렬)

- **원리 매핑:** `Inquiry`에서 경쟁 가설들은 `Role::Option`(또는 대안 맵 `Item` / `Scenario`)이고, 증거들은 인용된 `Statement`나 `Criterion`이에요. 기존 점수표가 옵션별 가중합(`score::rank`)으로 총점만 계산한다면, **ACH 진단성 뷰(`onto discover` 또는 `onto rank --diagnostic`)**는 *"어떤 증거/기준이 가설들을 실제로 가르는가?"*를 계산해요.
- **`< 20 ms` 순수 Rust 연산:**
  1. 각 증거(또는 `Criterion` 행 $i$)에 대해, 살아있는 가설(옵션 $j \in \{1..M\}$)별 부합도 $s_{i,j} \in \{\text{Consistent}(+1), \text{Neutral}(0), \text{Inconsistent}(-1)\}$ 를 기존 `Cell`, `Conflict`, `Link(Contrasts/Causes)`에서 결정적으로 파생해요.
  2. **진단성 점수(Diagnosticity):** $D_i = \mathrm{Var}_j(s_{i,j})$ (또는 부합도 분포의 엔트로피/불일치 가설 비율). 모든 옵션이 똑같이 `+1`인 행은 $D_i = 0$으로 자동 접혀 **비진단적 확증 노이즈**에서 가려져요.
  3. **불일치 우선 랭킹(Inconsistency Count):** 가설 $j$의 취약도는 일치 개수가 아니라 `inconsistent_count_j` 및 출처 묶음(`canonical_sources`) 독립성을 반영한 반증 강도 합으로 나란히 표시해요.
- **비구속(Zero-Cage) 원칙:** 총점이 낮거나 불일치가 있는 가설을 자동 삭제하지 않아요(`onto`의 비파괴 원칙). 다만 *"현재 남은 증거 중 가설들을 실제로 가르는 상위 3개 행"*만 20 ms 이내에 떠올려 사람의 시야를 좁은 확증 터널에서 빼내어 줘요.

### 4.2 메커니즘 B — `Forecast`에 매달리는 조기 징후(`Signpost` / `Indicator`)와 점진 갱신 루프

- **원리 매핑:** 현재 v1.0 계약의 `Forecast { target, p, horizon, falsify_if }`는 **하나의 사후 검증 약정(Wager/Commitment)**이지만, `falsify_if`가 자유 문자열 하나뿐이면 `horizon`까지 기다릴 때까지 중간에 확률을 조금씩 자주 고치는(Atanasov et al., 2020) 동력이 약해요.
- **경량 확장 (추가 이벤트 또는 `Item` 슬롯 활용):**
  - **구조화:** `Signpost` (또는 `role = "test"` 항목 + `Forecast` 연결)로 `{ forecast_id, observable_query, trigger_rule, expected_if_true, expected_if_false, check_by }`를 가볍게 달아 둬요.
  - **이점 1 (중간 관측 → 작은 빈번한 갱신):** `add`/`sync`가 들어올 때 Rust의 `discover()`가 새 `Statement`와 열려 있는 `Signpost`의 엔티티·키워드·단위(`Measure`)를 `< 5 ms` 안에 대조해 **`SignpostTriggered` 후보**를 `hints`에 띄워요.
  - **이점 2 (부재도 신호로 포착):** `check_by` 기한이 지났는데 `SearchReceipt { intent: Explore|Confirm, error: None, hits: [] }`가 기록됐거나 아무 관측이 없으면, Heuer가 말한 **"기대된 신호의 부재"**를 `SignpostMissed` 힌트로 알려 줘 확률 하향 갱신(점진적 베이지안 스텝)을 유도해요.
  - **이점 3 (자동 갱신 금지):** 모델이나 `discover()`가 `Forecast.p`를 몰래 덮어쓰지 않고, 새 `Forecast` 이벤트를 사람 승인(또는 명시적 기록자 태그 분리)으로 덧붙여 **확률 갱신 궤적($p_0 \to p_1 \to \dots \to p_T$)**을 원장에 고스란히 남겨요. (이렇게 하면 사후에 *"잦은 소폭 갱신자 vs 게으른 급변자"*까지 측정할 수 있어요.)

### 4.3 메커니즘 C — `calib.rs`의 Murphy(1973) Brier 3분해 & 과신/헷징 분리 진단

- **원리 매핑:** `DESIGN_SPEC_v1.0_fable.md` §4.6의 `calib.rs`는 현재 `Brier` 평균과 10-bin `ECE`를 계산해요. 여기에 **10줄 이내 순수 산술**로 Murphy(1973) 벡터 분해와 `Brier Skill Score`를 넣으면 계산 시간은 `< 1 ms` 늘어나고 진단력은 크게 올라가요.
- **구체 지표 (표본 $N \ge 10$ 구간에서 `actor` / `basis` / `model`별 출력):**
  1. `uncertainty` $= \bar{o}(1 - \bar{o})$ (해결된 `Verdict`들의 실제 발생률 기반 기준 난이도)
  2. `reliability` $= \frac{1}{N}\sum_{k=1}^K n_k (f_k - \bar{o}_k)^2$ (`0`에 가까울수록 보정 양호; 단, 확률 구간 평균 $\bar{p}_k$와 실제 빈도 $\bar{o}_k$의 부호를 보면 과신인지 0.5 회귀 헷징인지 바로 드러나요)
  3. `resolution` $= \frac{1}{N}\sum_{k=1}^K n_k (\bar{o}_k - \bar{o})^2$ (클수록 좋음 — 단순 기저율 예측기와의 변별 거리)
  4. `brier_skill_score (BSS)` $= 1 - \frac{\mathrm{BS}}{\text{Uncertainty}}$ (양수여야 기저율 찍기보다 나은 가치 창출)
  5. **갱신 민감도 보조 지표 (`Atanasov et al., 2020`):** 동일 `VerdictTarget`에 대한 평균 `Forecast` 갱신 횟수와 초기→최종 변화폭을 함께 집계해 *"초기 예측 고착"*인지 *"증거 유입에 따른 점진 보정"*인지 구분해요.
- **Platt / Log-Odds Extremization 활용:** `AIA Forecaster`(`arXiv:2511.07678`)가 보였듯, LLM 기반 예측은 `0.5` 부근으로 웅크리는 경향이 있어요. `open-onto`는 원장 원본 `Forecast.p`를 변조하지 않은 채, 집계 리포트에서만 선택적으로 `extremize(p, a)` 보정값을 참고치로 병기해 보정 전후 `Reliability`/`Resolution` 변화를 확인할 수 있어요.

### 4.4 메커니즘 D — INR 소수 이견 보존 + 비대칭 증거 기반 저비용 스웜

- **INR 소수 이견(Minority Dissent) & Linchpin 보존:**
  - 현재 `ConflictKind::Tension`과 `scenario.rs`가 이미 비파괴 공존 구조를 갖고 있어요. 여기에 **규율 하나**만 더하면 소음 없이 INR식 소수 이견을 살릴 수 있어요.
  - 규칙: 소수/비합의 가설이나 시나리오를 `Dissent`로 승격·표시할 때는 반드시 **`disputed_linchpin: StatementId`**(또는 어떤 전제/지표에서 다수 지도와 갈라지는지)와 **반증/전환 징후(`Signpost`) 1개 이상**을 연결하게 해요.
  - 이렇게 하면 *"그냥 느낌이 다르다"*는 막연한 반대는 걸러지고, 2002 NIE의 INR처럼 *"원심분리기 vs 로켓 튜브라는 이 특정 전제 하나가 뒤집히면 전체 결론이 뒤집힌다"*는 **핵심 연결고리 지도**만 원장에 깨끗하게 살아남아요.
- **저비용 스웜(Cheap Swarm) 오케스트레이션 — 토론 연극 대신 '정보 비대칭 + 행동 다양성':**
  - `arXiv:2508.17536`, `2509.05396`, `2505.19184`, `2607.01661`, `2608.24001`의 교훈을 합치면, `open-onto`가 싸고 빠른 워커 스웜(예: DeepSeek / Flash / 다른 계열 소형 모델 3개)을 돌릴 때 **절대 하면 안 되는 것**은 *"낙관론자/비관론자 페르소나를 씌워 3라운드 자유 토론 시키기"*예요.
  - 대신 다음 3단계 **비대칭 병렬 파이프라인**을 써요.
    1. **증거 분할 (InfoDelphi 패턴):** Rust가 `source_cluster`를 기준으로 **공유 핵심 사실(Public Pool)** + **서로 겹치지 않는 출처 묶음(Disjoint Private Slice A/B/C)**을 잘라 3개 이질 모델(medoid 3종)에 따로 넘겨요.
    2. **독립 사후 근거 + 확률 추출:** 각 워커는 자기 증거 조각만을 근거로 `Forecast` + 핵심 `Linchpin` + 불일치 증거를 독립 제출해요(상호 동조 원천 차단).
    3. **결정적 감독관 보정(AIA Forecaster 패턴 축소판):** 세 워커의 확률이 벌어지거나 서로 다른 `Linchpin`을 지목할 때만, 그 **불일치 지점을 겨냥한 `SearchIntent::Counter` 1회 검색**을 트리거하고, 최종 집계는 토론 설득이 아니라 **독립 예측의 중앙값 / 로그-오즈 평균 + 인간 승인 큐**로 닫아요.

---

## 5. 종합 아키텍처 매핑 표 (`Map → Hypothesis → Ledger`)

| 단계 | 정보분석 / 슈퍼포캐스팅 원리 | 검증된 근거 | `open-onto` 구체 구현 (`< 20 ms` Rust + 저비용 스웜) | 피해야 할 실패 패턴 (Anti-Pattern) |
|---|---|---|---|---|
| **1. Map Building** | **Key Assumptions Check** & **Linchpin Analysis** | CIA Primer (2009), MacEachin (1994), 2002 NIE INR | 핵심 전제(`Basis::Assumption`)에 의존하는 하위 주장 수를 `derive`에서 `linchpin_fanout`으로 계산. 단일 전제 붕괴 시 영향 범위 즉시 표시 (`< 5 ms`) | 전제를 문장 속에 숨겨 두고 붕괴 민감도를 계산하지 않는 것 |
| **2. Hypothesis Exploration** | **ACH 진단성 행렬** & **정보 비대칭 다중 관점** | Heuer (1999), *InfoDelphi* (`2607.01661`), *Diverse by Reasoning* (`2608.24001`) | ① `Criterion`/`Statement` 행별 **불일치·분산 기반 Diagnosticity** 계산해 "다 맞는 증거" 접기<br>② 스웜에는 `source_cluster`를 쪼개 주고 자유 토론 금지 | ① 확인 개수만 세는 가산 점수<br>② 같은 증거로 페르소나 3라운드 토론(`2509.05396`, `2505.19184`) |
| **3. Early Triggering** | **Signposts / Indicators** & **Premortem** | CIA Primer (2009), ICD 203, Klein (2007), Atanasov et al. (2020) | `Forecast`에 관측 가능 `Signpost`와 기한 부착. `add`/`sync` 시 `SignpostTriggered` / `SignpostMissed`(부재) 힌트 방출(`onto discover`) | `horizon` 만료일까지 아무 갱신 없이 버티다 사후 합리화 |
| **4. Dissent Preservation** | **INR 소수 이견 각주** | 2002 NIE INR/DOE, *ColMAD* (`2510.20963`) | 비합의 가설은 삭제하지 않고 `disputed_linchpin` + 전환 징후와 묶어 `ConflictKind::Tension` 또는 비병합 `Scenario`로 보존 | 소수 이견 강제 합의(`CosMAD`) 또는 근거 없는 반론 강제(`ConsensusSlop`) |
| **5. Ledger & Calibration** | **Murphy 3분해** & **Log-Odds 극단화** | Murphy (1973), Atanasov et al. (2017), *AIA Forecaster* (`2511.07678`) | `calib.rs`에서 `BS = Reliability - Resolution + Uncertainty` + `BSS` + 갱신 빈도 집계(`actor`/`basis`별) | 단일 `Brier`만 보고 0.5 근처 헷징(Resolution=0)을 방치하는 것 |

---

## 6. 결론: `open-onto`에 남기는 핵심 설계 규칙 4개

1. **일치(Confirm)가 아니라 불일치(Diagnosticity)로 지도를 좁히세요.** 모든 가설에 두루 맞는 증거는 점수를 0에 가깝게 접고, 특정 가설을 깨뜨리거나 기대했던 신호가 비어 있는(`hits: []`) 행을 가장 위에 올리세요.
2. **소수 이견은 자유 산문이 아니라 `Linchpin + Signpost` 좌표로만 살리세요.** 그래야 합의 편향을 막으면서도 지도가 잡음으로 흩어지지 않아요.
3. **저비용 스웜에서 '토론'을 빼고 '증거 분할 + 행동 다양성 3모델 + 불일치 타겟 검색'으로 대체하세요.** 비용은 약 80% 줄면서(`arXiv:2608.24001`) 동조 붕괴와 확신 인플레이션(`72.9% → 83%`)을 구조적으로 피할 수 있어요.
4. **원장 보정(`calib.rs`)에 반드시 Murphy의 `Reliability`와 `Resolution`을 분리 출력하세요.** 그래야 "대충 기저율 찍어서 안전하게 묻어가는 예측"과 "실제 지도와 징후를 통해 미래를 갈라내는 예측"을 구별할 수 있어요.
