//! Conservation commands and the vantage view never write to the ledger. Twins
//! and `discharge` do not even open one.
use super::*;
use onto_core::{
    align,
    conservation::{self, ConservationReport, Coverage},
    expect, extract, frontier, pack, scale,
    store::sha256_hex,
    twins::{OriginalReply, OriginalWindow, TwinManifest, TwinReply, evaluate_twins},
    vantage::{self, VantageRequest},
    worlds::Threshold,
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
    let mut out = BTreeMap::<SourceId, String>::new();
    for (id, document) in conservation::census_sources(s, scope) {
        // Mirrors use the same content-addressed file. The first source
        // has already verified those exact bytes for this snapshot.
        if id.as_str() != document
            && let Some(body) = out.get(&SourceId(document))
        {
            out.insert(id, body.clone());
            continue;
        }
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
        .filter(|c| c.assumption_cost == 0)
        .map(|c| format!("! conflict: {}", c.arithmetic));
    let balances = r
        .balances
        .findings
        .iter()
        .filter(|f| f.assumption_cost == 0)
        .map(|f| format!("! {}. {}", f.title, f.arithmetic));
    let findings = r
        .holes
        .findings
        .iter()
        .filter(|f| f.code != conservation::NecessityCode::DirectionReversal)
        .map(|f| {
            format!(
                "! {:?}: {} — {} Ask: {}",
                f.code, f.arithmetic, f.meaning, f.probe
            )
        });
    conflicts.chain(balances).chain(findings).collect()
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
    expand: bool,
    complement: Option<&Path>,
) -> Result<pack::Packet, String> {
    let s = store.load_state().map_err(|e| e.to_string())?;
    let scope = known_scope(&s, inquiry)?;
    let hits = store
        .search_ranked(query, MAX_PASSAGES, false, true)
        .map_err(|e| e.to_string())?;
    let mut retrieved_sources = std::collections::BTreeSet::new();
    let ranked: Vec<(String, String, String)> = hits
        .into_iter()
        .filter_map(|h| {
            if h.kind != "statement" {
                // A source sentence belongs to no inquiry, so a scoped packet leaves it out,
                // and agent-authored text is never evidence.
                return (scope.is_none()
                    && h.kind == "sentence"
                    && h.origin.is_some_and(|o| o.can_be_evidence()))
                .then(|| {
                    if let Some(source) = h.source_id {
                        retrieved_sources.insert(source);
                    }
                    (h.kind, h.id, h.snippet)
                });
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
    let texts = source_texts(store, &s, scope.as_ref())?;
    let draft = complement.map(read).transpose()?;
    frontier::compile_packet(
        &s,
        scope.as_ref(),
        &texts,
        frontier::Request {
            query,
            ranked: &ranked,
            retrieved_sources: &retrieved_sources,
            budget,
            complement: draft.as_deref(),
        },
        expand,
    )
}

// The large reports already implement Serialize. Materializing a second
// JSON object tree copies every string and sorts every record's keys.
#[derive(serde::Serialize)]
#[serde(untagged)]
enum Payload {
    Json(Value),
    Conservation(Box<ConservationReport>),
    Vantage(Box<vantage::VantageReport>),
}

struct Output {
    value: Payload,
    human: String,
    code: i32,
}

fn output(value: impl serde::Serialize, human: String) -> Result<Output, String> {
    Ok(Output {
        value: Payload::Json(serde_json::to_value(value).map_err(|e| e.to_string())?),
        human,
        code: EXIT_OK,
    })
}

fn pretty(v: &impl serde::Serialize) -> Result<String, String> {
    serde_json::to_string_pretty(v).map_err(|e| e.to_string())
}

fn execute(dir: &Path, cmd: Cmd) -> Result<Output, String> {
    match cmd {
        Cmd::Align {
            inquiry,
            audit_keys,
            apply,
            alpha,
            ..
        } => {
            if !(0.0..=1.0).contains(&alpha) {
                return Err("alpha must be between zero and one".into());
            }
            let store = Store::open_existing(dir).map_err(|e| e.to_string())?;
            let s = store.load_state().map_err(|e| e.to_string())?;
            let scope = known_scope(&s, inquiry.as_deref())?;
            let texts = source_texts(&store, &s, scope.as_ref())?;
            if let Some(path) = apply {
                #[derive(Deserialize)]
                #[serde(untagged, deny_unknown_fields)]
                enum Replies {
                    List(Vec<align::BridgeResponse>),
                    Wrapped {
                        responses: Vec<align::BridgeResponse>,
                    },
                }
                let replies: Replies =
                    serde_json::from_str(read(&path)?.trim_start_matches('\u{feff}'))
                        .map_err(|e| format!("{}: {e}", path.display()))?;
                let (Replies::List(responses) | Replies::Wrapped { responses }) = replies;
                let result = align::apply_responses(&s, scope.as_ref(), &texts, &responses, alpha)?;
                commands::timings(&store);
                let human = pretty(&result)?;
                output(result, human)
            } else {
                let prompts = align::propose(&s, scope.as_ref(), &texts)?;
                commands::timings(&store);
                // Keep audit labels outside the blind inputs, even in JSON.
                let questions: Vec<_> = prompts
                    .iter()
                    .map(|p| {
                        json!({
                            "input":p.blind_input(),"masked_input_sha256":p.masked_input_sha256,
                        })
                    })
                    .collect();
                // M2: Default blind manifest emits ONLY blind tasks (never decoy_ids).
                // Separate audit keys require explicit `--audit-keys`.
                let manifest = if audit_keys {
                    let keys: BTreeMap<_, _> =
                        prompts.iter().map(|p| (&p.task_id, &p.decoy_ids)).collect();
                    json!({"tasks": questions, "decoy_ids": keys})
                } else {
                    json!({"tasks": questions})
                };
                let human = pretty(&manifest)?;
                output(manifest, human)
            }
        }
        Cmd::Expect {
            spec: None,
            inquiry,
            thresholds,
            ..
        } => {
            let thresholds = thresholds
                .iter()
                .map(|t| Threshold::parse(t))
                .collect::<Result<Vec<_>, _>>()?;
            let store = Store::open_existing(dir).map_err(|e| e.to_string())?;
            let s = store.load_state().map_err(|e| e.to_string())?;
            let scope = known_scope(&s, inquiry.as_deref())?;
            let texts = source_texts(&store, &s, scope.as_ref())?;
            let report = expect::compute(&s, scope.as_ref(), &texts, &thresholds)?;
            commands::timings(&store);
            let mut lines: Vec<_> = report
                .ledger
                .iter()
                .map(|e| format!("{:?} — {}. {}", e.outcome, e.about, e.detail))
                .collect();
            for e in &report.structural_silences {
                if let Some(r) = &e.receipt {
                    lines.push(format!(
                        "Searched {} sources for {}. Raw match {}.",
                        r.searched_sources,
                        r.query_terms.join(" / "),
                        r.found_in_raw_text
                    ));
                }
            }
            for shift in &report.provenance_shifts {
                lines.push(format!(
                    "{} / {} — {} ({}) → {} ({})",
                    shift.entity,
                    shift.metric,
                    shift.from_note,
                    shift.from_period,
                    shift.to_note,
                    shift.to_period
                ));
            }
            for skew in &report.speaker_skew {
                lines.push(format!(
                    "{} — {} higher, {} lower. Skew flag {}.",
                    skew.speaker, skew.higher_count, skew.lower_count, skew.statistically_skewed
                ));
            }
            for target in report
                .ranked_targets
                .iter()
                .filter(|t| t.decision_relevant)
                .take(5)
            {
                lines.push(format!(
                    "{} ({} laws)",
                    target.prompt_hint, target.laws_unlocked
                ));
            }
            output(report, lines.join("\n"))
        }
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
            let r = pack::check_discharge(&read(&draft)?, &packet)?;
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
                let balances: Vec<_> = r
                    .balances
                    .findings
                    .iter()
                    .filter(|f| f.assumption_cost == 0)
                    .collect();
                let mut value = json!({
                    "conflicts": r.gauge.conflicts.iter().filter(|c|c.assumption_cost==0).collect::<Vec<_>>(),
                    "findings": r.holes.findings.iter().filter(|f|f.code!=conservation::NecessityCode::DirectionReversal).collect::<Vec<_>>(),
                    "status": {"gauge": r.gauge.status, "holes": r.holes.status},
                });
                if !balances.is_empty()
                    && let Some(map) = value.as_object_mut()
                {
                    map.insert("balances".into(), json!(balances));
                }
                return output(value, brief(&r));
            }
            let human = summary(&r);
            Ok(Output {
                value: Payload::Conservation(Box::new(r)),
                human,
                code: EXIT_OK,
            })
        }
        Cmd::Vantage {
            query,
            inquiry,
            thresholds,
            complement,
            budget,
        } => {
            let thresholds = thresholds
                .iter()
                .map(|t| Threshold::parse(t))
                .collect::<Result<Vec<_>, _>>()?;
            let draft = complement.as_deref().map(read).transpose()?;
            let store = Store::open_existing(dir).map_err(|e| e.to_string())?;
            let s = store.load_state().map_err(|e| e.to_string())?;
            let scope = known_scope(&s, inquiry.as_deref())?;
            let texts = source_texts(&store, &s, scope.as_ref())?;
            let report = vantage::compute(
                &s,
                &texts,
                VantageRequest {
                    query: (!query.trim().is_empty()).then_some(query.as_str()),
                    scope: scope.as_ref(),
                    thresholds: &thresholds,
                    complement: draft.as_deref(),
                    budget_tokens: budget,
                },
            )?;
            commands::timings(&store);
            let human = report.markdown();
            Ok(Output {
                value: Payload::Vantage(Box::new(report)),
                human,
                code: EXIT_OK,
            })
        }
        Cmd::Frontier {
            query,
            budget,
            inquiry,
            complement,
        } => {
            let store = Store::open_existing(dir).map_err(|e| e.to_string())?;
            let p = packet(
                &store,
                &query,
                inquiry.as_deref(),
                budget,
                true,
                complement.as_deref(),
            )?;
            commands::timings(&store);
            let human = frontier::markdown(&p.expansion);
            output(
                json!({"query":query,"budget":budget,"tokens_used":frontier::tokens(&p.expansion),
                "cards":p.expansion}),
                human,
            )
        }
        Cmd::Pack {
            query,
            budget,
            inquiry,
            expand,
            complement,
        } => {
            let store = Store::open_existing(dir).map_err(|e| e.to_string())?;
            let p = packet(
                &store,
                &query,
                inquiry.as_deref(),
                budget,
                expand,
                complement.as_deref(),
            )?;
            commands::timings(&store);
            let human = p.markdown();
            output(p, human)
        }
        _ => Err("not a conservation command".into()),
    }
}

pub fn run(dir: &Path, json: bool, cmd: Cmd) -> i32 {
    let vantage = matches!(cmd, Cmd::Vantage { .. });
    match execute(dir, cmd) {
        Ok(o) => {
            if !print_json(&o.value, json) {
                if vantage {
                    print!("{}", o.human);
                } else {
                    println!("{}", o.human.trim_end());
                }
            }
            o.code
        }
        Err(e) => {
            eprintln!("error: {e}");
            EXIT_USAGE
        }
    }
}
