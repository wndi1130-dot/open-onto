//! Discovery preserves every suggestion. A niche winner is only a display preference.
use crate::{
    causal, horizon,
    model::*,
    motif,
    state::{inactive, latest_check},
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum EpistemicTag {
    Spark,
    Signal,
    Contested,
    Grounded,
}
impl EpistemicTag {
    pub fn badge(self) -> &'static str {
        match self {
            Self::Spark => "[⚡]",
            Self::Signal => "[🔎]",
            Self::Contested => "[⚖️]",
            Self::Grounded => "[✓]",
        }
    }
}
pub fn tag(s: &State, st: &Statement) -> EpistemicTag {
    use EpistemicTag::*;
    if inactive(s, &st.id) {
        return Contested;
    }
    let real = |ev: &Evidence| {
        ev.span.start < ev.span.end
            && !ev.quote.is_empty()
            && s.sources
                .get(&ev.source)
                .is_some_and(|x| x.origin.can_be_evidence())
    };
    let check = latest_check(s, &st.id);
    if st
        .evidence
        .iter()
        .any(|e| e.stance == Stance::Challenges && real(e))
        || check == Some(CheckOutcome::NotEntailed)
        || s.conflicts.iter().any(|((a, b), r)| {
            r.kind == ConflictKind::Contradicts
                && (a == &st.id || b == &st.id)
                && !inactive(s, a)
                && !inactive(s, b)
        })
    {
        return Contested;
    }
    if !st
        .evidence
        .iter()
        .any(|e| e.stance == Stance::Supports && real(e))
    {
        Spark
    } else if check == Some(CheckOutcome::Entails) {
        Grounded
    } else {
        Signal
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Finding {
    pub id: FindingId,
    pub novelty: f64,
    pub evidence: Vec<StatementId>,
    pub ack: Option<AckStatus>,
    pub axis: String,
    pub bucket: usize,
    pub elite: bool,
    pub tag: EpistemicTag,
    pub badge: &'static str,
    pub score: f64,
    pub text: String,
    pub query: String,
}
pub fn finding_id(axis: &str, text: &str) -> FindingId {
    let digest = crate::store::sha256_hex(format!("{axis}|{text}").as_bytes());
    FindingId(format!("fnd_{}", &digest[..12]))
}

pub fn prioritize(s: &State, rows: &mut [Finding]) {
    for r in rows.iter_mut() {
        r.ack = s.finding_acks.get(&r.id).map(|(_, a, _)| *a);
    }
    rows.sort_by_key(|r| r.ack == Some(AckStatus::Dismissed));
}
impl Finding {
    pub fn with_evidence(mut self, evidence: Vec<StatementId>) -> Self {
        self.evidence = evidence;
        self
    }
    pub fn new(axis: &str, tag: EpistemicTag, score: f64, text: String, query: String) -> Self {
        Self {
            id: finding_id(axis, &text),
            novelty: 1.,
            evidence: Vec::new(),
            ack: None,
            axis: axis.into(),
            bucket: 0,
            elite: false,
            tag,
            badge: tag.badge(),
            score,
            text,
            query,
        }
    }
}

/// Lloyd relaxation over novelty, evidence and actionability. Each axis keeps its own elites.
pub fn archive(mut rows: Vec<Finding>) -> Vec<Finding> {
    // The sum of all Hamming distances is a per-bit disagreement count.
    let hashes: Vec<_> = rows
        .iter()
        .map(|r| crate::diverge::simhash(&r.text))
        .collect();
    let mut ones = [0usize; 64];
    for &h in &hashes {
        for (i, n) in ones.iter_mut().enumerate() {
            *n += ((h >> i) & 1) as usize;
        }
    }
    let n = hashes.len();
    if n > 1 {
        for (row, h) in rows.iter_mut().zip(hashes) {
            let sum: usize = ones
                .iter()
                .enumerate()
                .map(|(i, &count)| if h & (1 << i) == 0 { count } else { n - count })
                .sum();
            row.novelty = sum as f64 / ((n - 1) * 64) as f64;
        }
    }
    let features: Vec<[f64; 3]> = rows
        .iter()
        .map(|r| {
            [
                r.novelty,
                match r.tag {
                    EpistemicTag::Spark => 0.,
                    EpistemicTag::Signal => 0.4,
                    EpistemicTag::Contested => 0.6,
                    EpistemicTag::Grounded => 1.,
                },
                r.score / (1. + r.score),
            ]
        })
        .collect();
    let mut centers = [
        [0.25, 0., 0.25],
        [0.75, 0., 0.75],
        [0.25, 0.5, 0.25],
        [0.75, 0.5, 0.75],
        [0.25, 1., 0.25],
        [0.75, 1., 0.75],
    ];
    let distance = |a: &[f64; 3], b: &[f64; 3]| {
        (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
    };
    for _ in 0..4 {
        let mut sum = [[0.; 3]; 6];
        let mut count = [0; 6];
        for (row, f) in rows.iter_mut().zip(&features) {
            let i = (0..6)
                .min_by(|&a, &b| distance(f, &centers[a]).total_cmp(&distance(f, &centers[b])))
                .unwrap_or(0);
            row.bucket = i;
            count[i] += 1;
            for (v, x) in sum[i].iter_mut().zip(f) {
                *v += x
            }
        }
        for i in 0..6 {
            if count[i] > 0 {
                centers[i] = sum[i].map(|x| x / count[i] as f64);
            }
        }
    }
    rows.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.text.cmp(&b.text)));
    let mut seen = BTreeSet::new();
    for r in &mut rows {
        r.elite = seen.insert((r.axis.clone(), r.bucket));
    }
    rows.sort_by_key(|r| !r.elite);
    rows
}

fn mechanism(f: LinkFamily) -> bool {
    matches!(
        f,
        LinkFamily::Causes | LinkFamily::DependsOn | LinkFamily::Precedes
    )
}
/// G1–G7 govern the evidence label and the small promoted ABC list only.
pub fn abc(s: &State, scope: Option<&InquiryId>) -> Vec<Finding> {
    if s.links.is_empty() {
        return vec![];
    }
    let map = causal::canonical_sources(s);
    let n = map.values().collect::<BTreeSet<_>>().len();
    let mut by_src = BTreeMap::<&EntityId, Vec<&Link>>::new();
    let mut df = BTreeMap::<&EntityId, BTreeSet<SourceId>>::new();
    let mut edges = BTreeSet::new();
    let mut evidence = BTreeMap::new();
    for l in s.links.values() {
        if inactive(s, &l.statement) {
            continue;
        }
        edges.insert((&l.src, &l.dst));
        let Some(st) = s.statements.get(&l.statement) else {
            continue;
        };
        let groups = causal::clusters(st, &map);
        for e in [&l.src, &l.dst] {
            df.entry(e).or_default().extend(groups.iter().cloned());
        }
        if !groups.is_empty()
            && matches!(st.modality, Modality::Asserted | Modality::Definition)
            && tag(s, st) == EpistemicTag::Grounded
        {
            evidence.insert(&l.id, groups);
            by_src.entry(&l.src).or_default().push(l);
        }
    }
    let mut candidates = Vec::new();
    for a in by_src.values().flatten() {
        let Some(next) = by_src.get(&a.dst).filter(|ls| ls.len() <= 50) else {
            continue;
        };
        for b in next {
            if (!mechanism(a.family) && !mechanism(b.family))
                || a.src == b.dst
                || edges.contains(&(&a.src, &b.dst))
                || edges.contains(&(&b.dst, &a.src))
            {
                continue;
            }
            if scope.is_some_and(|q| {
                !s.inquiry_statements
                    .get(q)
                    .is_some_and(|ids| ids.contains(&a.statement) || ids.contains(&b.statement))
            }) {
                continue;
            }
            if !evidence[&a.id].is_disjoint(&evidence[&b.id])
                || !df[&a.src].is_disjoint(&df[&b.dst])
            {
                continue;
            }
            if n >= 30
                && [&a.src, &a.dst, &b.dst]
                    .iter()
                    .any(|e| df[*e].len() * 10 > n)
            {
                continue;
            }
            let score = (n as f64 / df[&a.dst].len() as f64).ln()
                * evidence[&a.id].len().min(evidence[&b.id].len()) as f64;
            candidates.push((score, *a, *b));
        }
    }
    candidates.sort_by(|a, b| {
        b.0.total_cmp(&a.0)
            .then(a.1.id.cmp(&b.1.id))
            .then(a.2.id.cmp(&b.2.id))
    });
    let mut used = BTreeSet::new();
    let mut out = Vec::new();
    for (score, a, b) in candidates {
        let ids = [&a.src, &a.dst, &b.dst];
        if ids.iter().any(|e| used.contains(*e)) {
            continue;
        }
        used.extend(ids);
        let label = if [a, b]
            .iter()
            .all(|l| s.link_attrs.get(&l.id).and_then(|x| x.polarity).is_some())
        {
            "hypothesis"
        } else {
            "association"
        };
        out.push(Finding::new(
            "abc",
            EpistemicTag::Signal,
            score,
            format!(
                "{label} {} → {} → {}",
                causal::name(s, &a.src),
                causal::name(s, &a.dst),
                causal::name(s, &b.dst)
            ),
            format!(
                "{} {} direct evidence",
                causal::name(s, &a.src),
                causal::name(s, &b.dst)
            ),
        ));
        if out.len() == 3 {
            break;
        }
    }
    out
}

fn visible(s: &State, scope: Option<&InquiryId>, id: &StatementId) -> bool {
    !inactive(s, id)
        && scope.is_none_or(|q| {
            s.inquiry_statements
                .get(q)
                .is_some_and(|ids| ids.contains(id))
        })
}

pub fn tree_gaps(s: &State) -> Vec<Finding> {
    tree_gaps_for(s, None, &causal::report(s))
}

pub(crate) fn tree_gaps_for(
    s: &State,
    scope: Option<&InquiryId>,
    report: &causal::Report,
) -> Vec<Finding> {
    let canon = crate::state::canonical_entities(s).0;
    let mut parents = BTreeMap::<EntityId, BTreeSet<EntityId>>::new();
    let mut children = BTreeMap::<EntityId, BTreeSet<EntityId>>::new();
    let mut supported = BTreeSet::new();
    for l in s.links.values().filter(|l| visible(s, scope, &l.statement)) {
        let a = canon.get(&l.src).unwrap_or(&l.src);
        let b = canon.get(&l.dst).unwrap_or(&l.dst);
        if s.statements.get(&l.statement).is_some_and(|st| {
            st.evidence.iter().any(|e| {
                e.stance == Stance::Supports
                    && !e.quote.trim().is_empty()
                    && e.span.start < e.span.end
                    && s.sources
                        .get(&e.source)
                        .is_some_and(|src| src.origin.can_be_evidence())
            })
        }) {
            supported.insert(a.clone());
        }
        if matches!(l.family, LinkFamily::PartOf | LinkFamily::IsA) {
            parents.entry(a.clone()).or_default().insert(b.clone());
            children.entry(b.clone()).or_default().insert(a.clone());
        }
    }
    let mut out = Vec::new();
    for (parent, leaves) in &children {
        let group = causal::name(s, parent);
        if leaves.len() == 1 {
            out.push(Finding::new(
                "SingleChildBranch",
                EpistemicTag::Spark,
                0.38,
                format!("{group} has a single branch"),
                format!("{group} missing alternative branch"),
            ));
        } else {
            for leaf in leaves.iter().filter(|leaf| !supported.contains(*leaf)) {
                let name = causal::name(s, leaf);
                out.push(Finding::new(
                    "PartitionGap",
                    EpistemicTag::Spark,
                    0.59,
                    format!("{name} under {group} has no supporting span"),
                    format!("{name} {group} independent observation"),
                ));
            }
        }
    }
    for (leaf, groups) in &parents {
        if groups.len() > 1 {
            let name = causal::name(s, leaf);
            let branches = groups
                .iter()
                .map(|e| causal::name(s, e))
                .collect::<Vec<_>>()
                .join(", ");
            out.push(Finding::new(
                "MultiParentOverlap",
                EpistemicTag::Signal,
                0.54,
                format!("{name} appears under {branches}"),
                format!("{name} overlap or distinct roles"),
            ));
        }
    }
    let mut degree: BTreeMap<_, _> = parents.iter().map(|(k, v)| (k, v.len())).collect();
    let mut queue: Vec<_> = children
        .keys()
        .filter(|k| !degree.contains_key(*k))
        .collect();
    while let Some(root) = queue.pop() {
        for child in children.get(root).into_iter().flatten() {
            if let Some(n) = degree.get_mut(child) {
                *n -= 1;
                if *n == 0 {
                    queue.push(child);
                }
            }
        }
    }
    if degree.values().any(|&n| n != 0)
        || !report.cycles.is_empty()
        || s.conflicts.iter().any(|((a, b), c)| {
            c.kind != ConflictKind::Dismissed
                && !inactive(s, a)
                && !inactive(s, b)
                && (visible(s, scope, a) || visible(s, scope, b))
        })
    {
        out.push(Finding::new(
            "RIGID_PARTITION_RISK",
            EpistemicTag::Signal,
            0.64,
            "Feedback or live disagreement may cross a strict partition".into(),
            "overlap and feedback across branches".into(),
        ));
    }
    out
}

fn baseline(s: &State, item: &ItemId) -> bool {
    ["control_unit", "counterfactual_baseline"]
        .iter()
        .any(|key| {
            s.item_fields
                .get(&(item.clone(), (*key).into()))
                .is_some_and(|v| !matches!(v,FieldValue::Text{v} if v.trim().is_empty()))
        })
}
fn attribution(s: &State, scope: Option<&InquiryId>) -> Vec<Finding> {
    let mut targets: Vec<_> = s
        .links
        .values()
        .filter(|l| l.family == LinkFamily::Causes && visible(s, scope, &l.statement))
        .map(|l| VerdictTarget::Statement(l.statement.clone()))
        .collect();
    targets.extend(s.forecasts.iter().map(|(_, _, f)| f.target.clone()));
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for target in targets {
        if causal::has_counter(s, &target) {
            continue;
        }
        let (name, controlled, groups, ids) = match &target {
            VerdictTarget::Item(id) => {
                let Some(it) = s.items.get(id) else {
                    continue;
                };
                if scope.is_some_and(|q| q != &it.inquiry) || !seen.insert((true, id.to_string())) {
                    continue;
                }
                (
                    &it.text,
                    baseline(s, id),
                    vec![&it.inquiry],
                    it.statements.clone(),
                )
            }
            VerdictTarget::Statement(id) => {
                let Some(st) = s.statements.get(id) else {
                    continue;
                };
                if !visible(s, scope, id) || !seen.insert((false, id.to_string())) {
                    continue;
                }
                let control = ["control_unit", "counterfactual_baseline"]
                    .iter()
                    .any(|k| st.qualifiers.get(*k).is_some_and(|v| !v.trim().is_empty()))
                    || s.items
                        .values()
                        .any(|i| i.statements.contains(id) && baseline(s, &i.id));
                let inquiries = s
                    .inquiry_statements
                    .iter()
                    .filter_map(|(q, ids)| {
                        (ids.contains(id) && scope.is_none_or(|v| q == v)).then_some(q)
                    })
                    .collect();
                (&st.text, control, inquiries, vec![id.clone()])
            }
        };
        let covered = groups.iter().any(|q| {
            s.receipts.iter().any(|(_, _, r)| {
                r.target.is_none()
                    && r.inquiry.as_ref() == Some(*q)
                    && r.intent == SearchIntent::Counter
                    && r.error.is_none()
                    && !r.query.trim().is_empty()
            }) || s.items.values().any(|i| {
                &i.inquiry == *q
                    && i.slot == "test"
                    && baseline(s, &i.id)
                    && (i.statements.is_empty() || i.statements.iter().any(|id| ids.contains(id)))
            })
        });
        if !controlled && !covered {
            out.push(
                Finding::new(
                    "CORRELATIONAL_ATTRIBUTION_RISK",
                    EpistemicTag::Signal,
                    0.48,
                    format!("{name} — no recorded baseline or counter-search"),
                    format!("{name} comparison group alternative explanation"),
                )
                .with_evidence(ids),
            );
        }
    }
    out
}

pub(crate) fn diagnostics(
    s: &State,
    q: Option<&InquiryId>,
    report: &causal::Report,
) -> Vec<Finding> {
    let mut rows = tree_gaps_for(s, q, report);
    rows.extend(attribution(s, q));
    for balance in causal::balance(report) {
        if let Some(hint) = balance.hint {
            rows.push(Finding::new(
                hint,
                EpistemicTag::Signal,
                0.62,
                format!("{} has only one signed direction", balance.target_name),
                format!("{} opposing effect", balance.target_name),
            ));
        }
    }
    for id in s.inquiries.keys().filter(|id| q.is_none_or(|q| q == *id)) {
        for d in crate::score::profile_diagnostics(s, id) {
            let axes = d
                .criteria
                .iter()
                .filter_map(|i| s.items.get(i).map(|it| it.text.as_str()))
                .collect::<Vec<_>>()
                .join(", ");
            rows.push(Finding::new(
                d.kind,
                EpistemicTag::Signal,
                0.51,
                format!("{} · {axes}", d.title),
                format!("{} distinguishing profile", d.title),
            ));
        }
    }
    rows
}

pub fn discover(s: &State, q: Option<&InquiryId>) -> Vec<Finding> {
    let mut rows = horizon::horizon(s, q);
    rows.extend(abc(s, q));
    rows.extend(diagnostics(s, q, &causal::report_for(s, q)));
    for b in motif::bisociate(s, q, 24) {
        rows.push(Finding::new(
            "analogy",
            b.tag,
            b.score,
            format!(
                "{} ↔ {} (structural similarity {:.2}, lexical overlap {:.2})",
                b.left_name, b.right_name, b.motif_sim, b.lexical_jaccard
            ),
            format!("{} {} mismatch", b.left_name, b.right_name),
        ));
    }
    for p in s.pending_queue.values() {
        if q.is_some_and(|id| {
            s.proposal_meta
                .get(&p.proposal)
                .and_then(|m| m.inquiry.as_ref())
                != Some(id)
        }) {
            continue;
        }
        if let Event::Statement(st) = &p.event {
            rows.push(Finding::new(
                st.qualifiers
                    .get("axis")
                    .map(String::as_str)
                    .unwrap_or("proposal"),
                EpistemicTag::Spark,
                0.5,
                st.text.clone(),
                format!("{} falsifier", st.text),
            ));
        }
    }
    let mut ranked = archive(rows);
    prioritize(s, &mut ranked);
    ranked
}
