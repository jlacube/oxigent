//! C001-T-069: resume through `query()` and `Client` against the mock Messages API server
//! (C001-TC-070; C001-IF-001 §10, C001-IF-009, C001-IF-010 §1, §4). The scenarios that need a
//! process killed run this test binary again as the child, selected by an environment variable.
//! The fork scenarios C001-TS-0928 to C001-TS-0931 (C001-TC-071; C001-T-070) run here too, beside
//! the fork rows of C001-TS-0920, C001-TS-0941, C001-TS-0944 and C001-TS-0945.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use futures_util::StreamExt;
use oxigent::{
    Client, Error, Message, OptionsBuilder, PermissionDecision, PermissionMode, ResultMessage,
    SessionId, SystemMessage, query,
};
use oxigent_it::handlers::RecordingPermissionHandler;
use oxigent_it::mock_api::{MockApi, Response};
use oxigent_it::schema::Schemas;
use oxigent_it::sink::RecordingSink;
use serde_json::{Value, json};
use support::{scrubbed, temp_dir, text_response, tool_call, tool_calls, with_echo};

const CHILD: &str = "OXIGENT_RESUME_CHILD";

/// A root with working directories and a storage directory.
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
    scrubbed("resume")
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

fn result(messages: &[Message]) -> &ResultMessage {
    match messages.last() {
        Some(Message::Result(r)) => r,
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

/// A new session in `cwd` with `options` added; returns its ID and transcript.
async fn session_with(
    api: &MockApi,
    cwd: &Path,
    storage: &Path,
    options: impl FnOnce(OptionsBuilder) -> OptionsBuilder,
) -> (SessionId, PathBuf) {
    api.push(Response::sse(&text_response("msg_new", "first answer")));
    let messages = run(
        "first",
        options(builder(api, cwd, storage)).build().unwrap(),
    )
    .await
    .unwrap();
    let id = init_id(&messages);
    (id, transcript_of(storage, id))
}

async fn new_session(api: &MockApi, cwd: &Path, storage: &Path) -> (SessionId, PathBuf) {
    session_with(api, cwd, storage, |b| b).await
}

fn resume(api: &MockApi, cwd: &Path, storage: &Path, id: SessionId) -> OptionsBuilder {
    builder(api, cwd, storage).resume(id.to_string())
}

/// The complete lines of `path`, parsed.
fn records(path: &Path) -> Vec<Value> {
    let bytes = std::fs::read(path).unwrap();
    let end = bytes.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
    bytes[..end]
        .split(|b| *b == b'\n')
        .filter(|l| !l.is_empty())
        .map(|l| serde_json::from_slice(l).unwrap())
        .collect()
}

fn record(kind: &str, id: SessionId, fields: Value) -> Value {
    let mut record = json!({"v": 1, "kind": kind, "ts": "2026-12-03T10:00:00Z",
        "session_id": id.to_string()});
    for (k, v) in fields.as_object().unwrap() {
        record[k] = v.clone();
    }
    record
}

fn message(id: SessionId, role: &str, content: Value) -> Value {
    let mut fields = json!({"uuid": SessionId::new_random().to_string(), "role": role,
        "origin": if role == "user" { "prompt" } else { "response" }, "content": content});
    if role == "assistant" {
        fields["api_message_id"] = json!("msg_x");
        fields["model"] = json!("claude-opus-5-5");
        fields["usage"] = json!({"input_tokens": 1, "output_tokens": 1});
    }
    record("message", id, fields)
}

fn text(t: &str) -> Value {
    json!([{"type": "text", "text": t}])
}

fn append(path: &Path, records: &[Value]) {
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new().append(true).open(path).unwrap();
    for r in records {
        let mut line = serde_json::to_vec(r).unwrap();
        line.push(b'\n');
        file.write_all(&line).unwrap();
    }
}

/// The text of each message of a request body.
fn texts(body: &Value) -> Vec<String> {
    body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| match &m["content"] {
            Value::String(s) => s.clone(),
            Value::Array(blocks) => blocks
                .iter()
                .filter_map(|b| b["text"].as_str())
                .collect::<Vec<_>>()
                .join(""),
            _ => String::new(),
        })
        .collect()
}

fn tool_names(body: &Value) -> Vec<String> {
    body["tools"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| t["name"].as_str().map(str::to_owned))
        .collect()
}

/// A recording handler that denies every call.
fn denying() -> RecordingPermissionHandler {
    RecordingPermissionHandler::new(Ok(PermissionDecision::Deny {
        message: "no".to_owned(),
        interrupt: false,
    }))
}

fn called(handler: &RecordingPermissionHandler, tool: &str, needle: &str) -> bool {
    handler
        .calls()
        .iter()
        .any(|c| c.tool_name == tool && c.input.to_string().contains(needle))
}

/// A path as the model writes it in a tool input, with forward slashes.
fn slashed(path: &Path) -> String {
    path.display().to_string().replace('\\', "/")
}

#[tokio::test]
async fn ts_0916_resumed_turns_join_the_existing_transcript() {
    let dirs = Dirs::new("r0916");
    let proj = dirs.cwd("proj");
    let api = MockApi::start().await.unwrap();
    let (id, file) = new_session(&api, &proj, &dirs.storage).await;
    let before = std::fs::read(&file).unwrap();
    api.push(Response::sse(&text_response("msg_r", "resumed")));
    let messages = run(
        "next",
        resume(&api, &proj, &dirs.storage, id).build().unwrap(),
    )
    .await
    .unwrap();
    assert_eq!(init_id(&messages), id);
    assert_eq!(result(&messages).session_id, id);
    let after = std::fs::read(&file).unwrap();
    assert!(after.starts_with(&before) && after.len() > before.len());
    assert_eq!(transcripts(&dirs.storage), [file]);
}

#[tokio::test]
async fn ts_0940_a_session_resumed_from_another_directory_stays_under_its_project_key() {
    let dirs = Dirs::new("r0940");
    let (a, b) = (dirs.cwd("work-a"), dirs.cwd("work-b"));
    let api = MockApi::start().await.unwrap();
    let (id, file) = new_session(&api, &a, &dirs.storage).await;
    let before = std::fs::read(&file).unwrap();
    api.push(Response::sse(&text_response("msg_r", "resumed")));
    run("next", resume(&api, &b, &dirs.storage, id).build().unwrap())
        .await
        .unwrap();
    assert!(std::fs::read(&file).unwrap().starts_with(&before));
    assert_eq!(transcripts(&dirs.storage), [file]);
    api.push(Response::sse(&text_response("msg_c", "continued")));
    let messages = run(
        "again",
        builder(&api, &a, &dirs.storage)
            .continue_session(true)
            .build()
            .unwrap(),
    )
    .await
    .unwrap();
    assert_eq!(init_id(&messages), id);
}

/// A session whose transcript ends with a Bash call without result, as a kill leaves it.
async fn dangling_session(api: &MockApi, cwd: &Path, storage: &Path) -> (SessionId, PathBuf) {
    let (id, file) = new_session(api, cwd, storage).await;
    append(
        &file,
        &[
            message(id, "user", text("run it")),
            message(
                id,
                "assistant",
                json!([{"type": "tool_use", "id": "toolu_dangling", "name": "Bash",
                    "input": {"command": "echo hi"}}]),
            ),
        ],
    );
    (id, file)
}

fn set_read_only(path: &Path, on: bool) {
    let mut permissions = std::fs::metadata(path).unwrap().permissions();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        permissions.set_mode(if on { 0o400 } else { 0o600 });
    }
    #[cfg(not(unix))]
    permissions.set_readonly(on);
    std::fs::set_permissions(path, permissions).unwrap();
}

fn lock_is_free(path: &Path) -> bool {
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .unwrap();
    file.try_lock().is_ok()
}

#[tokio::test]
async fn ts_0946_storage_failure_at_the_start_of_a_resumed_or_continued_session() {
    for (failure, continued) in [
        ("lock", false),
        ("lock", true),
        ("append", false),
        ("append", true),
    ] {
        let row = format!("{failure} continued={continued}");
        let dirs = Dirs::new("r0946");
        let proj = dirs.cwd("proj");
        let api = MockApi::start().await.unwrap();
        let (id, file) = dangling_session(&api, &proj, &dirs.storage).await;
        let lock = file.with_extension("lock");
        if failure == "lock" {
            let _ = std::fs::remove_file(&lock);
            std::fs::create_dir(&lock).unwrap();
        } else {
            set_read_only(&file, true);
        }
        let copy = std::fs::read(&file).unwrap();
        let requests = api.requests().len();
        let options = if continued {
            builder(&api, &proj, &dirs.storage).continue_session(true)
        } else {
            resume(&api, &proj, &dirs.storage, id)
        };
        let mut stream = query("next".to_owned(), options.build().unwrap());
        let first = stream.next().await;
        let expected = if failure == "lock" { &lock } else { &file };
        match &first {
            Some(Err(error @ Error::Storage { path, .. })) => {
                assert_eq!(error.code(), "ERR-STO-001", "{row}");
                assert_eq!(path, expected, "{row}");
                assert!(error.to_string().contains(&expected.display().to_string()));
            }
            other => panic!("{row}: {other:?}"),
        }
        if failure == "append" {
            // While the failed query's stream is still alive, the lock is free.
            assert!(lock_is_free(&lock), "{row}");
        }
        assert!(stream.next().await.is_none(), "{row}: only item");
        assert_eq!(api.requests().len(), requests, "{row}");
        assert_eq!(std::fs::read(&file).unwrap(), copy, "{row}");
        assert_eq!(
            transcripts(&dirs.storage),
            std::slice::from_ref(&file),
            "{row}"
        );
        if failure == "lock" {
            assert!(lock.is_dir(), "{row}");
            assert_eq!(std::fs::read_dir(&lock).unwrap().count(), 0, "{row}");
        } else {
            set_read_only(&file, false);
        }
    }
}

#[tokio::test]
async fn ts_0946_module_check_persistence_off_appends_nothing_and_takes_the_lock() {
    for continued in [false, true] {
        let dirs = Dirs::new("r0946off");
        let proj = dirs.cwd("proj");
        let api = MockApi::start().await.unwrap();
        let (id, file) = dangling_session(&api, &proj, &dirs.storage).await;
        set_read_only(&file, true);
        let copy = std::fs::read(&file).unwrap();
        let options = if continued {
            builder(&api, &proj, &dirs.storage).continue_session(true)
        } else {
            resume(&api, &proj, &dirs.storage, id)
        };
        let (client, _stream) = Client::connect(options.persist_session(false).build().unwrap())
            .await
            .unwrap();
        assert!(!lock_is_free(&file.with_extension("lock")), "{continued}");
        assert_eq!(std::fs::read(&file).unwrap(), copy, "{continued}");
        client.close().await.unwrap();
        set_read_only(&file, false);
    }
}

#[tokio::test]
async fn ts_0917_restored_history() {
    for row in 1..=3 {
        let dirs = Dirs::new("r0917");
        let proj = dirs.cwd("proj");
        let api = MockApi::start().await.unwrap();
        let (id, file) = new_session(&api, &proj, &dirs.storage).await;
        let turn = |n: u32| {
            [
                message(id, "user", text(&format!("u{n}"))),
                message(id, "assistant", text(&format!("a{n}"))),
            ]
        };
        let compaction = |summary: &str| {
            record(
                "compaction",
                id,
                json!({"boundary_uuid": SessionId::new_random().to_string(), "trigger": "auto",
                    "pre_tokens": 100, "summary": summary}),
            )
        };
        let mut added: Vec<Value> = Vec::new();
        let sent: Vec<&str> = match row {
            1 => {
                added.extend(turn(2));
                added.extend(turn(3));
                vec!["first", "first answer", "u2", "a2", "u3", "a3"]
            }
            2 => {
                added.extend(turn(2));
                added.extend(turn(3));
                added.push(compaction("SUMMARY-1"));
                added.extend(turn(4));
                vec!["SUMMARY-1", "u4", "a4"]
            }
            _ => {
                added.extend(turn(2));
                added.push(compaction("SUMMARY-1"));
                added.extend(turn(5));
                added.push(compaction("SUMMARY-2"));
                added.extend(turn(6));
                vec!["SUMMARY-2", "u6", "a6"]
            }
        };
        append(&file, &added);
        let requests = api.requests().len();
        api.push(Response::sse(&text_response("msg_r", "ok")));
        run(
            "next",
            resume(&api, &proj, &dirs.storage, id).build().unwrap(),
        )
        .await
        .unwrap();
        // A summary is sent behind its preface (C001-T-074).
        let mut expected: Vec<String> = sent
            .iter()
            .map(|s| {
                if s.starts_with("SUMMARY") {
                    format!("{}{s}", oxigent_core::store::restore::SUMMARY_PREFACE)
                } else {
                    (*s).to_owned()
                }
            })
            .collect();
        expected.push("next".to_owned());
        assert_eq!(texts(&api.requests()[requests].body), expected, "row {row}");
    }
}

#[tokio::test]
async fn ts_0918_restored_model_and_mode() {
    for (row, model_option, mode_option, model, callback) in [
        (1, None, None, "m-1", false),
        (2, Some("m-2"), None, "m-2", false),
        (3, None, Some(PermissionMode::Default), "m-1", true),
    ] {
        let dirs = Dirs::new("r0918");
        let proj = dirs.cwd("proj");
        let api = MockApi::start().await.unwrap();
        let (id, file) = session_with(&api, &proj, &dirs.storage, |b| {
            b.model("m-1").permission_mode(PermissionMode::AcceptEdits)
        })
        .await;
        // The resumed session runs in its recorded, canonical directory (C001-REQ-0929), which
        // the temporary directory's spelling need not match (`/var` and `/private/var` on
        // macOS, an 8.3 short name on Windows).
        let recorded = PathBuf::from(records(&file)[0]["cwd"].as_str().unwrap());
        let target = recorded.join("a.rs");
        api.push(Response::sse(&tool_call(
            "msg_w",
            "toolu_w",
            "Write",
            &json!({"file_path": slashed(&target), "content": "fn main() {}\n"}),
        )));
        api.push(Response::sse(&text_response("msg_d", "done")));
        let handler = denying();
        let mut options = resume(&api, &proj, &dirs.storage, id).can_use_tool(handler.clone());
        if let Some(m) = model_option {
            options = options.model(m);
        }
        if let Some(mode) = mode_option {
            options = options.permission_mode(mode);
        }
        let requests = api.requests().len();
        run("next", options.build().unwrap()).await.unwrap();
        assert_eq!(api.requests()[requests].body["model"], model, "row {row}");
        assert_eq!(called(&handler, "Write", "a.rs"), callback, "row {row}");
        assert_eq!(target.exists(), !callback, "row {row}");
    }
}

#[tokio::test]
async fn ts_0919_resuming_a_bypass_session() {
    for opt_in in [false, true] {
        let dirs = Dirs::new("r0919");
        let proj = dirs.cwd("proj");
        let api = MockApi::start().await.unwrap();
        let (id, _) = session_with(&api, &proj, &dirs.storage, |b| {
            b.permission_mode(PermissionMode::BypassPermissions)
                .allow_bypass_permissions(true)
        })
        .await;
        api.push(Response::sse(&tool_call(
            "msg_b",
            "toolu_b",
            "Bash",
            &json!({"command": "make release"}),
        )));
        api.push(Response::sse(&text_response("msg_d", "done")));
        let handler = denying();
        let sink = RecordingSink::new();
        let options = resume(&api, &proj, &dirs.storage, id)
            .can_use_tool(handler.clone())
            .allow_bypass_permissions(opt_in)
            .diagnostics(sink.clone());
        run("next", options.build().unwrap()).await.unwrap();
        assert_eq!(
            called(&handler, "Bash", "make release"),
            !opt_in,
            "{opt_in}"
        );
        let warnings = sink
            .records()
            .iter()
            .filter(|d| d.code.as_deref() == Some("session.bypass_not_restored"))
            .count();
        assert_eq!(warnings, usize::from(!opt_in), "{opt_in}");
    }
}

/// One response with the usage of C001-TS-0920: 100 input and 10 output tokens.
fn priced_response() -> String {
    let events = [
        json!({"type": "message_start", "message": {"id": "msg_u", "type": "message",
            "role": "assistant", "model": "claude-opus-5-5", "content": [], "stop_reason": null,
            "stop_sequence": null, "usage": {"input_tokens": 100, "output_tokens": 1}}}),
        json!({"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
        json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "ok"}}),
        json!({"type": "content_block_stop", "index": 0}),
        json!({"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": null},
            "usage": {"output_tokens": 10}}),
        json!({"type": "message_stop"}),
    ];
    events
        .iter()
        .map(|e| format!("event: {}\ndata: {e}\n\n", e["type"].as_str().unwrap()))
        .collect()
}

#[tokio::test]
async fn ts_0920_totals_after_resume() {
    ts_0920(false).await;
}

#[tokio::test]
async fn ts_0920_totals_after_resume_with_fork() {
    ts_0920(true).await;
}

async fn ts_0920(fork: bool) {
    let dirs = Dirs::new("r0920");
    let proj = dirs.cwd("proj");
    let api = MockApi::start().await.unwrap();
    // The cost of the new turn alone, from a session without history.
    api.push(Response::sse(&priced_response()));
    let fresh = run(
        "x",
        builder(&api, &proj, &dirs.storage)
            .persist_session(false)
            .build()
            .unwrap(),
    )
    .await
    .unwrap();
    let turn_cost = result(&fresh).total_cost_usd;
    assert!(turn_cost > 0.0);
    let (id, file) = new_session(&api, &proj, &dirs.storage).await;
    let cwd = records(&file)[0]["cwd"].clone();
    append(
        &file,
        &[record(
            "turn_end",
            id,
            json!({"result_uuid": SessionId::new_random().to_string(), "subtype": "success",
                "cwd": cwd, "model": "claude-opus-5-5", "permission_mode": "default",
                "model_usage": {"claude-opus-5-5": {"input_tokens": 1000, "output_tokens": 200,
                    "cache_read_input_tokens": 0, "cache_creation_input_tokens": 0,
                    "web_search_requests": 0, "cost_usd": 0.05}},
                "total_cost_usd": 0.05}),
        )],
    );
    api.push(Response::sse(&priced_response()));
    let messages = run(
        "next",
        resume(&api, &proj, &dirs.storage, id)
            .fork_session(fork)
            .build()
            .unwrap(),
    )
    .await
    .unwrap();
    let r = result(&messages);
    assert_eq!(init_id(&messages) != id, fork, "a fork runs under a new ID");
    let input: u64 = r.model_usage.values().map(|m| m.input_tokens).sum();
    let output: u64 = r.model_usage.values().map(|m| m.output_tokens).sum();
    assert_eq!((input, output), (1100, 210));
    assert!(
        (r.total_cost_usd - (0.05 + turn_cost)).abs() < 1e-9,
        "{r:?}"
    );
}

#[tokio::test]
async fn ts_0921_grants_of_the_original_query_are_not_restored() {
    let dirs = Dirs::new("r0921");
    let proj = dirs.cwd("proj");
    let lib = dirs.cwd("lib");
    std::fs::write(lib.join("a.rs"), "fn a() {}\n").unwrap();
    let api = MockApi::start().await.unwrap();
    let (id, _) = session_with(&api, &proj, &dirs.storage, |b| {
        b.additional_directories([&lib])
            .allowed_tools(["Bash(make *)"])
            .disallowed_tools(["WebSearch"])
    })
    .await;
    api.push(Response::sse(&tool_calls(
        "msg_t",
        &[
            (
                "toolu_r",
                "Read",
                json!({"file_path": slashed(&lib.join("a.rs"))}),
            ),
            ("toolu_b", "Bash", json!({"command": "make release"})),
        ],
        "tool_use",
    )));
    api.push(Response::sse(&text_response("msg_d", "done")));
    let handler = denying();
    let requests = api.requests().len();
    run(
        "next",
        resume(&api, &proj, &dirs.storage, id)
            .can_use_tool(handler.clone())
            .build()
            .unwrap(),
    )
    .await
    .unwrap();
    assert!(called(&handler, "Read", "a.rs"));
    assert!(called(&handler, "Bash", "make release"));
    assert!(tool_names(&api.requests()[requests].body).contains(&"WebSearch".to_owned()));
}

/// Starts the child of `test` in `mode` with the arguments `args`.
fn spawn_child(test: &str, mode: &str, args: &[&str], dir: Option<&Path>) -> Child {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args([test, "--exact", "--nocapture", "--test-threads=1"])
        .env(CHILD, format!("{mode}|{}", args.join("|")))
        .stdin(Stdio::null())
        .stdout(Stdio::piped());
    if let Some(dir) = dir {
        command.current_dir(dir);
    }
    command.spawn().unwrap()
}

/// Reads the child's output in a thread; returns a receiver of its lines.
fn lines_of(child: &mut Child) -> std::sync::mpsc::Receiver<String> {
    let out = child.stdout.take().unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    rx
}

/// The child of C001-TS-0922: a session whose Bash call creates `marker` and sleeps.
async fn tool_child(cwd: &str, storage: &str, marker: &str) {
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&tool_call(
        "msg_k",
        "toolu_kill",
        "Bash",
        &json!({"command": format!("touch '{marker}' && sleep 60")}),
    )));
    let options = builder(&api, Path::new(cwd), Path::new(storage))
        .allowed_tools(["Bash"])
        .build()
        .unwrap();
    let mut stream = query("start".to_owned(), options);
    while let Some(item) = stream.next().await {
        if let Ok(Message::System(SystemMessage::Init(init))) = item {
            println!("\nSESSION {}", init.session_id);
        }
    }
}

fn session_line(rx: &std::sync::mpsc::Receiver<String>) -> SessionId {
    loop {
        let line = rx
            .recv_timeout(Duration::from_secs(60))
            .expect("child line");
        if let Some(id) = line.trim().strip_prefix("SESSION ") {
            return id.parse().unwrap();
        }
    }
}

#[tokio::test]
async fn ts_0922_process_killed_while_a_tool_ran() {
    if let Ok(spec) = std::env::var(CHILD) {
        let parts: Vec<&str> = spec.split('|').collect();
        tool_child(parts[1], parts[2], parts[3]).await;
        return;
    }
    let dirs = Dirs::new("r0922");
    let proj = dirs.cwd("proj");
    let marker = dirs.root.join("marker-917");
    let mut child = spawn_child(
        "ts_0922_process_killed_while_a_tool_ran",
        "tool",
        &[
            &proj.display().to_string(),
            &dirs.storage.display().to_string(),
            &slashed(&marker),
        ],
        None,
    );
    let rx = lines_of(&mut child);
    let id = session_line(&rx);
    let deadline = Instant::now() + Duration::from_secs(60);
    while !marker.exists() {
        assert!(Instant::now() < deadline, "marker never created");
        std::thread::sleep(Duration::from_millis(20));
    }
    child.kill().unwrap();
    child.wait().unwrap();
    std::fs::remove_file(&marker).unwrap();
    let file = transcript_of(&dirs.storage, id);
    let last = records(&file).pop().unwrap();
    assert_eq!(last["content"][0]["id"], "toolu_kill", "{last}");
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_r", "ok")));
    run(
        "next",
        resume(&api, &proj, &dirs.storage, id).build().unwrap(),
    )
    .await
    .unwrap();
    let interrupted: Vec<Value> = records(&file)
        .into_iter()
        .filter(|r| r["origin"] == "interrupted")
        .collect();
    assert_eq!(interrupted.len(), 1);
    let block = &interrupted[0]["content"][0];
    assert_eq!(block["tool_use_id"], "toolu_kill");
    assert_eq!(block["is_error"], true);
    assert!(
        block.to_string().to_lowercase().contains("interrupted"),
        "{block}"
    );
    let first = &api.requests()[0].body;
    assert!(
        first["messages"]
            .to_string()
            .contains("\"tool_use_id\":\"toolu_kill\""),
        "{first}"
    );
    assert!(!marker.exists());
}

/// Session T in `a` with `notes.txt` in `a` and `b`.
async fn notes_session(dirs: &Dirs, api: &MockApi) -> (PathBuf, PathBuf, SessionId, PathBuf) {
    let (a, b) = (dirs.cwd("work-a"), dirs.cwd("work-b"));
    std::fs::write(a.join("notes.txt"), "A-NOTES").unwrap();
    std::fs::write(b.join("notes.txt"), "B-NOTES").unwrap();
    let (id, file) = new_session(api, &a, &dirs.storage).await;
    (a, b, id, file)
}

/// The tool results of the request at `index`, as text.
fn results_text(api: &MockApi, index: usize) -> String {
    api.requests()[index].body["messages"].to_string()
}

#[tokio::test]
async fn ts_0941_resume_t_from_b() {
    ts_0941(false).await;
}

#[tokio::test]
async fn ts_0941_resume_t_from_b_with_fork() {
    ts_0941(true).await;
}

async fn ts_0941(fork: bool) {
    let dirs = Dirs::new("r0941");
    let api = MockApi::start().await.unwrap();
    let (a, b, id, file) = notes_session(&dirs, &api).await;
    let recorded_prompt = records(&file)
        .into_iter()
        .find(|r| r["kind"] == "system_prompt")
        .unwrap()["text"]
        .clone();
    api.push(Response::sse(&tool_calls(
        "msg_t",
        &[
            ("toolu_p", "Bash", json!({"command": "pwd"})),
            ("toolu_n", "Read", json!({"file_path": "notes.txt"})),
        ],
        "tool_use",
    )));
    api.push(Response::sse(&text_response("msg_d", "done")));
    let requests = api.requests().len();
    let before = std::fs::read(&file).unwrap();
    let messages = run(
        "next",
        resume(&api, &b, &dirs.storage, id)
            .allowed_tools(["Bash", "Read"])
            .fork_session(fork)
            .build()
            .unwrap(),
    )
    .await
    .unwrap();
    let first = &api.requests()[requests].body;
    let system = match &first["system"] {
        Value::String(s) => s.clone(),
        Value::Array(blocks) => blocks
            .iter()
            .filter_map(|b| b["text"].as_str())
            .collect::<Vec<_>>()
            .join(""),
        _ => String::new(),
    };
    assert_eq!(system, recorded_prompt.as_str().unwrap());
    let results = results_text(&api, requests + 1);
    assert!(
        results.contains("work-a") && !results.contains("work-b"),
        "{results}"
    );
    assert!(
        results.contains("A-NOTES") && !results.contains("B-NOTES"),
        "{results}"
    );
    if !fork {
        assert!(std::fs::read(&file).unwrap().starts_with(&before));
        assert_eq!(transcripts(&dirs.storage), [file]);
        return;
    }
    // The fork's transcript lies beside T's, under the project key of "work-a", and records it.
    assert_eq!(std::fs::read(&file).unwrap(), before);
    let forked = transcript_of(&dirs.storage, init_id(&messages));
    assert_eq!(forked.parent(), file.parent());
    let canonical = records(&file)[0]["cwd"].clone();
    assert!(
        canonical.as_str().unwrap().ends_with("work-a"),
        "{canonical}"
    );
    let fork_records = records(&forked);
    assert_eq!(fork_records[0]["cwd"], canonical);
    assert!(
        fork_records
            .iter()
            .filter(|r| r["kind"] == "turn_end")
            .all(|r| r["cwd"] == canonical)
    );
    let _ = a;
}

fn write_settings(dir: &Path, allow: &str) {
    std::fs::create_dir_all(dir.join(".claude")).unwrap();
    std::fs::write(
        dir.join(".claude/settings.json"),
        json!({"permissions": {"allow": [allow]}}).to_string(),
    )
    .unwrap();
}

#[tokio::test]
async fn ts_0942_settings_trust_and_boundary_come_from_the_recorded_directory() {
    let dirs = Dirs::new("r0942");
    let api = MockApi::start().await.unwrap();
    let (a, b, id, _) = notes_session(&dirs, &api).await;
    write_settings(&a, "Bash(make a)");
    write_settings(&b, "Bash(make b)");
    api.push(Response::sse(&tool_calls(
        "msg_t",
        &[
            ("toolu_a", "Bash", json!({"command": "make a"})),
            ("toolu_b", "Bash", json!({"command": "make b"})),
            (
                "toolu_r",
                "Read",
                json!({"file_path": slashed(&b.join("notes.txt"))}),
            ),
        ],
        "tool_use",
    )));
    api.push(Response::sse(&text_response("msg_d", "done")));
    let handler = denying();
    run(
        "next",
        resume(&api, &b, &dirs.storage, id)
            .setting_sources([oxigent::SettingSource::Project])
            .trust_decision(true)
            .can_use_tool(handler.clone())
            .build()
            .unwrap(),
    )
    .await
    .unwrap();
    assert!(!called(&handler, "Bash", "make a"), "{:?}", handler.calls());
    assert!(called(&handler, "Bash", "make b"));
    assert!(called(&handler, "Read", "notes.txt"));
}

#[tokio::test]
async fn ts_0943_tool_selection_and_rules_still_come_from_the_resuming_query() {
    let dirs = Dirs::new("r0943");
    let api = MockApi::start().await.unwrap();
    let (a, b) = (dirs.cwd("work-a"), dirs.cwd("work-b"));
    let (id, _) = session_with(&api, &a, &dirs.storage, |o| {
        o.allowed_tools(["Bash(make t)"])
    })
    .await;
    api.push(Response::sse(&tool_calls(
        "msg_t",
        &[
            ("toolu_q", "Bash", json!({"command": "make q"})),
            ("toolu_t", "Bash", json!({"command": "make t"})),
        ],
        "tool_use",
    )));
    api.push(Response::sse(&text_response("msg_d", "done")));
    let handler = denying();
    let requests = api.requests().len();
    run(
        "next",
        resume(&api, &b, &dirs.storage, id)
            .allowed_tools(["Bash(make q)"])
            .disallowed_tools(["WebSearch"])
            .can_use_tool(handler.clone())
            .build()
            .unwrap(),
    )
    .await
    .unwrap();
    assert!(!called(&handler, "Bash", "make q"));
    assert!(called(&handler, "Bash", "make t"));
    assert!(!tool_names(&api.requests()[requests].body).contains(&"WebSearch".to_owned()));
}

/// The working-directory warnings of `sink`.
fn cwd_warnings(sink: &RecordingSink) -> Vec<String> {
    sink.records()
        .into_iter()
        .filter(|d| d.code.as_deref() == Some("session.cwd_restored"))
        .map(|d| d.message)
        .collect()
}

/// The child of row 3 of C001-TS-0944: a resume without the `cwd` option.
async fn cwd_child(storage: &str, id: &str) {
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_r", "ok")));
    let sink = RecordingSink::new();
    // No cwd option: the process's current directory is the query's own.
    let scrub: serde_json::Map<String, Value> = support::SCRUBBED
        .iter()
        .map(|v| ((*v).to_owned(), json!("")))
        .collect();
    let options = oxigent::Options::builder()
        .settings_json(json!({"env": scrub}).to_string())
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .storage_dir(storage)
        .persist_session(true)
        .resume(id)
        .diagnostics(sink.clone())
        .build()
        .unwrap();
    run("next", options).await.unwrap();
    for warning in cwd_warnings(&sink) {
        println!("\nWARNING {warning}");
    }
    println!("\nDONE");
}

#[tokio::test]
async fn ts_0944_warning_for_a_query_in_another_directory() {
    if let Ok(spec) = std::env::var(CHILD) {
        let parts: Vec<&str> = spec.split('|').collect();
        cwd_child(parts[1], parts[2]).await;
        return;
    }
    let dirs = Dirs::new("r0944");
    let api = MockApi::start().await.unwrap();
    let (a, b) = (dirs.cwd("work-a"), dirs.cwd("work-b"));
    let (id, _) = new_session(&api, &a, &dirs.storage).await;
    // Rows 1 and 4: the cwd option names another directory, then the recorded one.
    for (cwd, expected) in [(&b, 1), (&a, 0)] {
        api.push(Response::sse(&text_response("msg_r", "ok")));
        let sink = RecordingSink::new();
        run(
            "next",
            resume(&api, cwd, &dirs.storage, id)
                .diagnostics(sink.clone())
                .build()
                .unwrap(),
        )
        .await
        .unwrap();
        let warnings = cwd_warnings(&sink);
        assert_eq!(warnings.len(), expected, "{warnings:?}");
        for w in warnings {
            assert!(w.contains("work-a") && w.contains("work-b"), "{w}");
        }
    }
    // Row 3: no cwd option, the process's current directory is `b`.
    let mut child = spawn_child(
        "ts_0944_warning_for_a_query_in_another_directory",
        "cwd",
        &[&dirs.storage.display().to_string(), &id.to_string()],
        Some(&b),
    );
    let rx = lines_of(&mut child);
    let mut warnings = Vec::new();
    loop {
        let line = rx
            .recv_timeout(Duration::from_secs(60))
            .expect("child line");
        let line = line.trim();
        if line.ends_with("DONE") {
            break;
        }
        if let Some(w) = line.strip_prefix("WARNING ") {
            warnings.push(w.to_owned());
        }
    }
    assert!(child.wait().unwrap().success());
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("work-a") && warnings[0].contains("work-b"));
}

#[tokio::test]
async fn ts_0944_warning_for_a_query_in_another_directory_forking() {
    let dirs = Dirs::new("r0944f");
    let api = MockApi::start().await.unwrap();
    let (a, b) = (dirs.cwd("work-a"), dirs.cwd("work-b"));
    let (id, _) = new_session(&api, &a, &dirs.storage).await;
    api.push(Response::sse(&text_response("msg_f", "ok")));
    let sink = RecordingSink::new();
    let messages = run(
        "next",
        resume(&api, &b, &dirs.storage, id)
            .fork_session(true)
            .diagnostics(sink.clone())
            .build()
            .unwrap(),
    )
    .await
    .unwrap();
    assert_ne!(init_id(&messages), id);
    let warnings = cwd_warnings(&sink);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(
        warnings[0].contains("work-a") && warnings[0].contains("work-b"),
        "{warnings:?}"
    );
}

#[tokio::test]
async fn ts_0945_resume_t_after_its_recorded_directory_changed() {
    for (became_file, fork) in [(false, false), (false, true), (true, false)] {
        let dirs = Dirs::new("r0945");
        let api = MockApi::start().await.unwrap();
        let (a, b) = (dirs.cwd("work-a"), dirs.cwd("work-b"));
        let (id, file) = new_session(&api, &a, &dirs.storage).await;
        std::fs::remove_dir_all(&a).unwrap();
        if became_file {
            std::fs::write(&a, "a file").unwrap();
        }
        let copy = std::fs::read(&file).unwrap();
        let requests = api.requests().len();
        let options = resume(&api, &b, &dirs.storage, id)
            .fork_session(fork)
            .build()
            .unwrap();
        match run("next", options).await {
            Err(error @ Error::Config(_)) => {
                assert_eq!(error.code(), "ERR-CFG-004", "{became_file} {fork}");
                if let Error::Config(config) = &error {
                    assert_eq!(config.option, "resume");
                }
                assert!(error.to_string().contains("work-a"), "{error}");
            }
            other => panic!("{became_file}: {other:?}"),
        }
        assert_eq!(api.requests().len(), requests);
        assert_eq!(std::fs::read(&file).unwrap(), copy);
        assert_eq!(transcripts(&dirs.storage), [file]);
    }
}

#[tokio::test]
async fn ts_0909_a_cut_last_line_after_a_kill_does_not_corrupt_later_appends() {
    let dirs = Dirs::new("r0909");
    let proj = dirs.cwd("proj");
    let api = MockApi::start().await.unwrap();
    let (id, file) = new_session(&api, &proj, &dirs.storage).await;
    let user = serde_json::to_vec(&message(id, "user", text("cut"))).unwrap();
    {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .open(&file)
            .unwrap();
        f.write_all(&user[..40]).unwrap();
    }
    let complete = records(&file).len();
    api.push(Response::sse(&text_response("msg_r", "resumed answer")));
    run(
        "second",
        resume(&api, &proj, &dirs.storage, id).build().unwrap(),
    )
    .await
    .unwrap();
    let schemas = Schemas::published().unwrap();
    let all = records(&file);
    for r in &all[complete..] {
        schemas
            .validate("transcript-record.schema.json", r)
            .unwrap_or_else(|v| panic!("{r}: {v:?}"));
    }
    assert!(std::fs::read(&file).unwrap().ends_with(b"\n"));
    let requests = api.requests().len();
    api.push(Response::sse(&text_response("msg_s", "ok")));
    run(
        "third",
        resume(&api, &proj, &dirs.storage, id).build().unwrap(),
    )
    .await
    .unwrap();
    assert_eq!(
        texts(&api.requests()[requests].body),
        ["first", "first answer", "second", "resumed answer", "third"]
    );
}

/// The child of C001-TS-0906: a 5-turn session with tool calls, whose responses come after
/// 50 ms; it prints each transcript line once its append returned (seen in the file).
async fn kill_child(cwd: &str, storage: &str) {
    let api = MockApi::start().await.unwrap();
    for turn in 1..=5 {
        api.push(
            Response::sse(&support::echo_call(
                &format!("msg_c{turn}"),
                &format!("toolu_{turn}"),
                &format!("echo {turn}"),
            ))
            .header_delay(Duration::from_millis(50)),
        );
        api.push(
            Response::sse(&text_response(
                &format!("msg_t{turn}"),
                &format!("answer {turn}"),
            ))
            .header_delay(Duration::from_millis(50)),
        );
    }
    let options = with_echo(builder(&api, Path::new(cwd), Path::new(storage)))
        .allowed_tools(["echo"])
        .build()
        .unwrap();
    let (client, mut stream) = Client::connect(options).await.unwrap();
    let id = client.session_id();
    let storage = PathBuf::from(storage);
    let watcher = std::thread::spawn(move || {
        let mut printed = 0;
        loop {
            if let Some(path) = transcripts(&storage)
                .into_iter()
                .find(|p| p.to_string_lossy().contains(&id.to_string()))
            {
                let lines = records(&path);
                for line in &lines[printed..] {
                    println!("\nRECORD {line}");
                }
                printed = lines.len();
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    });
    for turn in 1..=5 {
        client.send(format!("turn {turn}")).await.unwrap();
        while let Some(item) = stream.next().await {
            if matches!(item, Ok(Message::Result(_))) {
                break;
            }
        }
    }
    std::thread::sleep(Duration::from_millis(50));
    println!("\nEND");
    drop(watcher);
    client.close().await.unwrap();
}

/// A small seeded generator (xorshift64*).
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D) % n.max(1)
    }
}

/// Runs C001-TS-0906 until `kills` kills fell inside the run.
async fn kill_and_resume(kills: u32) {
    let seed = std::env::var("OXIGENT_TS0906_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| {
            u64::try_from(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
                    % u128::from(u64::MAX),
            )
            .unwrap()
                | 1
        });
    println!("C001-TS-0906 seed {seed}");
    let mut rng = Rng(seed);
    let mut inside = 0;
    let mut draws = 0;
    // The expected length of the child's run after its first record, measured by the runs that
    // ended before their kill; starts at the scripted 10 responses of 50 ms.
    let mut span = Duration::from_millis(700);
    while inside < kills {
        draws += 1;
        assert!(
            draws < kills * 4 + 20,
            "seed {seed}: too few kills inside the run"
        );
        let dirs = Dirs::new("r0906");
        let proj = dirs.cwd("proj");
        let mut child = spawn_child(
            "ts_0906_killed_process_keeps_every_completed_record",
            "kill",
            &[
                &proj.display().to_string(),
                &dirs.storage.display().to_string(),
            ],
            None,
        );
        let rx = lines_of(&mut child);
        let mut reported: Vec<Value> = Vec::new();
        let first = loop {
            let line = rx
                .recv_timeout(Duration::from_secs(60))
                .expect("first record");
            if let Some(r) = line.trim().strip_prefix("RECORD ") {
                reported.push(serde_json::from_str(r).unwrap());
                break Instant::now();
            }
        };
        let point = Duration::from_millis(rng.below(u64::try_from(span.as_millis()).unwrap()));
        let mut ended = false;
        while first.elapsed() < point {
            if let Ok(line) = rx.try_recv() {
                if let Some(r) = line.trim().strip_prefix("RECORD ") {
                    reported.push(serde_json::from_str(r).unwrap());
                } else if line.trim().ends_with("END") {
                    ended = true;
                }
            } else {
                std::thread::sleep(Duration::from_millis(1));
            }
        }
        let running = child.try_wait().unwrap().is_none() && !ended;
        child.kill().unwrap();
        child.wait().unwrap();
        if !running {
            span = span.max(first.elapsed());
            continue;
        }
        while let Ok(line) = rx.try_recv() {
            if let Some(r) = line.trim().strip_prefix("RECORD ") {
                reported.push(serde_json::from_str(r).unwrap());
            }
        }
        inside += 1;
        let id: SessionId = reported[0]["session_id"].as_str().unwrap().parse().unwrap();
        let file = transcript_of(&dirs.storage, id);
        let on_disk = records(&file);
        assert!(
            on_disk.len() >= reported.len() && on_disk[..reported.len()] == reported[..],
            "seed {seed}: reported records lost"
        );
        // Resume and compare the restored history with the reported message records.
        let api = MockApi::start().await.unwrap();
        api.push(Response::sse(&text_response("msg_r", "ok")));
        let options = with_echo(resume(&api, &proj, &dirs.storage, id))
            .build()
            .unwrap();
        run("resumed", options)
            .await
            .unwrap_or_else(|e| panic!("seed {seed}: resume failed: {e}"));
        let sent = api.requests()[0].body["messages"].clone();
        let sent = sent.as_array().unwrap();
        let messages: Vec<&Value> = reported.iter().filter(|r| r["kind"] == "message").collect();
        assert!(sent.len() > messages.len(), "seed {seed}");
        for (record, sent) in messages.iter().zip(sent) {
            assert_eq!(record["role"], sent["role"], "seed {seed}");
            assert_eq!(record["content"], sent["content"], "seed {seed}");
        }
    }
    println!("C001-TS-0906 seed {seed}: {inside} kills inside the run, {draws} draws");
}

#[tokio::test(flavor = "multi_thread")]
async fn ts_0906_killed_process_keeps_every_completed_record() {
    if let Ok(spec) = std::env::var(CHILD) {
        let parts: Vec<&str> = spec.split('|').collect();
        kill_child(parts[1], parts[2]).await;
        return;
    }
    kill_and_resume(5).await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "nfr"]
async fn ts_0906_nfr_loop_killed_process_keeps_every_completed_record_200_runs() {
    kill_and_resume(200).await;
}

/// The records of the fork's transcript after its `session_start` record, with the original's
/// session ID put back, compared with the original's first records.
fn assert_fork_copies(original: &[Value], forked: &[Value], from: SessionId, to: SessionId) {
    let start = &forked[0];
    assert_eq!(start["kind"], "session_start");
    assert_eq!(start["session_id"], to.to_string());
    assert_eq!(
        start["forked_from"],
        json!({"session_id": from.to_string(), "records": original.len()})
    );
    for (copy, record) in forked[1..=original.len()].iter().zip(original) {
        assert_eq!(copy["session_id"], to.to_string());
        let mut back = copy.clone();
        back["session_id"] = json!(from.to_string());
        assert_eq!(&back, record);
    }
}

#[tokio::test]
async fn ts_0928_fork_with_resume_or_continue() {
    for continued in [false, true] {
        let dirs = Dirs::new("f0928");
        let proj = dirs.cwd("proj");
        let api = MockApi::start().await.unwrap();
        let (id, file) = new_session(&api, &proj, &dirs.storage).await;
        let original = records(&file);
        let requests = api.requests().len();
        api.push(Response::sse(&text_response("msg_f", "forked")));
        let options = if continued {
            builder(&api, &proj, &dirs.storage).continue_session(true)
        } else {
            resume(&api, &proj, &dirs.storage, id)
        };
        let messages = run("fork", options.fork_session(true).build().unwrap())
            .await
            .unwrap();
        let fork = init_id(&messages);
        assert_ne!(fork, id, "continued={continued}");
        assert_eq!(result(&messages).session_id, fork);
        let forked = records(&transcript_of(&dirs.storage, fork));
        assert_fork_copies(&original, &forked, id, fork);
        let texts = texts(&api.requests()[requests].body);
        assert_eq!(
            texts,
            ["first", "first answer", "fork"],
            "continued={continued}"
        );
    }
}

/// The transcript's bytes are compared whole: equal bytes have an equal SHA-256 hash.
#[tokio::test]
async fn ts_0929_original_bytes_after_a_fork_and_later_turns() {
    let dirs = Dirs::new("f0929");
    let proj = dirs.cwd("proj");
    let api = MockApi::start().await.unwrap();
    let (id, file) = new_session(&api, &proj, &dirs.storage).await;
    let before = std::fs::read(&file).unwrap();
    api.push(Response::sse(&text_response("msg_1", "one")));
    api.push(Response::sse(&text_response("msg_2", "two")));
    let (client, mut stream) = Client::connect(
        resume(&api, &proj, &dirs.storage, id)
            .fork_session(true)
            .build()
            .unwrap(),
    )
    .await
    .unwrap();
    for prompt in ["turn one", "turn two"] {
        client.send(prompt).await.unwrap();
        while let Some(item) = stream.next().await {
            if matches!(item.unwrap(), Message::Result(_)) {
                break;
            }
        }
    }
    client.close().await.unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), before);
    assert_eq!(transcripts(&dirs.storage).len(), 2);
}

#[tokio::test]
async fn ts_0930_fork_option_alone() {
    let dirs = Dirs::new("f0930");
    let proj = dirs.cwd("proj");
    let api = MockApi::start().await.unwrap();
    match builder(&api, &proj, &dirs.storage)
        .fork_session(true)
        .build()
    {
        Err(error @ Error::Config(_)) => {
            assert_eq!(error.code(), "ERR-CFG-014");
            if let Error::Config(config) = &error {
                assert_eq!(config.option, "fork_session");
            }
        }
        other => panic!("{:?}", other.err()),
    }
    assert!(api.requests().is_empty());
    assert!(transcripts(&dirs.storage).is_empty());
    assert!(!dirs.storage.exists());
}

/// The child of C001-TS-0931: a Client of a new session that completes one turn, waits for a
/// line on its standard input, then completes a second turn and waits for the end of its input.
async fn writer_child(cwd: &str, storage: &str) {
    use std::io::Write;
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_h1", "held one")));
    api.push(Response::sse(&text_response("msg_h2", "held two")));
    let options = builder(&api, Path::new(cwd), Path::new(storage))
        .build()
        .unwrap();
    let (client, mut stream) = Client::connect(options).await.unwrap();
    for (prompt, marker) in [("held turn one", "WRITTEN"), ("held turn two", "MORE")] {
        client.send(prompt).await.unwrap();
        while let Some(item) = stream.next().await {
            match item.unwrap() {
                Message::System(SystemMessage::Init(init)) => {
                    println!("\nSESSION {}", init.session_id);
                }
                Message::Result(_) => break,
                _ => {}
            }
        }
        println!("\n{marker}");
        std::io::stdout().flush().unwrap();
        let mut line = String::new();
        let _ = std::io::stdin().read_line(&mut line);
    }
    client.close().await.unwrap();
}

fn wait_for(rx: &std::sync::mpsc::Receiver<String>, marker: &str) {
    loop {
        let line = rx
            .recv_timeout(Duration::from_secs(60))
            .unwrap_or_else(|_| panic!("child line {marker}"));
        if line.trim_end().ends_with(marker) {
            return;
        }
    }
}

#[tokio::test]
async fn ts_0931_fork_while_another_process_writes() {
    use std::io::Write;
    if let Ok(spec) = std::env::var(CHILD) {
        let parts: Vec<&str> = spec.split('|').collect();
        writer_child(parts[1], parts[2]).await;
        return;
    }
    let dirs = Dirs::new("f0931");
    let proj = dirs.cwd("proj");
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "ts_0931_fork_while_another_process_writes",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env(
            CHILD,
            format!("writer|{}|{}", proj.display(), dirs.storage.display()),
        )
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let rx = lines_of(&mut child);
    let id = session_line(&rx);
    wait_for(&rx, "WRITTEN");
    let file = transcript_of(&dirs.storage, id);
    let written = records(&file);
    let k = written.len();
    assert!(k >= 3, "{written:?}");
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_f", "forked")));
    let messages = run(
        "fork",
        resume(&api, &proj, &dirs.storage, id)
            .fork_session(true)
            .build()
            .unwrap(),
    )
    .await
    .unwrap();
    let fork = init_id(&messages);
    assert_ne!(fork, id);
    let forked = transcript_of(&dirs.storage, fork);
    let before = records(&forked);
    assert_fork_copies(&written, &before, id, fork);
    // The holder writes on; its new records never reach the fork.
    writeln!(input, "go").unwrap();
    wait_for(&rx, "MORE");
    let later = records(&file);
    assert!(later.len() > k && later[..k] == written[..]);
    assert_eq!(records(&forked), before);
    assert!(
        !std::fs::read_to_string(&forked)
            .unwrap()
            .contains("held turn two")
    );
    drop(input);
    assert!(child.wait().unwrap().success());
}
