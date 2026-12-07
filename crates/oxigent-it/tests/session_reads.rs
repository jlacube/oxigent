//! C001-TC-119 (C001-T-141): the reads-only guarantees and the start checks of
//! `oxigent::list_sessions` and `oxigent::recent_exchanges`: C001-TS-0970 to C001-TS-0973,
//! C001-TS-0975 and, on Linux, C001-TS-0977. C001-TS-0974 is a unit test of
//! `crates/oxigent/src/sessions.rs` (home-resolver seam).
//!
//! CAP-09 conventions: scenario directories under the test's temporary directory, the storage
//! directory as the `storage_dir` option, the test process's environment never changed. The
//! second holder of C001-TS-0971 and the calls of C001-TS-0973 run in a child process: this test
//! binary re-run with an exact test-name filter and `OXIGENT_SESSION_READS_CHILD`, as the
//! kill-and-resume child of `resume.rs` (sweep SW-B-11).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

#[cfg(target_os = "linux")]
#[path = "support/lock_watch.rs"]
mod lock_watch;
mod support;

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use futures_util::StreamExt;
use oxigent::{
    Client, ConfigErrorKind, Error, Message, MessageStream, Options, OptionsBuilder, ResultSubtype,
    SessionId, SettingSource, TrustAnswer, list_sessions, recent_exchanges,
};
use oxigent_it::handlers::RecordingTrustHandler;
use oxigent_it::mock_api::{MockApi, Response};
use oxigent_it::session_files::{
    Transcript, exchanges, line, prompt, session_start, sessions_dir, snapshot, write_file,
    write_transcript,
};
use oxigent_it::sink::RecordingSink;
use support::{scrubbed, temp_dir, text_response};

const CHILD: &str = "OXIGENT_SESSION_READS_CHILD";
const MISSING: &str = "3f2b8c1e-9d4a-4e6b-8a2f-1c5d7e9f0a3b";
const DEADLINE: Duration = Duration::from_secs(10);

struct Dirs {
    root: PathBuf,
    storage: PathBuf,
}

impl Dirs {
    fn new(name: &str) -> Self {
        let root = temp_dir(name);
        let storage = root.join("home").join("u").join(".oxigent");
        Self { root, storage }
    }

    fn cwd(&self, rel: &str) -> PathBuf {
        let dir = self.root.join(rel);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
}

impl Drop for Dirs {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn options(cwd: &Path, storage: &Path, sink: &RecordingSink) -> Options {
    Options::builder()
        .cwd(cwd)
        .storage_dir(storage)
        .diagnostics(sink.clone())
        .build()
        .unwrap()
}

fn mock_builder(api_url: &str, cwd: &Path, storage: &Path) -> OptionsBuilder {
    scrubbed("session-reads")
        .api_key("sk-test-0001")
        .base_url(api_url)
        .cwd(cwd)
        .storage_dir(storage)
        .persist_session(true)
}

/// The session lock file beside the transcript of `id` for `cwd`.
fn lock_file(storage: &Path, cwd: &Path, id: SessionId) -> PathBuf {
    sessions_dir(storage, cwd).join(format!("{id}.lock"))
}

/// Reads `stream` until a result message; returns its subtype.
async fn until_result(stream: &mut MessageStream) -> ResultSubtype {
    while let Some(item) = stream.next().await {
        if let Message::Result(result) = item.unwrap() {
            return result.subtype;
        }
    }
    panic!("the stream ended without a result");
}

// C001-TS-0970: the file tree is unchanged after each call.

/// One row of C001-TS-0970: `setup` writes the storage, `call` runs one function and checks its
/// outcome; the tree under the test's temporary directory must not change.
async fn tree_unchanged(
    row: &str,
    setup: impl FnOnce(&Dirs, &Path) -> SessionId,
    call: impl AsyncFnOnce(Options, SessionId, &RecordingSink),
) {
    let d = Dirs::new("ts0970");
    let proj = d.cwd("work/proj");
    let id = setup(&d, &proj);
    let sink = RecordingSink::new();
    let opts = options(&proj, &d.storage, &sink);
    let before = snapshot(&d.root);
    call(opts, id, &sink).await;
    let after = snapshot(&d.root);
    assert_eq!(before, after, "{row}: the call changed the file tree");
}

fn used_storage(d: &Dirs, proj: &Path) -> SessionId {
    let (s1, s2) = (SessionId::new_random(), SessionId::new_random());
    write_transcript(&d.storage, proj, s1, &exchanges(s1, 1));
    write_transcript(&d.storage, proj, s2, &exchanges(s2, 1));
    write_file(&d.storage, proj, &format!("{s1}.lock"), b"");
    s2
}

fn cut_final_line(d: &Dirs, proj: &Path) -> SessionId {
    let s1 = SessionId::new_random();
    Transcript::new(s1, exchanges(s1, 1))
        .cut(&prompt(s1, "P2"))
        .write(&d.storage, proj);
    s1
}

fn unreadable_transcript(d: &Dirs, proj: &Path) -> SessionId {
    let s3 = SessionId::new_random();
    let mut bytes = line(&session_start(
        s3,
        &oxigent_it::session_files::canonical(proj),
    ));
    bytes.extend(b"not json\n");
    write_file(&d.storage, proj, &format!("{s3}.jsonl"), &bytes);
    s3
}

#[tokio::test]
async fn ts_0970_the_file_tree_is_unchanged_after_each_read() {
    let fresh = |_: &Dirs, _: &Path| MISSING.parse().unwrap();
    tree_unchanged("fresh home, list", fresh, async |o, _, _| {
        assert!(list_sessions(&o).await.unwrap().is_empty());
    })
    .await;
    tree_unchanged("fresh home, exchanges", fresh, async |o, id, _| {
        assert!(matches!(
            recent_exchanges(&o, &id, 3).await,
            Err(Error::SessionNotFound { .. })
        ));
    })
    .await;
    tree_unchanged("used storage, list", used_storage, async |o, _, _| {
        assert_eq!(list_sessions(&o).await.unwrap().len(), 2);
    })
    .await;
    tree_unchanged("used storage, exchanges", used_storage, async |o, id, _| {
        assert_eq!(recent_exchanges(&o, &id, 3).await.unwrap().len(), 1);
    })
    .await;
    tree_unchanged("cut final line, list", cut_final_line, async |o, _, _| {
        assert_eq!(list_sessions(&o).await.unwrap().len(), 1);
    })
    .await;
    tree_unchanged(
        "cut final line, exchanges",
        cut_final_line,
        async |o, id, _| {
            assert_eq!(recent_exchanges(&o, &id, 3).await.unwrap().len(), 1);
        },
    )
    .await;
    tree_unchanged(
        "unreadable, list",
        unreadable_transcript,
        async |o, _, sink| {
            assert!(list_sessions(&o).await.unwrap().is_empty());
            let codes: Vec<_> = sink.records().into_iter().map(|d| d.code).collect();
            assert_eq!(codes, [Some("session.transcript_unreadable".to_owned())]);
        },
    )
    .await;
    tree_unchanged(
        "unreadable, exchanges",
        unreadable_transcript,
        async |o, id, _| {
            assert!(matches!(
                recent_exchanges(&o, &id, 3).await,
                Err(Error::TranscriptUnreadable { .. })
            ));
        },
    )
    .await;
}

// C001-TS-0971: a session held open is listed and read, and its holder goes on.

/// The two reads of C001-TS-0971 against held session `s`, each within the deadline.
async fn read_held_session(cwd: &Path, storage: &Path, s: SessionId) {
    let opts = options(cwd, storage, &RecordingSink::new());
    let listed = tokio::time::timeout(DEADLINE, list_sessions(&opts))
        .await
        .expect("list_sessions waited past its deadline")
        .unwrap();
    let entry = listed.iter().find(|e| e.session_id == s).expect("S listed");
    assert_eq!((entry.turns, entry.first_prompt.as_str()), (1, "Hello"));
    let read = tokio::time::timeout(DEADLINE, recent_exchanges(&opts, &s, 3))
        .await
        .expect("recent_exchanges waited past its deadline")
        .unwrap();
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].prompt, "Hello");
    assert_eq!(read[0].reply.as_deref(), Some("OK"));
}

/// The test's own exclusive `try_lock` on the session lock file fails: the holder holds it.
fn lock_is_held(path: &Path) {
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .unwrap();
    assert!(
        matches!(file.try_lock(), Err(std::fs::TryLockError::WouldBlock)),
        "the holder does not hold the session lock"
    );
}

/// The mock's last request carries "Hello", "OK" and "More".
fn next_turn_request_holds_the_history(api: &MockApi) {
    let body = api.requests().last().unwrap().body.to_string();
    for needle in ["Hello", "OK", "More"] {
        assert!(body.contains(needle), "{needle} missing from {body}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ts_0971_a_session_held_open_by_a_client_in_the_test_process() {
    let d = Dirs::new("ts0971");
    let proj = d.cwd("work/proj");
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_ok", "OK")));
    api.push(Response::sse(&text_response("msg_ok2", "OK2")));
    let (client, mut stream) = Client::connect(
        mock_builder(&api.base_url(), &proj, &d.storage)
            .build()
            .unwrap(),
    )
    .await
    .unwrap();
    client.send("Hello").await.unwrap();
    assert_eq!(until_result(&mut stream).await, ResultSubtype::Success);
    let s = client.session_id();
    lock_is_held(&lock_file(&d.storage, &proj, s));
    read_held_session(&proj, &d.storage, s).await;
    client.send("More").await.unwrap();
    assert_eq!(until_result(&mut stream).await, ResultSubtype::Success);
    next_turn_request_holds_the_history(&api);
    client.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ts_0971_a_session_held_open_by_a_client_in_a_child_process() {
    let d = Dirs::new("ts0971c");
    let proj = d.cwd("work/proj");
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_ok", "OK")));
    api.push(Response::sse(&text_response("msg_ok2", "OK2")));
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "ts_0971_child_holder",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(CHILD, "holder")
        .env("OXIGENT_SR_BASE_URL", api.base_url())
        .env("OXIGENT_SR_CWD", &proj)
        .env("OXIGENT_SR_STORAGE", &d.storage)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap()).lines();
    let mut next = |prefix: &str| loop {
        // libtest prints "test <name> ... " without a line end, so the first marker shares it.
        let line = out.next().expect("the child ended early").unwrap();
        if let Some((_, rest)) = line.split_once(prefix) {
            return rest.trim().to_owned();
        }
    };
    let s: SessionId = next("READY ").parse().unwrap();
    lock_is_held(&lock_file(&d.storage, &proj, s));
    read_held_session(&proj, &d.storage, s).await;
    let mut stdin = child.stdin.take().unwrap();
    writeln!(stdin, "GO").unwrap();
    assert_eq!(next("DONE "), "Success");
    assert!(child.wait().unwrap().success());
    next_turn_request_holds_the_history(&api);
}

/// The child of the second holder of C001-TS-0971: runs only with `OXIGENT_SESSION_READS_CHILD`
/// set to `holder`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ts_0971_child_holder() {
    if std::env::var(CHILD).as_deref() != Ok("holder") {
        return;
    }
    let var = |name: &str| std::env::var(name).unwrap();
    let options = mock_builder(
        &var("OXIGENT_SR_BASE_URL"),
        Path::new(&var("OXIGENT_SR_CWD")),
        Path::new(&var("OXIGENT_SR_STORAGE")),
    )
    .build()
    .unwrap();
    let (client, mut stream) = Client::connect(options).await.unwrap();
    client.send("Hello").await.unwrap();
    assert_eq!(until_result(&mut stream).await, ResultSubtype::Success);
    println!("READY {}", client.session_id());
    let mut go = String::new();
    std::io::stdin().read_line(&mut go).unwrap();
    client.send("More").await.unwrap();
    println!("DONE {:?}", until_result(&mut stream).await);
    client.close().await.unwrap();
}

// C001-TS-0972: reads that run while the session is resumed never make a resume fail.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ts_0972_reads_while_the_session_is_resumed_never_make_a_resume_fail() {
    let d = Dirs::new("ts0972");
    let proj = d.cwd("work/proj");
    let s1 = SessionId::new_random();
    write_transcript(&d.storage, &proj, s1, &exchanges(s1, 2));
    let api = MockApi::start().await.unwrap();
    let reads = {
        let opts = options(&proj, &d.storage, &RecordingSink::new());
        async move {
            for _ in 0..200 {
                let listed = list_sessions(&opts).await.unwrap();
                assert!(listed.iter().any(|e| e.session_id == s1), "S1 not listed");
                assert_eq!(recent_exchanges(&opts, &s1, 3).await.unwrap().len(), 2);
            }
        }
    };
    let resumes = {
        let (url, proj, storage) = (api.base_url(), proj.clone(), d.storage.clone());
        async move {
            for k in 0..200 {
                let options = mock_builder(&url, &proj, &storage)
                    .resume(s1.to_string())
                    .build()
                    .unwrap();
                match Client::connect(options).await {
                    Ok((client, _stream)) => client.close().await.unwrap(),
                    Err(e) => panic!("resume {k} failed: {e}"),
                }
            }
        }
    };
    tokio::join!(reads, resumes);
}

// C001-TS-0973: the calls in an environment where a session start would fail.

#[tokio::test]
async fn ts_0973_reads_in_an_environment_where_a_session_start_would_fail() {
    for call in ["list", "exchanges"] {
        let d = Dirs::new("ts0973");
        let proj = d.cwd("work/proj");
        let s1 = SessionId::new_random();
        write_transcript(&d.storage, &proj, s1, &exchanges(s1, 1));
        std::fs::create_dir_all(proj.join(".claude")).unwrap();
        std::fs::write(
            proj.join(".claude").join("settings.json"),
            r#"{"env": {"FOO": "bar"}}"#,
        )
        .unwrap();
        std::fs::write(d.storage.join("settings.json"), "{ not json").unwrap();
        let api = MockApi::start().await.unwrap();
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "ts_0973_child_call",
                "--exact",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(CHILD, call)
            .env("OXIGENT_SR_CWD", &proj)
            .env("OXIGENT_SR_STORAGE", &d.storage)
            .env("OXIGENT_SR_SESSION", s1.to_string())
            .env_remove("ANTHROPIC_API_KEY")
            .env_remove("ANTHROPIC_AUTH_TOKEN")
            .env_remove("HTTP_PROXY")
            .env_remove("http_proxy")
            .env_remove("https_proxy")
            .env("ANTHROPIC_BASE_URL", "not a url")
            .env("HTTPS_PROXY", "proxy.local:3128");
        let output = command.output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        assert!(
            output.status.success(),
            "{call}: {:?}\n{stdout}\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            stdout.contains("TRUST "),
            "{call}: child stdout {stdout:?}, stderr {:?}",
            String::from_utf8_lossy(&output.stderr)
        );
        let value = |prefix: &str| {
            // libtest prints "test <name> ... " without a line end, so the first marker shares it.
            stdout
                .lines()
                .find_map(|l| l.split_once(prefix).map(|(_, rest)| rest))
                .unwrap_or_else(|| panic!("{call}: no {prefix} in {stdout}"))
                .to_owned()
        };
        match call {
            "list" => assert_eq!(value("ENTRIES "), format!("1 {s1}")),
            _ => assert_eq!(value("EXCHANGES "), "1 P1"),
        }
        assert_eq!(value("TRUST "), "0", "{call}");
        // The count, then the messages for a failure report.
        assert_eq!(value("DIAGNOSTICS "), "0 []", "{call}: {stdout}");
        assert!(
            api.requests().is_empty(),
            "{call}: a model request was sent"
        );
    }
}

/// The child of C001-TS-0973: runs only with `OXIGENT_SESSION_READS_CHILD` set to the call.
#[tokio::test]
async fn ts_0973_child_call() {
    let Ok(call) = std::env::var(CHILD) else {
        return;
    };
    if call != "list" && call != "exchanges" {
        return;
    }
    let var = |name: &str| std::env::var(name).unwrap();
    let trust = RecordingTrustHandler::new(Ok(TrustAnswer::TrustOnce));
    let sink = RecordingSink::new();
    let options = Options::builder()
        .cwd(var("OXIGENT_SR_CWD"))
        .storage_dir(var("OXIGENT_SR_STORAGE"))
        .setting_sources([SettingSource::User, SettingSource::Project])
        .trust_handler(trust.clone())
        .diagnostics(sink.clone())
        .build()
        .unwrap();
    if call == "list" {
        let entries = list_sessions(&options).await.unwrap();
        let ids: Vec<String> = entries.iter().map(|e| e.session_id.to_string()).collect();
        println!("ENTRIES {} {}", entries.len(), ids.join(","));
    } else {
        let s1: SessionId = var("OXIGENT_SR_SESSION").parse().unwrap();
        let read = recent_exchanges(&options, &s1, 3).await.unwrap();
        println!("EXCHANGES {} {}", read.len(), read[0].prompt);
    }
    println!("TRUST {}", trust.calls().len());
    println!("DIAGNOSTICS {} {:?}", sink.records().len(), sink.messages());
}

// C001-TS-0975: the working directory is gone.

#[tokio::test]
async fn ts_0975_the_working_directory_was_removed_or_became_a_file() {
    for (call, became_file) in [
        ("list", false),
        ("exchanges", false),
        ("list", true),
        ("exchanges", true),
    ] {
        let d = Dirs::new("ts0975");
        let (proj, gone) = (d.cwd("work/proj"), d.cwd("work/gone"));
        let sink = RecordingSink::new();
        let opts = options(&gone, &d.storage, &sink);
        let s1 = SessionId::new_random();
        write_transcript(&d.storage, &proj, s1, &exchanges(s1, 1));
        std::fs::remove_dir(&gone).unwrap();
        if became_file {
            std::fs::write(&gone, "a file now").unwrap();
        }
        let result = if call == "list" {
            list_sessions(&opts).await.map(|_| ())
        } else {
            recent_exchanges(&opts, &s1, 3).await.map(|_| ())
        };
        let row = format!("{call}, became a file: {became_file}");
        match result {
            Err(e @ Error::Config(_)) => {
                assert_eq!(e.code(), "ERR-CFG-004", "{row}");
                let Error::Config(config) = &e else {
                    unreachable!()
                };
                assert_eq!(config.option, "cwd", "{row}");
                assert!(
                    matches!(config.kind, ConfigErrorKind::DirectoryNotFound { .. }),
                    "{row}"
                );
                let text = e.to_string();
                let path = text
                    .strip_prefix("cwd: ")
                    .and_then(|t| t.strip_suffix(" does not exist or is not a directory"))
                    .unwrap_or_else(|| panic!("{row}: {text}"));
                assert!(path.ends_with("gone"), "{row}: {text}");
            }
            other => panic!("{row}: ERR-CFG-004 expected: {other:?}"),
        }
        assert!(sink.records().is_empty(), "{row}: {:?}", sink.records());
        if became_file {
            assert!(gone.is_file(), "{row}");
        } else {
            assert!(!gone.exists(), "{row}");
        }
    }
}

// C001-TS-0977 (@linux): no read opens a lock file.

#[cfg(target_os = "linux")]
#[tokio::test]
async fn ts_0977_no_read_opens_a_lock_file_of_the_sessions_directory() {
    let d = Dirs::new("ts0977");
    let proj = d.cwd("work/proj");
    let (s1, s2) = (SessionId::new_random(), SessionId::new_random());
    write_transcript(&d.storage, &proj, s1, &exchanges(s1, 1));
    write_transcript(&d.storage, &proj, s2, &exchanges(s2, 1));
    write_file(&d.storage, &proj, &format!("{s1}.lock"), b"");
    write_file(&d.storage, &proj, &format!("{s2}.lock"), b"");
    let opts = options(&proj, &d.storage, &RecordingSink::new());
    let watch = lock_watch::LockWatch::on(&sessions_dir(&d.storage, &proj));
    assert_eq!(list_sessions(&opts).await.unwrap().len(), 2);
    assert_eq!(recent_exchanges(&opts, &s1, 3).await.unwrap().len(), 1);
    let opened = watch.opened();
    assert!(
        opened.iter().any(|n| n.ends_with(".jsonl")),
        "the watch saw no transcript open: {opened:?}"
    );
    let locks: Vec<&String> = opened.iter().filter(|n| n.ends_with(".lock")).collect();
    assert!(locks.is_empty(), "a read opened a lock file: {locks:?}");
}
