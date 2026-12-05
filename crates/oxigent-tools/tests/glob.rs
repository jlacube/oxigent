//! C001-T-059: the Glob tool (C001-REQ-0432 to C001-REQ-0437, C001-REQ-0747; C001-IF-012 §7)
//! through the dispatcher and the permission engine. The Grep rows of C001-TS-0762 run with the
//! Grep tool (C001-T-060).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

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
use oxigent_tools::glob::{GlobTool, input_schema};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

fn workdir(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-glob-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let c = std::fs::canonicalize(&dir).unwrap().display().to_string();
    PathBuf::from(c.strip_prefix(r"\\?\").unwrap_or(&c))
}

fn files(w: &Path, names: &[&str]) {
    for n in names {
        let p = w.join(n);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, "password\n").unwrap();
    }
}

fn session(w: &Path, deny: &[&str]) -> Dispatcher {
    let mut rules = RuleSet::new();
    for r in deny {
        rules
            .add_text(
                Layer::Options,
                RuleBehavior::Deny,
                r,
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
    let check = engine.clone();
    let denied: oxigent_tools::glob::ReadDenied = Arc::new(move |p: &Path| {
        check
            .deny_reason("Read", &json!({"file_path": p.to_string_lossy()}))
            .is_some()
    });
    Dispatcher::new(
        vec![DispatchTool {
            handler: Arc::new(GlobTool::new(Some(denied))),
            schema: Arc::new(compile(&input_schema()).unwrap()),
        }],
        Arc::new(engine),
        SessionId::new_random(),
        w.to_path_buf(),
    )
}

async fn glob(d: &Dispatcher, input: Value) -> ToolResultBlock {
    d.dispatch(
        vec![ToolCall {
            id: "g".into(),
            name: "Glob".into(),
            input,
        }],
        &CancellationToken::new(),
    )
    .await
    .results
    .remove(0)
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

/// The listed paths, relative to `w` with `/` separators.
fn listed(b: &ToolResultBlock, w: &Path) -> Vec<String> {
    text(b)
        .lines()
        .filter_map(|l| {
            Path::new(l)
                .strip_prefix(w)
                .ok()
                .map(|r| r.to_string_lossy().replace('\\', "/"))
        })
        .collect()
}

fn sorted(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v
}

#[tokio::test]
async fn glob_syntax_under_the_working_directory_ts_0470() {
    let w = workdir("ts0470");
    files(
        &w,
        &[
            "src/main.rs",
            "src/lib.rs",
            "src/util/mod.rs",
            "docs/a.md",
            "docs/b.txt",
            "README.md",
        ],
    );
    let d = session(&w, &[]);
    for (pattern, paths) in [
        (
            "**/*.rs",
            vec!["src/main.rs", "src/lib.rs", "src/util/mod.rs"],
        ),
        ("src/*.rs", vec!["src/main.rs", "src/lib.rs"]),
        ("docs/?.md", vec!["docs/a.md"]),
        ("docs/[ab].txt", vec!["docs/b.txt"]),
        (
            "**/*.{md,txt}",
            vec!["docs/a.md", "docs/b.txt", "README.md"],
        ),
    ] {
        let b = glob(&d, json!({"pattern": pattern})).await;
        assert_eq!(
            sorted(listed(&b, &w)),
            sorted(paths.iter().map(|s| (*s).to_owned()).collect()),
            "{pattern}"
        );
    }
}

#[tokio::test]
async fn glob_under_a_given_path_and_no_match_ts_0471_ts_0472() {
    let w = workdir("ts0471");
    files(&w, &["src/main.rs", "src/lib.rs", "tests/it.rs"]);
    let d = session(&w, &[]);
    let b = glob(
        &d,
        json!({"pattern": "*.rs", "path": w.join("src").to_string_lossy()}),
    )
    .await;
    assert_eq!(sorted(listed(&b, &w)), vec!["src/lib.rs", "src/main.rs"]);
    // C001-TS-0402, Glob row: a relative path resolves against the working directory.
    let b = glob(&d, json!({"pattern": "*.rs", "path": "src"})).await;
    assert_eq!(sorted(listed(&b, &w)), vec!["src/lib.rs", "src/main.rs"]);
    let b = glob(&d, json!({"pattern": "**/*.py"})).await;
    assert!(!b.is_error && listed(&b, &w).is_empty(), "{}", text(&b));
}

fn touch(p: &Path, t: SystemTime) {
    std::fs::File::options()
        .write(true)
        .open(p)
        .unwrap()
        .set_modified(t)
        .unwrap();
}

#[tokio::test]
async fn glob_order_by_modification_time_ts_0473() {
    let w = workdir("ts0473");
    files(&w, &["a.rs", "b.rs", "c.rs"]);
    let base = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);
    touch(&w.join("a.rs"), base);
    touch(&w.join("b.rs"), base + Duration::from_secs(7200));
    touch(&w.join("c.rs"), base + Duration::from_secs(3600));
    let b = glob(&session(&w, &[]), json!({"pattern": "*.rs"})).await;
    assert_eq!(listed(&b, &w), vec!["b.rs", "c.rs", "a.rs"]);
}

#[tokio::test]
async fn glob_the_100_file_cap_ts_0475() {
    for (count, truncated) in [(100, false), (101, true)] {
        let w = workdir("ts0475");
        let base = SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        for i in 1..=count {
            let p = w.join(format!("f{i:03}.txt"));
            std::fs::write(&p, "x").unwrap();
            touch(&p, base + Duration::from_secs(i));
        }
        let b = glob(&session(&w, &[]), json!({"pattern": "*.txt"})).await;
        let paths = listed(&b, &w);
        assert_eq!(paths.len(), 100, "{count}");
        assert_eq!(paths[0], format!("f{count:03}.txt"));
        assert_eq!(
            text(&b).contains("Results are truncated"),
            truncated,
            "{count}"
        );
    }
}

#[tokio::test]
async fn glob_a_gitignored_file_is_listed_ts_0476() {
    let w = workdir("ts0476");
    files(&w, &["src/main.rs", "target/out.rs", ".git/HEAD"]);
    std::fs::write(w.join(".gitignore"), "target/\n").unwrap();
    let b = glob(&session(&w, &[]), json!({"pattern": "**/*.rs"})).await;
    assert_eq!(sorted(listed(&b, &w)), vec!["src/main.rs", "target/out.rs"]);
}

#[tokio::test]
async fn glob_refuse_a_null_byte_and_missing_directories_ts_0477_ts_0478() {
    let w = workdir("ts0477");
    files(&w, &["src/main.rs", "README.md"]);
    let d = session(&w, &[]);
    for input in [
        json!({"pattern": "*.rs\u{0}../**"}),
        json!({"pattern": "*.rs", "path": format!("{}\u{0}/etc", w.join("src").display())}),
    ] {
        let b = glob(&d, input).await;
        assert!(b.is_error && listed(&b, &w).is_empty(), "{}", text(&b));
    }
    for path in [w.join("nope"), w.join("README.md")] {
        let b = glob(&d, json!({"pattern": "*", "path": path.to_string_lossy()})).await;
        assert_eq!(b.error_kind, Some(ToolErrorKind::NotFound), "{}", text(&b));
        assert!(text(&b).contains("does not exist"));
    }
}

#[tokio::test]
async fn glob_denied_files_are_hidden_ts_0762() {
    let w = workdir("ts0762");
    files(&w, &["src/a.rs", "secrets/k.txt"]);
    let b = glob(
        &session(&w, &["Read(/secrets/**)"]),
        json!({"pattern": "**/*"}),
    )
    .await;
    let paths = listed(&b, &w);
    assert!(paths.contains(&"src/a.rs".to_owned()), "{paths:?}");
    assert!(!text(&b).contains("secrets"), "{}", text(&b));
}
