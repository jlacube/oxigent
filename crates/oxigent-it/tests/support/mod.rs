//! Shared helpers of the `query()`-over-HTTP extensions of C001-T-115: a scrubbed options builder
//! pointed at the mock Messages API server, scripted responses and the "echo" tool.
#![allow(dead_code)]

use std::path::PathBuf;

use futures_util::StreamExt;
use oxigent::{Message, Options, OptionsBuilder, ResultMessage, ToolOutput, query};
use serde_json::{Value, json};

/// A fresh temporary directory, unique per call (tests of one binary run in parallel).
pub fn temp_dir(name: &str) -> PathBuf {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("oxigent-it-{}-{name}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

/// Options with the host's credential, base-URL and proxy variables emptied (an empty value
/// counts as not set), so the host environment cannot interfere.
pub fn scrubbed(name: &str) -> OptionsBuilder {
    Options::builder()
        .cwd(temp_dir(name))
        .env("ANTHROPIC_API_KEY", "")
        .env("ANTHROPIC_AUTH_TOKEN", "")
        .env("ANTHROPIC_BASE_URL", "")
        .env("HTTPS_PROXY", "")
        .env("https_proxy", "")
        .env("HTTP_PROXY", "")
        .env("http_proxy", "")
        .env("NO_PROXY", "")
}

/// [`scrubbed`] with an API key and the base-URL option set to `base_url`.
pub fn against(base_url: &str, name: &str) -> OptionsBuilder {
    scrubbed(name).api_key("sk-test-0001").base_url(base_url)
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

fn start(id: &str, model: &str) -> Value {
    json!({"type": "message_start", "message": {"id": id, "type": "message", "role": "assistant",
        "model": model, "content": [], "stop_reason": null, "stop_sequence": null,
        "usage": {"input_tokens": 10, "output_tokens": 1}}})
}

fn end(stop: &str) -> [Value; 2] {
    [
        json!({"type": "message_delta", "delta": {"stop_reason": stop, "stop_sequence": null},
            "usage": {"output_tokens": 5}}),
        json!({"type": "message_stop"}),
    ]
}

/// The "successful response": a text block with stop reason `end_turn`.
pub fn text_response(id: &str, text: &str) -> String {
    text_response_from(id, text, "claude-opus-5-5")
}

/// [`text_response`] reported by `model`.
pub fn text_response_from(id: &str, text: &str, model: &str) -> String {
    let mut events = vec![
        start(id, model),
        json!({"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
        json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": text}}),
        json!({"type": "content_block_stop", "index": 0}),
    ];
    events.extend(end("end_turn"));
    sse(&events)
}

/// An "echo" call with stop reason `tool_use`.
pub fn echo_call(id: &str, tool_use_id: &str, text: &str) -> String {
    tool_call(id, tool_use_id, "echo", &json!({"text": text}))
}

/// A call of tool `name` with `input` and stop reason `tool_use`.
pub fn tool_call(id: &str, tool_use_id: &str, name: &str, input: &Value) -> String {
    let mut events = vec![
        start(id, "claude-opus-5-5"),
        json!({"type": "content_block_start", "index": 0, "content_block":
            {"type": "tool_use", "id": tool_use_id, "name": name, "input": {}}}),
        json!({"type": "content_block_delta", "index": 0,
            "delta": {"type": "input_json_delta", "partial_json": input.to_string()}}),
        json!({"type": "content_block_stop", "index": 0}),
    ];
    events.extend(end("tool_use"));
    sse(&events)
}

/// The "echo" tool, allowed by a rule.
pub fn with_echo(builder: OptionsBuilder) -> OptionsBuilder {
    builder
        .custom_tool(oxigent::tool(
            "echo",
            "Echo the text",
            json!({"type": "object", "properties": {"text": {"type": "string"}}}),
            |input: Value, _ctx| async move {
                Ok(ToolOutput::text(input["text"].as_str().unwrap_or_default()))
            },
        ))
        .allowed_tools(["echo"])
}

/// Every message of a query, each one checked to be `Ok`.
pub async fn run(prompt: &str, options: Options) -> Vec<Message> {
    query(prompt, options)
        .map(|m| m.expect("message"))
        .collect()
        .await
}

/// The result message, which comes last.
pub fn result_of(messages: &[Message]) -> &ResultMessage {
    match messages.last() {
        Some(Message::Result(result)) => result,
        other => panic!("a result last: {other:?}"),
    }
}

/// Whether the stream holds an API retry message.
pub fn has_retry(messages: &[Message]) -> bool {
    messages
        .iter()
        .any(|m| matches!(m, Message::System(oxigent::SystemMessage::ApiRetry(_))))
}
