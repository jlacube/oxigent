//! Project context (C001-REQ-1107 to C001-REQ-1112; C001-IF-010 §8; C001-T-073).
//!
//! At session start the context is assembled, in order, from the user memory file
//! `<storage dir>/CLAUDE.md` when the user source is enabled, then, for each directory from the
//! filesystem root down to the working directory, `CLAUDE.md` and `.claude/CLAUDE.md` when the
//! project source is enabled, followed by `CLAUDE.local.md` when the local source is enabled. It is
//! delivered as a context block ahead of the first user prompt, not in the system prompt
//! (C001-REQ-1108). When a file tool touches a file in a subdirectory of the working directory, the
//! files of each directory on the way that the session has not loaded yet are added before the
//! next request (C001-REQ-1110).
//!
//! Claude Code's user-level file `<home>/.claude/CLAUDE.md` is never read, whatever the walk that
//! reaches it, and no managed-policy path is ever visited: the loader opens only the files above
//! (C001-REQ-1111). A file that cannot be read or is not UTF-8 is skipped with the warning
//! `context.file_unreadable` (C001-REQ-1112). Block-level HTML comments are removed from each file
//! (C001-REQ-1109).

use std::collections::HashSet;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use oxigent_protocol::{DiagnosticCode, DiagnosticLevel};

use crate::diagnostics::Diagnostics;

/// The settings sources whose context files are loaded (C001-REQ-1107, C001-REQ-0802).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // three independent sources
pub struct Sources {
    /// The user memory file.
    pub user: bool,
    /// `CLAUDE.md` and `.claude/CLAUDE.md`.
    pub project: bool,
    /// `CLAUDE.local.md`.
    pub local: bool,
}

/// The project-context loader of one session.
pub struct ContextLoader {
    /// The working directory as the session states it.
    cwd: PathBuf,
    /// Its canonical form, for comparisons.
    canonical_cwd: Option<PathBuf>,
    /// The user memory file, when the user source is enabled and a storage directory exists.
    user_file: Option<PathBuf>,
    /// The canonical form of Claude Code's user-level file, when it exists.
    excluded: Option<PathBuf>,
    /// The `.claude/CLAUDE.md` path of the home directory, as spelled from the home directory.
    excluded_spelled: Option<PathBuf>,
    sources: Sources,
    diagnostics: Diagnostics,
    /// The canonical subdirectories already loaded on demand.
    loaded: Mutex<HashSet<PathBuf>>,
}

impl std::fmt::Debug for ContextLoader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ContextLoader")
            .field("cwd", &self.cwd)
            .field("sources", &self.sources)
            .finish_non_exhaustive()
    }
}

impl ContextLoader {
    /// The loader for the working directory `cwd`, the home directory `home` and the storage
    /// directory `storage` (the user memory file is `<storage>/CLAUDE.md`).
    #[must_use]
    pub fn new(
        cwd: &Path,
        home: Option<&Path>,
        storage: Option<&Path>,
        sources: Sources,
        diagnostics: Diagnostics,
    ) -> Self {
        let excluded_spelled = home.map(|h| h.join(".claude").join("CLAUDE.md"));
        Self {
            cwd: cwd.to_path_buf(),
            canonical_cwd: std::fs::canonicalize(cwd).ok(),
            user_file: storage
                .filter(|_| sources.user)
                .map(|s| s.join("CLAUDE.md")),
            excluded: excluded_spelled
                .as_deref()
                .and_then(|p| std::fs::canonicalize(p).ok()),
            excluded_spelled,
            sources,
            diagnostics,
            loaded: Mutex::new(HashSet::new()),
        }
    }

    /// The files of one directory for the enabled sources, in order.
    fn directory_files(&self, dir: &Path) -> Vec<PathBuf> {
        let mut files = Vec::new();
        if self.sources.project {
            files.push(dir.join("CLAUDE.md"));
            files.push(dir.join(".claude").join("CLAUDE.md"));
        }
        if self.sources.local {
            files.push(dir.join("CLAUDE.local.md"));
        }
        files
    }

    /// The files read at session start, in order, existing or not (C001-REQ-1107).
    #[must_use]
    pub fn start_candidates(&self) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = self.user_file.iter().cloned().collect();
        let ancestors: Vec<&Path> = self.cwd.ancestors().collect();
        for dir in ancestors.into_iter().rev() {
            files.extend(self.directory_files(dir));
        }
        files.retain(|f| !self.is_excluded(f));
        files
    }

    /// Whether `file` is Claude Code's user-level file (C001-REQ-1111).
    fn is_excluded(&self, file: &Path) -> bool {
        if self.excluded_spelled.as_deref() == Some(file) {
            return true;
        }
        match (&self.excluded, std::fs::canonicalize(file)) {
            (Some(excluded), Ok(canonical)) => *excluded == canonical,
            _ => false,
        }
    }

    /// Forgets the subdirectories loaded on demand: after a compaction their context is gone
    /// from the conversation and loads again on the next file use (C001-REQ-1009).
    pub fn forget_subdirectories(&self) {
        self.loaded
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
    }

    /// The project context of the session start, read from disk at each call; `None` when no
    /// file contributes. A compaction calls it again (C001-REQ-1007).
    #[must_use]
    pub fn at_start(&self) -> Option<String> {
        self.render(&self.start_candidates())
    }

    /// The context added when a file tool touched `file` (relative to the working directory or
    /// absolute): the files of each directory between the working directory and the file's
    /// directory, that directory included, not loaded yet (C001-REQ-1110). `None` for a file
    /// directly in the working directory or outside it, and when no file contributes.
    #[must_use]
    pub fn on_touch(&self, file: &Path) -> Option<String> {
        let canonical_cwd = self.canonical_cwd.as_ref()?;
        let absolute = if file.is_absolute() {
            file.to_path_buf()
        } else {
            self.cwd.join(file)
        };
        let dir = absolute.parent()?;
        let dir = std::fs::canonicalize(dir).unwrap_or_else(|_| normalize(dir));
        let relative = dir.strip_prefix(canonical_cwd).ok()?;
        let mut files = Vec::new();
        let mut canonical = canonical_cwd.clone();
        let mut spelled = self.cwd.clone();
        {
            let mut loaded = self.loaded.lock().unwrap_or_else(PoisonError::into_inner);
            for part in relative.components() {
                let Component::Normal(name) = part else {
                    return None;
                };
                canonical.push(name);
                spelled.push(name);
                if loaded.insert(canonical.clone()) {
                    files.extend(self.directory_files(&spelled));
                }
            }
        }
        files.retain(|f| !self.is_excluded(f));
        self.render(&files)
    }

    /// The text of the files that exist, read and stripped, each under a line naming it; files
    /// that cannot be read or are not UTF-8 are skipped with a warning.
    fn render(&self, files: &[PathBuf]) -> Option<String> {
        let mut parts = Vec::new();
        for file in files {
            match read(file) {
                Ok(None) => {}
                Ok(Some(text)) => {
                    let stripped = strip_block_comments(&text);
                    if !stripped.trim().is_empty() {
                        parts.push(format!(
                            "Contents of {}:\n\n{}",
                            file.display(),
                            stripped.trim_end()
                        ));
                    }
                }
                Err(_) => self.diagnostics.emit(
                    DiagnosticLevel::Warning,
                    Some(DiagnosticCode::ContextFileUnreadable),
                    format!("{}: unreadable or not UTF-8, skipped", file.display()),
                ),
            }
        }
        (!parts.is_empty()).then(|| parts.join("\n\n"))
    }
}

/// The file's text; `None` when it does not exist (skipped silently, C001-REQ-1107).
fn read(file: &Path) -> io::Result<Option<String>> {
    match std::fs::metadata(file) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
        Ok(meta) if meta.is_dir() => return Ok(None),
        Ok(_) => {}
    }
    let bytes = std::fs::read(file)?;
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// `path` with `.` removed and `..` applied, without touching the file system.
fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

/// Whether `line` opens or closes a fenced code block: up to three spaces, then at least three
/// backticks or tildes. Returns the fence character and its length.
fn fence(line: &str) -> Option<(char, usize)> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let rest = &line[indent..];
    let c = rest.chars().next().filter(|c| *c == '`' || *c == '~')?;
    let n = rest.chars().take_while(|x| *x == c).count();
    (n >= 3).then_some((c, n))
}

/// Removes every block-level HTML comment (C001-REQ-1109): from a `<!--` that starts a line after
/// at most three spaces of indentation, outside a fenced code block, through the first `-->` after
/// it. Inline comments, comments in fenced or indented code and a `<!--` without a `-->` after it
/// are kept; text after the closing `-->` on its line stays. A line left blank by a removal is
/// dropped.
#[must_use]
pub fn strip_block_comments(text: &str) -> String {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut out: Vec<String> = Vec::with_capacity(lines.len());
    let mut open_fence: Option<(char, usize)> = None;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if let Some((c, n)) = open_fence {
            if fence(line).is_some_and(|(fc, fnum)| {
                fc == c && fnum >= n && line.trim_start().trim_start_matches(c).trim().is_empty()
            }) {
                open_fence = None;
            }
            out.push(line.to_owned());
            i += 1;
            continue;
        }
        if let Some(f) = fence(line) {
            open_fence = Some(f);
            out.push(line.to_owned());
            i += 1;
            continue;
        }
        let indent = line.len() - line.trim_start_matches(' ').len();
        if indent <= 3 && line[indent..].starts_with("<!--") {
            // The first `-->` after the opening marker, on this line or a later one.
            let mut end = None;
            for (j, candidate) in lines.iter().enumerate().skip(i) {
                let from = if j == i { indent + 4 } else { 0 };
                if let Some(at) = candidate.get(from..).and_then(|s| s.find("-->")) {
                    end = Some((j, from + at + 3));
                    break;
                }
            }
            if let Some((j, after)) = end {
                let kept = format!("{}{}", &line[..indent], &lines[j][after..]);
                if !kept.trim().is_empty() {
                    out.push(kept);
                }
                i = j + 1;
                continue;
            }
        }
        out.push(line.to_owned());
        i += 1;
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_comments_are_removed_and_the_rest_kept() {
        let cases = [
            ("Line A\n<!-- maintainer note -->\nLine B", "Line A\nLine B"),
            (
                "Keep me\n<!--\nHIDDEN-1\nHIDDEN-2\n-->\nKeep me too",
                "Keep me\nKeep me too",
            ),
            ("<!-- top -->\nBody rule\n<!-- bottom -->", "Body rule"),
            ("Rule A\n   <!-- GONE -->\nRule B", "Rule A\nRule B"),
            ("<!-- GONE --> KEPT-TAIL\nRule B", " KEPT-TAIL\nRule B"),
            (
                "Use tabs <!-- INLINE-KEPT --> always",
                "Use tabs <!-- INLINE-KEPT --> always",
            ),
            (
                "Rule A\n\n    <!-- CODE-KEPT -->\nRule B",
                "Rule A\n\n    <!-- CODE-KEPT -->\nRule B",
            ),
            (
                "~~~\n<!-- FENCE-KEPT -->\n~~~",
                "~~~\n<!-- FENCE-KEPT -->\n~~~",
            ),
            (
                "Rule A\n<!-- OPEN-KEPT\nRule B",
                "Rule A\n<!-- OPEN-KEPT\nRule B",
            ),
        ];
        for (input, expected) in cases {
            assert_eq!(strip_block_comments(input), expected, "{input:?}");
        }
    }

    #[test]
    fn normalize_applies_parent_components() {
        assert_eq!(
            normalize(Path::new("/w/src/../../other/y.rs")),
            PathBuf::from("/other/y.rs")
        );
    }
}
