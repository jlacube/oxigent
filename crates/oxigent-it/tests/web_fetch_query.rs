//! C001-TC-065 (C001-T-064), the scenarios that observe the query: C001-TS-0634 (a failed
//! secondary request; the query still ends with success), C001-TS-0640 (a cached page still needs
//! approval) and C001-TS-02094 (a redirect answer to the secondary request is not followed). The
//! tool-level rows of C001-TC-065 run in `oxigent-tools/tests/web_fetch_tool.rs`, which cannot
//! reach the facade.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};

use oxigent::PermissionDecision;
use oxigent_it::handlers::RecordingPermissionHandler;
use oxigent_it::mock_api::{MockApi, RecordedRequest, Response};
use oxigent_model::net::test_connector::{self, RecordingConnector};
use serde_json::{Value, json};
use support::{result_of, run, scrubbed_with, text_response, tool_call};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

struct Installed;

impl Installed {
    fn new(connector: RecordingConnector) -> Self {
        test_connector::install(Arc::new(connector));
        Self
    }
}

impl Drop for Installed {
    fn drop(&mut self) {
        test_connector::uninstall();
    }
}

const FAQ: &str = "http://docs.example.test/faq.txt";

/// The FAQ page server: "The answer is 42." as text/plain; counts the requests.
async fn faq_server() -> (SocketAddr, Arc<Mutex<usize>>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let count: Arc<Mutex<usize>> = Arc::default();
    let seen = Arc::clone(&count);
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let seen = Arc::clone(&seen);
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut chunk = [0u8; 1024];
                while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    match socket.read(&mut chunk).await {
                        Ok(0) | Err(_) => return,
                        Ok(n) => buf.extend_from_slice(&chunk[..n]),
                    }
                }
                *seen.lock().unwrap() += 1;
                let body = "The answer is 42.";
                let answer = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = socket.write_all(answer.as_bytes()).await;
            });
        }
    });
    (addr, count)
}

/// The connector: docs.example.test to the page server, and `mock-api` reachable.
fn connector(page: SocketAddr, api: SocketAddr) -> RecordingConnector {
    let ip: IpAddr = "192.0.2.10".parse().unwrap();
    RecordingConnector::new()
        .host("docs.example.test", &[ip])
        .route(SocketAddr::new(ip, 80), page)
        .route(api, api)
}

fn options(api: &MockApi, name: &str) -> oxigent::OptionsBuilder {
    scrubbed_with(name, &[("NO_PROXY", "127.0.0.1")])
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .tools(["WebFetch"])
}

fn call(id: &str, tool_use_id: &str) -> Response {
    Response::sse(&tool_call(
        id,
        tool_use_id,
        "WebFetch",
        &json!({"url": FAQ, "prompt": "What is the answer?"}),
    ))
}

/// The tool result block for `tool_use_id` in the agent-loop requests.
fn tool_result(requests: &[RecordedRequest], tool_use_id: &str) -> Value {
    requests
        .iter()
        .rev()
        .find_map(|r| {
            r.body["messages"].as_array()?.iter().rev().find_map(|m| {
                m["content"]
                    .as_array()?
                    .iter()
                    .find(|c| c["type"] == "tool_result" && c["tool_use_id"] == tool_use_id)
                    .cloned()
            })
        })
        .unwrap_or_else(|| panic!("a tool result for {tool_use_id}"))
}

/// The secondary requests: no tools, `max_tokens` 4096.
fn secondaries(requests: &[RecordedRequest]) -> usize {
    requests
        .iter()
        .filter(|r| r.body["max_tokens"] == 4096 && r.body.get("tools").is_none())
        .count()
}

#[tokio::test]
async fn ts_0634_a_failed_secondary_request() {
    let _serial = SERIAL.lock().await;
    let (page, _) = faq_server().await;
    let api = MockApi::start().await.unwrap();
    api.push(call("msg_1", "toolu_wf"));
    api.push(Response::error(
        400,
        "invalid_request_error",
        "bad secondary request",
    ));
    api.push(Response::sse(&text_response("msg_3", "done")));
    let _installed = Installed::new(connector(page, api.address()));
    let messages = run(
        "What is the answer?",
        options(&api, "0634")
            .allowed_tools(["WebFetch"])
            .build()
            .unwrap(),
    )
    .await;
    let result = tool_result(&api.requests(), "toolu_wf");
    assert_eq!(result["is_error"], true, "{result}");
    let text = result["content"].to_string();
    assert!(
        text.contains("secondary request") && text.contains("400"),
        "{text}"
    );
    let end = result_of(&messages);
    assert!(!end.is_error, "{end:?}");
}

#[tokio::test]
async fn ts_0640_a_cached_page_still_needs_approval() {
    let _serial = SERIAL.lock().await;
    let (page, count) = faq_server().await;
    let api = MockApi::start().await.unwrap();
    api.push(call("msg_1", "toolu_1"));
    api.push(Response::sse(&text_response("msg_2", "42")));
    api.push(call("msg_3", "toolu_2"));
    api.push(Response::sse(&text_response("msg_4", "done")));
    let _installed = Installed::new(connector(page, api.address()));
    let handler = RecordingPermissionHandler::new(Ok(PermissionDecision::Deny {
        message: "No second fetch.".to_owned(),
        interrupt: false,
    }))
    .then(Ok(PermissionDecision::allow()));
    let messages = run(
        "What is the answer?",
        options(&api, "0640")
            .can_use_tool(handler.clone())
            .build()
            .unwrap(),
    )
    .await;
    assert!(!result_of(&messages).is_error);
    assert_eq!(handler.calls().len(), 2, "both calls asked");
    assert_eq!(*count.lock().unwrap(), 1, "the page was retrieved once");
    let requests = api.requests();
    let first = tool_result(&requests, "toolu_1");
    assert!(first["content"].to_string().contains("42"), "{first}");
    let second = tool_result(&requests, "toolu_2");
    let text = second["content"].to_string();
    assert_eq!(second["is_error"], true, "{second}");
    assert!(text.contains("No second fetch."), "{text}");
    assert!(!text.contains("42"), "{text}");
    assert_eq!(secondaries(&requests), 1);
}

#[tokio::test]
async fn ts_02094_a_redirect_answer_to_the_secondary_request_is_not_followed() {
    let _serial = SERIAL.lock().await;
    let (page, _) = faq_server().await;
    let api = MockApi::start().await.unwrap();
    let other = MockApi::start().await.unwrap();
    api.push(call("msg_1", "toolu_wf"));
    api.push(
        Response::raw(302, b"").header("location", &format!("{}/v1/messages", other.base_url())),
    );
    api.push(Response::sse(&text_response("msg_3", "done")));
    let _installed =
        Installed::new(connector(page, api.address()).route(other.address(), other.address()));
    let messages = run(
        "Summarise the FAQ",
        options(&api, "02094")
            .allowed_tools(["WebFetch"])
            .build()
            .unwrap(),
    )
    .await;
    let requests = api.requests();
    assert_eq!(secondaries(&requests), 1);
    assert!(other.requests().is_empty(), "R received a request");
    let result = tool_result(&requests, "toolu_wf");
    assert_eq!(result["is_error"], true, "{result}");
    assert!(result["content"].to_string().contains("302"), "{result}");
    assert_eq!(requests.len(), 3, "the query goes on with the tool result");
    assert!(!result_of(&messages).is_error);
}
