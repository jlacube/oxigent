//! Tests of the model-client seam and the mocked model client (C001-T-009, C001-IF-014 §1).
//!
//! Script, record, cancel, and no child process during a call. The scenarios C001-TS-01003 and
//! C001-TS-01004 run end to end through `query()` in `crates/oxigent-it/tests/in_process.rs`
//! (C001-TC-007, C001-T-028); these tests cover the seam they rest on.

#![cfg(feature = "mock")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::time::Duration;

use futures_util::StreamExt;
use oxigent_model::mock::{MockModelClient, Turn};
use oxigent_model::seam::{
    EventStream, FailureClass, ModelClient, ModelFailure, ModelRequest, RawEvent,
};
use serde_json::json;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

fn request(n: u64) -> ModelRequest {
    ModelRequest::new(json!({"model": "claude-opus-5-5", "max_tokens": 16, "n": n}))
}

fn event(kind: &str) -> RawEvent {
    RawEvent::new(kind, json!({"type": kind}))
}

async fn collect(mut stream: EventStream) -> Vec<Result<RawEvent, ModelFailure>> {
    let mut items = Vec::new();
    while let Some(item) = stream.next().await {
        items.push(item);
    }
    items
}

#[tokio::test(start_paused = true)]
async fn scripted_turns_are_served_in_order_and_requests_are_recorded() {
    let mock = MockModelClient::new();
    mock.push(
        Turn::stream()
            .event(event("message_start"))
            .event(event("message_stop")),
    );
    mock.push(Turn::stream().event(event("ping")));

    let first = mock
        .send(request(1), CancellationToken::new())
        .await
        .expect("turn 1");
    let kinds: Vec<String> = collect(first)
        .await
        .into_iter()
        .map(|e| e.expect("event").event)
        .collect();
    assert_eq!(kinds, ["message_start", "message_stop"]);

    let second = mock
        .send(request(2), CancellationToken::new())
        .await
        .expect("turn 2");
    assert_eq!(collect(second).await.len(), 1);

    let log = mock.requests();
    assert_eq!(log.len(), 2);
    assert_eq!(log[0].body["n"], 1);
    assert_eq!(log[1].body["n"], 2);
    assert_eq!(log[0].model(), Some("claude-opus-5-5"));
    assert_eq!(mock.remaining(), 0);
}

#[tokio::test(start_paused = true)]
async fn delays_run_on_the_tokio_clock() {
    let mock = MockModelClient::new();
    mock.push(
        Turn::stream()
            .header_delay(Duration::from_millis(300))
            .event_after(Duration::from_secs(2), event("message_start"))
            .event_after(Duration::from_secs(5), event("message_stop")),
    );
    let started = Instant::now();
    let stream = mock
        .send(request(1), CancellationToken::new())
        .await
        .expect("turn");
    assert_eq!(started.elapsed(), Duration::from_millis(300));
    assert_eq!(collect(stream).await.len(), 2);
    assert_eq!(started.elapsed(), Duration::from_millis(7_300));
}

#[tokio::test(start_paused = true)]
async fn a_failure_turn_and_a_mid_stream_failure_are_returned() {
    let mock = MockModelClient::new();
    mock.push(Turn::failure(ModelFailure::Status {
        status: 529,
        retry_after: Some("3".to_owned()),
        error_type: Some("overloaded_error".to_owned()),
        message: "Overloaded".to_owned(),
    }));
    mock.push(
        Turn::stream()
            .event(event("message_start"))
            .fail(ModelFailure::Connection {
                message: "reset by peer".to_owned(),
            }),
    );

    let error = mock
        .send(request(1), CancellationToken::new())
        .await
        .err()
        .expect("fails");
    assert_eq!(error.class(), FailureClass::Retryable);

    let stream = mock
        .send(request(2), CancellationToken::new())
        .await
        .expect("stream");
    let items = collect(stream).await;
    assert_eq!(items.len(), 2);
    assert!(items[0].is_ok());
    assert!(matches!(items[1], Err(ModelFailure::Connection { .. })));
}

#[tokio::test(start_paused = true)]
async fn no_scripted_turn_left_is_a_failure_not_a_hang() {
    let mock = MockModelClient::new();
    let error = mock
        .send(request(1), CancellationToken::new())
        .await
        .err()
        .expect("fails");
    assert_eq!(error.class(), FailureClass::Fatal);
    assert_eq!(mock.requests().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_cancelled_call_returns_at_once() {
    let mock = MockModelClient::new();
    mock.push(
        Turn::stream()
            .header_delay(Duration::from_secs(60))
            .event(event("ping")),
    );
    let cancel = CancellationToken::new();
    let trigger = cancel.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(1)).await;
        trigger.cancel();
    });
    let started = Instant::now();
    let error = mock
        .send(request(1), cancel)
        .await
        .err()
        .expect("cancelled");
    assert_eq!(error, ModelFailure::Cancelled);
    assert_eq!(error.class(), FailureClass::Cancelled);
    assert_eq!(started.elapsed(), Duration::from_secs(1));
}

#[tokio::test(start_paused = true)]
async fn a_cancelled_stream_ends_at_once() {
    let mock = MockModelClient::new();
    mock.push(
        Turn::stream()
            .event(event("message_start"))
            .event_after(Duration::from_secs(30), event("message_stop")),
    );
    let cancel = CancellationToken::new();
    let mut stream = mock.send(request(1), cancel.clone()).await.expect("stream");
    assert!(stream.next().await.expect("first").is_ok());
    let trigger = cancel.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(500)).await;
        trigger.cancel();
    });
    let started = Instant::now();
    assert_eq!(
        stream.next().await.expect("cancel item"),
        Err(ModelFailure::Cancelled)
    );
    assert!(
        stream.next().await.is_none(),
        "the stream ends after the cancellation"
    );
    assert_eq!(started.elapsed(), Duration::from_millis(500));
}

#[tokio::test(start_paused = true)]
async fn cancelling_before_the_call_sends_nothing_further() {
    let mock = MockModelClient::new();
    mock.push(Turn::stream().event(event("ping")));
    let cancel = CancellationToken::new();
    cancel.cancel();
    assert_eq!(
        mock.send(request(1), cancel).await.err(),
        Some(ModelFailure::Cancelled)
    );
    assert_eq!(
        mock.remaining(),
        1,
        "the scripted turn stays for the next call"
    );
}

#[tokio::test]
async fn text_turn_streams_a_complete_text_response() {
    let mock = MockModelClient::new();
    mock.push(Turn::text("claude-opus-5-5", "Hello"));
    let stream = mock
        .send(request(1), CancellationToken::new())
        .await
        .expect("stream");
    let events: Vec<RawEvent> = collect(stream)
        .await
        .into_iter()
        .map(|e| e.expect("event"))
        .collect();
    let kinds: Vec<&str> = events.iter().map(|e| e.event.as_str()).collect();
    assert_eq!(
        kinds,
        [
            "message_start",
            "content_block_start",
            "content_block_delta",
            "content_block_stop",
            "message_delta",
            "message_stop"
        ]
    );
    assert_eq!(events[2].data["delta"]["text"], "Hello");
    assert_eq!(events[4].data["delta"]["stop_reason"], "end_turn");
}

#[test]
fn failures_are_classified_per_if_014_section_7() {
    let status = |status: u16, error_type: Option<&str>, message: &str| ModelFailure::Status {
        status,
        retry_after: None,
        error_type: error_type.map(str::to_owned),
        message: message.to_owned(),
    };
    let stream = |error_type: &str| ModelFailure::StreamError {
        error_type: error_type.to_owned(),
        message: String::new(),
    };
    let cases = [
        (status(429, None, ""), FailureClass::Retryable),
        (status(500, None, ""), FailureClass::Retryable),
        (status(529, None, ""), FailureClass::Retryable),
        (status(599, None, ""), FailureClass::Retryable),
        (
            ModelFailure::Connection {
                message: String::new(),
            },
            FailureClass::Retryable,
        ),
        (ModelFailure::HeaderTimeout, FailureClass::Retryable),
        (stream("overloaded_error"), FailureClass::Retryable),
        (stream("rate_limit_error"), FailureClass::Retryable),
        (stream("api_error"), FailureClass::Retryable),
        (stream("invalid_request_error"), FailureClass::Fatal),
        (stream("authentication_error"), FailureClass::Fatal),
        (stream("some_future_error"), FailureClass::Fatal),
        (status(401, None, ""), FailureClass::CredentialRejected),
        (status(403, None, ""), FailureClass::CredentialRejected),
        (
            status(
                400,
                Some("invalid_request_error"),
                "Prompt is too long: 210000 tokens",
            ),
            FailureClass::PromptTooLong,
        ),
        (
            status(400, Some("invalid_request_error"), "max_tokens too large"),
            FailureClass::Fatal,
        ),
        (
            status(400, Some("other_error"), "prompt is too long"),
            FailureClass::Fatal,
        ),
        (status(300, None, ""), FailureClass::Redirect),
        (status(307, None, ""), FailureClass::Redirect),
        (status(399, None, ""), FailureClass::Redirect),
        (status(404, None, ""), FailureClass::Fatal),
        (status(413, None, ""), FailureClass::Fatal),
        (
            ModelFailure::Unparseable {
                message: String::new(),
            },
            FailureClass::Fatal,
        ),
        (
            ModelFailure::ProxyRejected {
                variable: "HTTPS_PROXY".to_owned(),
            },
            FailureClass::Fatal,
        ),
        (ModelFailure::Cancelled, FailureClass::Cancelled),
    ];
    for (failure, class) in cases {
        assert_eq!(failure.class(), class, "{failure:?}");
    }
}

/// Child processes of this test process, counted without spawning one where the platform
/// allows: `/proc` on Linux; `pgrep -P` (which leaves itself out) on macOS; on Windows a
/// PowerShell query that leaves itself out.
fn child_processes() -> usize {
    let pid = std::process::id();
    #[cfg(target_os = "linux")]
    {
        let mut count = 0;
        for task in std::fs::read_dir(format!("/proc/{pid}/task")).expect("/proc") {
            let path = task.expect("task").path().join("children");
            let text = std::fs::read_to_string(path).unwrap_or_default();
            count += text.split_whitespace().count();
        }
        count
    }
    #[cfg(target_os = "macos")]
    {
        let out = std::process::Command::new("pgrep")
            .args(["-P", &pid.to_string()])
            .output()
            .expect("pgrep");
        String::from_utf8_lossy(&out.stdout).lines().count()
    }
    #[cfg(windows)]
    {
        let script = format!(
            "@(Get-CimInstance Win32_Process -Filter 'ParentProcessId={pid}' | \
             Where-Object ProcessId -ne $PID).Count"
        );
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .output()
            .expect("powershell");
        String::from_utf8_lossy(&out.stdout)
            .trim()
            .parse()
            .expect("a count")
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn no_process_is_spawned_during_a_call() {
    let before = child_processes();
    let mock = MockModelClient::new();
    mock.push(Turn::text("claude-opus-5-5", "Hi").header_delay(Duration::from_millis(400)));
    let caller = mock.clone();
    let call = tokio::spawn(async move {
        let stream = caller
            .send(request(1), CancellationToken::new())
            .await
            .expect("stream");
        collect(stream).await.len()
    });
    tokio::time::sleep(Duration::from_millis(100)).await;
    let during = child_processes();
    let events = call.await.expect("joins");
    let after = child_processes();
    assert_eq!(events, 6);
    assert_eq!((before, during, after), (before, before, before));
}
