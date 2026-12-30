//! Read-only presentations shared by CLI and MCP. Only an explicit CLI
//! --record grants permission to append a view episode.
use super::*;
use onto_core::{conservation, crux, sim, view};
use serde_json::json;
use std::time::Instant;

fn dossier(
    store: &Store,
    query: &str,
    inquiry: Option<&str>,
    ppr: bool,
) -> Result<(State, view::Dossier), String> {
    let scope = inquiry.map(|i| InquiryId(i.into()));
    let (s, hits) = view::context(store, query, scope.as_ref(), ppr)?;
    let total = store
        .total_statement_count(scope.as_ref())
        .unwrap_or(s.statements.len());
    let d = view::expert(&s, query, scope.as_ref(), &hits).with_coverage(total);
    Ok((s, d))
}

fn display(s: &State, d: &view::Dossier, profile: &str, scqa: bool) -> Value {
    let mut result = json!(d);
    result["profile"] = json!(profile);
    if profile != "expert" {
        result["rendered"] = json!(d.markdown_profile(s, profile, scqa));
    }
    if scqa {
        result["format"] = json!("scqa");
        result["scqa"] = json!(d.markdown(true));
        result["section_order"] =
            json!(["Situation", "Complication", "Question", "Candidate Theses"]);
    }
    result
}

pub(super) fn world(dir: &Path, args: &Value) -> Result<Value, String> {
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Request {
        action: String,
        mode: String,
        inquiry: Option<String>,
        #[serde(rename = "do")]
        set: Option<String>,
        shift: Option<String>,
        regime: Option<String>,
        certificate: Option<String>,
        #[serde(default)]
        no_jepa: bool,
    }
    let r: Request = serde_json::from_value(args.clone()).map_err(|e| e.to_string())?;
    if r.action != "world" || !matches!(r.mode.as_str(), "check" | "run" | "verify" | "solve") {
        return Err("expected world check, run, verify or solve".into());
    }
    let intervention = Intervention {
        set: r.set,
        shift: r.shift,
        regime: r.regime,
    };
    conserve::world_value(
        dir,
        &r.mode,
        r.inquiry.as_deref(),
        &intervention,
        r.certificate.as_deref(),
        r.no_jepa,
    )
}

pub fn call(store: &Store, name: &str, args: &Value) -> Result<Value, String> {
    let get = |key: &str| args.get(key).and_then(Value::as_str);
    let inquiry = get("inquiry");
    if name == "onto_sim" {
        return match get("action").unwrap_or("check") {
            "world" => world(&store.root, args),
            "check" => sim::check(get("expr").ok_or("expr required")?, get("against"))
                .map(|r| json!(r))
                .map_err(|e| e.to_string()),
            "propagate" => sim::propagate(
                &store.load_state().map_err(|e| e.to_string())?,
                get("entity").ok_or("entity required")?,
                get("dir").unwrap_or("up"),
            )
            .map(|r| json!(r)),
            "audit" => {
                let s = store.load_state().map_err(|e| e.to_string())?;
                let scope = inquiry.map(|q| InquiryId(q.into()));
                if scope.as_ref().is_some_and(|q| !s.inquiries.contains_key(q)) {
                    return Err("unknown inquiry".into());
                }
                Ok(json!({
                    "sheaf": onto_core::sheaf::scan_tensions(&s, scope.as_ref()),
                    "scale": onto_core::scale::audit_vault(&s, scope.as_ref()),
                    "dynamics": onto_core::dynamics::audit_dynamics(&s, scope.as_ref()),
                    "coverage": onto_core::sheaf::coverage_map(&s, scope.as_ref()),
                }))
            }
            "tornado" => {
                let s = store.load_state().map_err(|e| e.to_string())?;
                let q = InquiryId(inquiry.ok_or("inquiry required")?.into());
                if !s.inquiries.contains_key(&q) {
                    return Err("unknown inquiry".into());
                }
                Ok(json!(onto_core::manifold::tornado_1d(&s, &q)))
            }
            "signposts" => {
                let s = store.load_state().map_err(|e| e.to_string())?;
                let q = InquiryId(inquiry.ok_or("inquiry required")?.into());
                onto_core::manifold::rank_signposts(&s, &q).map(|r| json!(r))
            }
            action @ ("conserve" | "gauge" | "holes") => {
                let s = store.load_state().map_err(|e| e.to_string())?;
                let scope = conserve::known_scope(&s, inquiry)?;
                let scope = scope.as_ref();
                match action {
                    "conserve" => conserve::report(store, &s, scope).map(|r| json!(r)),
                    "gauge" => Ok(json!(conservation::audit_gauge_graph(&s, scope))),
                    _ => conservation::necessary_holes(&s, scope).map(|r| json!(r)),
                }
            }
            _ => Err(
                "expected check, propagate, audit, tornado, signposts, conserve, gauge, or holes"
                    .into(),
            ),
        };
    }
    if name == "onto_crux" {
        let s = store.load_state().map_err(|e| e.to_string())?;
        let scope = inquiry.map(|q| InquiryId(q.into()));
        if scope.as_ref().is_some_and(|q| !s.inquiries.contains_key(q)) {
            return Err("unknown inquiry".into());
        }
        return Ok(json!(crux::cards(&s, scope.as_ref())));
    }
    let query = get("query")
        .or_else(|| get("query_or_crux_id"))
        .unwrap_or_default();
    if query.trim().is_empty() && name != "onto_branches" {
        return Err("query required".into());
    }
    let profile = get("profile").unwrap_or("expert");
    if !matches!(profile, "expert" | "rail" | "cuboid")
        || get("format").is_some_and(|v| !matches!(v, "scqa" | "default"))
    {
        return Err("unknown profile or format".into());
    }
    let (s, d) = dossier(
        store,
        query,
        inquiry,
        args.get("ppr").and_then(Value::as_bool).unwrap_or(false),
    )?;
    match name {
        "onto_view" => Ok(display(&s, &d, profile, get("format") == Some("scqa"))),
        "onto_compare" => Ok(view::compare(
            &s,
            &d,
            get("answer").ok_or("answer required")?,
        )),
        "onto_drill" => view::drill(store, &s, &d, get("step").unwrap_or("pin")),
        "onto_branches" => Ok(view::branches(&d)),
        _ => Err(format!("unknown tool: {name}")),
    }
}

fn execute(dir: &Path, json: bool, cmd: Cmd) -> Result<(), String> {
    let started = Instant::now();
    let store = if matches!(cmd, Cmd::View { record: true, .. }) {
        Store::open_existing(dir)
    } else {
        Store::open_existing_readonly(dir)
    }
    .map_err(|e| e.to_string())?;
    let result = match cmd {
        Cmd::View {
            query,
            inquiry,
            profile,
            format,
            ppr,
            record,
        } => {
            let (s, d) = dossier(&store, &query, inquiry.as_deref(), ppr)?;
            let scqa = format == "scqa";
            let value = if json {
                display(&s, &d, &profile, scqa)
            } else {
                Value::String(d.markdown_profile(&s, &profile, scqa))
            };
            if record {
                let mut ep = d.episode(
                    EpisodeId(new_id("episode")),
                    started.elapsed().as_micros() as u64,
                );
                ep.profile = profile;
                commands::commit(&store, Actor::Human, vec![Event::Episode(ep)]);
            }
            value
        }
        Cmd::AuditDraft {
            file,
            query,
            inquiry,
        } => {
            let answer = std::fs::read_to_string(&file).map_err(|e| e.to_string())?;
            call(
                &store,
                "onto_compare",
                &json!({"query":query,"answer":answer,"inquiry":inquiry}),
            )?
        }
        Cmd::Compare {
            query,
            inquiry,
            answer,
            answer_file,
        } => {
            let answer = match (answer, answer_file) {
                (Some(a), None) => a,
                (None, Some(path)) => std::fs::read_to_string(path).map_err(|e| e.to_string())?,
                _ => return Err("specify exactly one answer or answer file".into()),
            };
            call(
                &store,
                "onto_compare",
                &json!({"query":query,"answer":answer,"inquiry":inquiry}),
            )?
        }
        Cmd::Drill {
            query_or_crux_id,
            step,
            inquiry,
        } => call(
            &store,
            "onto_drill",
            &json!({"query":query_or_crux_id,"step":step,"inquiry":inquiry}),
        )?,
        Cmd::Branches { query, inquiry } => call(
            &store,
            "onto_branches",
            &json!({"query":query,"inquiry":inquiry}),
        )?,
        _ => return Err("unknown presentation".into()),
    };
    if let Some(markdown) = result.as_str() {
        println!("{markdown}");
    } else {
        println!("{result}");
    }
    commands::timings(&store);
    Ok(())
}

pub fn run(dir: &Path, json: bool, cmd: Cmd) -> i32 {
    match execute(dir, json, cmd) {
        Ok(()) => EXIT_OK,
        Err(e) => {
            eprintln!("error: {e}");
            EXIT_USAGE
        }
    }
}
