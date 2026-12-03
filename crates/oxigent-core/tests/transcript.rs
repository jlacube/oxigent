//! C001-TC-068 (C001-T-067): session transcripts. C001-TS-0901 to C001-TS-0905, C001-TS-0907,
//! C001-TS-0908 (without its compaction row), C001-TS-0910, C001-TS-0911, C001-TS-01088 and
//! C001-TS-01089, with module-level checks of the append rules. C001-TS-0906 and C001-TS-0909
//! resume a session and run with resume (C001-T-069), and the compaction row of C001-TS-0908 with
//! compaction (C001-T-074) (D-016). C001-TS-0530 runs with the Bash tool in
//! `crates/oxigent/tests/bash_env.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

#[path = "../../oxigent-it/src/schema.rs"]
mod schema;

mod common;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use common::*;
use oxigent_core::permission::gate::{GateDecision, GateRequest, PermissionGate};
use oxigent_core::permission::mode::ModeState;
use oxigent_core::session::{
    SessionHandle as ClientHandle, SessionSpec, start_client, start_query,
};
use oxigent_core::store::transcript::Transcript;
use oxigent_core::tools::dispatch::{CallContext, CallOutput, DispatchTool, ToolHandler};
use oxigent_core::tools::schema::compile;
use oxigent_model::mock::MockModelClient;
use oxigent_model::seam::{BoxFuture, EventStream, ModelClient, ModelFailure, ModelRequest};
use oxigent_protocol::{
    Message, MessageId, PermissionMode, ResultSubtype, SessionId, SystemMessage, TerminalReason,
    ToolResultContent,
};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

/// A temporary directory, removed when dropped.
struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "oxigent-transcript-{name}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // The drive form on Windows, not the `\\?\` form, so that `.` spellings stay valid.
        let canonical = std::fs::canonicalize(dir).unwrap();
        let text = canonical.to_string_lossy();
        Self(match text.strip_prefix(r"\\?\") {
            Some(rest) if rest.as_bytes().get(1) == Some(&b':') => PathBuf::from(rest),
            _ => canonical.clone(),
        })
    }

    fn join(&self, part: &str) -> PathBuf {
        self.0.join(part)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A working directory and a storage directory under one temporary root.
struct Dirs {
    root: Temp,
    cwd: PathBuf,
    storage: PathBuf,
}

fn dirs(name: &str) -> Dirs {
    let root = Temp::new(name);
    let cwd = root.join("proj");
    std::fs::create_dir_all(&cwd).unwrap();
    let storage = root.join("store");
    Dirs { root, cwd, storage }
}

/// `spec` persisted under `dirs`.
fn persisted(mut spec: SessionSpec, dirs: &Dirs) -> SessionSpec {
    spec.init.cwd.clone_from(&dirs.cwd);
    spec.transcript = Some(Arc::new(Transcript::new(
        &dirs.storage,
        &dirs.cwd,
        spec.session_id,
    )));
    spec
}

/// Every transcript file under `storage`.
fn transcripts(storage: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let Ok(projects) = std::fs::read_dir(storage.join("projects")) else {
        return found;
    };
    for project in projects.flatten() {
        if let Ok(sessions) = std::fs::read_dir(project.path().join("sessions")) {
            for file in sessions.flatten() {
                if file.path().extension().is_some_and(|e| e == "jsonl") {
                    found.push(file.path());
                }
            }
        }
    }
    found.sort();
    found
}

/// The records of a transcript; every line must be one JSON object.
fn records(path: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(path).unwrap();
    assert!(text.ends_with('\n'), "every record ends with a newline");
    text.lines()
        .map(|line| {
            let value: Value = serde_json::from_str(line).unwrap_or_else(|e| panic!("{e}: {line}"));
            assert!(value.is_object(), "{line}");
            value
        })
        .collect()
}

fn kinds(records: &[Value]) -> Vec<String> {
    records
        .iter()
        .map(|r| match r["kind"].as_str().unwrap() {
            "message" => format!(
                "{}:{}",
                r["role"].as_str().unwrap(),
                r["origin"].as_str().unwrap()
            ),
            kind => kind.to_owned(),
        })
        .collect()
}

fn is_uuid(text: &str) -> bool {
    let groups: Vec<&str> = text.split('-').collect();
    groups.iter().map(|g| g.len()).collect::<Vec<_>>() == [8, 4, 4, 4, 12]
        && groups.iter().all(|g| {
            g.chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
        })
}

fn result(messages: &[Message]) -> &oxigent_protocol::ResultMessage {
    result_of(messages)
}

#[tokio::test]
async fn ts_0901_a_transcript_is_created_for_a_new_session() {
    let dirs = dirs("0901");
    let mock = MockModelClient::new();
    mock.push(response("msg_1", &[text("Hi")], "end_turn"));
    let spec = persisted(spec_with(&[]), &dirs);
    let id = spec.session_id;
    collect(start_query(spec, Arc::new(mock), prompt("hello"))).await;
    let files = transcripts(&dirs.storage);
    assert_eq!(files.len(), 1, "{files:?}");
    let stem = files[0].file_stem().unwrap().to_str().unwrap();
    assert!(is_uuid(stem), "{stem}");
    assert_eq!(stem, id.to_string());
}

#[tokio::test]
async fn ts_0902_concurrent_new_sessions_get_distinct_ids_and_transcripts() {
    let dirs = dirs("0902");
    let mut runs = Vec::new();
    for i in 0..20 {
        let mock = MockModelClient::new();
        mock.push(response(
            &format!("msg_{i}"),
            &[text(&format!("answer {i}"))],
            "end_turn",
        ));
        let spec = persisted(spec_with(&[]), &dirs);
        runs.push(tokio::spawn(collect(start_query(
            spec,
            Arc::new(mock),
            prompt(&format!("prompt {i}")),
        ))));
    }
    for run in runs {
        run.await.unwrap();
    }
    let files = transcripts(&dirs.storage);
    assert_eq!(files.len(), 20);
    let mut ids = std::collections::BTreeSet::new();
    for file in &files {
        let id = file.file_stem().unwrap().to_str().unwrap().to_owned();
        let all = records(file);
        assert!(
            all.iter().all(|r| r["session_id"] == id.as_str()),
            "{file:?}"
        );
        // Its prompt and its answer carry the same number: only its own query's records.
        let prompt = all.iter().find(|r| r["origin"] == "prompt").unwrap();
        let answer = all.iter().find(|r| r["origin"] == "response").unwrap();
        let n = prompt["content"][0]["text"]
            .as_str()
            .unwrap()
            .replace("prompt ", "");
        assert_eq!(answer["content"][0]["text"], format!("answer {n}"));
        ids.insert(id);
    }
    assert_eq!(ids.len(), 20);
}

#[tokio::test]
async fn ts_0903_the_session_id_on_init_and_results_across_turns() {
    use futures_util::StreamExt;
    let dirs = dirs("0903");
    let mock = MockModelClient::new();
    for i in 0..3 {
        mock.push(response(&format!("msg_{i}"), &[text("ok")], "end_turn"));
    }
    let spec = persisted(spec_with(&[]), &dirs);
    let (handle, mut stream) = start_client(spec, Arc::new(mock));
    let mut ids = Vec::new();
    match stream.next().await {
        Some(Message::System(SystemMessage::Init(init))) => ids.push(init.session_id),
        other => panic!("init first: {other:?}"),
    }
    for turn in 0..3 {
        handle.send(format!("turn {turn}")).await.unwrap();
        loop {
            if let Some(Message::Result(result)) = stream.next().await {
                ids.push(result.session_id);
                break;
            }
        }
    }
    drop(handle);
    assert_eq!(ids.len(), 4);
    assert!(ids.iter().all(|id| *id == ids[0]));
    let files = transcripts(&dirs.storage);
    assert_eq!(files.len(), 1);
    assert_eq!(
        files[0].file_stem().unwrap().to_str().unwrap(),
        ids[0].to_string()
    );
    let turn_ends = records(&files[0])
        .iter()
        .filter(|r| r["kind"] == "turn_end")
        .count();
    assert_eq!(turn_ends, 3);
}

#[tokio::test]
async fn ts_0904_records_of_a_turn_with_one_tool_call() {
    let dirs = dirs("0904");
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[echo_call("t1", json!({"text": "a.txt"}))],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("done")], "end_turn"));
    let spec = persisted(spec_with(&[echo]), &dirs);
    collect(start_query(spec, Arc::new(mock), prompt("list files"))).await;
    let all = records(&transcripts(&dirs.storage)[0]);
    assert_eq!(
        kinds(&all),
        [
            "session_start",
            "system_prompt",
            "user:prompt",
            "assistant:response",
            "user:tool_results",
            "assistant:response",
            "turn_end"
        ]
    );
    assert_eq!(all[2]["content"][0]["text"], "list files");
    assert_eq!(all[3]["content"][0]["type"], "tool_use");
    assert_eq!(all[3]["api_message_id"], "msg_1");
    assert_eq!(all[4]["content"][0]["tool_use_id"], "t1");
    assert_eq!(all[5]["content"][0]["text"], "done");
}

/// A model client that reads the transcript when it receives each request.
struct Inspecting {
    inner: MockModelClient,
    storage: PathBuf,
    seen: Mutex<Vec<Vec<Value>>>,
}

impl ModelClient for Inspecting {
    fn send(
        &self,
        request: ModelRequest,
        cancel: CancellationToken,
    ) -> BoxFuture<'_, Result<EventStream, ModelFailure>> {
        let now = transcripts(&self.storage)
            .first()
            .map(|p| records(p))
            .unwrap_or_default();
        self.seen.lock().unwrap().push(now);
        self.inner.send(request, cancel)
    }
}

#[tokio::test]
async fn ts_0905_the_tool_result_is_on_disk_when_the_next_request_is_sent() {
    let dirs = dirs("0905");
    let echo = Echo::new("echo");
    let inner = MockModelClient::new();
    inner.push(response(
        "msg_1",
        &[echo_call("t1", json!({"text": "README.md"}))],
        "tool_use",
    ));
    inner.push(response("msg_2", &[text("read it")], "end_turn"));
    let client = Arc::new(Inspecting {
        inner,
        storage: dirs.storage.clone(),
        seen: Mutex::new(Vec::new()),
    });
    let spec = persisted(spec_with(&[echo]), &dirs);
    collect(start_query(
        spec,
        Arc::clone(&client) as Arc<dyn ModelClient>,
        prompt("read"),
    ))
    .await;
    let seen = client.seen.lock().unwrap().clone();
    assert_eq!(seen.len(), 2);
    assert_eq!(
        kinds(&seen[0]),
        ["session_start", "system_prompt", "user:prompt"]
    );
    assert_eq!(kinds(&seen[1]).last().unwrap(), "user:tool_results");
    let end = records(&transcripts(&dirs.storage)[0]);
    let last_message = end.iter().rev().find(|r| r["kind"] == "message").unwrap();
    assert_eq!(last_message["content"][0]["text"], "read it");
}

#[tokio::test]
async fn ts_0907_metadata_after_two_turns() {
    use futures_util::StreamExt;
    let dirs = dirs("0907");
    let mock = MockModelClient::new();
    for (i, (input, output)) in [(100, 20), (50, 10)].into_iter().enumerate() {
        mock.push(response_full(
            "m-1",
            &format!("msg_{i}"),
            &[text("ok")],
            "end_turn",
            json!({"input_tokens": input, "output_tokens": 1}),
            json!({"output_tokens": output}),
        ));
    }
    let mut spec = persisted(spec_with(&[]), &dirs);
    spec.init.model = "m-1".into();
    spec.init.permission_mode = PermissionMode::AcceptEdits;
    let mode = Arc::new(ModeState::new(PermissionMode::AcceptEdits, false));
    spec.transcript = Some(Arc::new(
        Transcript::new(&dirs.storage, &dirs.cwd, spec.session_id).with_mode(mode),
    ));
    let (handle, mut stream) = start_client(spec, Arc::new(mock));
    let mut last = None;
    for turn in 0..2 {
        handle.send(format!("turn {turn}")).await.unwrap();
        loop {
            if let Some(Message::Result(result)) = stream.next().await {
                last = Some(result);
                break;
            }
        }
    }
    drop(handle);
    let last = last.unwrap();
    let all = records(&transcripts(&dirs.storage)[0]);
    let end = all.iter().rev().find(|r| r["kind"] == "turn_end").unwrap();
    let canonical = oxigent_core::store::key::canonical_path(&dirs.cwd).unwrap();
    assert_eq!(end["cwd"], canonical.as_str());
    assert_eq!(end["model"], "m-1");
    assert_eq!(end["permission_mode"], "acceptEdits");
    assert_eq!(end["model_usage"]["m-1"]["input_tokens"], 150);
    assert_eq!(end["model_usage"]["m-1"]["output_tokens"], 30);
    assert_eq!(end["total_cost_usd"], json!(last.total_cost_usd));
    assert_eq!(end["result_uuid"], last.uuid.to_string());
}

/// Denies the calls of the tool named "blocked".
struct DenyBlocked;

impl PermissionGate for DenyBlocked {
    fn check(&self, request: GateRequest) -> BoxFuture<'static, GateDecision> {
        let decision = if request.tool_name == "blocked" {
            GateDecision::Deny {
                message: "not allowed".into(),
                interrupt: false,
            }
        } else {
            GateDecision::Allow {
                updated_input: None,
            }
        };
        Box::pin(async move { decision })
    }
}

#[tokio::test]
async fn ts_0908_every_line_is_one_documented_record() {
    use futures_util::StreamExt;
    let schemas = schema::Schemas::published().expect("schemas/v1 loads");
    let dirs = dirs("0908");
    let (echo, blocked) = (Echo::new("echo"), Echo::new("blocked"));
    let mock = MockModelClient::new();
    // Turn 1: a tool call; turn 2: a denied call; turn 3: thinking and text.
    mock.push(response(
        "msg_1",
        &[text("Plan"), echo_call("t1", json!({"text": "x"}))],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("one")], "end_turn"));
    mock.push(response(
        "msg_3",
        &[json!({"type": "tool_use", "id": "t2", "name": "blocked", "input": {"text": "y"}})],
        "tool_use",
    ));
    mock.push(response("msg_4", &[text("two")], "end_turn"));
    mock.push(response(
        "msg_5",
        &[thinking("hmm", "sig"), text("three")],
        "end_turn",
    ));
    let mut spec = persisted(spec_with(&[echo, blocked]), &dirs);
    spec.gate = Arc::new(DenyBlocked);
    let (handle, mut stream) = start_client(spec, Arc::new(mock));
    for turn in 0..3 {
        handle.send(format!("turn {turn}")).await.unwrap();
        while !matches!(stream.next().await, Some(Message::Result(_))) {}
    }
    drop(handle);
    let all = records(&transcripts(&dirs.storage)[0]);
    assert_eq!(all.iter().filter(|r| r["kind"] == "turn_end").count(), 3);
    for record in &all {
        schemas.assert_valid("transcript-record.schema.json", record);
    }
    let denied = all
        .iter()
        .find(|r| r["origin"] == "tool_results" && r["content"][0]["tool_use_id"] == "t2")
        .expect("the denied call's result");
    assert_eq!(denied["content"][0]["is_error"], true);
}

#[cfg(unix)]
fn symlink_dir(target: &Path, link: &Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}

#[cfg(windows)]
fn symlink_dir(target: &Path, link: &Path) {
    let out = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .unwrap();
    assert!(out.status.success(), "mklink /J: {out:?}");
}

#[tokio::test]
async fn ts_0910_one_key_for_every_spelling_of_one_directory() {
    let root = Temp::new("0910");
    let work = root.join("work");
    let proj = work.join("proj");
    std::fs::create_dir_all(proj.join("sub")).unwrap();
    std::fs::create_dir_all(work.join("proj2")).unwrap();
    std::fs::create_dir_all(root.join("home")).unwrap();
    let link = root.join("home").join("link-to-proj");
    symlink_dir(&proj, &link);
    let storage = root.join("store");
    let run = |cwd: PathBuf| {
        let storage = storage.clone();
        async move {
            let mock = MockModelClient::new();
            mock.push(response("msg_1", &[text("ok")], "end_turn"));
            let mut spec = spec_with(&[]);
            spec.init.cwd.clone_from(&cwd);
            let id = spec.session_id;
            spec.transcript = Some(Arc::new(Transcript::new(&storage, &cwd, id)));
            let messages = collect(start_query(spec, Arc::new(mock), prompt("hi"))).await;
            let file = transcripts(&storage)
                .into_iter()
                .find(|p| p.file_stem().unwrap().to_str().unwrap() == id.to_string())
                .unwrap_or_else(|| panic!("{}: {:?}", cwd.display(), result_of(&messages).errors));
            file.parent().unwrap().parent().unwrap().to_path_buf()
        }
    };
    let first = run(proj.clone()).await;
    let spelled = |s: &str| PathBuf::from(format!("{}{s}", work.display()));
    let sep = std::path::MAIN_SEPARATOR;
    let rows = [
        (spelled(&format!("{sep}proj{sep}")), true),
        (spelled(&format!("{sep}.{sep}proj")), true),
        (link.clone(), true),
        (work.join("proj2"), false),
        (proj.join("sub"), false),
    ];
    for (cwd, same) in rows {
        let key = run(cwd.clone()).await;
        assert_eq!(key == first, same, "{}", cwd.display());
    }
}

#[cfg(unix)]
#[tokio::test]
async fn ts_0911_modes_under_a_permissive_umask() {
    use std::os::unix::fs::PermissionsExt;
    // The umask of the test process is the runner's, 0022 in CI; the modes are set at creation.
    let dirs = dirs("0911");
    let echo = Echo::new("echo");
    let big = "x".repeat(60_000);
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[echo_call("t1", json!({"text": big}))],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("done")], "end_turn"));
    let mut spec = persisted(spec_with(&[echo]), &dirs);
    let spill = Arc::new(oxigent_core::store::spill::SpillDir::persistent(
        &dirs.storage,
        &dirs.cwd,
        spec.session_id,
    ));
    spec.spill = Some(Arc::clone(&spill));
    collect(start_query(spec, Arc::new(mock), prompt("go"))).await;
    let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    let transcript = transcripts(&dirs.storage)[0].clone();
    let spill_dir = spill.dir().unwrap();
    let spilled: Vec<PathBuf> = std::fs::read_dir(&spill_dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    assert_eq!(spilled.len(), 1, "one spilled output");
    assert_eq!(mode(&transcript), 0o600);
    assert_eq!(mode(&spilled[0]), 0o600);
    // Every directory the runtime created, from the storage directory down.
    let mut created = Vec::new();
    for leaf in [transcript.parent().unwrap(), spill_dir.as_path()] {
        let mut dir = leaf.to_path_buf();
        while dir.starts_with(&dirs.storage) {
            created.push(dir.clone());
            dir = dir.parent().unwrap().to_path_buf();
        }
    }
    for dir in created {
        assert_eq!(mode(&dir), 0o700, "{}", dir.display());
    }
}

#[tokio::test]
async fn ts_01088_a_failure_before_the_first_model_request() {
    let dirs = dirs("01088");
    // The session directory path is occupied by a regular file.
    let canonical = oxigent_core::store::key::canonical_path(&dirs.cwd).unwrap();
    let project =
        oxigent_core::store::key::project_dir_blocking(&dirs.storage, &canonical).unwrap();
    let sessions = project.join("sessions");
    std::fs::write(&sessions, b"not a directory").unwrap();
    let mock = Arc::new(MockModelClient::new());
    mock.push(response("msg_1", &[text("Hi")], "end_turn"));
    let spec = persisted(spec_with(&[]), &dirs);
    let messages = collect(start_query(
        spec,
        Arc::clone(&mock) as Arc<dyn ModelClient>,
        prompt("Hi"),
    ))
    .await;
    let result = result(&messages);
    assert_eq!(result.subtype, ResultSubtype::ErrorDuringExecution);
    assert_eq!(
        result.terminal_reason,
        Some(TerminalReason::TurnSetupFailed)
    );
    let errors = result.errors.join("\n");
    assert!(errors.contains(&sessions.display().to_string()), "{errors}");
    assert!(mock.requests().is_empty(), "no model request");
}

/// A tool that replaces the session's transcript with a directory.
#[derive(Clone)]
struct Replace {
    storage: PathBuf,
}

impl ToolHandler for Replace {
    fn name(&self) -> &str {
        "echo"
    }

    fn read_only(&self) -> bool {
        true
    }

    fn call(
        &self,
        _input: Value,
        _ctx: CallContext,
    ) -> BoxFuture<'static, Result<CallOutput, String>> {
        let file = transcripts(&self.storage)[0].clone();
        std::fs::remove_file(&file).unwrap();
        std::fs::create_dir(&file).unwrap();
        Box::pin(async {
            Ok(CallOutput {
                content: vec![ToolResultContent::Text { text: "ok".into() }],
                is_error: false,
                error_kind: None,
            })
        })
    }
}

#[tokio::test]
async fn ts_01089_a_failure_after_the_first_model_request() {
    let dirs = dirs("01089");
    let mock = Arc::new(MockModelClient::new());
    mock.push(response(
        "msg_1",
        &[echo_call("t1", json!({"text": "x"}))],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("done")], "end_turn"));
    let mut spec = persisted(spec_with(&[]), &dirs);
    spec.tools = vec![DispatchTool {
        handler: Arc::new(Replace {
            storage: dirs.storage.clone(),
        }),
        schema: Arc::new(compile(&echo_schema()).unwrap()),
    }];
    spec.tool_definitions =
        vec![json!({"name": "echo", "description": "Echo", "input_schema": echo_schema()})];
    let messages = collect(start_query(
        spec,
        Arc::clone(&mock) as Arc<dyn ModelClient>,
        prompt("Hi"),
    ))
    .await;
    let result = result(&messages);
    assert_eq!(result.subtype, ResultSubtype::ErrorDuringExecution);
    assert!(result.is_error);
    assert_eq!(result.terminal_reason, None);
    let path = transcripts_dir_entry(&dirs.storage);
    let errors = result.errors.join("\n");
    assert!(errors.contains(&path.display().to_string()), "{errors}");
    assert_eq!(mock.requests().len(), 1, "the tool result was never sent");
}

/// The transcript path, a directory now.
fn transcripts_dir_entry(storage: &Path) -> PathBuf {
    let projects = std::fs::read_dir(storage.join("projects")).unwrap();
    for project in projects.flatten() {
        if let Ok(sessions) = std::fs::read_dir(project.path().join("sessions"))
            && let Some(entry) = sessions
                .flatten()
                .find(|e| e.path().extension().is_some_and(|x| x == "jsonl"))
        {
            return entry.path();
        }
    }
    panic!("no transcript entry")
}

// ---- Module level: the append rules (C001-REQ-0903, C001-NFR-008) ---------------------------

#[tokio::test]
async fn transcript_appends_whole_lines_and_names_its_path_on_failure() {
    let dirs = dirs("append");
    let session = SessionId::new_random();
    let transcript = Arc::new(Transcript::new(&dirs.storage, &dirs.cwd, session));
    assert!(
        transcript.path().is_none(),
        "nothing is written before open"
    );
    assert!(!dirs.storage.exists());
    transcript.open().await.unwrap();
    transcript.open().await.unwrap();
    let path = transcript.path().unwrap().to_path_buf();
    transcript
        .append(vec![json!({"n": 1}), json!({"n": 2, "text": "a\nb"})])
        .await
        .unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text.matches('\n').count(), 3, "{text}");
    let all = records(&path);
    assert_eq!(all[0]["kind"], "session_start");
    assert_eq!(all[2]["text"], "a\nb");
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    let error = transcript.append(vec![json!({"n": 3})]).await.unwrap_err();
    assert_eq!(error.path, path);
    assert!(error.to_string().contains(&path.display().to_string()));
}

#[tokio::test]
async fn transcript_a_session_without_persistence_writes_nothing() {
    let dirs = dirs("off");
    let mock = MockModelClient::new();
    mock.push(response("msg_1", &[text("Hi")], "end_turn"));
    let mut spec = spec_with(&[]);
    spec.init.cwd.clone_from(&dirs.cwd);
    collect(start_query(spec, Arc::new(mock), prompt("hello"))).await;
    assert!(!dirs.storage.exists());
    drop(dirs.root);
}

// ---- D-016 to D-018 revision: files of a new session at the first turn's setup -----------------

/// The `sessions/` path of `dirs`'s project, with the project directory created.
fn sessions_path(dirs: &Dirs) -> PathBuf {
    let canonical = oxigent_core::store::key::canonical_path(&dirs.cwd).unwrap();
    oxigent_core::store::key::project_dir_blocking(&dirs.storage, &canonical)
        .unwrap()
        .join("sessions")
}

/// Sends `text` as one turn and returns its result message.
async fn turn(
    handle: &ClientHandle,
    stream: &mut (impl futures_util::Stream<Item = Message> + Unpin),
    text: &str,
) -> oxigent_protocol::ResultMessage {
    use futures_util::StreamExt;
    handle.send(text.to_owned()).await.unwrap();
    loop {
        match stream.next().await {
            Some(Message::Result(result)) => return result,
            Some(_) => {}
            None => panic!("the stream ended before the result of {text:?}"),
        }
    }
}

/// Skips the init message.
async fn skip_init(stream: &mut (impl futures_util::Stream<Item = Message> + Unpin)) {
    use futures_util::StreamExt;
    assert!(matches!(
        stream.next().await,
        Some(Message::System(SystemMessage::Init(_)))
    ));
}

fn assert_setup_failed(result: &oxigent_protocol::ResultMessage) {
    assert_eq!(result.subtype, ResultSubtype::ErrorDuringExecution);
    assert_eq!(
        result.terminal_reason,
        Some(TerminalReason::TurnSetupFailed)
    );
}

#[tokio::test]
async fn ts_0947_a_transcript_created_at_turn_2_after_turn_1_could_not_create_it() {
    let dirs = dirs("0947");
    let sessions = sessions_path(&dirs);
    std::fs::write(&sessions, b"not a directory").unwrap();
    let mock = Arc::new(MockModelClient::new());
    mock.push(response("msg_2", &[text("two")], "end_turn"));
    let spec = persisted(spec_with(&[]), &dirs);
    let id = spec.session_id;
    let (handle, mut stream) = start_client(spec, Arc::clone(&mock) as Arc<dyn ModelClient>);
    skip_init(&mut stream).await;
    assert_setup_failed(&turn(&handle, &mut stream, "first").await);
    std::fs::remove_file(&sessions).unwrap();
    let second = turn(&handle, &mut stream, "second").await;
    assert_eq!(second.subtype, ResultSubtype::Success);
    drop(handle);
    let files = transcripts(&dirs.storage);
    assert_eq!(files.len(), 1);
    assert_eq!(
        files[0].file_stem().unwrap().to_str().unwrap(),
        id.to_string()
    );
    let all = records(&files[0]);
    assert_eq!(
        kinds(&all),
        [
            "session_start",
            "system_prompt",
            "user:prompt",
            "assistant:response",
            "turn_end"
        ]
    );
    assert_eq!(all[2]["content"][0]["text"], "second");
    assert_eq!(all[3]["content"][0]["text"], "two");
    assert!(
        !std::fs::read_to_string(&files[0])
            .unwrap()
            .contains("first")
    );
    let requests = mock.requests();
    assert_eq!(requests.len(), 1);
    let messages = requests[0].body["messages"].to_string();
    assert!(messages.contains("second"), "{messages}");
    assert!(!messages.contains("first"), "{messages}");
}

/// Module level (a): a file at the transcript's path that is no transcript is replaced at the
/// retry; a file that is a transcript is kept (C001-IF-010 §1, §4).
#[tokio::test]
async fn transcript_a_leftover_file_is_replaced_at_the_retry_and_a_transcript_is_kept() {
    let session = SessionId::new_random();
    let line_dirs = dirs("a-line");
    let canonical = oxigent_core::store::key::canonical_path(&line_dirs.cwd).unwrap();
    let start_line = oxigent_core::store::record::line(
        &oxigent_core::store::record::session_start(session, &canonical),
    );
    let leftovers: [(&str, Vec<u8>); 2] =
        [("empty", Vec::new()), ("cut", start_line[..30].to_vec())];
    for (name, leftover) in leftovers {
        let dirs = dirs(&format!("a-{name}"));
        let sessions = sessions_path(&dirs);
        std::fs::write(&sessions, b"x").unwrap();
        let transcript = Arc::new(Transcript::new(&dirs.storage, &dirs.cwd, session));
        transcript.open().await.expect_err("turn 1's setup fails");
        std::fs::remove_file(&sessions).unwrap();
        std::fs::create_dir(&sessions).unwrap();
        let path = sessions.join(format!("{session}.jsonl"));
        std::fs::write(&path, &leftover).unwrap();
        transcript.open().await.expect("turn 2's setup");
        let text = std::fs::read_to_string(&path).unwrap();
        let all = records(&path);
        assert_eq!(kinds(&all), ["session_start"], "{name}: {text}");
        assert_eq!(text.matches("session_start").count(), 1, "{name}: {text}");
    }
    // A file that is a transcript is kept as it is.
    let dirs = dirs("a-kept");
    let sessions = sessions_path(&dirs);
    std::fs::create_dir_all(&sessions).unwrap();
    let path = sessions.join(format!("{session}.jsonl"));
    let mut kept = start_line.clone();
    kept.extend_from_slice(b"{\"v\":1,\"kind\":\"later\"}\n");
    std::fs::write(&path, &kept).unwrap();
    let transcript = Arc::new(Transcript::new(&dirs.storage, &dirs.cwd, session));
    transcript.open().await.unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), kept);
}

/// Module level (b): a cut final line is removed before the next append (C001-IF-009).
#[tokio::test]
async fn transcript_a_cut_final_line_is_removed_before_the_next_append() {
    use oxigent_core::store::record::{self, Origin};
    let schemas = schema::Schemas::published().expect("schemas/v1 loads");
    let dirs = dirs("b");
    let session = SessionId::new_random();
    let transcript = Arc::new(Transcript::new(&dirs.storage, &dirs.cwd, session));
    transcript.open().await.unwrap();
    let path = transcript.path().unwrap().to_path_buf();
    let user = |text: &str| {
        record::message(
            session,
            MessageId::new_random(),
            Origin::Prompt,
            &[json!({"type": "text", "text": text})],
            None,
        )
    };
    let cut = record::line(&user("cut by a kill"));
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .open(&path)
        .unwrap();
    std::io::Write::write_all(&mut file, &cut[..40]).unwrap();
    drop(file);
    transcript.append(vec![user("next")]).await.unwrap();
    let all = records(&path);
    assert_eq!(kinds(&all), ["session_start", "user:prompt"]);
    assert_eq!(all[1]["content"][0]["text"], "next");
    for record in &all {
        schemas.assert_valid("transcript-record.schema.json", record);
    }
}

fn set_read_only(path: &Path, read_only: bool) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = if read_only { 0o400 } else { 0o600 };
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    }
    #[cfg(windows)]
    {
        let mut permissions = std::fs::metadata(path).unwrap().permissions();
        #[allow(clippy::permissions_set_readonly_false)] // the read-only attribute on Windows
        permissions.set_readonly(read_only);
        std::fs::set_permissions(path, permissions).unwrap();
    }
}

/// Module level (c): the prompt record is written before the prompt joins the history
/// (architecture §6.2); a failed append is `turn_setup_failed` with no request.
#[tokio::test]
async fn transcript_the_prompt_record_is_written_before_the_history() {
    let dirs = dirs("c");
    let mock = Arc::new(MockModelClient::new());
    mock.push(response("msg_1", &[text("one")], "end_turn"));
    mock.push(response("msg_3", &[text("three")], "end_turn"));
    let spec = persisted(spec_with(&[]), &dirs);
    let (handle, mut stream) = start_client(spec, Arc::clone(&mock) as Arc<dyn ModelClient>);
    skip_init(&mut stream).await;
    assert_eq!(
        turn(&handle, &mut stream, "first").await.subtype,
        ResultSubtype::Success
    );
    let path = transcripts(&dirs.storage)[0].clone();
    set_read_only(&path, true);
    assert_setup_failed(&turn(&handle, &mut stream, "second").await);
    assert_eq!(mock.requests().len(), 1, "no request for turn 2");
    set_read_only(&path, false);
    assert_eq!(
        turn(&handle, &mut stream, "third").await.subtype,
        ResultSubtype::Success
    );
    drop(handle);
    let requests = mock.requests();
    assert_eq!(requests.len(), 2);
    let messages = requests[1].body["messages"].to_string();
    for held in ["first", "one", "third"] {
        assert!(messages.contains(held), "{held}: {messages}");
    }
    assert!(!messages.contains("second"), "{messages}");
    assert!(!std::fs::read_to_string(&path).unwrap().contains("second"));
}

/// Whether the test can take the exclusive lock of `path` itself.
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

/// Module level (d): a lock taken before a failed transcript creation stays held, and the next
/// setup does not open it again (C001-IF-010 §5 "After a failed setup").
#[tokio::test]
async fn transcript_the_lock_is_kept_after_a_failed_setup() {
    use futures_util::StreamExt;
    let dirs = dirs("d");
    let mock = Arc::new(MockModelClient::new());
    mock.push(response("msg_2", &[text("two")], "end_turn"));
    let spec = persisted(spec_with(&[]), &dirs);
    let id = spec.session_id;
    let sessions = sessions_path(&dirs);
    let occupied = sessions.join(format!("{id}.jsonl"));
    std::fs::create_dir_all(&occupied).unwrap();
    let lock = sessions.join(format!("{id}.lock"));
    let (handle, mut stream) = start_client(spec, Arc::clone(&mock) as Arc<dyn ModelClient>);
    skip_init(&mut stream).await;
    let first = turn(&handle, &mut stream, "first").await;
    assert_setup_failed(&first);
    assert!(
        first
            .errors
            .join("\n")
            .contains(&occupied.display().to_string()),
        "{:?}",
        first.errors
    );
    assert!(!lock_is_free(&lock), "held while the session is open");
    std::fs::remove_dir(&occupied).unwrap();
    assert_eq!(
        turn(&handle, &mut stream, "second").await.subtype,
        ResultSubtype::Success
    );
    assert!(occupied.is_file(), "the transcript is created");
    assert!(!lock_is_free(&lock), "still held");
    drop(handle);
    while stream.next().await.is_some() {}
    let mut free = false;
    for _ in 0..50 {
        free = lock_is_free(&lock);
        if free {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert!(free, "released once the session is closed");
}
