//! Self-test part of C001-TC-010 (C001-T-012): scripting, recording, fixtures, delays on a paused
//! clock, and cut streams.

use std::time::Duration;

use http_body_util::{BodyExt, Full};
use hyper::client::conn::http1;
use hyper_util::rt::TokioIo;
use tokio::time::Instant;

use super::*;

/// What a client saw: the status, the headers, the body bytes received, and whether the body
/// ended with an error (a cut connection).
struct Seen {
    status: u16,
    headers: Vec<(String, String)>,
    body: String,
    cut: bool,
}

impl Seen {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }
}

async fn post(api: &MockApi, path: &str, body: &Value) -> Seen {
    let socket = tokio::net::TcpStream::connect(api.address())
        .await
        .expect("connect");
    let (mut sender, connection) = http1::handshake(TokioIo::new(socket))
        .await
        .expect("handshake");
    tokio::spawn(connection);
    let request = Request::post(path)
        .header("host", api.address().to_string())
        .header("content-type", "application/json")
        .header("x-api-key", "sk-test-secret")
        .header("anthropic-version", "2023-06-01")
        .body(Full::new(Bytes::from(body.to_string())))
        .expect("request");
    let response = sender
        .send_request(request)
        .await
        .expect("response headers");
    let status = response.status().as_u16();
    let headers = response
        .headers()
        .iter()
        .map(|(n, v)| {
            (
                n.as_str().to_owned(),
                v.to_str().unwrap_or_default().to_owned(),
            )
        })
        .collect();
    let mut incoming = response.into_body();
    let mut bytes = Vec::new();
    let mut cut = false;
    while let Some(frame) = incoming.frame().await {
        match frame {
            Ok(frame) => {
                if let Some(data) = frame.data_ref() {
                    bytes.extend_from_slice(data);
                }
            }
            Err(_) => {
                cut = true;
                break;
            }
        }
    }
    Seen {
        status,
        headers,
        body: String::from_utf8(bytes).expect("UTF-8"),
        cut,
    }
}

fn messages_body() -> Value {
    json!({"model": "claude-opus-5-5", "max_tokens": 64, "stream": true,
           "messages": [{"role": "user", "content": "Hi"}]})
}

#[tokio::test]
async fn mock_api_serves_every_fixture_unchanged() {
    let api = MockApi::start().await.expect("binds");
    for (_, fixture) in fixtures::ALL {
        api.push(Response::sse(fixture));
    }
    for (name, fixture) in fixtures::ALL {
        let seen = post(&api, "/v1/messages", &messages_body()).await;
        assert_eq!(seen.status, 200, "{name}");
        assert_eq!(
            seen.header("content-type"),
            Some("text/event-stream"),
            "{name}"
        );
        assert_eq!(seen.body, fixture, "{name}");
        assert!(!seen.cut, "{name}");
    }
    assert_eq!(api.remaining(), 0);
}

#[test]
fn mock_api_fixtures_hold_the_documented_event_types() {
    let events_of = |sse: &str| -> Vec<String> {
        split_events(sse)
            .iter()
            .map(|e| {
                e.lines()
                    .next()
                    .unwrap_or_default()
                    .trim_start_matches("event: ")
                    .to_owned()
            })
            .collect()
    };
    for (name, fixture) in fixtures::ALL {
        for event in split_events(fixture) {
            let data = event
                .lines()
                .nth(1)
                .expect("data line")
                .trim_start_matches("data: ");
            let value: Value = serde_json::from_str(data).unwrap_or_else(|e| panic!("{name}: {e}"));
            let kind = event
                .lines()
                .next()
                .expect("event line")
                .trim_start_matches("event: ");
            assert_eq!(value["type"], kind, "{name}: event name matches data.type");
        }
    }
    assert!(events_of(fixtures::TEXT).contains(&"ping".to_owned()));
    assert!(events_of(fixtures::UNKNOWN_EVENTS).contains(&"future_event".to_owned()));
    assert!(fixtures::UNKNOWN_EVENTS.contains("future_delta"));
    assert!(fixtures::UNKNOWN_EVENTS.contains("future_block"));
    assert!(fixtures::TOOL_USE.contains("input_json_delta"));
    assert!(fixtures::THINKING.contains("signature_delta"));
    assert!(fixtures::REFUSAL.contains(r#""stop_reason":"refusal""#));
    assert!(fixtures::MAX_TOKENS.contains(r#""stop_reason":"max_tokens""#));
    assert!(!fixtures::CUT.contains("message_stop"));
    assert!(events_of(fixtures::ERROR_OVERLOADED).contains(&"error".to_owned()));
}

#[tokio::test]
async fn mock_api_records_each_request() {
    let api = MockApi::start().await.expect("binds");
    api.push(Response::sse(fixtures::TEXT));
    let _ = post(&api, "/v1/messages", &messages_body()).await;
    let requests = api.requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/v1/messages");
    assert_eq!(request.header("X-Api-Key"), Some("sk-test-secret"));
    assert_eq!(request.header("anthropic-version"), Some("2023-06-01"));
    assert_eq!(request.body, messages_body());
}

#[tokio::test]
async fn mock_api_scripts_statuses_headers_and_error_bodies() {
    let api = MockApi::start().await.expect("binds");
    api.push(Response::error(529, "overloaded_error", "Overloaded").header("retry-after", "3"));
    api.push(Response::raw(500, b"not json"));
    api.push(Response::json(200, &json!({"ok": true})));
    let busy = post(&api, "/v1/messages", &messages_body()).await;
    assert_eq!(busy.status, 529);
    assert_eq!(busy.header("retry-after"), Some("3"));
    let error: Value = serde_json::from_str(&busy.body).expect("JSON error body");
    assert_eq!(error["error"]["type"], "overloaded_error");
    let raw = post(&api, "/v1/messages", &messages_body()).await;
    assert_eq!((raw.status, raw.body.as_str()), (500, "not json"));
    let ok = post(&api, "/v1/messages", &messages_body()).await;
    assert_eq!(ok.status, 200);
}

#[tokio::test]
async fn mock_api_unknown_route_and_exhausted_script() {
    let api = MockApi::start().await.expect("binds");
    let unknown = post(&api, "/v1/other", &json!({})).await;
    assert_eq!(unknown.status, 404);
    let exhausted = post(&api, "/v1/messages", &messages_body()).await;
    assert_eq!(exhausted.status, 500);
    assert!(exhausted.body.contains("no scripted response left"));
    assert_eq!(api.requests().len(), 2);
}

#[tokio::test(start_paused = true)]
async fn mock_api_delays_advance_on_a_paused_clock() {
    let api = MockApi::start().await.expect("binds");
    let events = split_events(fixtures::TEXT).len() as u32;
    api.push(
        Response::sse(fixtures::TEXT)
            .header_delay(Duration::from_secs(45))
            .event_delay(Duration::from_secs(2)),
    );
    let started = Instant::now();
    let seen = post(&api, "/v1/messages", &messages_body()).await;
    assert_eq!(seen.body, fixtures::TEXT);
    assert_eq!(
        started.elapsed(),
        Duration::from_secs(45) + Duration::from_secs(2) * events
    );
}

#[tokio::test]
async fn mock_api_cut_stream_drops_the_connection_mid_body() {
    let api = MockApi::start().await.expect("binds");
    api.push(Response::sse(fixtures::TEXT).cut_after(2));
    let seen = post(&api, "/v1/messages", &messages_body()).await;
    assert_eq!(seen.status, 200);
    assert!(seen.cut, "the body ends with a connection error");
    let expected: String = split_events(fixtures::TEXT).into_iter().take(2).collect();
    assert_eq!(seen.body, expected);

    // A cut after the last event still drops the connection instead of ending the body.
    api.push(Response::sse(fixtures::CUT).cut_after(usize::MAX));
    let seen = post(&api, "/v1/messages", &messages_body()).await;
    assert_eq!(seen.body, fixtures::CUT);
    assert!(seen.cut);
}
