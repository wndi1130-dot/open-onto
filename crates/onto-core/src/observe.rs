//! Observer provenance: which model read which span (`Event::Observations`, ledger v4).
//!
//! A block is only meaningful inside the batch it was written with, so it is checked against
//! that batch before anything is applied. A wrong index would credit a fact to an observer that
//! never stated it, and every later fusion would inherit the mistake.
use crate::{model::*, state::ApplyError};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_ROWS: usize = 4096;
pub const MAX_PARTS: usize = 64;

/// The statement an extracted fact belongs to. A link attribute belongs to its link's statement.
fn owner<'a>(ev: &'a Event, links: &BTreeMap<&LinkId, &'a StatementId>) -> Option<&'a StatementId> {
    match ev {
        Event::Law(l) => Some(&l.statement),
        Event::Measurement(m) => Some(&m.statement),
        Event::HyperLink(h) => Some(&h.statement),
        Event::Frame(f) => Some(&f.statement),
        Event::Link(l) => Some(&l.statement),
        Event::LinkAttr(a) => links.get(&a.link).copied(),
        _ => None,
    }
}

fn links(events: &[Event]) -> BTreeMap<&LinkId, &StatementId> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::Link(l) => Some((&l.id, &l.statement)),
            _ => None,
        })
        .collect()
}

/// The single supporting quote of an extracted statement.
fn cited(st: &Statement) -> Option<&Evidence> {
    let mut found = st.evidence.iter().filter(|e| e.stance == Stance::Supports);
    let first = found.next()?;
    found.next().is_none().then_some(first)
}

/// Shape rules that need no batch.
pub(crate) fn check_shape(b: &ObservationBlock) -> Result<(), &'static str> {
    if b.ingest.is_some_and(|stats| !stats.balanced()) {
        return Err("unbalanced measurement ingest account");
    }
    if b.observer_id.trim().is_empty() || b.model_family.trim().is_empty() {
        return Err("observation block needs an observer and a model family");
    }
    let rows: usize = b.spans.iter().map(|s| s.rows.len()).sum();
    if rows == 0 || rows > MAX_ROWS || b.spans.iter().any(|s| s.rows.is_empty()) {
        return Err("observation block needs 1 to 4096 rows and no empty span");
    }
    if !b.spans.iter().all(|s| is_digest(&s.span_hash)) {
        return Err("observation span hash is not a SHA-256 digest");
    }
    let ascending = |p: &[u32]| p.windows(2).all(|w| w[0] < w[1]);
    if !b
        .spans
        .iter()
        .flat_map(|s| &s.rows)
        .all(|r| r.1.len() <= MAX_PARTS && ascending(&r.1))
    {
        return Err("observation parts must be ascending and at most 64");
    }
    Ok(())
}

/// Assemble the block for `events`. `runs` maps each statement to the position of the successful
/// run that produced it. `None` when nothing can be attributed, or when the ledger would refuse
/// the block: the facts are worth keeping without it, and a missing block says less than a
/// guessed one.
pub fn assemble(
    before: &State,
    model: &str,
    events: &[Event],
    runs: &BTreeMap<StatementId, usize>,
) -> Option<ObservationBlock> {
    let links = links(events);
    let mut parts = BTreeMap::<&StatementId, Vec<u32>>::new();
    for (i, ev) in events.iter().enumerate() {
        if let Some(st) = owner(ev, &links) {
            parts.entry(st).or_default().push(u32::try_from(i).ok()?);
        }
    }
    let mut spans = BTreeMap::<(u32, String), Vec<RowRef>>::new();
    for (i, ev) in events.iter().enumerate() {
        let Event::Statement(st) = ev else { continue };
        let evidence = cited(st)?;
        let text = &source(before, events, &evidence.source)?.text_sha256;
        let run = u32::try_from(*runs.get(&st.id)?).ok()?;
        spans
            .entry((run, span_hash(text, evidence.span)?))
            .or_default()
            .push(RowRef(
                u32::try_from(i).ok()?,
                parts.remove(&st.id).unwrap_or_default(),
            ));
    }
    let block = ObservationBlock {
        ingest: None,
        observer_id: model.to_owned(),
        model_family: model_family(model),
        spans: spans
            .into_iter()
            .map(|((run, span_hash), rows)| ObservedSpan {
                run,
                span_hash,
                rows,
            })
            .collect(),
    };
    let mut events = events.to_vec();
    events.push(Event::Observations(block.clone()));
    let trial = Batch {
        v: LEDGER_VERSION,
        id: BatchId(String::new()),
        at: Ts(0),
        actor: Actor::Model { id: model.into() },
        events,
    };
    bind(before, &trial).ok().map(|_| block)
}

fn source<'a>(before: &'a State, events: &'a [Event], id: &SourceId) -> Option<&'a Source> {
    events
        .iter()
        .find_map(|e| match e {
            Event::Source(s) if &s.id == id => Some(s),
            _ => None,
        })
        .or_else(|| before.sources.get(id))
}

/// Resolve a batch's block into index entries, or refuse the whole batch.
pub(crate) fn bind(
    before: &State,
    batch: &Batch,
) -> Result<BTreeMap<StatementId, Observation>, ApplyError> {
    let invalid = |m: &str| ApplyError::Invalid(format!("observation block: {m}"));
    let mut blocks = batch
        .events
        .iter()
        .enumerate()
        .filter_map(|(i, e)| match e {
            Event::Observations(b) => Some((i, b)),
            _ => None,
        });
    let Some((at, block)) = blocks.next() else {
        return Ok(BTreeMap::new());
    };
    if batch.v < 4 {
        return Err(invalid("needs ledger version 4"));
    }
    if blocks.next().is_some() || at + 1 != batch.events.len() {
        return Err(invalid("must be the single last event of its batch"));
    }
    if !matches!(&batch.actor, Actor::Model { id } if *id == block.observer_id) {
        return Err(invalid("observer is not the model that wrote the batch"));
    }
    check_shape(block).map_err(invalid)?;
    if block.ingest.is_some_and(|stats| {
        stats.stored_m
            != batch
                .events
                .iter()
                .filter(|e| matches!(e, Event::Measurement(_)))
                .count()
    }) {
        return Err(invalid("stored measurement count differs from the batch"));
    }
    let links = links(&batch.events);
    let event = |i: u32| {
        batch
            .events
            .get(i as usize)
            .ok_or_else(|| invalid("index outside the batch"))
    };
    let mut out = BTreeMap::new();
    let mut used = BTreeSet::new();
    for span in &block.spans {
        let Event::LlmRun(run) = event(span.run)? else {
            return Err(invalid("run index is not a model run"));
        };
        if run.kind != RunKind::Extract
            || run.status != RunStatus::Ok
            || run.model != block.observer_id
        {
            return Err(invalid(
                "run is not a successful extraction by this observer",
            ));
        }
        for RowRef(statement, parts) in &span.rows {
            let Event::Statement(st) = event(*statement)? else {
                return Err(invalid("row does not start at a statement"));
            };
            let evidence =
                cited(st).ok_or_else(|| invalid("statement needs exactly one supporting quote"))?;
            if run.source.as_ref() != Some(&evidence.source) {
                return Err(invalid("statement quotes a source its run did not read"));
            }
            let hash = source(before, &batch.events, &evidence.source)
                .and_then(|s| span_hash(&s.text_sha256, evidence.span));
            if hash.as_ref() != Some(&span.span_hash) {
                return Err(invalid("span hash does not match the quoted span"));
            }
            let mut measurements = Vec::new();
            for p in parts {
                let part = event(*p)?;
                if owner(part, &links) != Some(&st.id) || !used.insert(*p) {
                    return Err(invalid("part belongs to another statement"));
                }
                if let Event::Measurement(m) = part {
                    measurements.push(m.id.clone());
                }
            }
            let entry = Observation {
                observer_id: block.observer_id.clone(),
                model_family: block.model_family.clone(),
                source: evidence.source.clone(),
                span: evidence.span,
                span_hash: span.span_hash.clone(),
                measurements,
                batch: batch.id.clone(),
            };
            if before.observations.contains_key(&st.id)
                || out.insert(st.id.clone(), entry).is_some()
            {
                return Err(invalid("statement is already bound"));
            }
        }
    }
    let complete = batch.events.iter().enumerate().all(|(i, e)| match e {
        Event::Statement(st) => out.contains_key(&st.id),
        other => owner(other, &links).is_none_or(|st| {
            !out.contains_key(st) || u32::try_from(i).is_ok_and(|i| used.contains(&i))
        }),
    });
    if !complete {
        return Err(invalid("an accepted fact is not covered"));
    }
    Ok(out)
}

/// A fact rewritten later is no longer what the observer said.
pub(crate) fn forget(state: &mut State, ev: &Event) {
    match ev {
        Event::Statement(st) => {
            state.observations.remove(&st.id);
        }
        Event::Measurement(m)
            if state
                .observations
                .get(&m.statement)
                .is_some_and(|o| o.measurements.contains(&m.id)) =>
        {
            state.observations.remove(&m.statement);
        }
        _ => {}
    }
}
