//! Session lookup (C001-COMP-007; C001-IF-010 §4; C001-T-068).
//!
//! A file at `projects/<key>/sessions/<id>.jsonl` counts only when it is a transcript: its first
//! line ends with `\n` and parses as a `session_start` record. Each file is judged from the file
//! alone. A resume counts a file that is no transcript as no match and a continue skips it; a file
//! whose first line cannot be read counts as found, and the start then fails as unreadable.
//!
//! An I/O failure of the search itself (a directory that cannot be listed, a file whose metadata
//! cannot be read) counts as no match, so the lookup never fails with a storage error.

use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use oxigent_protocol::SessionId;
use serde_json::Value;

use super::key::find_project_dir;
use super::record;

/// A session found by a lookup.
#[derive(Debug)]
pub enum Found {
    /// A transcript.
    Transcript(FoundSession),
    /// A file whose first line cannot be read (ERR-SES-004).
    Unreadable {
        /// The file.
        path: PathBuf,
        /// The read error.
        source: io::Error,
    },
}

/// A transcript found by a lookup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundSession {
    /// The session ID, from the file name.
    pub session_id: SessionId,
    /// The transcript file.
    pub path: PathBuf,
    /// The working directory its `session_start` record holds.
    pub cwd: String,
}

impl FoundSession {
    /// The session lock file beside the transcript (C001-IF-010 §2, §5).
    #[must_use]
    pub fn lock_path(&self) -> PathBuf {
        self.path.with_extension("lock")
    }
}

/// How a file is judged (C001-IF-010 §4).
#[derive(Debug)]
pub enum Judged {
    /// A transcript, with the working directory of its `session_start` record.
    Transcript(String),
    /// No transcript: empty, or without a complete `session_start` first line.
    NotTranscript,
    /// The first line cannot be read.
    Unreadable(io::Error),
}

/// The longest first line read; a `session_start` record is far shorter.
const FIRST_LINE_LIMIT: u64 = 64 * 1024;

/// Judges the regular file `path` by its first line.
#[must_use]
pub fn judge(path: &Path) -> Judged {
    let mut first = Vec::new();
    let read = File::open(path).and_then(|file| {
        BufReader::new(file)
            .take(FIRST_LINE_LIMIT)
            .read_until(b'\n', &mut first)
    });
    if let Err(e) = read {
        return Judged::Unreadable(e);
    }
    match first.split_last() {
        Some((b'\n', line)) if record::is_session_start(line) => {
            let cwd = serde_json::from_slice::<Value>(line)
                .ok()
                .and_then(|v| v["cwd"].as_str().map(str::to_owned))
                .unwrap_or_default();
            Judged::Transcript(cwd)
        }
        _ => Judged::NotTranscript,
    }
}

fn found(session_id: SessionId, path: PathBuf) -> Option<Found> {
    match judge(&path) {
        Judged::Transcript(cwd) => Some(Found::Transcript(FoundSession {
            session_id,
            path,
            cwd,
        })),
        Judged::NotTranscript => None,
        Judged::Unreadable(source) => Some(Found::Unreadable { path, source }),
    }
}

/// The session ID of a `<uuid>.jsonl` file name.
fn session_of(path: &Path) -> Option<SessionId> {
    if path.extension()? != "jsonl" {
        return None;
    }
    path.file_stem()?.to_str()?.parse().ok()
}

/// A file a continue considers: `projects/<key>/sessions/<uuid>.jsonl` of the working directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    /// The session ID, from the file name.
    pub session_id: SessionId,
    /// The file.
    pub path: PathBuf,
    /// Its modification time.
    pub modified: SystemTime,
}

/// The continue candidates of the canonical working directory `canonical`, in the continue order:
/// the latest modification time first, ties broken by the larger file name (C001-REQ-0908). Not
/// yet judged: a candidate may be no transcript. A missing storage, project or `sessions/`
/// directory, a directory that cannot be listed and a file whose metadata cannot be read give no
/// candidate. The continue (`latest_blocking`) and the listing (`reading::list_blocking`) share
/// it (C001-IF-010 §4 "Listing", item 3).
#[must_use]
pub fn candidates_blocking(storage: &Path, canonical: &str) -> Vec<Candidate> {
    let Some(project) = find_project_dir(storage, canonical).ok().flatten() else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(project.join("sessions")) else {
        return Vec::new();
    };
    let mut candidates: Vec<(String, Candidate)> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let session_id = session_of(&path)?;
            let meta = fs::metadata(&path).ok()?;
            if !meta.is_file() {
                return None;
            }
            let modified = meta.modified().ok()?;
            let name = entry.file_name().to_string_lossy().into_owned();
            Some((
                name,
                Candidate {
                    session_id,
                    path,
                    modified,
                },
            ))
        })
        .collect();
    candidates.sort_by(|a, b| (b.1.modified, &b.0).cmp(&(a.1.modified, &a.0)));
    candidates.into_iter().map(|(_, c)| c).collect()
}

/// The most recent transcript of the canonical working directory `canonical`: the latest
/// modification time, ties broken by the larger file name (C001-REQ-0908). Files that are no
/// transcript are skipped.
#[must_use]
pub fn latest_blocking(storage: &Path, canonical: &str) -> Option<Found> {
    candidates_blocking(storage, canonical)
        .into_iter()
        .find_map(|c| found(c.session_id, c.path))
}

/// The transcript of `session_id` in any project, the project of `canonical` first
/// (C001-REQ-0920).
#[must_use]
pub fn by_id_blocking(storage: &Path, canonical: &str, session_id: SessionId) -> Option<Found> {
    let name = format!("{session_id}.jsonl");
    let first = find_project_dir(storage, canonical).ok().flatten();
    let others = fs::read_dir(storage.join("projects"))
        .map(|entries| {
            let mut dirs: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
            dirs.sort();
            dirs
        })
        .unwrap_or_default();
    first
        .clone()
        .into_iter()
        .chain(others.into_iter().filter(|d| Some(d) != first.as_ref()))
        .find_map(|project| {
            let path = project.join("sessions").join(&name);
            let meta = fs::metadata(&path).ok()?;
            if !meta.is_file() {
                return None;
            }
            found(session_id, path)
        })
}
