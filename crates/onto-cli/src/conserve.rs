//! Conservation commands and the vantage view never write to the ledger. Twins
//! and `discharge` do not even open one.
use super::*;
use onto_core::{
    align,
    conservation::{self, ConservationReport, Coverage},
    deal::{self, DealRequest},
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

fn resolve_path_following_symlinks(path: &Path, depth: u8) -> Result<PathBuf, String> {
    if depth > 40 {
        return Err(format!("symlink depth exceeded: {}", path.display()));
    }
    let abs = std::path::absolute(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut cur = PathBuf::new();
    let comps: Vec<_> = abs.components().collect();
    for (idx, comp) in comps.iter().enumerate() {
        match comp {
            std::path::Component::Prefix(p) => cur.push(p.as_os_str()),
            std::path::Component::RootDir => cur.push(comp.as_os_str()),
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                // Pop only AFTER every preceding component has already had symlinks resolved.
                cur.pop();
            }
            std::path::Component::Normal(part) => {
                cur.push(part);
                if let Ok(meta) = std::fs::symlink_metadata(&cur)
                    && meta.file_type().is_symlink()
                {
                    let target =
                        std::fs::read_link(&cur).map_err(|e| format!("{}: {e}", cur.display()))?;
                    let mut next = if target.is_absolute() {
                        target
                    } else {
                        cur.parent().unwrap_or_else(|| Path::new("")).join(target)
                    };
                    for rest in &comps[idx + 1..] {
                        next.push(rest.as_os_str());
                    }
                    return resolve_path_following_symlinks(&next, depth + 1);
                }
            }
        }
    }
    // Canonicalize deepest existing non-symlink ancestor so Windows drive case / `\\?\` prefix
    // matches `std::fs::canonicalize(vault_dir)`.
    let mut tail = Vec::new();
    let mut probe = cur.as_path();
    while std::fs::symlink_metadata(probe).is_err() {
        let Some(name) = probe.file_name() else {
            return Ok(cur);
        };
        tail.push(name.to_os_string());
        let Some(parent) = probe.parent() else {
            return Ok(cur);
        };
        probe = parent;
    }
    let mut base = std::fs::canonicalize(probe).map_err(|e| format!("{}: {e}", probe.display()))?;
    for part in tail.into_iter().rev() {
        base.push(part);
    }
    Ok(base)
}

fn ensure_outside_vault(vault_dir: &Path, target: &Path) -> Result<PathBuf, String> {
    let vault_norm = resolve_path_following_symlinks(vault_dir, 0)?;
    let target_norm = resolve_path_following_symlinks(target, 0)?;
    if target_norm == vault_norm || target_norm.starts_with(&vault_norm) {
        return Err(format!(
            "refusing to write --key-file inside vault directory: {}",
            target.display()
        ));
    }
    Ok(target_norm)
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
    let s = store.load_state_readonly().map_err(|e| e.to_string())?;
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

/// Replace entity ID values stored under `"entity"` fields with the name a reader knows.
/// Never rewrites unrelated enum/metric fields such as `"outcome"` or `"metric"`.
fn name_entities(s: &State, value: &mut Value) {
    match value {
        Value::Array(items) => items.iter_mut().for_each(|v| name_entities(s, v)),
        Value::Object(map) => {
            for (k, v) in map.iter_mut() {
                if k == "entity"
                    && let Value::String(text) = v
                {
                    let id = EntityId(std::mem::take(text));
                    *text = if s.entities.contains_key(&id) {
                        s.display_entity_name(&id).to_owned()
                    } else {
                        id.0
                    };
                } else {
                    name_entities(s, v);
                }
            }
        }
        _ => {}
    }
}

fn pretty(v: &impl serde::Serialize) -> Result<String, String> {
    serde_json::to_string_pretty(v).map_err(|e| e.to_string())
}

#[cfg(test)]
fn execute(dir: &Path, cmd: Cmd) -> Result<Output, String> {
    execute_profiled(dir, cmd, &mut |_| {})
}

fn world_inputs(dir: &Path, inquiry: Option<&str>) -> Result<WorldInputs, String> {
    let (state, snapshot) = onto_core::program::pinned(dir)?;
    let scope = known_scope(&state, inquiry)?;
    let mut texts = BTreeMap::new();
    for id in conservation::census_sources(&state, scope.as_ref()).keys() {
        let Some(src) = state.sources.get(id) else {
            continue;
        };
        let sha = &src.text_sha256;
        if sha.len() != 64 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("invalid source hash {id}"));
        }
        let path = dir
            .join("raw")
            .join(format!("{}.txt", sha.to_ascii_lowercase()));
        match std::fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_file() => {
                if meta.len() > 64 * 1024 * 1024 {
                    return Err(format!("source file too large {id}"));
                }
                match std::fs::read_to_string(&path) {
                    Ok(body) if sha256_hex(body.as_bytes()).eq_ignore_ascii_case(sha) => {
                        texts.insert(id.clone(), body);
                    }
                    Ok(_) => return Err(format!("source hash mismatch {id}")),
                    Err(e) => return Err(e.to_string()),
                }
            }
            Ok(_) => return Err(format!("non-regular source file {id}")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(WorldInputs {
        state,
        scope,
        texts,
        snapshot,
    })
}
struct WorldInputs {
    state: State,
    scope: Option<InquiryId>,
    texts: BTreeMap<SourceId, String>,
    snapshot: String,
}
impl Intervention {
    fn parts(&self) -> Result<Option<(&str, &str)>, String> {
        let mut parts = [
            ("do", self.set.as_deref()),
            ("shift", self.shift.as_deref()),
            ("regime", self.regime.as_deref()),
        ]
        .into_iter()
        .filter_map(|(k, v)| v.map(|v| (k, v)));
        let first = parts.next();
        if parts.next().is_some() {
            return Err("only one intervention is allowed".into());
        }
        Ok(first)
    }
}
pub(super) fn world_value(
    dir: &Path,
    mode: &str,
    inquiry: Option<&str>,
    intervention: &Intervention,
    certificate: Option<&str>,
    no_jepa: bool,
) -> Result<Value, String> {
    use onto_core::{complex, predict, program};
    let parts = intervention.parts()?;
    match mode {
        "run" if parts.is_none() => return Err("world run needs --do, --shift or --regime".into()),
        "check" | "predict" | "solve" if parts.is_some() => {
            return Err("unexpected intervention".into());
        }
        "check" | "predict" | "run" | "verify" | "export" | "solve" => {}
        _ => return Err("invalid world mode".into()),
    }
    if (mode == "verify") != certificate.is_some() {
        return Err("verify requires one JSON certificate".into());
    }
    let WorldInputs {
        state,
        scope,
        texts,
        snapshot,
    } = world_inputs(dir, inquiry)?;
    let scope = scope.as_ref();
    let pin = parts
        .map(|(k, raw)| program::compile(&state, scope, &texts)?.parse_query(k, raw))
        .transpose()?;
    if let Some(raw) = certificate {
        let verified = program::verify(&state, scope, &texts, &snapshot, raw, pin.as_ref())?;
        return Ok(
            json!({"verified":true,"digest":verified.digest,"snapshot":verified.snapshot,"query":verified.query,
            "query_status":if pin.is_some(){"externally pinned"}else{"replayed as supplied"}}),
        );
    }
    if mode == "predict" {
        return Ok(json!(predict::predict(&state, scope, &texts, !no_jepa)?));
    }
    if mode == "solve" {
        let prog = program::compile(&state, scope, &texts)?;
        let report = onto_core::kernel::bridge::solve_world(&state, &prog, &snapshot)?;
        return serde_json::to_value(&report).map_err(|e| e.to_string());
    }
    let cert = program::certificate(&state, scope, &texts, &snapshot, pin.unwrap_or_default())?;
    let mut value = serde_json::to_value(&cert).map_err(|e| e.to_string())?;
    if mode == "check" {
        value["prediction"] = json!(predict::predict(&state, scope, &texts, !no_jepa)?);
        value["complex"] = match complex::analyze(&state, scope) {
            Ok(h) => json!(h),
            Err(reason) => json!({"unavailable":reason}),
        };
    }
    Ok(value)
}

fn world_output(dir: &Path, command: WorldCmd) -> Result<Output, String> {
    use onto_core::program;
    let empty = Intervention::default();
    let value = match command {
        WorldCmd::Check { inquiry, no_jepa } => {
            world_value(dir, "check", inquiry.as_deref(), &empty, None, no_jepa)?
        }
        WorldCmd::Run {
            inquiry,
            intervention,
        } => world_value(dir, "run", inquiry.as_deref(), &intervention, None, false)?,
        WorldCmd::Verify {
            inquiry,
            stdin,
            intervention,
        } => {
            use std::io::Read;
            if !stdin {
                return Err("world verify requires --stdin".into());
            }
            let mut input = String::new();
            std::io::stdin()
                .lock()
                .take(program::MAX_CERTIFICATE_BYTES as u64 + 1)
                .read_to_string(&mut input)
                .map_err(|e| e.to_string())?;
            world_value(
                dir,
                "verify",
                inquiry.as_deref(),
                &intervention,
                Some(&input),
                false,
            )?
        }
        WorldCmd::Export {
            inquiry,
            format,
            intervention,
        } => {
            let WorldInputs {
                state,
                scope,
                texts,
                snapshot,
            } = world_inputs(dir, inquiry.as_deref())?;
            let scope = scope.as_ref();
            let query = if let Some((kind, arg)) = intervention.parts()? {
                program::compile(&state, scope, &texts)?.parse_query(kind, arg)?
            } else {
                program::Query::Base
            };
            let cert = program::certificate(&state, scope, &texts, &snapshot, query)?;
            return if format == "rust" {
                let code = cert.rust()?;
                output(&code, code.clone())
            } else {
                output(&cert, cert.json()?)
            };
        }
        WorldCmd::Solve { inquiry } => {
            let WorldInputs {
                state,
                scope,
                texts,
                snapshot,
            } = world_inputs(dir, inquiry.as_deref())?;
            let prog = program::compile(&state, scope.as_ref(), &texts)?;
            let report = onto_core::kernel::bridge::solve_world(&state, &prog, &snapshot)?;
            let human = onto_core::kernel::bridge::format_human(&report);
            return output(report, human);
        }
    };
    let human = pretty(&value)?;
    output(value, human)
}

fn execute_profiled(
    dir: &Path,
    cmd: Cmd,
    phase: &mut impl FnMut(&'static str),
) -> Result<Output, String> {
    match cmd {
        Cmd::World { command } => world_output(dir, command),
        Cmd::Predict { inquiry, no_jepa } => {
            let value = world_value(
                dir,
                "predict",
                inquiry.as_deref(),
                &Intervention::default(),
                None,
                no_jepa,
            )?;
            let human = pretty(&value)?;
            output(value, human)
        }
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
            let store = Store::open_existing_readonly(dir).map_err(|e| e.to_string())?;
            let s = store.load_state_readonly().map_err(|e| e.to_string())?;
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
            let store = Store::open_existing_readonly(dir).map_err(|e| e.to_string())?;
            let s = store.load_state_readonly().map_err(|e| e.to_string())?;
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
                    s.display_entity_name(&shift.entity),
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
            let mut value = serde_json::to_value(report).map_err(|e| e.to_string())?;
            name_entities(&s, &mut value);
            output(value, lines.join("\n"))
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
            let store = Store::open_existing_readonly(dir).map_err(|e| e.to_string())?;
            let s = store.load_state_readonly().map_err(|e| e.to_string())?;
            let scope = known_scope(&s, inquiry.as_deref())?;
            phase("open");
            let texts = source_texts(&store, &s, scope.as_ref())?;
            phase("source");
            let r = conservation::conserve_profiled(&s, scope.as_ref(), &texts, &mut *phase)?;
            phase("near");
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
            let store = Store::open_existing_readonly(dir).map_err(|e| e.to_string())?;
            let s = store.load_state_readonly().map_err(|e| e.to_string())?;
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
        Cmd::Deal {
            inquiry,
            hands,
            per_hand,
            seed,
            key_file,
            no_equalize,
            include_derived,
            no_jepa,
        } => {
            if let Some(ref kp) = key_file {
                ensure_outside_vault(dir, kp)?;
            }
            let store = Store::open_existing_readonly(dir).map_err(|e| e.to_string())?;
            let s = store.load_state_readonly().map_err(|e| e.to_string())?;
            let scope = known_scope(&s, inquiry.as_deref())?;
            let texts = source_texts(&store, &s, scope.as_ref())?;
            let outcome = deal::deal_with_options(
                &s,
                &texts,
                DealRequest {
                    scope: scope.as_ref(),
                    hands,
                    per_hand,
                    seed: &seed,
                    equalize_format: !no_equalize,
                },
                deal::DealOptions {
                    include_derived,
                    no_jepa,
                },
            )?;
            if let Some(ref kp) = key_file {
                let json_key = serde_json::to_string_pretty(&outcome.key)
                    .map_err(|e| format!("key json: {e}"))?;
                let abs_kp =
                    std::path::absolute(kp).map_err(|e| format!("{}: {e}", kp.display()))?;
                if let Some(parent) = abs_kp.parent()
                    && !parent.as_os_str().is_empty()
                {
                    ensure_outside_vault(dir, parent)?;
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("{}: {e}", parent.display()))?;
                }
                if let Ok(meta) = std::fs::symlink_metadata(&abs_kp)
                    && meta.file_type().is_symlink()
                {
                    return Err(format!(
                        "refusing to write --key-file through symlink: {}",
                        kp.display()
                    ));
                }
                let final_path = ensure_outside_vault(dir, &abs_kp)?;
                if let Ok(meta) = std::fs::symlink_metadata(&final_path)
                    && meta.file_type().is_symlink()
                {
                    return Err(format!(
                        "refusing to write --key-file through symlink: {}",
                        kp.display()
                    ));
                }
                std::fs::write(&final_path, json_key)
                    .map_err(|e| format!("{}: {e}", kp.display()))?;
            }
            commands::timings(&store);
            let human = outcome.deck.render_plain();
            output(outcome.deck, human)
        }
        Cmd::Frontier {
            query,
            budget,
            inquiry,
            complement,
        } => {
            let store = Store::open_existing_readonly(dir).map_err(|e| e.to_string())?;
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
            let store = Store::open_existing_readonly(dir).map_err(|e| e.to_string())?;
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

pub fn run(dir: &Path, json: bool, cmd: Cmd, timing: bool) -> i32 {
    let json = json
        && !matches!(
            &cmd,
            Cmd::World {
                command: WorldCmd::Export { .. }
            }
        );
    let vantage = matches!(cmd, Cmd::Vantage { .. });
    let timing = timing && matches!(cmd, Cmd::Conserve { .. });
    let mut last = std::time::Instant::now();
    let mut spans = Vec::new();
    let mut phase = |name| {
        if timing {
            let now = std::time::Instant::now();
            spans.push((name, now.duration_since(last)));
            last = now;
        }
    };
    match execute_profiled(dir, cmd, &mut phase) {
        Ok(o) => {
            if !print_json(&o.value, json) {
                if vantage {
                    print!("{}", o.human);
                } else {
                    println!("{}", o.human.trim_end());
                }
            }
            if timing {
                phase("format");
                for (name, duration) in spans {
                    eprintln!("{name}_ms={:.3}", duration.as_secs_f64() * 1000.);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expect_prints_names_instead_of_generated_entity_ids() {
        let dir = std::env::temp_dir().join(format!("onto-expect-names-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(&dir).unwrap();
        for (id, line, fields) in [
            (
                "st_01A",
                "Boreal reported inventory of 240 MWh at end-2024.",
                "Boreal|inventory|stock|end-2024|240 MWh|independently verified|none|none|inventory",
            ),
            (
                "st_01B",
                "Boreal reported inventory of 345 MWh at end-2025.",
                "Boreal|inventory|stock|end-2025|345 MWh|reported|none|none|inventory",
            ),
        ] {
            let (raw_sha256, text_sha256) = store.write_raw(line.as_bytes(), line).unwrap();
            let src = Source {
                id: SourceId(format!("src{id}")),
                origin: Origin::File,
                uri: format!("file:///{id}"),
                title: id.into(),
                published: None,
                retrieved_at: Ts(1),
                raw_sha256,
                text_sha256,
                extractor: "test".into(),
                supersedes: None,
            };
            let reply = format!("C|1|asserted|unknown|{line}\nM|{fields}");
            let (facts, bad) = extract::parse_lines(&reply, &text::sentences(line), &src, line, id);
            assert!(bad.is_empty(), "{bad:?}");
            let mut events = vec![Event::Source(src)];
            events.extend(facts);
            store
                .append_fast(&[Batch {
                    v: LEDGER_VERSION,
                    id: BatchId(id.into()),
                    at: Ts(1),
                    actor: Actor::Human,
                    events,
                }])
                .unwrap();
        }
        let s = store.load_state().unwrap();
        assert!(s.entities.keys().any(|id| id.as_str() == "st_01A_e1"));
        let out = execute(
            &dir,
            Cmd::Expect {
                spec: None,
                inquiry: None,
                thresholds: vec![],
                kind: None,
                p: None,
                horizon: None,
                finding: None,
                source_cluster: vec![],
            },
        )
        .unwrap();
        assert!(out.human.contains("Boreal / inventory"), "{}", out.human);
        let json = pretty(&out.value).unwrap();
        assert!(json.contains("\"entity\": \"Boreal\""), "{json}");
        for id in s.entities.keys() {
            assert!(!out.human.contains(id.as_str()), "{id} in {}", out.human);
            assert!(!json.contains(id.as_str()), "{id} in {json}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn deal_refuses_key_file_inside_vault_and_leaves_vault_readonly() {
        let dir = std::env::temp_dir().join(format!("onto-deal-vault-{}", std::process::id()));
        let key_out =
            std::env::temp_dir().join(format!("onto-deal-key-{}.json", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_file(&key_out);
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(&dir).unwrap();
        let line = "Kiln Alpha efficiency measured 78% in 2025.";
        let (raw_sha256, text_sha256) = store.write_raw(line.as_bytes(), line).unwrap();
        let src = Source {
            id: SourceId("src1".into()),
            origin: Origin::File,
            uri: "file:///src1.md".into(),
            title: "Kiln log".into(),
            published: None,
            retrieved_at: Ts(1),
            raw_sha256,
            text_sha256,
            extractor: "test".into(),
            supersedes: None,
        };
        let reply = format!("C|1|asserted|unknown|{line}");
        let (facts, bad) = extract::parse_lines(&reply, &text::sentences(line), &src, line, "st1");
        assert!(bad.is_empty(), "{bad:?}");
        let mut events = vec![Event::Source(src)];
        events.extend(facts);
        store
            .append_fast(&[Batch {
                v: LEDGER_VERSION,
                id: BatchId("b1".into()),
                at: Ts(1),
                actor: Actor::Human,
                events,
            }])
            .unwrap();
        let inside = dir.join("audit_key.json");
        let err = execute(
            &dir,
            Cmd::Deal {
                inquiry: None,
                hands: 2,
                per_hand: 1,
                seed: "s1".into(),
                key_file: Some(inside.clone()),
                no_equalize: false,
                include_derived: false,
                no_jepa: false,
            },
        )
        .err()
        .unwrap();
        assert!(
            err.contains("refusing to write --key-file inside vault"),
            "{err}"
        );
        assert!(!inside.exists());

        let ledger_before = std::fs::read(dir.join("ledger/events.jsonl")).unwrap();
        let out = execute(
            &dir,
            Cmd::Deal {
                inquiry: None,
                hands: 1,
                per_hand: 1,
                seed: "s1".into(),
                key_file: Some(key_out.clone()),
                no_equalize: false,
                include_derived: false,
                no_jepa: false,
            },
        )
        .unwrap();
        assert_eq!(out.code, EXIT_OK);
        assert!(key_out.exists());
        assert_eq!(
            ledger_before,
            std::fs::read(dir.join("ledger/events.jsonl")).unwrap()
        );
        let _ = std::fs::remove_file(&key_out);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn name_entities_preserves_non_entity_fields_on_id_collision() {
        let mut s = State::default();
        s.entities.insert(
            EntityId("open".into()),
            Entity {
                id: EntityId("open".into()),
                name: "OpenAI".into(),
                kind: "org".into(),
                context: None,
                aliases: vec![],
                external_ids: BTreeMap::new(),
            },
        );
        let mut v = json!({
            "outcome": "open",
            "metric": "open",
            "entity": "open",
            "nested": [{"entity": "open", "status": "open"}]
        });
        name_entities(&s, &mut v);
        assert_eq!(v["outcome"], "open");
        assert_eq!(v["metric"], "open");
        assert_eq!(v["entity"], "OpenAI");
        assert_eq!(v["nested"][0]["entity"], "OpenAI");
        assert_eq!(v["nested"][0]["status"], "open");
    }

    #[test]
    fn ensure_outside_vault_rejects_parent_traversal_into_vault() {
        let base = std::env::temp_dir().join(format!("onto-key-guard-{}", std::process::id()));
        let vault = base.join("vault");
        let outside = base.join("outside");
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&vault).unwrap();
        std::fs::create_dir_all(&outside).unwrap();

        let escape = outside.join("..").join("vault").join("leak.json");
        assert!(ensure_outside_vault(&vault, &escape).is_err());
        let ok = outside.join("safe.json");
        assert!(ensure_outside_vault(&vault, &ok).is_ok());

        let _ = std::fs::remove_dir_all(&base);
    }
}
