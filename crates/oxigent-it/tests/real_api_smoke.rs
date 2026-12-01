//! C001-T-105: opt-in smoke tests against the real Messages API (C001-RISK-007), ignored unless run
//! with `--ignored real_api_` and an `ANTHROPIC_API_KEY` in the environment. The key is read by
//! the SDK from the environment and never printed.
//!
//! Each test runs one `query()` with partial messages on, so every raw event reaches the test as a
//! stream-event message. It records the raw event types (and delta types) in
//! `target/real-api-events.jsonl`. It fails on a request the API rejects, on an error result, or
//! on an event or delta type that neither the client nor the `sse` fixtures of C001-T-012 know.
//! The log holds event types and shapes only: no header, no key.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::collections::BTreeSet;
use std::io::Write;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use futures_util::StreamExt;
use oxigent::{Message, Options, ResultSubtype, ToolOutput, query, tool};
use oxigent_it::mock_api::{fixtures, split_events};
use serde_json::{Value, json};

/// Event types the model client handles (C001-IF-014 §6).
const KNOWN_EVENTS: [&str; 8] = [
    "message_start",
    "content_block_start",
    "content_block_delta",
    "content_block_stop",
    "message_delta",
    "message_stop",
    "ping",
    "error",
];

/// Delta types the stream assembler handles.
const KNOWN_DELTAS: [&str; 5] = [
    "text_delta",
    "input_json_delta",
    "thinking_delta",
    "signature_delta",
    "citations_delta",
];

/// The event and delta types of the `sse` fixtures of the mock server.
fn fixture_types() -> BTreeSet<String> {
    let mut types = BTreeSet::new();
    for (_, sse) in fixtures::ALL {
        for event in split_events(sse) {
            for line in event.lines() {
                if let Some(data) = line.strip_prefix("data: ")
                    && let Ok(value) = serde_json::from_str::<Value>(data)
                {
                    types.extend(types_of(&value));
                }
            }
        }
    }
    types
}

/// The type of an event and, for a delta or block start, the type of its delta or block.
fn types_of(event: &Value) -> Vec<String> {
    let mut types = Vec::new();
    if let Some(kind) = event["type"].as_str() {
        types.push(kind.to_owned());
    }
    for inner in ["delta", "content_block"] {
        if let Some(kind) = event[inner]["type"].as_str() {
            types.push(format!("{inner}:{kind}"));
        }
    }
    types
}

fn options() -> oxigent::OptionsBuilder {
    assert!(
        std::env::var("ANTHROPIC_API_KEY").is_ok_and(|k| !k.is_empty()),
        "set ANTHROPIC_API_KEY to run the real-API smoke tests"
    );
    Options::builder()
        .cwd(std::env::temp_dir())
        .include_partial_messages(true)
}

/// Runs the query, logs its event types under `name` and checks them.
async fn run_and_check(name: &str, prompt: &str, options: Options) -> Vec<Message> {
    let mut messages = Vec::new();
    let mut stream = query(prompt, options);
    while let Some(item) = stream.next().await {
        messages.push(item.unwrap_or_else(|e| panic!("{name}: {e}")));
    }
    let mut seen = BTreeSet::new();
    for message in &messages {
        if let Message::StreamEvent(event) = message {
            seen.extend(types_of(&event.event));
        }
    }
    let log =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/real-api-events.jsonl");
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log)
    {
        let _ = writeln!(file, "{}", json!({"test": name, "types": seen}));
    }
    let fixtures = fixture_types();
    for kind in &seen {
        let bare = kind.rsplit(':').next().unwrap_or(kind);
        let known = KNOWN_EVENTS.contains(&bare) || KNOWN_DELTAS.contains(&bare);
        assert!(
            known || fixtures.contains(kind),
            "{name}: event type {kind} is neither handled nor in the sse fixtures"
        );
        if !fixtures.contains(kind) {
            eprintln!(
                "{name}: {kind} is handled but missing from the sse fixtures: a mock drift to raise as a defect"
            );
        }
    }
    match messages.last() {
        Some(Message::Result(result)) => {
            assert_eq!(result.subtype, ResultSubtype::Success, "{name}: {result:?}");
            assert!(!result.is_error, "{name}: {:?}", result.errors);
        }
        other => panic!("{name}: the stream ends with a result: {other:?}"),
    }
    messages
}

#[tokio::test]
#[ignore = "real-api"]
async fn real_api_one_text_turn() {
    run_and_check(
        "text",
        "Reply with the single word: pong",
        options().build().unwrap(),
    )
    .await;
}

#[tokio::test]
#[ignore = "real-api"]
async fn real_api_one_custom_tool_round() {
    let runs = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&runs);
    let lookup = tool(
        "get_order_status",
        "Returns the shipping status of an order.",
        json!({"type": "object", "properties": {"order_id": {"type": "integer"}}, "required": ["order_id"]}),
        move |input: Value, _ctx| {
            counter.fetch_add(1, Ordering::SeqCst);
            async move {
                Ok(ToolOutput::text(format!(
                    "order {} shipped",
                    input["order_id"]
                )))
            }
        },
    );
    let options = options()
        .custom_tool(lookup)
        .allowed_tools(["get_order_status"])
        .build()
        .unwrap();
    run_and_check(
        "tool",
        "Use the get_order_status tool for order 7, then tell me its status in one sentence.",
        options,
    )
    .await;
    assert!(runs.load(Ordering::SeqCst) >= 1, "the tool ran");
}

/// C001-T-065 (C001-AS-04 check): one WebSearch call whose secondary request declares the
/// server-side web search tool against the real API. It fails when the account has no
/// server-side search, which is the outcome to report to P-01 against C001-AS-04.
#[tokio::test]
#[ignore = "real-api"]
async fn real_api_web_search() {
    let messages = run_and_check(
        "web_search",
        "Use the WebSearch tool once with the query \"rust tokio runtime\", then reply with the \
         title of the first result only.",
        options()
            .tools(["WebSearch"])
            .allowed_tools(["WebSearch"])
            .build()
            .unwrap(),
    )
    .await;
    let Some(Message::Result(result)) = messages.last() else {
        panic!("a result last")
    };
    assert!(
        result.usage.web_search_requests >= 1,
        "no server-side search ran (C001-AS-04: server-side search unavailable to the account?): {result:?}"
    );
}
