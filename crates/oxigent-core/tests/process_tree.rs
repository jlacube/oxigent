//! C001-T-049: the process runner (C001-REQ-0502, C001-REQ-0518; C001-ADR-003) with the scenarios
//! of C001-TS-0505, C001-TS-0534, C001-TS-0535 and C001-TS-0551 at the runner: each command runs
//! in the shell of C001-T-048 (`<shell> -c <command>`), the interrupt and the cancel are the
//! cancellation the Bash tool receives from them, and the commands also write the process IDs the
//! scenarios record to a file (on Windows the Windows process IDs, from `/proc/<pid>/winpid`).
//! The tool-result framing runs with the Bash tool (C001-T-051).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use oxigent_core::process::runner::{Ended, RunCommand, StopReason, run};
use oxigent_core::process::shell::{HostEnv, locate};
use tokio_util::sync::CancellationToken;

fn workdir(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-tree-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn command(cwd: &Path, text: &str) -> RunCommand {
    let shell = locate(None, &HostEnv::from_process()).expect("a shell (Git Bash on Windows)");
    RunCommand {
        program: shell.path,
        args: vec!["-c".into(), text.into()],
        cwd: cwd.to_path_buf(),
        env: None,
        raw_arg: None,
    }
}

/// The shell expression of the recorded ID of process `pid_expr` (`$$`, `$!`).
fn record(pid_expr: &str) -> String {
    if cfg!(windows) {
        format!("cat /proc/{pid_expr}/winpid >> pids")
    } else {
        format!("echo {pid_expr} >> pids")
    }
}

/// Waits until the file `pids` holds `n` IDs; returns them.
async fn recorded(cwd: &Path, n: usize) -> Vec<u32> {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let ids: Vec<u32> = std::fs::read_to_string(cwd.join("pids"))
            .unwrap_or_default()
            .lines()
            .filter_map(|l| l.trim().parse().ok())
            .collect();
        if ids.len() >= n {
            return ids;
        }
        assert!(Instant::now() < deadline, "the command recorded {ids:?}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[cfg(unix)]
fn exists(pid: u32) -> bool {
    use nix::sys::signal::kill;
    use nix::unistd::Pid;
    !matches!(
        kill(Pid::from_raw(pid.try_into().unwrap()), None),
        Err(nix::errno::Errno::ESRCH)
    )
}

#[cfg(windows)]
fn exists(pid: u32) -> bool {
    let out = std::process::Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).contains(&format!(",\"{pid}\","))
}

#[tokio::test(flavor = "multi_thread")]
async fn process_tree_a_command_reading_stdin_does_not_wait_ts_0505() {
    let cwd = workdir("ts0505");
    for (text, output) in [
        (r#"read line; echo "rc=$? got=[$line]""#, "rc=1 got=[]"),
        ("cat; echo done", "done"),
    ] {
        let start = Instant::now();
        let finished = run(
            &command(&cwd, text),
            Some(Duration::from_secs(10)),
            &CancellationToken::new(),
        )
        .await
        .unwrap();
        assert!(start.elapsed() < Duration::from_secs(3), "{text}");
        assert!(matches!(finished.ended, Ended::Exited(_)));
        assert_eq!(
            String::from_utf8_lossy(&finished.stdout).trim(),
            output,
            "{text}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn process_tree_terminate_a_command_with_two_children_ts_0534() {
    for (trigger, timeout) in [
        ("interrupt", 120_000),
        ("cancel", 120_000),
        ("timeout", 3_000),
    ] {
        let cwd = workdir("ts0534");
        let text = format!(
            "{}; sleep 60 & {}; sleep 60 & {}; wait",
            record("$$"),
            record("$!"),
            record("$!")
        );
        let cancel = CancellationToken::new();
        let task = {
            let cmd = command(&cwd, &text);
            let cancel = cancel.clone();
            tokio::spawn(
                async move { run(&cmd, Some(Duration::from_millis(timeout)), &cancel).await },
            )
        };
        let ids = recorded(&cwd, 3).await;
        if trigger != "timeout" {
            cancel.cancel();
        }
        let finished = task.await.unwrap().unwrap();
        let reason = if trigger == "timeout" {
            StopReason::Timeout
        } else {
            StopReason::Cancelled
        };
        assert_eq!(finished.ended, Ended::Stopped(reason), "{trigger}");
        for id in &ids {
            assert!(
                !exists(*id),
                "{trigger}: process {id} still exists ({ids:?})"
            );
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn process_tree_children_ignoring_termination_are_terminated_ts_0535() {
    let cwd = workdir("ts0535");
    let text = format!(
        "trap '' TERM HUP; {}; nohup sleep 60 >/dev/null 2>&1 & {}; sleep 60",
        record("$$"),
        record("$!")
    );
    let cancel = CancellationToken::new();
    let task = {
        let cmd = command(&cwd, &text);
        let cancel = cancel.clone();
        tokio::spawn(async move { run(&cmd, Some(Duration::from_secs(120)), &cancel).await })
    };
    let ids = recorded(&cwd, 2).await;
    cancel.cancel();
    let finished = task.await.unwrap().unwrap();
    assert_eq!(finished.ended, Ended::Stopped(StopReason::Cancelled));
    for id in &ids {
        assert!(!exists(*id), "process {id} still exists ({ids:?})");
    }
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn process_tree_termination_asks_first_then_forces_ts_0551() {
    let cwd = workdir("ts0551");
    let text = format!(
        "trap 'echo got-term >> term.log' TERM; {}; while true; do sleep 0.1; done",
        record("$$")
    );
    let cancel = CancellationToken::new();
    let task = {
        let cmd = command(&cwd, &text);
        let cancel = cancel.clone();
        tokio::spawn(async move { run(&cmd, Some(Duration::from_secs(120)), &cancel).await })
    };
    let ids = recorded(&cwd, 1).await;
    let interrupted = Instant::now();
    cancel.cancel();
    task.await.unwrap().unwrap();
    let gone = interrupted.elapsed();
    assert!(!exists(ids[0]));
    assert!(gone >= Duration::from_millis(500), "gone after {gone:?}");
    assert!(gone <= Duration::from_secs(1), "gone after {gone:?}");
    let log = std::fs::read_to_string(cwd.join("term.log")).unwrap_or_default();
    assert!(log.contains("got-term"), "{log:?}");
}
