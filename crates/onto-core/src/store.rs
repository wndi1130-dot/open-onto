//! Durable append-only ledger + SQLite FTS5 projection.

#[cfg(test)]
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};

use crate::index;
use crate::model::{Batch, Event, LEDGER_VERSION, LintFinding, Source, SourceId, Standing, State};
use crate::state::{ApplyError, apply, canonical_entities, derive};

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("serde: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("apply: {0}")]
    Apply(#[from] ApplyError),
    #[error("corrupt ledger: {0}")]
    Corrupt(String),
}

#[derive(Debug, Default, Clone, serde::Serialize)]
pub struct Timings {
    pub open_conn_us: u64,
    pub tail_check_us: u64,
    pub catch_up_us: u64,
    pub fts_us: u64,
    pub graph_us: u64,
    /// Nodes visited by the most recent graph expansion, including seeds.
    pub graph_nodes: usize,
    pub ledger_append_us: u64,
    pub fsync_us: u64,
    pub index_tx_us: u64,
    pub ledger_bytes_read: u64,
    pub folded_batches: u64,
}
#[derive(Debug, Clone)]
pub struct Appended {
    pub first_offset: u64,
    pub new_len: u64,
    pub batches: usize,
}
#[derive(Debug, Clone)]
pub struct Store {
    pub root: PathBuf,
    conn: Arc<Mutex<Connection>>,
    times: Arc<Mutex<Timings>>,
}
fn micros(start: Instant) -> u64 {
    start.elapsed().as_micros() as u64
}
fn meta(c: &Connection, key: &str) -> Result<Option<String>, StoreError> {
    Ok(c.prepare_cached("SELECT v FROM meta WHERE k=?")?
        .query_row([key], |r| r.get(0))
        .optional()?)
}

impl Store {
    pub fn open(root: impl AsRef<Path>) -> Result<Self, StoreError> {
        let root = root.as_ref();
        if !root.join("ledger/events.jsonl").is_file() {
            for rel in ["raw", "ledger", ".onto", "wiki"] {
                fs::create_dir_all(root.join(rel))?;
            }
            OpenOptions::new()
                .create(true)
                .append(true)
                .open(root.join("ledger/events.jsonl"))?;
        }
        Self::connect(root, true)
    }
    pub fn open_existing(root: impl AsRef<Path>) -> Result<Self, StoreError> {
        let root = root.as_ref();
        if !root.join("ledger/events.jsonl").is_file() {
            return Err(StoreError::Corrupt("vault not initialized".into()));
        }
        Self::connect(root, false)
    }
    fn connect(root: &Path, repair: bool) -> Result<Self, StoreError> {
        let start = Instant::now();
        let db = root.join(".onto/index.sqlite");
        if !db.exists() {
            fs::create_dir_all(root.join(".onto"))?;
        }
        let c = Connection::open(db)?;
        c.busy_timeout(Duration::from_secs(10))?;
        c.set_prepared_statement_cache_capacity(54);
        if c.pragma_query_value(None, "journal_mode", |r| r.get::<_, String>(0))? != "wal" {
            c.pragma_update(None, "journal_mode", "WAL")?;
        }
        c.pragma_update(None, "synchronous", "NORMAL")?;
        let store = Self {
            root: root.to_owned(),
            conn: Arc::new(Mutex::new(c)),
            times: Default::default(),
        };
        store.stats().open_conn_us = micros(start);
        store.refresh(repair)?;
        Ok(store)
    }
    pub(crate) fn stats(&self) -> MutexGuard<'_, Timings> {
        self.times.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn timings(&self) -> Timings {
        self.stats().clone()
    }
    pub(crate) fn connection(&self) -> MutexGuard<'_, Connection> {
        self.conn.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn ledger_path(&self) -> PathBuf {
        self.root.join("ledger/events.jsonl")
    }
    fn lock_path(&self) -> PathBuf {
        self.root.join("ledger/.lock")
    }
    fn raw_path(&self, sha: &str, ext: &str) -> PathBuf {
        self.root.join("raw").join(format!("{sha}.{ext}"))
    }
    fn lock_ledger(&self) -> Result<fs::File, StoreError> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.lock_path())?;
        let start = Instant::now();
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(file),
                Err(fs::TryLockError::WouldBlock) if start.elapsed() < Duration::from_secs(15) => {
                    std::thread::sleep(Duration::from_millis(8))
                }
                Err(fs::TryLockError::WouldBlock) => {
                    return Err(
                        std::io::Error::new(std::io::ErrorKind::TimedOut, "ledger busy").into(),
                    );
                }
                Err(fs::TryLockError::Error(e)) => return Err(e.into()),
            }
        }
    }
    pub fn write_raw(
        &self,
        raw_bytes: &[u8],
        normalized_text: &str,
    ) -> Result<(String, String), StoreError> {
        let raw_sha = sha256_hex(raw_bytes);
        let text_sha = sha256_hex(normalized_text.as_bytes());
        let dir = self.root.join("raw");
        fs::create_dir_all(&dir)?;
        if raw_sha != text_sha {
            atomic_write(&dir.join(format!("{raw_sha}.bin")), raw_bytes)?;
        }
        atomic_write(
            &dir.join(format!("{text_sha}.txt")),
            normalized_text.as_bytes(),
        )?;
        Ok((raw_sha, text_sha))
    }

    fn validate_hex_sha(sha: &str) -> Result<String, StoreError> {
        if sha.is_empty() || sha.len() > 128 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(StoreError::Corrupt(format!("invalid sha256: {sha}")));
        }
        Ok(sha.to_ascii_lowercase())
    }

    pub fn read_source_text(&self, text_sha256: &str) -> Result<String, StoreError> {
        let safe = Self::validate_hex_sha(text_sha256)?;
        let path = self.raw_path(&safe, "txt");
        Ok(fs::read_to_string(path)?)
    }

    pub fn source_text_by_id(
        &self,
        state: &State,
        id: &SourceId,
    ) -> Result<Option<String>, StoreError> {
        let Some(src) = state.sources.get(id) else {
            return Ok(None);
        };
        self.source_text_by_id_unchecked(src)
    }
    pub(crate) fn source_text_by_id_unchecked(
        &self,
        src: &Source,
    ) -> Result<Option<String>, StoreError> {
        let safe = Self::validate_hex_sha(&src.text_sha256)?;
        let path = self.raw_path(&safe, "txt");
        if !path.exists() {
            return Ok(None);
        }
        Ok(Some(fs::read_to_string(path)?))
    }

    fn tail(&self, file: &mut fs::File, at: u64) -> Result<String, StoreError> {
        let count = at.min(4096);
        file.seek(SeekFrom::Start(at - count))?;
        let mut slice = [0u8; 4096];
        file.read_exact(&mut slice[..count as usize])?;
        self.stats().ledger_bytes_read += count;
        Ok(sha256_hex(&slice[..count as usize]))
    }
    fn checkpoint(
        &self,
        c: &Connection,
        file: &mut fs::File,
        len: u64,
    ) -> Result<Option<u64>, StoreError> {
        if !c
            .prepare_cached("SELECT 1 FROM sqlite_master WHERE name='meta' AND type='table'")?
            .exists([])?
            || meta(c, "schema_version")?.as_deref() != Some(index::SCHEMA)
        {
            return Ok(None);
        }
        let Some(pos) = meta(c, "applied_bytes")?.and_then(|s| s.parse().ok()) else {
            return Ok(None);
        };
        if pos > len || meta(c, "tail_sha256")?.as_deref() != Some(&self.tail(file, pos)?) {
            return Ok(None);
        }
        Ok(Some(pos))
    }
    fn stamp(&self, c: &Connection, f: &mut fs::File, len: u64) -> Result<(), StoreError> {
        for (key, value) in [
            ("schema_version", index::SCHEMA.into()),
            ("applied_bytes", len.to_string()),
            ("tail_sha256", self.tail(f, len)?),
        ] {
            c.prepare_cached("INSERT OR REPLACE INTO meta VALUES(?,?)")?
                .execute(params![key, value])?;
        }
        Ok(())
    }
    pub(crate) fn refresh(&self, repair: bool) -> Result<(), StoreError> {
        let start = Instant::now();
        let mut f = fs::File::open(self.ledger_path())?;
        let len = f.metadata()?.len();
        let ready = self.checkpoint(&self.connection(), &mut f, len)? == Some(len);
        self.stats().tail_check_us += micros(start);
        if !ready {
            let _guard = self.lock_ledger()?;
            if repair {
                self.salvage_torn_tail()?;
            }
            self.catch_up(false)?;
        }
        Ok(())
    }
    fn catch_up(&self, rebuild: bool) -> Result<(), StoreError> {
        let start = Instant::now();
        let mut c = self.connection();
        let mut f = fs::File::open(self.ledger_path())?;
        let len = f.metadata()?.len();
        let prev = if rebuild {
            None
        } else {
            self.checkpoint(&c, &mut f, len)?
        };
        if prev == Some(len) {
            return Ok(());
        }
        let tx = c.transaction()?;
        if prev.is_none() {
            index::reset(&tx)?;
        }
        let pos = prev.unwrap_or_default();
        f.seek(SeekFrom::Start(pos))?;
        let mut reader = BufReader::new(&mut f);
        let mut line = Vec::new();
        while reader.read_until(b'\n', &mut line)? > 0 {
            if !line.ends_with(b"\n") {
                return Err(StoreError::Corrupt(
                    "incomplete tail; run onto doctor".into(),
                ));
            }
            if line.len() > 1 {
                let b = decode_batch(&line)?;
                index::project(self, &tx, &b)?;
            }
            line.clear();
        }
        self.stats().ledger_bytes_read += len - pos;
        self.stamp(&tx, &mut f, len)?;
        tx.commit()?;
        self.stats().catch_up_us += micros(start);
        Ok(())
    }
    fn salvage_torn_tail(&self) -> Result<(), StoreError> {
        let path = self.ledger_path();
        let mut f = fs::File::open(&path)?;
        let len = f.metadata()?.len();
        if len == 0 {
            return Ok(());
        }
        f.seek(SeekFrom::End(-1))?;
        let mut end = [0];
        f.read_exact(&mut end)?;
        if end[0] == b'\n' {
            return Ok(());
        }
        let mut pos = len;
        let mut buf = [0u8; 4096];
        while pos > 0 {
            let n = pos.min(4096);
            pos -= n;
            f.seek(SeekFrom::Start(pos))?;
            f.read_exact(&mut buf[..n as usize])?;
            if let Some(i) = buf[..n as usize].iter().rposition(|&b| b == b'\n') {
                pos += i as u64 + 1;
                break;
            }
        }
        f.seek(SeekFrom::Start(pos))?;
        let mut tail = Vec::new();
        f.read_to_end(&mut tail)?;
        match decode_batch(&tail) {
            Ok(_) => {
                let mut w = OpenOptions::new().append(true).open(&path)?;
                w.write_all(b"\n")?;
                w.sync_data()?;
            }
            Err(StoreError::Apply(ApplyError::UnsupportedVersion(v))) => {
                // Never truncate a future-version ledger line as torn tail (L4).
                return Err(ApplyError::UnsupportedVersion(v).into());
            }
            Err(_) => {
                let mut torn = self
                    .root
                    .join("ledger")
                    .join(format!("torn-{}.txt", tail.len()));
                if torn.exists() {
                    torn.set_extension(format!("{}.txt", sha256_hex(&tail)));
                }
                atomic_write(&torn, &tail)?;
                let w = OpenOptions::new().write(true).open(&path)?;
                w.set_len(pos)?;
                w.sync_all()?;
            }
        }
        Ok(())
    }
    fn fold_ledger(&self) -> Result<State, StoreError> {
        let mut state = State::default();
        let mut reader = BufReader::new(fs::File::open(self.ledger_path())?);
        let mut line = Vec::new();
        let mut n = 0;
        while reader.read_until(b'\n', &mut line)? > 0 {
            if line.len() > 1 {
                let b = decode_batch(&line)?;
                apply(&mut state, &b)?;
                n += 1;
            }
            line.clear();
        }
        self.stats().folded_batches += n;
        Ok(state)
    }
    pub fn load_state(&self) -> Result<State, StoreError> {
        let _guard = self.lock_ledger()?;
        self.salvage_torn_tail()?;
        self.fold_ledger()
    }
    pub fn rebuild_index(&self) -> Result<State, StoreError> {
        let _guard = self.lock_ledger()?;
        self.salvage_torn_tail()?;
        self.catch_up(true)?;
        self.fold_ledger()
    }
    pub fn append_batch(&self, batch: &Batch) -> Result<State, StoreError> {
        self.append_fast(std::slice::from_ref(batch))?;
        self.load_state()
    }
    pub fn append_fast(&self, batches: &[Batch]) -> Result<Appended, StoreError> {
        let mut bytes = Vec::new();
        for b in batches {
            if b.v > LEDGER_VERSION {
                return Err(ApplyError::UnsupportedVersion(b.v).into());
            }
            for e in &b.events {
                crate::state::check_event(e)?;
            }
            let mut canonical = b.clone();
            canonical.v = b.events.iter().map(Event::min_version).max().unwrap_or(1);
            serde_json::to_writer(&mut bytes, &canonical)?;
            bytes.push(b'\n');
        }
        let _guard = self.lock_ledger()?;
        self.salvage_torn_tail()?;
        self.catch_up(false)?;
        if batches.iter().flat_map(|b| &b.events).any(|e| {
            matches!(
                e,
                Event::Expect(_) | Event::Resolve(_) | Event::Observations(_) | Event::Law(_)
            )
        }) {
            // Check against the ledger under its writer lock, including other
            // transactions that arrived since the CLI took its snapshot (L3 write-time check).
            let mut trial = self.fold_ledger()?;
            for b in batches {
                for ev in &b.events {
                    if let Event::Resolve(r) = ev {
                        crate::episode::validate_resolution_write(&trial, b.at, &b.actor, r)
                            .map_err(ApplyError::Invalid)?;
                    }
                }
                apply(&mut trial, b)?;
            }
        }
        let mut f = OpenOptions::new()
            .append(true)
            .read(true)
            .open(self.ledger_path())?;
        let first_offset = f.metadata()?.len();
        let mut conn = self.connection();
        let tx = conn.transaction()?;
        let start = Instant::now();
        for b in batches {
            index::project(self, &tx, b)?;
        }
        self.stats().index_tx_us += micros(start);
        let start = Instant::now();
        f.write_all(&bytes)?;
        self.stats().ledger_append_us += micros(start);
        let start = Instant::now();
        f.sync_data()?;
        self.stats().fsync_us += micros(start);
        let new_len = first_offset + bytes.len() as u64;
        let start = Instant::now();
        self.stamp(&tx, &mut f, new_len)?;
        tx.commit()?;
        self.stats().index_tx_us += micros(start);
        Ok(Appended {
            first_offset,
            new_len,
            batches: batches.len(),
        })
    }
    pub fn doctor(&self) -> Result<Vec<LintFinding>, StoreError> {
        let state = self.load_state()?;
        let mut findings = Vec::new();
        for src in state.sources.values() {
            let path = self.raw_path(&src.text_sha256.to_ascii_lowercase(), "txt");
            if !path.exists() {
                findings.push(LintFinding {
                    code: "missing_raw_text".into(),
                    target: src.id.to_string(),
                    message: format!("missing raw/{}.txt", src.text_sha256),
                    is_error: true,
                });
            }
        }
        let (_clans, clashes) = canonical_entities(&state);
        for (a, b) in &clashes {
            findings.push(LintFinding {
                code: "identity_clash".into(),
                target: format!("{a}<>{b}"),
                message: format!("entities {a} and {b} marked distinct_from share canonical root"),
                is_error: true,
            });
        }
        for (pid, q) in &state.pending_queue {
            findings.push(LintFinding {
                code: "pending_queue".into(),
                target: pid.to_string(),
                message: format!("queued: {:?}", q.reason),
                is_error: false,
            });
        }
        let derived = derive(&state);
        for (sid, d) in &derived {
            if matches!(d.standing, Standing::Contested | Standing::Retracted) {
                findings.push(LintFinding {
                    code: "standing_review".into(),
                    target: sid.to_string(),
                    message: format!("standing = {:?}", d.standing),
                    is_error: false,
                });
            }
        }
        Ok(findings)
    }
}

pub(crate) fn entity_text(e: &crate::model::Entity) -> String {
    let mut s = e.name.clone();
    if let Some(c) = &e.context {
        s.push(' ');
        s.push_str(c);
    }
    for a in &e.aliases {
        s.push(' ');
        s.push_str(a);
    }
    s
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    const HEX: [char; 16] = [
        '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'a', 'b', 'c', 'd', 'e', 'f',
    ];
    let mut h = Sha256::new();
    h.update(bytes);
    let mut out = String::with_capacity(64);
    for b in h.finalize() {
        out.push(HEX[usize::from(b >> 4)]);
        out.push(HEX[usize::from(b & 15)]);
    }
    out
}

/// Inspect `{v}` header on decode failure so future-version ledgers produce
/// `UnsupportedVersion` rather than JSON corruption or torn-tail truncation (L4).
pub(crate) fn decode_batch(line: &[u8]) -> Result<Batch, StoreError> {
    #[derive(serde::Deserialize)]
    struct Head {
        v: u16,
    }
    match serde_json::from_slice::<Batch>(line) {
        Ok(b) if b.v <= LEDGER_VERSION => Ok(b),
        Ok(b) => Err(ApplyError::UnsupportedVersion(b.v).into()),
        Err(e) => match serde_json::from_slice::<Head>(line) {
            // A complete future tag, even without a newline, must never be salvaged as
            // a torn tail. A v5 extension we cannot decode is an unsupported dialect.
            Ok(h)
                if h.v > LEDGER_VERSION
                    || (h.v == LEDGER_VERSION
                        && e.is_data()
                        && e.to_string().contains("unknown variant")) =>
            {
                Err(ApplyError::UnsupportedVersion(h.v).into())
            }
            _ => Err(e.into()),
        },
    }
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    if path.exists() {
        return Ok(());
    }
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    {
        use std::io::Write;
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    if path.exists() {
        let _ = fs::remove_file(&tmp);
    } else {
        fs::rename(&tmp, path)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static SEQ: AtomicU64 = AtomicU64::new(0);

    fn tmpdir() -> PathBuf {
        let n = SEQ.fetch_add(1, Ordering::SeqCst);
        let p = std::env::temp_dir().join(format!("onto-store-test-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).expect("create tmpdir");
        p
    }

    fn batch(id: &str, events: Vec<Event>) -> Batch {
        Batch {
            v: LEDGER_VERSION,
            id: BatchId(id.into()),
            at: Ts(1_700_000_000_000),
            actor: Actor::Human,
            events,
        }
    }

    fn stmt(id: &str, text: &str) -> Statement {
        Statement {
            id: StatementId(id.into()),
            basis: Basis::Reported,
            modality: Modality::Asserted,
            text: text.into(),
            speaker: None,
            qualifiers: BTreeMap::new(),
            valid_from: None,
            valid_to: None,
            evidence: vec![],
            support_sets: vec![],
        }
    }

    fn src(id: &str, text: &str) -> (Source, String, String) {
        let tmp = PathBuf::new();
        let _ = tmp;
        let raw = sha256_hex(text.as_bytes());
        (
            Source {
                id: SourceId(id.into()),
                origin: Origin::HumanNote,
                uri: format!("note://{id}"),
                title: id.into(),
                published: None,
                retrieved_at: Ts(1_700_000_000_000),
                raw_sha256: raw.clone(),
                text_sha256: raw.clone(),
                extractor: "test".into(),
                supersedes: None,
            },
            raw.clone(),
            raw,
        )
    }

    #[test]
    fn append_reload_and_rebuild() {
        let root = tmpdir();
        let store = Store::open(&root).unwrap();
        let (s, _raw_sha, _txt_sha) = src("S1", "hello world");
        let b = batch(
            "B1",
            vec![
                Event::Source(s),
                Event::Statement(stmt("T1", "hello world")),
            ],
        );
        let state = store.append_batch(&b).unwrap();
        assert!(state.statements.contains_key(&StatementId("T1".into())));
        let loaded = store.load_state().unwrap();
        assert_eq!(loaded.statements.len(), 1);
        let rebuilt = store.rebuild_index().unwrap();
        assert_eq!(rebuilt.statements.len(), 1);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn torn_tail_recovery() {
        let root = tmpdir();
        let store = Store::open(&root).unwrap();
        let b = batch("B1", vec![Event::Statement(stmt("T1", "alpha"))]);
        store.append_batch(&b).unwrap();
        let path = root.join("ledger").join("events.jsonl");
        let mut data = fs::read(&path).unwrap();
        data.extend_from_slice(b"{\"v\":1,\"id\":\"B2\",\"at\":1");
        fs::write(&path, &data).unwrap();
        let state = store.load_state().unwrap();
        assert_eq!(state.statements.len(), 1);
        // Next append should salvage and succeed.
        let b2 = batch("B2", vec![Event::Statement(stmt("T2", "beta"))]);
        let s2 = store.append_batch(&b2).unwrap();
        assert_eq!(s2.statements.len(), 2);
        assert!(
            root.join("ledger")
                .join(format!(
                    "torn-{}.txt",
                    data.len() - data.iter().rposition(|x| *x == b'\n').unwrap() - 1
                ))
                .exists()
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn concurrent_appends() {
        let root = tmpdir();
        let store = Store::open(&root).unwrap();
        let a = store.clone();
        let b = store.clone();
        let h1 = std::thread::spawn(move || {
            for i in 0..5 {
                let bt = batch(
                    &format!("A{i}"),
                    vec![Event::Statement(stmt(&format!("a{i}"), "aa"))],
                );
                a.append_batch(&bt).unwrap();
            }
        });
        let h2 = std::thread::spawn(move || {
            for i in 0..5 {
                let bt = batch(
                    &format!("C{i}"),
                    vec![Event::Statement(stmt(&format!("c{i}"), "cc"))],
                );
                b.append_batch(&bt).unwrap();
            }
        });
        h1.join().unwrap();
        h2.join().unwrap();
        let state = store.load_state().unwrap();
        assert_eq!(state.statements.len(), 10);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn cjk_search_and_sentence_search() {
        let root = tmpdir();
        let store = Store::open(&root).unwrap();
        let text =
            "기준금리 인상. 한국은행은 금리를 올렸다. AI반도체 투자 확대. DeepSeek-1214 공개.";
        let _ = store.write_raw(text.as_bytes(), text).unwrap();
        let raw_sha = sha256_hex(text.as_bytes());
        let s = Source {
            id: SourceId("S1".into()),
            origin: Origin::HumanNote,
            uri: "note://cjk".into(),
            title: "cjk".into(),
            published: None,
            retrieved_at: Ts(1_700_000_000_000),
            raw_sha256: raw_sha.clone(),
            text_sha256: raw_sha,
            extractor: "test".into(),
            supersedes: None,
        };
        let bt = batch("B1", vec![Event::Source(s)]);
        store.append_batch(&bt).unwrap();
        for q in ["기준금리", "금리", "돈", "AI반도체", "DeepSeek-1214"] {
            let results = store.search(q, 10, false).unwrap();
            if q != "돈" {
                assert!(!results.is_empty(), "expected hits for {q}");
            }
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn doctor_reports_missing_raw() {
        let root = tmpdir();
        let store = Store::open(&root).unwrap();
        let (s, _rs, _ts) = src("S1", "sample");
        store
            .append_batch(&batch("B1", vec![Event::Source(s)]))
            .unwrap();
        let findings = store.doctor().unwrap();
        assert!(findings.iter().any(|f| f.code == "missing_raw_text"));
        let _ = fs::remove_dir_all(&root);
    }
}
