//! One bounded, three-scale view over the index and re-sliced raw spans.
use crate::{
    causal, discover,
    model::*,
    motif, score,
    store::{Store, StoreError},
};
use serde_json::{Value, json};
use std::collections::BTreeSet;
fn clip(t: &str, n: usize) -> String {
    t.chars().take(n).collect()
}
/// Character budget, independent of the UTF-8 width of each code point.
pub fn pack(rows: impl IntoIterator<Item = Value>, budget: usize) -> Vec<Value> {
    let mut left = budget;
    let mut out = Vec::new();
    for row in rows {
        let cost = row.to_string().chars().count() + 1;
        if cost <= left {
            left -= cost;
            out.push(row)
        }
    }
    out
}
pub fn zoom(
    store: &Store,
    query: &str,
    scope: Option<&InquiryId>,
    ppr: bool,
) -> Result<Value, StoreError> {
    let hits = store.search_ranked(query, 8, false, ppr)?;
    let s = store.focus(&hits, scope)?;
    if let Some(q) = scope
        && !s.inquiries.contains_key(q)
    {
        return Err(StoreError::Corrupt(format!("unknown inquiry {q}")));
    }
    let map = causal::canonical_sources(&s);
    let roots = map.values().collect::<BTreeSet<_>>();
    let clusters = roots.len();
    let labels: Vec<_> = causal::cluster_labels(&s, roots)
        .iter()
        .take(8)
        .map(|label| clip(label, 64))
        .collect();
    let mut panorama = vec![
        json!({"source_clusters":clusters,"independent_clusters":clusters,"cluster_labels":labels,"claims_in_focus":s.statements.len()}),
    ];
    for m in motif::bisociate(&s, scope, 3) {
        panorama.push(json!({"bridge":[m.left_name,m.right_name],"ids":[m.left,m.right],"score":m.score,"tag":m.tag}));
    }
    let mut meso = Vec::new();
    for f in crate::horizon::horizon(&s, scope).into_iter().take(8) {
        let row = json!({"axis":f.axis,"tag":f.tag,"reading":clip(&f.text,160),"query":clip(&f.query,80)});
        if f.text.starts_with("Reading A") {
            meso.push(row)
        } else {
            panorama.push(row)
        }
    }
    for q in s
        .inquiries
        .keys()
        .filter(|q| scope.is_none_or(|id| id == *q))
        .take(3)
    {
        for r in score::rank(&s, q, &[]).iter().take(4) {
            let cells: Vec<_> = s
                .cells
                .values()
                .filter(|c| c.option == r.option)
                .take(5)
                .map(|c| json!([c.criterion, c.value]))
                .collect();
            meso.push(json!({"option":clip(&r.option_text,80),"rank":[r.best_rank,r.worst_rank],"criteria":cells,"unknown":r.unknown_criteria}));
        }
    }
    let causal = causal::report_for(&s, scope);
    for c in causal.chains.iter().take(4) {
        meso.push(json!({"chain":c.node_names,"ids":c.nodes,"polarity":c.polarity,"clusters":c.clusters,"independent_clusters":c.independent_clusters,"cluster_labels":c.cluster_labels,"counter":c.counter_search}));
    }
    for cycle in causal.cycle_details.iter().take(2) {
        meso.push(json!({"feedback":cycle}));
    }
    let mut micro = Vec::new();
    let mut seen = BTreeSet::new();
    for id in hits
        .iter()
        .filter(|h| h.kind == "statement")
        .map(|h| StatementId(h.id.clone()))
        .chain(s.statements.keys().cloned())
    {
        if !seen.insert(id.clone()) {
            continue;
        }
        if let Some(q) = scope
            && !s
                .inquiry_statements
                .get(q)
                .is_some_and(|set| set.contains(&id))
        {
            continue;
        }
        let Some(st) = s.statements.get(&id) else {
            continue;
        };
        let tag = discover::tag(&s, st);
        meso.push(json!({"id":id,"claim":clip(&st.text,130),"tag":tag}));
        for ev in store.evidence(&id)?.into_iter().take(1) {
            let quote = clip(&ev.quote, 230);
            let span = Span {
                start: ev.span.start,
                end: ev.span.start + quote.len() as u32,
            };
            micro.push(json!({"claim":id,"source":ev.source,"source_name":s.sources.get(&ev.source).map(causal::source_label),"span":span,"quote":quote,"check":crate::state::latest_check(&s,&id),"retrieved_at":s.sources.get(&ev.source).map(|src|src.retrieved_at)}));
        }
        if micro.len() >= 4 {
            break;
        }
    }
    if micro.is_empty() {
        for hit in hits.iter().filter(|h| h.kind == "sentence").take(3) {
            if let Some((source, span, quote)) = store.sentence_span(&hit.id)? {
                micro.push(json!({"source":source,"span":span,"quote":quote,"check":null}));
            }
        }
    }
    Ok(json!({"macro":pack(panorama,1350),"meso":pack(meso,1550),"micro":pack(micro,1100)}))
}
