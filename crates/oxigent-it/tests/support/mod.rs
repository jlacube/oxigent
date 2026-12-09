//! Shared helpers of the `query()`-over-HTTP extensions of C001-T-115: a scrubbed options builder
//! pointed at the mock Messages API server, scripted responses and the "echo" tool.
#![allow(dead_code)]

pub mod calls;
// `lock_watch.rs` (Linux) is declared by the test files that use it, with `#[path]`: this module
// is also included by tests of the `oxigent` crate, which has no `nix` dev-dependency.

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

/// The host variables a test's query must not read: credential, base-URL and proxy variables.
pub const SCRUBBED: [&str; 8] = [
    "ANTHROPIC_API_KEY",
    "ANTHROPIC_AUTH_TOKEN",
    "ANTHROPIC_BASE_URL",
    "HTTPS_PROXY",
    "https_proxy",
    "HTTP_PROXY",
    "http_proxy",
    "NO_PROXY",
];

/// Options with the host's credential, base-URL and proxy variables emptied (an empty value
/// counts as not set), so the host environment cannot interfere. The empty values go in the
/// `env` key of the programmatic settings, which the runtime reads for its own configuration;
/// the `env` option does not reach it (C001-IF-001 §11).
pub fn scrubbed(name: &str) -> OptionsBuilder {
    scrubbed_with(name, &[])
}

/// [`scrubbed`] with the variables `env` set as the process environment would set them (through
/// the `env` settings key); a set name replaces the scrubbed entries of the same name in any
/// letter case.
pub fn scrubbed_with(name: &str, env: &[(&str, &str)]) -> OptionsBuilder {
    let mut vars = serde_json::Map::new();
    for var in SCRUBBED {
        if !env.iter().any(|(k, _)| k.eq_ignore_ascii_case(var)) {
            vars.insert(var.to_owned(), json!(""));
        }
    }
    for (k, v) in env {
        vars.insert((*k).to_owned(), json!(v));
    }
    Options::builder()
        .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
        .persist_session(false)
        .cwd(temp_dir(name))
        .settings_json(json!({"env": vars}).to_string())
}

/// [`against`] with the variables `env` (see [`scrubbed_with`]).
pub fn against_with(base_url: &str, name: &str, env: &[(&str, &str)]) -> OptionsBuilder {
    scrubbed_with(name, env)
        .api_key("sk-test-0001")
        .base_url(base_url)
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
    text_reply(id, text, model, "end_turn")
}

/// A text response reported by `model` with stop reason `stop`.
pub fn text_reply(id: &str, text: &str, model: &str, stop: &str) -> String {
    let mut events = vec![
        start(id, model),
        json!({"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
        json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": text}}),
        json!({"type": "content_block_stop", "index": 0}),
    ];
    events.extend(end(stop));
    sse(&events)
}

/// An "echo" call with stop reason `tool_use`.
pub fn echo_call(id: &str, tool_use_id: &str, text: &str) -> String {
    tool_call(id, tool_use_id, "echo", &json!({"text": text}))
}

/// A call of tool `name` with `input` and stop reason `tool_use`.
pub fn tool_call(id: &str, tool_use_id: &str, name: &str, input: &Value) -> String {
    tool_calls(id, &[(tool_use_id, name, input.clone())], "tool_use")
}

/// One response holding these calls `(tool_use_id, name, input)`, with stop reason `stop`.
pub fn tool_calls(id: &str, calls: &[(&str, &str, Value)], stop: &str) -> String {
    let mut events = vec![start(id, "claude-opus-5-5")];
    for (index, (tool_use_id, name, input)) in calls.iter().enumerate() {
        events.push(
            json!({"type": "content_block_start", "index": index, "content_block":
            {"type": "tool_use", "id": tool_use_id, "name": name, "input": {}}}),
        );
        events.push(json!({"type": "content_block_delta", "index": index,
            "delta": {"type": "input_json_delta", "partial_json": input.to_string()}}));
        events.push(json!({"type": "content_block_stop", "index": index}));
    }
    events.extend(end(stop));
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

/// Runs `future` on the paused clock, moving it forward in 10 ms steps with yields in between.
///
/// A paused clock left to itself jumps to the next timer whenever the runtime is idle, even while
/// loopback I/O is in flight, so a 60 s header timeout can fire before bytes already sent arrive
/// (seen on macOS). This driver keeps the runtime busy and polls I/O between steps, so virtual
/// time never passes in-flight I/O by more than a few steps. Use it in `start_paused` tests.
pub async fn virtual_time<F: std::future::Future>(future: F) -> F::Output {
    virtual_time_by(std::time::Duration::from_millis(10), future).await
}

/// [`virtual_time`] with steps of `step`: coarser steps for long runs whose timers are far apart
/// (the 60 s header timeout against immediate answers).
pub async fn virtual_time_by<F: std::future::Future>(
    step: std::time::Duration,
    future: F,
) -> F::Output {
    let driver = async {
        loop {
            tokio::time::advance(step).await;
            // Enough yields for the runtime to poll the I/O driver at least once.
            for _ in 0..64 {
                tokio::task::yield_now().await;
            }
        }
    };
    tokio::pin!(future);
    tokio::select! {
        biased;
        output = &mut future => output,
        () = driver => unreachable!("the driver never ends"),
    }
}

/// Every message of a query, each one checked to be `Ok`.
pub async fn run(prompt: &str, options: Options) -> Vec<Message> {
    let messages: Vec<Message> = query(prompt, options)
        .map(|m| m.expect("message"))
        .collect()
        .await;
    record_terminal_reasons(&messages);
    messages
}

/// C001-TS-01055 (C001-T-095): appends the terminal reason of each result message in `messages`
/// to the file named by `OXIGENT_TERMINAL_REASONS` (set by the `coverage` job), one per line; does
/// nothing when the variable is unset.
pub fn record_terminal_reasons(messages: &[Message]) {
    let Some(path) = std::env::var_os("OXIGENT_TERMINAL_REASONS") else {
        return;
    };
    let lines: String = messages
        .iter()
        .filter_map(|m| match m {
            Message::Result(r) => serde_json::to_value(r).ok(),
            _ => None,
        })
        .filter_map(|v| v["terminal_reason"].as_str().map(|s| format!("{s}\n")))
        .collect();
    if lines.is_empty() {
        return;
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = std::io::Write::write_all(&mut file, lines.as_bytes());
    }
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
