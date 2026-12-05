//! C001-T-068: session lookup, continue and session locks through `query()` and `Client` against
//! the mock Messages API server (C001-TC-069; C001-IF-010 §1, §4, §5). The two-process scenarios
//! run this test binary again as the holder.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)
mod support;

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::time::{Duration, SystemTime};

use futures_util::StreamExt;
use oxigent::{
    Client, ConfigErrorKind, Error, Message, OptionsBuilder, ResultSubtype, SessionId,
    SystemMessage, query,
};
use oxigent_it::mock_api::{MockApi, Response};
use support::{scrubbed, temp_dir, text_response};

const CHILD: &str = "OXIGENT_SESSION_LOOKUP_CHILD";

/// A working directory and a storage directory.
struct Dirs {
    root: PathBuf,
    storage: PathBuf,
}

impl Dirs {
    fn new(name: &str) -> Self {
        let root = temp_dir(name);
        let storage = root.join("store");
        Self { root, storage }
    }

    fn cwd(&self, name: &str) -> PathBuf {
        let dir = self.root.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
}

impl Drop for Dirs {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn builder(api: &MockApi, cwd: &Path, storage: &Path) -> OptionsBuilder {
    scrubbed("lookup")
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .cwd(cwd)
        .storage_dir(storage)
        .persist_session(true)
}

/// The messages of a query, or its first error.
async fn run(prompt: &str, options: oxigent::Options) -> Result<Vec<Message>, Error> {
    let mut stream = query(prompt.to_owned(), options);
    let mut messages = Vec::new();
    while let Some(item) = stream.next().await {
        messages.push(item?);
    }
    Ok(messages)
}

fn init_id(messages: &[Message]) -> SessionId {
    match messages.first() {
        Some(Message::System(SystemMessage::Init(init))) => init.session_id,
        other => panic!("init first: {other:?}"),
    }
}

fn succeeded(messages: &[Message]) {
    match messages.last() {
        Some(Message::Result(r)) => assert_eq!(r.subtype, ResultSubtype::Success, "{r:?}"),
        other => panic!("result last: {other:?}"),
    }
}

/// Every transcript under `storage`.
fn transcripts(storage: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for project in std::fs::read_dir(storage.join("projects"))
        .into_iter()
        .flatten()
        .flatten()
    {
        for file in std::fs::read_dir(project.path().join("sessions"))
            .into_iter()
            .flatten()
            .flatten()
        {
            if file.path().extension().is_some_and(|e| e == "jsonl") {
                found.push(file.path());
            }
        }
    }
    found.sort();
    found
}

fn transcript_of(storage: &Path, id: SessionId) -> PathBuf {
    transcripts(storage)
        .into_iter()
        .find(|p| p.file_stem().unwrap().to_str().unwrap() == id.to_string())
        .unwrap_or_else(|| panic!("no transcript of {id}"))
}

/// A new session in `cwd`; returns its ID and transcript.
async fn new_session(
    api: &MockApi,
    cwd: &Path,
    storage: &Path,
    prompt: &str,
) -> (SessionId, PathBuf) {
    api.push(Response::sse(&text_response("msg_new", "ok")));
    let messages = run(prompt, builder(api, cwd, storage).build().unwrap())
        .await
        .unwrap();
    succeeded(&messages);
    let id = init_id(&messages);
    (id, transcript_of(storage, id))
}

/// Sets the modification time of `path` to `ago` before now.
fn touch(path: &Path, ago: Duration) {
    let file = std::fs::OpenOptions::new().write(true).open(path).unwrap();
    file.set_modified(SystemTime::now() - ago).unwrap();
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

/// Every file under `dir` with its length and modification time.
fn snapshot(dir: &Path) -> Vec<(PathBuf, u64, SystemTime)> {
    let mut found = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let meta = std::fs::metadata(&path).unwrap();
            if meta.is_dir() {
                found.extend(snapshot(&path));
            }
            found.push((path, meta.len(), meta.modified().unwrap()));
        }
    }
    found.sort();
    found
}

const HOUR: Duration = Duration::from_secs(3600);

#[tokio::test]
async fn ts_0912_most_recent_session_of_this_directory_wins() {
    let dirs = Dirs::new("0912");
    let (proj, other) = (dirs.cwd("proj"), dirs.cwd("other"));
    let api = MockApi::start().await.unwrap();
    let (_, a) = new_session(&api, &proj, &dirs.storage, "a").await;
    let (b_id, b) = new_session(&api, &proj, &dirs.storage, "b").await;
    let (_, c) = new_session(&api, &other, &dirs.storage, "c").await;
    touch(&a, 3 * HOUR);
    touch(&b, 2 * HOUR);
    touch(&c, HOUR);
    api.push(Response::sse(&text_response("msg_x", "ok")));
    let options = builder(&api, &proj, &dirs.storage)
        .continue_session(true)
        .build()
        .unwrap();
    let messages = run("continued", options).await.unwrap();
    succeeded(&messages);
    assert_eq!(init_id(&messages), b_id);
    assert!(read(&b).contains("continued"));
    assert!(!read(&a).contains("continued"));
}

#[tokio::test]
async fn ts_0913_resuming_an_older_session_makes_it_the_most_recent() {
    let dirs = Dirs::new("0913");
    let proj = dirs.cwd("proj");
    let api = MockApi::start().await.unwrap();
    let (a_id, a) = new_session(&api, &proj, &dirs.storage, "a").await;
    let (_, b) = new_session(&api, &proj, &dirs.storage, "b").await;
    touch(&a, 3 * HOUR);
    touch(&b, 2 * HOUR);
    api.push(Response::sse(&text_response("msg_r", "ok")));
    let resumed = builder(&api, &proj, &dirs.storage)
        .resume(a_id.to_string())
        .build()
        .unwrap();
    succeeded(&run("resumed", resumed).await.unwrap());
    api.push(Response::sse(&text_response("msg_c", "ok")));
    let options = builder(&api, &proj, &dirs.storage)
        .continue_session(true)
        .build()
        .unwrap();
    let messages = run("continued", options).await.unwrap();
    assert_eq!(init_id(&messages), a_id);
}

#[tokio::test]
async fn ts_0914_first_continue_in_a_directory_starts_a_new_session() {
    let dirs = Dirs::new("0914");
    let (proj, other) = (dirs.cwd("proj"), dirs.cwd("other"));
    let api = MockApi::start().await.unwrap();
    let (other_id, other_file) = new_session(&api, &other, &dirs.storage, "o").await;
    let before = read(&other_file);
    api.push(Response::sse(&text_response("msg_x", "ok")));
    let options = builder(&api, &proj, &dirs.storage)
        .continue_session(true)
        .build()
        .unwrap();
    let messages = run("first", options).await.unwrap();
    succeeded(&messages);
    let id = init_id(&messages);
    assert_ne!(id, other_id);
    assert!(read(&transcript_of(&dirs.storage, id)).contains("first"));
    assert_eq!(transcripts(&dirs.storage).len(), 2);
    assert_eq!(read(&other_file), before);
}

#[tokio::test]
async fn ts_0915_continue_and_resume_both_set() {
    let dirs = Dirs::new("0915");
    let proj = dirs.cwd("proj");
    let api = MockApi::start().await.unwrap();
    let (id, file) = new_session(&api, &proj, &dirs.storage, "s").await;
    let before = read(&file);
    let requests = api.requests().len();
    let error = builder(&api, &proj, &dirs.storage)
        .continue_session(true)
        .resume(id.to_string())
        .build()
        .unwrap_err();
    match &error {
        Error::Config(e) => assert!(
            matches!(e.kind, ConfigErrorKind::ConflictingSessionOptions),
            "{error:?}"
        ),
        other => panic!("{other:?}"),
    }
    assert_eq!(api.requests().len(), requests);
    assert_eq!(read(&file), before);
}

#[tokio::test]
async fn ts_0923_resume_with_a_bad_session_id() {
    let dirs = Dirs::new("0923");
    let proj = dirs.cwd("proj");
    let api = MockApi::start().await.unwrap();
    new_session(&api, &proj, &dirs.storage, "s").await;
    let requests = api.requests().len();
    for id in [
        "not-a-uuid",
        "../../../etc/passwd",
        r"..\..\Windows\win.ini",
        "00000000-0000-0000-0000-000000000000/..",
        "3f2b8c1e-9d4a-4e6b-8a2f-1c5d7e9f0a3b",
    ] {
        let before = snapshot(&dirs.root);
        let options = builder(&api, &proj, &dirs.storage)
            .resume(id)
            .build()
            .unwrap();
        match run("x", options).await {
            Err(Error::SessionNotFound { session_id }) => assert_eq!(session_id, id),
            other => panic!("{id}: {other:?}"),
        }
        assert_eq!(snapshot(&dirs.root), before, "{id}");
    }
    assert_eq!(api.requests().len(), requests);
}

/// The holder side of the two-process scenarios: opens a `Client` that resumes the session named
/// by the child variable, prints `READY` (or `IN_USE`), and waits for its standard input to close;
/// then, for `winner`, sends one turn, and closes the client.
async fn holder(spec: &str) {
    let mut parts = spec.split('|');
    let (cwd, storage, id, mode) = (
        parts.next().unwrap(),
        parts.next().unwrap(),
        parts.next().unwrap(),
        parts.next().unwrap(),
    );
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_h", "ok")));
    let options = builder(&api, Path::new(cwd), Path::new(storage))
        .resume(id)
        .build()
        .unwrap();
    let (client, mut stream) = match Client::connect(options).await {
        Ok(pair) => pair,
        Err(Error::SessionInUse { .. }) => {
            println!("IN_USE");
            return;
        }
        Err(other) => panic!("{other:?}"),
    };
    println!("READY");
    std::io::stdout().flush().unwrap();
    let mut line = String::new();
    while std::io::stdin().read_line(&mut line).unwrap_or(0) > 0 {}
    if mode == "winner" {
        client.send("winner turn").await.unwrap();
        while let Some(item) = stream.next().await {
            if matches!(item, Ok(Message::Result(_))) {
                break;
            }
        }
    }
    client.close().await.unwrap();
}

/// A holder child and its standard output, read until it ends so its last lines never meet a
/// closed pipe.
struct Holder {
    child: Child,
    out: std::io::Lines<BufReader<ChildStdout>>,
}

/// Starts the holder child for `test`.
fn start_holder(test: &str, cwd: &Path, storage: &Path, id: SessionId, mode: &str) -> Holder {
    let exe = std::env::current_exe().unwrap();
    let mut child = Command::new(exe)
        .args([test, "--exact", "--nocapture", "--test-threads=1"])
        .env(
            CHILD,
            format!("{}|{}|{id}|{mode}", cwd.display(), storage.display()),
        )
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let out = BufReader::new(child.stdout.take().unwrap()).lines();
    Holder { child, out }
}

impl Holder {
    /// The holder's first `READY` or `IN_USE` line.
    fn first(&mut self) -> String {
        let mut seen = Vec::new();
        for line in self.out.by_ref() {
            let line = line.unwrap();
            // The harness prints `test <name> ... ` without a line break before it.
            if let Some(word) = ["READY", "IN_USE"]
                .into_iter()
                .find(|w| line.trim_end().ends_with(w))
            {
                return word.to_owned();
            }
            seen.push(line);
        }
        panic!(
            "no holder output in:
{}",
            seen.join(
                "
"
            )
        )
    }
}

/// Starts the holder child for `test`; returns it once it printed its first line.
fn spawn_holder(
    test: &str,
    cwd: &Path,
    storage: &Path,
    id: SessionId,
    mode: &str,
) -> (Holder, String) {
    let mut holder = start_holder(test, cwd, storage, id, mode);
    let first = holder.first();
    (holder, first)
}

fn finish(mut holder: Holder) {
    drop(holder.child.stdin.take());
    for _ in holder.out.by_ref() {}
    assert!(holder.child.wait().unwrap().success());
}

#[tokio::test]
async fn ts_0924_session_in_use() {
    if let Ok(spec) = std::env::var(CHILD) {
        holder(&spec).await;
        return;
    }
    let dirs = Dirs::new("0924");
    let proj = dirs.cwd("proj");
    let api = MockApi::start().await.unwrap();
    let (id, file) = new_session(&api, &proj, &dirs.storage, "s").await;
    let before = read(&file);
    let requests = api.requests().len();
    let resume = || {
        builder(&api, &proj, &dirs.storage)
            .resume(id.to_string())
            .build()
            .unwrap()
    };
    // Another process.
    let (child, first) = spawn_holder("ts_0924_session_in_use", &proj, &dirs.storage, id, "hold");
    assert_eq!(first, "READY");
    match run("x", resume()).await {
        Err(Error::SessionInUse { session_id }) => assert_eq!(session_id, id),
        other => panic!("{other:?}"),
    }
    finish(child);
    // The same process.
    let (client, _stream) = Client::connect(resume()).await.unwrap();
    match run("x", resume()).await {
        Err(error @ Error::SessionInUse { .. }) => assert_eq!(error.code(), "ERR-SES-002"),
        other => panic!("{other:?}"),
    }
    client.close().await.unwrap();
    assert_eq!(api.requests().len(), requests);
    assert_eq!(read(&file), before);
}

#[tokio::test]
async fn ts_0925_two_simultaneous_resumes_one_winner() {
    if let Ok(spec) = std::env::var(CHILD) {
        holder(&spec).await;
        return;
    }
    let dirs = Dirs::new("0925");
    let proj = dirs.cwd("proj");
    let api = MockApi::start().await.unwrap();
    let (id, file) = new_session(&api, &proj, &dirs.storage, "s").await;
    let test = "ts_0925_two_simultaneous_resumes_one_winner";
    // Both start before either is read, so their lookups race.
    let mut one = start_holder(test, &proj, &dirs.storage, id, "winner");
    let mut two = start_holder(test, &proj, &dirs.storage, id, "winner");
    let one = (one.first(), one);
    let two = (two.first(), two);
    let mut outcomes = [one.0.clone(), two.0.clone()];
    outcomes.sort();
    assert_eq!(outcomes, ["IN_USE", "READY"]);
    finish(one.1);
    finish(two.1);
    assert_eq!(read(&file).matches("winner turn").count(), 1);
}

#[tokio::test]
async fn ts_0926_a_holder_that_ended_releases_the_session() {
    if let Ok(spec) = std::env::var(CHILD) {
        holder(&spec).await;
        return;
    }
    let dirs = Dirs::new("0926");
    let proj = dirs.cwd("proj");
    let api = MockApi::start().await.unwrap();
    let (id, file) = new_session(&api, &proj, &dirs.storage, "s").await;
    let test = "ts_0926_a_holder_that_ended_releases_the_session";
    for end in ["close", "kill"] {
        let (mut holder, first) = spawn_holder(test, &proj, &dirs.storage, id, "hold");
        assert_eq!(first, "READY");
        if end == "close" {
            finish(holder);
        } else {
            holder.child.kill().unwrap();
            holder.child.wait().unwrap();
        }
        api.push(Response::sse(&text_response("msg_a", "ok")));
        let prompt = format!("after {end}");
        let options = builder(&api, &proj, &dirs.storage)
            .resume(id.to_string())
            .build()
            .unwrap();
        let messages = run(&prompt, options).await.unwrap();
        succeeded(&messages);
        assert!(read(&file).contains(&prompt), "{end}");
    }
}

#[tokio::test]
async fn ts_0927_session_created_in_another_directory() {
    let dirs = Dirs::new("0927");
    let (a, b) = (dirs.cwd("a"), dirs.cwd("b"));
    let api = MockApi::start().await.unwrap();
    let (id, file) = new_session(&api, &a, &dirs.storage, "t").await;
    api.push(Response::sse(&text_response("msg_b", "ok")));
    let options = builder(&api, &b, &dirs.storage)
        .resume(id.to_string())
        .build()
        .unwrap();
    let messages = run("from b", options).await.unwrap();
    succeeded(&messages);
    assert_eq!(init_id(&messages), id);
    assert!(read(&file).contains("from b"));
    assert_eq!(transcripts(&dirs.storage).len(), 1);
}

#[tokio::test]
async fn ts_0936_nothing_to_continue() {
    let dirs = Dirs::new("0936");
    let (proj, other) = (dirs.cwd("proj"), dirs.cwd("other"));
    let api = MockApi::start().await.unwrap();
    let (_, other_file) = new_session(&api, &other, &dirs.storage, "o").await;
    let before = read(&other_file);
    let requests = api.requests().len();
    let options = builder(&api, &proj, &dirs.storage)
        .continue_session(true)
        .require_existing_session(true)
        .build()
        .unwrap();
    match run("x", options).await {
        Err(error @ Error::SessionNotFound { .. }) => assert_eq!(error.code(), "ERR-SES-001"),
        other => panic!("{other:?}"),
    }
    assert_eq!(api.requests().len(), requests);
    assert_eq!(
        transcripts(&dirs.storage),
        std::slice::from_ref(&other_file)
    );
    assert_eq!(read(&other_file), before);
}

#[tokio::test]
async fn ts_0937_an_existing_session_is_continued_as_usual() {
    let dirs = Dirs::new("0937");
    let proj = dirs.cwd("proj");
    let api = MockApi::start().await.unwrap();
    let (id, file) = new_session(&api, &proj, &dirs.storage, "s").await;
    api.push(Response::sse(&text_response("msg_c", "ok")));
    let options = builder(&api, &proj, &dirs.storage)
        .continue_session(true)
        .require_existing_session(true)
        .build()
        .unwrap();
    let messages = run("continued", options).await.unwrap();
    assert_eq!(init_id(&messages), id);
    assert!(read(&file).contains("continued"));
}

#[tokio::test]
async fn ts_0938_the_option_alone_has_no_effect() {
    let dirs = Dirs::new("0938");
    let proj = dirs.cwd("proj");
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_n", "ok")));
    let options = builder(&api, &proj, &dirs.storage)
        .require_existing_session(true)
        .build()
        .unwrap();
    let messages = run("new", options).await.unwrap();
    succeeded(&messages);
    assert!(read(&transcript_of(&dirs.storage, init_id(&messages))).contains("new"));
    let options = builder(&api, &proj, &dirs.storage)
        .require_existing_session(true)
        .resume("3f2b8c1e-9d4a-4e6b-8a2f-1c5d7e9f0a3b")
        .build()
        .unwrap();
    assert!(matches!(
        run("x", options).await,
        Err(Error::SessionNotFound { .. })
    ));
}

// ---- Module level: steps 1, 4 and 5 at the query level (C001-T-068) ---------------------------

#[tokio::test]
async fn lookup_a_held_lock_fails_a_continue_with_session_in_use() {
    let dirs = Dirs::new("held");
    let proj = dirs.cwd("proj");
    let api = MockApi::start().await.unwrap();
    let (id, _) = new_session(&api, &proj, &dirs.storage, "s").await;
    let holder = builder(&api, &proj, &dirs.storage)
        .resume(id.to_string())
        .build()
        .unwrap();
    let (client, _stream) = Client::connect(holder).await.unwrap();
    let options = builder(&api, &proj, &dirs.storage)
        .continue_session(true)
        .build()
        .unwrap();
    assert!(matches!(
        run("x", options).await,
        Err(Error::SessionInUse { session_id }) if session_id == id
    ));
    client.close().await.unwrap();
}

#[tokio::test]
async fn lookup_a_lock_file_io_failure_gives_error_storage_naming_it() {
    let dirs = Dirs::new("lockio");
    let proj = dirs.cwd("proj");
    let api = MockApi::start().await.unwrap();
    let (id, file) = new_session(&api, &proj, &dirs.storage, "s").await;
    let lock = file.with_extension("lock");
    let _ = std::fs::remove_file(&lock);
    std::fs::create_dir(&lock).unwrap();
    let requests = api.requests().len();
    for options in [
        builder(&api, &proj, &dirs.storage).resume(id.to_string()),
        builder(&api, &proj, &dirs.storage).continue_session(true),
    ] {
        match run("x", options.build().unwrap()).await {
            Err(Error::Storage { path, .. }) => assert_eq!(path, lock),
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(api.requests().len(), requests);
    assert!(lock.is_dir());
}

fn lock_is_free(path: &Path) -> bool {
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .unwrap();
    let free = file.try_lock().is_ok();
    if free {
        file.unlock().unwrap();
    }
    free
}

#[tokio::test]
async fn lookup_the_lock_is_taken_with_persistence_off() {
    let dirs = Dirs::new("off");
    let proj = dirs.cwd("proj");
    let api = MockApi::start().await.unwrap();
    let (id, file) = new_session(&api, &proj, &dirs.storage, "s").await;
    let lock = file.with_extension("lock");
    assert!(lock_is_free(&lock));
    let options = builder(&api, &proj, &dirs.storage)
        .resume(id.to_string())
        .persist_session(false)
        .build()
        .unwrap();
    let (client, _stream) = Client::connect(options).await.unwrap();
    assert!(
        !lock_is_free(&lock),
        "held while the resumed session is open"
    );
    client.close().await.unwrap();
    drop(client);
}
