//! open-onto v1.0 타입·시그니처 계약 (Fable 설계안, `DESIGN_SPEC_v1.0_fable.md` 부속)
//!
//! 상태: 설계 산출물이에요. **컴파일 안 돌림(not_run: 이 작업에는 셸 도구가 없어요).**
//! 이 파일은 그대로 빌드하는 크레이트가 아니라 `model.rs`·`ports.rs`와 각 모듈의 타입 선언부로
//! 옮겨 넣을 조각이에요. `StatementId`·`PartialDate`·`Actor` 같은 v0.1 타입은 여기 다시 적지 않았어요.
//! A0 담당이 옮기면서 `cargo check`로 확정해요.
//!
//! 규칙 0 (가장 중요): v0.1의 pub 구조체에는 필드를 하나도 더하지 않아요.
//!   기존 시험이 `Source { .. }`, `Statement { .. }`, `Verdict { .. }`, `Prose { .. }`,
//!   `InquiryOpen { .. }`, `LlmConfig { .. }`, `LlmReply { .. }` 등을 필드 전부 적는 리터럴로 만들기 때문에
//!   (verify.rs:1245·1319, onto-llm lib.rs:652·1029 등) 필드 하나만 늘어도 145개 시험이 컴파일되지 않아요.
//!   새 정보는 전부 (1) 새 `Event` 변형, (2) `State`의 새 필드(Default), (3) enum의 새 변형으로만 넣어요.
//!   예외는 `Lens` 하나예요(리터럴이 model.rs `builtin` 안에만 있고, 새 필드는 모두 `#[serde(default)]`).
//!
//! 규칙 1: 레인끼리는 이 파일의 타입만 오가요. 7절의 함수는 각 레인이 구현하고,
//!   다른 레인이 새로 만드는 함수를 부르는 것은 Wave C(`onto-app`)뿐이에요.
//!   (예외 하나: A3의 score.rs가 B1의 `units::convert`를 써요. 그래서 B1을 먼저 병합해요.)
//! 규칙 2: 모듈 파일의 타입 선언부는 A0 소유예요. 레인은 그 아래 구현만 써요.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

// ═══════════════════════ 1. 버전·ID·날짜 ═══════════════════════

/// 이 바이너리가 읽을 수 있는 가장 높은 원장 버전.
pub const LEDGER_VERSION: u16 = 2;
/// v0.1 이벤트만 든 배치에 쓰는 버전. v0.1 바이너리가 계속 읽을 수 있게 해요.
pub const LEDGER_VERSION_V1: u16 = 1;

// 기존 `ids!` 호출에 두 개를 더해요.
// ids!(BatchId, SourceId, StatementId, EntityId, IdentityId, LinkId, InquiryId, ItemId, ProposalId,
//      ScenarioId, FindingId);

// `PartialDate`는 타입 그대로 두고 해석 범위만 넓혀요.
//   허용: `[-]YYYY`, `[-]YYYY-MM`, `[-]YYYY-MM-DD`  (연도 4자리, -9999..=9999, 천문학적 연도: 0000 = 기원전 1년)
//   주의: 맨 앞 `-`를 먼저 떼고 나서 `split('-')` 해요. 그레고리력을 과거로 연장해 계산해요(율리우스력 변환 없음).
// impl PartialDate {
//     pub fn to_end_ts(&self) -> Option<Ts>;    // 시그니처 유지. model.rs:84의 `1900..=2999`를 `-9999..=9999`로
//     pub fn to_start_ts(&self) -> Option<Ts>;  // 새로 추가: 기간의 첫 밀리초. `[valid_from, valid_to)` 계산에 써요
// }

// ═══════════════════════ 2. 새 이벤트 (20개) ═══════════════════════
//
// `Event`는 `#[serde(tag = "t", content = "d", rename_all = "snake_case")]` 그대로예요.
// 아래 변형을 기존 19개 뒤에 붙여요. v0.1 원장에는 이 태그가 없으니 읽기 호환은 자동이에요.
//
// pub enum Event {
//     /* v0.1의 19개: Source, Statement, Check, Retract, Entity, Identity, Link, InquiryOpen, Attach, Item,
//        ItemState, Criterion, Cell, Search, Verdict, Prose, HumanText, Queued, Resolved — 한 글자도 바꾸지 않아요 */
//
//     // ── 주장 보강 (다시 쓰지 않고 덧붙이기) ──
//     EvidenceAdd { statement: StatementId, evidence: Evidence },
//     SupportAdd { statement: StatementId, premises: Vec<StatementId> },
//     Mention { statement: StatementId, entity: EntityId },
//     // ── 이중 시간·충돌 ──
//     Supersede(Supersede),
//     Conflict(Conflict),
//     // ── 관계·출처 속성 ──
//     LinkAttr(LinkAttr),
//     SourceMeta(SourceMeta),
//     SourceLink(SourceLink),
//     AttachSource { inquiry: InquiryId, source: SourceId, attached: bool },
//     // ── 렌즈·항목 구조 ──
//     LensSnapshot { inquiry: InquiryId, lens: Lens },
//     ItemField { item: ItemId, key: String, value: FieldValue },
//     Formula(Formula),
//     // ── 검색 영수증·예측·실행 기록 ──
//     Receipt(SearchReceipt),
//     Forecast(Forecast),
//     LlmRun(LlmRun),
//     // ── 제안·발견·시나리오·감사 ──
//     ProposalMeta(ProposalMeta),
//     FindingAck { finding: FindingId, status: AckStatus, note: String },
//     ScenarioMerged(ScenarioMerged),
//     Approval(ApprovalCtx),
//     VerifyStamp(VerifyStamp),
// }
//
// impl Event {
//     /// v0.1 변형이면 1, 새 변형이면 2. `Queued`는 안에 든 이벤트의 값을 따라요.
//     pub fn min_version(&self) -> u16;
// }
// 쓰기 규칙: `Batch.v = events.iter().map(Event::min_version).max()`  (빈 배치는 1)

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Supersede {
    pub old: StatementId,
    /// `None`이면 대체하는 주장 없이 만료만 시켜요.
    pub new: Option<StatementId>,
    /// 실제 세계에서 옛 주장이 끝난 때. 없으면 `new.valid_from`, 그것도 없으면 배치 시각을 써요.
    pub effective: Option<PartialDate>,
    pub reason: String,
    /// `true`면 같은 `(old, new)`의 앞선 무효화를 취소해요.
    #[serde(default)]
    pub withdrawn: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conflict {
    pub a: StatementId,
    pub b: StatementId,
    pub kind: ConflictKind,
    pub basis: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConflictKind {
    /// 둘이 동시에 참일 수 없어요. 상대가 살아 있는 동안 둘 다 `Contested`예요.
    Contradicts,
    /// 긴장 관계. 표시만 하고 standing은 바꾸지 않아요.
    Tension,
    /// 사람이 "충돌 아님"으로 정리했어요.
    Dismissed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkAttr {
    pub link: LinkId,
    pub polarity: Option<Polarity>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Polarity {
    Promotes,
    Inhibits,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceMeta {
    pub source: SourceId,
    pub published: Option<PartialDate>,
    /// `"human"` | `"meta:<태그 이름>"` | `"agent"`. `agent`가 넣은 날짜는 느슨한 시각 계산에 쓰지 않아요.
    pub via: String,
    pub lang: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceLink {
    pub a: SourceId,
    pub b: SourceId,
    pub relation: SourceRelation,
    /// 예: `"sentence_overlap 14/31"`, `"same_text_sha"`, `"human"`, `"laundering_overlap"`.
    pub basis: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceRelation {
    SameCluster,
    Independent,
    Withdrawn,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "snake_case")]
pub enum FieldValue {
    Text { v: String },
    Measure { lo: f64, hi: f64, unit: Option<String> },
    Date { v: PartialDate },
    Ref { v: ItemId },
    Prob { v: f64 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Formula {
    /// 결과가 들어갈 기준(criterion) 항목, 또는 임의 항목.
    pub target: ItemId,
    /// 비교표 칸이면 선택지. 독립 계산이면 `None`.
    pub option: Option<ItemId>,
    /// `+ - * / ( )`, 숫자, 변수 이름만. 함수 없음.
    pub expr: String,
    pub out_unit: String,
    pub vars: BTreeMap<String, VarBinding>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "snake_case")]
pub enum VarBinding {
    Cell { option: ItemId, criterion: ItemId },
    Const { lo: f64, hi: f64, unit: String, grade: VarGrade, statement: Option<StatementId> },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VarGrade {
    Measured,
    Cited,
    Assumed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchReceipt {
    pub inquiry: Option<InquiryId>,
    pub target: Option<VerdictTarget>,
    pub intent: SearchIntent,
    pub provider: String,
    pub query: String,
    pub lang: String,
    pub hits: Vec<ReceiptHit>,
    /// 이 검색에서 실제로 장부에 넣은 출처.
    pub added_sources: Vec<SourceId>,
    /// `Some`이면 실패한 검색이에요. "찾았는데 없었다"로 세지 않아요.
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchIntent {
    Explore,
    Confirm,
    Counter,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReceiptHit {
    pub uri: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Forecast {
    pub target: VerdictTarget,
    /// 0.0..=1.0. 범위 밖이나 NaN은 `RejectCode::InvalidProbability`.
    pub p: f64,
    pub horizon: Option<PartialDate>,
    pub falsify_if: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LlmRun {
    pub kind: RunKind,
    pub source: Option<SourceId>,
    pub statement: Option<StatementId>,
    pub inquiry: Option<InquiryId>,
    pub model: String,
    pub prompt_sha256: String,
    /// 추출이면 맡은 문장 범위(1부터, 양끝 포함).
    pub window: Option<(u32, u32)>,
    pub status: RunStatus,
    pub in_tokens: u32,
    pub out_tokens: u32,
    pub cost_micro_usd: u64,
    /// 예: `claims=12`, `bad_lines=1`, `verdict=partial`, `flags=numbers_mismatch`.
    #[serde(default)]
    pub detail: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunKind {
    Extract,
    Check,
    Propose,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Ok,
    Truncated,
    Failed,
    Abstained,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProposalMeta {
    pub proposal: ProposalId,
    /// 승인되면 주장을 이 탐구에 붙여요(`inbox accept --inquiry`와 MCP `inquiry` 인자의 저장 위치).
    pub inquiry: Option<InquiryId>,
    pub kind: ProposalKind,
    /// 모드 다양성 버킷(렌즈가 정한 축의 값).
    pub bucket: Option<String>,
    /// 겹치는 후보를 가려내는 서명.
    pub dedupe_key: String,
    /// 모델이 쓴 설명 글(`Origin::AgentText` 출처).
    pub rationale: Option<SourceId>,
    pub finding: Option<FindingId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProposalKind {
    Statement,
    Item,
    Merge,
    Supersede,
    Conflict,
    ScenarioMerge,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AckStatus {
    Seen,
    Dismissed,
    Pursued,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScenarioMerged {
    pub scenario: ScenarioId,
    pub title: String,
    pub staged_sha256: String,
    pub accepted: u32,
    pub rejected: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalCtx {
    pub proposals: Vec<ProposalId>,
    /// 승인 명령의 표준 입력이 터미널이었는지.
    pub tty: bool,
    /// 승인 당시 보인 에이전트 환경 표식(환경 변수 이름만, 값은 적지 않아요).
    pub agent_markers: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VerifyStamp {
    pub scope: Option<InquiryId>,
    pub rules_version: u16,
    pub ledger_bytes: u64,
    pub ledger_tail_sha256: String,
    pub report_sha256: String,
    pub critical: u32,
    pub warning: u32,
}

// ═══════════════════════ 3. 기존 enum에 더하는 변형 ═══════════════════════
//
// Standing     += Superseded                      // 우선순위: Retracted > Superseded > 나머지
// CellValue    += Measure { lo: f64, hi: f64, unit: Option<String> }   // 점 값은 lo == hi
// QueueReason  += MergeSuggested | SupersedeSuggested | ConflictSuggested | ScenarioMerge
// RejectCode   += UnitMismatch | NotRetrieved | InvalidInterval | InvalidProbability
//
// A0가 함께 고칠 곳(빠짐없이 맞춰야 컴파일돼요):
//   Standing  → verify.rs:784의 `match d.standing`, wiki.rs:411 `standing_word`
//   CellValue → score.rs:52 `numeric`, wiki.rs:457 `cell_value_str`, state.rs `admit`의 Cell 검사
//   Event     → state.rs:30 `apply_event`. `admit`은 `other =>` 가지가 받아요

// ═══════════════════════ 4. Lens 확장 (유일한 구조체 변경) ═══════════════════════

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lens {
    pub name: String,
    pub title: String,
    pub description: String,
    pub slots: Vec<String>,
    pub prompt_hint: String,
    /// `[[slot]]` 표. 없으면 `slots` 이름으로 역할을 추정해요(v0.1 동작).
    #[serde(default)]
    pub slot: Vec<SlotDef>,
    /// `[[check]]` 표. 코어에 구현된 점검을 켜고 끄고 등급을 정해요.
    #[serde(default)]
    pub check: Vec<LensCheck>,
    /// 추출할 때 모델에게 요청할 한정어 열쇠(예: unit, place, actor).
    #[serde(default)]
    pub extract_qualifiers: Vec<String>,
    /// 위키 자동 블록 순서. 비면 기본 순서.
    #[serde(default)]
    pub blocks: Vec<String>,
    #[serde(default)]
    pub propose: Option<LensPropose>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlotDef {
    pub name: String,
    pub role: SlotRole,
    #[serde(default)]
    pub title: String,
    /// 이 슬롯의 항목이 가질 수 있는 필드 이름(`ItemField.key`).
    #[serde(default)]
    pub fields: Vec<String>,
}

/// 코어가 아는 역할은 이 일곱 개뿐이에요. 분야 용어는 슬롯 이름과 제목에만 있어요.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SlotRole {
    Option,
    Criterion,
    Question,
    Test,
    Claim,
    Observation,
    Note,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LensCheck {
    /// 코어에 구현된 점검 이름(명세 4.5의 표 10개). 모르는 이름이면 렌즈 로딩 오류예요.
    pub code: String,
    #[serde(default)]
    pub level: CheckLevel,
    /// 특정 슬롯에만 적용할 때.
    #[serde(default)]
    pub slot: Option<String>,
    #[serde(default)]
    pub min_hops: Option<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckLevel {
    Off,
    Info,
    #[default]
    Warn,
    /// 실패하면 `onto verify --inquiry`가 종료 코드 5를 내요. 렌즈가 스스로 고른 경우에만.
    Gate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LensPropose {
    pub slots: Vec<String>,
    /// 후보를 나눌 축 이름들(예: mechanism, actor, timeframe).
    pub buckets: Vec<String>,
    pub max_candidates: u8,
    pub min_buckets: u8,
}

// impl Lens {
//     /// `slot` 표에 있으면 그 역할, 없으면 이름으로:
//     /// option→Option, criterion→Criterion, question→Question, test→Test, claim→Claim,
//     /// observation→Observation, 그 밖→Note.
//     pub fn role_of(&self, slot: &str) -> SlotRole;
// }

// ═══════════════════════ 5. State에 더하는 필드 (모두 Default) ═══════════════════════
//
// pub struct State {
//     /* v0.1의 21개 필드 그대로 (model.rs:606-628) */
//     pub supersedes: BTreeMap<StatementId, Vec<SupersedeRec>>,        // 열쇠 = old
//     pub conflicts: BTreeMap<(StatementId, StatementId), ConflictRec>, // 열쇠는 (작은 id, 큰 id)
//     pub mentions: BTreeSet<(StatementId, EntityId)>,
//     pub link_attrs: BTreeMap<LinkId, LinkAttr>,
//     pub source_meta: BTreeMap<SourceId, SourceMeta>,
//     pub source_links: BTreeMap<(SourceId, SourceId), SourceLink>,     // 열쇠는 (작은 id, 큰 id), 마지막 것이 이김
//     pub inquiry_sources: BTreeMap<InquiryId, BTreeSet<SourceId>>,
//     pub inquiry_lens: BTreeMap<InquiryId, Lens>,
//     pub item_fields: BTreeMap<(ItemId, String), FieldValue>,
//     pub formulas: BTreeMap<(ItemId, Option<ItemId>), Formula>,        // (target, option)
//     pub receipts: Vec<(Ts, Actor, SearchReceipt)>,
//     pub forecasts: Vec<(Ts, Actor, Forecast)>,
//     pub llm_runs: Vec<(Ts, Actor, LlmRun)>,
//     pub proposal_meta: BTreeMap<ProposalId, ProposalMeta>,
//     pub finding_acks: BTreeMap<FindingId, (Ts, AckStatus, String)>,
//     pub scenario_merges: Vec<(Ts, ScenarioMerged)>,
//     pub approvals: Vec<(Ts, ApprovalCtx)>,
//     pub verify_stamps: Vec<(Ts, VerifyStamp)>,
// }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SupersedeRec {
    pub new: Option<StatementId>,
    pub effective: Option<PartialDate>,
    pub reason: String,
    pub at: Ts,
    pub actor: Actor,
    pub withdrawn: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConflictRec {
    pub kind: ConflictKind,
    pub basis: String,
    pub at: Ts,
    pub actor: Actor,
}

// fold 규칙(새 이벤트). 모두 "넣기"뿐이고 실패하지 않아요 — 실패할 수 있는 검사는 `check_event` 한 곳에만 둬요.
//   EvidenceAdd   → statements[id].evidence에 같은 것이 없으면 push. 주장이 없으면 무시
//   SupportAdd    → statements[id].support_sets에 같은 집합이 없으면 push
//   Mention       → mentions.insert
//   Supersede     → supersedes[old].push(rec)
//   Conflict      → conflicts[(min,max)] = rec  (Dismissed 포함, 마지막 것이 이김)
//   LinkAttr      → link_attrs[link] = attr
//   SourceMeta    → source_meta[id] = meta; via가 "agent"가 아니면 sources[id].published = meta.published
//   SourceLink    → source_links[(min,max)] = link
//   AttachSource  → inquiry_sources[inq]에 넣기/빼기
//   LensSnapshot  → inquiry_lens[inq] = lens
//   ItemField     → item_fields[(item,key)] = value
//   Formula       → formulas[(target,option)] = formula
//   Receipt/Forecast/LlmRun/ScenarioMerged/Approval/VerifyStamp → 해당 Vec에 push
//   ProposalMeta  → proposal_meta[proposal] = meta
//   FindingAck    → finding_acks[finding] = (at, status, note)
//   Resolved{accepted:true} 추가 규칙: 승인된 이벤트가 Statement이고 proposal_meta[proposal].inquiry가 있으면
//                                       inquiry_statements[inq]에 그 주장을 넣어요

// ═══════════════════════ 6. ports.rs에 더하는 것 ═══════════════════════

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LlmUsage {
    pub reasoning_tokens: u32,
    pub finish_reason: String,
    pub cost_micro_usd: u64,
}

// pub trait Llm: Send + Sync {
//     fn model_id(&self) -> &str;
//     fn complete(&self, req: &LlmRequest<'_>) -> Result<LlmReply, PortError>;
//     /// 기본 구현이 있어서 `MockLlm`과 기존 시험은 그대로예요.
//     fn complete_ex(&self, req: &LlmRequest<'_>) -> Result<(LlmReply, LlmUsage), PortError> {
//         self.complete(req).map(|r| (r, LlmUsage::default()))
//     }
// }

/// 코어는 시계를 읽지 않아요. 시각이 필요한 바깥 크레이트는 이것을 주입받아요.
pub trait Clock: Send + Sync {
    fn now(&self) -> Ts;
}

// ═══════════════════════ 7. 레인 사이를 오가는 타입과 시그니처 ═══════════════════════
// 타입은 A0가 각 모듈의 선언부에 둬요. 함수 본문은 괄호 안의 레인이 써요.

/// `admit`이 실제로 읽는 것만 가진 좁은 창. `State`와 색인이 둘 다 구현해요. (선언 위치: state.rs)
pub trait FactView {
    fn source_origin(&self, id: &SourceId) -> Option<Origin>;
    fn has_statement(&self, id: &StatementId) -> bool;
    fn has_entity(&self, id: &EntityId) -> bool;
    fn has_item(&self, id: &ItemId) -> bool;
    /// 사람이 `a`와 `b`(의 대표 묶음)를 다르다고 해 둔 적이 있으면 `true`.
    fn identity_clash(&self, a: &EntityId, b: &EntityId) -> bool;
}

/// 밀어내기 PPR이 이웃을 그때그때 읽는 창. `Csr`(B2)와 색인(A1)이 구현해요. (선언 위치: retrieve.rs)
pub trait Adjacency {
    type Err;
    /// 무방향 이웃과 가중. 허브 상한을 넘으면 빈 목록과 `true`를 돌려줘요.
    fn neighbors(&mut self, node: u32) -> Result<(Vec<(u32, f32)>, bool), Self::Err>;
}

/*
// ── state.rs (A3) ──
pub fn check_event(ev: &Event) -> Result<(), ApplyError>;   // apply_event와 빠른 쓰기 경로가 함께 쓰는 유일한 검증 (A0가 분리)
pub fn derive(state: &State) -> BTreeMap<StatementId, Derived>;                        // 시그니처 유지, 안에서 solve 사용
pub fn admit(state: &State, source_texts: &BTreeMap<SourceId, String>, actor: &Actor, event: Event) -> Admission; // 유지, 안에서 admit_light 사용
pub fn admit_light(view: &dyn FactView, source_texts: &BTreeMap<SourceId, String>, actor: &Actor, event: Event) -> Admission;
pub struct BatchOverlay<'a> { /* base: &'a dyn FactView + 이 배치가 방금 만든 출처·주장·엔티티·항목 */ }   // impl FactView
pub fn derive_ext(state: &State, derived: &BTreeMap<StatementId, Derived>) -> BTreeMap<StatementId, DerivedExt>;
pub fn canonical_sources(state: &State) -> BTreeMap<SourceId, SourceId>;              // 출처 묶음의 대표
pub fn visible_as_of(state: &State, ext: &BTreeMap<StatementId, DerivedExt>, id: &StatementId, as_of: &AsOf) -> bool;
pub fn solve(nodes: &BTreeMap<StatementId, NodeFacts>) -> BTreeMap<StatementId, Derived>;   // derive와 색인이 함께 쓰는 풀이기

pub struct DerivedExt {
    pub valid_from: Option<Ts>,          // to_start_ts
    pub valid_to: Option<Ts>,            // 닫힌 끝 + 1ms (반열린 구간)
    pub tx_at: Option<Ts>,               // statement_recorded_at
    pub tx_superseded: Option<Ts>,       // 무효화 또는 철회가 기록된 시각
    pub superseded_by: Option<StatementId>,
    pub conflicts_with: Vec<StatementId>,
    pub check_tier: CheckTier,
    pub stale_premises: Vec<StatementId>, // 무효화된 전제
}
pub enum CheckTier { HumanEntails, ModelEntails, Partial, Unchecked, NotEntailed }
pub struct AsOf { pub valid_at: Option<Ts>, pub known_at: Option<Ts> }
pub struct NodeFacts {
    pub direct_strict: Option<Ts>, pub direct_loose: Option<Ts>,
    pub has_direct: bool, pub has_challenge: bool,
    pub check: Option<CheckOutcome>,      // 사람 확인이 모델 확인보다 먼저, 같은 쪽에서는 최신
    pub retracted: bool, pub superseded: bool,
    pub model_floor: Option<Ts>,
    pub support_sets: Vec<Vec<StatementId>>,
    pub live_contradictions: Vec<StatementId>,
}

// ── store.rs / index.rs (A1) ──
impl Store {
    pub fn open(root: impl AsRef<Path>) -> Result<Self, StoreError>;           // 유지. 전체 fold를 하지 않아요
    pub fn open_existing(root: impl AsRef<Path>) -> Result<Self, StoreError>;  // 아무것도 만들지 않는 읽기용
    pub fn append_batch(&self, batch: &Batch) -> Result<State, StoreError>;    // 유지(호환) = append_fast + load_state
    pub fn append_fast(&self, batches: &[Batch]) -> Result<Appended, StoreError>;
    pub fn load_state(&self) -> Result<State, StoreError>;                     // 유지
    pub fn rebuild_index(&self) -> Result<State, StoreError>;                  // 유지
    pub fn search(&self, query: &str, limit: usize, include_neighbors: bool) -> Result<Vec<SearchResultItem>, StoreError>; // 유지
    pub fn retrieve(&self, opts: &RetrieveOpts) -> Result<Retrieved, StoreError>;
    pub fn graph(&self, as_of: &AsOf) -> Result<GraphSnapshot, StoreError>;
    pub fn fact_view(&self) -> Result<IndexView<'_>, StoreError>;              // impl FactView
    pub fn overlapping_sources(&self, sentence_hashes: &[u64]) -> Result<Vec<(SourceId, u32)>, StoreError>;
    pub fn find_entities(&self, name_key: &str) -> Result<Vec<Entity>, StoreError>;
    pub fn timings(&self) -> Timings;
}
pub struct Appended { pub first_offset: u64, pub new_len: u64, pub batches: usize }
pub struct Timings { pub open_conn_us: u64, pub schema_us: u64, pub tail_check_us: u64, pub catch_up_us: u64, pub fts_us: u64,
                     pub graph_us: u64, pub render_us: u64, pub ledger_append_us: u64, pub fsync_us: u64, pub index_tx_us: u64,
                     pub ledger_bytes_read: u64 }
pub mod index { pub fn image_from_state(state: &State, texts: &BTreeMap<SourceId, String>) -> IndexImage; }  // 시험의 기준 답 + rebuild
// StoreError += NotInitialized | LockTimeout(u64) | IndexMismatch(String)

// ── extract.rs / text.rs (A2) ──
pub fn parse_lines(reply: &str, sents: &[Sentence], src: &SourceId, text: &str, id_prefix: &str) -> (Vec<Event>, Vec<BadLine>); // 유지
pub fn parse_lines_v2(reply: &str, sents: &[Sentence], src: &SourceId, text: &str, id_prefix: &str, own: (u32, u32)) -> ChunkParse;
pub fn windows(n_sentences: u32, size: u32, overlap: u32) -> Vec<Window>;                   // 순수. 기본 18 / 2
pub fn merge_chunks(chunks: Vec<ChunkParse>) -> MergedExtract;                              // 창 번호 순, 결정적
pub fn user_header(lens: &Lens, title: &str, published: Option<&PartialDate>, own: (u32, u32)) -> String;
pub mod text { pub fn name_key(name: &str) -> String; pub fn est_tokens(s: &str) -> u32; pub fn sentence_hash(s: &str) -> u64; }
// 주의: `parse_lines`의 정확한 인자 타입은 현재 extract.rs를 따라요. 위는 이름만 옮긴 것이에요.

// ── verify.rs (A4) ──
// 기존 `verify(state, scope)`는 그대로 두고(= verify_with + 빈 aux) 아래를 더해요.
pub fn verify_with(state: &State, scope: <기존 scope 타입>, aux: &VerifyAux) -> VerificationReport;
pub struct VerifyAux { pub ext: BTreeMap<StatementId, DerivedExt>, pub rendered: Vec<(String, String)>,   // (쪽, 글)
                       pub agent_texts: BTreeMap<SourceId, String>, pub causal: Option<CausalReport>, pub findings: Vec<Finding>,
                       pub lenses: BTreeMap<String, Lens> }

// ── retrieve.rs (B2) ── 순수 함수. SQLite를 모르고 GraphSnapshot이나 Adjacency만 받아요
pub struct GraphSnapshot { pub nodes: Vec<GNode>, pub edges: Vec<GEdge> }     // 무방향, 한 번만 저장
pub struct GNode { pub kind: NodeKind, pub ref_id: String, pub tokens: u32, pub mentions: u32 }
pub enum NodeKind { Sentence, Statement, Entity }
pub struct GEdge { pub a: u32, pub b: u32, pub kind: EdgeKind, pub weight: f32 }
pub enum EdgeKind { Contains, Mentions, Relation }
pub struct PprParams { pub reset: f64, pub passage_weight: f64, pub max_iter: u32, pub tol: f64, pub max_entity_seeds: usize,
                       pub push_eps: f64, pub max_pushes: u32, pub hub_cap: u32 }
// 기본값: reset 0.5, passage_weight 0.05, max_iter 25, tol 1e-6, max_entity_seeds 5, push_eps 1e-4, max_pushes 2000, hub_cap 200
pub struct Csr { /* offsets, targets, weights */ }                             // impl Adjacency
pub fn ppr(g: &Csr, seeds: &[(u32, f64)], p: &PprParams) -> Vec<f64>;                       // 거듭제곱 반복(기준 구현)
pub fn ppr_push<A: Adjacency>(adj: &mut A, seeds: &[(u32, f64)], p: &PprParams) -> Result<Vec<(u32, f64)>, A::Err>;
pub fn rrf(lists: &[&[u32]], k: f64) -> Vec<(u32, f64)>;                                    // k 기본 60
pub fn fuse(bm25: &[u32], ppr: &[(u32, f64)], limit: usize) -> Vec<(u32, f64)>;             // RRF + PPR 전용 결과 상한 규칙
pub struct PackOpts { pub max_prizes: usize, pub max_components: usize, pub max_bridge_hops: u8 }   // 기본 24 / 3 / 2
pub fn pack(g: &Csr, nodes: &[GNode], ranked: &[(u32, f64)], budget_tokens: u32, o: &PackOpts) -> ContextPack;
pub struct ContextPack { pub nodes: Vec<u32>, pub tokens: u32, pub gated: bool, pub components: usize }  // gated = 관문에서 전부 통과
pub struct RetrieveOpts { pub query: String, pub limit: usize, pub fused: bool, pub as_of: AsOf, pub budget_tokens: Option<u32> }
pub struct Retrieved { pub items: Vec<SearchResultItem>, pub pack: Option<ContextPack>, pub lagging: bool }

// ── units.rs (B1) ──
pub struct Dim { pub si: [i8; 7], pub custom: BTreeMap<String, i8> }
pub struct Unit { pub scale: f64, pub dim: Dim, pub approx: bool }
pub struct Interval { pub lo: f64, pub hi: f64 }
pub struct Quantity { pub v: Interval, pub unit: Unit }
pub fn parse_unit(s: &str) -> Result<Unit, UnitError>;
pub fn convert(v: Interval, from: &Unit, to: &Unit) -> Result<Interval, UnitError>;
pub fn eval(expr: &str, vars: &BTreeMap<String, Quantity>, out: &Unit) -> Result<EvalReport, UnitError>;
pub struct EvalReport { pub value: Interval, pub approx: bool, pub sensitivity: Vec<(String, f64)> }
pub enum UnitError { Parse(String), DimMismatch { left: String, right: String }, DivByZeroInterval, UnknownVar(String), NotFinite }

// ── causal.rs (B3) ──
pub struct CausalParams { pub max_hops: u8, pub max_paths: usize, pub w_human: f64, pub w_model: f64, pub w_partial: f64, pub w_unchecked: f64 }
// 기본값: max_hops 4, max_paths 200, w_human 0.9, w_model 0.8, w_partial 0.5, w_unchecked 0.3 (이름 붙인 사전값, 측정값 아님)
pub fn causal_report(state: &State, derived: &BTreeMap<StatementId, Derived>, ext: &BTreeMap<StatementId, DerivedExt>,
                     clusters: &BTreeMap<SourceId, SourceId>, p: &CausalParams) -> CausalReport;
pub struct CausalReport { pub edges: Vec<CausalEdge>, pub chains: Vec<CausalChain>, pub cycles: Vec<Vec<EntityId>> }
pub struct CausalEdge { pub src: EntityId, pub dst: EntityId, pub polarity: Polarity, pub strength: f64, pub clusters: usize, pub statements: Vec<StatementId> }
pub struct CausalChain { pub nodes: Vec<EntityId>, pub polarity: Polarity, pub strength: f64, pub bottleneck: usize, pub hops: u8, pub counter_receipts: usize }

// ── discover.rs (B4) ──
pub fn discover(state: &State, derived: &BTreeMap<StatementId, Derived>, ext: &BTreeMap<StatementId, DerivedExt>,
                causal: &CausalReport, aux: &DiscoverAux, o: &DiscoverOpts) -> Vec<Finding>;
pub struct DiscoverAux { pub clusters: BTreeMap<SourceId, SourceId>, pub canon: BTreeMap<EntityId, EntityId>, pub lenses: BTreeMap<String, Lens>, pub now: Ts }
pub struct DiscoverOpts { pub inquiry: Option<InquiryId>, pub touched: Option<BTreeSet<EntityId>>, pub kinds: Vec<FindingKind>, pub limit: usize,
                          pub bridge_hub_cap: u32, pub merge_jaccard: f64 }                       // 기본 50 / 0.6
pub struct Finding { pub id: FindingId, pub kind: FindingKind, pub score: f64, pub entities: Vec<EntityId>, pub statements: Vec<StatementId>,
                     pub items: Vec<ItemId>, pub inquiry: Option<InquiryId>, pub facts: BTreeMap<String, String>, pub next: Vec<NextAction> }
pub enum FindingKind { AbcBridge, StructuralHole, ConflictCandidate, SupersedeCandidate, ConstraintFlip, StalePremise, VerdictDue,
                       HighEvoiUnknown, MissingCounterSearch, EchoCluster, MergeCandidate, SlotGap }
pub enum NextAction { Search { query: String, intent: SearchIntent }, Check { statement: StatementId }, Merge { a: EntityId, b: EntityId },
                      Supersede { old: StatementId, new: StatementId }, Measure { option: ItemId, criterion: ItemId }, Verdict { target: VerdictTarget },
                      AddItem { inquiry: InquiryId, slot: String } }

// ── calib.rs (B5) ──
pub fn pair_forecasts(state: &State) -> Vec<ForecastPair>;          // 판정 뒤에 기록된 예측은 버려요
pub fn brier(pairs: &[(f64, bool)]) -> Option<f64>;
pub fn ece(pairs: &[(f64, bool)], bins: usize) -> Option<f64>;      // 표본 10개 미만이면 None
pub fn calibration(state: &State) -> CalibrationExt;                // 행위자별·모델별 + model_check_overturn_rate

// ── entail.rs (B6) ──
pub const CHECK_SYSTEM_PROMPT: &str;
pub fn eligible(state: &State, derived: &BTreeMap<StatementId, Derived>, scope: Option<&InquiryId>) -> Vec<StatementId>;
pub fn build_payload(state: &State, stmt: &Statement, texts: &BTreeMap<SourceId, String>) -> Result<CheckPayload, EntailSkip>;
pub fn precheck(stmt: &Statement, payload: &CheckPayload) -> PreFlags;        // 숫자 대조 등, LLM 0회
pub fn parse_reply(reply: &str) -> Result<RawVerdict, String>;
pub fn decide(pre: &PreFlags, votes: &[RawVerdict]) -> CheckDecision;         // Outcome(CheckOutcome) | Abstain

// ── propose.rs (B7) ──
pub const PROPOSE_SYSTEM_PROMPT: &str;
pub fn brief(state: &State, inquiry: &InquiryId, lens: &Lens, findings: &[Finding], pack_text: &str) -> Brief;
pub fn parse_candidates(reply: &str, brief: &Brief) -> (Vec<Candidate>, Vec<BadLine>);   // P| A| F| X| R| 줄
pub fn dedupe_key(c: &Candidate, canon: &BTreeMap<EntityId, EntityId>) -> String;
pub fn select_modes(cands: Vec<Candidate>, existing_keys: &[String], lens: &Lens) -> ModeSelection;   // 버킷당 1개, 자카드 0.7 이상 제거
pub fn to_events(sel: &ModeSelection, inquiry: &InquiryId, rationale: &SourceId, id_prefix: &str) -> Vec<Event>;  // 전부 Queued + ProposalMeta

// ── scenario.rs (B8) ──
pub struct ScenarioHeader { pub scenario: ScenarioId, pub title: String, pub created_at: Ts, pub actor: Actor, pub base_bytes: u64, pub base_tail_sha256: String }
pub fn parse_file(text: &str) -> Result<(ScenarioHeader, Vec<Batch>), ScenarioError>;
pub fn eval(base: &State, staged: &[Batch]) -> Result<State, ApplyError>;     // 복제본에만 적용
pub fn diff(base: &State, hypo: &State) -> ScenarioDiff;
pub fn merge_batches(header: &ScenarioHeader, staged: &[Batch], decisions: &BTreeMap<usize, bool>, human_at: Ts) -> (Batch, Batch); // 큐 배치 + 승인 배치

// ── onto-llm (A6) ──
#[derive(Debug, Clone, Deserialize)]
pub struct ProviderProfile { pub base_url: String, pub model: String, pub api_key_env: String,
    #[serde(default)] pub price_input_per_1m: f64, #[serde(default)] pub price_cached_input_per_1m: f64, #[serde(default)] pub price_output_per_1m: f64,
    #[serde(default)] pub max_output_tokens: Option<u32>, #[serde(default)] pub timeout_secs: Option<u64>, #[serde(default)] pub max_parallel: Option<u8>,
    #[serde(default)] pub extra_body: BTreeMap<String, serde_json::Value> }
pub enum Role { Extract, Check, Propose }
pub struct LlmSettings { pub default: String, pub roles: BTreeMap<Role, String>, pub providers: BTreeMap<String, ProviderProfile>,
                         pub budget: BudgetCaps, pub extract_max_output_tokens: u32 }
pub struct Resolved { pub config: LlmConfig, pub profile_name: String, pub max_parallel: u8, pub warnings: Vec<String> }
pub fn resolve(s: &LlmSettings, role: Role, cli: &CliOverrides, env: &dyn Fn(&str) -> Option<String>) -> Result<Resolved, ConfigError>;
pub struct BudgetCaps { pub per_run_usd: Option<f64>, pub per_day_usd: Option<f64>, pub total_usd: Option<f64> }
impl BudgetLedger {
    pub fn open(path: &Path, caps: BudgetCaps) -> Result<Self, BudgetError>;
    pub fn reserve(&self, role: Role, model: &str, max_micro_usd: u64, now: Ts) -> Result<ReservationId, BudgetError>;
    pub fn settle(&self, id: ReservationId, actual_micro_usd: u64, usage: &LlmUsage) -> Result<(), BudgetError>;
    pub fn totals(&self, now: Ts) -> SpendTotals;
}
pub struct BudgetedLlm<L: Llm> { /* inner, Arc<BudgetLedger>, role, clock */ }   // impl Llm

// ── onto-ingest (A7) ──
pub fn published_hint(bytes: &[u8], media_type: &str) -> Option<(PartialDate, String)>;      // (날짜, 태그 이름)
pub fn sniff(bytes: &[u8]) -> Sniffed;                        // Pdf | Text | Html | Binary
pub fn decode_text(bytes: &[u8], charset_hint: Option<&str>) -> Result<String, DecodeError>;   // UTF-8, CP949, EUC-KR
*/
