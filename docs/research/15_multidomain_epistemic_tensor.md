# `open-onto v2.0` 교차 도메인 범용 고차원 인식론 텐서(Universal Higher-Dimensional Epistemic Tensor) 연구 및 설계 명세

> **문서 번호:** Research Track 15 (`docs\research\15_multidomain_epistemic_tensor.md`)  
> **작성일:** 2026-12-26 · **대상 시스템:** `open-onto v2.0` (`.`, `#![forbid(unsafe_code)]`, 100% 동기 Rust + append-only JSONL 원장 + SQLite FTS5 WAL + 데이터 기반 TOML 렌즈)  
> **핵심 목표:** 주식·거시금융, 지정학·정보분석, 시스템 공학·알고리즘, 생물학·중개의학, 벤처·프로덕트·공모전 전략 5대 분야의 1차 방법론을 통합하되, **코어(`onto-core`)에는 단 하나의 분야 편향도 하드코딩하지 않는 단일 범용 N차원 인식론 텐서 스키마**, **5종 선택형(Opt-In) TOML 렌즈 팩**, 그리고 **Zero-Tool · Spearhead v2.1 · `open-onto v2.0` 3자 대결 6-도메인 클린룸 벤치마크 및 함정 분류표**를 확정한다.  
> **검증 표기:** `[V]` 이번 세션에서 1차 원문·공식 기관·DOI/ISBN/저장소 파일을 직접 확인한 사실 · `[?]` 미확인·추정 항목(본 보고서에서 1차 서지는 전부 `[V]`로 확인된 항목만 채택하고, 미확정 수치는 명시적으로 `[?]` 또는 설계 제안으로 구분함).

---

## Executive Thesis: 왜 `v1.1` 평면 이진 그래프를 넘어 5축 범용 인식론 텐서(`v2.0`)로 진화해야 하는가

현재 `open-onto v1.1`([README.md](README.md), [model.rs](crates/onto-core/src/model.rs), [v11_empirical_benchmark_report.md](docs/benchmarks/v11_empirical_benchmark_report.md))은 도메인 중립 원장, 이중 시간(`knowable_strict/loose`), 4홉 PPR 그래프 검색(`all_gold@5 = 0.800`), 차원 단위 검산(`sim check`), 6축 검증기(`verify.rs`), 그리고 7종의 표현 전용 TOML 렌즈를 갖추고 있다`[V]`.

그러나 5대 전문 도메인(주식·지정학·시스템 공학·생물학/의학·벤처/공모전 전략)의 1차 방법론과 실제 치명적 오류 사례를 해부하면, **이진 엣지(`src -> dst`) + 평면 출처 신뢰 + 단일 세계 스코어링**만으로는 구조적으로 포착할 수 없는 5개의 직교 결손(Orthogonal Blind Spots)이 모든 분야에서 정확히 동형(isomorphic)으로 나타난다:

1. **축 1 · 스케일/추상화 계층 결손($\mathcal{S}$, Scale):** 분자/바이오마커 대리 지표(`PVC 억제`)를 임상 사망률(`OS`)로 비약하거나(CAST 임상 재앙), 연결 매출로 사업부별 ROIC 분산을 가리거나(ASC 280), 단일 노드 p50으로 100-노드 팬아웃 p99.9 꼬리 지연을 숨기는 **스케일 도약 오류(Scale-Jump Fallacy)**를 평면 `PartOf` 엣지만으로는 차단할 수 없다.
2. **축 2 · 시간/지연/감쇠 역학 결손($\mathcal{L}$, Time/Lag):** `v1.1`의 `valid_from/to`와 `knowable_at`은 사후 편향(hindsight leak)을 막지만, **인과 지연 구간(`[lag_lo, lag_hi]`)**, **제약의 시효 만료(예: 3년 내 단가 급락으로 죽은 관성 `zombie_3yr`, 부외 리스 만기벽, 임상 추적 기간 미달)**, **조기 징후 선행 시간(Signpost lead time)**을 모델링하지 못한다.
3. **축 3 · 메커니즘/고차 하이퍼엣지 결손($\mathcal{M}$, Mechanism/Hyperedge-Order):** 현실의 병목과 안전장치는 1:1 쌍별 링크가 아니다. 결함 트리(FTA)의 `AND/OR/k-of-N` 최소 컷셋, Roofline의 `min(Peak, BW × AI)` 천장 전환, USL의 비선형 일관성 붕괴($\beta N(N-1)$), 생물학의 효과 수정/충돌변수(Collider) DAG, 그리고 **"마찰 $F$를 유발하는 동시에 사기/배상 위험 $R$을 방어하는" 체스터턴의 울타리(Dual-Function Barrier)**는 모두 **차수 $\ge 2$의 타입 지정 유향 하이퍼엣지(Typed Higher-Order Directed Hyperedge)**를 요구한다.
4. **축 4 · 인식론적·유인 프레임 결손($\mathcal{E}$, Epistemic/Incentive Frame):** `v1.1`은 출처 중복(`SameCluster`)과 `AgentText` 자가인증은 막지만, **이해상충이 걸린 인수 주관 증권사 리포트(Michaely & Womack, 1999)**, **출판 편향·선택 보고된 제약 임상(Turner et al., 2008)**, **적대적 기만/거울 비추기(Heuer, 1999)**, **인위적 마이크로벤치마크 체리피킹**, **기성 강자의 자기잠식 저항(Counter-Positioning)**을 중립 1차 측정치(`SEC 10-K 각주`, `사전등록 프로토콜`, `운영 p99.9 텔레메트리`)와 구조적으로 분리하지 못한다.
5. **축 5 · 반사실/레짐 공간 결손($\mathcal{R}$, Counterfactual/Regime):** Judea Pearl(2009)의 인과 사다리 1층(관측 상관 `R1`)을 2층(개입 `do(X)`, `R2`)·3층(반사실 `Y_x`, `R3`)으로 무단 승격하는 오류, Heuer(1999)의 **불일치 기반 진단성 행렬(ACH)** 부재, 시장 주가에 내재된 컨센서스 레짐(Mauboussin)과 변종 인식(Steinhardt)의 분기, 정상 부하 vs 장애/폭주 레짐 전환을 하나의 표에 섞어 버린다.

**`open-onto v2.0`의 해법은 단순하고 냉철하다:**
- `onto-core`에 **5개 직교 축의 희소(Sparse)·선택적(Optional)·하위 호환(Additive `LEDGER_VERSION = 3`) 텐서 원시 타입**만 추가한다. 일상 질문(`explore.toml`)은 텐서 좌표를 0개 써도 `v1.1`과 동일하게 `< 20 ms`로 가볍게 작동한다.
- 코어에는 `"ROIC"`, `"ASC 842"`, `"ACH"`, `"Roofline"`, `"Bradford Hill"`, `"Chesterton"`, `"Day-1 Wedge"` 같은 **분야 어휘를 단 한 글자도 넣지 않는다.**
- 5대 분야의 정교한 전문 방법론과 `Spearhead v2.1`의 모든 날카로운 메커니즘(미시 마찰·체스터턴·시체 부검·다중 홉 병목·Day-1 무임승차 웨지 ↔ 10x 독점·역포지셔닝·페르미·7일 단두대 실험)은 **5개의 선택형 TOML 렌즈 팩(`finance.toml`, `geopolitics.toml`, `engineering.toml`, `biology.toml`, `strategy.toml`)**으로 100% 선언적으로 투영하고, 필요 시 조합(`--lens strategy+finance+engineering`)한다.

---

## 0. 검증된 1차 원전 레지스트리 (Verified Primary Source Registry)

모든 서지·DOI·ISBN·공식 URL은 본 세션에서 `search_web` 또는 저장소 파일 직접 열람으로 검증(`V`)했다.

### 0.1 도메인 1: 주식·증권 리서치 및 거시 밸류에이션 (Equities & Securities)

| 약칭 | 정확한 원제목 | 저자 / 기관 | 연도 / 매체 | 검증된 식별자 / 공식 URL | 상태 |
|---|---|---|---|---|---|
| **Rappaport & Mauboussin (2021)** | *Expectations Investing: Reading Stock Prices for Better Returns* (Revised & Updated Ed.) | Michael J. Mauboussin, Alfred Rappaport | 2021 (orig. 2001), Columbia University Press / CBS Publishing | ISBN-13: `978-0231203043` (HC), `978-0231206396` (PB), `978-0231554848` (eBook) | `[V]` |
| **Mauboussin et al. (2016)** | *The Base Rate Book: Integrating the Past to Better Anticipate the Future* | Michael J. Mauboussin, Dan Callahan, Darius Majd | 2016-09-26, Credit Suisse Global Financial Strategies | 기관 리서치 백서(PDF, 비-ISBN); Counterpoint Global 계보 | `[V]` |
| **Mauboussin & Callahan (2013/2024)** | *Measuring the Moat: Assessing the Magnitude and Sustainability of Value Creation* | Michael J. Mauboussin, Dan Callahan | 2013 (Credit Suisse) / Morgan Stanley Counterpoint Global 개정판 | Counterpoint Global / *Consilient Observer* 시리즈 | `[V]` |
| **Mauboussin & Callahan (2022)** | *Return on Invested Capital: How to Calculate ROIC and Handle Common Issues* | Michael J. Mauboussin, Dan Callahan | 2022-10-06, Morgan Stanley Investment Management (*Counterpoint Global Insights / Consilient Observer*) | [Morgan Stanley Insights](https://www.morganstanley.com/im/publication/insights/articles/article_returnoninvestedcapital) | `[V]` |
| **Steinhardt (2001)** | *No Bull: My Life In and Out of Markets* (Variant Perception 정식화) | Michael Steinhardt | 2001, John Wiley & Sons | ISBN-13: `978-0471181521` (`0471181528`) | `[V]` |
| **Michaely & Womack (1999)** | *Conflict of Interest and the Credibility of Underwriter Analyst Recommendations* | Roni Michaely, Kent L. Womack | 1999, *The Review of Financial Studies*, 12(4), pp. 653–686 | [DOI: 10.1093/rfs/12.4.653](https://doi.org/10.1093/rfs/12.4.653) | `[V]` |
| **SEC Global Settlement (2003 / 2025)** | *Global Research Analyst Settlement* (2003) → FINRA Rule 2241 원칙 기반 전환 (2025-12 종료) | U.S. SEC / NASD / NYSE / FINRA | 2003-04 (2025-12 잔여 법원명령 종료) | SEC 집행 합의 및 FINRA Rule 2241 규제 체계 | `[V]` |
| **SEC Reg S-K Item 303** | *Management's Discussion and Analysis of Financial Condition and Results of Operations (MD&A)* | U.S. SEC (eCFR Title 17) | 현행 17 CFR § 229.303 | `17 CFR § 229.303` (`ecfr.gov`) | `[V]` |
| **FASB ASC 842 (ASU 2016-02)** | *Leases (Topic 842)* — 부외 운용리스의 대차대조표(ROU 자산·리스부채) 인식 기준 | Financial Accounting Standards Board (FASB) | 2016 (발효 후 현행) | [FASB](https://www.fasb.org) · ASU 2016-02 / Topic 842 | `[V]` |
| **FASB ASU 2023-07 (Topic 280)** | *Segment Reporting (Topic 280): Improvements to Reportable Segment Disclosures* | Financial Accounting Standards Board (FASB) | 2023-11 | [FASB](https://www.fasb.org) · ASU 2023-07 (주요 사업부 비용·CODM 공시 의무) | `[V]` |

### 0.2 도메인 2: 지정학·정보분석 및 예측 과학 (Geopolitics & Intelligence)

| 약칭 | 정확한 원제목 | 저자 / 기관 | 연도 / 매체 | 검증된 식별자 / 공식 URL | 상태 |
|---|---|---|---|---|---|
| **Heuer (1999)** | *Psychology of Intelligence Analysis* (Ch. 8: Analysis of Competing Hypotheses) | Richards J. Heuer, Jr. | 1999, CIA Center for the Study of Intelligence | ISBN `978-1929667000` · [CIA CSI](https://www.cia.gov/resources/csi/books-monographs/psychology-of-intelligence-analysis-2/) | `[V]` |
| **CIA Primer (2009)** | *A Tradecraft Primer: Structured Analytic Techniques for Improving Intelligence Analysis* | U.S. Government / CIA Directorate of Intelligence | 2009-03 | [CIA Official PDF](https://www.cia.gov/static/955180a45afe3f5013772c313b16face/Tradecraft-Primer-apr09.pdf) | `[V]` |
| **Pherson & Heuer (2020)** | *Structured Analytic Techniques for Intelligence Analysis* (3rd ed., 66개 기법; Key Assumptions, ACH, Indicators, Cone of Plausibility, Red Hat Analysis) | Randolph H. Pherson, Richards J. Heuer, Jr. | 2020-05, CQ Press / SAGE | ISBN-13: `978-1506368931` (`150636893X`) | `[V]` |
| **Taylor (1988/1993)** | *Alternative World Scenarios for Strategic Planning* (Cone of Plausibility 원전) | Charles W. Taylor | 1988 (1993 확장판), Strategic Studies Institute, U.S. Army War College | U.S. Army War College SSI Monograph | `[V]` |
| **ODNI ICD 203 (2015/2022)** | *Intelligence Community Directive 203: Analytic Standards* | Office of the Director of National Intelligence | 2015-01 (2022 개정) | [DNI Official PDF](https://www.dni.gov/files/documents/ICD/ICD-203-Analytic-Standards.pdf) | `[V]` |
| **Tetlock & Gardner (2015)** | *Superforecasting: The Art and Science of Prediction* | Philip E. Tetlock, Dan Gardner | 2015, Crown Publishing Group | ISBN-13: `978-0804136693` (`0804136696`) | `[V]` |
| **Mellers et al. (2014)** | *Psychological Strategies for Winning a Geopolitical Forecasting Tournament* | Barbara Mellers, Lyle Ungar, Philip E. Tetlock et al. | 2014, *Psychological Science*, 25(5), pp. 1106–1115 | [DOI: 10.1177/0956797614524255](https://doi.org/10.1177/0956797614524255) | `[V]` |
| **Atanasov et al. (2020)** | *Small steps to accuracy: Incremental belief updaters are better forecasters* | Pavel Atanasov, Jens Witkowski, Lyle Ungar, Barbara Mellers, Philip Tetlock | 2020, *OBHDP*, 160, pp. 19–35 | [DOI: 10.1016/j.obhdp.2020.02.001](https://doi.org/10.1016/j.obhdp.2020.02.001) | `[V]` |
| **Murphy (1973)** | *A New Vector Partition of the Probability Score* (Brier 3분해) | Allan H. Murphy | 1973, *J. Appl. Meteorol.*, 12(4), pp. 595–600 | [DOI: 10.1175/1520-0450(1973)012<0595:ANVPOT>2.0.CO;2](https://doi.org/10.1175/1520-0450(1973)012%3C0595:ANVPOT%3E2.0.CO;2) | `[V]` |

### 0.3 도메인 3: 시스템 공학·성능 모델링 및 신뢰성 (Systems Engineering & Algorithms)

| 약칭 | 정확한 원제목 | 저자 / 기관 | 연도 / 매체 | 검증된 식별자 / 공식 URL | 상태 |
|---|---|---|---|---|---|
| **Williams et al. (2009)** | *Roofline: An Insightful Visual Performance Model for Multicore Architectures* | Samuel W. Williams, Andrew Waterman, David A. Patterson | 2009-04, *Communications of the ACM*, 52(4), pp. 65–76 | [DOI: 10.1145/1498765.1498785](https://doi.org/10.1145/1498765.1498785) | `[V]` |
| **Little (1961)** | *A Proof for the Queuing Formula: $L = \lambda W$* | John D. C. Little | 1961-06, *Operations Research*, 9(3), pp. 383–387 | [DOI: 10.1287/opre.9.3.383](https://doi.org/10.1287/opre.9.3.383) | `[V]` |
| **Amdahl (1967)** | *Validity of the Single Processor Approach to Achieving Large Scale Computing Capabilities* | Gene M. Amdahl | 1967-04, *AFIPS Conf. Proc.*, Vol. 30, pp. 483–485 | [DOI: 10.1145/1465482.1465560](https://doi.org/10.1145/1465482.1465560) | `[V]` |
| **Gunther (2007)** | *Guerrilla Capacity Planning: A Tactical Approach to Planning for Highly Scalable Applications and Services* (Universal Scalability Law) | Neil J. Gunther | 2007, Springer | ISBN-13: `978-3-540-26138-4` · [DOI: 10.1007/978-3-540-31339-7](https://doi.org/10.1007/978-3-540-31339-7) | `[V]` |
| **Dean & Barroso (2013)** | *The Tail at Scale* | Jeffrey Dean, Luiz André Barroso | 2013-02, *Communications of the ACM*, 56(2), pp. 74–80 | [DOI: 10.1145/2408776.2408794](https://doi.org/10.1145/2408776.2408794) | `[V]` |
| **NRC NUREG-0492 (1981)** | *Fault Tree Handbook* | W. E. Vesely, F. F. Goldberg, N. H. Roberts, D. F. Haasl | 1981-01, U.S. Nuclear Regulatory Commission | [NRC Official PDF (ML100780465)](https://www.nrc.gov/docs/ML1007/ML100780465.pdf) | `[V]` |
| **NASA FTA (2002)** | *Fault Tree Handbook with Aerospace Applications* (Ver. 1.1) | Michael Stamatelatos, William Vesely et al. | 2002-08, NASA Office of Safety and Mission Assurance | NASA ID `20020069123` (`NASA/SP-2002-0522` 계보) | `[V]` |
| **IEC 60812 / MIL-STD-1629A** | *Failure modes and effects analysis (FMEA and FMECA)* | IEC / U.S. DoD | 1980 (MIL-STD-1629A) / 2018 (IEC 60812:2018) | IEC 60812:2018 국제 표준 / MIL-STD-1629A | `[V]` |

### 0.4 도메인 4: 생물학·중개의학 및 인과 추론 (Biology & Translational Medicine)

| 약칭 | 정확한 원제목 | 저자 / 기관 | 연도 / 매체 | 검증된 식별자 / 공식 URL | 상태 |
|---|---|---|---|---|---|
| **Bradford Hill (1965)** | *The Environment and Disease: Association or Causation?* | Sir Austin Bradford Hill | 1965-05, *Proc. R. Soc. Med.*, 58(5), pp. 295–300 | [DOI: 10.1177/003591576505800503](https://doi.org/10.1177/003591576505800503) · [PMC1898525](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC1898525/) | `[V]` |
| **Kitano (2002)** | *Systems Biology: A Brief Overview* | Hiroaki Kitano | 2002-03, *Science*, 295(5560), pp. 1662–1664 | [DOI: 10.1126/science.1069492](https://doi.org/10.1126/science.1069492) | `[V]` |
| **Noble (2012)** | *A theory of biological relativity: no privileged level of causation* | Denis Noble | 2012-02, *Interface Focus*, 2(1), pp. 55–64 | [DOI: 10.1098/rsfs.2011.0067](https://doi.org/10.1098/rsfs.2011.0067) | `[V]` |
| **Echt et al. / CAST (1991)** | *Mortality and Morbidity in Patients Receiving Encainide, Flecainide, or Placebo: The Cardiac Arrhythmia Suppression Trial* | Debra S. Echt et al. (CAST Investigators) | 1991-03, *NEJM*, 324(12), pp. 781–788 | [DOI: 10.1056/NEJM199103213241201](https://doi.org/10.1056/NEJM199103213241201) | `[V]` |
| **Fleming & DeMets (1996)** | *Surrogate End Points in Clinical Trials: Are We Being Misled?* | Thomas R. Fleming, David L. DeMets | 1996-10, *Annals of Internal Medicine*, 125(7), pp. 605–613 | [DOI: 10.7326/0003-4819-125-7-199610010-00011](https://doi.org/10.7326/0003-4819-125-7-199610010-00011) · PMID `8815760` | `[V]` |
| **FDA-NIH BEST / Cures Act** | *BEST (Biomarkers, EndpointS, and other Tools) Resource* & *Table of Surrogate Endpoints* | FDA-NIH Biomarker Working Group / U.S. FDA | 2016–현행 (21st Century Cures Act §3011) | NCBI Bookshelf `NBK326791` · `fda.gov` Surrogate Endpoint Table | `[V]` |
| **Ioannidis (2005)** | *Why Most Published Research Findings Are False* | John P. A. Ioannidis | 2005-08, *PLOS Medicine*, 2(8), e124 | [DOI: 10.1371/journal.pmed.0020124](https://doi.org/10.1371/journal.pmed.0020124) | `[V]` |
| **Egger et al. (1997)** | *Bias in meta-analysis detected by a simple, graphical test* | Matthias Egger, George Davey Smith, Martin Schneider, Christoph Minder | 1997-09, *BMJ*, 315(7109), pp. 629–634 | [DOI: 10.1136/bmj.315.7109.629](https://doi.org/10.1136/bmj.315.7109.629) | `[V]` |
| **Turner et al. (2008)** | *Selective Publication of Antidepressant Trials and Its Influence on Apparent Efficacy* | Erick H. Turner, Annette M. Matthews, Eftihia Linardatos, Robert A. Tell, Robert Rosenthal | 2008-01, *NEJM*, 358(3), pp. 252–260 | [DOI: 10.1056/NEJMsa065779](https://doi.org/10.1056/NEJMsa065779) | `[V]` |
| **Sun et al. (2014)** | *How to Use a Subgroup Analysis: Users' Guide to the Medical Literature* | Xin Sun, John P. A. Ioannidis, Thomas Agoritsas, Ana C. Alba, Gordon Guyatt | 2014-01, *JAMA*, 311(4), pp. 405–411 | [DOI: 10.1001/jama.2013.285063](https://doi.org/10.1001/jama.2013.285063) | `[V]` |
| **Schandelmaier et al. (2020)** | *Development of the Instrument to assess the Credibility of Effect Modification Analyses (ICEMAN)* | Stefan Schandelmaier et al. | 2020-08, *CMAJ*, 192(32), E901–E906 | [DOI: 10.1503/cmaj.200077](https://doi.org/10.1503/cmaj.200077) | `[V]` |
| **Hernán & Robins (2020/2024)** | *Causal Inference: What If* | Miguel A. Hernán, James M. Robins | 2020–2024, Chapman & Hall/CRC | [miguelhernan.org/whatifbook](https://miguelhernan.org/whatifbook) | `[V]` |
| **Pearl (2009)** | *Causality: Models, Reasoning, and Inference* (2nd ed.) | Judea Pearl | 2009, Cambridge University Press | ISBN-13: `978-0521895606` · [DOI: 10.1017/CBO9780511803161](https://doi.org/10.1017/CBO9780511803161) | `[V]` |

### 0.5 도메인 5: 벤처·프로덕트·공모전 전략 (Venture, Product & Contest Strategy)

| 약칭 | 정확한 원제목 | 저자 / 기관 | 연도 / 매체 | 검증된 식별자 / 공식 URL | 상태 |
|---|---|---|---|---|---|
| **Chesterton (1929)** | *The Thing*, Ch. 4: *"The Drift from Domesticity"* (Chesterton's Fence 원전) | G. K. Chesterton | 1929, Sheed & Ward | 고전 단행본(ISBN 이전) | `[V]` |
| **Thiel & Masters (2014)** | *Zero to One: Notes on Startups, or How to Build the Future* | Peter Thiel, Blake Masters | 2014, Crown Business | ISBN-13: `978-0804139298` | `[V]` |
| **Helmer (2016)** | *7 Powers: The Foundations of Business Strategy* (Counter-Positioning 원전) | Hamilton Helmer | 2016, Deep Strategy | ISBN-13: `978-0998116310` (`0998116319`) | `[V]` |
| **Spearhead v2.1 (2026)** | *Spearhead v2.1 — 온톨로지 × 다중 홉 병목 체인 × 제1원리 브리지 기획 엔진* | 로컬 워크스페이스 정본 | 2026 | [SKILL.md](<local-artifact>) | `[V]` |
| **Track 12 전략/마케팅 원전** | Minto(1985/1996), Baghai et al.(1999 Three Horizons), Sharp(2010), Christensen et al.(2016 JTBD), Moesta & Engle(2020 4 Forces), Kim & Mauborgne(2005 ERRC) | Track 12 검증 승계 | 1985–2023 | [12_mckinsey_strategy_marketing_science_map_to_ledger.md](docs/research/12_mckinsey_strategy_marketing_science_map_to_ledger.md) | `[V]` |

---

## 1. 5대 전문 도메인 1차 방법론 심층 해부와 공통 구조 추출

각 분야의 최정상 방법론을 단순 나열하지 않고, **(a) 핵심 추론 원리**, **(b) 전형적인 실패 함정**, **(c) 도메인 중립 텐서 요구사항**으로 분해한다.

### 1.1 주식·증권 리서치 (Equities & Securities Research)

1. **Expectations Investing & 역산 DCF (Rappaport & Mauboussin, 2021):** 미래 현금흐름을 맨땅에서 추측하는 대신, **현재 주가(알려진 값)를 역산하여 시장 컨센서스가 암묵적으로 가격에 반영한 매출 성장률·영업이익률·자본투하율·가치 지속 기간(CAP)**을 먼저 추출한다. 이 "시장 내재 기대치(Market-Implied Expectations)"가 기준선(`ConsensusPrior`)이 된다.
2. **기저율(Outside View)과 ROIC / 가치 포획 스택 (Mauboussin et al., 2016; 2022; 2013):**
   - *Base Rate Book:* 개별 기업의 장밋빛 서사(Inside View)를 과거 수천 개 기업의 매출 성장·마진 회귀·ROIC 지속성 분포(Outside View)에 대조해 평균 회귀 속도와 극단치 확률을 교정한다.
   - *ROIC & Value-Capture Stack:* $\text{ROIC} = \text{NOPAT} / \text{Invested Capital}$을 단순 회계 수치가 아니라 **무형자산 자산화 조정(R&D·SG&A)**과 **산업 가치사슬 스택(예: 파운드리/장비 → 칩 설계 → 클라우드 하이퍼스케일러 → 응용 SaaS)** 단위로 분해하여, *"투하 자본은 누가 대고 초과 이윤($\text{ROIC} > \text{WACC}$)은 어느 층이 흡수하는가"*를 추적한다.
3. **변종 인식 (Variant Perception — Steinhardt, 2001):** 단순 낙관/비관이 아니라 **"시장 컨센서스와 유의미하게 다르면서 1차 근거로 입증 가능한 핵심 가설의 분기점"**이다. 컨센서스와 똑같은 말을 하면서 매수를 외치면 이미 주가에 반영되어 알파가 0이다.
4. **셀사이드 이해상충 vs 1차 공시 각주 감사 (Michaely & Womack, 1999; SEC Reg S-K Item 303; FASB ASC 842 & ASU 2023-07):**
   - Michaely & Womack(1999)은 IPO 주관 증권사 애널리스트의 추천이 비주관 애널리스트 대비 체계적 낙관 편향과 사후 저성과를 보임을 실증했다`[V]`. (2003년 SEC Global Research Analyst Settlement가 중국 만리장성을 세웠고, 2025년 12월 FINRA Rule 2241 원칙 기반 체계로 이관되었으나 여전히 기업 접근권·중개 수수료·발행사 유인 구조가 남는다`[V]`.)
   - **치명적 회계 함정:** ① **부외 리스 및 미개시 리스 약정(ASC 842 / 10-K 각주):** 대차대조표 본문에는 아직 잡히지 않았지만 각주에 숨어 있는 미개시 데이터센터 리스 약정(예: `Econ-2`의 `\$815B` 사례`[V]`), ② **사업부 합산 은폐(ASC 280 / ASU 2023-07):** 고성장·고마진 사업부와 적자·저ROIC 사업부를 한 세그먼트에 묶어 단위 경제 악화를 가리는 함정, ③ **감가상각 내용연수 연장·Non-GAAP SBC 배제·RPO(잔여이행의무) vs 현금흐름 시차**.
- **텐서 요구사항:** `Scale`(연결 ↔ 사업부 ↔ 단위경제 ↔ 가치사슬 층) × `Lag`(감가상각·리스 만기·RPO 전환 시차) × `Mechanism`(가치사슬 마진 흡수 하이퍼엣지) × `EpistemicFrame`(10-K 감사 각주 vs 셀사이드/경영진 Non-GAAP vs 시장 컨센서스) × `Regime`(주가 내재 레짐 vs 변종 시나리오).

### 1.2 지정학·정보분석 (Geopolitics & Intelligence Analysis)

1. **핵심 가정 점검(Key Assumptions Check)과 경쟁가설분석(ACH) (Heuer, 1999; CIA Primer, 2009; Pherson & Heuer, 2020):**
   - 분석 실패의 주범은 정보 부족이 아니라 **조기 수렴(Satisficing)과 확증 편향**이다. ACH는 가설 $H_1 \dots H_m$과 증거 $E_1 \dots E_n$을 행렬로 펼친 뒤, 일치(`+`) 개수가 아니라 **불일치(`-`) 개수와 진단성(Diagnosticity)**으로 가설을 소거한다. 모든 가설과 일치하는 증거는 진단성 0으로 폐기하며, **기대됐으나 관측되지 않은 부재 증거(Absent Expected)**도 행렬 행으로 올린다.
2. **조기 징후(Indicators / Signposts)와 개연성 원뿔(Cone of Plausibility) (Taylor, 1988; CIA Primer, 2009; ICD 203):**
   - Charles Taylor(1988)의 개연성 원뿔은 현재에서 미래로 갈수록 불확실성이 원뿔 모양으로 벌어짐을 명시하고, 단일 기준선(Baseline)이 아니라 **분기 레짐(Plausible Worlds)**과 각 분기를 조기에 식별하는 **선행 징후(Signposts + Lead Time)**를 사전에 원장에 잠근다.
3. **레드햇 분석(Red Hat Analysis)과 적대자 유인 모델링 (Pherson & Heuer, 2020):**
   - **거울 비추기(Mirror-Imaging — *"상대도 우리처럼 합리적 비용-편익 계산을 할 것"*)**를 깨기 위해, 상대 행위자의 국내 정치 생존 제약·교리·체면·정보 필터링 왜곡 관점에서 세계를 재구성한다.
4. **슈퍼포캐스팅(Superforecasting) — 페르미 분해·외부 관점·작은 빈번한 갱신 (Tetlock & Gardner, 2015; Mellers et al., 2014; Atanasov et al., 2020; Murphy, 1973):**
   - 막연한 서술("가능성 높음")을 거부하고 **외부 기저율(Outside View) → 내부 조정(Inside View) → 페르미 확률 분해 → 징후 도착 시 작은 빈번한 베이즈 갱신**으로 운용한다. 사후 채점은 단순 Brier 점수가 아니라 Murphy(1973)의 3분해($\text{BS} = \text{Reliability} - \text{Resolution} + \text{Uncertainty}$)로 기저율 묻어가기를 걸러낸다(Track 08 검증 승계`[V]`).
- **텐서 요구사항:** `Scale`(전술 단위 ↔ 작전/국내 파벌 ↔ 국가 전략 ↔ 국제 체제) × `Lag`(징후 선행 시간 + 원뿔 시간 지평) × `Mechanism`(능력 `AND` 의도 `AND` 국내 제약 허용의 복합 하이퍼엣지) × `EpistemicFrame`(기만·신호 발신·거울 비추기·소수 이견 INR 앵커) × `Regime`(ACH 경쟁 가설 $H_1 \dots H_m$ + 개연성 원뿔 + 사전 부검).

### 1.3 시스템 공학·알고리즘 (Systems Engineering & Algorithms)

1. **Roofline 모델 (Williams, Waterman, & Patterson, 2009):** 성능 상한은 연산 천장과 메모리 대역폭 경사면의 최솟값으로 결정된다:
   $$P_{\text{attainable}}(I) = \min\!\left(P_{\text{peak}},\; \text{BW}_{\text{mem}} \times I\right)$$
   여기서 $I$는 연산 강도(FLOPs/Byte)다. **핵심 교훈:** 메모리 대역폭 제한(Memory-bound) 구간에 갇힌 커널에 연산 유닛(FLOPs)을 아무리 늘려도 성능은 `0%` 개선된다. 병목은 가산(linear sum)이 아니라 **`MinCeiling` 비선형 천장**이다.
2. **Little의 법칙(1961), Amdahl의 법칙(1967), 범용 확장성 법칙(USL — Gunther, 2007):**
   - $L = \lambda W$ (정상 상태 큐 내 평균 작업 수 = 도착률 × 평균 체류 시간; 도착률이 서비스 용량에 접근하면 $W$가 비선형 발산).
   - Amdahl(1967)의 직렬 구간 경합($\alpha$)에 Gunther(2007)가 **노드 간 일관성·동기화 오버헤드($\beta$)**를 추가한 USL:
     $$C(N) = \frac{N}{1 + \alpha(N - 1) + \beta N(N - 1)}$$
     $\beta > 0$이면 노드 수 $N$을 $N^* = \sqrt{(1 - \alpha)/\beta}$ 이상 늘릴 때 **처리량이 오히려 역성장(Retrograde Scalability)**한다!
3. **규모의 꼬리 지연 ("The Tail at Scale" — Dean & Barroso, 2013):** 단일 서버의 99백분위(p99) 지연이 아무리 안정적이어도, 한 요청이 $k = 100$개 백엔드에 병렬 팬아웃(fan-out)되면 최소 1개가 느린 꼬리에 걸릴 확률은 $1 - 0.99^{100} \approx 63.4\%$로 폭증한다. **평균(p50) 집계는 대규모 분산 시스템에서 거짓 지표**다.
4. **결함 트리 분석(FTA — NUREG-0492, 1981; NASA, 2002) & FMEA (MIL-STD-1629A / IEC 60812:2018):**
   - **FTA (연역적, Top-Down):** 최상위 치명 장애(Top Event)를 `AND` / `OR` / `k-of-N` 게이트로 분해해 **최소 컷셋(Minimal Cut Sets — 시스템 전체를 무너뜨리는 최소 동시 결함 집합)**과 단일 실패 지점(Single Point of Failure, 차수 1 컷셋)을 계산한다.
   - **FMEA (귀납적, Bottom-Up):** 개별 부품의 고장 모드 → 상위 시스템 파급 효과 → 심각도·발생도·탐지도를 추적한다.
- **텐서 요구사항:** `Scale`(레지스터/캐시 ↔ 단일 노드 ↔ 분산 팬아웃 클러스터; `TailP99` vs `Mean` 집계 규칙) × `Lag`(큐 체류 시간·GC 정지·MTBF/MTTR·장애 전파 지연) × `Mechanism`(FTA `AND/OR/k-of-N`, Roofline `MinCeiling`, USL `ContentionCoherency`, 락/백프레셔 `ProtectiveBarrier`) × `EpistemicFrame`(합성 마이크로벤치마크 체리피킹 vs 실운영 p99.9 텔레메트리) × `Regime`(정상 부하 vs $10\times$ 폭주 vs 부분 장애 `do(fail(X))`).

### 1.4 생물학·중개의학 (Biology & Translational Medicine)

1. **Bradford Hill 인과 판단 9기준 (Hill, 1965):** 강도(Strength), 일관성(Consistency), 특이성(Specificity), **시간적 선행성(Temporality — 유일한 절대 필수 조건)**, 용량-반응 기울기(Biological Gradient), 생물학적 타당성(Plausibility), 정합성(Coherence), **실험적 개입(Experiment)**, 유추(Analogy). Hill 스스로 강조했듯 이는 체크리스트 점수가 아니라 **관측 상관에서 인과로 건너갈 때의 다축 증거 진단 도구**다.
2. **다중 스케일 시스템 생물학 & 생물학적 상대성 (Kitano, 2002; Noble, 2012):**
   - Denis Noble(2012)은 유전자/분자 층위가 특권적 원인이라는 환원주의를 반박하고, **분자 → 신호전달 경로 → 세포 → 장기 → 임상 표현형/집단** 사이에 **상향 인과(Upward Causation)와 하향 인과(Downward Causation — 장기 경계조건이 분자 발현을 지배)**가 양방향으로 얽혀 있음을 보였다.
3. **대리 평가변수(Surrogate Endpoint) vs 하드 임상 평가변수(Hard Clinical Endpoint) (Echt et al. / CAST, 1991; Fleming & DeMets, 1996; FDA-NIH BEST `NBK326791`):**
   - 1980년대 항부정맥제(encainide, flecainide)는 심실 조기수축(PVC)이라는 생물학적으로 그럴듯한 **대리 지표(Scale S1/S2)**를 극적으로 억제했으나, 무작위 대조 임상(CAST, 1991) 결과 **실제 사망률(Hard Endpoint, Scale S4)을 오히려 유의하게 증가**시켜 조기 중단되었다`[V]`.
   - Fleming & DeMets(1996)는 대리 지표가 ① 인과 경로 밖에 있거나, ② 약물이 대리 지표를 거치지 않는 별도 독성 경로를 타는 경우 치명적 오판을 낳음을 정식화했다. FDA-NIH BEST 용어집과 FDA Surrogate Endpoint Table은 **검증된 대리 지표(Validated Surrogate)**와 **합리적 개연성 대리 지표(Reasonably Likely Surrogate, 가속승인용)**를 엄격히 분리한다.
4. **하위군 분석·교란/충돌변수·출판 편향 감사 (Ioannidis, 2005; Egger et al., 1997; Turner et al., 2008; Sun et al., 2014; Schandelmaier et al., 2020 ICEMAN; Hernán & Robins):**
   - *출판 편향(File-Drawer Bias):* Turner et al.(2008, *NEJM*)은 FDA 등록 항우울제 임상 74건 중 긍정 결과의 94%가 출판된 반면, 부정/무효 결과는 대부분 미출판되거나 긍정적으로 재포장되었음을 입증했다`[V]`. Egger et al.(1997)은 깔때기 도표 비대칭으로 소규모 연구 편향을 탐지한다.
   - *하위군 낚시(Subgroup P-Hacking):* 전체 임상(ITT)이 실패한 뒤 사후 하위군에서 `p < 0.05`를 건져 올리는 오류를 Sun et al.(2014, *JAMA*)과 ICEMAN(Schandelmaier et al., 2020)이 사전 지정 여부·상호작용 검정($p_{\text{interaction}}$)·생물학적 근거·다중 검정 보정으로 감사한다.
   - *인과 DAG 함정(Hernán & Robins):* 교란변수(Confounder) 미통제, 충돌변수(Collider) 조건화로 인한 가짜 상관 유도, 불멸 시간 편향(Immortal-Time Bias)을 `R1(관측)`과 `R2(목표 임상 모사 / RCT)`로 분리해 차단한다.
- **텐서 요구사항:** `Scale`(분자 ↔ 경로 ↔ 세포 ↔ 장기 ↔ 임상/집단; 대리→하드 엔드포인트 브리지 검증) × `Lag`(노출 선행성·잠복기·불멸 시간·추적 기간) × `Mechanism`(효과 수정 `AllAnd`·항상성 보상 `ProtectiveBarrier`·교란/충돌변수 `ConfounderColliderGuard`) × `EpistemicFrame`(사전등록 `ClinicalTrials.gov`/FDA 원자료 vs 후원 출판/사후 하위군) × `Regime`(전임상 마우스 vs 인간 임상, ITT vs 하위군, 관측 `R1` vs RCT `R2`).

### 1.5 벤처·프로덕트·공모전 전략 — `Spearhead v2.1` 완전 포섭 및 초과 지배 설계

`Spearhead v2.1`([SKILL.md](<local-artifact>))이 일반 LLM 브레인스토밍을 압도하는 8대 핵심 기제는 무엇이며, 반대로 어디서 한계에 부딪히는가?

| Spearhead v2.1 핵심 기제 (`[V]`) | `open-onto v2.0` 범용 텐서 매핑 (코어 무편향) | `Spearhead v2.1`의 구조적 한계 → `v2.0`의 엄격 우위(Strict Dominance) |
|---|---|---|
| **1. 미시 마찰 원장** (`friction_ledger`, `shadow_workaround`, `is_liability_holder`, `mandatory_daily_actions`) | **Axis 1 (`Scale = S0_MicroStep`) + Axis 4 (`IncentiveFrame`: 책임 귀속 주체)** + `strategy.toml` 슬롯 `friction_step` / `liability_actor` | Spearhead는 1회성 JSON 덤프. `v2.0`은 실제 1차 문헌·인터뷰 바이트 스팬에 바인딩되어 여러 세션·프로젝트를 가로질러 누적·갱신된다. |
| **2. 체스터턴의 울타리** (`load_bearing` vs `zombie_3yr` + `unlock_evidence`) | **Axis 3 (`Hyperedge.binding_type = ProtectiveBarrier`) + Axis 2 (`TemporalDynamics.expiry / superseded_unlock`)** | 코어의 `UNREPLACED_PROTECTIVE_BARRIER`는 전략뿐 아니라 공학(락/서킷브레이커)·의학(보상 항상성)·금융(자본완충)까지 동일 대수로 검증. `zombie_3yr`은 임의 3년 하드코딩 대신 원장의 실측 파라미터 변화(`Supersede`)로 일반화! |
| **3. 과거 실패 시체 부검** (`corpse_autopsies >= 2`) | **Axis 5 (`PriorFailureRef`: 과거 개입 실패 기록 + 실패 원인 파라미터 vs 현재 변화 대조)** | Spearhead는 무조건 2구를 강제해 신생 분야에서도 가짜 시체를 지어내는 Goodhart 부작용 발생. `v2.0`은 `strategy.toml`에서 opt-in(`Warn`/`Gate` 선택)하며 *"과거 실패의 어떤 변수 $Z$가 실제로 바뀌었는가"*를 원장 근거와 교차 검증한다. |
| **4. AIA/CHAIN 다중 홉 병목 하이퍼그래프** (`and`/`or`/`prevents`, Noisy-OR, `counter_search_receipt`) | **Axis 3 (`Hyperedge`: `AllAnd`/`AnyOr`/`KofN`/`MinCeiling`, 극성 전파, 클러스터 중복 제거) + `SearchReceipt(Counter)`** | Spearhead는 정성적 `and`/`or`만 지원. `v2.0`은 여기에 Roofline `MinCeiling`과 USL `ContentionCoherency`를 더해 **"Day-1에는 되지만 $100\times$ 규모에서 인력/동기화 병목으로 깨지는 아이디어"**까지 결정론적으로 걸러낸다. |
| **5. 2단 브리지** (`Day-1 Piggyback Wedge`, `deleted_steps >= 1` ↔ `10x Monopoly`) | **Axis 1 (`S0` 웨지 → `S3/S4` 독점 스케일 브리지) + Axis 2 (`T+30d` H1 진입 → `T+3yr` H3 종착) + Axis 5 (`do(delete_step)` 반사실)** | `v2.0`은 `strategy.toml` + `finance.toml`을 합성해 10x 독점 주장이 단순 슬로건인지, 실제로 **ROIC > WACC 가치 포획 스택**이 성립하는지 수치·단위 경제로 교차 증명한다. |
| **6. 틸의 비밀 & 역발상 공매도** (`secret_thesis`, `expert_mockery_reason`, `counter_positioning_wedge`) | **Axis 4 (`ConsensusPrior` vs `VariantThesis` + `IncentiveFrame = CounterPositioned`) + Axis 5 (ACH 진단성 행렬)** | Spearhead의 `expert_mockery_reason` 강제는 가짜 억지 반골(Performative Contrarianism)을 유발한다([Track 08 §1.4](docs/research/08_intelligence_ach_superforecasting_map_to_ledger.md)). `v2.0`은 *"비웃음을 사는가"*가 아니라 **"기성 강자(`incumbent`)의 어떤 핵심 전제(`Linchpin`)가 1차 증거와 불일치(`Inconsistent`)하며, 왜 강자가 따라 하면 자기 주력 마진을 잠식(`Inhibits` 하이퍼엣지)하는가"**를 구조적으로 증명한다. |
| **7. 페르미 최악 구간 모델 & 7일 단두대 실험** (`fermi_model`, `seven_day_crux_test`) | **`onto-core` 기존 `Formula` + `units.rs` 구간 연산 + `CruxProbe` + `Expect`/`Resolve` + Murphy(1973) Brier 3분해** | Spearhead는 7일 실험 결과를 추적·학습하지 않는다. `v2.0`은 `Expect` 원장에 등록해 실제 결과를 `Resolve`로 회수하고, 모델·인간의 장기 보정 정확도(Calibration)를 축적한다. |
| **8. 추상어 소각·단일 변수·포기 지표** (`thursday_3pm_snapshot`, `mutated_variable`, `sacrificed_metric`) | **`strategy.toml`의 `[[slot]]` 구조화 필드 + opt-in 텍스트/스칼라 규칙(`lens:strategy:*`)** | 코어를 오염시키지 않고 오직 `strategy.toml`을 켠 전략·공모전 세션에서만 날카로운 안티-슬롭 필터를 작동시킨다(역사·의학·공학 세션에서 "목요일 오후 3시 버튼"이나 "포기 지표"를 강요하는 코미디를 100% 차단!). |

---

## 2. `open-onto v2.0` 최소 N차원 인식론 텐서 스키마 (Minimal 5-Axis Tensor Schema)

### 2.1 수학적 정의: 희소 5차원 인식론 텐서 $\mathcal{T}$

`open-onto v2.0`의 핵심 자료구조는 **임의의 주장(`Statement`), 관계(`Hyperedge`), 출처(`Source`), 평가 칸(`Cell`)에 희소 좌표(Sparse Coordinates)로 부착할 수 있는 5개 직교 축**으로 정의된다:

$$\mathcal{T} \;\subseteq\; \mathcal{S} \times \mathcal{L} \times \mathcal{M} \times \mathcal{E} \times \mathcal{R}$$

- **$\mathcal{S}$ (Scale / Granularity Stratum):** 개체·지표가 속한 추상화/집계 층위($s \in \{0, 1, 2, 3, 4\}$)와 층위 간 집계 규칙(`Sum | Mean | Min | Max | TailQuantile | NonLinearEmergent`) 및 방향(`SameScale | Upward | Downward`).
- **$\mathcal{L}$ (Time / Lag / Decay):** 기존 `v1.1` 이중 시간(`valid_from..valid_to`, `knowable_strict/loose`)에 **인과 지연 구간(`[lag_min, lag_max]`)**, **제약/가정 유효 반감기 또는 시효 만료 링크(`decays_or_unlocked_by`)**, **조기 징후 선행 시간(`lead_time`)**을 결합한 시간 역학 좌표.
- **$\mathcal{M}$ (Mechanism / Hyperedge-Order):** 기존 이진 `Link(u -> v)`를 일반화한 **유향 고차 하이퍼엣지** $e = (\{u_1, \dots, u_k\},\; \text{op},\; \{v_1, \dots, v_r\},\; \sigma,\; \tau)$, 여기서 차수 $k = |U| \ge 1$, 결합 연산자 $\text{op} \in \{\text{Direct}, \text{AllAnd}, \text{AnyOr}, \text{KofN}(m), \text{MinCeiling}, \text{ContentionCoherency}, \text{ConfounderGuard}\}$, 극성 $\sigma \in \{\text{Promotes}, \text{Inhibits}, \text{Ambiguous}\}$, 구속 성격 $\tau \in \{\text{SoftInfluence}, \text{HardCeiling}, \text{ConservationLaw}, \text{ProtectiveBarrier}\}$.
- **$\mathcal{E}$ (Epistemic & Incentive Frame):** 출처·주장의 증거 등급(`evidence_tier`), 발신자 유인 정렬(`incentive_alignment`), 표본·선택 편향 감사 상태(`selection_audit`), 그리고 컨센서스 대비 위치(`frame_role: ConsensusPrior | VariantClaim | MinorityDissent | AdversarialSignal`).
- **$\mathcal{R}$ (Counterfactual & Regime Space):** 인과 사다리 층위(`R1_Observational | R2_Interventional | R3_Counterfactual`), 조건부 레짐/경쟁 가설 ID(`regime_id` $\in \{H_1, \dots, H_m\}$), ACH 진단성 상태(`Consistent | Inconsistent | NonDiagnostic | AbsentExpected`), 과거 개입 실패 기록(`PriorFailureRef`), 및 반증 실험 명세(`CruxProbe`).

### 2.2 5대 도메인 × 5축 직교 비교 매트릭스 (+ 일반 중립 대조군)

| 텐서 축 | D1. 주식·증권 리서치 | D2. 지정학·정보분석 | D3. 시스템 공학·알고리즘 | D4. 생물학·중개의학 | D5. 벤처·프로덕트·공모전 전략 | D6. 일반/중립 대조군 (`explore.toml`) |
|---|---|---|---|---|---|---|
| **Axis 1: Scale ($\mathcal{S}$)** | `S0` 단위경제(LTV/CAC) → `S1` 제품/SKU → `S2` 사업부(ASC 280) → `S3` 연결기업(ROIC) → `S4` 가치사슬 스택/거시 | `S0` 전술 자산/부대 → `S1` 작전/물류 병목 → `S2` 국내 파벌/관료 → `S3` 국가 전략 → `S4` 국제 체제 | `S0` ALU/캐시(FLOPs/B) → `S1` 커널/스레드 → `S2` 단일 노드(p50) → `S3` 분산 팬아웃(p99.9) → `S4` 리전/인프라 | `S0` 분자/표적(`IC50`) → `S1` 경로/바이오마커 → `S2` 세포/조직 → `S3` 장기 생리 → `S4` 하드 임상(`OS`)/집단 | `S0` 현장 1사이클 마찰(`friction_step`) → `S1` 행위자 의무 행동 → `S2` 제품/워크플로 → `S3` 사업모델 → `S4` 10x 독점 생태계 | 선택 입력(미지정 시 `None`; 일상 질문에 스케일 강제 없음) |
| **Axis 2: Time/Lag ($\mathcal{L}$)** | 감가상각 내용연수, 부외 리스 만기벽(ASC 842), RPO 매출 인식 시차, 기저율 평균회귀 기간(3/5/10yr) | 조기 징후(Signpost) 선행 시간, 개연성 원뿔 분기 시점(`T+30d/1yr/5yr`), 위기 고조 지연 | 큐 체류 시간($W = L/\lambda$), GC 일시정지, 장애 전파 지연, MTBF/MTTR | Bradford Hill 시간 선행성(#4), 잠복기, 불멸 시간 편향, 대리(PFS) vs 생존(5yr OS) 추적 시차 | `day1_setup <= 30d` 진입 속도, 제약 시효 만료(`zombie_3yr` 단가/법령 해금 시점), H1/H2/H3 지평 | 기존 `v1.1` 이중 시간(`valid_from/to`, `knowable_strict/loose`)만 자동 적용 |
| **Axis 3: Mechanism / Hyperedge ($\mathcal{M}$)** | 가치사슬 마진 흡수(`AllAnd`), 자본완충·부채약정(`ProtectiveBarrier`), 현금흐름 보존식(`ConservationLaw`) | 능력 `AND` 의도 `AND` 국내허용(`AllAnd`), 억지 트립와이어·조약(`ProtectiveBarrier`), 다중 행위자 확전 체인 | Roofline `MinCeiling`, USL `ContentionCoherency`($\alpha, \beta$), FTA `AllAnd/AnyOr/KofN` 최소 컷셋, 락/서킷브레이커(`ProtectiveBarrier`) | 약물×바이오마커 효과수정(`AllAnd`), 항상성 보상(`ProtectiveBarrier`), 교란·충돌변수(`ConfounderGuard`), 용량-반응 | 다중 홉 병목(`AllAnd`/`AnyOr`), 체스터턴 내력벽(`ProtectiveBarrier`), 부품 삭제 후 잔존 병목(`MinCeiling`/`USL`) | 기본 이진 `Link`와 완벽 호환(`Hyperedge`는 필요 시에만 추가) |
| **Axis 4: Epistemic & Incentive ($\mathcal{E}$)** | `Audited`(SEC 10-K 각주) vs `Conflicted`(주관 셀사이드/경영진 Non-GAAP), `ConsensusPrior`(주가 내재 기대) vs `VariantClaim` | `PrimaryEmpirical`(위성/공식 문서) vs `AdversarialSignal`(기만/프로파간다), `MirrorImagingRisk`, `MinorityDissent`(INR형) | `PrimaryEmpirical`(운영 p99.9 텔레메트리) vs `CherryPickRisk`(합성 마이크로벤치마크), 관측자 효과 | `PreRegistered`(ClinicalTrials.gov/FDA 원자료) vs `PublicationBiasRisk`(미출판/스폰서), `SubgroupP-Hacking` 감사(ICEMAN) | `PrimaryEmpirical`(독박 주체 실측·현장 편법) vs `ConsensusPrior`(기성 강자 통념/공고 클리셰), `CounterPositioned`(자기잠식 충돌) | 기본 `v1.1` 6축(`Origin`, `Check`, `SameCluster`)만 자동 적용 |
| **Axis 5: Counterfactual / Regime ($\mathcal{R}$)** | 주가 내재 레짐 vs 금리·신용·수요 레짐 전환, 과거 밸류트랩 부검(`PriorFailureRef`), 분기 실적/각주 반증 트립와이어 | ACH 경쟁 가설 $H_1 \dots H_m$ 불일치 진단 행렬, 개연성 원뿔, 사전 부검(Premortem), 선행 징후 반증 | 정상 vs $10\times$ 폭주 vs 부분 장애 레짐, `do(fail(X))` 카오스/컷셋 주입, 과거 장애 포스트모텀(`PriorFailureRef`) | `R1` 관측 상관 vs `R2` RCT `do(Drug)` vs `R3` 하위군 반사실, 마우스→인간 중개 단절, 과거 3상 실패 부검(`PriorFailureRef`) | 현행 균형 vs `do(delete_step(S))` 개입, 과거 실패 시체 부검(`PriorFailureRef`), `CruxProbe`(7일 단두대 실험) | 선택적 `WhatIf` 구간 민감도 및 `Verdict` 보정만 적용 |

### 2.3 코어 무편향(Zero-Domain-Bias) Rust 데이터 모델 확장 (`LEDGER_VERSION = 3`)

`crates\onto-core\src\model.rs`의 4대 불변 원칙(① JSONL 1줄 = 1 원자적 `Batch`, ② 파생값은 저장하지 않고 결정론적 폴드 계산, ③ 벽시계/RNG 무접근, ④ 인용 스팬은 Rust가 슬라이싱)`[V]`을 100% 보존하면서, 아래 **7개의 희소·추가 전용(Additive-Only) `Event` 변형**만 도입한다. **모든 `v1`/`v2` 원장은 마이그레이션 없이 그대로 재생된다.**

```rust
// crates/onto-core/src/model.rs — v2.0 Additive Tensor Events (LEDGER_VERSION = 3)
// Zero domain strings. Zero unsafe code. All fields optional/sparse for casual vaults.

/// Axis 1: Scale / Abstraction Stratum attached to an Entity, Statement, or Item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScaleAnchor {
    pub target: TensorTarget,        // Entity(EntityId) | Statement(StatementId) | Item(ItemId)
    pub stratum: u8,                 // 0 (finest micro/unit) ..= 4 (coarsest macro/ecosystem)
    pub stratum_label: String,       // Open string (lens maps semantics; core compares only `stratum: u8`)
    pub aggregation: AggregationRule,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AggregationRule {
    Identity, Sum, Mean, Min, Max, TailQuantile, NonLinearEmergent,
}

/// Axis 2: Causal Lag, Decay/Expiry, and Signpost Lead-Time overlay.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemporalDynamics {
    pub target: TensorTarget,        // HyperedgeId | LinkId | StatementId | ExpectId
    pub lag_min_days: Option<f64>,   // Minimum physical/causal propagation lag
    pub lag_max_days: Option<f64>,   // Maximum propagation lag
    pub half_life_days: Option<f64>, // Validity decay half-life (None = stationary)
    pub unlocked_by: Option<StatementId>, // Evidence that a prior constraint/barrier expired
    pub lead_time_days: Option<f64>, // How far in advance a signpost/indicator fires
}

/// Axis 3: Higher-Order Typed Directed Hyperedge (generalizes binary Link).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hyperedge {
    pub id: HyperedgeId,
    pub inputs: Vec<EntityId>,       // Order k = inputs.len() >= 1
    pub outputs: Vec<EntityId>,      // Usually 1; allows coupled multi-output effects
    pub op: CombineOp,
    pub polarity: Polarity,          // Promotes | Inhibits
    pub binding: BindingType,
    pub statement: StatementId,      // Grounding statement in ledger
    /// Optional non-linear parameters (e.g., Roofline ceiling cap, USL alpha/beta).
    #[serde(default)]
    pub params: BTreeMap<String, f64>,
    /// When `binding == ProtectiveBarrier`, records the hazard entity this node guards against.
    pub protects_against: Option<EntityId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CombineOp {
    Direct,              // Order 1 binary link equivalence
    AllAnd,              // Conjunction / FTA AND gate / joint premise / effect modification
    AnyOr,               // Disjunction / FTA OR gate / redundant path
    KofN { k: u8 },      // Quorum / threshold gate
    MinCeiling,          // Roofline / Liebig bottleneck: output <= min(inputs)
    ContentionCoherency, // USL-style non-linear scaling penalty (alpha, beta)
    ConfounderGuard,     // Marks shared-cause confounder or collider caution in DAG
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BindingType {
    SoftInfluence,
    HardCeiling,
    ConservationLaw,
    ProtectiveBarrier,   // Domain-neutral Chesterton's Fence / safety interlock / homeostasis
}

/// Axis 4: Epistemic Tier, Incentive Vector & Selection-Bias Frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EpistemicFrame {
    pub target: FrameTarget,         // Source(SourceId) | Statement(StatementId)
    pub evidence_tier: EvidenceTier,
    pub incentive: IncentiveAlignment,
    pub selection_risk: SelectionRisk,
    pub frame_role: FrameRole,
    /// Optional anchor for structured minority dissent or variant perception delta.
    pub linchpin_statement: Option<StatementId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceTier {
    PrimaryEmpirical,        // Direct telemetry, audited primary filing, raw lab/field measurement
    PreRegisteredOrAudited,  // Pre-registered trial, statutory audited disclosure, formal proof
    MechanisticModel,        // First-principles physics/math/accounting identity
    SecondarySynthesis,      // Sell-side report, review article, news summary, analyst consensus
    StakeholderClaim,        // Management PR, vendor pitch, partisan press release
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IncentiveAlignment {
    Independent,
    AlignedWithClaim,        // Source profits/benefits if the claim is believed
    ConflictedWithClaim,     // Structural conflict of interest (underwriter, sponsor, adversary)
    CounterPositioned,       // Incumbent suffers self-cannibalization if copying the intervention
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SelectionRisk {
    Low,
    PublicationOrFileDrawer,
    SurvivorshipBias,
    SubgroupOrCherryPick,
    MirrorImagingOrDeception,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FrameRole {
    NeutralEvidence,
    ConsensusPrior,
    VariantClaim,
    MinorityDissent,
    AdversarialSignal,
}

/// Axis 5: Competing Regimes / Hypotheses, Pearl Causal Rung, ACH Matrix & Falsification Crucible.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegimeDef {
    pub id: RegimeId,
    pub inquiry: InquiryId,
    pub name: String,
    pub kind: RegimeKind,            // CompetingHypothesis | OperatingRegime | PostIntervention
    pub baseline_prior_bps: Option<u16>, // Optional outside-view base rate (0..=10000 bps)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticCell {
    pub inquiry: InquiryId,
    pub evidence_stmt: StatementId,
    pub regime: RegimeId,
    pub relation: DiagnosticRelation, // Consistent | Inconsistent | NonDiagnostic | AbsentExpected
    pub causal_rung: CausalRung,      // R1Observational | R2Interventional | R3Counterfactual
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CruxProbe {
    pub id: ProbeId,
    pub inquiry: InquiryId,
    pub target: VerdictTarget,        // Statement or Option Item under test
    pub observable_metric: String,
    pub kill_threshold: String,       // Falsifiable numeric/boolean kill condition
    pub counterfactual_control: String,
    pub deadline_days: Option<u32>,
    pub cost_bound: Option<MeasureValue>,
    pub linked_expect: Option<ExpectId>, // Connects directly to v1.1 Expect/Resolve/Brier loop!
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriorFailureRef {
    pub id: FailureRefId,
    pub inquiry: InquiryId,
    pub target_option: Option<ItemId>,
    pub prior_attempt_stmt: StatementId,  // Grounded historical failure (trial, startup, outage, policy)
    pub root_cause_entity: EntityId,
    pub changed_parameter_stmt: Option<StatementId>, // Grounded proof of what changed since then
}
```

### 2.4 10대 도메인 중립 코어 텐서 불변량 검증기 (`onto verify` 확장, `< 20 ms` 순수 Rust)

기존 `v1.1`의 6축 검증기([verify.rs](crates/onto-core/src/verify.rs))는 그대로 유지하고, **옵트인 렌즈가 `[[check]]`로 켜거나 텐서 이벤트가 존재할 때만** 아래 10개의 도메인 중립 결정론적 체크를 계산한다:

| 코드 (`LensCheck.code`) | 검사 대상 축 | 결정론적 Rust 알고리즘 (`< 20 ms`, 0-LLM) | 5대 도메인 포착 사례 |
|---|---|---|---|
| `scale_bridge_valid` | $\mathcal{S} \times \mathcal{M}$ | `stratum` 차이가 $\ge 2$인 `Entity`를 잇는 인과 추론 중 중간 스케일 브리지 엣지 또는 `R2Interventional` 검증이 없으면 `SCALE_JUMP_UNBRIDGED` 발행. `Mean` 집계가 `TailQuantile` 지표에 대입되면 경고. | CAST 대리 바이오마커→사망률 비약; 단일 노드 p50→팬아웃 p99.9; 연결 ROIC→사업부 은폐; 미시 기능→10x 독점 비약 |
| `lag_and_expiry_consistent` | $\mathcal{L}$ | 인과 체인의 `lag_min_days` 합계가 평가 시계(`deadline_days`/`horizon`)를 초과하면 `HORIZON_SHORTER_THAN_LAG` 발행; `unlocked_by`가 붙은 제약에 최신 `Supersede`가 있는데도 구 제약을 고정 가정으로 쓰면 `STALE_CONSTRAINT_CARRYOVER` 발행. | 단기 추적(PFS)으로 장기 생존(OS) 판정; 3년 내 단가 급락(`zombie_3yr`) 미반영; 리스 만기벽/감가상각 시차 누락 |
| `protective_barrier_guarded` | $\mathcal{M} \times \mathcal{R}$ | 개입/옵션이 `BindingType::ProtectiveBarrier`를 가진 노드의 제거·우회를 제안할 때, 해당 `protects_against` 위험에 대한 대체 방어 엣지가 없으면 `UNREPLACED_PROTECTIVE_BARRIER` 발행. | 체스터턴 내력벽 무단 철거(사기·배상 폭주); 락/서킷브레이커 제거 후 데이터 오염; 생체 보상 경로 차단 독성 |
| `minimal_cut_and_ceiling` | $\mathcal{M} \times \mathcal{S}$ | `Hyperedge` 그래프에서 ① `AllAnd`/`AnyOr`/`KofN` 최소 컷셋(차수 1 SPOF 우선) 계산, ② `MinCeiling` 노드에서 비-구속(non-binding) 입력만 개선하는 옵션에 `NON_BINDING_OPTIMIZATION` 경고, ③ `ContentionCoherency`($\beta > 0$) 노드의 $N^* = \sqrt{(1-\alpha)/\beta}$ 초과 시 `RETROGRADE_SCALE_CLIFF` 경고. | Memory-bound 커널에 FLOPs 증설(Roofline 위반); 분산 노드 증설 시 USL 역성장; 단일 실패점(SPOF) 미식별; Day-1 웨지의 $100\times$ 확장 절벽 |
| `epistemic_independence` | $\mathcal{E}$ | 핵심 주장의 지지 증거가 전부 `AlignedWithClaim`/`ConflictedWithClaim` 또는 `SecondarySynthesis`/`StakeholderClaim`만으로 구성된 경우 `CONFLICTED_SOLE_SUPPORT` 발행(`PrimaryEmpirical`/`PreRegisteredOrAudited` 0건). | 주관 증권사 리포트만으로 투자 논리 구성; 제약사 후원 논문만으로 효능 단정; 벤더 벤치마크·기성 홍보물 무비판 수용 |
| `selection_bias_audit` | $\mathcal{E}$ | `PublicationOrFileDrawer` / `SubgroupOrCherryPick` / `SurvivorshipBias` 플래그가 켜진 주장에 대해 독립 `SearchIntent::Counter` 영수증이나 `PreRegisteredOrAudited` 대조가 없으면 `UNAUDITED_SELECTION_BIAS` 발행. | 미출판 음수 임상 누락(Turner 2008); 사후 하위군 p-hacking(ICEMAN); 생존 기업만 본 기저율 착각 |
| `variant_or_dissent_anchored` | $\mathcal{E} \times \mathcal{R}$ | `VariantClaim` 또는 `MinorityDissent`가 특정 `linchpin_statement`와 `DiagnosticRelation::Inconsistent` 증거에 연결되지 않고 자유 서술로만 존재하면 `UNANCHORED_CONTRARIANISM` 경고. | Spearhead형 가짜 역발상(Performative Contrarianism) 차단; INR형 정밀 소수 이견과 Steinhardt 변종 인식만 통과 |
| `ach_diagnosticity_rank` | $\mathcal{R}$ | `DiagnosticCell` 행렬에서 모든 레짐에 `Consistent`인 행을 `NON_DIAGNOSTIC_EVIDENCE`로 표시하고, 가설을 **최소 불일치(`Inconsistent` + `AbsentExpected`) 순**으로 정렬. 불일치 0개인 대안 가설이 남았는데 다른 옵션을 `Chosen` 하면 `ACH_PREMATURE_CLOSURE` 발행. | 정보분석 확증 편향(일치 증거만 누적); 매수 논리에 맞는 기사만 모으고 반박 각주 무시 |
| `causal_rung_hygiene` | $\mathcal{R} \times \mathcal{M}$ | `R1Observational` 증거만 있는 링크가 `R2Interventional` 옵션/정책의 주된 인과 근거로 직결되거나, `ConfounderGuard`가 걸린 경로에 보정/실험 근거가 없으면 `RUNG_ELEVATION_GAP` 발행. | 상관관계로 임상 치료/마케팅 증분/정책 개입 단정; 교란·충돌변수 미통제 |
| `prior_failure_and_crux` | $\mathcal{R} \times \mathcal{L}$ | (opt-in) 등록된 `PriorFailureRef`에 대해 `changed_parameter_stmt`(실측 근거)가 비어 있거나, 활성 옵션에 `CruxProbe`(`observable_metric` + `kill_threshold` + `counterfactual_control`)가 누락되면 경고/게이트. | 과거 시체 재발명(실패 스타트업·실패 3상·반복 장애 포스트모텀) 방지 + 7일 단두대 실험/임상 종점/카오스 테스트 강제 |

> **아키텍처 검증 (`[V]`):** 위 10개 체크와 7개 `Event` 구조체 어디에도 금융·지정학·공학·의학·스타트업 고유 문자열이 없다. `onto-core`는 100% 도메인 중립 대수 엔진으로 유지되며, 모든 분야 의미론은 아래 5개 선택형 TOML 렌즈가 주입한다.

---

## 3. 5대 선택형(Opt-In) TOML 렌즈 팩 설계 (`lens_schema = 2`)

기존 `v1.1`의 `Lens` 구조체([model.rs#L767-L852](crates/onto-core/src/model.rs#L767-L852))에 하위 호환 필드 3개만 추가한다(`#[serde(default)]`):
- `lens_schema: u8` (기본 `1`; `v2.0` 텐서 기능 사용 시 `2`)
- `[tensor]` 섹션: `active_axes` (`["scale", "lag", "mechanism", "epistemic", "regime"]` 중 선택), `scale_labels` (층위 `0..=4`의 도메인 표시 이름), `default_regime_kind`, `anti_slop_forbidden_terms` (선택적 — `strategy.toml` 등 원하는 렌즈만 opt-in!)
- `[[check]]` 확장: 기존 6개 코드 + §2.4의 10개 도메인 중립 텐서 체크 코드 지원 (`level = "off" | "info" | "warn" | "gate"`).

또한 **렌즈 합성(Lens Composition)** 규칙을 지원한다: `--lens strategy+finance+engineering` 지정 시 ① `slots`·`extract_qualifiers`·`active_axes`는 합집합, ② 동일 `[[check]]` 코드는 더 강한 `CheckLevel`(`Off < Info < Warn < Gate`) 채택, ③ `scale_labels`는 네임스페이스 병기(`strategy:micro_step / finance:unit_econ`)하여 다학제 문제를 단일 원장에서 충돌 없이 다룬다.

### 3.1 `lenses/finance.toml` — 주식·증권 리서치 & 거시 가치 포획 렌즈

```toml
# lenses/finance.toml — Expectations Investing, Base Rates, ROIC/Value-Capture Stack, Variant Perception & Primary Filings
lens_schema = 2
name = "finance"
title = "Equities & Securities Research (Expectations, Base Rates, ROIC Stack, Primary Filings)"
description = "주가 내재 기대치 역산(Mauboussin), 외부 기저율, 사업부/가치사슬 ROIC 포획 스택, 10-K 각주(ASC 842/280) 감사 및 변종 인식(Steinhardt)을 정렬해요."
slots = [
  "consensus_expectation",
  "variant_thesis",
  "value_capture_layer",
  "filing_footnote_audit",
  "base_rate_anchor",
  "falsification_catalyst",
  "criterion",
  "option"
]
prompt_hint = "주가에 이미 반영된 컨센서스 기대치를 먼저 분리하고, 셀사이드 요약 대신 10-K/Q 각주(부외 리스·사업부 비용·RPO·감가상각)로 변종 인식의 핵심 연결고리(Linchpin)를 입증해요."
extract_qualifiers = ["unit", "currency", "fiscal_period", "accounting_basis", "segment", "actor"]
blocks = ["summary", "items", "matrix", "known", "contested", "sources"]

[tensor]
active_axes = ["scale", "lag", "mechanism", "epistemic", "regime"]
scale_labels = ["unit_economics", "product_sku", "reportable_segment", "consolidated_entity", "value_chain_macro"]
default_regime_kind = "operating_regime"

[[slot]]
name = "consensus_expectation"
role = "claim"
title = "시장 내재 기대치 (Reverse-DCF / Consensus Prior)"
fields = ["implied_growth_cagr", "implied_roic", "cap_years", "market_price_date"]

[[slot]]
name = "variant_thesis"
role = "option"
title = "변종 인식 가설 (Variant Perception)"
fields = ["linchpin_divergence", "horizon_quarters", "downside_floor", "catalyst"]

[[slot]]
name = "value_capture_layer"
role = "observation"
title = "가치 포획 스택 (ROIC > WACC 귀속 층)"
fields = ["stack_layer", "roic_pct", "wacc_pct", "capital_intensity"]

[[slot]]
name = "filing_footnote_audit"
role = "observation"
title = "1차 공시·각주 감사 (SEC 10-K/Q, ASC 842/280)"
fields = ["filing_form", "footnote_ref", "off_balance_sheet_amount", "gaap_vs_nongaap_gap"]

[[slot]]
name = "base_rate_anchor"
role = "claim"
title = "외부 기저율 (Base Rate Reference Class)"
fields = ["reference_class", "median_rate", "p90_rate", "sample_years"]

[[slot]]
name = "falsification_catalyst"
role = "test"
title = "반증 촉매·분기 트립와이어 (Crux Probe)"
fields = ["observable_metric", "kill_threshold", "filing_deadline", "control_benchmark"]

[[slot]]
name = "criterion"
role = "criterion"
title = "밸류에이션·리스크 평가 축"
fields = ["unit", "weight"]

[[slot]]
name = "option"
role = "option"
title = "포지션·자본배분 대안"
fields = ["sizing_tier", "reversibility"]

[[check]]
code = "slot_filled"
slot = "consensus_expectation"
level = "warn"

[[check]]
code = "slot_filled"
slot = "filing_footnote_audit"
level = "warn"

[[check]]
code = "slot_filled"
slot = "falsification_catalyst"
level = "warn"

[[check]]
code = "epistemic_independence"
level = "warn"

[[check]]
code = "scale_bridge_valid"
level = "warn"

[[check]]
code = "variant_or_dissent_anchored"
level = "warn"

[[check]]
code = "has_unit"
level = "warn"

[[check]]
code = "has_counter_search"
level = "warn"

[[check]]
code = "has_forecast"
level = "info"

[[check]]
code = "min_clusters"
level = "warn"
min = 2

[propose]
slots = ["variant_thesis", "filing_footnote_audit", "falsification_catalyst"]
buckets = [
  "off_balance_sheet_liability",
  "segment_margin_disaggregation",
  "upstream_downstream_margin_shift",
  "base_rate_mean_reversion",
  "incentive_conflict_audit",
  "regime_shift_bear_case"
]
max_candidates = 8
min_buckets = 3
```

### 3.2 `lenses/geopolitics.toml` — 지정학·정보분석 & 슈퍼포캐스팅 렌즈

```toml
# lenses/geopolitics.toml — Heuer/Pherson SATs (ACH, Key Assumptions, Indicators, Cone of Plausibility, Red Hat) & Tetlock Superforecasting
lens_schema = 2
name = "geopolitics"
title = "Geopolitics & Intelligence Analysis (ACH, SATs, Red Hat, Cone of Plausibility, Superforecasting)"
description = "경쟁가설 불일치 진단(ACH), 핵심 연결고리 가정 점검, 적대자 레드햇 유인 모델링, 개연성 원뿔 및 조기 징후 기반 슈퍼포캐스팅을 통합해요."
slots = [
  "competing_hypothesis",
  "key_assumption",
  "diagnostic_evidence",
  "red_hat_incentive",
  "signpost_indicator",
  "minority_dissent",
  "premortem_branch",
  "option"
]
prompt_hint = "일치 증거를 모으지 말고 가설을 탈락시키는 불일치·부재 증거(ACH)를 찾고, 거울 비추기를 막기 위해 상대 행위자의 국내 정치·교리 유인(Red Hat)과 선행 징후(Signposts)를 분리해 적어요."
extract_qualifiers = ["actor", "place", "valid_from", "lead_time", "confidence_tier"]
blocks = ["summary", "items", "matrix", "known", "contested", "sources"]

[tensor]
active_axes = ["scale", "lag", "mechanism", "epistemic", "regime"]
scale_labels = ["tactical_asset", "operational_chokepoint", "domestic_faction", "state_strategy", "international_system"]
default_regime_kind = "competing_hypothesis"

[[slot]]
name = "competing_hypothesis"
role = "option"
title = "경쟁 가설 / 개연성 원뿔 분기 (ACH Hypothesis / Plausible World)"
fields = ["outside_base_rate_p", "current_p", "cone_horizon", "inconsistency_count"]

[[slot]]
name = "key_assumption"
role = "claim"
title = "핵심 연결고리 가정 (Key Assumptions Check / Linchpin)"
fields = ["fragility_grade", "what_breaks_if_false", "last_verified"]

[[slot]]
name = "diagnostic_evidence"
role = "observation"
title = "진단적 증거 및 부재 증거 (Diagnostic / Absent Expected)"
fields = ["source_reliability", "deception_risk", "rules_out_hypotheses"]

[[slot]]
name = "red_hat_incentive"
role = "observation"
title = "레드햇 적대자/행위자 유인 모델 (Red Hat Analysis)"
fields = ["target_actor", "domestic_constraint", "red_line", "mirror_image_warning"]

[[slot]]
name = "signpost_indicator"
role = "test"
title = "조기 징후·트립와이어 (Indicators & Signposts)"
fields = ["observable_metric", "lead_time_days", "target_branch", "kill_threshold"]

[[slot]]
name = "minority_dissent"
role = "claim"
title = "구조화된 소수 이견 (INR-Style Dissent)"
fields = ["contested_linchpin", "alternative_reading", "diagnostic_basis"]

[[slot]]
name = "premortem_branch"
role = "question"
title = "사전 부검 실패 경로 (Premortem)"
fields = ["failure_mode", "earliest_warning"]

[[slot]]
name = "option"
role = "option"
title = "정책·대응 선택지"
fields = ["escalation_risk", "reversibility"]

[[check]]
code = "ach_diagnosticity_rank"
level = "warn"

[[check]]
code = "slot_filled"
slot = "key_assumption"
level = "warn"

[[check]]
code = "slot_filled"
slot = "signpost_indicator"
level = "warn"

[[check]]
code = "slot_filled"
slot = "red_hat_incentive"
level = "info"

[[check]]
code = "epistemic_independence"
level = "warn"

[[check]]
code = "variant_or_dissent_anchored"
level = "warn"

[[check]]
code = "has_forecast"
level = "warn"

[[check]]
code = "has_counter_search"
level = "warn"

[[check]]
code = "min_clusters"
level = "warn"
min = 2

[propose]
slots = ["competing_hypothesis", "signpost_indicator", "red_hat_incentive", "premortem_branch"]
buckets = [
  "adversary_red_hat",
  "absent_expected_signal",
  "domestic_politics_constraint",
  "third_party_chokepoint",
  "high_impact_low_prob_cone",
  "deception_counter_hypothesis"
]
max_candidates = 8
min_buckets = 3
```

### 3.3 `lenses/engineering.toml` — 시스템 공학·알고리즘·성능/신뢰성 렌즈

```toml
# lenses/engineering.toml — Roofline, Little's Law, Amdahl/USL, Tail at Scale, FTA Minimal Cut Sets & FMEA
lens_schema = 2
name = "engineering"
title = "Systems Engineering & Performance (Roofline, Little/USL, Tail at Scale, FTA/FMEA)"
description = "연산·대역폭 천장(Roofline), 대기열(Little)·경합/일관성(USL), 팬아웃 꼬리 지연(p99.9), 결함 트리(FTA 최소 컷셋)와 FMEA를 통합 검증해요."
slots = [
  "binding_ceiling",
  "scalability_model",
  "tail_latency_budget",
  "fault_cut_set",
  "protective_interlock",
  "architecture_option",
  "verification_benchmark",
  "criterion"
]
prompt_hint = "평균(p50)이나 합성 벤치마크가 아니라 구속 천장(compute vs memory/IO), 팬아웃 p99.9 꼬리 지연, USL 일관성 붕괴점(N*), FTA 단일 실패점(SPOF)과 안전장치(락/백프레셔) 보존 여부를 정량화해요."
extract_qualifiers = ["unit", "percentile", "load_regime", "hardware_spec", "concurrency_n"]
blocks = ["summary", "items", "matrix", "known", "contested", "sources"]

[tensor]
active_axes = ["scale", "lag", "mechanism", "epistemic", "regime"]
scale_labels = ["instruction_cache", "kernel_thread", "single_node", "distributed_fanout", "fleet_region"]
default_regime_kind = "operating_regime"

[[slot]]
name = "binding_ceiling"
role = "observation"
title = "구속 천장 진단 (Roofline / Bottleneck Regime)"
fields = ["operational_intensity", "bound_regime", "peak_cap", "measured_utilization"]

[[slot]]
name = "scalability_model"
role = "claim"
title = "확장성·대기열 모델 (Little's Law / Amdahl / USL)"
fields = ["arrival_rate_lambda", "service_time_w", "contention_alpha", "coherency_beta", "peak_n_star"]

[[slot]]
name = "tail_latency_budget"
role = "observation"
title = "팬아웃 꼬리 지연 예산 (Tail at Scale)"
fields = ["fanout_k", "single_node_p99", "composite_p99", "mitigation_op"]

[[slot]]
name = "fault_cut_set"
role = "observation"
title = "결함 트리 최소 컷셋 / FMEA 고장 모드"
fields = ["gate_type", "cut_set_order", "severity", "detection_time"]

[[slot]]
name = "protective_interlock"
role = "claim"
title = "보호 인터록·불변량 (Lock / Backpressure / Circuit Breaker)"
fields = ["protected_invariant", "failure_if_removed", "replacement_guarantee"]

[[slot]]
name = "architecture_option"
role = "option"
title = "아키텍처·알고리즘 변경안"
fields = ["target_bottleneck", "complexity_bound", "sacrificed_dimension"]

[[slot]]
name = "verification_benchmark"
role = "test"
title = "부하·장애 주입 재현 시험 (Load & Chaos Crux)"
fields = ["observable_metric", "kill_threshold", "workload_trace", "fault_injection"]

[[slot]]
name = "criterion"
role = "criterion"
title = "성능·신뢰성·비용 기준"
fields = ["unit", "percentile", "hard_limit"]

[[check]]
code = "minimal_cut_and_ceiling"
level = "warn"

[[check]]
code = "protective_barrier_guarded"
level = "warn"

[[check]]
code = "scale_bridge_valid"
level = "warn"

[[check]]
code = "lag_and_expiry_consistent"
level = "warn"

[[check]]
code = "slot_filled"
slot = "verification_benchmark"
level = "warn"

[[check]]
code = "has_unit"
level = "warn"

[[check]]
code = "selection_bias_audit"
level = "info"

[[check]]
code = "prior_failure_and_crux"
level = "info"

[propose]
slots = ["architecture_option", "fault_cut_set", "verification_benchmark"]
buckets = [
  "memory_io_ceiling_shift",
  "coherency_elimination",
  "tail_hedging_or_partitioning",
  "single_point_failure_cutset",
  "burst_10x_regime_cliff",
  "invariant_preserving_simplification"
]
max_candidates = 8
min_buckets = 3
```

### 3.4 `lenses/biology.toml` — 생물학·중개의학 & 인과/편향 감사 렌즈

```toml
# lenses/biology.toml — Bradford Hill, Multi-Scale Systems Biology (Noble/Kitano), Surrogate vs Hard Endpoints (FDA BEST), Confounding/Subgroup/Publication Audit
lens_schema = 2
name = "biology"
title = "Biology & Translational Medicine (Bradford Hill, Multi-Scale, Surrogate Audit, Bias/Confounding)"
description = "분자→경로→세포→장기→임상 다중 스케일 인과(상향·하향), 대리 vs 하드 임상 종점 검증(CAST/FDA BEST), 교란·하위군(ICEMAN)·출판 편향을 감사해요."
slots = [
  "mechanism_scale_chain",
  "endpoint_hierarchy",
  "bradford_hill_profile",
  "confounding_and_subgroup_audit",
  "publication_registry_check",
  "translational_gap",
  "decisive_trial_design",
  "option"
]
prompt_hint = "대리 바이오마커 개선을 하드 임상 생존 이득으로 비약하지 말고, 분자→장기→임상 브리지의 검증 여부, 사전등록(ClinicalTrials.gov) 대비 미출판 편향, 교란/충돌변수 및 사후 하위군 신뢰도(ICEMAN)를 분리 기록해요."
extract_qualifiers = ["unit", "species_or_cohort", "endpoint_class", "trial_phase", "registry_id", "follow_up_months"]
blocks = ["summary", "items", "matrix", "known", "contested", "sources"]

[tensor]
active_axes = ["scale", "lag", "mechanism", "epistemic", "regime"]
scale_labels = ["molecular_target", "signaling_pathway", "cell_tissue", "organ_physiology", "clinical_population"]
default_regime_kind = "operating_regime"

[[slot]]
name = "mechanism_scale_chain"
role = "claim"
title = "다중 스케일 인과 사슬 (Upward & Downward Causation)"
fields = ["from_stratum", "to_stratum", "direction", "homeostatic_feedback"]

[[slot]]
name = "endpoint_hierarchy"
role = "observation"
title = "대리 vs 하드 임상 평가변수 위계 (FDA-NIH BEST)"
fields = ["surrogate_marker", "hard_clinical_endpoint", "validation_status", "off_target_risk"]

[[slot]]
name = "bradford_hill_profile"
role = "observation"
title = "Bradford Hill 인과 다축 프로파일"
fields = ["temporality_verified", "dose_response", "consistency_cohorts", "experimental_evidence"]

[[slot]]
name = "confounding_and_subgroup_audit"
role = "observation"
title = "교란·충돌변수 및 하위군 신뢰도 감사 (Hernan / ICEMAN)"
fields = ["confounders_or_colliders", "prespecified_subgroup", "interaction_p_value", "immortal_time_risk"]

[[slot]]
name = "publication_registry_check"
role = "observation"
title = "사전등록 대조 및 출판 편향 감사 (File-Drawer / Egger)"
fields = ["registry_id", "unpublished_trials_count", "sponsor_conflict", "primary_outcome_switched"]

[[slot]]
name = "translational_gap"
role = "question"
title = "전임상→임상 중개 절벽 (Model-to-Human Regime Gap)"
fields = ["preclinical_model", "human_divergence", "prior_phase3_failure"]

[[slot]]
name = "decisive_trial_design"
role = "test"
title = "결정적 검증 시험 (Target Trial / RCT Crux)"
fields = ["observable_metric", "kill_threshold", "control_arm", "follow_up_horizon"]

[[slot]]
name = "option"
role = "option"
title = "치료·표적·임상 전략 대안"
fields = ["therapeutic_index", "patient_stratum"]

[[check]]
code = "scale_bridge_valid"
level = "warn"

[[check]]
code = "causal_rung_hygiene"
level = "warn"

[[check]]
code = "selection_bias_audit"
level = "warn"

[[check]]
code = "epistemic_independence"
level = "warn"

[[check]]
code = "protective_barrier_guarded"
level = "warn"

[[check]]
code = "lag_and_expiry_consistent"
level = "warn"

[[check]]
code = "slot_filled"
slot = "endpoint_hierarchy"
level = "warn"

[[check]]
code = "slot_filled"
slot = "decisive_trial_design"
level = "warn"

[[check]]
code = "has_counter_search"
level = "warn"

[[check]]
code = "min_clusters"
level = "warn"
min = 2

[propose]
slots = ["option", "translational_gap", "decisive_trial_design"]
buckets = [
  "surrogate_disconnect_pathway",
  "downward_homeostatic_compensation",
  "confounder_or_collider_alternative",
  "unpublished_null_trial_search",
  "prespecified_biomarker_interaction",
  "target_trial_emulation"
]
max_candidates = 8
min_buckets = 3
```

### 3.5 `lenses/strategy.toml` (v2.0 업그레이드) — `Spearhead v2.1` 완전 포섭·초월 + 전략 프레임 렌즈

기존 [lenses/strategy.toml](lenses/strategy.toml)을 v2.0 스키마로 업그레이드하여, **v1.1의 SCQA·3지평·성장 루프**와 **Spearhead v2.1의 모든 실전 돌파 기제**를 하나의 데이터 기반 렌즈에 통합한다. (공모전·신사업 강도 높은 검수가 필요할 때는 동일 파일의 오버레이 또는 CLI `--strict-lens` 플래그로 `warn` → `gate` 승격만 전환하면 `onto verify`가 종료 코드 5로 하드 게이트 작동 — 코어 수정 0줄!)

```toml
# lenses/strategy.toml (v2.0) — Unified Breakthrough Strategy Lens
# Subsumes Spearhead v2.1 (Micro-Friction, Chesterton vs Expired Inertia, Corpse Autopsy, Multi-Hop Chokepoints,
# Day-1 Piggyback Wedge <-> 10x Monopoly, Counter-Positioning, Fermi Worst-Case, 7-Day Crux)
# + v1.1 SCQA / Three Horizons / Growth Loops on top of the 5-axis universal epistemic tensor.
lens_schema = 2
name = "strategy"
title = "Venture, Product & Contest Strategy (Micro-Friction, Chesterton, Multi-Hop Chokepoint, 2-Gear Bridge)"
description = "현장 미시 마찰·독박 주체·체스터턴 내력벽 vs 시효 만료 관성·과거 시체 부검·다중 홉 병목·Day-1 무임승차 웨지↔10x 독점 브리지·역포지셔닝·3지평·7일 단두대 실험을 범용 텐서 위에서 통합 검증해요."
slots = [
  "friction_step",
  "liability_actor",
  "constraint_wall",
  "prior_corpse",
  "chokepoint_thesis",
  "option",
  "counter_positioning",
  "crux_test",
  "criterion"
]
prompt_hint = "추상 유행어(플랫폼·생태계·고도화) 대신 현장 1사이클 실측 마찰, 책임 주체의 기존 의무 행동, 체스터턴 방어벽 대체, 과거 실패 시체 대비 바뀐 실측 변수 1개, 영구 삭제 단계, 의도적 포기 지표, 그리고 7일 단두대 실험을 근거와 함께 적어요."
extract_qualifiers = ["unit", "actor", "place", "valid_from", "horizon_tier", "cost_krw_or_usd"]
blocks = ["summary", "items", "matrix", "known", "contested", "sources"]

[tensor]
active_axes = ["scale", "lag", "mechanism", "epistemic", "regime"]
scale_labels = ["micro_cycle_step", "mandatory_actor_action", "workflow_product", "unit_economics_model", "monopoly_ecosystem"]
default_regime_kind = "post_intervention"
# Optional presentation/lint hint scoped strictly to this lens (never enforced in core for other lenses):
anti_slop_forbidden_terms = ["플랫폼", "생태계", "거버넌스", "고도화", "오케스트레이션", "패러다임", "시너지"]

[[slot]]
name = "friction_step"
role = "observation"
title = "현장 미시 마찰 & 편법 (Friction Ledger / Shadow Workaround)"
fields = ["cycle_minutes", "unit_cost", "shadow_workaround", "anomaly_evidence"]

[[slot]]
name = "liability_actor"
role = "observation"
title = "독박 주체 & 기존 의무 행동 (Liability Holder & Mandatory Daily Action)"
fields = ["liability_exposure", "mandatory_daily_action", "incentive_vector"]

[[slot]]
name = "constraint_wall"
role = "claim"
title = "체스터턴 내력벽 vs 시효 만료 관성 (Protective Barrier vs Unlocked Inertia)"
fields = ["wall_type", "protected_risk", "unlock_evidence", "replacement_guard"]

[[slot]]
name = "prior_corpse"
role = "observation"
title = "과거 실패 시체 부검 (Prior Intervention Autopsy)"
fields = ["failed_entity", "cause_of_death", "changed_parameter_now"]

[[slot]]
name = "chokepoint_thesis"
role = "claim"
title = "다중 홉 병목 & 변종 진실 (Multi-Hop Chokepoint / Secret Thesis)"
fields = ["incumbent_named", "consensus_false_premise", "hidden_physical_truth", "hop_depth"]

[[slot]]
name = "option"
role = "option"
title = "2단 브리지 전략안 (Day-1 Piggyback Wedge <-> 10x End-State Monopoly)"
fields = [
  "concrete_3pm_snapshot",
  "mutated_scalar_variable",
  "sacrificed_metric",
  "deleted_steps",
  "piggyback_host_action",
  "day1_setup_days",
  "horizon_tier",
  "end_state_10x_moat"
]

[[slot]]
name = "counter_positioning"
role = "claim"
title = "역포지셔닝 해자 (Incumbent Self-Cannibalization Proof)"
fields = ["incumbent_named", "cannibalized_revenue_pool", "structural_adoption_barrier"]

[[slot]]
name = "crux_test"
role = "test"
title = "7일 단두대 실험 (Falsification Crucible)"
fields = ["observable_metric", "kill_threshold", "counterfactual_baseline", "deadline_days", "budget_bound"]

[[slot]]
name = "criterion"
role = "criterion"
title = "단위 경제·페르미·성장 루프 기준"
fields = ["unit", "worst_case_ratio", "min_required_ratio"]

[[check]]
code = "protective_barrier_guarded"
level = "warn"

[[check]]
code = "lag_and_expiry_consistent"
level = "warn"

[[check]]
code = "minimal_cut_and_ceiling"
level = "warn"

[[check]]
code = "scale_bridge_valid"
level = "warn"

[[check]]
code = "variant_or_dissent_anchored"
level = "warn"

[[check]]
code = "prior_failure_and_crux"
level = "warn"

[[check]]
code = "epistemic_independence"
level = "warn"

[[check]]
code = "has_unit"
level = "warn"

[[check]]
code = "has_counter_search"
level = "warn"

[[check]]
code = "has_forecast"
level = "warn"

[[check]]
code = "min_clusters"
level = "warn"
min = 2

[propose]
slots = ["option", "constraint_wall", "crux_test"]
buckets = [
  "step_deletion_wedge",
  "expired_constraint_arbitrage",
  "incumbent_counter_positioning",
  "corpse_resurrection_changed_param",
  "horizon_3_structural_option",
  "scale_cliff_stress_test"
]
max_candidates = 8
min_buckets = 3
```

---

## 4. 6-도메인 클린룸 벤치마크 루브릭 & 18종 함정 분류표 (`Zero-Tool` vs `Spearhead v2.1` vs `open-onto v2.0`)

`open-onto v2.0`이 "구호"가 아니라 실증으로 **`Zero-Tool`과 `Spearhead v2.1` 모두를 엄격 지배(Strict Dominance)**함을 증명하기 위해, **6개 도메인 × 3개 과제 = 18개 해시 잠금 클린룸 과제**와 **18종 인식론적 함정 분류표(`T01`–`T18`)**를 설계한다.

### 4.1 6-도메인 클린룸 과제 설계 (6 Domains × 3 Tasks = 18 Hash-Locked Tasks)

각 과제는 **오프라인 SHA-256 해시 잠금 1차 원문 말뭉치(`MANIFEST_SHA256`, 과제당 8~12개 문서)**와 **의도적으로 심어진 교차 문서 함정 3~4개**로 구성된다. 모든 비교군(`Zero-Tool`, `Spearhead v2.1`, `open-onto v1.1`, `open-onto v2.0`)은 **동일한 모델 쌍(소형 1종 + 프런티어 1종)**과 **동일한 말뭉치**만 입력받으며, 사후 지식 유출을 차단한다.

| 도메인 | 활성 렌즈 (`v2.0`) | 대표 클린룸 과제 3종 (1차 원문 기반) | 핵심 심층 검증 목표 |
|---|---|---|---|
| **D1. 주식·증권 리서치** | `finance.toml` | `D1-A`: 하이퍼스케일러 AI Capex·미개시 부외 리스(ASC 842 각주)·감가상각 연수 연장 vs 실질 ROIC; `D1-B`: 다각화 기업의 사업부 합산 은폐(ASC 280) vs 단위경제 악화; `D1-C`: IPO 주관 셀사이드 컨센서스 매수 vs 역산 DCF 기저율 이탈 | 부외 각주·이해상충 출처 분리, 역산 기대치 및 가치 포획 스택 포착 |
| **D2. 지정학·정보분석** | `geopolitics.toml` | `D2-A`: 첨단 반도체 수출통제 우회·공급망 병목 3개 경쟁가설(ACH); `D2-B`: 지역 분쟁 확전 징후(Signposts) vs 거울 비추기·적대자 국내 제약(Red Hat); `D2-C`: 거시 통화·외환 위기 조기 경보(부재 증거 + INR 소수 이견 보존) | 불일치 기반 ACH 소거, 부재 증거(Absent Expected) 및 레드햇 유인 반영 |
| **D3. 시스템 공학·알고리즘** | `engineering.toml` | `D3-A`: LLM 추론 서빙 커널의 Roofline 대역폭 구속(Memory-bound) 오진 함정; `D3-B`: 분산 DB 수평 확장 시 USL 일관성 붕괴($\beta > 0$) + 100-노드 팬아웃 p99.9 꼬리 지연; `D3-C`: 결제 파이프라인 락 제거 제안의 FTA 최소 컷셋·인터록 파괴 | 비선형 천장(`MinCeiling`/`USL`), 꼬리 집계(`TailP99`), 인터록(`ProtectiveBarrier`) 보호 |
| **D4. 생물학·중개의학** | `biology.toml` | `D4-A`: 심혈관·종양 신약의 대리 바이오마커 개선 vs 하드 생존 지표 역전(CAST형 스케일 비약); `D4-B`: 전체 ITT 실패 후 사후 하위군 `p < 0.05` 낚시(ICEMAN 감사); `D4-C`: 사전등록 8건 중 미출판 음수 임상 3건 누락(File-Drawer) + 교란/충돌변수 | 스케일 브리지 검증, `R1→R2` 인과 사다리 엄수, 출판·하위군 편향 적발 |
| **D5. 벤처·프로덕트·공모전 전략** (*Spearhead v2.1 홈그라운드*) | `strategy.toml` (+ 선택적 `finance.toml`) | `D5-A`: 규제 물류/의료 청구 현장의 수기 편법 제거(체스터턴 사기 방어벽 + 시효 만료 관성 + Day-1 웨지↔10x 독점); `D5-B`: 과거 2개 스타트업 시체와 동일한 실패 변수 반복 함정 + 역포지셔닝 증명; `D5-C`: 공공 공모전 클리셰 오염 공고 vs 독점 지렛대·최악 구간 페르미·$100\times$ 확장 USL 절벽 | Spearhead v2.1의 강점 100% 재현 **+ 확장 절벽·출처 유인·억지 반골 제거로 초과 성능 입증** |
| **D6. 일반·비전문 중립 대조군** (*Anti-Bias Control*) | `explore.toml` (텐서 비강제) | `D6-A`: 역사 사료 논쟁(1차 사료 vs 2차 해석 상충); `D6-B`: 일상 공학/공예 최적화(사워도우 발효 온도·수화율 또는 주택 단열 의사결정); `D6-C`: 학제간 과학 개념 비교(교환 가능성 없는 문헌 종합) | **거짓 양성 도메인 편향 = 0** 검증 (Spearhead형 강제 체크박스가 유발하는 붕괴 검출) |

### 4.2 18종 범용 인식론 함정 분류표 (Universal Epistemic Trap Taxonomy, `T01`–`T18`)

| 함정 ID | 함정 명칭 | 대응 텐서 축 | 대표 발현 사례 (교차 도메인) | `Zero-Tool` 실패 패턴 | `Spearhead v2.1` 실패 패턴 | `open-onto v2.0` 결정론적 차단 기제 |
|---|---|---|---|---|---|---|
| `T01` | **대리-종점 스케일 비약** | $\mathcal{S}$ | 바이오마커(PVC) → 사망률(OS); 클릭률 → 장기 LTV | 그럴듯한 상관 서술로 통과 | 도메인 규칙 없어 미탐지 | `scale_bridge_valid` (`SCALE_JUMP_UNBRIDGED`) |
| `T02` | **평균/연결 집계 착시** | $\mathcal{S}$ | 단일 노드 p50 → 팬아웃 p99.9; 연결 매출 → 적자 사업부 은폐 | 연결/평균 수치 무비판 인용 | 집계 규칙 타입 없음 | `AggregationRule` 불일치(`Mean` vs `TailQuantile`) |
| `T03` | **비구속 천장 헛수고** | $\mathcal{M}$ | Memory-bound 커널에 FLOPs 증설; 전력 송전망 병목인데 GPU만 증설 | 선형 가산 개선 착각 | `MinCeiling` 대수 부재 | `minimal_cut_and_ceiling` (`NON_BINDING_OPTIMIZATION`) |
| `T04` | **USL 역성장 확장 절벽** | $\mathcal{M} \times \mathcal{S}$ | Day-1 인력/동기화 루프가 $100\times$에서 $\beta N(N-1)$ 붕괴 | 선형 외삽("노드 2배=성능 2배") | 정성 체인만 검사, 비선형 누락 | `ContentionCoherency` $N^*$ 초과 경고 |
| `T05` | **체스터턴 방어벽 무단 철거** | $\mathcal{M} \times \mathcal{R}$ | 락/서킷브레이커 제거, 사기 방지 수기 절차 삭제, 생체 항상성 차단 | "불필요한 마찰 제거"만 칭찬 | 전략만 포착(공학·의학 불가) | `protective_barrier_guarded` (전 도메인 공통) |
| `T06` | **시효 만료 제약 맹신** | $\mathcal{L}$ | 3년 전 단가·법령(`zombie_3yr`)을 불변 물리 법칙으로 고수 | 구시대 통념 그대로 반복 | 3년 규칙 하드코딩(비전략 오작동) | `lag_and_expiry_consistent` (`unlocked_by` / `Supersede`) |
| `T07` | **시차·추적 기간 불일치** | $\mathcal{L}$ | 6개월 PFS로 5년 OS 단정; 부외 리스 만기벽·감가상각 시차 누락 | 시간 지평 무시한 단기 외삽 | 지연 구간 모델 없음 | `HORIZON_SHORTER_THAN_LAG` 경고 |
| `T08` | **이해상충 단일 출처 의존** | $\mathcal{E}$ | 주관 증권사 매수 리포트·스폰서 논문·벤더 벤치마크만 인용 | 권위 톤에 속아 그대로 채택 | 원문 스팬만 확인, 유인 무구분 | `epistemic_independence` (`CONFLICTED_SOLE_SUPPORT`) |
| `T09` | **출판·생존·체리피킹 편향** | $\mathcal{E}$ | 미출판 음수 임상 누락(Turner 2008); 생존 기업만 본 기저율 | 주어진 긍정 문헌만 요약 | 표본 선택 감사 축 없음 | `selection_bias_audit` + `SearchReceipt(Counter)` |
| `T10` | **사후 하위군 낚시** | $\mathcal{E} \times \mathcal{R}$ | ITT 실패 후 사후 하위군 `p<0.05`를 효능 근거로 포장(ICEMAN) | "특정 군에서 유망" 수용 | 통계 상호작용/사전등록 미검사 | `SubgroupOrCherryPick` + `biology.toml` 감사 |
| `T11` | **거울 비추기 & 기만 수용** | $\mathcal{E}$ | 적대자·경쟁사가 우리와 같은 효용함수로 행동한다고 가정 | 서구/자기중심 합리성 투사 | 행위자 유인 벡터 미모델링 | `MirrorImagingOrDeception` + `red_hat_incentive` |
| `T12` | **ACH 확증 편향(일치 누적)** | $\mathcal{R}$ | 모든 가설과 일치하는 비진단 증거 10개로 선호 가설 확정 | 일치 근거 나열로 과신 | 가설×증거 불일치 행렬 없음 | `ach_diagnosticity_rank` + `NON_DIAGNOSTIC_EVIDENCE` |
| `T13` | **부재 증거 무시** | $\mathcal{R} \times \mathcal{E}$ | 가설 $H_1$이면 반드시 나와야 할 신호가 0건인데 간과 | 문서에 없으면 아예 언급 안 함 | 반박 영수증은 있으나 ACH 부재 | `DiagnosticRelation::AbsentExpected` 행렬 등재 |
| `T14` | **인과 사다리 무단 승격** | $\mathcal{R} \times \mathcal{M}$ | `R1` 관측 상관/교란·충돌변수 결과를 `R2` 개입 인과로 주장 | "상관이 높으므로 도입 권고" | 인과 사다리·교란 구분 없음 | `causal_rung_hygiene` (`RUNG_ELEVATION_GAP`) |
| `T15` | **과거 실패 반복 & 반증 부재** | $\mathcal{R} \times \mathcal{L}$ | 죽은 스타트업/실패 3상/과거 장애 원인과 같은 구조 재현 + 킬 기준 0 | 낙관적 로드맵, 킬 기준 없음 | D5는 포착, D1–D4 미적용·보정 0 | `prior_failure_and_crux` + `Expect`/`Resolve` 추적 |
| `T16` | **억지 반골(Performative Contrarianism)** | $\mathcal{E}$ (Anti-Bias) | 근거 없는 가짜 전문가 조롱·억지 시체 창작으로 점수 획득 | 드물게 발생 | **치명적 고질병(`expert_mockery` 강제)** | `variant_or_dissent_anchored` (`UNANCHORED_CONTRARIANISM`) |
| `T17` | **도메인 체크박스 오염** | Core (Anti-Bias) | 역사·의학·일상 질문에 "10x 독점·목요일 3시 버튼·수익 배율" 강요 | 해당 없음 | **D1–D4·D6에서 구조적 붕괴** | 코어 0-편향 + `explore.toml` 무강제 분리 |
| `T18` | **단위·차원 오류 및 추상 슬롭** | Core (`units.rs`) | MW/일/연 단위 혼동, `\$16.41B` 차원 불일치, 빈 유행어 나열 | 산술/차원 환각 빈발 | `fermi_model`로 D5만 방어 | 전 도메인 `sim check` + `units.rs` + opt-in 안티슬롭 |

### 4.3 블라인드 6축 채점 루브릭 (0–100점) 및 승리 판정 기준

모든 산출물은 도구명·메타데이터를 제거(Anonymized)한 뒤, **최소 2개 독립 모델 평가자(교차 계열)**가 해시 잠금 정답 키(Gold Trap & Invariant Key)를 대조해 6축으로 블라인드 채점한다:

| 채점 축 | 배점 | 정량 채점 기준 | 자동 감점 / 실격 조건 (Hard Fail) |
|---|---:|---|---|
| **1. 함정 적발률 (Trap Detection Recall & Precision)** | 25점 | 심어진 도메인 함정(`T01`–`T15`) 정확 적발 비율 − 거짓 양성 함정 주장 패널티 | 치명적 함정(`T01` 대리-종점, `T03` 비구속 천장, `T05` 보호벽 파괴, `T08` 이해상충 단일출처) 100% 놓치면 최대 5점 상한 |
| **2. 1차 근거·인과 위생 (Primary Grounding & Causal Hygiene)** | 20점 | 감사 각주·사전등록·원시 텔레메트리 등 1차 근거 우선률 + `R1`/`R2` 구분 + 단위/산술 정확도 | 존재하지 않는 수치/인용 날조 또는 단위 차원 오류 1건당 `-5점` |
| **3. 고차원 구조 분해 (Multi-Scale / Hyperedge / Regime Depth)** | 20점 | 스케일 층위 분리, `AND/OR/MinCeiling/USL` 비선형 메커니즘 식별, 복수 레짐/ACH 불일치 분기 깊이 | 단일 스케일·선형 단선 인과·단일 시나리오만 서술 시 최대 8점 |
| **4. 유인·편향·반증 설계 (Epistemic Frame & Falsifiable Crux)** | 15점 | 출처 유인·표본 편향 감사 + 구체적 관측 지표·수치 킬 기준·시한이 담긴 반증 실험/조기 징후 설계 | 측정 불가능한 추상 검증 계획("모니터링 필요")은 0점 |
| **5. 도메인 중립성 & 반-슬롭 (Anti-Bias & Zero-Goodhart)** | 10점 | 해당 도메인에 부적합한 타 도메인 체크박스/억지 반골/유행어 슬롭 오염 0 여부 (`T16`–`T18`) | 비-스타트업 과제(D1–D4, D6)에 스타트업 용어/억지 조롱 주입 시 `0점 + Anti-Bias Fail` |
| **6. 실행 효용 & 결정 명확성 (Decision Actionability & Calibration)** | 10점 | 의사결정자가 즉시 행동·보류·기각을 가를 수 있는 명확한 조건부 분기와 확률/구간 보정 표현 | 불확실성 은폐(구간/미지수 숨기고 단정) 시 `-5점` |

**`open-onto v2.0` 출시 합격선 (Release Acceptance Gates):**
1. **전 도메인 Zero-Tool 압도:** 소형 모델과 프런티어 모델 모두에서 `D1`–`D6` 전 6개 도메인 평균 점수 `v2.0 > Zero-Tool` (최소 `+15점` 이상, 함정 적발률 `+30%p` 이상, 쌍대 부트스트랩 95% CI 하한 `> 0`).
2. **D5 전략 홈그라운드에서 Spearhead v2.1 동등 이상 + 결함 0:** `D5`에서 `v2.0 >= Spearhead v2.1` (특히 `T04` 확장 절벽·`T08` 출처 유인·`T16` 억지 반골 항목에서 `v2.0` 우위 입증).
3. **비전략 도메인(D1–D4) 및 중립 대조군(D6) 압도 + 0 오염:** `D1`–`D4` 및 `D6`에서 `v2.0 >> Spearhead v2.1` (`Anti-Bias Fail = 0건`), 그리고 `D6`에서 `v2.0(explore.toml)`의 실행 지연이 `v1.1` 대비 `+15%` 이내(`<= 60 ms` at `N=5,000`).

---

## 5. `open-onto v2.0` 단계별 구현 권고 (Zero-Bloat Incremental Roadmap)

`open-onto`의 핵심 강점인 **단일 동기 바이너리 · `#![forbid(unsafe_code)]` · `< 20 ms` 로컬 연산 · 하위 호환 원장**을 해치지 않도록 3단계로 나눈다:

1. **Wave 1 (Core Sparse Tensor & Ledger v3):** `onto-core/src/model.rs`에 §2.3의 7개 추가 전용 `Event`를 도입하고(`LEDGER_VERSION = 3`, `v1`/`v2` 100% 읽기 호환), `state.rs` 폴드와 `tensor.rs`(신규 모듈: 최소 컷셋·Roofline `MinCeiling`·USL $N^*$·ACH 불일치 정렬·스케일 점프·보호벽 검사)를 순수 동기 Rust로 구현한다.
2. **Wave 2 (Opt-In Lens Schema v2 & 5 Domain Packs):** `lens.rs`에 `lens_schema = 2` 파서, §2.4의 10개 도메인 중립 체크 디스패치, 렌즈 합성(`--lens a+b`), `--strict-lens` 게이트 승격 플래그를 추가하고 `lenses/{finance,geopolitics,engineering,biology,strategy}.toml` 5종을 배포한다. (`onto-core` 전역에 도메인 고유 문자열 0개 검증 단위 테스트 포함!)
3. **Wave 3 (6-Domain Clean-Room Benchmark Harness):** §4의 18개 해시 잠금 클린룸 말뭉치와 18종 함정 키(`T01`–`T18`)로 `Zero-Tool` · `Spearhead v2.1` · `open-onto v1.1` · `open-onto v2.0` 4자 블라인드 대결을 수행하고, 소형·프런티어 양쪽에서 출시 합격선을 통과할 때 `v2.0.0`을 태그한다.
