//! Terminal state after control characters in the result text (C001-T-083; C001-REQ-1248,
//! C001-IF-004 "Terminal state"): C001-TS-1331 and C001-TS-1332 with a pseudo terminal. Later
//! tasks add C001-TS-1329 (C001-T-084), C001-TS-1330 (C001-T-088) and the prompt scenarios.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::path::Path;
use std::time::Duration;

use oxigent_it::cli::{CliRun, StdinMode, oxigent_binary};
use oxigent_it::mock_api::{MockApi, Response};
use support::text_response;

const WAIT: Duration = Duration::from_secs(60);

/// The restore sequence of C001-IF-004 "Terminal state".
const RESTORE: &str = concat!(
    "\x1b7\x1b[r\x1b8\x1b[0m\x1b(B\x0f\x1b[4l\x1b[?7h\x1b[?25h\x1b]8;;\x1b\\",
    "\x1b]104\x1b\\\x1b]110\x1b\\\x1b]111\x1b\\",
);

/// Runs `oxigent "Say it"` with a terminal on all three streams; returns the terminal bytes.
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

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[cfg_attr(
    windows,
    ignore = "D-044: ConPTY re-renders output; the bytes of the rows cannot be observed on Windows"
)]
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
