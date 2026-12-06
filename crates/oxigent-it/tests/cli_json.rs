//! C001-TC-083 (C001-T-081): the `json` and JSON-lines output formats of the `oxigent` binary.
//! Every record of every run is validated against C001-IF-005 or C001-IF-006 (C001-NFR-011).
//!
//! Later tasks extend this file (D-043): C001-T-084 adds C001-TS-1216 (line-based conversation),
//! C001-T-085 adds C001-TS-1224 (permission prompt), and C001-T-087 adds the standard-error steps
//! of C001-TS-1215 and C001-TS-1223 (error report and warning sink), whose standard-output steps
//! run here.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::path::Path;
use std::time::Duration;

use oxigent_it::cli::{CliOutput, CliRun, StdinMode, mock_api, oxigent_binary};
use oxigent_it::mock_api::{RecordedRequest, Response};
use oxigent_it::schema::Schemas;
use serde_json::{Value, json};
use support::{text_reply, text_response, tool_call, tool_calls};

const WAIT: Duration = Duration::from_secs(90);

/// The failed-run status `<F>` of the CAP-12 conventions.
const F: i32 = 1;

async fn run(
    responses: Vec<Response>,
    setup: impl FnOnce(&Path) + Send + 'static,
    args: &[&str],
) -> (CliOutput, Vec<RecordedRequest>) {
    let mock = mock_api().await.unwrap();
    for r in responses {
        mock.push(r);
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

fn sse(text: &str) -> Response {
    Response::sse(text)
}

fn no_setup(_: &Path) {}

/// Every line of standard output parsed as one JSON object and validated against `schema`.
fn records(out: &CliOutput, schema: &str) -> Vec<Value> {
    let schemas = Schemas::published().unwrap();
    assert!(
        out.stdout.ends_with('\n') || out.stdout.is_empty(),
        "{out:?}"
    );
    out.stdout
        .lines()
        .map(|line| {
            let value: Value = serde_json::from_str(line)
                .unwrap_or_else(|e| panic!("not one JSON object ({e}): {line}\n{out:?}"));
            assert!(value.is_object(), "{line}");
            schemas
                .validate(schema, &value)
                .unwrap_or_else(|v| panic!("{schema}: {v:?}\n{line}"));
            value
        })
        .collect()
}

const RESULT: &str = "cli-json-result.schema.json";
const RECORD: &str = "cli-jsonl-record.schema.json";

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_json_ts_1214_one_shot_run_writes_exactly_one_result_object() {
    let (out, _) = run(
        vec![sse(&text_response("msg_1", "Hello."))],
        no_setup,
        &["Say hello", "--output-format", "json"],
    )
    .await;
    let all = records(&out, RESULT);
    assert_eq!(all.len(), 1, "{out:?}");
    let r = &all[0];
    assert_eq!(r["subtype"], "success");
    assert_eq!(r["is_error"], false);
    assert_eq!(r["terminal_reason"], "completed");
    assert_eq!(r["result"], "Hello.");
    assert!(r["session_id"].is_string());
    assert_eq!(r["usage"]["input_tokens"], 10, "{r}");
    assert_eq!(r["usage"]["output_tokens"], 5, "{r}");
    assert!(
        r["model_usage"].is_object() && r["total_cost_usd"].is_number(),
        "{r}"
    );
    assert_eq!(out.exit.code, Some(0));
}

/// C001-TS-1215, its standard-error step from C001-T-087 (D-043).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_json_ts_1215_an_api_failure_result_is_written_as_one_object() {
    let (out, _) = run(
        vec![Response::error(
            400,
            "invalid_request_error",
            "max_tokens too large",
        )],
        no_setup,
        &["Say hello", "--output-format", "json"],
    )
    .await;
    let all = records(&out, RESULT);
    assert_eq!(all.len(), 1, "{out:?}");
    let r = &all[0];
    assert_eq!(r["subtype"], "success");
    assert_eq!(r["is_error"], true);
    assert_eq!(r["terminal_reason"], "api_error");
    // Revised at G2 065fd8e (SW-A-10): the result text holds the mock's error message.
    assert!(
        r["result"]
            .as_str()
            .is_some_and(|t| t.contains("max_tokens too large")),
        "{r}"
    );
    // C001-T-087 (D-043): the report of that result on standard error.
    assert!(out.stderr.contains("error: api_error\n  "), "{out:?}");
    assert!(out.stderr.contains("max_tokens too large"), "{out:?}");
    assert_eq!(out.exit.code, Some(F), "{out:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_json_ts_1217_result_text_with_newlines_and_quotes_stays_on_one_line() {
    let text = "say \"hi\"\nand bye";
    let (out, _) = run(
        vec![sse(&text_response("msg_1", text))],
        no_setup,
        &["Quote me", "--output-format", "json"],
    )
    .await;
    assert_eq!(out.stdout.lines().count(), 1, "{out:?}");
    assert_eq!(records(&out, RESULT)[0]["result"], text);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_json_ts_1218_messages_of_a_run_with_a_tool_call() {
    let (out, _) = run(
        vec![
            sse(&tool_call(
                "msg_1",
                "toolu_1",
                "Read",
                &json!({"file_path": "notes.txt"}),
            )),
            sse(&text_response("msg_2", "Done.")),
        ],
        |home| std::fs::write(home.join("repo").join("notes.txt"), "buy milk").unwrap(),
        &[
            "Read notes.txt",
            "--output-format",
            "jsonl",
            "--allowed-tools",
            "Read",
        ],
    )
    .await;
    let all = records(&out, RECORD);
    let kinds: Vec<String> = all
        .iter()
        .map(|m| match m["type"].as_str().unwrap() {
            "system" => format!("system:{}", m["subtype"].as_str().unwrap_or("")),
            other => other.to_owned(),
        })
        .collect();
    // In order: init, the assistant message with the Read call, the user message with the tool
    // result, the assistant message "Done.", the result. Other system messages may sit between.
    let wanted = ["system:init", "assistant", "user", "assistant", "result"];
    let mut at = 0;
    for kind in &kinds {
        if at < wanted.len() && kind == wanted[at] {
            at += 1;
        }
    }
    assert_eq!(at, wanted.len(), "{kinds:?}");
    let text = out.stdout.as_str();
    assert!(text.contains("\"toolu_1\"") && text.contains("buy milk") && text.contains("Done."));
    assert_eq!(kinds.last().map(String::as_str), Some("result"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_json_ts_1219_compaction_messages_appear_in_the_stream() {
    // claude-haiku-4-5 is listed with a 200 000-token window (threshold 167 000).
    let call = tool_calls(
        "msg_1",
        &[("toolu_1", "Read", json!({"file_path": "a.txt"}))],
        "tool_use",
    );
    assert!(call.contains("\"input_tokens\":10"));
    let call = call.replacen("\"input_tokens\":10", "\"input_tokens\":169999", 1);
    let (out, _) = run(
        vec![
            sse(&call),
            sse(&text_response("msg_s", "summary of the work")),
            sse(&text_response("msg_2", "Done.")),
        ],
        |home| std::fs::write(home.join("repo").join("a.txt"), "a\n").unwrap(),
        &[
            "Long task",
            "--output-format",
            "jsonl",
            "--allowed-tools",
            "Read",
            "--model",
            "claude-haiku-4-5",
        ],
    )
    .await;
    let all = records(&out, RECORD);
    let position = |pred: &dyn Fn(&Value) -> bool| all.iter().position(pred);
    let compacting = position(&|m| m["subtype"] == "status" && m["status"] == "compacting");
    let cleared = position(&|m| {
        m["subtype"] == "status" && (m["status"].is_null() || m.get("status").is_none())
    });
    let boundary = position(&|m| {
        m["subtype"] == "compact_boundary" && m["compact_metadata"]["trigger"] == "auto"
    });
    let result = position(&|m| m["type"] == "result");
    match (compacting, cleared, boundary, result) {
        (Some(a), Some(b), Some(c), Some(d)) if a < b && b < c && c < d => {}
        other => panic!("{other:?}\n{}", out.stdout),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_json_ts_1220_a_permission_denial_appears_in_the_stream() {
    let (out, _) = run(
        vec![
            sse(&tool_call(
                "msg_1",
                "toolu_1",
                "Bash",
                &json!({"command": "touch x"}),
            )),
            sse(&text_response("msg_2", "Could not.")),
        ],
        no_setup,
        &["Create x", "--output-format", "jsonl"],
    )
    .await;
    let all = records(&out, RECORD);
    assert!(
        all.iter().any(|m| m["type"] == "system"
            && m["subtype"] == "permission_denied"
            && m.to_string().contains("\"Bash\"")),
        "{}",
        out.stdout
    );
    let result = all.iter().find(|m| m["type"] == "result").unwrap();
    assert_eq!(
        result["permission_denials"].as_array().unwrap().len(),
        1,
        "{result}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_json_ts_1221_a_tool_result_of_1_mib_with_newlines_is_one_line() {
    let (out, _) = run(
        vec![
            sse(&tool_call(
                "msg_1",
                "toolu_1",
                "Read",
                &json!({"file_path": "big.txt"}),
            )),
            sse(&text_response("msg_2", "Read.")),
        ],
        |home| {
            // 20 000 lines of 52 bytes plus 8 576 bytes: 1 048 576 bytes.
            let mut text = "x".repeat(51).add_line().repeat(20_000);
            text.push_str(&"y".repeat(1_048_576 - text.len()));
            assert_eq!(text.len(), 1_048_576);
            std::fs::write(home.join("repo").join("big.txt"), text).unwrap();
        },
        &[
            "Read big.txt",
            "--output-format",
            "jsonl",
            "--allowed-tools",
            "Read",
        ],
    )
    .await;
    let all = records(&out, RECORD);
    // One line per message: init, assistant (call), user (result), assistant, result, and any
    // other system messages; each parsed as one object above.
    assert_eq!(out.stdout.lines().count(), all.len());
    assert!(all.len() >= 5, "{}", all.len());
    assert!(all.iter().any(|m| m["type"] == "user"));
}

trait AddLine {
    fn add_line(self) -> String;
}

impl AddLine for String {
    fn add_line(mut self) -> String {
        self.push('\n');
        self
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_json_ts_1222_model_text_that_looks_like_a_record_cannot_forge_one() {
    let forged = "ok\n{\"type\":\"result\",\"is_error\":false}";
    let (out, _) = run(
        vec![sse(&text_response("msg_1", forged))],
        no_setup,
        &["Say ok", "--output-format", "jsonl"],
    )
    .await;
    let all = records(&out, RECORD);
    assert_eq!(
        all.iter().filter(|m| m["type"] == "result").count(),
        1,
        "{}",
        out.stdout
    );
    for line in out.stdout.lines() {
        assert!(
            !line.starts_with("{\"type\":\"result\",\"is_error\":false}"),
            "{line}"
        );
    }
    let assistant = all.iter().find(|m| m["type"] == "assistant").unwrap();
    assert!(
        assistant
            .to_string()
            .contains("{\\\"type\\\":\\\"result\\\"")
    );
}

/// C001-TS-1223: standard output holds JSON only; the standard-error step from C001-T-087 (D-043).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_json_ts_1223_warnings_and_errors_stay_off_standard_output() {
    for (format, schema) in [("json", RESULT), ("jsonl", RECORD)] {
        let (out, _) = run(
            vec![Response::error(
                400,
                "invalid_request_error",
                "max_tokens too large",
            )],
            |home| {
                let file = home.join(".oxigent").join("settings.json");
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                std::fs::write(file, "{ not json").unwrap();
            },
            &["Say hello", "--output-format", format],
        )
        .await;
        let all = records(&out, schema);
        assert!(!all.is_empty(), "{format}: {out:?}");
        // C001-T-087 (D-043): the settings warning and the error text on standard error.
        let warning = out.stderr.lines().any(|l| {
            l.starts_with("warning: ")
                && l.contains("settings.json")
                && l.contains("not valid JSON")
        });
        assert!(warning, "{format}: {out:?}");
        assert!(
            out.stderr.contains("max_tokens too large"),
            "{format}: {out:?}"
        );
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_json_ts_1225_a_usage_error_writes_nothing_to_standard_output() {
    let (out, requests) = run(
        vec![],
        no_setup,
        &["Say hello", "--output-format", "json", "--frobnicate"],
    )
    .await;
    assert!(out.stdout.is_empty(), "{out:?}");
    assert_eq!(out.exit.code, Some(2));
    assert!(requests.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_json_ts_1293_an_error_subtype_is_written_with_its_errors_list() {
    let (out, _) = run(
        vec![sse(&text_reply(
            "msg_1",
            "partial",
            "claude-opus-5-5",
            "future_reason",
        ))],
        no_setup,
        &["Say hello", "--output-format", "json"],
    )
    .await;
    let all = records(&out, RESULT);
    assert_eq!(all.len(), 1, "{out:?}");
    let r = &all[0];
    assert_eq!(r["subtype"], "error_during_execution");
    assert_eq!(r["is_error"], true);
    assert!(r["errors"].to_string().contains("future_reason"), "{r}");
    assert!(r.get("result").is_none_or(Value::is_null), "{r}");
    assert!(r.get("terminal_reason").is_none_or(Value::is_null), "{r}");
}

/// C001-TS-1216 (C001-T-084 extension of C001-TC-083, D-043): a line-based conversation with a
/// terminal in the `pty` capture mode of C001-T-083, standard output captured apart.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_json_ts_1216_each_turn_of_a_conversation_writes_one_object_with_the_same_session_id() {
    let mock = mock_api().await.unwrap();
    mock.push(sse(&text_response("msg_1", "One")));
    mock.push(sse(&text_response("msg_2", "Two")));
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        let mut process = CliRun::new(oxigent_binary())
            .pty_capture(env!("CARGO_BIN_EXE_cli-capture"))
            .base_url(&url)
            .args(["--output-format", "json"])
            .terminal_size(50, 200)
            .spawn()
            .unwrap();
        process.type_line("First").unwrap();
        process.wait_for_stdout("\"One\"", WAIT).unwrap();
        process.type_line("Second").unwrap();
        process.wait_for_stdout("\"Two\"", WAIT).unwrap();
        process.close_stdin().unwrap();
        process.wait(WAIT).unwrap()
    })
    .await
    .unwrap();
    let all = records(&out, RESULT);
    assert_eq!(all.len(), 2, "exactly 2 lines: {out:?}");
    assert_eq!(all[0]["session_id"], all[1]["session_id"], "{all:?}");
    assert!(all[0]["session_id"].is_string(), "{all:?}");
    assert_eq!(all[0]["result"], "One");
    assert_eq!(all[1]["result"], "Two");
    assert_eq!(out.exit.code, Some(0), "{out:?}");
}

/// C001-TS-1224 (C001-T-085 extension of C001-TC-083, D-043): the permission prompt of a run
/// with a terminal in the `pty` capture mode of C001-T-083, answered with deny.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_json_ts_1224_the_permission_prompt_goes_to_standard_error_in_a_json_format() {
    let mock = mock_api().await.unwrap();
    mock.push(sse(&tool_call(
        "msg_1",
        "toolu_1",
        "Bash",
        &json!({"command": "touch x"}),
    )));
    mock.push(sse(&text_response("msg_2", "Understood.")));
    let url = mock.base_url();
    let out = tokio::task::spawn_blocking(move || {
        let mut process = CliRun::new(oxigent_binary())
            .pty_capture(env!("CARGO_BIN_EXE_cli-capture"))
            .base_url(&url)
            .args(["Create x", "--output-format", "json"])
            .terminal_size(50, 200)
            .spawn()
            .unwrap();
        process
            .wait_for_stderr("Allow? [y] once, [n] deny", WAIT)
            .unwrap();
        process.type_line("n").unwrap();
        process.wait(WAIT).unwrap()
    })
    .await
    .unwrap();
    assert_eq!(out.exit.code, Some(0), "{out:?}");
    assert!(out.terminal.contains("Tool: Bash"), "{:?}", out.terminal);
    assert!(out.terminal.contains("touch x"), "{:?}", out.terminal);
    assert!(!out.stdout.contains("Allow?"), "{out:?}");
    let all = records(&out, RESULT);
    assert_eq!(all.len(), 1, "exactly one line: {out:?}");
    assert_eq!(all[0]["result"], "Understood.");
}

/// The interrupted-turn run of C001-NFR-011 (C001-T-088 extension of C001-TC-083, D-043): a
/// one-shot run in the JSON-lines format interrupted with Ctrl+C while the model response
/// streams (the setup of C001-TS-1290), in the `pty` capture mode of C001-T-083; on Windows the
/// Ctrl+C preflight of C001-T-077 runs first.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_json_nfr_011_an_interrupted_turn_writes_valid_records() {
    let mock = std::sync::Arc::new(mock_api().await.unwrap());
    mock.push(
        sse(&text_response("msg_1", &"a".repeat(2000)))
            .event_delay(std::time::Duration::from_millis(500)),
    );
    let url = mock.base_url();
    let shared = std::sync::Arc::clone(&mock);
    let out = tokio::task::spawn_blocking(move || {
        let probe = Path::new(env!("CARGO_BIN_EXE_cli-probe"));
        if let Err(message) = oxigent_it::cli::signals::ctrl_c_preflight(probe) {
            panic!("{message}");
        }
        let mut process = CliRun::new(oxigent_binary())
            .pty_capture(env!("CARGO_BIN_EXE_cli-capture"))
            .base_url(&url)
            .args(["Write a long text", "--output-format", "jsonl"])
            .terminal_size(50, 200)
            .spawn()
            .unwrap();
        let start = std::time::Instant::now();
        while shared.requests().is_empty() {
            assert!(start.elapsed() < WAIT, "no request");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        std::thread::sleep(std::time::Duration::from_millis(700));
        process.interrupt().unwrap();
        process.wait(WAIT).unwrap()
    })
    .await
    .unwrap();
    let all = records(&out, RECORD);
    let last = all.last().expect("records");
    assert_eq!(last["type"], "result", "{last}");
    assert_eq!(last["terminal_reason"], "aborted_streaming", "{last}");
    assert_eq!(out.exit.code, Some(130), "{out:?}");
}
