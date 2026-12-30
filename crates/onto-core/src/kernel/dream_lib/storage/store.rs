//! One local snapshot per trusted directory. A stable lock serializes writers.
//! Readers never create files or acquire a write capability. The parent
//! directory must not be mutable by untrusted processes (std has no openat).
use super::{History, Library, Pin, Receipt, Stop, Submission, WritePermit};
use crate::kernel::{Checked, lin::Budget};
use std::{
    collections::BTreeSet,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

mod codec;
mod digest;

const MAX_BYTES: usize = 32 * 1024 * 1024;
const HEAD: &str = "golden.bin";
const LOCK: &str = ".golden.writer";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Created,
    Written,
    Synced,
    Closed,
}

#[derive(Debug)]
pub enum StoreError {
    Kernel(Stop),
    Io(io::Error),
    /// The rename succeeded. A subsequent parent-directory sync failed.
    Published(io::Error),
}
impl From<Stop> for StoreError {
    fn from(e: Stop) -> Self {
        Self::Kernel(e)
    }
}
impl From<io::Error> for StoreError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for StoreError {}
type Result<T> = std::result::Result<T, StoreError>;

fn regular(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(m) if m.is_file() => Ok(true),
        Ok(_) => Err(Stop::Invalid.into()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

#[derive(Debug)]
pub struct GoldenStore {
    root: PathBuf,
}
impl GoldenStore {
    /// Takes an existing private directory, never an externally supplied
    /// object filename. Neither open nor load creates a file.
    pub fn open(root: impl AsRef<Path>) -> Result<Self> {
        let root = root.as_ref();
        if !fs::symlink_metadata(root)?.is_dir() {
            return Err(Stop::Invalid.into());
        }
        Ok(Self {
            root: root.canonicalize()?,
        })
    }
    fn bytes(&self) -> Result<Option<Vec<u8>>> {
        let path = self.root.join(HEAD);
        if !regular(&path)? {
            return Ok(None);
        }
        let mut bytes = Vec::new();
        File::open(path)?
            .take(MAX_BYTES as u64 + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() > MAX_BYTES {
            return Err(Stop::Limit.into());
        }
        Ok(Some(bytes))
    }
    /// Restoration requires the historical evidence for every generation.
    /// No record is trusted on the strength of its checksum alone.
    pub fn load(&self, history: &History) -> Result<Library> {
        match self.bytes()? {
            None => Ok(Library::default()),
            Some(bytes) => Ok(codec::decode(&bytes, history)?),
        }
    }
    fn locked(&self) -> Result<File> {
        let path = self.root.join(LOCK);
        regular(&path)?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;
        file.try_lock().map_err(io::Error::from)?;
        Ok(file)
    }
    fn sweep_orphans(&self) {
        let Ok(entries) = fs::read_dir(&self.root) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(s) = name.to_str() else {
                continue;
            };
            if s.starts_with(".golden.") && s.ends_with(".tmp") {
                let path = entry.path();
                if fs::symlink_metadata(&path).is_ok_and(|m| m.is_file()) {
                    let _ = fs::remove_file(path);
                }
            }
        }
    }
    fn publish(
        &self,
        bytes: &[u8],
        mut boundary: impl FnMut(Stage) -> io::Result<()>,
    ) -> Result<()> {
        if bytes.len() > MAX_BYTES {
            return Err(Stop::Limit.into());
        }
        // Remain restartable in the presence of an orphaned staging file.
        let mut slot = None;
        for i in 0..32 {
            let path = self
                .root
                .join(format!(".golden.{}.{i}.tmp", std::process::id()));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(file) => {
                    slot = Some((path, file));
                    break;
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
        }
        let (tmp, mut file) = slot.ok_or(Stop::Limit)?;
        let write = || -> io::Result<()> {
            boundary(Stage::Created)?;
            file.write_all(bytes)?;
            boundary(Stage::Written)?;
            file.sync_all()?;
            boundary(Stage::Synced)?;
            drop(file);
            boundary(Stage::Closed)?;
            fs::rename(&tmp, self.root.join(HEAD))
        };
        if let Err(e) = write() {
            let _ = fs::remove_file(&tmp);
            return Err(e.into());
        }
        Ok(())
    }
}

impl Library {
    /// Refuse any byte-identical overlap of external evaluation documents
    /// with sources used in any generation, including its challenge cases.
    /// Document IDs and paths are deliberately absent from this comparison.
    pub fn verify_evaluation_disjoint(&self, documents: &[&[u8]], b: &mut Budget) -> Checked<()> {
        let mut seen = BTreeSet::new();
        for g in &self.generations {
            for source in g.record.verified.used.roots.values() {
                b.reserve(1, 32)?;
                b.spend(source.bytes.len())?;
                seen.insert(digest::sha256(source.bytes.as_bytes())?);
            }
        }
        for &doc in documents {
            b.spend(doc.len().checked_add(1).ok_or(Stop::Limit)?)?;
            if seen.contains(&digest::sha256(doc)?) {
                return Err(Stop::ReusedOrigin);
            }
        }
        Ok(())
    }

    /// Validate in isolation, then publish exactly once. A stale or competing
    /// writer cannot overwrite a newer snapshot. Retrying an identical request
    /// returns its receipt without writing another generation.
    pub fn commit_atomic(
        &mut self,
        store: &GoldenStore,
        permit: WritePermit,
        live: Pin,
        history: &History,
        input: Submission,
    ) -> Result<Receipt> {
        let mut next = self.clone();
        let receipt = next.commit(permit, live, history, input)?;
        let _lock = store.locked()?;
        store.sweep_orphans();
        match store.bytes()? {
            None if self.head() == 0 => {}
            Some(bytes) if bytes == codec::encode(self)? => {}
            _ => return Err(Stop::Stale.into()),
        }
        if next.head() == self.head() {
            return Ok(receipt);
        }
        let bytes = codec::encode(&next)?;
        store.publish(&bytes, |_| Ok(()))?;
        *self = next;
        #[cfg(unix)]
        File::open(&store.root)
            .and_then(|f| f.sync_all())
            .map_err(StoreError::Published)?;
        Ok(receipt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel::{Rat, dream_lib::tests::example};
    struct Scratch(PathBuf);
    impl Scratch {
        fn new(tag: &str) -> io::Result<Self> {
            let dir = std::env::temp_dir().join(format!(
                "open-onto-verify-{tag}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |d| d.as_nanos())
            ));
            fs::create_dir_all(&dir)?;
            Ok(Self(dir))
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            for name in [HEAD, LOCK, "saved", "victim"] {
                let _ = fs::remove_file(self.0.join(name));
            }
            let _ = fs::remove_dir(&self.0);
        }
    }

    #[test]
    fn t12_atomic_publication_restart_and_rollback() -> Result<()> {
        let dir = Scratch::new("commit")?;
        let store = GoldenStore::open(&dir.0)?;
        let (h, pin, submission) = example()?;
        let mut lib = store.load(&h)?;
        assert_eq!(fs::read_dir(&dir.0)?.count(), 0);
        let permit = WritePermit::new(true, pin, 0, 7, 100_000)?;
        let r = lib.commit_atomic(&store, permit, pin, &h, submission.clone())?;
        let old = fs::read(dir.0.join(HEAD))?;
        let mut recovered = store.load(&h)?;
        assert_eq!(recovered.head(), 1);
        assert_eq!(
            recovered.view(pin, &h).ok_or(Stop::Invalid)?.law,
            &submission.proposal.law
        );
        assert_eq!(
            recovered.view(pin, &h).ok_or(Stop::Invalid)?.residuals[0],
            Rat::new(1, 77)?
        );
        assert_eq!(
            recovered.commit_atomic(&store, permit, pin, &h, submission.clone())?,
            r
        );
        assert_eq!(fs::read(dir.0.join(HEAD))?, old);
        for stage in [Stage::Created, Stage::Written, Stage::Synced, Stage::Closed] {
            let fail = store.publish(b"interruption", |s| {
                if s == stage {
                    Err(io::Error::other("interrupted"))
                } else {
                    Ok(())
                }
            });
            assert!(fail.is_err());
            assert_eq!(fs::read(dir.0.join(HEAD))?, old);
            assert_eq!(fs::read_dir(&dir.0)?.count(), 2);
        }
        let second = WritePermit::new(true, pin, 1, 8, 100_000)?;
        let lock = store.locked()?;
        assert!(
            lib.commit_atomic(&store, second, pin, &h, submission.clone())
                .is_err()
        );
        drop(lock);
        assert_eq!(lib.head(), 1);
        recovered.commit_atomic(&store, second, pin, &h, submission.clone())?;
        assert!(matches!(
            lib.commit_atomic(&store, second, pin, &h, submission),
            Err(StoreError::Kernel(Stop::Stale))
        ));
        assert_eq!(lib.head(), 1);
        assert_eq!(store.load(&h)?.head(), 2);
        let mut torn = old.clone();
        torn[24] ^= 1;
        assert!(codec::decode(&torn, &h).is_err());
        for i in 0..old.len() {
            assert!(codec::decode(&old[..i], &h).is_err());
        }
        assert!(store.load(&History::default()).is_err());
        Ok(())
    }

    #[test]
    fn evaluation_overlap_uses_bytes_and_inspection_never_creates_files() -> Result<()> {
        let dir = Scratch::new("read")?;
        let (h, pin, input) = example()?;
        let permit = WritePermit::new(true, pin, 0, 7, 100_000)?;
        let mut lib = Library::default();
        lib.commit(permit, pin, &h, input)?;
        let path = dir.0.join(HEAD);
        let snapshot = codec::encode(&lib)?;
        fs::write(&path, &snapshot)?;
        let stamp = fs::metadata(&path)?.modified()?;
        let store = GoldenStore::open(&dir.0)?;
        let loaded = store.load(&h)?;
        let b = &mut Budget::default();
        loaded.verify_evaluation_disjoint(&[b"new".as_slice(); 100], b)?;
        for id in [0, 3, 11] {
            let copied = h.source(id)?.bytes.clone();
            let mut evaluation: [&[u8]; 100] = [b"new"; 100];
            evaluation[99] = copied.as_bytes();
            assert_eq!(
                loaded.verify_evaluation_disjoint(&evaluation, b),
                Err(Stop::ReusedOrigin)
            );
        }
        assert_eq!(fs::read(&path)?, snapshot);
        assert_eq!(fs::metadata(&path)?.modified()?, stamp);
        assert_eq!(fs::read_dir(&dir.0)?.count(), 1);
        Ok(())
    }

    #[test]
    fn nonregular_snapshot_and_lock_are_refused() -> Result<()> {
        let dir = Scratch::new("entry")?;
        let store = GoldenStore::open(&dir.0)?;
        for filename in [HEAD, LOCK] {
            let path = dir.0.join(filename);
            fs::create_dir(&path)?;
            let (h, pin, input) = example()?;
            let permit = WritePermit::new(true, pin, 0, 7, 100_000)?;
            let mut lib = Library::default();
            assert!(matches!(
                lib.commit_atomic(&store, permit, pin, &h, input),
                Err(StoreError::Kernel(Stop::Invalid))
            ));
            assert_eq!(lib.head(), 0);
            assert!(fs::symlink_metadata(&path)?.is_dir());
            fs::remove_dir(&path)?;
            if filename == HEAD {
                fs::remove_file(dir.0.join(LOCK))?;
            }
        }
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn reject_final_symlink_and_preserve_other_file() -> Result<()> {
        let dir = Scratch::new("link")?;
        let store = GoldenStore::open(&dir.0)?;
        let (h, pin, submission) = example()?;
        let other = dir.0.join("victim");
        fs::write(&other, b"unchanged")?;
        std::os::unix::fs::symlink(&other, dir.0.join(HEAD))?;
        let mut lib = Library::default();
        assert!(
            lib.commit_atomic(
                &store,
                WritePermit::new(true, pin, 0, 7, 100_000)?,
                pin,
                &h,
                submission
            )
            .is_err()
        );
        assert!(store.load(&h).is_err());
        assert_eq!(fs::read(&other)?, b"unchanged");
        Ok(())
    }
}
