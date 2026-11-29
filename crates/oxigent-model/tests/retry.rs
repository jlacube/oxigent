//! Driver-level part of C001-TC-013 (C001-T-015): attempt counts, backoff delays with jitter
//! kept within `max_backoff`, `retry-after` floors, the header timeout, no retry after an emitted
//! assistant message, and dropping the request closing the connection. Paused clock; the
//! scripted failures come from the mocked model client, the connection check from a local TCP
//! server.

#![cfg(feature = "mock")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use oxigent_model::mock::{MockModelClient, Turn};
use oxigent_model::policy::RetryPolicy;
use oxigent_model::retry::{FinalFailure, RetryItem, RetryNotice, RetryStream, send_with_retry};
use oxigent_model::seam::{ModelFailure, ModelRequest, RawEvent};
use oxigent_protocol::AssistantErrorCategory;
use serde_json::json;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

fn status(status: u16, retry_after: Option<&str>) -> ModelFailure {
    ModelFailure::Status {
        status,
        retry_after: retry_after.map(str::to_owned),
        error_type: None,
        message: format!("HTTP {status}"),
    }
}

fn event(kind: &str) -> RawEvent {
    RawEvent::new(kind, json!({"type": kind}))
}

fn request() -> ModelRequest {
    ModelRequest::new(json!({"model": "claude-opus-5-5"}))
}

fn drive(mock: &MockModelClient, policy: RetryPolicy, jitter: f64) -> RetryStream {
    send_with_retry(
        Arc::new(mock.clone()),
        request(),
        policy,
        CancellationToken::new(),
        Box::new(move || jitter),
    )
}

/// Collects (notices, events, final failure).
async fn run(mut stream: RetryStream) -> (Vec<RetryNotice>, Vec<String>, Option<FinalFailure>) {
    let (mut notices, mut events, mut failure) = (Vec::new(), Vec::new(), None);
    while let Some(item) = stream.next().await {
        match item {
            Ok(RetryItem::Retrying(n)) => notices.push(n),
            Ok(RetryItem::Event(e)) => events.push(e.event),
            Err(f) => failure = Some(f),
        }
    }
    (notices, events, failure)
}

#[tokio::test(start_paused = true)]
async fn retry_backs_off_exponentially_and_reports_each_retry() {
    let mock = MockModelClient::new();
    mock.push(Turn::failure(status(529, None)));
    mock.push(Turn::failure(status(500, None)));
    mock.push(Turn::failure(ModelFailure::Connection {
        message: "reset".into(),
    }));
    mock.push(Turn::text("m", "ok"));
    let started = Instant::now();
    let (notices, events, failure) = run(drive(&mock, RetryPolicy::default(), 0.0)).await;
    assert!(failure.is_none());
    assert_eq!(events.last().map(String::as_str), Some("message_stop"));
    let summary: Vec<(u32, u32, Duration, Option<u16>, AssistantErrorCategory)> = notices
        .iter()
        .map(|n| {
            (
                n.attempt,
                n.max_retries,
                n.delay,
                n.error_status,
                n.category.clone(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            (
                1,
                10,
                Duration::from_secs(1),
                Some(529),
                AssistantErrorCategory::Overloaded
            ),
            (
                2,
                10,
                Duration::from_secs(2),
                Some(500),
                AssistantErrorCategory::ServerError
            ),
            (
                3,
                10,
                Duration::from_secs(4),
                None,
                AssistantErrorCategory::Unknown
            ),
        ]
    );
    assert_eq!(
        started.elapsed(),
        Duration::from_secs(7),
        "the waits are the reported delays"
    );
    assert_eq!(mock.requests().len(), 4);
}

#[tokio::test(start_paused = true)]
async fn retry_jitter_adds_up_to_a_quarter_and_stays_within_max_backoff() {
    let mock = MockModelClient::new();
    for _ in 0..7 {
        mock.push(Turn::failure(status(503, None)));
    }
    mock.push(Turn::text("m", "ok"));
    let (notices, _, _) = run(drive(&mock, RetryPolicy::default(), 0.25)).await;
    let delays: Vec<u64> = notices.iter().map(|n| n.delay.as_millis() as u64).collect();
    assert_eq!(
        delays,
        [1_250, 2_500, 5_000, 10_000, 20_000, 32_000, 32_000]
    );
}

#[tokio::test(start_paused = true)]
async fn retry_after_is_a_floor_capped_at_60_seconds() {
    let mock = MockModelClient::new();
    mock.push(Turn::failure(status(429, Some("7"))));
    mock.push(Turn::failure(status(429, Some("600"))));
    mock.push(Turn::failure(status(429, Some("not-a-delay"))));
    mock.push(Turn::text("m", "ok"));
    let started = Instant::now();
    let (notices, _, failure) = run(drive(&mock, RetryPolicy::default(), 0.0)).await;
    assert!(failure.is_none());
    let delays: Vec<Duration> = notices.iter().map(|n| n.delay).collect();
    assert_eq!(
        delays,
        [
            Duration::from_secs(7),
            Duration::from_secs(60),
            Duration::from_secs(4)
        ],
        "7 s over the 1 s backoff, 600 s capped at 60 s (above max_backoff), garbage ignored"
    );
    assert_eq!(started.elapsed(), Duration::from_secs(71));
}

#[tokio::test(start_paused = true)]
async fn retry_attempt_limit_then_final_failure() {
    let mock = MockModelClient::new();
    for _ in 0..5 {
        mock.push(Turn::failure(status(500, None)));
    }
    let policy = RetryPolicy::default().with_max_retries(2);
    let (notices, events, failure) = run(drive(&mock, policy, 0.0)).await;
    assert_eq!(notices.len(), 2);
    assert!(events.is_empty());
    let failure = failure.expect("final failure");
    assert_eq!(failure.retries, 2);
    assert_eq!(failure.category, AssistantErrorCategory::ServerError);
    assert_eq!(mock.requests().len(), 3, "first attempt plus 2 retries");

    let none = MockModelClient::new();
    none.push(Turn::failure(status(500, None)));
    let (notices, _, failure) = run(drive(
        &none,
        RetryPolicy::default().with_max_retries(0),
        0.0,
    ))
    .await;
    assert!(notices.is_empty());
    assert_eq!(failure.expect("final").retries, 0);
}

#[tokio::test(start_paused = true)]
async fn retry_final_classes_are_not_retried() {
    for (failure, category) in [
        (status(400, None), AssistantErrorCategory::InvalidRequest),
        (
            status(401, None),
            AssistantErrorCategory::AuthenticationFailed,
        ),
        (status(404, None), AssistantErrorCategory::ModelNotFound),
        (status(307, None), AssistantErrorCategory::Unknown),
        (
            ModelFailure::Unparseable {
                message: "x".into(),
            },
            AssistantErrorCategory::Unknown,
        ),
        (
            ModelFailure::ProxyRejected {
                variable: "HTTPS_PROXY".into(),
            },
            AssistantErrorCategory::Unknown,
        ),
    ] {
        let mock = MockModelClient::new();
        mock.push(Turn::failure(failure.clone()));
        mock.push(Turn::text("m", "never"));
        let (notices, _, final_failure) = run(drive(&mock, RetryPolicy::default(), 0.0)).await;
        assert!(notices.is_empty(), "{failure:?}");
        let final_failure = final_failure.expect("final");
        assert_eq!(final_failure.failure, failure);
        assert_eq!(final_failure.category, category);
        assert_eq!(mock.requests().len(), 1);
    }
}

#[tokio::test(start_paused = true)]
async fn retry_header_timeout_bounds_each_attempt() {
    let mock = MockModelClient::new();
    mock.push(Turn::text("m", "slow").header_delay(Duration::from_secs(300)));
    mock.push(Turn::text("m", "ok"));
    let policy = RetryPolicy::default().with_header_timeout(Duration::from_secs(10));
    let started = Instant::now();
    let (notices, events, failure) = run(drive(&mock, policy, 0.0)).await;
    assert!(failure.is_none());
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].category, AssistantErrorCategory::Unknown);
    assert!(!events.is_empty());
    assert_eq!(
        started.elapsed(),
        Duration::from_secs(11),
        "10 s timeout plus 1 s backoff"
    );

    let last = MockModelClient::new();
    last.push(Turn::text("m", "slow").header_delay(Duration::from_secs(300)));
    let (_, _, failure) = run(drive(&last, policy.with_max_retries(0), 0.0)).await;
    assert_eq!(failure.expect("final").failure, ModelFailure::HeaderTimeout);
}

#[tokio::test(start_paused = true)]
async fn retry_a_stream_failure_before_an_assistant_message_is_retried() {
    let mock = MockModelClient::new();
    mock.push(
        Turn::stream()
            .event(event("message_start"))
            .event(event("content_block_start"))
            .fail(ModelFailure::StreamError {
                error_type: "overloaded_error".into(),
                message: "Overloaded".into(),
            }),
    );
    mock.push(Turn::text("m", "ok"));
    let mut stream = drive(&mock, RetryPolicy::default(), 0.0);
    let mut items = Vec::new();
    while let Some(item) = stream.next().await {
        items.push(item.expect("no final failure"));
    }
    let kinds: Vec<String> = items
        .iter()
        .map(|i| match i {
            RetryItem::Event(e) => e.event.clone(),
            RetryItem::Retrying(_) => "RETRY".to_owned(),
        })
        .collect();
    assert_eq!(
        &kinds[..3],
        ["message_start", "content_block_start", "RETRY"]
    );
    assert_eq!(kinds[3], "message_start", "the next attempt starts again");
    assert_eq!(mock.requests().len(), 2);
}

#[tokio::test(start_paused = true)]
async fn retry_no_retry_after_an_assistant_message_was_emitted() {
    let mock = MockModelClient::new();
    mock.push(
        Turn::stream()
            .event(event("message_start"))
            .event(event("content_block_start"))
            .event(event("content_block_stop"))
            .fail(ModelFailure::Connection {
                message: "reset".into(),
            }),
    );
    mock.push(Turn::text("m", "never"));
    let (notices, events, failure) = run(drive(&mock, RetryPolicy::default(), 0.0)).await;
    assert!(notices.is_empty());
    assert_eq!(
        events,
        ["message_start", "content_block_start", "content_block_stop"]
    );
    assert!(matches!(
        failure.expect("final").failure,
        ModelFailure::Connection { .. }
    ));
    assert_eq!(mock.requests().len(), 1, "C001-REQ-0226: not resent");
}

#[tokio::test(start_paused = true)]
async fn retry_cancellation_during_the_wait_ends_the_request() {
    let mock = MockModelClient::new();
    mock.push(Turn::failure(status(529, Some("30"))));
    mock.push(Turn::text("m", "never"));
    let cancel = CancellationToken::new();
    let mut stream = send_with_retry(
        Arc::new(mock.clone()),
        request(),
        RetryPolicy::default(),
        cancel.clone(),
        Box::new(|| 0.0),
    );
    assert!(matches!(
        stream.next().await,
        Some(Ok(RetryItem::Retrying(_)))
    ));
    let trigger = cancel.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(2)).await;
        trigger.cancel();
    });
    let started = Instant::now();
    let failure = stream.next().await.expect("item").expect_err("cancelled");
    assert_eq!(failure.failure, ModelFailure::Cancelled);
    assert!(stream.next().await.is_none());
    assert_eq!(started.elapsed(), Duration::from_secs(2));
    assert_eq!(mock.requests().len(), 1);
}

/// C001-DOD-015: dropping the request future closes the connection. A local TCP server accepts
/// the request, never answers, and sees end of file once the client drops the retrying stream.
#[tokio::test]
async fn retry_dropping_the_request_closes_the_connection() {
    use oxigent_model::auth::Credential;
    use oxigent_model::http::{HttpModelClient, HttpSettings};
    use tokio::io::AsyncReadExt;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("address"));
    let settings = HttpSettings::from_environment(
        None,
        &[("ANTHROPIC_BASE_URL", base.as_str())],
        Credential::ApiKey("k".into()),
    )
    .expect("settings");
    let client = Arc::new(HttpModelClient::new(settings).expect("client"));
    let mut stream = send_with_retry(
        client,
        request(),
        RetryPolicy::default(),
        CancellationToken::new(),
        Box::new(|| 0.0),
    );
    let pending = tokio::spawn(async move {
        let _ = stream.next().await;
    });
    let (mut socket, _) = listener.accept().await.expect("accept");
    let mut head = Vec::new();
    let mut buf = [0u8; 4096];
    while !head.windows(4).any(|w| w == b"\r\n\r\n") {
        let n = socket.read(&mut buf).await.expect("read request");
        assert!(n > 0, "request head");
        head.extend_from_slice(&buf[..n]);
    }
    pending.abort();
    let _ = pending.await;
    let closed = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            match socket.read(&mut buf).await {
                Ok(0) | Err(_) => break,
                Ok(_) => {}
            }
        }
    })
    .await;
    assert!(
        closed.is_ok(),
        "the client closed the connection after the drop"
    );
}
