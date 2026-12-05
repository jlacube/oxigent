//! C001-TC-104 (C001-T-122): the start-directory check before each Bash command (C001-REQ-0531,
//! C001-REQ-0513, C001-REQ-0528; C001-IF-012 §9). Calls run through the dispatcher with the
//! permission engine in bypassPermissions mode; commands run with HOME on an empty directory.
//! The self-deleting row of C001-TS-0566 runs with the shell located from SHELL=/bin/bash (bash's
//! `pwd` behaviour after the final directory was deleted, spec CR-39), on Unix.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use oxigent_core::diagnostics::Diagnostics;
use oxigent_core::permission::dirs::{DirForms, OutsideBlocks, WorkingDirs};
use oxigent_core::permission::engine::{EngineConfig, PermissionEngine};
use oxigent_core::permission::mode::ModeState;
use oxigent_core::permission::rules::RuleSet;
use oxigent_core::process::shell::{HostEnv, SessionShell};
use oxigent_core::tools::dispatch::{DispatchTool, Dispatcher, ToolCall};
use oxigent_core::tools::schema::compile;
use oxigent_protocol::{
    PermissionMode, SessionId, ToolErrorKind, ToolResultBlock, ToolResultContent,
};
use oxigent_tools::bash::{BashTool, input_schema};
use serde_json::json;
use tokio_util::sync::CancellationToken;

const RESET: &str = "Shell cwd was reset to ";

fn temp(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-startdir-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let canon = std::fs::canonicalize(dir).unwrap().display().to_string();
    PathBuf::from(canon.strip_prefix(r"\\?\").unwrap_or(&canon))
}

fn session(w: &Path, shell_env: Option<HostEnv>) -> Dispatcher {
    let engine = PermissionEngine::new(EngineConfig {
        rules: RuleSet::new(),
        dirs: WorkingDirs::new(DirForms::of(w, w)),
        blocks: OutsideBlocks::default(),
        mode: Arc::new(ModeState::new(PermissionMode::BypassPermissions, true)),
        cwd: w.to_path_buf(),
        home: None,
        shell_home: None,
        callback: None,
        diagnostics: Diagnostics::disabled(),
    });
    let home = temp("home");
    let mut env: Vec<_> = std::env::vars_os()
        .filter(|(k, _)| {
            let k = k.to_string_lossy();
            !k.eq_ignore_ascii_case("HOME") && !k.eq_ignore_ascii_case("USERPROFILE")
        })
        .collect();
    env.push(("HOME".into(), home.clone().into_os_string()));
    env.push(("USERPROFILE".into(), home.into_os_string()));
    let shell = Arc::new(SessionShell::new(
        None,
        shell_env.unwrap_or_else(HostEnv::from_process),
    ));
    let inside = engine.clone();
    let tool = BashTool::new(shell)
        .with_env(env)
        .with_working_dirs(Arc::new(move |d: &Path| inside.inside_working_dirs(d)));
    Dispatcher::new(
        vec![DispatchTool {
            handler: Arc::new(tool),
            schema: Arc::new(compile(&input_schema()).unwrap()),
        }],
        Arc::new(engine),
        SessionId::new_random(),
        w.to_path_buf(),
    )
}

async fn call(d: &Dispatcher, command: &str) -> ToolResultBlock {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let id = format!("toolu_sd_{}", NEXT.fetch_add(1, Ordering::Relaxed));
    d.dispatch(
        vec![ToolCall {
            id,
            name: "Bash".into(),
            input: json!({"command": command}),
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
        .map(|c| match c {
            ToolResultContent::Text { text } => text.clone(),
            other => panic!("text only: {other:?}"),
        })
        .collect()
}

const PWD: &str = if cfg!(windows) { "pwd -W" } else { "pwd" };

fn same(line: &str, dir: &Path) -> bool {
    let norm = |t: String| {
        let t = t.trim().trim_end_matches(['\\', '/']).replace('\\', "/");
        if cfg!(windows) { t.to_lowercase() } else { t }
    };
    norm(line.to_owned()) == norm(dir.display().to_string())
}

fn first_line(block: &ToolResultBlock) -> String {
    text(block).lines().next().unwrap_or_default().to_owned()
}

fn notices(block: &ToolResultBlock, w: &Path) -> usize {
    let t = text(block);
    let n = t.matches(RESET).count();
    if n > 0 {
        let tail = &t[t.rfind(RESET).unwrap() + RESET.len()..];
        assert!(same(tail, w), "the notice names W: {t}");
    }
    n
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_start_dir_the_start_directory_is_gone_ts_0566() {
    let mut rows = vec!["removed", "replaced"];
    if cfg!(unix) {
        rows.push("deleted by the command");
    }
    for how in rows {
        let w = temp("ts0566");
        std::fs::create_dir_all(w.join("sub")).unwrap();
        let shell = cfg!(unix).then(|| HostEnv {
            shell: Some("/bin/bash".into()),
            path: std::env::var_os("PATH"),
            ..HostEnv::default()
        });
        let d = session(&w, shell);
        call(&d, "cd sub").await;
        match how {
            "removed" => std::fs::remove_dir_all(w.join("sub")).unwrap(),
            "replaced" => {
                std::fs::remove_dir_all(w.join("sub")).unwrap();
                std::fs::write(w.join("sub"), "a file").unwrap();
            }
            _ => {
                let gone = call(&d, r#"rm -rf "$PWD""#).await;
                assert!(!gone.is_error, "{how}: {}", text(&gone));
            }
        }
        let block = call(&d, PWD).await;
        assert!(!block.is_error, "{how}: {}", text(&block));
        assert!(same(&first_line(&block), &w), "{how}: {}", text(&block));
        assert_eq!(notices(&block, &w), 1, "{how}: {}", text(&block));
        assert!(
            text(&block).trim_end().ends_with(&*w.display().to_string()) || cfg!(windows),
            "{how}"
        );
        let next = call(&d, PWD).await;
        assert!(same(&first_line(&next), &w), "{how}");
        assert_eq!(notices(&next, &w), 0, "{how}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_start_dir_one_notice_for_two_resets_ts_0567() {
    let w = temp("ts0567");
    std::fs::create_dir_all(w.join("sub")).unwrap();
    let d = session(&w, None);
    call(&d, "cd sub").await;
    std::fs::remove_dir_all(w.join("sub")).unwrap();
    let block = call(&d, "cd /").await;
    assert_eq!(notices(&block, &w), 1, "{}", text(&block));
    assert!(same(&first_line(&call(&d, PWD).await), &w));
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_start_dir_the_working_directory_is_gone_ts_0568_ts_0561() {
    for current in ["W", "W/sub"] {
        let t = temp("ts0568");
        let w = t.join("w");
        std::fs::create_dir_all(w.join("sub")).unwrap();
        let ran = t.join("ran.txt");
        let d = session(&w, None);
        if current == "W/sub" {
            call(&d, "cd sub").await;
        }
        std::fs::remove_dir_all(&w).unwrap();
        let before = report_files();
        let target = ran.display().to_string().replace('\\', "/");
        let block = call(&d, &format!(r#"touch "{target}""#)).await;
        assert!(block.is_error, "{current}");
        assert_eq!(block.error_kind, Some(ToolErrorKind::NotFound), "{current}");
        assert!(
            text(&block).contains(&*w.display().to_string()),
            "{current}: {}",
            text(&block)
        );
        assert!(!text(&block).contains(RESET), "{current}");
        assert!(!ran.exists(), "{current}: the command did not run");
        // C001-TS-0561, missing-working-directory row: no report file remains.
        let left: Vec<_> = report_files()
            .into_iter()
            .filter(|f| !before.contains(f))
            .collect();
        // Other tests of this binary create and remove report files meanwhile; a file this call
        // left would stay.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        while left.iter().any(|f| f.exists()) && std::time::Instant::now() < deadline {
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
        assert!(left.iter().all(|f| !f.exists()), "{left:?}");
        // The session goes on: the next call checks again and gives the same result.
        let again = call(&d, "true").await;
        assert_eq!(again.error_kind, Some(ToolErrorKind::NotFound), "{current}");
    }
}

fn report_files() -> Vec<PathBuf> {
    std::fs::read_dir(std::env::temp_dir())
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("oxigent-cwd-"))
        })
        .collect()
}
