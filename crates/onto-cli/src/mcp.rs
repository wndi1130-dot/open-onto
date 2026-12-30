//! Lightweight synchronous stdio JSON-RPC 2.0 MCP server (no async, no MCP SDK).
//!
//! Design rules:
//! - `stdout` carries ONLY newline-delimited JSON-RPC responses; diagnostics go to `stderr`.
//! - `handle_request` is pure and unit-testable without spawning a process.
//! - Every domain-agnostic tool routes through `onto-core` / `onto-ingest`; nothing here
//!   hardcodes any domain vocabulary.

use std::collections::BTreeMap;
use std::io::{BufRead, Write};
use std::path::Path;

use serde_json::{Value, json};

use onto_core::model::{
    Actor, Admission, Basis, Batch, BatchId, Event, Evidence, InquiryId, LEDGER_VERSION, Modality,
    Origin, ProposalId, QueueReason, Source, SourceId, Stance, State, Statement, StatementId, Ts,
};
use onto_core::ports::Fetch;
use onto_core::state::{admit, derive};
use onto_core::store::Store;
use onto_core::text::{find_quote, normalize};
use onto_core::verify::verify;

use onto_ingest::{IngestConfig, WebFetcher, read_local_file};

const MAX_LOCAL_BYTES: usize = 8 * 1024 * 1024;

fn now_ts() -> Ts {
    Ts(chrono::Utc::now().timestamp_millis())
}

fn fresh_ulid() -> String {
    ulid::Ulid::new().to_string()
}

fn mcp_actor() -> Actor {
    Actor::Agent {
        name: "mcp".to_string(),
    }
}

// ───────────────────────────── Tool schema ─────────────────────────────

fn legacy_tools() -> Value {
    json!([
        {
            "name": "onto_search",
            "description": "Full-text search over statements, sentences and entities.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": {"type": "string"},
                    "limit": {"type": "integer", "minimum": 1},
                    "include_neighbors": {"type": "boolean"}
                },
                "required": ["query"]
            }
        },
        {
            "name": "onto_read",
            "description": "Read an inquiry, a statement (with derived standing), or source text by id.",
            "inputSchema": {
                "type": "object",
                "properties": {"id": {"type": "string"}},
                "required": ["id"]
            }
        },
        {
            "name": "onto_inbox",
            "description": "List pending queued proposals awaiting human resolution.",
            "inputSchema": {"type": "object", "properties": {}}
        },
        {
            "name": "onto_verify",
            "description": "Run the six-axis verification report for the ledger or one inquiry.",
            "inputSchema": {
                "type": "object",
                "properties": {"inquiry": {"type": "string"}}
            }
        },
        {
            "name": "onto_add_source",
            "description": "Ingest a web or local-file source and record it in the ledger.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "uri": {"type": "string"},
                    "inquiry": {"type": "string"}
                },
                "required": ["uri"]
            }
        },
        {
            "name": "onto_add_text",
            "description": "Store agent-authored text (searchable, never independent evidence).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "title": {"type": "string"},
                    "text": {"type": "string"}
                },
                "required": ["title", "text"]
            }
        },
        {
            "name": "onto_propose",
            "description": "Propose a statement or link_attr; agent proposals are queued for human review, never auto-accepted.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "kind": {"type": "string", "enum": ["statement", "link_attr"]},
                    "text": {"type": "string"},
                    "basis": {"type": "string"},
                    "modality": {"type": "string"},
                    "inquiry": {"type": "string"},
                    "source_id": {"type": "string"},
                    "quote": {"type": "string"},
                    "link_id": {"type": "string"},
                    "polarity": {"type": "string", "enum": ["promotes", "inhibits", "unknown"]},
                    "note": {"type": "string"}
                }
            }
        }
    ])
}

fn tools_list(toolset: &str) -> Value {
    let mut list = legacy_tools();
    if toolset == "g3" {
        let mut tools = Vec::new();
        for (name, description, properties, required) in [
            (
                "onto_view",
                "Expert/rail/cuboid dossier with evidence, uncertainties, alternatives and hypotheses.",
                json!({"query":{"type":"string"},"profile":{"enum":["expert","rail","cuboid"]},"format":{"enum":["default","scqa"]},"ppr":{"type":"boolean"}}),
                vec!["query"],
            ),
            (
                "onto_drill",
                "Focus one issue with verbatim evidence and open exits.",
                json!({"query":{"type":"string"},"step":{"enum":["pin","specify","locate","check","challenge","return"]}}),
                vec!["query"],
            ),
            (
                "onto_compare",
                "Compare a draft to local observations and competing readings.",
                json!({"query":{"type":"string"},"answer":{"type":"string"}}),
                vec!["query", "answer"],
            ),
            (
                "onto_branches",
                "Suggest distinct next directions and recommend one.",
                json!({"query":{"type":"string"}}),
                vec![],
            ),
            (
                "onto_crux",
                "Read diagnostic alternatives and observations.",
                json!({}),
                vec![],
            ),
            (
                "onto_sim",
                "Check arithmetic with units, propagate a sign, run audit/tornado/signposts, account for every number (conserve), find contradictory ratios (gauge), list values the records force (holes), or check, run, verify and solve a read-only world.",
                json!({"action":{"enum":["check","propagate","audit","tornado","signposts","conserve","gauge","holes","world"]},"mode":{"enum":["check","run","verify","solve"]},"do":{"type":"string"},"shift":{"type":"string"},"regime":{"type":"string"},"certificate":{"type":"string"},"no_jepa":{"type":"boolean"},"expr":{"type":"string"},"against":{"type":"string"},"entity":{"type":"string"},"dir":{"enum":["up","down"]},"inquiry":{"type":"string"}}),
                vec!["action"],
            ),
        ] {
            let mut properties = properties;
            if name != "onto_sim" {
                properties["inquiry"] = json!({"type":"string"});
            }
            tools.push(json!({"name":name,"description":description,"inputSchema":{"type":"object","properties":properties,"required":required,"additionalProperties":false}}));
        }
        if let Some(legacy) = list.as_array() {
            for name in ["onto_propose", "onto_verify"] {
                if let Some(tool) = legacy.iter().find(|t| t["name"] == name) {
                    tools.push(tool.clone());
                }
            }
        }
        return Value::Array(tools);
    }
    if toolset == "v1"
        && let Some(tools) = list.as_array_mut()
    {
        for (name, description, properties) in [
            (
                "onto_zoom",
                "Return a bounded panorama, matrix and primary spans.",
                json!({"query":{"type":"string"},"inquiry":{"type":"string"},"ppr":{"type":"boolean"}}),
            ),
            (
                "onto_neighbors",
                "Read direct graph neighbors.",
                json!({"kind":{"type":"string"},"id":{"type":"string"}}),
            ),
            (
                "onto_evidence",
                "Read verified verbatim spans.",
                json!({"id":{"type":"string"}}),
            ),
            (
                "onto_bridges",
                "Inspect cross-domain structural analogies.",
                json!({"inquiry":{"type":"string"}}),
            ),
            (
                "onto_scenario",
                "Evaluate a named TOML scenario in memory.",
                json!({"name":{"type":"string"}}),
            ),
        ] {
            tools.push(json!({"name":name,"description":description,"inputSchema":{"type":"object","properties":properties}}));
        }
    }
    list
}

fn server_card(protocol: &str, toolset: &str) -> Value {
    json!({
        "protocolVersion": protocol,
        "supportedVersions": ["2026-07-28", "2025-11-25"],
        "resultType": "complete",
        "capabilities": {"tools": {}},
        "serverInfo": {"name": "onto-cli", "version": env!("CARGO_PKG_VERSION")},
        "tools": tools_list(toolset)
    })
}

// ───────────────────────────── Dispatch ─────────────────────────────

fn dispatch(
    toolset: &str,
    dir: &Path,
    allowed_local_root: Option<&Path>,
    method: &str,
    params: &Value,
) -> Result<Value, (i64, String)> {
    match method {
        "initialize" => {
            let requested = params.get("protocolVersion").and_then(Value::as_str);
            let proto = match requested {
                Some("2026-07-28") => "2026-07-28",
                Some("2025-11-25") | Some("2025-03-26") | Some("2024-11-05") => {
                    requested.unwrap_or("2025-11-25")
                }
                _ => "2025-11-25",
            };
            Ok(server_card(proto, toolset))
        }
        "server/discover" => Ok(server_card("2026-07-28", toolset)),
        "notifications/initialized" | "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": tools_list(toolset)})),
        "tools/call" => {
            let name = params
                .get("name")
                .and_then(Value::as_str)
                .ok_or((-32602, "missing tool name".to_string()))?;
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let (text, is_error) = match call_tool(dir, allowed_local_root, name, &args, toolset) {
                Ok(data) => (
                    serde_json::to_string(&data).unwrap_or_else(|_| "{}".to_string()),
                    false,
                ),
                Err(msg) => (
                    serde_json::to_string(&json!({"error": msg}))
                        .unwrap_or_else(|_| "{}".to_string()),
                    true,
                ),
            };
            Ok(json!({
                "content": [{"type": "text", "text": text}],
                "isError": is_error
            }))
        }
        _ => Err((-32601, format!("method not found: {method}"))),
    }
}

/// Handle one JSON-RPC message (default policy: local files disabled). Returns `None` for valid notifications.
#[cfg(test)]
pub fn handle_request(store: &Store, req: &Value) -> Option<Value> {
    handle_request_with_policy(store, None, req)
}

/// Handle one JSON-RPC message with an explicit optional local-file allowlist directory.
#[cfg(test)]
pub fn handle_request_with_policy(
    store: &Store,
    allowed_local_root: Option<&Path>,
    req: &Value,
) -> Option<Value> {
    handle(&store.root, allowed_local_root, req, "core")
}
fn handle(
    dir: &Path,
    allowed_local_root: Option<&Path>,
    req: &Value,
    toolset: &str,
) -> Option<Value> {
    let Some(obj) = req.as_object() else {
        return Some(json!({
            "jsonrpc": "2.0",
            "id": Value::Null,
            "error": {"code": -32600, "message": "Invalid Request: expected JSON object"}
        }));
    };
    let id = obj.get("id").cloned();
    if obj.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        let resp_id = id.unwrap_or(Value::Null);
        return Some(json!({
            "jsonrpc": "2.0",
            "id": resp_id,
            "error": {"code": -32600, "message": "Invalid Request: jsonrpc must be \"2.0\""}
        }));
    }
    let Some(method) = obj.get("method").and_then(Value::as_str) else {
        let resp_id = id.unwrap_or(Value::Null);
        return Some(json!({
            "jsonrpc": "2.0",
            "id": resp_id,
            "error": {"code": -32600, "message": "Invalid Request: missing method"}
        }));
    };
    let params = obj.get("params").cloned().unwrap_or(Value::Null);
    let outcome = dispatch(toolset, dir, allowed_local_root, method, &params);
    let id = id?;
    match outcome {
        Ok(result) => Some(json!({"jsonrpc": "2.0", "id": id, "result": result})),
        Err((code, message)) => {
            Some(json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}}))
        }
    }
}

// ───────────────────────────── Tools ─────────────────────────────

fn arg_str(args: &Value, key: &str) -> Option<String> {
    args.get(key).and_then(Value::as_str).map(str::to_string)
}

fn call_tool(
    dir: &Path,
    allowed_local_root: Option<&Path>,
    name: &str,
    args: &Value,
    toolset: &str,
) -> Result<Value, String> {
    if toolset == "g3"
        && name == "onto_sim"
        && args.get("action").and_then(Value::as_str) == Some("world")
    {
        return super::g3::world(dir, args);
    }
    // Handshakes and discovery need no ledger. On a new vault the first
    // mutating tool initializes it; all inspection calls stay read-only.
    let store = if name == "onto_propose"
        || toolset != "g3" && matches!(name, "onto_add_source" | "onto_add_text")
    {
        Store::open(dir)
    } else {
        Store::open_existing_readonly(dir)
    }
    .map_err(|e| e.to_string())?;
    let store = &store;
    if toolset == "g3" {
        return match name {
            "onto_propose" => tool_propose(store, args),
            "onto_verify" => tool_verify(store, args),
            "onto_view" | "onto_drill" | "onto_branches" | "onto_compare" | "onto_crux"
            | "onto_sim" => super::g3::call(store, name, args),
            _ => Err(format!("unknown tool: {name}")),
        };
    }
    let v1 = toolset == "v1";
    let id = || arg_str(args, "id").ok_or_else(|| "id required".to_owned());
    let scope = arg_str(args, "inquiry").map(InquiryId);
    match name {
        "onto_zoom" if v1 => onto_core::zoom::zoom(
            store,
            &arg_str(args, "query").unwrap_or_default(),
            scope.as_ref(),
            args.get("ppr").and_then(Value::as_bool).unwrap_or(false),
        )
        .map_err(|e| e.to_string()),
        "onto_neighbors" if v1 => Ok(json!(
            store
                .neighbors(
                    &arg_str(args, "kind").unwrap_or_else(|| "statement".into()),
                    &id()?
                )
                .map_err(|e| e.to_string())?
        )),
        "onto_evidence" if v1 => Ok(json!(
            store
                .evidence(&StatementId(id()?))
                .map_err(|e| e.to_string())?
        )),
        "onto_bridges" if v1 => Ok(json!(onto_core::motif::bisociate(
            &store.load_state().map_err(|e| e.to_string())?,
            scope.as_ref(),
            32
        ))),
        "onto_scenario" if v1 => Ok(json!(onto_core::scenario::named(
            &store.root,
            &store.load_state().map_err(|e| e.to_string())?,
            &arg_str(args, "name").ok_or("name required")?
        )?)),
        "onto_search" => tool_search(store, args),
        "onto_read" => tool_read(store, args),
        "onto_inbox" => tool_inbox(store),
        "onto_verify" => tool_verify(store, args),
        "onto_add_source" => tool_add_source(store, allowed_local_root, args),
        "onto_add_text" => tool_add_text(store, args),
        "onto_propose" => tool_propose(store, args),
        other => Err(format!("unknown tool: {other}")),
    }
}

fn tool_search(store: &Store, args: &Value) -> Result<Value, String> {
    let query = arg_str(args, "query").ok_or("query is required")?;
    let limit = args
        .get("limit")
        .and_then(Value::as_u64)
        .map(|v| v as usize)
        .unwrap_or(10);
    let include_neighbors = args
        .get("include_neighbors")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let items = store
        .search_ranked(
            &query,
            limit.min(100),
            include_neighbors,
            args.get("ppr").and_then(Value::as_bool).unwrap_or(false),
        )
        .map_err(|e| e.to_string())?;
    serde_json::to_value(items).map_err(|e| e.to_string())
}

fn tool_read(store: &Store, args: &Value) -> Result<Value, String> {
    let id = arg_str(args, "id").ok_or("id is required")?;
    let state = store.load_state().map_err(|e| e.to_string())?;

    if let Some(inq) = state.inquiries.get(&InquiryId(id.clone())) {
        let attached = state
            .inquiry_statements
            .get(&InquiryId(id))
            .map(|set| set.iter().map(|s| s.0.clone()).collect::<Vec<_>>())
            .unwrap_or_default();
        return serde_json::to_value(json!({
            "kind": "inquiry",
            "inquiry": inq,
            "statements": attached
        }))
        .map_err(|e| e.to_string());
    }

    if let Some(stmt) = state.statements.get(&StatementId(id.clone())) {
        let derived = derive(&state).get(&StatementId(id)).cloned();
        return serde_json::to_value(json!({
            "kind": "statement",
            "statement": stmt,
            "derived": derived
        }))
        .map_err(|e| e.to_string());
    }

    if let Some(text) = store
        .source_text_by_id(&state, &SourceId(id.clone()))
        .map_err(|e| e.to_string())?
    {
        return Ok(json!({"kind": "source", "text": text}));
    }

    Err(format!("no inquiry, statement or source with id {id}"))
}

fn tool_inbox(store: &Store) -> Result<Value, String> {
    let state = store.load_state().map_err(|e| e.to_string())?;
    let items: Vec<_> = state.pending_queue.values().collect();
    serde_json::to_value(items).map_err(|e| e.to_string())
}

fn tool_verify(store: &Store, args: &Value) -> Result<Value, String> {
    let state = store.load_state().map_err(|e| e.to_string())?;
    let scope = match arg_str(args, "inquiry") {
        Some(id) => {
            let iid = InquiryId(id.clone());
            if !state.inquiries.contains_key(&iid) {
                return Err(format!("inquiry not found: {id}"));
            }
            Some(iid)
        }
        None => None,
    };
    let report = verify(&state, scope.as_ref());
    serde_json::to_value(report).map_err(|e| e.to_string())
}

fn append_events(store: &Store, events: Vec<Event>) -> Result<State, String> {
    let batch = Batch {
        v: LEDGER_VERSION,
        id: BatchId(format!("b-{}", fresh_ulid())),
        at: now_ts(),
        actor: mcp_actor(),
        events,
    };
    store.append_batch(&batch).map_err(|e| e.to_string())
}

fn source_event(source: Source) -> Event {
    Event::Source(source)
}

fn tool_add_source(
    store: &Store,
    allowed_local_root: Option<&Path>,
    args: &Value,
) -> Result<Value, String> {
    let uri = arg_str(args, "uri").ok_or("uri is required")?;
    let is_web = uri.starts_with("http://") || uri.starts_with("https://");

    let (origin, fetched) = if is_web {
        let fetcher = WebFetcher::new(IngestConfig::default());
        let f = fetcher.fetch(&uri).map_err(|e| e.to_string())?;
        (Origin::Web, f)
    } else {
        let Some(root) = allowed_local_root else {
            return Err(
                "Refused: local file ingestion over MCP is disabled unless --allow-dir is configured"
                    .to_string(),
            );
        };
        let canon_root =
            std::fs::canonicalize(root).map_err(|e| format!("invalid allowed local root: {e}"))?;
        let canon_target = std::fs::canonicalize(Path::new(&uri))
            .map_err(|e| format!("local source not accessible: {e}"))?;
        if !canon_target.starts_with(&canon_root) {
            return Err("Refused: path escapes operator-configured --allow-dir root".to_string());
        }
        let f = read_local_file(&canon_target, MAX_LOCAL_BYTES).map_err(|e| e.to_string())?;
        (Origin::File, f)
    };

    let normalized = normalize(&fetched.extracted_text);
    let (raw_sha256, text_sha256) = store
        .write_raw(&fetched.bytes, &normalized)
        .map_err(|e| e.to_string())?;

    let source_id = SourceId(format!("src-{}", fresh_ulid()));
    let source = Source {
        id: source_id.clone(),
        origin,
        uri: fetched.final_uri,
        title: fetched.title.unwrap_or_else(|| uri.clone()),
        published: None,
        retrieved_at: now_ts(),
        raw_sha256,
        text_sha256,
        extractor: fetched.extractor,
        supersedes: None,
    };

    append_events(store, vec![source_event(source)])?;

    Ok(json!({
        "source_id": source_id.0,
        "origin": if is_web { "web" } else { "file" },
        "can_be_evidence": true
    }))
}

fn tool_add_text(store: &Store, args: &Value) -> Result<Value, String> {
    let title = arg_str(args, "title").ok_or("title is required")?;
    let text = arg_str(args, "text").ok_or("text is required")?;
    let normalized = normalize(&text);
    let (raw_sha256, text_sha256) = store
        .write_raw(text.as_bytes(), &normalized)
        .map_err(|e| e.to_string())?;

    let source_id = SourceId(format!("src-{}", fresh_ulid()));
    let source = Source {
        id: source_id.clone(),
        origin: Origin::AgentText,
        uri: format!("agent-text:{}", source_id.0),
        title,
        published: None,
        retrieved_at: now_ts(),
        raw_sha256,
        text_sha256,
        extractor: "agent".to_string(),
        supersedes: None,
    };
    append_events(store, vec![source_event(source)])?;

    Ok(json!({
        "source_id": source_id.0,
        "origin": "agent_text",
        "can_be_evidence": false
    }))
}

fn parse_basis(s: Option<String>) -> Basis {
    match s.as_deref().map(str::to_ascii_lowercase).as_deref() {
        Some("inference") => Basis::Inference,
        Some("assumption") => Basis::Assumption,
        Some("hypothesis") => Basis::Hypothesis,
        _ => Basis::Reported,
    }
}

fn parse_modality(s: Option<String>) -> Modality {
    match s.as_deref().map(str::to_ascii_lowercase).as_deref() {
        Some("definition") => Modality::Definition,
        Some("opinion") => Modality::Opinion,
        Some("forecast") => Modality::Forecast,
        Some("unclear") => Modality::Unclear,
        _ => Modality::Asserted,
    }
}

fn tool_propose(store: &Store, args: &Value) -> Result<Value, String> {
    if arg_str(args, "kind").as_deref() == Some("link_attr") {
        let state = store.load_state().map_err(|e| e.to_string())?;
        let lid = onto_core::model::LinkId(arg_str(args, "link_id").ok_or("link_id is required")?);
        if !state.links.contains_key(&lid) {
            return Err(format!("unknown link: {}", lid.0));
        }
        let pol = match arg_str(args, "polarity").as_deref() {
            Some("promotes") => Some(onto_core::model::Polarity::Promotes),
            Some("inhibits") => Some(onto_core::model::Polarity::Inhibits),
            Some("unknown") | None => None,
            Some(other) => return Err(format!("invalid polarity: {other}")),
        };
        let ev = Event::LinkAttr(onto_core::model::LinkAttr {
            link: lid,
            polarity: pol,
            note: arg_str(args, "note"),
        });
        let proposal = ProposalId(format!("prop-{}", fresh_ulid()));
        append_events(
            store,
            vec![Event::Queued {
                proposal: proposal.clone(),
                reason: QueueReason::AgentProposed,
                event: Box::new(ev),
            }],
        )?;
        return Ok(json!({
            "queued": true,
            "kind": "link_attr",
            "proposal": proposal.0,
            "auto_accepted": false
        }));
    }
    let text = arg_str(args, "text").ok_or("text is required")?;
    let state = store.load_state().map_err(|e| e.to_string())?;

    let mut texts: BTreeMap<SourceId, String> = BTreeMap::new();
    let mut evidence: Vec<Evidence> = Vec::new();

    if let Some(source_id) = arg_str(args, "source_id") {
        let sid = SourceId(source_id);
        let source = state
            .sources
            .get(&sid)
            .ok_or_else(|| format!("unknown source: {}", sid.0))?;
        if !source.origin.can_be_evidence() {
            return Err("NotEvidence: agent-authored text cannot support statements".to_string());
        }
        let quote = arg_str(args, "quote").ok_or("quote is required when source_id is given")?;
        let src_text = store
            .source_text_by_id(&state, &sid)
            .map_err(|e| e.to_string())?
            .ok_or("source text unavailable")?;
        let spans = find_quote(&src_text, &quote);
        let span = *spans
            .first()
            .ok_or("QuoteMismatch: quote not found in source")?;
        let exact = src_text
            .get(span.start as usize..span.end as usize)
            .ok_or("bad span")?
            .to_string();
        evidence.push(Evidence {
            source: sid.clone(),
            span,
            quote: exact,
            stance: Stance::Supports,
        });
        texts.insert(sid, src_text);
    }

    let stmt = Statement {
        id: StatementId(format!("stmt-{}", fresh_ulid())),
        basis: parse_basis(arg_str(args, "basis")),
        modality: parse_modality(arg_str(args, "modality")),
        text,
        speaker: None,
        qualifiers: BTreeMap::new(),
        valid_from: None,
        valid_to: None,
        evidence,
        support_sets: Vec::new(),
    };

    match admit(&state, &texts, &mcp_actor(), Event::Statement(stmt)) {
        Admission::Reject(code) => Err(format!("rejected: {code:?}")),
        Admission::Accept(ev) | Admission::Queue(_, ev) => {
            let proposal = ProposalId(format!("prop-{}", fresh_ulid()));
            let queued = Event::Queued {
                proposal: proposal.clone(),
                reason: QueueReason::AgentProposed,
                event: Box::new(ev),
            };
            let scope = arg_str(args, "inquiry").map(InquiryId);
            if let Some(q) = &scope
                && !state.inquiries.contains_key(q)
            {
                return Err(format!("unknown inquiry {q}"));
            }
            let meta = onto_core::model::ProposalMeta {
                proposal: proposal.clone(),
                inquiry: scope,
                kind: onto_core::model::ProposalKind::Statement,
                bucket: Some("spark".into()),
                dedupe_key: format!(
                    "{:016x}",
                    onto_core::diverge::simhash(&arg_str(args, "text").unwrap_or_default())
                ),
                rationale: None,
                finding: None,
            };
            append_events(store, vec![queued, Event::ProposalMeta(meta)])?;
            Ok(json!({
                "queued": true,"tag":"Spark",
                "proposal": proposal.0,
                "auto_accepted": false
            }))
        }
    }
}

// ───────────────────────────── stdio loop ─────────────────────────────

/// Read newline-delimited JSON-RPC from stdin, writing compact one-line responses to stdout.
pub fn run_stdio(
    dir: &Path,
    allowed_local_root: Option<&Path>,
    toolset: &str,
) -> std::io::Result<()> {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(e) => {
                eprintln!("onto-mcp: stdin read error: {e}");
                break;
            }
        };
        let trimmed = line.trim_start_matches('\u{FEFF}').trim();
        if trimmed.is_empty() {
            continue;
        }
        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("onto-mcp: invalid JSON: {e}");
                let err = json!({
                    "jsonrpc": "2.0",
                    "id": null,
                    "error": {"code": -32700, "message": "parse error"}
                });
                writeln!(out, "{err}")?;
                out.flush()?;
                continue;
            }
        };
        if let Some(resp) = handle(dir, allowed_local_root, &req, toolset) {
            writeln!(out, "{resp}")?;
            out.flush()?;
        }
    }
    Ok(())
}

// ───────────────────────────── Tests ─────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tmp_store() -> Store {
        let dir = std::env::temp_dir().join(format!("onto-mcp-test-{}", fresh_ulid()));
        fs::create_dir_all(&dir).expect("create temp dir");
        Store::open(&dir).expect("open store")
    }

    fn call(store: &Store, method: &str, params: Value) -> Value {
        let req = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
        handle_request(store, &req).expect("response for request with id")
    }

    fn call_tool(store: &Store, name: &str, args: Value) -> Value {
        call(
            store,
            "tools/call",
            json!({"name": name, "arguments": args}),
        )
    }

    fn tool_text(resp: &Value) -> String {
        resp["result"]["content"][0]["text"]
            .as_str()
            .expect("tool text")
            .to_string()
    }

    fn tool_is_error(resp: &Value) -> bool {
        resp["result"]["isError"].as_bool().unwrap_or(false)
    }

    fn source_text(store: &Store, source_id: &str) -> String {
        let state = store.load_state().expect("state");
        let src = state
            .sources
            .get(&SourceId(source_id.to_string()))
            .expect("source exists");
        store
            .read_source_text(&src.text_sha256)
            .expect("read source text")
    }

    #[test]
    fn initialize_and_discover_both_return_card() {
        let store = tmp_store();
        for method in ["initialize", "server/discover"] {
            let resp = call(&store, method, json!({}));
            let result = &resp["result"];
            assert_eq!(result["serverInfo"]["name"], "onto-cli");
            assert!(result["capabilities"].is_object());
            let tools = result["tools"].as_array().expect("tools array");
            assert_eq!(tools.len(), 7);
        }
    }

    #[test]
    fn ping_returns_empty_object() {
        let store = tmp_store();
        let resp = call(&store, "ping", json!({}));
        assert_eq!(resp["result"], json!({}));
    }

    #[test]
    fn notifications_without_id_return_none() {
        let store = tmp_store();
        let req = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
        assert!(handle_request(&store, &req).is_none());
    }

    #[test]
    fn agent_text_cannot_support_proposal() {
        let store = tmp_store();
        let add = call_tool(
            &store,
            "onto_add_text",
            json!({"title": "agent note", "text": "The sky is blue. Water boils."}),
        );
        assert!(!tool_is_error(&add));
        let added: Value = serde_json::from_str(&tool_text(&add)).expect("json");
        assert_eq!(added["can_be_evidence"], json!(false));
        let source_id = added["source_id"].as_str().expect("source id").to_string();

        let quote = source_text(&store, &source_id);
        let propose = call_tool(
            &store,
            "onto_propose",
            json!({"text": "The sky is blue.", "source_id": source_id, "quote": quote}),
        );
        assert!(tool_is_error(&propose), "agent text must be rejected");
    }

    #[test]
    fn file_source_proposal_is_queued_not_accepted() {
        let store = tmp_store();
        let file_dir = std::env::temp_dir().join(format!("onto-mcp-dir-{}", fresh_ulid()));
        fs::create_dir_all(&file_dir).expect("mkdir");
        let file_path = file_dir.join("src.txt");
        fs::write(&file_path, "Alpha beta gamma. Delta epsilon.").expect("write source file");

        let refused = call_tool(
            &store,
            "onto_add_source",
            json!({"uri": file_path.to_string_lossy()}),
        );
        assert!(
            tool_is_error(&refused),
            "default MCP must refuse local paths"
        );

        let add = handle_request_with_policy(
            &store,
            Some(&file_dir),
            &json!({
                "jsonrpc": "2.0",
                "id": 10,
                "method": "tools/call",
                "params": {"name": "onto_add_source", "arguments": {"uri": file_path.to_string_lossy()}}
            }),
        )
        .expect("response");
        assert!(!tool_is_error(&add));
        let added: Value = serde_json::from_str(&tool_text(&add)).expect("json");
        let source_id = added["source_id"].as_str().expect("source id").to_string();

        let quote = source_text(&store, &source_id);
        let propose = call_tool(
            &store,
            "onto_propose",
            json!({
                "text": "Alpha beta gamma.",
                "source_id": source_id,
                "quote": quote
            }),
        );
        assert!(
            !tool_is_error(&propose),
            "valid file-backed proposal must queue"
        );

        let state = store.load_state().expect("state");
        assert!(
            state.statements.is_empty(),
            "proposal must not enter statements"
        );
        assert_eq!(state.pending_queue.len(), 1);

        let inbox = call_tool(&store, "onto_inbox", json!({}));
        let items: Value = serde_json::from_str(&tool_text(&inbox)).expect("json");
        assert_eq!(items.as_array().expect("array").len(), 1);

        let _ = fs::remove_dir_all(&file_dir);
    }

    #[test]
    fn verify_returns_six_axis_report() {
        let store = tmp_store();
        let resp = call_tool(&store, "onto_verify", json!({}));
        assert!(!tool_is_error(&resp));
        let report: Value = serde_json::from_str(&tool_text(&resp)).expect("json");
        for axis in [
            "provenance",
            "diversity",
            "temporal",
            "uncertainty",
            "contestation",
            "calibration",
        ] {
            assert!(report.get(axis).is_some(), "missing axis {axis}");
        }
        assert!(report.get("issues").is_some());
    }
}
