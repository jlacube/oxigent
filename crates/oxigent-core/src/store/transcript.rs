//! Session transcripts (C001-COMP-007; C001-IF-009, C001-IF-010 §2 to §4; C001-T-067).
//!
//! A persisted session writes `projects/<key>/sessions/<session-id>.jsonl` under the storage
//! directory, keyed by the canonical primary working directory (C001-REQ-0906). The file and its
//! directories are created owner-only (C001-REQ-0907) at the first turn's setup, so a failure to
//! create them ends that turn with terminal reason `turn_setup_failed` (C001-REQ-0145; D-017).
//!
//! The setup creates, in order, `projects/<key>/` with `project.json`, `sessions/`, the session
//! lock and the transcript with its `session_start` record (C001-IF-010 §1, §5). A failed setup is
//! retried at the next turn: the steps that create directories are idempotent, a lock already
//! taken is kept and its file never opened again, a file at the transcript's path that is no
//! transcript (C001-IF-010 §4) is removed, and a file that is a transcript is kept.
//!
//! Every record is appended with one `write_all` of its line and a flush, on a blocking thread
//! (C001-REQ-0903, C001-NFR-008): a kill leaves at most the record being written incomplete, as a
//! final line without `\n`, which readers skip. Before each append such a cut line is removed, so
//! that it never joins the next record (C001-IF-009). The file is opened for each append, so a
//! transcript path that no longer names a file fails the next append instead of writing to a
//! replaced file.

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use oxigent_protocol::{PermissionMode, SessionId};
use serde_json::Value;

use super::dir::{create_private_dir, private_file_options};
use super::key::{canonical_path, project_dir_blocking};
use super::lock::{LockError, SessionLock};
use super::record;
use crate::permission::mode::ModeState;

/// A transcript that could not be created or written.
#[derive(Debug)]
pub struct TranscriptError {
    /// The path that failed: a directory, the session lock file or the transcript file.
    pub path: PathBuf,
    /// The I/O error.
    pub source: io::Error,
}

impl std::fmt::Display for TranscriptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "cannot write the session transcript at {}: {}",
            self.path.display(),
            self.source
        )
    }
}

impl std::error::Error for TranscriptError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

/// Where the transcript lives once created.
#[derive(Debug, Clone)]
struct Opened {
    path: PathBuf,
    cwd: String,
}

/// The transcript of one persisted session.
pub struct Transcript {
    storage: PathBuf,
    cwd: PathBuf,
    session_id: SessionId,
    /// The session lock, once a setup has taken it; held until the session is dropped
    /// (C001-IF-010 §5 "After a failed setup").
    lock: Mutex<Option<SessionLock>>,
    opened: OnceLock<Opened>,
    mode: Option<Arc<ModeState>>,
    /// The records a fork copies at its setup (C001-T-070).
    fork: Option<super::fork::ForkSource>,
}

impl std::fmt::Debug for Transcript {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Transcript")
            .field("storage", &self.storage)
            .field("session_id", &self.session_id)
            .field("path", &self.opened.get().map(|o| &o.path))
            .finish_non_exhaustive()
    }
}

impl Transcript {
    /// The transcript of `session_id` for the primary working directory `cwd` under the storage
    /// directory `storage`; nothing is written until [`Transcript::open`].
    #[must_use]
    pub fn new(storage: &Path, cwd: &Path, session_id: SessionId) -> Self {
        Self {
            storage: storage.to_path_buf(),
            cwd: cwd.to_path_buf(),
            session_id,
            lock: Mutex::new(None),
            opened: OnceLock::new(),
            mode: None,
            fork: None,
        }
    }

    /// The transcript of a resumed or continued session, found by the lookup (C001-IF-010 §4):
    /// records are appended to it where it was found, and its recorded working directory goes
    /// into each `turn_end` record (C001-REQ-0929).
    #[must_use]
    pub fn found(storage: &Path, session: &super::lookup::FoundSession) -> Self {
        let this = Self::new(storage, Path::new(&session.cwd), session.session_id);
        let _ = this.opened.set(Opened {
            path: session.path.clone(),
            cwd: session.cwd.clone(),
        });
        this
    }

    /// Records the permission mode of `mode` in each `turn_end` record (C001-REQ-0904).
    #[must_use]
    pub fn with_mode(mut self, mode: Arc<ModeState>) -> Self {
        self.mode = Some(mode);
        self
    }

    /// The session ID.
    #[must_use]
    pub fn session_id(&self) -> SessionId {
        self.session_id
    }

    /// The transcript file, once created.
    #[must_use]
    pub fn path(&self) -> Option<&Path> {
        self.opened.get().map(|o| o.path.as_path())
    }

    /// The canonical primary working directory, once the transcript is created.
    #[must_use]
    pub fn canonical_cwd(&self) -> Option<&str> {
        self.opened.get().map(|o| o.cwd.as_str())
    }

    /// The mode in effect, or `fallback` when the transcript follows no mode state.
    #[must_use]
    pub fn mode_or(&self, fallback: &PermissionMode) -> PermissionMode {
        self.mode
            .as_ref()
            .map_or_else(|| fallback.clone(), |m| m.current())
    }

    /// Creates the session's files: the project directory, `sessions/`, the session lock and the
    /// transcript with its `session_start` record, owner-only (C001-IF-010 §1, §5); a no-op once
    /// the transcript exists. After a failure, the next call takes only the steps still missing.
    ///
    /// # Errors
    ///
    /// [`TranscriptError`] naming the directory or file that could not be created.
    pub async fn open(self: &Arc<Self>) -> Result<(), TranscriptError> {
        if self.opened.get().is_some() {
            return Ok(());
        }
        let this = Arc::clone(self);
        let opened = tokio::task::spawn_blocking(move || this.create_blocking())
            .await
            .map_err(|e| TranscriptError {
                path: self.storage.clone(),
                source: io::Error::other(e),
            })??;
        let _ = self.opened.set(opened);
        Ok(())
    }

    fn create_blocking(&self) -> Result<Opened, TranscriptError> {
        let at = |path: &Path| {
            let path = path.to_path_buf();
            move |source| TranscriptError { path, source }
        };
        let mut lock = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let cwd = canonical_path(&self.cwd).map_err(at(&self.cwd))?;
        let project = project_dir_blocking(&self.storage, &cwd).map_err(at(&self.storage))?;
        let sessions = project.join("sessions");
        create_private_dir(&sessions).map_err(at(&sessions))?;
        if lock.is_none() {
            let lock_path = sessions.join(format!("{}.lock", self.session_id));
            let taken = SessionLock::try_acquire(&lock_path).map_err(|e| TranscriptError {
                path: lock_path.clone(),
                source: match e {
                    LockError::InUse => io::Error::other("the session is in use"),
                    LockError::Io(e) => e,
                },
            })?;
            *lock = Some(taken);
        }
        let path = sessions.join(format!("{}.jsonl", self.session_id));
        let create = match existing(&path).map_err(at(&path))? {
            Existing::Transcript => false,
            Existing::Other => {
                fs::remove_file(&path).map_err(at(&path))?;
                true
            }
            Existing::Missing => true,
        };
        if create {
            let start = match &self.fork {
                Some(fork) => fork.session_start(self.session_id, &cwd),
                None => record::session_start(self.session_id, &cwd),
            };
            let mut file = private_file_options()
                .create_new(true)
                .write(true)
                .open(&path)
                .map_err(at(&path))?;
            file.write_all(&record::line(&start))
                .and_then(|()| file.flush())
                .map_err(at(&path))?;
        }
        // C001-T-070: a fork's setup is complete only once every record to copy is written; a
        // partial copy is completed at the next setup (C001-IF-010 §1).
        if let Some(fork) = &self.fork {
            super::fork::complete_copy_blocking(&path, self.session_id, fork).map_err(at(&path))?;
        }
        Ok(Opened { path, cwd })
    }

    /// Makes this new session the fork of `source`: its setup writes the `session_start` record
    /// with `forked_from`, then the copied records (C001-REQ-0921; C001-IF-010 §4).
    #[must_use]
    pub fn with_fork(mut self, source: super::fork::ForkSource) -> Self {
        self.fork = Some(source);
        self
    }

    /// As [`Transcript::append`], on the calling thread: the start of a resumed session appends
    /// the interrupted-call result before the session runs (C001-REQ-0917; C001-IF-010 §1).
    ///
    /// # Errors
    ///
    /// As [`Transcript::append`].
    pub fn append_now(&self, records: &[Value]) -> Result<(), TranscriptError> {
        let Some(opened) = self.opened.get() else {
            return Err(TranscriptError {
                path: self.storage.clone(),
                source: io::Error::new(io::ErrorKind::NotFound, "the transcript was not created"),
            });
        };
        append_blocking(&opened.path, records).map_err(|source| TranscriptError {
            path: opened.path.clone(),
            source,
        })
    }

    /// Appends `records`, in order, each with one write and a flush (C001-REQ-0903), after
    /// removing a final line without `\n` (C001-IF-009).
    ///
    /// # Errors
    ///
    /// [`TranscriptError`] naming the transcript; the records after the failed one are not
    /// written. Before [`Transcript::open`] it names the storage directory.
    pub async fn append(&self, records: Vec<Value>) -> Result<(), TranscriptError> {
        let Some(opened) = self.opened.get() else {
            return Err(TranscriptError {
                path: self.storage.clone(),
                source: io::Error::new(io::ErrorKind::NotFound, "the transcript was not created"),
            });
        };
        if records.is_empty() {
            return Ok(());
        }
        let path = opened.path.clone();
        let failed = path.clone();
        tokio::task::spawn_blocking(move || append_blocking(&path, &records))
            .await
            .map_err(io::Error::other)
            .and_then(|r| r)
            .map_err(|source| TranscriptError {
                path: failed,
                source,
            })
    }
}

/// What occupies the transcript's path before its creation.
enum Existing {
    /// Nothing, or something that is no regular file (whose creation then fails, naming it).
    Missing,
    /// A regular file whose first line is a complete `session_start` record (C001-IF-010 §4).
    Transcript,
    /// A regular file that is no transcript: empty, or without a complete first record.
    Other,
}

/// The longest first line read to judge a file; a `session_start` record is far shorter.
const FIRST_LINE_LIMIT: u64 = 64 * 1024;

fn existing(path: &Path) -> io::Result<Existing> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Existing::Missing),
        Err(e) => return Err(e),
        Ok(meta) if !meta.is_file() => return Ok(Existing::Missing),
        Ok(_) => {}
    }
    let mut first = Vec::new();
    BufReader::new(File::open(path)?)
        .take(FIRST_LINE_LIMIT)
        .read_until(b'\n', &mut first)?;
    Ok(match first.split_last() {
        Some((b'\n', line)) if record::is_session_start(line) => Existing::Transcript,
        _ => Existing::Other,
    })
}

fn append_blocking(path: &Path, records: &[Value]) -> io::Result<()> {
    let mut file = OpenOptions::new().read(true).write(true).open(path)?;
    cut_final_line(&mut file)?;
    file.seek(SeekFrom::End(0))?;
    for record in records {
        file.write_all(&record::line(record))?;
        file.flush()?;
    }
    Ok(())
}

/// Removes a final line without `\n` by truncating the file after its last `\n` (C001-IF-009).
fn cut_final_line(file: &mut File) -> io::Result<()> {
    let len = file.metadata()?.len();
    let mut end = len;
    let mut buf = [0u8; 4096];
    while end > 0 {
        let start = end.saturating_sub(buf.len() as u64);
        let chunk = &mut buf[..usize::try_from(end - start).unwrap_or(0)];
        file.seek(SeekFrom::Start(start))?;
        file.read_exact(chunk)?;
        if let Some(i) = chunk.iter().rposition(|b| *b == b'\n') {
            let keep = start + i as u64 + 1;
            if keep < len {
                file.set_len(keep)?;
            }
            return Ok(());
        }
        end = start;
    }
    if len > 0 {
        file.set_len(0)?;
    }
    Ok(())
}
