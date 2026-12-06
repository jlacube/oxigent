//! Piped standard input as the prompt (C001-T-080; C001-REQ-1236 to C001-REQ-1238):
//! C001-TS-1283 to C001-TS-1288 against the `oxigent` binary and the mock Messages API server.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::time::Duration;

use oxigent_it::cli::{CliOutput, CliRun, StdinMode, oxigent_binary};
use oxigent_it::mock_api::{MockApi, RecordedRequest, Response};
use serde_json::Value;
use support::text_response;

const WAIT: Duration = Duration::from_secs(120);
const LIMIT: usize = 10_485_760;

/// What the test writes to the binary's standard input.
#[derive(Clone)]
enum Input {
    /// These bytes, then the end of input.
    Bytes(Vec<u8>),
    /// The byte `a` without end, until the binary stops reading.
    Endless,
}

async fn piped(args: &[&str], input: Input) -> (CliOutput, Vec<RecordedRequest>) {
    let mock = MockApi::start().await.unwrap();
    mock.push(Response::sse(&text_response("msg_1", "Summary.")));
    let url = mock.base_url();
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let out = tokio::task::spawn_blocking(move || {
        let mut p = CliRun::new(oxigent_binary())
            .base_url(&url)
            .args(args)
            .stdin(StdinMode::Pipe)
            .spawn()
            .unwrap();
        match input {
            Input::Bytes(bytes) => {
                // A write error means the binary stopped reading; its output tells why.
                let _ = p.write(&bytes);
            }
            Input::Endless => {
                let chunk = vec![b'a'; 64 * 1024];
                let mut written = 0usize;
                while p.write(&chunk).is_ok() {
                    written += chunk.len();
                    assert!(
                        written < 64 * LIMIT,
                        "the binary kept reading past the limit"
                    );
                }
            }
        }
        let _ = p.close_stdin();
        p.wait(WAIT).unwrap()
    })
    .await
    .unwrap();
    (out, mock.requests())
}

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

/// The ERR-CLI-004 text of errors.md §4 (input above 10 485 760 bytes).
const TOO_LARGE: &str = "error: standard input exceeds 10 MiB\n";

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_piped_ts_1283_piped_text_is_the_prompt() {
    let (out, requests) = piped(&[], Input::Bytes(b"Summarise this paragraph.".to_vec())).await;
    assert_eq!(requests.len(), 1, "{out:?}");
    assert_eq!(last_user_text(&requests[0]), "Summarise this paragraph.");
    assert_eq!(out.exit.code, Some(0), "{out:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_piped_ts_1284_piped_input_of_exactly_the_limit_is_accepted() {
    let text = "x".repeat(LIMIT);
    let (out, requests) = piped(&[], Input::Bytes(text.clone().into_bytes())).await;
    assert_eq!(requests.len(), 1, "{:?} / {}", out.exit, out.stderr);
    assert_eq!(last_user_text(&requests[0]).len(), LIMIT);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_piped_ts_1285_piped_text_a_blank_line_then_the_prompt() {
    let (out, requests) = piped(
        &["Review this change"],
        Input::Bytes(b"diff --git a/x b/x".to_vec()),
    )
    .await;
    assert_eq!(
        last_user_text(&requests[0]),
        "diff --git a/x b/x\n\nReview this change",
        "{out:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_piped_ts_1286_empty_piped_input_leaves_the_prompt_argument_alone() {
    let (out, requests) = piped(&["Review this change"], Input::Bytes(Vec::new())).await;
    assert_eq!(
        last_user_text(&requests[0]),
        "Review this change",
        "{out:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_piped_ts_1287_one_byte_over_the_limit() {
    let (out, requests) = piped(&[], Input::Bytes(vec![b'x'; LIMIT + 1])).await;
    assert_eq!(out.stderr, TOO_LARGE, "{:?}", out.exit);
    assert_ne!(out.exit.code, Some(0));
    assert!(requests.is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cli_piped_ts_1288_an_endless_input_stream_ends_with_the_same_error() {
    let (out, requests) = piped(&["Review this change"], Input::Endless).await;
    assert_ne!(out.exit.code, Some(0), "{:?}", out.exit);
    assert_eq!(out.stderr, TOO_LARGE);
    assert!(requests.is_empty());
}
