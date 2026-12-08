//! Shared helpers of the session tests (C001-T-023): a session spec with tools, scripted
//! responses with any blocks and stop reason, and the "echo" and "slow_echo" tools.
#![allow(dead_code)]

pub mod settings;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::StreamExt;
use oxigent_core::diagnostics::Diagnostics;
use oxigent_core::permission::gate::AllowAll;
use oxigent_core::session::init::InitFacts;
use oxigent_core::session::{MessageStream, SessionSpec};
use oxigent_core::tools::dispatch::{CallContext, CallOutput, DispatchTool, ToolHandler};
use oxigent_core::tools::schema::compile;
use oxigent_model::mock::Turn;
use oxigent_model::policy::RetryPolicy;
use oxigent_model::seam::{BoxFuture, RawEvent};
use oxigent_model::table::ModelTable;
use oxigent_protocol::{
    CredentialSource, Message, PermissionMode, ResultMessage, SessionId, ToolResultContent,
};
use serde_json::{Value, json};

/// The echo tool: returns its `text` input; records every input.
#[derive(Clone, Default)]
pub struct Echo {
    pub name: &'static str,
    pub inputs: Arc<Mutex<Vec<Value>>>,
    pub calls: Arc<AtomicUsize>,
}

impl Echo {
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            ..Self::default()
        }
    }

    pub fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl ToolHandler for Echo {
    fn name(&self) -> &str {
        self.name
    }

    fn read_only(&self) -> bool {
        true
    }

    fn call(
        &self,
        input: Value,
        _ctx: CallContext,
    ) -> BoxFuture<'static, Result<CallOutput, String>> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.inputs.lock().unwrap().push(input.clone());
        Box::pin(async move {
            if let Some(ms) = input.get("wait_ms").and_then(Value::as_u64) {
                tokio::time::sleep(Duration::from_millis(ms)).await;
            }
            Ok(CallOutput {
                content: vec![ToolResultContent::Text {
                    text: input["text"].as_str().unwrap_or_default().to_owned(),
                }],
                is_error: false,
                error_kind: None,
            })
        })
    }
}

pub fn echo_schema() -> Value {
    json!({"type": "object", "properties": {"text": {"type": "string"}, "wait_ms": {"type": "integer"}}})
}

/// A response costing `usd` on claude-opus-5-5 ($4 per million input tokens), with no output
/// tokens: `usd` must be a multiple of 0.000004.
pub fn costing(id: &str, blocks: &[Value], stop: &str, usd: f64) -> Turn {
    let input = (usd * 1_000_000.0 / 4.0).round() as u64;
    response_usage(
        id,
        blocks,
        stop,
        json!({"input_tokens": input, "output_tokens": 0}),
        json!({"output_tokens": 0}),
    )
}

/// A spec with the given tools.
pub fn spec_with(tools: &[Echo]) -> SessionSpec {
    let dispatch: Vec<DispatchTool> = tools
        .iter()
        .map(|t| DispatchTool {
            handler: Arc::new(t.clone()),
            schema: Arc::new(compile(&echo_schema()).expect("schema")),
        })
        .collect();
    let definitions = tools
        .iter()
        .map(|t| json!({"name": t.name, "description": "Echo the text", "input_schema": echo_schema()}))
        .collect();
    SessionSpec {
        session_id: SessionId::new_random(),
        init: InitFacts {
            cwd: "/proj".into(),
            model: "claude-opus-5-5".into(),
            permission_mode: PermissionMode::Default,
            tools: tools.iter().map(|t| t.name.to_owned()).collect(),
            credential_source: CredentialSource::EnvApiKey,
            withheld_keys: Vec::new(),
        },
        system_prompt: "You are oxigent.".into(),
        system_prompt_digest: "0000000000000000".into(),
        project_context: None,
        context_loader: None,
        compaction_threshold: None,
        context_remaining: None,
        prompt_rebuild: None,
        thinking: None,
        effort: None,
        retry: RetryPolicy::default()
            .with_backoff(Duration::from_millis(1), Duration::from_millis(1)),
        diagnostics: Diagnostics::disabled(),
        table: ModelTable::release().expect("table"),
        tool_definitions: definitions,
        tools: dispatch,
        gate: Arc::new(AllowAll),
        partial_messages: false,
        fallback_models: Vec::new(),
        limits: Default::default(),
        turn_start: None,
        spill: None,
        secondary: None,
        transcript: None,
        session_lock: None,
        resumed: None,
    }
}

pub fn prompt(text: &str) -> Vec<Value> {
    vec![json!({"type": "text", "text": text})]
}

pub fn text(t: &str) -> Value {
    json!({"type": "text", "text": t})
}

pub fn echo_call(id: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": id, "name": "echo", "input": input})
}

pub fn thinking(t: &str, signature: &str) -> Value {
    json!({"type": "thinking", "thinking": t, "signature": signature})
}

/// A response with these complete blocks and stop reason, as the API streams it.
pub fn response(id: &str, blocks: &[Value], stop: &str) -> Turn {
    response_usage(
        id,
        blocks,
        stop,
        json!({"input_tokens": 10, "output_tokens": 1}),
        json!({"output_tokens": 7}),
    )
}

/// A response whose message_start carries `start_usage` and whose message_delta carries
/// `delta_usage` (cumulative), for scripted costs (C001-T-029).
pub fn response_usage(
    id: &str,
    blocks: &[Value],
    stop: &str,
    start_usage: Value,
    delta_usage: Value,
) -> Turn {
    response_full(
        "claude-opus-5-5",
        id,
        blocks,
        stop,
        start_usage,
        delta_usage,
    )
}

/// [`response_usage`] reported by `model` (C001-T-118: per-model usage).
pub fn response_full(
    model: &str,
    id: &str,
    blocks: &[Value],
    stop: &str,
    start_usage: Value,
    delta_usage: Value,
) -> Turn {
    let mut turn = Turn::stream().event(RawEvent::new(
        "message_start",
        json!({"type": "message_start", "message": {"id": id, "type": "message", "role": "assistant",
            "model": model, "content": [], "stop_reason": null,
            "usage": start_usage}}),
    ));
    for (index, block) in blocks.iter().enumerate() {
        let start = match block["type"].as_str() {
            Some("text") => json!({"type": "text", "text": ""}),
            Some("thinking") => json!({"type": "thinking", "thinking": "", "signature": ""}),
            Some("tool_use") => {
                json!({"type": "tool_use", "id": block["id"], "name": block["name"], "input": {}})
            }
            _ => block.clone(),
        };
        turn = turn.event(RawEvent::new(
            "content_block_start",
            json!({"type": "content_block_start", "index": index, "content_block": start}),
        ));
        let delta = |d: Value| json!({"type": "content_block_delta", "index": index, "delta": d});
        match block["type"].as_str() {
            Some("text") => {
                turn = turn.event(RawEvent::new(
                    "content_block_delta",
                    delta(json!({"type": "text_delta", "text": block["text"]})),
                ));
            }
            Some("thinking") => {
                turn = turn
                    .event(RawEvent::new(
                        "content_block_delta",
                        delta(json!({"type": "thinking_delta", "thinking": block["thinking"]})),
                    ))
                    .event(RawEvent::new(
                        "content_block_delta",
                        delta(json!({"type": "signature_delta", "signature": block["signature"]})),
                    ));
            }
            Some("tool_use") => {
                // `__raw_input` carries input JSON text that is not built as a value (deep nesting).
                let json_text = block
                    .get("__raw_input")
                    .and_then(Value::as_str)
                    .map_or_else(|| block["input"].to_string(), str::to_owned);
                let (a, b) = json_text.split_at(json_text.len() / 2);
                turn = turn
                    .event(RawEvent::new(
                        "content_block_delta",
                        delta(json!({"type": "input_json_delta", "partial_json": a})),
                    ))
                    .event(RawEvent::new(
                        "content_block_delta",
                        delta(json!({"type": "input_json_delta", "partial_json": b})),
                    ));
            }
            _ => {}
        }
        turn = turn.event(RawEvent::new(
            "content_block_stop",
            json!({"type": "content_block_stop", "index": index}),
        ));
    }
    turn.event(RawEvent::new(
        "message_delta",
        json!({"type": "message_delta", "delta": {"stop_reason": stop}, "usage": delta_usage}),
    ))
    .event(RawEvent::new(
        "message_stop",
        json!({"type": "message_stop"}),
    ))
}

pub async fn collect(stream: MessageStream) -> Vec<Message> {
    let messages: Vec<Message> = stream.collect().await;
    record_terminal_reasons(&messages);
    messages
}

/// C001-TS-01055 (C001-T-095): appends the terminal reason of each result message in `messages`
/// to the file named by `OXIGENT_TERMINAL_REASONS` (set by the `coverage` job), one per line; does
/// nothing when the variable is unset. `settings.rs` reads its results through [`collect`].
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

pub fn result_of(messages: &[Message]) -> &ResultMessage {
    match messages.last() {
        Some(Message::Result(r)) => r,
        other => panic!("the last message is the result: {other:?}"),
    }
}

/// What a fixture tool does (CAP-03 fixtures).
#[derive(Clone, Debug)]
pub enum Behavior {
    /// Returns "Order <order_id>".
    Lookup,
    /// Returns these blocks.
    Content(Vec<ToolResultContent>, bool),
    /// Returns a handler error with this text.
    Error(&'static str),
    /// Panics with this message.
    Panic(&'static str),
    /// Waits the input's `ms` milliseconds.
    Sleep,
}

/// A fixture tool: counts its runs and records each run's start and end.
#[derive(Clone)]
pub struct Fixture {
    pub name: &'static str,
    pub read_only: bool,
    pub schema: Value,
    pub behavior: Behavior,
    pub runs: Arc<Mutex<Vec<(String, tokio::time::Instant, tokio::time::Instant)>>>,
}

impl Fixture {
    pub fn lookup_order(behavior: Behavior) -> Self {
        Self {
            name: "lookup_order",
            read_only: false,
            schema: json!({"type":"object","properties":{"order_id":{"type":"string"}},"required":["order_id"]}),
            behavior,
            runs: Arc::default(),
        }
    }

    pub fn sleeper(name: &'static str, read_only: bool) -> Self {
        Self {
            name,
            read_only,
            schema: json!({"type": "object", "properties": {"ms": {"type": "integer"}}}),
            behavior: Behavior::Sleep,
            runs: Arc::default(),
        }
    }

    pub fn with(name: &'static str, read_only: bool, schema: Value, behavior: Behavior) -> Self {
        Self {
            name,
            read_only,
            schema,
            behavior,
            runs: Arc::default(),
        }
    }

    pub fn run_count(&self) -> usize {
        self.runs.lock().unwrap().len()
    }

    /// (start, end) of the run for `tool_use_id`.
    pub fn interval(&self, id: &str) -> (tokio::time::Instant, tokio::time::Instant) {
        let runs = self.runs.lock().unwrap();
        let (_, start, end) = runs.iter().find(|(i, _, _)| i == id).expect("run recorded");
        (*start, *end)
    }
}

impl ToolHandler for Fixture {
    fn name(&self) -> &str {
        self.name
    }

    fn read_only(&self) -> bool {
        self.read_only
    }

    fn call(
        &self,
        input: Value,
        ctx: CallContext,
    ) -> BoxFuture<'static, Result<CallOutput, String>> {
        let behavior = self.behavior.clone();
        let runs = Arc::clone(&self.runs);
        Box::pin(async move {
            let start = tokio::time::Instant::now();
            let outcome = match behavior {
                Behavior::Lookup => Ok(CallOutput {
                    content: vec![ToolResultContent::Text {
                        text: format!("Order {}", input["order_id"].as_str().unwrap_or_default()),
                    }],
                    is_error: false,
                    error_kind: None,
                }),
                Behavior::Content(content, is_error) => Ok(CallOutput {
                    content,
                    is_error,
                    error_kind: None,
                }),
                Behavior::Error(text) => Err(text.to_owned()),
                Behavior::Panic(message) => {
                    runs.lock()
                        .unwrap()
                        .push((ctx.tool_use_id.clone(), start, start));
                    panic!("{message}");
                }
                Behavior::Sleep => {
                    tokio::time::sleep(Duration::from_millis(input["ms"].as_u64().unwrap_or(0)))
                        .await;
                    Ok(CallOutput {
                        content: vec![ToolResultContent::Text {
                            text: format!("slept {}", ctx.tool_use_id),
                        }],
                        is_error: false,
                        error_kind: None,
                    })
                }
            };
            runs.lock().unwrap().push((
                ctx.tool_use_id.clone(),
                start,
                tokio::time::Instant::now(),
            ));
            outcome
        })
    }
}

/// A spec with these fixture tools; `lookup_order` is described as "Looks up an order".
pub fn spec_fixtures(fixtures: &[Fixture]) -> SessionSpec {
    let mut spec = spec_with(&[]);
    spec.tools = fixtures
        .iter()
        .map(|f| DispatchTool {
            handler: Arc::new(f.clone()),
            schema: Arc::new(compile(&f.schema).expect("schema")),
        })
        .collect();
    spec.tool_definitions = fixtures
        .iter()
        .map(|f| {
            let description = if f.name == "lookup_order" {
                "Looks up an order"
            } else {
                "Fixture tool"
            };
            json!({"name": f.name, "description": description, "input_schema": f.schema})
        })
        .collect();
    spec.init.tools = fixtures.iter().map(|f| f.name.to_owned()).collect();
    spec
}

/// A call of `name`.
pub fn call(id: &str, name: &str, input: Value) -> Value {
    json!({"type": "tool_use", "id": id, "name": name, "input": input})
}

/// A call whose input is this JSON text, sent as is.
pub fn call_raw(id: &str, name: &str, raw: String) -> Value {
    json!({"type": "tool_use", "id": id, "name": name, "__raw_input": raw})
}

fn strip_markers(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.remove("cache_control");
            map.values_mut().for_each(strip_markers);
        }
        Value::Array(items) => items.iter_mut().for_each(strip_markers),
        _ => {}
    }
}

/// The blocks of the last message of request `n` (0-based), without cache markers.
pub fn results_of_request(mock: &oxigent_model::mock::MockModelClient, n: usize) -> Vec<Value> {
    let body = &mock.requests()[n].body;
    let mut last = body["messages"].as_array().unwrap().last().unwrap()["content"].clone();
    strip_markers(&mut last);
    last.as_array().unwrap().clone()
}

/// The text of a tool result block in request form.
pub fn result_text(block: &Value) -> String {
    block["content"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| c["text"].as_str())
        .collect()
}
