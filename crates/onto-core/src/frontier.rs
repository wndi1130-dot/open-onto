//! Optional questions after retrieval. None is an obligation. There is no
//! write path from the draft, cards or quoted passages back to the ledger.
use crate::{
    conservation::{self, Analysis},
    horizon::within,
    model::*,
    pack::{self, Packet},
    quotient::{name_key, printed_identifiers},
    store::sha256_hex,
    view::estimated_tokens,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
};

pub const MAX_CARDS: usize = 5;
pub const MAX_TOKENS: usize = 600;
const PER_KIND: usize = 2;
const HEADING: &str = "\n## Optional questions\nUse only relevant evidence. Keep a draft claim unless a quote gives a reason to change it.\n";

/// Declaration order is the fixed priority, never a sum of unlike scores.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SignalKind {
    E1,
    E4,
    E5,
    E2,
    E6,
    E3,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Citation {
    pub source: SourceId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statement: Option<StatementId>,
    pub quote: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Card {
    pub id: String,
    pub kind: SignalKind,
    pub question: String,
    pub explanation: String,
    pub support: Vec<Citation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commitment: Option<String>,
    pub tokens: usize,
}
impl Card {
    pub fn markdown(&self) -> String {
        let mut out = format!("- [{}] {} {}\n", self.id, self.question, self.explanation);
        for q in &self.support {
            let id = q
                .statement
                .as_ref()
                .map_or(q.source.as_str(), StatementId::as_str);
            let _ = writeln!(
                out,
                "  > [{}] {}",
                id,
                q.quote.split_whitespace().collect::<Vec<_>>().join(" ")
            );
        }
        if let Some(digest) = &self.commitment {
            let _ = writeln!(out, "  SHA-256 `{digest}`");
        }
        out
    }

    fn new(
        kind: SignalKind,
        question: String,
        explanation: String,
        support: Vec<Citation>,
        commitment: Option<String>,
    ) -> Self {
        let digest =
            sha256_hex(format!("{kind:?}\0{question}\0{explanation}\0{support:?}").as_bytes());
        let mut card = Self {
            id: format!("{kind:?}-{}", &digest[..10]),
            kind,
            question,
            explanation,
            support,
            commitment,
            tokens: 0,
        };
        card.tokens = estimated_tokens(&card.markdown());
        card
    }

    fn covered(&self, draft: &str) -> bool {
        if draft.is_empty() {
            return false;
        }
        if draft.contains(&self.id)
            || self
                .commitment
                .as_ref()
                .is_some_and(|hash| draft.contains(hash))
        {
            return true;
        }
        let gist = name_key(&self.explanation);
        draft.split("\n\n").any(|p| {
            let text = name_key(p);
            (!gist.is_empty() && text.contains(&gist))
                || self.support.iter().all(|q| {
                    let quote = name_key(&q.quote);
                    (!quote.is_empty() && text.contains(&quote))
                        || q.statement.as_ref().is_some_and(|x| cited(p, x.as_str()))
                        || self.kind == SignalKind::E6 && cited(p, q.source.as_str())
                })
        })
    }
}

pub fn markdown(cards: &[Card]) -> String {
    if cards.is_empty() {
        return String::new();
    }
    let mut out = HEADING.to_owned();
    for c in cards {
        out.push_str(&c.markdown());
    }
    out
}

pub fn tokens(cards: &[Card]) -> usize {
    if cards.is_empty() {
        0
    } else {
        estimated_tokens(HEADING) + cards.iter().map(|c| c.tokens).sum::<usize>()
    }
}

fn cited(text: &str, id: &str) -> bool {
    if id.is_empty() {
        return false;
    }
    text.match_indices(id).any(|(i, _)| {
        let word = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
        !text[..i].ends_with(word) && !text[i + id.len()..].starts_with(word)
    })
}

/// Source ids include sentence hits which have no statement id.
#[derive(Clone, Copy)]
pub struct Request<'a> {
    pub query: &'a str,
    pub ranked: &'a [(String, String, String)],
    pub retrieved_sources: &'a BTreeSet<SourceId>,
    pub budget: usize,
    pub complement: Option<&'a str>,
}

struct Reader<'a> {
    s: &'a State,
    texts: &'a BTreeMap<SourceId, String>,
    docs: BTreeMap<SourceId, String>,
    focus: BTreeSet<SourceId>,
    statements: BTreeSet<StatementId>,
    draft: String,
    cards: Vec<(usize, Card)>,
}

impl<'a> Reader<'a> {
    fn new(
        s: &'a State,
        texts: &'a BTreeMap<SourceId, String>,
        scope: Option<&InquiryId>,
        req: Request<'_>,
    ) -> Self {
        let docs = conservation::census_sources(s, scope);
        let draft = crate::text::normalize(req.complement.unwrap_or_default());
        let mut focus = req.retrieved_sources.clone();
        let mut statements: BTreeSet<_> = req
            .ranked
            .iter()
            .filter(|(k, _, _)| k == "statement")
            .map(|(_, id, _)| StatementId(id.clone()))
            .collect();
        if !draft.is_empty() {
            for id in docs.keys().filter(|x| cited(&draft, x.as_str())) {
                focus.insert(id.clone());
            }
            for id in s
                .statements
                .keys()
                .filter(|id| within(s, id, scope) && cited(&draft, id.as_str()))
            {
                statements.insert(id.clone());
            }
        }
        for st in statements.iter().filter_map(|id| s.statements.get(id)) {
            for e in &st.evidence {
                if e.stance == Stance::Supports {
                    focus.insert(e.source.clone());
                }
            }
        }
        focus.retain(|id| docs.contains_key(id));
        Self {
            s,
            texts,
            docs,
            focus,
            statements,
            draft,
            cards: Vec::new(),
        }
    }

    fn evidence(&self, id: &StatementId) -> Option<Citation> {
        let ev = self.s.statements.get(id)?.evidence.iter().find(|e| {
            e.stance == Stance::Supports
                && self.docs.contains_key(&e.source)
                && !e.quote.trim().is_empty()
        })?;
        Some(Citation {
            source: ev.source.clone(),
            statement: Some(id.clone()),
            quote: ev.quote.clone(),
        })
    }

    fn offer(
        &mut self,
        kind: SignalKind,
        ids: &[StatementId],
        question: String,
        explanation: String,
        commitment: Option<String>,
    ) {
        let Some(support) = ids
            .iter()
            .map(|id| self.evidence(id))
            .collect::<Option<Vec<_>>>()
        else {
            return;
        };
        let relevance = support
            .iter()
            .filter(|q| self.focus.contains(&q.source))
            .count()
            + ids.iter().filter(|x| self.statements.contains(x)).count();
        if relevance == 0 {
            return;
        }
        let card = Card::new(kind, question, explanation, support, commitment);
        if !card.covered(&self.draft) {
            self.cards.push((relevance, card));
        }
    }

    fn signals(&mut self, a: &Analysis<'_>, bundles: &[pack::WitnessBundle]) {
        use SignalKind::*;
        let already = |ids: &[StatementId]| {
            !self.draft.is_empty()
                && bundles.iter().any(|b| {
                    b.kind == pack::BundleKind::Tension
                        && b.sides.len() == ids.len()
                        && b.sides.iter().all(|side| ids.contains(&side.statement))
                        && pack::covered_by(&self.draft, b)
                })
        };
        let mut obstructions = Vec::new();
        for c in a.gauge.conflicts.iter().filter(|c| c.assumption_cost == 0) {
            if !already(&c.statements) {
                obstructions.push((
                    &c.statements,
                    "Which reading uses a different period, basis or unit?".into(),
                    c.arithmetic.clone(),
                ));
            }
        }
        for f in &a.balances.findings {
            if f.assumption_cost == 0
                && f.proof.as_ref().is_some_and(|p| p.verify())
                && !already(&f.statements)
            {
                obstructions.push((
                    &f.statements,
                    format!("How do these figures reconcile for {}?", f.title),
                    f.arithmetic.clone(),
                ));
            }
        }
        for (ids, q, e) in obstructions {
            self.offer(E1, ids, q, e, None);
        }
        for h in &a.holes.holes {
            if !h.feasible.lo.is_finite() || !h.feasible.hi.is_finite() {
                continue;
            }
            self.offer(
                E2,
                &h.licensed_by,
                format!("What is the missing value for {}?", h.missing),
                format!(
                    "The other readings imply [{}, {}] {}.",
                    h.feasible.lo, h.feasible.hi, h.unit
                ),
                Some(h.commitment.clone()),
            );
        }
        for (kind, signals) in [
            (E2, &a.balances.missing),
            (E3, &a.balances.residuals),
            (E4, &a.balances.flips),
        ] {
            for x in signals {
                self.offer(
                    kind,
                    &x.statements,
                    x.question.clone(),
                    x.arithmetic.clone(),
                    x.commitment.clone(),
                );
            }
        }
        for r in &a.contrasts.reversals {
            self.offer(
                E5,
                &r.statements,
                format!("Why does total {} move against every subgroup?", r.metric),
                r.explanation(),
                None,
            );
        }
    }

    fn linked(&mut self, a: &Analysis<'_>, scope: Option<&InquiryId>) {
        let mut links = BTreeMap::<SourceId, Vec<(usize, String, Citation)>>::new();
        let used: BTreeSet<_> = self
            .focus
            .iter()
            .filter_map(|id| self.docs.get(id))
            .collect();
        let dark = |id: &SourceId| self.docs.get(id).is_some_and(|key| !used.contains(key));
        let draft_ids = printed_identifiers(&self.draft);
        for (token, docs) in &a.index.quotient.doc_identifiers {
            let distinct: BTreeSet<_> = docs.iter().filter_map(|d| self.docs.get(d)).collect();
            if distinct.len() < 2
                || !(draft_ids.contains(token) || docs.iter().any(|x| self.focus.contains(x)))
            {
                continue;
            }
            for doc in docs.iter().filter(|x| dark(x)) {
                let quote = self
                    .texts
                    .get(doc)
                    .and_then(|text| text.lines().find(|l| cited(l, token)))
                    .map(|line| Citation {
                        source: doc.clone(),
                        statement: None,
                        quote: line.trim().into(),
                    })
                    .or_else(|| {
                        self.s
                            .statements
                            .values()
                            .filter(|st| within(self.s, &st.id, scope))
                            .filter_map(|st| self.evidence(&st.id))
                            .find(|q| q.source == *doc && cited(&q.quote, token))
                    });
                if let Some(q) = quote {
                    links
                        .entry(doc.clone())
                        .or_default()
                        .push((2, token.clone(), q));
                }
            }
        }
        let mut entities = BTreeMap::<EntityId, BTreeMap<SourceId, Citation>>::new();
        let mut note = |entity: &EntityId, st: &StatementId| {
            if within(self.s, st, scope)
                && let Some(q) = self.evidence(st)
            {
                entities
                    .entry(a.index.quotient.entity(entity).clone())
                    .or_default()
                    .entry(q.source.clone())
                    .or_insert(q);
            }
        };
        for m in self.s.measurements.values() {
            note(&m.entity, &m.statement);
        }
        for (statement, entity) in &self.s.mentions {
            note(entity, statement);
        }
        for link in self.s.links.values() {
            note(&link.src, &link.statement);
            note(&link.dst, &link.statement);
        }
        for (entity, docs) in entities {
            let Some(who) = self.s.entities.get(&entity) else {
                continue;
            };
            if !docs.keys().any(|x| self.focus.contains(x)) && !cited(&self.draft, &who.name) {
                continue;
            }
            for (doc, q) in docs.into_iter().filter(|(doc, _)| dark(doc)) {
                links.entry(doc).or_default().push((1, who.name.clone(), q));
            }
        }
        let mut seen = BTreeSet::new();
        for (id, mut reasons) in links {
            let Some(key) = self.docs.get(&id) else {
                continue;
            };
            if !seen.insert(key) {
                continue;
            }
            reasons.sort_by_key(|r| std::cmp::Reverse(r.0));
            let score = reasons.iter().map(|r| r.0).sum();
            let (_, name, support) = reasons.remove(0);
            let title = self
                .s
                .sources
                .get(&id)
                .map_or(id.as_str(), |src| src.title.as_str());
            let card = Card::new(
                SignalKind::E6,
                format!("Does {title} [{id}] change the reading of {name}?"),
                format!("This document also refers to {name}."),
                vec![support],
                None,
            );
            if !card.covered(&self.draft) {
                self.cards.push((score, card));
            }
        }
    }

    fn select(mut self, cap: usize) -> Vec<Card> {
        self.cards.sort_by(|(a, x), (b, y)| {
            (x.kind, std::cmp::Reverse(a), &x.id).cmp(&(y.kind, std::cmp::Reverse(b), &y.id))
        });
        let mut counts = BTreeMap::<_, usize>::new();
        let mut selected = Vec::new();
        let mut left = cap.saturating_sub(estimated_tokens(HEADING));
        let mut seen = BTreeSet::new();
        for (_, card) in self.cards {
            if selected.len() >= MAX_CARDS {
                break;
            }
            let count = counts.entry(card.kind).or_default();
            if *count >= PER_KIND || card.tokens > left || !seen.insert(card.id.clone()) {
                continue;
            }
            *count += 1;
            left -= card.tokens;
            selected.push(card);
        }
        selected
    }
}

/// Compile the ordinary packet first. Its obligations are immutable. Only
/// spare space above the protected relevance floor can pay for expansion.
pub fn compile_packet(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
    request: Request<'_>,
    expand: bool,
) -> Result<Packet, String> {
    let analysis = Analysis::new(s, scope, texts)?;
    let bundles = pack::bundles_from(s, scope, &analysis);
    let mut packet = pack::compile_packet(
        request.query,
        request.ranked.iter().cloned(),
        &bundles,
        request.budget,
    );
    if !expand {
        return Ok(packet);
    }
    let free = packet
        .budget
        .saturating_sub(packet.reserved_for_relevance + packet.bundles.tokens_used);
    let cap = MAX_TOKENS.min(packet.budget / 5).min(free);
    if cap <= estimated_tokens(HEADING) {
        return Ok(packet);
    }
    let mut reader = Reader::new(s, texts, scope, request);
    reader.signals(&analysis, &bundles);
    reader.linked(&analysis, scope);
    let expansion = reader.select(cap);
    if !expansion.is_empty() {
        let cost = tokens(&expansion);
        packet.expansion = expansion;
        packet.tokens_used = packet.bundles.tokens_used + cost;
        packet.relevant.clear();
        for (kind, id, text) in request.ranked {
            let tokens = estimated_tokens(&format!("- [{id}] {text}\n")).max(1);
            if tokens <= packet.budget - packet.tokens_used {
                packet.tokens_used += tokens;
                packet.relevant.push(pack::RelevantPassage {
                    kind: kind.clone(),
                    id: id.clone(),
                    text: text.clone(),
                    tokens,
                });
            }
        }
    }
    Ok(packet)
}

/// Standalone frontier uses the very same limits and visible evidence as pack.
pub fn compute_cards(
    s: &State,
    scope: Option<&InquiryId>,
    texts: &BTreeMap<SourceId, String>,
    request: Request<'_>,
) -> Result<Vec<Card>, String> {
    Ok(compile_packet(s, scope, texts, request, true)?.expansion)
}
