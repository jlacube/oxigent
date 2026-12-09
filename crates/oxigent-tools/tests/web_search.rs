//! C001-T-065: the WebSearch tool (C001-REQ-0620 to C001-REQ-0626; C001-IF-012 §11) with the
//! mocked model client, which records each secondary request. The scenarios that observe the
//! agent-loop requests and the result message (C001-TS-0601, C001-TS-0602, C001-TS-0651, and
//! C001-TS-0648's result subtype) run through `query()` in `oxigent-it/tests/web_search.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::sync::Arc;

use oxigent_core::session::ledger::SecondaryLedger;
use oxigent_core::tools::dispatch::{CallContext, CallOutput, ToolHandler};
use oxigent_model::mock::{MockModelClient, Turn};
use oxigent_model::seam::{ModelFailure, RawEvent};
use oxigent_protocol::{SessionId, ToolErrorKind, ToolResultContent};
use oxigent_tools::web_search::WebSearchTool;
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

struct World {
    tool: WebSearchTool,
    model: Arc<MockModelClient>,
    ledger: Arc<SecondaryLedger>,
}

fn world() -> World {
    let model = Arc::new(MockModelClient::new());
    let ledger = Arc::new(SecondaryLedger::new());
    ledger.start_turn();
    let tool = WebSearchTool::new(model.clone(), Arc::clone(&ledger), "claude-start-model");
    World {
        tool,
        model,
        ledger,
    }
}

fn ctx() -> CallContext {
    CallContext {
        tool_use_id: "toolu_ws".into(),
        session_id: SessionId::new_random(),
        cwd: std::env::temp_dir(),
        cancel: CancellationToken::new(),
    }
}

async fn call(w: &World, input: Value) -> CallOutput {
    w.tool.call(input, ctx()).await.unwrap()
}

fn text(out: &CallOutput) -> String {
    out.content
        .iter()
        .filter_map(|c| match c {
            ToolResultContent::Text { text } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// A search response: the result block with `content`, a short text, and `searches` counted.
fn answer(content: Value, searches: u64) -> Turn {
    let ev = |name: &str, data: Value| RawEvent::new(name, data);
    Turn::stream()
        .event(ev("message_start", json!({"type": "message_start", "message": {"id": format!("msg_s{searches}{}", rand_id()), "type": "message", "role": "assistant", "model": "claude-start-model", "content": [], "usage": {"input_tokens": 300, "output_tokens": 1}}})))
        .event(ev("content_block_start", json!({"type": "content_block_start", "index": 0, "content_block": {"type": "server_tool_use", "id": "srvtoolu_1", "name": "web_search", "input": {}}})))
        .event(ev("content_block_stop", json!({"type": "content_block_stop", "index": 0})))
        .event(ev("content_block_start", json!({"type": "content_block_start", "index": 1, "content_block": {"type": "web_search_tool_result", "tool_use_id": "srvtoolu_1", "content": content}})))
        .event(ev("content_block_stop", json!({"type": "content_block_stop", "index": 1})))
        .event(ev("message_delta", json!({"type": "message_delta", "delta": {"stop_reason": "end_turn"}, "usage": {"output_tokens": 40, "server_tool_use": {"web_search_requests": searches}}})))
        .event(ev("message_stop", json!({"type": "message_stop"})))
}

fn rand_id() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    N.fetch_add(1, Ordering::SeqCst)
}

fn two_results() -> Value {
    json!([
        {"type": "web_search_result", "title": "Tokio", "url": "https://tokio.rs/", "encrypted_content": "ENC-AAA", "page_age": null},
        {"type": "web_search_result", "title": "async-std", "url": "https://async.rs/", "encrypted_content": "ENC-BBB"},
        {"type": "web_search_result", "title": "Tokio again", "url": "https://tokio.rs/", "encrypted_content": "ENC-CCC"}
    ])
}

/// The server-side tool declared in secondary request `n`.
fn declared(w: &World, n: usize) -> Value {
    w.model.requests()[n].body["tools"][0].clone()
}

#[tokio::test]
async fn web_search_two_results_ts_0641() {
    let w = world();
    w.model.push(answer(two_results(), 1));
    let out = call(&w, json!({"query": "rust async runtime"})).await;
    assert!(!out.is_error);
    assert_eq!(
        text(&out),
        "- Tokio — https://tokio.rs/\n- async-std — https://async.rs/"
    );
    assert!(!text(&out).contains("ENC-"));
    let requests = w.model.requests();
    assert_eq!(requests.len(), 1);
    assert!(requests[0].body.to_string().contains("rust async runtime"));
    assert_eq!(declared(&w, 0)["type"], "web_search_20250305");
    assert_eq!(declared(&w, 0)["name"], "web_search");
}

#[tokio::test]
async fn web_search_no_results_ts_0642() {
    let w = world();
    w.model.push(answer(json!([]), 1));
    let out = call(&w, json!({"query": "zzqqxx-no-hit"})).await;
    assert!(!out.is_error);
    assert!(
        !text(&out).contains("http") && !text(&out).contains("- "),
        "{}",
        text(&out)
    );
}

#[tokio::test]
async fn web_search_limit_and_domains_ts_0643_ts_0644() {
    for (input, allowed, blocked) in [
        (
            json!({"query": "serde derive", "allowed_domains": ["docs.rs", "crates.io"]}),
            Some(json!(["docs.rs", "crates.io"])),
            None,
        ),
        (
            json!({"query": "serde derive", "blocked_domains": ["pinterest.com"]}),
            None,
            Some(json!(["pinterest.com"])),
        ),
        (json!({"query": "serde derive"}), None, None),
    ] {
        let w = world();
        w.model.push(answer(json!([]), 1));
        call(&w, input).await;
        let tool = declared(&w, 0);
        assert_eq!(tool["max_uses"], 8);
        assert_eq!(tool.get("allowed_domains").cloned(), allowed);
        assert_eq!(tool.get("blocked_domains").cloned(), blocked);
    }
}

#[tokio::test]
async fn web_search_both_lists_are_refused_ts_0645() {
    let w = world();
    let out = call(
        &w,
        json!({"query": "serde derive", "allowed_domains": ["docs.rs"], "blocked_domains": ["pinterest.com"]}),
    )
    .await;
    assert!(out.is_error);
    assert!(w.model.requests().is_empty());
}

#[tokio::test]
async fn web_search_201_searches_and_the_next_turn_ts_0646_ts_0647() {
    let w = world();
    for _ in 0..201 {
        w.model.push(answer(json!([]), 1));
    }
    let calls = (0..201).map(|i| call(&w, json!({"query": format!("query {i}")})));
    let outs = futures_util::future::join_all(calls).await;
    assert_eq!(w.model.requests().len(), 200);
    let errors: Vec<&CallOutput> = outs.iter().filter(|o| o.is_error).collect();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].error_kind, Some(ToolErrorKind::LimitReached));
    assert_eq!(
        text(errors[0]),
        "Search limit of 200 calls per turn reached."
    );
    // The next turn starts the count again.
    w.ledger.start_turn();
    let out = call(&w, json!({"query": "next turn"})).await;
    assert!(!out.is_error, "{}", text(&out));
    assert!(
        w.model.requests()[200]
            .body
            .to_string()
            .contains("next turn")
    );
}

/// ERR-TOOL-020 (C001-T-018, Q-dod017obs-01): a URL in `<cause>` of a failed search request
/// shows its user info as `***@` (errors.md "URLs in texts", rule 2).
#[tokio::test]
async fn web_search_a_url_in_the_cause_masks_its_user_info() {
    let w = world();
    w.model.push(Turn::failure(ModelFailure::Connection {
        message:
            "error sending request for url (https://canary-user:canary-pass@gw.example/v1/messages)"
                .into(),
    }));
    let out = call(&w, json!({"query": "rust async runtime"})).await;
    let t = text(&out);
    assert_eq!(out.error_kind, Some(ToolErrorKind::NetworkFailure), "{t}");
    assert!(t.starts_with("The search request failed: "), "{t}");
    assert!(!t.contains("canary"), "{t}");
    assert!(t.contains("https://***@gw.example/v1/messages"), "{t}");
}

#[tokio::test]
async fn web_search_server_side_search_unavailable_ts_0648() {
    for message in [
        "web search is not enabled for this organization",
        "this model does not support the web search tool",
    ] {
        let w = world();
        w.model.push(Turn::failure(ModelFailure::Status {
            status: 400,
            retry_after: None,
            error_type: Some("invalid_request_error".into()),
            message: message.into(),
        }));
        let out = call(&w, json!({"query": "rust async runtime"})).await;
        assert!(out.is_error);
        assert_eq!(out.error_kind, Some(ToolErrorKind::ServerToolUnavailable));
        assert!(text(&out).contains(message), "{}", text(&out));
    }
}

#[tokio::test]
async fn web_search_uses_the_query_model_and_reports_usage_ts_0649() {
    let w = world();
    w.model.push(answer(json!([]), 1));
    w.model.push(answer(json!([]), 3));
    call(&w, json!({"query": "first"})).await;
    assert_eq!(w.model.requests()[0].model(), Some("claude-start-model"));
    w.ledger.set_model("claude-sonnet-5-5");
    call(&w, json!({"query": "second"})).await;
    assert_eq!(w.model.requests()[1].model(), Some("claude-sonnet-5-5"));
    let usage = w.ledger.drain();
    assert_eq!(usage.len(), 2);
    assert_eq!(usage[1].usage.web_search_requests, 3);
    assert_eq!(usage[1].usage.input_tokens, 300);
    assert_eq!(usage[1].usage.output_tokens, 40);
}

// ---- C001-T-131: error blocks and the pinned tool version (Q-websearcherr-01, Q-ratifycode-01) --

/// A search response holding one `web_search_tool_result` block per item of `contents`, in order.
fn answer_blocks(contents: &[Value], searches: u64) -> Turn {
    let ev = |name: &str, data: Value| RawEvent::new(name, data);
    let mut turn = Turn::stream()
        .event(ev("message_start", json!({"type": "message_start", "message": {"id": format!("msg_b{}", rand_id()), "type": "message", "role": "assistant", "model": "claude-start-model", "content": [], "usage": {"input_tokens": 300, "output_tokens": 1}}})));
    for (i, content) in contents.iter().enumerate() {
        turn = turn
            .event(ev("content_block_start", json!({"type": "content_block_start", "index": i, "content_block": {"type": "web_search_tool_result", "tool_use_id": format!("srvtoolu_{i}"), "content": content}})))
            .event(ev("content_block_stop", json!({"type": "content_block_stop", "index": i})));
    }
    turn.event(ev("message_delta", json!({"type": "message_delta", "delta": {"stop_reason": "end_turn"}, "usage": {"output_tokens": 40, "server_tool_use": {"web_search_requests": searches}}})))
        .event(ev("message_stop", json!({"type": "message_stop"})))
}

fn error_block(code: &str) -> Value {
    json!({"type": "web_search_tool_result_error", "error_code": code})
}

fn result(title: &str, url: &str) -> Value {
    json!({"type": "web_search_result", "title": title, "url": url, "encrypted_content": "ENC"})
}

#[tokio::test]
async fn web_search_answers_with_errors_and_results_ts_0690() {
    // Row 1: HTTP 400.
    let w = world();
    w.model.push(Turn::failure(ModelFailure::Status {
        status: 400,
        retry_after: None,
        error_type: Some("invalid_request_error".into()),
        message: "web search is not enabled for this organization".into(),
    }));
    let out = call(&w, json!({"query": "rust async runtime"})).await;
    assert_eq!(out.error_kind, Some(ToolErrorKind::ServerToolUnavailable));
    assert_eq!(
        text(&out),
        "Web search is unavailable: web search is not enabled for this organization"
    );
    // Rows 2 and 3: no result, so the first error code is a network failure.
    for (blocks, expected) in [
        (
            vec![error_block("unavailable")],
            "The search failed: unavailable",
        ),
        (
            vec![
                json!([]),
                error_block("too_many_requests"),
                error_block("max_uses_exceeded"),
            ],
            "The search failed: too_many_requests",
        ),
    ] {
        let w = world();
        w.model.push(answer_blocks(&blocks, 1));
        let out = call(&w, json!({"query": "rust async runtime"})).await;
        assert!(out.is_error, "{expected}");
        assert_eq!(
            out.error_kind,
            Some(ToolErrorKind::NetworkFailure),
            "{expected}"
        );
        assert_eq!(text(&out), expected);
    }
    // Rows 4 and 5: results in either order with an error block are kept.
    for (blocks, expected, absent) in [
        (
            vec![
                json!([
                    result("Tokio", "https://tokio.rs/"),
                    result("async-std", "https://async.rs/")
                ]),
                error_block("max_uses_exceeded"),
            ],
            "- Tokio — https://tokio.rs/\n- async-std — https://async.rs/",
            "max_uses_exceeded",
        ),
        (
            vec![
                error_block("too_many_requests"),
                json!([result("Tokio", "https://tokio.rs/")]),
            ],
            "- Tokio — https://tokio.rs/",
            "too_many_requests",
        ),
    ] {
        let w = world();
        w.model.push(answer_blocks(&blocks, 2));
        let out = call(&w, json!({"query": "rust async runtime"})).await;
        assert!(!out.is_error, "{}", text(&out));
        assert_eq!(text(&out), expected);
        assert!(!text(&out).contains(absent));
    }
}

#[tokio::test]
async fn web_search_counts_the_whole_response_after_an_error_block() {
    // C001-REQ-0627 (module level): the usage after an error block reaches the ledger.
    let w = world();
    w.model
        .push(answer_blocks(&[error_block("unavailable")], 2));
    call(&w, json!({"query": "rust async runtime"})).await;
    let usage = w.ledger.drain();
    assert_eq!(usage.len(), 1);
    assert_eq!(usage[0].usage.input_tokens, 300);
    assert_eq!(usage[0].usage.output_tokens, 40);
    assert_eq!(usage[0].usage.web_search_requests, 2);
}

#[tokio::test]
async fn web_search_declares_the_pinned_tool_version_ts_0692() {
    let w = world();
    w.model.push(answer(two_results(), 1));
    call(&w, json!({"query": "rust async runtime"})).await;
    let tools = w.model.requests()[0].body["tools"].clone();
    let tools = tools.as_array().expect("tools");
    assert_eq!(tools.len(), 1, "exactly one server-side tool");
    assert_eq!(tools[0]["type"], "web_search_20250305");
    assert_eq!(tools[0]["name"], "web_search");
}
