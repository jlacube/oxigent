//! The HTTPS model client against the mock Messages API server and the recording proxy
//! (C001-T-013). Module-level checks of the transport: headers, body, events, failures, redirect
//! policy none, the header timeout on a paused clock, and proxy selection. The C001-TC-011
//! scenarios run in the C001-T-115 extension (`http_client.rs`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::sync::Arc;
use std::time::Duration;

use futures_util::StreamExt;
use oxigent_it::mock_api::{MockApi, Response, fixtures, split_events};
use oxigent_it::recording_proxy::RecordingProxy;
use oxigent_model::auth::Credential;
use oxigent_model::http::{HttpModelClient, HttpSettings};
use oxigent_model::proxy::ProxyRules;
use oxigent_model::seam::{
    EventStream, FailureClass, ModelClient, ModelFailure, ModelRequest, RawEvent,
};
use serde_json::json;
use tokio_util::sync::CancellationToken;

fn client(base: &str, env: &[(&str, &str)], credential: Credential) -> HttpModelClient {
    let mut merged: Vec<(&str, &str)> = vec![("ANTHROPIC_BASE_URL", base)];
    merged.extend_from_slice(env);
    let settings = HttpSettings::from_environment(None, &merged, credential).expect("settings");
    HttpModelClient::new(settings).expect("client")
}

fn key() -> Credential {
    Credential::ApiKey("sk-ant-test-secret".to_owned())
}

fn request() -> ModelRequest {
    ModelRequest::new(
        json!({"model": "claude-opus-5-5", "max_tokens": 64, "stream": true,
                             "messages": [{"role": "user", "content": "Hi"}]}),
    )
}

async fn drain(mut stream: EventStream) -> Vec<Result<RawEvent, ModelFailure>> {
    let mut items = Vec::new();
    while let Some(item) = stream.next().await {
        items.push(item);
    }
    items
}

#[tokio::test]
async fn transport_sends_headers_and_body_and_streams_every_event() {
    let api = MockApi::start().await.expect("mock api");
    api.push(Response::sse(fixtures::UNKNOWN_EVENTS));
    let client = client(&api.base_url(), &[], key());
    let stream = client
        .send(request(), CancellationToken::new())
        .await
        .expect("stream");
    let events: Vec<String> = drain(stream)
        .await
        .into_iter()
        .map(|e| e.expect("event").event)
        .collect();
    assert_eq!(events.len(), split_events(fixtures::UNKNOWN_EVENTS).len());
    assert!(events.contains(&"future_event".to_owned()));

    let recorded = &api.requests()[0];
    assert_eq!(recorded.method, "POST");
    assert_eq!(recorded.path, "/v1/messages");
    assert_eq!(recorded.header("x-api-key"), Some("sk-ant-test-secret"));
    assert_eq!(recorded.header("authorization"), None);
    assert_eq!(recorded.header("anthropic-version"), Some("2023-06-01"));
    assert_eq!(recorded.header("accept"), Some("text/event-stream"));
    assert_eq!(recorded.header("content-type"), Some("application/json"));
    assert!(
        recorded
            .header("user-agent")
            .is_some_and(|u| u.starts_with("oxigent/"))
    );
    assert_eq!(recorded.header("anthropic-beta"), None);
    assert_eq!(recorded.body, request().body);
}

#[tokio::test]
async fn transport_bearer_token_goes_to_authorization() {
    let api = MockApi::start().await.expect("mock api");
    api.push(Response::sse(fixtures::TEXT));
    let client = client(
        &api.base_url(),
        &[],
        Credential::BearerToken("oauth-tok".to_owned()),
    );
    let _ = drain(
        client
            .send(request(), CancellationToken::new())
            .await
            .expect("stream"),
    )
    .await;
    let recorded = &api.requests()[0];
    assert_eq!(recorded.header("authorization"), Some("Bearer oauth-tok"));
    assert_eq!(recorded.header("x-api-key"), None);
}

#[tokio::test]
async fn transport_status_failures_carry_status_retry_after_and_error_type() {
    let api = MockApi::start().await.expect("mock api");
    api.push(Response::error(529, "overloaded_error", "Overloaded").header("retry-after", "3"));
    api.push(Response::error(
        400,
        "invalid_request_error",
        "prompt is too long: 300000 tokens",
    ));
    let client = client(&api.base_url(), &[], key());
    let busy = client
        .send(request(), CancellationToken::new())
        .await
        .err()
        .expect("529");
    assert_eq!(
        busy,
        ModelFailure::Status {
            status: 529,
            retry_after: Some("3".to_owned()),
            error_type: Some("overloaded_error".to_owned()),
            message: "Overloaded".to_owned(),
        }
    );
    assert_eq!(busy.class(), FailureClass::Retryable);
    let long = client
        .send(request(), CancellationToken::new())
        .await
        .err()
        .expect("400");
    assert_eq!(long.class(), FailureClass::PromptTooLong);
}

#[tokio::test]
async fn transport_follows_no_redirect() {
    let api = MockApi::start().await.expect("mock api");
    let elsewhere = MockApi::start().await.expect("second server");
    for status in [301, 302, 307, 308] {
        api.push(
            Response::json(status, &json!({}))
                .header("location", &format!("{}/v1/messages", elsewhere.base_url())),
        );
    }
    let client = client(&api.base_url(), &[], key());
    for status in [301, 302, 307, 308] {
        let failure = client
            .send(request(), CancellationToken::new())
            .await
            .err()
            .expect("3xx");
        assert!(matches!(failure, ModelFailure::Status { status: s, .. } if s == status));
        assert_eq!(failure.class(), FailureClass::Redirect);
    }
    assert_eq!(api.requests().len(), 4);
    assert!(
        elsewhere.requests().is_empty(),
        "no request to the Location"
    );
}

#[tokio::test]
async fn transport_stream_error_event_and_cut_stream() {
    let api = MockApi::start().await.expect("mock api");
    api.push(Response::sse(fixtures::ERROR_OVERLOADED));
    api.push(Response::sse(fixtures::TEXT).cut_after(3));
    let client = client(&api.base_url(), &[], key());

    let items = drain(
        client
            .send(request(), CancellationToken::new())
            .await
            .expect("stream"),
    )
    .await;
    assert_eq!(items.len(), 2);
    assert!(items[0].is_ok());
    let failure = items[1].clone().expect_err("stream error");
    assert_eq!(
        failure,
        ModelFailure::StreamError {
            error_type: "overloaded_error".to_owned(),
            message: "Overloaded".to_owned(),
        }
    );
    assert_eq!(failure.class(), FailureClass::Retryable);

    let items = drain(
        client
            .send(request(), CancellationToken::new())
            .await
            .expect("stream"),
    )
    .await;
    assert_eq!(items.iter().filter(|i| i.is_ok()).count(), 3);
    assert!(matches!(
        items.last(),
        Some(Err(ModelFailure::Connection { .. }))
    ));
}

/// ERR-API-008 (C001-T-018, Q-dod017obs-01): a connection failure whose text names the request
/// URL shows its user info as `***@` (errors.md "URLs in texts", rule 2), in the failure and in the
/// settings' Debug text.
#[tokio::test]
async fn transport_a_connection_failure_masks_the_user_info_of_its_url() {
    // A port nothing listens on: bound, then released.
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let base = format!("http://canary-user:canary-pass@127.0.0.1:{port}");
    let settings =
        HttpSettings::from_environment(None, &[("ANTHROPIC_BASE_URL", base.as_str())], key())
            .expect("settings");
    let debug = format!("{settings:?}");
    assert!(!debug.contains("canary"), "{debug}");
    assert!(debug.contains("***@127.0.0.1"), "{debug}");
    let client = HttpModelClient::new(settings).expect("client");
    let failure = match client.send(request(), CancellationToken::new()).await {
        Err(failure) => failure,
        Ok(stream) => drain(stream)
            .await
            .into_iter()
            .find_map(Result::err)
            .expect("a failure"),
    };
    let ModelFailure::Connection { message } = &failure else {
        panic!("a connection failure: {failure:?}");
    };
    let texts = format!("{message} | {failure} | {failure:?}");
    assert!(!texts.contains("canary"), "{texts}");
    assert!(!texts.contains('@') || texts.contains("***@"), "{texts}");
}

#[tokio::test(start_paused = true)]
async fn transport_header_timeout_on_a_paused_clock() {
    let api = MockApi::start().await.expect("mock api");
    api.push(Response::sse(fixtures::TEXT).header_delay(Duration::from_secs(120)));
    let client = client(&api.base_url(), &[], key());
    let started = tokio::time::Instant::now();
    let failure = client
        .send(request(), CancellationToken::new())
        .await
        .err()
        .expect("timeout");
    assert_eq!(failure, ModelFailure::HeaderTimeout);
    assert_eq!(started.elapsed(), Duration::from_secs(60));
}

#[tokio::test]
async fn transport_cancellation_ends_a_pending_call() {
    let api = MockApi::start().await.expect("mock api");
    api.push(Response::sse(fixtures::TEXT).header_delay(Duration::from_secs(30)));
    let client = Arc::new(client(&api.base_url(), &[], key()));
    let cancel = CancellationToken::new();
    let trigger = cancel.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(100)).await;
        trigger.cancel();
    });
    let started = std::time::Instant::now();
    let failure = client
        .send(request(), cancel)
        .await
        .err()
        .expect("cancelled");
    assert_eq!(failure, ModelFailure::Cancelled);
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[tokio::test]
async fn transport_uses_the_proxy_rules_and_no_proxy() {
    let api = MockApi::start().await.expect("mock api");
    let proxy = RecordingProxy::start().expect("proxy");
    let base = api.base_url();
    let via_proxy = client(&base, &[("HTTP_PROXY", &proxy.url())], key());
    let failure = via_proxy
        .send(request(), CancellationToken::new())
        .await
        .err()
        .expect("refused");
    assert!(
        matches!(failure, ModelFailure::Status { status: 403, .. }),
        "{failure:?}"
    );
    let seen = proxy.requests();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].method, "POST");
    assert_eq!(seen[0].target, format!("{base}/v1/messages"));
    assert!(
        api.requests().is_empty(),
        "the request went to the proxy only"
    );

    api.push(Response::sse(fixtures::TEXT));
    let direct = client(
        &base,
        &[("HTTP_PROXY", &proxy.url()), ("NO_PROXY", "127.0.0.1")],
        key(),
    );
    let _ = drain(
        direct
            .send(request(), CancellationToken::new())
            .await
            .expect("direct"),
    )
    .await;
    assert_eq!(api.requests().len(), 1);
    assert_eq!(proxy.requests().len(), 1);

    // A rebuild with other rules after a turn-start reload (C001-REQ-0836).
    api.push(Response::sse(fixtures::TEXT));
    let rebuilt = via_proxy.with_proxy(ProxyRules::none()).expect("rebuild");
    let _ = drain(
        rebuilt
            .send(request(), CancellationToken::new())
            .await
            .expect("direct"),
    )
    .await;
    assert_eq!(api.requests().len(), 2);
}
