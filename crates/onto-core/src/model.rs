//! Backward-compatible v1 domain-agnostic data model & shared core contracts.
//!
//! Principles:
//! 1. One JSONL line = one `Batch` = one atomic ledger transaction.
//! 2. Derived values (standing, knowable_at, equivalence classes) are computed, not stored.
//! 3. `onto-core` never reads wall clock or RNG; callers inject `Ts` and IDs.
//! 4. LLMs never author verbatim quotes or byte spans; they pick sentence indices and Rust slices text.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// Ledger format version supported by this binary.
pub const LEDGER_VERSION: u16 = 5;
pub const LEDGER_VERSION_V4: u16 = 4;
pub const LEDGER_VERSION_V3: u16 = 3;
pub const LEDGER_VERSION_V2: u16 = 2;
pub const LEDGER_VERSION_V1: u16 = 1;

include!(concat!(env!("OUT_DIR"), "/builtin_lenses.rs"));

macro_rules! ids {
    ($($name:ident),+ $(,)?) => {$(
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub String);

        impl $name {
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(&self.0)
            }
        }
    )+};
}

ids!(
    BatchId,
    SourceId,
    StatementId,
    EntityId,
    IdentityId,
    LinkId,
    InquiryId,
    ItemId,
    ProposalId,
    ScenarioId,
    FindingId,
    ExpectId,
    EpisodeId,
    HyperLinkId,
    MeasurementId,
);

/// Domain-separated SHA-256 of a byte span in one normalized text. Identical copies of a text
/// share it, whatever their address, observer or prompt. `None` if the digest or span is malformed.
pub fn span_hash(text_sha256: &str, span: Span) -> Option<String> {
    if !is_digest(text_sha256) || span.start >= span.end {
        return None;
    }
    let mut bytes = b"onto.span.v1\0".to_vec();
    for i in (0..64).step_by(2) {
        bytes.push(u8::from_str_radix(text_sha256.get(i..i + 2)?, 16).ok()?);
    }
    bytes.extend(span.start.to_be_bytes());
    bytes.extend(span.end.to_be_bytes());
    Some(crate::store::sha256_hex(&bytes))
}

/// 64 lowercase hex digits.
pub(crate) fn is_digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Observer lineage of a provider model name: its first run of letters after any vendor path
/// (`glm-5.4` and `vendor/glm-4` are both `glm`). A declared correlation, not proof that two
/// lineages are independent.
pub fn model_family(model: &str) -> String {
    let name = model.rsplit('/').next().unwrap_or(model);
    let family: String = name
        .chars()
        .skip_while(|c| !c.is_alphabetic())
        .take_while(|c| c.is_alphabetic())
        .flat_map(char::to_lowercase)
        .collect();
    if family.is_empty() {
        "unknown".into()
    } else {
        family
    }
}

/// UTC milliseconds since Unix epoch (`i64` for `rusqlite` compatibility).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Ts(pub i64);

/// `YYYY`, `YYYY-MM`, or `YYYY-MM-DD`. When converted to a timestamp, uses end of period.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PartialDate(pub String);

impl PartialDate {
    pub fn to_start_ts(&self) -> Option<Ts> {
        self.timestamp(false)
    }
    pub fn to_end_ts(&self) -> Option<Ts> {
        self.timestamp(true)
    }
    fn timestamp(&self, end: bool) -> Option<Ts> {
        let raw = self.0.trim();
        let unsigned = raw.strip_prefix('-').unwrap_or(raw);
        let mut parts = unsigned.split('-');
        let number = |s: &str, n| {
            (s.len() == n && s.bytes().all(|c| c.is_ascii_digit()))
                .then(|| s.parse::<u32>().ok())
                .flatten()
        };
        let mut y = number(parts.next()?, 4)? as i32;
        if raw.starts_with('-') {
            y = -y
        }
        let m = match parts.next() {
            Some(s) => number(s, 2)?,
            None if end => 12,
            None => 1,
        };
        let max = days_in_month(y, m);
        let d = match parts.next() {
            Some(s) => number(s, 2)?,
            None if end => max,
            None => 1,
        };
        if parts.next().is_some() || d == 0 || d > max {
            return None;
        }
        Some(Ts(
            days_from_civil(y, m, d) * 86_400_000 + if end { 86_399_999 } else { 0 }
        ))
    }
}

fn is_leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0)
}

fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap(y) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Howard Hinnant's civil-from-days inverse (days since 1970-01-01).
fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = y as i64 - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = m as i64;
    let d = d as i64;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// UTF-8 byte range `[start, end)` into normalized source text (`text_sha256`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

// ───────────────────────── Ledger Envelope ─────────────────────────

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
    Model { id: String },
    Agent { name: String },
    Engine,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "t", content = "d", rename_all = "snake_case")]
pub enum Event {
    Source(Source),
    Statement(Statement),
    Check(Check),
    Retract {
        target: StatementId,
        reason: String,
    },
    Entity(Entity),
    Identity(Identity),
    Link(Link),
    InquiryOpen(InquiryOpen),
    Attach {
        inquiry: InquiryId,
        statement: StatementId,
        attached: bool,
    },
    Item(Item),
    ItemState {
        item: ItemId,
        state: ItemState,
    },
    Criterion(Criterion),
    Cell(Cell),
    Search(SearchRun),
    Verdict(Verdict),
    Prose(Prose),
    HumanText(HumanText),
    Queued {
        proposal: ProposalId,
        reason: QueueReason,
        event: Box<Event>,
    },
    Resolved {
        proposal: ProposalId,
        accepted: bool,
    },
    EvidenceAdd {
        statement: StatementId,
        evidence: Evidence,
    },
    SupportAdd {
        statement: StatementId,
        premises: Vec<StatementId>,
    },
    Mention {
        statement: StatementId,
        entity: EntityId,
    },
    // ── 이중 시간·충돌 ──
    Supersede(Supersede),
    Conflict(Conflict),
    // ── 관계·출처 속성 ──
    LinkAttr(LinkAttr),
    SourceMeta(SourceMeta),
    SourceLink(SourceLink),
    AttachSource {
        inquiry: InquiryId,
        source: SourceId,
        attached: bool,
    },
    // ── 렌즈·항목 구조 ──
    LensSnapshot {
        inquiry: InquiryId,
        lens: Lens,
    },
    ItemField {
        item: ItemId,
        key: String,
        value: FieldValue,
    },
    Formula(Formula),
    // ── 검색 영수증·예측·실행 기록 ──
    Receipt(SearchReceipt),
    Forecast(Forecast),
    Expect(Expect),
    Resolve(Resolve),
    Episode(Episode),
    LlmRun(LlmRun),
    // ── 제안·발견·시나리오·감사 ──
    ProposalMeta(ProposalMeta),
    FindingAck {
        finding: FindingId,
        status: AckStatus,
        note: String,
    },
    ScenarioMerged(ScenarioMerged),
    Approval(ApprovalCtx),
    VerifyStamp(VerifyStamp),
    // ── v2.0 고차원 구조 (LEDGER_VERSION = 3, 4종 추가) ──
    HyperLink(HyperLink),
    Measurement(Measurement),
    Frame(EpistemicFrame),
    ScaleAnchor(ScaleAnchor),
    // ── v3.0 관측자 출처 (LEDGER_VERSION = 4, 1종 추가) ──
    Observations(ObservationBlock),
    /// An equation whose labels are all present in its owning statement's evidence.
    Law(PrintedLaw),
}

impl Event {
    /// Newly recognized text may already occur in an older period note. A
    /// replay only needs the v5 decoder for genuinely new wire fields.
    pub(crate) fn requires_v5_encoding(&self) -> bool {
        match self {
            Self::Queued { event, .. } => event.requires_v5_encoding(),
            Self::Law(_) => true,
            Self::Observations(b) => b.ingest.is_some(),
            Self::Measurement(m) => m
                .period_note
                .as_ref()
                .is_some_and(|n| matches!(n.via, PeriodVia::DocHeader { .. })),
            _ => false,
        }
    }

    pub fn min_version(&self) -> u16 {
        match self {
            Self::Queued { event, .. } => event.min_version(),
            Self::Law(_) => 5,
            Self::Observations(b) if b.ingest.is_some() => 5,
            Self::Measurement(m) if m.needs_v5() => 5,
            Self::Observations(_) => 4,
            Self::HyperLink(_) | Self::Measurement(_) | Self::Frame(_) | Self::ScaleAnchor(_) => 3,
            Self::LensSnapshot { lens, .. } => {
                if lens.lens_schema >= 2 {
                    3
                } else {
                    2
                }
            }
            Self::Cell(Cell {
                value: CellValue::Measure { .. } | CellValue::Formula { .. },
                ..
            }) => 2,
            Self::Source(_)
            | Self::Statement(_)
            | Self::Check(_)
            | Self::Retract { .. }
            | Self::Entity(_)
            | Self::Identity(_)
            | Self::Link(_)
            | Self::InquiryOpen(_)
            | Self::Attach { .. }
            | Self::Item(_)
            | Self::ItemState { .. }
            | Self::Criterion(_)
            | Self::Cell(_)
            | Self::Search(_)
            | Self::Verdict(_)
            | Self::Prose(_)
            | Self::HumanText(_)
            | Self::Resolved { .. } => 1,
            Self::EvidenceAdd { .. }
            | Self::SupportAdd { .. }
            | Self::Mention { .. }
            | Self::Supersede(_)
            | Self::Conflict(_)
            | Self::LinkAttr(_)
            | Self::SourceMeta(_)
            | Self::SourceLink(_)
            | Self::AttachSource { .. }
            | Self::ItemField { .. }
            | Self::Formula(_)
            | Self::Receipt(_)
            | Self::Forecast(_)
            | Self::Expect(_)
            | Self::Resolve(_)
            | Self::Episode(_)
            | Self::LlmRun(_)
            | Self::ProposalMeta(_)
            | Self::FindingAck { .. }
            | Self::ScenarioMerged(_)
            | Self::Approval(_)
            | Self::VerifyStamp(_) => 2,
        }
    }
}

// ───────────────────────── v2.0 Higher-Dimensional Types ─────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HyperRole {
    Cause,
    Agent,
    Condition,
    Inhibitor,
    Effect,
    Member,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum HyperCombinator {
    AllOf,
    AnyOf,
    /// `2 <= min_active < input_count`.
    AtLeast {
        min_active: u16,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct HyperMember {
    pub role: HyperRole,
    pub entity: EntityId,
}

/// Empty guard means "unrestricted / not stated", NOT "holds universally".
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegimeGuard {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_from: Option<PartialDate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valid_to: Option<PartialDate>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub predicates: BTreeMap<String, BTreeSet<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecondsRange {
    pub lo: u64,
    pub hi: u64,
    pub raw: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TemporalDynamics {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lag: Option<SecondsRange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adjustment: Option<SecondsRange>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HyperLink {
    pub id: HyperLinkId,
    pub family: LinkFamily,
    pub combinator: HyperCombinator,
    pub members: BTreeSet<HyperMember>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub polarity: Option<Polarity>,
    #[serde(default)]
    pub guard: RegimeGuard,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dynamics: Option<TemporalDynamics>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refines: Option<LinkId>,
    pub label: String,
    pub statement: StatementId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "snake_case")]
pub enum QuantityKind {
    Stock {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<PartialDate>,
    },
    Flow {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        from: Option<PartialDate>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<PartialDate>,
    },
    Intensive {
        per: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<PartialDate>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        weight: Option<MeasurementId>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Measurement {
    pub id: MeasurementId,
    pub statement: StatementId,
    pub entity: EntityId,
    pub metric: String,
    pub kind: QuantityKind,
    pub raw: String,
    pub lo: f64,
    pub hi: f64,
    pub unit: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub basis: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub net_of: BTreeSet<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surrogate_of: Option<String>,
    /// v3.0: denominator stated for this record, kept apart from `net_of` (`None` = not stated).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_denominator: Option<String>,
    /// v3.0: verbatim words the observer pointed at. Graded against the source, never trusted as is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cue: Option<String>,
    /// v3.0: observer lineage (model family) that produced this record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lineage: Option<String>,
    /// v3.0: `false` when a period was given but its date token is not in the cited quote.
    /// Records written before v3.0 were never checked and read back as `true`.
    #[serde(default = "grounded_default", skip_serializing_if = "is_true")]
    pub period_grounded: bool,
    /// v3.1: how the period was found, when `at`/`from`/`to` alone cannot say it. Written only for
    /// the 9-field layout; absent means v3.0 behaviour. Older binaries ignore it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period_note: Option<PeriodNote>,
}

/// Where the period of a record was found in the source text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PeriodVia {
    /// Written in the cited quote.
    Quote,
    /// Written in the header of the number's own table column. Byte range in the source text.
    Column { start: u32, end: u32 },
    /// Written in the nearest section heading. Byte range in the source text.
    Heading { start: u32, end: u32 },
    /// A unique reporting-period field before the body. Never used to fill a blank.
    DocHeader { start: u32, end: u32 },
    /// Stated by the observer, found nowhere.
    Unwritten,
    /// Not stated, although a date stands next to the number.
    Undated,
    /// Not stated, and no date stands anywhere near.
    Atemporal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeriodNote {
    /// Text as given. It is parsed on reading, so a better parser needs no new extraction.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub raw: String,
    pub via: PeriodVia,
}

/// The one reading of a record's period. See [`Measurement::period_info`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PeriodInfo {
    /// Exact comparison key: `2025`, `2025-03`, `start..end`, `FY2025`, `end-FY2025`.
    pub key: Option<String>,
    pub period: Option<crate::period::Period>,
    /// Qualifier written with the period (`f`, `baseline`). It belongs to the basis.
    pub rest: String,
    pub via: Option<PeriodVia>,
}

fn grounded_default() -> bool {
    true
}
fn is_true(v: &bool) -> bool {
    *v
}

impl Measurement {
    fn needs_v5(&self) -> bool {
        self.period_note.as_ref().is_some_and(|n| {
            matches!(n.via, PeriodVia::DocHeader { .. })
                || self.period_grounded
                    && !matches!(n.via, PeriodVia::Unwritten | PeriodVia::Undated)
                    && matches!(
                        self.period_info().period,
                        Some(
                            crate::period::Period::SplitYear { .. }
                                | crate::period::Period::OpaqueLabel(_)
                        )
                    )
        })
    }

    /// Period of this record, whichever field holds it. `quantity`, `horizon` and `conservation`
    /// all read it here; whether it may be used is still up to `period_grounded` and `via`.
    pub fn period_info(&self) -> PeriodInfo {
        let via = self.period_note.as_ref().map(|n| n.via);
        let noted = self
            .period_note
            .as_ref()
            .and_then(|n| crate::period::parse_stated(&n.raw));
        if let Some(p) = noted {
            return PeriodInfo {
                key: Some(p.period.key()),
                period: Some(p.period),
                rest: p.rest,
                via,
            };
        }
        let key = match &self.kind {
            QuantityKind::Stock { at } | QuantityKind::Intensive { at, .. } => {
                at.as_ref().map(|d| d.0.clone())
            }
            QuantityKind::Flow { from, to } => match (from, to) {
                (Some(a), Some(b)) if a == b => Some(a.0.clone()),
                (Some(a), Some(b)) => Some(format!("{}..{}", a.0, b.0)),
                _ => None,
            },
        };
        PeriodInfo {
            period: key
                .as_deref()
                .and_then(crate::period::parse_key)
                .map(|p| p.period),
            key,
            rest: String::new(),
            via,
        }
    }

    /// Stated denominator, or `None` when it is missing. The v2.0 filler `"unit"` counts as missing.
    pub fn denominator(&self) -> Option<&str> {
        let stated = |s: &str| {
            !matches!(
                s.trim().to_ascii_lowercase().as_str(),
                "" | "-" | "?" | "n/a" | "none" | "null" | "unknown" | "unit"
            )
        };
        if let Some(per) = self.per_denominator.as_deref().filter(|p| stated(p)) {
            return Some(per);
        }
        match &self.kind {
            QuantityKind::Intensive { per, .. } if stated(per) => Some(per),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScaleLevel {
    Micro,
    Meso,
    Macro,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScaleAnchor {
    pub entity: EntityId,
    pub level: ScaleLevel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceDesign {
    #[default]
    Unknown,
    Anecdote,
    Observational,
    QuasiExperimental,
    Randomized,
    Synthesis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SelectionRisk {
    Survivorship,
    SelfSelection,
    SelectiveReporting,
    Attrition,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Incentive {
    #[default]
    Unknown,
    Disinterested,
    FavorsClaim,
    AgainstInterest,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EpistemicFrame {
    pub statement: StatementId,
    #[serde(default)]
    pub design: EvidenceDesign,
    #[serde(default)]
    pub incentive: Incentive,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub selection: BTreeSet<SelectionRisk>,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub adjusted_for: BTreeSet<EntityId>,
}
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
    Text {
        v: String,
    },
    Measure {
        lo: f64,
        hi: f64,
        unit: Option<String>,
    },
    Date {
        v: PartialDate,
    },
    Ref {
        v: ItemId,
    },
    Prob {
        v: f64,
    },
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
    Cell {
        option: ItemId,
        criterion: ItemId,
    },
    Const {
        lo: f64,
        hi: f64,
        unit: String,
        grade: VarGrade,
        statement: Option<StatementId>,
    },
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
#[serde(rename_all = "snake_case")]
pub enum ExpectKind {
    LinkAppears,
    NumericRange,
    RankFirst,
    StandingBecomes,
    Human,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Expect {
    pub id: ExpectId,
    pub target_kind: ExpectKind,
    pub spec: String,
    pub p: f64,
    pub horizon: Option<PartialDate>,
    pub source_clusters: Vec<String>,
    pub by_finding: Option<FindingId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resolve {
    pub expect: ExpectId,
    pub outcome: bool,
    pub evidence_clusters: Vec<String>,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Episode {
    pub id: EpisodeId,
    pub query: String,
    pub inquiry: Option<InquiryId>,
    pub profile: String,
    pub shown_findings: Vec<FindingId>,
    pub evidence_ids: Vec<StatementId>,
    pub source_clusters: usize,
    pub latency_us: u64,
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

/// Account 0. A missing account in a legacy batch means unknown, never zero losses.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct IngestStats {
    pub emitted_m: usize,
    pub stored_m: usize,
    pub rejected_raw_unparseable: usize,
    pub rejected_not_verbatim: usize,
    pub rejected_bad_kind: usize,
    pub rejected_ambiguous_entity: usize,
    pub rejected_malformed: usize,
    /// Well-formed, but owned by the next overlapping extraction window.
    #[serde(skip_serializing_if = "zero_ingest_count")]
    pub rejected_outside_window: usize,
    /// A valid parse whose owner or referenced entity failed admission.
    #[serde(skip_serializing_if = "zero_ingest_count")]
    pub rejected_unadmitted: usize,
}

fn zero_ingest_count(n: &usize) -> bool {
    *n == 0
}

impl IngestStats {
    pub fn rejected_m(self) -> usize {
        self.rejected_raw_unparseable
            .saturating_add(self.rejected_not_verbatim)
            .saturating_add(self.rejected_bad_kind)
            .saturating_add(self.rejected_ambiguous_entity)
            .saturating_add(self.rejected_malformed)
            .saturating_add(self.rejected_outside_window)
            .saturating_add(self.rejected_unadmitted)
    }

    pub fn balanced(self) -> bool {
        [
            self.stored_m,
            self.rejected_raw_unparseable,
            self.rejected_not_verbatim,
            self.rejected_bad_kind,
            self.rejected_ambiguous_entity,
            self.rejected_malformed,
            self.rejected_outside_window,
            self.rejected_unadmitted,
        ]
        .into_iter()
        .try_fold(0usize, usize::checked_add)
            == Some(self.emitted_m)
    }

    pub fn merge(&mut self, other: Self) -> Option<()> {
        let combined = Self {
            emitted_m: self.emitted_m.checked_add(other.emitted_m)?,
            stored_m: self.stored_m.checked_add(other.stored_m)?,
            rejected_raw_unparseable: self
                .rejected_raw_unparseable
                .checked_add(other.rejected_raw_unparseable)?,
            rejected_not_verbatim: self
                .rejected_not_verbatim
                .checked_add(other.rejected_not_verbatim)?,
            rejected_bad_kind: self
                .rejected_bad_kind
                .checked_add(other.rejected_bad_kind)?,
            rejected_ambiguous_entity: self
                .rejected_ambiguous_entity
                .checked_add(other.rejected_ambiguous_entity)?,
            rejected_malformed: self
                .rejected_malformed
                .checked_add(other.rejected_malformed)?,
            rejected_outside_window: self
                .rejected_outside_window
                .checked_add(other.rejected_outside_window)?,
            rejected_unadmitted: self
                .rejected_unadmitted
                .checked_add(other.rejected_unadmitted)?,
        };
        if !combined.balanced() {
            return None;
        }
        *self = combined;
        Some(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LawKind {
    Sum,
    Product,
    AtMost,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PrintedLaw {
    pub statement: StatementId,
    pub kind: LawKind,
    pub result: String,
    /// The sign of each term. In a product, a negative exponent denotes division.
    pub operands: Vec<(i8, String)>,
}

impl PrintedLaw {
    pub fn valid(&self) -> bool {
        let label = |s: &str| {
            s == s.trim()
                && s.chars().any(char::is_alphabetic)
                && !s.contains(['|', ';', '\n', '\r'])
                && !s.starts_with(['+', '-'])
        };
        let mut seen = BTreeSet::from([self.result.to_lowercase()]);
        let minimum = if self.kind == LawKind::AtMost { 1 } else { 2 };
        label(&self.result)
            && (minimum..crate::certify::MAX_PROOF_GROUPS).contains(&self.operands.len())
            && self.operands.iter().all(|(sign, name)| {
                matches!(sign, -1 | 1) && label(name) && seen.insert(name.to_lowercase())
            })
    }

    pub fn licensed_by(&self, st: &Statement) -> bool {
        self.statement == st.id
            && self.valid()
            && st.evidence.iter().any(|ev| {
                let printed = |label: &str| {
                    ev.quote.match_indices(label).any(|(i, _)| {
                        let word = |c: char| c.is_alphanumeric() || c == '_';
                        !ev.quote[..i].ends_with(word)
                            && !ev.quote[i + label.len()..].starts_with(word)
                    })
                };
                ev.stance == Stance::Supports
                    && printed(&self.result)
                    && self.operands.iter().all(|(_, name)| printed(name))
            })
    }
}

/// Which observer read which span, and which facts of this batch came from it.
///
/// It must be the last event of an extraction batch. Indices are zero-based positions in that
/// batch's `events`, so the facts themselves are not repeated. Only the extraction assembler
/// writes one: it can be neither proposed nor queued.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObservationBlock {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ingest: Option<IngestStats>,
    /// Exact provider model string, equal to the batch actor's id.
    pub observer_id: String,
    pub model_family: String,
    pub spans: Vec<ObservedSpan>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObservedSpan {
    /// Position of the `LlmRun` that produced these rows.
    pub run: u32,
    pub span_hash: String,
    pub rows: Vec<RowRef>,
}

/// `(statement, parts)`: the statement's position and those of its measurements, links,
/// link attributes, hyperlinks and frame, ascending.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RowRef(pub u32, pub Vec<u32>);

/// Derived index entry for one observed statement. Never stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Observation {
    pub observer_id: String,
    pub model_family: String,
    pub source: SourceId,
    pub span: Span,
    pub span_hash: String,
    pub measurements: Vec<MeasurementId>,
    pub batch: BatchId,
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

// ───────────────────────── Sources & Statements ─────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    Web,
    File,
    HumanNote,
    AgentText,
}

impl Origin {
    /// Agent-injected text is searchable but NEVER qualifies as independent evidence.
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
    pub published: Option<PartialDate>,
    pub retrieved_at: Ts,
    pub raw_sha256: String,
    pub text_sha256: String,
    pub extractor: String,
    pub supersedes: Option<SourceId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Basis {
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
    pub speaker: Option<String>,
    #[serde(default)]
    pub qualifiers: BTreeMap<String, String>,
    pub valid_from: Option<PartialDate>,
    pub valid_to: Option<PartialDate>,
    #[serde(default)]
    pub evidence: Vec<Evidence>,
    /// Outer = OR (alternative proofs), Inner = AND (joint premises).
    #[serde(default)]
    pub support_sets: Vec<Vec<StatementId>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evidence {
    pub source: SourceId,
    pub span: Span,
    pub quote: String,
    pub stance: Stance,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stance {
    Supports,
    Challenges,
}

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

// ───────────────────────── Entities & Links ─────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entity {
    pub id: EntityId,
    pub name: String,
    /// Open string (e.g. person, concept, theorem, recipe, org) — core never branches on this.
    pub kind: String,
    /// Disambiguator for homonyms (e.g. "RL" vs "monetary policy").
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
    Withdrawn,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    pub id: LinkId,
    pub src: EntityId,
    pub dst: EntityId,
    pub family: LinkFamily,
    pub label: String,
    pub statement: StatementId,
}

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

// ───────────────────────── Inquiries & Lenses ─────────────────────────

fn default_lens_schema() -> u16 {
    1
}
fn is_lens_schema_one(v: &u16) -> bool {
    *v == 1
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LensTensor {
    #[serde(default)]
    pub scale_labels: BTreeMap<ScaleLevel, String>,
    #[serde(default)]
    pub regime_keys: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LensRelations {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub net_of: BTreeMap<String, Vec<String>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub surrogate_of: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub part_of: BTreeMap<String, Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lens {
    #[serde(
        default = "default_lens_schema",
        skip_serializing_if = "is_lens_schema_one"
    )]
    pub lens_schema: u16,
    pub name: String,
    pub title: String,
    pub description: String,
    #[serde(default)]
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tensor: Option<LensTensor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relations: Option<LensRelations>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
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
#[serde(deny_unknown_fields)]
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
    #[serde(default)]
    pub min: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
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
#[serde(deny_unknown_fields)]
pub struct LensPropose {
    pub slots: Vec<String>,
    /// 후보를 나눌 축 이름들(예: mechanism, actor, timeframe).
    pub buckets: Vec<String>,
    pub max_candidates: u8,
    pub min_buckets: u8,
}

impl Lens {
    pub fn builtin_names() -> Vec<&'static str> {
        BUILTIN_LENSES.iter().map(|(n, _)| *n).collect()
    }

    /// Load a single lens OR composed lens spec (`"a+b"`, max 3 parts) from `<lenses_dir>` or built-ins.
    pub fn load_from_dir(dir: Option<&std::path::Path>, spec: &str) -> Result<Self, String> {
        if spec.contains('+') {
            let parts: Vec<&str> = spec.split('+').collect();
            if parts.is_empty() || parts.len() > 3 || parts.iter().any(|p| p.trim().is_empty()) {
                return Err(format!("invalid composed lens spec: {spec:?}"));
            }
            let mut loaded = Vec::with_capacity(parts.len());
            for p in parts {
                loaded.push(Self::load_single_from_dir(dir, p.trim())?);
            }
            return Self::compose(&loaded);
        }
        Self::load_single_from_dir(dir, spec)
    }

    fn load_single_from_dir(dir: Option<&std::path::Path>, name: &str) -> Result<Self, String> {
        let valid_name = !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !valid_name {
            return Err(format!("invalid lens name: {name:?}"));
        }
        if let Some(d) = dir {
            let path = d.join(format!("{name}.toml"));
            if path.is_file() {
                let raw = std::fs::read_to_string(&path)
                    .map_err(|e| format!("failed to read lens {}: {e}", path.display()))?;
                return Self::parse(&raw)
                    .map_err(|e| format!("invalid lens TOML {}: {e}", path.display()));
            }
        }
        if let Some((_, raw)) = BUILTIN_LENSES.iter().find(|(n, _)| *n == name) {
            return Self::parse(raw).map_err(|e| format!("invalid built-in lens {name}: {e}"));
        }
        Err(format!(
            "unknown lens {name:?} (not built-in and no {name}.toml found)"
        ))
    }

    pub fn compose(lenses: &[Self]) -> Result<Self, String> {
        let Some(first) = lenses.first() else {
            return Err("empty lens composition".into());
        };
        if lenses.len() == 1 {
            return Ok(first.clone());
        }
        let mut out = first.clone();
        out.name = lenses
            .iter()
            .map(|l| l.name.as_str())
            .collect::<Vec<_>>()
            .join("+");
        out.title = lenses
            .iter()
            .map(|l| l.title.as_str())
            .collect::<Vec<_>>()
            .join(" + ");
        out.description = lenses
            .iter()
            .map(|l| l.description.as_str())
            .collect::<Vec<_>>()
            .join(" | ");
        out.prompt_hint = lenses
            .iter()
            .filter(|l| !l.prompt_hint.trim().is_empty())
            .map(|l| l.prompt_hint.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        out.lens_schema = lenses.iter().map(|l| l.lens_schema).max().unwrap_or(1);

        let mut slot_roles: BTreeMap<String, SlotRole> = BTreeMap::new();
        for s in &out.slot {
            slot_roles.insert(s.name.clone(), s.role);
        }
        for l in &lenses[1..] {
            for s in &l.slots {
                if !out.slots.contains(s) {
                    out.slots.push(s.clone());
                }
            }
            for sd in &l.slot {
                if let Some(&prev) = slot_roles.get(&sd.name) {
                    if prev != sd.role {
                        return Err(format!(
                            "lens composition role conflict on slot {}: {:?} vs {:?}",
                            sd.name, prev, sd.role
                        ));
                    }
                    if let Some(existing) = out.slot.iter_mut().find(|x| x.name == sd.name) {
                        for f in &sd.fields {
                            if !existing.fields.contains(f) {
                                existing.fields.push(f.clone());
                            }
                        }
                    }
                } else {
                    slot_roles.insert(sd.name.clone(), sd.role);
                    out.slot.push(sd.clone());
                }
            }
            for q in &l.extract_qualifiers {
                if !out.extract_qualifiers.contains(q) {
                    out.extract_qualifiers.push(q.clone());
                }
            }
            for b in &l.blocks {
                if !out.blocks.contains(b) {
                    out.blocks.push(b.clone());
                }
            }
            for ck in &l.check {
                if let Some(prev) = out
                    .check
                    .iter_mut()
                    .find(|x| x.code == ck.code && x.slot == ck.slot)
                {
                    prev.level = prev.level.max(ck.level);
                    prev.min = match (prev.min, ck.min) {
                        (Some(a), Some(b)) => Some(a.max(b)),
                        (a, b) => a.or(b),
                    };
                    prev.min_hops = match (prev.min_hops, ck.min_hops) {
                        (Some(a), Some(b)) => Some(a.max(b)),
                        (a, b) => a.or(b),
                    };
                } else {
                    out.check.push(ck.clone());
                }
            }
            if let Some(p) = &l.propose {
                match &mut out.propose {
                    None => out.propose = Some(p.clone()),
                    Some(base) => {
                        for s in &p.slots {
                            if !base.slots.contains(s) {
                                base.slots.push(s.clone());
                            }
                        }
                        for b in &p.buckets {
                            if !base.buckets.contains(b) {
                                base.buckets.push(b.clone());
                            }
                        }
                        base.max_candidates = base.max_candidates.min(p.max_candidates);
                        base.min_buckets = base.min_buckets.max(p.min_buckets);
                    }
                }
            }
            if let Some(t) = &l.tensor {
                let target = out.tensor.get_or_insert(LensTensor {
                    scale_labels: BTreeMap::new(),
                    regime_keys: Vec::new(),
                });
                for (&lvl, lbl) in &t.scale_labels {
                    target
                        .scale_labels
                        .entry(lvl)
                        .and_modify(|e| {
                            if !e.contains(lbl.as_str()) {
                                *e = format!("{e} / {lbl}");
                            }
                        })
                        .or_insert_with(|| lbl.clone());
                }
                for rk in &t.regime_keys {
                    if !target.regime_keys.contains(rk) {
                        target.regime_keys.push(rk.clone());
                    }
                }
            }
            if let Some(r) = &l.relations {
                let target = out.relations.get_or_insert_with(LensRelations::default);
                for (k, vs) in &r.net_of {
                    let entry = target.net_of.entry(k.clone()).or_default();
                    for v in vs {
                        if !entry.contains(v) {
                            entry.push(v.clone());
                        }
                    }
                }
                for (k, v) in &r.surrogate_of {
                    target
                        .surrogate_of
                        .entry(k.clone())
                        .or_insert_with(|| v.clone());
                }
                for (k, vs) in &r.part_of {
                    let entry = target.part_of.entry(k.clone()).or_default();
                    for v in vs {
                        if !entry.contains(v) {
                            entry.push(v.clone());
                        }
                    }
                }
            }
        }
        Ok(out)
    }

    pub fn parse(raw: &str) -> Result<Self, String> {
        let mut lens: Self = toml::from_str(raw).map_err(|e| e.to_string())?;
        if lens.lens_schema == 0 || lens.lens_schema > 2 {
            return Err(format!("unsupported lens_schema {}", lens.lens_schema));
        }
        if lens.lens_schema == 1 && (lens.tensor.is_some() || lens.relations.is_some()) {
            return Err("tensor/relations require lens_schema = 2".into());
        }
        for slot in &lens.slot {
            if !lens.slots.contains(&slot.name) {
                lens.slots.push(slot.name.clone())
            }
        }
        for check in &lens.check {
            let is_v1 = matches!(
                check.code.as_str(),
                "slot_filled"
                    | "min_statements"
                    | "min_clusters"
                    | "has_counter_search"
                    | "has_forecast"
                    | "has_unit"
            );
            let is_v2 = matches!(
                check.code.as_str(),
                "scale_bridge_valid"
                    | "lag_declared"
                    | "stock_flow_consistent"
                    | "no_double_deduction"
                    | "selection_risk_noted"
                    | "rung_matches_claim"
                    | "has_rival_test"
            );
            if !is_v1 && !is_v2 {
                return Err(format!("unknown check {}", check.code));
            }
            if is_v2 && lens.lens_schema < 2 {
                return Err(format!("check {} requires lens_schema = 2", check.code));
            }
            if check.slot.as_ref().is_some_and(|s| !lens.slots.contains(s)) {
                return Err("unknown check slot".into());
            }
        }
        Ok(lens)
    }
    pub fn role_of(&self, slot: &str) -> SlotRole {
        self.slot
            .iter()
            .find(|s| s.name == slot)
            .map(|s| s.role)
            .unwrap_or(match slot {
                "option" => SlotRole::Option,
                "criterion" => SlotRole::Criterion,
                "question" => SlotRole::Question,
                "test" => SlotRole::Test,
                "claim" => SlotRole::Claim,
                "observation" => SlotRole::Observation,
                _ => SlotRole::Note,
            })
    }
    pub fn builtin(name: &str) -> Self {
        if let Ok(lens) = Self::load_from_dir(None, name) {
            return lens;
        }
        BUILTIN_LENSES
            .iter()
            .find(|(n, _)| *n == "explore")
            .and_then(|(_, raw)| Self::parse(raw).ok())
            .unwrap_or_else(|| Self {
                lens_schema: 1,
                name: "explore".into(),
                title: "Explore".into(),
                description: String::new(),
                slots: vec![],
                prompt_hint: String::new(),
                slot: vec![],
                check: vec![],
                blocks: vec![],
                extract_qualifiers: vec![],
                propose: None,
                tensor: None,
                relations: None,
            })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InquiryOpen {
    pub id: InquiryId,
    pub title: String,
    pub question: String,
    pub lens: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub id: ItemId,
    pub inquiry: InquiryId,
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
    Formula {
        expr: String,
    },
    Number {
        v: f64,
    },
    Measure {
        lo: f64,
        hi: f64,
        unit: Option<String>,
    },
    Rating {
        v: u8,
    },
    Text {
        v: String,
    },
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchRun {
    pub inquiry: Option<InquiryId>,
    pub item: Option<ItemId>,
    pub provider: String,
    pub query: String,
    pub lang: String,
    pub hits: u32,
    pub relevant: Option<u32>,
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
    /// Human-owned text outside auto blocks, with `{{onto:<block_id>}}` placeholders.
    pub skeleton: String,
}

// ───────────────────────── Admission & Queues ─────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueueReason {
    ConflictsWithExisting,
    NotReported,
    AgentProposed,
    CheckFailed,
    IdentityClash,
    MergeSuggested,
    SupersedeSuggested,
    ConflictSuggested,
    ScenarioMerge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RejectCode {
    SourceMissing,
    SpanOutOfRange,
    QuoteMismatch,
    NotEvidence,
    UnknownReference,
    OverridesHuman,
    InvalidNumber,
    UnitMismatch,
    NotRetrieved,
    InvalidInterval,
    InvalidProbability,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Admission {
    Accept(Event),
    Queue(QueueReason, Event),
    Reject(RejectCode),
}

// ───────────────────────── Derived / Folded State ─────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Standing {
    Supported,
    Contested,
    Unsupported,
    Retracted,
    Superseded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimeMode {
    /// Uses `Source.retrieved_at` (no back-dated publication trust).
    Strict,
    /// Uses `Source.published` end-of-period when present, else `retrieved_at`.
    Loose,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Derived {
    pub standing: Standing,
    pub knowable_strict: Option<Ts>,
    pub knowable_loose: Option<Ts>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QueuedProposal {
    pub proposal: ProposalId,
    pub reason: QueueReason,
    pub event: Event,
    pub queued_at: Ts,
    pub actor: Actor,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Change {
    pub statement: StatementId,
    pub before: Option<Standing>,
    pub after: Standing,
    pub knowable_changed: bool,
}

#[derive(Debug, Clone, Default)]
pub struct State {
    pub laws: BTreeMap<StatementId, Vec<PrintedLaw>>,
    pub ingest: Vec<(BTreeSet<SourceId>, IngestStats)>,
    pub sources: BTreeMap<SourceId, Source>,
    pub statements: BTreeMap<StatementId, Statement>,
    pub statement_actors: BTreeMap<StatementId, Actor>,
    pub statement_recorded_at: BTreeMap<StatementId, Ts>,
    pub evidence_recorded_at: BTreeMap<(StatementId, SourceId), Ts>,
    pub checks: BTreeMap<StatementId, Vec<(Actor, Ts, CheckOutcome)>>,
    pub retractions: BTreeMap<StatementId, Vec<(Actor, Ts, String)>>,
    pub entities: BTreeMap<EntityId, Entity>,
    pub identities: BTreeMap<IdentityId, Identity>,
    pub links: BTreeMap<LinkId, Link>,
    pub link_recorded_at: BTreeMap<LinkId, Ts>,
    pub inquiries: BTreeMap<InquiryId, InquiryOpen>,
    pub inquiry_statements: BTreeMap<InquiryId, BTreeSet<StatementId>>,
    pub items: BTreeMap<ItemId, Item>,
    pub item_states: BTreeMap<ItemId, ItemState>,
    pub criteria: BTreeMap<ItemId, Criterion>,
    pub cells: BTreeMap<(ItemId, ItemId), Cell>,
    pub cell_recorded_at: BTreeMap<(ItemId, ItemId), Ts>,
    pub searches: Vec<(Ts, SearchRun)>,
    pub verdicts: Vec<(Ts, Actor, Verdict)>,
    pub prose: BTreeMap<(String, String), Prose>,
    pub human_texts: BTreeMap<String, HumanText>,
    pub pending_queue: BTreeMap<ProposalId, QueuedProposal>,
    pub resolved_proposals: BTreeMap<ProposalId, bool>,
    pub supersedes: BTreeMap<StatementId, Vec<SupersedeRec>>,
    pub conflicts: BTreeMap<(StatementId, StatementId), ConflictRec>,
    pub mentions: BTreeSet<(StatementId, EntityId)>,
    pub link_attrs: BTreeMap<LinkId, LinkAttr>,
    pub source_meta: BTreeMap<SourceId, SourceMeta>,
    pub source_links: BTreeMap<(SourceId, SourceId), SourceLink>,
    pub inquiry_sources: BTreeMap<InquiryId, BTreeSet<SourceId>>,
    pub inquiry_lens: BTreeMap<InquiryId, Lens>,
    pub item_fields: BTreeMap<(ItemId, String), FieldValue>,
    pub formulas: BTreeMap<(ItemId, Option<ItemId>), Formula>,
    pub receipts: Vec<(Ts, Actor, SearchReceipt)>,
    pub forecasts: Vec<(Ts, Actor, Forecast)>,
    pub expects: BTreeMap<ExpectId, (Ts, Actor, Expect)>,
    pub resolutions: BTreeMap<ExpectId, (Ts, Actor, Resolve)>,
    pub episodes: Vec<(Ts, Actor, Episode)>,
    pub llm_runs: Vec<(Ts, Actor, LlmRun)>,
    pub proposal_meta: BTreeMap<ProposalId, ProposalMeta>,
    pub finding_acks: BTreeMap<FindingId, (Ts, AckStatus, String)>,
    pub scenario_merges: Vec<(Ts, ScenarioMerged)>,
    pub approvals: Vec<(Ts, ApprovalCtx)>,
    pub verify_stamps: Vec<(Ts, VerifyStamp)>,
    // ── v2.0 Higher-Dimensional State ──
    pub hyperlinks: BTreeMap<HyperLinkId, HyperLink>,
    pub measurements: BTreeMap<MeasurementId, Measurement>,
    pub frames: BTreeMap<StatementId, EpistemicFrame>,
    pub scales: BTreeMap<EntityId, ScaleLevel>,
    // ── v3.0 관측자 출처 (`Event::Observations`에서 파생) ──
    pub observations: BTreeMap<StatementId, Observation>,
}

// ───────────────────────── Auxiliary Shared Results ─────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BadLine {
    pub line_no: usize,
    pub raw: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RankRange {
    pub option: ItemId,
    pub option_text: String,
    pub min_score: f64,
    pub max_score: f64,
    pub best_rank: usize,
    pub worst_rank: usize,
    pub disqualified_by: Vec<ItemId>,
    pub unknown_criteria: Vec<ItemId>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchResultItem {
    pub kind: String, // "statement" | "sentence" | "entity"
    pub id: String,
    pub source_id: Option<SourceId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<Origin>,
    pub title: String,
    pub snippet: String,
    pub standing: Option<Standing>,
    pub score: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LintFinding {
    pub code: String,
    pub target: String,
    pub message: String,
    pub is_error: bool,
}
