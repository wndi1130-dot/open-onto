//! Indexed reads and bounded graph expansion. The ledger is never folded by a search.
use crate::{
    index,
    model::*,
    retrieve::{Csr, NodeKind, PprParams, ppr, rrf},
    state::derive,
    store::{Store, StoreError},
    text::{compile_query, make_snippet},
};
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

type Key = (String, String);

const GRAPH_LIMIT: usize = 600;
const MAX_FANOUT: usize = 200;
const DEPTH: usize = 4;

// Drive every join from the frontier, even when the planner has no ANALYZE
// statistics. One JSON parameter keeps the same prepared plan for every depth.
fn adjacency(c: &Connection, keys: &[Key]) -> Result<BTreeMap<Key, Vec<Key>>, StoreError> {
    let mut by_kind = BTreeMap::<&str, Vec<&str>>::new();
    for (kind, id) in keys {
        by_kind.entry(kind).or_default().push(id);
    }
    let mut adj = BTreeMap::<Key, Vec<Key>>::new();
    for (kind, ids) in by_kind {
        let sql = match kind {
            "statement" => "SELECT w.value,'entity',l.src FROM json_each(?1) w CROSS JOIN entity_links l ON l.stmt_id=w.value
            UNION ALL SELECT w.value,'entity',l.dst FROM json_each(?1) w CROSS JOIN entity_links l ON l.stmt_id=w.value WHERE l.dst IS NOT NULL
            UNION ALL SELECT w.value,'sentence',p.sentence FROM json_each(?1) w CROSS JOIN passage p ON p.stmt=w.value",
            "entity" => "SELECT w.value,'statement',l.stmt_id FROM json_each(?1) w CROSS JOIN entity_links l ON l.src=w.value
            UNION ALL SELECT w.value,'statement',l.stmt_id FROM json_each(?1) w CROSS JOIN entity_links l ON l.dst=w.value",
            "sentence" => "SELECT w.value,'statement',p.stmt FROM json_each(?1) w CROSS JOIN passage p ON p.sentence=w.value\n             WHERE NOT EXISTS (SELECT 1 FROM passage crowded WHERE crowded.sentence=w.value LIMIT 1 OFFSET 200)",
            _ => continue,
        };
        let mut q = c.prepare_cached(sql)?;
        let mut rows = q.query([serde_json::to_string(&ids)?])?;
        while let Some(row) = rows.next()? {
            let links = adj.entry((kind.to_owned(), row.get(0)?)).or_default();
            if links.len() <= MAX_FANOUT {
                links.push((row.get(1)?, row.get(2)?));
            }
        }
    }
    for links in adj.values_mut() {
        if links.len() > MAX_FANOUT {
            links.clear();
        } else {
            links.sort_unstable();
            links.dedup();
        }
    }
    Ok(adj)
}
fn neighbors(c: &Connection, key: &Key) -> Result<Vec<Key>, StoreError> {
    Ok(adjacency(c, std::slice::from_ref(key))?
        .remove(key)
        .unwrap_or_default())
}

fn dead_statements(c: &Connection, keys: &[Key]) -> Result<BTreeSet<String>, StoreError> {
    let ids: Vec<_> = keys
        .iter()
        .filter(|k| k.0 == "statement")
        .map(|k| &k.1)
        .collect();
    if ids.is_empty() {
        return Ok(BTreeSet::new());
    }
    let mut q = c.prepare_cached(
        "SELECT w.value FROM json_each(?1) w WHERE EXISTS (SELECT 1 FROM dead WHERE stmt=w.value)",
    )?;
    Ok(
        q.query_map([serde_json::to_string(&ids)?], |row| row.get(0))?
            .collect::<Result<_, _>>()?,
    )
}

struct Neighborhood {
    keys: Vec<Key>,
    indexes: BTreeMap<Key, usize>,
    edges: Vec<(usize, usize)>,
    same: Vec<(usize, usize)>,
}
impl Neighborhood {
    fn insert(&mut self, key: Key) -> Option<usize> {
        if let Some(&i) = self.indexes.get(&key) {
            return Some(i);
        }
        let i = self.keys.len();
        if i >= GRAPH_LIMIT {
            return None;
        }
        self.indexes.insert(key.clone(), i);
        self.keys.push(key);
        Some(i)
    }
    fn expand(&mut self, c: &Connection, fused: bool) -> Result<Vec<bool>, StoreError> {
        let mut identities = State::default();
        index::facts(c, &mut identities, "i", None)?;
        let mut pairs = BTreeMap::new();
        for x in identities.identities.values() {
            pairs.insert(
                (
                    x.a.as_str().min(x.b.as_str()),
                    x.a.as_str().max(x.b.as_str()),
                ),
                x.relation,
            );
        }
        let mut aliases = BTreeMap::<&str, Vec<&str>>::new();
        for ((a, b), r) in pairs {
            if r == IdentityRelation::SameAs {
                aliases.entry(a).or_default().push(b);
                aliases.entry(b).or_default().push(a);
            }
        }
        let mut first = 0;
        let mut alive = Vec::new();
        let depth = if fused { DEPTH } else { 1 };
        for level in 0..=depth {
            if first >= self.keys.len() {
                break;
            }
            // Alias edges cost no hops. Canonicalize before fetching this frontier.
            let mut i = first;
            while i < self.keys.len() {
                if self.keys[i].0 == "entity"
                    && let Some(group) = aliases.get(self.keys[i].1.as_str())
                {
                    for &alias in group {
                        if let Some(j) = self.insert(("entity".into(), alias.into())) {
                            self.same.push((i, j));
                        }
                    }
                }
                i += 1;
            }
            let last = self.keys.len();
            let dead = dead_statements(c, &self.keys[first..last])?;
            alive.extend(
                self.keys[first..last]
                    .iter()
                    .map(|(k, id)| k != "statement" || !dead.contains(id)),
            );
            if level == depth {
                break;
            }
            let mut rows = adjacency(c, &self.keys[first..last])?;
            for (i, &live) in alive.iter().enumerate().skip(first) {
                if !live {
                    continue;
                }
                for key in rows.remove(&self.keys[i]).unwrap_or_default() {
                    if let Some(j) = self.insert(key) {
                        self.edges.push((i, j));
                    }
                }
            }
            first = last;
        }
        Ok(alive)
    }
}

fn graph_sources(c: &Connection, keys: &[Key]) -> Result<Vec<Option<String>>, StoreError> {
    let mut q=c.prepare_cached("SELECT w.key,d.source_id FROM json_each(?1) w CROSS JOIN fts_docs d
        ON d.kind=json_extract(w.value,'$[0]') AND d.ref_id=json_extract(w.value,'$[1]') WHERE d.source_id IS NOT NULL")?;
    let mut sources = vec![None; keys.len()];
    let mut rows = q.query([serde_json::to_string(keys)?])?;
    while let Some(row) = rows.next()? {
        sources[row.get::<_, u32>(0)? as usize] = Some(row.get(1)?);
    }
    Ok(sources)
}

// Names can recur under different contexts. Co-occurrence is useful for
// retrieval, but never establishes identity. Inspect only documents already
// in the lexical frontier. A single homonym is insufficient for a vote.
fn two_sided_mentions<'a>(
    c: &Connection,
    docs: &[&'a str],
) -> Result<BTreeSet<&'a str>, StoreError> {
    if docs.len() < 3 {
        return Ok(BTreeSet::new());
    }
    let mut q = c.prepare_cached(
        "SELECT w.key,e.title FROM json_each(?1) w
         CROSS JOIN fts_docs d ON d.id IN (SELECT id FROM fts_docs
             WHERE source_id=w.value AND start IS NULL LIMIT 24)
         CROSS JOIN entity_links l ON l.stmt_id=d.ref_id
         CROSS JOIN fts_docs e ON e.kind='entity' AND e.ref_id IN (l.src,l.dst)
         WHERE d.kind='statement' AND NOT EXISTS (SELECT 1 FROM dead WHERE stmt=d.ref_id)
         LIMIT 2048",
    )?;
    let mut names = vec![BTreeSet::new(); docs.len()];
    let mut rows = q.query([serde_json::to_string(docs)?])?;
    while let Some(row) = rows.next()? {
        let title: String = row.get(1)?;
        let name = title.trim().to_lowercase();
        if !name.is_empty() {
            names[row.get::<_, u32>(0)? as usize].insert(name);
        }
    }
    let mut via = BTreeSet::new();
    for (i, terms) in names.iter().enumerate().skip(2) {
        if !terms.is_disjoint(&names[0])
            && !terms.is_disjoint(&names[1])
            && terms
                .iter()
                .filter(|t| names[0].contains(*t) || names[1].contains(*t))
                .nth(1)
                .is_some()
        {
            via.insert(docs[i]);
        }
    }
    Ok(via)
}

// A bit marks positive restart mass from one distinct document. Propagate
// through the same live CSR edges as PPR, without running one PPR per seed.
fn diversify(
    c: &Connection,
    g: &Csr,
    sources: &[Option<String>],
    seeds: &[usize],
    ranking: &mut Vec<(usize, f64)>,
) -> Result<(), StoreError> {
    // A single-source corpus has no alternative document to promote.
    let mut docs = sources.iter().flatten();
    let Some(first) = docs.next() else {
        return Ok(());
    };
    if docs.all(|id| id == first) {
        return Ok(());
    }
    let mut colors = BTreeMap::new();
    let mut anchors = Vec::new();
    let mut reach = vec![0u64; sources.len()];
    for &i in seeds {
        if let Some(src) = sources[i].as_deref() {
            let bit = *colors.entry(src).or_insert_with(|| {
                anchors.push(src);
                anchors.len() - 1
            });
            if bit < 64 {
                reach[g.root[i]] |= 1 << bit;
            }
        }
    }
    if colors.len() >= 2 {
        for _ in 0..DEPTH {
            let mut next = reach.clone();
            for (i, &mask) in reach.iter().enumerate().filter(|(_, m)| **m != 0) {
                for &j in g.neighbors(i) {
                    next[j] |= mask;
                }
            }
            reach = next;
        }
        let via = two_sided_mentions(c, &anchors[..anchors.len().min(24)])?;
        let mut support = BTreeMap::<&str, u64>::new();
        for (i, source) in sources.iter().enumerate() {
            if let Some(id) = source.as_deref() {
                *support.entry(id).or_default() |= reach[i];
            }
        }
        // M4: pin pre-bonus RRF rank-1 so bridge bonuses can never displace rank 1.
        let pre_bonus_top = ranking.first().map(|&(idx, sc)| (idx, sc));
        let cap_score = pre_bonus_top.map(|(_, sc)| sc.next_down());
        // A weak lexical hit can still be the missing bridge. Exclude its
        // own restart mass and give at most one bonus per document.
        let mut promoted = BTreeSet::new();
        for (i, score) in ranking.iter_mut() {
            if pre_bonus_top.is_some_and(|(top_i, _)| top_i == *i) {
                continue;
            }
            let Some(src) = sources[*i].as_deref() else {
                continue;
            };
            if anchors[..2].contains(&src) || !promoted.insert(src) {
                continue;
            }
            let own = colors
                .get(src)
                .filter(|&&n| n < 64)
                .map_or(0, |n| 1u64 << n);
            let supported = (support[src] & !own).count_ones() >= 2;
            if supported || via.contains(src) {
                // One missing RRF vote for a structural hit, half a vote
                // when the document already had a lexical match.
                *score += (if colors.contains_key(src) { 0.5 } else { 1. }) / 61.;
                if let Some(cap) = cap_score
                    && *score > cap
                {
                    *score = cap;
                }
            }
        }
        ranking.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    }
    let mut counts = BTreeMap::new();
    let mut spill = Vec::new();
    ranking.retain(|&(i, score)| {
        let src = sources[i].as_deref();
        let n = counts.entry(src).or_insert(0usize);
        *n += 1;
        // Entity-only hits share an anonymous bucket. Keep the strongest
        // one visible without letting an endpoint's aliases crowd out spans.
        if *n > if src.is_some() { 2 } else { 1 } {
            spill.push((i, score));
            false
        } else {
            true
        }
    });
    ranking.extend(spill);
    Ok(())
}

type Ranked = Vec<(Key, f64)>;
fn graph_rank(
    c: &Connection,
    seed: &[(Key, f64)],
    fused: bool,
) -> Result<(Ranked, usize), StoreError> {
    let mut neighborhood = Neighborhood {
        keys: Vec::new(),
        indexes: BTreeMap::new(),
        edges: Vec::new(),
        same: Vec::new(),
    };
    let mut bm = Vec::new();
    let mut seeds = Vec::new();
    for (key, _) in seed.iter().take(GRAPH_LIMIT) {
        if let Some(i) = neighborhood.insert(key.clone()) {
            bm.push(i);
            seeds.push((i, 1. / (1. + i as f64)));
        }
    }
    let alive = neighborhood.expand(c, fused)?;
    let Neighborhood {
        keys, edges, same, ..
    } = neighborhood;
    let kinds = keys
        .iter()
        .map(|k| match k.0.as_str() {
            "statement" => NodeKind::Statement,
            "entity" => NodeKind::Entity,
            _ => NodeKind::Sentence,
        })
        .collect();
    let g = Csr::new(kinds, &edges, alive, &same);
    let params = PprParams {
        max_iter: if fused { 12 } else { 1 },
        ..PprParams::default()
    };
    let scores = ppr(&g, &seeds, &params);
    let mut order: Vec<_> = (0..scores.len()).filter(|&i| scores[i] > 0.).collect();
    order.sort_by(|&a, &b| scores[b].total_cmp(&scores[a]).then(a.cmp(&b)));
    bm.retain(|&i| g.alive[i]);
    let mut ranked = rrf(&[&bm, &order], 60.);
    if fused {
        diversify(c, &g, &graph_sources(c, &keys)?, &bm, &mut ranked)?;
    }
    Ok((
        ranked
            .into_iter()
            .map(|(i, s)| (keys[i].clone(), s))
            .collect(),
        keys.len(),
    ))
}

impl Store {
    pub fn search(
        &self,
        query: &str,
        limit: usize,
        include_neighbors: bool,
    ) -> Result<Vec<SearchResultItem>, StoreError> {
        self.search_ranked(query, limit, include_neighbors, false)
    }
    pub fn search_ranked(
        &self,
        query: &str,
        limit: usize,
        one_hop: bool,
        fused: bool,
    ) -> Result<Vec<SearchResultItem>, StoreError> {
        if limit == 0 {
            return Ok(vec![]);
        }
        let Some(expr) = compile_query(query) else {
            return Ok(vec![]);
        };
        self.refresh(false)?;
        let mut c = self.connection();
        let tx = c.transaction()?;
        let start = Instant::now();
        let mut hits = {
            let mut q = tx.prepare_cached(
                "SELECT d.kind,d.ref_id,-rank+
                CASE WHEN instr(lower(d.title),lower(?2))>0 THEN 0.25 ELSE 0 END AS relevance
                FROM fts_fts JOIN fts_docs d ON d.id=fts_fts.rowid
                WHERE fts_fts MATCH ?1 ORDER BY relevance DESC,d.id LIMIT ?3",
            )?;
            q.query_map(
                params![
                    expr,
                    query.trim(),
                    if fused {
                        (limit.saturating_mul(3)).clamp(32, GRAPH_LIMIT) as i64
                    } else {
                        (limit.clamp(1, 1000) * 2) as i64
                    }
                ],
                |r| {
                    Ok((
                        (r.get::<_, String>(0)?, r.get::<_, String>(1)?),
                        r.get::<_, f64>(2)?,
                    ))
                },
            )?
            .collect::<Result<Vec<_>, _>>()?
        };
        self.stats().fts_us += start.elapsed().as_micros() as u64;
        let start = Instant::now();
        if (one_hop || fused) && !hits.is_empty() {
            let (ranked, nodes) = graph_rank(&tx, &hits, fused)?;
            hits = ranked;
            self.stats().graph_nodes = nodes;
        } else {
            self.stats().graph_nodes = 0;
        }
        let mut out = Vec::new();
        {
            let mut q = tx
                .prepare_cached("SELECT d.title,d.source_id,r.origin FROM fts_docs d LEFT JOIN source_info r ON r.id=d.source_id WHERE d.kind=? AND d.ref_id=?")?;
            for ((kind, id), score) in hits {
                if let Some((title, source, origin)) = q
                    .query_row(params![kind, id], |r| {
                        Ok((
                            r.get::<_, String>(0)?,
                            r.get::<_, Option<String>>(1)?,
                            r.get::<_, Option<String>>(2)?,
                        ))
                    })
                    .optional()?
                {
                    out.push(SearchResultItem {
                        kind,
                        id,
                        source_id: source.map(SourceId),
                        origin: origin.as_deref().map(serde_json::from_str).transpose()?,
                        snippet: make_snippet(&title, query, 220),
                        title,
                        score,
                        standing: None,
                    });
                    if out.len() >= limit {
                        break;
                    }
                }
            }
        }
        let ids = out
            .iter()
            .filter(|x| x.kind == "statement")
            .map(|x| StatementId(x.id.clone()));
        let derived = derive(&index::closure(&tx, ids)?);
        for x in &mut out {
            if x.kind == "statement" {
                x.standing = derived.get(&StatementId(x.id.clone())).map(|d| d.standing);
            }
        }
        self.stats().graph_us += start.elapsed().as_micros() as u64;
        tx.commit()?;
        Ok(out)
    }
    pub fn neighbors(&self, kind: &str, id: &str) -> Result<Vec<Key>, StoreError> {
        self.refresh(false)?;
        neighbors(&self.connection(), &(kind.to_owned(), id.to_owned()))
    }

    /// Hydrate only the evidence, decisions and adjacent relations for a zoom strip.
    pub fn focus(
        &self,
        hits: &[SearchResultItem],
        inquiry: Option<&InquiryId>,
    ) -> Result<State, StoreError> {
        self.focused(hits, inquiry, false)
    }
    pub fn expert_focus(
        &self,
        hits: &[SearchResultItem],
        inquiry: Option<&InquiryId>,
    ) -> Result<State, StoreError> {
        self.focused(hits, inquiry, true)
    }
    fn focused(
        &self,
        hits: &[SearchResultItem],
        inquiry: Option<&InquiryId>,
        expert: bool,
    ) -> Result<State, StoreError> {
        self.refresh(false)?;
        let mut connection = self.connection();
        let tx = connection.transaction()?;
        let c = &tx;
        let mut ids: BTreeSet<StatementId> = hits
            .iter()
            .filter(|h| h.kind == "statement")
            .map(|h| StatementId(h.id.clone()))
            .collect();
        let others: Vec<_> = hits
            .iter()
            .filter(|h| h.kind != "statement")
            .map(|h| (h.kind.clone(), h.id.clone()))
            .collect();
        for adjacent in adjacency(c, &others)?.into_values() {
            ids.extend(adjacent.into_iter().take(12).map(|(_, id)| StatementId(id)));
        }
        let mut st = State::default();
        let cap = if expert { 512usize } else { 128usize };
        if let Some(q) = inquiry {
            index::facts(c, &mut st, "t", None)?;
            if let Some(set) = st.inquiry_statements.get(q) {
                // M5: keep lexical hits first, then deterministic scoped fill up to cap (512).
                for id in set {
                    if ids.len() >= cap {
                        break;
                    }
                    ids.insert(id.clone());
                }
            }
        }
        if expert {
            // M5: vaults up to 512 statements fit completely (covering Econ-2 290 & Econ-3 266);
            // larger vaults use ranked hits + deterministic structural fill.
            let mut q = c.prepare_cached(
                "SELECT ref_id FROM fts_docs WHERE kind='statement' ORDER BY id DESC LIMIT 513",
            )?;
            let sample = q
                .query_map([], |r| r.get::<_, String>(0))?
                .collect::<Result<Vec<_>, _>>()?;
            if sample.len() <= 512 {
                ids.extend(sample.into_iter().map(StatementId));
            } else {
                for id in sample.into_iter().take(cap.saturating_sub(ids.len())) {
                    ids.insert(StatementId(id));
                }
                let mut q = c.prepare_cached(
                    "SELECT DISTINCT stmt_id FROM entity_links ORDER BY stmt_id DESC LIMIT 64",
                )?;
                for id in q
                    .query_map([], |r| r.get::<_, String>(0))?
                    .collect::<Result<Vec<_>, _>>()?
                {
                    if ids.len() >= cap {
                        break;
                    }
                    ids.insert(StatementId(id));
                }
            }
        }
        let mut world = index::closure(c, ids)?;
        index::facts(c, &mut world, "q", None)?;
        index::facts(c, &mut world, "i", None)?;
        if expert {
            index::proposals(c, &mut world)?;
        }
        world.inquiry_statements = st.inquiry_statements;
        let ids: Vec<_> = world.statements.keys().map(|st| st.0.clone()).collect();
        if inquiry.is_none() {
            index::selected(c, &mut world, "t", &ids)?;
        }
        // Hydrate v2.0 HyperLink ("h"), Measurement ("m"), Frame ("f") facts for selected statements.
        index::selected(c, &mut world, "h", &ids)?;
        index::selected(c, &mut world, "m", &ids)?;
        index::selected(c, &mut world, "f", &ids)?;
        let mut entities = BTreeSet::new();
        for h in world.hyperlinks.values() {
            for m in &h.members {
                entities.insert(m.entity.clone());
            }
        }
        for m in world.measurements.values() {
            entities.insert(m.entity.clone());
        }
        let mut links = Vec::new();
        {
            let mut stmt=c.prepare_cached("SELECT l.stmt_id,l.src,l.body FROM json_each(?1) w CROSS JOIN entity_links l ON l.stmt_id=w.value")?;
            let mut rows = stmt.query([serde_json::to_string(&ids)?])?;
            while let Some(row) = rows.next()? {
                if let Some(body) = row.get::<_, Option<String>>(2)? {
                    let l: Link = serde_json::from_str(&body)?;
                    entities.extend([l.src.clone(), l.dst.clone()]);
                    links.push(l.id.0.clone());
                    world.links.insert(l.id.clone(), l);
                } else {
                    let id = EntityId(row.get(1)?);
                    entities.insert(id.clone());
                    world.mentions.insert((StatementId(row.get(0)?), id));
                }
            }
        }
        index::selected(c, &mut world, "a", links)?;
        for x in world.identities.values() {
            entities.extend([x.a.clone(), x.b.clone()]);
        }
        index::selected(c, &mut world, "e", entities.iter().map(EntityId::as_str))?;
        index::selected(c, &mut world, "z", entities.iter().map(EntityId::as_str))?;
        tx.commit()?;
        Ok(world)
    }
    pub fn evidence(&self, id: &StatementId) -> Result<Vec<Evidence>, StoreError> {
        self.refresh(false)?;
        let st = index::closure(&self.connection(), [id.clone()])?;
        let s = st
            .statements
            .get(id)
            .ok_or_else(|| StoreError::Corrupt(format!("unknown statement {id}")))?;
        let mut spans = Vec::new();
        for ev in &s.evidence {
            let Some(src) = st
                .sources
                .get(&ev.source)
                .filter(|s| s.origin.can_be_evidence())
            else {
                continue;
            };
            let t = self.read_source_text(&src.text_sha256)?;
            if crate::store::sha256_hex(t.as_bytes()) != src.text_sha256 {
                return Err(StoreError::Corrupt("source hash mismatch".into()));
            }
            let quote = t
                .get(ev.span.start as usize..ev.span.end as usize)
                .filter(|q| *q == ev.quote)
                .ok_or_else(|| StoreError::Corrupt("invalid quote".into()))?;
            spans.push(Evidence {
                quote: quote.into(),
                ..ev.clone()
            });
        }
        Ok(spans)
    }
}

impl Store {
    pub fn sentence_span(&self, id: &str) -> Result<Option<(SourceId, Span, String)>, StoreError> {
        let conn = self.connection();
        let Some((source, start, end)) = conn
            .prepare_cached(
                "SELECT source_id,start,end FROM fts_docs WHERE kind='sentence' AND ref_id=?",
            )?
            .query_row([id], |r| {
                Ok((
                    SourceId(r.get(0)?),
                    r.get::<_, u32>(1)?,
                    r.get::<_, u32>(2)?,
                ))
            })
            .optional()?
        else {
            return Ok(None);
        };
        let mut state = State::default();
        index::facts(&conn, &mut state, "r", Some(&source.0))?;
        let Some(src) = state
            .sources
            .get(&source)
            .filter(|s| s.origin.can_be_evidence())
        else {
            return Ok(None);
        };
        let text = self.read_source_text(&src.text_sha256)?;
        if crate::store::sha256_hex(text.as_bytes()) != src.text_sha256 {
            return Err(StoreError::Corrupt("source hash mismatch".into()));
        }
        let quote: String = text
            .get(start as usize..end as usize)
            .ok_or_else(|| StoreError::Corrupt("sentence span".into()))?
            .chars()
            .take(230)
            .collect();
        Ok(Some((
            source,
            Span {
                start,
                end: start + quote.len() as u32,
            },
            quote,
        )))
    }

    pub fn total_statement_count(&self, inquiry: Option<&InquiryId>) -> Result<usize, StoreError> {
        self.refresh(false)?;
        let c = self.connection();
        if let Some(q) = inquiry {
            let mut st = State::default();
            index::facts(&c, &mut st, "t", None)?;
            return Ok(st.inquiry_statements.get(q).map_or(0, BTreeSet::len));
        }
        let n: i64 = c
            .prepare_cached("SELECT count(*) FROM fts_docs WHERE kind='statement'")?
            .query_row([], |r| r.get(0))?;
        Ok(n.max(0) as usize)
    }

    pub fn search_ho(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<SearchResultItem>, StoreError> {
        let base = self.search_ranked(query, limit.max(24), false, false)?;
        if base.is_empty() {
            return Ok(base);
        }
        let top_fts_key = (base[0].kind.clone(), base[0].id.clone());
        let top_fts_score = base[0].score;
        let focus = self.expert_focus(&base, None)?;
        let mut seed_entities: Vec<EntityId> = Vec::new();
        for hit in &base {
            if hit.kind == "entity" {
                seed_entities.push(EntityId(hit.id.clone()));
            } else if hit.kind == "statement" {
                let sid = StatementId(hit.id.clone());
                for (st, ent) in &focus.mentions {
                    if st == &sid {
                        seed_entities.push(ent.clone());
                    }
                }
                for l in focus.links.values() {
                    if l.statement == sid {
                        seed_entities.push(l.src.clone());
                        seed_entities.push(l.dst.clone());
                    }
                }
                for h in focus.hyperlinks.values() {
                    if h.statement == sid {
                        for m in &h.members {
                            seed_entities.push(m.entity.clone());
                        }
                    }
                }
            }
        }
        seed_entities.sort();
        seed_entities.dedup();
        if seed_entities.is_empty() {
            return Ok(base.into_iter().take(limit).collect());
        }
        let ho_ranked = crate::hyper::rank_statements(
            &focus,
            None,
            &seed_entities,
            &crate::hyper::HoParams::default(),
        );
        if ho_ranked.is_empty() {
            return Ok(base.into_iter().take(limit).collect());
        }
        let mut by_key: BTreeMap<(String, String), SearchResultItem> = BTreeMap::new();
        let mut fts_keys: Vec<(String, String)> = Vec::new();
        for item in base {
            let k = (item.kind.clone(), item.id.clone());
            fts_keys.push(k.clone());
            by_key.insert(k, item);
        }
        let ho_keys: Vec<(String, String)> = ho_ranked
            .iter()
            .take(limit.max(24))
            .map(|(sid, _)| ("statement".to_owned(), sid.0.clone()))
            .collect();
        // Hydrate any HO-PPR statements not already in base FTS results.
        for (sid, _) in ho_ranked.iter().take(limit.max(24)) {
            let k = ("statement".to_owned(), sid.0.clone());
            if !by_key.contains_key(&k)
                && let Some(st) = focus.statements.get(sid)
            {
                let src_id = st.evidence.first().map(|e| e.source.clone());
                let origin = src_id
                    .as_ref()
                    .and_then(|id| focus.sources.get(id))
                    .map(|s| s.origin);
                let derived = derive(&focus);
                by_key.insert(
                    k,
                    SearchResultItem {
                        kind: "statement".into(),
                        id: sid.0.clone(),
                        title: st.text.clone(),
                        snippet: make_snippet(&st.text, query, 220),
                        source_id: src_id,
                        origin,
                        score: 0.0,
                        standing: derived.get(sid).map(|d| d.standing),
                    },
                );
            }
        }
        let mut key_list: Vec<(String, String)> = Vec::new();
        let mut key_idx: BTreeMap<(String, String), usize> = BTreeMap::new();
        let mut intern = |k: &(String, String)| -> usize {
            if let Some(&i) = key_idx.get(k) {
                i
            } else {
                let i = key_list.len();
                key_list.push(k.clone());
                key_idx.insert(k.clone(), i);
                i
            }
        };
        let fts_idx: Vec<usize> = fts_keys.iter().map(&mut intern).collect();
        let ho_idx: Vec<usize> = ho_keys.iter().map(&mut intern).collect();
        let top_idx = intern(&top_fts_key);
        let fused = rrf(&[&fts_idx, &ho_idx], 60.0);
        // Pin pre-bonus FTS #1 (M4 parity): boosted items cannot exceed top_pin.next_down().
        let mut rank_scores: Vec<(usize, f64)> = fused
            .into_iter()
            .map(|(idx, rrf_s)| {
                let sc = if idx == top_idx {
                    top_fts_score.max(rrf_s + 1.0)
                } else {
                    rrf_s
                };
                (idx, sc)
            })
            .collect();
        let top_pin = rank_scores
            .iter()
            .find(|(idx, _)| *idx == top_idx)
            .map(|(_, s)| *s)
            .unwrap_or(1.0);
        for (idx, s) in &mut rank_scores {
            if *idx != top_idx && *s >= top_pin {
                *s = top_pin.next_down();
            }
        }
        rank_scores.sort_by(|a, b| b.1.total_cmp(&a.1).then(key_list[a.0].cmp(&key_list[b.0])));
        let mut out: Vec<SearchResultItem> = Vec::with_capacity(limit);
        for (idx, sc) in rank_scores.into_iter().take(limit) {
            if let Some(mut item) = by_key.remove(&key_list[idx]) {
                item.score = sc;
                out.push(item);
            }
        }
        Ok(out)
    }

    pub fn overlaps_generated(&self, text: &str) -> Result<bool, StoreError> {
        // Fast path for note write (<100ms @ 5k): verify::overlap requires >= 40 normalized chars.
        let mut words = 0usize;
        let mut chars = 0usize;
        for w in text.split_whitespace() {
            words += 1;
            chars += w.chars().count();
        }
        if chars + words.saturating_sub(1) < 40 {
            return Ok(false);
        }
        let conn = self.connection();
        let mut qh = conn.prepare_cached("SELECT hint FROM lens_hints")?;
        let mut rows = qh.query([])?;
        while let Some(row) = rows.next()? {
            let hint: String = row.get(0)?;
            if crate::verify::overlap(text, &hint) {
                return Ok(true);
            }
        }
        let mut state = State::default();
        index::facts(&conn, &mut state, "prose", None)?;
        Ok(state
            .prose
            .values()
            .any(|p| crate::verify::overlap(text, &p.markdown)))
    }
}

impl Store {
    pub fn has_inquiry(&self, id: &InquiryId) -> Result<bool, StoreError> {
        let c = self.connection();
        let found: bool = c
            .prepare_cached("SELECT 1 FROM inquiry_ids WHERE id=?")?
            .exists([&id.0])?;
        Ok(found)
    }
}
