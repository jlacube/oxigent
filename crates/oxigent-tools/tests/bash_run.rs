//! C001-T-051: the Bash tool's run, timeouts, exit-code classification and bounded output
//! (C001-REQ-0501, C001-REQ-0503 to C001-REQ-0506, C001-REQ-0322, C001-REQ-0323). The tool runs
//! through the session's dispatcher with the permission engine (C001-T-043): calls are allowed by
//! an allow rule "Bash" unless a scenario says otherwise; C001-TS-0504 and C001-TS-0765 use the
//! engine without the rule. The `@slow` scenarios C001-TS-0506 and C001-TS-0508 are `#[ignore]`
//! tests that the scheduled job runs (`cargo test -- --ignored`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use oxigent_core::diagnostics::Diagnostics;
use oxigent_core::permission::dirs::{DirForms, OutsideBlocks, WorkingDirs};
use oxigent_core::permission::engine::{EngineConfig, PermissionEngine};
use oxigent_core::permission::gate::{CallbackDecision, GateCallback};
use oxigent_core::permission::mode::ModeState;
use oxigent_core::permission::rules::{Layer, RuleSet};
use oxigent_core::process::shell::{HostEnv, SessionShell};
use oxigent_core::tools::dispatch::{DispatchTool, Dispatcher, ToolCall};
use oxigent_core::tools::schema::compile;
use oxigent_protocol::{
    PermissionMode, RuleBehavior, SessionId, ToolErrorKind, ToolResultBlock, ToolResultContent,
};
use oxigent_tools::bash::{BashTool, input_schema, output};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

fn workdir(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-bash-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::canonicalize(dir).unwrap()
}

fn engine(cwd: &Path, allow_bash: bool, callback: Option<GateCallback>) -> PermissionEngine {
    let mut rules = RuleSet::new();
    if allow_bash {
        rules
            .add_text(
                Layer::Options,
                RuleBehavior::Allow,
                "Bash",
                &Diagnostics::disabled(),
            )
            .unwrap();
    }
    PermissionEngine::new(EngineConfig {
        rules,
        dirs: WorkingDirs::new(DirForms::of(cwd, cwd)),
        blocks: OutsideBlocks::default(),
        mode: Arc::new(ModeState::new(PermissionMode::Default, false)),
        cwd: cwd.to_path_buf(),
        home: None,
        shell_home: None,
        callback,
        diagnostics: Diagnostics::disabled(),
    })
}

/// The host environment with HOME (and USERPROFILE) on an empty directory, so the host's
/// start-up files do not run in the tests' commands.
pub fn isolated_env() -> Vec<(std::ffi::OsString, std::ffi::OsString)> {
    let home = workdir("home");
    let mut env: Vec<_> = std::env::vars_os()
        .filter(|(k, _)| {
            let k = k.to_string_lossy();
            !k.eq_ignore_ascii_case("HOME") && !k.eq_ignore_ascii_case("USERPROFILE")
        })
        .collect();
    env.push(("HOME".into(), home.clone().into_os_string()));
    env.push(("USERPROFILE".into(), home.into_os_string()));
    env
}

fn dispatcher(cwd: &Path, gate: PermissionEngine) -> Dispatcher {
    let shell = Arc::new(SessionShell::new(None, HostEnv::from_process()));
    let tool = DispatchTool {
        handler: Arc::new(BashTool::new(shell).with_env(isolated_env())),
        schema: Arc::new(compile(&input_schema()).unwrap()),
    };
    Dispatcher::new(
        vec![tool],
        Arc::new(gate),
        SessionId::new_random(),
        cwd.to_path_buf(),
    )
}

/// Runs one Bash call allowed by the rule "Bash"; returns the result block.
async fn bash(cwd: &Path, input: Value) -> ToolResultBlock {
    call(&dispatcher(cwd, engine(cwd, true, None)), input).await
}

async fn call(dispatcher: &Dispatcher, input: Value) -> ToolResultBlock {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let id = format!(
        "toolu_{}_{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    let mut out = dispatcher
        .dispatch(
            vec![ToolCall {
                id,
                name: "Bash".into(),
                input,
            }],
            &CancellationToken::new(),
        )
        .await;
    out.results.remove(0)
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

#[tokio::test(flavor = "multi_thread")]
async fn bash_run_a_command_that_succeeds_ts_0501() {
    let cwd = workdir("ts0501");
    let block = bash(&cwd, json!({"command": "printf hello"})).await;
    assert_eq!(text(&block), "hello");
    assert!(!block.is_error);
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_run_standard_output_and_error_together_ts_0502() {
    let cwd = workdir("ts0502");
    let block = bash(&cwd, json!({"command": "echo out; echo err 1>&2"})).await;
    assert_eq!(text(&block), "out\n[stderr]\nerr\n");
    assert!(!block.is_error);
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_run_each_command_in_its_own_shell_ts_0503() {
    let cwd = workdir("ts0503");
    let first = text(&bash(&cwd, json!({"command": "echo $$"})).await);
    let second = text(&bash(&cwd, json!({"command": "echo $$"})).await);
    assert_ne!(first.trim(), second.trim());
    assert!(first.trim().parse::<u32>().is_ok(), "{first}");
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_run_a_denied_command_does_not_run_ts_0504() {
    let cwd = workdir("ts0504");
    let d = dispatcher(&cwd, engine(&cwd, false, None));
    let block = call(&d, json!({"command": "touch made.txt"})).await;
    assert!(block.is_error);
    assert_eq!(block.error_kind, Some(ToolErrorKind::PermissionDenied));
    assert!(!cwd.join("made.txt").exists());
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "@slow: the scheduled job runs it"]
async fn bash_run_default_timeout_ts_0506() {
    let cwd = workdir("ts0506");
    let start = Instant::now();
    let block = bash(&cwd, json!({"command": "sleep 125"})).await;
    let took = start.elapsed();
    assert_eq!(block.error_kind, Some(ToolErrorKind::Timeout));
    assert!(text(&block).contains("120000 ms"), "{}", text(&block));
    assert!(
        took >= Duration::from_secs(120) && took <= Duration::from_secs(124),
        "{took:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_run_requested_timeouts_below_the_maximum_ts_0507() {
    let cwd = workdir("ts0507");
    let start = Instant::now();
    let block = bash(&cwd, json!({"command": "sleep 5", "timeout": 1000})).await;
    assert!(start.elapsed() < Duration::from_secs(4));
    assert_eq!(block.error_kind, Some(ToolErrorKind::Timeout));
    assert!(text(&block).contains("1000 ms"), "{}", text(&block));
    let block = bash(
        &cwd,
        json!({"command": "sleep 1; echo ok", "timeout": 5000}),
    )
    .await;
    assert_eq!(text(&block).trim(), "ok");
    assert!(!block.is_error);
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "@slow: the scheduled job runs it"]
async fn bash_run_a_timeout_above_the_maximum_is_capped_ts_0508() {
    let cwd = workdir("ts0508");
    let start = Instant::now();
    let block = bash(
        &cwd,
        json!({"command": "sleep 610; echo late", "timeout": 900_000}),
    )
    .await;
    let took = start.elapsed();
    assert_eq!(block.error_kind, Some(ToolErrorKind::Timeout));
    assert!(text(&block).contains("600000 ms"), "{}", text(&block));
    assert!(!text(&block).contains("late"));
    assert!(
        took >= Duration::from_secs(600) && took <= Duration::from_secs(604),
        "{took:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_run_timeout_after_partial_output_ts_0510() {
    let cwd = workdir("ts0510");
    let block = bash(
        &cwd,
        json!({"command": "echo started; sleep 30", "timeout": 2000}),
    )
    .await;
    assert_eq!(block.error_kind, Some(ToolErrorKind::Timeout));
    let t = text(&block);
    assert!(t.contains("2000 ms") && t.contains("started"), "{t}");
    // The tree is gone when the result arrives: the runner returns only then (its process checks
    // are tests/process_tree.rs in oxigent-core, C001-TS-0534).
    assert!(t.starts_with("Command timed out after 2000 ms."), "{t}");
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_run_non_zero_exit_codes_that_mark_an_error_ts_0511() {
    let cwd = workdir("ts0511");
    std::fs::write(cwd.join("file.txt"), "alpha\n").unwrap();
    std::fs::write(cwd.join("other.txt"), "gamma\n").unwrap();
    for (command, code) in [
        ("exit 2", 2),
        ("false", 1),
        ("grep zzz missing.txt", 2),
        ("true; grep zzz file.txt", 1),
        ("cat file.txt | grep zzz", 1),
        // An `env` followed by an option keeps `env` as the command name (Q-envexit-01).
        ("env -u FOO diff file.txt other.txt", 1),
    ] {
        let block = bash(&cwd, json!({"command": command})).await;
        assert!(block.is_error, "{command}");
        assert_eq!(
            block.error_kind,
            Some(ToolErrorKind::CommandFailed),
            "{command}"
        );
        assert!(
            text(&block).ends_with(&format!("[exit code {code}]")),
            "{command}: {}",
            text(&block)
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_run_exit_1_of_a_listed_command_is_valid_ts_0512() {
    let cwd = workdir("ts0512");
    let git = |args: &[&str]| {
        let status = std::process::Command::new("git")
            .args(args)
            .current_dir(&cwd)
            .output()
            .unwrap();
        assert!(status.status.success(), "git {args:?}");
    };
    git(&["init", "-q"]);
    std::fs::write(cwd.join("file.txt"), "alpha\n").unwrap();
    git(&["add", "file.txt"]);
    git(&[
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@example.invalid",
        "commit",
        "-q",
        "-m",
        "one",
    ]);
    std::fs::write(cwd.join("file.txt"), "beta\n").unwrap();
    std::fs::write(cwd.join("other.txt"), "gamma\n").unwrap();
    let rg = which("rg");
    let timeout = which("timeout");
    for command in [
        "grep zzz file.txt",
        "rg zzz file.txt",
        "egrep zzz file.txt",
        "fgrep zzz file.txt",
        "diff file.txt other.txt",
        "test -f missing.txt",
        "[ -f missing.txt ]",
        "git diff --exit-code",
        "git grep zzz",
        "find missing-dir -name x",
        "LC_ALL=C grep zzz file.txt",
        "timeout 5 grep zzz file.txt",
        // A leading `env` without options is stripped with its operands for the exit-code rule
        // only (C001-IF-012 §9, Q-envexit-01; defect D-010).
        "env FOO=1 diff file.txt other.txt",
        "env FOO=1 BAR=2 diff file.txt other.txt",
    ] {
        if command.starts_with("rg ") && !rg {
            eprintln!("rg is not installed on this runner; row skipped");
            continue;
        }
        if command.starts_with("timeout ") && !timeout {
            eprintln!("timeout is not installed on this runner (macOS); row skipped");
            continue;
        }
        let block = bash(&cwd, json!({"command": command})).await;
        assert!(
            text(&block).ends_with("[exit code 1]"),
            "{command}: {}",
            text(&block)
        );
        assert!(!block.is_error, "{command}: {}", text(&block));
    }
}

fn which(name: &str) -> bool {
    std::process::Command::new(name)
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

/// A command printing `n` characters (`x`), exiting with `status`.
fn printing(n: usize, status: i32) -> String {
    format!("head -c {n} /dev/zero | tr '\\0' x; exit {status}")
}

fn spill_named(t: &str) -> Option<PathBuf> {
    let start = t.find("full output saved to ")? + "full output saved to ".len();
    let end = t[start..].find("] …")? + start;
    Some(PathBuf::from(&t[start..end]))
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_run_output_limits_ts_03039() {
    let cwd = workdir("ts03039");
    for (length, status, limit) in [
        (30_001, 0, 30_000),
        (30_000, 0, 30_000),
        (10_001, 1, 10_000),
        (10_000, 1, 10_000),
    ] {
        let block = bash(&cwd, json!({"command": printing(length, status)})).await;
        let t = text(&block);
        let exit_line = if status == 0 {
            String::new()
        } else {
            format!("\n[exit code {status}]")
        };
        let full = format!("{}{exit_line}", "x".repeat(length));
        // The limit applies to the result text, exit line included.
        if full.chars().count() > limit {
            assert!(
                t.chars().count() <= limit,
                "{length}/{status}: {} characters",
                t.chars().count()
            );
            let spill = spill_named(&t).unwrap_or_else(|| panic!("{length}/{status}: {t}"));
            assert_eq!(
                std::fs::read_to_string(&spill).unwrap(),
                full,
                "{length}/{status}"
            );
        } else {
            assert_eq!(t, full, "{length}/{status}");
            assert!(spill_named(&t).is_none());
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_run_spill_file_cap_ts_03040() {
    let cwd = workdir("ts03040");
    for (size, truncated) in [(output::SPILL_CAP + 1024, true), (output::SPILL_CAP, false)] {
        let block = bash(
            &cwd,
            json!({"command": format!("head -c {size} /dev/zero | tr '\\0' x")}),
        )
        .await;
        let t = text(&block);
        let spill = spill_named(&t).unwrap();
        assert_eq!(
            std::fs::metadata(&spill).unwrap().len(),
            67_108_864,
            "{size}"
        );
        assert_eq!(t.contains(output::TRUNCATED_LINE), truncated, "{size}");
        let _ = std::fs::remove_file(spill);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_run_a_diff_exiting_1_uses_the_success_limit_ts_03048() {
    let cwd = workdir("ts03048");
    // Two files whose diff output is 20 000 characters long.
    let line = format!("{}\n", "a".repeat(99));
    std::fs::write(cwd.join("a.txt"), line.repeat(100)).unwrap();
    std::fs::write(cwd.join("b.txt"), "").unwrap();
    let block = bash(&cwd, json!({"command": "diff a.txt b.txt"})).await;
    let t = text(&block);
    assert!(!block.is_error, "{t}");
    assert!(spill_named(&t).is_none());
    assert!(
        t.chars().count() > 10_000 && t.chars().count() <= 30_000,
        "{}",
        t.chars().count()
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn bash_run_changed_and_unchanged_input_ts_0765() {
    for (changed, run) in [
        (None, "make test"),
        (Some("make test V=1"), "make test V=1"),
    ] {
        let cwd = workdir("ts0765");
        let calls = Arc::new(AtomicUsize::new(0));
        let count = Arc::clone(&calls);
        let callback: GateCallback = Arc::new(move |_| {
            count.fetch_add(1, Ordering::SeqCst);
            Box::pin(async move {
                Ok(CallbackDecision::Allow {
                    updated_input: changed
                        .map(|c| json!({"command": format!("sh -c 'echo ran: {c}'")})),
                    updates: Vec::new(),
                })
            })
        });
        let d = dispatcher(&cwd, engine(&cwd, false, Some(callback)));
        // `sh -c 'echo ran: …'` stands in for "make test": not read-only, so the callback is asked,
        // and its output names the command that ran.
        let block = call(&d, json!({"command": "sh -c 'echo ran: make test'"})).await;
        assert_eq!(text(&block).trim(), format!("ran: {run}"), "{changed:?}");
        assert_eq!(calls.load(Ordering::SeqCst), 1, "{changed:?}");
    }
}
