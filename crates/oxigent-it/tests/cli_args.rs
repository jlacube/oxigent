//! Usage errors of the `oxigent` binary that end before any request (C001-T-078, C001-TC-079):
//! C001-TS-1254, C001-TS-1255, C001-TS-1262, C001-TS-1264, C001-TS-1282 and C001-TS-1309.
//!
//! The flag scenarios that need a real run are added to this file by C001-T-079 (C001-TS-1250,
//! C001-TS-1251, C001-TS-1256, C001-TS-1261), C001-T-081 and C001-T-087 (C001-TS-1252,
//! C001-TS-1253, C001-TS-1257, C001-TS-1258, C001-TS-1260, C001-TS-1263, C001-TS-1335).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::path::Path;
use std::time::Duration;

use oxigent_core::store::key::canonical_path;
use oxigent_it::cli::{CliOutput, CliRun, StdinMode, mock_api, oxigent_binary};
use oxigent_it::mock_api::{RecordedRequest, Response};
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
    let mock = mock_api().await.unwrap();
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
    let mock = mock_api().await.unwrap();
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
    let mock = mock_api().await.unwrap();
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
        let mock = mock_api().await.unwrap();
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

// C001-T-087 extension of C001-TC-079: the flag scenarios that need the unattended handler of
// C001-T-085, the standard-error sink and the exit-code mapping.

/// The failed-run status `<F>` of the CAP-12 conventions.
const F: i32 = 1;

/// The JSON result on standard output.
fn json_result(out: &CliOutput) -> serde_json::Value {
    let lines: Vec<&str> = out.stdout.lines().collect();
    assert_eq!(lines.len(), 1, "{out:?}");
    serde_json::from_str(lines[0]).unwrap()
}

/// The tool names of the denial list of a JSON result.
fn denials(result: &serde_json::Value) -> Vec<String> {
    result["permission_denials"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["tool_name"].as_str().unwrap().to_owned())
        .collect()
}

/// The tool result blocks of a request.
fn tool_results(request: &RecordedRequest) -> Vec<serde_json::Value> {
    request.body["messages"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|m| m["content"].as_array().cloned().unwrap_or_default())
        .filter(|c| c["type"] == "tool_result")
        .collect()
}

/// The prior-read rule of the Edit tool needs a Read of the file first, so a Read call of
/// "a.txt" comes before the Edit call of C001-TS-1253.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_args_ts_1253_mode_decides_whether_an_edit_runs_without_a_terminal() {
    let mut failed = Vec::new();
    // Rows revised at G2 065fd8e (SW-A-05): `dontAsk` replaces `plan`.
    for (mode, content) in [
        ("default", "old"),
        ("acceptEdits", "new"),
        ("dontAsk", "old"),
    ] {
        let (out, _) = flag_run(
            vec![
                tool_call("msg_1", "toolu_1", "Read", &json!({"file_path": "a.txt"})),
                tool_call(
                    "msg_2",
                    "toolu_2",
                    "Edit",
                    &json!({"file_path": "a.txt", "old_string": "old", "new_string": "new"}),
                ),
                text_response("msg_3", "Done."),
            ],
            |home| std::fs::write(home.join("repo").join("a.txt"), "old").unwrap(),
            &["Edit a.txt", "--permission-mode", mode],
        )
        .await;
        let seen = std::fs::read_to_string(out.home().join("repo").join("a.txt")).unwrap();
        if seen != content {
            failed.push(format!("{mode}: {seen:?}, expected {content:?}: {out:?}"));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_args_ts_1257_allowed_tools_flag_allows_a_call_without_a_terminal() {
    let (out, requests) = flag_run(
        vec![
            tool_call("msg_1", "toolu_1", "Bash", &json!({"command": "make"})),
            text_response("msg_2", "Built."),
        ],
        |_| {},
        &[
            "Build",
            "--allowed-tools",
            "Bash(make)",
            "--output-format",
            "json",
        ],
    )
    .await;
    assert_eq!(requests.len(), 2, "{out:?}");
    let results = tool_results(&requests[1]);
    assert_eq!(results.len(), 1, "{results:?}");
    let text = results[0]["content"].to_string();
    assert!(
        !text.contains("no terminal is available"),
        "the call ran: {text}"
    );
    assert!(denials(&json_result(&out)).is_empty(), "{out:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_args_ts_1335_an_allowed_tools_value_with_a_star_in_its_tool_name_is_ignored_with_one_warning()
 {
    let (out, requests) = flag_run(
        vec![
            tool_call(
                "msg_1",
                "toolu_1",
                "WebFetch",
                &json!({"url": "https://docs.example.test/page", "prompt": "Summarise"}),
            ),
            text_response("msg_2", "Could not fetch."),
        ],
        |_| {},
        &[
            "Fetch the page",
            "--allowed-tools",
            "Web*",
            "--output-format",
            "json",
        ],
    )
    .await;
    let warnings: Vec<&str> = out
        .stderr
        .lines()
        .filter(|l| l.starts_with("warning: "))
        .collect();
    assert_eq!(warnings.len(), 1, "{out:?}");
    assert!(warnings[0].contains("Web*"), "{out:?}");
    let results = tool_results(requests.last().unwrap());
    assert_eq!(results.len(), 1, "{results:?}");
    assert_eq!(results[0]["is_error"], true, "{results:?}");
    assert!(
        results[0]["content"]
            .to_string()
            .contains("no terminal is available for approval"),
        "{results:?}"
    );
    assert_eq!(denials(&json_result(&out)), ["WebFetch"]);
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert_ne!(out.exit.code, Some(U));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_args_ts_1252_a_model_the_api_does_not_know_fails_the_run() {
    let mock = mock_api().await.unwrap();
    mock.push(Response::error(
        404,
        "not_found_error",
        "model: no-such-model",
    ));
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        CliRun::new(oxigent_binary())
            .base_url(&url)
            .args(["Say hello", "--model", "no-such-model"])
            .stdin(StdinMode::Closed)
            .run(WAIT)
    })
    .await
    .unwrap()
    .unwrap();
    assert!(out.stderr.contains("model: no-such-model"), "{out:?}");
    assert_eq!(out.exit.code, Some(F), "{out:?}");
}

// `<F>` differs from `<U>`, and neither is 0 (CAP-12 acceptance preamble).
const _: () = assert!(F != U && F != 0 && U != 0);

/// C001-TS-1258 in the `pty` capture mode of C001-T-083: no prompt on the terminal, and the
/// denial in the `json` result read from the captured standard output.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_args_ts_1258_disallowed_tools_flag_denies_a_call_without_prompting() {
    let mock = mock_api().await.unwrap();
    mock.push(Response::sse(&tool_call(
        "msg_1",
        "toolu_1",
        "Read",
        &json!({"file_path": "notes.txt"}),
    )));
    mock.push(Response::sse(&text_response("msg_2", "No access.")));
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary());
        std::fs::write(cli.home().join("repo").join("notes.txt"), "x").unwrap();
        cli.pty_capture(env!("CARGO_BIN_EXE_cli-capture"))
            .base_url(&url)
            .args([
                "Read notes.txt",
                "--disallowed-tools",
                "Read",
                "--output-format",
                "json",
            ])
            .terminal_size(50, 200)
            .spawn()
            .unwrap()
            .wait(WAIT)
            .unwrap()
    })
    .await
    .unwrap();
    assert!(!out.terminal.contains("Allow?"), "{:?}", out.terminal);
    assert!(!out.terminal.contains("Tool: Read"), "{:?}", out.terminal);
    let results = tool_results(mock.requests().last().unwrap());
    assert_eq!(results[0]["is_error"], true, "{results:?}");
    assert_eq!(denials(&json_result(&out)), ["Read"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_args_ts_1260_limit_reached_while_the_model_keeps_calling_tools() {
    let call = |n: usize| {
        tool_call(
            &format!("msg_{n}"),
            &format!("toolu_{n}"),
            "Read",
            &json!({"file_path": "notes.txt"}),
        )
    };
    let (out, requests) = flag_run(
        (1..=4).map(call).collect(),
        |home| std::fs::write(home.join("repo").join("notes.txt"), "x").unwrap(),
        &[
            "Loop",
            "--max-turns",
            "2",
            "--allowed-tools",
            "Read",
            "--output-format",
            "json",
        ],
    )
    .await;
    assert_eq!(requests.len(), 2, "{out:?}");
    assert_eq!(json_result(&out)["subtype"], "error_max_turns", "{out:?}");
    assert_eq!(out.exit.code, Some(F), "{out:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_args_ts_1263_flag_directory_decides_prompt_project_context_and_settings() {
    let mock = mock_api().await.unwrap();
    mock.push(Response::sse(&tool_call(
        "msg_1",
        "toolu_1",
        "Bash",
        &json!({"command": "touch hi.txt"}),
    )));
    mock.push(Response::sse(&text_response("msg_2", "Done.")));
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        let cli = CliRun::new(oxigent_binary());
        let home = cli.home().to_path_buf();
        let (work, elsewhere) = (home.join("work"), home.join("elsewhere"));
        let local = work.join(".claude").join("settings.local.json");
        std::fs::create_dir_all(local.parent().unwrap()).unwrap();
        std::fs::create_dir_all(&elsewhere).unwrap();
        std::fs::create_dir_all(home.join(".oxigent")).unwrap();
        std::fs::write(work.join("CLAUDE.md"), "WORK-RULE").unwrap();
        std::fs::write(
            &local,
            json!({"permissions": {"allow": ["Bash(touch hi.txt)"]}}).to_string(),
        )
        .unwrap();
        let entry =
            json!({"path": canonical_path(&work).unwrap(), "trusted_at": "2026-12-06T00:00:00Z"});
        std::fs::write(
            home.join(".oxigent").join("trust.json"),
            json!({"version": 1, "entries": [entry]}).to_string(),
        )
        .unwrap();
        cli.base_url(&url)
            .current_dir(elsewhere)
            .args(["Make hi.txt", "--output-format", "json", "--cwd"])
            .arg(&work)
            .stdin(StdinMode::Closed)
            .run(WAIT)
    })
    .await
    .unwrap()
    .unwrap();
    let requests = mock.requests();
    let work = out.home().join("work");
    // Revised at G2 065fd8e (SW-A-01): the environment block names the canonical path, which
    // `<home>` already is (C001-T-137).
    let system = requests[0].body["system"].to_string();
    let canonical = canonical_path(&work).unwrap();
    assert_eq!(work.to_str().unwrap(), canonical);
    assert!(
        system.contains(json!(canonical).to_string().trim_matches('"')),
        "{system}"
    );
    assert!(
        requests[0].body.to_string().contains("WORK-RULE"),
        "{requests:?}"
    );
    assert!(denials(&json_result(&out)).is_empty(), "{out:?}");
    assert!(work.join("hi.txt").exists(), "{out:?}");
}
