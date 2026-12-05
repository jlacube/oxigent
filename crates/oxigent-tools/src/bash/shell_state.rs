//! The session's current directory for Bash commands (C001-T-052; C001-IF-012 §9 "Directory
//! carry-over").
//!
//! | Outcome | Exit code | Next start directory | Notice |
//! |---|---|---|---|
//! | directory report inside the working directories | 0 | the reported directory | none |
//! | directory report inside the working directories | non-zero | unchanged | none |
//! | directory report outside the working directories | any | the primary working directory | yes |
//! | bad report | any | the primary working directory | yes |
//! | no report (or a call the runtime stopped) | any | unchanged | none |

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use super::epilogue::Report;

/// The notice of a reset (C001-REQ-0513).
#[must_use]
pub fn notice(dir: &Path) -> String {
    format!("Shell cwd was reset to {}", dir.display())
}

/// The next start directory of a call that started in `start` and whether the result gets the
/// reset notice.
#[must_use]
pub fn next(
    start: &Path,
    primary: &Path,
    exit_code: i32,
    report: &Report,
    inside: &dyn Fn(&Path) -> bool,
) -> (PathBuf, bool) {
    match report {
        Report::None => (start.to_path_buf(), false),
        Report::Bad => (primary.to_path_buf(), true),
        Report::Directory(dir) if !inside(dir) => (primary.to_path_buf(), true),
        Report::Directory(dir) if exit_code == 0 => (dir.clone(), false),
        Report::Directory(_) => (start.to_path_buf(), false),
    }
}

/// The current directory of one session's Bash commands.
#[derive(Debug, Default)]
pub struct ShellState {
    current: Mutex<Option<PathBuf>>,
}

impl ShellState {
    /// The directory the next command starts in: the carried-over one, else `primary`
    /// (C001-REQ-0509).
    #[must_use]
    pub fn start_dir(&self, primary: &Path) -> PathBuf {
        self.current
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
            .unwrap_or_else(|| primary.to_path_buf())
    }

    /// The carried-over directory, if any.
    #[must_use]
    pub fn current(&self) -> Option<PathBuf> {
        self.current
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Sets the directory the next command starts in.
    pub fn set(&self, dir: PathBuf) {
        *self.current.lock().unwrap_or_else(PoisonError::into_inner) = Some(dir);
    }
}

/// Whether `dir` lies inside `primary`, compared on physical paths, without regard to case on
/// Windows and macOS: the rule when no permission engine gives the working directories.
#[must_use]
pub fn inside_primary(primary: &Path, dir: &Path) -> bool {
    let canon = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let fold = |p: PathBuf| {
        let text = p.display().to_string();
        if cfg!(any(windows, target_os = "macos")) {
            text.to_lowercase()
        } else {
            text
        }
    };
    let (root, d) = (fold(canon(primary)), fold(canon(dir)));
    let sep = std::path::MAIN_SEPARATOR;
    d == root || d.starts_with(&format!("{}{sep}", root.trim_end_matches(sep)))
}
