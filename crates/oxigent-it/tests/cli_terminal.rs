//! Terminal state after control characters in the result text (C001-T-083; C001-REQ-1248,
//! C001-IF-004 "Terminal state"): C001-TS-1331 (`@unix`, D-044) and C001-TS-1332 with a pseudo
//! terminal, and the ConPTY probe of C001-T-083 step 9 on Windows; C001-TS-1329 (`@unix`) from
//! C001-T-084; C001-TS-1330 (`@unix`) from C001-T-088. C001-T-106 adds the prompt scenarios.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::path::Path;
use std::time::Duration;

use oxigent_it::cli::{CliRun, StdinMode, oxigent_binary};
use oxigent_it::mock_api::{MockApi, Response};
use support::text_response;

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
