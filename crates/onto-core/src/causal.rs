//! Signed causal paths. Strength is an evidence summary, never an intervention probability.
use crate::{
    model::*,
    state::{inactive, latest_check},
    verify::normalized_host,
};
use std::collections::{BTreeMap, BTreeSet};

pub fn canonical_sources(s: &State) -> BTreeMap<SourceId, SourceId> {
    let mut roots = BTreeMap::<SourceId, SourceId>::new();
    let mut adj = BTreeMap::<SourceId, Vec<SourceId>>::new();
    let mut seen = BTreeMap::<String, SourceId>::new();
    let mut connect = |a: &SourceId, b: &SourceId| {
        adj.entry(a.clone()).or_default().push(b.clone());
        adj.entry(b.clone()).or_default().push(a.clone());
    };
    for x in s.sources.values().filter(|x| x.origin.can_be_evidence()) {
        let host = normalized_host(&x.uri.to_lowercase());
        let mut keys = vec![match x.origin {
            Origin::HumanNote => "note:local".into(),
            Origin::Web => format!("host:{}", host.trim_start_matches("www.")),
            _ => format!("uri:{}", x.uri),
        }];
        for sha in [&x.raw_sha256, &x.text_sha256] {
            if !sha.is_empty() {
                keys.push(format!("sha:{sha}"));
            }
        }
        for key in keys {
            if let Some(first) = seen.get(&key) {
                connect(first, &x.id)
            } else {
                seen.insert(key, x.id.clone());
            }
        }
    }
    for l in s
        .source_links
        .values()
        .filter(|l| l.relation == SourceRelation::SameCluster)
    {
        if [&l.a, &l.b].iter().all(|id| {
            s.sources
                .get(*id)
                .is_some_and(|x| x.origin.can_be_evidence())
        }) {
            connect(&l.a, &l.b)
        }
    }
    for x in s.sources.values().filter(|x| x.origin.can_be_evidence()) {
        if roots.contains_key(&x.id) {
            continue;
        }
        let mut todo = vec![x.id.clone()];
        while let Some(id) = todo.pop() {
            if roots.contains_key(&id) {
                continue;
            }
            if let Some(v) = adj.get(&id) {
                todo.extend(v.iter().cloned())
            }
            roots.insert(id, x.id.clone());
        }
    }
    roots
}
pub fn clusters(st: &Statement, map: &BTreeMap<SourceId, SourceId>) -> BTreeSet<SourceId> {
    st.evidence
        .iter()
        .filter(|e| {
            e.stance == Stance::Supports && e.span.start < e.span.end && !e.quote.trim().is_empty()
        })
        .filter_map(|e| map.get(&e.source).cloned())
        .collect()
}
pub fn has_counter(s: &State, target: &VerdictTarget) -> bool {
    s.receipts.iter().any(|(_, _, r)| {
        r.intent == SearchIntent::Counter
            && r.target.as_ref() == Some(target)
            && r.error.is_none()
            && !r.query.trim().is_empty()
    })
}

pub fn name<'a>(s: &'a State, id: &'a EntityId) -> &'a str {
    s.entities
        .get(id)
        .map(|e| e.name.as_str())
        .filter(|n| !n.is_empty())
        .unwrap_or(id.as_str())
}

pub fn source_label(src: &Source) -> String {
    if src.origin == Origin::Web
        && (src.uri.starts_with("https://") || src.uri.starts_with("http://"))
    {
        let host = normalized_host(&src.uri.to_lowercase());
        if !host.is_empty() {
            return host.trim_start_matches("www.").to_owned();
        }
    }
    if src.title.trim().is_empty() {
        src.uri.clone()
    } else {
        src.title.clone()
    }
}

pub fn cluster_labels<'a>(s: &State, ids: impl IntoIterator<Item = &'a SourceId>) -> Vec<String> {
    ids.into_iter()
        .filter_map(|id| s.sources.get(id))
        .map(source_label)
        .collect()
}

pub(crate) fn compose(a: Option<Polarity>, b: Option<Polarity>) -> Option<Polarity> {
    a.zip(b).map(|(x, y)| {
        if x == y {
            Polarity::Promotes
        } else {
            Polarity::Inhibits
        }
    })
}

#[derive(Debug, Clone)]
pub(crate) struct Edge {
    pub from: EntityId,
    pub to: EntityId,
    pub link: LinkId,
    pub statement: StatementId,
    pub sign: Option<Polarity>,
    pub clusters: BTreeSet<SourceId>,
    pub counter: bool,
}

/// A depends on B is traversed B → A, just like B causes A.
/// Also lifts v2.0 `HyperLink` inputs → effect, omitting binary links superseded by `refines`.
pub(crate) fn edges(s: &State, scope: Option<&InquiryId>) -> Vec<Edge> {
    let map = canonical_sources(s);
    let canon = crate::state::canonical_entities(s).0;
    let root = |id: &EntityId| canon.get(id).unwrap_or(id).clone();
    let refined: BTreeSet<&LinkId> = s
        .hyperlinks
        .values()
        .filter(|h| !inactive(s, &h.statement))
        .filter_map(|h| h.refines.as_ref())
        .collect();
    let mut out: Vec<Edge> = s
        .links
        .values()
        .filter_map(|l| {
            if refined.contains(&l.id) {
                return None;
            }
            let (a, b) = match l.family {
                LinkFamily::Causes => (&l.src, &l.dst),
                LinkFamily::DependsOn => (&l.dst, &l.src),
                _ => return None,
            };
            if inactive(s, &l.statement)
                || scope.is_some_and(|q| {
                    !s.inquiry_statements
                        .get(q)
                        .is_some_and(|ids| ids.contains(&l.statement))
                })
            {
                return None;
            }
            let st = s.statements.get(&l.statement)?;
            let clusters = if latest_check(s, &l.statement) == Some(CheckOutcome::NotEntailed) {
                BTreeSet::new()
            } else {
                clusters(st, &map)
            };
            Some(Edge {
                from: root(a),
                to: root(b),
                link: l.id.clone(),
                statement: l.statement.clone(),
                sign: s.link_attrs.get(&l.id).and_then(|a| a.polarity),
                clusters,
                counter: has_counter(s, &VerdictTarget::Statement(l.statement.clone())),
            })
        })
        .collect();
    for h in s.hyperlinks.values() {
        if !matches!(h.family, LinkFamily::Causes | LinkFamily::DependsOn)
            || inactive(s, &h.statement)
            || scope.is_some_and(|q| {
                !s.inquiry_statements
                    .get(q)
                    .is_some_and(|ids| ids.contains(&h.statement))
            })
        {
            continue;
        }
        let Some(st) = s.statements.get(&h.statement) else {
            continue;
        };
        let Some(eff) = h
            .members
            .iter()
            .find(|m| m.role == HyperRole::Effect)
            .map(|m| &m.entity)
        else {
            continue;
        };
        let cls = if latest_check(s, &h.statement) == Some(CheckOutcome::NotEntailed) {
            BTreeSet::new()
        } else {
            clusters(st, &map)
        };
        let ctr = has_counter(s, &VerdictTarget::Statement(h.statement.clone()));
        for m in &h.members {
            if matches!(m.role, HyperRole::Cause | HyperRole::Agent) {
                out.push(Edge {
                    from: root(&m.entity),
                    to: root(eff),
                    link: LinkId(h.id.0.clone()),
                    statement: h.statement.clone(),
                    sign: h.polarity,
                    clusters: cls.clone(),
                    counter: ctr,
                });
            }
        }
    }
    out
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Chain {
    pub nodes: Vec<EntityId>,
    pub node_names: Vec<String>,
    pub links: Vec<LinkId>,
    pub polarity: Option<Polarity>,
    pub clusters: usize,
    pub independent_clusters: usize,
    pub cluster_labels: Vec<String>,
    #[serde(skip)]
    cluster_ids: BTreeSet<SourceId>,
    pub counter_search: bool,
    pub bottleneck: usize,
}
impl Chain {
    fn from_edges(s: &State, a: &Edge, b: Option<&Edge>) -> Self {
        let mut nodes = vec![a.from.clone(), a.to.clone()];
        let mut links = vec![a.link.clone()];
        let mut polarity = a.sign;
        let mut cluster_ids = a.clusters.clone();
        let mut bottleneck = cluster_ids.len();
        let mut counter_search = a.counter;
        if let Some(b) = b {
            nodes.push(b.to.clone());
            links.push(b.link.clone());
            polarity = compose(polarity, b.sign);
            bottleneck = bottleneck.min(b.clusters.len());
            cluster_ids.extend(b.clusters.iter().cloned());
            counter_search &= b.counter;
        }
        Self {
            node_names: nodes.iter().map(|id| name(s, id).into()).collect(),
            nodes,
            links,
            polarity,
            clusters: cluster_ids.len(),
            independent_clusters: cluster_ids.len(),
            cluster_labels: cluster_labels(s, &cluster_ids),
            cluster_ids,
            bottleneck,
            counter_search,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum CycleKind {
    Reinforcing,
    Balancing,
    Unsigned,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Cycle {
    pub nodes: Vec<EntityId>,
    pub node_names: Vec<String>,
    pub links: Vec<LinkId>,
    pub kind: CycleKind,
}
#[derive(Default, Debug, serde::Serialize)]
pub struct Report {
    pub chains: Vec<Chain>,
    /// Closed walks retained for clients of the original report.
    pub cycles: Vec<Vec<EntityId>>,
    pub cycle_details: Vec<Cycle>,
    #[serde(default)]
    pub truncated: bool,
    #[serde(default)]
    pub has_balancing_cycle: bool,
}

// Iterative Tarjan avoids call-stack growth on long dependency chains.
// Each frame holds a vertex and the next outgoing edge to consider.
fn components(adj: &[Vec<(usize, usize)>]) -> Vec<Vec<usize>> {
    let n = adj.len();
    let mut discovery = vec![usize::MAX; n];
    let mut low = vec![0; n];
    let mut on_stack = vec![false; n];
    let mut active = Vec::new();
    let mut result = Vec::new();
    let mut tick = 0;
    for start in 0..n {
        if discovery[start] != usize::MAX {
            continue;
        }
        let mut walk = vec![(start, 0)];
        while let Some(&mut (v, ref mut cursor)) = walk.last_mut() {
            if discovery[v] == usize::MAX {
                discovery[v] = tick;
                low[v] = tick;
                tick += 1;
                active.push(v);
                on_stack[v] = true;
            }
            if let Some(&(w, _)) = adj[v].get(*cursor) {
                *cursor += 1;
                if discovery[w] == usize::MAX {
                    walk.push((w, 0));
                } else if on_stack[w] {
                    low[v] = low[v].min(discovery[w]);
                }
                continue;
            }
            walk.pop();
            if let Some(&(parent, _)) = walk.last() {
                low[parent] = low[parent].min(low[v]);
            }
            if low[v] == discovery[v] {
                let mut members = Vec::new();
                while let Some(w) = active.pop() {
                    on_stack[w] = false;
                    members.push(w);
                    if v == w {
                        break;
                    }
                }
                if members.len() > 1 || adj[v].iter().any(|&(w, _)| w == v) {
                    members.sort_unstable();
                    result.push(members);
                }
            }
        }
    }
    result
}

const MAX_CYCLE_ARC_STEPS: usize = 200_000;
const MAX_STORED_CYCLES: usize = 128;
const MAX_STORED_CHAINS: usize = 4_096;

/// Linear-time spanning-forest parity check inside a directed SCC:
/// returns `true` iff the signed directed edges inside `members` contain at least one
/// odd-parity (balancing) cycle, even if full cycle enumeration hits its budget (M2).
fn scc_has_balancing(
    members: &[usize],
    inside: &[bool],
    adj: &[Vec<(usize, usize)>],
    arcs: &[Edge],
) -> bool {
    let mut potential: BTreeMap<usize, i8> = BTreeMap::new();
    for &root in members {
        if potential.contains_key(&root) {
            continue;
        }
        potential.insert(root, 1);
        let mut stack = vec![root];
        while let Some(u) = stack.pop() {
            let pu = potential[&u];
            for &(v, eidx) in &adj[u] {
                if !inside[v] {
                    continue;
                }
                let Some(sign) = arcs[eidx].sign else {
                    continue;
                };
                let s = if sign == Polarity::Promotes {
                    1i8
                } else {
                    -1i8
                };
                let want = pu * s;
                match potential.get(&v) {
                    None => {
                        potential.insert(v, want);
                        stack.push(v);
                    }
                    Some(&pv) if pv != want => return true,
                    _ => {}
                }
            }
        }
    }
    false
}

fn feedback(s: &State, arcs: &[Edge]) -> (Vec<Cycle>, bool, bool) {
    let ids: Vec<_> = arcs
        .iter()
        .flat_map(|a| [&a.from, &a.to])
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let index: BTreeMap<_, _> = ids.iter().enumerate().map(|(i, &id)| (id, i)).collect();
    let mut adj = vec![Vec::new(); ids.len()];
    for (idx, e) in arcs.iter().enumerate() {
        adj[index[&e.from]].push((index[&e.to], idx));
    }
    let mut result = Vec::new();
    let mut in_path = vec![false; ids.len()];
    let mut inside = vec![false; ids.len()];
    let mut steps = 0usize;
    let mut truncated = false;
    let mut has_balancing = false;
    for members in components(&adj) {
        for &i in &members {
            inside[i] = true;
        }
        if scc_has_balancing(&members, &inside, &adj, arcs) {
            has_balancing = true;
        }
        let single_ring = members
            .iter()
            .all(|&i| adj[i].iter().filter(|(j, _)| inside[*j]).count() == 1);
        'scc: for &start in &members {
            let mut walk = vec![(start, 0)];
            let mut path = Vec::<usize>::new();
            in_path[start] = true;
            while let Some(&mut (v, ref mut cursor)) = walk.last_mut() {
                let Some(&(w, edge)) = adj[v].get(*cursor) else {
                    in_path[v] = false;
                    walk.pop();
                    path.pop();
                    continue;
                };
                *cursor += 1;
                if !single_ring {
                    steps += 1;
                    if steps > MAX_CYCLE_ARC_STEPS || result.len() >= MAX_STORED_CYCLES {
                        truncated = true;
                        for (node, _) in &walk {
                            in_path[*node] = false;
                        }
                        break 'scc;
                    }
                }
                if w < start || !inside[w] {
                    continue;
                }
                if w == start {
                    let nodes: Vec<_> = walk
                        .iter()
                        .map(|(i, _)| ids[*i].clone())
                        .chain([ids[start].clone()])
                        .collect();
                    let parts = path.iter().copied().chain([edge]).map(|i| &arcs[i]);
                    let sign = parts
                        .clone()
                        .try_fold(Polarity::Promotes, |x, e| compose(Some(x), e.sign));
                    let kind = match sign {
                        Some(Polarity::Promotes) => CycleKind::Reinforcing,
                        Some(Polarity::Inhibits) => {
                            has_balancing = true;
                            CycleKind::Balancing
                        }
                        None => CycleKind::Unsigned,
                    };
                    result.push(Cycle {
                        node_names: nodes.iter().map(|v| name(s, v).into()).collect(),
                        nodes,
                        links: parts.map(|e| e.link.clone()).collect(),
                        kind,
                    });
                    if result.len() >= MAX_STORED_CYCLES {
                        truncated = true;
                        for (node, _) in &walk {
                            in_path[*node] = false;
                        }
                        break 'scc;
                    }
                } else if !in_path[w] {
                    in_path[w] = true;
                    path.push(edge);
                    walk.push((w, 0));
                }
            }
            if single_ring {
                break;
            }
        }
        for i in members {
            inside[i] = false;
        }
    }
    result.sort_by(|a, b| a.nodes.cmp(&b.nodes).then(a.links.cmp(&b.links)));
    (result, truncated, has_balancing)
}

pub fn report(s: &State) -> Report {
    report_for(s, None)
}

pub fn report_for(s: &State, scope: Option<&InquiryId>) -> Report {
    let arcs = edges(s, scope);
    let mut by_src = BTreeMap::<&EntityId, Vec<&Edge>>::new();
    for e in &arcs {
        by_src.entry(&e.from).or_default().push(e);
    }
    let mut chains = Vec::new();
    let mut truncated = false;
    'chains: for a in &arcs {
        if a.from == a.to {
            continue;
        }
        if chains.len() >= MAX_STORED_CHAINS {
            truncated = true;
            break;
        }
        chains.push(Chain::from_edges(s, a, None));
        for b in by_src.get(&a.to).into_iter().flatten() {
            if b.to != a.from && b.to != a.to {
                if chains.len() >= MAX_STORED_CHAINS {
                    truncated = true;
                    break 'chains;
                }
                chains.push(Chain::from_edges(s, a, Some(b)));
            }
        }
    }
    let (cycle_details, cycle_trunc, has_balancing_cycle) = feedback(s, &arcs);
    truncated |= cycle_trunc;
    let cycles = cycle_details
        .iter()
        .map(|cycle| cycle.nodes.clone())
        .collect();
    Report {
        chains,
        cycles,
        cycle_details,
        truncated,
        has_balancing_cycle,
    }
}

#[derive(Default, Debug, Clone, serde::Serialize)]
pub struct Side {
    pub chains: usize,
    pub independent_clusters: usize,
    pub counter_search_ratio: f64,
    pub min_bottleneck: Option<usize>,
    #[serde(skip)]
    ids: BTreeSet<SourceId>,
    #[serde(skip)]
    searched: usize,
}
#[derive(Debug, Clone, serde::Serialize)]
pub struct ForceBalance {
    pub target: EntityId,
    pub target_name: String,
    pub promotes: Side,
    pub inhibits: Side,
    pub hint: Option<&'static str>,
}
pub fn force_balance(s: &State) -> Vec<ForceBalance> {
    balance(&report(s))
}

pub fn balance(report: &Report) -> Vec<ForceBalance> {
    let mut groups = BTreeMap::new();
    for chain in &report.chains {
        let Some(sign) = chain.polarity else {
            continue;
        };
        let Some(id) = chain.nodes.last() else {
            continue;
        };
        let row = groups.entry(id).or_insert_with(|| ForceBalance {
            target: id.clone(),
            target_name: chain.node_names.last().cloned().unwrap_or_default(),
            promotes: Side::default(),
            inhibits: Side::default(),
            hint: None,
        });
        let side = match sign {
            Polarity::Promotes => &mut row.promotes,
            Polarity::Inhibits => &mut row.inhibits,
        };
        side.chains += 1;
        side.ids.extend(chain.cluster_ids.iter().cloned());
        side.independent_clusters = side.ids.len();
        side.min_bottleneck = Some(
            side.min_bottleneck
                .unwrap_or(usize::MAX)
                .min(chain.bottleneck),
        );
        side.searched += usize::from(chain.counter_search);
        side.counter_search_ratio = side.searched as f64 / side.chains as f64;
    }
    for row in groups.values_mut() {
        let (a, b) = (&row.promotes, &row.inhibits);
        if ((a.chains >= 3 && b.chains == 0) || (b.chains >= 3 && a.chains == 0))
            && a.searched + b.searched == 0
        {
            row.hint = Some("ONE_SIDED_FORCE_MAP");
        }
    }
    groups.into_values().collect()
}
