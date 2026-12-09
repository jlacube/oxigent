//! Self-tests of the CLI test harness (C001-T-077, C001-TC-078, C001-ADR-011).
//!
//! The echo probe `cli-probe` stands in for a CLI binary: pipes and a pseudo terminal, the
//! temporary home, separate standard output and standard error, and the interrupt and the
//! termination of the CAP-12 conventions. The skeleton `oxigent` binary, built with
//! `test-connector` into its own target directory, runs through the same harness (the harness half
//! of C001-TS-1201; its request assertions come with the one-shot run of C001-T-079).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::io::{Read as _, Write as _};
use std::path::Path;
use std::time::Duration;

use oxigent_core::store::key::canonical_path;
use oxigent_it::cli::{CliRun, StdinMode, mock_api, oxigent_binary, signals};
use oxigent_it::mock_api::{MockApi, Response, fixtures};
use serde_json::json;
use support::tool_call;

const WAIT: Duration = Duration::from_secs(20);

fn probe(stdin: StdinMode) -> CliRun {
    CliRun::new(env!("CARGO_BIN_EXE_cli-probe")).stdin(stdin)
}

const INTERRUPT: &str = if cfg!(windows) {
    "EVENT:CTRL_C"
} else {
    "EVENT:SIGINT"
};
const TERMINATION: &str = if cfg!(windows) {
    "EVENT:CTRL_BREAK"
} else {
    "EVENT:SIGTERM"
};

#[test]
fn cli_harness_pipe_mode_echoes_and_keeps_stdout_and_stderr_apart() {
    let mut p = probe(StdinMode::Pipe).spawn().unwrap();
    p.wait_for_stdout(
        "READY stdin_is_terminal=false stdout_is_terminal=false",
        WAIT,
    )
    .unwrap();
    p.wait_for_stderr("STDERR:READY", WAIT).unwrap();
    p.type_line("hello").unwrap();
    p.wait_for_stdout("GOT:hello", WAIT).unwrap();
    p.type_line("stderr oops").unwrap();
    p.wait_for_stderr("ERR:oops", WAIT).unwrap();
    p.close_stdin().unwrap();
    let out = p.wait(WAIT).unwrap();
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert!(
        out.stdout.contains("GOT:hello") && out.stdout.contains("EOF"),
        "{out:?}"
    );
    assert!(!out.stdout.contains("ERR:oops"), "{out:?}");
    assert!(
        out.stderr.contains("ERR:oops") && !out.stderr.contains("GOT:"),
        "{out:?}"
    );
}

#[test]
fn cli_harness_pty_mode_gives_the_child_a_terminal() {
    let mut p = probe(StdinMode::Pty).spawn().unwrap();
    p.wait_for_stdout("READY stdin_is_terminal=true stdout_is_terminal=true", WAIT)
        .unwrap();
    p.type_line("hello").unwrap();
    p.wait_for_stdout("GOT:hello", WAIT).unwrap();
    p.type_line("exit 7").unwrap();
    let out = p.wait(WAIT).unwrap();
    assert_eq!(out.exit.code, Some(7), "{out:?}");
    assert!(
        out.stdout.contains("STDERR:READY"),
        "a terminal merges both streams: {out:?}"
    );
}

#[test]
fn cli_harness_closed_stdin_reads_end_of_input() {
    let out = probe(StdinMode::Closed).run(WAIT).unwrap();
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert!(
        out.stdout.contains("READY stdin_is_terminal=false"),
        "{out:?}"
    );
    assert!(out.stdout.contains("EOF"), "{out:?}");
}

#[test]
fn cli_harness_temporary_home_and_working_directory() {
    let run = probe(StdinMode::Pipe);
    let home = run.home().to_path_buf();
    assert!(
        home.join("repo").is_dir(),
        "the default working directory exists"
    );
    let mut p = run.spawn().unwrap();
    p.wait_for_stdout("READY", WAIT).unwrap();
    // C001-T-137: `<home>` is canonical, and the child sees it byte for byte.
    assert_eq!(
        home.to_str().unwrap(),
        canonical_path(&home).unwrap(),
        "<home> is the canonical path"
    );
    let home_var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    p.type_line(&format!("env {home_var}")).unwrap();
    let line = p.wait_for_line(&format!("ENV:{home_var}="), WAIT).unwrap();
    assert_eq!(
        &line[home_var.len() + 5..],
        home.to_str().unwrap(),
        "{line}"
    );
    p.type_line("cwd").unwrap();
    let line = p.wait_for_line("CWD:", WAIT).unwrap();
    assert_eq!(&line[4..], home.join("repo").to_str().unwrap(), "{line}");
    p.close_stdin().unwrap();
    let out = p.wait(WAIT).unwrap();
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    drop(out);
    assert!(
        !home.exists(),
        "the temporary home is removed after the run"
    );
}

#[test]
fn cli_harness_base_url_and_test_connector_reach_the_child() {
    let mut p = probe(StdinMode::Pipe)
        .base_url("http://127.0.0.1:9")
        .test_connector("{\"hosts\":{}}")
        .env("OXI_HARNESS_EXTRA", "x y")
        .spawn()
        .unwrap();
    p.wait_for_stdout("READY", WAIT).unwrap();
    for (name, expected) in [
        (
            "ANTHROPIC_BASE_URL",
            "ENV:ANTHROPIC_BASE_URL=http://127.0.0.1:9",
        ),
        ("OXI_HARNESS_EXTRA", "ENV:OXI_HARNESS_EXTRA=x y"),
        ("ANTHROPIC_AUTH_TOKEN", "ENV:ANTHROPIC_AUTH_TOKEN unset"),
    ] {
        p.type_line(&format!("env {name}")).unwrap();
        let line = p.wait_for_line(&format!("ENV:{name}"), WAIT).unwrap();
        assert_eq!(line, expected);
    }
    p.type_line("env ANTHROPIC_API_KEY").unwrap();
    let line = p.wait_for_line("ENV:ANTHROPIC_API_KEY", WAIT).unwrap();
    assert!(line.starts_with("ENV:ANTHROPIC_API_KEY=sk-ant-"), "{line}");
    // The variable names a file that holds the table (C001-ADR-009 point 6).
    p.type_line("env OXIGENT_TEST_CONNECTOR").unwrap();
    let line = p
        .wait_for_line("ENV:OXIGENT_TEST_CONNECTOR=", WAIT)
        .unwrap();
    let path = &line["ENV:OXIGENT_TEST_CONNECTOR=".len()..];
    assert_eq!(std::fs::read_to_string(path).unwrap(), "{\"hosts\":{}}");
}

#[test]
fn cli_harness_ctrl_c_preflight_passes() {
    // C001-ADR-011 rule 5: on Windows a failure names the inherited "ignore Ctrl+C" flag.
    if let Err(message) = signals::ctrl_c_preflight(Path::new(env!("CARGO_BIN_EXE_cli-probe"))) {
        panic!("{message}");
    }
}

#[test]
fn cli_harness_pty_interrupt_reaches_the_child() {
    let mut p = probe(StdinMode::Pty).spawn().unwrap();
    p.wait_for_stdout("READY", WAIT).unwrap();
    p.interrupt().unwrap();
    p.wait_for_stdout(INTERRUPT, WAIT).unwrap();
    p.type_line("after").unwrap();
    p.wait_for_stdout("GOT:after", WAIT).unwrap();
}

#[test]
fn cli_harness_pty_termination_reaches_the_child() {
    let mut p = probe(StdinMode::Pty).spawn().unwrap();
    p.wait_for_stdout("READY", WAIT).unwrap();
    p.terminate().unwrap();
    p.wait_for_stdout(TERMINATION, WAIT).unwrap();
    p.type_line("after").unwrap();
    p.wait_for_stdout("GOT:after", WAIT).unwrap();
}

/// The `pty` capture mode of C001-T-083: standard input and standard error on the pseudo
/// terminal, standard output captured apart through the `cli-capture` wrapper.
fn capture_probe() -> CliRun {
    CliRun::new(env!("CARGO_BIN_EXE_cli-probe")).pty_capture(env!("CARGO_BIN_EXE_cli-capture"))
}

#[test]
fn cli_harness_pty_capture_mode_captures_stdout_apart_from_the_terminal() {
    let mut p = capture_probe().spawn().unwrap();
    assert!(p.is_pty());
    p.wait_for_stdout(
        "READY stdin_is_terminal=true stdout_is_terminal=false stderr_is_terminal=true",
        WAIT,
    )
    .unwrap();
    p.wait_for_stderr("STDERR:READY", WAIT).unwrap();
    p.type_line("hello").unwrap();
    p.wait_for_stdout("GOT:hello", WAIT).unwrap();
    p.type_line("stderr oops").unwrap();
    p.wait_for_stderr("ERR:oops", WAIT).unwrap();
    p.type_line("exit 7").unwrap();
    let out = p.wait(WAIT).unwrap();
    assert_eq!(
        out.exit.code,
        Some(7),
        "the exit status passes through: {out:?}"
    );
    assert!(
        out.stdout.contains("READY stdin_is_terminal=true")
            && out.stdout.contains("GOT:hello")
            && !out.stdout.contains("STDERR:READY")
            && !out.stdout.contains("ERR:oops"),
        "standard output holds only what the child wrote there: {out:?}"
    );
    assert!(
        out.terminal.contains("STDERR:READY")
            && out.terminal.contains("ERR:oops")
            && !out.terminal.contains("GOT:hello")
            && !out.terminal.contains("READY stdin_is_terminal"),
        "the terminal holds standard error, not standard output: {:?}",
        out.terminal
    );
}

// C001-T-143: the preflight of the two mixed modes of the `pty` row (`60-test-plan.md` §11
// item 83). Each reports, on this platform, what the child sees on standard input and standard
// error; the resume-display rows 3 and 4 of C001-TS-1354 rely on exactly these answers.

#[test]
fn cli_harness_mixed_mode_terminal_input_with_standard_error_captured() {
    let mut p = capture_probe().capture_stderr().spawn().unwrap();
    let seen = p
        .wait_for_line("READY stdin_is_terminal=", WAIT)
        .unwrap_or_else(|e| panic!("{e}"));
    println!("mixed mode 1 on {}: {seen}", std::env::consts::OS);
    assert!(
        seen.contains("stdin_is_terminal=true") && seen.contains("stderr_is_terminal=false"),
        "{seen}"
    );
    p.type_line("stderr captured").unwrap();
    p.type_line("exit 0").unwrap();
    let out = p.wait(WAIT).unwrap();
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert!(
        out.stderr.contains("STDERR:READY") && out.stderr.contains("ERR:captured"),
        "standard error went to the file: {out:?}"
    );
    assert!(!out.terminal.contains("ERR:captured"), "{out:?}");
}

#[test]
fn cli_harness_mixed_mode_piped_input_with_standard_error_on_the_terminal() {
    let out = capture_probe()
        .piped_input("hello\nexit 0\n")
        .run(WAIT)
        .unwrap();
    println!(
        "mixed mode 2 on {}: {:?}",
        std::env::consts::OS,
        out.stdout.lines().next()
    );
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert!(
        out.stdout
            .contains("stdin_is_terminal=false stdout_is_terminal=false stderr_is_terminal=true"),
        "{out:?}"
    );
    assert!(
        out.stdout.contains("GOT:hello"),
        "the piped text is read: {out:?}"
    );
    assert!(
        out.terminal.contains("STDERR:READY"),
        "standard error on the terminal: {out:?}"
    );
}

#[test]
fn cli_harness_pty_capture_mode_delivers_the_interrupt_to_the_child() {
    // Windows: ConPTY mode with the Ctrl+C preflight (C001-ADR-011 rule 5).
    if let Err(message) = signals::ctrl_c_preflight(Path::new(env!("CARGO_BIN_EXE_cli-probe"))) {
        panic!("{message}");
    }
    let mut p = capture_probe().spawn().unwrap();
    p.wait_for_stdout("READY", WAIT).unwrap();
    p.interrupt().unwrap();
    p.wait_for_stdout(INTERRUPT, WAIT).unwrap();
    p.type_line("after").unwrap();
    p.wait_for_stdout("GOT:after", WAIT).unwrap();
    p.type_line("exit 0").unwrap();
    let out = p.wait(WAIT).unwrap();
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert!(
        !out.terminal.contains("Terminate batch job"),
        "no prompt from a wrapper shell: {:?}",
        out.terminal
    );
}

#[test]
fn cli_harness_pty_capture_mode_runs_the_oxigent_binary() {
    let mut p = CliRun::new(oxigent_binary())
        .pty_capture(env!("CARGO_BIN_EXE_cli-capture"))
        .args(["--version"])
        .spawn()
        .unwrap();
    p.wait_for_stdout("oxigent", WAIT).unwrap();
    let out = p.wait(WAIT).unwrap();
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert!(out.stdout.starts_with("oxigent "), "{out:?}");
    assert!(!out.terminal.contains("oxigent "), "{:?}", out.terminal);
}

#[cfg(unix)]
#[test]
fn cli_harness_pipe_mode_signals_reach_the_child() {
    let mut p = probe(StdinMode::Pipe).spawn().unwrap();
    p.wait_for_stdout("READY", WAIT).unwrap();
    p.interrupt().unwrap();
    p.wait_for_stdout(INTERRUPT, WAIT).unwrap();
    p.terminate().unwrap();
    p.wait_for_stdout(TERMINATION, WAIT).unwrap();
}

#[cfg(windows)]
#[test]
fn cli_harness_pipe_mode_refuses_console_events_on_windows() {
    // C001-ADR-011 rule 3: no safe API sends a console control event to a piped child.
    let mut p = probe(StdinMode::Pipe).spawn().unwrap();
    p.wait_for_stdout("READY", WAIT).unwrap();
    let error = p.interrupt().unwrap_err();
    assert!(error.to_string().contains("ConPTY"), "{error}");
    let error = p.terminate().unwrap_err();
    assert!(error.to_string().contains("ConPTY"), "{error}");
}

/// The harness half of C001-TS-1201: the skeleton binary, built with `test-connector`, runs
/// without a terminal against the mock Messages API and its exit status and streams are captured.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_harness_ts_1201_oxigent_binary_runs_without_a_terminal() {
    let mock = mock_api().await.unwrap();
    mock.push(Response::sse(fixtures::TEXT));
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        CliRun::new(oxigent_binary())
            .base_url(&url)
            .arg("Say hello")
            .stdin(StdinMode::Closed)
            .run(WAIT)
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(out.exit.code, Some(0), "{out:?}");
}

/// C001-T-137: a run of oxigent against the CLI mock with an empty script gets the end_turn "OK"
/// answer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_harness_an_empty_script_gets_ok() {
    let mock = mock_api().await.unwrap();
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        CliRun::new(oxigent_binary())
            .base_url(&url)
            .arg("Say hello")
            .stdin(StdinMode::Closed)
            .run(WAIT)
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert_eq!(out.stdout.trim_end(), "OK", "{out:?}");
    assert_eq!(mock.requests().len(), 1);
}

/// C001-T-137: after one scripted response (a Read call), the next request gets "OK".
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_harness_ok_follows_the_script() {
    let mock = mock_api().await.unwrap();
    let url = mock.base_url();
    let run = CliRun::new(oxigent_binary());
    let file = run.home().join("repo").join("a.txt");
    std::fs::write(&file, "alpha").unwrap();
    mock.push(Response::sse(&tool_call(
        "msg_1",
        "toolu_1",
        "Read",
        &json!({"file_path": file}),
    )));
    let out = tokio::task::spawn_blocking(move || {
        run.base_url(&url)
            .arg("Read a.txt")
            .stdin(StdinMode::Closed)
            .run(WAIT)
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert_eq!(out.stdout.trim_end(), "OK", "{out:?}");
    assert_eq!(mock.requests().len(), 2);
}

/// C001-T-137: a mock built without the CLI constructor still answers HTTP 500 after its script.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_harness_a_plain_mock_answers_500_after_its_script() {
    let mock = MockApi::start().await.unwrap();
    let address = mock.address();
    let response = tokio::task::spawn_blocking(move || {
        let mut stream = std::net::TcpStream::connect(address).unwrap();
        let body = "{}";
        write!(
            stream,
            "POST /v1/messages HTTP/1.1\r\nHost: {address}\r\ncontent-type: application/json\r\n\
             content-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        response
    })
    .await
    .unwrap();
    assert!(response.starts_with("HTTP/1.1 500"), "{response}");
    assert!(
        response.contains("mock api: no scripted response left"),
        "{response}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_harness_oxigent_binary_runs_in_a_pseudo_terminal() {
    let mock = mock_api().await.unwrap();
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        CliRun::new(oxigent_binary())
            .base_url(&url)
            .stdin(StdinMode::Pty)
            .run(WAIT)
    })
    .await
    .unwrap()
    .unwrap();
    assert_eq!(out.exit.code, Some(0), "{out:?}");
}

// ---- C001-T-139 (D-052): the hang report on every timeout path --------------------------------

const SHORT: Duration = Duration::from_secs(3);

/// A mock whose first answer is held back for a minute, and a terminal run of oxigent against it
/// that has sent its request (the shape of the D-052 hangs: the CLI waits on the model).
async fn held_run(capture: bool) -> (MockApi, oxigent_it::cli::CliProcess) {
    let mock = mock_api().await.unwrap();
    mock.push(Response::sse(fixtures::TEXT).header_delay(Duration::from_secs(60)));
    // Built on the test thread, so the report is named after the test.
    let mut run = CliRun::new(oxigent_binary())
        .base_url(&mock.base_url())
        .args(["-i", "Say hello"])
        .stdin(StdinMode::Pty);
    if capture {
        run = run.pty_capture(env!("CARGO_BIN_EXE_cli-capture"));
    }
    let process = tokio::task::spawn_blocking(move || run.spawn().unwrap())
        .await
        .unwrap();
    let deadline = std::time::Instant::now() + WAIT;
    while mock.requests().is_empty() {
        assert!(
            std::time::Instant::now() < deadline,
            "no request reached the mock"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    (mock, process)
}

fn report_file(test: &str) -> String {
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"),
        std::path::PathBuf::from,
    );
    std::fs::read_to_string(target.join("cli-hang").join(format!("{test}.txt")))
        .unwrap_or_else(|e| panic!("no hang report file for {test}: {e}"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_harness_hang_report_on_a_terminal_marker_wait() {
    let (mock, mut process) = held_run(false).await;
    let error = tokio::task::spawn_blocking(move || {
        process.write(b"typed-ahead").unwrap();
        process
            .wait_for_stderr("a marker the CLI never shows", SHORT)
            .unwrap_err()
    })
    .await
    .unwrap();
    for part in [
        "CLI hang report",
        "wait_for_stderr(\"a marker the CLI never shows\"",
        ": running",
        "write \"typed-ahead\"",
        "#0 POST /v1/messages",
        "HELD: no response headers sent yet",
        "--- raw (escaped) ---",
        "terminal sequences removed",
    ] {
        assert!(error.contains(part), "{part:?} missing from:\n{error}");
    }
    let file = report_file("cli_harness_hang_report_on_a_terminal_marker_wait");
    assert!(
        file.contains("HELD: no response headers sent yet"),
        "{file}"
    );
    drop(mock);
}

#[test]
fn cli_harness_hang_report_on_a_captured_stdout_marker_wait() {
    let mut p = capture_probe().spawn().unwrap();
    p.wait_for_stdout("READY", WAIT).unwrap();
    p.type_line("captured-so-far").unwrap();
    p.wait_for_stdout("GOT:captured-so-far", WAIT).unwrap();
    let error = p
        .wait_for_stdout("a line the probe never writes", SHORT)
        .unwrap_err();
    let captured = error
        .split("--- captured standard output (pty capture mode) ---")
        .nth(1)
        .unwrap_or_else(|| panic!("no captured section:\n{error}"));
    assert!(captured.contains("GOT:captured-so-far"), "{error}");
    assert!(
        error.contains("wait_for_stdout(\"GOT:captured-so-far\"") && error.contains(": seen"),
        "the action log holds the marker seen: {error}"
    );
    assert!(error.contains(": running"), "{error}");
    let file = report_file("cli_harness_hang_report_on_a_captured_stdout_marker_wait");
    assert!(file.contains("GOT:captured-so-far"), "{file}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_harness_hang_report_on_an_exit_wait() {
    let (mock, process) = held_run(true).await;
    let error = tokio::task::spawn_blocking(move || process.wait(SHORT).unwrap_err())
        .await
        .unwrap();
    for part in [
        "the child did not exit within",
        "wait(3s)",
        ": running",
        "HELD: no response headers sent yet",
        "--- captured standard output (pty capture mode) ---",
    ] {
        assert!(error.contains(part), "{part:?} missing from:\n{error}");
    }
    let file = report_file("cli_harness_hang_report_on_an_exit_wait");
    assert!(file.contains(": running"), "{file}");
    drop(mock);
}
