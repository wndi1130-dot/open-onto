//! CLI workflows. Only this boundary supplies time, files, network and model calls.
use super::*;
use onto_core::ports::{Llm, LlmRequest};
use onto_core::store::sha256_hex;
use onto_core::{
    calib, causal, discover, diverge, entail, extract, horizon, lens, motif, observe, scenario,
    zoom,
};
use onto_llm::OpenAiCompatLlm;
use serde_json::json;

pub fn date(raw: Option<String>) -> Option<PartialDate> {
    raw.map(|x| {
        let d = PartialDate(x);
        if d.to_end_ts().is_none() {
            die(EXIT_USAGE, "expected [-]YYYY[-MM[-DD]]")
        }
        d
    })
}
pub fn commit(store: &Store, actor: Actor, events: Vec<Event>) {
    if events.is_empty() {
        return;
    }
    let b = Batch {
        v: LEDGER_VERSION,
        id: BatchId(new_id("b")),
        at: now_ts(),
        actor,
        events,
    };
    store
        .append_fast(&[b])
        .unwrap_or_else(|e| die(EXIT_IO, &e.to_string()));
}
pub fn timings(store: &Store) {
    if std::env::args_os().any(|a| a == "--timing") {
        let t = store.timings();
        eprintln!(
            "open_ms={:.3} tail_ms={:.3} catch_up_ms={:.3} fts_ms={:.3} graph_ms={:.3} append_ms={:.3} fsync_ms={:.3} index_ms={:.3} ledger_bytes={} folds={} graph_nodes={}",
            t.open_conn_us as f64 / 1000.,
            t.tail_check_us as f64 / 1000.,
            t.catch_up_us as f64 / 1000.,
            t.fts_us as f64 / 1000.,
            t.graph_us as f64 / 1000.,
            t.ledger_append_us as f64 / 1000.,
            t.fsync_us as f64 / 1000.,
            t.index_tx_us as f64 / 1000.,
            t.ledger_bytes_read,
            t.folded_batches,
            t.graph_nodes
        );
    }
}
fn settings(dir: &Path) -> Option<toml::Value> {
    std::fs::read_to_string(dir.join("onto.toml"))
        .ok()?
        .parse()
        .ok()
}
pub fn default_lens(dir: &Path) -> String {
    settings(dir)
        .and_then(|s| s.get("lens")?.as_str().map(str::to_owned))
        .unwrap_or_else(|| "explore".into())
}
pub fn http(dir: &Path) -> onto_ingest::IngestConfig {
    let mut cfg = onto_ingest::IngestConfig::default();
    if let Some(raw) = settings(dir)
        && let Some(v) = raw.get("http")
    {
        if let Some(ua) = v.get("user_agent").and_then(toml::Value::as_str) {
            cfg.user_agent = ua.into()
        }
        if let Some(x) = v.get("max_bytes").and_then(toml::Value::as_integer) {
            cfg.max_bytes = x.clamp(1, 8 * 1024 * 1024) as usize
        }
        if let Some(x) = v.get("timeout_secs").and_then(toml::Value::as_integer) {
            cfg.timeout_secs = x.clamp(1, 120) as u64
        }
        if let Some(x) = v.get("min_delay_ms").and_then(toml::Value::as_integer) {
            cfg.min_delay_ms = x.clamp(0, 60000) as u64
        }
    }
    cfg
}
fn provider(dir: &Path) -> Result<OpenAiCompatLlm, String> {
    let cfg = onto_llm::load_config(dir)
        .map_err(|e| e.to_string())?
        .ok_or("LLM not configured in user profile or environment")?;
    Ok(OpenAiCompatLlm::new(cfg))
}
fn actor(llm: &dyn Llm) -> Actor {
    Actor::Model {
        id: llm.model_id().into(),
    }
}
pub fn radar(store: &Store, norm: &str, scope: Option<&InquiryId>) {
    let count = text::sentences(norm).len();
    let q = norm
        .split_whitespace()
        .take(5)
        .collect::<Vec<_>>()
        .join(" ");
    eprintln!("[🔎] {count} sentences indexed");
    let hits = store.search(&q, 4, false).unwrap_or_default();
    let focus = store.focus(&hits, scope).unwrap_or_default();
    let findings = discover::discover(&focus, scope);
    for i in 0..2 {
        if let Some(f) = findings.get(i) {
            eprintln!(
                "{} {}",
                f.badge,
                f.text
                    .replace(['\r', '\n'], " ")
                    .chars()
                    .take(110)
                    .collect::<String>()
            )
        } else if i == 0 {
            eprintln!("[⚡] Explore an analogy for {q}")
        } else {
            eprintln!("[⚡] Counter-search — {q} exceptions")
        }
    }
}

pub fn extract_source(
    store: &Store,
    source: &Source,
    body: &str,
    scope: Option<&InquiryId>,
) -> Result<(Vec<BadLine>, IngestStats), String> {
    let llm = provider(&store.root)?;
    let mut st = store.load_state().map_err(|e| e.to_string())?;
    let before = st.clone();
    let family = model_family(llm.model_id());
    let mut runs = BTreeMap::<StatementId, usize>::new();
    let lens = scope
        .map(|q| lens::for_inquiry(&st, q))
        .unwrap_or_else(|| Lens::builtin(&default_lens(&store.root)));
    let spans = text::sentences(body);
    let windows = extract::adaptive_windows(&spans);
    let mut logs = Vec::new();
    let mut chunks = Vec::new();
    let mut bad = Vec::new();
    let mut ingest = IngestStats::default();
    let mut window_accounts = BTreeMap::new();
    let mut measured_by = BTreeMap::new();
    let mut failed = false;
    let mut partial = std::collections::BTreeSet::new();
    let mut partial_links = std::collections::BTreeSet::new();
    for pair in windows.chunks(2) {
        let responses = std::thread::scope(|scope| {
            let mut handles = Vec::new();
            for &w in pair {
                let prompt = format!(
                    "{}\nQualifiers: {}\nTitle: {}\n{}",
                    lens.prompt_hint,
                    lens.extract_qualifiers.join(", "),
                    source.title,
                    extract::format_numbered_sentences(body, &spans[w.first - 1..w.last])
                );
                let llm = &llm;
                handles.push(scope.spawn(move || {
                    let req = LlmRequest {
                        system: extract::EXTRACTION_SYSTEM_PROMPT,
                        user: &prompt,
                        max_output_tokens: llm.config().max_output_tokens.max(4096),
                    };
                    let digest = sha256_hex(format!("{}\n{}", req.system, req.user).as_bytes());
                    (w, digest, llm.complete_ex(&req))
                }));
            }
            handles
                .into_iter()
                .map(|h| h.join().map_err(|_| "extraction worker failed"))
                .collect::<Result<Vec<_>, _>>()
        })?;
        for (w, digest, response) in responses {
            let mut run = LlmRun {
                kind: RunKind::Extract,
                source: Some(source.id.clone()),
                statement: None,
                inquiry: scope.cloned(),
                model: llm.model_id().into(),
                prompt_sha256: digest,
                window: Some((w.first as u32, w.last as u32)),
                status: RunStatus::Failed,
                in_tokens: 0,
                out_tokens: 0,
                cost_micro_usd: 0,
                detail: BTreeMap::new(),
            };
            match response {
                Ok((r, u)) => {
                    let truncated = r.truncated || u.finish_reason == "length";
                    run.status = if truncated {
                        RunStatus::Truncated
                    } else {
                        RunStatus::Ok
                    };
                    run.in_tokens = r.input_hit_tokens.saturating_add(r.input_miss_tokens);
                    run.out_tokens = r.output_tokens;
                    run.cost_micro_usd = u.cost_micro_usd;
                    run.detail
                        .insert("reasoning_tokens".into(), u.reasoning_tokens.to_string());
                    run.detail.insert("finish_reason".into(), u.finish_reason);
                    let (mut events, mut errors, stats) = extract::parse_window_with_stats(
                        &r.text,
                        &spans,
                        source,
                        body,
                        &new_id("st"),
                        w,
                    );
                    window_accounts.insert(logs.len(), stats);
                    for e in &mut events {
                        match e {
                            Event::Measurement(m) => {
                                measured_by.insert(m.id.clone(), logs.len());
                                m.lineage = Some(family.clone());
                            }
                            // This window's run is the next event to be logged.
                            Event::Statement(s) if !truncated => {
                                runs.insert(s.id.clone(), logs.len());
                            }
                            _ => {}
                        }
                    }
                    if truncated {
                        eprintln!("warning: truncated window {}–{} queued", w.first, w.last);
                        for e in &events {
                            match e {
                                Event::Statement(s) => {
                                    partial.insert(s.id.clone());
                                }
                                Event::Link(l) => {
                                    partial_links.insert(l.id.clone());
                                }
                                _ => {}
                            }
                        }
                    }
                    let mut c_stmt = 0usize;
                    let mut c_link = 0usize;
                    let mut c_attr = 0usize;
                    let mut c_hyp = 0usize;
                    let mut c_meas = 0usize;
                    let mut c_frm = 0usize;
                    for e in &events {
                        match e {
                            Event::Statement(_) => c_stmt += 1,
                            Event::Link(_) => c_link += 1,
                            Event::LinkAttr(_) => c_attr += 1,
                            Event::HyperLink(_) => c_hyp += 1,
                            Event::Measurement(_) => c_meas += 1,
                            Event::Frame(_) => c_frm += 1,
                            _ => {}
                        }
                    }
                    run.detail.insert("statements".into(), c_stmt.to_string());
                    run.detail.insert("links".into(), c_link.to_string());
                    run.detail.insert("signed_links".into(), c_attr.to_string());
                    run.detail.insert("hyperlinks".into(), c_hyp.to_string());
                    run.detail.insert("measurements".into(), c_meas.to_string());
                    run.detail.insert("frames".into(), c_frm.to_string());
                    run.detail
                        .insert("bad_lines".into(), errors.len().to_string());
                    bad.append(&mut errors);
                    chunks.push(events);
                }
                Err(_) => failed = true,
            }
            logs.push(Event::LlmRun(run));
        }
    }
    let texts = BTreeMap::from([(source.id.clone(), body.into())]);
    let by = actor(&llm);
    let mut merged = extract::merge_chunks(chunks);
    extract::link_existing_entities(&st, &mut merged);
    for ev in merged {
        let truncated = match &ev {
            Event::Statement(s) => partial.contains(&s.id),
            Event::Link(l) => partial.contains(&l.statement),
            Event::LinkAttr(a) => partial_links.contains(&a.link),
            Event::HyperLink(h) => partial.contains(&h.statement),
            Event::Measurement(m) => partial.contains(&m.statement),
            Event::Law(l) => partial.contains(&l.statement),
            Event::Frame(f) => partial.contains(&f.statement),
            _ => false,
        };
        let (e, reason) = match state::admit(&st, &texts, &by, ev.clone()) {
            Admission::Accept(e) if !truncated => (e, None),
            Admission::Accept(e) => (e, Some(QueueReason::CheckFailed)),
            Admission::Queue(reason, e) => (e, Some(reason)),
            Admission::Reject(code) => {
                // Never queue events that fail `check_event` / structural admission, even on truncated windows.
                eprintln!("warning: rejected extracted event {code:?}");
                continue;
            }
        };
        if let Some(reason) = reason {
            let proposal = ProposalId(new_id("prop"));
            if let Event::Statement(_) = &e {
                logs.push(Event::ProposalMeta(ProposalMeta {
                    proposal: proposal.clone(),
                    inquiry: scope.cloned(),
                    kind: ProposalKind::Statement,
                    bucket: None,
                    dedupe_key: String::new(),
                    rationale: None,
                    finding: None,
                }));
            }
            logs.push(Event::Queued {
                proposal,
                reason,
                event: Box::new(e),
            });
        } else {
            let b = Batch {
                v: LEDGER_VERSION,
                id: BatchId(new_id("b")),
                at: now_ts(),
                actor: by.clone(),
                events: vec![e.clone()],
            };
            state::apply(&mut st, &b).map_err(|e| e.to_string())?;
            if let Event::Statement(x) = &e
                && let Some(i) = scope
            {
                logs.push(Event::Attach {
                    inquiry: i.clone(),
                    statement: x.id.clone(),
                    attached: true,
                });
            }
            logs.push(e);
        }
    }
    // Reconcile against the actual admitted events, not the parser's tentative
    // list. Queued statements cannot supply live measurements.
    let mut stored = BTreeMap::<usize, usize>::new();
    for ev in &logs {
        if let Event::Measurement(m) = ev
            && let Some(&at) = measured_by.get(&m.id)
        {
            *stored.entry(at).or_default() += 1;
        }
    }
    for (at, mut stats) in window_accounts {
        let n = stored.get(&at).copied().unwrap_or_default();
        stats.rejected_unadmitted = stats
            .stored_m
            .checked_sub(n)
            .ok_or("extra stored measurement")?;
        stats.stored_m = n;
        ingest.merge(stats).ok_or("unbalanced ingest account")?;
        let Some(Event::LlmRun(run)) = logs.get_mut(at) else {
            return Err("missing run for measurements".into());
        };
        run.detail.insert(
            "ingest".into(),
            serde_json::to_string(&stats).map_err(|e| e.to_string())?,
        );
    }
    if let Some(mut block) = observe::assemble(&before, llm.model_id(), &logs, &runs) {
        // Successful v4 extractions carry their counts in the existing run detail map.
        // Preserve losses explicitly with the observer when it accounts for every row.
        if ingest.rejected_m() > 0
            && ingest.stored_m
                == logs
                    .iter()
                    .filter(|e| matches!(e, Event::Measurement(_)))
                    .count()
        {
            block.ingest = Some(ingest);
        }
        logs.push(Event::Observations(block));
    }
    commit(store, by, logs);
    if failed {
        return Err("one or more extraction windows failed; see LlmRun".into());
    }
    Ok((bad, ingest))
}

fn auto_check(
    store: &Store,
    s: &State,
    id: Option<String>,
    scope: Option<String>,
    limit: usize,
) -> Result<Value, String> {
    let llm = provider(&store.root)?;
    let mut events = Vec::new();
    let mut attempted = 0;
    let mut queued = 0;
    for st in s.statements.values() {
        if attempted >= limit {
            break;
        }
        if id.as_ref().is_some_and(|id| *id != st.id.0)
            || scope.as_ref().is_some_and(|q| {
                !s.inquiry_statements
                    .get(&InquiryId(q.clone()))
                    .is_some_and(|ids| ids.contains(&st.id))
            })
        {
            continue;
        }
        let mut texts = BTreeMap::new();
        for ev in &st.evidence {
            if let Some(src) = s
                .sources
                .get(&ev.source)
                .filter(|x| x.origin.can_be_evidence())
            {
                let text = store
                    .read_source_text(&src.text_sha256)
                    .map_err(|e| e.to_string())?;
                if sha256_hex(text.as_bytes()) != src.text_sha256 {
                    return Err("source hash mismatch".into());
                }
                texts.insert(src.id.clone(), text);
            }
        }
        let Ok(payload) = entail::build_payload(s, st, &texts) else {
            continue;
        };
        let body = serde_json::to_string(&payload).map_err(|e| e.to_string())?;
        let mut run = LlmRun {
            kind: RunKind::Check,
            source: None,
            statement: Some(st.id.clone()),
            inquiry: scope.clone().map(InquiryId),
            model: llm.model_id().into(),
            prompt_sha256: sha256_hex(body.as_bytes()),
            window: None,
            status: RunStatus::Failed,
            in_tokens: 0,
            out_tokens: 0,
            cost_micro_usd: 0,
            detail: BTreeMap::new(),
        };
        attempted += 1;
        let req = LlmRequest {
            system: entail::CHECK_SYSTEM_PROMPT,
            user: &body,
            max_output_tokens: 128,
        };
        if let Ok((r, u)) = llm.complete_ex(&req) {
            run.in_tokens = r.input_hit_tokens.saturating_add(r.input_miss_tokens);
            run.out_tokens = r.output_tokens;
            run.cost_micro_usd = u.cost_micro_usd;
            run.detail.insert(
                "numeric_mismatch".into(),
                entail::numeric_mismatch(&payload).to_string(),
            );
            if r.truncated {
                run.status = RunStatus::Truncated
            } else if let Some(outcome) = entail::decide(&payload, &r.text) {
                run.status = RunStatus::Ok;
                events.push(Event::Queued {
                    proposal: ProposalId(new_id("check")),
                    reason: QueueReason::AgentProposed,
                    event: Box::new(Event::Check(Check {
                        statement: st.id.clone(),
                        outcome,
                    })),
                });
                queued += 1;
            } else {
                run.status = RunStatus::Abstained
            }
        }
        events.push(Event::LlmRun(run));
    }
    let failures = events
        .iter()
        .filter(|e| matches!(e,Event::LlmRun(r) if r.status==RunStatus::Failed))
        .count();
    commit(store, actor(&llm), events);
    if failures > 0 {
        return Err(format!("{failures} checks failed; see LlmRun"));
    }
    Ok(json!({"attempted":attempted,"queued":queued}))
}
pub fn run(dir: &Path, cmd: Cmd) -> i32 {
    match execute(dir, cmd) {
        Ok(v) => {
            print_json(&v, true);
            EXIT_OK
        }
        Err(e) => {
            eprintln!("error: {e}");
            EXIT_USAGE
        }
    }
}
fn parse_axis_spec(raw: &str, steps: usize) -> Result<onto_core::manifold::AxisSpec, String> {
    let (lhs, range) = raw
        .split_once('=')
        .ok_or_else(|| format!("invalid axis spec {raw:?} (expected option:criterion=lo..hi)"))?;
    let (opt, crit) = lhs
        .split_once(':')
        .ok_or_else(|| format!("invalid axis spec {raw:?} (expected option:criterion=lo..hi)"))?;
    let (lo_s, hi_s) = range
        .split_once("..")
        .ok_or_else(|| format!("invalid axis range {range:?} (expected lo..hi)"))?;
    let lo: f64 = lo_s
        .trim()
        .parse()
        .map_err(|_| format!("invalid lo bound {lo_s:?}"))?;
    let hi: f64 = hi_s
        .trim()
        .parse()
        .map_err(|_| format!("invalid hi bound {hi_s:?}"))?;
    Ok(onto_core::manifold::AxisSpec {
        option: ItemId(opt.trim().to_owned()),
        criterion: ItemId(crit.trim().to_owned()),
        lo,
        hi,
        steps,
    })
}

fn execute(dir: &Path, cmd: Cmd) -> Result<Value, String> {
    if let Cmd::Sim {
        action: SimAction::Check { expr, against },
    } = cmd
    {
        return onto_core::sim::check(&expr, against.as_deref())
            .map(|x| json!(x))
            .map_err(|e| e.to_string());
    }
    if let Cmd::Sim {
        action: SimAction::Law { law },
    } = cmd
    {
        let res = match law {
            LawCmd::Little { lambda, latency } => onto_core::scale::law_little(lambda, latency)?,
            LawCmd::Usl {
                lambda1,
                alpha,
                beta,
                n,
            } => onto_core::scale::law_usl(lambda1, alpha, beta, n)?,
            LawCmd::Fanout { p, n } => onto_core::scale::law_fanout_tail(p, n)?,
        };
        return Ok(json!(res));
    }
    if let Cmd::Demo { open, html, force } = cmd {
        let (demo_state, inq) = export_html::build_demo_state();
        let out_path = html.unwrap_or_else(|| std::env::temp_dir().join("open_onto_demo.html"));
        let rendered = export_html::render_state_html(
            &demo_state,
            &export_html::ExportOptions {
                inquiry: Some(inq.clone()),
                public: false,
                obsidian_vault: None,
                title: Some("open-onto v3.0 Demo · the four open-onto v2.0 traps".into()),
                texts: BTreeMap::new(),
            },
        )?;
        export_html::write_html_file(&out_path, &rendered, force || html_is_temp(&out_path))?;
        if open {
            export_html::open_html_in_browser(&out_path)?;
        }
        let sheaf_scan = onto_core::sheaf::scan_tensions(&demo_state, Some(&inq));
        let scale_f = onto_core::scale::audit_vault(&demo_state, Some(&inq));
        let hor_conflicts: Vec<_> = onto_core::horizon::horizon(&demo_state, Some(&inq))
            .into_iter()
            .filter(|f| f.axis == "numeric_conflict")
            .collect();
        let tornado = onto_core::manifold::tornado_1d(&demo_state, &inq);
        return Ok(json!({
            "html": out_path,
            "opened": open,
            "catches": {
                "double_deduction": scale_f.iter().filter(|f| f.code == onto_core::scale::AuditCode::DoubleDeduction).count(),
                "sheaf_tensions": sheaf_scan.tensions.len(),
                "numeric_conflicts": hor_conflicts.len(),
                "tornado_flips": tornado.iter().filter(|t| t.flips_winner).count()
            }
        }));
    }
    if let Cmd::Audit {
        path: Some(folder),
        html,
        public,
        force,
        ..
    } = cmd
    {
        let res = onto_core::scale::audit_local_files(&folder)?;
        let mut out = json!(res);
        if let Some(hp) = html {
            let rendered = export_html::render_local_audit_html(&res, public)?;
            export_html::write_html_file(&hp, &rendered, force)?;
            out["html"] = json!(hp);
        }
        return Ok(out);
    }
    let store = if matches!(
        cmd,
        Cmd::Motif { .. }
            | Cmd::Horizon { .. }
            | Cmd::Discover { .. }
            | Cmd::Calibration
            | Cmd::Crux { .. }
            | Cmd::Sim { .. }
            | Cmd::Zoom { .. }
            | Cmd::Audit { .. }
            | Cmd::Export { .. }
            | Cmd::Causal
            | Cmd::Brief { .. }
            | Cmd::Scenario { .. }
            | Cmd::Episodes
    ) {
        Store::open_existing_readonly(dir)
    } else {
        Store::open_existing(dir)
    }
    .map_err(|e| e.to_string())?;
    if let Cmd::Zoom {
        query,
        inquiry,
        ppr,
    } = cmd
    {
        let result = zoom::zoom(&store, &query, inquiry.map(InquiryId).as_ref(), ppr)
            .map_err(|e| e.to_string())?;
        timings(&store);
        return Ok(result);
    }
    let s = store.load_state().map_err(|e| e.to_string())?;
    let scope = |raw: Option<String>| -> Result<Option<InquiryId>, String> {
        let q = raw.map(InquiryId);
        if q.as_ref().is_some_and(|q| !s.inquiries.contains_key(q)) {
            return Err("unknown inquiry".into());
        }
        Ok(q)
    };
    let statement = |raw: String| -> Result<StatementId, String> {
        let id = StatementId(raw);
        if !s.statements.contains_key(&id) {
            return Err(format!("unknown statement {id}"));
        }
        Ok(id)
    };
    let write = |ev: Event| -> Result<Value, String> {
        state::check_event(&ev).map_err(|e| e.to_string())?;
        let v = json!(ev);
        commit(&store, Actor::Human, vec![ev]);
        Ok(v)
    };
    let start = std::time::Instant::now();
    let result = match cmd {
        Cmd::Motif { inquiry } => json!(motif::bisociate(&s, scope(inquiry)?.as_ref(), 32)),
        Cmd::Horizon { inquiry } => json!(horizon::horizon(&s, scope(inquiry)?.as_ref())),
        Cmd::Discover { inquiry } => json!(discover::discover(&s, scope(inquiry)?.as_ref())),
        Cmd::Calibration => json!(calib::calibration(&s)),
        Cmd::Crux { inquiry } => json!(onto_core::crux::cards(&s, scope(inquiry)?.as_ref())),
        Cmd::Sim {
            action: SimAction::Propagate { entity, dir },
        } => json!(onto_core::sim::propagate(&s, &entity, &dir)?),
        Cmd::Sim {
            action:
                SimAction::Manifold {
                    inquiry,
                    x,
                    y,
                    grid,
                },
        } => {
            let q = InquiryId(inquiry);
            let ax = parse_axis_spec(&x, grid)?;
            let ay = parse_axis_spec(&y, grid)?;
            json!(onto_core::manifold::sweep_manifold_2d(&s, &q, &ax, &ay)?)
        }
        Cmd::Sim {
            action: SimAction::Tornado { inquiry },
        } => {
            let q = InquiryId(inquiry);
            if !s.inquiries.contains_key(&q) {
                return Err("unknown inquiry".into());
            }
            json!(onto_core::manifold::tornado_1d(&s, &q))
        }
        Cmd::Sim {
            action: SimAction::Signposts { inquiry },
        } => {
            let q = InquiryId(inquiry);
            json!(onto_core::manifold::rank_signposts(&s, &q)?)
        }
        Cmd::Audit {
            path: None,
            inquiry,
            html,
            public,
            force,
        } => {
            let sc = scope(inquiry)?;
            let sheaf_res = onto_core::sheaf::scan_tensions(&s, sc.as_ref());
            let scale_res = onto_core::scale::audit_vault(&s, sc.as_ref());
            let dyn_res = onto_core::dynamics::audit_dynamics(&s, sc.as_ref());
            let cov = onto_core::sheaf::coverage_map(&s, sc.as_ref());
            let hor_conflicts: Vec<_> = onto_core::horizon::horizon(&s, sc.as_ref())
                .into_iter()
                .filter(|f| f.axis == "numeric_conflict")
                .collect();
            let mut out = json!({
                "sheaf": sheaf_res,
                "scale": scale_res,
                "dynamics": dyn_res,
                "numeric_conflicts": hor_conflicts,
                "coverage": cov
            });
            if let Some(hp) = html {
                let texts = conserve::source_texts(&store, &s, sc.as_ref())?;
                let rendered = export_html::render_state_html(
                    &s,
                    &export_html::ExportOptions {
                        inquiry: sc,
                        public,
                        obsidian_vault: None,
                        title: None,
                        texts,
                    },
                )?;
                export_html::write_html_file(&hp, &rendered, force)?;
                out["html"] = json!(hp);
            }
            out
        }
        Cmd::Export {
            html,
            inquiry,
            public,
            obsidian_vault,
            force,
        } => {
            let sc = scope(inquiry)?;
            let texts = conserve::source_texts(&store, &s, sc.as_ref())?;
            let rendered = export_html::render_state_html(
                &s,
                &export_html::ExportOptions {
                    inquiry: sc,
                    public,
                    obsidian_vault,
                    title: None,
                    texts,
                },
            )?;
            export_html::write_html_file(&html, &rendered, force)?;
            json!({"html": html, "bytes": rendered.len(), "public": public})
        }
        Cmd::LinkAttr {
            link_id,
            polarity,
            note,
        } => {
            let lid = LinkId(link_id);
            if !s.links.contains_key(&lid) {
                return Err(format!("unknown link {lid}"));
            }
            let pol = match polarity.as_str() {
                "promotes" => Some(Polarity::Promotes),
                "inhibits" => Some(Polarity::Inhibits),
                "unknown" => None,
                _ => return Err("polarity must be promotes, inhibits, or unknown".into()),
            };
            return write(Event::LinkAttr(LinkAttr {
                link: lid,
                polarity: pol,
                note,
            }));
        }
        Cmd::Causal => json!(causal::report(&s)),
        Cmd::Brief { inquiry } => {
            let q = InquiryId(inquiry);
            if !s.inquiries.contains_key(&q) {
                return Err("unknown inquiry".into());
            }
            json!({"brief":lens::brief(&s,&q,&lens::for_inquiry(&s,&q))})
        }
        Cmd::Scenario { name } => json!(scenario::named(dir, &s, &name)?),
        Cmd::Check {
            auto: true,
            statement_id,
            inquiry,
            limit,
            ..
        } => return auto_check(&store, &s, statement_id, inquiry, limit),
        Cmd::Merge { a, b, basis } => {
            let event = Event::Identity(Identity {
                id: IdentityId(new_id("identity")),
                a: EntityId(a),
                b: EntityId(b),
                relation: IdentityRelation::SameAs,
                basis,
            });
            match state::admit(&s, &BTreeMap::new(), &Actor::Human, event) {
                Admission::Accept(ev) => return write(ev),
                Admission::Queue(reason, event) => {
                    return write(Event::Queued {
                        proposal: ProposalId(new_id("merge")),
                        reason,
                        event: Box::new(event),
                    });
                }
                Admission::Reject(e) => return Err(format!("{e:?}")),
            }
        }
        Cmd::Challenge { a, b, reason } => {
            return write(Event::Conflict(Conflict {
                a: statement(a)?,
                b: statement(b)?,
                kind: ConflictKind::Contradicts,
                basis: reason,
            }));
        }
        Cmd::Supersede {
            old,
            new,
            reason,
            effective,
            withdraw,
        } => {
            return write(Event::Supersede(Supersede {
                old: statement(old)?,
                new: new.map(statement).transpose()?,
                effective: date(effective),
                reason,
                withdrawn: withdraw,
            }));
        }
        Cmd::Forecast {
            target,
            p,
            horizon,
            falsify_if,
            by,
            item,
        } => {
            let target = if item {
                let id = ItemId(target);
                if !s.items.contains_key(&id) {
                    return Err("unknown item".into());
                }
                VerdictTarget::Item(id)
            } else {
                VerdictTarget::Statement(statement(target)?)
            };
            if s.verdicts
                .iter()
                .any(|(_, _, v)| v.target == target && v.outcome.is_some())
            {
                return Err("target already resolved".into());
            }
            let h = PartialDate(horizon);
            if h.to_end_ts().is_none_or(|ts| ts <= now_ts()) {
                return Err("forecast needs a future horizon".into());
            }
            let ev = Event::Forecast(Forecast {
                target,
                p,
                horizon: Some(h),
                falsify_if,
            });
            state::check_event(&ev).map_err(|e| e.to_string())?;
            let actor = match by.as_str() {
                "human" => Actor::Human,
                "agent" => Actor::Agent { name: "cli".into() },
                "engine" => Actor::Engine,
                _ => return Err("invalid forecast actor".into()),
            };
            let result = json!(ev);
            commit(&store, actor, vec![ev]);
            return Ok(result);
        }
        Cmd::Expect {
            spec,
            kind,
            p,
            horizon,
            finding,
            source_cluster,
            ..
        } => {
            let spec = spec.ok_or("expect registration requires a specification")?;
            let p = p.ok_or("expect registration requires --p")?;
            let kind = kind.as_deref().unwrap_or("human");
            let target_kind = match kind.to_ascii_lowercase().replace(['-', '_'], "").as_str() {
                "link" | "linkappears" => ExpectKind::LinkAppears,
                "numeric" | "numericrange" => ExpectKind::NumericRange,
                "rank" | "rankfirst" => ExpectKind::RankFirst,
                "standing" | "standingbecomes" => ExpectKind::StandingBecomes,
                "human" => ExpectKind::Human,
                _ => return Err(
                    "expected link-appears, numeric-range, rank-first, standing-becomes or human"
                        .into(),
                ),
            };
            let horizon = date(horizon);
            if horizon
                .as_ref()
                .and_then(PartialDate::to_end_ts)
                .is_some_and(|t| t <= now_ts())
            {
                return Err("expectation needs a future horizon".into());
            }
            // M1 fix: always union user-provided source_cluster with known_clusters(&s) so existing evidence is never excluded.
            let mut merged: std::collections::BTreeSet<String> =
                onto_core::episode::known_clusters(&s).into_iter().collect();
            for c in source_cluster {
                let t = c.trim();
                if !t.is_empty() {
                    merged.insert(t.to_owned());
                }
            }
            let source_clusters: Vec<String> = merged.into_iter().collect();
            return write(Event::Expect(Expect {
                id: ExpectId(new_id("exp")),
                target_kind,
                spec,
                p,
                horizon,
                source_clusters,
                by_finding: finding.map(FindingId),
            }));
        }
        Cmd::Resolve {
            expect_id,
            outcome,
            note,
        } => {
            let expect = ExpectId(expect_id);
            if !s.expects.contains_key(&expect) || s.resolutions.contains_key(&expect) {
                return Err("unknown or resolved expectation".into());
            }
            return write(Event::Resolve(Resolve {
                expect,
                outcome,
                note,
                evidence_clusters: vec![],
            }));
        }
        Cmd::Episodes => json!({"episodes":s.episodes.iter().map(|(_,_,v)|v).collect::<Vec<_>>(),
            "expects":s.expects.values().map(|(_,_,x)|x).collect::<Vec<_>>(),
            "resolutions":s.resolutions.values().map(|(_,_,x)|x).collect::<Vec<_>>(),
            "candidates":onto_core::episode::auto_resolve(&s)}),
        Cmd::Ack {
            finding_id,
            status,
            note,
        } => {
            let status = match status.as_str() {
                "useful" | "seen" => AckStatus::Seen,
                "investigated" | "pursued" => AckStatus::Pursued,
                "dismissed" => AckStatus::Dismissed,
                _ => return Err("invalid acknowledgement".into()),
            };
            return write(Event::FindingAck {
                finding: FindingId(finding_id),
                status,
                note,
            });
        }
        Cmd::Counter {
            statement: id,
            query,
            lang,
        } => {
            let target = statement(id)?;
            let provider = WikipediaSearch::new(http(dir));
            let results = provider.search(&query, &lang, 5);
            let error = results.as_ref().err().map(ToString::to_string);
            let hits = results
                .unwrap_or_default()
                .into_iter()
                .map(|h| ReceiptHit {
                    title: h.title,
                    uri: h.uri,
                })
                .collect();
            let inquiry = s
                .inquiry_statements
                .iter()
                .find(|(_, ids)| ids.contains(&target))
                .map(|(q, _)| q.clone());
            return write(Event::Receipt(SearchReceipt {
                inquiry,
                target: Some(VerdictTarget::Statement(target)),
                intent: SearchIntent::Counter,
                provider: provider.name().to_string(),
                query,
                lang,
                hits,
                added_sources: vec![],
                error,
            }));
        }
        Cmd::Refract { inquiry, axes } => {
            let q = InquiryId(inquiry);
            let inquiry = s.inquiries.get(&q).ok_or("unknown inquiry")?;
            let llm = provider(dir)?;
            let view =
                zoom::zoom(&store, &inquiry.question, Some(&q), true).map_err(|e| e.to_string())?;
            let prompt = format!(
                "{}\n{}\nAxes: {}\n{}\nDistant analogies: {}",
                inquiry.question,
                lens::for_inquiry(&s, &q).prompt_hint,
                axes.join(", "),
                view,
                json!(motif::bisociate(&s, Some(&q), 4))
            );
            let (reply, mut run) = diverge::sample(&llm, &prompt).map_err(|e| e.to_string())?;
            let (raw_sha256, text_sha256) = store
                .write_raw(reply.as_bytes(), &reply)
                .map_err(|e| e.to_string())?;
            let src = Source {
                id: SourceId(new_id("agent")),
                origin: Origin::AgentText,
                uri: format!("agent-text:{q}"),
                title: "Divergent hypotheses".into(),
                published: None,
                retrieved_at: now_ts(),
                raw_sha256,
                text_sha256,
                extractor: llm.model_id().into(),
                supersedes: None,
            };
            run.inquiry = Some(q.clone());
            run.source = Some(src.id.clone());
            let mut events = diverge::queue(&s, &q, &axes, &reply, src, &new_id("spark"));
            let sparks: Vec<_> = events
                .iter()
                .filter_map(|e| {
                    if let Event::Queued {
                        proposal, event, ..
                    } = e
                    {
                        Some(json!({"tag":"Spark","proposal":proposal,"candidate":event}))
                    } else {
                        None
                    }
                })
                .collect();
            events.push(Event::LlmRun(run));
            commit(&store, actor(&llm), events);
            json!(sparks)
        }
        Cmd::Harden { proposal } => {
            let p = s
                .pending_queue
                .get(&ProposalId(proposal))
                .ok_or("unknown proposal")?;
            let Event::Statement(st) = &p.event else {
                return Err("expected a statement proposal".into());
            };
            json!({"unit_check": !st.qualifiers.contains_key("unit"), "counter_search": format!("{} counterexample", st.text), "test": format!("Reject '{}' if [observable] fails [threshold] by [date].", st.text)})
        }
        _ => return Err("check requires an ID and --outcome or --auto".into()),
    };
    if std::env::args_os().any(|a| a == "--timing") {
        eprintln!("analysis_ms={:.3}", start.elapsed().as_secs_f64() * 1000.);
    }
    timings(&store);
    Ok(result)
}

fn html_is_temp(p: &Path) -> bool {
    p.starts_with(std::env::temp_dir())
}
