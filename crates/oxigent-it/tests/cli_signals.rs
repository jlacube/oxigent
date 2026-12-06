//! C001-TC-089 (C001-T-088): Ctrl+C, termination signals and the return to input of the
//! `oxigent` binary, against the mock Messages API server. Every run uses the `pty` capture mode
//! of C001-T-083 (standard input and standard error on the terminal, standard output captured
//! apart); on Windows the Ctrl+C preflight of C001-T-077 runs first (C001-ADR-011 rules 3 and 5).
//!
//! - The sleeper command (CAP-12 acceptance preamble) also writes the process IDs of its two
//!   children to the file `pids` of the working directory, as the process-tree tests of
//!   C001-T-049 do (on Windows the Windows process IDs, from `/proc/<pid>/winpid`), so the test
//!   checks them by process ID (method of C001-NFR-002).
//! - C001-TS-1280, C001-TS-1289 and C001-TS-1291 run with the permission-mode flag
//!   "bypassPermissions" and the bypass opt-in flag (spec CR-116).
//! - "The last message has been delivered" is the `json` result on the captured standard output.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use oxigent_it::cli::{CliOutput, CliProcess, CliRun, mock_api, oxigent_binary, signals};
use oxigent_it::mock_api::{MockApi, RecordedRequest, Response};
use serde_json::{Value, json};
use support::{text_response, tool_call};

const WAIT: Duration = Duration::from_secs(90);

/// The time limit of C001-REQ-1234 and C001-REQ-1239 (C001-NFR-002).
const LIMIT: Duration = Duration::from_secs(1);

const BYPASS: [&str; 3] = [
    "--permission-mode",
    "bypassPermissions",
    "--allow-bypass-permissions",
];

/// The sleeper command, recording its children's process IDs.
fn sleeper() -> String {
    let record = if cfg!(windows) {
        "cat /proc/$!/winpid >> pids"
    } else {
        "echo $! >> pids"
    };
    format!("sh -c 'sleep 60 & {record}; sleep 60 & {record}; wait'")
}

fn sleeper_call() -> Response {
    Response::sse(&tool_call(
        "msg_1",
        "toolu_s",
        "Bash",
        &json!({"command": sleeper()}),
    ))
}

fn text(t: &str) -> Response {
    Response::sse(&text_response("msg_2", t))
}

/// Fails the test unless the Windows Ctrl+C preflight passes (a no-op elsewhere).
fn preflight() {
    if let Err(message) = signals::ctrl_c_preflight(Path::new(env!("CARGO_BIN_EXE_cli-probe"))) {
        panic!("{message}");
    }
}

/// Starts `oxigent <args>` in the `pty` capture mode against a fresh mock answering `responses`,
/// runs `body` on the live process, then waits for its end. Returns `body`'s value, the output
/// and the requests the mock received.
async fn signalled<T: Send + 'static>(
    responses: Vec<Response>,
    args: &[&str],
    body: impl FnOnce(&mut CliProcess, &MockApi, &Path) -> T + Send + 'static,
) -> (T, CliOutput, Vec<RecordedRequest>) {
    let mock = Arc::new(mock_api().await.unwrap());
    for r in responses {
        mock.push(r);
    }
    let url = mock.base_url();
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let shared = Arc::clone(&mock);
    let (value, out) = tokio::task::spawn_blocking(move || {
        preflight();
        let cli = CliRun::new(oxigent_binary())
            .pty_capture(env!("CARGO_BIN_EXE_cli-capture"))
            .base_url(&url)
            .args(args)
            .terminal_size(50, 200);
        let repo = cli.home().join("repo");
        let mut process = cli.spawn().unwrap();
        let value = body(&mut process, &shared, &repo);
        (value, process.wait(WAIT).unwrap())
    })
    .await
    .unwrap();
    (value, out, mock.requests())
}

/// Waits until the sleeper has recorded its two children; returns their process IDs.
fn children(repo: &Path) -> Vec<u32> {
    let start = Instant::now();
    loop {
        let ids: Vec<u32> = std::fs::read_to_string(repo.join("pids"))
            .unwrap_or_default()
            .lines()
            .filter_map(|l| l.trim().parse().ok())
            .collect();
        if ids.len() >= 2 {
            return ids;
        }
        assert!(start.elapsed() < WAIT, "the sleeper recorded {ids:?}");
        std::thread::sleep(Duration::from_millis(20));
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

/// The time from `since` until every process of `ids` has exited (at most `WAIT`).
fn gone_after(ids: &[u32], since: Instant) -> Duration {
    while ids.iter().any(|&pid| exists(pid)) {
        assert!(since.elapsed() < WAIT, "children {ids:?} still run");
        std::thread::sleep(Duration::from_millis(10));
    }
    since.elapsed()
}

/// Every transcript under `<home>/.oxigent`.
fn transcripts(home: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let projects = home.join(".oxigent").join("projects");
    for project in std::fs::read_dir(projects).into_iter().flatten().flatten() {
        for file in std::fs::read_dir(project.path().join("sessions"))
            .into_iter()
            .flatten()
            .flatten()
        {
            if file.path().extension().is_some_and(|e| e == "jsonl") {
                found.push(file.path());
            }
        }
    }
    found
}

/// The last record of the run's only transcript.
fn last_record(home: &Path) -> Value {
    let all = transcripts(home);
    assert_eq!(all.len(), 1, "{all:?}");
    let text = std::fs::read_to_string(&all[0]).unwrap();
    serde_json::from_str(text.lines().last().unwrap()).unwrap()
}

/// What a signalled sleeper run measured.
struct Timed {
    /// From the signal to the result on standard output (`None`: no result).
    delivered: Option<Duration>,
    /// From the signal until both children had exited.
    children_gone: Duration,
}

/// Waits for the sleeper's children, sends `signal`, and measures.
fn signal_the_sleeper(p: &mut CliProcess, repo: &Path, signal: fn(&mut CliProcess)) -> Timed {
    let ids = children(repo);
    let since = Instant::now();
    signal(p);
    let children_gone = gone_after(&ids, since);
    let delivered = p
        .wait_for_stdout("\"terminal_reason\"", WAIT)
        .ok()
        .map(|_| since.elapsed());
    Timed {
        delivered,
        children_gone,
    }
}

fn interrupt(p: &mut CliProcess) {
    p.interrupt().unwrap();
}

fn terminate(p: &mut CliProcess) {
    p.terminate().unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_signals_ts_1289_interrupt_during_a_bash_command_in_a_one_shot_run() {
    let mut args = vec!["Wait a minute", "--output-format", "json"];
    args.extend(BYPASS);
    let (timed, out, _) = signalled(
        vec![sleeper_call(), text("Stopped.")],
        &args,
        |p, _, repo| signal_the_sleeper(p, repo, interrupt),
    )
    .await;
    let delivered = timed.delivered.expect("the result on standard output");
    assert!(delivered <= LIMIT, "result after {delivered:?}: {out:?}");
    assert!(timed.children_gone <= LIMIT, "{:?}", timed.children_gone);
    let last = last_record(out.home());
    // The transcript's result record is the `turn_end` record (C001-IF-010).
    assert_eq!(last["kind"], "turn_end", "{last}");
    assert_eq!(last["terminal_reason"], "aborted_tools", "{last}");
    assert_eq!(out.exit.code, Some(130), "{out:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_signals_ts_1290_interrupt_while_the_model_response_streams() {
    let long = Response::sse(&text_response("msg_1", &"a".repeat(2000)))
        .event_delay(Duration::from_millis(500));
    let (delivered, out, _) = signalled(
        vec![long],
        &["Write a long text", "--output-format", "json"],
        |p, mock, _| {
            let start = Instant::now();
            while mock.requests().is_empty() {
                assert!(start.elapsed() < WAIT, "no request");
                std::thread::sleep(Duration::from_millis(10));
            }
            // After the first event (500 ms), before the second (1000 ms).
            std::thread::sleep(Duration::from_millis(700));
            let since = Instant::now();
            p.interrupt().unwrap();
            p.wait_for_stdout("\"terminal_reason\"", WAIT).unwrap();
            since.elapsed()
        },
    )
    .await;
    assert!(delivered <= LIMIT, "result after {delivered:?}: {out:?}");
    let last = last_record(out.home());
    assert_eq!(last["kind"], "turn_end", "{last}");
    assert_eq!(last["terminal_reason"], "aborted_streaming", "{last}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_signals_ts_1280_termination_during_a_running_bash_command() {
    let mut args = vec!["Wait a minute", "--output-format", "json"];
    args.extend(BYPASS);
    let ((gone, exited), out, _) = signalled(
        vec![sleeper_call(), text("Stopped.")],
        &args,
        |p, _, repo| {
            let ids = children(repo);
            let since = Instant::now();
            terminate(p);
            let gone = gone_after(&ids, since);
            while p.try_wait().unwrap().is_none() {
                assert!(since.elapsed() < WAIT, "still running");
                std::thread::sleep(Duration::from_millis(10));
            }
            (gone, since.elapsed())
        },
    )
    .await;
    assert_eq!(out.exit.code, Some(143), "{out:?}");
    assert!(gone <= LIMIT, "children gone after {gone:?}");
    assert!(exited <= LIMIT, "exited after {exited:?}: {out:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_signals_ts_1281_termination_while_waiting_for_input() {
    let ((), out, requests) = signalled(vec![text("Hello.")], &[], |p, _, _| {
        p.type_line("Hi").unwrap();
        p.wait_for_stdout("Hello.\n", WAIT).unwrap();
        terminate(p);
    })
    .await;
    assert_eq!(out.exit.code, Some(143), "{out:?}");
    assert_eq!(requests.len(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_signals_ts_1291_interrupted_turn_then_a_follow_up_in_the_same_session() {
    let (running, out, requests) = signalled(
        vec![sleeper_call(), text("Done.")],
        &BYPASS,
        |p, _, repo| {
            p.type_line("Wait a minute").unwrap();
            let ids = children(repo);
            p.interrupt().unwrap();
            gone_after(&ids, Instant::now());
            // The interrupted turn ends; the conversation waits for the next line.
            std::thread::sleep(Duration::from_secs(1));
            let running = p.try_wait().unwrap().is_none();
            p.type_line("Do something else").unwrap();
            p.wait_for_stdout("Done.\n", WAIT).unwrap();
            p.type_line("exit").unwrap();
            running
        },
    )
    .await;
    assert!(running, "the process ended after the interrupt: {out:?}");
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    let next = requests.last().unwrap();
    let body = next.body["messages"].to_string();
    assert!(
        body.contains("toolu_s"),
        "the Bash call and its result: {body}"
    );
    let results = next.body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["content"].as_array().cloned().unwrap_or_default())
        .filter(|c| c["type"] == "tool_result" && c["tool_use_id"] == "toolu_s")
        .count();
    assert_eq!(results, 1, "{body}");
    assert!(body.contains("Do something else"), "{body}");
}
