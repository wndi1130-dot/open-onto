//! Two rounds of Weisfeiler–Lehman refinement. Names only affect lexical distance.
use crate::{causal, discover::EpistemicTag, model::*, state::inactive};
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Debug, serde::Serialize, Clone)]
pub struct Bridge {
    pub left: EntityId,
    pub right: EntityId,
    pub left_name: String,
    pub right_name: String,
    pub motif_sim: f64,
    pub lexical_jaccard: f64,
    pub score: f64,
    pub tag: EpistemicTag,
    pub signature: u64,
    pub examples: Vec<StatementId>,
}

pub(crate) fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(14695981039346656037, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(1099511628211)
    })
}

fn refine(mut codes: Vec<u64>) -> u64 {
    codes.sort_unstable();
    codes.into_iter().fold(0xcbf29ce484222325, |h, c| {
        (h ^ c).wrapping_mul(1099511628211)
    })
}

#[derive(Default)]
struct Vertex<'a> {
    arcs: Vec<(&'a EntityId, u64)>,
    words: BTreeSet<String>,
    groups: BTreeSet<&'a InquiryId>,
    clusters: BTreeSet<SourceId>,
    example: Option<&'a StatementId>,
}
fn words(s: &str) -> impl Iterator<Item = String> + '_ {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|x| !x.is_empty())
        .map(str::to_lowercase)
}

pub fn bisociate(s: &State, scope: Option<&InquiryId>, limit: usize) -> Vec<Bridge> {
    if s.links.is_empty() || limit == 0 {
        return vec![];
    }
    let mut groups = BTreeMap::<&StatementId, Vec<&InquiryId>>::new();
    for (q, ids) in &s.inquiry_statements {
        for id in ids {
            groups.entry(id).or_default().push(q)
        }
    }
    let clusters = causal::canonical_sources(s);
    let mut vertices = BTreeMap::<&EntityId, Vertex<'_>>::new();
    let mut role = BTreeMap::new();
    for cell in s.cells.values() {
        if let Some(id) = &cell.statement
            && let Some(c) = s.criteria.get(&cell.criterion)
        {
            role.insert(
                id,
                match c.direction {
                    Direction::AtLeast { .. } => 1,
                    Direction::AtMost { .. } => 2,
                    Direction::HigherBetter => 3,
                    Direction::LowerBetter => 4,
                },
            );
        }
    }
    for l in s.links.values() {
        if inactive(s, &l.statement) {
            continue;
        }
        let pol = match s.link_attrs.get(&l.id).and_then(|a| a.polarity) {
            Some(Polarity::Promotes) => 1,
            Some(Polarity::Inhibits) => 2,
            None => 0,
        };
        let code = ((l.family as u64 + 1) << 9)
            | (pol << 5)
            | (role.get(&l.statement).copied().unwrap_or(0) << 1);
        for (x, y, d) in [(&l.src, &l.dst, 0), (&l.dst, &l.src, 1)] {
            let v = vertices.entry(x).or_default();
            v.arcs.push((y, code | d));
            if let Some(g) = groups.get(&l.statement) {
                v.groups.extend(g)
            }
            if let Some(st) = s.statements.get(&l.statement) {
                v.clusters.extend(causal::clusters(st, &clusters));
                v.words.extend(words(&st.text).take(32));
            }
            for e in [x, y] {
                if let Some(ent) = s.entities.get(e) {
                    v.words.extend(words(&ent.name))
                }
            }
            v.example.get_or_insert(&l.statement);
        }
    }
    let initial: HashMap<_, _> = vertices
        .iter()
        .map(|(&e, v)| (e, refine(v.arcs.iter().map(|x| x.1).collect())))
        .collect();
    let mut bins = HashMap::<u64, Vec<(&EntityId, u64)>>::new();
    let mut best = Vec::new();
    for (&id, v) in &vertices {
        let h1 = initial[id];
        let h2 = refine(
            v.arcs
                .iter()
                .map(|(e, c)| initial[e].rotate_left(9) ^ c)
                .collect(),
        );
        let bin = bins.entry(h1).or_default();
        for &(other, h) in bin.iter() {
            let u = &vertices[other];
            if scope.is_some_and(|q| !v.groups.contains(q) && !u.groups.contains(q))
                || v.arcs.iter().any(|(x, _)| *x == other)
            {
                continue;
            }
            let cross_q =
                !v.groups.is_empty() && !u.groups.is_empty() && v.groups.is_disjoint(&u.groups);
            let cross_src = !v.clusters.is_empty()
                && !u.clusters.is_empty()
                && v.clusters.is_disjoint(&u.clusters);
            if !cross_q
                && !cross_src
                && (!v.groups.is_empty() || !v.clusters.is_empty())
                && (!u.groups.is_empty() || !u.clusters.is_empty())
            {
                continue;
            }
            let intersection = v.words.intersection(&u.words).count();
            let j =
                intersection as f64 / (v.words.len() + u.words.len() - intersection).max(1) as f64;
            let sim = if h == h2 { 1. } else { 0.5 };
            let score = sim * (1. - j);
            if best.len() == limit && best.last().is_some_and(|b: &Bridge| b.score >= score) {
                continue;
            }
            best.push(Bridge {
                left: other.clone(),
                right: id.clone(),
                left_name: causal::name(s, other).into(),
                right_name: causal::name(s, id).into(),
                motif_sim: sim,
                lexical_jaccard: j,
                score,
                signature: h1,
                tag: if cross_src {
                    EpistemicTag::Signal
                } else {
                    EpistemicTag::Spark
                },
                examples: [u.example, v.example]
                    .into_iter()
                    .flatten()
                    .cloned()
                    .collect(),
            });
            best.sort_by(|a, b| b.score.total_cmp(&a.score));
            best.truncate(limit);
        }
        // Bound comparisons per repeated signature. Keep a deterministic span of the stream.
        if bin.len() < 16 {
            bin.push((id, h2))
        } else {
            let slot = hash(id.0.as_bytes()) as usize % 16;
            bin[slot] = (id, h2);
        }
    }
    best
}
