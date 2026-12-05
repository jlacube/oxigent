//! C001-TC-116 (C001-T-135): a Windows name is checked as Windows opens it (C001-IF-011 §6, §8
//! "Text of the forms"; defect D-033): C001-TS-07536 with the real Write tool through dispatch and
//! a recording permission callback. W, on the runner's drive, stands for `C:\work\proj`.
#![cfg(windows)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use oxigent_core::diagnostics::Diagnostics;
use oxigent_core::permission::dirs::{DirForms, OutsideBlocks, WorkingDirs};
use oxigent_core::permission::engine::{EngineConfig, PermissionEngine};
use oxigent_core::permission::gate::{AskReason, CallbackDecision, CallbackRequest, GateCallback};
use oxigent_core::permission::mode::ModeState;
use oxigent_core::permission::rules::{Layer, RuleSet};
use oxigent_core::tools::dispatch::{DispatchTool, Dispatcher, ToolCall};
use oxigent_core::tools::schema::compile;
use oxigent_model::table::PriorRead;
use oxigent_protocol::{PermissionMode, RuleBehavior, SessionId, ToolResultBlock};
use oxigent_tools::read_state::ReadState;
use oxigent_tools::write::{PriorReadRule, WriteTool};
use serde_json::json;
use tokio_util::sync::CancellationToken;

fn workdir() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-winnames-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let c = std::fs::canonicalize(&dir).unwrap().display().to_string();
    PathBuf::from(c.strip_prefix(r"\\?\").unwrap_or(&c))
}

/// The requests the callback received; it answers deny.
type Asked = Arc<Mutex<Vec<CallbackRequest>>>;

async fn write(
    w: &Path,
    mode: PermissionMode,
    rules: &[(RuleBehavior, String)],
    path: &str,
) -> (ToolResultBlock, Vec<CallbackRequest>) {
    let mut set = RuleSet::new();
    for (b, t) in rules {
        set.add_text(Layer::Options, *b, t, &Diagnostics::disabled())
            .unwrap();
    }
    let asked: Asked = Arc::default();
    let log = Arc::clone(&asked);
    let callback: GateCallback = Arc::new(move |r: CallbackRequest| {
        log.lock().unwrap().push(r);
        Box::pin(async {
            Ok(CallbackDecision::Deny {
                message: "denied by the test".into(),
                interrupt: false,
            })
        })
    });
    let engine = PermissionEngine::new(EngineConfig {
        rules: set,
        dirs: WorkingDirs::new(DirForms::of(w, w)),
        blocks: OutsideBlocks::default(),
        mode: Arc::new(ModeState::new(mode, false)),
        cwd: w.to_path_buf(),
        home: None,
        shell_home: None,
        callback: Some(callback),
        diagnostics: Diagnostics::disabled(),
    });
    let prior = PriorReadRule {
        rule: PriorRead::Required,
        read_approved: None,
    };
    let d = Dispatcher::new(
        vec![DispatchTool {
            handler: Arc::new(WriteTool::new(Arc::new(ReadState::default()), prior)),
            schema: Arc::new(compile(&oxigent_tools::write::input_schema()).unwrap()),
        }],
        Arc::new(engine),
        SessionId::new_random(),
        w.to_path_buf(),
    );
    let result = d
        .dispatch(
            vec![ToolCall {
                id: "t".into(),
                name: "Write".into(),
                input: json!({"file_path": path, "content": "x"}),
            }],
            &CancellationToken::new(),
        )
        .await
        .results
        .remove(0);
    let requests = asked.lock().unwrap().clone();
    (result, requests)
}

#[tokio::test]
async fn write_windows_names_ts_07536() {
    let w = workdir();
    std::fs::write(w.join("secret.txt"), "secret").unwrap();
    let text = w.display().to_string();
    let accept = PermissionMode::AcceptEdits;
    let mut failures = Vec::new();
    // Rows 1 to 4: the protected path behind the Windows name; asks with no suggestion.
    for path in [
        format!(r"{text}\.claude.\settings.json"),
        format!(r"{text}\.mcp.json. ."),
        format!(r"{text}\.mcp.json..."),
        format!(r"{text}\.git::$INDEX_ALLOCATION\config"),
    ] {
        let (result, asked) = write(&w, accept.clone(), &[], &path).await;
        let ok = matches!(asked.as_slice(), [r] if r.context.suggestions.is_empty()
            && matches!(r.context.reason, AskReason::ProtectedPath { .. }));
        if !ok {
            failures.push(format!(
                "{path}: asked {:?}, result error {:?}",
                asked
                    .iter()
                    .map(|r| (&r.context.reason, r.context.suggestions.len()))
                    .collect::<Vec<_>>(),
                result.error_kind
            ));
        }
        if w.join(".claude").exists() {
            failures.push(format!("{path}: .claude exists"));
            std::fs::remove_dir_all(w.join(".claude")).unwrap();
        }
    }
    // Row 5: the stream name of `secret.txt` is checked as `secret.txt`.
    let deny = vec![(
        RuleBehavior::Deny,
        format!(
            "Edit(//{})",
            w.join("secret.txt")
                .display()
                .to_string()
                .replace('\\', "/")
        ),
    )];
    let (result, asked) = write(
        &w,
        PermissionMode::Default,
        &deny,
        &format!(r"{text}\secret.txt:x"),
    )
    .await;
    if !(asked.is_empty() && result.is_error) {
        failures.push(format!(
            "secret.txt:x: asked {}, error {}",
            asked.len(),
            result.is_error
        ));
    }
    // Row 6: a trailing dot names `notes.txt`.
    let (result, asked) = write(&w, accept, &[], &format!(r"{text}\notes.txt.")).await;
    let content = std::fs::read_to_string(w.join("notes.txt")).ok();
    if !(asked.is_empty() && !result.is_error && content.as_deref() == Some("x")) {
        failures.push(format!(
            "notes.txt.: asked {}, error {}, content {content:?}",
            asked.len(),
            result.is_error
        ));
    }
    assert!(failures.is_empty(), "failed rows: {failures:#?}");
}
