//! C001-T-057: the Write tool and the prior-read rule (C001-REQ-0414 to C001-REQ-0419;
//! C001-IF-012 §5) through the dispatcher and the permission engine, with the Read tool sharing the
//! session's read state. The relaxed rule's dry run is the engine's decision on a Read call.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use oxigent_core::diagnostics::Diagnostics;
use oxigent_core::permission::dirs::{DirForms, OutsideBlocks, WorkingDirs};
use oxigent_core::permission::engine::{EngineConfig, Outcome, PermissionEngine};
use oxigent_core::permission::mode::ModeState;
use oxigent_core::permission::rules::{Layer, RuleSet};
use oxigent_core::tools::dispatch::{DispatchTool, Dispatcher, ToolCall};
use oxigent_core::tools::schema::compile;
use oxigent_model::table::{ModelTable, PriorRead};
use oxigent_protocol::{
    PermissionMode, RuleBehavior, SessionId, ToolErrorKind, ToolResultBlock, ToolResultContent,
};
use oxigent_tools::read::ReadTool;
use oxigent_tools::read_state::ReadState;
use oxigent_tools::write::{PriorReadRule, WriteTool};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

fn workdir(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-write-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let c = std::fs::canonicalize(&dir).unwrap().display().to_string();
    PathBuf::from(c.strip_prefix(r"\\?\").unwrap_or(&c))
}

fn rule_path(p: &Path) -> String {
    let t = p.display().to_string().replace('\\', "/");
    format!("//{}", t.strip_prefix('/').unwrap_or(&t))
}

struct Session {
    d: Dispatcher,
}

struct Setup {
    rules: Vec<(RuleBehavior, String)>,
    mode: PermissionMode,
    prior: PriorRead,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            rules: Vec::new(),
            mode: PermissionMode::AcceptEdits,
            prior: PriorRead::Required,
        }
    }
}

fn session(w: &Path, setup: Setup) -> Session {
    let mut rules = RuleSet::new();
    for (b, t) in &setup.rules {
        rules
            .add_text(Layer::Options, *b, t, &Diagnostics::disabled())
            .unwrap();
    }
    let engine = PermissionEngine::new(EngineConfig {
        rules,
        dirs: WorkingDirs::new(DirForms::of(w, w)),
        blocks: OutsideBlocks::default(),
        mode: Arc::new(ModeState::new(setup.mode, false)),
        cwd: w.to_path_buf(),
        home: None,
        shell_home: None,
        callback: None,
        diagnostics: Diagnostics::disabled(),
    });
    let state = Arc::new(ReadState::default());
    let dry = engine.clone();
    let prior = PriorReadRule {
        rule: setup.prior,
        read_approved: Some(Arc::new(move |p: &Path| {
            dry.decide("Read", &json!({"file_path": p.to_string_lossy()})) == Outcome::Allow
        })),
    };
    let tool =
        |h: Arc<dyn oxigent_core::tools::dispatch::ToolHandler>, schema: Value| DispatchTool {
            handler: h,
            schema: Arc::new(compile(&schema).unwrap()),
        };
    let d = Dispatcher::new(
        vec![
            tool(
                Arc::new(ReadTool::new(Arc::clone(&state))),
                oxigent_tools::read::input_schema(),
            ),
            tool(
                Arc::new(WriteTool::new(state, prior)),
                oxigent_tools::write::input_schema(),
            ),
        ],
        Arc::new(engine),
        SessionId::new_random(),
        w.to_path_buf(),
    );
    Session { d }
}

impl Session {
    async fn call(&self, name: &str, input: Value) -> ToolResultBlock {
        self.d
            .dispatch(
                vec![ToolCall {
                    id: "t".into(),
                    name: name.into(),
                    input,
                }],
                &CancellationToken::new(),
            )
            .await
            .results
            .remove(0)
    }

    async fn read(&self, p: &Path) -> ToolResultBlock {
        self.call("Read", json!({"file_path": p.to_string_lossy()}))
            .await
    }

    async fn write(&self, p: &Path, content: &str) -> ToolResultBlock {
        self.call(
            "Write",
            json!({"file_path": p.to_string_lossy(), "content": content}),
        )
        .await
    }
}

fn text(b: &ToolResultBlock) -> String {
    b.content
        .iter()
        .filter_map(|c| match c {
            ToolResultContent::Text { text } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn asks_for_read(b: &ToolResultBlock, p: &Path) {
    assert_eq!(
        b.error_kind,
        Some(ToolErrorKind::ReadRequired),
        "{}",
        text(b)
    );
    assert_eq!(text(b), format!("Read {} before changing it.", p.display()));
}

#[tokio::test]
async fn write_create_replace_empty_and_twice_ts_0430_to_ts_0433() {
    let w = workdir("ts0430");
    let s = session(&w, Setup::default());
    s.write(&w.join("new.txt"), "hello\n").await;
    assert_eq!(std::fs::read(w.join("new.txt")).unwrap(), b"hello\n");
    std::fs::write(w.join("old.txt"), "old line\nmore\n").unwrap();
    s.read(&w.join("old.txt")).await;
    s.write(&w.join("old.txt"), "new\n").await;
    assert_eq!(std::fs::read(w.join("old.txt")).unwrap(), b"new\n");
    s.write(&w.join("old.txt"), "").await;
    assert_eq!(std::fs::read(w.join("old.txt")).unwrap().len(), 0);
    for _ in 0..2 {
        let b = s.write(&w.join("twice.txt"), "same\n").await;
        assert!(!b.is_error, "{}", text(&b));
    }
    assert_eq!(std::fs::read(w.join("twice.txt")).unwrap(), b"same\n");
}

#[tokio::test]
async fn write_an_edit_deny_rule_blocks_a_write_ts_0434() {
    let w = workdir("ts0434");
    std::fs::write(w.join("locked.txt"), "keep\n").unwrap();
    let rule = format!("Edit({})", rule_path(&w.join("locked.txt")));
    let s = session(
        &w,
        Setup {
            rules: vec![(RuleBehavior::Deny, rule)],
            ..Setup::default()
        },
    );
    s.read(&w.join("locked.txt")).await;
    let b = s.write(&w.join("locked.txt"), "changed\n").await;
    assert_eq!(b.error_kind, Some(ToolErrorKind::PermissionDenied));
    assert_eq!(
        std::fs::read_to_string(w.join("locked.txt")).unwrap(),
        "keep\n"
    );
}

#[tokio::test]
async fn write_directory_chains_and_a_file_parent_ts_0435_ts_0436() {
    let w = workdir("ts0435");
    let s = session(&w, Setup::default());
    s.write(&w.join("a/b/c/new.txt"), "x\n").await;
    assert!(w.join("a/b/c").is_dir());
    assert_eq!(
        std::fs::read_to_string(w.join("a/b/c/new.txt")).unwrap(),
        "x\n"
    );
    let w2 = workdir("ts0436");
    std::fs::write(w2.join("a"), "plain\n").unwrap();
    let s = session(&w2, Setup::default());
    let b = s.write(&w2.join("a/b.txt"), "x\n").await;
    assert!(b.is_error);
    assert_eq!(std::fs::read_to_string(w2.join("a")).unwrap(), "plain\n");
}

#[tokio::test]
async fn write_encodings_ts_0437_to_ts_0441() {
    let w = workdir("ts0437");
    let s = session(&w, Setup::default());
    s.write(&w.join("u.txt"), "naïve ✓\n").await;
    let bytes = std::fs::read(w.join("u.txt")).unwrap();
    assert_eq!(bytes, "naïve ✓\n".as_bytes());
    assert!(!bytes.starts_with(&[0xEF, 0xBB, 0xBF]));
    // UTF-16 replaced by UTF-8.
    let mut u16 = vec![0xFF, 0xFE];
    for u in "old\n".encode_utf16() {
        u16.extend(u.to_le_bytes());
    }
    std::fs::write(w.join("u16.txt"), u16).unwrap();
    s.read(&w.join("u16.txt")).await;
    s.write(&w.join("u16.txt"), "new\n").await;
    assert_eq!(std::fs::read(w.join("u16.txt")).unwrap(), b"new\n");
    // U+FFFD into Latin-1: refused; without it: written.
    std::fs::write(w.join("latin.txt"), b"caf\xe9\n").unwrap();
    s.read(&w.join("latin.txt")).await;
    let b = s.write(&w.join("latin.txt"), "caf\u{FFFD}!\n").await;
    assert_eq!(b.error_kind, Some(ToolErrorKind::EncodingUnsupported));
    assert_eq!(std::fs::read(w.join("latin.txt")).unwrap(), b"caf\xe9\n");
    s.write(&w.join("latin.txt"), "café!\n").await;
    assert_eq!(
        std::fs::read(w.join("latin.txt")).unwrap(),
        "café!\n".as_bytes()
    );
    // U+FFFD into a valid UTF-8 file.
    std::fs::write(w.join("ok.txt"), "plain\n").unwrap();
    s.read(&w.join("ok.txt")).await;
    s.write(&w.join("ok.txt"), "marker \u{FFFD}\n").await;
    assert_eq!(
        std::fs::read(w.join("ok.txt")).unwrap(),
        "marker \u{FFFD}\n".as_bytes()
    );
}

#[tokio::test]
async fn write_refuse_to_overwrite_an_unread_file_ts_0442() {
    let table = ModelTable::release().unwrap();
    for model in ["claude-opus-5-5", "claude-test-unknown-1"] {
        let prior = table.prior_read(model);
        if model == "claude-opus-5-5" && prior != PriorRead::Required {
            eprintln!("{model} relaxes the rule in this table; row run with an unknown model only");
            continue;
        }
        let w = workdir("ts0442");
        std::fs::write(w.join("a.txt"), "keep\n").unwrap();
        let s = session(
            &w,
            Setup {
                prior,
                ..Setup::default()
            },
        );
        asks_for_read(&s.write(&w.join("a.txt"), "new\n").await, &w.join("a.txt"));
        assert_eq!(std::fs::read_to_string(w.join("a.txt")).unwrap(), "keep\n");
    }
}

#[tokio::test]
async fn write_after_a_full_read_and_not_after_a_partial_view_ts_0443_ts_0444_ts_0445() {
    let w = workdir("ts0443");
    std::fs::write(w.join("a.txt"), "keep\n").unwrap();
    let long: String = (0..5000).map(|i| format!("{i:046}\n")).collect();
    std::fs::write(w.join("long.txt"), &long).unwrap();
    let s = session(&w, Setup::default());
    s.read(&w.join("a.txt")).await;
    s.write(&w.join("a.txt"), "new\n").await;
    assert_eq!(std::fs::read_to_string(w.join("a.txt")).unwrap(), "new\n");
    assert!(text(&s.read(&w.join("long.txt")).await).contains("PARTIAL view"));
    asks_for_read(
        &s.write(&w.join("long.txt"), "short\n").await,
        &w.join("long.txt"),
    );
    assert_eq!(std::fs::read_to_string(w.join("long.txt")).unwrap(), long);
    s.write(&w.join("fresh.txt"), "x\n").await;
    assert_eq!(std::fs::read_to_string(w.join("fresh.txt")).unwrap(), "x\n");
}

#[tokio::test]
async fn write_the_relaxed_rule_ts_0446_to_ts_0448() {
    // C001-TS-0446: a file a Read could reach without approval.
    let w = workdir("ts0446");
    std::fs::write(w.join("a.txt"), "keep\n").unwrap();
    let s = session(
        &w,
        Setup {
            prior: PriorRead::Relaxed,
            ..Setup::default()
        },
    );
    s.write(&w.join("a.txt"), "new\n").await;
    assert_eq!(std::fs::read_to_string(w.join("a.txt")).unwrap(), "new\n");
    // C001-TS-0447: seen only as a partial view.
    let long: String = (0..5000).map(|i| format!("{i:046}\n")).collect();
    std::fs::write(w.join("long.txt"), &long).unwrap();
    s.read(&w.join("long.txt")).await;
    asks_for_read(
        &s.write(&w.join("long.txt"), "short\n").await,
        &w.join("long.txt"),
    );
    // C001-TS-0448: a Read would need approval.
    let w2 = workdir("ts0448");
    std::fs::write(w2.join("guarded.txt"), "keep\n").unwrap();
    let g = rule_path(&w2.join("guarded.txt"));
    let s = session(
        &w2,
        Setup {
            prior: PriorRead::Relaxed,
            mode: PermissionMode::Default,
            rules: vec![
                (RuleBehavior::Ask, format!("Read({g})")),
                (RuleBehavior::Allow, format!("Edit({g})")),
            ],
        },
    );
    asks_for_read(
        &s.write(&w2.join("guarded.txt"), "new\n").await,
        &w2.join("guarded.txt"),
    );
    assert_eq!(
        std::fs::read_to_string(w2.join("guarded.txt")).unwrap(),
        "keep\n"
    );
}

#[cfg(any(windows, target_os = "macos"))]
#[tokio::test]
async fn write_a_case_variant_of_the_working_directory_is_inside_ts_0786() {
    let w = workdir("ts0786");
    std::fs::create_dir_all(w.join("src")).unwrap();
    let s = session(&w, Setup::default());
    let variant = PathBuf::from(w.display().to_string().to_uppercase())
        .join("src")
        .join("a.rs");
    let b = s.write(&variant, "fn a() {}\n").await;
    if cfg!(target_os = "macos") {
        // The case rule is Unknown on macOS (C001-IF-011 §6, C001-RISK-018 accepted): the case
        // variant gets the stricter outcome, here the ask outcome without a callback.
        assert_eq!(
            b.error_kind,
            Some(ToolErrorKind::PermissionDenied),
            "{}",
            text(&b)
        );
        return;
    }
    assert!(!b.is_error, "{}", text(&b));
    assert!(w.join("src").join("a.rs").exists());
}
