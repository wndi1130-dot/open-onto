//! Evidence-bound record sets, including records printed as child subjects.
use super::*;
use crate::role::{Role, canonical_key, keys};

pub(super) fn excluded(text: &str) -> bool {
    let words = crate::horizon::normalized(text);
    words.contains("non exclusive")
        || words.contains("nonexclusive")
        || words.split_whitespace().any(|w| w.starts_with("overlap"))
}

pub(super) fn unsafe_part(s: &State, r: &Reading<'_>) -> bool {
    excluded(crate::causal::name(s, &r.m.entity))
        || excluded(&r.m.metric)
        || s.statements.get(&r.m.statement).is_some_and(|st| {
            excluded(&st.text)
                || st
                    .evidence
                    .iter()
                    .any(|e| e.stance == Stance::Supports && excluded(&e.quote))
        })
}

fn identifiers(text: &str) -> BTreeSet<String> {
    keys(text, &[])
        .into_iter()
        .filter(|w| w.contains(['-', '_']))
        .map(|w| canonical_key(&w))
        .collect()
}

fn record(s: &State, r: &Reading<'_>, child: bool, own: &BTreeSet<String>) -> Option<String> {
    let mut ids = identifiers(&r.m.metric);
    if child {
        ids.extend(identifiers(crate::causal::name(s, &r.m.entity)));
    }
    if let Role::Record(k) = &r.role {
        ids.insert(k.canonical.clone());
    }
    ids.retain(|id| !own.contains(id));
    if ids.len() == 1 {
        ids.pop_first()
    } else {
        None
    }
}

fn ordered_ids(a: &EntityId, b: &EntityId) -> (EntityId, EntityId) {
    if a <= b {
        (a.clone(), b.clone())
    } else {
        (b.clone(), a.clone())
    }
}

pub(super) struct Owners<'a> {
    s: &'a State,
    texts: &'a BTreeMap<SourceId, String>,
    norm_texts: std::cell::RefCell<BTreeMap<SourceId, String>>,
    parts: Parts,
    names: BTreeMap<EntityId, Vec<String>>,
    anchored_pairs: BTreeSet<(EntityId, EntityId)>,
}

impl<'a> Owners<'a> {
    pub(super) fn new(
        s: &'a State,
        scope: Option<&InquiryId>,
        index: &Index<'_>,
        texts: &'a BTreeMap<SourceId, String>,
    ) -> Self {
        let mut names = BTreeMap::<EntityId, Vec<String>>::new();
        for id in s.entities.keys() {
            let raw = crate::causal::name(s, id);
            let name = crate::horizon::normalized(raw);
            let qid = index.quotient.entity(id).clone();
            if !name.is_empty() {
                let padded = format!(" {name} ");
                let entry = names.entry(qid).or_default();
                if !entry.contains(&padded) {
                    entry.push(padded);
                }
            }
        }
        // Precompute structurally forbidden pairs once in O(I + L + P):
        // DistinctFrom, PartOf/IsA/Contrasts links, and PartOf parent/part/siblings.
        let parts = quantity::partitions(s, scope, &index.quotient);
        let mut forbidden = BTreeSet::<(EntityId, EntityId)>::new();
        for i in s.identities.values() {
            if i.relation == IdentityRelation::DistinctFrom {
                let qa = index.quotient.entity(&i.a);
                let qb = index.quotient.entity(&i.b);
                if qa != qb {
                    forbidden.insert(ordered_ids(qa, qb));
                }
            }
        }
        for l in s.links.values() {
            if matches!(
                l.family,
                LinkFamily::PartOf | LinkFamily::IsA | LinkFamily::Contrasts
            ) {
                let qa = index.quotient.entity(&l.src);
                let qb = index.quotient.entity(&l.dst);
                if qa != qb {
                    forbidden.insert(ordered_ids(qa, qb));
                }
            }
        }
        for (p, ps) in &parts {
            let pv: Vec<&EntityId> = ps.iter().collect();
            for &child in &pv {
                if p != child {
                    forbidden.insert(ordered_ids(p, child));
                }
            }
            for i in 0..pv.len() {
                for j in (i + 1)..pv.len() {
                    if pv[i] != pv[j] {
                        forbidden.insert(ordered_ids(pv[i], pv[j]));
                    }
                }
            }
        }

        let mut anchored_pairs = BTreeSet::new();
        let mut link_pair = |left: EntityId, right: EntityId| {
            if left == right {
                return;
            }
            let pair = ordered_ids(&left, &right);
            if !anchored_pairs.insert(pair) {
                return;
            }
            let left_names = names.get(&left).cloned().unwrap_or_default();
            let right_names = names.get(&right).cloned().unwrap_or_default();
            let l_entry = names.entry(left).or_default();
            for n in &right_names {
                if !l_entry.contains(n) {
                    l_entry.push(n.clone());
                }
            }
            let r_entry = names.entry(right).or_default();
            for n in &left_names {
                if !r_entry.contains(n) {
                    r_entry.push(n.clone());
                }
            }
        };

        let ext_id_clash = |xs: &[&Entity], ys: &[&Entity]| {
            xs.iter().any(|x| {
                !x.external_ids.is_empty()
                    && ys.iter().any(|y| {
                        !y.external_ids.is_empty()
                            && x.external_ids.iter().any(|(k, v)| {
                                y.external_ids.get(k).is_some_and(|ov| {
                                    !v.trim().is_empty()
                                        && !ov.trim().is_empty()
                                        && !v.trim().eq_ignore_ascii_case(ov.trim())
                                })
                            })
                    })
            })
        };

        // 1) Link distinct EntityIds sharing the exact same normalized full name
        //    unless structurally forbidden or carrying conflicting external_ids.
        let mut by_full_name = BTreeMap::<String, Vec<&Entity>>::new();
        let mut bare_heads = BTreeMap::<String, Vec<&Entity>>::new();
        let mut coded_heads = BTreeMap::<String, Vec<(&Entity, &str)>>::new();
        for e in s.entities.values() {
            let trimmed = e.name.trim();
            if trimmed.is_empty() {
                continue;
            }
            let norm_full = crate::horizon::normalized(trimmed);
            if norm_full.len() >= 3 {
                by_full_name.entry(norm_full).or_default().push(e);
            }
            if let Some((head, tail)) = trimmed.strip_suffix(')').and_then(|v| v.rsplit_once('(')) {
                let h = head.trim();
                let t = tail.trim();
                if !h.is_empty() && !t.is_empty() {
                    coded_heads
                        .entry(crate::horizon::normalized(h))
                        .or_default()
                        .push((e, t));
                }
            } else if !trimmed.contains(['(', ')']) {
                bare_heads
                    .entry(crate::horizon::normalized(trimmed))
                    .or_default()
                    .push(e);
            }
        }

        for group in by_full_name.values() {
            if group.len() < 2 {
                continue;
            }
            let roots: Vec<EntityId> = group
                .iter()
                .map(|e| index.quotient.entity(&e.id).clone())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            if roots.len() < 2 || ext_id_clash(group, group) {
                continue;
            }
            for i in 0..roots.len() {
                for j in (i + 1)..roots.len() {
                    if !forbidden.contains(&ordered_ids(&roots[i], &roots[j])) {
                        link_pair(roots[i].clone(), roots[j].clone());
                    }
                }
            }
        }

        // 2) Document-witnessed bare-vs-code aliases: handles header-introduced codes like
        //    "Entity ID: Facility (W05X)" co-printed with bare "Facility" in the same source.
        //    Strictly forbids competing parenthetical qualifiers (e.g. "Plant (North)" vs "Plant (South)").
        let has_co_print = |haystack: &str, bare: &str, full: &str| {
            haystack.contains(full)
                && haystack
                    .match_indices(bare)
                    .any(|(pos, _)| !haystack[pos..].starts_with(full))
        };
        for (norm_head, forms) in coded_heads {
            if norm_head.len() < 3 {
                continue;
            }
            let Some(bare_list) = bare_heads.get(&norm_head) else {
                continue;
            };
            let codes: BTreeSet<&str> = forms.iter().map(|(_, c)| *c).collect();
            if codes.len() != 1 {
                continue;
            }
            let Some(&code) = codes.iter().next() else {
                continue;
            };
            if !(3..=8).contains(&code.len())
                || !code.bytes().any(|b| b.is_ascii_uppercase())
                || !code
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
                || code.bytes().all(|b| matches!(b, b'I' | b'V' | b'X'))
            {
                continue;
            }
            let letters_only = code.bytes().all(|b| b.is_ascii_uppercase());
            let witnessed = letters_only
                || bare_list.iter().any(|bare| {
                    bare.external_ids.values().any(|v| v.trim() == code)
                        || bare.aliases.iter().any(|a| a.trim() == code)
                })
                || bare_list.iter().any(|bare| {
                    let bn = bare.name.trim();
                    let full = format!("{bn} ({code})");
                    texts.values().any(|doc| has_co_print(doc, bn, &full))
                        || s.statements.values().any(|st| {
                            has_co_print(&st.text, bn, &full)
                                || st
                                    .evidence
                                    .iter()
                                    .any(|ev| has_co_print(&ev.quote, bn, &full))
                        })
                });
            if !witnessed {
                continue;
            }
            let coded_ents: Vec<&Entity> = forms.iter().map(|(e, _)| *e).collect();
            if ext_id_clash(bare_list, &coded_ents) {
                continue;
            }
            let bare_roots: Vec<EntityId> = bare_list
                .iter()
                .map(|e| index.quotient.entity(&e.id).clone())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            let coded_roots: Vec<EntityId> = coded_ents
                .iter()
                .map(|e| index.quotient.entity(&e.id).clone())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            for a in &bare_roots {
                for b in &coded_roots {
                    if a != b && !forbidden.contains(&ordered_ids(a, b)) {
                        link_pair(a.clone(), b.clone());
                    }
                }
            }
        }
        Self {
            s,
            texts,
            norm_texts: std::cell::RefCell::new(BTreeMap::new()),
            parts,
            names,
            anchored_pairs,
        }
    }

    pub(super) fn same_owner(&self, a: &EntityId, b: &EntityId) -> bool {
        a == b || self.anchored_pairs.contains(&ordered_ids(a, b))
    }

    fn mentions_entity(&self, owner: &EntityId, st: &Statement) -> bool {
        let mentions_norm = |phrase: &str| {
            self.names
                .get(owner)
                .is_some_and(|names| names.iter().any(|name| phrase.contains(name)))
        };
        let mentions_source = |source: &SourceId| -> bool {
            let mut cache = self.norm_texts.borrow_mut();
            if let Some(phrase) = cache.get(source) {
                return mentions_norm(phrase);
            }
            let Some(text) = self.texts.get(source) else {
                return false;
            };
            let phrase = format!(" {} ", crate::horizon::normalized(text));
            let hit = mentions_norm(&phrase);
            cache.insert(source.clone(), phrase);
            hit
        };
        let mentions =
            |text: &str| mentions_norm(&format!(" {} ", crate::horizon::normalized(text)));
        mentions(&st.text)
            || st.evidence.iter().any(|e| {
                e.stance == Stance::Supports
                    && (mentions(&e.quote)
                        || mentions_source(&e.source)
                        || self
                            .s
                            .sources
                            .get(&e.source)
                            .is_some_and(|src| mentions(&src.title)))
            })
    }

    fn owns_leg(
        &self,
        parent: &EntityId,
        child: &EntityId,
        r: &Reading<'_>,
        cited: bool,
        record_id: &str,
    ) -> bool {
        if self.same_owner(parent, child) {
            return true;
        }
        let Some(st) = self.s.statements.get(&r.m.statement) else {
            return false;
        };
        // When an explicitly listed record key uses a metric/record label as its extracted
        // entity (e.g. `Ticket WB-01` or the metric name itself), an unrelated document's
        // `part_of` link on that concept/label must not steal ownership away from a source
        // that verbatim names `parent` and does not name any competing owner.
        if cited {
            let child_raw = crate::causal::name(self.s, child);
            let child_norm = crate::horizon::normalized(child_raw);
            let metric_norm = crate::horizon::normalized(&r.m.metric);
            let is_label_entity = (!metric_norm.is_empty() && child_norm == metric_norm)
                || identifiers(child_raw).contains(record_id);
            if is_label_entity && self.mentions_entity(parent, st) {
                let rival_in_doc = self.parts.iter().any(|(p, parts)| {
                    !self.same_owner(parent, p)
                        && parts.contains(child)
                        && self.mentions_entity(p, st)
                });
                if !rival_in_doc {
                    return true;
                }
            }
        }
        for (p, parts) in &self.parts {
            if self.same_owner(parent, p) && parts.contains(child) {
                return disjoint(&self.parts, p);
            }
        }
        if self
            .parts
            .iter()
            .any(|(p, parts)| !self.same_owner(parent, p) && parts.contains(child))
        {
            return false;
        }
        self.mentions_entity(parent, st)
    }

    fn owns(&self, parent: &EntityId, child: &EntityId, r: &Reading<'_>) -> bool {
        self.owns_leg(parent, child, r, false, "")
    }

    pub(super) fn operand(&self, n: &Node<'_>, base: &Slot, result: &str, op: &str) -> bool {
        let k = n.k;
        let key = canonical_key(op);
        let own = identifiers(crate::causal::name(self.s, &base.entity));
        let child = !self.same_owner(&k.entity, &base.entity);
        k.metric == result
            && k.period == base.period
            && (k.basis == base.basis || (actual(&k.basis) && actual(&base.basis)))
            && k.arm == base.arm
            && k.cohort == base.cohort
            && k.net_of == base.net_of
            && n.support.iter().all(|r| {
                !unsafe_part(self.s, r)
                    && (record(self.s, r, child, &own).as_ref() == Some(&key)
                        || (child
                            && k.record.is_none()
                            && canonical_key(crate::causal::name(self.s, &k.entity)) == key))
                    && self.owns(&base.entity, &k.entity, r)
            })
    }
}

fn stem(metric: &str) -> Vec<String> {
    metric
        .split(|c: char| !c.is_alphanumeric() && c != '-')
        .filter(|w| !w.is_empty() && identifiers(w).is_empty() && !crate::role::year_label(w))
        .flat_map(|w| w.split('-'))
        .map(str::to_lowercase)
        .filter(|w| {
            !AGGREGATE_WORDS.contains(&w.as_str())
                && !matches!(
                    w.as_str(),
                    "summary"
                        | "domestic"
                        | "foreign"
                        | "audited"
                        | "verified"
                        | "official"
                        | "voucher"
                        | "invoice"
                        | "ticket"
                        | "record"
                        | "log"
                        | "credit"
                        | "note"
                        | "adjustment"
                        | "deduction"
                        | "from"
                        | "unit"
                )
        })
        .collect()
}

fn family(a: &str, b: &str, listed: bool) -> bool {
    let x = stem(a);
    let y = stem(b);
    if x.is_empty() || y.is_empty() {
        return listed
            && [a, b].into_iter().any(|raw| {
                let low = raw.to_ascii_lowercase();
                low.contains("credit") || low.contains("adjustment") || low.contains("deduction")
            });
    }
    x == y
        || (listed && x.iter().any(|w| y.contains(w)))
        || [(a, &y), (b, &x)].into_iter().any(|(raw, other)| {
            raw.strip_suffix(')')
                .and_then(|t| t.rsplit_once('('))
                .is_some_and(|(base, tag)| {
                    let tag = tag.to_lowercase();
                    (2..=8).contains(&tag.len())
                        && tag.chars().all(char::is_alphabetic)
                        && (other.contains(&tag) || stem(base) == *other)
                })
        })
}

// Never infer missing identifiers from the observed numeric sum.
#[derive(Default)]
struct Listing {
    expected: BTreeSet<String>,
    minus: BTreeSet<String>,
    bounded: bool,
}

fn listing(text: &str, own: &BTreeSet<String>) -> Option<Listing> {
    let mut list = Listing::default();
    let mut prior: Option<String> = None;
    let mut just_saw_id = false;
    let mut through = false;
    let mut minus_budget: u8 = 0;

    let mut i = 0;
    let bytes = text.as_bytes();
    let mut tokens: Vec<(&str, bool)> = Vec::new();
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let b = bytes[i];
        if matches!(b, b',' | b';' | b'(' | b')' | b'/') {
            tokens.push((&text[i..i + 1], true));
            i += 1;
            continue;
        }
        let start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && !matches!(bytes[i], b',' | b';' | b'(' | b')' | b'/')
        {
            i += 1;
        }
        tokens.push((&text[start..i], false));
    }

    for (raw_tok, is_delim) in tokens {
        if is_delim {
            if matches!(raw_tok, "," | ";" | ")") {
                through = false;
                minus_budget = 0;
            }
            if matches!(raw_tok, "(" | ")" | "," | ";" | "/") {
                just_saw_id = false;
            }
            continue;
        }
        let word = raw_tok.trim_matches(|c: char| !c.is_alphanumeric());
        if word.is_empty() {
            through = false;
            just_saw_id = false;
            continue;
        }
        let low_word = word.to_ascii_lowercase();
        match low_word.as_str() {
            "through" | "to" if just_saw_id && prior.is_some() => {
                through = true;
                just_saw_id = false;
                minus_budget = 0;
                continue;
            }
            "less" | "minus" | "deduct" => {
                through = false;
                just_saw_id = false;
                minus_budget = 3;
                continue;
            }
            "than" => {
                // "less than" is a comparison phrase, not subtraction of a following record.
                minus_budget = 0;
                through = false;
                just_saw_id = false;
                continue;
            }
            "and" | "plus" | "or" => {
                through = false;
                minus_budget = 0;
                just_saw_id = false;
                continue;
            }
            _ => {}
        }
        let ids: Vec<String> = identifiers(word).into_iter().collect();
        if ids.is_empty() {
            // Non-identifier prose cancels pending range and consumes subtraction proximity budget.
            through = false;
            just_saw_id = false;
            minus_budget = minus_budget.saturating_sub(1);
            continue;
        }
        for id in ids {
            if own.contains(&id) {
                through = false;
                just_saw_id = false;
                continue;
            }
            if !list.expected.insert(id.clone()) {
                return None;
            }
            if through {
                let start = prior.as_ref()?;
                let prefix = key_family(start);
                if prefix != key_family(&id) {
                    return None;
                }
                let lo = start[prefix.len()..].parse::<u32>().ok()?;
                let hi = id[prefix.len()..].parse::<u32>().ok()?;
                if hi <= lo || hi - lo > 100 {
                    return None;
                }
                for n in lo + 1..hi {
                    if !list.expected.insert(format!("{prefix}{n}")) {
                        return None;
                    }
                }
                list.bounded = true;
                through = false;
            }
            if minus_budget > 0 {
                list.minus.insert(id.clone());
                minus_budget = 0;
            }
            prior = Some(id);
            just_saw_id = true;
        }
    }
    let low = text.to_ascii_lowercase();
    list.bounded |= list.expected.len() >= 2
        && (low.split_whitespace().any(|w| w == "across")
            || low.contains("sum of")
            || low.contains("incorporating")
            || low.contains("comprising")
            || low.contains("consisting of"));
    if low.contains("among others") || low.contains("including") {
        return None;
    }
    Some(list)
}

fn actual(basis: &str) -> bool {
    !basis.is_empty()
        && facet::reality(basis).is_empty()
        && !basis
            .split_whitespace()
            .any(|w| matches!(w, "plan" | "plans"))
}

fn sum_kind_shape(k: &Slot, unit: &str) -> bool {
    matches!(k.kind, "stock" | "flow")
        && k.per.is_empty()
        && (units::currency_shape(unit)
            || count_noun(unit)
            || bare_count(unit)
            || (k.dim.custom.is_empty()
                && matches!(k.dim.si, [0, 1, 0, 0, 0, 0, 0] | [3, 0, 0, 0, 0, 0, 0])))
}

fn sum_kind(k: &Slot, unit: &str) -> bool {
    k.net_of.is_empty() && sum_kind_shape(k, unit)
}

fn strip_consolidated(basis: &str, period: &str) -> Option<String> {
    if !basis.split_whitespace().any(|w| w == "consolidated") {
        return None;
    }
    let p_low = period.trim().to_ascii_lowercase();
    let core = basis
        .split_whitespace()
        .filter(|w| *w != "consolidated" && (p_low.is_empty() || *w != p_low))
        .collect::<Vec<_>>()
        .join(" ");
    (!core.is_empty() && core != basis).then_some(core)
}

fn is_conflicting_basis_tail(tail: &str) -> bool {
    let low = tail.to_ascii_lowercase();
    !crate::facet::reality(&low).is_empty()
        || low.split_whitespace().any(|w| {
            matches!(
                w,
                "pro"
                    | "forma"
                    | "adjusted"
                    | "adj"
                    | "non"
                    | "gaap"
                    | "ifrs"
                    | "restated"
                    | "unaudited"
                    | "preliminary"
                    | "management"
                    | "constant"
                    | "currency"
                    | "fcst"
                    | "forecast"
                    | "budget"
                    | "estimate"
                    | "est"
                    | "guidance"
                    | "target"
                    | "plan"
                    | "projected"
                    | "proj"
            )
        })
}

fn net_of_record_ids(
    item: &str,
    expected: &BTreeSet<String>,
    own: &BTreeSet<String>,
) -> Option<BTreeSet<String>> {
    let mut found = identifiers(item);
    if found.is_empty()
        && let Some(id) = spaced_listed_id(item, expected, own)
    {
        found.insert(id);
    }
    if found.is_empty() || !found.is_subset(expected) {
        return None;
    }
    // Reject items that combine a record ID with extra unindexed deductions or
    // relational prepositions (e.g., "CN-01 and withholding tax", "returns on INV-01").
    let norm = crate::horizon::normalized(item);
    let mut rem_words = Vec::new();
    for tok in norm.split_whitespace() {
        let key_norm = canonical_key(tok);
        if found.contains(&key_norm)
            || found.iter().any(|id| {
                let id_low = id.to_ascii_lowercase();
                let id_clean = id_low.replace('-', "");
                id_clean == tok
                    || id_low.split('-').any(|seg| seg == tok)
                    || (id_clean.starts_with(tok) && tok.bytes().all(|b| b.is_ascii_alphabetic()))
                    || (id_clean.ends_with(tok) && tok.bytes().all(|b| b.is_ascii_digit()))
            })
        {
            continue;
        }
        rem_words.push(tok);
    }
    let allowed = |w: &str| {
        matches!(
            w,
            "credit"
                | "note"
                | "memo"
                | "debit"
                | "voucher"
                | "invoice"
                | "ticket"
                | "record"
                | "adjustment"
                | "deduction"
                | "rebate"
                | "refund"
                | "no"
                | "number"
        )
    };
    if rem_words.iter().all(|w| allowed(w)) {
        Some(found)
    } else {
        None
    }
}

fn spaced_listed_id(
    text: &str,
    expected: &BTreeSet<String>,
    own: &BTreeSet<String>,
) -> Option<String> {
    let toks: Vec<&str> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect();
    let mut found = BTreeSet::new();
    for win in toks.windows(2) {
        if win[0].len() >= 2
            && win[0].bytes().all(|b| b.is_ascii_alphabetic())
            && !win[1].is_empty()
            && win[1].bytes().all(|b| b.is_ascii_digit())
        {
            let cand = canonical_key(&format!("{}-{}", win[0], win[1]));
            if !own.contains(&cand) && expected.contains(&cand) {
                found.insert(cand);
            }
        }
    }
    if found.len() == 1 {
        found.pop_first()
    } else {
        None
    }
}

fn plan(owners: &Owners<'_>, index: &Index<'_>, n: &Node<'_>) -> Option<Plan> {
    let s = owners.s;
    let k = n.k;
    let unit = index.quotient.effective_unit(n.m());
    if k.record.is_some() || !sum_kind_shape(k, unit) || n.support.len() != 1 || unsafe_part(s, n.r)
    {
        return None;
    }
    let st = s.statements.get(&n.m().statement)?;
    let doc = only_source(st)?;
    let own = identifiers(crate::causal::name(s, &k.entity));
    let quote = st
        .evidence
        .iter()
        .filter(|e| e.stance == Stance::Supports)
        .map(|e| e.quote.as_str())
        .find(|q| q.contains(&n.m().raw))
        .unwrap_or(&st.text);
    let clause = quote
        .split([';', '\n'])
        .find(|t| t.contains(&n.m().raw))
        .unwrap_or(quote);
    let mut list = listing(clause, &own)?;
    if list.expected.is_empty() && st.text != quote {
        list = listing(&st.text, &own)?;
    }
    if !k.net_of.is_empty() {
        let mut net_ids = BTreeSet::new();
        for item in &n.m().net_of {
            let found = net_of_record_ids(item, &list.expected, &own)?;
            net_ids.extend(found);
        }
        if net_ids.is_empty() || !net_ids.is_subset(&list.expected) {
            return None;
        }
        list.minus.extend(net_ids);
    }
    if !(aggregate(&n.m().metric) || matches!(n.r.role, Role::Aggregate(_)) || list.bounded) {
        return None;
    }
    let mut records = BTreeMap::new();
    let parts = owners.parts.get(&k.entity);
    let mut linked = BTreeSet::new();
    let mut same_doc = true;
    let mut bases = BTreeSet::new();
    let mut evidence = BTreeSet::new();
    for (src, readings) in &index.slots {
        if src.period != k.period
            || src.arm != k.arm
            || src.cohort != k.cohort
            || !matches!(src.kind, "stock" | "flow")
            || !src.net_of.is_empty()
            || !src.per.is_empty()
        {
            continue;
        }
        for r in readings {
            if r.m.id == n.m().id || matches!(r.role, Role::Aggregate(_)) {
                continue;
            }
            let part = parts.is_some_and(|ps| ps.contains(&src.entity));
            let child = !owners.same_owner(&src.entity, &k.entity);
            let id = match record(s, r, child, &own) {
                Some(id) => id,
                None if !list.expected.is_empty() => {
                    if let Some(id) = spaced_listed_id(&r.m.metric, &list.expected, &own) {
                        id
                    } else if !list.bounded
                        && part
                        && src.basis != k.basis
                        && identifiers(crate::causal::name(s, &src.entity)).is_empty()
                    {
                        format!("@{}", src.entity.0)
                    } else {
                        continue;
                    }
                }
                None if part
                    && src.basis != k.basis
                    && identifiers(crate::causal::name(s, &src.entity)).is_empty() =>
                {
                    format!("@{}", src.entity.0)
                }
                None => continue,
            };
            let cited = list.expected.contains(&id);
            if !owners.owns_leg(&k.entity, &src.entity, r, cited, &id)
                || !(src.metric == k.metric || family(&r.m.metric, &n.m().metric, cited))
            {
                continue;
            }
            if unsafe_part(s, r) || records.contains_key(&id) {
                return None;
            }
            if part {
                linked.insert(&src.entity);
            }
            let same_doc_leg = s.statements.get(&r.m.statement).and_then(only_source) == Some(doc);
            let same_doc_consolidated = same_doc_leg
                && (k.basis == "consolidated"
                    || k.basis.split_whitespace().any(|w| w == "consolidated")
                    || k.basis.split(';').any(|part| part.trim() == src.basis));
            let k_core_basis = strip_consolidated(&k.basis, &k.period);
            let cited_consolidated = cited
                && k_core_basis.as_deref().is_some_and(|core| {
                    src.basis == core
                        || src
                            .basis
                            .strip_prefix(core)
                            .and_then(|t| t.strip_prefix(' '))
                            .is_some_and(|t| !is_conflicting_basis_tail(t))
                })
                && facet::reality(&src.basis) == facet::reality(&k.basis)
                && !crate::induced::stage_veto(s, index, src, &k.basis)
                && !crate::induced::stage_veto(s, index, k, &src.basis);
            if src.basis != k.basis
                && !same_doc_consolidated
                && !cited_consolidated
                && (!index.quotient.basis_printed(r.m)
                    || !index.quotient.basis_printed(n.m())
                    || crate::induced::stage_veto(s, index, src, &k.basis)
                    || crate::induced::stage_veto(s, index, k, &src.basis))
            {
                return None;
            }
            let from = index.quotient.effective_unit(r.m);
            if !sum_kind(src, from)
                || (src.dim != k.dim
                    && !(units::currency_shape(from) && units::currency_shape(unit)))
            {
                return None;
            }
            bases.insert(&src.basis);
            let mut leg = Leg::hull(&[r]).ok()?;
            leg.record_key = Some(id.clone());
            if src.dim != k.dim {
                let rate = crate::transport::rate(s, index, src, k).ok()?;
                leg.fine = leg.fine.mul(rate.fine).ok()?;
                leg.coarse = leg.coarse.mul(rate.coarse).ok()?;
                let rate_label = rate
                    .measurement
                    .as_ref()
                    .map_or(rate.statement.0.as_str(), |m| m.0.as_str());
                evidence.insert(format!("transported via stated rate {rate_label}"));
                if let Some(mid) = rate.measurement {
                    leg.measurements.push(mid);
                }
                leg.statements.insert(rate.statement);
            }
            let metric = crate::horizon::normalized(&r.m.metric);
            if list.minus.contains(&id) || metric.split_whitespace().any(|w| w == "deduction") {
                if r.m.raw.trim_start().starts_with('+') {
                    return None;
                }
                if leg.fine.lo.n >= 0 {
                    leg.fine = leg.fine.neg().ok()?;
                    leg.coarse = leg.coarse.neg().ok()?;
                }
                leg.deducted = true;
                evidence.insert(format!("deduct {id}"));
            }
            same_doc &= leg
                .statements
                .iter()
                .all(|id| s.statements.get(id).and_then(only_source) == Some(doc));
            records.insert(id, leg);
        }
    }
    if records.len() < 2 {
        return None;
    }
    let ids = records.keys().cloned().collect::<BTreeSet<_>>();
    if !list.expected.is_subset(&ids) || (list.bounded && ids != list.expected) {
        return None;
    }
    if !linked.is_empty()
        && !(list.bounded && ids == list.expected)
        && parts.is_some_and(|ps| ps.len() != linked.len())
    {
        return None;
    }
    let closed = list.bounded || (same_doc && !ids.iter().any(|id| id.starts_with('@')));
    if !closed
        && linked.is_empty()
        && (ids
            .iter()
            .map(|id| key_family(id))
            .collect::<BTreeSet<_>>()
            .len()
            != 1
            || records
                .values()
                .next()
                .is_some_and(|first| records.values().all(|l| l.fine == first.fine)))
    {
        return None;
    }
    let mut witness_only = false;
    for basis in &bases {
        if **basis == k.basis {
            continue;
        }
        if same_doc
            && (k.basis == "consolidated"
                || k.basis.split_whitespace().any(|w| w == "consolidated")
                || k.basis.split(';').any(|part| part.trim() == **basis))
        {
            continue;
        }
        if !actual(basis) || !actual(&k.basis) {
            return None;
        }
        let k_core = strip_consolidated(&k.basis, &k.period);
        let prefix = crate::facet::reality(basis) == crate::facet::reality(&k.basis)
            && (basis
                .strip_prefix(k.basis.as_str())
                .and_then(|t| t.strip_prefix(' '))
                .is_some_and(|t| !is_conflicting_basis_tail(t))
                || k_core.as_deref().is_some_and(|core| {
                    *basis == core
                        || basis
                            .strip_prefix(core)
                            .and_then(|t| t.strip_prefix(' '))
                            .is_some_and(|t| !is_conflicting_basis_tail(t))
                }));
        if bases.len() > 1 && !closed && linked.is_empty() {
            return None;
        }
        witness_only |= !prefix;
        evidence.insert(format!("compare basis {basis} with {}", k.basis));
    }
    let signed = units::currency_shape(unit) || records.values().any(|l| l.fine.lo.n < 0);
    let plan = Plan {
        title: format!("Records of {}", quantity::label(s, k)),
        licence: if linked.is_empty() {
            RollupLicence::RecordKeys
        } else {
            RollupLicence::PartOf
        },
        total: Leg::node(n),
        expected: records.len(),
        legs: records.into_values().collect(),
        closed,
        signed,
        exact: bare_count(unit) || count_noun(unit),
        unit: unit.to_owned(),
        premises: vec![format!(
            "distinct records of the stated total: {}. {}",
            ids.iter().cloned().collect::<Vec<_>>().join(", "),
            evidence.into_iter().collect::<Vec<_>>().join(", ")
        )],
        record_keys: ids.into_iter().filter(|id| !id.starts_with('@')).collect(),
        solved: false,
        certify: false,
    };
    if witness_only && (bases.len() != 1 || !exact_sum(&plan)) {
        return None;
    }
    Some(plan)
}

fn exact_sum(p: &Plan) -> bool {
    let sum = p
        .legs
        .iter()
        .try_fold(Rat::ZERO, |sum, l| sum.add(l.fine.mid()?));
    sum.is_ok_and(|v| p.total.fine.mid() == Ok(v))
}

pub(super) fn extend(
    owners: &Owners<'_>,
    index: &Index<'_>,
    frame: &Frame<'_>,
    plans: &mut Vec<Plan>,
) {
    for n in &frame.nodes {
        // Never allow an incomplete PartOf rollup to stay `closed = true` when the
        // total's own clause explicitly lists more constituent records than the PartOf links.
        if plans
            .iter()
            .any(|old| old.total.measurements.contains(&n.m().id))
            && let Some(st) = owners.s.statements.get(&n.m().statement)
        {
            let own = identifiers(crate::causal::name(owners.s, &n.k.entity));
            let quote = st
                .evidence
                .iter()
                .filter(|e| e.stance == Stance::Supports)
                .map(|e| e.quote.as_str())
                .find(|q| q.contains(&n.m().raw))
                .unwrap_or(&st.text);
            let clause = quote
                .split([';', '\n'])
                .find(|t| t.contains(&n.m().raw))
                .unwrap_or(quote);
            let explicit = listing(clause, &own)
                .filter(|l| !l.expected.is_empty())
                .or_else(|| listing(&st.text, &own));
            if let Some(list) = explicit
                && list.bounded
                && list.expected.len() >= 2
            {
                for old in plans.iter_mut() {
                    if old.total.measurements.contains(&n.m().id)
                        && old.expected < list.expected.len()
                    {
                        old.closed = false;
                        old.expected = list.expected.len();
                    }
                }
            }
        }
        let Some(p) = plan(owners, index, n) else {
            continue;
        };
        let same = |old: &Plan| old.total.measurements.contains(&n.m().id);
        if plans.iter().any(|old| {
            same(old)
                && ((old.closed && old.expected >= p.expected)
                    || (!p.closed && old.legs.len() >= p.legs.len())
                    || old.expected > p.expected)
        }) {
            continue;
        }
        plans.retain(|old| !same(old));
        plans.push(p);
    }
}

pub(super) fn cross_check(
    owners: &Owners<'_>,
    index: &Index<'_>,
    frame: &Frame<'_>,
    plans: &[Plan],
    laws: &[Law],
    out: &mut Report,
) {
    let slots: BTreeMap<_, _> = index
        .slots
        .iter()
        .flat_map(|(k, rs)| rs.iter().map(move |r| (&r.m.id, k)))
        .collect();
    let mut reported = BTreeSet::new();
    // Keep the signed equation and its owner in the evidence without
    // introducing a second rollup or changing the original law's cost.
    let printed = laws.iter().filter_map(|law| {
        let owner = law.owner.as_ref()?;
        if law.kind != LawKind::Sum {
            return None;
        }
        let result = frame.nodes[law.result];
        let sum = law
            .terms
            .iter()
            .try_fold(Rat::ZERO, |acc, &(i, sign)| {
                let value = frame.nodes[i].fine.mid()?;
                if sign == 1 {
                    acc.add(value)
                } else {
                    acc.sub(value)
                }
            })
            .ok()?;
        if result.fine.mid().ok()? != sum || law.vars().any(|i| frame.nodes[i].support.len() != 1) {
            return None;
        }
        let mut statements = frame.statements(law.vars());
        if !statements.contains(owner) {
            statements.push(owner.clone());
        }
        let ids = law
            .vars()
            .map(|i| frame.nodes[i].m().id.clone())
            .collect::<Vec<_>>();
        Some((&law.title, statements, ids))
    });
    let rollups = plans.iter().filter_map(|p| {
        if p.expected != p.legs.len()
            || !exact_sum(p)
            || p.legs
                .iter()
                .any(|l| l.disjoint_copies || l.measurements.len() != 1)
            || p.total.measurements.len() != 1
        {
            return None;
        }
        let ids = p
            .total
            .measurements
            .iter()
            .chain(p.legs.iter().flat_map(|l| &l.measurements))
            .cloned()
            .collect::<Vec<_>>();
        Some((&p.title, p.statements(), ids))
    });
    // Track metrics structurally defined as the result of a same-basis subtraction law
    // whose gross operand has a distinct metric name (e.g., metric B = metric A - deduction).
    // Never matches pairs sharing the same metric name (e.g., metric A vs metric A net of D).
    let distinct_net_results: BTreeSet<(&EntityId, &str, &str, &str)> = laws
        .iter()
        .filter(|law| {
            law.kind == LawKind::Sum
                && law.terms.iter().any(|&(_, sign)| sign < 0)
                && law.terms.iter().any(|&(i, sign)| {
                    sign > 0 && frame.nodes[i].k.metric != frame.nodes[law.result].k.metric
                })
        })
        .map(|law| {
            let rk = frame.nodes[law.result].k;
            (
                &rk.entity,
                rk.metric.as_str(),
                rk.period.as_str(),
                rk.basis.as_str(),
            )
        })
        .collect();

    for (title, evidence, ids) in rollups.chain(printed) {
        if ids.len() < 3 {
            continue;
        }
        let Some(&dst) = slots.get(&ids[0]) else {
            continue;
        };
        let Some(&src) = slots.get(&ids[1]) else {
            continue;
        };
        if dst.basis == src.basis
            || !actual(&dst.basis)
            || !actual(&src.basis)
            || !ids[1..].iter().all(|id| {
                slots
                    .get(id)
                    .is_some_and(|k| k.basis == src.basis && k.period == dst.period)
            })
        {
            continue;
        }
        for a in &frame.nodes {
            let k = a.k;
            if !owners.same_owner(&k.entity, &dst.entity)
                || k.period != dst.period
                || k.metric == dst.metric
                || k.basis != dst.basis
                || k.record.is_some()
                || k.arm != dst.arm
                || k.cohort != dst.cohort
                || a.support.len() != 1
            {
                continue;
            }
            let same_base = |cand: &Node<'_>, basis: &str| {
                owners.same_owner(&cand.k.entity, &dst.entity)
                    && cand.k.metric == k.metric
                    && cand.k.period == k.period
                    && cand.k.basis == basis
                    && cand.k.kind == k.kind
                    && cand.k.record.is_none()
                    && cand.k.arm == k.arm
                    && cand.k.cohort == k.cohort
                    && cand.k.dim == k.dim
                    && cand.k.per == k.per
            };
            let mut bridged_net_of = false;
            let b = frame
                .nodes
                .iter()
                .find(|cand| same_base(cand, &src.basis) && cand.k.net_of == k.net_of)
                .or_else(|| {
                    let dst_variants = frame
                        .nodes
                        .iter()
                        .filter(|cand| same_base(cand, &dst.basis))
                        .map(|cand| &cand.k.net_of)
                        .collect::<BTreeSet<_>>()
                        .len();
                    let src_cands: Vec<&Node<'_>> = frame
                        .nodes
                        .iter()
                        .filter(|cand| same_base(cand, &src.basis))
                        .collect();
                    let src_variants = src_cands
                        .iter()
                        .map(|cand| &cand.k.net_of)
                        .collect::<BTreeSet<_>>()
                        .len();
                    if dst_variants != 1 || src_variants != 1 || src_cands.len() != 1 {
                        return None;
                    }
                    let cand = src_cands[0];
                    let valid_bridge = (cand.k.net_of.is_empty()
                        && !k.net_of.is_empty()
                        && distinct_net_results.iter().any(|&(e, m, p, b)| {
                            owners.same_owner(e, &k.entity)
                                && m == k.metric
                                && p == k.period
                                && b == k.basis
                        }))
                        || (k.net_of.is_empty()
                            && !cand.k.net_of.is_empty()
                            && distinct_net_results.iter().any(|&(e, m, p, b)| {
                                owners.same_owner(e, &cand.k.entity)
                                    && m == cand.k.metric
                                    && p == cand.k.period
                                    && b == cand.k.basis
                            }));
                    if valid_bridge {
                        bridged_net_of = true;
                        Some(cand)
                    } else {
                        None
                    }
                });
            let Some(b) = b else {
                continue;
            };
            if b.support.len() != 1
                || a.m().statement == b.m().statement
                || !matches!(a.coarse.meet(b.coarse), Ok(None))
                || !matches!(a.fine.meet(b.fine), Ok(None))
                || !reported.insert(BTreeSet::from([a.m().id.clone(), b.m().id.clone()]))
            {
                continue;
            }
            let mut statements = evidence.clone();
            statements.extend([a.m().statement.clone(), b.m().statement.clone()]);
            let measurements = ids.iter().chain([&a.m().id, &b.m().id]).cloned().collect();
            let assumption = if bridged_net_of {
                format!(
                    "{} and {} agree on {}; compare them for {} (net_of definition bridged via distinct-metric subtraction law)",
                    dst.basis, src.basis, title, k.metric
                )
            } else {
                format!(
                    "{} and {} agree on {}; compare them for {}",
                    dst.basis, src.basis, title, k.metric
                )
            };
            out.checked += 1;
            out.findings.push(Finding {
                title: format!("Independent readings of {}", k.metric),
                arithmetic: format!("{} != {}", a.m().raw, b.m().raw),
                statements,
                measurements,
                passport: None,
                proof: None,
                assumption_cost: 1,
                assumptions: vec![assumption],
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_is_independent_of_observed_records() {
        let set = listing("total AA-01 through AA-04 less BB-01", &BTreeSet::new()).unwrap();
        assert!(set.bounded);
        assert_eq!(set.expected.len(), 5);
        assert!(set.expected.contains("aa-3"));
        assert!(set.minus.contains("bb-1"));
        assert!(listing("total AA-01 through AA-04 AA-03", &BTreeSet::new()).is_none());
        assert!(
            !listing("total from AA-01 and AA-02", &BTreeSet::new())
                .unwrap()
                .bounded
        );
    }

    #[test]
    fn listing_resets_operators_across_prose_and_parses_adjacent_ids() {
        // BLOCKER 3 counterexample 1: "(less fees)" must NOT negate AA-02.
        let s1 = listing("Total of AA-01 (less fees) and AA-02", &BTreeSet::new()).unwrap();
        assert_eq!(
            s1.expected,
            BTreeSet::from(["aa-1".to_string(), "aa-2".to_string()])
        );
        assert!(s1.minus.is_empty());

        // BLOCKER 3 counterexample 2: "(paid to vendor)" must NOT expand phantom range AA-01..=AA-03.
        let s2 = listing(
            "Total of AA-01 (paid to vendor) and AA-03",
            &BTreeSet::new(),
        )
        .unwrap();
        assert_eq!(
            s2.expected,
            BTreeSet::from(["aa-1".to_string(), "aa-3".to_string()])
        );
        assert!(!s2.bounded);

        // BLOCKER 3 counterexample 3: trailing prose "allocated to Q1" must NOT drop listing.
        let s3 = listing("Total of AA-01 and AA-02 allocated to Q1", &BTreeSet::new()).unwrap();
        assert_eq!(
            s3.expected,
            BTreeSet::from(["aa-1".to_string(), "aa-2".to_string()])
        );

        // BLOCKER 3 counterexample 4: adjacent slash/comma IDs must NOT drop second ID.
        let s4 = listing("Total of AA-01/AA-02 and (AA-03,AA-04)", &BTreeSet::new()).unwrap();
        assert_eq!(s4.expected.len(), 4);
        assert!(s4.expected.contains("aa-2"));
        assert!(s4.expected.contains("aa-4"));

        // Direct subtraction with <= 2 noun qualifiers still works.
        let s5 = listing(
            "sum of VCH-01 through VCH-03 less credit note CRN-01",
            &BTreeSet::new(),
        )
        .unwrap();
        assert!(s5.bounded);
        assert!(s5.minus.contains("crn-1"));
        assert_eq!(s5.expected.len(), 4);
    }

    #[test]
    fn owners_never_merges_competing_parenthetical_qualifiers() {
        let mut s = State::default();
        let e1 = EntityId("en_north".into());
        let e2 = EntityId("en_south".into());
        s.entities.insert(
            e1.clone(),
            Entity {
                id: e1.clone(),
                name: "Plant (North)".into(),
                kind: "site".into(),
                context: None,
                aliases: vec![],
                external_ids: BTreeMap::new(),
            },
        );
        s.entities.insert(
            e2.clone(),
            Entity {
                id: e2.clone(),
                name: "Plant (South)".into(),
                kind: "site".into(),
                context: None,
                aliases: vec![],
                external_ids: BTreeMap::new(),
            },
        );
        let idx = quantity::Index::build(&s, None);
        let texts = BTreeMap::new();
        let owners = Owners::new(&s, None, &idx, &texts);
        assert!(!owners.same_owner(&e1, &e2));
    }

    #[test]
    fn metric_stems_require_an_anchor_for_partial_matches() {
        assert!(family(
            "Domestic voucher V-01 flux",
            "consolidated flux total",
            false
        ));
        assert!(family("phase intensity (pi)", "total pi level", false));
        assert!(!family("phase intensity", "phase loss", false));
        assert!(excluded("A (non-exclusive overlap)"));
        assert!(!actual("planned"));
    }
}
