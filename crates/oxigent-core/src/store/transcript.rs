//! Session transcripts (C001-COMP-007; C001-IF-009, C001-IF-010 §2 to §4; C001-T-067).
//!
//! A persisted session writes `projects/<key>/sessions/<session-id>.jsonl` under the storage
//! directory, keyed by the canonical primary working directory (C001-REQ-0906). The file and its
//! directories are created owner-only (C001-REQ-0907) at the first turn's setup, so a failure to
//! create them ends that turn with terminal reason `turn_setup_failed` (C001-REQ-0145; D-017).
//!
//! Every record is appended with one `write_all` of its line and a flush, on a blocking thread
//! (C001-REQ-0903, C001-NFR-008): a kill leaves at most the record being written incomplete, as a
//! final line without `\n`, which readers skip. The file is opened for each append, so a
//! transcript path that no longer names a file fails the next append instead of writing to a
//! replaced file.

use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use oxigent_protocol::{PermissionMode, SessionId};
use serde_json::Value;

use super::dir::{create_private_dir, private_file_options};
use super::key::{canonical_path, project_dir_blocking};
use super::record;
use crate::permission::mode::ModeState;

/// A transcript that could not be created or written.
#[derive(Debug)]
pub struct TranscriptError {
    /// The path that failed: the sessions directory or the transcript file.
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
    opened: OnceLock<Opened>,
    mode: Option<Arc<ModeState>>,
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
            opened: OnceLock::new(),
            mode: None,
        }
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

    /// Creates the transcript with its `session_start` record, its directories owner-only; a
    /// no-op once created.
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
        let cwd = canonical_path(&self.cwd).map_err(at(&self.cwd))?;
        let project = project_dir_blocking(&self.storage, &cwd).map_err(at(&self.storage))?;
        let sessions = project.join("sessions");
        create_private_dir(&sessions).map_err(at(&sessions))?;
        let path = sessions.join(format!("{}.jsonl", self.session_id));
        let mut file = private_file_options()
            .create_new(true)
            .write(true)
            .open(&path)
            .map_err(at(&path))?;
        file.write_all(&record::line(&record::session_start(self.session_id, &cwd)))
            .and_then(|()| file.flush())
            .map_err(at(&path))?;
        Ok(Opened { path, cwd })
    }

    /// Appends `records`, in order, each with one write and a flush (C001-REQ-0903).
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

fn append_blocking(path: &Path, records: &[Value]) -> io::Result<()> {
    let mut file = OpenOptions::new().append(true).open(path)?;
    for record in records {
        file.write_all(&record::line(record))?;
        file.flush()?;
    }
    Ok(())
}
