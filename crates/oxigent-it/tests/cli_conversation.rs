//! C001-TC-086 (C001-T-084): the line-based conversation of the `oxigent` binary with a terminal,
//! against the mock Messages API server: lines typed before, during and after turns. Every run
//! uses the `pty` capture mode of C001-T-083 (standard input and standard error on the terminal,
//! standard output captured apart).
//!
//! Extended by the tasks that build the prompts (D-046): C001-T-085 adds the approval rows of
//! C001-TS-1314, C001-T-086 its trust row, and C001-T-106 adds C001-TS-1310 and C001-TS-1324 and
//! re-runs C001-TS-1294 now that the approval prompt exists, with a control run without its allow
//! rule (critic CR-72).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::sync::Arc;
use std::time::{Duration, Instant};

use oxigent_it::cli::{CliOutput, CliProcess, CliRun, oxigent_binary};
use oxigent_it::mock_api::{MockApi, RecordedRequest, Response};
use serde_json::{Value, json};
use support::{text_response, tool_call};

const WAIT: Duration = Duration::from_secs(90);

/// How long a test waits to see that no request comes.
const QUIET: Duration = Duration::from_millis(1500);

/// Starts `oxigent <args>` in the `pty` capture mode against a fresh mock answering `responses`
/// in order, runs `body` on the live process, then ends the input if the process still runs and
/// returns its output with the requests the mock received.
async fn conversation<T: Send + 'static>(
    responses: Vec<Response>,
    args: &[&str],
    body: impl FnOnce(&mut CliProcess, &MockApi) -> T + Send + 'static,
) -> (T, CliOutput, Vec<RecordedRequest>) {
    let mock = Arc::new(MockApi::start().await.unwrap());
    for r in responses {
        mock.push(r);
    }
    let url = mock.base_url();
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let shared = Arc::clone(&mock);
    let (value, out) = tokio::task::spawn_blocking(move || {
        let mut process = CliRun::new(oxigent_binary())
            .pty_capture(env!("CARGO_BIN_EXE_cli-capture"))
            .base_url(&url)
            .args(args)
            .terminal_size(50, 200)
            .spawn()
            .unwrap();
        let value = body(&mut process, &shared);
        if process.try_wait().unwrap().is_none() {
            let _ = process.close_stdin();
        }
        (value, process.wait(WAIT).unwrap())
    })
    .await
    .unwrap();
    (value, out, mock.requests())
}

fn sse(text: &str) -> Response {
    Response::sse(&text_response("msg_t", text))
}

fn bash(command: &str) -> Response {
    Response::sse(&tool_call(
        "msg_b",
        "toolu_1",
        "Bash",
        &json!({"command": command}),
    ))
}

/// Waits until the mock has received at least `n` requests.
fn wait_requests(mock: &MockApi, n: usize) {
    let start = Instant::now();
    while mock.requests().len() < n {
        assert!(
            start.elapsed() < WAIT,
            "{} request(s), expected {n}",
            mock.requests().len()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Types `line` and waits for `answer` on standard output.
fn turn(process: &mut CliProcess, line: &str, answer: &str) {
    process.type_line(line).unwrap();
    process.wait_for_stdout(answer, WAIT).unwrap();
}

/// The text of the last user message of a request (a string or text blocks).
fn last_user_text(request: &RecordedRequest) -> String {
    let messages = request.body["messages"].as_array().unwrap();
    let last = messages.iter().rev().find(|m| m["role"] == "user").unwrap();
    match &last["content"] {
        Value::String(s) => s.clone(),
        Value::Array(blocks) => blocks
            .iter()
            .filter_map(|b| b["text"].as_str())
            .collect::<Vec<_>>()
            .join(""),
        other => panic!("{other}"),
    }
}

/// Every text of a request's messages, in order (strings, text blocks, tool results).
fn texts(request: &RecordedRequest) -> Vec<String> {
    let mut found = Vec::new();
    for m in request.body["messages"].as_array().unwrap() {
        match &m["content"] {
            Value::String(s) => found.push(s.clone()),
            Value::Array(blocks) => {
                for b in blocks {
                    if let Some(t) = b["text"].as_str() {
                        found.push(t.to_owned());
                    }
                }
            }
            _ => {}
        }
    }
    found
}

fn holds(request: &RecordedRequest, text: &str) -> bool {
    texts(request).iter().any(|t| t == text)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_conversation_ts_1226_lines_become_messages_of_one_session() {
    let ((), out, requests) = conversation(vec![sse("4"), sse("6")], &[], |p, _| {
        turn(p, "What is 2+2?", "4\n");
        turn(p, "And 3+3?", "6\n");
    })
    .await;
    assert_eq!(requests.len(), 2, "{out:?}");
    assert_eq!(last_user_text(&requests[0]), "What is 2+2?");
    for text in ["What is 2+2?", "4", "And 3+3?"] {
        assert!(
            holds(&requests[1], text),
            "{text}: {:?}",
            texts(&requests[1])
        );
    }
    assert_eq!(out.exit.code, Some(0), "{out:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_conversation_ts_1227_prompt_argument_then_follow_up_line() {
    let (running, out, requests) = conversation(
        vec![sse("Started."), sse("Continued.")],
        &["First task", "--interactive"],
        |p, _| {
            p.wait_for_stdout("Started.\n", WAIT).unwrap();
            turn(p, "Second task", "Continued.\n");
            std::thread::sleep(Duration::from_millis(300));
            p.try_wait().unwrap().is_none()
        },
    )
    .await;
    assert!(running, "still running and waiting for input: {out:?}");
    assert_eq!(requests.len(), 2, "{out:?}");
    for text in ["First task", "Started.", "Second task"] {
        assert!(
            holds(&requests[1], text),
            "{text}: {:?}",
            texts(&requests[1])
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_conversation_ts_1228_without_the_interactive_flag_the_app_does_not_wait_for_input() {
    // Nothing is typed and the input is never ended: the run exits on its own.
    let (exit, out, requests) = conversation(vec![sse("Started.")], &["First task"], |p, _| {
        let start = Instant::now();
        loop {
            if let Some(exit) = p.try_wait().unwrap() {
                break Some(exit);
            }
            if start.elapsed() > WAIT {
                break None;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    })
    .await;
    assert_eq!(exit.and_then(|e| e.code), Some(0), "{out:?}");
    assert_eq!(out.stdout, "Started.\n");
    assert_eq!(requests.len(), 1);
}

/// C001-TS-1229: one row; `action` ends the conversation at the input prompt.
async fn ending_at_the_input_prompt(action: fn(&mut CliProcess)) {
    let ((), out, requests) = conversation(vec![sse("Hello.")], &[], move |p, _| {
        turn(p, "Hi", "Hello.\n");
        action(p);
    })
    .await;
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert_eq!(requests.len(), 1, "no further request");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_conversation_ts_1229_end_of_input_ends_the_conversation() {
    ending_at_the_input_prompt(|p| p.close_stdin().unwrap()).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_conversation_ts_1229_the_line_exit_ends_the_conversation() {
    ending_at_the_input_prompt(|p| p.type_line("exit").unwrap()).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_conversation_ts_1229_an_interrupt_ends_the_conversation() {
    ending_at_the_input_prompt(|p| p.interrupt().unwrap()).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_conversation_ts_1230_a_line_that_holds_more_than_the_word_exit_is_a_message() {
    let (running, out, requests) = conversation(vec![sse("Ok.")], &[], |p, _| {
        turn(p, "exit now", "Ok.\n");
        std::thread::sleep(Duration::from_millis(300));
        p.try_wait().unwrap().is_none()
    })
    .await;
    assert!(running, "the process keeps running: {out:?}");
    assert_eq!(requests.len(), 1);
    assert_eq!(last_user_text(&requests[0]), "exit now");
}

/// C001-TS-1231: one row.
async fn blank_line_is_ignored(line: &'static str) {
    let (quiet, out, requests) = conversation(vec![sse("Hello.")], &[], move |p, mock| {
        p.type_line(line).unwrap();
        std::thread::sleep(QUIET);
        let quiet = mock.requests().is_empty();
        // The app still waits for the next line.
        turn(p, "Hi", "Hello.\n");
        quiet
    })
    .await;
    assert!(quiet, "the mock receives no request: {out:?}");
    assert_eq!(requests.len(), 1);
    assert_eq!(last_user_text(&requests[0]), "Hi");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_conversation_ts_1231_an_empty_line_is_ignored() {
    blank_line_is_ignored("").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_conversation_ts_1231_a_line_of_spaces_and_tabs_is_ignored() {
    blank_line_is_ignored("   \t  ").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_conversation_ts_1232_the_next_non_blank_line_is_sent_alone() {
    let ((), out, requests) = conversation(vec![sse("Hello.")], &[], |p, _| {
        for _ in 0..3 {
            p.type_line("").unwrap();
        }
        turn(p, "Hi", "Hello.\n");
        std::thread::sleep(QUIET);
    })
    .await;
    assert_eq!(requests.len(), 1, "exactly one request: {out:?}");
    assert_eq!(last_user_text(&requests[0]), "Hi");
    let user: Vec<&Value> = requests[0].body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["role"] == "user")
        .collect();
    assert_eq!(user.len(), 1, "{user:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_conversation_ts_1233_error_result_then_a_successful_follow_up() {
    let ((), out, requests) = conversation(
        vec![
            Response::error(400, "invalid_request_error", "max_tokens too large"),
            sse("Recovered."),
        ],
        &[],
        |p, mock| {
            p.type_line("First").unwrap();
            p.wait_for_stderr("max_tokens too large", WAIT).unwrap();
            wait_requests(mock, 1);
            turn(p, "Try again", "Recovered.\n");
        },
    )
    .await;
    assert!(
        out.terminal.contains("max_tokens too large"),
        "{:?}",
        out.terminal
    );
    assert_eq!(requests.len(), 2, "{out:?}");
    assert!(holds(&requests[1], "First"), "{:?}", texts(&requests[1]));
    assert!(
        holds(&requests[1], "Try again"),
        "{:?}",
        texts(&requests[1])
    );
    assert_eq!(out.stdout, "Recovered.\n");
    assert_eq!(out.exit.code, Some(0), "{out:?}");
}

/// Waits until the first turn's Bash call `sleep 2` has started: its request was answered.
fn while_sleep_runs(mock: &MockApi) {
    wait_requests(mock, 1);
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(mock.requests().len(), 1, "the Bash call still runs");
}

fn tool_result_is_ok(request: &RecordedRequest) -> bool {
    request.body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["content"].as_array().cloned().unwrap_or_default())
        .any(|c| c["type"] == "tool_result" && c["is_error"] != true)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_conversation_ts_1294_lines_typed_while_a_turn_runs_become_later_turns_in_entry_order()
{
    let ((), out, requests) = conversation(
        vec![bash("sleep 2"), sse("R1"), sse("R2"), sse("R3")],
        &["--allowed-tools", "Bash(sleep *)"],
        |p, mock| {
            p.type_line("Q1").unwrap();
            while_sleep_runs(mock);
            p.type_line("Q2").unwrap();
            p.type_line("Q3").unwrap();
            p.wait_for_stdout("R1\n", WAIT).unwrap();
            p.wait_for_stdout("R2\n", WAIT).unwrap();
            p.wait_for_stdout("R3\n", WAIT).unwrap();
        },
    )
    .await;
    assert_eq!(requests.len(), 4, "{out:?}");
    // No approval prompt: the allow rule ran the call.
    assert!(tool_result_is_ok(&requests[1]), "{:?}", requests[1].body);
    assert!(!out.terminal.contains("Allow?"), "{:?}", out.terminal);
    for r in &requests[..2] {
        assert!(!holds(r, "Q2") && !holds(r, "Q3"), "{:?}", texts(r));
    }
    assert_eq!(last_user_text(&requests[2]), "Q2");
    assert_eq!(last_user_text(&requests[3]), "Q3");
    assert_eq!(out.stdout, "R1\nR2\nR3\n");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_conversation_ts_1295_a_typed_ahead_exit_ends_the_conversation_after_the_running_turn()
{
    let ((), out, requests) = conversation(
        vec![bash("sleep 2"), sse("R1"), sse("Unused.")],
        &["--allowed-tools", "Bash(sleep *)"],
        |p, mock| {
            p.type_line("Q1").unwrap();
            while_sleep_runs(mock);
            p.type_line("exit").unwrap();
            p.wait_for_stdout("R1\n", WAIT).unwrap();
            let start = Instant::now();
            while p.try_wait().unwrap().is_none() && start.elapsed() < WAIT {
                std::thread::sleep(Duration::from_millis(50));
            }
        },
    )
    .await;
    assert_eq!(out.stdout, "R1\n", "{out:?}");
    assert_eq!(requests.len(), 2, "no further request");
    assert_eq!(out.exit.code, Some(0), "{out:?}");
}

/// The approval rows of C001-TS-1314 (C001-T-085 extension of C001-TC-086, D-046): the answer
/// `answer` to the approval prompt of the first turn stays out of the conversation.
async fn approval_answer_stays_out(answer: &'static str) {
    let (between, out, requests) = conversation(
        vec![bash("touch x"), sse("Done."), sse("OK.")],
        &["--permission-mode", "default"],
        move |p, mock| {
            p.type_line("Create x").unwrap();
            p.wait_for_stderr("Allow? [y] once, [n] deny", WAIT)
                .unwrap();
            p.type_line(answer).unwrap();
            p.wait_for_stdout("Done.\n", WAIT).unwrap();
            std::thread::sleep(QUIET);
            let between = mock.requests().len();
            turn(p, "Next", "OK.\n");
            between
        },
    )
    .await;
    assert_eq!(
        between, 2,
        "a request between \"Done.\" and \"Next\": {out:?}"
    );
    assert_eq!(requests.len(), 3, "{out:?}");
    for r in &requests {
        assert!(!holds(r, answer), "{answer}: {:?}", texts(r));
    }
    assert_eq!(last_user_text(&requests[2]), "Next");
    assert_eq!(out.exit.code, Some(0), "{out:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_conversation_ts_1314_the_answer_y_to_the_approval_prompt_stays_out() {
    approval_answer_stays_out("y").await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_conversation_ts_1314_the_answer_a_to_the_approval_prompt_stays_out() {
    approval_answer_stays_out("a").await;
}

/// The trust row `n` of C001-TS-1314 (C001-T-086 extension of C001-TC-086, D-046).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_conversation_ts_1314_the_answer_n_to_the_trust_question_stays_out() {
    let mock = Arc::new(MockApi::start().await.unwrap());
    for r in [bash("echo hi"), sse("Done."), sse("OK.")] {
        mock.push(r);
    }
    let url = mock.base_url();
    let shared = Arc::clone(&mock);
    let (between, out) = tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary());
        let settings = cli
            .home()
            .join("repo")
            .join(".claude")
            .join("settings.json");
        std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
        std::fs::write(&settings, json!({"env": {"FOO": "bar"}}).to_string()).unwrap();
        let mut p = cli
            .pty_capture(env!("CARGO_BIN_EXE_cli-capture"))
            .base_url(&url)
            .args(["Say hello", "--interactive"])
            .terminal_size(50, 200)
            .spawn()
            .unwrap();
        p.wait_for_stderr("Trust this folder? [y/N]:", WAIT)
            .unwrap();
        p.type_line("n").unwrap();
        p.wait_for_stdout("Done.\n", WAIT).unwrap();
        std::thread::sleep(QUIET);
        let between = shared.requests().len();
        turn(&mut p, "Next", "OK.\n");
        let _ = p.close_stdin();
        (between, p.wait(WAIT).unwrap())
    })
    .await
    .unwrap();
    let requests = mock.requests();
    assert_eq!(
        between, 2,
        "a request between \"Done.\" and \"Next\": {out:?}"
    );
    assert_eq!(requests.len(), 3, "{out:?}");
    for r in &requests {
        assert!(!holds(r, "n"), "{:?}", texts(r));
    }
    assert_eq!(last_user_text(&requests[2]), "Next");
}

// C001-T-106 extension of C001-TC-086 (D-046): C001-TS-1310, C001-TS-1324 and the control run of
// the C001-TS-1294 re-run.

/// The approval prompt's question.
const ASK: &str = "Allow? [y] once, [n] deny";

/// The ERR-CLI-009 notice for one discarded line.
const NOTICE: &str = "warning: discarded 1 line(s) typed during the turn";

/// A Bash call `command` with its own tool-use ID.
fn bash_n(n: usize, command: &str) -> Response {
    Response::sse(&tool_call(
        &format!("msg_b{n}"),
        &format!("toolu_{n}"),
        "Bash",
        &json!({"command": command}),
    ))
}

/// Waits until the mock has received `n` requests and the answer of the last one, a Bash call
/// `sleep 2`, has started: no further request comes within 500 ms.
fn while_nth_sleep_runs(mock: &MockApi, n: usize) {
    wait_requests(mock, n);
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(mock.requests().len(), n, "the Bash call still runs");
}

/// The control run of the C001-TS-1294 re-run (critic CR-72): the same conversation without the
/// allow rule shows the approval prompt, so the re-run's check for no prompt can fail.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_conversation_ts_1294_control_without_the_allow_rule_the_approval_prompt_appears() {
    let ((), out, _) = conversation(vec![bash("sleep 2"), sse("R1")], &[], |p, _| {
        p.type_line("Q1").unwrap();
        p.wait_for_stderr(ASK, WAIT).unwrap();
        p.type_line("n").unwrap();
        p.wait_for_stdout("R1\n", WAIT).unwrap();
    })
    .await;
    // The check of the C001-TS-1294 test.
    assert!(out.terminal.contains("Allow?"), "{:?}", out.terminal);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_conversation_ts_1310_a_line_typed_after_a_prompt_answer_while_the_same_turn_runs_is_queued_again()
 {
    let ((), out, requests) = conversation(
        vec![
            bash_n(1, "touch x"),
            bash_n(2, "sleep 2"),
            sse("R1"),
            sse("R2"),
        ],
        &["--allowed-tools", "Bash(sleep *)"],
        |p, mock| {
            p.type_line("Q1").unwrap();
            p.wait_for_stderr(ASK, WAIT).unwrap();
            p.type_line("n").unwrap();
            while_nth_sleep_runs(mock, 2);
            p.type_line("Q2").unwrap();
            p.wait_for_stdout("R1\n", WAIT).unwrap();
            p.wait_for_stdout("R2\n", WAIT).unwrap();
        },
    )
    .await;
    assert_eq!(requests.len(), 4, "{out:?}");
    assert_eq!(last_user_text(&requests[3]), "Q2");
    for r in &requests {
        assert!(!holds(r, "n"), "{:?}", texts(r));
    }
    for r in &requests[..3] {
        assert!(!holds(r, "Q2"), "{:?}", texts(r));
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_conversation_ts_1324_a_line_typed_before_a_prompt_is_discarded_a_line_typed_after_the_answer_is_sent()
 {
    let ((), out, requests) = conversation(
        vec![
            bash_n(1, "sleep 2"),
            bash_n(2, "touch x"),
            bash_n(3, "sleep 2"),
            sse("R1"),
            sse("R2"),
        ],
        &["--allowed-tools", "Bash(sleep *)"],
        |p, mock| {
            p.type_line("Q1").unwrap();
            while_nth_sleep_runs(mock, 1);
            p.type_line("Q2").unwrap();
            p.wait_for_stderr(ASK, WAIT).unwrap();
            p.type_line("n").unwrap();
            while_nth_sleep_runs(mock, 3);
            p.type_line("Q3").unwrap();
            p.wait_for_stdout("R1\n", WAIT).unwrap();
            p.wait_for_stdout("R2\n", WAIT).unwrap();
        },
    )
    .await;
    let t = &out.terminal;
    let notice = t.find(NOTICE).unwrap_or_else(|| panic!("no notice: {t:?}"));
    let prompt = t.find("Tool: Bash").unwrap();
    assert!(notice < prompt, "{t:?}");
    assert_eq!(requests.len(), 5, "{out:?}");
    assert_eq!(last_user_text(&requests[4]), "Q3");
    for r in &requests {
        assert!(!holds(r, "Q2") && !holds(r, "n"), "{:?}", texts(r));
    }
}
