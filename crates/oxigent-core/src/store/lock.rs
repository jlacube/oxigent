//! The session lock (C001-IF-010 §5; C001-REQ-0919, C001-NFR-008).
//!
//! A query that opens a session creates `<session-id>.lock` and takes an exclusive, non-blocking
//! OS lock on it (`flock` on Unix, `LockFileEx` on Windows). The lock is held until the
//! [`SessionLock`] is dropped; the OS releases it when the process dies, so a killed process never
//! leaves a stale lock. Locks are per open file, so two queries of one process exclude each other.

use std::fs::{File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

use super::dir::open_lock_file;

/// Why a session lock was not taken.
#[derive(Debug)]
pub enum LockError {
    /// Another holder has the lock: the session is in use (ERR-SES-002).
    InUse,
    /// The lock file could not be created or locked.
    Io(io::Error),
}

impl std::fmt::Display for LockError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InUse => f.write_str("the session is in use"),
            Self::Io(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for LockError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::InUse => None,
            Self::Io(e) => e.source(),
        }
    }
}

impl From<io::Error> for LockError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

/// A held session lock, released on drop.
#[derive(Debug)]
pub struct SessionLock {
    file: File,
    path: PathBuf,
}

impl SessionLock {
    /// Creates the lock file `path` (mode 0600, its directory 0700) and takes its lock without
    /// waiting.
    ///
    /// # Errors
    ///
    /// [`LockError::InUse`] when another holder has it; [`LockError::Io`] on any I/O error.
    pub fn try_acquire(path: &Path) -> Result<Self, LockError> {
        let file = open_lock_file(path)?;
        match file.try_lock() {
            Ok(()) => Ok(Self {
                file,
                path: path.to_path_buf(),
            }),
            Err(TryLockError::WouldBlock) => Err(LockError::InUse),
            Err(TryLockError::Error(e)) => Err(LockError::Io(e)),
        }
    }

    /// The lock file.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for SessionLock {
    fn drop(&mut self) {
        // Closing the file releases the lock as well; unlocking first makes it immediate.
        let _ = self.file.unlock();
    }
}
