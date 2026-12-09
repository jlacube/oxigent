//! The Git Bash session query and the mapping of Git Bash paths without a drive (Windows; C001-IF-011
//! §8 "Git Bash paths without a drive" and "`~` in Bash words"; defects D-021, D-022, D-038;
//! C001-REQ-0773, C001-REQ-0774).
//!
//! The session's Git Bash prints its `HOME` and its mount table once per session
//! ([`SessionQuery`]); [`parse`] reads that output as item 3 states and [`SessionPaths::map`]
//! maps an absolute Git Bash path through the table as item 2 states. Linux and macOS have no
//! query (item 8).

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use oxigent_protocol::DiagnosticLevel;
use tokio::sync::OnceCell;
use tokio_util::sync::CancellationToken;

use crate::diagnostics::Diagnostics;
use crate::process::runner::{Ended, RunCommand, run};
use crate::process::shell::SessionShell;

/// The fixed script of the session query (item 3): shell builtins only; the `HOME` record, then
/// `/proc/mounts` copied to standard output.
pub const QUERY: &str = r#"if [ "${HOME+set}" = set ]; then printf 'H%s\0' "$HOME"; else printf 'U\0'; fi; while IFS= read -r l || [ -n "$l" ]; do printf '%s\n' "$l"; done < /proc/mounts"#;

/// The time limit of the session query (item 5).
pub const QUERY_LIMIT: Duration = Duration::from_millis(10_000);

/// One mount of the table, decoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mount {
    /// The Windows path, written with `/` (`C:/Program Files/Git`).
    pub windows: String,
    /// The mount point (`/`, `/tmp`).
    pub point: String,
}

/// The output of a session query: the shell's `HOME` and its mount table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionPaths {
    /// `HOME` as the shell holds it; `None` when it is not set.
    pub home: Option<String>,
    /// The mounts, in the order of the table.
    pub mounts: Vec<Mount>,
}

/// Reads the output of the session query (item 3). `None` when the output is not available
/// (item 6): no `HOME` record, a mount line that more than one split fits, or no entry for `/`.
#[must_use]
pub fn parse(output: &[u8]) -> Option<SessionPaths> {
    let (home, rest) = match output.split_first()? {
        (b'H', rest) => {
            let end = rest.iter().position(|&b| b == 0)?;
            (
                Some(String::from_utf8_lossy(&rest[..end]).into_owned()),
                &rest[end + 1..],
            )
        }
        (b'U', [0, rest @ ..]) => (None, rest),
        _ => return None,
    };
    let text = String::from_utf8_lossy(rest);
    let mut mounts = Vec::new();
    for line in text.lines() {
        match mount_line(line) {
            Line::Skipped => {}
            Line::Ambiguous => return None,
            Line::Mount(mount) => mounts.push(mount),
        }
    }
    mounts
        .iter()
        .any(|m| m.point == "/")
        .then_some(SessionPaths { home, mounts })
}

enum Line {
    Skipped,
    Ambiguous,
    Mount(Mount),
}

/// One mount line, in the three steps of item 3 (Q-mountparse-01).
fn mount_line(line: &str) -> Line {
    // Fixed fields: the last four, none of which holds a space.
    if line.split(' ').count() < 6 {
        return Line::Skipped;
    }
    let Some(rest) = line.rsplitn(5, ' ').nth(4) else {
        return Line::Skipped;
    };
    // Split: at a space followed by `/`, a drive or UNC path on the left.
    let fits: Vec<usize> = rest
        .match_indices(" /")
        .map(|(i, _)| i)
        .filter(|&i| is_drive_or_unc(&rest[..i]))
        .collect();
    match fits.as_slice() {
        [] => Line::Skipped,
        [i] => Line::Mount(Mount {
            windows: unescape(&rest[..*i]),
            point: unescape(&rest[i + 1..]),
        }),
        _ => Line::Ambiguous,
    }
}

/// Whether `text` is a drive path (`C:`, `C:/x`) or a UNC path (`//host/share`).
fn is_drive_or_unc(text: &str) -> bool {
    let bytes = text.as_bytes();
    let drive = bytes.len() >= 2
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes.len() == 2 || matches!(bytes[2], b'/' | b'\\'));
    drive || text.starts_with("//") || text.starts_with(r"\\")
}

/// Replaces `\040`, `\011`, `\012` and `\134` by the character each stands for.
fn unescape(text: &str) -> String {
    text.replace(r"\040", " ")
        .replace(r"\011", "\t")
        .replace(r"\012", "\n")
        .replace(r"\134", "\\")
}

impl SessionPaths {
    /// The Windows path, written with `/`, of the absolute Git Bash path `path` without a drive
    /// (item 2): `.` and `..` resolved textually, then the longest mount point by whole
    /// components, compared without regard to case. `None` for a path at or below `/dev` or
    /// `/proc`, which names no file on disk.
    #[must_use]
    pub fn map(&self, path: &str) -> Option<String> {
        let mut parts: Vec<&str> = Vec::new();
        for part in path.split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    parts.pop();
                }
                _ => parts.push(part),
            }
        }
        if parts
            .first()
            .is_some_and(|p| p.eq_ignore_ascii_case("dev") || p.eq_ignore_ascii_case("proc"))
        {
            return None;
        }
        let (mount, used) = self
            .mounts
            .iter()
            .filter_map(|m| {
                let point: Vec<&str> = m.point.split('/').filter(|p| !p.is_empty()).collect();
                let fits = point.len() <= parts.len()
                    && point
                        .iter()
                        .zip(&parts)
                        .all(|(a, b)| a.to_lowercase() == b.to_lowercase());
                fits.then_some((m, point.len()))
            })
            .max_by_key(|(_, used)| *used)?;
        let mut out = mount.windows.trim_end_matches('/').to_owned();
        if parts.len() == used && out.ends_with(':') {
            out.push('/');
        }
        for part in &parts[used..] {
            out.push('/');
            out.push_str(part);
        }
        Some(out)
    }
}

/// Whether `text` is an absolute Git Bash path without a drive (item 1): it starts with `/` and
/// is neither a drive form (`/c`, `/c/dir`) nor a UNC form (`//host/share`).
#[must_use]
pub fn needs_table(text: &str) -> bool {
    text.starts_with('/') && !text.starts_with("//") && super::path::from_git_bash(text).is_none()
}

/// The session query of one session (item 5): run at the first check that needs it, its output
/// kept for the session. A run that is dropped (an interrupted turn) keeps nothing, so the next
/// check runs it again; a run that fails keeps "not available" for the session.
#[derive(Debug)]
pub struct SessionQuery {
    shell: Arc<SessionShell>,
    env: Vec<(OsString, OsString)>,
    cwd: PathBuf,
    diagnostics: Diagnostics,
    output: OnceCell<Option<Arc<SessionPaths>>>,
}

impl SessionQuery {
    /// The query of a session whose Bash tool uses `shell`, with the environment `env` of the
    /// tool's commands (C001-IF-001 §11), started in `cwd`.
    #[must_use]
    pub fn new(
        shell: Arc<SessionShell>,
        env: Vec<(OsString, OsString)>,
        cwd: PathBuf,
        diagnostics: Diagnostics,
    ) -> Self {
        Self {
            shell,
            env,
            cwd,
            diagnostics,
            output: OnceCell::new(),
        }
    }

    /// A query whose output is already known, for tests.
    #[must_use]
    pub fn known(paths: Option<SessionPaths>) -> Self {
        let query = Self::new(
            Arc::new(SessionShell::new(
                None,
                crate::process::shell::HostEnv::default(),
            )),
            Vec::new(),
            PathBuf::new(),
            Diagnostics::disabled(),
        );
        let _ = query.output.set(paths.map(Arc::new));
        query
    }

    /// The output, if a run has finished.
    #[must_use]
    pub fn cached(&self) -> Option<Option<Arc<SessionPaths>>> {
        self.output.get().cloned()
    }

    /// The output, running the query first when no run has finished.
    pub async fn get(&self) -> Option<Arc<SessionPaths>> {
        self.output
            .get_or_init(|| async {
                let paths = self.run().await;
                if paths.is_none() {
                    self.diagnostics.emit(
                        DiagnosticLevel::Debug,
                        None,
                        "the Git Bash session query gave no output: Git Bash paths without a \
                         drive and ~ words cannot be resolved in this session"
                            .to_owned(),
                    );
                }
                paths.map(Arc::new)
            })
            .await
            .clone()
    }

    async fn run(&self) -> Option<SessionPaths> {
        let shell = self.shell.get().ok()?;
        let env = self
            .env
            .iter()
            .filter(|(k, _)| k != "BASH_ENV" && k != "ENV")
            .cloned()
            .collect();
        let command = RunCommand {
            program: shell.path.clone(),
            args: ["--noprofile", "--norc", "-c", QUERY]
                .into_iter()
                .map(OsString::from)
                .collect(),
            cwd: self.cwd.clone(),
            env: Some(env),
            raw_arg: None,
        };
        let finished = run(&command, Some(QUERY_LIMIT), &CancellationToken::new())
            .await
            .ok()?;
        match finished.ended {
            Ended::Exited(status) if status.success() => parse(&finished.stdout),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)] // test code (C001-T-018)

    use super::*;

    fn paths(output: &str) -> Option<SessionPaths> {
        parse(output.as_bytes())
    }

    const GIT: &str = "C:/Program Files/Git / ntfs binary,noacl,auto 1 1\n\
        C:/Users/u/AppData/Local/Temp /tmp ntfs binary,noacl,posix=0,usertemp 0 0\n\
        C: /c ntfs binary,noacl,posix=0,user,noumount,auto 1 1\n";

    /// Item 3: the records, the raw-space split, the escapes, skipped and ambiguous lines.
    #[test]
    fn session_query_output_is_read_as_item_3_states() {
        let p = paths(&format!("H/c/Users/u\0{GIT}")).unwrap();
        assert_eq!(p.home.as_deref(), Some("/c/Users/u"));
        assert_eq!(
            p.mounts[0],
            Mount {
                windows: "C:/Program Files/Git".to_owned(),
                point: "/".to_owned()
            }
        );
        assert_eq!(p.mounts[2].windows, "C:");
        // A HOME with spaces and a line feed is read whole.
        let p = paths(&format!("H/c/my home\nx\0{GIT}")).unwrap();
        assert_eq!(p.home.as_deref(), Some("/c/my home\nx"));
        assert_eq!(paths(&format!("U\0{GIT}")).unwrap().home, None);
        // Escapes are decoded after the split.
        let p = paths(
            "U\0C:/Program\\040Files/Git / ntfs binary 1 1\nC:/a\\134b /x\\011y\\012z ntfs b 0 0\n",
        )
        .unwrap();
        assert_eq!(p.mounts[0].windows, "C:/Program Files/Git");
        assert_eq!(p.mounts[1].windows, "C:/a\\b");
        assert_eq!(p.mounts[1].point, "/x\ty\nz");
        // An escaped space never makes a second split fit.
        let p = paths("U\0C:/a\\040/b / ntfs binary 0 0\n").unwrap();
        assert_eq!(p.mounts[0].windows, "C:/a /b");
        // Fewer than six fields, or no split: skipped.
        let p = paths("U\0C:/x /y ntfs 0 0\nnone /z ntfs binary 0 0\nC:/G / ntfs b 0 0\n").unwrap();
        assert_eq!(p.mounts.len(), 1);
        // More than one split fits: not available.
        assert_eq!(
            paths("U\0C:/a /b /c ntfs binary 0 0\nC:/G / ntfs b 0 0\n"),
            None
        );
        // No HOME record, or no entry for `/`: not available.
        assert_eq!(paths(GIT), None);
        assert_eq!(paths("H/x"), None);
        assert_eq!(
            paths("U\0C:/Users/u/AppData/Local/Temp /tmp ntfs b 0 0\n"),
            None
        );
        // UNC Windows paths.
        let p = paths("U\0//srv/share/git / smbfs binary 0 0\n").unwrap();
        assert_eq!(p.mounts[0].windows, "//srv/share/git");
    }

    /// Item 2 and the example of item 4.
    #[test]
    fn git_bash_paths_map_through_the_longest_mount_point() {
        let p = paths(&format!("H/c/Users/u\0{GIT}")).unwrap();
        let map = |path| p.map(path);
        assert_eq!(
            map("/tmp/x").as_deref(),
            Some("C:/Users/u/AppData/Local/Temp/x")
        );
        assert_eq!(
            map("/usr/bin/env").as_deref(),
            Some("C:/Program Files/Git/usr/bin/env")
        );
        assert_eq!(
            map("/tmp/../etc/x").as_deref(),
            Some("C:/Program Files/Git/etc/x")
        );
        assert_eq!(map("/").as_deref(), Some("C:/Program Files/Git"));
        assert_eq!(
            map("/TMP/x").as_deref(),
            Some("C:/Users/u/AppData/Local/Temp/x")
        );
        assert_eq!(map("/tmpx").as_deref(), Some("C:/Program Files/Git/tmpx"));
        assert_eq!(map("/c").as_deref(), Some("C:/"));
        assert_eq!(map("/dev/sda"), None);
        assert_eq!(map("/proc/self/environ"), None);
        assert_eq!(
            map("/cygdrive/c/x").as_deref(),
            Some("C:/Program Files/Git/cygdrive/c/x")
        );
    }

    #[test]
    fn paths_without_a_drive_need_the_table() {
        assert!(needs_table("/tmp/x"));
        assert!(needs_table("/"));
        assert!(needs_table("/cygdrive/c/x"));
        assert!(!needs_table("/c/x"));
        assert!(!needs_table("/c"));
        assert!(!needs_table("//host/share"));
        assert!(!needs_table("x/y"));
    }
}
