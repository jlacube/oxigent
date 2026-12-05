//! C001-TC-077 (C001-T-076): the failure bounds of compaction through the session with the mocked
//! model client: a rejected request compacted once and sent again (C001-REQ-1011), the
//! `model_context_window_exceeded` stop (C001-REQ-1012), the turn ended as `prompt_too_long`
//! (C001-REQ-1013), the refill breaker (C001-REQ-1014) and a failed summary request
//! (C001-REQ-1015). `test-model-200k` is not in the capability table: threshold 167 000.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod common;

use std::sync::Arc;

use common::*;
use futures_util::StreamExt;
use oxigent_core::context::compact;
use oxigent_core::session::{MessageStream, SessionHandle, SessionSpec, start_client, start_query};
use oxigent_model::mock::{MockModelClient, Turn};
use oxigent_model::seam::ModelFailure;
use oxigent_protocol::{Message, ResultMessage, ResultSubtype, SystemMessage, TerminalReason};
use serde_json::{Value, json};

const MODEL: &str = "test-model-200k";
const TOO_LONG: &str = "prompt is too long: 210000 tokens > 200000 maximum";
const HISTORY: [&str; 6] = ["H1", "H2", "H3", "H4", "H5", "H6"];

fn sized(id: &str, blocks: &[Value], stop: &str, size: u64) -> Turn {
    response_full(
        MODEL,
        id,
        blocks,
        stop,
        json!({"input_tokens": size - 1, "output_tokens": 0}),
        json!({"output_tokens": 1}),
    )
}

fn small(id: &str, blocks: &[Value], stop: &str) -> Turn {
    sized(id, blocks, stop, 100)
}

fn summary() -> Turn {
    small("msg_sum", &[text("SUMMARY-ALPHA")], "end_turn")
}

fn tool_use(id: &str, size: u64) -> Turn {
    sized(id, &[echo_call(id, json!({"text": "x"}))], "tool_use", size)
}

fn rejected(status: u16, error_type: &str, message: &str) -> Turn {
    Turn::failure(ModelFailure::Status {
        status,
        retry_after: None,
        error_type: Some(error_type.to_owned()),
        message: message.to_owned(),
    })
}

fn too_long() -> Turn {
    rejected(400, "invalid_request_error", TOO_LONG)
}

fn spec() -> SessionSpec {
    let mut spec = spec_with(&[Echo::new("echo")]);
    spec.init.model = MODEL.into();
    spec
}

fn is_summary(body: &Value) -> bool {
    body["messages"]
        .as_array()
        .and_then(|m| m.last())
        .and_then(|m| m["content"].as_array())
        .and_then(|c| c.last())
        .is_some_and(|b| b["text"] == compact::prompt_text())
}

fn bodies(mock: &MockModelClient) -> Vec<Value> {
    mock.requests().into_iter().map(|r| r.body).collect()
}

fn summaries(bodies: &[Value]) -> usize {
    bodies.iter().filter(|b| is_summary(b)).count()
}

fn holds(body: &Value, needle: &str) -> bool {
    body["messages"].to_string().contains(needle)
}

fn boundaries(messages: &[Message]) -> usize {
    messages
        .iter()
        .filter(|m| matches!(m, Message::System(SystemMessage::CompactBoundary(_))))
        .count()
}

/// A `Client` session whose history holds H1 to H6 (prompts H1, H3, H5; answers H2, H4, H6).
async fn with_history(
    spec: SessionSpec,
    mock: &Arc<MockModelClient>,
) -> (SessionHandle, MessageStream) {
    for answer in ["H2", "H4", "H6"] {
        mock.push(small(&format!("msg_{answer}"), &[text(answer)], "end_turn"));
    }
    let client: Arc<dyn oxigent_model::seam::ModelClient> = mock.clone();
    let (handle, mut stream) = start_client(spec, client);
    for prompt in ["H1", "H3", "H5"] {
        handle.send(prompt.to_owned()).await.unwrap();
        until_result(&mut stream).await;
    }
    (handle, stream)
}

async fn until_result(stream: &mut MessageStream) -> Vec<Message> {
    let mut seen = Vec::new();
    while let Some(message) = stream.next().await {
        let done = matches!(message, Message::Result(_));
        seen.push(message);
        if done {
            return seen;
        }
    }
    panic!("the stream ended before a result");
}

fn last_result(messages: &[Message]) -> &ResultMessage {
    result_of(messages)
}

#[tokio::test]
async fn ts_1036_a_rejected_request_is_compacted_and_sent_again() {
    let mock = Arc::new(MockModelClient::new());
    let (handle, mut stream) = with_history(spec(), &mock).await;
    mock.push(too_long());
    mock.push(summary());
    mock.push(small("msg_d", &[text("Done.")], "end_turn"));
    handle.send("go".to_owned()).await.unwrap();
    let messages = until_result(&mut stream).await;
    let all = bodies(&mock);
    // Request 3 was rejected; then one summary request, then the retry.
    assert_eq!(all.len(), 6);
    assert!(is_summary(&all[4]));
    assert!(holds(&all[5], "SUMMARY-ALPHA"));
    for h in HISTORY {
        assert!(!holds(&all[5], h), "{h}");
    }
    let result = last_result(&messages);
    assert_eq!(result.subtype, ResultSubtype::Success);
    assert_eq!(result.result.as_deref(), Some("Done."));
    drop(handle);
}

#[tokio::test]
async fn ts_1037_two_different_requests_of_one_turn_are_each_compacted_once() {
    let mock = Arc::new(MockModelClient::new());
    let (handle, mut stream) = with_history(spec(), &mock).await;
    mock.push(too_long());
    mock.push(summary());
    mock.push(tool_use("t1", 100));
    mock.push(too_long());
    mock.push(small("msg_sum2", &[text("SUMMARY-BETA")], "end_turn"));
    mock.push(small("msg_d", &[text("Done.")], "end_turn"));
    handle.send("go".to_owned()).await.unwrap();
    let messages = until_result(&mut stream).await;
    let turn: Vec<Value> = bodies(&mock).split_off(3);
    assert_eq!(summaries(&turn), 2);
    assert_eq!(last_result(&messages).subtype, ResultSubtype::Success);
    drop(handle);
}

#[tokio::test]
async fn ts_1038_compaction_follows_a_model_context_window_exceeded_stop() {
    let mock = Arc::new(MockModelClient::new());
    let (handle, mut stream) = with_history(spec(), &mock).await;
    mock.push(sized(
        "msg_w",
        &[text("cut")],
        "model_context_window_exceeded",
        150_000,
    ));
    mock.push(summary());
    mock.push(small("msg_d", &[text("Done.")], "end_turn"));
    handle.send("go".to_owned()).await.unwrap();
    until_result(&mut stream).await;
    let all = bodies(&mock);
    assert!(
        is_summary(&all[4]),
        "the summary request before the next request"
    );
    assert!(holds(&all[5], "SUMMARY-ALPHA"));
    for h in HISTORY {
        assert!(!holds(&all[5], h), "{h}");
    }
    drop(handle);
}

fn assert_prompt_too_long(result: &ResultMessage) {
    assert_eq!(result.subtype, ResultSubtype::ErrorDuringExecution);
    assert!(result.is_error);
    assert_eq!(result.terminal_reason, Some(TerminalReason::PromptTooLong));
    assert!(
        result
            .errors
            .iter()
            .any(|e| e.contains("prompt is too long")),
        "{:?}",
        result.errors
    );
}

#[tokio::test]
async fn ts_1039_a_second_rejection_after_a_compaction_ends_the_turn() {
    let mock = Arc::new(MockModelClient::new());
    let (handle, mut stream) = with_history(spec(), &mock).await;
    mock.push(too_long());
    mock.push(summary());
    mock.push(too_long());
    handle.send("go".to_owned()).await.unwrap();
    let messages = until_result(&mut stream).await;
    assert_prompt_too_long(last_result(&messages));
    assert_eq!(summaries(&bodies(&mock)), 1);
    drop(handle);
}

#[tokio::test]
async fn ts_1040_a_summary_request_that_is_itself_too_long_ends_the_turn() {
    let mock = Arc::new(MockModelClient::new());
    mock.push(tool_use("t1", 170_000));
    mock.push(too_long());
    let client: Arc<dyn oxigent_model::seam::ModelClient> = mock.clone();
    let messages = collect(start_query(spec(), client, prompt("go"))).await;
    assert_prompt_too_long(last_result(&messages));
    assert_eq!(summaries(&bodies(&mock)), 1);
    assert_eq!(boundaries(&messages), 0);
}

#[tokio::test]
async fn ts_1041_a_single_oversized_first_prompt_is_not_compacted() {
    let mock = Arc::new(MockModelClient::new());
    mock.push(too_long());
    let client: Arc<dyn oxigent_model::seam::ModelClient> = mock.clone();
    let messages = collect(start_query(spec(), client, prompt(&"x".repeat(900_000)))).await;
    assert_eq!(summaries(&bodies(&mock)), 0);
    let result = last_result(&messages);
    assert_prompt_too_long(result);
    assert_ne!(result.terminal_reason, Some(TerminalReason::ApiError));
}

/// A turn whose responses after compactions have the context sizes `after`; the first response
/// reaches the threshold. Returns the turn's messages and request bodies.
async fn refilling(after: &[(u64, &str)]) -> (Vec<Message>, Vec<Value>) {
    let mock = Arc::new(MockModelClient::new());
    mock.push(tool_use("t0", 170_000));
    for (i, (size, stop)) in after.iter().enumerate() {
        mock.push(summary());
        if *stop == "tool_use" {
            mock.push(tool_use(&format!("t{}", i + 1), *size));
        } else {
            mock.push(sized("msg_end", &[text("Done.")], stop, *size));
        }
    }
    let client: Arc<dyn oxigent_model::seam::ModelClient> = mock.clone();
    let messages = collect(start_query(spec(), client, prompt("go"))).await;
    (messages, bodies(&mock))
}

#[tokio::test]
async fn ts_1042_a_tool_output_that_refills_the_window_stops_after_3_compactions() {
    let (messages, all) = refilling(&[
        (180_000, "tool_use"),
        (180_000, "tool_use"),
        (180_000, "tool_use"),
    ])
    .await;
    let result = last_result(&messages);
    assert_eq!(result.subtype, ResultSubtype::ErrorDuringExecution);
    assert!(result.is_error);
    assert_eq!(
        result.terminal_reason,
        Some(TerminalReason::RapidRefillBreaker)
    );
    assert!(
        result.errors.iter().any(|e| e.contains("window refilled")),
        "{:?}",
        result.errors
    );
    assert_eq!(summaries(&all), 3);
}

#[tokio::test]
async fn ts_1043_two_refills_then_a_response_below_the_threshold_continue_the_turn() {
    let (messages, all) = refilling(&[
        (180_000, "tool_use"),
        (180_000, "tool_use"),
        (40_000, "end_turn"),
    ])
    .await;
    assert_eq!(summaries(&all), 3);
    assert_eq!(last_result(&messages).subtype, ResultSubtype::Success);
}

#[tokio::test]
async fn ts_1044_the_refill_count_starts_again_in_each_turn() {
    let mock = Arc::new(MockModelClient::new());
    // Turn 1: 2 refilling compactions, then success.
    mock.push(tool_use("a0", 170_000));
    mock.push(summary());
    mock.push(tool_use("a1", 180_000));
    mock.push(summary());
    mock.push(tool_use("a2", 180_000));
    mock.push(summary());
    mock.push(sized("msg_a", &[text("one")], "end_turn", 40_000));
    // Turn 2: the first response after its first compaction reaches the threshold.
    mock.push(tool_use("b0", 170_000));
    mock.push(summary());
    mock.push(tool_use("b1", 180_000));
    mock.push(summary());
    mock.push(small("msg_b", &[text("two")], "end_turn"));
    let client: Arc<dyn oxigent_model::seam::ModelClient> = mock.clone();
    let (handle, mut stream) = start_client(spec(), client);
    handle.send("first".to_owned()).await.unwrap();
    let first = until_result(&mut stream).await;
    assert_eq!(last_result(&first).subtype, ResultSubtype::Success);
    let before = summaries(&bodies(&mock));
    handle.send("second".to_owned()).await.unwrap();
    let second = until_result(&mut stream).await;
    assert_eq!(
        summaries(&bodies(&mock)) - before,
        2,
        "the refill was compacted"
    );
    assert_ne!(
        last_result(&second).terminal_reason,
        Some(TerminalReason::RapidRefillBreaker)
    );
    drop(handle);
}

#[tokio::test]
async fn ts_1045_non_retryable_failure_of_the_summary_request() {
    let mock = Arc::new(MockModelClient::new());
    let (handle, mut stream) = with_history(spec(), &mock).await;
    mock.push(tool_use("t1", 170_000));
    mock.push(rejected(400, "invalid_request_error", "bad summary"));
    handle.send("go".to_owned()).await.unwrap();
    let messages = until_result(&mut stream).await;
    let result = last_result(&messages);
    assert!(result.is_error);
    assert_eq!(result.terminal_reason, Some(TerminalReason::ApiError));
    assert_eq!(boundaries(&messages), 0);
    mock.push(small("msg_n", &[text("next")], "end_turn"));
    handle.send("next turn".to_owned()).await.unwrap();
    until_result(&mut stream).await;
    let first_of_next = bodies(&mock).last().unwrap().clone();
    for h in HISTORY {
        assert!(holds(&first_of_next, h), "{h}");
    }
    drop(handle);
}

fn two_retries() -> SessionSpec {
    let mut spec = spec();
    spec.retry.max_retries = 2;
    spec
}

#[tokio::test]
async fn ts_1046_retries_of_the_summary_request_exhausted() {
    let mock = Arc::new(MockModelClient::new());
    mock.push(tool_use("t1", 170_000));
    for _ in 0..3 {
        mock.push(rejected(529, "overloaded_error", "Overloaded"));
    }
    let client: Arc<dyn oxigent_model::seam::ModelClient> = mock.clone();
    let messages = collect(start_query(two_retries(), client, prompt("go"))).await;
    assert_eq!(summaries(&bodies(&mock)), 3, "sent 3 times");
    let result = last_result(&messages);
    assert!(result.is_error);
    assert_eq!(result.terminal_reason, Some(TerminalReason::ApiError));
    assert_eq!(boundaries(&messages), 0);
}

#[tokio::test]
async fn ts_1047_a_summary_request_that_succeeds_on_its_last_retry_completes() {
    let mock = Arc::new(MockModelClient::new());
    mock.push(tool_use("t1", 170_000));
    mock.push(rejected(529, "overloaded_error", "Overloaded"));
    mock.push(rejected(529, "overloaded_error", "Overloaded"));
    mock.push(summary());
    mock.push(small("msg_d", &[text("Done.")], "end_turn"));
    let client: Arc<dyn oxigent_model::seam::ModelClient> = mock.clone();
    let messages = collect(start_query(two_retries(), client, prompt("go"))).await;
    assert_eq!(boundaries(&messages), 1);
    assert_ne!(
        last_result(&messages).terminal_reason,
        Some(TerminalReason::ApiError)
    );
}
