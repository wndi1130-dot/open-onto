//! `conserve`, `twins`, `pack` and `discharge`. None of them writes to the ledger, and `twins`
//! and `discharge` do not even open one.
use super::*;
use onto_core::{
    conservation::{self, ConservationReport, Coverage},
    extract, pack, scale,
    store::sha256_hex,
    twins::{OriginalReply, OriginalWindow, TwinManifest, TwinReply, evaluate_twins},
};
use serde::Deserialize;
use serde_json::json;

/// Passages retrieval may offer to one packet.
const MAX_PASSAGES: usize = 64;

/// Verified source texts for the numeric census. A text that is missing is left out and counted
/// by the report; a text that no longer matches its recorded hash stops the run.
pub fn source_texts(
    store: &Store,
    s: &State,
    scope: Option<&InquiryId>,
) -> Result<BTreeMap<SourceId, String>, String> {
    let mut out = BTreeMap::new();
    for id in conservation::census_sources(s, scope).into_keys() {
        let Some(src) = s.sources.get(&id) else {
            continue;
        };
        if let Ok(text) = store.read_source_text(&src.text_sha256) {
            if sha256_hex(text.as_bytes()) != src.text_sha256 {
                return Err(format!("source hash mismatch: {id}"));
            }
            out.insert(id, text);
        }
    }
    Ok(out)
}

pub fn report(
    store: &Store,
    s: &State,
    scope: Option<&InquiryId>,
) -> Result<ConservationReport, String> {
    conservation::conserve(s, scope, &source_texts(store, s, scope)?)
}

pub fn known_scope(s: &State, raw: Option<&str>) -> Result<Option<InquiryId>, String> {
    let scope = raw.map(|q| InquiryId(q.into()));
    if scope.as_ref().is_some_and(|q| !s.inquiries.contains_key(q)) {
        return Err("unknown inquiry".into());
    }
    Ok(scope)
}

fn summary(r: &ConservationReport) -> String {
    let (t, g, h) = (&r.text, &r.gauge, &r.holes);
    let mut out = vec![
        format!(
            "text   {}: {} numbers = {} recorded + {} not recorded ({} documents, {} without text)",
            t.status.as_str(),
            t.balance.total,
            t.balance.accounted,
            t.balance.residual,
            t.documents,
            t.documents_without_text
        ),
        format!(
            "fields: {} held, {} contested, {} quarantined, {} silent; {} likely omissions",
            t.held, t.contested, t.quarantined, t.silent, t.omissions_total
        ),
        format!(
            "gauge  {}: {} independent checks ({} without ratios), {} conflicts",
            g.status.as_str(),
            g.betti1_full,
            g.betti1_abs_only,
            g.conflicts.len()
        ),
        format!(
            "holes  {}: {} legs = {} filled + {} missing; {} forced values, {} findings",
            h.status.as_str(),
            h.balance.total,
            h.balance.accounted,
            h.balance.residual,
            h.holes.len(),
            h.findings.len()
        ),
    ];
    if !t.not_observable_fields.is_empty() {
        out.push(format!(
            "NOT OBSERVABLE: {}",
            t.not_observable_fields.join(", ")
        ));
    }
    if g.skipped_underkeyed > 0 {
        out.push(format!(
            "NOT CHECKED: {} numbers of undated tables lack a row label. A document that contradicts itself there is not reported",
            g.skipped_underkeyed
        ));
    }
    out.extend(alarms(r));
    out.extend(
        h.holes
            .iter()
            .map(|x| format!("? {}: {}", x.missing, x.arithmetic)),
    );
    out.extend(r.limits.iter().map(|l| format!("note: {l}")));
    out.join("\n")
}

/// One line for each conflict and each finding.
fn alarms(r: &ConservationReport) -> Vec<String> {
    let conflicts = r
        .gauge
        .conflicts
        .iter()
        .map(|c| format!("! conflict: {}", c.arithmetic));
    let findings = r.holes.findings.iter().map(|f| {
        format!(
            "! {:?}: {} — {} Ask: {}",
            f.code, f.arithmetic, f.meaning, f.probe
        )
    });
    conflicts.chain(findings).collect()
}

/// Only what a writer has to deal with. Totals of silent fields in a prompt make drafts longer,
/// not better, so there are none here; an empty result still says whether anything was checked.
fn brief(r: &ConservationReport) -> String {
    let alarms = alarms(r);
    if !alarms.is_empty() {
        return alarms.join("\n");
    }
    format!(
        "No conflicts or findings. Ratios: {}. Forced values: {}.",
        r.gauge.status.as_str(),
        r.holes.status.as_str()
    )
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn generate(path: &Path, max: usize) -> Result<TwinManifest, String> {
    let mut windows = Vec::new();
    for (label, file) in scale::local_files(path)? {
        let body = text::normalize(&read(&file)?);
        let spans = text::sentences(&body);
        for (k, w) in extract::adaptive_windows(&spans).into_iter().enumerate() {
            windows.push(OriginalWindow {
                window_id: format!("{label}#{}", k + 1),
                text: extract::format_numbered_sentences(&body, &spans[w.first - 1..w.last]),
            });
        }
    }
    if windows.is_empty() {
        return Err("no readable .txt, .md, .csv or .tsv text found".into());
    }
    Ok(TwinManifest::generate(windows, max))
}

fn jsonl<T: serde::de::DeserializeOwned>(path: &Path) -> Result<Vec<T>, String> {
    read(path)?
        .trim_start_matches('\u{feff}')
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| {
            serde_json::from_str(l).map_err(|e| format!("{}:{}: {e}", path.display(), i + 1))
        })
        .collect()
}

#[derive(Deserialize)]
struct StoredTwinReply {
    twin_id: String,
    model: String,
    reply: String,
}

fn evaluate(manifest: &Path, originals: &Path, replies: &Path) -> Result<Value, String> {
    let manifest = TwinManifest::from_json(read(manifest)?.trim_start_matches('\u{feff}'))?;
    let originals: Vec<OriginalReply> = jsonl(originals)?;
    if let Some(o) = originals
        .iter()
        .find(|o| !manifest.windows.iter().any(|w| w.window_id == o.window_id))
    {
        return Err(format!("window {} is not in the manifest", o.window_id));
    }
    let twins: BTreeMap<&str, _> = manifest.twins.iter().map(|t| (t.twin_id(), t)).collect();
    let replies = jsonl::<StoredTwinReply>(replies)?
        .into_iter()
        .map(|r| {
            let twin = twins
                .get(r.twin_id.as_str())
                .ok_or_else(|| format!("twin {} is not in the manifest", r.twin_id))?;
            Ok(TwinReply {
                twin,
                model: r.model,
                reply: r.reply,
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(json!(evaluate_twins(&originals, &replies)))
}

fn packet(
    store: &Store,
    query: &str,
    inquiry: Option<&str>,
    budget: usize,
) -> Result<pack::Packet, String> {
    let s = store.load_state().map_err(|e| e.to_string())?;
    let scope = known_scope(&s, inquiry)?;
    let hits = store
        .search_ranked(query, MAX_PASSAGES, false, true)
        .map_err(|e| e.to_string())?;
    let ranked: Vec<(String, String, String)> = hits
        .into_iter()
        .filter_map(|h| {
            if h.kind != "statement" {
                // A source sentence belongs to no inquiry, so a scoped packet leaves it out,
                // and agent-authored text is never evidence.
                return (scope.is_none()
                    && h.kind == "sentence"
                    && h.origin.is_some_and(|o| o.can_be_evidence()))
                .then_some((h.kind, h.id, h.snippet));
            }
            let id = StatementId(h.id);
            let member = scope.as_ref().is_none_or(|q| {
                s.inquiry_statements
                    .get(q)
                    .is_some_and(|ids| ids.contains(&id))
            });
            let text = s.statements.get(&id)?.text.clone();
            (member && !state::inactive(&s, &id)).then_some((h.kind, id.0, text))
        })
        .collect();
    let bundles = pack::vault_bundles(&s, scope.as_ref())?;
    Ok(pack::compile_packet(query, ranked, &bundles, budget))
}

struct Output {
    value: Value,
    human: String,
    code: i32,
}

fn output(value: impl serde::Serialize, human: String) -> Result<Output, String> {
    Ok(Output {
        value: serde_json::to_value(value).map_err(|e| e.to_string())?,
        human,
        code: EXIT_OK,
    })
}

fn pretty(v: &impl serde::Serialize) -> Result<String, String> {
    serde_json::to_string_pretty(v).map_err(|e| e.to_string())
}

fn execute(dir: &Path, cmd: Cmd) -> Result<Output, String> {
    match cmd {
        Cmd::Twins {
            action: TwinsAction::Generate { path, max },
        } => {
            let m = generate(&path, max)?;
            let human = pretty(&m)?;
            output(m, human)
        }
        Cmd::Twins {
            action:
                TwinsAction::Eval {
                    manifest,
                    originals,
                    twins,
                },
        } => {
            let v = evaluate(&manifest, &originals, &twins)?;
            let human = pretty(&v)?;
            output(v, human)
        }
        Cmd::Discharge { draft, pack } => {
            let packet: pack::Packet =
                serde_json::from_str(read(&pack)?.trim_start_matches('\u{feff}'))
                    .map_err(|e| format!("{}: {e}", pack.display()))?;
            let r = pack::check_discharge(&read(&draft)?, &packet.bundles.chosen)?;
            let mut human = format!(
                "{}: {} compiled = {} discharged + {} undischarged",
                r.status.as_str(),
                r.balance.total,
                r.balance.accounted,
                r.balance.residual
            );
            if !r.undischarged.is_empty() {
                human.push('\n');
                human.push_str(&pack::revision_request(&r));
            }
            if r.status == Coverage::NotChecked {
                eprintln!("NOT CHECKED: the packet holds no bundles, so nothing was tested");
            }
            // A gate must fail the shell command too, not only say so in its text.
            let code = if r.undischarged.is_empty() {
                EXIT_OK
            } else {
                EXIT_VERIFY
            };
            Ok(Output {
                code,
                ..output(r, human)?
            })
        }
        Cmd::Conserve {
            inquiry,
            brief: short,
        } => {
            let store = Store::open_existing(dir).map_err(|e| e.to_string())?;
            let s = store.load_state().map_err(|e| e.to_string())?;
            let scope = known_scope(&s, inquiry.as_deref())?;
            let r = report(&store, &s, scope.as_ref())?;
            commands::timings(&store);
            if short {
                let value = json!({
                    "conflicts": r.gauge.conflicts,
                    "findings": r.holes.findings,
                    "status": {"gauge": r.gauge.status, "holes": r.holes.status},
                });
                return output(value, brief(&r));
            }
            let human = summary(&r);
            output(r, human)
        }
        Cmd::Pack {
            query,
            budget,
            inquiry,
        } => {
            let store = Store::open_existing(dir).map_err(|e| e.to_string())?;
            let p = packet(&store, &query, inquiry.as_deref(), budget)?;
            commands::timings(&store);
            let human = p.markdown();
            output(p, human)
        }
        _ => Err("not a conservation command".into()),
    }
}

pub fn run(dir: &Path, json: bool, cmd: Cmd) -> i32 {
    match execute(dir, cmd) {
        Ok(o) => {
            if !print_json(&o.value, json) {
                println!("{}", o.human.trim_end());
            }
            o.code
        }
        Err(e) => {
            eprintln!("error: {e}");
            EXIT_USAGE
        }
    }
}
