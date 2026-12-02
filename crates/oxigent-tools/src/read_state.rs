//! Which files the session has read (C001-T-055; C001-IF-012 §4 "Read state", C001-REQ-0418,
//! C001-REQ-0429): shared by the Read, Write and Edit tools of one session.
//!
//! A Read that returns the whole requested content marks the file's canonical path as read, with
//! a hash of the content and the modification time seen; a partial view marks it as partially
//! seen. Write and Edit check these marks (C001-T-057, C001-T-058).

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::SystemTime;

/// How a file was seen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadMark {
    /// Whether only part of the file was shown.
    pub partial: bool,
    /// A hash of the file's bytes when it was read.
    pub hash: u64,
    /// The modification time seen.
    pub modified: Option<SystemTime>,
}

/// The read state of one session.
#[derive(Debug, Default)]
pub struct ReadState {
    marks: Mutex<HashMap<String, ReadMark>>,
}

/// The key of `path`: its canonical form, or the path itself when it cannot be resolved.
#[must_use]
pub fn key(path: &Path) -> String {
    std::fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .display()
        .to_string()
}

/// A hash of `bytes`.
#[must_use]
pub fn hash(bytes: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    bytes.hash(&mut h);
    h.finish()
}

impl ReadState {
    /// Records a read of `path` with content `bytes`.
    pub fn record(&self, path: &Path, bytes: &[u8], partial: bool) {
        let modified = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        let mark = ReadMark {
            partial,
            hash: hash(bytes),
            modified,
        };
        let mut marks = self.marks.lock().unwrap_or_else(PoisonError::into_inner);
        // A whole read is not downgraded by a later partial view of unchanged content.
        if let Some(old) = marks.get(&key(path))
            && !old.partial
            && partial
            && old.hash == mark.hash
        {
            return;
        }
        marks.insert(key(path), mark);
    }

    /// The mark of `path`, if the session has read it.
    #[must_use]
    pub fn get(&self, path: &Path) -> Option<ReadMark> {
        self.marks
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&key(path))
            .cloned()
    }
}
