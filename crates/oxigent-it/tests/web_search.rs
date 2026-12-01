//! C001-T-065, the WebSearch scenarios that observe the query: C001-TS-0601 (web tools are client
//! tools), C001-TS-0602 (no server-side web tool even under bypassPermissions), C001-TS-0648 (the
//! query ends with success after an unavailable server-side search) and C001-TS-0651 (the usage of
//! a turn with one WebFetch and one WebSearch). `mock-api` plays the agent loop and the secondary
//! requests; the tool-level rows run in `oxigent-tools/tests/web_search.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use oxigent::PermissionMode;
use oxigent_it::mock_api::{MockApi, RecordedRequest, Response};
use oxigent_model::net::test_connector::{self, RecordingConnector};
use oxigent_model::table::ModelTable;
use oxigent_protocol::Usage;
use serde_json::{Value, json};
use support::{result_of, run, scrubbed_with, text_response, tool_calls};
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

fn sse(events: &[Value]) -> String {
    events
        .iter()
        .map(|e| {
            format!(
                "event: {}\ndata: {e}\n\n",
                e["type"].as_str().unwrap_or("x")
            )
        })
        .collect()
}

/// A text response from `model` reporting these token counts and searches.
fn reply(id: &str, model: &str, text: &str, input: u64, output: u64, searches: u64) -> String {
    sse(&[
        json!({"type": "message_start", "message": {"id": id, "type": "message", "role": "assistant",
            "model": model, "content": [], "stop_reason": null, "stop_sequence": null,
            "usage": {"input_tokens": input, "output_tokens": 1}}}),
        json!({"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
        json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": text}}),
        json!({"type": "content_block_stop", "index": 0}),
        json!({"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": null},
            "usage": {"output_tokens": output, "server_tool_use": {"web_search_requests": searches}}}),
        json!({"type": "message_stop"}),
    ])
}

/// A response from `model` calling WebFetch and WebSearch, with these token counts.
fn both_calls(model: &str, input: u64, output: u64) -> String {
    let calls = [
        (
            "toolu_f",
            "WebFetch",
            json!({"url": "http://docs.example.test/faq.txt", "prompt": "What is the answer?"}),
        ),
        (
            "toolu_s",
            "WebSearch",
            json!({"query": "rust async runtime"}),
        ),
    ];
    let mut events = vec![
        json!({"type": "message_start", "message": {"id": "msg_1", "type": "message",
        "role": "assistant", "model": model, "content": [], "stop_reason": null, "stop_sequence": null,
        "usage": {"input_tokens": input, "output_tokens": 1}}}),
    ];
    for (index, (id, name, input)) in calls.iter().enumerate() {
        events.push(
            json!({"type": "content_block_start", "index": index, "content_block":
            {"type": "tool_use", "id": id, "name": name, "input": {}}}),
        );
        events.push(json!({"type": "content_block_delta", "index": index,
            "delta": {"type": "input_json_delta", "partial_json": input.to_string()}}));
        events.push(json!({"type": "content_block_stop", "index": index}));
    }
    events.push(
        json!({"type": "message_delta", "delta": {"stop_reason": "tool_use", "stop_sequence": null},
        "usage": {"output_tokens": output}}),
    );
    events.push(json!({"type": "message_stop"}));
    sse(&events)
}

/// The FAQ page, answered after `delay` so the WebSearch request reaches `mock-api` first.
async fn faq_server(delay: Duration) -> SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut chunk = [0u8; 1024];
                while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    match socket.read(&mut chunk).await {
                        Ok(0) | Err(_) => return,
                        Ok(n) => buf.extend_from_slice(&chunk[..n]),
                    }
                }
                tokio::time::sleep(delay).await;
                let body = "The answer is 42.";
                let answer = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = socket.write_all(answer.as_bytes()).await;
            });
        }
    });
    addr
}

fn connector(page: SocketAddr, api: SocketAddr) -> RecordingConnector {
    let ip: IpAddr = "192.0.2.10".parse().unwrap();
    RecordingConnector::new()
        .host("docs.example.test", &[ip])
        .route(SocketAddr::new(ip, 80), page)
        .route(api, api)
}

/// The agent-loop requests: those that declare client tools.
fn agent_loop(requests: &[RecordedRequest]) -> Vec<&RecordedRequest> {
    requests
        .iter()
        .filter(|r| {
            r.body["tools"]
                .as_array()
                .is_some_and(|t| t.iter().any(|d| d.get("input_schema").is_some()))
        })
        .collect()
}

/// Whether a request declares a server-side web tool.
fn declares_server_web_tool(request: &RecordedRequest) -> bool {
    request.body["tools"].as_array().is_some_and(|tools| {
        tools.iter().any(|t| {
            t["type"]
                .as_str()
                .is_some_and(|ty| ty.starts_with("web_search") || ty.starts_with("web_fetch"))
        })
    })
}

#[tokio::test]
async fn ts_0601_web_tools_are_declared_as_client_tools() {
    let _serial = SERIAL.lock().await;
    let page = faq_server(Duration::from_millis(300)).await;
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&both_calls("claude-opus-5-5", 10, 5)));
    api.push(Response::sse(&reply(
        "msg_s",
        "claude-opus-5-5",
        "- Tokio — https://tokio.rs/",
        10,
        5,
        1,
    )));
    api.push(Response::sse(&text_response("msg_f", "42")));
    api.push(Response::sse(&text_response("msg_3", "done")));
    let _installed = Installed::new(connector(page, api.address()));
    // The default tool set of C001-T-066 offers both web tools; until then the selection names
    // them. Either way the agent loop declares them as client tools.
    let options = scrubbed_with("0601", &[("NO_PROXY", "127.0.0.1")])
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .tools(["WebFetch", "WebSearch"])
        .allowed_tools(["WebFetch", "WebSearch"])
        .build()
        .unwrap();
    let messages = run("Look it up", options).await;
    assert!(!result_of(&messages).is_error);
    let requests = api.requests();
    let loop_requests = agent_loop(&requests);
    assert_eq!(loop_requests.len(), 2);
    for r in &loop_requests {
        let names: Vec<&str> = r.body["tools"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|t| t.get("input_schema").is_some())
            .filter_map(|t| t["name"].as_str())
            .collect();
        assert!(
            names.contains(&"WebFetch") && names.contains(&"WebSearch"),
            "{names:?}"
        );
        assert!(!declares_server_web_tool(r));
    }
}

#[tokio::test]
async fn ts_0602_no_server_side_web_tool_under_bypass_permissions() {
    let _serial = SERIAL.lock().await;
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&tool_calls(
        "msg_1",
        &[(
            "toolu_s",
            "WebSearch",
            json!({"query": "rust async runtime"}),
        )],
        "tool_use",
    )));
    api.push(Response::sse(&reply(
        "msg_s",
        "claude-opus-5-5",
        "none",
        10,
        5,
        1,
    )));
    api.push(Response::sse(&text_response("msg_3", "done")));
    let _installed = Installed::new(RecordingConnector::new().route(api.address(), api.address()));
    let options = scrubbed_with("0602", &[("NO_PROXY", "127.0.0.1")])
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .tools(["WebSearch"])
        .permission_mode(PermissionMode::BypassPermissions)
        .allow_bypass_permissions(true)
        .build()
        .unwrap();
    let messages = run("Search", options).await;
    assert!(!result_of(&messages).is_error);
    let requests = api.requests();
    assert_eq!(requests.len(), 3);
    for r in agent_loop(&requests) {
        assert!(!declares_server_web_tool(r));
    }
    // Only the secondary request declares the server-side search tool.
    assert_eq!(
        requests
            .iter()
            .filter(|r| declares_server_web_tool(r))
            .count(),
        1
    );
}

#[tokio::test]
async fn ts_0648_the_query_ends_with_success_after_an_unavailable_search() {
    let _serial = SERIAL.lock().await;
    for message in [
        "web search is not enabled for this organization",
        "this model does not support the web search tool",
    ] {
        let api = MockApi::start().await.unwrap();
        api.push(Response::sse(&tool_calls(
            "msg_1",
            &[(
                "toolu_s",
                "WebSearch",
                json!({"query": "rust async runtime"}),
            )],
            "tool_use",
        )));
        api.push(Response::error(400, "invalid_request_error", message));
        api.push(Response::sse(&text_response("msg_3", "done")));
        let _installed =
            Installed::new(RecordingConnector::new().route(api.address(), api.address()));
        let options = scrubbed_with("0648", &[("NO_PROXY", "127.0.0.1")])
            .api_key("sk-test-0001")
            .base_url(api.base_url())
            .tools(["WebSearch"])
            .allowed_tools(["WebSearch"])
            .build()
            .unwrap();
        let messages = run("Search", options).await;
        let end = result_of(&messages);
        assert!(!end.is_error, "{end:?}");
        let last = &api.requests()[2].body;
        let result = last["messages"]
            .as_array()
            .unwrap()
            .iter()
            .rev()
            .find_map(|m| {
                m["content"]
                    .as_array()?
                    .iter()
                    .find(|c| c["type"] == "tool_result")
                    .cloned()
            })
            .unwrap();
        assert_eq!(result["is_error"], true);
        assert!(result["content"].to_string().contains(message), "{result}");
    }
}

#[tokio::test]
async fn ts_0651_usage_of_a_turn_with_one_web_fetch_and_one_web_search() {
    let _serial = SERIAL.lock().await;
    let table = ModelTable::release().unwrap();
    let m = table.default_model().to_owned();
    let h = table.resolve("haiku").to_owned();
    assert_ne!(m, h);
    let page = faq_server(Duration::from_millis(500)).await;
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&both_calls(&m, 1000, 100)));
    // WebSearch sends at once; WebFetch only after the page arrives 500 ms later.
    api.push(Response::sse(&reply(
        "msg_search",
        &m,
        "- Tokio — https://tokio.rs/",
        300,
        40,
        3,
    )));
    api.push(Response::sse(&reply("msg_fetch", &h, "42", 500, 50, 0)));
    api.push(Response::sse(&reply("msg_final", &m, "done", 1000, 100, 0)));
    let _installed = Installed::new(connector(page, api.address()));
    let options = scrubbed_with("0651", &[("NO_PROXY", "127.0.0.1")])
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .tools(["WebFetch", "WebSearch"])
        .allowed_tools(["WebFetch", "WebSearch"])
        .build()
        .unwrap();
    let messages = run("Look it up", options).await;
    let requests = api.requests();
    assert!(
        requests[1].body.get("tools").is_some(),
        "the search request came second"
    );
    let result = result_of(&messages);
    assert!(!result.is_error, "{result:?}");
    assert_eq!(
        (result.usage.input_tokens, result.usage.output_tokens),
        (2800, 290)
    );
    assert_eq!(result.usage.web_search_requests, 3);
    let mu = &result.model_usage[&m];
    let hu = &result.model_usage[&h];
    assert_eq!((mu.input_tokens, mu.output_tokens), (2300, 240));
    assert_eq!((hu.input_tokens, hu.output_tokens), (500, 50));
    let usage = |input, output, searches| {
        let mut u = Usage::default();
        u.input_tokens = input;
        u.output_tokens = output;
        u.web_search_requests = searches;
        u
    };
    let expected = oxigent_model::cost::cost_usd(table.prices(&m).unwrap(), &usage(2300, 240, 3))
        + oxigent_model::cost::cost_usd(table.prices(&h).unwrap(), &usage(500, 50, 0));
    assert!(
        (result.total_cost_usd - expected).abs() < 1e-9,
        "{} vs {expected}",
        result.total_cost_usd
    );
    assert!(hu.cost_usd > 0.0);
}
