<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/brand/hero-dark.svg">
  <img src=".github/brand/hero-light.svg" alt="open-onto. 주장마다 그 뒤의 인용을 붙여 둠. 왼쪽 장부 줄 다섯 개 가운데 넷은 원문 속 밝게 칠한 인용과 실선으로 이어져 있고, 하나만 호박색 점선이 끊긴 채 빈 자리에서 멈춰 있음." width="100%">
</picture>

# open-onto

[![CI](https://github.com/wndi1130-dot/open-onto/actions/workflows/ci.yml/badge.svg)](https://github.com/wndi1130-dot/open-onto/actions/workflows/ci.yml)

공시, 논문, 규격서를 여러 개 펴 놓고 조사하다 보면 숫자가 서로 어긋나고 어떤 주장이 어디서 나왔는지 금방 잊어버림. 그래서 출처와 인용, 주장을 내 디스크의 장부 하나에 덧붙여 쌓고, 숫자끼리 맞는지와 초안이 근거를 다 다뤘는지 따져 보는 명령줄 도구 `onto`를 만들었음. API 키 없이 오프라인으로 돌아가고, MCP로 AI 코딩 에이전트에게 장부를 열어 줄 수도 있음.

[명령 안내](docs/usage.md) · [결과와 한계](docs/results.md) · [구조](docs/architecture.md) · [v6.0 전체 보고서](docs/benchmarks/v60_empirical_benchmark_report.md) · [English](README.md)

## 하는 일

| | |
|---|---|
| 장부 | 덧붙이기만 하고 고치지 않는 `ledger/events.jsonl`. `.onto/state.bin` 스냅숏은 SHA-256으로 맞는지 확인함 |
| 숫자 검사 | `onto conserve`가 숫자 하나하나를 따져서 서로 부딪히는 값, 미끼 값, 빠진 값, 비어 있는 자리를 찾아냄 |
| 초안 검사 | `onto pack`이 답에서 꼭 다뤄야 할 근거를 묶어 줌. 초안이 다툼을 하나라도 남겨 두면 `onto discharge`가 종료 코드 5로 끝남 |
| 오프라인 보고서 | `onto demo`와 `onto audit`가 따로 열 수 있는 HTML 파일 하나를 써 줌 |
| 에이전트 연결 | `onto mcp`가 stdio로 MCP(Model Context Protocol) 서버를 띄움. `--toolset g3`을 주면 도구 8개가 열림 |
| 분야 | [`lenses/`](lenses/)에 평범한 TOML 렌즈 11개가 있음. 분야별 규칙은 Rust 코드에 넣지 않았음 |
| 코드 | Rust 2024, `#![forbid(unsafe_code)]`, 직접 쓰는 외부 의존성 13개, SQLite 내장 |

`main`의 최근 CI(2026년 12월 30일)에서는 시험이 Windows 820개, Ubuntu 821개 돌았고 실패는 하나도 없었음.

v6.0 보고서에서 잰 값 가운데 셋만 옮겨 둠. 모두 Windows x86_64 릴리스 빌드에서 쟀음.

- 위반을 하나씩 심어 둔 WorldCode-3D 시험 세계 40개 중 34개를 잡았음. 깨끗한 대조군과 아슬아슬하게 비껴간 대조군 80개에서는 헛경보가 한 번도 없었음.
- LedgerScale-v2 묶음에서는 심어 둔 24건 중 19건을 찾았는데 19건 모두 맞았고, 음성 사례 30건은 하나도 걸지 않았음.
- 문서 56개가 든 장부에서 `onto conserve`가 371.2 ms 만에 끝났음(자체 `--timing` 출력 기준).

숫자마다 어떤 조건에서 쟀는지, 아직 놓치는 사례가 뭔지는 [docs/results.md](docs/results.md)에 적어 뒀음.

## 시작하는 법

Rust 툴체인이 있어야 함. `Cargo.toml`에 `rust-version = "1.89"`로 적혀 있고, CI는 Ubuntu와 Windows에서 stable로 빌드함.

```bash
cargo build --release --locked
# 실행 파일은 target/release/onto (Windows는 onto.exe)
```

먼저 내장된 합성 데이터로 돌려 보면 HTML 작업 화면을 만들어 브라우저로 열어 줌.

```bash
onto demo --open
```

내 `.txt`, `.md`, `.csv`, `.tsv` 파일이 든 폴더에서 겹치는 파일과 서로 안 맞는 숫자를 찾으려면 이렇게 함.

```bash
onto audit ./your-documents --html report.html
```

장부를 계속 두고 쓰면서 질문을 던지는 법.

```bash
onto --dir .onto-data init
onto --dir .onto-data ask "Which grid-storage expansion thesis survives real financing constraints?" --lens finance
onto --dir .onto-data add ./notes/filing_10k.txt --inquiry <INQ_ID>
onto --dir .onto-data conserve --inquiry <INQ_ID> --json
```

초안이 다뤄야 할 근거를 다 다뤘는지 보는 법.

```bash
onto --dir .onto-data pack "capex depreciation margin" --budget 4000 --inquiry <INQ_ID> --json > pack.json
onto --dir .onto-data discharge ./draft.md --pack pack.json --json
```

Claude Code, Codex 같은 MCP 호스트에 장부를 열어 주는 법.

```bash
onto --dir .onto-data mcp --toolset g3
```

LLM으로 내용을 뽑아내는 기능은 안 써도 됨. 쓰려면 내 키를 `ONTO_LLM_API_KEY`, `DEEPSEEK_API_KEY`, `OPENAI_API_KEY` 중 하나에 넣으면 됨. 세계 검사(`onto world`), 블라인드 배분(`onto deal`), 정렬(`onto align`) 같은 나머지 명령은 [명령 안내](docs/usage.md)에 다 있음.

## 돌아가는 방식

```mermaid
flowchart LR
  S[파일, 웹 페이지, 메모] --> A[onto add / note]
  A --> L[(덧붙이기만 하는 장부)]
  L --> C[conserve: 숫자 검사]
  L --> P[pack: 다뤄야 할 근거]
  P --> D[discharge: 초안 검사]
  L --> H[HTML 작업 화면]
  L --> M[MCP 서버]
```

웹 페이지는 SSRF(서버를 속여 내부망 주소로 요청을 보내게 하는 공격)를 막아 둔 클라이언트로 가져옴. 루프백과 사설망 주소는 막고 `robots.txt`를 지킴. `onto world check`처럼 살펴보기만 하는 명령은 장부를 읽기만 하고 쓰지 않음.

## 못 하는 것

- 자료가 적으면 그냥 LLM에 묻는 것보다 나을 게 없음. 문서 8개짜리 장부로 비교해 봤더니 `onto vantage --complement`로 쓴 초안이 승부가 난 쌍에서 16번 이기고 19번 졌음(45.7%, p = 0.736). 통계로 보면 비긴 셈인데, 문서 8개쯤은 컨텍스트 창 하나에 다 들어가서 그럼.
- 시설 여러 곳이 얽힌 문서 60개짜리 세계에서는 심어 둔 위반 12건 중 6건만 잡았음. 뽑아 두지 않은 환율이 필요하거나 문서끼리 겉으로 드러나지 않게 이어 봐야 하는 경우에는 짐작으로 경보를 내지 않고 못 잡은 것으로 남김.
- 비교 시험은 서로 다른 두 모델 계열의 LLM 심판이 채점했고, 사람이 가린 채로 채점한 적은 없음. 세계 시험과 커널 시험도 대부분 합성 사례임.
- 워크스페이스 크레이트 버전은 아직 `4.1.0`임. `v6.0`은 커밋과 보고서에서 부르는 릴리스 이름임.

## 더 보기

아래 문서는 모두 영어로 적혀 있음.

- [docs/usage.md](docs/usage.md): 원래 빠른 시작에 있던 명령 전부와 예전 문서 목차
- [docs/results.md](docs/results.md): v4.1부터 v6.0까지의 결과 표 전체와 한계
- [docs/architecture.md](docs/architecture.md): 크레이트 네 개가 각각 맡은 일
- [docs/benchmarks/](docs/benchmarks/), [docs/reviews/](docs/reviews/), [docs/research/](docs/research/): 측정 보고서, 독립 코드 검토, 조사 메모

## 라이선스

[Apache License, Version 2.0](LICENSE)을 따름. 개인 장부(`.onto-data/`, `raw/`, `ledger/`, `wiki/`, `onto.toml`)는 `.gitignore`로 저장소에서 빼 뒀음.

<sub>[귀제비](https://wndi1130-dot.github.io/)가 만들었음</sub>
