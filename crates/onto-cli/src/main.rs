//! `onto` — command line interface for open-onto (onto-cli).
#![forbid(unsafe_code)]

mod commands;
mod conserve;
mod export_html;
mod g3;
mod mcp;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use clap::{Parser, Subcommand};

use onto_core::model::*;
use onto_core::ports::{Fetch, PortError, Search};
use onto_core::store::{Store, StoreError};
use onto_core::text;
use onto_core::{score, state, verify, wiki};
use onto_ingest::{WebFetcher, WikipediaSearch, read_local_file};

use serde_json::Value;

const EXIT_OK: i32 = 0;
const EXIT_USAGE: i32 = 2;
const EXIT_NOT_FOUND: i32 = 3;
const EXIT_NET: i32 = 4;
const EXIT_VERIFY: i32 = 5;
const EXIT_IO: i32 = 6;

fn now_ts() -> Ts {
    Ts(chrono::Utc::now().timestamp_millis())
}

fn new_id(prefix: &str) -> String {
    format!("{prefix}_{}", ulid::Ulid::new())
}

fn die(code: i32, msg: &str) -> ! {
    eprintln!("error: {msg}");
    std::process::exit(code)
}

fn store_or_die(dir: &Path) -> Store {
    match Store::open(dir) {
        Ok(s) => s,
        Err(e) => die(EXIT_IO, &format!("storage: {e}")),
    }
}

fn reader_or_die(dir: &Path) -> Store {
    Store::open_existing_readonly(dir).unwrap_or_else(|e| die(EXIT_IO, &e.to_string()))
}

fn state_or_die(store: &Store) -> State {
    match store.load_state() {
        Ok(s) => s,
        Err(e) => die(EXIT_IO, &format!("storage: {e}")),
    }
}

fn append_batch(store: &Store, actor: Actor, events: Vec<Event>) -> State {
    if events.is_empty() {
        return state_or_die(store);
    }
    let batch = Batch {
        v: LEDGER_VERSION,
        id: BatchId(new_id("b")),
        at: now_ts(),
        actor,
        events,
    };
    match store.append_batch(&batch) {
        Ok(s) => s,
        Err(e) => die(EXIT_IO, &format!("storage: {e}")),
    }
}

fn print_json(v: &impl serde::Serialize, json: bool) -> bool {
    if json {
        match serde_json::to_string_pretty(v) {
            Ok(s) => println!("{s}"),
            Err(e) => die(EXIT_IO, &format!("json: {e}")),
        }
        true
    } else {
        false
    }
}

// ───────────────────────── CLI ─────────────────────────

#[derive(Parser)]
#[command(name = "onto", version, about = "open-onto evidence ledger CLI")]
struct Cli {
    /// Data directory (env ONTO_DIR)
    #[arg(long)]
    dir: Option<PathBuf>,
    /// Lens directory (env ONTO_LENSES)
    #[arg(long)]
    lenses: Option<PathBuf>,
    /// Machine-readable JSON output for every command
    #[arg(long, global = true)]
    json: bool,
    #[arg(long, global = true)]
    timing: bool,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum LawCmd {
    Little {
        #[arg(long)]
        lambda: f64,
        #[arg(long)]
        latency: f64,
    },
    Usl {
        #[arg(long)]
        lambda1: f64,
        #[arg(long)]
        alpha: f64,
        #[arg(long)]
        beta: f64,
        #[arg(long)]
        n: f64,
    },
    Fanout {
        #[arg(long)]
        p: f64,
        #[arg(long)]
        n: u32,
    },
}

#[derive(Subcommand)]
enum SimAction {
    Check {
        #[arg(allow_hyphen_values = true)]
        expr: String,
        #[arg(long, allow_hyphen_values = true)]
        against: Option<String>,
    },
    Propagate {
        entity: String,
        #[arg(long,default_value="up",value_parser=["up","down"])]
        dir: String,
    },
    Law {
        #[command(subcommand)]
        law: LawCmd,
    },
    Manifold {
        inquiry: String,
        /// Axis spec: option_id:criterion_id=lo..hi
        #[arg(long, allow_hyphen_values = true)]
        x: String,
        /// Axis spec: option_id:criterion_id=lo..hi
        #[arg(long, allow_hyphen_values = true)]
        y: String,
        #[arg(long, default_value_t = 21)]
        grid: usize,
    },
    Tornado {
        inquiry: String,
    },
    Signposts {
        inquiry: String,
    },
}

#[derive(Subcommand)]
enum TwinsAction {
    /// Write a manifest of passages and one-token twins with known answers.
    Generate {
        /// A .txt/.md/.csv/.tsv file, or a folder of them.
        path: PathBuf,
        /// Twins per passage.
        #[arg(long, default_value_t = 12)]
        max: usize,
    },
    /// Score models by how their replies to twins differ from their own original replies.
    Eval {
        manifest: PathBuf,
        /// JSON lines: {"window_id":…,"model":…,"reply":…}
        originals: PathBuf,
        /// JSON lines: {"twin_id":…,"model":…,"reply":…}
        twins: PathBuf,
    },
}

#[derive(clap::Args, Default)]
struct Intervention {
    #[arg(long="do",value_name="VAR=VALUE",conflicts_with_all=["shift","regime"])]
    set: Option<String>,
    #[arg(long, value_name = "VAR=DELTA", conflicts_with = "regime")]
    shift: Option<String>,
    #[arg(long, value_name = "GUARD=on|off")]
    regime: Option<String>,
}

#[derive(Subcommand)]
enum WorldCmd {
    /// Check the base, influential sources, structural surprise and witnessed topology.
    Check {
        #[arg(long)]
        inquiry: Option<String>,
        #[arg(long)]
        no_jepa: bool,
    },
    /// Apply one intervention after the base evaluation.
    Run {
        #[arg(long)]
        inquiry: Option<String>,
        #[command(flatten)]
        intervention: Intervention,
    },
    /// Print a portable certificate to stdout. No files are written or executed.
    Export {
        #[arg(long)]
        inquiry: Option<String>,
        #[arg(long,default_value="json",value_parser=["json","rust"])]
        format: String,
        #[command(flatten)]
        intervention: Intervention,
    },
    /// Replay a JSON certificate against this committed ledger. Optional intervention pins the query.
    Verify {
        #[arg(long)]
        inquiry: Option<String>,
        #[arg(long, required = true)]
        stdin: bool,
        #[command(flatten)]
        intervention: Intervention,
    },
    /// Solve the compiled world through checked v5.2 exact-rational proof kernels (DM, Farkas, MUS, Sheaf H1, Tropical).
    Solve {
        #[arg(long)]
        inquiry: Option<String>,
    },
}
#[derive(Subcommand)]
enum Cmd {
    /// Compile, execute and independently replay a read-only world.
    World {
        #[command(subcommand)]
        command: WorldCmd,
    },
    /// Inspect exact structural surprise and optional exploratory ranking hints.
    Predict {
        #[arg(long)]
        inquiry: Option<String>,
        #[arg(long)]
        no_jepa: bool,
    },
    /// Propose number-blind choices or audit and replay a response file in memory.
    Align {
        #[arg(long)]
        inquiry: Option<String>,
        /// Emit the offline task manifest (blind inputs only; omit decoy keys by default).
        #[arg(long, conflicts_with = "apply")]
        propose: bool,
        /// Include separate decoy audit keys alongside --propose (never send to proposers).
        #[arg(long, requires = "propose")]
        audit_keys: bool,
        /// JSON array of task_id, masked_input_sha256, candidate_id (or null), proposer.
        #[arg(long, value_name = "FILE")]
        apply: Option<PathBuf>,
        #[arg(long, default_value_t = onto_core::align::DEFAULT_ALPHA)]
        alpha: f64,
    },
    /// Account for every number: census, field attribution, decoys, omissions, gauge cycles, holes.
    Conserve {
        #[arg(long)]
        inquiry: Option<String>,
        /// Only conflicts and findings, without counts or notes. Use this in prompts.
        #[arg(long)]
        brief: bool,
    },
    /// Planted one-token changes that measure whether a model reads or repeats. Never writes the ledger.
    Twins {
        #[command(subcommand)]
        action: TwinsAction,
    },
    /// Compile the passages and complete disputes an answer to QUERY has to address.
    Pack {
        query: String,
        /// Estimated tokens. At least half stays reserved for retrieval.
        #[arg(long, default_value_t = 4000)]
        budget: usize,
        #[arg(long)]
        inquiry: Option<String>,
        /// Add optional questions after the ordinary evidence packet.
        #[arg(long)]
        expand: bool,
        /// Omit signals already covered by this draft.
        #[arg(long, value_name = "DRAFT.md", requires = "expand")]
        complement: Option<PathBuf>,
    },
    /// Show up to five optional evidence questions for QUERY.
    Frontier {
        query: String,
        #[arg(long, default_value_t = 4000)]
        budget: usize,
        #[arg(long)]
        inquiry: Option<String>,
        #[arg(long, value_name = "DRAFT.md")]
        complement: Option<PathBuf>,
    },
    /// One-page decision-preserving satellite view of worlds, next check, origins, gates and blind spots.
    Vantage {
        /// Optional focus query.
        #[arg(default_value = "")]
        query: String,
        #[arg(long)]
        inquiry: Option<String>,
        /// Decision threshold, e.g. --threshold "closing_inventory >= 300 MWh". Repeat for more.
        #[arg(long = "threshold", allow_hyphen_values = true)]
        thresholds: Vec<String>,
        /// Audit numeric claims and omit evidence already covered by this draft.
        #[arg(long, value_name = "DRAFT.md")]
        complement: Option<PathBuf>,
        /// Maximum estimated tokens (capped at 600).
        #[arg(long, default_value_t = 600)]
        budget: usize,
    },
    /// Deal disjoint format-equalized plain-prose raw-quote hands for unbiased idea generation.
    Deal {
        #[arg(long)]
        inquiry: Option<String>,
        /// Number of disjoint hands to deal.
        #[arg(long, default_value_t = 4)]
        hands: usize,
        /// Target cards per hand.
        #[arg(long, default_value_t = 6)]
        per_hand: usize,
        /// Deterministic content-hash seed.
        #[arg(long, default_value = "default")]
        seed: String,
        /// Write full provenance audit key JSON here (must be outside the vault directory).
        #[arg(long, value_name = "FILE")]
        key_file: Option<PathBuf>,
        /// Preserve raw quote markdown/table formatting instead of flattening to plain prose.
        #[arg(long)]
        no_equalize: bool,
        /// Append at most one counterfactual supported by this hand.
        #[arg(long)]
        include_derived: bool,
        #[arg(long)]
        no_jepa: bool,
    },
    /// Check the mandatory tensions in a pack (exit 5 if unresolved).
    Discharge {
        draft: PathBuf,
        /// Output of `onto pack --json`.
        #[arg(long)]
        pack: PathBuf,
    },
    Init {
        path: Option<PathBuf>,
    },
    #[command(alias = "bridges", alias = "bisociate")]
    Motif {
        #[arg(long)]
        inquiry: Option<String>,
    },
    Horizon {
        #[arg(long)]
        inquiry: Option<String>,
    },
    Discover {
        #[arg(long)]
        inquiry: Option<String>,
    },
    Zoom {
        #[arg(default_value = "")]
        query: String,
        #[arg(long)]
        inquiry: Option<String>,
        #[arg(long)]
        ppr: bool,
    },
    #[command(alias = "diverge", alias = "propose")]
    Refract {
        inquiry: String,
        #[arg(
            long,
            value_delimiter = ',',
            default_value = "inversion,analogy,scale,mechanism,stakeholder"
        )]
        axes: Vec<String>,
    },
    Harden {
        proposal: String,
    },
    Merge {
        a: String,
        b: String,
        #[arg(long, default_value = "human")]
        basis: String,
    },
    Challenge {
        a: String,
        b: String,
        #[arg(long, default_value = "manual challenge")]
        reason: String,
    },
    Supersede {
        old: String,
        new: Option<String>,
        #[arg(long)]
        reason: String,
        #[arg(long, allow_hyphen_values = true)]
        effective: Option<String>,
        #[arg(long)]
        withdraw: bool,
    },
    Forecast {
        target: String,
        #[arg(long)]
        p: f64,
        #[arg(long)]
        horizon: String,
        #[arg(long)]
        falsify_if: String,
        #[arg(long, default_value="human", value_parser=["human","agent","engine"])]
        by: String,
        #[arg(long)]
        item: bool,
    },
    /// Audit the expectation ledger. With SPEC and --p, register a testable expectation.
    Expect {
        #[arg(requires="p",conflicts_with_all=["inquiry","thresholds"])]
        spec: Option<String>,
        #[arg(long)]
        inquiry: Option<String>,
        #[arg(long = "threshold", allow_hyphen_values = true)]
        thresholds: Vec<String>,
        #[arg(long, requires = "spec")]
        kind: Option<String>,
        #[arg(long, requires = "spec")]
        p: Option<f64>,
        #[arg(long, requires = "spec")]
        horizon: Option<String>,
        #[arg(long, requires = "spec")]
        finding: Option<String>,
        #[arg(long, value_delimiter = ',', requires = "spec")]
        source_cluster: Vec<String>,
    },
    Resolve {
        expect_id: String,
        #[arg(long, action=clap::ArgAction::Set)]
        outcome: bool,
        #[arg(long, default_value = "")]
        note: String,
    },
    /// Display recorded episodes, pending expectations and independent candidates.
    Episodes,
    Ack {
        finding_id: String,
        #[arg(long, value_parser=["useful","dismissed","investigated","seen","pursued"])]
        status: String,
        #[arg(long, default_value = "")]
        note: String,
    },
    Counter {
        statement: String,
        #[arg(long)]
        query: String,
        #[arg(long, default_value = "en")]
        lang: String,
    },
    Causal,
    Calibration,
    /// Inspect competing explanations, sources, open variables and hypotheses.
    View {
        query: String,
        #[arg(long)]
        inquiry: Option<String>,
        #[arg(long,default_value="expert",value_parser=["expert","rail","cuboid"])]
        profile: String,
        #[arg(long,default_value="default",value_parser=["default","scqa"])]
        format: String,
        #[arg(long)]
        ppr: bool,
        /// Persist this interaction as an Episode. Omitted for read-only use.
        #[arg(long)]
        record: bool,
    },
    /// Deterministic audit on a local folder (zero API key) or an existing vault.
    Audit {
        path: Option<PathBuf>,
        #[arg(long)]
        inquiry: Option<String>,
        #[arg(long)]
        html: Option<PathBuf>,
        #[arg(long)]
        public: bool,
        #[arg(long)]
        force: bool,
    },
    /// Post-draft verification gate (checks figures, unmarked estimates, arithmetic, net_of & surrogate leaps).
    AuditDraft {
        file: PathBuf,
        #[arg(long)]
        query: String,
        #[arg(long)]
        inquiry: Option<String>,
    },
    /// Attach or update signed polarity on an existing causal link.
    LinkAttr {
        link_id: String,
        #[arg(long, value_parser=["promotes","inhibits","unknown"])]
        polarity: String,
        #[arg(long)]
        note: Option<String>,
    },
    /// Export standalone offline single-file HTML workbench.
    Export {
        #[arg(long)]
        html: PathBuf,
        #[arg(long)]
        inquiry: Option<String>,
        #[arg(long)]
        public: bool,
        #[arg(long)]
        obsidian_vault: Option<String>,
        #[arg(long)]
        force: bool,
    },
    /// Generate built-in zero-key synthetic teaching workbench demonstrating 4 concrete catches.
    Demo {
        #[arg(long)]
        open: bool,
        #[arg(long)]
        html: Option<PathBuf>,
        #[arg(long)]
        force: bool,
    },
    /// Compare a freely written draft with the ledger, without grading prose.
    Compare {
        query: String,
        #[arg(
            long,
            required_unless_present = "answer_file",
            conflicts_with = "answer_file"
        )]
        answer: Option<String>,
        #[arg(long)]
        answer_file: Option<PathBuf>,
        #[arg(long)]
        inquiry: Option<String>,
    },
    Drill {
        query_or_crux_id: String,
        #[arg(long,default_value="pin",value_parser=["pin","specify","locate","check","challenge","return"])]
        step: String,
        #[arg(long)]
        inquiry: Option<String>,
    },
    Branches {
        #[arg(default_value = "")]
        query: String,
        #[arg(long)]
        inquiry: Option<String>,
    },
    Crux {
        #[arg(long)]
        inquiry: Option<String>,
    },
    Sim {
        #[command(subcommand)]
        action: SimAction,
    },
    Brief {
        inquiry: String,
    },
    Scenario {
        name: String,
    },
    Ask {
        question: String,
        #[arg(long)]
        lens: Option<String>,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        search: bool,
        #[arg(long, default_value = "en")]
        lang: String,
    },
    Add {
        target: String,
        #[arg(long)]
        text: Option<PathBuf>,
        #[arg(long, allow_hyphen_values = true)]
        published: Option<String>,
        #[arg(long)]
        quiet: bool,
        #[arg(long)]
        inquiry: Option<String>,
        #[arg(long)]
        extract: bool,
        #[arg(long)]
        title: Option<String>,
    },
    Note {
        text: String,
        #[arg(long, allow_hyphen_values = true)]
        published: Option<String>,
        #[arg(long)]
        inquiry: Option<String>,
        #[arg(long, default_value = "reported")]
        basis: String,
        #[arg(long, default_value = "asserted")]
        modality: String,
        #[arg(long)]
        speaker: Option<String>,
    },
    Item {
        inquiry_id: String,
        slot: String,
        text: String,
        #[arg(long)]
        parent: Option<String>,
        #[arg(long)]
        state: Option<String>,
    },
    Criterion {
        inquiry_id: String,
        item_id: String,
        #[arg(long, default_value_t = 1.0)]
        weight: f64,
        #[arg(long, default_value = "higher")]
        dir: String,
        #[arg(long)]
        limit: Option<f64>,
        #[arg(long)]
        unit: Option<String>,
    },
    Cell {
        option_id: String,
        criterion_id: String,
        value: String,
    },
    Search {
        query: String,
        #[arg(long, default_value_t = 10)]
        limit: usize,
        #[arg(long)]
        no_neighbors: bool,
        #[arg(long)]
        ppr: bool,
        #[arg(long)]
        ho: bool,
    },
    Show {
        id: String,
    },
    Inbox {
        #[command(subcommand)]
        action: Option<InboxAction>,
    },
    Sync,
    Whatif {
        inquiry_id: Option<String>,
        #[arg(long)]
        scenario: Option<String>,
        #[arg(long = "set")]
        set: Vec<String>,
        #[arg(long = "weight")]
        weight: Vec<String>,
    },
    Verify {
        #[arg(long)]
        lens_strict: bool,
        #[arg(long)]
        reverify: bool,
        #[arg(long)]
        inquiry: Option<String>,
    },
    Verdict {
        target_id: String,
        #[arg(long)]
        item: bool,
        #[arg(long)]
        outcome: String,
        #[arg(long)]
        prediction: Option<String>,
        #[arg(long, default_value = "")]
        note: String,
    },
    /// Record an independent entailment check (entails | partial | not_entailed) on a statement
    Check {
        statement_id: Option<String>,
        #[arg(long)]
        auto: bool,
        #[arg(long)]
        inquiry: Option<String>,
        #[arg(long, default_value_t = 10)]
        limit: usize,
        #[arg(long)]
        outcome: Option<String>,
    },
    /// Retract a statement with a recorded reason
    Retract {
        statement_id: String,
        #[arg(long)]
        reason: String,
    },
    /// Attach an AND-premise support set to a statement (for causal/inference chains)
    Support {
        statement_id: String,
        #[arg(long = "premise", required = true)]
        premises: Vec<String>,
    },
    Doctor {
        #[arg(long)]
        fill: bool,
    },
    Mcp {
        #[arg(long,value_parser=["default","core","v1","g3"],default_value="core")]
        toolset: String,
        /// Optional operator-authorized directory for local file ingestion over MCP (disabled by default)
        #[arg(long)]
        allow_dir: Option<PathBuf>,
    },
}

#[derive(Subcommand)]
enum InboxAction {
    Accept { proposal_id: String },
    Reject { proposal_id: String },
}

fn main() {
    let code = std::thread::Builder::new()
        .name("onto-main".into())
        .stack_size(8 * 1024 * 1024)
        .spawn(real_main)
        .map_or_else(
            |_| real_main(),
            |h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)),
        );
    std::process::exit(code);
}

fn real_main() -> i32 {
    let started = std::time::Instant::now();
    let cli = Cli::parse();
    let dir = cli
        .dir
        .or_else(|| std::env::var_os("ONTO_DIR").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from(".onto-data"));
    let lenses = cli
        .lenses
        .or_else(|| std::env::var_os("ONTO_LENSES").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("lenses"));
    let code = run(&dir, &lenses, cli.json, cli.cmd, cli.timing);
    if cli.timing {
        eprintln!("total_ms={:.3}", started.elapsed().as_secs_f64() * 1000.);
    }
    code
}

fn run(dir: &Path, lenses: &Path, json: bool, cmd: Cmd, timing: bool) -> i32 {
    match cmd {
        Cmd::Init { path } => cmd_init(path.as_deref().unwrap_or(dir), json),
        Cmd::Ask {
            question,
            lens,
            title,
            search,
            lang,
        } => cmd_ask(
            dir,
            lenses,
            json,
            &question,
            &lens.unwrap_or_else(|| commands::default_lens(dir)),
            title,
            search,
            &lang,
        ),
        Cmd::Add {
            target,
            text,
            published,
            quiet,
            inquiry,
            extract,
            title,
        } => cmd_add(
            dir, json, &target, inquiry, extract, title, text, published, quiet,
        ),
        Cmd::Note {
            text,
            published,
            inquiry,
            basis,
            modality,
            speaker,
        } => cmd_note(
            dir, json, &text, inquiry, &basis, &modality, speaker, published,
        ),
        Cmd::Item {
            inquiry_id,
            slot,
            text,
            parent,
            state,
        } => cmd_item(dir, json, &inquiry_id, &slot, &text, parent, state),
        Cmd::Criterion {
            inquiry_id,
            item_id,
            weight,
            dir: d,
            limit,
            unit,
        } => cmd_criterion(dir, json, &inquiry_id, &item_id, weight, &d, limit, unit),
        Cmd::Cell {
            option_id,
            criterion_id,
            value,
        } => cmd_cell(dir, json, &option_id, &criterion_id, &value),
        Cmd::Search {
            query,
            limit,
            no_neighbors,
            ppr,
            ho,
        } => cmd_search(dir, json, &query, limit, !no_neighbors, ppr, ho),
        Cmd::Show { id } => cmd_show(dir, json, &id),
        Cmd::Inbox { action } => cmd_inbox(dir, json, action),
        Cmd::Sync => cmd_sync(dir, json),
        Cmd::Whatif {
            inquiry_id,
            scenario,
            set,
            weight,
        } => {
            if let Some(name) = scenario {
                commands::run(dir, Cmd::Scenario { name })
            } else if let Some(id) = inquiry_id {
                cmd_whatif(dir, json, &id, &set, &weight)
            } else {
                die(EXIT_USAGE, "whatif requires an inquiry or --scenario")
            }
        }
        Cmd::Verify {
            inquiry,
            lens_strict,
            reverify,
        } => cmd_verify(dir, json, inquiry, lens_strict, reverify),
        Cmd::Verdict {
            target_id,
            item,
            outcome,
            prediction,
            note,
        } => cmd_verdict(dir, json, &target_id, item, &outcome, prediction, &note),
        Cmd::Check {
            statement_id: Some(id),
            outcome: Some(outcome),
            auto: false,
            ..
        } => cmd_check(dir, json, &id, &outcome),
        Cmd::Retract {
            statement_id,
            reason,
        } => cmd_retract(dir, json, &statement_id, &reason),
        Cmd::Support {
            statement_id,
            premises,
        } => cmd_support(dir, json, &statement_id, &premises),
        Cmd::Doctor { fill } => cmd_doctor(dir, json, fill),
        Cmd::Mcp { allow_dir, toolset } => {
            match mcp::run_stdio(dir, allow_dir.as_deref(), &toolset) {
                Ok(()) => EXIT_OK,
                Err(e) => {
                    eprintln!("error: mcp: {e}");
                    EXIT_IO
                }
            }
        }
        reading @ (Cmd::View { .. }
        | Cmd::Compare { .. }
        | Cmd::AuditDraft { .. }
        | Cmd::Drill { .. }
        | Cmd::Branches { .. }) => g3::run(dir, json, reading),
        accounting @ (Cmd::World { .. }
        | Cmd::Predict { .. }
        | Cmd::Conserve { .. }
        | Cmd::Align { .. }
        | Cmd::Expect { spec: None, .. }
        | Cmd::Twins { .. }
        | Cmd::Pack { .. }
        | Cmd::Frontier { .. }
        | Cmd::Vantage { .. }
        | Cmd::Deal { .. }
        | Cmd::Discharge { .. }) => conserve::run(dir, json, accounting, timing),
        other => commands::run(dir, other),
    }
}

// ───────────────────────── init ─────────────────────────

const ONTO_TOML: &str = include_str!("../../../onto.toml.example");

const AGENTS_MD: &str = r#"# Agent Rules for this open-onto workspace

- Talk to the ledger through `onto mcp` (stdio MCP server), never by editing `ledger/` directly.
- Agent-authored text is stored with `Origin::AgentText` and is **never** independent evidence.
- Any proposal that conflicts with existing statements, or is agent-authored, is queued to the
  inbox instead of being admitted. A human must run `onto inbox accept <proposal_id>`.
- Verbatim quotes and byte spans are produced by Rust from sentence indices; never author spans.
- Derived values (standing, knowable_at, equivalence classes) are computed, never stored.
"#;

const CLAUDE_MD: &str = r#"# CLAUDE.md

Use `onto mcp` for all reads and writes against this workspace.

Key invariants:
1. Agent text is never evidence (`Origin::AgentText::can_be_evidence() == false`).
2. Proposals queue to the inbox (`onto inbox`) and require explicit human acceptance.
3. Quotes/spans are sliced by Rust from selected sentence indices.
"#;

fn cmd_init(dir: &Path, json: bool) -> i32 {
    let store = store_or_die(dir);
    let mut created = Vec::new();
    for (name, content) in [
        ("onto.toml", ONTO_TOML),
        ("AGENTS.md", AGENTS_MD),
        ("CLAUDE.md", CLAUDE_MD),
    ] {
        let path = store.root.join(name);
        if !path.exists() {
            if let Err(e) = std::fs::write(&path, content) {
                die(EXIT_IO, &format!("write {}: {e}", path.display()));
            }
            created.push(name.to_string());
        }
    }
    if json {
        print_json(
            &serde_json::json!({ "root": store.root, "created": created }),
            true,
        );
    } else {
        println!("workspace ready at {}", store.root.display());
        for c in &created {
            println!("  created {c}");
        }
    }
    EXIT_OK
}

// ───────────────────────── ask ─────────────────────────

#[allow(clippy::too_many_arguments)]
fn cmd_ask(
    dir: &Path,
    lenses: &Path,
    json: bool,
    question: &str,
    lens_name: &str,
    title: Option<String>,
    search: bool,
    lang: &str,
) -> i32 {
    let lens = match Lens::load_from_dir(Some(lenses), lens_name) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("error: {e}");
            return EXIT_USAGE;
        }
    };
    let store = store_or_die(dir);
    let title = title.unwrap_or_else(|| question.chars().take(80).collect());
    let iid = InquiryId(new_id("inq"));
    let mut events = vec![Event::InquiryOpen(InquiryOpen {
        id: iid.clone(),
        title: title.clone(),
        question: question.to_string(),
        lens: lens.name.clone(),
    })];
    events.push(Event::LensSnapshot {
        inquiry: iid.clone(),
        lens: lens.clone(),
    });
    let mut hits_out: Vec<Value> = Vec::new();
    if search {
        let provider = WikipediaSearch::new(commands::http(dir));
        match provider.search(question, lang, 5) {
            Ok(hits) => {
                hits_out = hits
                    .iter()
                    .map(|h| serde_json::json!({ "uri": h.uri, "title": h.title, "snippet": h.snippet }))
                    .collect();
                events.push(Event::Search(SearchRun {
                    inquiry: Some(iid.clone()),
                    item: None,
                    provider: provider.name().to_string(),
                    query: question.to_string(),
                    lang: lang.to_string(),
                    hits: hits.len() as u32,
                    relevant: None,
                    error: None,
                }));
            }
            Err(e) => {
                events.push(Event::Search(SearchRun {
                    inquiry: Some(iid.clone()),
                    item: None,
                    provider: provider.name().to_string(),
                    query: question.to_string(),
                    lang: lang.to_string(),
                    hits: 0,
                    relevant: None,
                    error: Some(e.to_string()),
                }));
                eprintln!("warning: search failed: {e}");
            }
        }
    }
    let state = append_batch(&store, Actor::Human, events);
    let page = write_inquiry_page(dir, &state, &iid, &title);

    if print_json(
        &serde_json::json!({
            "inquiry": iid,
            "title": title,
            "lens": lens.name,
            "page": page,
            "search_hits": hits_out,
        }),
        json,
    ) {
        return EXIT_OK;
    }
    println!("inquiry {} ({})", iid, lens.title);
    for h in &hits_out {
        println!(
            "  hit: {} — {}",
            h["title"].as_str().unwrap_or(""),
            h["uri"].as_str().unwrap_or("")
        );
    }
    if let Some(p) = page {
        println!("page: {}", p.display());
    }
    EXIT_OK
}

fn inquiry_page_filename(iid: &InquiryId, title: &str) -> String {
    wiki::safe_filename(&format!("{title}_{}", iid.as_str()))
}

fn write_inquiry_page(dir: &Path, state: &State, iid: &InquiryId, title: &str) -> Option<PathBuf> {
    if !state.inquiries.contains_key(iid) {
        return None;
    }
    let wiki_dir = dir.join("wiki");
    if let Err(e) = std::fs::create_dir_all(&wiki_dir) {
        eprintln!("warning: mkdir wiki: {e}");
        return None;
    }
    let path = wiki_dir.join(inquiry_page_filename(iid, title));
    let disk = if path.exists() {
        let raw = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => {
                eprintln!(
                    "warning: refusing to overwrite unreadable page {}: {e}",
                    path.display()
                );
                return None;
            }
        };
        match wiki::read_page(&raw) {
            Ok(p) => Some(p),
            Err(e) => {
                eprintln!(
                    "warning: refusing to overwrite page with broken markers/fences {}: {e}",
                    path.display()
                );
                return None;
            }
        }
    } else {
        None
    };
    let rendered = match wiki::render_inquiry(state, iid, disk.as_ref()) {
        Ok((content, _)) => content,
        Err(e) => {
            eprintln!("warning: render failed: {e}");
            return None;
        }
    };
    if let Err(e) = wiki::write_atomic_windows_safe(&path, &rendered) {
        eprintln!("warning: write page: {e}");
        return None;
    }
    Some(path)
}

// ───────────────────────── add ─────────────────────────

#[allow(clippy::too_many_arguments)]
fn cmd_add(
    dir: &Path,
    json: bool,
    target: &str,
    inquiry: Option<String>,
    extract: bool,
    title: Option<String>,
    sidecar: Option<PathBuf>,
    published: Option<String>,
    quiet: bool,
) -> i32 {
    let published = commands::date(published);
    let store = store_or_die(dir);
    let cfg = commands::http(dir);
    let fetched = if let Some(p) = sidecar {
        onto_ingest::with_sidecar(Path::new(target), &p, cfg.max_bytes)
    } else if target.starts_with("http://") || target.starts_with("https://") {
        WebFetcher::new(cfg.clone()).fetch(target)
    } else {
        read_local_file(Path::new(target), cfg.max_bytes)
    };
    let fetched = match fetched {
        Ok(f) => f,
        Err(e @ (PortError::Network(_) | PortError::Budget)) => {
            eprintln!("error: {e}");
            return EXIT_NET;
        }
        Err(e) => {
            eprintln!("error: {e}");
            return EXIT_IO;
        }
    };
    let is_web = target.starts_with("http://") || target.starts_with("https://");
    let origin = if is_web { Origin::Web } else { Origin::File };
    let norm = text::normalize(&fetched.extracted_text);
    let (raw_sha, text_sha) = match store.write_raw(&fetched.bytes, &norm) {
        Ok(v) => v,
        Err(e) => die(EXIT_IO, &format!("storage: {e}")),
    };
    let sid = SourceId(new_id("src"));
    let source = Source {
        id: sid.clone(),
        origin,
        uri: fetched.final_uri.clone(),
        title: title.unwrap_or_else(|| fetched.title.clone().unwrap_or_else(|| target.to_string())),
        published: published.or_else(|| {
            onto_ingest::published_hint(&fetched.bytes, &fetched.media_type).map(|p| p.0)
        }),
        retrieved_at: now_ts(),
        raw_sha256: raw_sha,
        text_sha256: text_sha,
        extractor: fetched.extractor.clone(),
        supersedes: None,
    };
    let scope = inquiry.map(InquiryId);
    let mut source_events = vec![Event::Source(source.clone())];
    if let Some(i) = &scope {
        if !store.has_inquiry(i).unwrap_or(false) {
            die(EXIT_NOT_FOUND, "unknown inquiry")
        }
        source_events.push(Event::AttachSource {
            inquiry: i.clone(),
            source: sid.clone(),
            attached: true,
        });
    }
    commands::commit(&store, Actor::Human, source_events);
    let mut bad = Vec::new();
    let mut ingest = None;
    if extract {
        match commands::extract_source(&store, &source, &norm, scope.as_ref()) {
            Ok((b, stats)) => {
                bad = b;
                ingest = Some(stats);
            }
            Err(e) => {
                eprintln!("error: {e}");
                return EXIT_NET;
            }
        }
    }
    if !quiet {
        commands::radar(&store, &norm, scope.as_ref());
    }
    commands::timings(&store);
    if print_json(
        &serde_json::json!({
            "source": sid,
            "title": source.title,
            "text_sha256": source.text_sha256,
            "ingest": ingest,
            "bad_lines": bad.iter().map(|b| serde_json::json!({"line": b.line_no, "reason": b.reason})).collect::<Vec<_>>(),
        }),
        json,
    ) {
        return EXIT_OK;
    }
    println!("source {} ({})", sid, source.title);
    for b in &bad {
        eprintln!("warning: line {}: {}", b.line_no, b.reason);
    }
    EXIT_OK
}

// ───────────────────────── note ─────────────────────────

fn parse_basis(s: &str) -> Option<Basis> {
    Some(match s {
        "reported" => Basis::Reported,
        "inference" => Basis::Inference,
        "assumption" => Basis::Assumption,
        "hypothesis" => Basis::Hypothesis,
        _ => return None,
    })
}

fn parse_modality(s: &str) -> Option<Modality> {
    Some(match s {
        "asserted" => Modality::Asserted,
        "definition" => Modality::Definition,
        "opinion" => Modality::Opinion,
        "forecast" => Modality::Forecast,
        "unclear" => Modality::Unclear,
        _ => return None,
    })
}

#[allow(clippy::too_many_arguments)]
fn cmd_note(
    dir: &Path,
    json: bool,
    raw_text: &str,
    inquiry: Option<String>,
    basis: &str,
    modality: &str,
    speaker: Option<String>,
    published: Option<String>,
) -> i32 {
    let published = commands::date(published);
    let Some(basis) = parse_basis(basis) else {
        eprintln!("error: invalid basis {basis:?}");
        return EXIT_USAGE;
    };
    let Some(modality) = parse_modality(modality) else {
        eprintln!("error: invalid modality {modality:?}");
        return EXIT_USAGE;
    };
    let store = store_or_die(dir);
    let norm = text::normalize(raw_text);
    let (raw_sha, text_sha) = match store.write_raw(norm.as_bytes(), &norm) {
        Ok(v) => v,
        Err(e) => die(EXIT_IO, &format!("storage: {e}")),
    };
    let sid = SourceId(new_id("src"));
    let source = Source {
        id: sid.clone(),
        origin: Origin::HumanNote,
        uri: format!("note:{raw_sha}"),
        title: norm.chars().take(60).collect(),
        published,
        retrieved_at: now_ts(),
        raw_sha256: raw_sha,
        text_sha256: text_sha,
        extractor: "human-note".into(),
        supersedes: None,
    };
    let stid = StatementId(new_id("st"));
    // Only `Reported` notes self-attach the human note as direct evidence; hypotheses,
    // assumptions, and inferences stay honestly Unsupported until external evidence or premises back them!
    let evidence = if basis == Basis::Reported {
        vec![Evidence {
            source: sid.clone(),
            span: Span {
                start: 0,
                end: norm.len() as u32,
            },
            quote: norm.clone(),
            stance: Stance::Supports,
        }]
    } else {
        Vec::new()
    };
    let statement = Statement {
        id: stid.clone(),
        basis,
        modality,
        text: norm.clone(),
        speaker,
        qualifiers: BTreeMap::new(),
        valid_from: None,
        valid_to: None,
        evidence,
        support_sets: Vec::new(),
    };
    let mut events = vec![Event::Source(source), Event::Statement(statement)];
    let inquiry_id = inquiry.map(InquiryId);
    if let Some(iid) = &inquiry_id {
        if !store.has_inquiry(iid).unwrap_or(false) {
            die(EXIT_NOT_FOUND, "unknown inquiry")
        }
        events.push(Event::Attach {
            inquiry: iid.clone(),
            statement: stid.clone(),
            attached: true,
        });
    }
    let laundering = store
        .overlaps_generated(&norm)
        .unwrap_or_else(|e| die(EXIT_IO, &e.to_string()));
    commands::commit(&store, Actor::Human, events);
    commands::timings(&store);
    if laundering {
        eprintln!("warning: potential evidence laundering overlap detected (run `onto verify`)");
    }

    if print_json(
        &serde_json::json!({
            "source": sid,
            "statement": stid,
            "laundering_warning": laundering,
        }),
        json,
    ) {
        return EXIT_OK;
    }
    println!("statement {} recorded from {}", stid, sid);
    if laundering {
        eprintln!("warning: potential evidence laundering overlap detected");
    }
    EXIT_OK
}

// ───────────────────────── item / criterion / cell ─────────────────────────

fn require_inquiry(state: &State, id: &str) -> Result<InquiryId, i32> {
    let iid = InquiryId(id.to_string());
    if state.inquiries.contains_key(&iid) {
        Ok(iid)
    } else {
        eprintln!("error: inquiry not found: {id}");
        Err(EXIT_NOT_FOUND)
    }
}

fn parse_item_state(s: &str) -> Option<ItemState> {
    Some(match s {
        "open" => ItemState::Open,
        "done" => ItemState::Done,
        "dropped" => ItemState::Dropped,
        "chosen" => ItemState::Chosen,
        _ => return None,
    })
}

fn cmd_item(
    dir: &Path,
    json: bool,
    inquiry_id: &str,
    slot: &str,
    text_in: &str,
    parent: Option<String>,
    item_state: Option<String>,
) -> i32 {
    let store = store_or_die(dir);
    let st = state_or_die(&store);
    let iid = match require_inquiry(&st, inquiry_id) {
        Ok(v) => v,
        Err(c) => return c,
    };
    let iid_item = ItemId(new_id("itm"));
    let item = Item {
        id: iid_item.clone(),
        inquiry: iid,
        slot: slot.to_string(),
        text: text_in.to_string(),
        parent: parent.map(ItemId),
        statements: Vec::new(),
    };
    let mut events = vec![Event::Item(item)];
    if let Some(s) = item_state {
        let Some(is) = parse_item_state(&s) else {
            eprintln!("error: invalid item state {s:?}");
            return EXIT_USAGE;
        };
        events.push(Event::ItemState {
            item: iid_item.clone(),
            state: is,
        });
    }
    let _ = append_batch(&store, Actor::Human, events);
    if print_json(&serde_json::json!({ "item": iid_item }), json) {
        return EXIT_OK;
    }
    println!("item {iid_item}");
    EXIT_OK
}

#[allow(clippy::too_many_arguments)]
fn cmd_criterion(
    dir: &Path,
    json: bool,
    inquiry_id: &str,
    item_id: &str,
    weight: f64,
    dir_str: &str,
    limit: Option<f64>,
    unit: Option<String>,
) -> i32 {
    let store = store_or_die(dir);
    let st = state_or_die(&store);
    if let Err(c) = require_inquiry(&st, inquiry_id) {
        return c;
    }
    let item = ItemId(item_id.to_string());
    if !st.items.contains_key(&item) {
        eprintln!("error: item not found: {item_id}");
        return EXIT_NOT_FOUND;
    }
    if !weight.is_finite() || weight < 0.0 {
        eprintln!("error: --weight must be a finite number >= 0");
        return EXIT_USAGE;
    }
    if let Some(l) = limit
        && !l.is_finite()
    {
        eprintln!("error: --limit must be a finite number");
        return EXIT_USAGE;
    }
    let direction = match dir_str {
        "higher" => Direction::HigherBetter,
        "lower" => Direction::LowerBetter,
        "at_least" => match limit {
            Some(l) => Direction::AtLeast { limit: l },
            None => {
                eprintln!("error: --limit required for at_least");
                return EXIT_USAGE;
            }
        },
        "at_most" => match limit {
            Some(l) => Direction::AtMost { limit: l },
            None => {
                eprintln!("error: --limit required for at_most");
                return EXIT_USAGE;
            }
        },
        other => {
            eprintln!("error: invalid direction {other:?}");
            return EXIT_USAGE;
        }
    };
    let criterion = Criterion {
        item: item.clone(),
        weight,
        direction,
        unit,
    };
    let _ = append_batch(&store, Actor::Human, vec![Event::Criterion(criterion)]);
    if print_json(&serde_json::json!({ "criterion": item }), json) {
        return EXIT_OK;
    }
    println!("criterion {} set", item);
    EXIT_OK
}

fn looks_like_date(s: &str) -> bool {
    s.contains('-') && PartialDate(s.to_owned()).to_end_ts().is_some()
}

fn looks_like_measure_input(s: &str) -> bool {
    if s.starts_with('[') {
        return true;
    }
    if s.starts_with(['$', '€', '£', '¥', '₩']) {
        return true;
    }
    let first = s.split_whitespace().next().unwrap_or(s);
    if first.parse::<f64>().is_ok() {
        return true;
    }
    // Glued numeric + unit token such as "500ms", "12.5%", "815B", "3조", "-10kg" (L1 fix).
    let stripped = first.strip_prefix(['+', '-']).unwrap_or(first);
    let digit_prefix = stripped
        .bytes()
        .take_while(|b| b.is_ascii_digit() || *b == b'.' || *b == b',')
        .count();
    digit_prefix > 0 && digit_prefix < stripped.len() && !s.contains(' ')
}

fn parse_cell_value(raw: &str) -> Result<CellValue, String> {
    let trimmed = raw.trim();
    if let Some(txt) = trimmed.strip_prefix("text:") {
        return Ok(CellValue::Text { v: txt.to_string() });
    }
    if let Some(expr) = trimmed
        .strip_prefix('=')
        .or_else(|| trimmed.strip_prefix("formula:"))
    {
        if expr.trim().is_empty() {
            return Err("empty formula".into());
        }
        return Ok(CellValue::Formula {
            expr: expr.trim().into(),
        });
    }
    if trimmed.eq_ignore_ascii_case("unknown") {
        return Ok(CellValue::Unknown);
    }
    if let Some(rest) = trimmed.strip_prefix("rating:")
        && let Ok(v) = rest.parse::<u8>()
    {
        if !(1..=5).contains(&v) {
            return Err(format!("rating must be 1..=5, got {v}"));
        }
        return Ok(CellValue::Rating { v });
    }
    if let Ok(v) = trimmed.parse::<f64>() {
        if !v.is_finite() {
            return Err(format!("non-finite numeric value {raw:?} is not allowed"));
        }
        return Ok(CellValue::Number { v });
    }
    if looks_like_date(trimmed) {
        return Ok(CellValue::Text { v: raw.to_string() });
    }
    if looks_like_measure_input(trimmed) {
        return onto_core::units::parse_measure(trimmed).map_err(|e| e.to_string());
    }
    Ok(CellValue::Text { v: raw.to_string() })
}

fn cmd_cell(dir: &Path, json: bool, option_id: &str, criterion_id: &str, value: &str) -> i32 {
    let parsed_value = match parse_cell_value(value) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {e}");
            return EXIT_USAGE;
        }
    };
    let store = store_or_die(dir);
    let st = state_or_die(&store);
    let opt = ItemId(option_id.to_string());
    let crit = ItemId(criterion_id.to_string());
    if !st.items.contains_key(&opt) || !st.items.contains_key(&crit) {
        eprintln!("error: option or criterion item not found");
        return EXIT_NOT_FOUND;
    }
    if let Some(c) = st.criteria.get(&crit)
        && c.unit.is_some()
        && matches!(parsed_value, CellValue::Measure { .. })
        && score::numeric(&parsed_value, c).is_none()
    {
        eprintln!(
            "error: UNIT_MISMATCH for {crit} (expected {})",
            c.unit.as_deref().unwrap_or_default()
        );
        return EXIT_USAGE;
    }
    let cell = Cell {
        option: opt.clone(),
        criterion: crit.clone(),
        value: parsed_value,
        statement: None,
    };
    let evaluated = if matches!(cell.value, CellValue::Formula { .. }) {
        match onto_core::sim::evaluate_cell(&st, &opt, &crit, std::slice::from_ref(&cell)) {
            Ok(v) => Some(v),
            Err(onto_core::units::UnitError::UnitMismatch) => {
                eprintln!("error: UNIT_MISMATCH in formula for {crit}");
                return EXIT_USAGE;
            }
            Err(e) => {
                eprintln!("error: {e}");
                return EXIT_USAGE;
            }
        }
    } else {
        None
    };
    let _ = append_batch(&store, Actor::Human, vec![Event::Cell(cell)]);
    if print_json(
        &serde_json::json!({ "option": opt, "criterion": crit, "evaluated": evaluated }),
        json,
    ) {
        return EXIT_OK;
    }
    println!("cell {}:{} set", opt, crit);
    EXIT_OK
}

// ───────────────────────── search / show ─────────────────────────

fn cmd_search(
    dir: &Path,
    json: bool,
    query: &str,
    limit: usize,
    include_neighbors: bool,
    ppr: bool,
    ho: bool,
) -> i32 {
    let store = reader_or_die(dir);
    let items = if ho {
        match store.search_ho(query, limit) {
            Ok(v) => v,
            Err(e) => die(EXIT_IO, &format!("storage: {e}")),
        }
    } else {
        match store.search_ranked(query, limit, include_neighbors, ppr) {
            Ok(v) => v,
            Err(e) => die(EXIT_IO, &format!("storage: {e}")),
        }
    };
    commands::timings(&store);
    if print_json(&items, json) {
        return EXIT_OK;
    }
    if items.is_empty() {
        println!("no results");
    }
    for it in &items {
        println!("[{}] {} {} — {}", it.kind, it.id, it.title, it.snippet);
    }
    EXIT_OK
}

fn cmd_show(dir: &Path, json: bool, id: &str) -> i32 {
    let store = reader_or_die(dir);
    let st = state_or_die(&store);
    let iid = InquiryId(id.to_string());
    if let Some(inq) = st.inquiries.get(&iid) {
        let derived = state::derive(&st);
        let ranks = score::rank(&st, &iid, &[]);
        let stmts: Vec<Value> = st
            .inquiry_statements
            .get(&iid)
            .map(|set| {
                set.iter()
                    .filter_map(|s| st.statements.get(s).map(|stmt| (s, stmt)))
                    .map(|(s, stmt)| {
                        let d = derived.get(s);
                        serde_json::json!({
                            "id": s,
                            "text": stmt.text,
                            "standing": d.map(|x| format!("{:?}", x.standing).to_lowercase()),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let items: Vec<&Item> = st.items.values().filter(|i| i.inquiry == iid).collect();
        if print_json(
            &serde_json::json!({
                "inquiry": inq,
                "statements": stmts,
                "items": items,
                "ranks": ranks,
            }),
            json,
        ) {
            return EXIT_OK;
        }
        println!("{} — {}", inq.id, inq.title);
        println!("question: {}", inq.question);
        println!("lens: {}", inq.lens);
        for s in &stmts {
            println!(
                "  - {} [{}] {}",
                s["id"].as_str().unwrap_or(""),
                s["standing"].as_str().unwrap_or("unknown"),
                s["text"].as_str().unwrap_or("")
            );
        }
        for it in &items {
            println!("  * {} [{}] {}", it.id, it.slot, it.text);
        }
        for r in &ranks {
            println!(
                "  rank {}: {:.2}..{:.2}",
                r.option_text, r.min_score, r.max_score
            );
        }
        return EXIT_OK;
    }
    let sid = StatementId(id.to_string());
    if let Some(stmt) = st.statements.get(&sid) {
        if print_json(stmt, json) {
            return EXIT_OK;
        }
        println!(
            "{} ({} / {})",
            stmt.id,
            format!("{:?}", stmt.basis).to_lowercase(),
            format!("{:?}", stmt.modality).to_lowercase()
        );
        println!("{}", stmt.text);
        for ev in &stmt.evidence {
            println!(
                "  evidence {} @{}..{}: {}",
                ev.source, ev.span.start, ev.span.end, ev.quote
            );
        }
        return EXIT_OK;
    }
    let srcid = SourceId(id.to_string());
    if let Some(src) = st.sources.get(&srcid) {
        if print_json(src, json) {
            return EXIT_OK;
        }
        println!("{} — {}", src.id, src.title);
        println!("uri: {}", src.uri);
        println!("text_sha256: {}", src.text_sha256);
        return EXIT_OK;
    }
    let itmid = ItemId(id.to_string());
    if let Some(item) = st.items.get(&itmid) {
        if print_json(item, json) {
            return EXIT_OK;
        }
        println!("{} [{}] {}", item.id, item.slot, item.text);
        return EXIT_OK;
    }
    eprintln!("error: not found: {id}");
    EXIT_NOT_FOUND
}

// ───────────────────────── inbox ─────────────────────────

fn cmd_inbox(dir: &Path, json: bool, action: Option<InboxAction>) -> i32 {
    let store = if action.is_some() {
        store_or_die(dir)
    } else {
        reader_or_die(dir)
    };
    let st = state_or_die(&store);
    match action {
        None => {
            let items: Vec<&QueuedProposal> = st.pending_queue.values().collect();
            if print_json(&items, json) {
                return EXIT_OK;
            }
            if items.is_empty() {
                println!("inbox empty");
            }
            for p in &items {
                let preview = match &p.event {
                    Event::Statement(s) => format!("[{:?}/{:?}] {}", s.basis, s.modality, s.text),
                    other => format!("{other:?}"),
                };
                println!(
                    "{} ({:?}) by {:?} at {} — {}",
                    p.proposal, p.reason, p.actor, p.queued_at.0, preview
                );
            }
            EXIT_OK
        }
        Some(InboxAction::Accept { ref proposal_id })
        | Some(InboxAction::Reject { ref proposal_id }) => {
            let accepted = matches!(action, Some(InboxAction::Accept { .. }));
            let pid = ProposalId(proposal_id.clone());
            if !st.pending_queue.contains_key(&pid) {
                eprintln!("error: proposal not found: {proposal_id}");
                return EXIT_NOT_FOUND;
            }
            let _ = append_batch(
                &store,
                Actor::Human,
                vec![Event::Resolved {
                    proposal: pid.clone(),
                    accepted,
                }],
            );
            if print_json(
                &serde_json::json!({ "proposal": pid, "accepted": accepted }),
                json,
            ) {
                return EXIT_OK;
            }
            println!(
                "proposal {pid} {}",
                if accepted { "accepted" } else { "rejected" }
            );
            EXIT_OK
        }
    }
}

// ───────────────────────── sync ─────────────────────────

fn cmd_sync(dir: &Path, json: bool) -> i32 {
    let store = store_or_die(dir);
    let st = state_or_die(&store);
    let wiki_dir = dir.join("wiki");
    if let Err(e) = std::fs::create_dir_all(&wiki_dir) {
        die(EXIT_IO, &format!("mkdir wiki: {e}"));
    }
    let mut pages = Vec::new();
    let mut warnings = Vec::new();
    let mut skeleton_events = Vec::new();
    let mut had_parse_error = false;
    for (iid, inq) in &st.inquiries {
        let path = wiki_dir.join(inquiry_page_filename(iid, &inq.title));
        let disk = if path.exists() {
            let raw = match std::fs::read_to_string(&path) {
                Ok(c) => c,
                Err(e) => {
                    had_parse_error = true;
                    warnings.push(format!("{iid}: refusing to overwrite unreadable page: {e}"));
                    continue;
                }
            };
            match wiki::read_page(&raw) {
                Ok(p) => Some(p),
                Err(e) => {
                    had_parse_error = true;
                    warnings.push(format!(
                        "{iid}: refusing to overwrite page with broken markers/fences: {e}"
                    ));
                    continue;
                }
            }
        } else {
            None
        };
        let (content, warns) = match wiki::render_inquiry(&st, iid, disk.as_ref()) {
            Ok(v) => v,
            Err(e) => {
                warnings.push(format!("{iid}: {e}"));
                continue;
            }
        };
        for w in warns {
            warnings.push(format!("{iid}: {w}"));
        }
        if let Err(e) = wiki::write_atomic_windows_safe(&path, &content) {
            warnings.push(format!("{iid}: write failed: {e}"));
            continue;
        }
        if let Ok(parsed) = wiki::read_page(&content) {
            let page_key = path
                .file_name()
                .and_then(|f| f.to_str())
                .unwrap_or_default()
                .to_string();
            for (block, markdown) in parsed.auto_blocks {
                if st
                    .prose
                    .get(&(page_key.clone(), block.clone()))
                    .is_none_or(|p| p.markdown != markdown)
                {
                    skeleton_events.push(Event::Prose(Prose {
                        page: page_key.clone(),
                        block,
                        markdown,
                        cites: st
                            .inquiry_statements
                            .get(iid)
                            .into_iter()
                            .flatten()
                            .cloned()
                            .collect(),
                    }));
                }
            }
            let prev_skel = st.human_texts.get(&page_key).map(|h| h.skeleton.as_str());
            if prev_skel != Some(parsed.skeleton.as_str()) {
                skeleton_events.push(Event::HumanText(HumanText {
                    page: page_key,
                    skeleton: parsed.skeleton,
                }));
            }
        }
        pages.push(path);
    }
    if !skeleton_events.is_empty() {
        let _ = append_batch(&store, Actor::Human, skeleton_events);
    }
    if print_json(
        &serde_json::json!({ "pages": pages, "warnings": warnings }),
        json,
    ) {
        return if had_parse_error {
            EXIT_VERIFY
        } else {
            EXIT_OK
        };
    }
    for p in &pages {
        println!("synced {}", p.display());
    }
    for w in &warnings {
        eprintln!("warning: {w}");
    }
    if had_parse_error {
        EXIT_VERIFY
    } else {
        EXIT_OK
    }
}

// ───────────────────────── whatif ─────────────────────────

fn cmd_whatif(
    dir: &Path,
    json: bool,
    inquiry_id: &str,
    sets: &[String],
    weights: &[String],
) -> i32 {
    let store = reader_or_die(dir);
    let st = state_or_die(&store);
    let iid = match require_inquiry(&st, inquiry_id) {
        Ok(v) => v,
        Err(c) => return c,
    };
    let mut cells = Vec::new();
    for s in sets {
        let Some((lhs, rhs)) = s.split_once('=') else {
            eprintln!("error: invalid --set {s:?} (expected option:criterion=value)");
            return EXIT_USAGE;
        };
        let Some((opt, crit)) = lhs.split_once(':') else {
            eprintln!("error: invalid --set {s:?} (expected option:criterion=value)");
            return EXIT_USAGE;
        };
        let cell_val = match parse_cell_value(rhs) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("error: invalid --set value {rhs:?}: {e}");
                return EXIT_USAGE;
            }
        };
        cells.push(Cell {
            option: ItemId(opt.to_string()),
            criterion: ItemId(crit.to_string()),
            value: cell_val,
            statement: None,
        });
    }
    let mut wmap: BTreeMap<ItemId, f64> = BTreeMap::new();
    for w in weights {
        let Some((crit, val)) = w.split_once('=') else {
            eprintln!("error: invalid --weight {w:?} (expected criterion=value)");
            return EXIT_USAGE;
        };
        match val.parse::<f64>() {
            Ok(v) if v.is_finite() && v >= 0.0 => {
                wmap.insert(ItemId(crit.to_string()), v);
            }
            _ => {
                eprintln!("error: invalid finite non-negative weight value {val:?}");
                return EXIT_USAGE;
            }
        }
    }
    let ranks = score::rank_with_weights(&st, &iid, &cells, &wmap);
    if print_json(&ranks, json) {
        return EXIT_OK;
    }
    for r in &ranks {
        println!(
            "{:>3}..{:<3} {:.2}..{:.2}  {}",
            r.best_rank, r.worst_rank, r.min_score, r.max_score, r.option_text
        );
        for d in &r.disqualified_by {
            println!("    disqualified by {d}");
        }
        for u in &r.unknown_criteria {
            println!("    unknown criterion {u}");
        }
    }
    EXIT_OK
}

// ───────────────────────── verify ─────────────────────────

fn cmd_verify(
    dir: &Path,
    json: bool,
    inquiry: Option<String>,
    strict: bool,
    reverify: bool,
) -> i32 {
    let store = reader_or_die(dir);
    let st = state_or_die(&store);
    let scope = match inquiry {
        Some(id) => match require_inquiry(&st, &id) {
            Ok(iid) => Some(iid),
            Err(c) => return c,
        },
        None => None,
    };
    let mut report = verify::verify(&st, scope.as_ref());
    for q in st
        .inquiries
        .keys()
        .filter(|q| scope.as_ref().is_none_or(|i| i == *q))
    {
        let lens_issues = onto_core::lens::warnings(&st, q, &onto_core::lens::for_inquiry(&st, q));
        if strict {
            report.issues.extend(lens_issues);
        } else {
            report.issues.extend(
                lens_issues
                    .into_iter()
                    .filter(|i| i.severity == verify::Severity::Critical),
            );
        }
    }
    commands::timings(&store);
    let crit = report.issues.iter().any(|i| {
        i.severity == verify::Severity::Critical
            || (strict && i.axis == "lens" && i.severity == verify::Severity::Warning)
    });
    let mut value = serde_json::to_value(&report).unwrap_or(Value::Null);
    value["forecast"] = serde_json::json!(onto_core::calib::calibration(&st));
    if reverify {
        value["reverified"] = serde_json::json!({"rules_version":2,"inquiries":st.inquiries.keys().filter(|q|scope.as_ref().is_none_or(|i|i==*q)).map(|q|verify::verify(&st,Some(q))).collect::<Vec<_>>()});
    }
    if print_json(&value, json) {
        return if crit { EXIT_VERIFY } else { EXIT_OK };
    }
    if let Some(obj) = value.as_object() {
        for (k, v) in obj {
            if k == "issues" {
                continue;
            }
            println!("{k}:");
            if let Some(inner) = v.as_object() {
                for (ik, iv) in inner {
                    println!("  {ik}: {iv}");
                }
            } else {
                println!("  {v}");
            }
        }
    }
    println!("issues:");
    if let Some(arr) = value.get("issues").and_then(Value::as_array) {
        for i in arr {
            println!("  - {i}");
        }
    }
    if crit { EXIT_VERIFY } else { EXIT_OK }
}

// ───────────────────────── verdict ─────────────────────────

fn cmd_verdict(
    dir: &Path,
    json: bool,
    target_id: &str,
    is_item: bool,
    outcome: &str,
    prediction: Option<String>,
    note: &str,
) -> i32 {
    let store = store_or_die(dir);
    let st = state_or_die(&store);
    let target = if is_item {
        let id = ItemId(target_id.to_string());
        if !st.items.contains_key(&id) {
            eprintln!("error: item not found: {target_id}");
            return EXIT_NOT_FOUND;
        }
        VerdictTarget::Item(id)
    } else {
        let id = StatementId(target_id.to_string());
        if !st.statements.contains_key(&id) {
            eprintln!("error: statement not found: {target_id}");
            return EXIT_NOT_FOUND;
        }
        VerdictTarget::Statement(id)
    };
    let norm_outcome = outcome.trim().to_ascii_lowercase();
    if !matches!(
        norm_outcome.as_str(),
        "correct" | "wrong" | "partial" | "obsolete" | "unverifiable"
    ) {
        eprintln!(
            "error: invalid --outcome {outcome:?} (expected: correct | wrong | partial | obsolete | unverifiable)"
        );
        return EXIT_USAGE;
    }
    let verdict = Verdict {
        target,
        prediction,
        outcome: Some(norm_outcome.clone()),
        note: note.to_string(),
    };
    let _ = append_batch(&store, Actor::Human, vec![Event::Verdict(verdict.clone())]);
    if print_json(&verdict, json) {
        return EXIT_OK;
    }
    println!("verdict recorded for {target_id}: {norm_outcome}");
    EXIT_OK
}

// ───────────────────────── check / retract / support ─────────────────────────

fn cmd_check(dir: &Path, json: bool, statement_id: &str, outcome_str: &str) -> i32 {
    let outcome = match outcome_str.trim().to_ascii_lowercase().as_str() {
        "entails" => CheckOutcome::Entails,
        "partial" => CheckOutcome::Partial,
        "not_entailed" => CheckOutcome::NotEntailed,
        _ => {
            eprintln!(
                "error: invalid --outcome {outcome_str:?} (expected: entails | partial | not_entailed)"
            );
            return EXIT_USAGE;
        }
    };
    let store = store_or_die(dir);
    let st = state_or_die(&store);
    let sid = StatementId(statement_id.to_string());
    if !st.statements.contains_key(&sid) {
        eprintln!("error: statement not found: {statement_id}");
        return EXIT_NOT_FOUND;
    }
    let chk = Check {
        statement: sid.clone(),
        outcome,
    };
    let _ = append_batch(&store, Actor::Human, vec![Event::Check(chk.clone())]);
    if print_json(&chk, json) {
        return EXIT_OK;
    }
    println!("check recorded for {sid}: {:?}", outcome);
    EXIT_OK
}

fn cmd_retract(dir: &Path, json: bool, statement_id: &str, reason: &str) -> i32 {
    let store = store_or_die(dir);
    let st = state_or_die(&store);
    let sid = StatementId(statement_id.to_string());
    if !st.statements.contains_key(&sid) {
        eprintln!("error: statement not found: {statement_id}");
        return EXIT_NOT_FOUND;
    }
    let _ = append_batch(
        &store,
        Actor::Human,
        vec![Event::Retract {
            target: sid.clone(),
            reason: reason.to_string(),
        }],
    );
    if print_json(
        &serde_json::json!({"retracted": sid, "reason": reason}),
        json,
    ) {
        return EXIT_OK;
    }
    println!("retracted {sid}");
    EXIT_OK
}

fn cmd_support(dir: &Path, json: bool, statement_id: &str, premises: &[String]) -> i32 {
    let store = store_or_die(dir);
    let st = state_or_die(&store);
    let sid = StatementId(statement_id.to_string());
    let Some(mut stmt) = st.statements.get(&sid).cloned() else {
        eprintln!("error: statement not found: {statement_id}");
        return EXIT_NOT_FOUND;
    };
    let mut group: Vec<StatementId> = Vec::new();
    for p in premises {
        let pid = StatementId(p.clone());
        if !st.statements.contains_key(&pid) {
            eprintln!("error: premise statement not found: {p}");
            return EXIT_NOT_FOUND;
        }
        group.push(pid);
    }
    stmt.support_sets.push(group.clone());
    commands::commit(
        &store,
        Actor::Human,
        vec![Event::SupportAdd {
            statement: sid.clone(),
            premises: group,
        }],
    );
    if print_json(&stmt, json) {
        return EXIT_OK;
    }
    println!("added support_set to {sid}");
    EXIT_OK
}

// ───────────────────────── doctor ─────────────────────────

fn cmd_doctor(dir: &Path, json: bool, fill: bool) -> i32 {
    let store = store_or_die(dir);
    let st = state_or_die(&store);
    let mut findings = match store.doctor() {
        Ok(f) => f,
        Err(e) => die(EXIT_IO, &format!("storage: {e}")),
    };
    findings.extend(wiki::lint_wiki(&st, &dir.join("wiki")));
    let errors = findings.iter().filter(|f| f.is_error).count();
    let cov = onto_core::sheaf::coverage_map(&st, None);
    let fill_json = serde_json::json!({
        "statements": cov.total_statements,
        "measurements": cov.total_measurements,
        "hyperlinks": cov.total_hyperlinks,
        "links": cov.total_links,
        "signed_links": cov.signed_links,
        "signed_link_ratio": if cov.total_links > 0 { cov.signed_links as f64 / cov.total_links as f64 } else { 0.0 },
        "scale_anchored_entities": cov.scale_anchored_entities,
        "total_entities": st.entities.len(),
        "framed_statements": cov.framed_statements,
        "cooccurrence_gaps": cov.cooccurrence_gaps.len(),
    });
    if print_json(
        &serde_json::json!({ "findings": findings, "errors": errors, "fill": fill_json }),
        json,
    ) {
        return if errors > 0 { EXIT_VERIFY } else { EXIT_OK };
    }
    if findings.is_empty() {
        println!("doctor: clean");
    }
    for f in &findings {
        let level = if f.is_error { "error" } else { "warn" };
        println!("[{level}] {} {} — {}", f.code, f.target, f.message);
    }
    if fill {
        println!(
            "fill: statements={} measurements={} hyperlinks={} signed_links={}/{} ({:.0}%) scale_anchors={}/{} framed={}",
            cov.total_statements,
            cov.total_measurements,
            cov.total_hyperlinks,
            cov.signed_links,
            cov.total_links,
            if cov.total_links > 0 {
                100.0 * cov.signed_links as f64 / cov.total_links as f64
            } else {
                0.0
            },
            cov.scale_anchored_entities,
            st.entities.len(),
            cov.framed_statements
        );
    }
    if errors > 0 { EXIT_VERIFY } else { EXIT_OK }
}

// keep StoreError import used for documentation of exit-code mapping
#[allow(dead_code)]
fn _store_error_code(_e: &StoreError) -> i32 {
    EXIT_IO
}
