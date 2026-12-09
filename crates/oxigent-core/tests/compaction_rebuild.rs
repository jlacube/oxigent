//! C001-TC-076 (C001-T-075): what a compaction adds back, through the session with the mocked
//! model client: the rebuilt system prompt (C001-REQ-1006), the project context read again
//! (C001-REQ-1007), the recently used files (C001-REQ-1008) and subdirectory context loaded again
//! on demand (C001-REQ-1009). The file tools are stand-ins named Read, Write and Edit that succeed
//! without touching files; each scenario puts the files on disk itself, as the real tools would,
//! and changes them between the first turn and the compaction. The first turn ends with a
//! response of context size 170 000 on `test-model-200k` (threshold 167 000), so the second
//! turn's first request is the summary request and the one after it is "the next request".
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod common;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use common::*;
use futures_util::StreamExt;
use oxigent_core::diagnostics::{Diagnostics, Sink};
use oxigent_core::permission::gate::{GateDecision, GateRequest, PermissionGate};
use oxigent_core::prompt::context::{ContextLoader, Sources};
use oxigent_core::prompt::environment::Environment;
use oxigent_core::prompt::system::{self, PromptConfig};
use oxigent_core::session::{MessageStream, SessionHandle, SessionSpec, start_client};
use oxigent_model::mock::{MockModelClient, Turn};
use oxigent_model::seam::BoxFuture;
use oxigent_protocol::{Diagnostic, DiagnosticLevel, Message, TerminalReason};
use serde_json::{Value, json};

const MODEL: &str = "test-model-200k";

fn sized(id: &str, blocks: &[Value], stop: &str, size: u64) -> Turn {
    response_full(
        MODEL,
        id,
        blocks,
        stop,
        json!({"input_tokens": size - 1, "output_tokens": 0}),
        json!({"output_tokens": 1}),
    )
}

fn small(id: &str, blocks: &[Value], stop: &str) -> Turn {
    sized(id, blocks, stop, 100)
}

/// A working directory, removed when dropped.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "oxigent-rebuild-{name}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Self(root)
    }

    fn path(&self, rel: &str) -> PathBuf {
        rel.split('/').fold(self.0.clone(), |p, part| p.join(part))
    }

    fn write(&self, rel: &str, content: impl AsRef<[u8]>) {
        let path = self.path(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Denies Read calls of `secret.env`.
struct DenySecret;

impl PermissionGate for DenySecret {
    fn check(&self, request: GateRequest) -> BoxFuture<'static, GateDecision> {
        let denied = request.tool_name == "Read"
            && request.input["file_path"]
                .as_str()
                .is_some_and(|p| p.ends_with("secret.env"));
        let decision = if denied {
            GateDecision::Deny {
                message: "denied by Read(./secret.env)".into(),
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

fn capture() -> (Diagnostics, Arc<Mutex<Vec<Diagnostic>>>) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&seen);
    let sink: Sink = Arc::new(move |d: &Diagnostic| log.lock().unwrap().push(d.clone()));
    (Diagnostics::new(sink, DiagnosticLevel::Warning), seen)
}

/// A spec on `MODEL` in `dir` with the stand-in file tools.
fn spec(dir: &Dir) -> SessionSpec {
    let mut spec = spec_with(&[Echo::new("Read"), Echo::new("Write"), Echo::new("Edit")]);
    spec.init.model = MODEL.into();
    spec.init.cwd.clone_from(&dir.0);
    spec
}

/// The project-context loader of `spec`'s directory for `sources`, installed as the start does.
fn with_context(spec: &mut SessionSpec, sources: Sources, diagnostics: Diagnostics) {
    let loader = Arc::new(ContextLoader::new(
        &spec.init.cwd,
        None,
        None,
        sources,
        diagnostics,
    ));
    spec.project_context = loader.at_start();
    spec.context_loader = Some(loader);
}

/// A call of the stand-in `tool` on `path`.
fn file_call(id: &str, tool: &str, path: &str) -> Value {
    call(id, tool, json!({"file_path": path, "text": ""}))
}

struct Run {
    mock: Arc<MockModelClient>,
    handle: SessionHandle,
    stream: MessageStream,
}

impl Run {
    /// Starts the session; its first turn makes `calls` (one response each), then ends with a
    /// response of context size 170 000.
    async fn first_turn(spec: SessionSpec, calls: Vec<Vec<Value>>) -> Self {
        let mock = Arc::new(MockModelClient::new());
        for (i, blocks) in calls.iter().enumerate() {
            mock.push(small(&format!("msg_c{i}"), blocks, "tool_use"));
        }
        mock.push(sized(
            "msg_end",
            &[text("turn one done")],
            "end_turn",
            170_000,
        ));
        let client: Arc<dyn oxigent_model::seam::ModelClient> = mock.clone();
        let (handle, stream) = start_client(spec, client);
        let mut run = Self {
            mock,
            handle,
            stream,
        };
        run.turn("first").await;
        run
    }

    async fn turn(&mut self, prompt: &str) -> Vec<Message> {
        self.handle.send(prompt.to_owned()).await.unwrap();
        let mut seen = Vec::new();
        while let Some(message) = self.stream.next().await {
            let done = matches!(message, Message::Result(_));
            seen.push(message);
            if done {
                return seen;
            }
        }
        panic!("the stream ended before a result");
    }

    /// The second turn: the summary, then `then` (its last response ends the turn). Returns the
    /// turn's messages.
    async fn compacting_turn(&mut self, then: Vec<Turn>) -> Vec<Message> {
        self.mock
            .push(small("msg_sum", &[text("SUMMARY-ALPHA")], "end_turn"));
        for turn in then {
            self.mock.push(turn);
        }
        self.turn("second").await
    }

    fn bodies(&self) -> Vec<Value> {
        self.mock.requests().into_iter().map(|r| r.body).collect()
    }

    /// The request after the summary request.
    fn next_request(&self) -> Value {
        let all = self.bodies();
        let summary = all
            .iter()
            .position(|b| {
                b["messages"].to_string().contains(
                    oxigent_core::context::compact::prompt_text()
                        .lines()
                        .next()
                        .unwrap(),
                )
            })
            .expect("a summary request");
        all[summary + 1].clone()
    }
}

fn messages_text(body: &Value) -> String {
    body["messages"].to_string()
}

fn system_text(body: &Value) -> String {
    body["system"][0]["text"].as_str().unwrap().to_owned()
}

fn done() -> Turn {
    small("msg_done", &[text("done")], "end_turn")
}

#[tokio::test]
async fn ts_1017_a_recorded_prompt_is_replaced_by_a_freshly_built_one() {
    let dir = Dir::new("1017");
    let mut spec = spec(&dir);
    spec.system_prompt = "RECORDED-PROMPT-R1".into();
    let cwd = dir.0.display().to_string();
    spec.prompt_rebuild = Some(Arc::new(move || {
        PromptConfig::Preset { append: None }
            .build(|| Environment::detect(cwd.clone(), None, "Test OS 1.0".to_owned()))
    }));
    let mut run = Run::first_turn(spec, vec![]).await;
    run.compacting_turn(vec![done()]).await;
    run.turn("third").await;
    let all = run.bodies();
    assert!(system_text(&all[0]).contains("RECORDED-PROMPT-R1"));
    let after = all
        .iter()
        .position(|b| messages_text(b).contains("SUMMARY-ALPHA"))
        .unwrap();
    for body in &all[after..] {
        let prompt = system_text(body);
        assert!(prompt.starts_with(system::preset_text()), "{prompt}");
        assert!(prompt.ends_with("</environment>"));
        assert!(!prompt.contains("RECORDED-PROMPT-R1"));
    }
}

#[tokio::test]
async fn ts_1018_a_custom_string_prompt_is_unchanged_after_compaction() {
    let dir = Dir::new("1018");
    let mut spec = spec(&dir);
    spec.system_prompt = "You are a SQL reviewer.".into();
    spec.prompt_rebuild = Some(Arc::new(|| {
        PromptConfig::Custom("You are a SQL reviewer.".into()).build(|| unreachable!())
    }));
    let mut run = Run::first_turn(spec, vec![]).await;
    run.compacting_turn(vec![done()]).await;
    assert_eq!(system_text(&run.next_request()), "You are a SQL reviewer.");
}

const PROJECT: Sources = Sources {
    user: false,
    project: true,
    local: false,
};

#[tokio::test]
async fn ts_1019_an_edited_claude_md_is_re_injected_with_its_current_content() {
    let dir = Dir::new("1019");
    dir.write("CLAUDE.md", "Use tabs.\n");
    let mut spec = spec(&dir);
    with_context(&mut spec, PROJECT, Diagnostics::disabled());
    let mut run = Run::first_turn(spec, vec![]).await;
    dir.write("CLAUDE.md", "Use spaces.\n");
    run.compacting_turn(vec![done()]).await;
    let next = messages_text(&run.next_request());
    assert!(next.contains("<project-context>") && next.contains("Use spaces."));
    assert!(!next.contains("Use tabs."));
}

#[tokio::test]
async fn ts_1020_a_claude_md_deleted_before_compaction_is_not_re_injected() {
    let dir = Dir::new("1020");
    dir.write("CLAUDE.md", "Use tabs.\n");
    let mut spec = spec(&dir);
    let (diagnostics, seen) = capture();
    with_context(&mut spec, PROJECT, diagnostics);
    let mut run = Run::first_turn(spec, vec![]).await;
    std::fs::remove_file(dir.path("CLAUDE.md")).unwrap();
    run.compacting_turn(vec![done()]).await;
    let next = messages_text(&run.next_request());
    assert!(!next.contains("<project-context>") && !next.contains("Use tabs."));
    assert!(
        !seen
            .lock()
            .unwrap()
            .iter()
            .any(|d| d.message.contains("CLAUDE.md"))
    );
}

#[tokio::test]
async fn ts_1021_a_claude_md_that_became_invalid_utf8_is_skipped_with_a_warning() {
    let dir = Dir::new("1021");
    dir.write("CLAUDE.md", "Use tabs.\n");
    dir.write("CLAUDE.local.md", "Local rule.\n");
    let mut spec = spec(&dir);
    let (diagnostics, seen) = capture();
    let sources = Sources {
        local: true,
        ..PROJECT
    };
    with_context(&mut spec, sources, diagnostics);
    let mut run = Run::first_turn(spec, vec![]).await;
    dir.write("CLAUDE.md", [0xFF, 0xFE, 0x00]);
    run.compacting_turn(vec![done()]).await;
    let next = messages_text(&run.next_request());
    assert!(next.contains("Local rule."));
    let bad = dir.path("CLAUDE.md").display().to_string();
    assert!(
        seen.lock()
            .unwrap()
            .iter()
            .any(|d| d.code.as_deref() == Some("context.file_unreadable")
                && d.message.contains(&bad))
    );
}

#[tokio::test]
async fn ts_1022_no_project_context_without_an_enabled_source() {
    let dir = Dir::new("1022");
    dir.write("CLAUDE.md", "Use tabs.\n");
    let mut spec = spec(&dir);
    with_context(&mut spec, Sources::default(), Diagnostics::disabled());
    let mut run = Run::first_turn(spec, vec![]).await;
    run.compacting_turn(vec![done()]).await;
    assert!(!messages_text(&run.next_request()).contains("Use tabs."));
}

#[tokio::test]
async fn ts_1023_recently_read_files_come_back_with_their_current_content() {
    let dir = Dir::new("1023");
    let a = format!("fn a() {{}}\n{}", "/".repeat(990));
    assert_eq!(a.len(), 1_000);
    dir.write("src/a.rs", &a);
    dir.write("src/b.rs", "b".repeat(1_000));
    let calls = vec![vec![
        file_call("t1", "Read", "src/a.rs"),
        file_call("t2", "Read", "src/b.rs"),
    ]];
    let mut run = Run::first_turn(spec(&dir), calls).await;
    dir.write("src/b.rs", "fn b2() {}");
    run.compacting_turn(vec![done()]).await;
    let next = run.next_request()["messages"][0].to_string();
    assert!(next.contains("fn a() {}") && next.contains(&"/".repeat(990)));
    assert!(next.contains("fn b2() {}"));
}

#[tokio::test]
async fn ts_1024_only_the_5_most_recently_used_files_are_re_injected() {
    let dir = Dir::new("1024");
    let mut calls = Vec::new();
    for n in 1..=7 {
        let content = format!("content of f{n}");
        dir.write(
            &format!("f{n}.txt"),
            format!("{content}{}", " ".repeat(100 - content.len())),
        );
        calls.push(vec![file_call(
            &format!("t{n}"),
            "Read",
            &format!("f{n}.txt"),
        )]);
    }
    let mut run = Run::first_turn(spec(&dir), calls).await;
    run.compacting_turn(vec![done()]).await;
    let next = run.next_request()["messages"][0].to_string();
    for n in 3..=7 {
        assert!(next.contains(&format!("content of f{n}")), "f{n}");
    }
    assert!(!next.contains("content of f1") && !next.contains("content of f2"));
}

#[tokio::test]
async fn ts_1025_files_larger_than_20_000_bytes_come_back_as_their_path_only() {
    for (bytes, holds) in [(20_000, true), (20_001, false)] {
        let dir = Dir::new("1025");
        let first = "BIG-FIRST-LINE\n";
        dir.write(
            "big.txt",
            format!("{first}{}", "x".repeat(bytes - first.len())),
        );
        let calls = vec![vec![file_call("t1", "Read", "big.txt")]];
        let mut run = Run::first_turn(spec(&dir), calls).await;
        run.compacting_turn(vec![done()]).await;
        let next: Value = run.next_request()["messages"][0].clone();
        let text = next.to_string();
        let path = serde_json::to_string(&dir.path("big.txt").display().to_string()).unwrap();
        assert!(text.contains(path.trim_matches('"')), "{bytes}: the path");
        assert_eq!(text.contains("BIG-FIRST-LINE"), holds, "{bytes}");
    }
}

#[tokio::test]
async fn ts_1026_written_and_edited_files_count_as_used() {
    for tool in ["Write", "Edit"] {
        let dir = Dir::new("1026");
        dir.write("out.txt", "OUT-CONTENT\n");
        let calls = vec![vec![file_call("t1", tool, "out.txt")]];
        let mut run = Run::first_turn(spec(&dir), calls).await;
        run.compacting_turn(vec![done()]).await;
        let next = run.next_request()["messages"][0].to_string();
        assert!(
            next.contains("OUT-CONTENT") && next.contains("out.txt"),
            "{tool}"
        );
    }
}

#[tokio::test]
async fn ts_1027_a_file_used_several_times_takes_one_of_the_5_places() {
    let dir = Dir::new("1027");
    for n in 1..=6 {
        dir.write(&format!("f{n}.txt"), format!("content of f{n}\n"));
    }
    let mut calls: Vec<Vec<Value>> = (0..3)
        .map(|i| vec![file_call(&format!("t1{i}"), "Read", "f1.txt")])
        .collect();
    for n in 2..=6 {
        calls.push(vec![file_call(
            &format!("t{n}"),
            "Read",
            &format!("f{n}.txt"),
        )]);
    }
    let mut run = Run::first_turn(spec(&dir), calls).await;
    run.compacting_turn(vec![done()]).await;
    let next = run.next_request()["messages"][0].to_string();
    for n in 2..=6 {
        assert_eq!(next.matches(&format!("content of f{n}")).count(), 1, "f{n}");
    }
    assert!(!next.contains("content of f1"));
}

#[tokio::test]
async fn ts_1028_a_file_deleted_since_its_last_use_is_skipped() {
    let dir = Dir::new("1028");
    dir.write("gone.txt", "GONE\n");
    dir.write("kept.txt", "KEPT\n");
    let calls = vec![vec![
        file_call("t1", "Read", "gone.txt"),
        file_call("t2", "Read", "kept.txt"),
    ]];
    let mut run = Run::first_turn(spec(&dir), calls).await;
    std::fs::remove_file(dir.path("gone.txt")).unwrap();
    let messages = run.compacting_turn(vec![done()]).await;
    let next = run.next_request()["messages"][0].to_string();
    assert!(next.contains("KEPT") && !next.contains("gone.txt"));
    let result = result_of(&messages);
    assert_eq!(result.terminal_reason, Some(TerminalReason::Completed));
    assert!(!result.is_error);
}

#[tokio::test]
async fn ts_1029_a_file_that_grew_to_50_mib_comes_back_as_its_path_only() {
    let dir = Dir::new("1029");
    dir.write("log.txt", format!("LOG-START\n{}", "l".repeat(990)));
    let calls = vec![vec![file_call("t1", "Read", "log.txt")]];
    let mut run = Run::first_turn(spec(&dir), calls).await;
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(dir.path("log.txt"))
        .unwrap();
    file.set_len(52_428_800).unwrap();
    drop(file);
    run.compacting_turn(vec![done()]).await;
    let next = run.next_request()["messages"][0].to_string();
    assert!(next.contains("log.txt") && !next.contains("LOG-START"));
}

#[tokio::test]
async fn ts_1030_a_file_whose_read_was_denied_is_not_re_injected() {
    let dir = Dir::new("1030");
    dir.write("secret.env", "TOKEN=abc123\n");
    let mut spec = spec(&dir);
    spec.gate = Arc::new(DenySecret);
    let calls = vec![vec![file_call("t1", "Read", "secret.env")]];
    let mut run = Run::first_turn(spec, calls).await;
    run.compacting_turn(vec![done()]).await;
    assert!(!messages_text(&run.next_request()).contains("TOKEN=abc123"));
}

#[tokio::test]
async fn ts_1031_1032_subdirectory_context_loads_again_once_after_compaction() {
    for tool in ["Read", "Write", "Edit"] {
        let dir = Dir::new("1031");
        dir.write("src/CLAUDE.md", "SRC-RULES\n");
        for name in ["a", "b", "c"] {
            dir.write(&format!("src/{name}.rs"), format!("fn {name}() {{}}\n"));
        }
        let mut spec = spec(&dir);
        with_context(&mut spec, PROJECT, Diagnostics::disabled());
        let calls = vec![vec![file_call("t1", "Read", "src/a.rs")]];
        let mut run = Run::first_turn(spec, calls).await;
        assert!(
            messages_text(&run.bodies()[1]).contains("SRC-RULES"),
            "loaded before"
        );
        run.compacting_turn(vec![
            small("msg_b", &[file_call("t2", tool, "src/b.rs")], "tool_use"),
            small("msg_c", &[file_call("t3", "Read", "src/c.rs")], "tool_use"),
            done(),
        ])
        .await;
        let all = run.bodies();
        // The request after the use of src/b.rs: SRC-RULES again, once.
        let after_b = all
            .iter()
            .position(|b| messages_text(b).contains("\"tool_use_id\":\"t2\""))
            .unwrap();
        assert_eq!(
            messages_text(&all[after_b]).matches("SRC-RULES").count(),
            1,
            "{tool}"
        );
        // C001-TS-1032: the Read of src/c.rs adds it no second time.
        let last = all.last().unwrap();
        assert!(messages_text(last).contains("\"tool_use_id\":\"t3\""));
        assert_eq!(
            messages_text(last).matches("SRC-RULES").count(),
            1,
            "{tool}"
        );
    }
}

#[test]
fn module_check_recent_files_are_rendered_with_content_or_path() {
    let dir = Dir::new("render");
    dir.write("small.txt", "SMALL\n");
    dir.write("big.txt", "B".repeat(20_001));
    let small = oxigent_core::context::rebuild::file_block(&dir.path("small.txt")).unwrap();
    assert!(small["text"].as_str().unwrap().contains("SMALL"));
    let big = oxigent_core::context::rebuild::file_block(&dir.path("big.txt")).unwrap();
    assert!(!big["text"].as_str().unwrap().contains("BBB"));
    assert!(oxigent_core::context::rebuild::file_block(&dir.path("none.txt")).is_none());
    let _ = Path::new("");
}
