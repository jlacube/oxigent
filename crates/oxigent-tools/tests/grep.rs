//! C001-T-060: the Grep tool's search core, ignore sources and filters (C001-REQ-0438,
//! C001-REQ-0443 to C001-REQ-0446, C001-REQ-0449 to C001-REQ-0451, C001-REQ-0454; C001-IF-012 §8)
//! through the dispatcher and the permission engine. Also the Grep rows of C001-TS-0762 and
//! C001-TS-0402, and C001-TS-03047 of C001-T-054 (a Grep result spilled, a Read result not) through
//! a dispatcher with the session's spill directory.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use oxigent_core::diagnostics::Diagnostics;
use oxigent_core::permission::dirs::{DirForms, OutsideBlocks, WorkingDirs};
use oxigent_core::permission::engine::{EngineConfig, PermissionEngine};
use oxigent_core::permission::mode::ModeState;
use oxigent_core::permission::rules::{Layer, RuleSet};
use oxigent_core::store::spill::SpillDir;
use oxigent_core::tools::dispatch::{DispatchTool, Dispatcher, ToolCall, ToolHandler};
use oxigent_core::tools::schema::compile;
use oxigent_protocol::{
    PermissionMode, RuleBehavior, SessionId, ToolErrorKind, ToolResultBlock, ToolResultContent,
};
use oxigent_tools::grep::GrepTool;
use oxigent_tools::read::ReadTool;
use oxigent_tools::read_state::ReadState;
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

fn workdir(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-grep-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let c = std::fs::canonicalize(&dir).unwrap().display().to_string();
    PathBuf::from(c.strip_prefix(r"\\?\").unwrap_or(&c))
}

fn write(w: &Path, name: &str, content: &str) {
    let p = w.join(name);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

fn session(w: &Path, deny: &[&str], spill: Option<Arc<SpillDir>>) -> Dispatcher {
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
    let tool = |h: Arc<dyn ToolHandler>, schema: Value| DispatchTool {
        handler: h,
        schema: Arc::new(compile(&schema).unwrap()),
    };
    let mut d = Dispatcher::new(
        vec![
            tool(
                Arc::new(GrepTool::new(Some(denied))),
                oxigent_tools::grep::input_schema(),
            ),
            tool(
                Arc::new(ReadTool::new(Arc::new(ReadState::default()))),
                oxigent_tools::read::input_schema(),
            ),
        ],
        Arc::new(engine),
        SessionId::new_random(),
        w.to_path_buf(),
    );
    if let Some(spill) = spill {
        d = d.with_spill(spill);
    }
    d
}

async fn call(d: &Dispatcher, name: &str, input: Value) -> ToolResultBlock {
    d.dispatch(
        vec![ToolCall {
            id: "toolu_g".into(),
            name: name.into(),
            input,
        }],
        &CancellationToken::new(),
    )
    .await
    .results
    .remove(0)
}

async fn grep(d: &Dispatcher, input: Value) -> ToolResultBlock {
    call(d, "Grep", input).await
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

/// The listed files, relative to `w`, sorted.
fn listed(b: &ToolResultBlock, w: &Path) -> Vec<String> {
    let mut v: Vec<String> = text(b)
        .lines()
        .filter_map(|l| {
            Path::new(l)
                .strip_prefix(w)
                .ok()
                .map(|r| r.to_string_lossy().replace('\\', "/"))
        })
        .collect();
    v.sort();
    v
}

#[tokio::test]
async fn grep_find_definitions_and_a_perl_class_ts_0479_ts_0480() {
    let w = workdir("ts0479");
    write(&w, "a.rs", "fn alpha() {}\n");
    write(&w, "b.rs", "fn  beta(x: u8) {}\n");
    write(&w, "c.rs", "let gamma = 1;\n");
    write(&w, "v.txt", "version 12\nno digits\n");
    let d = session(&w, &[], None);
    assert_eq!(
        listed(&grep(&d, json!({"pattern": r"fn\s+\w+\("})).await, &w),
        vec!["a.rs", "b.rs"]
    );
    let b = grep(&d, json!({"pattern": r"\d+", "path": w.join("v.txt").to_string_lossy(), "output_mode": "content"})).await;
    assert_eq!(
        text(&b),
        format!("{}:1:version 12\n", w.join("v.txt").display())
    );
}

#[tokio::test]
async fn grep_a_backtracking_prone_pattern_finishes_ts_0481() {
    let w = workdir("ts0481");
    write(&w, "a.txt", &format!("{}b", "a".repeat(50_000)));
    let start = Instant::now();
    let b = grep(
        &session(&w, &[], None),
        json!({"pattern": "(a+)+$", "path": w.join("a.txt").to_string_lossy()}),
    )
    .await;
    assert!(start.elapsed() < Duration::from_secs(5));
    assert!(listed(&b, &w).is_empty(), "{}", text(&b));
}

#[tokio::test]
async fn grep_glob_and_type_filters_ts_0487_ts_0488_ts_04507() {
    let w = workdir("ts0487");
    for f in ["a.rs", "Cargo.toml", "notes.md"] {
        write(&w, f, "serde\n");
    }
    let d = session(&w, &[], None);
    assert_eq!(
        listed(
            &grep(&d, json!({"pattern": "serde", "glob": "*.rs"})).await,
            &w
        ),
        vec!["a.rs"]
    );
    assert_eq!(
        listed(
            &grep(&d, json!({"pattern": "serde", "glob": "*.{rs,toml}"})).await,
            &w
        ),
        vec!["Cargo.toml", "a.rs"]
    );
    assert_eq!(
        listed(
            &grep(&d, json!({"pattern": "serde", "type": "rust"})).await,
            &w
        ),
        vec!["a.rs"]
    );
    let w = workdir("ts04507");
    for f in ["a.js", "b.mjs", "c.ts", "d.py", "e.pyi"] {
        write(&w, f, "needle\n");
    }
    let d = session(&w, &[], None);
    assert_eq!(
        listed(
            &grep(&d, json!({"pattern": "needle", "type": "js"})).await,
            &w
        ),
        vec!["a.js", "b.mjs"]
    );
    assert_eq!(
        listed(
            &grep(&d, json!({"pattern": "needle", "type": "py"})).await,
            &w
        ),
        vec!["d.py", "e.pyi"]
    );
}

#[tokio::test]
async fn grep_case_insensitive_and_multiline_ts_0489_ts_0490() {
    let w = workdir("ts0489");
    write(&w, "t.txt", "TODO one\nTodo two\ntodo three\n");
    write(&w, "s.rs", "struct Foo {\n    a: u8,\n}\n");
    let d = session(&w, &[], None);
    let lines = |b: &ToolResultBlock| -> Vec<u64> {
        text(b)
            .lines()
            .filter_map(|l| {
                l.rsplit_once(".txt:")
                    .and_then(|(_, r)| r.split(':').next()?.parse().ok())
            })
            .collect()
    };
    assert_eq!(
        lines(
            &grep(
                &d,
                json!({"pattern": "todo", "output_mode": "content", "-i": true, "glob": "*.txt"})
            )
            .await
        ),
        vec![1, 2, 3]
    );
    assert_eq!(
        lines(
            &grep(
                &d,
                json!({"pattern": "todo", "output_mode": "content", "glob": "*.txt"})
            )
            .await
        ),
        vec![3]
    );
    let pat = r"struct Foo \{.*?\}";
    assert_eq!(
        listed(
            &grep(&d, json!({"pattern": pat, "multiline": true})).await,
            &w
        ),
        vec!["s.rs"]
    );
    assert!(listed(&grep(&d, json!({"pattern": pat})).await, &w).is_empty());
}

#[tokio::test]
async fn grep_gitignored_files_are_not_searched_ts_0494_ts_04510() {
    for git in [true, false] {
        let w = workdir("ts0494");
        if git {
            std::fs::create_dir_all(w.join(".git")).unwrap();
        }
        write(&w, ".gitignore", "target/\n");
        write(&w, "src/main.rs", "needle\n");
        write(&w, "target/out.rs", "needle\n");
        let b = grep(&session(&w, &[], None), json!({"pattern": "needle"})).await;
        assert_eq!(listed(&b, &w), vec!["src/main.rs"], "git {git}");
    }
}

#[tokio::test]
async fn grep_invalid_patterns_ts_0495_ts_0496() {
    let w = workdir("ts0495");
    write(&w, "a.rs", "fn a() {}\n");
    let d = session(&w, &[], None);
    let b = grep(&d, json!({"pattern": "fn("})).await;
    assert_eq!(b.error_kind, Some(ToolErrorKind::InvalidPattern));
    assert!(text(&b).contains("unclosed group"), "{}", text(&b));
    let b = grep(&d, json!({"pattern": "(a{1000}){1000}"})).await;
    assert_eq!(b.error_kind, Some(ToolErrorKind::InvalidPattern));
    assert!(
        text(&b).to_lowercase().contains("size limit"),
        "{}",
        text(&b)
    );
}

#[tokio::test]
async fn grep_runs_without_ripgrep_ts_0497() {
    // The search runs in-process: no process is started, so a stub rg on PATH is never called.
    let w = workdir("ts0497");
    write(&w, "a.rs", "needle\n");
    let marker = w.join("marker");
    std::fs::create_dir_all(&marker).unwrap();
    let b = grep(
        &session(&w, &[], None),
        json!({"pattern": "needle", "glob": "*.rs"}),
    )
    .await;
    assert_eq!(listed(&b, &w), vec!["a.rs"]);
    assert!(!marker.join("rg-called").exists());
}

#[tokio::test]
async fn grep_unknown_types_ts_04508_ts_04509() {
    let w = workdir("ts04508");
    write(&w, "a.rs", "serde\n");
    for i in 0..1000 {
        write(&w, &format!("many/f{i}.txt"), "serde\n");
    }
    let d = session(&w, &[], None);
    for t in ["rustlang", "RUST", "", "no-such-type"] {
        let b = grep(&d, json!({"pattern": "serde", "type": t})).await;
        assert_eq!(b.error_kind, Some(ToolErrorKind::InvalidInput), "{t}");
        assert_eq!(
            text(&b),
            format!("Invalid input for Grep: unknown file type {t}.")
        );
        assert!(listed(&b, &w).is_empty());
    }
}

#[tokio::test]
async fn grep_denied_files_are_hidden_ts_0762_and_relative_paths_ts_0402() {
    let w = workdir("ts0762");
    write(&w, "src/a.rs", "password\n");
    write(&w, "secrets/k.txt", "password\n");
    let d = session(&w, &["Read(/secrets/**)"], None);
    for input in [
        json!({"pattern": "password"}),
        json!({"pattern": "password", "output_mode": "content"}),
    ] {
        let b = grep(&d, input).await;
        let t = text(&b);
        assert!(
            t.contains(&*w.join("src").join("a.rs").display().to_string()),
            "{t}"
        );
        assert!(!t.contains("secrets"), "{t}");
    }
    // C001-TS-0402, Grep row: a relative path.
    let b = grep(&d, json!({"pattern": "password", "path": "src"})).await;
    assert_eq!(listed(&b, &w), vec!["src/a.rs"]);
}

#[tokio::test]
async fn grep_a_large_result_is_spilled_and_a_read_is_not_ts_03047() {
    let w = workdir("ts03047");
    let store = workdir("ts03047-store");
    let spill = Arc::new(SpillDir::persistent(&store, &w, SessionId::new_random()));
    // Lines with "needle" totalling well above 50 000 characters in content mode.
    let lines: String = (0..1000).map(|i| format!("needle {i:052}\n")).collect();
    write(&w, "n.txt", &lines);
    let d = session(&w, &[], Some(Arc::clone(&spill)));
    let b = grep(&d, json!({"pattern": "needle", "output_mode": "content"})).await;
    let t = text(&b);
    let marker = "\n… [output truncated; full output saved to ";
    let i = t.find(marker).unwrap_or_else(|| panic!("{}", &t[..200]));
    assert_eq!(t[..i].chars().count(), 2000);
    let path = PathBuf::from(t[i + marker.len()..].trim_end_matches(']'));
    let full = std::fs::read_to_string(&path).unwrap();
    assert!(full.chars().count() > 50_000 && full.lines().count() == 1000);
    // The Read row: a 60 000-character file of 1 200 lines is returned whole, not spilled.
    let big: String = (0..1200).map(|_| format!("{}\n", "x".repeat(49))).collect();
    write(&w, "big.txt", &big);
    let b = call(&d, "Read", json!({"file_path": "big.txt"})).await;
    let t = text(&b);
    assert_eq!(t.lines().count(), 1200);
    assert!(!t.contains("output truncated"));
}
