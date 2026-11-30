//! C001-TC-023 (C001-T-025): fallback models. C001-TS-01019 and C001-TS-02029, with the
//! module-level checks of the fallback walk: overload after the last retry, later requests on
//! the fallback model, and the refused content not resent. C001-TS-02026 to 02028 and 02030 to
//! 02032 run in the C001-T-118 extension.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod common;

use std::sync::Arc;

use common::*;
use futures_util::StreamExt;
use oxigent_core::session::{start_client, start_query};
use oxigent_model::mock::{MockModelClient, Turn};
use oxigent_model::seam::ModelFailure;
use oxigent_protocol::{Message, StopReason, TerminalReason};

fn spec_fallbacks(model: &str, fallbacks: &[&str]) -> oxigent_core::session::SessionSpec {
    let mut spec = spec_with(&[]);
    spec.init.model = model.to_owned();
    spec.fallback_models = fallbacks.iter().map(|f| (*f).to_owned()).collect();
    spec
}

fn models(mock: &MockModelClient) -> Vec<String> {
    mock.requests()
        .iter()
        .map(|r| r.model().unwrap_or_default().to_owned())
        .collect()
}

#[tokio::test]
async fn ts_01019_refusal_after_the_only_fallback_was_tried() {
    let mock = MockModelClient::new();
    mock.push(response("m1", &[], "refusal"));
    mock.push(response("m2", &[], "refusal"));
    let messages = collect(start_query(
        spec_fallbacks("model-a", &["model-b"]),
        Arc::new(mock.clone()),
        prompt("Do something refused"),
    ))
    .await;
    assert_eq!(models(&mock), ["model-a", "model-b"]);
    let result = result_of(&messages);
    assert_eq!(result.stop_reason, Some(StopReason::Refusal));
    assert_eq!(result.terminal_reason, Some(TerminalReason::Completed));
}

#[tokio::test]
async fn ts_02029_successive_refusals_walk_the_fallback_list() {
    let mock = MockModelClient::new();
    for i in 1..=3 {
        mock.push(response(&format!("m{i}"), &[text("no")], "refusal"));
    }
    let messages = collect(start_query(
        spec_fallbacks("model-a", &["model-b", "model-c"]),
        Arc::new(mock.clone()),
        prompt("Task"),
    ))
    .await;
    assert_eq!(models(&mock), ["model-a", "model-b", "model-c"]);
    assert_eq!(result_of(&messages).stop_reason, Some(StopReason::Refusal));
    // The refused content is not resent: requests 1 to 3 carry the same conversation.
    let conversations: Vec<_> = mock
        .requests()
        .iter()
        .map(|r| r.body["messages"].clone())
        .collect();
    assert_eq!(conversations[0], conversations[1]);
    assert_eq!(conversations[1], conversations[2]);
}

#[tokio::test]
async fn fallback_after_overload_through_the_last_retry() {
    let mock = MockModelClient::new();
    let overloaded = || {
        Turn::failure(ModelFailure::Status {
            status: 529,
            retry_after: None,
            error_type: Some("overloaded_error".into()),
            message: "Overloaded".into(),
        })
    };
    let mut spec = spec_fallbacks("model-a", &["model-b"]);
    spec.retry = spec.retry.with_max_retries(2);
    for _ in 0..3 {
        mock.push(overloaded());
    }
    mock.push(response("m1", &[text("from b")], "end_turn"));
    let messages = collect(start_query(spec, Arc::new(mock.clone()), prompt("go"))).await;
    assert_eq!(models(&mock), ["model-a", "model-a", "model-a", "model-b"]);
    let result = result_of(&messages);
    assert_eq!(result.terminal_reason, Some(TerminalReason::Completed));
    assert_eq!(result.result.as_deref(), Some("from b"));
}

#[tokio::test]
async fn fallback_overload_with_no_fallback_left_ends_with_the_api_error() {
    let mock = MockModelClient::new();
    let mut spec = spec_fallbacks("model-a", &[]);
    spec.retry = spec.retry.with_max_retries(1);
    for _ in 0..2 {
        mock.push(Turn::failure(ModelFailure::Status {
            status: 529,
            retry_after: None,
            error_type: Some("overloaded_error".into()),
            message: "Overloaded".into(),
        }));
    }
    let messages = collect(start_query(spec, Arc::new(mock), prompt("go"))).await;
    let result = result_of(&messages);
    assert_eq!(result.terminal_reason, Some(TerminalReason::ApiError));
    assert_eq!(result.api_error_status, Some(529));
}

#[tokio::test]
async fn fallback_a_non_overload_failure_does_not_switch() {
    let mock = MockModelClient::new();
    mock.push(Turn::failure(ModelFailure::Status {
        status: 400,
        retry_after: None,
        error_type: Some("invalid_request_error".into()),
        message: "bad".into(),
    }));
    let messages = collect(start_query(
        spec_fallbacks("model-a", &["model-b"]),
        Arc::new(mock.clone()),
        prompt("go"),
    ))
    .await;
    assert_eq!(models(&mock), ["model-a"]);
    assert_eq!(
        result_of(&messages).terminal_reason,
        Some(TerminalReason::ApiError)
    );
}

#[tokio::test]
async fn fallback_later_requests_of_the_session_use_the_fallback_model() {
    let mock = MockModelClient::new();
    mock.push(response("m1", &[], "refusal"));
    mock.push(response("m2", &[text("ok")], "end_turn"));
    mock.push(response("m3", &[text("again")], "end_turn"));
    let (handle, mut stream) = start_client(
        spec_fallbacks("model-a", &["model-b"]),
        Arc::new(mock.clone()),
    );
    let _init = stream.next().await;
    for question in ["one", "two"] {
        handle.send(question).await.expect("sent");
        while !matches!(stream.next().await, Some(Message::Result(_))) {}
    }
    handle.close().await;
    assert_eq!(models(&mock), ["model-a", "model-b", "model-b"]);
}
