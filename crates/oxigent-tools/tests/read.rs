//! C001-T-055: the Read tool (C001-REQ-0401 to C001-REQ-0403, C001-REQ-0408 to C001-REQ-0413;
//! C001-IF-012 §4) through the dispatcher and the permission engine in default mode with no
//! callback: reads inside the working directory run, reads outside are denied. The rows of
//! C001-TS-0402 for Write, Edit, Glob and Grep run with those tools (C001-T-057 to C001-T-060).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use oxigent_core::diagnostics::Diagnostics;
use oxigent_core::permission::dirs::{DirForms, OutsideBlocks, WorkingDirs};
use oxigent_core::permission::engine::{EngineConfig, PermissionEngine};
use oxigent_core::permission::mode::ModeState;
use oxigent_core::permission::rules::{Layer, RuleSet};
use oxigent_core::tools::dispatch::{DispatchTool, Dispatcher, ToolCall};
use oxigent_core::tools::schema::compile;
use oxigent_protocol::{
    PermissionMode, RuleBehavior, SessionId, ToolErrorKind, ToolResultBlock, ToolResultContent,
};
use oxigent_tools::read::{ReadTool, input_schema};
use oxigent_tools::read_state::ReadState;
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

fn workdir(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-read-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("w")).unwrap();
    std::fs::canonicalize(dir.join("w")).unwrap()
}

struct Session {
    dispatcher: Dispatcher,
    state: Arc<ReadState>,
}

fn session(w: &Path, deny: &[&str]) -> Session {
    let mut rules = RuleSet::new();
    for rule in deny {
        rules
            .add_text(
                Layer::Options,
                RuleBehavior::Deny,
                rule,
                &Diagnostics::disabled(),
            )
            .unwrap();
    }
    let engine = PermissionEngine::new(EngineConfig {
        rules,
        dirs: WorkingDirs::new(DirForms::of(w, w)),
        blocks: OutsideBlocks::default(),
        mode: Arc::new(ModeState::new(PermissionMode::Default, false)),
        cwd: w.to_path_buf(),
        home: None,
        shell_home: None,
        callback: None,
        diagnostics: Diagnostics::disabled(),
    });
    let state = Arc::new(ReadState::default());
    let dispatcher = Dispatcher::new(
        vec![DispatchTool {
            handler: Arc::new(ReadTool::new(Arc::clone(&state))),
            schema: Arc::new(compile(&input_schema()).unwrap()),
        }],
        Arc::new(engine),
        SessionId::new_random(),
        w.to_path_buf(),
    );
    Session { dispatcher, state }
}

async fn read(s: &Session, input: Value) -> ToolResultBlock {
    s.dispatcher
        .dispatch(
            vec![ToolCall {
                id: "toolu_02".into(),
                name: "Read".into(),
                input,
            }],
            &CancellationToken::new(),
        )
        .await
        .results
        .remove(0)
}

fn text(block: &ToolResultBlock) -> String {
    block
        .content
        .iter()
        .filter_map(|c| match c {
            ToolResultContent::Text { text } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn path_of(p: &Path) -> String {
    p.display().to_string()
}

#[tokio::test]
async fn read_a_relative_path_ts_0401() {
    let w = workdir("ts0401");
    std::fs::create_dir_all(w.join("src")).unwrap();
    std::fs::write(w.join("src/a.txt"), "alpha\n").unwrap();
    let block = read(&session(&w, &[]), json!({"file_path": "src/a.txt"})).await;
    assert!(
        text(&block).lines().any(|l| l == "1\talpha"),
        "{}",
        text(&block)
    );
}

fn absolute_rule(p: &Path) -> String {
    let t = p.display().to_string();
    let t = t.strip_prefix(r"\\?\").unwrap_or(&t).replace('\\', "/");
    format!("//{}", t.strip_prefix('/').unwrap_or(&t))
}

#[tokio::test]
async fn read_a_deny_rule_on_the_absolute_path_applies_ts_0403() {
    let w = workdir("ts0403");
    std::fs::create_dir_all(w.join("secret")).unwrap();
    std::fs::write(w.join("secret/key.txt"), "k-123\n").unwrap();
    let rule = format!("Read({}/**)", absolute_rule(&w.join("secret")));
    let block = read(
        &session(&w, &[&rule]),
        json!({"file_path": "secret/key.txt"}),
    )
    .await;
    assert_eq!(block.error_kind, Some(ToolErrorKind::PermissionDenied));
    assert!(!text(&block).contains("k-123"));
}

#[tokio::test]
async fn read_a_relative_path_climbing_out_is_outside_ts_0404() {
    let w = workdir("ts0404");
    let sibling = w.parent().unwrap().join("sibling");
    std::fs::create_dir_all(&sibling).unwrap();
    std::fs::write(sibling.join("key.txt"), "k-456\n").unwrap();
    let block = read(
        &session(&w, &[]),
        json!({"file_path": "../sibling/key.txt"}),
    )
    .await;
    assert_eq!(
        block.error_kind,
        Some(ToolErrorKind::PermissionDenied),
        "{}",
        text(&block)
    );
    assert!(!text(&block).contains("k-456"));
}

#[tokio::test]
async fn read_two_lines_one_line_and_a_denied_file_ts_0405_ts_0406_ts_0407() {
    let w = workdir("ts0405");
    std::fs::write(w.join("main.rs"), "fn main() {\n}\n").unwrap();
    std::fs::write(w.join("one.txt"), "x").unwrap();
    std::fs::write(w.join("notes.txt"), "private-77\n").unwrap();
    let rule = format!("Read({})", absolute_rule(&w.join("notes.txt")));
    let s = session(&w, &[&rule]);
    assert_eq!(
        text(&read(&s, json!({"file_path": path_of(&w.join("main.rs"))})).await),
        "1\tfn main() {\n2\t}\n"
    );
    assert_eq!(
        text(&read(&s, json!({"file_path": path_of(&w.join("one.txt"))})).await),
        "1\tx\n"
    );
    let denied = read(&s, json!({"file_path": path_of(&w.join("notes.txt"))})).await;
    assert_eq!(denied.error_kind, Some(ToolErrorKind::PermissionDenied));
    assert!(!text(&denied).contains("private-77"));
}

#[tokio::test]
async fn read_paging_ts_0408_ts_0409_ts_0421() {
    let w = workdir("ts0408");
    let ten: String = (1..=10).map(|i| format!("L{i}\n")).collect();
    std::fs::write(w.join("ten.txt"), ten).unwrap();
    let s = session(&w, &[]);
    let file = path_of(&w.join("ten.txt"));
    for (input, expected) in [
        (
            json!({"file_path": file, "offset": 3, "limit": 2}),
            "3\tL3\n4\tL4\n",
        ),
        (
            json!({"file_path": file, "limit": 3}),
            "1\tL1\n2\tL2\n3\tL3\n",
        ),
        (
            json!({"file_path": file, "offset": 8}),
            "8\tL8\n9\tL9\n10\tL10\n",
        ),
        (
            json!({"file_path": file, "offset": 10, "limit": 5}),
            "10\tL10\n",
        ),
    ] {
        assert_eq!(text(&read(&s, input.clone()).await), expected, "{input}");
    }
    let past = text(&read(&s, json!({"file_path": file, "offset": 11})).await);
    assert!(
        past.contains("has 10 lines") && !past.contains("\tL"),
        "{past}"
    );
}

#[tokio::test]
async fn read_empty_and_one_newline_files_ts_0419_ts_0420() {
    let w = workdir("ts0419");
    std::fs::write(w.join("empty.txt"), "").unwrap();
    std::fs::write(w.join("nl.txt"), "\n").unwrap();
    let s = session(&w, &[]);
    let empty = text(&read(&s, json!({"file_path": path_of(&w.join("empty.txt"))})).await);
    assert!(empty.ends_with("is empty."), "{empty}");
    let nl = text(&read(&s, json!({"file_path": path_of(&w.join("nl.txt"))})).await);
    assert_eq!(nl, "1\t\n");
}

#[tokio::test]
async fn read_a_directory_ts_0422() {
    let w = workdir("ts0422");
    std::fs::create_dir_all(w.join("src")).unwrap();
    let block = read(
        &session(&w, &[]),
        json!({"file_path": path_of(&w.join("src"))}),
    )
    .await;
    assert_eq!(block.error_kind, Some(ToolErrorKind::IsDirectory));
    let t = text(&block);
    assert!(
        t.contains("is a directory") && t.contains("Glob") && t.contains("Bash"),
        "{t}"
    );
}

#[tokio::test]
async fn read_binary_files_ts_0423_ts_0424() {
    let w = workdir("ts0423");
    let s = session(&w, &[]);
    for (file, kind) in [
        ("report.xlsx", "xlsx"),
        ("data.parquet", "parquet"),
        ("bundle.zip", "zip"),
        ("logo.png", "png"),
        ("manual.pdf", "pdf"),
    ] {
        std::fs::write(w.join(file), "secret-content").unwrap();
        let block = read(&s, json!({"file_path": path_of(&w.join(file))})).await;
        assert_eq!(block.error_kind, Some(ToolErrorKind::BinaryFile), "{file}");
        let t = text(&block);
        assert!(
            t.contains(kind) && t.contains("xxd") && !t.contains("secret-content"),
            "{t}"
        );
    }
    std::fs::write(w.join("notes.txt"), b"ab\0cd").unwrap();
    let block = read(&s, json!({"file_path": path_of(&w.join("notes.txt"))})).await;
    assert_eq!(block.error_kind, Some(ToolErrorKind::BinaryFile));
    let t = text(&block);
    assert!(
        t.contains("binary") && !t.contains("ab\0") && !t.contains("cd\n"),
        "{t}"
    );
}

#[tokio::test]
async fn read_encodings_and_notebooks_ts_0425_to_ts_0428() {
    let w = workdir("ts0425");
    let s = session(&w, &[]);
    let utf16 = |text: &str, le: bool| -> Vec<u8> {
        let mut bytes = if le {
            vec![0xFF, 0xFE]
        } else {
            vec![0xFE, 0xFF]
        };
        for u in text.encode_utf16() {
            bytes.extend(if le { u.to_le_bytes() } else { u.to_be_bytes() });
        }
        bytes
    };
    let rows: Vec<(&str, Vec<u8>, &str)> = vec![
        ("u16.txt", utf16("hi\n", true), "1\thi\n"),
        (
            "nb.ipynb",
            b"{\"cells\": []}\n".to_vec(),
            "1\t{\"cells\": []}\n",
        ),
        ("enc8.txt", "héllo\n".as_bytes().to_vec(), "1\théllo\n"),
        ("enc16le.txt", utf16("héllo\n", true), "1\théllo\n"),
        ("enc16be.txt", utf16("héllo\n", false), "1\théllo\n"),
        ("latin.txt", b"caf\xe9\n".to_vec(), "1\tcaf\u{FFFD}\n"),
    ];
    for (file, bytes, expected) in rows {
        std::fs::write(w.join(file), bytes).unwrap();
        assert_eq!(
            text(&read(&s, json!({"file_path": path_of(&w.join(file))})).await),
            expected,
            "{file}"
        );
    }
}

#[tokio::test]
async fn read_a_missing_file_ts_0429() {
    let w = workdir("ts0429");
    let block = read(
        &session(&w, &[]),
        json!({"file_path": path_of(&w.join("nope.txt"))}),
    )
    .await;
    assert_eq!(block.error_kind, Some(ToolErrorKind::NotFound));
    assert!(
        text(&block).ends_with("does not exist."),
        "{}",
        text(&block)
    );
}

#[tokio::test]
async fn read_a_missing_required_field_ts_03008() {
    let w = workdir("ts03008");
    std::fs::write(w.join("notes.txt"), "n\n").unwrap();
    let block = read(&session(&w, &[]), json!({})).await;
    assert_eq!(block.tool_use_id, "toolu_02");
    assert_eq!(block.error_kind, Some(ToolErrorKind::InvalidInput));
    assert!(text(&block).contains("file_path"), "{}", text(&block));
}

#[tokio::test]
async fn read_records_the_read_state() {
    let w = workdir("state");
    std::fs::write(w.join("a.txt"), "1\n2\n3\n").unwrap();
    let s = session(&w, &[]);
    read(&s, json!({"file_path": "a.txt", "limit": 1})).await;
    assert!(s.state.get(&w.join("a.txt")).unwrap().partial);
    read(&s, json!({"file_path": "a.txt"})).await;
    assert!(!s.state.get(&w.join("a.txt")).unwrap().partial);
}
