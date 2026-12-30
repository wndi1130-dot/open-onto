//! Fold ledger batches into derived state. Pure, deterministic, domain-agnostic.

use std::collections::{BTreeMap, BTreeSet};

use crate::model::*;

#[derive(Debug, thiserror::Error)]
pub enum ApplyError {
    #[error("unsupported ledger version {0}")]
    UnsupportedVersion(u16),
    #[error("invalid batch: {0}")]
    Invalid(String),
}

/// Apply a batch atomically-ish: version gate, then each event in order.
pub fn apply(state: &mut State, batch: &Batch) -> Result<(), ApplyError> {
    if batch.v > LEDGER_VERSION {
        return Err(ApplyError::UnsupportedVersion(batch.v));
    }
    for ev in &batch.events {
        check_event(ev)?;
        if batch.v < 5 && ev.requires_v5_encoding() {
            return Err(ApplyError::Invalid(
                "new record needs ledger version 5".into(),
            ));
        }
    }
    // Checked in full before the first event lands, so a bad block changes nothing.
    let observed = crate::observe::bind(state, batch)?;
    let facts = batch
        .events
        .iter()
        .filter(|e| !matches!(e, Event::Observations(_)));
    // Context-sensitive records are validated against a trial state so a
    // later invalid resolution cannot leave a partially applied batch.
    if batch.events.len() > 1
        && batch.events.iter().any(|e| {
            matches!(
                e,
                Event::Expect(_) | Event::Resolve(_) | Event::Episode(_) | Event::Law(_)
            )
        })
    {
        let mut trial = state.clone();
        for ev in facts {
            apply_event(&mut trial, batch.at, &batch.actor, ev)?;
        }
        *state = trial;
    } else {
        for ev in facts {
            apply_event(state, batch.at, &batch.actor, ev)?;
        }
    }
    state.observations.extend(observed);
    let account = batch.events.iter().find_map(|e| match e {
        Event::Observations(b) => b.ingest,
        _ => None,
    });
    if let Some(stats) = account {
        let sources = batch
            .events
            .iter()
            .filter_map(|e| match e {
                Event::Statement(st) => Some(st.evidence.iter().map(|ev| ev.source.clone())),
                _ => None,
            })
            .flatten()
            .collect();
        state.ingest.push((sources, stats));
    } else {
        for e in &batch.events {
            if let Event::LlmRun(run) = e
                && run.kind == RunKind::Extract
                && let Some(raw) = run.detail.get("ingest")
                && let Ok(stats) = serde_json::from_str::<IngestStats>(raw)
                && stats.balanced()
            {
                state
                    .ingest
                    .push((run.source.iter().cloned().collect(), stats));
            }
        }
    }
    Ok(())
}

pub fn check_event(ev: &Event) -> Result<(), ApplyError> {
    let invalid = |s: &str| Err(ApplyError::Invalid(s.to_owned()));
    match ev {
        Event::Queued { event, .. }
            if matches!(
                **event,
                Event::Expect(_) | Event::Resolve(_) | Event::Episode(_)
            ) =>
        {
            invalid("audit records require a direct batch")
        }
        Event::Queued { event, .. } if matches!(**event, Event::Observations(_)) => {
            invalid("an observation block cannot be queued")
        }
        Event::Observations(b) => {
            crate::observe::check_shape(b).map_err(|m| ApplyError::Invalid(m.to_owned()))
        }
        Event::Queued { event, .. } => check_event(event),
        Event::Expect(x)
            if x.id.0.trim().is_empty()
                || x.spec.trim().is_empty()
                || !(0.0..=1.0).contains(&x.p)
                || x.horizon.as_ref().is_some_and(|d| d.to_end_ts().is_none()) =>
        {
            invalid("invalid expectation")
        }
        Event::Episode(x) if x.id.0.trim().is_empty() || x.profile.trim().is_empty() => {
            invalid("invalid episode")
        }
        Event::Criterion(c)
            if !c.weight.is_finite()
                || c.weight < 0.
                || matches!(c.direction,Direction::AtLeast{limit}|Direction::AtMost{limit} if !limit.is_finite()) =>
        {
            invalid("invalid criterion")
        }
        Event::Cell(Cell {
            value: CellValue::Number { v },
            ..
        }) if !v.is_finite() => invalid("invalid number"),
        Event::Cell(Cell {
            value: CellValue::Measure { lo, hi, .. },
            ..
        })
        | Event::ItemField {
            value: FieldValue::Measure { lo, hi, .. },
            ..
        } if !lo.is_finite() || !hi.is_finite() || lo > hi => invalid("invalid interval"),
        Event::Forecast(f)
            if !(0.0..=1.0).contains(&f.p)
                || f.horizon.as_ref().is_some_and(|d| d.to_end_ts().is_none())
                || f.falsify_if.trim().is_empty() =>
        {
            invalid("invalid forecast probability, horizon or falsifier")
        }
        Event::Supersede(s)
            if s.new.as_ref() == Some(&s.old)
                || s.effective
                    .as_ref()
                    .is_some_and(|d| d.to_start_ts().is_none()) =>
        {
            invalid("invalid supersession")
        }
        Event::SourceMeta(m)
            if m.published
                .as_ref()
                .is_some_and(|d| d.to_start_ts().is_none()) =>
        {
            invalid("invalid publication date")
        }
        Event::HyperLink(h) => {
            if h.id.0.trim().is_empty() || h.members.len() > 16 || h.members.is_empty() {
                return invalid("invalid hyperlink members or id");
            }
            if h.guard
                .valid_from
                .as_ref()
                .is_some_and(|d| d.to_start_ts().is_none())
                || h.guard
                    .valid_to
                    .as_ref()
                    .is_some_and(|d| d.to_end_ts().is_none())
            {
                return invalid("invalid hyperlink guard date");
            }
            if let Some(dyn_) = &h.dynamics
                && (dyn_.lag.as_ref().is_some_and(|r| r.lo > r.hi)
                    || dyn_.adjustment.as_ref().is_some_and(|r| r.lo > r.hi))
            {
                return invalid("invalid hyperlink dynamics range");
            }
            let inputs: BTreeSet<&EntityId> = h
                .members
                .iter()
                .filter(|m| matches!(m.role, HyperRole::Cause | HyperRole::Agent))
                .map(|m| &m.entity)
                .collect();
            let effects: BTreeSet<&EntityId> = h
                .members
                .iter()
                .filter(|m| m.role == HyperRole::Effect)
                .map(|m| &m.entity)
                .collect();
            if matches!(h.family, LinkFamily::Causes | LinkFamily::DependsOn)
                && (effects.len() != 1 || inputs.is_empty())
            {
                return invalid("causal hyperlink requires exactly 1 effect and >=1 input");
            }
            if inputs.iter().any(|e| effects.contains(e)) {
                return invalid("entity cannot be both input and effect in hyperlink");
            }
            if h.polarity.is_some() && effects.is_empty() {
                return invalid("hyperlink polarity requires effect");
            }
            if let HyperCombinator::AtLeast { min_active } = h.combinator {
                let k = usize::from(min_active);
                if k < 2 || k >= inputs.len() {
                    return invalid("AtLeast min_active must satisfy 2 <= k < input_count");
                }
            }
            Ok(())
        }
        Event::Law(l) if !l.valid() => invalid("invalid printed equation"),
        Event::Measurement(m) => {
            if m.id.0.trim().is_empty()
                || m.metric.trim().is_empty()
                || !m.lo.is_finite()
                || !m.hi.is_finite()
                || m.lo > m.hi
            {
                return invalid("invalid measurement bounds or metric");
            }
            match &m.kind {
                QuantityKind::Stock { at }
                    if at.as_ref().is_some_and(|d| d.to_end_ts().is_none()) =>
                {
                    return invalid("invalid stock date");
                }
                QuantityKind::Flow { from, to }
                    if from.as_ref().is_some_and(|d| d.to_start_ts().is_none())
                        || to.as_ref().is_some_and(|d| d.to_end_ts().is_none()) =>
                {
                    return invalid("invalid flow dates");
                }
                QuantityKind::Intensive { per, at, .. }
                    if per.trim().is_empty()
                        || at.as_ref().is_some_and(|d| d.to_end_ts().is_none()) =>
                {
                    return invalid("invalid intensive measurement");
                }
                _ => {}
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

pub(crate) fn apply_event(
    state: &mut State,
    at: Ts,
    actor: &Actor,
    ev: &Event,
) -> Result<(), ApplyError> {
    crate::observe::forget(state, ev);
    match ev {
        Event::Source(s) => {
            state.sources.insert(s.id.clone(), s.clone());
        }
        Event::Statement(st) => {
            let id = st.id.clone();
            if let Some(laws) = state.laws.get_mut(&id) {
                laws.retain(|law| law.licensed_by(st));
            }
            for e in &st.evidence {
                state
                    .evidence_recorded_at
                    .entry((id.clone(), e.source.clone()))
                    .or_insert(at);
            }
            state.statements.insert(id.clone(), st.clone());
            // Preserve original author and recorded_at when updating an existing statement (e.g. adding support_sets).
            state
                .statement_actors
                .entry(id.clone())
                .or_insert_with(|| actor.clone());
            state.statement_recorded_at.entry(id).or_insert(at);
        }
        Event::Check(c) => {
            state.checks.entry(c.statement.clone()).or_default().push((
                actor.clone(),
                at,
                c.outcome,
            ));
        }
        Event::Retract { target, reason } => {
            state.retractions.entry(target.clone()).or_default().push((
                actor.clone(),
                at,
                reason.clone(),
            ));
        }
        Event::Entity(e) => {
            state.entities.insert(e.id.clone(), e.clone());
        }
        Event::Identity(i) => {
            state.identities.insert(i.id.clone(), i.clone());
        }
        Event::Link(l) => {
            state.link_recorded_at.entry(l.id.clone()).or_insert(at);
            state.links.insert(l.id.clone(), l.clone());
        }
        Event::InquiryOpen(q) => {
            state.inquiries.insert(q.id.clone(), q.clone());
        }
        Event::Attach {
            inquiry,
            statement,
            attached,
        } => {
            let set = state.inquiry_statements.entry(inquiry.clone()).or_default();
            if *attached {
                set.insert(statement.clone());
            } else {
                set.remove(statement);
            }
        }
        Event::Item(it) => {
            state.items.insert(it.id.clone(), it.clone());
            state
                .item_states
                .entry(it.id.clone())
                .or_insert(ItemState::Open);
        }
        Event::ItemState { item, state: st } => {
            state.item_states.insert(item.clone(), *st);
        }
        Event::Criterion(c) => {
            state.criteria.insert(c.item.clone(), c.clone());
        }
        Event::Cell(c) => {
            state
                .cell_recorded_at
                .insert((c.option.clone(), c.criterion.clone()), at);
            state
                .cells
                .insert((c.option.clone(), c.criterion.clone()), c.clone());
        }
        Event::Search(sr) => {
            state.searches.push((at, sr.clone()));
        }
        Event::Verdict(v) => {
            state.verdicts.push((at, actor.clone(), v.clone()));
        }
        Event::Prose(p) => {
            state
                .prose
                .insert((p.page.clone(), p.block.clone()), p.clone());
        }
        Event::HumanText(ht) => {
            state.human_texts.insert(ht.page.clone(), ht.clone());
        }
        Event::Queued {
            proposal,
            reason,
            event,
        } => {
            state.pending_queue.insert(
                proposal.clone(),
                QueuedProposal {
                    proposal: proposal.clone(),
                    reason: *reason,
                    event: (**event).clone(),
                    queued_at: at,
                    actor: actor.clone(),
                },
            );
        }
        Event::EvidenceAdd {
            statement,
            evidence,
        } => {
            if let Some(s) = state.statements.get_mut(statement)
                && !s.evidence.contains(evidence)
            {
                state
                    .evidence_recorded_at
                    .entry((statement.clone(), evidence.source.clone()))
                    .or_insert(at);
                s.evidence.push(evidence.clone());
            }
        }
        Event::SupportAdd {
            statement,
            premises,
        } => {
            if let Some(s) = state.statements.get_mut(statement)
                && !s.support_sets.contains(premises)
            {
                s.support_sets.push(premises.clone());
            }
        }
        Event::Mention { statement, entity } => {
            state.mentions.insert((statement.clone(), entity.clone()));
        }
        Event::Supersede(x) => {
            state
                .supersedes
                .entry(x.old.clone())
                .or_default()
                .push(SupersedeRec {
                    new: x.new.clone(),
                    effective: x.effective.clone(),
                    reason: x.reason.clone(),
                    at,
                    actor: actor.clone(),
                    withdrawn: x.withdrawn,
                })
        }
        Event::Conflict(x) => {
            state.conflicts.insert(
                ordered(&x.a, &x.b),
                ConflictRec {
                    kind: x.kind,
                    basis: x.basis.clone(),
                    at,
                    actor: actor.clone(),
                },
            );
        }
        Event::LinkAttr(x) => {
            state.link_attrs.insert(x.link.clone(), x.clone());
        }
        Event::SourceMeta(x) => {
            if x.via != "agent"
                && let Some(s) = state.sources.get_mut(&x.source)
            {
                s.published = x.published.clone();
            }
            state.source_meta.insert(x.source.clone(), x.clone());
        }
        Event::SourceLink(x) => {
            state.source_links.insert(ordered(&x.a, &x.b), x.clone());
        }
        Event::AttachSource {
            inquiry,
            source,
            attached,
        } => {
            let set = state.inquiry_sources.entry(inquiry.clone()).or_default();
            if *attached {
                set.insert(source.clone());
            } else {
                set.remove(source);
            }
        }
        Event::LensSnapshot { inquiry, lens } => {
            state.inquiry_lens.insert(inquiry.clone(), lens.clone());
        }
        Event::ItemField { item, key, value } => {
            state
                .item_fields
                .insert((item.clone(), key.clone()), value.clone());
        }
        Event::Formula(x) => {
            state
                .formulas
                .insert((x.target.clone(), x.option.clone()), x.clone());
        }
        Event::Receipt(x) => state.receipts.push((at, actor.clone(), x.clone())),
        Event::Forecast(x) => state.forecasts.push((at, actor.clone(), x.clone())),
        Event::Expect(x) => {
            if state.expects.contains_key(&x.id)
                || x.horizon
                    .as_ref()
                    .and_then(PartialDate::to_end_ts)
                    .is_some_and(|h| h <= at)
            {
                return Err(ApplyError::Invalid(
                    "duplicate expectation or elapsed horizon".into(),
                ));
            }
            state
                .expects
                .insert(x.id.clone(), (at, actor.clone(), x.clone()));
        }
        Event::Resolve(x) => {
            crate::episode::validate_resolution_replay(state, at, actor, x)
                .map_err(ApplyError::Invalid)?;
            state
                .resolutions
                .insert(x.expect.clone(), (at, actor.clone(), x.clone()));
        }
        Event::Episode(x) => {
            if state
                .episodes
                .iter()
                .any(|(_, _, previous)| previous.id == x.id)
            {
                return Err(ApplyError::Invalid("duplicate episode".into()));
            }
            state.episodes.push((at, actor.clone(), x.clone()));
        }
        Event::LlmRun(x) => state.llm_runs.push((at, actor.clone(), x.clone())),
        Event::Observations(_) => {
            return Err(ApplyError::Invalid(
                "an observation block only applies with its batch".into(),
            ));
        }
        Event::ProposalMeta(x) => {
            state.proposal_meta.insert(x.proposal.clone(), x.clone());
        }
        Event::FindingAck {
            finding,
            status,
            note,
        } => {
            state
                .finding_acks
                .insert(finding.clone(), (at, *status, note.clone()));
        }
        Event::ScenarioMerged(x) => state.scenario_merges.push((at, x.clone())),
        Event::Approval(x) => state.approvals.push((at, x.clone())),
        Event::VerifyStamp(x) => state.verify_stamps.push((at, x.clone())),
        Event::HyperLink(h) => {
            state.hyperlinks.insert(h.id.clone(), h.clone());
        }
        Event::Measurement(m) => {
            state.measurements.insert(m.id.clone(), m.clone());
        }
        Event::Law(law) => {
            if !state
                .statements
                .get(&law.statement)
                .is_some_and(|st| law.licensed_by(st))
            {
                return Err(ApplyError::Invalid(
                    "equation labels not in the cited statement".into(),
                ));
            }
            let laws = state.laws.entry(law.statement.clone()).or_default();
            if !laws.contains(law) {
                laws.push(law.clone());
            }
        }
        Event::Frame(f) => {
            state.frames.insert(f.statement.clone(), f.clone());
        }
        Event::ScaleAnchor(a) => {
            state.scales.insert(a.entity.clone(), a.level);
        }
        Event::Resolved { proposal, accepted } => {
            state.resolved_proposals.insert(proposal.clone(), *accepted);
            let queued = state.pending_queue.remove(proposal);
            if *accepted && let Some(q) = queued {
                apply_event(state, at, &q.actor, &q.event)?;
                if let Event::Statement(st) = &q.event
                    && let Some(i) = state
                        .proposal_meta
                        .get(proposal)
                        .and_then(|m| m.inquiry.as_ref())
                {
                    state
                        .inquiry_statements
                        .entry(i.clone())
                        .or_default()
                        .insert(st.id.clone());
                }
            }
        }
    }
    Ok(())
}

/// Deterministic union-find over `state.entities` + active `SameAs` identities.
pub fn canonical_entities(
    state: &State,
) -> (BTreeMap<EntityId, EntityId>, Vec<(EntityId, EntityId)>) {
    let ids: Vec<EntityId> = state.entities.keys().cloned().collect();
    let mut index: BTreeMap<EntityId, usize> = BTreeMap::new();
    for (i, id) in ids.iter().enumerate() {
        index.insert(id.clone(), i);
    }
    let mut parent: Vec<usize> = (0..ids.len()).collect();

    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }

    // Unordered pairs: last relation in IdentityId order wins.
    let mut pair_rel: BTreeMap<(EntityId, EntityId), IdentityRelation> = BTreeMap::new();
    for id in state.identities.values() {
        let (a, b) = if id.a <= id.b {
            (id.a.clone(), id.b.clone())
        } else {
            (id.b.clone(), id.a.clone())
        };
        pair_rel.insert((a, b), id.relation);
    }
    for ((a, b), rel) in &pair_rel {
        if *rel == IdentityRelation::SameAs
            && let (Some(&ia), Some(&ib)) = (index.get(a), index.get(b))
        {
            let ra = find(&mut parent, ia);
            let rb = find(&mut parent, ib);
            if ra != rb {
                // Always elect lexicographically smallest id as root.
                if ids[ra] <= ids[rb] {
                    parent[rb] = ra;
                } else {
                    parent[ra] = rb;
                }
            }
        }
    }

    let mut canon: BTreeMap<EntityId, EntityId> = BTreeMap::new();
    for (i, id) in ids.iter().enumerate() {
        let r = find(&mut parent, i);
        canon.insert(id.clone(), ids[r].clone());
    }

    let mut clashes: Vec<(EntityId, EntityId)> = Vec::new();
    for ((a, b), rel) in &pair_rel {
        if *rel == IdentityRelation::DistinctFrom
            && let (Some(ca), Some(cb)) = (canon.get(a), canon.get(b))
            && ca == cb
        {
            clashes.push((a.clone(), b.clone()));
        }
    }
    clashes.sort();
    clashes.dedup();
    (canon, clashes)
}

/// An id the extractor made up, `<prefix>_e<number>`, standing in for a name.
fn is_generated(name: &str) -> bool {
    name.starts_with("st_")
        && name
            .rsplit_once("_e")
            .is_some_and(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

impl State {
    /// A name a person can read: the label of the canonical entity, else the shortest name or
    /// alias of any entity merged with it. The id itself only when nobody named the entity.
    pub fn display_entity_name<'a>(&'a self, id: &'a EntityId) -> &'a str {
        let human = |e: &'a Entity, name: &'a str| {
            let name = name.trim();
            (!name.is_empty() && name != e.id.as_str() && !is_generated(name)).then_some(name)
        };
        let mut same = BTreeSet::from([id]);
        if !self.identities.is_empty() {
            // As in `canonical_entities`: the last relation of a pair wins.
            let mut relation = BTreeMap::new();
            for i in self.identities.values() {
                relation.insert(((&i.a).min(&i.b), (&i.a).max(&i.b)), i.relation);
            }
            relation.retain(|(a, b), r| {
                *r == IdentityRelation::SameAs
                    && self.entities.contains_key(*a)
                    && self.entities.contains_key(*b)
            });
            let mut open = vec![id];
            while let Some(at) = open.pop() {
                for (a, b) in relation.keys() {
                    let other = if *a == at {
                        *b
                    } else if *b == at {
                        *a
                    } else {
                        continue;
                    };
                    if same.insert(other) {
                        open.push(other);
                    }
                }
            }
        }
        let members: Vec<&Entity> = same.iter().filter_map(|x| self.entities.get(*x)).collect();
        if let Some(name) = members.first().and_then(|e| human(e, &e.name)) {
            return name;
        }
        let cleanest = |names: &mut dyn Iterator<Item = &'a str>| {
            names.min_by_key(|n| (n.chars().count(), *n))
        };
        cleanest(&mut members.iter().filter_map(|e| human(e, &e.name)))
            .or_else(|| {
                cleanest(
                    &mut members
                        .iter()
                        .flat_map(|e| e.aliases.iter().filter_map(|a| human(e, a))),
                )
            })
            .unwrap_or(id.as_str())
    }

    /// D2 Core bitemporal replay: materialize the exact state known at transaction
    /// time `known_at` and valid at world time `valid_at`.
    ///
    /// Invariants:
    /// - Strictly complete batches with `batch.at <= known_at` are replayed (zero future leakage).
    /// - Reordering or mutating batches after `known_at` produces a byte-identical state.
    /// - `Supersede` records are active at `(known_at, valid_at)` iff their effective
    ///   timestamp (`effective.to_start_ts()`, else `new.valid_from.to_start_ts()`, else `rec.at`)
    ///   is `<= valid_at`, with later `withdrawn: true` records for the same `(old, new)`
    ///   recorded at `<= known_at` restoring the superseded statement.
    /// - Statements (and their measurements) whose `valid_from` begins strictly after
    ///   `valid_at` are excluded from the `valid_at` snapshot.
    pub fn at(batches: &[Batch], known_at: Ts, valid_at: Ts) -> Result<Self, ApplyError> {
        let mut st = Self::default();
        for batch in batches {
            if batch.at <= known_at {
                apply(&mut st, batch)?;
            }
        }
        // Resolve supersessions active at `(known_at, valid_at)` per `(old, new)` pair:
        // retain an active supersession with `eff <= valid_at` iff no later `withdrawn: true`
        // record for the same `new` (effective at `None` or `<= valid_at`) cancels it,
        // dropping both cancelled records and orphaned withdrawals for future supersessions.
        let new_valid_starts: BTreeMap<StatementId, Ts> = st
            .statements
            .iter()
            .filter_map(|(id, stmt)| {
                stmt.valid_from
                    .as_ref()
                    .and_then(PartialDate::to_start_ts)
                    .map(|ts| (id.clone(), ts))
            })
            .collect();
        let rec_eff = |rec: &SupersedeRec| -> Ts {
            rec.effective
                .as_ref()
                .and_then(PartialDate::to_start_ts)
                .or_else(|| {
                    rec.new
                        .as_ref()
                        .and_then(|nid| new_valid_starts.get(nid).copied())
                })
                .unwrap_or(rec.at)
        };
        for history in st.supersedes.values_mut() {
            let mut active_by_new: BTreeMap<Option<StatementId>, SupersedeRec> = BTreeMap::new();
            for rec in history.iter() {
                if rec.withdrawn {
                    let applies = rec
                        .effective
                        .as_ref()
                        .and_then(PartialDate::to_start_ts)
                        .is_none_or(|eff| eff <= valid_at);
                    if applies {
                        active_by_new.remove(&rec.new);
                    }
                } else if rec_eff(rec) <= valid_at {
                    active_by_new.insert(rec.new.clone(), rec.clone());
                }
            }
            *history = active_by_new.into_values().collect();
        }
        st.supersedes.retain(|_, h| !h.is_empty());

        // Exclude statements (and measurements backed by them) whose validity starts after `valid_at`.
        let future_stmts: BTreeSet<StatementId> = st
            .statements
            .iter()
            .filter_map(|(id, stmt)| {
                stmt.valid_from
                    .as_ref()
                    .and_then(PartialDate::to_start_ts)
                    .filter(|&start| start > valid_at)
                    .map(|_| id.clone())
            })
            .collect();
        if !future_stmts.is_empty() {
            st.statements.retain(|id, _| !future_stmts.contains(id));
            st.measurements
                .retain(|_, m| !future_stmts.contains(&m.statement));
            st.links.retain(|_, l| !future_stmts.contains(&l.statement));
            st.hyperlinks
                .retain(|_, h| !future_stmts.contains(&h.statement));
            st.laws.retain(|id, _| !future_stmts.contains(id));
            st.frames.retain(|id, _| !future_stmts.contains(id));
            st.conflicts
                .retain(|(a, b), _| !future_stmts.contains(a) && !future_stmts.contains(b));
            st.supersedes.retain(|old, h| {
                if future_stmts.contains(old) {
                    return false;
                }
                h.retain(|r| r.new.as_ref().is_none_or(|n| !future_stmts.contains(n)));
                !h.is_empty()
            });
        }
        Ok(st)
    }
}

/// D2 Core temporal kind separating point-in-time stocks from integral flows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TemporalKind {
    StockPoint(Ts),
    FlowInterval { from: Ts, to: Ts },
}

/// Query window against which a measurement's temporal kind is checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TemporalQuery {
    Point(Ts),
    Interval { from: Ts, to: Ts },
}

/// Classify a measurement's grounded temporal support into `StockPoint` vs `FlowInterval`.
pub fn temporal_kind(m: &Measurement) -> Option<TemporalKind> {
    match &m.kind {
        QuantityKind::Stock { at } | QuantityKind::Intensive { at, .. } => {
            at.as_ref()?.to_end_ts().map(TemporalKind::StockPoint)
        }
        QuantityKind::Flow { from, to } => {
            let lo = from.as_ref()?.to_start_ts()?;
            let hi = to.as_ref()?.to_end_ts()?;
            (lo <= hi).then_some(TemporalKind::FlowInterval { from: lo, to: hi })
        }
    }
}

/// Enforce `StockPoint` vs `FlowInterval` temporal discipline:
/// - A `StockPoint(t)` answers point-as-of queries `Point(v)` iff `t <= v` and is never
///   treated as an interval flow integral.
/// - A `FlowInterval { from, to }` answers `Interval { from: q_from, to: q_to }` iff the
///   intervals match exactly, and explicitly refuses slicing across any proper sub-interval
///   or interior point without a licensed additive partition bridge.
pub fn check_temporal_query(m: &Measurement, query: TemporalQuery) -> Result<bool, &'static str> {
    let Some(kind) = temporal_kind(m) else {
        return Ok(false);
    };
    match (kind, query) {
        (TemporalKind::StockPoint(t), TemporalQuery::Point(v)) => Ok(t <= v),
        (TemporalKind::StockPoint(_), TemporalQuery::Interval { .. }) => {
            Err("stock point cannot be evaluated as a flow interval")
        }
        (TemporalKind::FlowInterval { from, to }, TemporalQuery::Point(v)) => {
            if v >= from && v <= to {
                Err("flow interval cannot be sliced to a point instant without a partition")
            } else {
                Ok(false)
            }
        }
        (
            TemporalKind::FlowInterval { from, to },
            TemporalQuery::Interval {
                from: q_from,
                to: q_to,
            },
        ) => {
            if q_from > q_to {
                return Err("invalid query interval");
            }
            if from == q_from && to == q_to {
                Ok(true)
            } else if q_from >= from && q_to <= to {
                Err(
                    "flow interval cannot be sliced across a proper sub-interval without a partition",
                )
            } else {
                Ok(false)
            }
        }
    }
}

fn source_ts(src: &Source, mode: TimeMode) -> Ts {
    match mode {
        TimeMode::Strict => src.retrieved_at,
        TimeMode::Loose => src
            .published
            .as_ref()
            .and_then(|d| d.to_end_ts())
            .unwrap_or(src.retrieved_at),
    }
}

fn is_model_non_reported(stmt: &Statement, state: &State) -> Option<Ts> {
    if stmt.basis == Basis::Reported {
        return None;
    }
    match state.statement_actors.get(&stmt.id) {
        Some(Actor::Model { .. }) => state.statement_recorded_at.get(&stmt.id).copied(),
        _ => None,
    }
}

fn direct_time(stmt: &Statement, state: &State, mode: TimeMode) -> Option<Ts> {
    let mut best: Option<Ts> = None;
    for ev in &stmt.evidence {
        if ev.stance != Stance::Supports {
            continue;
        }
        let Some(src) = state.sources.get(&ev.source) else {
            continue;
        };
        if !src.origin.can_be_evidence() {
            continue;
        }
        let t = source_ts(src, mode);
        best = Some(match best {
            Some(b) => b.min(t),
            None => t,
        });
    }
    let floor = is_model_non_reported(stmt, state);
    best.map(|t| match floor {
        Some(f) => t.max(f),
        None => t,
    })
}

fn ordered<T: Ord + Clone>(a: &T, b: &T) -> (T, T) {
    (a.min(b).clone(), a.max(b).clone())
}

pub fn latest_check(state: &State, id: &StatementId) -> Option<CheckOutcome> {
    let history = state.checks.get(id)?;
    history
        .iter()
        .rev()
        .find(|(a, _, _)| *a == Actor::Human)
        .or_else(|| history.last())
        .map(|(_, _, o)| *o)
}

pub fn superseded(state: &State, id: &StatementId) -> bool {
    state.supersedes.get(id).is_some_and(|history| {
        let mut seen = BTreeSet::new();
        history
            .iter()
            .rev()
            .any(|r| seen.insert(&r.new) && !r.withdrawn)
    })
}
pub fn inactive(state: &State, id: &StatementId) -> bool {
    retracted(state, id) || superseded(state, id)
}

fn challenge_flag(stmt: &Statement, state: &State) -> bool {
    if stmt.evidence.iter().any(|ev| {
        ev.stance == Stance::Challenges
            && state
                .sources
                .get(&ev.source)
                .is_some_and(|s| s.origin.can_be_evidence())
    }) {
        return true;
    }
    matches!(
        latest_check(state, &stmt.id),
        Some(CheckOutcome::NotEntailed)
    )
}

fn latest_check_not_entailed(state: &State, id: &StatementId) -> bool {
    matches!(latest_check(state, id), Some(CheckOutcome::NotEntailed))
}

fn retracted(state: &State, id: &StatementId) -> bool {
    state.retractions.get(id).is_some_and(|v| !v.is_empty())
}

fn compute_knowable(state: &State, mode: TimeMode) -> BTreeMap<StatementId, Option<Ts>> {
    let ids: Vec<StatementId> = state.statements.keys().cloned().collect();
    let mut know: BTreeMap<StatementId, Option<Ts>> = BTreeMap::new();
    for id in &ids {
        let stmt = &state.statements[id];
        know.insert(id.clone(), direct_time(stmt, state, mode));
    }
    loop {
        let mut changed = false;
        for id in &ids {
            let stmt = &state.statements[id];
            let floor = is_model_non_reported(stmt, state);
            let mut cur = know[id];
            for and_set in &stmt.support_sets {
                if and_set.is_empty() {
                    continue;
                }
                let mut set_ts: Option<Ts> = None;
                let mut ok = true;
                for dep in and_set {
                    if inactive(state, dep) || latest_check_not_entailed(state, dep) {
                        ok = false;
                        break;
                    }
                    match know.get(dep).copied().flatten() {
                        Some(t) => {
                            set_ts = Some(match set_ts {
                                Some(m) => m.max(t),
                                None => t,
                            });
                        }
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
                if !ok {
                    continue;
                }
                if let (Some(mut t), Some(f)) = (set_ts, floor) {
                    t = t.max(f);
                    set_ts = Some(t);
                }
                if let Some(t) = set_ts {
                    cur = Some(match cur {
                        Some(c) => c.min(t),
                        None => t,
                    });
                }
            }
            if cur != know[id] {
                know.insert(id.clone(), cur);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    know
}

pub fn derive(state: &State) -> BTreeMap<StatementId, Derived> {
    let mut contradictions = BTreeSet::new();
    for ((a, b), r) in &state.conflicts {
        if r.kind == ConflictKind::Contradicts
            && !inactive(state, a)
            && !inactive(state, b)
            && state.statements.contains_key(a)
            && state.statements.contains_key(b)
        {
            contradictions.extend([a, b]);
        }
    }
    let ks = compute_knowable(state, TimeMode::Strict);
    let kl = compute_knowable(state, TimeMode::Loose);
    let mut out: BTreeMap<StatementId, Derived> = BTreeMap::new();
    for (id, stmt) in &state.statements {
        let standing = if retracted(state, id) {
            Standing::Retracted
        } else if superseded(state, id) {
            Standing::Superseded
        } else {
            let has_direct = stmt.evidence.iter().any(|ev| {
                ev.stance == Stance::Supports
                    && state
                        .sources
                        .get(&ev.source)
                        .is_some_and(|s| s.origin.can_be_evidence())
            });
            let has_derived = stmt.support_sets.iter().any(|and_set| {
                !and_set.is_empty()
                    && and_set.iter().all(|d| {
                        !inactive(state, d)
                            && !latest_check_not_entailed(state, d)
                            && ks.get(d).copied().flatten().is_some()
                    })
            });
            let has_support = (has_direct || has_derived) && !latest_check_not_entailed(state, id);
            let has_challenge = challenge_flag(stmt, state) || contradictions.contains(id);
            match (has_support, has_challenge) {
                (true, false) => Standing::Supported,
                (true, true) | (false, true) => Standing::Contested,
                (false, false) => Standing::Unsupported,
            }
        };
        out.insert(
            id.clone(),
            Derived {
                standing,
                knowable_strict: ks.get(id).copied().flatten(),
                knowable_loose: kl.get(id).copied().flatten(),
            },
        );
    }
    out
}

/// Admission policy for a proposed event.
pub fn admit(
    state: &State,
    source_texts: &BTreeMap<SourceId, String>,
    actor: &Actor,
    event: Event,
) -> Admission {
    if matches!(&event, Event::Forecast(Forecast {p,..}) | Event::Expect(Expect {p,..}) if !(0.0..=1.0).contains(p))
    {
        return Admission::Reject(RejectCode::InvalidProbability);
    }
    if matches!(
        event,
        Event::Cell(Cell {
            value: CellValue::Measure { .. },
            ..
        })
    ) && check_event(&event).is_err()
    {
        return Admission::Reject(RejectCode::InvalidInterval);
    }
    if check_event(&event).is_err() {
        return Admission::Reject(RejectCode::InvalidNumber);
    }
    if let Event::Resolve(r) = &event {
        if !state.expects.contains_key(&r.expect) {
            return Admission::Reject(RejectCode::UnknownReference);
        }
        if state.resolutions.contains_key(&r.expect) {
            return Admission::Reject(RejectCode::OverridesHuman);
        }
        if !matches!(actor, Actor::Human) && !crate::episode::matches_candidate(state, r) {
            return Admission::Reject(RejectCode::NotEvidence);
        }
        return Admission::Accept(event);
    }
    match event {
        // Provenance comes from the extraction assembler, never from a proposal.
        Event::Observations(_) => Admission::Reject(RejectCode::NotEvidence),
        // Audit records describe a commitment or an observation, not a
        // statement of fact. They cannot be wrapped in a queued proposal.
        Event::Expect(_) | Event::Episode(_) => Admission::Accept(event),
        Event::EvidenceAdd {
            ref statement,
            ref evidence,
        } => {
            let Some(st) = state.statements.get(statement) else {
                return Admission::Reject(RejectCode::UnknownReference);
            };
            let mut test = st.clone();
            test.evidence = vec![evidence.clone()];
            test.support_sets.clear();
            match admit(state, source_texts, actor, Event::Statement(test)) {
                Admission::Accept(_) => Admission::Accept(event),
                Admission::Queue(r, _) => Admission::Queue(r, event),
                Admission::Reject(c) => Admission::Reject(c),
            }
        }
        Event::Check(ref c) if !matches!(actor, Actor::Human) => {
            if state
                .checks
                .get(&c.statement)
                .is_some_and(|h| h.iter().any(|(a, _, _)| *a == Actor::Human))
            {
                return Admission::Reject(RejectCode::OverridesHuman);
            }
            Admission::Queue(QueueReason::CheckFailed, event)
        }
        Event::Statement(stmt) => {
            for ev in &stmt.evidence {
                if !state.sources.contains_key(&ev.source) {
                    return Admission::Reject(RejectCode::SourceMissing);
                }
                if let Some(src) = state.sources.get(&ev.source)
                    && !src.origin.can_be_evidence()
                {
                    return Admission::Reject(RejectCode::NotEvidence);
                }
                let text = source_texts
                    .get(&ev.source)
                    .map(String::as_str)
                    .unwrap_or("");
                let start = ev.span.start as usize;
                let end = ev.span.end as usize;
                if ev.span.start > ev.span.end || end > text.len() {
                    return Admission::Reject(RejectCode::SpanOutOfRange);
                }
                if !text.is_char_boundary(start) || !text.is_char_boundary(end) {
                    return Admission::Reject(RejectCode::SpanOutOfRange);
                }
                if text[start..end] != ev.quote {
                    return Admission::Reject(RejectCode::QuoteMismatch);
                }
            }
            for and_set in &stmt.support_sets {
                for dep in and_set {
                    if !state.statements.contains_key(dep) {
                        return Admission::Reject(RejectCode::UnknownReference);
                    }
                }
            }
            if matches!(actor, Actor::Agent { .. } | Actor::Engine) {
                return Admission::Queue(QueueReason::AgentProposed, Event::Statement(stmt));
            }
            if stmt.basis != Basis::Reported && !matches!(actor, Actor::Human) {
                return Admission::Queue(QueueReason::NotReported, Event::Statement(stmt));
            }
            let challenges = stmt
                .evidence
                .iter()
                .any(|ev| ev.stance == Stance::Challenges);
            if challenges && !matches!(actor, Actor::Human) {
                return Admission::Queue(
                    QueueReason::ConflictsWithExisting,
                    Event::Statement(stmt),
                );
            }
            Admission::Accept(Event::Statement(stmt))
        }
        Event::Identity(id) => {
            if !state.entities.contains_key(&id.a) || !state.entities.contains_key(&id.b) {
                return Admission::Reject(RejectCode::UnknownReference);
            }
            if id.relation == IdentityRelation::SameAs {
                let before = canonical_entities(state).1.len();
                let mut trial = State {
                    entities: state.entities.clone(),
                    identities: state.identities.clone(),
                    ..State::default()
                };
                trial.identities.insert(id.id.clone(), id.clone());
                let after = canonical_entities(&trial).1.len();
                if after > before {
                    return Admission::Queue(QueueReason::IdentityClash, Event::Identity(id));
                }
            }
            if matches!(actor, Actor::Agent { .. } | Actor::Engine) {
                return Admission::Queue(QueueReason::AgentProposed, Event::Identity(id));
            }
            Admission::Accept(Event::Identity(id))
        }
        Event::Link(l) => {
            if !state.entities.contains_key(&l.src)
                || !state.entities.contains_key(&l.dst)
                || !state.statements.contains_key(&l.statement)
            {
                return Admission::Reject(RejectCode::UnknownReference);
            }
            if matches!(actor, Actor::Agent { .. } | Actor::Engine) {
                return Admission::Queue(QueueReason::AgentProposed, Event::Link(l));
            }
            Admission::Accept(Event::Link(l))
        }
        Event::Criterion(c) => {
            let bad_limit = match c.direction {
                Direction::HigherBetter | Direction::LowerBetter => false,
                Direction::AtLeast { limit } | Direction::AtMost { limit } => !limit.is_finite(),
            };
            if !c.weight.is_finite() || c.weight < 0.0 || bad_limit {
                return Admission::Reject(RejectCode::InvalidNumber);
            }
            if !state.items.contains_key(&c.item) {
                return Admission::Reject(RejectCode::UnknownReference);
            }
            if matches!(actor, Actor::Agent { .. } | Actor::Engine) {
                return Admission::Queue(QueueReason::AgentProposed, Event::Criterion(c));
            }
            Admission::Accept(Event::Criterion(c))
        }
        Event::Cell(c) => {
            if !state.items.contains_key(&c.option) || !state.items.contains_key(&c.criterion) {
                return Admission::Reject(RejectCode::UnknownReference);
            }
            if let Some(s) = &c.statement
                && !state.statements.contains_key(s)
            {
                return Admission::Reject(RejectCode::UnknownReference);
            }
            match &c.value {
                CellValue::Measure { .. }
                    if state.criteria.get(&c.criterion).is_some_and(|crit| {
                        crit.unit.is_some() && crate::score::numeric(&c.value, crit).is_none()
                    }) =>
                {
                    return Admission::Reject(RejectCode::UnitMismatch);
                }
                CellValue::Number { v } if !v.is_finite() => {
                    return Admission::Reject(RejectCode::InvalidNumber);
                }
                CellValue::Rating { v } if !(1..=5).contains(v) => {
                    return Admission::Reject(RejectCode::InvalidNumber);
                }
                _ => {}
            }
            if matches!(actor, Actor::Agent { .. } | Actor::Engine) {
                return Admission::Queue(QueueReason::AgentProposed, Event::Cell(c));
            }
            Admission::Accept(Event::Cell(c))
        }
        Event::Retract { target, reason } => {
            if !state.statements.contains_key(&target) {
                return Admission::Reject(RejectCode::UnknownReference);
            }
            if state.statement_actors.get(&target) == Some(&Actor::Human)
                && !matches!(actor, Actor::Human)
            {
                return Admission::Reject(RejectCode::OverridesHuman);
            }
            let ev = Event::Retract { target, reason };
            if matches!(actor, Actor::Agent { .. } | Actor::Engine) {
                return Admission::Queue(QueueReason::AgentProposed, ev);
            }
            Admission::Accept(ev)
        }
        Event::Resolved { .. } => {
            if !matches!(actor, Actor::Human) {
                return Admission::Reject(RejectCode::OverridesHuman);
            }
            Admission::Accept(event)
        }
        Event::HyperLink(h) => {
            if !state.statements.contains_key(&h.statement)
                || h.members
                    .iter()
                    .any(|m| !state.entities.contains_key(&m.entity))
                || h.refines
                    .as_ref()
                    .is_some_and(|id| !state.links.contains_key(id))
            {
                return Admission::Reject(RejectCode::UnknownReference);
            }
            if matches!(actor, Actor::Agent { .. } | Actor::Engine) {
                return Admission::Queue(QueueReason::AgentProposed, Event::HyperLink(h));
            }
            Admission::Accept(Event::HyperLink(h))
        }
        Event::Law(law) => {
            if !state
                .statements
                .get(&law.statement)
                .is_some_and(|st| law.licensed_by(st))
            {
                return Admission::Reject(RejectCode::NotEvidence);
            }
            if matches!(actor, Actor::Agent { .. } | Actor::Engine) {
                return Admission::Queue(QueueReason::AgentProposed, Event::Law(law));
            }
            Admission::Accept(Event::Law(law))
        }
        Event::Measurement(m) => {
            if !state.statements.contains_key(&m.statement)
                || !state.entities.contains_key(&m.entity)
                || matches!(&m.kind, QuantityKind::Intensive { weight: Some(w), .. } if !state.measurements.contains_key(w))
            {
                return Admission::Reject(RejectCode::UnknownReference);
            }
            if matches!(actor, Actor::Agent { .. } | Actor::Engine) {
                return Admission::Queue(QueueReason::AgentProposed, Event::Measurement(m));
            }
            Admission::Accept(Event::Measurement(m))
        }
        Event::Frame(f) => {
            if !state.statements.contains_key(&f.statement)
                || f.adjusted_for
                    .iter()
                    .any(|e| !state.entities.contains_key(e))
            {
                return Admission::Reject(RejectCode::UnknownReference);
            }
            if matches!(actor, Actor::Agent { .. } | Actor::Engine) {
                return Admission::Queue(QueueReason::AgentProposed, Event::Frame(f));
            }
            Admission::Accept(Event::Frame(f))
        }
        Event::ScaleAnchor(a) => {
            if !state.entities.contains_key(&a.entity) {
                return Admission::Reject(RejectCode::UnknownReference);
            }
            if matches!(actor, Actor::Agent { .. } | Actor::Engine) {
                return Admission::Queue(QueueReason::AgentProposed, Event::ScaleAnchor(a));
            }
            Admission::Accept(Event::ScaleAnchor(a))
        }
        other => {
            if matches!(actor, Actor::Agent { .. } | Actor::Engine)
                && !matches!(other, Event::Source(_) | Event::Search(_))
            {
                return Admission::Queue(QueueReason::AgentProposed, other);
            }
            Admission::Accept(other)
        }
    }
}

pub fn diff(
    before: &BTreeMap<StatementId, Derived>,
    after: &BTreeMap<StatementId, Derived>,
) -> Vec<Change> {
    let mut keys: BTreeSet<&StatementId> = BTreeSet::new();
    keys.extend(before.keys());
    keys.extend(after.keys());
    let mut out = Vec::new();
    for k in keys {
        let b = before.get(k);
        let a = after.get(k);
        let before_standing = b.map(|d| d.standing);
        let after_standing = a.map(|d| d.standing);
        if before_standing == after_standing {
            let knowable_changed = a.is_some() && b != a;
            if !knowable_changed {
                continue;
            }
            if let Some(ad) = a {
                out.push(Change {
                    statement: k.clone(),
                    before: before_standing,
                    after: ad.standing,
                    knowable_changed: true,
                });
            }
            continue;
        }
        let Some(ad) = a else { continue };
        let knowable_changed = match b {
            Some(bd) => {
                bd.knowable_strict != ad.knowable_strict || bd.knowable_loose != ad.knowable_loose
            }
            None => ad.knowable_strict.is_some() || ad.knowable_loose.is_some(),
        };
        out.push(Change {
            statement: k.clone(),
            before: before_standing,
            after: ad.standing,
            knowable_changed,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Entity, Evidence, Origin, PartialDate, ProposalId, Span};
    use std::collections::BTreeMap;

    fn batch(at: Ts, actor: Actor, events: Vec<Event>) -> Batch {
        Batch {
            v: LEDGER_VERSION,
            id: crate::model::BatchId("b".into()),
            at,
            actor,
            events,
        }
    }

    fn src(id: &str, origin: Origin, retrieved: i64, pubd: Option<&str>) -> Source {
        Source {
            id: SourceId(id.into()),
            origin,
            uri: "u".into(),
            title: "t".into(),
            published: pubd.map(|d| PartialDate(d.into())),
            retrieved_at: Ts(retrieved),
            raw_sha256: "r".into(),
            text_sha256: "t".into(),
            extractor: "e".into(),
            supersedes: None,
        }
    }

    fn stmt(id: &str, basis: Basis, support: Vec<Vec<StatementId>>) -> Statement {
        Statement {
            id: StatementId(id.into()),
            basis,
            modality: crate::model::Modality::Asserted,
            text: id.into(),
            speaker: None,
            qualifiers: BTreeMap::new(),
            valid_from: None,
            valid_to: None,
            evidence: Vec::new(),
            support_sets: support,
        }
    }

    fn evidence(sid: &str, quote: &str) -> Evidence {
        Evidence {
            source: SourceId(sid.into()),
            span: Span {
                start: 0,
                end: quote.len() as u32,
            },
            quote: quote.into(),
            stance: Stance::Supports,
        }
    }

    #[test]
    fn version_gate() {
        let mut st = State::default();
        let mut b = batch(Ts(1), Actor::Human, vec![]);
        b.v = LEDGER_VERSION + 1;
        assert!(matches!(
            apply(&mut st, &b),
            Err(ApplyError::UnsupportedVersion(_))
        ));
    }

    #[test]
    fn and_semantics_take_max() {
        let mut st = State::default();
        let mut s1 = stmt("a", Basis::Reported, vec![]);
        s1.evidence = vec![evidence("s1", "q")];
        let mut s2 = stmt("b", Basis::Reported, vec![]);
        s2.evidence = vec![evidence("s2", "q")];
        let s3 = stmt(
            "c",
            Basis::Reported,
            vec![vec![StatementId("a".into()), StatementId("b".into())]],
        );
        apply(
            &mut st,
            &batch(
                Ts(1),
                Actor::Human,
                vec![
                    Event::Source(src("s1", Origin::Web, 100, None)),
                    Event::Source(src("s2", Origin::Web, 300, None)),
                    Event::Statement(s1),
                    Event::Statement(s2),
                    Event::Statement(s3),
                ],
            ),
        )
        .expect("apply");
        let d = derive(&st);
        assert_eq!(d[&StatementId("c".into())].knowable_strict, Some(Ts(300)));
    }

    #[test]
    fn or_semantics_take_min() {
        let mut st = State::default();
        let mut s1 = stmt("a", Basis::Reported, vec![]);
        s1.evidence = vec![evidence("s1", "q")];
        let mut s2 = stmt("b", Basis::Reported, vec![]);
        s2.evidence = vec![evidence("s2", "q")];
        let s3 = stmt(
            "c",
            Basis::Reported,
            vec![vec![StatementId("a".into())], vec![StatementId("b".into())]],
        );
        apply(
            &mut st,
            &batch(
                Ts(1),
                Actor::Human,
                vec![
                    Event::Source(src("s1", Origin::Web, 100, None)),
                    Event::Source(src("s2", Origin::Web, 300, None)),
                    Event::Statement(s1),
                    Event::Statement(s2),
                    Event::Statement(s3),
                ],
            ),
        )
        .expect("apply");
        let d = derive(&st);
        assert_eq!(d[&StatementId("c".into())].knowable_strict, Some(Ts(100)));
    }

    #[test]
    fn cycle_stays_none() {
        let mut st = State::default();
        let a = stmt("a", Basis::Reported, vec![vec![StatementId("b".into())]]);
        let b = stmt("b", Basis::Reported, vec![vec![StatementId("a".into())]]);
        apply(
            &mut st,
            &batch(
                Ts(1),
                Actor::Human,
                vec![Event::Statement(a), Event::Statement(b)],
            ),
        )
        .expect("apply");
        let d = derive(&st);
        assert_eq!(d[&StatementId("a".into())].knowable_strict, None);
        assert_eq!(d[&StatementId("b".into())].knowable_strict, None);
    }

    #[test]
    fn agent_self_certification_blocked() {
        let mut st = State::default();
        let mut s = stmt("a", Basis::Inference, vec![]);
        s.evidence = vec![evidence("s1", "q")];
        apply(
            &mut st,
            &batch(
                Ts(1),
                Actor::Human,
                vec![Event::Source(src("s1", Origin::Web, 100, None))],
            ),
        )
        .expect("apply");
        let agent = Actor::Model { id: "m".into() };
        let mut texts = BTreeMap::new();
        texts.insert(SourceId("s1".into()), "q".into());
        match admit(&st, &texts, &agent, Event::Statement(s)) {
            Admission::Queue(QueueReason::NotReported, _) => {}
            other => panic!("unexpected: {other:?}"),
        }
        // Origin::AgentText must NEVER be accepted as evidence even with valid span.
        apply(
            &mut st,
            &batch(
                Ts(2),
                Actor::Agent { name: "bot".into() },
                vec![Event::Source(src("s_agent", Origin::AgentText, 100, None))],
            ),
        )
        .expect("apply agent source");
        texts.insert(SourceId("s_agent".into()), "agent note".into());
        let mut self_cert = stmt("b", Basis::Reported, vec![]);
        self_cert.evidence = vec![evidence("s_agent", "agent note")];
        assert_eq!(
            admit(&st, &texts, &Actor::Human, Event::Statement(self_cert)),
            Admission::Reject(RejectCode::NotEvidence)
        );
    }

    #[test]
    fn identity_clash_union_find() {
        let mut st = State::default();
        let ent = |n: &str| Entity {
            id: EntityId(n.into()),
            name: n.into(),
            kind: "k".into(),
            context: None,
            aliases: vec![],
            external_ids: BTreeMap::new(),
        };
        apply(
            &mut st,
            &batch(
                Ts(1),
                Actor::Human,
                vec![
                    Event::Entity(ent("a")),
                    Event::Entity(ent("b")),
                    Event::Entity(ent("c")),
                ],
            ),
        )
        .expect("apply");
        let same = |id: &str, x: &str, y: &str| crate::model::Identity {
            id: crate::model::IdentityId(id.into()),
            a: EntityId(x.into()),
            b: EntityId(y.into()),
            relation: IdentityRelation::SameAs,
            basis: "b".into(),
        };
        let mut st2 = st.clone();
        apply(
            &mut st2,
            &batch(
                Ts(2),
                Actor::Human,
                vec![
                    crate::model::Event::Identity(same("i1", "a", "b")),
                    crate::model::Event::Identity(same("i2", "b", "c")),
                ],
            ),
        )
        .expect("apply");
        let distinct = crate::model::Identity {
            id: crate::model::IdentityId("i3".into()),
            a: EntityId("a".into()),
            b: EntityId("c".into()),
            relation: IdentityRelation::DistinctFrom,
            basis: "b".into(),
        };
        let mut st3 = st2.clone();
        apply(
            &mut st3,
            &batch(
                Ts(3),
                Actor::Human,
                vec![crate::model::Event::Identity(distinct)],
            ),
        )
        .expect("apply");
        let (_, clashes) = canonical_entities(&st3);
        assert_eq!(clashes, vec![(EntityId("a".into()), EntityId("c".into()))]);
    }

    #[test]
    fn human_override_rejected() {
        let mut st = State::default();
        let s = stmt("a", Basis::Reported, vec![]);
        apply(
            &mut st,
            &batch(Ts(1), Actor::Human, vec![Event::Statement(s)]),
        )
        .expect("apply");
        let agent = Actor::Agent { name: "g".into() };
        let out = admit(
            &st,
            &BTreeMap::new(),
            &agent,
            Event::Retract {
                target: StatementId("a".into()),
                reason: "r".into(),
            },
        );
        assert!(matches!(out, Admission::Reject(RejectCode::OverridesHuman)));
    }

    #[test]
    fn retraction_marks_standing() {
        let mut st = State::default();
        let mut s = stmt("a", Basis::Reported, vec![]);
        s.evidence = vec![evidence("s1", "q")];
        apply(
            &mut st,
            &batch(
                Ts(1),
                Actor::Human,
                vec![
                    Event::Source(src("s1", Origin::Web, 100, None)),
                    Event::Statement(s),
                ],
            ),
        )
        .expect("apply");
        let before = derive(&st);
        apply(
            &mut st,
            &batch(
                Ts(2),
                Actor::Human,
                vec![Event::Retract {
                    target: StatementId("a".into()),
                    reason: "r".into(),
                }],
            ),
        )
        .expect("apply");
        let after = derive(&st);
        assert_eq!(
            after[&StatementId("a".into())].standing,
            Standing::Retracted
        );
        let ch = diff(&before, &after);
        assert_eq!(ch.len(), 1);
    }

    #[test]
    fn queue_resolved_replays_event() {
        let mut st = State::default();
        let s = stmt("a", Basis::Reported, vec![]);
        let p = ProposalId("p".into());
        apply(
            &mut st,
            &batch(
                Ts(1),
                Actor::Human,
                vec![Event::Queued {
                    proposal: p.clone(),
                    reason: QueueReason::AgentProposed,
                    event: Box::new(Event::Statement(s)),
                }],
            ),
        )
        .expect("apply");
        assert!(st.pending_queue.contains_key(&p));
        apply(
            &mut st,
            &batch(
                Ts(2),
                Actor::Human,
                vec![Event::Resolved {
                    proposal: p.clone(),
                    accepted: true,
                }],
            ),
        )
        .expect("apply");
        assert!(st.statements.contains_key(&StatementId("a".into())));
        assert!(!st.pending_queue.contains_key(&p));
    }

    #[test]
    fn agent_cannot_emit_resolved_to_bypass_queue() {
        let st = State::default();
        let agent = Actor::Agent { name: "bot".into() };
        let res = admit(
            &st,
            &BTreeMap::new(),
            &agent,
            Event::Resolved {
                proposal: ProposalId("p1".into()),
                accepted: true,
            },
        );
        assert_eq!(res, Admission::Reject(RejectCode::OverridesHuman));
    }
}
