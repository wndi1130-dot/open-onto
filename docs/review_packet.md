# 설계 재검토 및 레퍼런스·논문 검증 요청 (`.` v0.1)

다음 파일의 설계 초안을 냉정하게 재검토해 주세요: `open-onto` v0.1 (개인 사용 + 오픈소스화 목적의 범용 순수 Rust 오토-온톨로지 · 컴파일드 LLM 위키 · 5대 사고모드/역방향 분석 엔진).

**핵심 전제:**
- 상용 출시/VC 경쟁 목적이 아니라 **내가 매일 쓰면서 오픈소스로 키우는 도구**입니다.
- **어떤 주제(창업·공모전, 주식·거시경제, AI·기술, 새 분야 고속 학습 등)를 던져도 하드코딩 없이 작동**해야 합니다.
- 구현은 **DeepSeek 1214 스웜**으로 모듈별 병렬 구현할 예정이므로, 모듈 경계와 계약(trait/struct/CLI)이 명확하고 과설계가 없어야 합니다.

**반드시 검토할 4가지 (아첨 금지, 근거 `[V]`/`[V2]`/`[?]` 구분, 웹 검색 가능 시 1차 출처·논문·Rust 크레이트 최신 상태 직접 확인):**
1. **레퍼런스 & 관련 논문 교차 검증:** 2024–2026 관련 학술 논문(자동 온톨로지, LLM 위키, 근거 추출/검증, 센스메이킹, 다중 홉 검색, 인식론적 주장 표현)과 오픈소스/Rust 크레이트(`rusqlite` FTS5, HTML→MD, MCP stdio, 경량 임베딩/BM25/PPR 등) 중 우리가 놓친 더 좋은 레퍼런스나 잘못 인용한 전제가 있는지 확인해 주세요.
2. **데이터 모델·검증·위키 동기화 결함 적발:** 6대 레코드(`SourceRevision`, `Statement`, `EntityRef/Identity`, `Link`, `Inquiry`, `SearchAbsence/Verdict`), JSONL+SQLite 동기화, CJK 2-gram FTS5, Obsidian `<!-- onto:human:begin -->` 영역 잠금, 순환 인용 차단, `t_known` 전파에서 실제로 깨질 엣지케이스와 버그를 짚어 주세요.
3. **딥시크 스웜 병렬 구현 적합성 및 절제:** 4개 크레이트(`onto-core`, `onto-ingest`, `onto-llm`, `onto-cli`) 구조에서 스웜 구현 시 인터페이스 드리프트·과설계 위험이 있는 부분을 잘라내고, **v0.1에서 반드시 고정할 정확한 Rust 타입·트레이트·CLI/MCP 계약**을 제안해 주세요.
4. **숨은 도메인 편향 최종 점검:** 여전히 특정 도메인(공급망·감사·비교표 등)에 치우친 잔재가 남아 있는지 확인하고, 진짜로 아무 주제나 첫 1분 만에 매끄럽게 돌아가는 설계 보완안을 제시해 주세요.

한국어(`~요`체), 핵심 수정 권고(BLOCKER / REDESIGN / KEEP)를 맨 위에 표로 정리한 뒤 상세 근거를 써 주세요.
(Exa는 호출하지 말고 내장 검색/조회만 사용하세요.)


---

# `open-onto` (`onto`) — v0.1 Technical Design Specification

> **Date:** 2026-12-26 · **License:** Apache-2.0 · **Path:** `.`  
> **Nature:** Personal-first, open-sourced-as-built **Domain-Agnostic Auto-Ontology + Compiled Living LLM Wiki + Inquiry & Backward-Induction Engine** in pure Rust (`#![forbid(unsafe_code)]`).

---

## 1. Core Design Philosophy & Scope

1. **Personal Weapon First, Open-Source Cleanliness From Day 1:**
   - Built to be used daily by a single ambitious thinker/builder across **any topic** — startup contests, macro/economics/equities, AI/tech strategy, rapid deep learning/R&D — and shared cleanly as Apache-2.0 OSS (`BYOK`, zero secrets, zero hardcoding).
2. **100% Domain-Agnostic Core (Zero Domain Words in Code):**
   - No hardcoded rare-earth, finance, or contest schemas inside the Rust kernel. Any topic works zero-shot out of the box via emergent structure + optional user-editable templates.
3. **Truth Hierarchy (Anti-Hallucination & Anti-Graveyard):**
   - **Immutable Source Truth:** `raw/` snapshots (`SourceRevision` with SHA-256, URL/path, `published_at`, `retrieved_at`).
   - **Structured Epistemic Truth:** Append-only `ledger/events.jsonl` separating **`observation | inference | assumption | hypothesis`** with verbatim quotes, byte/line locators, **qualifiers (scope, exceptions, units, reference dates)**, `valid_time`, `known_at`, and `supports | challenges` links.
   - **Human Sovereignty:** Compiled Obsidian-compatible `wiki/*.md` pages physically protect user-authored text via `<!-- onto:human:begin id=... -->` ... `<!-- onto:human:end -->` byte-hash locks; compiler rollback triggers if even 1 byte of a human region changes. LLM-generated wiki text can NEVER be cited back as independent external evidence (anti-circular-citation rule).
   - **Disposable Projections:** SQLite (FTS5 + CJK 2-gram pre-tokenization + 2-hop link PPR) and Markdown `wiki/` pages are pure deterministic projections rebuildable from `raw/` + `ledger/` + preserved human regions.

---

## 2. Minimal Logical Data Model (6 Core Records / Events)

All state transitions append to `ledger/events.jsonl` and project into `.onto/index.sqlite`.

1. **`SourceRevision`**:
   - `id`, `origin` (`web | file | vault | note`), `uri`, `title`, `published_at?`, `retrieved_at`, `content_hash` (SHA-256), `lineage_cluster_id` (groups syndicated copies/reprints so duplicates don't inflate confidence), `raw_rel_path`, `license_hint?`.
2. **`Statement` (Epistemic Claim — NOT mere triple!)**:
   - `id`, `scope` (project/lens tag, e.g. `ai-agents`, `macro-rates`, `contest-2027`), `kind` (`observation | inference | assumption | hypothesis`), `text`, `qualifiers` (structured map: `condition`, `exception`, `unit`, `as_of`, `applies_to`), `valid_from?`, `valid_to?`, `known_at`, `evidence`: `[{ source_revision_id, locator, verbatim_quote, stance: supports|challenges }]`, `depends_on`: `[{ target_id, dep_kind: necessary_and | facilitator_or }]`, `author` (`human | model:<id>`), `status` (`active | contested | retracted | stale`).
3. **`EntityRef` & `IdentityEvent` (Global IDs, Scoped Equivalence)**:
   - `EntityRef`: `id`, `canonical_name`, `entity_kind` (`actor | concept | artifact | variable | event`), `scope_default` (`global` for unambiguous external IDs; `scoped` for concepts like RL `policy` vs monetary `policy`), `definition`, `aliases: [{ lang, name }]`, `external_ids` (optional URL/DOI/QID/ticker/etc.).
   - `IdentityEvent`: `mention_a`, `mention_b`, `relation` (`same_as | analog_to | distinct_from`), `basis`, `known_at`, `reversible = true`. Cross-domain links default to `analog_to` (functional mechanism analogy) rather than destructive merge!
4. **`Link` (Typed N-ary-backed Directed Edge)**:
   - `id`, `src_id`, `dst_id`, `pred` (`causes | requires | limits | substitutes_for | supports | contradicts | mentions`), `sign` (`+1 | -1 | 0`), `scope`, `statement_id` (mandatory provenance!), `valid_time`, `known_at`.
5. **`Inquiry` (Persistent Living Problem State)**:
   - `id`, `title`, `question`, `scope`, `mode` (`explore | mechanism | opportunity | learn | decide`), `goal?`, `constraints: [String]`, `statement_ids`, `open_questions: [{ id, text, priority, status }]`, `competing_explanations: [{ id, label, expected_observables, status }]`, `criteria: [{ id, name, unit?, weight, direction: higher_better|lower_better|constraint }]`, `matrix_cells: [{ option_id, criterion_id, value, statement_id?, state: observed|inferred|unknown|contested }]`, `next_test?` (cheapest falsification/transfer action), `accepted_decision?`, `revision`.
6. **`SearchAbsence` & `Verdict` (Absence Ledger + Kinetic Feedback)**:
   - `SearchAbsence`: records `{ inquiry_id, slot_label, query, lang, source_kind, at, hits, relevant_found }` to avoid mistaking "under-searched" for "empty gap / monopoly".
   - `Verdict`: records `{ target_id, by: human, action, prediction?, outcome?, notes, at }` for calibration and learning-state tracking (separating world knowledge from user mastery!).

---

## 3. Five Cognitive Modes Over ONE Unified State (No Forced Single View)

Instead of forcing every problem into a single comparison table or hairball graph, `onto` supports 5 composable lenses over the exact same `SourceRevision + Statement + Inquiry` store:

| Mode | Primary Cognitive Operation | Key Output Artifacts |
|---|---|---|
| **`explore`** | Unfamiliar territory: preserve multiple competing taxonomies + unclassified anomalies + generate moderator questions from unused evidence (Co-STORM pattern) | Topic overview wiki, competing groupings, anomaly box, open-question backlog |
| **`mechanism`** | Cause/effect understanding (macro, AI systems, markets): `observation → competing explanations → expected observables → discriminating test` | Competing explanation table, causal/accounting/correlation-separated links, discriminating observable checklist |
| **`opportunity`** | Asymmetric "혜자" discovery (startups, contests, niches): `observed friction × current workaround × persistence ("why unsolved?") × changed constraint × low-cost convex test` | Opportunity canvas, broken-constraint tracker, competitor weakness cells, falsifiable next test |
| **`learn`** | Deep domain mastery: separate **world facts** from **user mastery** (failed predictions, counterexamples, transfer checks, expert disagreement zones) | Concept wiki, `CONTESTED` expert-debate map, self-explanation & transfer-check queue |
| **`decide`** | Explicit choice: evidence-locked `Options × Criteria` matrix (`unknown` visible) + `AND` necessity vs `OR` facilitator backward conditions + deterministic What-If sensitivity (`<5ms`, 0 LLM calls) | Comparison matrix, backward-condition tree, sensitivity flip points ("if Cell X changes, #1 ↔ #2 swaps") |

---

## 4. Architecture & Rust Workspace Layout (4 Crates, Zero `unsafe`)

```text

├── Cargo.toml                  # Workspace (resolver="2"), profile release opt-level="s", lto=true
├── onto.toml.example           # BYOK model routing, budget caps, polite HTTP limits
├── crates/
│   ├── onto-core/              # Pure domain-agnostic engine (NO HTTP/network deps!)
│   │   ├── model.rs            # 6 core structs/enums, serde JSONL schemas, validation invariants
│   │   ├── store.rs            # Append-only JSONL ledger + SQLite (WAL, FTS5 + CJK 2-gram tokenizer + link PPR)
│   │   ├── verify.rs           # Deterministic quote-in-source matcher, number/unit check, circular-citation guard, t_known propagation (max over derivation chain), qualifier check
│   │   ├── engine.rs           # 5-mode projections, deterministic comparison matrix + What-If sensitivity, backward AND/OR condition tracer, Impact Diff, Cross-Domain Ping (entity + mechanism overlap)
│   │   └── wiki.rs             # Obsidian Markdown compiler, human-region SHA-256 lock + atomic write + auto-promotion of edits inside compiled blocks, structural linter (orphans/broken links/stale/contested)
│   ├── onto-ingest/            # Polite HTTP gateway (robots.txt respect, per-host rate limit, max bytes, daily cap, zero anti-bot/CAPTCHA bypass), HTML→Markdown cleaner, local file/Markdown/Obsidian reader, optional external CLI hooks (Docling / Crawl4AI)
│   ├── onto-llm/               # OpenAI-compatible BYOK client (DeepSeek 1214 non-thinking + 64-tok block prefix alignment, GLM, Mistral, OpenAI, Mock/Deterministic test provider), 2-stage extraction (free-text/line extraction -> structured parse to avoid JSON reasoning drop), hard USD budget cap & circuit breaker
│   └── onto-cli/               # `onto` CLI binary + stdio JSON-RPC MCP server (`onto mcp`)
└── tests/                      # Cross-domain end-to-end integration tests (Contest + Macro/Equity + AI/Learning, 0 domain hardcoding)
```

### Key Architectural Invariants
1. **Pure Core Isolation:** `onto-core` has ZERO network or LLM dependencies — every verification, sensitivity recalculation, CJK search, Impact Diff, and Wiki compilation runs deterministically offline in milliseconds and is 100% unit/property-testable.
2. **Low-Cost Model Discipline (`DeepSeek 1214` / `GLM` / `Mistral`):**
   - Cheap LLMs act as **candidate generators & extractors**, NEVER silent final judges.
   - `deepseek-flash` explicitly sets non-thinking mode for bulk extraction, aligns static system/schema prefix to 64-token multiples for KV cache hits, caps schema width (`<=12` fields per call), and uses 2-stage extraction (reasoning/text claims first, then lightweight JSON formatting) to counter strict-format reasoning degradation (`arXiv:2408.02442`).
   - Deterministic Rust code verifies every `verbatim_quote` exists in `SourceRevision` (normalized whitespace), verifies numbers/dates against source text, enforces `author: model` cannot override `author: human`, and rejects circular citations of compiled `wiki/` pages.
3. **Result-Driven Impact Diff & Cross-Domain Ping (Anti-Review-Fatigue):**
   - `onto inbox` surfaces ONLY high-signal items (capped default <=10): retracted/challenged core evidence, assumption/rank flips, newly triggered cross-domain links (different `scope` sharing entities or matching `purpose`/`mechanism` keywords + 1 cheap LLM falsification filter: *"refute if unrelated"*), and unresolved anomalies.
4. **MCP Server (`onto mcp`):**
   - Exposes minimal clean tools: `onto_search`, `onto_read_inquiry`, `onto_matrix_whatif`, `onto_inbox`, `onto_propose_statement`, `onto_ingest_text`.
   - External agents (Antigravity, Claude Code, Codex) can read live structured context and **propose** statements/links, which pass deterministic verification before entering the ledger (auto-accept non-conflicting verified observations; queue conflicts/inferences to `inbox`).

---

## 5. Questions for Multi-Model Design & Reference Review

Reviewers (`Opus 5.6`, `Gemini 4 Carbon High`, `AIS Neon xhigh`): please audit this spec brutally and check live references/papers where available:
1. **References & 2024–2026 Papers Check:** What specific 2024–2026 papers, Rust crates, or open-source architectures (beyond Karpathy `llm-wiki`, `nashsu/llm_wiki`, `nvk/llm-wiki`, `synthadoc`, `jonex`, `Selenite`, `Co-STORM`, `EDC`, `AutoSchemaKG`, `HippoRAG 2`, `MemStrata`, `Claimify`, `arXiv:2408.02442`, `arXiv:2611.04473`) should inform or correct this v0.1 spec? Are there mature Rust crates we should reuse vs avoid (e.g. `rusqlite` bundled FTS5, `reqwest`, `scraper`/`htmd`, `rmcp` or minimal JSON-RPC stdio MCP)?
2. **Data Model & Verification Flaws:** Will any of the 6 core records (`SourceRevision`, `Statement`, `EntityRef/Identity`, `Link`, `Inquiry`, `SearchAbsence/Verdict`) break in daily multi-domain usage (e.g., qualifier extraction failing on cheap LLMs, JSONL vs SQLite sync bugs, CJK FTS5 edge cases, human-region lock edge cases in Obsidian, `t_known` propagation cycles)?
3. **Scope & Buildability for DeepSeek 1214 Swarm:** Is this 4-crate split (`onto-core`, `onto-ingest`, `onto-llm`, `onto-cli`) clean enough for parallel implementation by a DeepSeek 1214 coding swarm without interface drift or over-engineering? What should be simplified or tightened BEFORE coding starts?
4. **True Domain-Agnostic Quality:** Does anything in this spec still carry hidden bias toward a single domain (supply-chain, compliance, or comparison tables)? How do we make sure ANY topic works smoothly from minute 1?
