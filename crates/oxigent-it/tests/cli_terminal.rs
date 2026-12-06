//! Terminal state after control characters in the result text (C001-T-083; C001-REQ-1248,
//! C001-IF-004 "Terminal state"): C001-TS-1331 (`@unix`, D-044) and C001-TS-1332 with a pseudo
//! terminal, and the ConPTY probe of C001-T-083 step 9 on Windows; C001-TS-1329 (`@unix`) from
//! C001-T-084; C001-TS-1330 (`@unix`) from C001-T-088. C001-T-106 adds the approval-prompt
//! scenarios: C001-TS-1311 and C001-TS-1312 on the three platforms, C001-TS-1326, C001-TS-1327 and
//! C001-TS-1333 (`@unix`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use oxigent_it::cli::{CliOutput, CliProcess, CliRun, StdinMode, oxigent_binary};
use oxigent_it::mock_api::{MockApi, RecordedRequest, Response};
use serde_json::{Value, json};
use support::{text_response, tool_call};

const WAIT: Duration = Duration::from_secs(60);

/// The restore sequence of C001-IF-004 "Terminal state".
#[cfg(unix)]
const RESTORE: &str = concat!(
    "\x1b7\x1b[r\x1b8\x1b[0m\x1b(B\x0f\x1b[4l\x1b[?7h\x1b[?25h\x1b]8;;\x1b\\",
    "\x1b]104\x1b\\\x1b]110\x1b\\\x1b]111\x1b\\",
);

/// Runs `oxigent "Say it"` with a terminal on all three streams; returns the terminal bytes.
#[cfg(unix)]
async fn terminal_run(text: String) -> (Option<i32>, String) {
    let mock = MockApi::start().await.unwrap();
    mock.push(Response::sse(&text_response("msg_1", &text)));
    let url = mock.base_url();
    tokio::task::spawn_blocking(move || {
        let out = CliRun::new(oxigent_binary())
            .base_url(&url)
            .args(["Say it", "--output-format", "text"])
            .stdin(StdinMode::Pty)
            .terminal_size(50, 200)
            .run(WAIT)
            .unwrap();
        (out.exit.code, out.stdout)
    })
    .await
    .unwrap()
}

/// `@unix` (D-044): on Windows checks (4) and (5) of the note under C001-TS-1332 cover
/// C001-REQ-1248 (`win_restore_` tests of the cli crate).
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_terminal_ts_1331_control_characters_write_the_restore_sequence() {
    let rows: [(char, usize); 10] = [
        ('\u{a}', 0),
        ('\u{9}', 0),
        ('\u{8}', 1),
        ('\u{b}', 1),
        ('\u{d}', 1),
        ('\u{1f}', 1),
        ('\u{7f}', 1),
        ('\u{9f}', 1),
        ('\u{a0}', 0),
        ('\u{202e}', 0),
    ];
    let mut failed = Vec::new();
    for (c, count) in rows {
        let (code, terminal) = terminal_run(format!("A{c}B")).await;
        let seen = terminal.matches(RESTORE).count();
        // The result text unchanged and a line feed; the pty's output processing writes each
        // line feed as CR LF.
        let text = format!("A{c}B\n").replace('\n', "\r\n");
        if code != Some(0) || seen != count || !terminal.contains(&text) {
            failed.push(format!(
                "{c:?}: exit {code:?}, restore {seen} time(s), expected {count}: {terminal:?}"
            ));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// C001-TS-1329 (C001-T-084; `@unix`, D-044): a line-based conversation in the `pty` capture
/// mode, so the terminal holds standard error (and the echo of typed lines) apart from standard
/// output. On Windows the input-prompt part of check (5) under C001-TS-1332 covers C001-REQ-1248
/// (`win_restore_` test of the cli crate's conversation loop).
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_terminal_ts_1329_each_later_return_to_the_input_prompt_writes_the_restore_sequence() {
    let mock = std::sync::Arc::new(MockApi::start().await.unwrap());
    mock.push(Response::sse(&text_response("msg_1", "A\u{1b}[?25lB")));
    mock.push(Response::sse(&text_response("msg_2", "Plain.")));
    let url = mock.base_url();
    let shared = std::sync::Arc::clone(&mock);
    let (requests_at_first, out) = tokio::task::spawn_blocking(move || {
        let mut process = CliRun::new(oxigent_binary())
            .pty_capture(env!("CARGO_BIN_EXE_cli-capture"))
            .base_url(&url)
            .terminal_size(50, 200)
            .spawn()
            .unwrap();
        process.type_line("First").unwrap();
        process.wait_for_stdout("A\u{1b}[?25lB\n", WAIT).unwrap();
        // Once between the first result and the request of the second turn.
        process.wait_for_stderr(RESTORE, WAIT).unwrap();
        let requests_at_first = shared.requests().len();
        process.type_line("Second").unwrap();
        process.wait_for_stdout("Plain.\n", WAIT).unwrap();
        // Once more after "Plain.", before the app reads the next line.
        process.wait_for_stderr(RESTORE, WAIT).unwrap();
        process.close_stdin().unwrap();
        (requests_at_first, process.wait(WAIT).unwrap())
    })
    .await
    .unwrap();
    assert_eq!(requests_at_first, 1, "{out:?}");
    assert_eq!(mock.requests().len(), 2, "{out:?}");
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    // The two returns to the input prompt, then the write before exit (item 3).
    assert_eq!(
        out.terminal.matches(RESTORE).count(),
        3,
        "{:?}",
        out.terminal
    );
    assert_eq!(out.stdout, "A\u{1b}[?25lB\nPlain.\n");
}

/// The raw U+001B sequences and U+0007 characters of a terminal transcript, each as text.
#[cfg(windows)]
fn raw_controls(transcript: &str) -> Vec<String> {
    let chars: Vec<char> = transcript.chars().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '\u{7}' => found.push("BEL".to_owned()),
            '\u{1b}' => {
                let start = i;
                i += 1;
                match chars.get(i) {
                    Some('[') => {
                        while i + 1 < chars.len() && !('@'..='~').contains(&chars[i + 1]) {
                            i += 1;
                        }
                        i += 1;
                    }
                    Some(']') => {
                        while i + 1 < chars.len()
                            && chars[i + 1] != '\u{7}'
                            && !(chars[i + 1] == '\u{1b}' && chars.get(i + 2) == Some(&'\\'))
                        {
                            i += 1;
                        }
                        i += if chars.get(i + 1) == Some(&'\u{7}') {
                            1
                        } else {
                            2
                        };
                    }
                    _ => {}
                }
                let end = (i + 1).min(chars.len());
                let text: String = chars[start..end].iter().collect();
                found.push(text.replace('\u{1b}', "ESC").replace('\u{7}', "BEL"));
            }
            _ => {}
        }
        i += 1;
    }
    found
}

/// The ConPTY probe of C001-T-083 step 9 (Q-ctrlwindowsmeasure-01, Q-ctrlmeasureprobe-01): the
/// setup of C001-TS-1321 on the binary as built, in the `pty` capture mode, and a usage error
/// whose flag value holds U+001B. Not a scenario: it records (a) whether standard output is
/// captured apart and its `json` record parses with the raw characters, (b) the raw controls
/// that ConPTY adds to the transcript (printed; run with `--nocapture` to read them) and (c)
/// whether escaped text written by the binary reaches the transcript unchanged.
#[cfg(windows)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_terminal_conpty_probe_of_c001_t_083() {
    let capture = env!("CARGO_BIN_EXE_cli-capture");
    let mock = MockApi::start().await.unwrap();
    let message = "bad\u{1b}]0;x\u{7}input";
    mock.push(Response::error(400, "invalid_request_error", message));
    let url = mock.base_url();
    let (a, c) = tokio::task::spawn_blocking(move || {
        let a = CliRun::new(oxigent_binary())
            .pty_capture(capture)
            .base_url(&url)
            .args(["Go", "--output-format", "json"])
            .terminal_size(50, 200)
            .run(WAIT)
            .unwrap();
        let c = CliRun::new(oxigent_binary())
            .pty_capture(capture)
            .args(["Say hello", "--fro\u{1b}[31mbnicate"])
            .terminal_size(50, 200)
            .run(WAIT)
            .unwrap();
        (a, c)
    })
    .await
    .unwrap();
    eprintln!("probe (a) exit {:?}", a.exit);
    eprintln!("probe (a) stdout {:?}", a.stdout);
    eprintln!("probe (b) run (a) transcript {:?}", a.terminal);
    eprintln!(
        "probe (b) run (a) raw controls {:?}",
        raw_controls(&a.terminal)
    );
    eprintln!("probe (c) exit {:?}", c.exit);
    eprintln!("probe (c) stdout {:?}", c.stdout);
    eprintln!("probe (b) run (c) transcript {:?}", c.terminal);
    eprintln!(
        "probe (b) run (c) raw controls {:?}",
        raw_controls(&c.terminal)
    );

    // (a) standard output apart from the terminal; its json record parses with the raw text.
    let record: serde_json::Value = serde_json::from_str(a.stdout.trim()).unwrap();
    assert_eq!(record["type"], "result", "{a:?}");
    let text = record["result"].as_str().unwrap_or_default();
    assert!(
        text.contains('\u{1b}') && text.contains('\u{7}'),
        "the parsed message keeps U+001B and U+0007: {record}"
    );
    assert!(!a.terminal.contains("\"type\":\"result\""), "{a:?}");
    // (c) the escaped text written by the binary reaches the transcript unchanged.
    assert_eq!(c.exit.code, Some(2), "{c:?}");
    assert!(c.stdout.is_empty(), "{c:?}");
    assert!(
        c.terminal.contains("'--fro\\u{1b}[31mbnicate'"),
        "{:?}",
        c.terminal
    );
}

/// The command line that starts the binary with its standard error redirected to `file`
/// through the platform shell, inside the pseudo terminal.
fn redirected(binary: &Path, file: &Path) -> (String, Vec<String>) {
    if cfg!(windows) {
        // A script file avoids a second layer of command-line quoting through cmd.exe.
        let script = file.with_file_name("run.cmd");
        let line = format!(
            "@\"{}\" \"Say it\" --output-format text 2>\"{}\"\r\n",
            binary.display(),
            file.display()
        );
        std::fs::write(&script, line).unwrap();
        (
            "cmd.exe".to_owned(),
            vec!["/D".into(), "/C".into(), script.display().to_string()],
        )
    } else {
        let line = format!(
            "exec '{}' 'Say it' --output-format text 2>'{}'",
            binary.display(),
            file.display()
        );
        ("/bin/sh".to_owned(), vec!["-c".into(), line])
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_terminal_ts_1332_standard_error_that_is_not_a_terminal_receives_no_restore() {
    let mock = MockApi::start().await.unwrap();
    mock.push(Response::sse(&text_response("msg_1", "A\u{1b}[8mB")));
    let url = mock.base_url();
    let (code, terminal, captured) = tokio::task::spawn_blocking(move || {
        let binary = oxigent_binary();
        let shell = if cfg!(windows) { "cmd.exe" } else { "/bin/sh" };
        let run = CliRun::new(shell);
        // The redirect file lives in the run's home, kept until the output is dropped.
        let file = run.home().join("stderr.txt");
        let (_, args) = redirected(&binary, &file);
        let out = run
            .base_url(&url)
            .args(args)
            .stdin(StdinMode::Pty)
            .terminal_size(50, 200)
            .run(WAIT)
            .unwrap();
        let captured = std::fs::read(&file).unwrap_or_default();
        (out.exit.code, out.stdout, captured)
    })
    .await
    .unwrap();
    assert_eq!(code, Some(0), "{terminal:?}");
    assert!(terminal.contains("A\u{1b}[8mB"), "{terminal:?}");
    assert!(
        !captured.contains(&0x1b) && !captured.contains(&0x0f),
        "{captured:?}"
    );
}

/// One row of C001-TS-1330: the exit status, the restore count and the output.
#[cfg(unix)]
async fn restore_before_exit(
    text: &'static str,
    args: &'static [&'static str],
    line_based: bool,
) -> (Option<i32>, usize, String) {
    let mock = MockApi::start().await.unwrap();
    mock.push(Response::sse(&text_response("msg_1", text)));
    let url = mock.base_url();
    tokio::task::spawn_blocking(move || {
        let mut process = CliRun::new(oxigent_binary())
            .pty_capture(env!("CARGO_BIN_EXE_cli-capture"))
            .base_url(&url)
            .args(args)
            .terminal_size(50, 200)
            .spawn()
            .unwrap();
        if line_based {
            process.type_line("Go").unwrap();
        }
        // The first result on standard output, then the restore sequence on standard error.
        process.wait_for_stdout("B", WAIT).unwrap();
        process.wait_for_stderr(RESTORE, WAIT).unwrap();
        if line_based {
            // At the input prompt.
            process.terminate().unwrap();
        }
        let out = process.wait(WAIT).unwrap();
        (
            out.exit.code,
            out.terminal.matches(RESTORE).count(),
            out.stdout,
        )
    })
    .await
    .unwrap()
}

/// C001-TS-1330 (C001-T-088; `@unix`, D-044): on Windows the 130 and 143 parts of check (5)
/// under C001-TS-1332 cover C001-REQ-1248 (`win_restore_` tests of the cli crate).
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_terminal_ts_1330_the_restore_sequence_is_written_before_exit() {
    /// Name, result text, arguments, line-based, exit status, restore count.
    type Row = (
        &'static str,
        &'static str,
        &'static [&'static str],
        bool,
        i32,
        usize,
    );
    let rows: [Row; 3] = [
        ("text", "A\u{1b}[8mB", &["Say it"], false, 0, 1),
        (
            "json",
            "A\u{9b}8mB",
            &["Say it", "--output-format", "json"],
            false,
            0,
            1,
        ),
        ("line-based", "A\u{1b}[8mB", &[], true, 143, 2),
    ];
    let mut failed = Vec::new();
    for (name, text, args, line_based, status, count) in rows {
        let (code, seen, stdout) = restore_before_exit(text, args, line_based).await;
        if code != Some(status) || seen != count {
            failed.push(format!(
                "{name}: exit {code:?} (want {status}), restore {seen} (want {count}): {stdout:?}"
            ));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

// C001-T-106: the approval prompt after typed-ahead input and after terminal-state-setting
// output (C001-REQ-1244, C001-REQ-1248).

/// The approval prompt's question.
const ASK: &str = "Allow? [y] once, [n] deny";

/// The ERR-CLI-009 notice for one discarded line.
const NOTICE: &str = "warning: discarded 1 line(s) typed during the turn";

/// A Bash call `command` with its own tool-use ID.
fn bash(n: usize, command: &str) -> Response {
    Response::sse(&tool_call(
        &format!("msg_b{n}"),
        &format!("toolu_{n}"),
        "Bash",
        &json!({"command": command}),
    ))
}

fn text(t: &str) -> Response {
    Response::sse(&text_response("msg_t", t))
}

/// Waits until the mock has received `n` requests and the Bash call `sleep 2` its last request
/// started runs: no further request comes within 500 ms.
fn while_sleep_runs(mock: &MockApi, n: usize) {
    let start = Instant::now();
    while mock.requests().len() < n {
        assert!(
            start.elapsed() < WAIT,
            "{} request(s)",
            mock.requests().len()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(mock.requests().len(), n, "the Bash call still runs");
}

/// Starts `oxigent <args>` in the `pty` capture mode against a fresh mock answering `responses`,
/// after `setup` wrote files under the home; runs `body`, ends the input if the process still
/// runs, and returns its output with the requests.
async fn prompted(
    responses: Vec<Response>,
    args: &'static [&'static str],
    setup: fn(&Path),
    body: impl FnOnce(&mut CliProcess, &MockApi) + Send + 'static,
) -> (CliOutput, Vec<RecordedRequest>) {
    let mock = Arc::new(MockApi::start().await.unwrap());
    for r in responses {
        mock.push(r);
    }
    let url = mock.base_url();
    let shared = Arc::clone(&mock);
    let out = tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary());
        setup(cli.home());
        let mut process = cli
            .pty_capture(env!("CARGO_BIN_EXE_cli-capture"))
            .base_url(&url)
            .args(args)
            .terminal_size(50, 200)
            .spawn()
            .unwrap();
        body(&mut process, &shared);
        if process.try_wait().unwrap().is_none() {
            let _ = process.close_stdin();
        }
        process.wait(WAIT).unwrap()
    })
    .await
    .unwrap();
    (out, mock.requests())
}

fn build_dir(home: &Path) {
    std::fs::create_dir_all(home.join("repo").join("build")).unwrap();
}

/// The text of the tool result of `tool_use_id` in the last request.
fn tool_result_text(requests: &[RecordedRequest], tool_use_id: &str) -> String {
    let last = requests.last().unwrap();
    last.body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["content"].as_array().cloned().unwrap_or_default())
        .find(|c| c["type"] == "tool_result" && c["tool_use_id"] == tool_use_id)
        .map(|c| c["content"].to_string())
        .unwrap_or_else(|| panic!("no tool result {tool_use_id}"))
}

/// The user-message texts of a request (strings and text blocks).
fn user_texts(request: &RecordedRequest) -> Vec<String> {
    let mut found = Vec::new();
    for m in request.body["messages"].as_array().unwrap() {
        if m["role"] != "user" {
            continue;
        }
        match &m["content"] {
            Value::String(s) => found.push(s.clone()),
            Value::Array(blocks) => found.extend(
                blocks
                    .iter()
                    .filter_map(|b| b["text"].as_str().map(str::to_owned)),
            ),
            _ => {}
        }
    }
    found
}

/// Every file under `dir`, recursively.
fn files_under(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            found.extend(files_under(&path));
        } else {
            found.push(path);
        }
    }
    found
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_terminal_ts_1311_a_typed_ahead_a_never_answers_the_approval_prompt() {
    let (out, requests) = prompted(
        vec![bash(1, "sleep 2"), bash(2, "rm -rf build"), text("Done.")],
        &["--allowed-tools", "Bash(sleep *)"],
        build_dir,
        |p, mock| {
            p.type_line("Clean up").unwrap();
            while_sleep_runs(mock, 1);
            p.type_line("a").unwrap();
            p.wait_for_stderr(ASK, WAIT).unwrap();
            p.type_line("n").unwrap();
            p.wait_for_stdout("Done.\n", WAIT).unwrap();
        },
    )
    .await;
    let t = &out.terminal;
    let notice = t.find(NOTICE).unwrap_or_else(|| panic!("no notice: {t:?}"));
    assert!(notice < t.find("Tool: Bash").unwrap(), "{t:?}");
    assert!(out.home().join("repo").join("build").is_dir(), "{out:?}");
    let saved: Vec<_> = files_under(&out.home().join(".oxigent"))
        .into_iter()
        .filter(|f| f.file_name().is_some_and(|n| n == "permissions.json"))
        .collect();
    assert!(saved.is_empty(), "{saved:?}");
    assert!(
        tool_result_text(&requests, "toolu_2").contains("denied by the user"),
        "{requests:?}"
    );
    for r in &requests {
        assert!(
            !user_texts(r).iter().any(|u| u == "a"),
            "{:?}",
            user_texts(r)
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_terminal_ts_1312_a_partial_line_typed_before_the_approval_prompt_is_discarded() {
    let (out, requests) = prompted(
        vec![bash(1, "sleep 2"), bash(2, "rm -rf build"), text("Done.")],
        &["Clean up", "--allowed-tools", "Bash(sleep *)"],
        build_dir,
        |p, mock| {
            while_sleep_runs(mock, 1);
            p.write(b"y").unwrap();
            p.wait_for_stderr(ASK, WAIT).unwrap();
            p.type_line("n").unwrap();
        },
    )
    .await;
    assert!(
        tool_result_text(&requests, "toolu_2").contains("denied by the user"),
        "{requests:?}"
    );
    assert!(out.home().join("repo").join("build").is_dir(), "{out:?}");
}

/// C001-TS-1313 (C001-T-086): "y" and a line feed are written to the terminal right after the
/// start, before the app reaches the trust question; the question waits for the line entered
/// after it appears. C001-TS-1328 drives the trust handler, not the binary: it is a `cfg(unix)`
/// unit test of the handler in `crates/oxigent-cli/src/prompts/trust.rs`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_terminal_ts_1313_input_waiting_before_the_trust_question_is_discarded() {
    let mock = Arc::new(MockApi::start().await.unwrap());
    mock.push(text("Hello."));
    let url = mock.base_url();
    let shared = Arc::clone(&mock);
    let (waited, out) = tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary());
        let settings = cli
            .home()
            .join("repo")
            .join(".claude")
            .join("settings.json");
        std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
        std::fs::write(
            &settings,
            json!({"permissions": {"allow": ["Bash(make)"]}}).to_string(),
        )
        .unwrap();
        let mut p = cli
            .pty_capture(env!("CARGO_BIN_EXE_cli-capture"))
            .base_url(&url)
            .arg("Say hello")
            .terminal_size(50, 200)
            .spawn()
            .unwrap();
        p.write(b"y\n").unwrap();
        p.wait_for_stderr("Trust this folder? [y/N]:", WAIT)
            .unwrap();
        // Still waiting: no request, the process still runs.
        std::thread::sleep(Duration::from_millis(1500));
        let waited = shared.requests().is_empty() && p.try_wait().unwrap().is_none();
        p.type_line("n").unwrap();
        (waited, p.wait(WAIT).unwrap())
    })
    .await
    .unwrap();
    assert!(waited, "the question did not wait: {out:?}");
    let record = out.home().join(".oxigent").join("trust.json");
    let text = std::fs::read_to_string(record).unwrap_or_default();
    assert!(!text.contains("repo"), "{text}");
    for r in mock.requests() {
        assert!(
            !user_texts(&r).iter().any(|u| u == "y"),
            "{:?}",
            user_texts(&r)
        );
    }
}

/// C001-TS-1326 (`@unix`, D-044): on Windows the approval-prompt part of check (5) under
/// C001-TS-1332 covers C001-REQ-1248 (`win_restore_` tests of the permission handler).
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_terminal_ts_1326_result_text_that_sets_a_state_is_reset_before_the_next_approval_prompt()
 {
    let rows: [(&str, &str); 5] = [
        ("concealed text", "\u{1b}[8m"),
        ("a one-line scroll region", "\u{1b}[1;1r"),
        ("the line-drawing character set", "\u{1b}(0"),
        ("autowrap off", "\u{1b}[?7l"),
        ("a redefined colour palette", "\u{1b}]4;0;rgb:ff/ff/ff\u{7}"),
    ];
    let mut failed = Vec::new();
    for (state, bytes) in rows {
        let first = format!("A{bytes}B");
        let (out, _) = prompted(
            vec![text(&first), bash(1, "touch x"), text("Done.")],
            &[],
            |_| {},
            |p, _| {
                p.type_line("Hello").unwrap();
                p.wait_for_stdout("B\n", WAIT).unwrap();
                p.type_line("Create x").unwrap();
                p.wait_for_stderr(ASK, WAIT).unwrap();
                p.type_line("n").unwrap();
                p.wait_for_stdout("Done.\n", WAIT).unwrap();
            },
        )
        .await;
        let restored = out.terminal.contains(&format!("{RESTORE}Tool: Bash"));
        if !out.stdout.starts_with(&format!("{first}\n")) || !restored {
            failed.push(format!("{state}: {out:?}"));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// C001-TS-1327 (`@unix`, D-044).
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_terminal_ts_1327_the_restore_sequence_comes_before_the_type_ahead_notice() {
    let (out, _) = prompted(
        vec![
            text("A\u{1b}[8mB"),
            bash(1, "sleep 2"),
            bash(2, "touch x"),
            text("Done."),
        ],
        &["--allowed-tools", "Bash(sleep *)"],
        |_| {},
        |p, mock| {
            p.type_line("Q1").unwrap();
            p.wait_for_stdout("B\n", WAIT).unwrap();
            p.type_line("Q2").unwrap();
            while_sleep_runs(mock, 2);
            p.type_line("Q3").unwrap();
            p.wait_for_stderr(ASK, WAIT).unwrap();
            p.type_line("n").unwrap();
            p.wait_for_stdout("Done.\n", WAIT).unwrap();
        },
    )
    .await;
    let t = out.terminal.replace("\r\n", "\n");
    let at = t
        .find(&format!("{RESTORE}{NOTICE}"))
        .unwrap_or_else(|| panic!("{t:?}"));
    assert!(t[at..].find("Tool: Bash").is_some(), "{t:?}");
}

/// C001-TS-1333 (`@unix`, D-044): either file may be prompted first (Q-d049order-01).
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_terminal_ts_1333_two_approval_prompts_of_one_response_each_get_the_restore_sequence() {
    use support::tool_calls;
    let reads = tool_calls(
        "msg_r",
        &[
            ("toolu_h", "Read", json!({"file_path": "/etc/hosts"})),
            ("toolu_p", "Read", json!({"file_path": "/etc/passwd"})),
        ],
        "tool_use",
    );
    let (out, _) = prompted(
        vec![text("A\u{1b}[8mB"), Response::sse(&reads), text("Done.")],
        &["--permission-mode", "default"],
        |_| {},
        |p, _| {
            p.type_line("Q1").unwrap();
            p.wait_for_stdout("B\n", WAIT).unwrap();
            p.type_line("Read both files").unwrap();
            for _ in 0..2 {
                p.wait_for_stderr(ASK, WAIT).unwrap();
                p.type_line("n").unwrap();
            }
            p.wait_for_stdout("Done.\n", WAIT).unwrap();
        },
    )
    .await;
    let t = &out.terminal;
    let starts: Vec<usize> = t
        .match_indices(&format!("{RESTORE}Tool: Read"))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(starts.len(), 2, "{t:?}");
    // Each prompt, up to its question, names one of the two files.
    let mut files: Vec<&str> = starts
        .iter()
        .map(|&i| {
            let prompt = &t[i..i + t[i..].find(ASK).unwrap()];
            if prompt.contains("/etc/hosts") {
                "hosts"
            } else if prompt.contains("/etc/passwd") {
                "passwd"
            } else {
                "neither"
            }
        })
        .collect();
    files.sort_unstable();
    assert_eq!(files, ["hosts", "passwd"], "{t:?}");
}
