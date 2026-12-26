# 인문학·과학철학·사학사·해석학·논증 이론의 `open-onto` 적용 연구 보고서

> **작성:** Hydrogen-12 (1차 원전 조사 에이전트) · **작성일:** 2026-12-26  
> **대상 시스템:** `open-onto` (`.`, `#![forbid(unsafe_code)]`, 동기식 단일 바이너리 Rust + 추가 전용 `ledger/events.jsonl` + 재구축 가능한 SQLite FTS5 WAL + 렌즈 `lenses/*.toml` + 소유권 분리 Obsidian 위키 + MCP)  
> **목적:** Map → Exploration → Ledger 전 파이프라인이 단기 사건 소음, 단일 방법론 고착, 사후 땜질 가설, 출처 복제 착시, 논점 어긋남에 빠지지 않도록 과학철학·사학(사료비판·아날학파·미시사)·해석학·논증이론의 검증된 원전을 조사하고, 비강압적이고 `< 20 ms` 로컬 Rust 경로에 맞는 설계로 번역해요.  
> **서지 검증 원칙:** 아래 모든 서지(저자, 원제, 출판 연도, 출판사, DOI/ISBN/URL)는 이번 조사에서 `search_web`으로 1차 확인한 내용만 적었어요. 확인하지 않은 수치는 추측하거나 채워 넣지 않았어요.

---

## 요약: 왜 인문·역사·과학철학의 눈이 필요한가요

`open-onto`의 기존 기술 보고서들(`01`~`07`)은 그래프 검색(HippoRAG 2, RRF), 이중 시간 원장(Zep/Graphiti), 문헌 기반 발견(Swanson ABC, 구조적 구멍), 인지적 강제 개입의 한계(PITCH, Morae, CreativeDC)를 잘 짚고 있어요. 그런데 실제 탐색과 검증 현장에서는 검색 속도와 그래프 연결성만으로 해결되지 않는 인식론적 함정이 다섯 가지 반복돼요.

1. **사후 땜질의 함정 (Lakatos · Quine–Duhem):** 반례가 나올 때마다 가설의 핵심은 유지한 채 사후 예외 조항만 덧붙여 연명하는 이론(퇴행적 연구 프로그램)과, 실제로 새로운 사실을 예측해 맞히는 이론(진보적 연구 프로그램)을 구분하지 못하면 원장이 죽은 가설들로 가득 차요. 반대로, 보조 가설 하나가 틀렸을 뿐인데 핵심 주장 전체를 섣불리 폐기하는 오류도 생겨요.
2. **시간축 혼동의 함정 (Braudel):** 오늘의 뉴스나 사건(*événement*)과 중기 경기·정책 순환(*conjoncture*), 수년~수십 년 단위 구조(*longue durée*)를 같은 층위에 섞어 두면, 일시적 충격이 구조적 법칙처럼 보이고 장기 관성이 단기 변동으로 오독돼요.
3. **복제 출처 다수결과 침묵 오독의 함정 (Ranke · Lachmann/Maas · Bloch · Langlois & Seignobos):** 한 원전을 열 곳의 2차 매체가 베껴 적었을 때 독립 근거가 10개인 것처럼 세면 확률이 왜곡돼요. 또한 기록의 부재를 무조건 "그런 일 없음"으로 읽거나, 반대로 집단적 맹점을 드러내는 의미 있는 침묵을 놓쳐요.
4. **중심성 편향의 함정 (Peirce · Ginzburg · Kuhn · Feyerabend):** 빈도·연결 중심성(BM25/PPR)만 높이면 주류 서사가 이미 밀어내는 작은 단서(*indizi*)와 변칙 사례(anomaly)가 묻혀요. 발견은 흔히 주변부의 작은 균열에서 귀추(abduction)로 시작돼요.
5. **논점 불일치와 숨은 전제의 함정 (Toulmin · Stasis · Gadamer):** 두 주장이 충돌할 때 사실(Fact)이 다른지, 정의(Definition)가 다른지, 가치·중요도(Quality)가 다른지, 행동·관할(Policy)이 다른지 가려내지 않으면 서로 다른 층위에서 헛돌아요. 또한 주장과 근거를 잇는 숨은 논거(Warrant)와 해석자의 선이해(*Vorurteile*)가 드러나지 않으면 논쟁이 제자리걸음을 해요.

이 보고서는 위 다섯 가지 문제를 `open-onto`의 네 가지 설계 원칙(`P-1` 원장만 진실, `P-2` 모델은 제안만·사람 승인, `P-3` 결정적 0-LLM 순수 함수, `P-4` 로컬 단일 바이너리·SQLite·동기 코드)을 깨지 않으면서 `< 20 ms` 로컬 Rust 경로와 `lenses/*.toml`에 통합하는 방법을 정리해요.

---

## 0. 검증된 1차 원전 서지 목록

| 약칭 | 정확한 서지 제목 | 저자 (역자/편자) | 연도 / 출판사·학술지 | 검증된 식별자 (DOI / ISBN / URL) |
|---|---|---|---|---|
| **Duhem (1906/1954)** | *La Théorie physique: son objet et sa structure* (영역: *The Aim and Structure of Physical Theory*) | Pierre Duhem (영역: Philip P. Wiener) | 1906 (불문 초판) / 1954 (Princeton University Press) | ISBN `978-0691025247` (Princeton Science Library) |
| **Quine (1951)** | *Two Dogmas of Empiricism* | Willard Van Orman Quine | 1951 (*The Philosophical Review*, Vol. 60, No. 1, pp. 20–43) | [DOI: 10.2307/2181906](http://dx.doi.org/10.2307/2181906) |
| **Peirce (1903/1908)** | *Harvard Lectures on Pragmatism* (CP 5.189) · *A Neglected Argument for the Reality of God* | Charles Sanders Peirce | 1903 (강연; 1997 편저 SUNY Press) · 1908 (*The Hibbert Journal*, Vol. 7, pp. 90–112) | [SEP Peirce](https://plato.stanford.edu/entries/peirce-charles/) · [SEP Abduction](https://plato.stanford.edu/entries/abduction/) · [Wikisource 1908](https://en.wikisource.org/wiki/A_Neglected_Argument_for_the_Reality_God) |
| **Kuhn (1962/1970)** | *The Structure of Scientific Revolutions* | Thomas S. Kuhn | 1962 (1판) / 1970 (2판 증보, University of Chicago Press) | LCCN `62-19621` · ISBN `978-0226458032` (2판) · [SEP Kuhn](https://plato.stanford.edu/entries/thomas-kuhn/) |
| **Lakatos (1970/1978)** | *Falsification and the Methodology of Scientific Research Programmes* (in *Criticism and the Growth of Knowledge*, pp. 91–195) · *The Methodology of Scientific Research Programmes: Philosophical Papers (Vol. 1)* | Imre Lakatos (편: Lakatos & Musgrave 1970; Worrall & Currie 1978) | 1970 / 1978 (Cambridge University Press) | [DOI: 10.1017/CBO9781139171434.009](https://doi.org/10.1017/CBO9781139171434.009) · [DOI: 10.1017/CBO9780511621123](https://doi.org/10.1017/CBO9780511621123) · [SEP Lakatos](https://plato.stanford.edu/entries/lakatos/) |
| **Feyerabend (1975)** | *Against Method: Outline of an Anarchistic Theory of Knowledge* | Paul Feyerabend | 1975 (New Left Books / Humanities Press) | ISBN `978-0902308916` (1975 NLB) · [SEP Feyerabend](https://plato.stanford.edu/entries/feyerabend/) |
| **Ranke (1824)** | *Geschichten der romanischen und germanischen Völker von 1494 bis 1535* | Leopold von Ranke | 1824 (Leipzig & Berlin: G. Reimer) | [Bayerische Staatsbibliothek 디지털본](https://www.digitale-sammlungen.de/) (참고: 서문 `"wie es eigentlich gewesen"`) |
| **Langlois & Seignobos (1898)** | *Introduction aux études historiques* (영역: *Introduction to the Study of History*) | Charles-Victor Langlois, Charles Seignobos (영역: G. G. Berry) | 1898 (Paris: Hachette / London: Duckworth) | [Archive.org 불문](https://archive.org/details/introductionaux00lang) · [Archive.org 영문](https://archive.org/details/introductionto00lang) |
| **Maas (1927/1958)** | *Textkritik* (영역: *Textual Criticism*) | Paul Maas (영역: Barbara Flower) | 1927 (Teubner) / 1958 (Oxford: Clarendon Press) | ISBN `978-0198143185` · [Archive.org 1958](https://archive.org/details/textualcriticism0000maas) |
| **Bloch (1949/1953)** | *Apologie pour l'histoire ou Métier d'historien* (영역: *The Historian's Craft*) | Marc Bloch (영역: Peter Putnam) | 1949 (Paris: Armand Colin) / 1953 (New York: Alfred A. Knopf) | `10.1522/CLA.BLM.APO` (아카이브 식별자) |
| **Braudel (1949)** | *La Méditerranée et le monde méditerranéen à l'époque de Philippe II* | Fernand Braudel | 1949 (Paris: Armand Colin) | [Archive.org](https://archive.org/) (단행본 초판) |
| **Braudel (1958)** | *Histoire et sciences sociales : La longue durée* | Fernand Braudel | 1958 (*Annales. Économies, Sociétés, Civilisations*, Vol. 13, No. 4, pp. 725–753) | [DOI: 10.3406/ahess.1958.2781](https://doi.org/10.3406/ahess.1958.2781) |
| **Ginzburg (1979/1989)** | *Spie. Radici di un paradigma indiziario* (in *Crisi della ragione*, 1979; *Miti, emblemi, spie*, 1986; 영역: *Clues, Myths, and the Historical Method*, 1989) | Carlo Ginzburg (편: Aldo Gargani; 영역: John & Anne C. Tedeschi) | 1979 / 1986 (Torino: Einaudi) / 1989 (Johns Hopkins University Press) | ISBN `978-0-8018-3458-5` (1989 영문판) |
| **Gadamer (1960/1989)** | *Wahrheit und Methode. Grundzüge einer philosophischen Hermeneutik* (영역: *Truth and Method*, 2판 개정) | Hans-Georg Gadamer (영역: Joel Weinsheimer, Donald G. Marshall) | 1960 (Tübingen: Mohr Siebeck) / 1975·1989 (영역 Continuum) | ISBN `978-3-16-150211-8` (전집 Bd. 1) · `978-0826405852` (1989 영역) · [SEP Gadamer](https://plato.stanford.edu/entries/gadamer/) · [SEP Hermeneutics](https://plato.stanford.edu/entries/hermeneutics/) |
| **Toulmin (1958)** | *The Uses of Argument* | Stephen E. Toulmin | 1958 (Cambridge University Press) | [DOI: 10.1017/CBO9780511840005](https://doi.org/10.1017/CBO9780511840005) |
| **Cicero (1st c. BCE)** | *De Inventione* | Marcus Tullius Cicero | 기원전 1세기 (LCL 386, 1949 판) | [Perseus Scaife](https://scaife.perseus.org/library/urn:cts:latinLit:phi0474.phi036.perseus-lat1) · [Loeb LCL 386](https://www.loebclassics.com/view/marcus_tullius_cicero-de_inventione/1949/pb_LCL386.1.xml) |
| **Quintilian (1st c. CE)** | *Institutio Oratoria* (특히 Book III) | Marcus Fabius Quintilianus | 서기 1세기 (LCL 124) | [LacusCurtius Book III](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Quintilian/Institutio_Oratoria/3A*.html) · [Loeb LCL 124](https://www.loebclassics.com/view/quintilian-orators_education/2001/pb_LCL124.3.xml) |

*(참고: 기원전 2세기 테미노스의 헤르마고라스(Hermagoras of Temnos)가 정립한 스태시스 이론 원문은 단편으로만 전해지며, 키케로의 *De Inventione*과 퀸틸리아누스의 *Institutio Oratoria* 제3권이 현존하는 핵심 1차 문헌이에요.)*

---

## 1. 과학철학과 발견의 인식론 (Philosophy of Science & Discovery Epistemology)

### 1.1 라카토스(Imre Lakatos): 연구 프로그램과 진보적·퇴행적 문제이동
라카토스(1970, [DOI: 10.1017/CBO9781139171434.009](https://doi.org/10.1017/CBO9781139171434.009); 1978, [DOI: 10.1017/CBO9780511621123](https://doi.org/10.1017/CBO9780511621123))는 단일 가설이 반례 하나에 곧바로 반증된다는 포퍼식 소박한 반증주의와, 과학의 변화를 비합리적 전향으로 보는 쿤의 해석을 모두 넘어서기 위해 **과학적 연구 프로그램 방법론(MSRP)**을 제안했어요.

- **경성 핵(Hard Core) vs 보호대(Protective Belt):** 연구 프로그램은 방법론적 결단으로 쉽게 버리지 않는 핵심 전제(**경성 핵**)와, 반례·관측 오차·초기 조건을 흡수하며 수정되는 보조 가설들의 띠(**보호대**)로 나뉘어요.
- **이론적 진보 vs 경험적 진보 vs 퇴행적 문제이동(Problemshift):** 보호대를 고쳐 새 이론 $T_{n+1}$로 이동할 때의 건전성은 두 기준의 결합으로 판정해요.
  1. **이론적으로 진보적(theoretically progressive):** $T_{n+1}$이 이전 이론 $T_n$보다 **초과 경험적 내용(excess empirical content)**을 가지는가? 즉, 기존 이론이 예견하지 못했거나 금지했던 **새로운 사실(novel facts)**을 예측하는가?
  2. **경험적으로 진보적(empirically progressive):** 그 새로 예측한 초과 내용의 일부가 실제 관측이나 실험에서 **입증(corroborated)**되는가?
  3. **퇴행적 문제이동(degenerating problemshift):** 새로운 예측은 내놓지 못하거나 계속 빗나가면서, 이미 알려진 반례를 막기 위한 **사후적(ad-hoc) 보조 가설과 예외 조항**만 보호대에 덧붙이는 상태예요.

**`open-onto`에 주는 통찰:** 지식 그래프와 원장(Ledger)은 사실의 진위만 표시할 것이 아니라, **하나의 가설·전략 클러스터가 시간에 따라 진보하는지 퇴행하는지**를 추적해야 해요. 반례가 나올 때마다 원장에 예외 조건(`rebuttal`, 범위 축소, 사후 `Supersede`)만 쌓이고 사전 예측 적중이 0건이면, 그 가설은 명백히 퇴행 중이라는 신호를 조용히 보여 줄 수 있어요.

### 1.2 퍼스(Charles Sanders Peirce): 귀추(Abduction / Retroduction)의 논리
퍼스(1903, CP 5.189; 1908)는 연역(필연적 도출)이나 귀납(빈도 일반화)만으로는 새로운 설명 가설이 전혀 탄생하지 않는다고 보았어요. 탐구는 언제나 기대를 깨는 **놀라운 사실(surprising fact)**에서 시작해요(CP 5.189):

> *"놀라운 사실 $C$가 관측되었다. 그런데 만약 $A$가 참이라면 $C$는 당연한 일이 될 것이다. 그러므로 $A$가 참이라고 의심해 볼 이유가 있다."*

**`open-onto`에 주는 통찰:** 기존 시스템들은 기존 스키마에 맞지 않는 관측 $C$를 "오류"나 "잡음"으로 버려요. 그러나 퍼스식 귀추의 출발점은 바로 **현재 모델이 설명하지 못하는 변칙($C$)**이에요. `open-onto`의 탐색(Exploration) 단계에서 변칙 노드를 지우거나 낮은 점수로 묻지 않고, *"이 변칙이 당연해지려면 어떤 숨은 연결·제약($A$)이 참이어야 하는가?"*를 묻는 귀추 후보 생성기로 연결해야 해요.

### 1.3 쿤(Thomas Kuhn)과 파이어아벤드(Paul Feyerabend): 변칙 축적과 방법론적 다원주의
- **쿤(1962, 1970):** 정상과학은 지배적 패러다임 안에서 퍼즐을 풀지만, 기존 틀로 해소되지 않는 **변칙(anomaly)**이 특정 경계에 반복적으로 쌓이면 위기(crisis)와 패러다임 전환이 일어나요. 또한 경쟁 패러다임은 개념어와 평가 기준이 서로 어긋나는 **공약불가능성(incommensurability)**을 띠어요.
- **파이어아벤드(1975):** *Against Method*에서 단일하고 고정된 "과학적 방법" 규칙을 강제하면 발견이 질식한다고 논증했어요. 이미 잘 확립된 사실이나 지배적 이론에 정면으로 어긋나는 가설을 의도적으로 시험하는 **반귀납(counter-induction)**과 방법론적 다원주의가 없으면, 기존 틀의 맹점을 아예 볼 수 없기 때문이에요.

**`open-onto`에 주는 통찰:** `open-onto`의 검증 규칙이나 단일 렌즈가 "유일한 정답 판독기"처럼 작동해 탐색을 검열하면 안 돼요. 쿤이 말한 변칙 밀집 구역을 지도(Map)에서 지우지 말고 드러내야 하며, 파이어아벤드의 경고처럼 **렌즈(TOML)는 고정된 강제 규칙이 아니라 서로 다른 방법론을 나란히 켜고 끄는 다원적 안경**이어야 해요.

### 1.4 콰인–뒤앙 논제(Quine–Duhem Thesis): 전체론적 시험과 보조 가설 묶음
뒤앙(1906/1954)은 물리학 실험이 단일 가설만을 고립시켜 시험할 수 없음을 보였고, 콰인(1951, [DOI: 10.2307/2181906](http://dx.doi.org/10.2307/2181906))은 이를 **인식론적 전체론(confirmation holism, "믿음의 거미줄")**으로 확장했어요. 예측 $P$가 실패했을 때 경험의 법정에 서는 것은 핵심 주장 $H$ 하나가 아니라 **$(H \land A_1 \land A_2 \dots \land A_n)$라는 보조 가설 묶음 전체**예요.

**`open-onto`에 주는 통찰:** 어떤 예측이 빗나갔을 때 `open-onto`가 핵심 주장 $H$를 곧바로 `Contested`나 무효(`Supersede`)로 단정하면 위험해요. 측정 조건, 단위, 시간 범위, 출처 맥락 등 **어느 보조 가정 $A_i$가 함께 전제되었는지**를 링크와 한정어(qualifier)로 묶어 보여 주어야, 핵심을 버릴지 보조 가정을 고칠지 정확히 판단할 수 있어요.

---

## 2. 사학사, 사료 비판과 다중 시간척도 구조 (Historiography, Source Criticism & Multi-Timescale Structure)

### 2.1 브로델(Fernand Braudel)과 아날학파: 3중 시간척도 분리
페르낭 브로델(1949; 1958, [DOI: 10.3406/ahess.1958.2781](https://doi.org/10.3406/ahess.1958.2781))은 역사와 사회현상을 단일한 시계로 재지 않고 속도가 다른 **세 층위의 시간**으로 분리했어요.

| 시간척도 | 원어 / 특성 | 분석 대상 예시 | 분석 실패 시 생기는 왜곡 |
|---|---|---|---|
| **사건사 (단기)** | *Événements* (표면의 파문·먼지) | 일일 보도, 단일 정책 발표, 특정 인물의 발언, 일시적 가격 급등 | 표면 소음을 구조적 변화로 과잉 해석함 |
| **국면·순환 (중기)** | *Conjonctures* (10~50년 주기·추세) | 경기 사이클, 기술 채택 물결, 제도 개편 주기, 세대 교체 | 순환적 상승·하강을 영구 추세로 착각함 |
| **장기지속 (구조)** | *Longue Durée* (수십~수백 년 구조) | 지리·인구·물류망·언어·습속·기초 제도·물리적 제약 | 단기 사건만으로 설명하려다 진짜 원인을 놓침 |

**`open-onto`에 주는 통찰:** `open-onto`의 이중 시간(`valid_from`, `valid_to`, `recorded_at`)은 "언제 사실이었는가"를 잡지만, **"이 주장이 어느 시간척도에 속하는가"**는 따로 구분해 주지 않아요. `event` / `cycle` / `structure` 척도 구분이 들어가면, 1일 치 사건 보도를 근거로 10년 구조 결론을 내리는 **시간척도 불일치(timescale mismatch)**를 즉시 짚어낼 수 있어요.

### 2.2 랑케·라흐만 계통학(Stemmatics)·블로크: 사료 비판과 계보 추적
- **랑케(1824)의 사료 비판(*Quellenkritik*):** *"본래 어떠했는가(wie es eigentlich gewesen)"*를 밝히기 위해 2차 서사가 아니라 1차 당대 기록의 생성 맥락·작성 시점·의도를 따지는 전통이에요.
- **라흐만 계통학(Stemmatics)과 파울 마스(1927/1958):** 사본들을 대조해 원형과의 계통도(*stemma codicum*)를 복원할 때 핵심 규칙은 **서술적 사본 배제(*eliminatio codicum descriptorum*)**예요. 현존하는 원본 $A$에서 베껴 쓴 사본 $B$가 아무리 많아도 $B$는 독립된 증언이 아니며, **공유된 오류(shared errors)**를 추적하면 누가 누구를 베꼈는지 계보가 드러나요.
- **마르크 블로크(1949/1953, `10.1522/CLA.BLM.APO`):** 증언을 작자가 믿게 하려 쓴 **의도적 증언**과 작자가 무심코 남긴 **비의도적 증거(*témoignages involontaires*)**로 나누고, 증인의 관찰 위치와 이해관계(**누구에게 이익인가, *Cui Bono***)를 함께 검증해야 한다고 강조했어요.

**`open-onto`에 주는 통찰:** `DESIGN_SPEC_v1.0_fable.md`에서도 이미 *"같은 글을 베낀 열 군데는 한 표로 세요(출처 묶음별 Noisy-OR)"*라고 짚었지만, 한 걸음 더 나가면 **1차 목격/원자료(`primary_witness`) vs 2차 요약/해설(`secondary_report`) vs 파생 복제(`derivative_copy`)**의 계보(stemma)를 구별할 수 있어요. 1차 원천과 파생 복제본이 같은 군집으로 묶이면 헛된 다수결 착시가 사라져요.

### 2.3 침묵으로부터의 논증(*Argumentum ex silentio*)의 엄격한 조건
- **랑글루아 & 세이뇨보(1898):** 문서에 어떤 사실이 안 나온다고 해서 그 일이 없었다고 단정하는 것은 매우 위험해요. 침묵이 증거가 되려면 세 조건이 동시에 맞아야 해요. ① 저자가 그 사실을 알 수 있는 위치에 있었는가, ② 저자가 전체를 기록할 의도나 의무가 있었는가, ③ 해당 장르·맥락상 그 사실이 자연스럽게 언급되었어야 할 만큼 중요했는가.
- **블로크(1949/1953):** 기록의 침묵을 단순 결손으로만 보지 않고, **당대의 기록 장치가 무엇을 중요하게 여기고 무엇을 의식적으로/무의식적으로 배제했는지 보여 주는 구조적 징후**로 읽어요.

**`open-onto`에 주는 통찰:** `open-onto`의 `SearchAbsence`는 "검색해 봤는데 없었다"를 남기는 훌륭한 장치예요. 여기에 사학의 기준을 더하면, 부재 기록을 **단순 미색인/범위 밖(`missing_record`)**, **당연히 있어야 할 자리의 유의미한 침묵(`meaningful_silence`)**, **전체 출처 군집이 공통으로 외면하는 구조적 사각지대(`structural_blind_spot`)**로 구별해 과잉 추론과 맹점 방치를 둘 다 막을 수 있어요.

### 2.4 카를로 긴즈부르그(Carlo Ginzburg): 징후적 패러다임(Evidential Paradigm)과 미시사
긴즈부르그(1979; 1986; 1989, ISBN `978-0-8018-3458-5`)는 갈릴레오식 보편 법칙·수량 평균화와 대비되는 또 하나의 인식 계보인 **징후적 패러다임(*paradigma indiziario*)**을 복원했어요. 모렐리의 미술 감정(화가의 모방하기 쉬운 큰 구도가 아니라 귓불·손톱 같은 무의식적 세부 필치로 진위를 가림), 셜록 홈즈, 프로이트의 말실수 분석처럼, **주류 서사가 사소하다고 흘려버린 변두리의 작은 단서(*indizi*)**가 오히려 전체 시스템의 숨은 구조를 드러낸다는 통찰이에요.

**`open-onto`에 주는 통찰:** 그래프 검색에서 차수(degree)가 높고 여러 문서가 반복 인용하는 주장만 상단에 띄우면, 긴즈부르그가 말한 작은 결정적 단서가 영원히 묻혀요. 차수는 낮지만(`degree <= 2..3`) 서로 다른 클러스터의 전제를 건드리거나 모순을 일으키는 **고립 단서·주변 변칙**을 별도로 건져 올리는 경로가 필요해요.

---

## 3. 해석학, 수사학 및 논증 이론 (Hermeneutics, Rhetoric & Argumentation Theory)

### 3.1 가다머(Hans-Georg Gadamer): 해석학적 순환과 선이해(*Vorurteile*) 드러내기
가다머(1960/1989, [SEP Gadamer](https://plato.stanford.edu/entries/gadamer/))는 이해를 백지 상태에서 데이터를 수동적으로 복사하는 작업으로 보지 않았어요.

- **해석학적 순환(Hermeneutic Circle):** 부분(개별 문장·사례)은 전체(맥락·가설·역사적 지평)를 전제해야 읽히고, 반대로 전체는 부분들의 새로운 증거가 들어올 때마다 계속 다시 쓰여야 해요.
- **선이해(*Vorurteile*)와 지평 융합(*Horizontverschmelzung*):** 해석자가 가진 선판단(*Vorurteile*)은 없애야 할 오물이 아니라 이해를 가능하게 하는 출발점이지만, 성찰되지 않은 선이해는 눈을 가리는 편견이 돼요. 자료의 지평과 현재 질문자의 지평이 부딪칠 때 숨어 있던 선이해가 수면 위로 드러나요.

**`open-onto`에 주는 통찰:** `open-onto`는 부분(`Statement`, `micro` 인용)에서 전체(`Inquiry`, `macro` 클러스터)로 한 번만 올라가는 일방통행이 아니라, **새로운 `micro` 단서가 들어왔을 때 기존 `macro` 묶음이나 엔티티 경계 자체를 다시 쪼개거나 재해석하도록 제안하는 순환 고리**가 있어야 해요.

### 3.2 툴민(Stephen Toulmin): 논증의 6요소와 숨은 논거(Warrant) 적출
툴민(1958, [DOI: 10.1017/CBO9780511840005](https://doi.org/10.1017/CBO9780511840005))은 형식 삼단논법("모든 사람은 죽는다")이 실제 논증을 왜곡한다고 보고, 실용적 논증을 여섯 칸으로 해부했어요.

1. **자료(Data / Grounds):** 출발점이 되는 관찰 사실·근거.
2. **주장(Claim):** 도달하려는 결론.
3. **논거(Warrant):** **"자료에서 주장으로 건너가도 된다"고 허락해 주는 다리 규칙** — 실제 텍스트나 대화에서는 **대부분 생략되어 숨어 있어요.**
4. **뒷받침(Backing):** 그 논거 자체가 왜 성립하는지 대는 법칙·통계·권위·원리.
5. **한정어(Qualifier):** *"대체로"*, *"특정 조건에서"*, *"아마도"* 같은 강도와 범위 표시.
6. **반박 조건(Rebuttal):** *"단, ~한 예외가 아니라면"*처럼 논거의 효력이 멈추는 경계 조건.

**`open-onto`에 주는 통찰:** 현재 지식 그래프의 `A -> supports/causes -> B` 링크는 흔히 자료(`Data`)와 주장(`Claim`)만 잇고, **왜 A가 B를 뒷받침하는지(Warrant)**와 **언제 그 규칙이 깨지는지(Rebuttal)**는 문장 속에 파묻혀 있어요. 두 모델이나 두 출처가 같은 데이터를 보고도 정반대 주장을 할 때, 진짜 차이는 데이터가 아니라 숨어 있는 `Warrant`와 `Rebuttal`에 있어요.

### 3.3 고전 스태시스 이론(Stasis Theory): 불일치의 정확한 층위 판별
고대 그리스의 헤르마고라스(기원전 2세기)가 체계화하고 키케로(*De Inventione*)와 퀸틸리아누스(*Institutio Oratoria* 제3권)가 완성한 스태시스(stasis / *constitutio*) 이론은, 두 입장이 충돌할 때 **정확히 어느 질문에서 멈춰 서 있는지** 네 단계로 가려내는 방법이에요.

| 스태시스 층위 | 라틴·그리스 원어 | 핵심 질문 | 해소 행동 |
|---|---|---|---|
| **1. 사실·추측 (Fact / Conjecture)** | *Stochasmos* / *An sit* | "그런 일이 실제로 일어났는가? 존재하는가?" | 1차 사료·인용 구간(`micro`) 확인, 부재 검증 |
| **2. 정의·분류 (Definition)** | *Horos* / *Quid sit* | "일어난 그 일은 어떤 범주·개념인가?" | `EntityRef` 경계 분리, `Criterion` 정의 정렬 |
| **3. 가치·질 (Quality / Value)** | *Poiotes* / *Quale sit* | "그것이 얼마나 중대한가? 정당한가? 좋은가 나쁜가?" | 트레이드오프 가중치, `Inquiry` 순위·민감도 탐색 |
| **4. 절차·정책·관할 (Policy / Jurisdiction)** | *Metalepsis* / *Translatio* | "그러므로 지금 누가 무엇을 해야 하는가? 이 도구가 다룰 사안인가?" | 행동 제안(`opportunity` / `decide`), 의사결정 포크 |

**`open-onto`에 주는 통찰:** 지금 많은 AI 토론이나 `Contested` 목록은 1층(`fact`: 수치가 맞는지)의 싸움과 3층(`value`: 어느 가중치가 중요한지)의 싸움, 2층(`definition`: 같은 단어로 다른 대상을 부름)의 싸움을 한 바구니에 섞어 둬요. 충돌한 두 주장 쌍에 **스태시스 층위(`fact | definition | value | action`)**만 붙여 주어도, 불필요한 말싸움이 멈추고 바로 다음 행동(검색 vs 정의 분리 vs 가중치 확인)이 결정돼요.

---

## 4. `open-onto` 구체적 번역 (Map → Exploration → Ledger, `< 20 ms` 로컬 Rust + 렌즈)

`open-onto`의 핵심 제약(`#![forbid(unsafe_code)]`, 동기 Rust + SQLite, 구조체 동결·이벤트 확장, P-1~P-4, 강제 양식 금지)을 그대로 지키면서 위 네 분야의 핵심 기제를 옮기는 4가지 경량 설계안이에요.

### 설계 요약표: 4대 인문·철학 메커니즘 ↔ `open-onto` 구현 대응

| 원전 개념 | `open-onto` 내 기능 | 실행 경로 및 비용 | 핵심 산출물 (비강압적) |
|---|---|---|---|
| **Braudel 3중 시간척도** | `timescale` 한정어 + `onto_zoom` 시간층 분리 | 순수 Rust 태그/집계 (`< 2 ms`, LLM 0회) | `event \| cycle \| structure` 배지 + 척도 불일치(`timescale_mismatch`) 경고 |
| **Toulmin Warrant + Stasis** | 충돌 쌍 스태시스 분류 + 렌즈 선택 슬롯(`warrant`, `rebuttal`) | 충돌 규칙 휴리스틱 (`< 5 ms`) + 추출/검토 시 선택적 슬롯 | `clash_stasis: fact \| definition \| value \| action` + 숨은 논거 노출 |
| **Lakatos + Quine–Duhem** | 가설·연구 프로그램 궤적 추적기 + 보조가정 묶음 점검 | 추가 전용 원장 순회/SQLite 집계 (`< 5 ms`, LLM 0회) | `Progressive \| Mixed \| Degenerating \| Untested` 상태 + 보조가정 붕괴 분리 |
| **Stemmatics + Ex Silentio + Ginzburg + Gadamer** | 원천 계보 중복 감쇠 + 부재 3분류 + 주변 변칙(`indizi`) 탐지 | CSR/SQLite 1차-파생 그래프 + 저차수 변칙 필터 (`< 10 ms`) | 독립 계보 수(`stems`), 부재 성격 태그, 저차수 고놀람 단서 상단 노출 |

---

### 4.1 (a) 브로델 3중 시간척도(`event` | `cycle` | `structure`)와 줌 뷰(Zoom)
- **원장·한정어 확장(비강압적):** 기존 `explore.toml`의 `extract_qualifiers = ["unit", "basis", "place", "valid_from"]`와 동일한 **선택적 한정어** 방식으로 `timescale`(`event` | `cycle` | `structure`)을 둬요. 사용자가 적지 않아도 강제 거부하지 않고, `valid_from`~`valid_to` 간격이나 출처 유형·문장 시제 단서로 선택적 힌트만 붙여요(또는 추후 이벤트로 갱신해요).
- **`onto_zoom` 계층 연동 (`07` 보고서 확장):**
  - `L1 macro` 지도에서는 `structure`와 `cycle` 노드를 기본 뼈대로 세우고, `event` 노드는 최근 급증 클러스터나 변칙으로만 요약해 **단기 뉴스가 지도를 덮는 현상**을 막아요.
  - **시간척도 불일치 경고 (`discover()` 순수 함수):** `timescale = "event"`인 주장만 근거(`supports`)로 삼아 `timescale = "structure"`인 주장을 지탱하는 링크가 발견되면, `radar` 사이드카에 `[Timescale Mismatch: 단기 사건 1건으로 장기 구조 주장 지탱]`을 1줄로 띄워요.

### 4.2 (b) 툴민 `Warrant`와 고전 스태시스 충돌 분류기(`fact | definition | value | action`)
- **강제 6칸 입력 금지:** 모든 노트에 툴민 6요소를 쓰라고 요구하면 `open-onto`가 관료주의 감옥이 돼요. 대신 **두 주장이 충돌(`Contradicts` / `Contrasts` / `Contested`)할 때와 심층 렌즈(`mechanism.toml`, `decide.toml`)를 켤 때만** 작동시켜요.
- **스태시스 불일치 분류 (`classify_clash_stasis`, 순수 Rust `< 5 ms`):**
  두 충돌 주장 $S_1, S_2$의 구조적 차이를 결정적 규칙으로 분류해요:
  1. **`fact` (사실/추측 층위):** 같은 엔티티·단위·정의 아래서 수치 구간 `[lo, hi]`가 겹치지 않거나, 한쪽이 `NotEntailed` / `SearchAbsence`인 경우 → 권장 다음 행동: *원문 `micro` 스팬 대조 또는 1차 출처 추가 조회*.
  2. **`definition` (정의/분류 층위):** 공유 키워드는 같으나 `EntityRef.kind`가 다르거나 `unit`/`basis`/`place` 한정어가 어긋난 경우 (예: 매출 vs 순이익, 명목 vs 실질) → 권장 다음 행동: *엔티티 분리 또는 단위/기준 정렬*.
  3. **`value` (가치/질 층위):** 사실과 정의는 일치하나 `Inquiry`의 서로 다른 `Criterion`을 들거나 평가 방향/우선순위가 다른 경우 → 권장 다음 행동: *`Inquiry` 가중치 민감도 비교(`Morae` 선택 포크)*.
  4. **`action` (절차/정책/관할 층위):** 평가까지는 같으나 실행 주체·기한·도구 적합성·적용 순서가 충돌하는 경우 → 권장 다음 행동: *`decide` 렌즈의 실행 제약·되돌림 비용 점검*.
- **숨은 논거(`Warrant`)와 반박 조건(`Rebuttal`) 표면화:**
  `Link`의 `statement` 또는 `mechanism`/`inversion` 렌즈 슬롯에 선택적으로 `warrant`(연결 규칙)와 `rebuttal`(예외 조건)을 추출·기록해요. 이렇게 하면 콰인–뒤앙 논제대로 예측이 틀렸을 때 **"주장 자체가 거짓인가, 아니면 연결 규칙(`warrant`)의 예외 조건(`rebuttal`)에 걸린 것인가?"**를 분리해 점검할 수 있어요.

### 4.3 (c) 라카토스 진보-퇴행 원장 추적기 & 콰인–뒤앙 보조가정 점검
`open-onto`의 추가 전용 원장(`ledger/events.jsonl`)은 시간에 따른 가설 수정 이력을 이미 온전히 보존하고 있어요. 이를 순수 Rust로 읽어 **라카토스 건전성 지표**를 LLM 호출 없이 계산할 수 있어요(`< 5 ms`):

- **추적 대상:** 하나의 핵심 가설 클러스터(예: `Inquiry`의 특정 `Option`, 또는 `core`로 표시된 핵심 `Statement`와 그 파생 예측들).
- **결정적 카운터 2쌍:**
  1. **진보 신호 ($N_{\text{prog}}$ — 이론적 + 경험적 진보):** 가설이 제기된 시점(`recorded_at` 또는 사전 예측 태그) **이후에** 발행·관측된 **독립 출처 계보**에 의해 새로 입증(`Entails`)된 파생 예측·연결의 수.
  2. **퇴행 신호 ($N_{\text{adhoc}}$ — 사후 보호대 땜질):** 반례(`Contradicts` / `NotEntailed`)가 원장에 기록된 **뒤에**, 새 예측 입증 없이 기존 주장에 사후 예외 조건(`rebuttal` 추가), 범위 축소 `Supersede`, 또는 임시 변명을 덧붙인 횟수.
- **비강압적 상태 배지:**
  - `Progressive`: $N_{\text{prog}} \ge 1$ 이고 최근 변동이 새 입증을 동반함.
  - `Degenerating`: 최근 $k$회(예: 2회 이상) 수정이 모두 사후 예외 축소(`N_adhoc` 증가)뿐이고 새로운 입증 예측($N_{\text{prog}}$)이 0건인 상태.
  - `Mixed` / `Untested`: 아직 시간차 검증이나 사후 수정 이력이 충분치 않음.
- **콰인–뒤앙 보조가정 분리뷰:** 가설이 반박되었을 때 그 주장에 매달린 `Link` 중 **보조 가정/전제(`warrant`, `basis`, `timescale`)** 노드들을 함께 나열해, 핵심을 버리기 전에 *"보조 전제 중 어떤 것이 바뀌었을 때 예측이 복구되는가"*를 사용자가 판단하게 도와요. (P-2 원칙대로 시스템은 자동으로 가설을 폐기하지 않고 진단만 띄워요.)

### 4.4 (d) 계통학(1차 vs 파생 출처), *Ex Silentio* 판별문, 긴즈부르그 변칙 단서, 가다머 순환
1. **라흐만 계통학 기반 출처 계보 중복 감쇠 (`Source Stemmatics`):**
   - `Source` / `SourceRevision` 사이에 `cites` / `derived_from` 관계가 있거나, 원장 내 FTS5/문자열 유사도가 높으면서 발행 시각(`published_at`)이 더 늦고 새로운 1차 데이터(숫자·관측 스팬)를 추가하지 않은 문서는 **동일 계보(`stemma_root`)의 파생 사본(`derivative_copy`)**으로 묶어요.
   - `verify`의 출처 묶음 Noisy-OR 집계에서 한 계보의 10개 파생 기사는 **독립 표 1개**로만 계산하고, 1차 목격/원자료(`primary_witness`)인지, 2차 요약(`secondary_report`)인지, 이해관계(`cui_bono` 메모)가 있는지 메타태그로만 조용히 표시해요.
2. **랑글루아·블로크식 *Ex Silentio* 3분류 (`SearchAbsence` 정교화):**
   부재 기록(`SearchAbsence`)을 낼 때 맹목적으로 "없음"이라 하지 않고 3가지 성격을 구분해요:
   - `unsearched_or_out_of_scope`: 검색 범위·언어·시기가 맞지 않아 못 찾음(무효한 부재 추론 경고).
   - `meaningful_silence` (랑글루아–세이뇨보 3조건 충족): 해당 출처가 **당연히 알 위치에 있고, 기록할 장르적·제도적 의무가 있으며, 언급되었어야 할 사안인데도 빠진 경우**.
   - `structural_blind_spot` (블로크식 비의도적 증거): 여러 출처 군집을 가로질러 **특정 이해당사자·시간척도(`longue durée`)·계층에 대한 기록 자체가 통째로 비어 있는 구조적 맹점** 발견.
3. **긴즈부르그 주변 단서(`indizi`)와 퍼스 귀추 감지기 (`discover()` 확장, `< 10 ms`):**
   - 기존 BM25·PPR은 연결이 많은 중심 노드(hub)에 유리해요. `discover()`에 **저차수 고놀람 단서 스캔**을 하나 더해요: 그래프 차수(degree)는 낮지만(`1..3`), ① `anomaly` 슬롯이나 `Contrasts`/`Contradicts` 엣지를 지니고, ② 독립된 출처 계보(`stems >= 2`) 또는 1차 목격 스팬(`VerbatimVerified`)에 근거하며, ③ 현재 다수 클러스터의 핵심 전제와 어긋나는 노드를 **"긴즈부르그 단서(`Indizio`)"**로 상위 1~2개만 `radar`에 띄워요.
   - 이때 함께 던지는 질문은 1줄짜리 퍼스 귀추 프롬프트예요: *"만약 이 주변 단서가 정상(당연한 결과)이 되려면, 기존 지도의 어떤 전제가 틀렸거나 빠져 있어야 하나요?"*
4. **가다머 해석학적 순환(부분 ↔ 전체 재편)과 파이어아벤드 렌즈 다원주의:**
   - **해석학적 순환 훅:** 한 `Entity`에 속한 `micro` 주장들 사이에서 `definition` 층위 스태시스 충돌이나 서로 양립 불가한 `timescale` 패턴이 2건 이상 쌓이면, 시스템이 자동으로 병합·분할하지 않고(P-2) **"엔티티 분할/재정의 후보(Hermeneutic Split Candidate)"**로 큐에 올려 전체 지도를 다시 그리게 해요.
   - **파이어아벤드식 렌즈 다원주의:** `lenses/*.toml`에 기존 `explore`·`mechanism`·`opportunity`·`learn`·`decide` 외에 **역사·해석학 관점 렌즈(`lenses/genealogy_critique.toml` — 시간척도·출처 계보·침묵·숨은 논거·스태시스 확인용)**를 선택형으로 두고, 어느 렌즈도 다른 렌즈나 자유 탐색을 막지 못하게 유지해요.

---

## 5. 적용 시 피해야 할 반패턴 (Anti-Patterns)

1. **자동 폐기·자동 병합 금지 (`P-2` 위반):** 라카토스 지수가 `Degenerating`이거나 출처가 `derivative_copy`라고 해서 원장 데이터를 자동으로 지우거나 `Supersede`하지 않아요. 판단은 순수 함수가 계산해 보여 주고, 결정은 사람만 내려요.
2. **모든 기록에 스태시스·툴민·시간척도 입력을 강제하지 않기:** 일반 `onto note`나 `onto_add_text`는 여전히 1줄 입력으로 `< 5 ms` 안에 끝나야 해요. 위 구조는 **충돌(`Contested`)·줌(`onto_zoom`)·발견(`discover()`)·특정 렌즈 실행 시에만** 조용히 작동하는 망원경이자 나침반이어야 해요.
3. **LLM 호출을 읽기 경로에 넣지 않기 (`P-3`, `< 20 ms` 목표):** 시간척도 불일치, 라카토스 진보/퇴행 집계, 출처 계보 중복 감쇠, 저차수 긴즈부르그 단서 추출은 모두 원장 이벤트와 SQLite 인덱스만으로 **LLM 0회**로 계산할 수 있어요.
