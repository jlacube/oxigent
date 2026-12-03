//! C001-TC-071 (C001-T-070): module-level checks of a fork's transcript, created at the first
//! turn's setup with the copied records, and of a partial copy completed at the next setup
//! (C001-IF-010 §1, §4 "Fork"). The scenarios C001-TS-0928 to C001-TS-0931 start queries and run
//! in `crates/oxigent-it/tests/fork.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use oxigent_core::store::{fork, key, record, transcript::Transcript};
use oxigent_protocol::{MessageId, SessionId};
use serde_json::{Value, json};

/// A temporary directory, removed when dropped.
struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "oxigent-fork-{name}-{}-{}",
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

/// An original transcript of `from`: its `session_start` record, three messages and a final
/// line cut by a kill, which is no record.
fn original(dir: &Path, from: SessionId) -> PathBuf {
    let path = dir.join("original.jsonl");
    let mut bytes = record::line(&record::session_start(from, "/work/a"));
    for (role, text) in [("user", "one"), ("assistant", "two"), ("user", "three")] {
        let origin = if role == "user" {
            record::Origin::Prompt
        } else {
            record::Origin::Response
        };
        bytes.extend(record::line(&record::message(
            from,
            MessageId::new_random(),
            origin,
            &[json!({"type": "text", "text": text})],
            None,
        )));
    }
    bytes.extend(b"{\"v\":1,\"kind\":\"mess");
    std::fs::write(&path, bytes).unwrap();
    path
}

fn lines(path: &Path) -> Vec<Value> {
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

/// The copied records with the fork's session ID.
fn expected(source: &fork::ForkSource, to: SessionId) -> Vec<Value> {
    source
        .records
        .iter()
        .map(|r| {
            let mut r = r.clone();
            r["session_id"] = json!(to.to_string());
            r
        })
        .collect()
}

#[tokio::test]
async fn no_fork_file_exists_before_the_first_turn_setup() {
    let temp = Temp::new("setup");
    let (from, to) = (SessionId::new_random(), SessionId::new_random());
    let path = original(&temp.0, from);
    let before = std::fs::read(&path).unwrap();
    let (restored, source) = fork::read_blocking(&path, from).unwrap();
    assert_eq!(restored.history.len(), 3);
    assert_eq!(source.records.len(), 4, "the cut final line is not copied");
    let storage = temp.0.join("store");
    let transcript =
        Arc::new(Transcript::new(&storage, &temp.0.join("proj"), to).with_fork(source.clone()));
    assert!(!storage.exists(), "nothing is written before the setup");
    transcript.open().await.unwrap();
    let file = transcript.path().unwrap().to_path_buf();
    assert_eq!(
        file.file_name().unwrap().to_string_lossy(),
        format!("{to}.jsonl")
    );
    let written = lines(&file);
    assert_eq!(written[0]["kind"], "session_start");
    assert_eq!(written[0]["session_id"], to.to_string());
    assert_eq!(
        written[0]["forked_from"],
        json!({"session_id": from.to_string(), "records": 4})
    );
    assert_eq!(&written[1..], expected(&source, to).as_slice());
    assert_eq!(
        std::fs::read(&path).unwrap(),
        before,
        "the original is unchanged"
    );
    // The fork's session lock is held: a second session of the same ID cannot set up.
    let other = Arc::new(Transcript::new(&storage, &temp.0.join("proj"), to));
    assert!(other.open().await.is_err());
}

#[tokio::test]
async fn a_partial_copy_is_completed_at_the_next_setup_without_duplicates() {
    let temp = Temp::new("partial");
    let (from, to) = (SessionId::new_random(), SessionId::new_random());
    let (_, source) = fork::read_blocking(&original(&temp.0, from), from).unwrap();
    let storage = temp.0.join("store");
    let cwd = temp.0.join("proj");
    // A previous setup wrote the start record and one copied record, then a cut line.
    let canonical = key::canonical_path(&cwd).unwrap();
    let sessions = key::project_dir_blocking(&storage, &canonical)
        .unwrap()
        .join("sessions");
    std::fs::create_dir_all(&sessions).unwrap();
    let file = sessions.join(format!("{to}.jsonl"));
    let mut bytes = record::line(&source.session_start(to, &canonical));
    bytes.extend(record::line(&expected(&source, to)[0]));
    bytes.extend(b"{\"v\":1,\"kind\":");
    std::fs::write(&file, &bytes).unwrap();
    // This setup fails on the copy: the transcript cannot be written.
    let mut perms = std::fs::metadata(&file).unwrap().permissions();
    perms.set_readonly(true);
    std::fs::set_permissions(&file, perms.clone()).unwrap();
    let transcript = Arc::new(Transcript::new(&storage, &cwd, to).with_fork(source.clone()));
    let error = transcript.open().await.unwrap_err();
    assert_eq!(error.path, file);
    assert!(transcript.path().is_none(), "the setup is not complete");
    assert_eq!(std::fs::read(&file).unwrap(), bytes);
    // The next setup keeps the transcript and its held lock and appends the missing records.
    #[allow(clippy::permissions_set_readonly_false)] // test code: undo the read-only flag
    perms.set_readonly(false);
    std::fs::set_permissions(&file, perms).unwrap();
    transcript.open().await.unwrap();
    let written = lines(&file);
    assert_eq!(written.len(), 1 + source.records.len());
    assert_eq!(written[0]["forked_from"]["records"], 4);
    assert_eq!(&written[1..], expected(&source, to).as_slice());
    // A setup after completion writes nothing more.
    transcript.open().await.unwrap();
    assert_eq!(lines(&file).len(), 1 + source.records.len());
}
