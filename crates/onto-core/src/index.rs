//! Rebuildable projection. All changes, including the offset, share one transaction.
use crate::model::*;
use crate::state::{apply_event, check_event};
use crate::store::{Store, StoreError, entity_text};
use crate::text::{index_text, sentences};
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::BTreeSet;

pub(crate) const SCHEMA: &str = "7";
pub(crate) fn reset(c: &Connection) -> Result<(), StoreError> {
    c.execute_batch("
    DROP TABLE IF EXISTS fts_fts; DROP TABLE IF EXISTS fts_docs; DROP TABLE IF EXISTS entity_links;
    DROP TABLE IF EXISTS hyper_member; DROP TABLE IF EXISTS inquiry_ids; DROP TABLE IF EXISTS lens_hints;
    DROP TABLE IF EXISTS fact; DROP TABLE IF EXISTS cites; DROP TABLE IF EXISTS dead;
    DROP TABLE IF EXISTS passage; DROP TABLE IF EXISTS source_info;
    DROP TABLE IF EXISTS pending; DROP TABLE IF EXISTS meta;
    CREATE TABLE meta(k TEXT PRIMARY KEY,v TEXT NOT NULL) WITHOUT ROWID;
    CREATE TABLE fts_docs(id INTEGER PRIMARY KEY,kind TEXT NOT NULL,ref_id TEXT NOT NULL,
        source_id TEXT, title TEXT NOT NULL,search_tokens TEXT NOT NULL,start INTEGER,end INTEGER,
        UNIQUE(kind,ref_id));
    CREATE INDEX source_docs ON fts_docs(source_id,start,end);
    CREATE TABLE source_info(id TEXT PRIMARY KEY, origin TEXT NOT NULL) WITHOUT ROWID;
    CREATE VIRTUAL TABLE fts_fts USING fts5(search_tokens,title,content='fts_docs',content_rowid='id',tokenize='unicode61');
    CREATE TRIGGER doc_insert AFTER INSERT ON fts_docs BEGIN
        INSERT INTO fts_fts(rowid,search_tokens,title) VALUES(new.id,new.search_tokens,new.title);
    END;
    CREATE TRIGGER doc_delete AFTER DELETE ON fts_docs BEGIN
        INSERT INTO fts_fts(fts_fts,rowid,search_tokens,title) VALUES('delete',old.id,old.search_tokens,old.title);
    END;
    CREATE TRIGGER doc_update AFTER UPDATE ON fts_docs BEGIN
        INSERT INTO fts_fts(fts_fts,rowid,search_tokens,title) VALUES('delete',old.id,old.search_tokens,old.title);
        INSERT INTO fts_fts(rowid,search_tokens,title) VALUES(new.id,new.search_tokens,new.title);
    END;
    CREATE TABLE entity_links(id TEXT PRIMARY KEY,src TEXT,dst TEXT,stmt_id TEXT,body TEXT) WITHOUT ROWID;
    CREATE INDEX link_src ON entity_links(src); CREATE INDEX link_dst ON entity_links(dst);
    CREATE INDEX link_stmt ON entity_links(stmt_id);
    CREATE TABLE hyper_member(hid TEXT NOT NULL,stmt TEXT NOT NULL,entity TEXT NOT NULL,role TEXT NOT NULL,
        PRIMARY KEY(hid,entity,role)) WITHOUT ROWID;
    CREATE INDEX hm_entity ON hyper_member(entity,hid);
    CREATE INDEX hm_stmt ON hyper_member(stmt,hid);
    CREATE TABLE inquiry_ids(id TEXT PRIMARY KEY) WITHOUT ROWID;
    CREATE TABLE lens_hints(id TEXT PRIMARY KEY, hint TEXT NOT NULL) WITHOUT ROWID;
    CREATE TABLE cites(stmt TEXT,src TEXT,start INTEGER,end INTEGER,PRIMARY KEY(stmt,src,start,end)) WITHOUT ROWID;
    CREATE INDEX cite_src ON cites(src,start,end);
    CREATE TABLE passage(stmt TEXT, sentence TEXT, PRIMARY KEY(stmt,sentence)) WITHOUT ROWID;
    CREATE INDEX passage_sentence ON passage(sentence,stmt);
    CREATE TABLE fact(seq INTEGER PRIMARY KEY,kind TEXT,ref TEXT,at INTEGER,actor TEXT,body TEXT);
    CREATE INDEX fact_id ON fact(kind,ref,seq);
    CREATE UNIQUE INDEX episode_id ON fact(ref) WHERE kind='episode';
    CREATE TABLE dead(stmt TEXT,reason TEXT,PRIMARY KEY(stmt,reason)) WITHOUT ROWID;
    CREATE TABLE pending(id TEXT PRIMARY KEY,actor TEXT,body TEXT,at INTEGER,reason TEXT) WITHOUT ROWID;")?;
    Ok(())
}

fn doc(
    c: &Connection,
    kind: &str,
    id: &str,
    source: Option<&str>,
    title: &str,
    tokens: &str,
    span: Option<Span>,
) -> Result<(), StoreError> {
    c.prepare_cached(
        "INSERT INTO fts_docs(kind,ref_id,source_id,title,search_tokens,start,end)
        VALUES(?,?,?,?,?,?,?) ON CONFLICT(kind,ref_id) DO UPDATE SET
        source_id=excluded.source_id,title=excluded.title,search_tokens=excluded.search_tokens,
        start=excluded.start,end=excluded.end",
    )?
    .execute(params![
        kind,
        id,
        source,
        title,
        tokens,
        span.map(|s| s.start),
        span.map(|s| s.end)
    ])?;
    Ok(())
}

fn cite(c: &Connection, id: &StatementId, e: &Evidence) -> Result<(), StoreError> {
    c.prepare_cached("INSERT OR IGNORE INTO cites VALUES(?,?,?,?)")?
        .execute(params![id.0, e.source.0, e.span.start, e.span.end])?;
    connect_span(c, id.as_str(), e.source.as_str(), e.span)
}

// Keep overlap joins off the read path. Only the last sentence starting
// before the quote and subsequent sentences can overlap its half-open range.
fn connect_span(c: &Connection, id: &str, src: &str, span: Span) -> Result<(), StoreError> {
    c.prepare_cached("INSERT OR IGNORE INTO passage
        SELECT ?1,ref_id FROM fts_docs WHERE source_id=?2 AND kind='sentence'
          AND start >= coalesce((SELECT max(start) FROM fts_docs WHERE source_id=?2 AND start<=?3),0)
          AND start<?4 AND end>?3")?.execute(params![id,src,span.start,span.end])?;
    Ok(())
}

pub(crate) fn project(store: &Store, c: &Connection, b: &Batch) -> Result<(), StoreError> {
    if b.v > LEDGER_VERSION {
        return Err(crate::state::ApplyError::UnsupportedVersion(b.v).into());
    }
    let actor = serde_json::to_string(&b.actor)?;
    for e in &b.events {
        check_event(e)?;
        project_event(store, c, e, b.at, &actor)?;
    }
    Ok(())
}

fn project_event(
    store: &Store,
    c: &Connection,
    e: &Event,
    at: Ts,
    actor: &str,
) -> Result<(), StoreError> {
    let (kind, id) = match e {
        Event::Statement(s) => {
            doc(
                c,
                "statement",
                &s.id.0,
                s.evidence.first().map(|ev| ev.source.as_str()),
                &s.text,
                &index_text(&s.text),
                None,
            )?;
            c.prepare_cached("DELETE FROM passage WHERE stmt=?")?
                .execute([&s.id.0])?;
            c.prepare_cached("DELETE FROM cites WHERE stmt=?")?
                .execute([&s.id.0])?;
            for ev in &s.evidence {
                cite(c, &s.id, ev)?
            }
            ("s", s.id.as_str())
        }
        Event::EvidenceAdd {
            statement,
            evidence,
        } => {
            if c.prepare_cached("SELECT 1 FROM fts_docs WHERE kind='statement' AND ref_id=?")?
                .exists([&statement.0])?
            {
                c.prepare_cached("UPDATE fts_docs SET source_id=? WHERE kind='statement' AND ref_id=? AND source_id IS NULL")?
                    .execute(params![evidence.source.0,statement.0])?;
                cite(c, statement, evidence)?
            }
            ("s", statement.as_str())
        }
        Event::SupportAdd { statement, .. } => ("s", statement.as_str()),
        Event::Check(x) => ("s", x.statement.as_str()),
        Event::Retract { target, .. } => {
            c.prepare_cached("INSERT OR IGNORE INTO dead VALUES(?,'retract')")?
                .execute([&target.0])?;
            ("s", target.as_str())
        }
        Event::Supersede(x) => {
            let key = serde_json::to_string(&x.new)?;
            let sql = if x.withdrawn {
                "DELETE FROM dead WHERE stmt=? AND reason=?"
            } else {
                "INSERT OR IGNORE INTO dead VALUES(?,?)"
            };
            c.prepare_cached(sql)?.execute(params![x.old.0, key])?;
            ("s", x.old.as_str())
        }
        Event::Entity(x) => {
            doc(
                c,
                "entity",
                &x.id.0,
                None,
                &x.name,
                &index_text(&entity_text(x)),
                None,
            )?;
            ("e", x.id.as_str())
        }
        Event::Source(x) => {
            c.prepare_cached("INSERT OR REPLACE INTO source_info VALUES(?,?)")?
                .execute(params![x.id.0, serde_json::to_string(&x.origin)?])?;
            c.prepare_cached("DELETE FROM passage WHERE sentence IN (SELECT ref_id FROM fts_docs WHERE source_id=? AND kind='sentence')")?.execute([&x.id.0])?;
            c.prepare_cached("DELETE FROM fts_docs WHERE source_id=? AND kind='sentence'")?
                .execute([&x.id.0])?;
            if let Some(t) = store.source_text_by_id_unchecked(x)? {
                for (i, span) in sentences(&t).into_iter().enumerate() {
                    if let Some(line) = t.get(span.start as usize..span.end as usize)
                        && !line.trim().is_empty()
                    {
                        doc(
                            c,
                            "sentence",
                            &format!("{}:s{i}", x.id),
                            Some(&x.id.0),
                            line,
                            &index_text(line),
                            Some(span),
                        )?;
                    }
                }
            }
            let mut q = c.prepare_cached("SELECT stmt,start,end FROM cites WHERE src=?")?;
            let mut rows = q.query([&x.id.0])?;
            while let Some(row) = rows.next()? {
                connect_span(
                    c,
                    &row.get::<_, String>(0)?,
                    x.id.as_str(),
                    Span {
                        start: row.get(1)?,
                        end: row.get(2)?,
                    },
                )?;
            }
            ("r", x.id.as_str())
        }
        Event::SourceMeta(x) => ("r", x.source.as_str()),
        Event::Link(x) => {
            c.prepare_cached("INSERT OR REPLACE INTO entity_links VALUES(?,?,?,?,?)")?
                .execute(params![
                    format!("l:{}", x.id),
                    x.src.0,
                    x.dst.0,
                    x.statement.0,
                    serde_json::to_string(x)?
                ])?;
            return Ok(());
        }
        Event::Mention { statement, entity } => {
            c.prepare_cached("INSERT OR REPLACE INTO entity_links VALUES(?,?,NULL,?,NULL)")?
                .execute(params![
                    serde_json::to_string(&(statement, entity))?,
                    entity.0,
                    statement.0
                ])?;
            return Ok(());
        }
        Event::LinkAttr(x) => ("a", x.link.as_str()),
        Event::Identity(x) => ("i", x.id.as_str()),
        Event::Conflict(_) => ("c", ""),
        Event::Queued {
            proposal,
            event,
            reason,
        } => {
            c.prepare_cached("INSERT OR REPLACE INTO pending VALUES(?,?,?,?,?)")?
                .execute(params![
                    proposal.0,
                    actor,
                    serde_json::to_string(event)?,
                    at.0,
                    serde_json::to_string(reason)?
                ])?;
            return Ok(());
        }
        Event::Resolved { proposal, accepted } => {
            let p = c
                .prepare_cached("SELECT actor,body FROM pending WHERE id=?")?
                .query_row([&proposal.0], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
                })
                .optional()?;
            c.prepare_cached("DELETE FROM pending WHERE id=?")?
                .execute([&proposal.0])?;
            if *accepted && let Some((by, body)) = p {
                let event: Event = serde_json::from_str(&body)?;
                project_event(store, c, &event, at, &by)?;
                if let Event::Statement(s)=event && let Some(meta)=c.prepare_cached("SELECT body FROM fact WHERE kind='p' AND ref=? ORDER BY seq DESC LIMIT 1")?.query_row([&proposal.0],|r|r.get::<_,String>(0)).optional()? &&
                    let Event::ProposalMeta(ProposalMeta{inquiry:Some(inquiry),..})=serde_json::from_str(&meta)?{
                    project_event(store,c,&Event::Attach{inquiry,statement:s.id,attached:true},at,actor)?;
                }
            }
            return Ok(());
        }
        Event::Prose(_) => ("prose", ""),
        Event::Episode(x) => ("episode", x.id.as_str()),
        Event::ProposalMeta(p) => ("p", p.proposal.as_str()),
        Event::Attach { statement, .. } => ("t", statement.as_str()),
        Event::InquiryOpen(q) => {
            c.prepare_cached("INSERT OR IGNORE INTO inquiry_ids VALUES(?)")?
                .execute([&q.id.0])?;
            ("q", "")
        }
        Event::LensSnapshot { inquiry, lens } => {
            c.prepare_cached("INSERT OR REPLACE INTO lens_hints VALUES(?,?)")?
                .execute(params![inquiry.0, lens.prompt_hint])?;
            ("q", "")
        }
        Event::HyperLink(h) => {
            c.prepare_cached("DELETE FROM hyper_member WHERE hid=?")?
                .execute([&h.id.0])?;
            for m in &h.members {
                let role_s = serde_json::to_string(&m.role)?;
                c.prepare_cached("INSERT OR REPLACE INTO hyper_member VALUES(?,?,?,?)")?
                    .execute(params![h.id.0, h.statement.0, m.entity.0, role_s])?;
                c.prepare_cached("INSERT OR REPLACE INTO entity_links VALUES(?,?,NULL,?,NULL)")?
                    .execute(params![
                        serde_json::to_string(&("h", &h.id.0, &m.entity.0))?,
                        m.entity.0,
                        h.statement.0
                    ])?;
            }
            ("h", h.statement.as_str())
        }
        Event::Measurement(m) => ("m", m.statement.as_str()),
        Event::Law(l) => ("law", l.statement.as_str()),
        Event::Frame(f) => ("f", f.statement.as_str()),
        Event::ScaleAnchor(a) => ("z", a.entity.as_str()),
        Event::Item(_)
        | Event::ItemState { .. }
        | Event::Criterion(_)
        | Event::Cell(_)
        | Event::Receipt(_)
        | Event::Search(_)
        | Event::Forecast(_)
        | Event::FindingAck { .. }
        | Event::SourceLink(_)
        | Event::AttachSource { .. }
        | Event::Formula(_)
        | Event::ItemField { .. } => ("q", ""),
        // Exhaustive list of intentionally non-indexed audit/text records (no wildcard `_`!).
        Event::Verdict(_)
        | Event::HumanText(_)
        | Event::Expect(_)
        | Event::Resolve(_)
        | Event::LlmRun(_)
        | Event::Observations(_)
        | Event::ScenarioMerged(_)
        | Event::Approval(_)
        | Event::VerifyStamp(_) => return Ok(()),
    };
    c.prepare_cached("INSERT INTO fact(kind,ref,at,actor,body) VALUES(?,?,?,?,?)")?
        .execute(params![kind, id, at.0, actor, serde_json::to_string(e)?])?;
    Ok(())
}

pub(crate) fn facts(
    c: &Connection,
    state: &mut State,
    kind: &str,
    id: Option<&str>,
) -> Result<(), StoreError> {
    let sql = if id.is_some() {
        "SELECT at,actor,body FROM fact WHERE kind=?1 AND ref=?2 ORDER BY seq"
    } else {
        "SELECT at,actor,body FROM fact WHERE kind=?1 AND ?2 IS NULL ORDER BY seq"
    };
    let mut stmt = c.prepare_cached(sql)?;
    let mut rows = stmt.query(params![kind, id])?;
    apply_rows(&mut rows, state)
}

pub(crate) fn selected(
    c: &Connection,
    state: &mut State,
    kind: &str,
    ids: impl IntoIterator<Item = impl AsRef<str>>,
) -> Result<(), StoreError> {
    let values: Vec<_> = ids.into_iter().map(|id| id.as_ref().to_owned()).collect();
    if values.is_empty() {
        return Ok(());
    }
    let mut stmt=c.prepare_cached("SELECT f.at,f.actor,f.body FROM json_each(?2) w CROSS JOIN fact f ON f.kind=?1 AND f.ref=w.value ORDER BY f.seq")?;
    let mut rows = stmt.query(params![kind, serde_json::to_string(&values)?])?;
    apply_rows(&mut rows, state)
}

fn apply_rows(rows: &mut rusqlite::Rows<'_>, state: &mut State) -> Result<(), StoreError> {
    while let Some(row) = rows.next()? {
        let actor: Actor = serde_json::from_str(
            row.get_ref(1)?
                .as_str()
                .map_err(|_| StoreError::Corrupt("index actor".into()))?,
        )?;
        let ev: Event = serde_json::from_str(
            row.get_ref(2)?
                .as_str()
                .map_err(|_| StoreError::Corrupt("index fact".into()))?,
        )?;
        apply_event(state, Ts(row.get(0)?), &actor, &ev)?;
    }
    Ok(())
}

/// Close over dependencies, including the other end of a live contradiction.
pub(crate) fn closure(
    c: &Connection,
    ids: impl IntoIterator<Item = StatementId>,
) -> Result<State, StoreError> {
    let mut st = State::default();
    facts(c, &mut st, "c", None)?;
    let mut todo: BTreeSet<_> = ids.into_iter().collect();
    let mut seen = BTreeSet::new();
    while !todo.is_empty() {
        selected(c, &mut st, "s", todo.iter().map(StatementId::as_str))?;
        let mut next = BTreeSet::new();
        for (a, b) in st.conflicts.keys() {
            if todo.contains(a) {
                next.insert(b.clone());
            }
            if todo.contains(b) {
                next.insert(a.clone());
            }
        }
        for id in &todo {
            if let Some(s) = st.statements.get(id) {
                next.extend(s.support_sets.iter().flatten().cloned());
            }
        }
        seen.append(&mut todo);
        next.retain(|id| !seen.contains(id));
        todo = next;
    }
    let sources: BTreeSet<_> = st
        .statements
        .values()
        .flat_map(|st| st.evidence.iter().map(|e| e.source.clone()))
        .collect();
    selected(c, &mut st, "r", sources.iter().map(SourceId::as_str))?;
    Ok(st)
}

pub(crate) fn proposals(c: &Connection, st: &mut State) -> Result<(), StoreError> {
    let mut q = c.prepare_cached("SELECT id,actor,body,at,reason FROM pending ORDER BY id")?;
    let mut rows = q.query([])?;
    while let Some(row) = rows.next()? {
        let proposal = ProposalId(row.get(0)?);
        let actor: Actor = serde_json::from_str(&row.get::<_, String>(1)?)?;
        let event: Event = serde_json::from_str(&row.get::<_, String>(2)?)?;
        let reason = serde_json::from_str(&row.get::<_, String>(4)?)?;
        apply_event(
            st,
            Ts(row.get(3)?),
            &actor,
            &Event::Queued {
                proposal,
                reason,
                event: Box::new(event),
            },
        )?;
    }
    let ids: Vec<_> = st.pending_queue.keys().map(|p| p.0.clone()).collect();
    selected(c, st, "p", ids)
}
