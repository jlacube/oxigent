//! Extension of C001-TC-013 (C001-T-117): retries of `query()` over HTTP on the paused clock of
//! the mock Messages API server (C001-REQ-0221 to C001-REQ-0224, C001-REQ-0236). It checks
//! attempt counts, waits, API retry messages and final results. C001-TS-02040 to C001-TS-02049,
//! C001-TS-02052, C001-TS-02053, C001-TS-02071, C001-TS-02083; C001-TS-01114 (C001-T-125).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use oxigent::{
    ApiRetryMessage, AssistantErrorCategory, Message, ResultSubtype, RetryPolicy, SystemMessage,
    TerminalReason,
};
use oxigent_it::mock_api::{MockApi, Response, split_events};
use support::{against, result_of, run, text_response, virtual_time, virtual_time_by};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::Instant;

fn ok() -> Response {
    Response::sse(&text_response("msg_ok", "Ok"))
}

/// The API retry messages of a stream, in order.
fn retries(messages: &[Message]) -> Vec<ApiRetryMessage> {
    messages
        .iter()
        .filter_map(|m| match m {
            Message::System(SystemMessage::ApiRetry(r)) => Some(r.clone()),
            _ => None,
        })
        .collect()
}

/// A front on 127.0.0.1 that drops its first `drops` connections before any byte is written
/// (a connection reset before the status line) and forwards the others to `target`.
async fn dropping_front(target: SocketAddr, drops: usize) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let seen = Arc::new(AtomicUsize::new(0));
    tokio::spawn(async move {
        loop {
            let Ok((mut inbound, _)) = listener.accept().await else {
                continue;
            };
            if seen.fetch_add(1, Ordering::SeqCst) < drops {
                drop(inbound);
                continue;
            }
            tokio::spawn(async move {
                if let Ok(mut outbound) = TcpStream::connect(target).await {
                    let _ = tokio::io::copy_bidirectional(&mut inbound, &mut outbound).await;
                }
            });
        }
    });
    format!("http://{address}")
}

/// A query against `base_url` with `policy` (the default when `None`).
async fn query_with(base_url: &str, policy: Option<RetryPolicy>) -> Vec<Message> {
    let mut builder = against(base_url, "retry");
    if let Some(policy) = policy {
        builder = builder.retry_policy(policy);
    }
    virtual_time(run("Hi", builder.build().unwrap())).await
}

/// [`query_with`] on 1 s virtual-clock steps, for long runs of immediate answers.
async fn coarse(base_url: &str, policy: Option<RetryPolicy>) -> Vec<Message> {
    let mut builder = against(base_url, "retry");
    if let Some(policy) = policy {
        builder = builder.retry_policy(policy);
    }
    virtual_time_by(Duration::from_secs(1), run("Hi", builder.build().unwrap())).await
}

/// Asserts that a delay lies in [base, min(1.25 × base, max)] (a delay "from `base` ms").
fn assert_from(delay_ms: u64, base: u64, max: u64) {
    let upper = (base + base / 4).min(max);
    assert!(
        (base.min(max)..=upper).contains(&delay_ms),
        "delay {delay_ms} ms not from {base} ms (cap {max} ms)"
    );
}

/// An SSE body: message_start, then an error event of `error_type`.
fn error_event_stream(error_type: &str) -> Response {
    let body = format!(
        "event: message_start\ndata: {{\"type\":\"message_start\",\"message\":{{\"id\":\"msg_e\",\"type\":\"message\",\"role\":\"assistant\",\"model\":\"claude-opus-5-5\",\"content\":[],\"stop_reason\":null,\"usage\":{{\"input_tokens\":1,\"output_tokens\":1}}}}}}\n\nevent: error\ndata: {{\"type\":\"error\",\"error\":{{\"type\":\"{error_type}\",\"message\":\"x\"}}}}\n\n"
    );
    Response::raw(200, body.as_bytes()).header("content-type", "text/event-stream")
}

// --- IMF-fixdate formatting (RFC 9110 §5.6.7), for the HTTP-date row -------------------------

fn imf_fixdate(t: SystemTime) -> String {
    let secs = t.duration_since(UNIX_EPOCH).unwrap().as_secs();
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    // Civil date from days since 1970-01-01 (H. Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    let weekday = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][(days.rem_euclid(7)) as usize];
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!(
        "{weekday}, {day:02} {} {year} {:02}:{:02}:{:02} GMT",
        months[(month - 1) as usize],
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

#[test]
fn retry_http_imf_fixdate_formats_a_known_instant() {
    let t = UNIX_EPOCH + Duration::from_secs(784_111_777);
    assert_eq!(imf_fixdate(t), "Sun, 06 Nov 1994 08:49:37 GMT");
}

// --- Scenarios ---------------------------------------------------------------------------------

#[tokio::test(start_paused = true)]
async fn ts_02040_retryable_failures_are_retried() {
    let statuses = [
        Response::error(429, "rate_limit_error", "slow down"),
        Response::error(500, "api_error", "oops"),
        Response::error(529, "overloaded_error", "busy"),
    ];
    for failure in statuses {
        let api = MockApi::start().await.unwrap();
        api.push(failure);
        api.push(ok());
        let messages = query_with(&api.base_url(), None).await;
        let requests = api.requests();
        assert_eq!(requests.len(), 2);
        assert_eq!(requests[0].body, requests[1].body);
        assert_eq!(result_of(&messages).subtype, ResultSubtype::Success);
    }
    // A connection reset before the status line.
    let api = MockApi::start().await.unwrap();
    api.push(ok());
    let front = dropping_front(api.address(), 1).await;
    let messages = query_with(&front, None).await;
    assert_eq!(
        api.requests().len(),
        1,
        "the dropped request never reached the server"
    );
    assert_eq!(result_of(&messages).subtype, ResultSubtype::Success);
    // No response headers within the 60 s header timeout.
    let api = MockApi::start().await.unwrap();
    api.push(ok().header_delay(Duration::from_secs(61)));
    api.push(ok());
    let messages = query_with(&api.base_url(), None).await;
    let requests = api.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].body, requests[1].body);
    assert_eq!(result_of(&messages).subtype, ResultSubtype::Success);
    // An overloaded_error event after message_start.
    let api = MockApi::start().await.unwrap();
    api.push(error_event_stream("overloaded_error"));
    api.push(ok());
    let messages = query_with(&api.base_url(), None).await;
    let requests = api.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].body, requests[1].body);
    assert_eq!(result_of(&messages).subtype, ResultSubtype::Success);
}

#[tokio::test(start_paused = true)]
async fn ts_02041_retry_after_sets_the_delay_floor() {
    // (retry-after, minimum ms, maximum ms); "date" stands for an HTTP date 5 s after the Date
    // header, both computed right before the row runs.
    let rows = [
        ("3", 3_000, 60_000),
        ("date", 5_000, 60_000),
        ("60", 60_000, 75_000),
        ("120", 60_000, 75_000),
        ("soon", 1_000, 1_250),
    ];
    for (value, min, max) in rows {
        let api = MockApi::start().await.unwrap();
        let mut failure = Response::error(429, "rate_limit_error", "slow down");
        let value = if value == "date" {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs();
            // At least 1 s of real time ahead, so the query reaches the parse before it.
            let next_second = UNIX_EPOCH + Duration::from_secs(now + 2);
            failure = failure.header("date", &imf_fixdate(next_second));
            imf_fixdate(next_second + Duration::from_secs(5))
        } else {
            value.to_owned()
        };
        failure = failure.header("retry-after", &value);
        api.push(failure);
        api.push(ok());
        let started = Instant::now();
        let messages = query_with(&api.base_url(), None).await;
        let elapsed = started.elapsed();
        assert_eq!(api.requests().len(), 2, "{value}");
        let retry = &retries(&messages)[0];
        assert!(
            (min..=max).contains(&retry.retry_delay_ms),
            "{value}: delay {} ms not in {min}..={max}",
            retry.retry_delay_ms
        );
        assert!(
            elapsed >= Duration::from_millis(min),
            "{value}: {elapsed:?}"
        );
    }
}

#[tokio::test(start_paused = true)]
async fn ts_02042_a_non_retryable_status_is_not_retried() {
    let api = MockApi::start().await.unwrap();
    api.push(Response::error(400, "invalid_request_error", "bad"));
    let messages = query_with(&api.base_url(), None).await;
    assert_eq!(api.requests().len(), 1);
    assert!(retries(&messages).is_empty());
}

#[tokio::test(start_paused = true)]
async fn ts_02043_headers_arriving_just_inside_the_timeout_are_not_retried() {
    let api = MockApi::start().await.unwrap();
    api.push(ok().header_delay(Duration::from_secs(59)));
    let messages = query_with(&api.base_url(), None).await;
    assert_eq!(api.requests().len(), 1);
    assert_eq!(result_of(&messages).subtype, ResultSubtype::Success);
}

#[tokio::test(start_paused = true)]
async fn ts_02044_one_retry_after_http_529() {
    let api = MockApi::start().await.unwrap();
    api.push(Response::error(529, "overloaded_error", "busy"));
    api.push(ok());
    let messages = query_with(&api.base_url(), None).await;
    let retry_at = messages
        .iter()
        .position(|m| matches!(m, Message::System(SystemMessage::ApiRetry(_))))
        .expect("a retry message");
    let assistant_at = messages
        .iter()
        .position(|m| matches!(m, Message::Assistant(_)))
        .expect("the assistant message");
    assert!(retry_at < assistant_at);
    let all = retries(&messages);
    assert_eq!(all.len(), 1);
    let retry = &all[0];
    assert_eq!((retry.attempt, retry.max_retries), (1, 10));
    assert_from(retry.retry_delay_ms, 1_000, 32_000);
    assert_eq!(retry.error_status, Some(529));
    assert_eq!(retry.error, AssistantErrorCategory::Overloaded);
}

#[tokio::test(start_paused = true)]
async fn ts_02045_a_connection_failure_retry_has_no_http_status() {
    let api = MockApi::start().await.unwrap();
    api.push(ok());
    let front = dropping_front(api.address(), 1).await;
    let messages = query_with(&front, None).await;
    let retry = &retries(&messages)[0];
    assert_eq!(retry.attempt, 1);
    assert_eq!(retry.error_status, None);
}

/// The retry delays of a query against a server answering HTTP 529 to every request.
async fn persistent_overload(policy: Option<RetryPolicy>, requests: usize) -> Vec<u64> {
    let api = MockApi::start().await.unwrap();
    for _ in 0..requests {
        api.push(Response::error(529, "overloaded_error", "busy"));
    }
    let messages = coarse(&api.base_url(), policy).await;
    assert_eq!(api.requests().len(), requests);
    retries(&messages)
        .iter()
        .map(|r| r.retry_delay_ms)
        .collect()
}

#[tokio::test(start_paused = true)]
async fn ts_02046_the_default_policy_under_persistent_overload() {
    let api = MockApi::start().await.unwrap();
    for _ in 0..11 {
        api.push(Response::error(529, "overloaded_error", "busy"));
    }
    let messages = coarse(&api.base_url(), None).await;
    assert_eq!(api.requests().len(), 11);
    let all = retries(&messages);
    assert_eq!(all.len(), 10);
    let bases = [
        1_000, 2_000, 4_000, 8_000, 16_000, 32_000, 32_000, 32_000, 32_000, 32_000,
    ];
    for (retry, base) in all.iter().zip(bases) {
        assert_eq!(retry.max_retries, 10);
        assert_from(retry.retry_delay_ms, base, 32_000);
    }
}

#[tokio::test(start_paused = true)]
async fn ts_02047_the_default_header_timeout_of_60_s() {
    let api = MockApi::start().await.unwrap();
    api.push(ok().header_delay(Duration::from_secs(61)));
    api.push(ok());
    let started = Instant::now();
    let messages = query_with(&api.base_url(), None).await;
    let elapsed = started.elapsed();
    assert_eq!(api.requests().len(), 2);
    let delay = Duration::from_millis(retries(&messages)[0].retry_delay_ms);
    assert_from(retries(&messages)[0].retry_delay_ms, 1_000, 32_000);
    let expected = Duration::from_secs(60) + delay;
    assert!(elapsed >= expected, "{elapsed:?} < {expected:?}");
    assert!(elapsed < expected + Duration::from_secs(1), "{elapsed:?}");
}

#[tokio::test(start_paused = true)]
async fn ts_02048_a_developer_set_policy() {
    let policy = RetryPolicy::default()
        .with_max_retries(3)
        .with_backoff(Duration::from_millis(200), Duration::from_millis(500))
        .with_header_timeout(Duration::from_secs(5));
    let api = MockApi::start().await.unwrap();
    for _ in 0..4 {
        api.push(Response::error(500, "api_error", "oops"));
    }
    let messages = query_with(&api.base_url(), Some(policy)).await;
    assert_eq!(api.requests().len(), 4);
    let all = retries(&messages);
    assert_eq!(all.len(), 3);
    for (retry, base) in all.iter().zip([200, 400, 500]) {
        assert_eq!(retry.max_retries, 3);
        assert_from(retry.retry_delay_ms, base, 500);
    }
}

#[tokio::test(start_paused = true)]
async fn ts_02049_each_failure_yields_an_assistant_error_message() {
    let one_retry = || Some(RetryPolicy::default().with_max_retries(1));
    let not_json = || {
        Response::raw(200, b"event: message_start\ndata: {not json\n\n")
            .header("content-type", "text/event-stream")
    };
    let rows: Vec<(Vec<Response>, AssistantErrorCategory, usize)> = vec![
        (
            vec![Response::error(400, "invalid_request_error", "bad")],
            AssistantErrorCategory::InvalidRequest,
            1,
        ),
        (
            vec![Response::error(
                401,
                "authentication_error",
                "invalid x-api-key",
            )],
            AssistantErrorCategory::AuthenticationFailed,
            1,
        ),
        (vec![not_json()], AssistantErrorCategory::Unknown, 1),
        (
            vec![
                Response::error(529, "overloaded_error", "busy"),
                Response::error(529, "overloaded_error", "busy"),
            ],
            AssistantErrorCategory::Overloaded,
            2,
        ),
    ];
    for (script, category, requests) in rows {
        let api = MockApi::start().await.unwrap();
        for response in script {
            api.push(response);
        }
        let messages = query_with(&api.base_url(), one_retry()).await;
        let error = messages.iter().find_map(|m| match m {
            Message::Assistant(a) => a.error.clone(),
            _ => None,
        });
        assert_eq!(error, Some(category.clone()), "{category:?}");
        assert_eq!(api.requests().len(), requests, "{category:?}");
    }
}

/// A response streamed in events, the first `keep` of them sent before the connection drops.
fn cut_stream(sse: &str, keep: usize) -> Response {
    Response::sse(sse).cut_after(keep)
}

#[tokio::test(start_paused = true)]
async fn ts_02052_a_connection_drop_after_the_first_complete_block() {
    let api = MockApi::start().await.unwrap();
    // message_start, content_block_start, the delta "Partial", content_block_stop: then the drop.
    let sse = text_response("msg_p", "Partial");
    assert!(split_events(&sse).len() > 4);
    api.push(cut_stream(&sse, 4));
    let messages = query_with(&api.base_url(), None).await;
    let assistants: Vec<_> = messages
        .iter()
        .filter_map(|m| match m {
            Message::Assistant(a) => Some(a.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(assistants.len(), 2, "{assistants:?}");
    assert!(format!("{:?}", assistants[0].message).contains("Partial"));
    assert!(assistants[0].error.is_none());
    assert!(assistants[1].error.is_some());
    assert_eq!(api.requests().len(), 1);
    assert_eq!(
        result_of(&messages).terminal_reason,
        Some(TerminalReason::ApiError)
    );
}

#[tokio::test(start_paused = true)]
async fn ts_02053_a_connection_drop_before_any_complete_block_is_retried() {
    let api = MockApi::start().await.unwrap();
    // message_start, content_block_start and one delta: then the drop.
    api.push(cut_stream(&text_response("msg_p", "Partial"), 3));
    api.push(ok());
    let messages = query_with(&api.base_url(), None).await;
    assert_eq!(api.requests().len(), 2);
    assert_eq!(result_of(&messages).subtype, ResultSubtype::Success);
}

#[tokio::test(start_paused = true)]
async fn ts_02071_a_maximum_of_0_retries_turns_retries_off() {
    let policy = RetryPolicy::default()
        .with_max_retries(0)
        .with_backoff(Duration::from_secs(1), Duration::from_secs(32))
        .with_header_timeout(Duration::from_secs(60));
    let api = MockApi::start().await.unwrap();
    api.push(Response::error(529, "overloaded_error", "busy"));
    let messages = query_with(&api.base_url(), Some(policy)).await;
    assert_eq!(api.requests().len(), 1);
    assert!(retries(&messages).is_empty());
    let result = result_of(&messages);
    assert_eq!(result.terminal_reason, Some(TerminalReason::ApiError));
    assert_eq!(result.api_error_status, Some(529));
}

#[tokio::test(start_paused = true)]
async fn ts_02083_jitter_never_takes_the_delay_above_the_32_s_maximum() {
    let bases = [1_000_u64, 2_000, 4_000, 8_000, 16_000];
    let mut any_jittered = false;
    for _ in 0..50 {
        let delays = persistent_overload(None, 11).await;
        assert_eq!(delays.len(), 10);
        assert!(delays.iter().all(|d| *d <= 32_000), "{delays:?}");
        assert!(delays[5..].iter().all(|d| *d == 32_000), "{delays:?}");
        assert!((16_000..=20_000).contains(&delays[4]), "{delays:?}");
        any_jittered |= delays[..5].iter().zip(bases).any(|(d, b)| *d > b);
    }
    assert!(
        any_jittered,
        "no delay of retries 1 to 5 was above its doubled base"
    );
}

// --- C001-T-125: an error event is not emitted (C001-TS-01114, critic CR-59) ------------------

#[tokio::test(start_paused = true)]
async fn ts_01114_an_error_event_of_the_response_stream_is_not_emitted() {
    let api = MockApi::start().await.unwrap();
    api.push(error_event_stream("overloaded_error"));
    api.push(ok());
    let options = against(&api.base_url(), "retry")
        .include_partial_messages(true)
        .build()
        .unwrap();
    let messages = virtual_time(run("Hi", options)).await;
    // Nothing is asserted on the stream events of request 1 before the failure (C001-REQ-0125).
    for message in &messages {
        if let Message::StreamEvent(e) = message {
            assert_ne!(e.event["type"], "error", "{:?}", e.event);
        }
    }
    assert_eq!(result_of(&messages).subtype, ResultSubtype::Success);
}
