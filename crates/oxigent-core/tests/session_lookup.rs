//! C001-T-068 module-level checks of the lookup (C001-IF-010 §4): what counts as a transcript and
//! how I/O failures of the search count. The scenarios run through `query()` in
//! `crates/oxigent-it/tests/session_lookup.rs`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use oxigent_core::store::key::{canonical_path, project_dir_blocking};
use oxigent_core::store::lookup::{Found, by_id_blocking, latest_blocking};
use oxigent_core::store::record;
use oxigent_protocol::SessionId;

struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "oxigent-lookup-{name}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("proj")).unwrap();
        Self(dir)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The storage directory, the canonical working directory and its `sessions/` directory.
fn layout(temp: &Temp) -> (PathBuf, String, PathBuf) {
    let storage = temp.0.join("store");
    let canonical = canonical_path(&temp.0.join("proj")).unwrap();
    let sessions = project_dir_blocking(&storage, &canonical)
        .unwrap()
        .join("sessions");
    std::fs::create_dir_all(&sessions).unwrap();
    (storage, canonical, sessions)
}

fn write_transcript(sessions: &Path, id: SessionId, canonical: &str, ago: Duration) -> PathBuf {
    let path = sessions.join(format!("{id}.jsonl"));
    std::fs::write(&path, record::line(&record::session_start(id, canonical))).unwrap();
    touch(&path, ago);
    path
}

fn touch(path: &Path, ago: Duration) {
    let file = std::fs::OpenOptions::new().write(true).open(path).unwrap();
    file.set_modified(SystemTime::now() - ago).unwrap();
}

fn found_id(found: Option<Found>) -> Option<SessionId> {
    match found {
        Some(Found::Transcript(f)) => Some(f.session_id),
        Some(Found::Unreadable { path, .. }) => panic!("unreadable {}", path.display()),
        None => None,
    }
}

#[test]
fn lookup_a_file_that_is_no_transcript_at_a_resumed_id_is_no_match() {
    let temp = Temp::new("resume");
    let (storage, canonical, sessions) = layout(&temp);
    let id = SessionId::new_random();
    let path = sessions.join(format!("{id}.jsonl"));
    for content in [
        &b""[..],
        b"{\"v\":1,\"kind\":\"session_start\"",
        b"{\"v\":1,\"kind\":\"message\"}\n",
    ] {
        std::fs::write(&path, content).unwrap();
        assert_eq!(found_id(by_id_blocking(&storage, &canonical, id)), None);
    }
    let path = write_transcript(&sessions, id, &canonical, Duration::ZERO);
    match by_id_blocking(&storage, &canonical, id) {
        Some(Found::Transcript(found)) => {
            assert_eq!(found.path, path);
            assert_eq!(found.cwd, canonical);
            assert_eq!(found.lock_path(), path.with_extension("lock"));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn lookup_a_continue_skips_a_newer_file_that_is_no_transcript() {
    let temp = Temp::new("continue");
    let (storage, canonical, sessions) = layout(&temp);
    let older = SessionId::new_random();
    write_transcript(&sessions, older, &canonical, Duration::from_secs(7200));
    let newer = sessions.join(format!("{}.jsonl", SessionId::new_random()));
    std::fs::write(&newer, b"").unwrap();
    // A file that is no transcript, and a file whose name is no session ID, are skipped.
    std::fs::write(sessions.join("notes.jsonl"), b"x").unwrap();
    assert_eq!(found_id(latest_blocking(&storage, &canonical)), Some(older));
}

#[test]
fn lookup_ties_are_broken_by_the_larger_file_name() {
    let temp = Temp::new("tie");
    let (storage, canonical, sessions) = layout(&temp);
    let mut ids = [SessionId::new_random(), SessionId::new_random()];
    let at = SystemTime::now() - Duration::from_secs(60);
    for id in ids {
        let path = write_transcript(&sessions, id, &canonical, Duration::ZERO);
        let file = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
        file.set_modified(at).unwrap();
    }
    ids.sort_by_key(ToString::to_string);
    assert_eq!(
        found_id(latest_blocking(&storage, &canonical)),
        Some(ids[1])
    );
}

#[test]
fn lookup_a_directory_that_cannot_be_listed_is_no_match() {
    let temp = Temp::new("unlisted");
    let (storage, canonical, sessions) = layout(&temp);
    std::fs::remove_dir(&sessions).unwrap();
    // `sessions/` is a regular file: listing it fails.
    std::fs::write(&sessions, b"x").unwrap();
    assert!(latest_blocking(&storage, &canonical).is_none());
    assert!(by_id_blocking(&storage, &canonical, SessionId::new_random()).is_none());
    // No storage directory at all.
    let missing = temp.0.join("missing");
    assert!(latest_blocking(&missing, &canonical).is_none());
    assert!(by_id_blocking(&missing, &canonical, SessionId::new_random()).is_none());
}

#[test]
fn lookup_finds_an_id_in_another_project() {
    let temp = Temp::new("other");
    let (storage, canonical, _) = layout(&temp);
    std::fs::create_dir_all(temp.0.join("elsewhere")).unwrap();
    let elsewhere = canonical_path(&temp.0.join("elsewhere")).unwrap();
    let other_sessions = project_dir_blocking(&storage, &elsewhere)
        .unwrap()
        .join("sessions");
    std::fs::create_dir_all(&other_sessions).unwrap();
    let id = SessionId::new_random();
    write_transcript(&other_sessions, id, &elsewhere, Duration::ZERO);
    assert_eq!(found_id(by_id_blocking(&storage, &canonical, id)), Some(id));
}
