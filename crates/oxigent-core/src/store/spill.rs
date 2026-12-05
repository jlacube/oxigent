//! Spill directories (C001-T-054, C001-T-071; C001-IF-010 §7).
//!
//! A persisted session spills into `projects/<key>/spill/<session-id>/` under the storage
//! directory, created on the first spill with owner-only modes (0700 directories, 0600 files on
//! Unix). With persistence off a query spills into `oxigent-spill-<16 random hex>` under the
//! system temporary directory, created on the first spill with the same modes and removed with
//! its content when the query ends: completion, close, cancellation or drop (C001-REQ-0926,
//! C001-REQ-0927).

use std::hash::BuildHasher;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

use oxigent_protocol::SessionId;

/// Called once with the directory when it is created: the read grant of step 1a.
pub type OnCreate = Box<dyn Fn(&Path) + Send + Sync>;

/// Where the spill files of a session go.
#[derive(Debug)]
enum Place {
    /// Under the storage directory, kept after the session (C001-IF-010 §9).
    Persistent {
        storage: PathBuf,
        cwd: PathBuf,
        session_id: SessionId,
    },
    /// A per-query directory under the system temporary directory, removed at the query's end.
    Temporary { dir: PathBuf },
}

/// The spill directory of one session.
pub struct SpillDir {
    place: Place,
    created: OnceLock<PathBuf>,
    on_create: std::sync::Mutex<Option<OnCreate>>,
}

impl std::fmt::Debug for SpillDir {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SpillDir")
            .field("place", &self.place)
            .field("created", &self.created.get())
            .finish_non_exhaustive()
    }
}

impl SpillDir {
    /// The persistent spill directory of `session_id` for the project of `cwd` under `storage`.
    #[must_use]
    pub fn persistent(storage: &Path, cwd: &Path, session_id: SessionId) -> Self {
        Self::at(Place::Persistent {
            storage: storage.to_path_buf(),
            cwd: cwd.to_path_buf(),
            session_id,
        })
    }

    /// The per-query directory of a query whose persistence is off: `oxigent-spill-<16 random
    /// hex>` under [`std::env::temp_dir`], distinct for every query (C001-REQ-0926). Nothing is
    /// created before the first spill.
    #[must_use]
    pub fn temporary() -> Self {
        Self::at(Place::Temporary {
            dir: std::env::temp_dir().join(format!("oxigent-spill-{:016x}", random_u64())),
        })
    }

    fn at(place: Place) -> Self {
        Self {
            place,
            created: OnceLock::new(),
            on_create: std::sync::Mutex::new(None),
        }
    }

    /// Whether this is the per-query directory of a query whose persistence is off.
    #[must_use]
    pub fn is_temporary(&self) -> bool {
        matches!(self.place, Place::Temporary { .. })
    }

    /// The directory once created by a spill.
    #[must_use]
    pub fn created(&self) -> Option<&Path> {
        self.created.get().map(PathBuf::as_path)
    }

    /// Calls `hook` with the directory when it is created (the permission engine's read grant of
    /// step 1a, C001-REQ-0324).
    pub fn on_create(&self, hook: OnCreate) {
        *self
            .on_create
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(hook);
    }

    /// The directory, created on first use with owner-only modes. Blocking: it writes the file
    /// system.
    ///
    /// # Errors
    ///
    /// The I/O error of the creation.
    pub fn dir(&self) -> io::Result<PathBuf> {
        if let Some(dir) = self.created.get() {
            return Ok(dir.clone());
        }
        let dir = match &self.place {
            Place::Persistent {
                storage,
                cwd,
                session_id,
            } => {
                let canonical = crate::store::key::canonical_path(cwd)?;
                let project = crate::store::key::project_dir_blocking(storage, &canonical)?;
                project.join("spill").join(session_id.to_string())
            }
            Place::Temporary { dir } => dir.clone(),
        };
        // Modes set at creation, never by a later chmod (C001-IF-010 §2, C001-REQ-0907).
        crate::store::dir::create_private_dir(&dir)?;
        let dir = self.created.get_or_init(|| dir).clone();
        if let Some(hook) = self
            .on_create
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take()
        {
            hook(&dir);
        }
        Ok(dir)
    }

    /// Writes `bytes` to the file `name` of the directory (mode 0600 on Unix); returns its path.
    ///
    /// # Errors
    ///
    /// The I/O error of the write.
    pub fn write(&self, name: &str, bytes: &[u8]) -> io::Result<PathBuf> {
        let path = self.dir()?.join(sanitise(name));
        let mut options = crate::store::dir::private_file_options();
        options.write(true).create(true).truncate(true);
        io::Write::write_all(&mut options.open(&path)?, bytes)?;
        Ok(path)
    }

    /// Removes a per-query directory with its content (C001-REQ-0927); a persistent directory is
    /// kept. Called when the session ends, and again on drop; a directory already gone is no
    /// error. Blocking: it writes the file system.
    pub fn remove(&self) {
        if let (Place::Temporary { dir }, Some(_)) = (&self.place, self.created.get()) {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

impl Drop for SpillDir {
    fn drop(&mut self) {
        self.remove();
    }
}

/// 64 bits unique in practice: a SipHash, under the randomly keyed hasher of the standard
/// library, of a process-wide counter, the time and the process ID.
fn random_u64() -> u64 {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let count = COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    std::collections::hash_map::RandomState::new().hash_one((count, nanos, std::process::id()))
}

/// A file name from `name`: ASCII letters, digits, `-`, `_` and `.` kept, anything else `_`, and
/// never a name that walks out of the directory.
#[must_use]
pub fn sanitise(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_start_matches('.');
    if trimmed.is_empty() {
        "spill".to_owned()
    } else {
        trimmed.to_owned()
    }
}
