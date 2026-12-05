//! Usage errors of the `oxigent` binary that end before any request (C001-T-078, C001-TC-079):
//! C001-TS-1254, C001-TS-1255, C001-TS-1262, C001-TS-1264, C001-TS-1282 and C001-TS-1309.
//!
//! The flag scenarios that need a real run are added to this file by C001-T-079 (C001-TS-1250,
//! C001-TS-1251, C001-TS-1256, C001-TS-1261), C001-T-081 and C001-T-087.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::path::Path;
use std::time::Duration;

use oxigent_it::cli::{CliOutput, CliRun, StdinMode, oxigent_binary};
use oxigent_it::mock_api::{MockApi, RecordedRequest, Response};
use serde_json::json;
use support::{text_response, tool_call};

const WAIT: Duration = Duration::from_secs(30);

/// Runs the binary with `args` against a mock answering `responses`, after `setup` wrote files
/// under the temporary home; returns the output and the requests.
async fn flag_run(
    responses: Vec<String>,
    setup: impl FnOnce(&Path) + Send + 'static,
    args: &[&str],
) -> (CliOutput, Vec<RecordedRequest>) {
    let mock = MockApi::start().await.unwrap();
    for r in &responses {
        mock.push(Response::sse(r));
    }
    let url = mock.base_url();
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let out = tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary());
        setup(cli.home());
        cli.base_url(&url)
            .args(args)
            .stdin(StdinMode::Closed)
            .run(WAIT)
    })
    .await
    .unwrap()
    .unwrap();
    (out, mock.requests())
}

/// C001-TS-1259 (C001-T-081): the denial list of the `json` result.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_args_ts_1259_a_disallowed_tools_flag_overrides_an_allow_rule_from_the_user_settings_file()
 {
    let (out, _) = flag_run(
        vec![
            tool_call("msg_1", "toolu_1", "Bash", &json!({"command": "make"})),
            text_response("msg_2", "Done."),
        ],
        |home| {
            let file = home.join(".oxigent").join("settings.json");
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(
                file,
                json!({"permissions": {"allow": ["Bash(make)"]}}).to_string(),
            )
            .unwrap();
        },
        &[
            "Build",
            "--disallowed-tools",
            "Bash(make)",
            "--output-format",
            "json",
        ],
    )
    .await;
    let lines: Vec<&str> = out.stdout.lines().collect();
    assert_eq!(lines.len(), 1, "{out:?}");
    let record: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
    oxigent_it::schema::Schemas::published()
        .unwrap()
        .validate("cli-json-result.schema.json", &record)
        .unwrap_or_else(|v| panic!("{v:?}\n{record}"));
    let denials = record["permission_denials"].as_array().unwrap();
    assert_eq!(denials.len(), 1, "{record}");
    assert_eq!(denials[0]["tool_name"], "Bash");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_args_ts_1250_model_flag_sets_the_request_model() {
    let (out, requests) = flag_run(
        vec![text_response("msg_1", "Hello.")],
        |_| {},
        &["Say hello", "--model", "test-model-1m"],
    )
    .await;
    assert_eq!(requests[0].body["model"], "test-model-1m", "{out:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_args_ts_1251_model_flag_takes_precedence_over_the_user_settings_file() {
    let (out, requests) = flag_run(
        vec![text_response("msg_1", "Hello.")],
        |home| {
            let file = home.join(".oxigent").join("settings.json");
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, json!({"model": "test-model-200k"}).to_string()).unwrap();
        },
        &["Say hello", "--model", "test-model-1m"],
    )
    .await;
    assert_eq!(requests[0].body["model"], "test-model-1m", "{out:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_args_ts_1256_bypass_permissions_with_opt_in_runs_calls_without_asking() {
    let (out, _) = flag_run(
        vec![
            tool_call(
                "msg_1",
                "toolu_1",
                "Bash",
                &json!({"command": "rm -rf build"}),
            ),
            text_response("msg_2", "Done."),
        ],
        |home| std::fs::create_dir_all(home.join("repo").join("build")).unwrap(),
        &[
            "Delete build",
            "--permission-mode",
            "bypassPermissions",
            "--allow-bypass-permissions",
        ],
    )
    .await;
    assert!(!out.home().join("repo").join("build").exists(), "{out:?}");
    assert_eq!(out.exit.code, Some(0), "{out:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_args_ts_1261_a_turn_that_ends_at_the_limit_succeeds() {
    let (out, requests) = flag_run(
        vec![
            tool_call(
                "msg_1",
                "toolu_1",
                "Read",
                &json!({"file_path": "notes.txt"}),
            ),
            text_response("msg_2", "Done."),
        ],
        |home| std::fs::write(home.join("repo").join("notes.txt"), "x").unwrap(),
        &["Read once", "--max-turns", "2", "--allowed-tools", "Read"],
    )
    .await;
    assert_eq!(requests.len(), 2, "{out:?}");
    assert_eq!(out.exit.code, Some(0), "{out:?}");
}

/// The usage-error status `<U>` of the CAP-12 conventions (C001-IF-004 "Exit codes").
const U: i32 = 2;

/// Runs the binary against a fresh mock server; returns the output and the number of requests
/// the mock received.
async fn run_with(configure: impl FnOnce(CliRun) -> CliRun + Send + 'static) -> (CliOutput, usize) {
    let mock = MockApi::start().await.unwrap();
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        configure(CliRun::new(oxigent_binary()).base_url(&url)).run(WAIT)
    })
    .await
    .unwrap()
    .unwrap();
    (out, mock.requests().len())
}

async fn run_args(args: &[&str]) -> (CliOutput, usize) {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    run_with(move |r| r.args(args).stdin(StdinMode::Closed)).await
}

fn assert_usage_error(
    label: &str,
    out: &CliOutput,
    requests: usize,
    names: &[&str],
) -> Result<(), String> {
    let mut problems = Vec::new();
    if out.exit.code != Some(U) {
        problems.push(format!("exit {:?}, expected {U}", out.exit));
    }
    if requests != 0 {
        problems.push(format!("the mock received {requests} request(s)"));
    }
    for name in names {
        if !out.stderr.contains(name) {
            problems.push(format!("standard error does not name {name:?}"));
        }
    }
    if !out.stdout.is_empty() {
        problems.push("standard output is not empty".to_owned());
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(format!("{label}: {}\n{out:?}", problems.join("; ")))
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_args_ts_1254_an_unknown_mode_name_is_a_usage_error() {
    let (out, requests) = run_args(&["Say hello", "--permission-mode", "yolo"]).await;
    assert_usage_error("TS-1254", &out, requests, &["--permission-mode", "yolo"]).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_args_ts_1255_bypass_permissions_without_opt_in_is_refused() {
    let (out, requests) =
        run_args(&["Delete build", "--permission-mode", "bypassPermissions"]).await;
    assert_usage_error("TS-1255", &out, requests, &["--allow-bypass-permissions"]).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_args_ts_1262_invalid_max_turns_values_are_usage_errors() {
    let mut failed = Vec::new();
    for value in ["abc", "-1"] {
        let (out, requests) = run_args(&["Say hello", "--max-turns", value]).await;
        if let Err(e) = assert_usage_error(&format!("TS-1262 {value}"), &out, requests, &[]) {
            failed.push(e);
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_args_ts_1264_a_missing_directory_is_a_usage_error() {
    let mock = MockApi::start().await.unwrap();
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        let run = CliRun::new(oxigent_binary()).base_url(&url);
        let missing = run.home().join("does-not-exist");
        let out = run
            .arg("Say hello")
            .arg("--cwd")
            .arg(&missing)
            .stdin(StdinMode::Closed)
            .run(WAIT)
            .unwrap();
        (out, missing.display().to_string())
    })
    .await
    .unwrap();
    let (out, missing) = out;
    assert_usage_error("TS-1264", &out, mock.requests().len(), &[&missing]).unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_args_ts_1282_usage_errors_end_before_any_request() {
    let rows: [(&[&str], &str); 5] = [
        (&["Say hello", "--frobnicate"], "--frobnicate"),
        (&["Say hello", "--output-format", "xml"], "--output-format"),
        (&["Say hello", "--model"], "--model"),
        (
            &["Say hello", "--disallowed-tools", "Web*"],
            "--disallowed-tools",
        ),
        (
            &["Say hello", "--allowed-tools", "Bash(echo ))"],
            "--allowed-tools",
        ),
    ];
    let mut failed = Vec::new();
    for (args, flag) in rows {
        let (out, requests) = run_args(args).await;
        if let Err(e) = assert_usage_error(&format!("TS-1282 {args:?}"), &out, requests, &[flag]) {
            failed.push(e);
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_args_ts_1309_prompt_and_terminal_usage_errors() {
    struct Row {
        case: &'static str,
        args: &'static [&'static str],
        stdin: StdinMode,
        piped: Option<&'static str>,
        text: &'static str,
    }
    let rows = [
        Row {
            case: "An empty prompt argument",
            args: &[""],
            stdin: StdinMode::Closed,
            piped: None,
            text: "error: the prompt is empty",
        },
        Row {
            case: "A white-space-only prompt argument",
            args: &["  \t "],
            stdin: StdinMode::Closed,
            piped: None,
            text: "error: the prompt is empty",
        },
        Row {
            case: "The interactive flag without a terminal",
            args: &["Say hello", "-i"],
            stdin: StdinMode::Closed,
            piped: None,
            text: "error: --interactive needs a terminal on standard input",
        },
        Row {
            case: "No prompt and white space on a pipe",
            args: &[],
            stdin: StdinMode::Pipe,
            piped: Some(" \n\t\n"),
            text: "error: no prompt given and standard input holds no text",
        },
        Row {
            case: "No prompt and an empty pipe",
            args: &[],
            stdin: StdinMode::Pipe,
            piped: Some(""),
            text: "error: no prompt given and standard input holds no text",
        },
    ];
    let mut failed = Vec::new();
    for row in rows {
        let mock = MockApi::start().await.unwrap();
        let url = mock.base_url();
        let (args, stdin, piped) = (row.args, row.stdin, row.piped);
        let out = tokio::task::spawn_blocking(move || {
            let mut p = CliRun::new(oxigent_binary())
                .base_url(&url)
                .args(args)
                .stdin(stdin)
                .spawn()
                .unwrap();
            if let Some(text) = piped {
                p.write(text.as_bytes()).unwrap();
            }
            p.close_stdin().unwrap();
            p.wait(WAIT).unwrap()
        })
        .await
        .unwrap();
        if let Err(e) = assert_usage_error(row.case, &out, mock.requests().len(), &[row.text]) {
            failed.push(e);
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}
