//! Extension of C001-TC-021 (C001-T-115): API failures over HTTP end the turn with an `api_error`
//! result, and a `Client` session goes on after one (C001-REQ-0224, C001-REQ-0225).
//! C001-TS-02050, C001-TS-02051, C001-TS-02072.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::time::Duration;

use futures_util::StreamExt;
use oxigent::{Client, Message, ResultSubtype, RetryPolicy, TerminalReason};
use oxigent_it::mock_api::{MockApi, Response};
use support::{against, result_of, run, text_response};

#[tokio::test]
async fn ts_02050_http_400_ends_the_turn() {
    let api = MockApi::start().await.unwrap();
    api.push(Response::error(
        400,
        "invalid_request_error",
        "max_tokens: 999999 > 64000",
    ));
    let messages = run("Hi", against(&api.base_url(), "02050").build().unwrap()).await;
    let result = result_of(&messages);
    assert_eq!(result.subtype, ResultSubtype::Success);
    assert!(result.is_error);
    assert_eq!(result.terminal_reason, Some(TerminalReason::ApiError));
    assert_eq!(result.api_error_status, Some(400));
    assert!(
        result
            .result
            .as_deref()
            .unwrap_or_default()
            .contains("max_tokens: 999999 > 64000")
    );
}

#[tokio::test]
async fn ts_02051_a_client_session_goes_on_after_an_api_failure() {
    let api = MockApi::start().await.unwrap();
    api.push(Response::error(400, "invalid_request_error", "bad request"));
    api.push(Response::sse(&text_response("msg_2", "Ok")));
    let options = against(&api.base_url(), "02051").build().unwrap();
    let (client, mut stream) = Client::connect(options).await.unwrap();
    let mut results = Vec::new();
    client.send("Hi").await.unwrap();
    while results.len() < 2 {
        let message = tokio::time::timeout(Duration::from_secs(10), stream.next())
            .await
            .expect("in time")
            .expect("open")
            .expect("ok");
        if let Message::Result(result) = message {
            if results.is_empty() {
                assert_eq!(result.terminal_reason, Some(TerminalReason::ApiError));
                client.send("Try again").await.unwrap();
            }
            results.push(result);
        }
    }
    assert_eq!(results[1].subtype, ResultSubtype::Success);
    assert!(!results[1].is_error);
}

/// Runs a query with 0 retries against `base_url` and checks the failure result.
async fn failure_without_status(base_url: &str, name: &str) {
    let options = against(base_url, name)
        .retry_policy(RetryPolicy::default().with_max_retries(0))
        .build()
        .unwrap();
    let messages = run("Hi", options).await;
    let result = result_of(&messages);
    assert_eq!(result.subtype, ResultSubtype::Success);
    assert!(result.is_error, "{name}");
    assert_eq!(result.terminal_reason, Some(TerminalReason::ApiError));
    assert_eq!(result.api_error_status, None, "{name}");
    assert!(
        !result.result.as_deref().unwrap_or_default().is_empty(),
        "{name}: the text describes the failure"
    );
}

#[tokio::test]
async fn ts_02072_a_connection_reset_before_the_status_line() {
    // A listener that accepts and drops every connection before any byte is written.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        for socket in listener.incoming() {
            drop(socket);
        }
    });
    failure_without_status(&format!("http://{address}"), "02072-reset").await;
}

#[tokio::test]
async fn ts_02072_no_response_headers_within_the_header_timeout() {
    // The default header timeout of 60 s (C001-IF-001 §4).
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_1", "Ok")).header_delay(Duration::from_secs(65)));
    failure_without_status(&api.base_url(), "02072-headers").await;
}

#[tokio::test]
async fn ts_02072_an_event_stream_line_that_is_not_json() {
    let api = MockApi::start().await.unwrap();
    api.push(
        Response::raw(200, b"event: message_start\ndata: {not json\n\n")
            .header("content-type", "text/event-stream"),
    );
    failure_without_status(&api.base_url(), "02072-json").await;
}

#[tokio::test]
async fn ts_02072_an_error_event_after_message_start() {
    let api = MockApi::start().await.unwrap();
    let body = concat!(
        "event: message_start\n",
        "data: {\"type\":\"message_start\",\"message\":{\"id\":\"msg_1\",\"type\":\"message\",",
        "\"role\":\"assistant\",\"model\":\"claude-opus-5-5\",\"content\":[],\"stop_reason\":null,",
        "\"usage\":{\"input_tokens\":1,\"output_tokens\":1}}}\n\n",
        "event: error\n",
        "data: {\"type\":\"error\",\"error\":{\"type\":\"invalid_request_error\",\"message\":\"bad\"}}\n\n",
    );
    api.push(Response::raw(200, body.as_bytes()).header("content-type", "text/event-stream"));
    failure_without_status(&api.base_url(), "02072-error-event").await;
}
