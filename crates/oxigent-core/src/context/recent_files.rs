//! The files the file tools used most recently (C001-REQ-1008; C001-T-075).
//!
//! Each successful Read, Write or Edit call moves its file to the most recent place; a file used
//! several times holds one place. After a compaction the 5 most recent come back with their
//! current content, a file larger than 20 000 bytes as its path only, a file gone since its last
//! use not at all. 20 000 bytes stand for 5 000 tokens at 4 bytes per token (parity notes).

use std::path::{Path, PathBuf};

/// The number of files re-injected after a compaction.
pub const MAX_FILES: usize = 5;

/// The largest file re-injected with its content, in bytes.
pub const MAX_BYTES: u64 = 20_000;

/// The recently used files of a session, least recent first.
#[derive(Debug, Clone, Default)]
pub struct RecentFiles {
    order: Vec<PathBuf>,
}

impl RecentFiles {
    /// Marks `path` as the most recently used file.
    pub fn touch(&mut self, path: PathBuf) {
        self.order.retain(|p| *p != path);
        self.order.push(path);
    }

    /// The `MAX_FILES` most recently used files, least recent first.
    #[must_use]
    pub fn latest(&self) -> &[PathBuf] {
        &self.order[self.order.len().saturating_sub(MAX_FILES)..]
    }
}

/// What a recently used file contributes to the compacted conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reinjected {
    /// Its current content.
    Content(String),
    /// Larger than [`MAX_BYTES`], or not UTF-8: its path only.
    PathOnly,
}

/// The current state of `path`: `None` when it no longer exists or cannot be read as a file.
/// The size is checked before any byte is read, so a file that grew large is never loaded.
#[must_use]
pub fn current(path: &Path) -> Option<Reinjected> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    if meta.len() > MAX_BYTES {
        return Some(Reinjected::PathOnly);
    }
    let bytes = std::fs::read(path).ok()?;
    Some(String::from_utf8(bytes).map_or(Reinjected::PathOnly, Reinjected::Content))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_used_again_moves_to_the_most_recent_place() {
        let mut recent = RecentFiles::default();
        for name in ["f1", "f1", "f2", "f3", "f1", "f4", "f5", "f6"] {
            recent.touch(PathBuf::from(name));
        }
        let latest: Vec<&str> = recent
            .latest()
            .iter()
            .map(|p| p.to_str().unwrap())
            .collect();
        assert_eq!(latest, ["f3", "f1", "f4", "f5", "f6"]);
    }
}
