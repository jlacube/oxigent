//! C001-TC-122 (C001-T-144): the session line `session <id>` that a line-based conversation writes
//! as the last line of standard error, through the `oxigent` binary. C001-TS-1374 reads the bytes
//! of standard error at a terminal and is `@unix` (D-044); its Windows check and C001-TS-1383 are
//! unit tests of `crates/oxigent-cli/src/conversation.rs` (`win_restore_session_line_`,
//! `conversation_end_`).
//!
//! Every run with a terminal on standard input uses the `pty` capture mode (standard output
//! captured apart, critic CR-92), with standard error captured to a file in the first mixed mode
//! of C001-T-143 where the scenario says so.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use oxigent_it::cli::{CliOutput, CliProcess, CliRun, StdinMode, mock_api, oxigent_binary};
use oxigent_it::mock_api::{Hold, MockApi, RecordedRequest, Response};
use oxigent_it::session_files::{exchanges, sessions_dir, write_transcript};
use oxigent_protocol::SessionId;
use serde_json::Value;
use support::text_response;

const WAIT: Duration = Duration::from_secs(90);
const CAPTURE: &str = env!("CARGO_BIN_EXE_cli-capture");

/// How long a test waits for a conversation that writes nothing to reach its first input prompt
/// (after the connect and the signal handlers) before it sends a signal. A signal sent earlier
/// ends the process with another status, so the status check fails instead of passing.
const SETTLE: Duration = Duration::from_secs(3);

fn storage(home: &Path) -> PathBuf {
    home.join(".oxigent")
}

fn repo(home: &Path) -> PathBuf {
    home.join("repo")
}

/// Every transcript (`*.jsonl`) under `dir`.
fn transcripts(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return found;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(transcripts(&path));
        } else if path.extension().is_some_and(|e| e == "jsonl") {
            found.push(path);
        }
    }
    found
}

/// The ID of the only transcript under `<home>/.oxigent`: its file name without `.jsonl`.
fn only_session(home: &Path) -> String {
    let all = transcripts(&storage(home));
    assert_eq!(all.len(), 1, "{all:?}");
    all[0].file_stem().unwrap().to_string_lossy().into_owned()
}

/// The lines of standard error that start with "session ".
fn session_lines(err: &str) -> Vec<&str> {
    err.lines().filter(|l| l.starts_with("session ")).collect()
}

/// Asserts that `err` ends with the line `session <id>` and holds it once.
fn assert_last_line(err: &str, id: &str) {
    let line = format!("session {id}\n");
    assert!(err.ends_with(&line), "last line is not {line:?}: {err:?}");
    assert_eq!(err.matches(&line).count(), 1, "{err:?}");
}

/// Starts `oxigent <args>` in the `pty` capture mode with standard error captured to a file,
/// against a fresh mock answering `responses`; `setup` prepares the home; `body` drives the
/// process. Returns the output and the requests the mock received.
async fn mixed(
    responses: Vec<Response>,
    args: &'static [&'static str],
    setup: impl FnOnce(&Path) -> Vec<String> + Send + 'static,
    body: impl FnOnce(&mut CliProcess, &MockApi) + Send + 'static,
) -> (CliOutput, Vec<RecordedRequest>) {
    let mock = Arc::new(mock_api().await.unwrap());
    for r in responses {
        mock.push(r);
    }
    let url = mock.base_url();
    let shared = Arc::clone(&mock);
    let out = tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary());
        let extra = setup(cli.home());
        let mut p = cli
            .pty_capture(CAPTURE)
            .capture_stderr()
            .base_url(&url)
            .terminal_size(50, 200)
            .args(args)
            .args(extra)
            .spawn()
            .unwrap();
        body(&mut p, &shared);
        p.wait(WAIT).unwrap()
    })
    .await
    .unwrap();
    (out, mock.requests())
}

fn sse(text: &str) -> Response {
    Response::sse(&text_response("msg_t", text))
}

/// [`wait_requests`] for a live run in the first mixed mode: on a timeout the message also holds
/// the run's standard-error file, so a lost input line (D-052) keeps what the app wrote, the
/// diagnostic lines of C001-T-139 step 2 included.
fn wait_requests_of(p: &CliProcess, mock: &MockApi, n: usize) {
    let start = Instant::now();
    while mock.requests().len() < n {
        if start.elapsed() >= WAIT {
            let err = std::fs::read_to_string(p.home().join("captured-stderr.txt"))
                .unwrap_or_else(|e| format!("(no standard-error file: {e})"));
            panic!(
                "{} request(s) after {WAIT:?}, expected {n}\n--- standard error ---\n{err}",
                mock.requests().len()
            );
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Waits until the mock has received `n` requests.
fn wait_requests(mock: &MockApi, n: usize) {
    let start = Instant::now();
    while mock.requests().len() < n {
        assert!(
            start.elapsed() < WAIT,
            "{} request(s)",
            mock.requests().len()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Waits until the standard-error file of the run holds `marker`.
fn wait_err_file(p: &CliProcess, marker: &str) {
    let file = p.home().join("captured-stderr.txt");
    let start = Instant::now();
    loop {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        if text.contains(marker) {
            return;
        }
        assert!(start.elapsed() < WAIT, "no {marker:?} in {text:?}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn none(_: &Path) -> Vec<String> {
    Vec::new()
}

// C001-TS-1372: the five ends after a first turn.

async fn ts_1372(end: fn(&mut CliProcess, &MockApi), status: i32, more: Option<Hold>) {
    let mut responses = vec![sse("OK")];
    if let Some(hold) = &more {
        responses.push(sse("Later.").held(hold));
    }
    let (out, _) = mixed(responses, &[], none, move |p, mock| {
        p.type_line("Hello").unwrap();
        p.wait_for_stdout("OK\n", WAIT).unwrap();
        end(p, mock);
    })
    .await;
    if let Some(hold) = more {
        hold.release();
    }
    assert_eq!(out.exit.code, Some(status), "{out:?}");
    assert_last_line(&out.stderr, &only_session(out.home()));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1372_the_line_exit() {
    ts_1372(|p, _| p.type_line("exit").unwrap(), 0, None).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1372_end_of_input() {
    ts_1372(|p, _| p.close_stdin().unwrap(), 0, None).await;
}

/// D-052 regression (C001-T-139 step 3): the line typed ahead of the first read, then the end of
/// input right after the answer, the order of the hang of d052-repro 48004076871 attempt 17 (a
/// pending cooked console read never took the end-of-input keys waiting in the buffer). Looped,
/// as the hang was rare; each run must end with exit 0 within the harness's wait.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_type_ahead_then_end_of_input_d052() {
    for run in 0..25 {
        let (out, _) = mixed(vec![sse("OK")], &[], none, |p, _| {
            // Written at spawn, before the CLI's first read.
            p.type_line("Hello").unwrap();
            p.wait_for_stdout("OK\n", WAIT).unwrap();
            p.close_stdin().unwrap();
        })
        .await;
        assert_eq!(out.exit.code, Some(0), "run {run}: {out:?}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1372_an_interrupt_at_the_input_prompt() {
    ts_1372(|p, _| p.interrupt().unwrap(), 0, None).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1372_a_termination_at_the_input_prompt() {
    ts_1372(|p, _| p.terminate().unwrap(), 143, None).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1372_a_termination_while_a_turn_runs() {
    ts_1372(
        |p, mock| {
            p.type_line("More").unwrap();
            wait_requests_of(p, mock, 2);
            p.terminate().unwrap();
        },
        143,
        Some(Hold::new()),
    )
    .await;
}

// C001-TS-1373: the session line goes to standard error in the JSON formats.

async fn ts_1373(args: &'static [&'static str]) {
    let (out, _) = mixed(vec![sse("OK")], args, none, |p, _| {
        p.type_line("Hello").unwrap();
        // The turn's result message (subtype success) is the last line of the turn.
        p.wait_for_stdout("success", WAIT).unwrap();
        p.type_line("exit").unwrap();
    })
    .await;
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    let mut ids = Vec::new();
    for line in out.stdout.lines() {
        let value: Value = serde_json::from_str(line).unwrap_or_else(|e| panic!("{e}: {line:?}"));
        assert!(!line.starts_with("session "));
        if let Some(id) = value["session_id"].as_str() {
            ids.push(id.to_owned());
        }
    }
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 1, "{:?}", out.stdout);
    assert_last_line(&out.stderr, &ids[0]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1373_json() {
    ts_1373(&["--output-format", "json"]).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1373_json_lines() {
    ts_1373(&["--output-format", "jsonl"]).await;
}

// C001-TS-1374 (@unix): after the restore sequence, as the last line.

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1374_after_the_restore_sequence() {
    const RESTORE: &str = concat!(
        "\x1b7\x1b[r\x1b8\x1b[0m\x1b(B\x0f\x1b[4l\x1b[?7h\x1b[?25h\x1b]8;;\x1b\\",
        "\x1b]104\x1b\\\x1b]110\x1b\\\x1b]111\x1b\\",
    );
    let mock = mock_api().await.unwrap();
    mock.push(sse("A\u{1b}[8mB"));
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        let mut p = CliRun::new(oxigent_binary())
            .pty_capture(CAPTURE)
            .base_url(&url)
            .terminal_size(50, 200)
            .spawn()
            .unwrap();
        p.type_line("Hello").unwrap();
        p.wait_for_stdout("B\n", WAIT).unwrap();
        p.type_line("exit").unwrap();
        p.wait(WAIT).unwrap()
    })
    .await
    .unwrap();
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    let id = only_session(out.home());
    let tail = format!("{RESTORE}session {id}");
    let terminal = out.terminal.trim_end_matches(['\r', '\n']);
    assert!(terminal.ends_with(&tail), "{:?}", out.terminal);
    assert!(out.terminal.ends_with('\n'), "{:?}", out.terminal);
}

// C001-TS-1375: a resumed conversation ends with the resumed session's ID.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1375_a_resumed_conversation() {
    let s1 = SessionId::new_random();
    let (out, requests) = mixed(
        vec![],
        &[],
        move |home| {
            write_transcript(&storage(home), &repo(home), s1, &exchanges(s1, 1));
            vec!["--resume".to_owned(), s1.to_string()]
        },
        |p, _| p.type_line("exit").unwrap(),
    )
    .await;
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert_last_line(&out.stderr, &s1.to_string());
    assert!(requests.is_empty());
}

// C001-TS-1376: a start that fails writes no session line.

async fn ts_1376(args: &'static [&'static str], status: i32) {
    let (out, _) = mixed(vec![], args, none, |_, _| {}).await;
    assert_eq!(out.exit.code, Some(status), "{out:?}");
    assert!(session_lines(&out.stderr).is_empty(), "{:?}", out.stderr);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1376_no_session_to_continue() {
    ts_1376(&["--continue"], 3).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1376_unknown_flag() {
    ts_1376(&["--frobnicate"], 2).await;
}

// C001-TS-1377: no session line after single-turn runs and listings.

/// Writes session S1 with exchange P1/R1 for `<home>/repo`.
fn with_s1(home: &Path) -> Vec<String> {
    let s1 = SessionId::new_random();
    write_transcript(&storage(home), &repo(home), s1, &exchanges(s1, 1));
    Vec::new()
}

fn slow() -> Response {
    Response::sse(&text_response("msg_l", &"a".repeat(2000)))
        .event_delay(Duration::from_millis(500))
}

/// After the first event of the slow response (500 ms), before the second.
fn after_first_event(mock: &MockApi) {
    wait_requests(mock, 1);
    std::thread::sleep(Duration::from_millis(700));
}

async fn ts_1377_terminal(
    responses: Vec<Response>,
    args: &'static [&'static str],
    body: fn(&mut CliProcess, &MockApi),
    status: i32,
) {
    let (out, _) = mixed(responses, args, with_s1, body).await;
    assert_eq!(out.exit.code, Some(status), "{out:?}");
    assert!(session_lines(&out.stderr).is_empty(), "{:?}", out.stderr);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1377_a_single_turn_run_in_the_text_format() {
    ts_1377_terminal(vec![sse("Hello.")], &["Say hello"], |_, _| {}, 0).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1377_a_single_turn_run_in_json() {
    let mock = mock_api().await.unwrap();
    mock.push(sse("Hello."));
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary());
        with_s1(cli.home());
        cli.stdin(StdinMode::Closed)
            .base_url(&url)
            .args(["Say hello", "--output-format", "json"])
            .run(WAIT)
            .unwrap()
    })
    .await
    .unwrap();
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert!(session_lines(&out.stderr).is_empty(), "{:?}", out.stderr);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1377_an_interrupted_single_turn_run() {
    ts_1377_terminal(
        vec![slow()],
        &["Write a long text"],
        |p, mock| {
            after_first_event(mock);
            p.interrupt().unwrap();
        },
        130,
    )
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1377_a_terminated_single_turn_run() {
    ts_1377_terminal(
        vec![slow()],
        &["Write a long text"],
        |p, mock| {
            after_first_event(mock);
            p.terminate().unwrap();
        },
        143,
    )
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1377_a_session_listing() {
    ts_1377_terminal(vec![], &["--list-sessions"], |_, _| {}, 0).await;
}

// C001-TS-1379: a new conversation that ends before a first user message.

async fn ts_1379(end: fn(&mut CliProcess), status: i32) {
    let (out, requests) = mixed(vec![], &[], none, move |p, _| end(p)).await;
    assert_eq!(out.exit.code, Some(status), "{out:?}");
    assert!(session_lines(&out.stderr).is_empty(), "{:?}", out.stderr);
    assert!(requests.is_empty());
    assert!(transcripts(&storage(out.home())).is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1379_the_line_exit() {
    ts_1379(|p| p.type_line("exit").unwrap(), 0).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1379_end_of_input() {
    ts_1379(|p| p.close_stdin().unwrap(), 0).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1379_an_interrupt() {
    ts_1379(
        |p| {
            std::thread::sleep(SETTLE);
            p.interrupt().unwrap();
        },
        0,
    )
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1379_a_termination() {
    ts_1379(
        |p| {
            std::thread::sleep(SETTLE);
            p.terminate().unwrap();
        },
        143,
    )
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1379_a_white_space_line_then_exit() {
    ts_1379(
        |p| {
            p.type_line("   ").unwrap();
            p.type_line("exit").unwrap();
        },
        0,
    )
    .await;
}

// C001-TS-1381: a new conversation whose turn failed its setup.

async fn ts_1381(end: fn(&mut CliProcess), status: i32) {
    let blocker: Arc<std::sync::Mutex<Option<PathBuf>>> = Arc::default();
    let at = Arc::clone(&blocker);
    let (out, requests) = mixed(
        vec![],
        &[],
        move |home| {
            // The project directory with its project.json, and a regular file at `sessions`.
            let sessions = sessions_dir(&storage(home), &repo(home));
            std::fs::remove_dir(&sessions).unwrap();
            std::fs::write(&sessions, b"not a directory").unwrap();
            *at.lock().unwrap() = Some(sessions);
            Vec::new()
        },
        move |p, _| {
            p.type_line("Hello").unwrap();
            wait_err_file(p, "error: turn_setup_failed");
            end(p);
        },
    )
    .await;
    assert_eq!(out.exit.code, Some(status), "{out:?}");
    assert!(session_lines(&out.stderr).is_empty(), "{:?}", out.stderr);
    assert!(requests.is_empty());
    assert!(transcripts(&storage(out.home())).is_empty());
    let sessions = blocker.lock().unwrap().clone().unwrap();
    assert!(sessions.is_file());
    assert_eq!(std::fs::read(&sessions).unwrap(), b"not a directory");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1381_the_line_exit() {
    ts_1381(|p| p.type_line("exit").unwrap(), 0).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1381_end_of_input() {
    ts_1381(|p| p.close_stdin().unwrap(), 0).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_session_line_ts_1381_a_termination() {
    ts_1381(|p| p.terminate().unwrap(), 143).await;
}
