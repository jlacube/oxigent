//! C001-TC-120 (C001-T-143): the resume display through the `oxigent` binary. C001-TS-1338,
//! C001-TS-1343, C001-TS-1344, C001-TS-1349 and C001-TS-1350 check exact lines of standard error
//! at a terminal, so they are `@unix` (D-045); C001-TS-1345 to C001-TS-1348, C001-TS-1354 and
//! C001-TS-1355 check texts and run on the three platforms. The capture scenarios (C001-TS-1339,
//! C001-TS-1351 to C001-TS-1353) are unit tests of `crates/oxigent-cli/src/resume.rs`.
//!
//! Terminal runs use the `pty` capture mode (standard output captured apart, critic CR-92) at 200
//! columns; the text of standard error is the terminal transcript with its sequences removed.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use oxigent_it::cli::pty::strip_sequences;
use oxigent_it::cli::{CliOutput, CliRun, mock_api, oxigent_binary};
use oxigent_it::mock_api::{Hold, RecordedRequest, Response};
use oxigent_it::session_files::{
    exchanges, message, prompt, record, response, tool_use, user, write_transcript,
};
use oxigent_protocol::SessionId;
use serde_json::{Value, json};
use support::text_response;

const WAIT: Duration = Duration::from_secs(90);
const CAPTURE: &str = env!("CARGO_BIN_EXE_cli-capture");

fn storage(home: &Path) -> PathBuf {
    home.join(".oxigent")
}

fn repo(home: &Path) -> PathBuf {
    home.join("repo")
}

/// The text of standard error at the terminal: sequences removed, carriage returns dropped, and
/// the terminal's echo of the harness's end of input (`^D` and two backspaces, macOS; ci
/// 47914912770) removed, as it is input echo, not the app's output.
fn err_text(out: &CliOutput) -> String {
    strip_sequences(&out.terminal)
        .replace("^D\u{8}\u{8}", "")
        .replace('\r', "")
}

/// A terminal run in the `pty` capture mode at 200 columns; `setup` writes the storage and
/// returns the session and the arguments.
async fn terminal_run(
    configure: impl FnOnce(CliRun, &Path) -> CliRun + Send + 'static,
) -> (CliOutput, Vec<RecordedRequest>) {
    let mock = mock_api().await.unwrap();
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary());
        let home = cli.home().to_path_buf();
        configure(
            cli.pty_capture(CAPTURE)
                .base_url(&url)
                .terminal_size(50, 200),
            &home,
        )
        .run(WAIT)
    })
    .await
    .unwrap()
    .unwrap();
    (out, mock.requests())
}

/// `oxigent "Go on" -r <id>` at a terminal after `body` was written as session `id`.
async fn resume_go_on(
    body: impl FnOnce(SessionId) -> Vec<Value> + Send + 'static,
) -> (SessionId, CliOutput, Vec<RecordedRequest>) {
    let id = SessionId::new_random();
    let (out, requests) = terminal_run(move |cli, home| {
        write_transcript(&storage(home), &repo(home), id, &body(id));
        cli.args(["Go on", "--resume", &id.to_string()])
    })
    .await;
    (id, out, requests)
}

/// The lines of the display that follow "resumed session <id>" in `text`.
#[cfg_attr(not(unix), allow(dead_code))] // used by the @unix tests only
fn display_lines(text: &str, id: SessionId) -> Vec<String> {
    let first = format!("resumed session {id}");
    let lines: Vec<&str> = text.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == first)
        .unwrap_or_else(|| panic!("no {first:?} in {text:?}"));
    lines[at + 1..]
        .iter()
        .take_while(|l| {
            l.starts_with("  user: ") || l.starts_with("  tool: ") || l.starts_with("  model: ")
        })
        .map(|l| (*l).to_owned())
        .collect()
}

#[cfg_attr(not(unix), allow(dead_code))] // used by the @unix tests only
fn pr_lines(ks: &[usize]) -> Vec<String> {
    ks.iter()
        .flat_map(|k| [format!("  user: P{k}"), format!("  model: R{k}")])
        .collect()
}

// @unix: exact lines at a terminal (D-045).

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_resume_display_ts_1338_values_are_escaped() {
    let (_, out, _) = resume_go_on(|s| {
        vec![
            prompt(s, "look\u{1b}]0;x\u{7}up"),
            message(
                s,
                "assistant",
                "response",
                json!([tool_use("Bash", json!({"command": "echo\u{9b}x"}))]),
            ),
            user(s, "tool_results", "ok"),
            response(s, "done\u{202e}txt"),
        ]
    })
    .await;
    let text = out.terminal.replace('\r', "");
    for line in [
        "  user: look\\u{1b}]0;x\\u{7}up",
        "  tool: Bash {\"command\":\"echo\\u{9b}x\"}",
        "  model: done\\u{202e}txt",
    ] {
        assert!(text.lines().any(|l| l == line), "{line}: {text:?}");
    }
    for raw in ['\u{1b}', '\u{7}', '\u{9b}', '\u{202e}'] {
        assert!(
            !out.terminal.contains(raw),
            "raw {raw:?}: {:?}",
            out.terminal
        );
    }
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_resume_display_ts_1343_last_3_of_5_before_the_first_line() {
    let mock = mock_api().await.unwrap();
    let url = mock.base_url();
    tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary());
        let home = cli.home().to_path_buf();
        let id = SessionId::new_random();
        write_transcript(&storage(&home), &repo(&home), id, &exchanges(id, 5));
        let mut p = cli
            .pty_capture(CAPTURE)
            .base_url(&url)
            .terminal_size(50, 200)
            .args(["--resume", &id.to_string()])
            .spawn()
            .unwrap();
        p.wait_for_stderr("model: R5", WAIT).unwrap();
        let _ = p.close_stdin();
        let out = p.wait(WAIT).unwrap();
        let text = err_text(&out);
        assert_eq!(display_lines(&text, id), pr_lines(&[3, 4, 5]), "{text:?}");
        for absent in ["  user: P1", "  model: R1", "  user: P2", "  model: R2"] {
            assert!(!text.lines().any(|l| l == absent), "{absent}");
        }
    })
    .await
    .unwrap();
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_resume_display_ts_1344_sessions_of_0_to_4_exchanges() {
    for (n, shown) in [
        (0, vec![]),
        (1, vec![1]),
        (2, vec![1, 2]),
        (3, vec![1, 2, 3]),
        (4, vec![2, 3, 4]),
    ] {
        let (id, out, _) = resume_go_on(move |s| exchanges(s, n)).await;
        assert_eq!(out.exit.code, Some(0), "{n}: {out:?}");
        let text = err_text(&out);
        let lines: Vec<&str> = text.lines().filter(|l| !l.is_empty()).collect();
        assert_eq!(
            lines.first().copied(),
            Some(format!("resumed session {id}").as_str()),
            "{n}: {text:?}"
        );
        let rest: Vec<String> = lines[1..].iter().map(|l| (*l).to_owned()).collect();
        assert_eq!(rest, pr_lines(&shown), "{n}: {text:?}");
    }
}

/// The exchange of C001-TS-1349.
#[cfg_attr(not(unix), allow(dead_code))] // used by the @unix tests only
fn ts_1349(s: SessionId) -> Vec<Value> {
    vec![
        prompt(s, "Read notes"),
        message(
            s,
            "assistant",
            "response",
            json!([tool_use("Read", json!({"file_path": "notes.txt"}))]),
        ),
        user(s, "tool_results", "buy milk"),
        message(
            s,
            "assistant",
            "response",
            json!([
                tool_use("Bash", json!({"command": "wc -l notes.txt"})),
                tool_use("Grep", json!({"pattern": "milk"}))
            ]),
        ),
        message(
            s,
            "user",
            "tool_results",
            json!([{"type": "text", "text": "1 notes.txt"}, {"type": "text", "text": "notes.txt"}]),
        ),
        response(s, "Done."),
    ]
}

/// The exchanges of C001-TS-1350.
#[cfg_attr(not(unix), allow(dead_code))] // used by the @unix tests only
fn ts_1350(s: SessionId) -> Vec<Value> {
    vec![
        prompt(s, "Run it"),
        message(
            s,
            "assistant",
            "response",
            json!([{"type": "text", "text": "Let me check."}, tool_use("Read", json!({"file_path": "a.txt"}))]),
        ),
        user(s, "tool_results", "a"),
        message(
            s,
            "assistant",
            "response",
            json!([tool_use("Bash", json!({"command": "sleep 60"}))]),
        ),
        user(
            s,
            "interrupted",
            "The tool call was interrupted and did not complete.",
        ),
        prompt(s, "Next"),
        user(s, "context", "CONTEXT-TEXT"),
        response(s, "Fine."),
    ]
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_resume_display_ts_1349_tool_calls_in_order() {
    let (id, out, _) = resume_go_on(ts_1349).await;
    let text = err_text(&out);
    assert_eq!(
        display_lines(&text, id),
        [
            "  user: Read notes",
            "  tool: Read {\"file_path\":\"notes.txt\"}",
            "  tool: Bash {\"command\":\"wc -l notes.txt\"}",
            "  tool: Grep {\"pattern\":\"milk\"}",
            "  model: Done.",
        ]
    );
    assert!(
        !text.contains("buy milk") && !text.contains("1 notes.txt"),
        "{text:?}"
    );
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_resume_display_ts_1350_no_reply_line_without_reply_text() {
    let (id, out, _) = resume_go_on(ts_1350).await;
    let text = err_text(&out);
    assert_eq!(
        display_lines(&text, id),
        [
            "  user: Run it",
            "  tool: Read {\"file_path\":\"a.txt\"}",
            "  tool: Bash {\"command\":\"sleep 60\"}",
            "  user: Next",
            "  model: Fine.",
        ]
    );
    assert!(
        !text.contains("Let me check.") && !text.contains("CONTEXT-TEXT"),
        "{text:?}"
    );
}

// The three platforms: texts and first-occurrence order.

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_resume_display_ts_1345_the_display_is_complete_before_the_turn_ends() {
    let mock = Arc::new(mock_api().await.unwrap());
    let hold = Hold::new();
    mock.push(Response::sse(&text_response("msg_ok", "OK")).held(&hold));
    let url = mock.base_url();
    let (shared, release) = (Arc::clone(&mock), hold.clone());
    tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary());
        let home = cli.home().to_path_buf();
        let id = SessionId::new_random();
        write_transcript(&storage(&home), &repo(&home), id, &exchanges(id, 2));
        let mut p = cli
            .pty_capture(CAPTURE)
            .base_url(&url)
            .terminal_size(50, 200)
            .args(["Go on", "--continue"])
            .spawn()
            .unwrap();
        p.wait_for_stderr("model: R2", WAIT).unwrap();
        // The request is held: the turn waits for the model while the display is complete.
        let deadline = std::time::Instant::now() + WAIT;
        while shared.requests().is_empty() && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(!release.released());
        release.release();
        let out = p.wait(WAIT).unwrap();
        assert_eq!(out.exit.code, Some(0), "{out:?}");
        assert_eq!(out.stdout, "OK\n");
        let text = err_text(&out);
        for needle in [
            format!("resumed session {id}"),
            "user: P1".into(),
            "model: R1".into(),
            "user: P2".into(),
            "model: R2".into(),
        ] {
            assert!(text.contains(&needle), "{needle}: {text:?}");
        }
        // Nothing follows the display on standard error.
        let after = text.split("model: R2").nth(1).unwrap_or_default();
        assert!(after.trim().is_empty(), "standard error grew: {after:?}");
    })
    .await
    .unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_resume_display_ts_1346_a_failed_continue_shows_no_display() {
    let (out, requests) = terminal_run(|cli, _| cli.args(["Go on", "--continue"])).await;
    assert_eq!(out.exit.code, Some(3), "{out:?}");
    let text = err_text(&out);
    assert!(text.contains("(ERR-SES-001)"), "{text:?}");
    assert!(!text.contains("resumed session"), "{text:?}");
    assert!(requests.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_resume_display_ts_1347_exchanges_before_a_compaction_are_shown() {
    let (id, out, _) = resume_go_on(|s| {
        let mut body = exchanges(s, 3);
        body.push(record(
            "compaction",
            s,
            json!({"boundary_uuid": SessionId::new_random().to_string(), "trigger": "auto", "pre_tokens": 10, "summary": "SUMMARY-TEXT"}),
        ));
        body.extend(oxigent_it::session_files::exchange(s, 4));
        body
    })
    .await;
    let text = err_text(&out);
    for needle in [
        format!("resumed session {id}"),
        "user: P2".into(),
        "model: R2".into(),
        "user: P3".into(),
        "model: R3".into(),
        "user: P4".into(),
        "model: R4".into(),
    ] {
        assert!(text.contains(&needle), "{needle}: {text:?}");
    }
    assert!(
        !text.contains("user: P1") && !text.contains("model: R1") && !text.contains("SUMMARY-TEXT"),
        "{text:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_resume_display_ts_1348_the_display_follows_the_starts_warnings() {
    let id = SessionId::new_random();
    let (out, _) = terminal_run(move |cli, home| {
        std::fs::create_dir_all(home.join("other")).unwrap();
        write_transcript(&storage(home), &repo(home), id, &exchanges(id, 1));
        cli.current_dir(home.join("other"))
            .args(["Go on", "--resume", &id.to_string()])
    })
    .await;
    let text = err_text(&out);
    let warning = format!("warning: session {id} continues in its recorded directory ");
    let at_warning = text
        .find(&warning)
        .unwrap_or_else(|| panic!("no warning: {text:?}"));
    let at_display = text
        .find(&format!("resumed session {id}"))
        .unwrap_or_else(|| panic!("no display: {text:?}"));
    assert!(at_warning < at_display, "{text:?}");
    assert!(
        text.contains("user: P1") && text.contains("model: R1"),
        "{text:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_resume_display_ts_1354_no_display_without_text_format_or_terminal() {
    let rows = [
        "json",
        "jsonl",
        "standard error captured",
        "standard input a pipe",
    ];
    for row in rows {
        let id = SessionId::new_random();
        let (out, requests) = terminal_run(move |cli, home| {
            write_transcript(&storage(home), &repo(home), id, &exchanges(id, 2));
            let resume = ["--resume".to_owned(), id.to_string()];
            match row {
                "json" | "jsonl" => cli.args(["Go on", "--output-format", row]).args(resume),
                "standard error captured" => cli.capture_stderr().arg("Go on").args(resume),
                _ => cli.piped_input("Go on").args(resume),
            }
        })
        .await;
        assert_eq!(out.exit.code, Some(0), "{row}: {out:?}");
        let text = format!("{}\n{}", err_text(&out), out.stderr);
        for prefix in ["resumed session", "  user: ", "  tool: ", "  model: "] {
            assert!(
                !text.lines().any(|l| l.starts_with(prefix)),
                "{row}: {prefix}: {text:?}"
            );
        }
        let body = requests[0].body.to_string();
        for needle in ["P1", "R2", "Go on"] {
            assert!(body.contains(needle), "{row}: {needle}");
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_resume_display_ts_1355_an_unreadable_transcript_gives_the_err_cli_010_warning() {
    let mock = Arc::new(mock_api().await.unwrap());
    let url = mock.base_url();
    let shared = Arc::clone(&mock);
    tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary());
        let home = cli.home().to_path_buf();
        let id = SessionId::new_random();
        let path = write_transcript(&storage(&home), &repo(&home), id, &exchanges(id, 2));
        let claude = repo(&home).join(".claude");
        std::fs::create_dir_all(&claude).unwrap();
        std::fs::write(claude.join("settings.json"), r#"{"env": {"FOO": "bar"}}"#).unwrap();
        let mut p = cli
            .pty_capture(CAPTURE)
            .base_url(&url)
            .terminal_size(50, 200)
            .args(["Go on", "--resume", &id.to_string()])
            .spawn()
            .unwrap();
        p.wait_for_stderr("Trust this folder?", WAIT).unwrap();
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap();
        std::io::Write::write_all(&mut file, b"not json\n").unwrap();
        drop(file);
        p.type_line("n").unwrap();
        let out = p.wait(WAIT).unwrap();
        assert_eq!(out.exit.code, Some(0), "{out:?}");
        assert_eq!(out.stdout, "OK\n");
        let text = err_text(&out);
        let trust = text.find("Trust this folder?").unwrap();
        let display = text
            .find(&format!("resumed session {id}"))
            .unwrap_or_else(|| panic!("{text:?}"));
        let warning = text
            .find("warning: cannot show the last exchanges: transcript ")
            .unwrap_or_else(|| panic!("{text:?}"));
        assert!(trust < display && display < warning, "{text:?}");
        let joined = text.replace('\n', "");
        assert!(
            joined.contains(&format!("{id}.jsonl")) && joined.contains("(ERR-SES-004)"),
            "{text:?}"
        );
        assert!(!text.contains("user: "), "{text:?}");
        let requests = shared.requests();
        assert_eq!(requests.len(), 1);
        let body = requests[0].body.to_string();
        for needle in ["P1", "R2", "Go on"] {
            assert!(body.contains(needle), "{needle}");
        }
    })
    .await
    .unwrap();
}
