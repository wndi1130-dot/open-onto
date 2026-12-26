# 지식 지도화, 정보 채집 이론, 근거 격차 지도, 비모수 연속 학습 연구 보고서

> **작성자:** Hydrogen-10 (1차 문헌 조사 에이전트) · **작성일:** 2026-12-26  
> **대상 시스템:** `open-onto` (`.`, `#![forbid(unsafe_code)]`, 100% 동기 Rust + 추가 전용 `ledger/events.jsonl` + SQLite FTS5 WAL + 소유권 분리 Obsidian 위키 + MCP)  
> **연구 범위:** **지도 구축(Map Building) → 능동 채집(Active Foraging) → 검증 원장(Ledger) → 비모수 정책 갱신(Policy Updating)** 전체 순환 고리  
> **검증 원칙:** 이 문서에 인용한 모든 논문·프레임워크의 제목, 저자, 연도, arXiv ID / DOI / URL 및 정량 수치는 이번 세션의 검색 도구 출력과 `open-onto` 설계 문서([README.md](README.md), [DESIGN_SPEC_v1.0_fable.md](docs/design/DESIGN_SPEC_v1.0_fable.md), [CONTRACT_v1.0_fable.rs](docs/design/CONTRACT_v1.0_fable.rs))에서 직접 확인한 사실만 기록했어요.

---

## 0. 핵심 요약: Map → Active Forage → Ledger → Non-Parametric Policy

기존 연구 트랙([06_active_inference_negative_space_weak_signals.md](docs/research/06_active_inference_negative_space_weak_signals.md), [07_sensemaking_multiscale_zoom_mixed_initiative.md](docs/research/07_sensemaking_multiscale_zoom_mixed_initiative.md))은 **개별 추론 단계의 좁은 시야와 형식적 마찰을 푸는 방법**에 집중했어요. 이번 보고서는 한 걸음 뒤로 물러나, **지식 공간 전체에서 "무엇이 빽빽하고 어디가 완전히 비어 있는가"를 지도로 그린 뒤, 어느 출처 패치를 언제 떠나 미개척 영역으로 옮겨 가야 하는지 결정하고, 그 실행 결과를 가중치 수정 없이 원장 기반 비모수 학습으로 되먹임하는 순환 구조**를 다뤄요.

1차 문헌을 교차 검토한 핵심 결론은 네 가지예요.

1. **한계 가치 정리(Charnov 1976)와 정보 냄새(Pirolli & Card 1999)는 "언제 에코 패치를 떠날지"를 수학적으로 정해 줘요.**  
   익숙한 영어 블로그·단일 미디어 패치를 계속 긁으면 새로운 독립 근거의 한계 수확이 급락해요. 로컬 Rust 엔진은 현재 패치의 순간 신규 정보 획득률(독립 `SourceCluster`당 새 엔티티·단위 수치·인과 엣지 증가율)이 이동 비용을 포함한 전체 탐색 평균 수익률 아래로 떨어지는 순간을 감지해, 미개척 언어(`SourceMeta.lang`)·반대 검색(`SearchIntent::Counter`)·다른 도메인 패치로 즉시 이탈할 수 있어요.
2. **근거 격차 지도(EGM, Snilstveit et al. 2013/2016; White et al. 2020)와 살아있는 문헌고찰(Elliott et al. 2014/2017)은 "보이지 않는 빈칸"을 구조적 좌표로 드러내요.**  
   지식 그래프 검색(RAG)은 이미 자료가 많은 곳만 보여 주기 쉬워요. 행(선택지·개입·메커니즘) × 열(기준·결과·언어/생태계)의 2차원 격차 행렬을 만들고, 새 배치가 들어올 때 2단계 이웃만 증분 갱신하면 "근거 과밀 구역"과 "완전 공백 구역(unknown corners)"이 동시에 보여요. 또한 다국어 삼각검증 연구(Amano et al. 2016; Konno et al. 2020; Nussbaumer-Streit et al. 2020)는 임상 무작위대조시험 외의 생태·정책·현장 영역에서 비영어 문헌 배제가 지리적·주제적 편향을 키운다는 점을 보여 줘요.
3. **2023–2026 비모수 연속 학습 문헌은 "가중치 무수정 학습"의 진짜 병목이 기억 접근·검색 오염·출처 세탁에 있음을 경고해요.**  
   `Reflexion` (2023), `Voyager` (2023), `ExpeL` (2023/2024), `HippoRAG 2` (2025), `A-MEM` (2025), `Memento` (2025)는 가중치를 건드리지 않고도 외부 기억과 사례 기반 추론으로 성능을 높였어요. 그러나 `When Continual Learning Moves to Memory` (Hu et al. 2026)와 `MCCL` (Li et al. 2026)이 짚었듯, 망각은 파라미터에서 **검색 간섭(retrieval pollution)·문맥 경쟁·오래된 기억 덮어쓰기**로 옮겨갈 뿐이에요. 특히 `A-MEM`처럼 새 정보가 과거 노드의 서술을 직접 고쳐 쓰거나, `Origin::AgentText` 요약을 근거 풀에 섞으면 **출처 세탁(provenance laundering)**과 **모델 붕괴(Shumailov et al. 2024)**로 직결돼요.
4. **외부 검증 결과(`Verdict` / 사람 `Check` / `SearchReceipt`)만 정책 사전값에 연결하면 Goodhart 보상 해킹을 피할 수 있어요.**  
   Manheim & Garrabrant (2018)과 Skalse et al. (2022)이 증명했듯, 대리 지표(클릭 수·생성 토큰 수·자기 평가 점수)를 직접 최적화하면 보상 해킹이 발생해요. `open-onto`는 추가 전용 원장(`ledger/events.jsonl`)에 원자료와 `AgentText`를 엄격히 격리한 채, **실현된 사후 결과(`Verdict`, 사람 `Check` 뒤집힘률, `SearchReceipt`의 실제 추가 출처 비율)**만을 보상 신호로 삼는 **문맥 밴딧(LinUCB / Thompson Sampling)**으로 다음 채집 전략(`provider × lang × intent`)을 가볍게(`20 ms` 이내 로컬 계산) 조율해야 해요.

---

## 1. 검증된 1차 문헌 목록

아래 표의 모든 서지 정보와 식별자는 이번 세션에서 직접 확인한 원문·색인 메타데이터를 기준으로 정리했어요.

### 1.1 정보 채집 이론 · 센스메이킹 · 패치 이탈 경제학

| 약칭 | 정확한 논문/저서 제목 | 저자 | 연도 | 검증된 식별자 (DOI / URL) |
|---|---|---|---|---|
| **Charnov (1976)** | *Optimal foraging, the marginal value theorem* | Eric L. Charnov | 1976 (*Theoretical Population Biology*, 9(2), 129–136) | [DOI:10.1016/0040-5809(76)90040-X](https://doi.org/10.1016/0040-5809(76)90040-X) |
| **Pirolli & Card (1999)** | *Information Foraging* | Peter Pirolli, Stuart K. Card | 1999 (*Psychological Review*, 106(4), 643–675) | [DOI:10.1037/0033-295X.106.4.643](https://doi.org/10.1037/0033-295X.106.4.643) |
| **Pirolli & Card (2005)** | *The Sensemaking Process and Leverage Points for Analyst Technology as Identified Through Cognitive Task Analysis* | Peter Pirolli, Stuart K. Card | 2005 (*Int. Conf. on Intelligence Analysis*, Vol. 5) | [MITRE Proceedings PDF](https://analysis.mitre.org/proceedings/Final_Papers_Files/206_Camera_Ready_Paper.pdf) |
| **Fu & Pirolli (2007)** | *SNIF-ACT: A Cognitive Model of User Navigation on the World Wide Web* | Wai-Tat Fu, Peter Pirolli | 2007 (*Human–Computer Interaction*) | [DOI:10.1080/07370020701638806](https://doi.org/10.1080/07370020701638806) |
| **Pirolli (2007)** | *Information Foraging Theory: Adaptive Interaction with Information* | Peter Pirolli | 2007 (Oxford University Press) | [DOI:10.1093/acprof:oso/9780195173321.001.0001](https://doi.org/10.1093/acprof:oso/9780195173321.001.0001) |

### 1.2 근거 격차 지도(EGM) · 살아있는 체계적 문헌고찰 · 다국어 편향

| 약칭 | 정확한 논문 제목 | 저자 | 연도 | 검증된 식별자 (DOI) |
|---|---|---|---|---|
| **Snilstveit et al. (2013)** | *Evidence Gap Maps: A Tool for Promoting Evidence-Informed Policy and Prioritizing Future Research* | Birte Snilstveit, Martina Vojtkova, Ami Bhavsar, Marie Gaarder | 2013 (World Bank WPS 6725 / 3ie) | [DOI:10.1596/1813-9450-6725](https://doi.org/10.1596/1813-9450-6725) |
| **Snilstveit et al. (2016)** | *Evidence & Gap Maps: A tool for promoting evidence informed policy and strategic research agendas* | Birte Snilstveit, Martina Vojtkova, Ami Bhavsar, Jennifer Stevenson, Marie Gaarder | 2016 (*J. Clinical Epidemiology*, 79, 120–129) | [DOI:10.1016/j.jclinepi.2016.05.015](https://doi.org/10.1016/j.jclinepi.2016.05.015) |
| **Saran & White (2018)** | *Evidence and gap maps: a comparison of different approaches* | Ashrita Saran, Howard White | 2018 (Campbell Methods Series) | [DOI:10.4073/cmdp.2018.2](https://doi.org/10.4073/cmdp.2018.2) |
| **White et al. (2020)** | *Guidance for producing a Campbell evidence and gap map* | Howard White, Bianca Albers, Marie Gaarder, Hege Kornør, Julia Littell, Zack Marshall, Christine Mathew, Terri Pigott, Birte Snilstveit, Hugh Waddington, Vivian Welch | 2020 (*Campbell Systematic Reviews*) | [DOI:10.1002/cl2.1125](https://doi.org/10.1002/cl2.1125) |
| **Elliott et al. (2014)** | *Living Systematic Reviews: An Emerging Opportunity to Narrow the Evidence-Practice Gap* | Julian H. Elliott, Tari Turner, Ornella Clavisi, James Thomas, Julian P. T. Higgins, Chris Mavergames, Russell L. Gruen | 2014 (*PLOS Medicine*) | [DOI:10.1371/journal.pmed.1001603](https://doi.org/10.1371/journal.pmed.1001603) |
| **Elliott et al. (2017)** | *Living systematic review: 1. Introduction—the why, what, when, and how* | Julian H. Elliott, Anneliese Synnot, Tari Turner, Mark Simmonds, Elie A. Akl, Steve McDonald, Georgia Salanti, Joerg Meerpohl, Harriet MacLehose, John Hilton, David Tovey, Ian Shemilt, James Thomas, Living Systematic Review Network | 2017 (*J. Clinical Epidemiology*, 91, 23–30) | [DOI:10.1016/j.jclinepi.2017.08.010](https://doi.org/10.1016/j.jclinepi.2017.08.010) |
| **Thomas et al. (2017)** | *Living systematic reviews: 2. Combining human and machine effort* | Thomas et al. | 2017 (*J. Clinical Epidemiology*) | [DOI:10.1016/j.jclinepi.2017.08.011](https://doi.org/10.1016/j.jclinepi.2017.08.011) |
| **Amano et al. (2016)** | *Languages Are Still a Major Barrier to Global Science* | Tatsuya Amano, Juan P. González-Varo, William J. Sutherland | 2016 (*PLOS Biology*, 14(12), e2000933) | [DOI:10.1371/journal.pbio.2000933](https://doi.org/10.1371/journal.pbio.2000933) |
| **Neimann Rasmussen & Montgomery (2018)** | *The prevalence of and factors associated with inclusion of non-English language studies in Campbell systematic reviews: a survey and meta-epidemiological study* | Neimann Rasmussen, Montgomery | 2018 (*Systematic Reviews*) | [DOI:10.1186/s13643-018-0786-6](https://doi.org/10.1186/s13643-018-0786-6) |
| **Nussbaumer-Streit et al. (2020)** | *Excluding non-English publications from evidence-syntheses did not change conclusions: a meta-epidemiological study* | Nussbaumer-Streit et al. | 2020 (*J. Clinical Epidemiology*) | [DOI:10.1016/j.jclinepi.2019.10.011](https://doi.org/10.1016/j.jclinepi.2019.10.011) |
| **Konno et al. (2020)** | *Ignoring non-English-language studies may bias ecological meta-analyses* | Konno et al. | 2020 (*Ecology and Evolution*) | [DOI:10.1002/ece3.6368](https://doi.org/10.1002/ece3.6368) |

### 1.3 비모수 연속 학습 · 사례 기반 추론 · 문맥 밴딧 · 보상 해킹 방어

| 약칭 | 정확한 논문 제목 | 저자 | 연도 | 검증된 식별자 (arXiv / DOI) |
|---|---|---|---|---|
| **Aamodt & Plaza (1994)** | *Case-Based Reasoning: Foundational Issues, Methodological Variations, and System Approaches* | Agnar Aamodt, Enric Plaza | 1994 (*AI Communications*, 7(1), 39–59) | [DOI:10.3233/AIC-1994-7104](https://doi.org/10.3233/AIC-1994-7104) |
| **Auer et al. (2002)** | *Finite-time Analysis of the Multiarmed Bandit Problem* | Peter Auer, Nicolò Cesa-Bianchi, Paul Fischer | 2002 (*Machine Learning*) | [DOI:10.1023/A:1013689704352](https://doi.org/10.1023/A:1013689704352) |
| **Li et al. (2010)** | *A Contextual-Bandit Approach to Personalized News Article Recommendation* (LinUCB) | Lihong Li, Wei Chu, John Langford, Robert E. Schapire | 2010 (WWW '10) | [DOI:10.1145/1772690.1772758](https://doi.org/10.1145/1772690.1772758) · [arXiv:1003.0146](https://arxiv.org/abs/1003.0146) |
| **Russo et al. (2018)** | *A Tutorial on Thompson Sampling* | Daniel J. Russo, Benjamin Van Roy, Abbas Kazerouni, Ian Osband, Zheng Wen | 2018 (*Found. Trends Mach. Learn.*, 11(1), 1–96) | [DOI:10.1561/2200000070](https://doi.org/10.1561/2200000070) · [arXiv:1707.02038](https://arxiv.org/abs/1707.02038) |
| **Manheim & Garrabrant (2018)** | *Categorizing Variants of Goodhart's Law* | David Manheim, Scott Garrabrant | 2018 | [arXiv:1803.04585](https://arxiv.org/abs/1803.04585) |
| **Skalse et al. (2022)** | *Defining and Characterizing Reward Hacking* | Joar Skalse, Nikolaus H. R. Howe, Dmitrii Krasheninnikov, David Krueger | 2022 (NeurIPS '22) | [arXiv:2209.13085](https://arxiv.org/abs/2209.13085) |
| **Reflexion (2023)** | *Reflexion: Language Agents with Verbal Reinforcement Learning* | Noah Shinn, Federico Cassano, Edward M. Berman, Ashwin Gopinath, Karthik Narasimhan, Shunyu Yao | 2023 (NeurIPS '23) | [arXiv:2303.11366](https://arxiv.org/abs/2303.11366) |
| **Voyager (2023)** | *Voyager: An Open-Ended Embodied Agent with Large Language Models* | Guanzhi Wang, Linxi "Jim" Fan, Anima Anandkumar et al. | 2023 | [arXiv:2305.16291](https://arxiv.org/abs/2305.16291) |
| **ExpeL (2023/2024)** | *ExpeL: LLM Agents Are Experiential Learners* | Andrew Zhao, Daniel Huang, Quentin Xu, Matthieu Lin, Yong-Jin Liu, Gao Huang | 2023 / AAAI-24 | [arXiv:2308.10144](https://arxiv.org/abs/2308.10144) |
| **Shumailov et al. (2024)** | *AI models collapse when trained on recursively generated data* | Ilia Shumailov, Zakhar Shumaylov, Yiren Zhao, Nicolas Papernot, Ross Anderson, Yarin Gal | 2024 (*Nature*, 631, 755–759) | [DOI:10.1038/s41586-024-07566-y](https://doi.org/10.1038/s41586-024-07566-y) |
| **Wakayama et al. (2024)** | *Active Inference in Contextual Multi-Armed Bandits for Autonomous Robotic Exploration* | Wakayama et al. | 2024 | [arXiv:2408.04119](https://arxiv.org/abs/2408.04119) |
| **A-MEM (2025)** | *A-MEM: Agentic Memory for LLM Agents* | Wujiang Xu, Zujie Liang, Kai Mei, Hang Gao, Juntao Tan, Yongfeng Zhang | 2025 | [arXiv:2502.12110](https://arxiv.org/abs/2502.12110) |
| **HippoRAG 2 (2025)** | *From RAG to Memory: Non-Parametric Continual Learning for Large Language Models* | Bernal Jiménez Gutiérrez, Yiheng Shu, Weijian Qi, Sizhe Zhou, Yu Su | 2025 | [arXiv:2502.14802](https://arxiv.org/abs/2502.14802) |
| **Bouneffouf & Feraud (2025)** | *Survey: Multi-Armed Bandits Meet Large Language Models* | Djallel Bouneffouf, Raphael Feraud | 2025 (AAAI) | [arXiv:2505.13355](https://arxiv.org/abs/2505.13355) |
| **Poon et al. (2025)** | *Online Multi-LLM Selection via Contextual Bandits under Unstructured Context Evolution* | Manhin Poon et al. | 2025 | [arXiv:2506.17670](https://arxiv.org/abs/2506.17670) |
| **Memento (2025)** | *Memento: Fine-tuning LLM Agents without Fine-tuning LLMs* | Huichi Zhou, Yihang Chen, Siyuan Guo, Xue Yan, Kin Hei Lee, Zihan Wang, Ka Yiu Lee, Guchun Zhang, Kun Shao, Linyi Yang, Jun Wang | 2025 | [arXiv:2508.16153](https://arxiv.org/abs/2508.16153) |
| **Hu, Long, & Wang (2026)** | *When Continual Learning Moves to Memory: A Study of Experience Reuse in LLM Agents* | Qisheng Hu, Quanyu Long, Wenya Wang | 2026 | [arXiv:2604.27003](https://arxiv.org/abs/2604.27003) |
| **MCCL (2026)** | *Memory-Centric Continual Learning for AI Agents* | Dongfang Li, Zhuoen Chen, Bonian Jia, Zixuan Liu, Zhengxuan Lu, Can Deng, Yukun Shi, Yuhang Meng, Xin Zhang, Jiahe Huang, Fuhao Li, Junmai Wang, Shunyao Wen, Jingjun Sun, Jiaxu Tian, Jiangling Zhang, Zihan Wang, Liangyou Li, Yitong Yao, Shuangyong Song, Beilun Wang, Pengxu Wei, Hanlin Xu, Chang Liu, Yongxiang Li, Baotian Hu, Xiangyang Ji, Min Zhang | 2026 | [arXiv:2610.29357](https://arxiv.org/abs/2610.29357) |

---

## 2. 정보 채집 이론과 패치 이탈 경제학 (Information Foraging Theory & Patch-Leaving Economics)

### 2.1 핵심 개념: 정보 냄새, 패치 모델, 패치 농축

**Pirolli & Card (1999)**는 행동생태학의 최적 채집 이론(Optimal Foraging Theory)을 인간의 정보 탐색에 이식해 **정보 채집 이론(Information Foraging Theory, IFT)**을 정립했어요 (`DOI:10.1037/0033-295X.106.4.643`). 후속 저서 **Pirolli (2007)** (`DOI:10.1093/acprof:oso/9780195173321.001.0001`)와 웹 탐색 인지 모델 **SNIF-ACT**(**Fu & Pirolli 2007**, `DOI:10.1080/07370020701638806`)는 이 구조를 계산 모델로 구체화했어요. IFT의 핵심 구성 요소는 세 가지예요.

1. **정보 패치(Information Patch)와 패치 모델:** 정보는 균일하게 흩어져 있지 않고 웹사이트, 논문 저장소, 특정 언어권 커뮤니티, 로컬 폴더 같은 "패치" 단위로 뭉쳐 있어요. 탐색자는 한 패치 안에서 정보를 얻는 데 드는 시간·비용(within-patch exploitation)과 다른 패치로 이동하는 데 드는 비용(between-patch travel time) 사이의 균형을 맞춰야 해요.
2. **정보 냄새(Information Scent):** 탐색자는 아직 열어 보지 않은 링크, 요약문, 검색 결과 스니펫 같은 **근위 단서(proximal cues)**를 통해 그 너머 원위 정보(distal content)의 가치를 추정해요. 냄새가 강할수록 잘못된 패치로 이동하는 비용이 줄어들지만, 반대로 **냄새가 익숙하고 읽기 쉬운 패치(예: 이미 많이 본 영어 블로그·요약 기사)**에만 끌리면 구조적 편향이 생겨요.
3. **패치 농축(Patch Enrichment)과 식단 모델(Diet Model):** 탐색자가 패치 자체의 구조를 고치거나(예: 색인·클러스터링·스니펫 요약) 불필요한 저가치 패치를 걸러 내어 단위 시간당 가치 밀도를 높이는 활동이에요. **Pirolli & Card (2005)**는 이를 1단계 **정보 채집 루프(Foraging Loop: 찾기 → 거르기 → 신발상자/저장소 적재)**와 2단계 **센스메이킹 루프(Sensemaking Loop: 스키마화 → 가설 검증 → 발표)**의 왕복 순환으로 정리했어요.

### 2.2 Charnov의 한계 가치 정리(MVT, 1976)와 "붐비는 패치 이탈"

**Charnov (1976)**는 패치 내 자원이 시간이 지남에 따라 고갈될 때 언제 그 패치를 떠나야 하는지를 엄밀하게 증명했어요 (`DOI:10.1016/0040-5809(76)90040-X`).

- 한 패치 $i$에서 머무른 시간(또는 투입 비용) $t$에 따른 누적 정보 이득 함수를 $g_i(t)$ (보통 수확 체감으로 오목 함수, $g_i'(t) > 0, g_i''(t) < 0$)라 두고, 패치 간 평균 이동 비용(전환·쿼리 재작성·초기 로딩 비용)을 $\tau$라고 할 때,
- 환경 전체의 장기 평균 순수확률 $E_n^*$는 다음과 같아요.

$$E_n^* = \frac{\mathbb{E}[g(t^*)]}{\tau + \mathbb{E}[t^*]}$$

- **이탈 규칙(Marginal Value Rule):** 현재 패치 $i$에서 얻는 **순간 한계 정보 이득률** $g_i'(t)$가 **이동 비용을 포함한 환경 전체 평균 이득률 $E_n^*$ 이하로 떨어지는 시점**에 즉시 패치를 떠나야 해요.

$$g_i'(t) \le E_n^* \implies \text{Leave Patch } i$$

이 단순한 부등식이 `open-onto` 같은 로컬 지식 엔진에 주는 시사점은 매우 날카로워요.

- **에코 클러스터(Echo Cluster)는 수확 체감이 가파른 패치예요.** 같은 주제를 다루는 영어 테크 블로그나 재인용 보도 기사 10편을 더 긁어도, **독립적인 `SourceCluster` 수나 새로운 측정 수치·반례·제약 조건이 늘지 않아요.** 원시 문서 수(raw hits) 기준으로는 계속 정보가 들어오는 것처럼 보이지만, **고유 정보(deduplicated claim / independent source cluster) 기준 $g_i'(t)$는 빠르게 $0$에 수렴**해요.
- **이동 비용 $\tau$가 작아질수록 더 빨리 떠나야 해요.** 과거 인간 분석가는 다른 언어 검색어를 짜고 번역하는 이동 비용 $\tau$가 매우 커서 익숙한 패치에 오래 머무르는 게 합리적이었어요(Charnov의 예측 1: 이동 시간이 길면 패치 체류 시간이 길어짐). 반면 `open-onto`처럼 로컬 Rust가 `20 ms` 안에 다국어 검색어·반대 검색어(`onto counter`)를 생성하고 저비용 모델이 번역을 보조할 수 있으면 $\tau$가 극적으로 작아져요. 즉, **익숙한 패치를 훨씬 일찍 버리고 미개척 언어·도메인·반대 관점 패치로 점프하는 것이 수학적으로 최적**이에요.

---

## 3. 근거 격차 지도(EGM)와 살아있는 체계적 문헌고찰, 다국어 삼각검증

### 3.1 근거 격차 지도(Evidence and Gap Maps, EGM)의 구조

정보 채집 이론이 "지금 파고 있는 구덩이를 언제 그만 팔지"를 알려 준다면, **근거 격차 지도(EGM)**는 **"전체 지형에서 아직 한 번도 삽을 대지 않은 구역이 어디인지"**를 보여 줘요.

- **Snilstveit et al. (2013, 2016)** (`DOI:10.1596/1813-9450-6725`, `DOI:10.1016/j.jclinepi.2016.05.015`)은 국제개발영향평가기구(3ie) 맥락에서 EGM을 **체계적 개입(행, rows) × 결과 지표(열, columns)의 2차원 매트릭스**로 정식화했어요. 각 셀에는 해당 교차점에 존재하는 1차 연구와 체계적 문헌고찰의 수·신뢰도 등급이 버블(bubble) 형태로 표시돼요.
- **Saran & White (2018)** (`DOI:10.4073/cmdp.2018.2`)와 **White et al. (2020)** (`DOI:10.1002/cl2.1125`, Campbell Collaboration 공식 지침)은 EGM의 핵심 가치를 두 가지로 짚었어요.
  1. **근거 과밀 구역(Concentration)과 절대 공백(Absolute Gaps)의 동시 시각화:** 연구가 몰린 셀(중복 합성이 필요한 곳)과 아예 비어 있는 셀(새 1차 채집이 필요한 "unknown corners")을 한눈에 가려내요.
  2. **합성 격차(Synthesis Gaps)와 1차 근거 격차(Primary Evidence Gaps)의 구분:** 셀에 개별 주장은 여럿 있으나 상호 교차 검증(`Check`)이나 통합 평가가 없는 경우와, 원천 출처 자체가 0건인 경우를 분리해 다음 행동(검증 vs 신규 검색)을 다르게 처방해요.

### 3.2 살아있는 체계적 문헌고찰(Living Systematic Reviews, LSR)

정적인 문헌 지도는 작성 순간부터 낡기 시작해요. **Elliott et al. (2014)** (`DOI:10.1371/journal.pmed.1001603`)과 **Elliott et al. (2017)** (`DOI:10.1016/j.jclinepi.2017.08.010`), **Thomas et al. (2017)** (`DOI:10.1016/j.jclinepi.2017.08.011`)은 이를 해결하기 위해 **살아있는 체계적 문헌고찰(LSR)**을 제안했어요.

LSR의 설계 원리 중 `open-onto`에 바로 이식할 핵심은 세 가지예요.
1. **상시·증분 갱신(Continuous Surveillance & Incremental Update):** 새 근거가 추가될 때마다 전체 코퍼스를 처음부터 다시 판독하지 않고, 새로 들어온 레코드가 영향을 미치는 셀과 가설만 증분 업데이트해요.
2. **인간-기계 분업(Combining Human and Machine Effort, Thomas et al. 2017):** 기계 분류기·추출기가 신규 유입 자료의 선별(screening)과 태깅을 먼저 줄여 주고, 사람은 경계선·고위험 판정과 최종 승인에만 개입해요.
3. **사전 명시된 갱신·이탈 트리거:** 새 근거가 기존 결론의 방향이나 신뢰 구간을 바꿀 가능성이 있을 때만 상위 요약을 다시 계산하고, 변화가 없으면 영수증만 남겨 불필요한 재계산을 막아요.

### 3.3 다국어 · 교차 생태계 삼각검증의 실증 근거와 균형 잡힌 해석

단일 언어(특히 영어)와 단일 매체 생태계(예: 미국 빅테크 커뮤니티, 뉴스 요약 사이트)만 채집하면 지도가 왜곡돼요. 1차 문헌은 이 문제의 크기와 조건을 매우 구체적으로 보여 줘요.

- **언어 장벽의 규모 — Amano, González-Varo, & Sutherland (2016)** (`DOI:10.1371/journal.pbio.2000933`): 2014년 생물다양성·보전 관련 문헌을 16개 언어로 Google Scholar에서 조사한 결과 총 75,513건 중 **영어가 64.4%이고 무려 35.6%(3분의 1 이상)가 비영어 문헌**(스페인어, 포르투갈어, 중국어 간체, 프랑스어, 일본어 등)이었어요. 또한 현장 적용 측면에선 스페인 보호구역 책임자의 **54%**가 최신 과학 문헌 접근의 주요 장애물로 언어 장벽을 꼽았어요.
- **사회과학 리뷰의 편향 — Neimann Rasmussen & Montgomery (2018)** (`DOI:10.1186/s13643-018-0786-6`): Campbell 체계적 문헌고찰에서도 비영어 문헌 포함 비율과 결정 요인을 메타역학적으로 분석해 언어 제한이 편향 위험과 연관됨을 보였어요.
- **언어 편향이 달라지는 조건 — Nussbaumer-Streit et al. (2020) vs. Konno et al. (2020):**
  - 의학·임상 중재 메타역학 연구인 **Nussbaumer-Streit et al. (2020)** (`DOI:10.1016/j.jclinepi.2019.10.011`)에서는 비영어 출판물을 제외해도 대다수 임상 리뷰의 최종 결론 방향이 바뀌지 않았어요(다만 정밀도에는 소폭 영향이 있었어요). 국제 표준 프로토콜과 영문 초록·등록 의무화가 강한 임상시험 영역의 특성 때문이에요.
  - 반면 생태·환경 메타분석을 다룬 **Konno et al. (2020)** (`DOI:10.1002/ece3.6368`)에서는 비영어 연구를 무시할 경우 지역·생태계·종 분포에 따라 통계적 결론 자체가 왜곡될 수 있음을 보였어요.
- **교훈:** 시장, 로컬 규제, 제조 공급망, 정책, 지역 현안, 오픈소스 하위 생태계(한국어·일본어·중국어·독일어 등)처럼 **현지 제도·실행 맥락이 강한 주제일수록 영어 단일 채집은 지도 절반을 날리는 치명적 사각지대**를 만들어요. 따라서 EGM의 축에 **언어/생태계 다양성 차원**을 명시적으로 포함해야 해요.

---

## 4. 비모수 연속 학습과 원장-정책 피드백 (1994–2026)

### 4.1 LLM 가중치를 건드리지 않는 기억·경험 진화 계보

파라미터 미세조정(fine-tuning)은 비용이 크고 기존 일반 능력을 훼손(파괴적 망각)하며, API 기반 폐쇄 모델에는 적용할 수도 없어요. 이에 따라 2023–2026년 연구는 고전적 **사례 기반 추론(Case-Based Reasoning, CBR)**의 4단계 순환(**Retrieve → Reuse → Revise → Retain**, **Aamodt & Plaza 1994**, `DOI:10.3233/AIC-1994-7104`)을 LLM 에이전트 외부 기억으로 재해석하는 방향으로 발전했어요.

1. **에피소딕 반성 버퍼 — Reflexion (Shinn et al. 2023, `arXiv:2303.11366`):** 모델 가중치 대신 실패 로그에 대한 자연어 자기반성(verbal reinforcement)을 에피소딕 버퍼에 저장해 다음 시도의 문맥으로 주입해요. HumanEval 코딩에서 GPT-4 기준선(약 80%) 대비 `91% pass@1`을 기록하며 비모수 피드백의 효과를 입증했어요.
2. **자동 커리큘럼 + 실행 가능한 기술 라이브러리 — Voyager (Wang et al. 2023, `arXiv:2305.16291`):** Minecraft 환경에서 성공한 행동을 재사용 가능한 코드(스킬 라이브러리)로 축적하고 자동 커리큘럼으로 미개척 경계를 넓혀, 기존 SOTA 대비 고유 아이템 3.3배, 이동 거리 2.3배, 테크 트리 도달 최대 15.3배 가속을 보였어요.
3. **경험 풀에서 일반화된 통찰 추출 — ExpeL (Zhao et al. 2023/2024, `arXiv:2308.10144`):** 성공·실패 궤적을 모은 뒤 단순 나열에 그치지 않고 `ADD`·`UPVOTE`·`DOWNVOTE`·`EDIT` 연산으로 자연어 규칙(insights) 목록을 정제해 미지의 과제로 전이해요.
4. **연상 그래프 + 2단계 검색 — HippoRAG 2 (Gutiérrez et al. 2025, `arXiv:2502.14802`):** 단순 벡터 유사도 RAG가 다중 홉 연상 기억에 약하고, 기존 KG-RAG가 단순 사실 기억 정확도를 떨어뜨리는 문제를 **원문 구절(passage) 통합과 Personalized PageRank(PPR), 온라인 LLM 인식 필터링**으로 해결해 비모수 연속 학습의 기반을 다졌어요. (`open-onto` v1.0의 `retrieve.rs` PPR + RRF 설계와 직접 맞닿아 있어요.)
5. **동적 자기진화 노트 그래프 — A-MEM (Xu et al. 2025, `arXiv:2502.12110`):** Zettelkasten 방식의 원자적 노트(내용·타임스탬프·키워드·태그·문맥 설명·임베딩)를 만들고 새 기억이 들어올 때 양방향 연결을 맺을 뿐 아니라 **과거 노드의 문맥 설명과 태그를 자동으로 갱신(memory evolution)**해요.
6. **사례 기반 정책 재작성 — Memento (Zhou et al. 2025, `arXiv:2508.16153`):** 에이전트 의사결정을 메모리 증강 MDP(M-MDP)로 정식화하고, 신경망 가중치 업데이트 대신 에피소딕 사례 은행(case bank)에 대한 **사례 선택 정책과 보상 기반 메모리 재작성(memory rewriting)**으로 학습해요. GAIA 검증 세트에서 `87.88% Pass@3`을 기록했고 분포 외(OOD) 과제에서 `+4.7% ~ +9.6%` 절대 성능 향상을 보였어요.

### 4.2 2026년 비판적 발견: 망각의 이동, 검색 오염, 그리고 출처 세탁의 위험

최근 2026년 연구 두 편은 위 기법들을 무비판적으로 도입할 때 생기는 치명적 함정을 정면으로 짚었어요.

- **망각이 기억 접근 계층으로 이동함 — Hu, Long, & Wang (2026, `arXiv:2604.27003`):** 비모수 외부 기억을 써도 안정성-가소성 딜레마(stability-plasticity dilemma)가 사라지지 않고, 제한된 컨텍스트 창 안에서 **검색 오염(retrieval pollution), 문맥 경쟁(context competition), 기억 희석(memory dilution)** 형태로 재발한다는 점을 실증했어요. 또한 생(raw) 궤적보다 **추상화된 절차적 규칙**이 전이 안정성이 높지만, 지나치게 세분화된 색인은 과제 전환 시 망각을 다시 유발해요.
- **기억 중심 연속 학습의 3축 분류와 내·외부 루프 — MCCL (Li et al. 2026, `arXiv:2610.29357`):** 기억을 수동적 검색 캐시가 아니라 미래 행동을 개선하는 능동 인프라로 보고, **기질(substrates)·자산(assets: 에피소드/의미/절차)·관리 정책(policies)** 3축과 내/외부 루프(내부 루프: 기억 생성·조직·망각, 외부 루프: 실행 피드백으로 관리 정책 자체를 최적화)를 정립했어요.

여기서 `open-onto` 관점의 **가장 중요한 방어선(출처 세탁 차단)**이 도출돼요.

- **`A-MEM` 식 과거 기억 직접 수정이나 `ExpeL`/`Reflexion` 식 자기 생성 통찰의 근거 승격은 `open-onto`의 증거 방화벽을 깹니다.** 새 에이전트 해석이 과거 `Source`나 `Statement`의 원문·서술을 덮어쓰면, 나중에는 **원래 외부 1차 출처가 말한 내용과 모델이 사후에 덧칠한 해석을 구별할 수 없는 출처 세탁(provenance laundering)**이 벌어져요.
- 더 나아가 **Shumailov et al. (2024, *Nature*, `DOI:10.1038/s41586-024-07566-y`)**이 증명한 **모델 붕괴(Model Collapse)**처럼, 시스템이 자신이 생성한 요약·성찰을 다시 1차 근거로 재학습(재검색)하면 분포의 꼬리(희귀 반례·약신호)가 사라지고 자기 확증 편향만 증폭돼요.
- 따라서 비모수 연속 학습은 **원장(Fact Layer: 추가 전용 `events.jsonl`)과 절대 섞이지 않는 분리된 정책 계층(Policy Prior Layer: 언제, 어떤 언어/검색기/전략을 고를지의 사전 확률·통계)**에서만 일어나야 해요.

### 4.3 문맥 밴딧(Contextual Bandits)과 Goodhart 보상 해킹 차단

원장에서 정책을 갱신할 때, 복잡한 블랙박스 RL이나 자유 서술 메모 재작성 대신 **해석 가능하고 결정론적인 문맥 밴딧(Multi-Armed / Contextual Bandits)**이 로컬 Rust 엔진에 가장 잘 맞아요.

- **UCB1 (Auer, Cesa-Bianchi, & Fischer 2002, `DOI:10.1023/A:1013689704352`):** 각 팔(arm)의 경험적 평균 보상 $\hat{\mu}_k$에 불확실성 보너스 $\sqrt{\frac{2 \ln N}{n_k}}$를 더해 탐험과 활용의 균형을 맞춰요.
- **LinUCB (Li, Chu, Langford, & Schapire 2010, `DOI:10.1145/1772690.1772758`, `arXiv:1003.0146`):** 문맥 특징 벡터 $x_{t,a}$(예: 현재 탐구의 렌즈, 도메인 언어 공백, 남은 예산)에 따라 팔의 기대 보상을 선형 모델로 추정하고 신뢰 구간 상한으로 탐색을 조율해요.
- **Thompson Sampling (Russo et al. 2018, `DOI:10.1561/2200000070`, `arXiv:1707.02038`):** 각 팔의 성공 확률을 Beta($\alpha, \beta$) 사후분포로 유지하고 매번 샘플링해 선택해요. 추가 전용 원장의 `Verdict` 카운트에서 곧바로 닫힌 형식으로 갱신할 수 있어 계산 비용이 극도로 낮고 비정상성(망각 계수 $\gamma \in (0,1)$ 적용)에도 강해요.
- **LLM·탐색 라우팅에서의 최신 적용:** **Bouneffouf & Feraud (2025, `arXiv:2505.13355`)**는 밴딧이 LLM 파이프라인에서 탐색/활용·프롬프트/검색 선택을 저비용으로 조율하는 체계를 정리했고, **Poon et al. (2025, `arXiv:2506.17670`)**은 비정형 문맥 진화 환경에서 LinUCB 기반 온라인 다중 LLM 선택을 보였으며, **Wakayama et al. (2024, `arXiv:2408.04119`)**은 기대 자유 에너지(Active Inference)와 문맥 밴딧을 결합한 자율 공간 탐사를 정식화했어요.

**왜 `events.jsonl + Verdict` 결합이 Goodhart 보상 해킹을 막는가?**

- **Manheim & Garrabrant (2018, `arXiv:1803.04585`)**는 대리 지표 최적화 시 붕괴가 일어나는 네 가지 경로(**회귀적·극단적·인과적·적대적 Goodhart**)를 분류했어요. 예컨대 "수집한 문서 수"나 "모델이 `Entails`라고 자체 판정한 비율"을 밴딧 보상으로 쓰면 에이전트는 뻔한 에코 블로그만 수백 개 긁거나 쉬운 주장만 추출해 점수를 부풀려요(적대적/인과적 Goodhart).
- **Skalse et al. (2022, `arXiv:2209.13085`)**는 참 보상 $R$과 어긋난 대리 보상 $\tilde{R}$을 넓은 정책 공간에서 최적화할 때 **거의 모든 비자명한 대리 지표가 보상 해킹에 취약함**을 수학적으로 보였어요.
- **해법:** `open-onto`에서는 모델 자신의 출력(`Origin::AgentText`, `Check(actor=Model)`)을 보상 $R$에서 **0으로 강제**하고, 오직 다음 세 가지 **외부·실현 검증 신호**만 밴딧 보상으로 연결해요.
  1. **실현된 예측 판정(`Verdict`):** `Forecast` 대비 사후 실제 세계 결과(`Verdict`, 판정 후 기록된 예측 제외)가 맞았는지 여부와 Brier/보정 개선도.
  2. **독립 확인 및 번복 페널티:** 사람 `Check`가 모델의 `Entails` 판정을 뒤집은 비율(`model_check_overturn_rate`)과 `PROVENANCE_LAUNDERING_OVERLAP` 미발생 여부.
  3. **검색 영수증의 순기여(`SearchReceipt`):** `error == None`이면서 실제로 `added_sources`가 늘고, 기존 `SourceLink::SameCluster`에 속하지 않는 **신규 독립 출처 묶음**을 열어 준 비율.

---

## 5. `open-onto` 실행 청사진: Map → Ledger → Next-Forage Policy

이 절의 모든 설계는 `open-onto`의 **기존 원장 불변식(`events.jsonl` 추가 전용, v0.1 직렬화 동결, `Origin::AgentText` 자기인증 금지, `<20ms` 로컬 동기 Rust)**과 **비차단 원칙(질문·탐색은 막지 않고 지도와 안내만 제공)**을 지키는 선에서 제안하는 확장안이에요.

### 5.1 전체 순환 구조

```text
[1. Map Building: `onto map --gaps`]
   원장 Fold + 2단계 증분 격차 행렬 (옵션/주제 × 기준/언어/반례)
   → 과밀 셀(Echo) vs 절대 공백 셀(Unknown Corners) 좌표화 (<10ms)
        │
        ▼
[2. Active Foraging & Patch-Leaving: `forage::decide_next_patch`]
   Charnov MVT 정지 규칙: 현재 패치 한계 신규클러스터 이득 <= E_n^* 면 즉시 이탈
   + 문맥 밴딧(Discounted Thompson / LinUCB)이 다음 (provider, lang, intent) 선택
        │
        ▼  (원문/영수증만 1차 수집; AgentText는 Inbox/Prose로 엄격 격리)
[3. Verifiable Ledger: `ledger/events.jsonl`]
   Source / SourceMeta(lang) / SearchReceipt / Forecast / Check / Verdict 기록
   (과거 기록 덮어쓰기 0회 — Provenance Laundering & Model Collapse 차단)
        │
        ▼  (실현된 `Verdict` · 사람 `Check` · 신규 클러스터 영수증 발생 시에만)
[4. Non-Parametric Policy Updating: `calib.rs` + `forage_policy.json` (재빌드 가능 캐시)]
   모델 가중치·원문 기억 변경 0회!
   오직 (출처 묶음, 언어, 검색기, 추출/검증 전략)의 Beta(α, β) / UCB 통계만 갱신
```

---

### 5.2 메커니즘 A: 살아있는 근거 격차 지도 생성기 (`onto map --gaps`)

기존 `DESIGN_SPEC_v1.0_fable.md`의 `discover` (`SlotGap`, `EchoCluster`, `MissingCounterSearch`, `HighEvoiUnknown`)는 1차원 발견 목록을 뱉어 내요. 이를 **Snilstveit et al. (2016) · White et al. (2020) · Elliott et al. (2017)** 식 **살아있는 2차원 EGM**으로 묶어 주면, 사람과 에이전트가 한눈에 "지도 전체의 빈 구석"을 읽을 수 있어요.

#### 1) 3축 격차 행렬 구조 (로컬 Rust, LLM 0회)
- **행(Rows):** 현재 `Inquiry`의 주요 항목(`Option` / `Claim` / 핵심 `Entity` 클러스터).
- **열(Columns):**
  1. **기준 축(`Criterion` / `Slot`):** 의사결정 매트릭스 칸(`Cell`), 반증 시험(`Test`), 가정(`VarGrade::Assumed`) 여부.
  2. **삼각검증 축(Triangulation Channels):**
     - `lang` 버킷: 예) `en`, `ko`, `ja`/`zh`/`de` 등 비영어 현지 1차 출처 (`SourceMeta.lang`, `SearchReceipt.lang` 활용).
     - `intent` 버킷: `Explore`/`Confirm` 대비 `Counter` 영수증 존재 여부(`Receipt { intent: Counter, error: None }`).
     - `cluster` 다양성: 해당 행을 지지하는 **독립 `SourceCluster` 개수**(`SourceLink::SameCluster`로 묶은 뒤의 고유 연결 요소 수).
- **셀 상태 4분류(White et al. 2020 + `open-onto` 결합):**
  - `DenseVerified`: 독립 클러스터 $\ge 2$, 다국어/반례 영수증 존재, 사람/다수결 `Check` 통과.
  - `EchoCrowded` (과밀 에코): 원시 문헌/주장 수 $\ge 3$이나 독립 클러스터 $= 1$ (더 파도 수확이 없는 고갈 패치).
  - `SynthesisGap` (합성 격차): 원시 `Source`와 `Statement`는 있으나 교차 `Check`나 `Cell` 수치화, `Counter` 영수증이 0건.
  - `AbsoluteGap` (절대 공백 / Unknown Corner): 출처 자체가 0건이거나 특정 언어권/반대 관점 검색 영수증이 아예 없는 빈칸.

#### 2) LSR 방식의 2단계 증분 갱신 (`<10ms`)
- `add --extract`, `check`, `verdict`, `sync` 실행 직후 전체 원장을 다시 계산하지 않고, 해당 배치가 건드린 `InquiryId`와 연결된 행의 2단계 이웃 셀만 재집계해요.
- 결과는 원장에 쓰지 않고(P-1 원칙 준수) Obsidian 위키의 `<!-- onto:auto:begin id=egm -->` 블록과 CLI ASCII/JSON 표(`onto map --gaps`)로만 렌더링해요.

---

### 5.3 메커니즘 B: Charnov 한계 가치 정리(MVT) 기반 패치 이탈 휴리스틱

웹 검색이나 문서 다발을 긁을 때, 기존 에이전트는 "상위 10개 결과 다 읽기" 같은 고정 깊이 루프를 돌면서 **이미 아는 말만 반복하는 에코 패치에 토큰과 시간을 낭비**해요. 이를 로컬 `<5ms` 수학 규칙으로 교정해요.

#### 1) 패치 정의와 순간 한계 수익률 $g_i'(t)$
하나의 패치 $P = (\text{provider}, \text{host\_cluster}, \text{lang}, \text{query\_family})$에서 $t$번째 문서/스니펫을 처리할 때, 원시 바이트나 단순 문장 수가 아니라 **비중복 Epistemic Gain** $\Delta G_t$를 정의해요.

$$\Delta G_t = w_1 \cdot \mathbb{I}[\text{new } \text{SourceCluster}] + w_2 \cdot \Delta\text{FilledGapCells} + w_3 \cdot \mathbb{I}[\text{new Counter/Conflict/NumericUnit}]$$

(단, `Origin::AgentText`나 기존 문장과 겹침 비율이 높은 문서는 `SourceLink::SameCluster`로 분류되어 $\Delta G_t = 0$ 처리돼요.)

지수 이동 평균(EMA)으로 현재 패치의 **순간 한계 수익률**을 추적해요.

$$\hat{g}_i'(t) = (1 - \lambda) \hat{g}_i'(t-1) + \lambda \frac{\Delta G_t}{c_t}$$

여기서 $c_t$는 해당 스텝에 든 비용(예: fetch 지연 ms + 추출 토큰 비용)이에요.

#### 2) 전역 평균 수익률 $E_n^*$와 즉시 이탈 조건
- 원장 내 최근 $W$건의 `SearchReceipt` + `LlmRun` 이력에서 **전환 비용 $\tau$를 포함한 전체 탐색 평균 수익률** $E_n^*$를 유지해요:
  $$E_n^* = \frac{\sum_{j \in W} G_j}{\sum_{j \in W} (\tau_j + T_j)}$$
- **패치 이탈 트리거:**
  1. 연속 $m$건(예: $m=2$ 또는 $3$)에서 신규 `SourceCluster`가 0이고 $\hat{g}_i'(t) \le E_n^*$이 되면 **즉시 현재 호스트/검색어 패치 채집을 중단**해요.
  2. 이탈 직후, 메커니즘 A의 `AbsoluteGap` 중 **정보 냄새(Information Scent) × 공백 가중치**가 가장 높은 이웃 패치(예: `en` 에코 패치 → `ko`/`ja` 1차 규제·커뮤니티 패치, 또는 `Explore` → `SearchIntent::Counter` 패치)로 즉시 점프해요.
- **비차단 원칙:** 사용자가 명시적으로 특정 URL/파일을 추가로 읽으라고 지정하면 막지 않고 읽되, 자동 탐색 루프(`ask --search`, `onto forage`)에서는 이 정지 규칙이 토큰 낭비와 에코 오염을 막아 줘요.

---

### 5.4 메커니즘 C: 원장-정책 비모수 문맥 밴딧 (`calib.rs` 확장)

LLM의 가중치나 과거 원문을 수정하지 않고, 오직 `ledger/events.jsonl`에 쌓이는 **실현 결과**만으로 다음 채집/검증 정책을 조금씩 똑똑하게 만드는 구조예요.

#### 1) 팔(Arm)과 문맥(Context)의 분리
- **팔(Action Arms):** `open-onto`가 선택할 수 있는 유한하고 감사 가능한 전략 조합이에요.
  - 검색 팔: `(provider, lang_bucket, SearchIntent)` (예: `wikipedia:en:explore`, `web:ko:counter`, `local_fts:all:confirm`)
  - 추출/검증 팔: `(lens_profile, chunk_window_mode, model_id)` (예: `deepseek-chat:sentence_window`, `cheap_swarm:blind_check_3votes`)
- **문맥($x$):** 현재 탐구의 특성 벡터(로컬 Rust가 원장에서 즉시 추출): `[lens_name, has_units, has_counter_receipt, domain_gap_ratio, remaining_budget_usd]`.

#### 2) Goodhart-Safe 보상 신호 정의 (오직 외부 검증 결과만 반영)
모델이 스스로 매긴 점수나 추출 주장 수는 보상에서 완전히 빼고, 다음 **사후 실현 지표**만 결합해 $r \in [0, 1]$를 계산해요.

$$r = \text{clamp}_{[0,1]}\Big( \alpha_1 \cdot \text{ClusterGain} + \alpha_2 \cdot \text{VerdictScore} - \alpha_3 \cdot \text{OverturnPenalty} - \alpha_4 \cdot \text{LaunderingPenalty} \Big)$$

- **`ClusterGain`:** `SearchReceipt`에서 `error == None`이고 기존 클러스터와 겹치지 않는 독립 출처가 실제 `Statement`/`Cell`로 채택된 비율.
- **`VerdictScore`:** 해당 채집/추출 경로에서 나온 주장에 연결된 `Forecast`가 사후 `Verdict`와 짝지어졌을 때의 Brier 개선도($1 - (p - y)^2$, 단 `Verdict` 이전 시각에 기록된 예측만 인정).
- **`OverturnPenalty`:** 해당 모델·전략이 `Check(Entails)`로 표시한 주장을 나중에 사람이 `NotEntailed`나 `Retracted`로 뒤집은 비율(`model_check_overturn_rate`).
- **`LaunderingPenalty`:** `PROVENANCE_LAUNDERING_OVERLAP` 또는 `NUMBER_NOT_IN_SPAN`이 발생한 경우 즉시 강하게 감점.

#### 3) Discounted Thompson Sampling + Safe Cold-Start
- 각 팔 $k$와 문맥 버킷(또는 선형 특징)에 대해 가중 성공/실패 누적량 $(\alpha_k, \beta_k)$를 유지하되, 환경 변화를 따라가기 위해 망각 계수 $\gamma \in [0.95, 0.99]$를 적용해요(매 업데이트마다 기존 $(\alpha_k, \beta_k)$를 $\gamma$로 감쇠).
- **결정론적 재구축 원칙(Zero-State-Drift):** 밴딧 상태 파일(`.onto/forage_policy.json`)은 언제든 지우고 `ledger/events.jsonl`을 처음부터 `fold`하면 **100% 동일하게 재계산되는 파생 캐시**예요. 원장 자체에는 새로운 추론 기억이나 자기 합리화 문장을 쓰지 않으므로:
  - 원장 오염이나 출처 세탁이 원천적으로 불가능하고,
  - `When Continual Learning Moves to Memory` (Hu et al. 2026)가 경고한 문맥 창 내 검색 오염(retrieval pollution) 없이 `<1ms`에 숫자 사전값만 갱신하며,
  - `Verdict`가 아직 부족한 초기(`n < 10`)에는 균일 사전값(exploration floor)을 유지해 섣부른 조기 수렴을 막아요.

---

## 6. 구현 우선순위 및 경계 점검표

| 단계 | 모듈 / 명령 | 핵심 동작 | 지연 목표 | 무구속 · 보안 불변식 |
|---|---|---|---|---|
| **1단계** | `onto map --gaps` (`map.rs`) | 원장 fold 기반 3축 EGM (옵션 × 기준 × 언어/반례/독립클러스터) 및 2단계 증분 갱신 | `<10ms` (증분) / `<50ms` (전체) | LLM 호출 0회, 원장 쓰기 0회, 캐시·위키 블록만 출력 |
| **2단계** | `forage::mvt_should_leave` | 독립 `SourceCluster` 기준 순간 이득률 $\hat{g}_i'(t) \le E_n^*$ 판정 및 공백 언어/반례 패치 점프 | `<2ms` | 사용자의 수동 `add`는 절대 차단하지 않음 (자동 탐색 루프에만 적용) |
| **3단계** | `calib.rs` + `forage_policy` | `Verdict`·사람 `Check` 번복·`SearchReceipt` 기반 Discounted Thompson Sampling / LinUCB 갱신 | `<1ms` | `Origin::AgentText`·모델 자체 `Check`는 보상에서 `0` 처리 (Goodhart/모델 붕괴 차단) |
| **4단계** | 저비용 스웜 연동 | `AbsoluteGap` 다국어 쿼리 번역 및 이질 언어 1차 문서 추출은 싼 워커(`thinking: disabled`)로 병렬 위임 | 비동기/예산 상한 내 | 모든 스웜 산출물은 `Origin::AgentText` / `Queued` 경유, 사람 `inbox accept` 전까지 순위 미반영 |

이 네 단계가 연결되면 `open-onto`는 단순히 들어온 문서를 검증하는 수동적 감사기에서 벗어나, **지도의 빈칸을 스스로 읽고(`Map`), 붐비는 에코 패치를 제때 떠나 미개척 언어와 반례로 건너가며(`MVT Foraging`), 오직 현실의 판정 결과로만 다음 탐색 전략을 교정하는(`Verdict-Grounded Non-Parametric Bandits`)** 빠르고 투명한 지식 엔진으로 작동하게 돼요.
