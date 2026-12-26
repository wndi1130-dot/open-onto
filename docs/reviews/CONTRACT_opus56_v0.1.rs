//! onto-core 고정 계약 v0.1 (검토자 제안).
//!
//! 상태: `cargo check` 안 돌림(검토 세션에 셸이 없었다). 리드가 컴파일을 확인한 뒤 고정한다.
//! 규칙: 이 파일은 리드만 고친다. 스웜 워커에게는 읽기 전용이다.
//! 필요 크레이트: serde(derive), thiserror. 최소 Rust 1.89(`std::fs::File::lock`).
//!
//! 원칙
//! 1. 장부의 한 줄 = `Batch` 하나 = 트랜잭션 하나.
//! 2. 계산으로 나오는 값(상태, 알 수 있었던 시각, 계보 묶음)은 장부에 적지 않는다.
//! 3. 시각과 ID는 호출자가 넣는다. core는 시계와 난수를 읽지 않는다.
//! 4. 인용문은 LLM이 쓰지 않는다. LLM은 문장 번호를 고르고 Rust가 원문을 잘라 넣는다.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// 이 바이너리가 쓸 수 있는 장부 판. 더 높은 판을 만나면 읽기도 쓰기도 멈춘다.
pub const LEDGER_VERSION: u16 = 1;

macro_rules! ids {
    ($($name:ident),+ $(,)?) => {$(
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub String);
    )+};
}

ids!(BatchId, SourceId, StatementId, EntityId, IdentityId, LinkId, InquiryId, ItemId, ProposalId);

/// UTC 밀리초. rusqlite 0.38부터 u64의 ToSql이 기본으로 꺼져 있어 i64로 둔다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Ts(pub i64);

/// `YYYY`, `YYYY-MM`, `YYYY-MM-DD`만 허용한다. 시각으로 바꿀 때는 그 기간의 끝을 쓴다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PartialDate(pub String);

/// 정규화한 본문(`text_sha256`이 가리키는 글)의 UTF-8 바이트 범위 `[start, end)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

// ───────────────────────── 장부 ─────────────────────────

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Batch {
    pub v: u16,
    pub id: BatchId,
    pub at: Ts,
    pub actor: Actor,
    pub events: Vec<Event>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "by", rename_all = "snake_case")]
pub enum Actor {
    Human,
    /// onto가 직접 부른 추출 모델
    Model { id: String },
    /// MCP로 들어온 바깥 에이전트
    Agent { name: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", content = "d", rename_all = "snake_case")]
pub enum Event {
    Source(Source),
    Statement(Statement),
    Check(Check),
    Retract { target: StatementId, reason: String },
    Entity(Entity),
    Identity(Identity),
    Link(Link),
    InquiryOpen(InquiryOpen),
    Attach { inquiry: InquiryId, statement: StatementId, attached: bool },
    Item(Item),
    ItemState { item: ItemId, state: ItemState },
    Criterion(Criterion),
    Cell(Cell),
    Search(SearchRun),
    Verdict(Verdict),
    /// LLM이 쓴 연결 문장. 다시 만들 때 LLM을 부르지 않도록 장부에 남긴다. 근거로는 못 쓴다.
    Prose(Prose),
    /// 위키에서 사람이 쓴 글의 보관본. wiki/를 지워도 여기서 되살린다.
    HumanText(HumanText),
    Queued { proposal: ProposalId, reason: QueueReason, event: Box<Event> },
    Resolved { proposal: ProposalId, accepted: bool },
}

// ───────────────────────── 출처와 주장 ─────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// onto가 직접 받아 온 웹 문서
    Web,
    /// 사람이 CLI로 넣은 파일
    File,
    /// 사람이 직접 쓴 메모
    HumanNote,
    /// 에이전트가 MCP로 넣은 글
    AgentText,
}

impl Origin {
    /// 에이전트가 넣은 글은 검색은 되지만 근거가 될 수 없다.
    pub const fn can_be_evidence(self) -> bool {
        !matches!(self, Self::AgentText)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    pub id: SourceId,
    pub origin: Origin,
    pub uri: String,
    pub title: String,
    /// 문서가 스스로 주장하는 발행일. 확인된 사실이 아니다.
    pub published: Option<PartialDate>,
    pub retrieved_at: Ts,
    /// 받은 그대로의 바이트. `raw/<sha>.bin`
    pub raw_sha256: String,
    /// 정규화한 본문. `raw/<sha>.txt`. 모든 Span의 기준이다.
    pub text_sha256: String,
    /// 추출기 이름과 판. 바뀌면 새 Source를 만든다.
    pub extractor: String,
    pub supersedes: Option<SourceId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Basis {
    /// 출처가 그렇게 말했다(참이라는 뜻이 아니다)
    Reported,
    Inference,
    Assumption,
    Hypothesis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Modality {
    Asserted,
    Definition,
    Opinion,
    Forecast,
    Unclear,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Statement {
    pub id: StatementId,
    pub basis: Basis,
    pub modality: Modality,
    pub text: String,
    /// 말한 사람이나 기관. 모르면 None이고 화면에 「화자 미확인」으로 보인다.
    pub speaker: Option<String>,
    /// 열린 키. 예약 키: condition, exception, unit, as_of, applies_to
    #[serde(default)]
    pub qualifiers: BTreeMap<String, String>,
    pub valid_from: Option<PartialDate>,
    pub valid_to: Option<PartialDate>,
    #[serde(default)]
    pub evidence: Vec<Evidence>,
    /// 바깥은 OR, 안쪽은 AND. `[[A, B], [C]]` = (A 그리고 B) 또는 C
    #[serde(default)]
    pub support_sets: Vec<Vec<StatementId>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evidence {
    pub source: SourceId,
    pub span: Span,
    /// Rust가 span으로 잘라 넣은 원문. 저장 때마다 다시 대조한다.
    pub quote: String,
    pub stance: Stance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stance {
    Supports,
    Challenges,
}

/// 「인용문이 있다」와 「인용문이 주장을 뒷받침한다」를 따로 적는다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    pub statement: StatementId,
    pub outcome: CheckOutcome,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckOutcome {
    Entails,
    Partial,
    NotEntailed,
}

// ───────────────────────── 개체와 관계 ─────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entity {
    pub id: EntityId,
    pub name: String,
    /// 열린 문자열(예: 인물, 장소, 정리, 조리법). 코드가 이 값으로 분기하지 않는다.
    pub kind: String,
    /// 같은 이름을 가르는 짧은 말(예: 「강화학습」, 「통화정책」)
    pub context: Option<String>,
    #[serde(default)]
    pub aliases: Vec<String>,
    #[serde(default)]
    pub external_ids: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Identity {
    pub id: IdentityId,
    pub a: EntityId,
    pub b: EntityId,
    pub relation: IdentityRelation,
    pub basis: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IdentityRelation {
    SameAs,
    DistinctFrom,
    /// 앞서 한 같음·다름 판단을 거둔다
    Withdrawn,
}

/// 양 끝은 늘 Entity다. 주장끼리의 지지·반박은 Evidence와 support_sets가 맡는다.
/// 시간·범위는 `statement`에서 물려받고 여기 다시 적지 않는다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub id: LinkId,
    pub src: EntityId,
    pub dst: EntityId,
    pub family: LinkFamily,
    /// 원문에 가까운 관계 말(예: 「대체한다」, 「억제한다」)
    pub label: String,
    pub statement: StatementId,
}

/// 코드가 분기해도 되는 관계는 이 여덟 개뿐이다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkFamily {
    IsA,
    PartOf,
    Causes,
    DependsOn,
    Precedes,
    Contrasts,
    Analogous,
    Related,
}

// ───────────────────────── 탐구 ─────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InquiryOpen {
    pub id: InquiryId,
    pub title: String,
    pub question: String,
    /// `lenses/<이름>.toml`. 다섯 사고모드는 Rust enum이 아니라 이 파일이다.
    pub lens: String,
}

/// 질문, 설명 후보, 선택지, 기준, 분류안, 예외, 다음 시험을 모두 한 모양으로 담는다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub id: ItemId,
    pub inquiry: InquiryId,
    /// 렌즈 파일이 정한 칸 이름. 예약: question, explanation, option, criterion, group, anomaly, test
    pub slot: String,
    pub text: String,
    pub parent: Option<ItemId>,
    #[serde(default)]
    pub statements: Vec<StatementId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemState {
    Open,
    Done,
    Dropped,
    Chosen,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Criterion {
    pub item: ItemId,
    /// 0 이상 유한값
    pub weight: f64,
    pub direction: Direction,
    pub unit: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "rule", rename_all = "snake_case")]
pub enum Direction {
    HigherBetter,
    LowerBetter,
    AtLeast { limit: f64 },
    AtMost { limit: f64 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cell {
    pub option: ItemId,
    pub criterion: ItemId,
    pub value: CellValue,
    pub statement: Option<StatementId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "snake_case")]
pub enum CellValue {
    Number { v: f64 },
    /// 1(나쁨)에서 5(좋음)
    Rating { v: u8 },
    /// 점수 계산에서 빠지고 화면에만 보인다
    Text { v: String },
    /// 점수 계산에서 [0, 1] 구간으로 다룬다
    Unknown,
}

/// 결과가 0건이든 아니든 모든 검색을 적는다. 「없음」은 이 기록에서 계산한다.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchRun {
    pub inquiry: Option<InquiryId>,
    pub item: Option<ItemId>,
    pub provider: String,
    pub query: String,
    pub lang: String,
    pub hits: u32,
    pub relevant: Option<u32>,
    /// 실패한 검색을 0건으로 읽지 않기 위한 칸
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verdict {
    pub target: VerdictTarget,
    pub prediction: Option<String>,
    pub outcome: Option<String>,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "k", content = "id", rename_all = "snake_case")]
pub enum VerdictTarget {
    Statement(StatementId),
    Item(ItemId),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prose {
    pub page: String,
    pub block: String,
    pub markdown: String,
    pub cites: Vec<StatementId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HumanText {
    pub page: String,
    /// 자동 블록 바깥의 글 전체. 블록 자리는 `{{onto:블록이름}}`으로 남긴다.
    pub skeleton: String,
}

// ───────────────────────── 승인 ─────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueueReason {
    ConflictsWithExisting,
    NotReported,
    AgentProposed,
    CheckFailed,
    IdentityClash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RejectCode {
    SourceMissing,
    SpanOutOfRange,
    QuoteMismatch,
    /// AgentText나 onto가 만든 페이지를 근거로 댐
    NotEvidence,
    UnknownReference,
    OverridesHuman,
    InvalidNumber,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Admission {
    Accept(Event),
    Queue(QueueReason, Event),
    Reject(RejectCode),
}

// ───────────────────────── 계산값(장부에 적지 않음) ─────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    Supported,
    Contested,
    Unsupported,
    Retracted,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Derived {
    pub standing: Standing,
    /// None = 근거가 없거나 자기들끼리만 받치는 고리
    pub knowable_at: Option<Ts>,
}

// ───────────────────────── 포트(바깥 세계) ─────────────────────────
// 전부 동기 함수다. tokio는 onto-cli의 `onto mcp` 안에서만 쓴다.

#[derive(Debug, Clone, thiserror::Error)]
pub enum PortError {
    #[error("network: {0}")]
    Network(String),
    #[error("refused by policy: {0}")]
    Refused(String),
    #[error("budget cap reached")]
    Budget,
    #[error("provider returned unusable output: {0}")]
    BadOutput(String),
    #[error("not configured: {0}")]
    NotConfigured(String),
}

pub struct LlmRequest<'a> {
    /// 모든 호출에서 바이트까지 같은 앞부분(캐시용)
    pub system: &'a str,
    pub user: &'a str,
    pub max_output_tokens: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlmReply {
    pub text: String,
    pub truncated: bool,
    pub input_hit_tokens: u32,
    pub input_miss_tokens: u32,
    pub output_tokens: u32,
}

pub trait Llm: Send + Sync {
    fn model_id(&self) -> &str;
    fn complete(&self, req: &LlmRequest<'_>) -> Result<LlmReply, PortError>;
}

pub struct Fetched {
    pub final_uri: String,
    pub media_type: String,
    pub bytes: Vec<u8>,
}

pub trait Fetch: Send + Sync {
    fn fetch(&self, uri: &str) -> Result<Fetched, PortError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub uri: String,
    pub title: String,
    pub snippet: String,
}

pub trait Search: Send + Sync {
    fn name(&self) -> &str;
    fn search(&self, query: &str, lang: &str, limit: u8) -> Result<Vec<SearchHit>, PortError>;
}

// ───────────────────────── 순수 함수 시그니처(구현은 각 레인) ─────────────────────────
//
// text.rs
//   fn normalize(raw: &str) -> String                          // NFC, LF, 제로폭 문자 제거. NFKC 금지
//   fn sentences(text: &str) -> Vec<Span>                      // LLM에 보일 번호의 기준
//   fn find_quote(text: &str, quote: &str) -> Vec<Span>        // MCP 제안용. 0개·1개·여러 개를 구별
//   fn index_text(text: &str) -> String                        // 한중일 2글자 조각 + 마지막 한 글자
//   fn compile_query(user: &str) -> Option<String>             // 늘 따옴표로 감싼 FTS5 식
// extract.rs
//   fn parse_lines(reply: &str, sents: &[Span], src: &Source, text: &str) -> (Vec<Event>, Vec<BadLine>)
// state.rs
//   fn apply(state: &mut State, batch: &Batch) -> Result<(), ApplyError>
//   fn derive(state: &State) -> BTreeMap<StatementId, Derived>
//   fn admit(state: &State, actor: &Actor, event: Event) -> Admission
//   fn diff(before: &BTreeMap<StatementId, Derived>, after: &BTreeMap<StatementId, Derived>) -> Vec<Change>
// score.rs
//   fn rank(state: &State, inquiry: &InquiryId, overrides: &[Cell]) -> Vec<RankRange>
// wiki.rs
//   fn read_page(disk: &str) -> Result<Page, PageError>        // 표식이 깨졌거나 겹치면 오류
//   fn render(state: &State, page: &str, disk: Option<&Page>) -> Result<String, PageError>
