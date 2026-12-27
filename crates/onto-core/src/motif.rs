//! Distant structural analogies, ranked by how surprising the shared shape is.
//!
//! The shape of an entity is the multiset of its arcs: relation family, polarity, direction or
//! hyperlink role. A shared arc counts for `log2(n / c)` bits when `c` of the `n` entities have it,
//! so a shape that every leaf has says almost nothing. Names only affect lexical distance and
//! never decide a tie by id.
use crate::{causal, discover::EpistemicTag, model::*, state::inactive, store::sha256_hex};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Bridges above this estimated false discovery rate are withheld once a graph is large enough.
pub const MAX_FDR: f64 = 0.20;
/// Label shuffles behind [`Bridge::estimated_fdr`].
pub const NULL_ROUNDS: usize = 20;
/// Shared arcs that make a structural match. Fewer count only when no pair reaches this.
const MIN_SHARED_ARCS: usize = 3;
/// Below this many entities a shuffle has too few distinct outcomes to reject anything.
const FDR_MIN_NODES: usize = 32;
/// Shapes compared pairwise, best connected first. Bounds the 21 passes over all pairs.
const MAX_SHAPES: usize = 384;

#[derive(Debug, serde::Serialize, Clone)]
pub struct Bridge {
    pub left: EntityId,
    pub right: EntityId,
    pub left_name: String,
    pub right_name: String,
    pub motif_sim: f64,
    pub lexical_jaccard: f64,
    /// `motif_sim * (1 - lexical_jaccard)`, scaled by rarity relative to the rarest match.
    pub score: f64,
    pub tag: EpistemicTag,
    pub signature: u64,
    pub examples: Vec<StatementId>,
    /// Information content of the shared arcs.
    pub rarity_bits: f64,
    /// Expected share of chance matches among all matches at least this rare.
    pub estimated_fdr: f64,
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

fn words(s: &str) -> impl Iterator<Item = String> + '_ {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|x| !x.is_empty())
        .map(str::to_lowercase)
}

/// The end of a relation at one entity. The relation's label is looked up, so it can be shuffled
/// while every end stays where it is.
struct Arc {
    relation: usize,
    end: u64,
    peers: Vec<usize>,
}

#[derive(Default)]
struct Vertex<'a> {
    arcs: Vec<Arc>,
    words: BTreeSet<String>,
    groups: BTreeSet<&'a InquiryId>,
    clusters: BTreeSet<SourceId>,
    example: Option<&'a StatementId>,
}

struct Graph<'a> {
    ids: Vec<&'a EntityId>,
    vertices: Vec<Vertex<'a>>,
    /// Family and polarity of each relation, binary links first.
    labels: Vec<u64>,
    binary: usize,
}

fn label(family: LinkFamily, polarity: Option<Polarity>) -> u64 {
    let sign = match polarity {
        Some(Polarity::Promotes) => 1,
        Some(Polarity::Inhibits) => 2,
        None => 0,
    };
    ((family as u64 + 1) << 9) | (sign << 5)
}

fn member_end(combinator: HyperCombinator, role: HyperRole) -> u64 {
    let op = match combinator {
        HyperCombinator::AllOf => 1,
        HyperCombinator::AnyOf => 2,
        HyperCombinator::AtLeast { .. } => 3,
    };
    (op << 20) | ((role as u64 + 1) << 16)
}

impl<'a> Graph<'a> {
    fn new(s: &'a State) -> Self {
        let mut role = BTreeMap::new();
        for cell in s.cells.values() {
            if let Some(id) = &cell.statement
                && let Some(c) = s.criteria.get(&cell.criterion)
            {
                let code: u64 = match c.direction {
                    Direction::AtLeast { .. } => 1,
                    Direction::AtMost { .. } => 2,
                    Direction::HigherBetter => 3,
                    Direction::LowerBetter => 4,
                };
                role.insert(id, code << 1);
            }
        }
        let role = |id: &StatementId| role.get(id).copied().unwrap_or(0);
        // A hyperlink that refines a link describes the same relation in more detail.
        let refined: BTreeSet<&LinkId> = s
            .hyperlinks
            .values()
            .filter(|h| !inactive(s, &h.statement))
            .filter_map(|h| h.refines.as_ref())
            .collect();
        // The same relation restated by another document is one arc, not a richer shape.
        type Ends<'a> = Vec<(u64, &'a EntityId)>;
        let mut relations = BTreeMap::<(bool, u64, Ends<'a>), Vec<&'a StatementId>>::new();
        for l in s.links.values() {
            if inactive(s, &l.statement) || refined.contains(&l.id) {
                continue;
            }
            let label = label(l.family, s.link_attrs.get(&l.id).and_then(|a| a.polarity));
            let end = role(&l.statement);
            relations
                .entry((false, label, vec![(end, &l.src), (end | 1, &l.dst)]))
                .or_default()
                .push(&l.statement);
        }
        for h in s.hyperlinks.values() {
            if inactive(s, &h.statement) {
                continue;
            }
            let ends = h
                .members
                .iter()
                .map(|m| {
                    let end = member_end(h.combinator, m.role) | role(&h.statement);
                    (end, &m.entity)
                })
                .collect();
            relations
                .entry((true, label(h.family, h.polarity), ends))
                .or_default()
                .push(&h.statement);
        }
        // The shuffle draws by position, so positions must come from content, not from ids.
        let mut relations: Vec<_> = relations.into_iter().collect();
        relations.sort_by_cached_key(|((hyper, label, ends), statements)| {
            let names: Vec<_> = ends
                .iter()
                .map(|(end, id)| (*end, causal::name(s, id)))
                .collect();
            let mut texts: Vec<_> = statements
                .iter()
                .filter_map(|id| s.statements.get(id))
                .map(|st| st.text.as_str())
                .collect();
            texts.sort_unstable();
            (*hyper, *label, names, texts)
        });

        let mut groups = BTreeMap::<&StatementId, Vec<&InquiryId>>::new();
        for (q, ids) in &s.inquiry_statements {
            for id in ids {
                groups.entry(id).or_default().push(q);
            }
        }
        let clusters = causal::canonical_sources(s);
        let ids: BTreeSet<&EntityId> = relations
            .iter()
            .flat_map(|((_, _, ends), _)| ends.iter().map(|(_, id)| *id))
            .collect();
        let ids: Vec<_> = ids.into_iter().collect();
        let place: HashMap<_, _> = ids.iter().enumerate().map(|(i, id)| (*id, i)).collect();
        let mut vertices: Vec<Vertex<'_>> = ids.iter().map(|_| Vertex::default()).collect();
        for (relation, ((_, _, ends), statements)) in relations.iter().enumerate() {
            for (at, (end, id)) in ends.iter().enumerate() {
                let v = &mut vertices[place[id]];
                v.arcs.push(Arc {
                    relation,
                    end: *end,
                    peers: ends
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| *i != at)
                        .map(|(_, (_, peer))| place[peer])
                        .collect(),
                });
                for (_, e) in ends {
                    if let Some(entity) = s.entities.get(*e) {
                        v.words.extend(words(&entity.name));
                    }
                }
                for id in statements {
                    if let Some(g) = groups.get(id) {
                        v.groups.extend(g);
                    }
                    if let Some(st) = s.statements.get(*id) {
                        v.clusters.extend(causal::clusters(st, &clusters));
                        v.words.extend(words(&st.text).take(32));
                    }
                    v.example = Some(v.example.map_or(*id, |old| old.min(*id)));
                }
            }
        }
        Self {
            ids,
            vertices,
            binary: relations.iter().filter(|((h, _, _), _)| !h).count(),
            labels: relations.iter().map(|((_, label, _), _)| *label).collect(),
        }
    }

    fn codes(&self, v: usize, labels: &[u64]) -> Vec<u64> {
        let mut codes: Vec<_> = self.vertices[v]
            .arcs
            .iter()
            .map(|a| labels[a.relation] | a.end)
            .collect();
        codes.sort_unstable();
        codes
    }

    /// Arcs seen together with the whole one-hop shape behind them.
    fn two_hop(&self, v: usize, shapes: &[u64]) -> Vec<u64> {
        let mut codes: Vec<_> = self.vertices[v]
            .arcs
            .iter()
            .map(|a| {
                let behind = match a.peers[..] {
                    [one] => shapes[one],
                    _ => refine(a.peers.iter().map(|&p| shapes[p]).collect()),
                };
                behind.rotate_left(9) ^ (self.labels[a.relation] | a.end)
            })
            .collect();
        codes.sort_unstable();
        codes
    }

    /// Identity of an entity by content: its normalized name and the relations around it.
    fn content(&self, s: &State, v: usize) -> String {
        let plain = |s: &str| {
            s.split_whitespace()
                .map(str::to_lowercase)
                .collect::<Vec<_>>()
                .join(" ")
        };
        let id = self.ids[v];
        let mut around: Vec<_> = self.vertices[v]
            .arcs
            .iter()
            .map(|a| {
                let mut peers: Vec<_> = a
                    .peers
                    .iter()
                    .map(|&p| plain(causal::name(s, self.ids[p])))
                    .collect();
                peers.sort_unstable();
                (self.labels[a.relation] | a.end, peers)
            })
            .collect();
        around.sort_unstable();
        let entity = s.entities.get(id).map(|e| {
            (
                plain(&e.name),
                plain(&e.kind),
                e.context.as_deref().map(plain),
            )
        });
        let example_text = self.vertices[v]
            .example
            .and_then(|st_id| s.statements.get(st_id))
            .map(|st| plain(&st.text));
        sha256_hex(format!("{entity:?}{around:?}{example_text:?}").as_bytes())
    }

    /// Whether two entities come from different inquiries or independent sources and do not touch.
    fn comparable(&self, a: usize, b: usize, scope: Option<&InquiryId>) -> bool {
        let (u, v) = (&self.vertices[a], &self.vertices[b]);
        if scope.is_some_and(|q| !u.groups.contains(q) && !v.groups.contains(q))
            || u.arcs.iter().any(|x| x.peers.contains(&b))
        {
            return false;
        }
        let cross_q =
            !v.groups.is_empty() && !u.groups.is_empty() && v.groups.is_disjoint(&u.groups);
        cross_q
            || self.independent(a, b)
            || (v.groups.is_empty() && v.clusters.is_empty())
            || (u.groups.is_empty() && u.clusters.is_empty())
    }

    fn independent(&self, a: usize, b: usize) -> bool {
        let (u, v) = (&self.vertices[a].clusters, &self.vertices[b].clusters);
        !u.is_empty() && !v.is_empty() && u.is_disjoint(v)
    }
}

/// One arc of a shape. The k-th arc of the same code is its own token: having three is rarer than
/// having one.
type Token = (u64, usize);

fn tokens(codes: &[u64]) -> impl Iterator<Item = Token> + '_ {
    let mut seen = (0, 0);
    codes.iter().map(move |&c| {
        seen = if seen.0 == c { (c, seen.1 + 1) } else { (c, 1) };
        seen
    })
}

/// Shapes of `chosen` under one labelling, each arc with its information content.
fn weigh(graph: &Graph<'_>, chosen: &[usize], labels: &[u64]) -> Vec<Vec<(Token, f64)>> {
    let codes: Vec<_> = (0..graph.vertices.len())
        .map(|v| graph.codes(v, labels))
        .collect();
    let mut owners = HashMap::<Token, usize>::new();
    for t in codes.iter().flat_map(|c| tokens(c)) {
        *owners.entry(t).or_default() += 1;
    }
    let n = graph.vertices.len() as f64;
    chosen
        .iter()
        .map(|&v| {
            tokens(&codes[v])
                .map(|t| {
                    let c = owners.get(&t).copied().unwrap_or(0).max(1);
                    (t, (n / c as f64).log2())
                })
                .collect()
        })
        .collect()
}

/// Number of shared arcs and their total information, by a merge of two sorted shapes.
fn overlap(a: &[(Token, f64)], b: &[(Token, f64)]) -> (usize, f64) {
    let (mut i, mut j, mut shared, mut bits) = (0, 0, 0, 0.);
    while let (Some(x), Some(y)) = (a.get(i), b.get(j)) {
        match x.0.cmp(&y.0) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                shared += 1;
                bits += x.1;
                i += 1;
                j += 1;
            }
        }
    }
    (shared, bits)
}

fn common(a: &[u64], b: &[u64]) -> Vec<u64> {
    let (mut i, mut j, mut out) = (0, 0, Vec::new());
    while let (Some(x), Some(y)) = (a.get(i), b.get(j)) {
        if x == y {
            out.push(*x);
        }
        i += usize::from(x <= y);
        j += usize::from(y <= x);
    }
    out
}

/// Multiset Jaccard similarity of two sorted code lists.
fn similarity(a: &[u64], b: &[u64]) -> f64 {
    let shared = common(a, b).len();
    shared as f64 / (a.len() + b.len() - shared).max(1) as f64
}

/// SplitMix64. The seed is fixed, so a ledger always yields the same estimate.
struct Rng(u64);
impl Rng {
    fn below(&mut self, bound: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((u128::from(z ^ (z >> 31)) * bound as u128) >> 64) as usize
    }
    fn shuffle(&mut self, items: &mut [u64]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.below(i + 1));
        }
    }
}

/// `estimated_fdr` of every match: `((1 + null matches) / rounds) / observed matches`, counting
/// matches at least as rare, and never larger than for a less rare match.
fn false_discovery(observed: &[f64], null: &mut [f64]) -> Vec<f64> {
    let mut order: Vec<_> = (0..observed.len()).collect();
    order.sort_by(|&a, &b| observed[a].total_cmp(&observed[b]));
    null.sort_unstable_by(f64::total_cmp);
    let mut out = vec![1.0; observed.len()];
    let mut best = 1.0_f64;
    let mut start = 0;
    while let Some(&first) = order.get(start) {
        let bits = observed[first];
        let end = start + order[start..].partition_point(|&i| observed[i] <= bits);
        let at_least = order.len() - start;
        let null_total = null.len() - null.partition_point(|x| *x < bits);
        best = best
            .min((1 + null_total) as f64 / NULL_ROUNDS as f64 / at_least.max(1) as f64)
            .min(1.0);
        for &i in &order[start..end] {
            out[i] = best;
        }
        start = end;
    }
    out
}

struct Match {
    left: usize,
    right: usize,
    bits: f64,
    fdr: f64,
    sim: f64,
}

pub fn bisociate(s: &State, scope: Option<&InquiryId>, limit: usize) -> Vec<Bridge> {
    if (s.links.is_empty() && s.hyperlinks.is_empty()) || limit == 0 {
        return vec![];
    }
    let graph = Graph::new(s);
    let n = graph.vertices.len();
    let keys: Vec<_> = (0..n).map(|v| graph.content(s, v)).collect();
    // A match on fewer arcs is considered only when no pair shares more.
    for arcs in (1..=MIN_SHARED_ARCS).rev() {
        let mut chosen: Vec<_> = (0..n)
            .filter(|&v| graph.vertices[v].arcs.len() >= arcs)
            .collect();
        chosen.sort_by_key(|&v| (std::cmp::Reverse(graph.vertices[v].arcs.len()), &keys[v]));
        chosen.truncate(MAX_SHAPES);
        chosen.sort_by_key(|&v| &keys[v]);
        // Shuffling labels moves no end, so the same pairs are eligible in every round.
        let pairs: Vec<(usize, usize)> = (0..chosen.len())
            .flat_map(|j| (0..j).map(move |i| (i, j)))
            .filter(|&(i, j)| graph.comparable(chosen[i], chosen[j], scope))
            .collect();
        let shapes = weigh(&graph, &chosen, &graph.labels);
        let (found, bits): (Vec<_>, Vec<_>) = pairs
            .iter()
            .filter_map(|&(i, j)| {
                let (shared, bits) = overlap(&shapes[i], &shapes[j]);
                (shared >= arcs).then_some(((chosen[i], chosen[j]), bits))
            })
            .unzip();
        if found.is_empty() {
            continue;
        }
        let floor = bits.iter().copied().fold(f64::INFINITY, f64::min);
        let mut null = Vec::new();
        let mut rng = Rng(hash(b"onto.motif.null.v1"));
        for _ in 0..NULL_ROUNDS {
            let mut labels = graph.labels.clone();
            let (links, hyperlinks) = labels.split_at_mut(graph.binary);
            rng.shuffle(links);
            rng.shuffle(hyperlinks);
            let shapes = weigh(&graph, &chosen, &labels);
            null.extend(pairs.iter().filter_map(|&(i, j)| {
                let (shared, bits) = overlap(&shapes[i], &shapes[j]);
                (shared >= arcs && bits >= floor).then_some(bits)
            }));
        }
        let fdr = false_discovery(&bits, &mut null);
        let matches = found
            .into_iter()
            .zip(bits)
            .zip(fdr)
            .map(|(((left, right), bits), fdr)| Match {
                left,
                right,
                bits,
                fdr,
                sim: 0.,
            })
            .filter(|m| n < FDR_MIN_NODES || m.fdr <= MAX_FDR)
            .collect();
        return rank(s, &graph, &keys, matches, limit);
    }
    vec![]
}

fn rank(
    s: &State,
    graph: &Graph<'_>,
    keys: &[String],
    mut matches: Vec<Match>,
    limit: usize,
) -> Vec<Bridge> {
    let n = graph.vertices.len();
    let near: Vec<_> = (0..n).map(|v| graph.codes(v, &graph.labels)).collect();
    let shapes: Vec<_> = near.iter().map(|c| refine(c.clone())).collect();
    let far: Vec<_> = (0..n).map(|v| graph.two_hop(v, &shapes)).collect();
    let rarest = matches.iter().map(|m| m.bits).fold(0., f64::max);
    let weight = |bits: f64| if rarest > 0. { bits / rarest } else { 1. };
    for m in &mut matches {
        m.sim = (similarity(&near[m.left], &near[m.right])
            + similarity(&far[m.left], &far[m.right]))
            / 2.;
    }
    // Lexical distance can only lower a score, so once the page is full and even the bound of the
    // next match is lower, nothing after it can enter.
    matches.sort_by(|a, b| (b.sim * weight(b.bits)).total_cmp(&(a.sim * weight(a.bits))));
    let mut best = Vec::<(Bridge, String)>::new();
    for m in matches {
        let bound = m.sim * weight(m.bits);
        if best.len() == limit && best.last().is_some_and(|(b, _)| b.score > bound) {
            break;
        }
        let (u, v) = (&graph.vertices[m.left], &graph.vertices[m.right]);
        let both = u.words.intersection(&v.words).count();
        let jaccard = both as f64 / (u.words.len() + v.words.len() - both).max(1) as f64;
        let (left, right) = (graph.ids[m.left], graph.ids[m.right]);
        let bridge = Bridge {
            left: left.clone(),
            right: right.clone(),
            left_name: causal::name(s, left).into(),
            right_name: causal::name(s, right).into(),
            motif_sim: m.sim,
            lexical_jaccard: jaccard,
            score: bound * (1. - jaccard),
            tag: if graph.independent(m.left, m.right) {
                EpistemicTag::Signal
            } else {
                EpistemicTag::Spark
            },
            signature: refine(common(&near[m.left], &near[m.right])),
            examples: [u.example, v.example]
                .into_iter()
                .flatten()
                .cloned()
                .collect(),
            rarity_bits: m.bits,
            estimated_fdr: m.fdr,
        };
        let key = sha256_hex(format!("{}{}", keys[m.left], keys[m.right]).as_bytes());
        let at = best.partition_point(|(b, k)| {
            b.score
                .total_cmp(&bridge.score)
                .then(b.rarity_bits.total_cmp(&bridge.rarity_bits))
                .then_with(|| key.cmp(k))
                .is_gt()
        });
        best.insert(at, (bridge, key));
        best.truncate(limit);
    }
    best.into_iter().map(|(b, _)| b).collect()
}
