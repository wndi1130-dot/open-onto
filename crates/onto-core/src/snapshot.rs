//! A disposable binary copy of a folded [`State`], so a read does not replay the ledger.
//!
//! The ledger stays the only source of truth. An image names the exact ledger prefix it was folded
//! from, and anything unexpected in it is a miss, never a guess.
//!
//! Layout, little-endian throughout:
//!
//! ```text
//! magic[8] format:u32 epoch:u32 applied_bytes:u64 head_sha256[32] tail_sha256[32] payload_len:u64
//! payload  = string table, then every field of `State` in declaration order
//! trailer  = SHA-256 of all bytes before it
//! ```
//!
//! Each distinct string is stored once. Records are written by destructuring and read by struct
//! literal, so a new field or variant in the model does not compile until it is encoded here.
use crate::model::*;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::io::{Read, Seek, SeekFrom};

pub const MAGIC: [u8; 8] = *b"ONTOSNP\x01";
/// Bump when the byte layout below changes.
pub const FORMAT_VERSION: u32 = 1;
/// Bump when `state::apply` derives a different `State` from the same ledger bytes.
pub const FOLD_SEMANTICS_EPOCH: u32 = 1;
/// Ledger bytes hashed at each end of the applied prefix.
pub const EDGE_BYTES: u64 = 4096;

const HEADER_LEN: usize = 8 + 4 + 4 + 8 + 32 + 32 + 8;
const TRAILER_LEN: usize = 32;

#[derive(Debug, thiserror::Error, Clone, Copy, PartialEq, Eq)]
pub enum SnapshotError {
    #[error("not a snapshot of this format and fold version")]
    Foreign,
    #[error("snapshot checksum mismatch")]
    Checksum,
    #[error("malformed snapshot: {0}")]
    Malformed(&'static str),
}
type Decoded<T> = Result<T, SnapshotError>;

fn sha(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// The ledger prefix an image was folded from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    pub applied_bytes: u64,
    pub head_sha256: [u8; 32],
    pub tail_sha256: [u8; 32],
}

impl Stamp {
    /// Stamp the first `applied_bytes` of an open ledger: `head_sha256` covers the leading
    /// `min(applied_bytes, EDGE_BYTES)` and `tail_sha256` covers the full `[0..applied_bytes]`
    /// prefix so even same-length mid-file edits invalidate stale snapshots.
    pub fn read(ledger: &mut (impl Read + Seek), applied_bytes: u64) -> std::io::Result<Self> {
        ledger.seek(SeekFrom::Start(0))?;
        let mut head_hasher = Sha256::new();
        let mut full_hasher = Sha256::new();
        let mut buf = [0u8; 65_536];
        let mut remaining = applied_bytes;
        let mut head_rem = applied_bytes.min(EDGE_BYTES);
        while remaining > 0 {
            let want = (remaining as usize).min(buf.len());
            let n = ledger.read(&mut buf[..want])?;
            if n == 0 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "ledger shorter than applied_bytes",
                ));
            }
            if head_rem > 0 {
                let take = (head_rem as usize).min(n);
                head_hasher.update(&buf[..take]);
                head_rem -= take as u64;
            }
            full_hasher.update(&buf[..n]);
            remaining -= n as u64;
        }
        Ok(Self {
            applied_bytes,
            head_sha256: head_hasher.finalize().into(),
            tail_sha256: full_hasher.finalize().into(),
        })
    }
}

pub fn encode(state: &State, stamp: &Stamp) -> Vec<u8> {
    let mut w = Writer::default();
    state.put(&mut w);
    let mut table = Vec::new();
    varint(&mut table, w.table.len() as u64);
    varint(&mut table, w.table.iter().map(|s| s.len() as u64).sum());
    for s in &w.table {
        varint(&mut table, s.len() as u64);
    }
    for s in &w.table {
        table.extend_from_slice(s.as_bytes());
    }
    let payload = table.len() + w.body.len();
    let mut out = Vec::with_capacity(HEADER_LEN + payload + TRAILER_LEN);
    out.extend(MAGIC);
    out.extend(FORMAT_VERSION.to_le_bytes());
    out.extend(FOLD_SEMANTICS_EPOCH.to_le_bytes());
    out.extend(stamp.applied_bytes.to_le_bytes());
    out.extend(stamp.head_sha256);
    out.extend(stamp.tail_sha256);
    out.extend((payload as u64).to_le_bytes());
    out.extend(table);
    out.extend(w.body);
    let trailer = sha(&out);
    out.extend(trailer);
    out
}

/// A framed but not yet verified image. Compare [`Image::stamp`] with the ledger first: that is
/// far cheaper than hashing and decoding an image of some other ledger.
pub struct Image<'a> {
    pub stamp: Stamp,
    signed: &'a [u8],
    trailer: [u8; 32],
}

impl<'a> Image<'a> {
    pub fn open(bytes: &'a [u8]) -> Decoded<Self> {
        let mut r = Reader {
            rest: bytes,
            strings: Vec::new(),
        };
        if r.array::<8>()? != MAGIC
            || u32::from_le_bytes(r.array()?) != FORMAT_VERSION
            || u32::from_le_bytes(r.array()?) != FOLD_SEMANTICS_EPOCH
        {
            return Err(SnapshotError::Foreign);
        }
        let stamp = Stamp {
            applied_bytes: u64::from_le_bytes(r.array()?),
            head_sha256: r.array()?,
            tail_sha256: r.array()?,
        };
        let payload = u64::from_le_bytes(r.array()?);
        if r.rest.len().checked_sub(TRAILER_LEN).map(|n| n as u64) != Some(payload) {
            return Err(SnapshotError::Malformed("length"));
        }
        let (signed, _) = bytes.split_at(bytes.len() - TRAILER_LEN);
        r.rest = &bytes[signed.len()..];
        Ok(Self {
            stamp,
            signed,
            trailer: r.array()?,
        })
    }

    /// Verify the checksum, then decode every byte of the payload.
    pub fn state(&self) -> Decoded<State> {
        if sha(self.signed) != self.trailer {
            return Err(SnapshotError::Checksum);
        }
        let mut r = Reader {
            rest: &self.signed[HEADER_LEN..],
            strings: Vec::new(),
        };
        r.table()?;
        let state = State::get(&mut r)?;
        if !r.rest.is_empty() {
            return Err(SnapshotError::Malformed("trailing bytes"));
        }
        Ok(state)
    }
}

fn varint(out: &mut Vec<u8>, mut n: u64) {
    while n >= 0x80 {
        out.push(n as u8 | 0x80);
        n >>= 7;
    }
    out.push(n as u8);
}

#[derive(Default)]
struct Writer<'a> {
    body: Vec<u8>,
    index: HashMap<&'a str, u64>,
    table: Vec<&'a str>,
}

impl<'a> Writer<'a> {
    fn string(&mut self, s: &'a str) {
        let next = self.table.len() as u64;
        let id = *self.index.entry(s).or_insert(next);
        if id == next {
            self.table.push(s);
        }
        varint(&mut self.body, id);
    }
}

struct Reader<'a> {
    rest: &'a [u8],
    strings: Vec<&'a str>,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Decoded<&'a [u8]> {
        let (head, rest) = self
            .rest
            .split_at_checked(n)
            .ok_or(SnapshotError::Malformed("truncated"))?;
        self.rest = rest;
        Ok(head)
    }
    fn array<const N: usize>(&mut self) -> Decoded<[u8; N]> {
        let mut out = [0; N];
        out.copy_from_slice(self.take(N)?);
        Ok(out)
    }
    fn byte(&mut self) -> Decoded<u8> {
        Ok(self.array::<1>()?[0])
    }
    fn varint(&mut self) -> Decoded<u64> {
        let mut out = 0u64;
        for shift in (0..64).step_by(7) {
            let b = self.byte()?;
            let bits = u64::from(b & 0x7f);
            if bits << shift >> shift != bits {
                break;
            }
            out |= bits << shift;
            if b & 0x80 == 0 {
                return Ok(out);
            }
        }
        Err(SnapshotError::Malformed("integer"))
    }
    /// An element count. Every element takes at least one byte, so a larger count is damage and
    /// must not reserve memory.
    fn count(&mut self) -> Decoded<usize> {
        usize::try_from(self.varint()?)
            .ok()
            .filter(|n| *n <= self.rest.len())
            .ok_or(SnapshotError::Malformed("count"))
    }
    fn table(&mut self) -> Decoded<()> {
        let count = self.count()?;
        let bytes = self.count()?;
        let lengths = (0..count)
            .map(|_| self.count())
            .collect::<Decoded<Vec<_>>>()?;
        let mut text =
            std::str::from_utf8(self.take(bytes)?).map_err(|_| SnapshotError::Malformed("text"))?;
        for n in lengths {
            let (s, rest) = text
                .split_at_checked(n)
                .ok_or(SnapshotError::Malformed("text"))?;
            self.strings.push(s);
            text = rest;
        }
        if !text.is_empty() {
            return Err(SnapshotError::Malformed("text"));
        }
        Ok(())
    }
    fn string(&mut self) -> Decoded<&'a str> {
        usize::try_from(self.varint()?)
            .ok()
            .and_then(|i| self.strings.get(i).copied())
            .ok_or(SnapshotError::Malformed("string reference"))
    }
}

trait Wire: Sized {
    fn put<'a>(&'a self, w: &mut Writer<'a>);
    fn get(r: &mut Reader<'_>) -> Decoded<Self>;
}

macro_rules! integers {
    ($($ty:ty),+) => {$(
        impl Wire for $ty {
            fn put<'a>(&'a self, w: &mut Writer<'a>) {
                varint(&mut w.body, *self as u64);
            }
            fn get(r: &mut Reader<'_>) -> Decoded<Self> {
                Self::try_from(r.varint()?).map_err(|_| SnapshotError::Malformed("integer"))
            }
        }
    )+};
}
integers!(u8, u16, u32, u64, usize);

// Fixed width: a float keeps its exact bits, and small negative numbers stay short.
macro_rules! fixed {
    ($($ty:ty),+) => {$(
        impl Wire for $ty {
            fn put<'a>(&'a self, w: &mut Writer<'a>) {
                w.body.extend(self.to_le_bytes());
            }
            fn get(r: &mut Reader<'_>) -> Decoded<Self> {
                Ok(Self::from_le_bytes(r.array()?))
            }
        }
    )+};
}
fixed!(i8, i64, f64);

impl Wire for bool {
    fn put<'a>(&'a self, w: &mut Writer<'a>) {
        w.body.push(u8::from(*self));
    }
    fn get(r: &mut Reader<'_>) -> Decoded<Self> {
        match r.byte()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(SnapshotError::Malformed("flag")),
        }
    }
}

impl Wire for String {
    fn put<'a>(&'a self, w: &mut Writer<'a>) {
        w.string(self);
    }
    fn get(r: &mut Reader<'_>) -> Decoded<Self> {
        r.string().map(str::to_owned)
    }
}

impl<T: Wire> Wire for Box<T> {
    fn put<'a>(&'a self, w: &mut Writer<'a>) {
        (**self).put(w);
    }
    fn get(r: &mut Reader<'_>) -> Decoded<Self> {
        T::get(r).map(Box::new)
    }
}

impl<T: Wire> Wire for Option<T> {
    fn put<'a>(&'a self, w: &mut Writer<'a>) {
        w.body.push(u8::from(self.is_some()));
        if let Some(x) = self {
            x.put(w);
        }
    }
    fn get(r: &mut Reader<'_>) -> Decoded<Self> {
        bool::get(r)?.then(|| T::get(r)).transpose()
    }
}

macro_rules! sequences {
    ($($ty:ident [$($bound:ident)?]),+) => {$(
        impl<T: Wire $(+ $bound)?> Wire for $ty<T> {
            fn put<'a>(&'a self, w: &mut Writer<'a>) {
                varint(&mut w.body, self.len() as u64);
                for x in self {
                    x.put(w);
                }
            }
            fn get(r: &mut Reader<'_>) -> Decoded<Self> {
                (0..r.count()?).map(|_| T::get(r)).collect()
            }
        }
    )+};
}
sequences!(Vec[], BTreeSet[Ord]);

impl<K: Wire + Ord, V: Wire> Wire for BTreeMap<K, V> {
    fn put<'a>(&'a self, w: &mut Writer<'a>) {
        varint(&mut w.body, self.len() as u64);
        for (k, v) in self {
            k.put(w);
            v.put(w);
        }
    }
    fn get(r: &mut Reader<'_>) -> Decoded<Self> {
        (0..r.count()?)
            .map(|_| Ok((K::get(r)?, V::get(r)?)))
            .collect()
    }
}

macro_rules! tuples {
    ($(($($t:ident),+))+) => {$(
        impl<$($t: Wire),+> Wire for ($($t,)+) {
            #[allow(non_snake_case)]
            fn put<'a>(&'a self, w: &mut Writer<'a>) {
                let ($($t,)+) = self;
                $($t.put(w);)+
            }
            fn get(r: &mut Reader<'_>) -> Decoded<Self> {
                Ok(($($t::get(r)?,)+))
            }
        }
    )+};
}
tuples!((A, B)(A, B, C));

macro_rules! newtypes {
    ($($ty:ident),+ $(,)?) => {$(
        impl Wire for $ty {
            fn put<'a>(&'a self, w: &mut Writer<'a>) {
                self.0.put(w);
            }
            fn get(r: &mut Reader<'_>) -> Decoded<Self> {
                Wire::get(r).map(Self)
            }
        }
    )+};
}
newtypes!(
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
    PartialDate,
    Ts,
);

impl Wire for RowRef {
    fn put<'a>(&'a self, w: &mut Writer<'a>) {
        let Self(statement, parts) = self;
        statement.put(w);
        parts.put(w);
    }
    fn get(r: &mut Reader<'_>) -> Decoded<Self> {
        Ok(Self(Wire::get(r)?, Wire::get(r)?))
    }
}

macro_rules! records {
    ($($ty:ident { $($f:ident),+ $(,)? })+) => {$(
        impl Wire for $ty {
            fn put<'a>(&'a self, w: &mut Writer<'a>) {
                let Self { $($f),+ } = self;
                $($f.put(w);)+
            }
            fn get(r: &mut Reader<'_>) -> Decoded<Self> {
                $(let $f = Wire::get(r)?;)+
                Ok(Self { $($f),+ })
            }
        }
    )+};
}

macro_rules! choices {
    ($($ty:ident {
        $($tag:literal $v:ident $(($($t:ident),+))? $({ $($f:ident),+ })?),+ $(,)?
    })+) => {$(
        impl Wire for $ty {
            fn put<'a>(&'a self, w: &mut Writer<'a>) {
                match self {$(
                    Self::$v $(($($t),+))? $({ $($f),+ })? => {
                        w.body.push($tag);
                        $($($t.put(w);)+)?
                        $($($f.put(w);)+)?
                    }
                )+}
            }
            fn get(r: &mut Reader<'_>) -> Decoded<Self> {
                Ok(match r.byte()? {
                    $($tag => {
                        $($(let $t = Wire::get(r)?;)+)?
                        $($(let $f = Wire::get(r)?;)+)?
                        Self::$v $(($($t),+))? $({ $($f),+ })?
                    })+
                    _ => return Err(SnapshotError::Malformed("variant")),
                })
            }
        }
    )+};
}

records! {
    State {
        laws, ingest, sources, statements, statement_actors, statement_recorded_at,
        evidence_recorded_at, checks, retractions, entities, identities, links, link_recorded_at,
        inquiries, inquiry_statements, items, item_states, criteria, cells, cell_recorded_at,
        searches, verdicts, prose, human_texts, pending_queue, resolved_proposals, supersedes,
        conflicts, mentions, link_attrs, source_meta, source_links, inquiry_sources, inquiry_lens,
        item_fields, formulas, receipts, forecasts, expects, resolutions, episodes, llm_runs,
        proposal_meta, finding_acks, scenario_merges, approvals, verify_stamps, hyperlinks,
        measurements, frames, scales, observations,
    }
    PrintedLaw { statement, kind, result, operands }
    IngestStats {
        emitted_m, stored_m, rejected_raw_unparseable, rejected_not_verbatim, rejected_bad_kind,
        rejected_ambiguous_entity, rejected_malformed, rejected_outside_window,
        rejected_unadmitted,
    }
    Source {
        id, origin, uri, title, published, retrieved_at, raw_sha256, text_sha256, extractor,
        supersedes,
    }
    Statement {
        id, basis, modality, text, speaker, qualifiers, valid_from, valid_to, evidence,
        support_sets,
    }
    Evidence { source, span, quote, stance }
    Span { start, end }
    Check { statement, outcome }
    Entity { id, name, kind, context, aliases, external_ids }
    Identity { id, a, b, relation, basis }
    Link { id, src, dst, family, label, statement }
    LinkAttr { link, polarity, note }
    InquiryOpen { id, title, question, lens }
    Item { id, inquiry, slot, text, parent, statements }
    Criterion { item, weight, direction, unit }
    Cell { option, criterion, value, statement }
    SearchRun { inquiry, item, provider, query, lang, hits, relevant, error }
    Verdict { target, prediction, outcome, note }
    Prose { page, block, markdown, cites }
    HumanText { page, skeleton }
    QueuedProposal { proposal, reason, event, queued_at, actor }
    Supersede { old, new, effective, reason, withdrawn }
    SupersedeRec { new, effective, reason, at, actor, withdrawn }
    Conflict { a, b, kind, basis }
    ConflictRec { kind, basis, at, actor }
    SourceMeta { source, published, via, lang }
    SourceLink { a, b, relation, basis }
    LensTensor { scale_labels, regime_keys }
    LensRelations { net_of, surrogate_of, part_of }
    Lens {
        lens_schema, name, title, description, slots, prompt_hint, slot, check,
        extract_qualifiers, blocks, propose, tensor, relations,
    }
    SlotDef { name, role, title, fields }
    LensCheck { code, level, slot, min_hops, min }
    LensPropose { slots, buckets, max_candidates, min_buckets }
    Formula { target, option, expr, out_unit, vars }
    SearchReceipt {
        inquiry, target, intent, provider, query, lang, hits, added_sources, error,
    }
    ReceiptHit { uri, title }
    Forecast { target, p, horizon, falsify_if }
    Expect { id, target_kind, spec, p, horizon, source_clusters, by_finding }
    Resolve { expect, outcome, evidence_clusters, note }
    Episode {
        id, query, inquiry, profile, shown_findings, evidence_ids, source_clusters, latency_us,
    }
    LlmRun {
        kind, source, statement, inquiry, model, prompt_sha256, window, status, in_tokens,
        out_tokens, cost_micro_usd, detail,
    }
    ProposalMeta { proposal, inquiry, kind, bucket, dedupe_key, rationale, finding }
    ScenarioMerged { scenario, title, staged_sha256, accepted, rejected }
    ApprovalCtx { proposals, tty, agent_markers }
    VerifyStamp {
        scope, rules_version, ledger_bytes, ledger_tail_sha256, report_sha256, critical, warning,
    }
    HyperLink {
        id, family, combinator, members, polarity, guard, dynamics, refines, label, statement,
    }
    HyperMember { role, entity }
    RegimeGuard { valid_from, valid_to, predicates }
    SecondsRange { lo, hi, raw }
    TemporalDynamics { lag, adjustment }
    Measurement {
        id, statement, entity, metric, kind, raw, lo, hi, unit, basis, net_of, surrogate_of,
        per_denominator, cue, lineage, period_grounded, period_note,
    }
    PeriodNote { raw, via }
    EpistemicFrame { statement, design, incentive, selection, adjusted_for }
    ScaleAnchor { entity, level }
    Observation { observer_id, model_family, source, span, span_hash, measurements, batch }
    ObservationBlock { ingest, observer_id, model_family, spans }
    ObservedSpan { run, span_hash, rows }
}

choices! {
    Actor { 0 Human, 1 Model { id }, 2 Agent { name }, 3 Engine }
    LawKind { 0 Sum, 1 Product, 2 AtMost }
    Origin { 0 Web, 1 File, 2 HumanNote, 3 AgentText }
    Basis { 0 Reported, 1 Inference, 2 Assumption, 3 Hypothesis }
    Modality { 0 Asserted, 1 Definition, 2 Opinion, 3 Forecast, 4 Unclear }
    Stance { 0 Supports, 1 Challenges }
    CheckOutcome { 0 Entails, 1 Partial, 2 NotEntailed }
    IdentityRelation { 0 SameAs, 1 DistinctFrom, 2 Withdrawn }
    LinkFamily {
        0 IsA, 1 PartOf, 2 Causes, 3 DependsOn, 4 Precedes, 5 Contrasts, 6 Analogous, 7 Related,
    }
    Polarity { 0 Promotes, 1 Inhibits }
    ItemState { 0 Open, 1 Done, 2 Dropped, 3 Chosen }
    Direction { 0 HigherBetter, 1 LowerBetter, 2 AtLeast { limit }, 3 AtMost { limit } }
    CellValue {
        0 Formula { expr }, 1 Number { v }, 2 Measure { lo, hi, unit }, 3 Rating { v },
        4 Text { v }, 5 Unknown,
    }
    FieldValue {
        0 Text { v }, 1 Measure { lo, hi, unit }, 2 Date { v }, 3 Ref { v }, 4 Prob { v },
    }
    VerdictTarget { 0 Statement(id), 1 Item(id) }
    QueueReason {
        0 ConflictsWithExisting, 1 NotReported, 2 AgentProposed, 3 CheckFailed, 4 IdentityClash,
        5 MergeSuggested, 6 SupersedeSuggested, 7 ConflictSuggested, 8 ScenarioMerge,
    }
    ConflictKind { 0 Contradicts, 1 Tension, 2 Dismissed }
    SourceRelation { 0 SameCluster, 1 Independent, 2 Withdrawn }
    SlotRole {
        0 Option, 1 Criterion, 2 Question, 3 Test, 4 Claim, 5 Observation, 6 Note,
    }
    CheckLevel { 0 Off, 1 Info, 2 Warn, 3 Gate }
    VarBinding {
        0 Cell { option, criterion }, 1 Const { lo, hi, unit, grade, statement },
    }
    VarGrade { 0 Measured, 1 Cited, 2 Assumed }
    SearchIntent { 0 Explore, 1 Confirm, 2 Counter }
    ExpectKind { 0 LinkAppears, 1 NumericRange, 2 RankFirst, 3 StandingBecomes, 4 Human }
    RunKind { 0 Extract, 1 Check, 2 Propose }
    RunStatus { 0 Ok, 1 Truncated, 2 Failed, 3 Abstained }
    ProposalKind {
        0 Statement, 1 Item, 2 Merge, 3 Supersede, 4 Conflict, 5 ScenarioMerge, 6 Other,
    }
    AckStatus { 0 Seen, 1 Dismissed, 2 Pursued }
    HyperRole { 0 Cause, 1 Agent, 2 Condition, 3 Inhibitor, 4 Effect, 5 Member }
    HyperCombinator { 0 AllOf, 1 AnyOf, 2 AtLeast { min_active } }
    QuantityKind { 0 Stock { at }, 1 Flow { from, to }, 2 Intensive { per, at, weight } }
    PeriodVia {
        0 Quote, 1 Column { start, end }, 2 Heading { start, end }, 3 DocHeader { start, end },
        4 Unwritten, 5 Undated, 6 Atemporal,
    }
    ScaleLevel { 0 Micro, 1 Meso, 2 Macro }
    EvidenceDesign {
        0 Unknown, 1 Anecdote, 2 Observational, 3 QuasiExperimental, 4 Randomized, 5 Synthesis,
    }
    SelectionRisk { 0 Survivorship, 1 SelfSelection, 2 SelectiveReporting, 3 Attrition }
    Incentive { 0 Unknown, 1 Disinterested, 2 FavorsClaim, 3 AgainstInterest }
    Event {
        0 Source(x), 1 Statement(x), 2 Check(x), 3 Retract { target, reason }, 4 Entity(x),
        5 Identity(x), 6 Link(x), 7 InquiryOpen(x), 8 Attach { inquiry, statement, attached },
        9 Item(x), 10 ItemState { item, state }, 11 Criterion(x), 12 Cell(x), 13 Search(x),
        14 Verdict(x), 15 Prose(x), 16 HumanText(x), 17 Queued { proposal, reason, event },
        18 Resolved { proposal, accepted }, 19 EvidenceAdd { statement, evidence },
        20 SupportAdd { statement, premises }, 21 Mention { statement, entity },
        22 Supersede(x), 23 Conflict(x), 24 LinkAttr(x), 25 SourceMeta(x), 26 SourceLink(x),
        27 AttachSource { inquiry, source, attached }, 28 LensSnapshot { inquiry, lens },
        29 ItemField { item, key, value }, 30 Formula(x), 31 Receipt(x), 32 Forecast(x),
        33 Expect(x), 34 Resolve(x), 35 Episode(x), 36 LlmRun(x), 37 ProposalMeta(x),
        38 FindingAck { finding, status, note }, 39 ScenarioMerged(x), 40 Approval(x),
        41 VerifyStamp(x), 42 HyperLink(x), 43 Measurement(x), 44 Frame(x), 45 ScaleAnchor(x),
        46 Observations(x), 47 Law(x),
    }
}
