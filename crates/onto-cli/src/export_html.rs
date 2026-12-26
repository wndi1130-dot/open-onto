//! Single-file offline HTML workbench exporter (`onto export --html`) and built-in `onto demo`.
//! Security invariants:
//! - Strict SHA-256 CSP over embedded CSS/JS (zero external URLs, zero `eval`, zero `innerHTML`).
//! - Unicode-escaped JSON inside inert `<script type="application/json">`.
//! - `--public` redacts local file paths, HumanNote items, pending inbox, and speakers.
//! - Atomic write via `wiki::write_atomic_windows_safe` and safe OS browser launch (no shell interpolation).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use onto_core::model::*;
use onto_core::{
    causal,
    conservation::{self, ConservationReport, Coverage},
    crux, discover, dynamics, horizon, manifold, scale, score, sheaf, state, units, wiki,
};

const EXPLORER_HTML: &str = include_str!("../assets/explorer.html");
const EXPLORER_CSS: &str = include_str!("../assets/explorer.css");
const EXPLORER_JS: &str = include_str!("../assets/explorer.js");

const MAX_RENDERED_NODES: usize = 600;

fn base64_std(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn sha256_b64(s: &str) -> String {
    let digest = Sha256::digest(s.as_bytes());
    base64_std(digest.as_slice())
}

/// Escape `<`, `>`, `&`, U+2028, U+2029 so embedded JSON can NEVER break out of `<script type="application/json">`.
pub fn escape_json_for_script(raw_json: &str) -> String {
    let mut out = String::with_capacity(raw_json.len() + 32);
    for ch in raw_json.chars() {
        match ch {
            '<' => out.push_str("\\u003c"),
            '>' => out.push_str("\\u003e"),
            '&' => out.push_str("\\u0026"),
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            _ => out.push(ch),
        }
    }
    out
}

fn escape_html_text(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn redact_uri(uri: &str, public: bool) -> String {
    if !public {
        return uri.to_owned();
    }
    if uri.starts_with("http://") || uri.starts_with("https://") {
        return uri.to_owned();
    }
    let digest = onto_core::store::sha256_hex(uri.as_bytes());
    format!("redacted-local:{}", &digest[..8])
}

#[derive(Debug, Clone)]
pub struct ExportOptions {
    pub inquiry: Option<InquiryId>,
    pub public: bool,
    pub obsidian_vault: Option<String>,
    pub title: Option<String>,
    /// Source texts for the numeric census. Only counts from them reach the page.
    pub texts: BTreeMap<SourceId, String>,
}

/// One-line result of a conservation check. The words carry the result; color only repeats it.
#[derive(Serialize)]
struct Badge {
    name: &'static str,
    status: &'static str,
    text: String,
}

fn conservation_badges(r: &ConservationReport) -> [Badge; 3] {
    let badge = |name, checked: Coverage, bad: bool, open: bool, text: String| {
        let (status, text) = match (checked, bad, open) {
            (Coverage::NotChecked, ..) => ("missing", "NOT CHECKED".to_owned()),
            (_, true, _) => ("conflict", text),
            (_, _, true) => ("signal", text),
            _ => ("verified", text),
        };
        Badge { name, status, text }
    };
    let (t, g, h) = (&r.text, &r.gauge, &r.holes);
    [
        badge(
            "conservation",
            t.status,
            t.contested > 0,
            t.balance.residual > 0,
            format!(
                "{} numbers = {} recorded + {} not recorded; {} contested fields",
                t.balance.total, t.balance.accounted, t.balance.residual, t.contested
            ),
        ),
        badge(
            "gauge",
            g.status,
            !g.conflicts.is_empty(),
            false,
            format!(
                "β₁ = {} independent checks, {} contradictions",
                g.betti1_full,
                g.conflicts.len()
            ),
        ),
        badge(
            "holes",
            h.status,
            !h.findings.is_empty(),
            h.balance.residual > 0,
            format!(
                "{} legs = {} filled + {} missing; {} findings",
                h.balance.total,
                h.balance.accounted,
                h.balance.residual,
                h.findings.len()
            ),
        ),
    ]
}

#[derive(Serialize)]
struct AlertRow {
    status: &'static str,
    kind: String,
    title: String,
    message: String,
    statements: Vec<String>,
    quotes: Vec<String>,
    wiki_file: Option<String>,
}

#[derive(Serialize)]
struct LedgerRow {
    status: &'static str,
    statement_id: String,
    subject: String,
    metric: String,
    value: String,
    period: Option<String>,
    basis: Option<String>,
    modality: String,
    speaker: Option<String>,
    claim: String,
    quote: String,
    source: String,
    wiki_file: Option<String>,
}

#[derive(Serialize)]
struct GraphNode {
    id: String,
    name: String,
    kind: String,
    layer: &'static str,
    degree: usize,
    hyper: bool,
    x: f64,
    y: f64,
}

#[derive(Serialize)]
struct GraphEdge {
    src: String,
    dst: String,
    src_name: String,
    dst_name: String,
    label: String,
    kind: &'static str,
}

/// Build a strictly redacted copy of `State` for `--public` HTML export (H1):
/// strips every `HumanNote`/`AgentText` source, every statement citing them, and all
/// derived conflicts, links, hyperlinks, measurements, frames, pending items, episodes,
/// and speakers BEFORE running any alert/crux/whatif/signpost computation.
fn redact_public_state(s: &State) -> State {
    let mut out = s.clone();
    let private_sources: BTreeSet<SourceId> = out
        .sources
        .iter()
        .filter(|(_, src)| matches!(src.origin, Origin::HumanNote | Origin::AgentText))
        .map(|(id, _)| id.clone())
        .collect();
    let private_stmts: BTreeSet<StatementId> = out
        .statements
        .iter()
        .filter(|(_, st)| {
            st.evidence
                .iter()
                .any(|e| private_sources.contains(&e.source))
        })
        .map(|(id, _)| id.clone())
        .collect();
    out.sources.retain(|id, _| !private_sources.contains(id));
    for src in out.sources.values_mut() {
        src.uri = redact_uri(&src.uri, true);
    }
    out.statements.retain(|id, _| !private_stmts.contains(id));
    for st in out.statements.values_mut() {
        st.speaker = None;
    }
    for set in out.inquiry_statements.values_mut() {
        set.retain(|id| !private_stmts.contains(id));
    }
    let removed_links: BTreeSet<LinkId> = out
        .links
        .iter()
        .filter(|(_, l)| private_stmts.contains(&l.statement))
        .map(|(id, _)| id.clone())
        .collect();
    out.links.retain(|id, _| !removed_links.contains(id));
    out.link_attrs.retain(|id, _| !removed_links.contains(id));
    out.hyperlinks
        .retain(|_, h| !private_stmts.contains(&h.statement));
    out.measurements
        .retain(|_, m| !private_stmts.contains(&m.statement));
    out.observations
        .retain(|sid, _| !private_stmts.contains(sid));
    out.frames.retain(|sid, _| !private_stmts.contains(sid));
    out.mentions.retain(|(sid, _)| !private_stmts.contains(sid));
    out.conflicts
        .retain(|(a, b), _| !private_stmts.contains(a) && !private_stmts.contains(b));
    out.checks.retain(|sid, _| !private_stmts.contains(sid));
    out.retractions
        .retain(|sid, _| !private_stmts.contains(sid));
    out.pending_queue.clear();
    out.episodes.clear();
    out.human_texts.clear();
    out
}

pub fn render_state_html(s_raw: &State, opts: &ExportOptions) -> Result<String, String> {
    let redacted_owned;
    let s: &State = if opts.public {
        redacted_owned = redact_public_state(s_raw);
        &redacted_owned
    } else {
        s_raw
    };
    let scope = opts.inquiry.as_ref();
    if let Some(q) = scope
        && !s.inquiries.contains_key(q)
    {
        return Err(format!("unknown inquiry {q}"));
    }
    let in_scope = |sid: &StatementId| -> bool {
        if state::inactive(s, sid) {
            return false;
        }
        scope.is_none_or(|q| {
            s.inquiry_statements
                .get(q)
                .is_some_and(|set| set.contains(sid))
        })
    };

    let wiki_file_for = |q: Option<&InquiryId>| -> Option<String> {
        if opts.public {
            return None;
        }
        let q = q?;
        let inq = s.inquiries.get(q)?;
        let fname = wiki::safe_filename(&format!("{}_{}", inq.title, q.as_str()));
        (!fname.contains("..") && !fname.contains(':') && !fname.starts_with('/')).then_some(fname)
    };
    let active_wiki = wiki_file_for(scope);

    // 1. Collect alerts from sheaf, scale, dynamics, horizon
    let sheaf_scan = sheaf::scan_tensions(s, scope);
    let scale_findings = scale::audit_vault(s, scope);
    let dyn_findings = dynamics::audit_dynamics(s, scope);
    let hor_conflicts: Vec<_> = horizon::horizon(s, scope)
        .into_iter()
        .filter(|f| f.axis == "numeric_conflict")
        .collect();
    let cov = sheaf::coverage_map(s, scope);
    let conserved = conservation::conserve(s, scope, &opts.texts)?;

    let quotes_of = |sids: &[StatementId]| -> Vec<String> {
        sids.iter()
            .filter_map(|id| s.statements.get(id))
            .map(|st| {
                st.evidence
                    .first()
                    .map(|e| e.quote.clone())
                    .unwrap_or_else(|| st.text.clone())
            })
            .collect()
    };

    let mut alerts = Vec::new();
    for t in &sheaf_scan.tensions {
        let status = match t.kind {
            sheaf::TensionKind::RegimeBoundary => "regime_split",
            sheaf::TensionKind::OpposingMechanisms => "opposing",
            sheaf::TensionKind::DirectClash | sheaf::TensionKind::OrderParadox => "conflict",
            sheaf::TensionKind::RegimeUnknown => "missing",
        };
        let mut sids = t.positive_statements.clone();
        sids.extend(t.negative_statements.iter().cloned());
        alerts.push(AlertRow {
            status,
            kind: format!("{:?}", t.kind),
            title: format!("{} -> {}", t.source_entity, t.target_entity),
            message: t.message.clone(),
            statements: sids.iter().map(|x| x.0.clone()).collect(),
            quotes: quotes_of(&sids),
            wiki_file: active_wiki.clone(),
        });
    }
    for f in &scale_findings {
        let status = match f.code {
            scale::AuditCode::DoubleDeduction => "double_deduction",
            scale::AuditCode::ScaleBridgeMissing => "missing",
            _ => "conflict",
        };
        alerts.push(AlertRow {
            status,
            kind: format!("{:?}", f.code),
            title: format!("Scale / Conservation: {:?}", f.code),
            message: f.arithmetic.clone(),
            statements: f.statements.iter().map(|x| x.0.clone()).collect(),
            quotes: quotes_of(&f.statements),
            wiki_file: active_wiki.clone(),
        });
    }
    for d in &dyn_findings {
        alerts.push(AlertRow {
            status: "signal",
            kind: format!("{:?}", d.kind),
            title: format!("Causal Dynamics: {:?}", d.kind),
            message: format!("{} ({})", d.message, d.disclaimer),
            statements: vec![d.statement.0.clone()],
            quotes: quotes_of(std::slice::from_ref(&d.statement)),
            wiki_file: active_wiki.clone(),
        });
    }
    for nc in &hor_conflicts {
        alerts.push(AlertRow {
            status: "conflict",
            kind: "NumericConflict".into(),
            title: nc.query.clone(),
            message: nc.text.clone(),
            statements: nc.evidence.iter().map(|x| x.0.clone()).collect(),
            quotes: quotes_of(&nc.evidence),
            wiki_file: active_wiki.clone(),
        });
    }

    let necessity = conserved.holes.findings.iter().map(|f| {
        (
            format!("{:?}", f.code),
            "Whole and parts disagree",
            format!("{} — {} Ask: {}", f.arithmetic, f.meaning, f.probe),
            &f.statements,
        )
    });
    let gauge = conserved.gauge.conflicts.iter().map(|c| {
        (
            "GaugeConflict".to_owned(),
            "Values and ratios have no common solution",
            c.arithmetic.clone(),
            &c.statements,
        )
    });
    alerts.extend(
        gauge
            .chain(necessity)
            .map(|(kind, title, message, sids)| AlertRow {
                status: "conflict",
                kind,
                title: title.into(),
                message,
                statements: sids.iter().map(|x| x.0.clone()).collect(),
                quotes: quotes_of(sids),
                wiki_file: active_wiki.clone(),
            }),
    );

    // 2. Cross-Document Numeric & Claim Ledger
    let mut ledger = Vec::new();
    let conflict_stmts: BTreeSet<StatementId> = hor_conflicts
        .iter()
        .flat_map(|c| c.evidence.iter().cloned())
        .collect();
    let double_ded_stmts: BTreeSet<StatementId> = scale_findings
        .iter()
        .filter(|f| f.code == scale::AuditCode::DoubleDeduction)
        .flat_map(|f| f.statements.iter().cloned())
        .collect();

    for m in s.measurements.values() {
        if !in_scope(&m.statement) {
            continue;
        }
        let Some(st) = s.statements.get(&m.statement) else {
            continue;
        };
        let status = if double_ded_stmts.contains(&m.statement) {
            "double_deduction"
        } else if conflict_stmts.contains(&m.statement) {
            "conflict"
        } else if st.modality == Modality::Asserted
            && discover::tag(s, st) == discover::EpistemicTag::Grounded
        {
            "verified"
        } else {
            "signal"
        };
        let src_lbl = st
            .evidence
            .first()
            .and_then(|e| s.sources.get(&e.source))
            .map(|src| format!("{} ({})", src.title, redact_uri(&src.uri, opts.public)))
            .unwrap_or_else(|| "unlinked".into());
        ledger.push(LedgerRow {
            status,
            statement_id: m.statement.0.clone(),
            subject: causal::name(s, &m.entity).into(),
            metric: m.metric.clone(),
            value: format!("{} ({:.4} {})", m.raw, m.lo, m.unit),
            period: st.valid_from.as_ref().map(|d| d.0.clone()),
            basis: m.basis.clone(),
            modality: format!("{:?}", st.modality).to_ascii_lowercase(),
            speaker: if opts.public {
                None
            } else {
                st.speaker.clone()
            },
            claim: st.text.clone(),
            quote: st
                .evidence
                .first()
                .map(|e| e.quote.clone())
                .unwrap_or_else(|| st.text.clone()),
            source: src_lbl,
            wiki_file: active_wiki.clone(),
        });
    }
    let measured_stmts: BTreeSet<&StatementId> =
        s.measurements.values().map(|m| &m.statement).collect();
    for (sid, st) in &s.statements {
        if !in_scope(sid) || measured_stmts.contains(sid) {
            continue;
        }
        let obs = units::observations(st);
        let val_str = if obs.is_empty() {
            "-".into()
        } else {
            obs.iter()
                .take(3)
                .map(|o| format!("{} {}", o.value, o.unit))
                .collect::<Vec<_>>()
                .join("; ")
        };
        let status = if conflict_stmts.contains(sid) {
            "conflict"
        } else {
            match discover::tag(s, st) {
                discover::EpistemicTag::Grounded if st.modality == Modality::Asserted => "verified",
                discover::EpistemicTag::Contested => "conflict",
                _ => "signal",
            }
        };
        let src_lbl = st
            .evidence
            .first()
            .and_then(|e| s.sources.get(&e.source))
            .map(|src| format!("{} ({})", src.title, redact_uri(&src.uri, opts.public)))
            .unwrap_or_else(|| "unlinked".into());
        ledger.push(LedgerRow {
            status,
            statement_id: sid.0.clone(),
            subject: st
                .qualifiers
                .get("subject")
                .cloned()
                .unwrap_or_else(|| st.text.chars().take(36).collect()),
            metric: st.qualifiers.get("metric").cloned().unwrap_or_default(),
            value: val_str,
            period: st.valid_from.as_ref().map(|d| d.0.clone()),
            basis: st.qualifiers.get("basis").cloned(),
            modality: format!("{:?}", st.modality).to_ascii_lowercase(),
            speaker: if opts.public {
                None
            } else {
                st.speaker.clone()
            },
            claim: st.text.clone(),
            quote: st
                .evidence
                .first()
                .map(|e| e.quote.clone())
                .unwrap_or_else(|| st.text.clone()),
            source: src_lbl,
            wiki_file: active_wiki.clone(),
        });
    }

    // 3. Precomputed deterministic orthographic 2.5D Strata (cap 600 nodes) + PAOHVis hyperlinks
    let canon = state::canonical_entities(s).0;
    let root = |id: &EntityId| canon.get(id).unwrap_or(id).clone();
    let mut degrees: BTreeMap<EntityId, usize> = BTreeMap::new();
    let mut raw_edges: Vec<(EntityId, EntityId, String, &'static str)> = Vec::new();
    for l in s.links.values() {
        if !in_scope(&l.statement) {
            continue;
        }
        let (a, b) = (root(&l.src), root(&l.dst));
        *degrees.entry(a.clone()).or_insert(0) += 1;
        *degrees.entry(b.clone()).or_insert(0) += 1;
        let kind = match s.link_attrs.get(&l.id).and_then(|x| x.polarity) {
            Some(Polarity::Promotes) => "promotes",
            Some(Polarity::Inhibits) => "inhibits",
            None => "neutral",
        };
        raw_edges.push((a, b, l.label.clone(), kind));
    }
    let mut paoh_hyperlinks = Vec::new();
    for h in s.hyperlinks.values() {
        if !in_scope(&h.statement) {
            continue;
        }
        let members: Vec<Value> = h
            .members
            .iter()
            .map(|m| {
                let r = root(&m.entity);
                *degrees.entry(r.clone()).or_insert(0) += 1;
                json!({
                    "entity": causal::name(s, &r),
                    "role": format!("{:?}", m.role).to_ascii_lowercase()
                })
            })
            .collect();
        paoh_hyperlinks.push(json!({
            "id": h.id.0,
            "combinator": format!("{:?}", h.combinator),
            "label": h.label,
            "members": members
        }));
        if let Some(eff) = h.members.iter().find(|m| m.role == HyperRole::Effect) {
            let eff_r = root(&eff.entity);
            let kind = match h.polarity {
                Some(Polarity::Promotes) => "promotes",
                Some(Polarity::Inhibits) => "inhibits",
                None => "neutral",
            };
            for m in &h.members {
                if matches!(m.role, HyperRole::Cause | HyperRole::Agent) {
                    raw_edges.push((root(&m.entity), eff_r.clone(), h.label.clone(), kind));
                }
            }
        }
    }
    // Tag tension edges for visual differentiation
    let tension_pairs: BTreeMap<(String, String), &'static str> = sheaf_scan
        .tensions
        .iter()
        .map(|t| {
            let k = match t.kind {
                sheaf::TensionKind::RegimeBoundary => "regime_boundary",
                sheaf::TensionKind::OpposingMechanisms => "opposing",
                _ => "inhibits",
            };
            ((t.source_entity.clone(), t.target_entity.clone()), k)
        })
        .collect();

    let mut ranked_entities: Vec<(EntityId, usize)> = degrees.into_iter().collect();
    ranked_entities.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let folded = ranked_entities.len().saturating_sub(MAX_RENDERED_NODES);
    ranked_entities.truncate(MAX_RENDERED_NODES);
    let kept: BTreeSet<EntityId> = ranked_entities.iter().map(|(e, _)| e.clone()).collect();

    let mut by_layer: BTreeMap<&'static str, Vec<(EntityId, usize)>> = BTreeMap::new();
    for (eid, deg) in ranked_entities {
        let layer = match s.scales.get(&eid) {
            Some(ScaleLevel::Macro) => "macro",
            Some(ScaleLevel::Meso) => "meso",
            Some(ScaleLevel::Micro) => "micro",
            None => "unanchored",
        };
        by_layer.entry(layer).or_default().push((eid, deg));
    }

    let mut nodes = Vec::new();
    let layer_y = [
        ("macro", 74.0),
        ("meso", 194.0),
        ("micro", 314.0),
        ("unanchored", 434.0),
    ];
    for (ly, base_y) in layer_y {
        let list = by_layer.remove(ly).unwrap_or_default();
        let n = list.len().max(1);
        for (idx, (eid, deg)) in list.into_iter().enumerate() {
            let t = if n == 1 {
                0.5
            } else {
                idx as f64 / (n - 1) as f64
            };
            let x = 75.0 + t * 810.0;
            let y = base_y + if idx % 2 == 0 { -14.0 } else { 14.0 };
            let ent = s.entities.get(&eid);
            nodes.push(GraphNode {
                id: eid.0.clone(),
                name: causal::name(s, &eid).into(),
                kind: ent
                    .map(|e| e.kind.clone())
                    .unwrap_or_else(|| "unknown".into()),
                layer: ly,
                degree: deg,
                hyper: false,
                x,
                y,
            });
        }
    }

    let mut edges = Vec::new();
    for (a, b, label, mut kind) in raw_edges {
        if !kept.contains(&a) || !kept.contains(&b) {
            continue;
        }
        let na = causal::name(s, &a).to_owned();
        let nb = causal::name(s, &b).to_owned();
        if let Some(&tk) = tension_pairs.get(&(na.clone(), nb.clone())) {
            kind = tk;
        }
        edges.push(GraphEdge {
            src: a.0,
            dst: b.0,
            src_name: na,
            dst_name: nb,
            label,
            kind,
        });
    }

    // 4. Crux + What-If + Signposts
    let crux_cards: Vec<Value> = crux::cards(s, scope)
        .into_iter()
        .map(|c| {
            json!({
                "id": c.id,
                "title": c.title,
                "reading_a": c.reading_a,
                "reading_b": c.reading_b,
                "check": c.distinguishing_observation
            })
        })
        .collect();

    let target_inq = scope
        .cloned()
        .or_else(|| s.inquiries.keys().next().cloned());
    let whatif = target_inq.as_ref().map(|q| build_whatif_model(s, q));
    let signposts = target_inq
        .as_ref()
        .and_then(|q| manifold::rank_signposts(s, q).ok())
        .unwrap_or_default();

    let title_str = opts.title.clone().unwrap_or_else(|| {
        target_inq
            .as_ref()
            .and_then(|q| s.inquiries.get(q))
            .map(|i| format!("open-onto · {}", i.title))
            .unwrap_or_else(|| "open-onto v3.0 Workbench".into())
    });

    let fill_summary = format!(
        "Fill summary: {} statements · {} measurements · {} hyperlinks · {}/{} signed links · {} scale anchors · {} framed",
        cov.total_statements,
        cov.total_measurements,
        cov.total_hyperlinks,
        cov.signed_links,
        cov.total_links,
        cov.scale_anchored_entities,
        cov.framed_statements
    );

    let payload = json!({
        "title": title_str,
        "public_redacted": opts.public,
        "obsidian_vault": if opts.public { None } else { opts.obsidian_vault.clone() },
        "summary": {
            "statements": cov.total_statements,
            "measurements": cov.total_measurements,
            "hyperlinks": cov.total_hyperlinks,
            "signed_links": cov.signed_links,
            "total_links": cov.total_links,
            "fill_summary": fill_summary,
            "badges": conservation_badges(&conserved)
        },
        "alerts": alerts,
        "ledger": ledger,
        "graph": {
            "nodes": nodes,
            "edges": edges,
            "hyperlinks": paoh_hyperlinks,
            "folded": folded
        },
        "crux": crux_cards,
        "whatif": whatif,
        "signposts": signposts
    });

    assemble_html(&title_str, &payload)
}

pub fn render_local_audit_html(
    audit: &scale::LocalFolderAudit,
    public: bool,
) -> Result<String, String> {
    let title = format!(
        "open-onto Zero-Key Audit · {}",
        if public { "local-folder" } else { &audit.root }
    );
    let mut alerts = Vec::new();
    for grp in &audit.duplicate_content_groups {
        alerts.push(json!({
            "status": "signal",
            "kind": "DuplicateSource",
            "title": "Identical source content across multiple files",
            "message": format!("Exact SHA-256 match across: {}", grp.join(", ")),
            "statements": [],
            "quotes": [grp.join(", ")],
            "wiki_file": null
        }));
    }
    for sp in &audit.unit_spreads {
        if sp.distinct_files >= 2 && sp.ratio >= 5.0 {
            alerts.push(json!({
                "status": "conflict",
                "kind": "UnitScaleSpread",
                "title": format!("Wide {} spread ({:.1}x across {} files)", sp.unit, sp.ratio, sp.distinct_files),
                "message": format!("Min {:.4} vs Max {:.4} {} — verify multiplier/scope alignment", sp.min_value, sp.max_value, sp.unit),
                "statements": [],
                "quotes": sp.samples,
                "wiki_file": null
            }));
        }
    }
    let ledger: Vec<Value> = audit
        .measures
        .iter()
        .take(500)
        .map(|m| {
            json!({
                "status": "signal",
                "statement_id": format!("{}:L{}", m.file, m.line_no),
                "subject": m.file,
                "metric": m.kind_hint,
                "value": format!("{} ({:.4} {})", m.raw, m.value, m.unit),
                "period": null,
                "basis": null,
                "modality": "asserted",
                "speaker": null,
                "claim": m.context,
                "quote": m.context,
                "source": format!("{}:L{}", m.file, m.line_no),
                "wiki_file": null
            })
        })
        .collect();
    let payload = json!({
        "title": title,
        "public_redacted": public,
        "obsidian_vault": null,
        "summary": {
            "statements": audit.files_scanned,
            "measurements": audit.total_measures,
            "hyperlinks": 0,
            "signed_links": 0,
            "total_links": 0,
            "fill_summary": audit.fill_note
        },
        "alerts": alerts,
        "ledger": ledger,
        "graph": { "nodes": [], "edges": [], "hyperlinks": [], "folded": 0 },
        "crux": [],
        "whatif": null,
        "signposts": []
    });
    assemble_html(&title, &payload)
}

fn build_whatif_model(s: &State, inquiry: &InquiryId) -> Value {
    let options: Vec<Value> = s
        .items
        .values()
        .filter(|i| {
            &i.inquiry == inquiry
                && i.slot == "option"
                && s.item_states.get(&i.id) != Some(&ItemState::Dropped)
        })
        .map(|i| json!({"id": i.id.0, "name": i.text}))
        .collect();
    let mut criteria = Vec::new();
    let mut crit_map: BTreeMap<ItemId, &Criterion> = BTreeMap::new();
    for (cid, c) in &s.criteria {
        if let Some(it) = s.items.get(cid)
            && &it.inquiry == inquiry
            && s.item_states.get(cid) != Some(&ItemState::Dropped)
        {
            crit_map.insert(cid.clone(), c);
            let (dir, limit) = match c.direction {
                Direction::HigherBetter => ("higher", None),
                Direction::LowerBetter => ("lower", None),
                Direction::AtLeast { limit } => ("at_least", Some(limit)),
                Direction::AtMost { limit } => ("at_most", Some(limit)),
            };
            criteria.push(json!({
                "id": cid.0,
                "name": it.text,
                "weight": c.weight,
                "dir": dir,
                "limit": limit
            }));
        }
    }
    // H5: Merge evaluated formula cells identically to Rust `score::rank_with_weights`,
    // and export `is_rating` so JS scores ratings on `(v - 1) / 4` instead of min-max rescaling.
    let resolved = onto_core::sim::resolved_cells(s, &[]);
    let mut eff_cells: BTreeMap<(ItemId, ItemId), &Cell> = BTreeMap::new();
    for ((oid, cid), cell) in &s.cells {
        eff_cells.insert((oid.clone(), cid.clone()), cell);
    }
    for cell in &resolved {
        eff_cells.insert((cell.option.clone(), cell.criterion.clone()), cell);
    }
    let mut cells = serde_json::Map::new();
    for ((oid, cid), cell) in eff_cells {
        let Some(c) = crit_map.get(&cid) else {
            continue;
        };
        let key = format!("{}|{}", oid.0, cid.0);
        let val = match score::numeric(&cell.value, c) {
            Some((lo, hi, is_rating)) => {
                json!({"k": "num", "lo": lo, "hi": hi, "is_rating": is_rating})
            }
            None => json!({"k": "unknown"}),
        };
        cells.insert(key, val);
    }
    json!({"options": options, "criteria": criteria, "cells": cells})
}

/// Normalize CRLF to LF before hashing & embedding (H6) and substitute all placeholders
/// in a single pass so literal `__ONTO_JS__` inside source JSON can never corrupt HTML.
fn assemble_html(title: &str, payload: &Value) -> Result<String, String> {
    let html_tpl = EXPLORER_HTML.replace("\r\n", "\n");
    let css_lf = EXPLORER_CSS.replace("\r\n", "\n");
    let js_lf = EXPLORER_JS.replace("\r\n", "\n");
    let css_hash = sha256_b64(&css_lf);
    let js_hash = sha256_b64(&js_lf);
    let csp = format!(
        "default-src 'none'; base-uri 'none'; form-action 'none'; connect-src 'none'; object-src 'none'; img-src data:; script-src 'sha256-{js_hash}'; style-src 'sha256-{css_hash}'"
    );
    let json_raw = serde_json::to_string(payload).map_err(|e| e.to_string())?;
    let json_safe = escape_json_for_script(&json_raw);
    let title_safe = escape_html_text(title);

    let tokens: [(&str, &str); 5] = [
        ("__ONTO_CSP__", &csp),
        ("__ONTO_TITLE__", &title_safe),
        ("__ONTO_CSS__", &css_lf),
        ("__ONTO_JSON__", &json_safe),
        ("__ONTO_JS__", &js_lf),
    ];
    let mut out =
        String::with_capacity(html_tpl.len() + css_lf.len() + js_lf.len() + json_safe.len() + 256);
    let mut rest = html_tpl.as_str();
    while !rest.is_empty() {
        let next = tokens
            .iter()
            .filter_map(|&(pat, val)| rest.find(pat).map(|pos| (pos, pat.len(), val)))
            .min_by_key(|&(pos, _, _)| pos);
        match next {
            Some((pos, len, val)) => {
                out.push_str(&rest[..pos]);
                out.push_str(val);
                rest = &rest[pos + len..];
            }
            None => {
                out.push_str(rest);
                break;
            }
        }
    }
    Ok(out)
}

pub fn write_html_file(path: &Path, html: &str, force: bool) -> Result<(), String> {
    if path.exists() && !force {
        return Err(format!(
            "refusing to overwrite existing file {} (pass --force to overwrite)",
            path.display()
        ));
    }
    wiki::write_atomic_windows_safe(path, html).map_err(|e| e.to_string())
}

/// Safe native file opener (Windows uses `rundll32.exe url.dll,FileProtocolHandler` with
/// percent-encoded `file:///` URI; never invokes `cmd /C` or shell interpolation).
pub fn open_html_in_browser(path: &Path) -> Result<(), String> {
    let abs = std::fs::canonicalize(path).map_err(|e| e.to_string())?;
    let mut raw = abs.to_string_lossy().replace('\\', "/");
    if let Some(stripped) = raw.strip_prefix("//?/") {
        raw = stripped.to_owned();
    }
    let mut encoded = String::with_capacity(raw.len() + 16);
    for b in raw.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' | b':' => {
                encoded.push(b as char);
            }
            _ => encoded.push_str(&format!("%{b:02X}")),
        }
    }
    let uri = if encoded.starts_with('/') {
        format!("file://{encoded}")
    } else {
        format!("file:///{encoded}")
    };
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", &uri])
            .spawn()
            .map_err(|e| format!("failed to launch browser: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&uri)
            .spawn()
            .map_err(|e| format!("failed to launch browser: {e}"))?;
        Ok(())
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open")
            .arg(&uri)
            .spawn()
            .map_err(|e| format!("failed to launch browser: {e}"))?;
        Ok(())
    }
}

/// Built-in zero-key synthetic teaching demo showcasing 4 concrete catches:
/// 1) `net_of` double deduction, 2) opposing mechanism vs regime boundary,
/// 3) `$815B` vs `$815M` multiplier conflict, 4) `Contested` counterfactual corridor.
pub fn build_demo_state() -> (State, InquiryId) {
    let mut s = State::default();
    let inq = InquiryId("inq_demo".into());
    let lens = Lens::load_from_dir(None, "finance").unwrap_or_else(|_| Lens::builtin("explore"));
    s.inquiries.insert(
        inq.clone(),
        InquiryOpen {
            id: inq.clone(),
            title: "Grid-Scale Storage & Capex Stress Audit (Synthetic Demo)".into(),
            question: "Which infrastructure expansion thesis holds under realistic financing and capex constraints?".into(),
            lens: lens.name.clone(),
        },
    );
    s.inquiry_lens.insert(inq.clone(), lens);

    let src1 = SourceId("src_demo_10k".into());
    let src2 = SourceId("src_demo_press".into());
    let src3 = SourceId("src_demo_imm".into());
    for (id, uri, title) in [
        (
            &src1,
            "https://www.sec.gov/Archives/edgar/demo-10k.htm",
            "ApexGrid FY25 Form 10-K (Synthetic)",
        ),
        (
            &src2,
            "https://news.example.org/apexgrid-capex-summary",
            "Market Wire Capex Summary (Synthetic)",
        ),
        (
            &src3,
            "https://monitor.example.org/grid-regime-study",
            "Independent Grid Market Monitor (Synthetic)",
        ),
    ] {
        s.sources.insert(
            id.clone(),
            Source {
                id: id.clone(),
                origin: Origin::Web,
                uri: uri.into(),
                title: title.into(),
                published: Some(PartialDate("2026-02-15".into())),
                retrieved_at: Ts(1_771_113_600_000),
                raw_sha256: "demo".into(),
                text_sha256: "demo".into(),
                extractor: "demo".into(),
                supersedes: None,
            },
        );
    }

    let e_apex = EntityId("e_apex".into());
    let e_capex = EntityId("e_capex".into());
    let e_rates = EntityId("e_rates".into());
    let e_margin = EntityId("e_margin".into());
    let e_grid = EntityId("e_grid".into());
    for (id, name, kind, lvl) in [
        (&e_apex, "ApexGrid Corp", "org", ScaleLevel::Meso),
        (
            &e_capex,
            "Grid Capex Pipeline",
            "concept",
            ScaleLevel::Macro,
        ),
        (&e_rates, "Real Policy Rates", "concept", ScaleLevel::Macro),
        (&e_margin, "Operating Margin", "concept", ScaleLevel::Micro),
        (
            &e_grid,
            "Interconnection Queue",
            "concept",
            ScaleLevel::Meso,
        ),
    ] {
        s.entities.insert(
            id.clone(),
            Entity {
                id: id.clone(),
                name: name.into(),
                kind: kind.into(),
                context: None,
                aliases: Vec::new(),
                external_ids: BTreeMap::new(),
            },
        );
        s.scales.insert(id.clone(), lvl);
    }

    // 1. $815B vs $815M multiplier conflict across two sources
    let st_b = StatementId("st_demo_b".into());
    let st_m = StatementId("st_demo_m".into());
    let st_opinc = StatementId("st_demo_opinc".into());
    let st_reg1 = StatementId("st_demo_reg1".into());
    let st_reg2 = StatementId("st_demo_reg2".into());
    let st_opp1 = StatementId("st_demo_opp1".into());
    let st_opp2 = StatementId("st_demo_opp2".into());

    let add_stmt = |s: &mut State,
                    id: &StatementId,
                    src: &SourceId,
                    text: &str,
                    quote: &str,
                    modality: Modality,
                    speaker: Option<&str>,
                    quals: &[(&str, &str)]| {
        let mut qm = BTreeMap::new();
        for (k, v) in quals {
            qm.insert((*k).into(), (*v).into());
        }
        s.statements.insert(
            id.clone(),
            Statement {
                id: id.clone(),
                basis: Basis::Reported,
                modality,
                text: text.into(),
                speaker: speaker.map(str::to_owned),
                qualifiers: qm,
                valid_from: Some(PartialDate("2025".into())),
                valid_to: Some(PartialDate("2025".into())),
                evidence: vec![Evidence {
                    source: src.clone(),
                    span: Span {
                        start: 0,
                        end: quote.len() as u32,
                    },
                    quote: quote.into(),
                    stance: Stance::Supports,
                }],
                support_sets: Vec::new(),
            },
        );
        s.checks.insert(
            id.clone(),
            vec![(Actor::Human, Ts(1_771_113_600_000), CheckOutcome::Entails)],
        );
        s.inquiry_statements
            .entry(inq.clone())
            .or_default()
            .insert(id.clone());
    };

    add_stmt(
        &mut s,
        &st_b,
        &src1,
        "ApexGrid FY25 global grid capex backlog reached $815M under GAAP filing.",
        "Total contracted grid capex backlog stood at $815M as of December 31, 2025.",
        Modality::Asserted,
        Some("ApexGrid 10-K"),
        &[("metric", "capex_backlog"), ("basis", "GAAP")],
    );
    add_stmt(
        &mut s,
        &st_m,
        &src2,
        "Market summary misstated ApexGrid grid capex backlog as $815B.",
        "Analysts cited a $815B grid capex backlog for ApexGrid.",
        Modality::Asserted,
        Some("Market Wire"),
        &[("metric", "capex_backlog"), ("basis", "GAAP")],
    );
    add_stmt(
        &mut s,
        &st_opinc,
        &src1,
        "ApexGrid FY25 GAAP Operating Income was $120M after deducting $45M depreciation.",
        "FY25 Operating Income of $120M is reported net of $45M depreciation and amortization.",
        Modality::Asserted,
        Some("ApexGrid 10-K"),
        &[("metric", "operating_income"), ("basis", "GAAP")],
    );
    add_stmt(
        &mut s,
        &st_reg1,
        &src3,
        "Higher Real Policy Rates promote Operating Margin when utility rate-base pass-through is active.",
        "Under regulated pass-through regimes, higher policy rates raise allowed ROE and operating margin.",
        Modality::Asserted,
        Some("Grid Monitor"),
        &[("regime.regulation", "regulated_passthrough")],
    );
    add_stmt(
        &mut s,
        &st_reg2,
        &src3,
        "Higher Real Policy Rates inhibit Operating Margin under merchant unhedged project financing.",
        "Under merchant regimes, higher policy rates compress leveraged project operating margins.",
        Modality::Asserted,
        Some("Grid Monitor"),
        &[("regime.regulation", "merchant_unhedged")],
    );
    add_stmt(
        &mut s,
        &st_opp1,
        &src3,
        "Grid Capex Pipeline expands Interconnection Queue capacity (+).",
        "Capex expansion adds substation transformers and raises interconnection queue throughput.",
        Modality::Asserted,
        Some("Grid Monitor"),
        &[],
    );
    add_stmt(
        &mut s,
        &st_opp2,
        &src3,
        "Grid Capex Pipeline raises Real Policy Rates funding pressure, which inhibits Operating Margin (-).",
        "Heavy capex issuance pushes up funding spread and compresses operating margin through interest cost.",
        Modality::Forecast,
        Some("Grid Monitor"),
        &[],
    );

    // Measurements: $815M vs $815B + net_of double-deduction
    s.measurements.insert(
        MeasurementId("m_demo_1".into()),
        Measurement {
            id: MeasurementId("m_demo_1".into()),
            statement: st_b.clone(),
            entity: e_apex.clone(),
            metric: "capex_backlog".into(),
            kind: QuantityKind::Stock {
                at: Some(PartialDate("2025-12-31".into())),
            },
            raw: "$815M".into(),
            lo: 815e6,
            hi: 815e6,
            unit: "USD".into(),
            basis: Some("GAAP".into()),
            net_of: BTreeSet::new(),
            surrogate_of: None,
            per_denominator: None,
            cue: None,
            lineage: None,
            period_grounded: true,
            period_note: None,
        },
    );
    s.measurements.insert(
        MeasurementId("m_demo_2".into()),
        Measurement {
            id: MeasurementId("m_demo_2".into()),
            statement: st_m.clone(),
            entity: e_apex.clone(),
            metric: "capex_backlog".into(),
            kind: QuantityKind::Stock {
                at: Some(PartialDate("2025-12-31".into())),
            },
            raw: "$815B".into(),
            lo: 815e9,
            hi: 815e9,
            unit: "USD".into(),
            basis: Some("GAAP".into()),
            net_of: BTreeSet::new(),
            surrogate_of: None,
            per_denominator: None,
            cue: None,
            lineage: None,
            period_grounded: true,
            period_note: None,
        },
    );
    s.measurements.insert(
        MeasurementId("m_demo_opinc".into()),
        Measurement {
            id: MeasurementId("m_demo_opinc".into()),
            statement: st_opinc.clone(),
            entity: e_apex.clone(),
            metric: "operating_income".into(),
            kind: QuantityKind::Flow {
                from: Some(PartialDate("2025-01-01".into())),
                to: Some(PartialDate("2025-12-31".into())),
            },
            raw: "$120M".into(),
            lo: 120e6,
            hi: 120e6,
            unit: "USD".into(),
            basis: Some("GAAP".into()),
            net_of: BTreeSet::from(["depreciation".into(), "d&a".into()]),
            surrogate_of: None,
            per_denominator: None,
            cue: None,
            lineage: None,
            period_grounded: true,
            period_note: None,
        },
    );
    // Formula committing double deduction (`operating_income - depreciation`) -> caught by `scale::audit_vault`!
    let f_itm = ItemId("itm_demo_formula".into());
    s.formulas.insert(
        (f_itm.clone(), None),
        Formula {
            target: f_itm,
            option: None,
            expr: "operating_income - depreciation".into(),
            out_unit: "USD".into(),
            vars: BTreeMap::new(),
        },
    );

    // Links: RegimeBoundary (rates -> margin under disjoint regimes) + OpposingMechanisms (capex -> grid -> margin vs capex -> margin)
    let l1 = LinkId("l_demo_reg1".into());
    let l2 = LinkId("l_demo_reg2".into());
    let l3 = LinkId("l_demo_opp1".into());
    let l4 = LinkId("l_demo_opp2".into());
    let l5 = LinkId("l_demo_opp3".into());
    for (id, src, dst, lbl, st, pol) in [
        (
            &l1,
            &e_rates,
            &e_margin,
            "regulated_roe_passthrough",
            &st_reg1,
            Polarity::Promotes,
        ),
        (
            &l2,
            &e_rates,
            &e_margin,
            "merchant_interest_drag",
            &st_reg2,
            Polarity::Inhibits,
        ),
        (
            &l3,
            &e_capex,
            &e_grid,
            "expands_queue",
            &st_opp1,
            Polarity::Promotes,
        ),
        (
            &l4,
            &e_grid,
            &e_margin,
            "raises_utilization",
            &st_opp1,
            Polarity::Promotes,
        ),
        (
            &l5,
            &e_capex,
            &e_margin,
            "capex_funding_drag",
            &st_opp2,
            Polarity::Inhibits,
        ),
    ] {
        s.links.insert(
            id.clone(),
            Link {
                id: id.clone(),
                src: src.clone(),
                dst: dst.clone(),
                family: LinkFamily::Causes,
                label: lbl.into(),
                statement: st.clone(),
            },
        );
        s.link_attrs.insert(
            id.clone(),
            LinkAttr {
                link: id.clone(),
                polarity: Some(pol),
                note: None,
            },
        );
    }

    // HyperLink for PAOHVis matrix demo
    s.hyperlinks.insert(
        HyperLinkId("h_demo_1".into()),
        HyperLink {
            id: HyperLinkId("h_demo_1".into()),
            family: LinkFamily::Causes,
            combinator: HyperCombinator::AllOf,
            members: BTreeSet::from([
                HyperMember {
                    role: HyperRole::Cause,
                    entity: e_capex.clone(),
                },
                HyperMember {
                    role: HyperRole::Condition,
                    entity: e_grid.clone(),
                },
                HyperMember {
                    role: HyperRole::Inhibitor,
                    entity: e_rates.clone(),
                },
                HyperMember {
                    role: HyperRole::Effect,
                    entity: e_margin.clone(),
                },
            ]),
            polarity: Some(Polarity::Promotes),
            guard: RegimeGuard::default(),
            dynamics: None,
            refines: None,
            label: "capex_plus_grid_drives_margin".into(),
            statement: st_opp1.clone(),
        },
    );

    // Decision Matrix with overlapping intervals -> `Contested` corridor in What-If & Manifold!
    let o1 = ItemId("opt_regulated".into());
    let o2 = ItemId("opt_merchant".into());
    let c1 = ItemId("crit_roic".into());
    let c2 = ItemId("crit_queue".into());
    let t1 = ItemId("test_rate_order".into());
    for (id, slot, text) in [
        (&o1, "option", "Regulated Utility Storage"),
        (&o2, "option", "Merchant Peak-Shaving Fleet"),
        (&c1, "criterion", "Unlevered ROIC (%)"),
        (&c2, "criterion", "Queue Delay Risk (months)"),
        (
            &t1,
            "test",
            "FERC rate-base pass-through ruling for Regulated Utility vs Merchant Fleet",
        ),
    ] {
        s.items.insert(
            id.clone(),
            Item {
                id: id.clone(),
                inquiry: inq.clone(),
                slot: slot.into(),
                text: text.into(),
                parent: None,
                statements: vec![st_reg1.clone()],
            },
        );
    }
    s.criteria.insert(
        c1.clone(),
        Criterion {
            item: c1.clone(),
            weight: 1.5,
            direction: Direction::HigherBetter,
            unit: Some("%".into()),
        },
    );
    s.criteria.insert(
        c2.clone(),
        Criterion {
            item: c2.clone(),
            weight: 1.0,
            direction: Direction::LowerBetter,
            unit: Some("months".into()),
        },
    );
    for (o, c, lo, hi, u) in [
        (&o1, &c1, 8.5, 11.5, "%"),
        (&o2, &c1, 7.0, 14.0, "%"),
        (&o1, &c2, 18.0, 24.0, "months"),
        (&o2, &c2, 12.0, 30.0, "months"),
    ] {
        s.cells.insert(
            (o.clone(), c.clone()),
            Cell {
                option: o.clone(),
                criterion: c.clone(),
                value: CellValue::Measure {
                    lo,
                    hi,
                    unit: Some(u.into()),
                },
                statement: None,
            },
        );
    }

    (s, inq)
}
