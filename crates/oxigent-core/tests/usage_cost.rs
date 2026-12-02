//! Extension of C001-TC-014 (C001-T-118): usage and cost in the messages of running turns with the
//! mocked model client (C001-REQ-0230 to C001-REQ-0234). C001-TS-02059 to C001-TS-02067.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::{Echo, call, collect, prompt, response_full, result_of, spec_with, text};
use futures_util::StreamExt;
use oxigent_core::diagnostics::Diagnostics;
use oxigent_core::session::{MessageStream, SessionSpec, start_client, start_query};
use oxigent_model::mock::{MockModelClient, Turn};
use oxigent_model::table::ModelTable;
use oxigent_protocol::{Diagnostic, DiagnosticLevel, Message, ResultMessage};
use serde_json::{Value, json};

const OPUS: &str = "claude-opus-5-5";
const SONNET: &str = "claude-sonnet-5-5";

/// A response from `model` with `blocks`, `stop` and these usage counts.
fn reply(model: &str, id: &str, blocks: &[Value], stop: &str, usage: Value) -> Turn {
    let output = usage["output_tokens"].clone();
    let mut start = usage;
    start["output_tokens"] = json!(1);
    response_full(
        model,
        id,
        blocks,
        stop,
        start,
        json!({"output_tokens": output}),
    )
}

fn spec(model: &str, fallbacks: &[&str]) -> SessionSpec {
    let mut spec = spec_with(&[] as &[Echo]);
    spec.init.model = model.to_owned();
    spec.fallback_models = fallbacks.iter().map(|m| (*m).to_owned()).collect();
    spec
}

/// A spec whose warnings are recorded.
fn spec_recording(model: &str, fallbacks: &[&str]) -> (SessionSpec, Arc<Mutex<Vec<Diagnostic>>>) {
    let mut spec = spec(model, fallbacks);
    let records = Arc::new(Mutex::new(Vec::new()));
    let sink = {
        let records = Arc::clone(&records);
        Arc::new(move |d: &Diagnostic| records.lock().unwrap().push(d.clone()))
    };
    spec.diagnostics =
        Diagnostics::new(sink, DiagnosticLevel::Warning).for_session(spec.session_id);
    (spec, records)
}

fn warnings(records: &Mutex<Vec<Diagnostic>>) -> Vec<String> {
    records
        .lock()
        .unwrap()
        .iter()
        .filter(|d| d.level == DiagnosticLevel::Warning)
        .map(|d| d.message.clone())
        .collect()
}

async fn query(spec: SessionSpec, mock: &MockModelClient, text: &str) -> Vec<Message> {
    collect(start_query(spec, Arc::new(mock.clone()), prompt(text))).await
}

async fn next_result(stream: &mut MessageStream) -> ResultMessage {
    loop {
        let message = tokio::time::timeout(Duration::from_secs(10), stream.next())
            .await
            .expect("in time")
            .expect("open");
        if let Message::Result(result) = message {
            return result;
        }
    }
}

/// The cost of these counts on `model` from the release's prices.
fn priced(model: &str, input: u64, output: u64, read: u64, write: u64, searches: u64) -> f64 {
    let p = ModelTable::release()
        .unwrap()
        .prices(model)
        .expect("priced");
    (input as f64 * p.input
        + output as f64 * p.output
        + read as f64 * p.cache_read
        + write as f64 * p.cache_write_5m)
        / 1_000_000.0
        + searches as f64 * p.web_search_per_1000 / 1_000.0
}

#[tokio::test]
async fn ts_02059_usage_of_a_two_request_turn() {
    let mock = MockModelClient::new();
    mock.push(reply(
        OPUS,
        "msg_1",
        &[text("Searching")],
        "pause_turn",
        json!({"input_tokens": 100, "output_tokens": 20, "cache_read_input_tokens": 0,
            "cache_creation_input_tokens": 50, "server_tool_use": {"web_search_requests": 0}}),
    ));
    mock.push(reply(
        OPUS,
        "msg_2",
        &[text("Answer")],
        "end_turn",
        json!({"input_tokens": 150, "output_tokens": 30, "cache_read_input_tokens": 50,
            "cache_creation_input_tokens": 0, "server_tool_use": {"web_search_requests": 2}}),
    ));
    let messages = query(spec(OPUS, &[]), &mock, "Search and answer").await;
    let u = &result_of(&messages).usage;
    assert_eq!(
        (
            u.input_tokens,
            u.output_tokens,
            u.cache_read_input_tokens,
            u.cache_creation_input_tokens,
            u.web_search_requests
        ),
        (250, 50, 50, 50, 2)
    );
}

#[tokio::test]
async fn ts_02060_and_02062_turn_2_reports_its_own_usage_and_per_model_usage_accumulates() {
    let mock = MockModelClient::new();
    mock.push(reply(
        OPUS,
        "msg_1",
        &[text("One")],
        "end_turn",
        json!({"input_tokens": 100, "output_tokens": 20}),
    ));
    mock.push(reply(
        OPUS,
        "msg_2",
        &[text("Two")],
        "end_turn",
        json!({"input_tokens": 300, "output_tokens": 40}),
    ));
    let (handle, mut stream) = start_client(spec(OPUS, &[]), Arc::new(mock));
    handle.send("First").await.unwrap();
    next_result(&mut stream).await;
    handle.send("Next").await.unwrap();
    let second = next_result(&mut stream).await;
    // C001-TS-02060: the turn usage counts turn 2 only.
    assert_eq!(
        (second.usage.input_tokens, second.usage.output_tokens),
        (300, 40)
    );
    // C001-TS-02062: the per-model usage is cumulative.
    assert_eq!(second.model_usage[OPUS].input_tokens, 400);
}

#[tokio::test]
async fn ts_02061_two_models_after_a_refusal_fallback() {
    let mock = MockModelClient::new();
    mock.push(reply(
        "model-a",
        "msg_1",
        &[text("No")],
        "refusal",
        json!({"input_tokens": 100, "output_tokens": 0}),
    ));
    mock.push(reply(
        "model-b",
        "msg_2",
        &[text("Yes")],
        "end_turn",
        json!({"input_tokens": 120, "output_tokens": 0}),
    ));
    let messages = query(spec("model-a", &["model-b"]), &mock, "Task").await;
    let result = result_of(&messages);
    assert_eq!(result.model_usage["model-a"].input_tokens, 100);
    assert_eq!(result.model_usage["model-b"].input_tokens, 120);
    for entry in result.model_usage.values() {
        assert!(entry.cost_usd >= 0.0, "each entry carries its cost");
    }
}

#[tokio::test]
async fn ts_02063_the_cost_of_one_priced_model() {
    let mock = MockModelClient::new();
    mock.push(reply(
        OPUS,
        "msg_1",
        &[text("Found")],
        "end_turn",
        json!({"input_tokens": 100, "output_tokens": 20, "cache_read_input_tokens": 50,
            "cache_creation_input_tokens": 50, "server_tool_use": {"web_search_requests": 2}}),
    ));
    let messages = query(spec(OPUS, &[]), &mock, "Search").await;
    let expected = priced(OPUS, 100, 20, 50, 50, 2);
    let total = result_of(&messages).total_cost_usd;
    assert!((total - expected).abs() < 1e-9, "{total} vs {expected}");
}

#[tokio::test]
async fn ts_02064_the_total_cost_over_two_models_is_the_sum_of_the_per_model_costs() {
    let mock = MockModelClient::new();
    mock.push(reply(
        OPUS,
        "msg_1",
        &[text("No")],
        "refusal",
        json!({"input_tokens": 100, "output_tokens": 10}),
    ));
    mock.push(reply(
        SONNET,
        "msg_2",
        &[text("Yes")],
        "end_turn",
        json!({"input_tokens": 120, "output_tokens": 30}),
    ));
    let messages = query(spec(OPUS, &[SONNET]), &mock, "Task").await;
    let result = result_of(&messages);
    assert_eq!(result.model_usage.len(), 2);
    let sum: f64 = result.model_usage.values().map(|m| m.cost_usd).sum();
    assert!(sum > 0.0);
    assert!((result.total_cost_usd - sum).abs() < 1e-9);
}

#[tokio::test]
async fn ts_02065_three_assistant_messages_one_usage() {
    let mock = MockModelClient::new();
    mock.push(reply(
        OPUS,
        "msg_01",
        &[text("One"), text("Two"), text("Three")],
        "end_turn",
        json!({"input_tokens": 100, "output_tokens": 20}),
    ));
    let messages = query(spec(OPUS, &[]), &mock, "Answer").await;
    let assistants: Vec<_> = messages
        .iter()
        .filter_map(|m| match m {
            Message::Assistant(a) => Some(a.message.id.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(assistants, ["msg_01", "msg_01", "msg_01"]);
    let result = result_of(&messages);
    assert_eq!(
        (result.usage.input_tokens, result.usage.output_tokens),
        (100, 20)
    );
    let expected = priced(OPUS, 100, 20, 0, 0, 0);
    assert!((result.total_cost_usd - expected).abs() < 1e-9);
}

#[tokio::test]
async fn ts_02066_a_gateway_model_without_a_price() {
    let mock = MockModelClient::new();
    mock.push(reply(
        "gateway-model-x",
        "msg_1",
        &[text("Hi")],
        "end_turn",
        json!({"input_tokens": 100, "output_tokens": 20}),
    ));
    let (spec, records) = spec_recording("gateway-model-x", &[]);
    let messages = query(spec, &mock, "Hi").await;
    let result = result_of(&messages);
    assert_eq!(result.model_usage["gateway-model-x"].cost_usd, 0.0);
    assert_eq!(result.total_cost_usd, 0.0);
    assert!(
        warnings(&records)
            .iter()
            .any(|w| w.contains("gateway-model-x"))
    );
}

#[tokio::test]
async fn ts_02067_a_priced_model_and_an_unpriced_fallback() {
    let mock = MockModelClient::new();
    mock.push(reply(
        OPUS,
        "msg_1",
        &[text("No")],
        "refusal",
        json!({"input_tokens": 100, "output_tokens": 10}),
    ));
    mock.push(reply(
        "gateway-model-y",
        "msg_2",
        &[text("Yes")],
        "end_turn",
        json!({"input_tokens": 120, "output_tokens": 30}),
    ));
    let (spec, records) = spec_recording(OPUS, &["gateway-model-y"]);
    let messages = query(spec, &mock, "Task").await;
    let result = result_of(&messages);
    let expected = priced(OPUS, 100, 10, 0, 0, 0);
    assert!((result.total_cost_usd - expected).abs() < 1e-9);
    let warned = warnings(&records);
    assert!(
        warned.iter().any(|w| w.contains("gateway-model-y")),
        "{warned:?}"
    );
    assert!(
        !warned
            .iter()
            .any(|w| w.contains(OPUS) && w.contains("price")),
        "{warned:?}"
    );
}

// ---- Price tiers by prompt length (C001-T-128; Q-modeltable-01, defect D-002) ----------------

const HAIKU_5_5: &str = "claude-haiku-5-5";

/// The cost of one request on Haiku 5.5 from the release table, at the input and output prices
/// of `tier` (the tier above 100 000 prompt tokens) or the base ones; cache prices are the base
/// ones (C001-REQ-0232).
fn haiku_request(tier: bool, input: u64, output: u64, read: u64, write: u64) -> f64 {
    let table = ModelTable::release().unwrap();
    let base = table.prices(HAIKU_5_5).expect("priced");
    let tiers = &table.model(HAIKU_5_5).unwrap().price_tiers;
    assert_eq!(tiers.len(), 1, "one tier");
    assert_eq!(tiers[0].above_prompt_tokens, 100_000);
    let (input_price, output_price) = if tier {
        (tiers[0].input, tiers[0].output)
    } else {
        (base.input, base.output)
    };
    (input as f64 * input_price
        + output as f64 * output_price
        + read as f64 * base.cache_read
        + write as f64 * base.cache_write_5m)
        / 1_000_000.0
}

#[tokio::test]
async fn ts_02097_a_request_is_priced_at_its_prompt_length_tier() {
    // (prompt, input, cache read, cache creation, tier)
    let rows = [
        (99_999, 60_000, 20_000, 19_999, false),
        (100_000, 60_000, 20_000, 20_000, false),
        (100_001, 60_000, 20_000, 20_001, true),
        (100_001, 1_000, 99_001, 0, true),
        (99_000, 99_000, 0, 0, false),
    ];
    for (prompt_tokens, input, read, write, tier) in rows {
        assert_eq!(input + read + write, prompt_tokens);
        let mock = MockModelClient::new();
        mock.push(reply(
            HAIKU_5_5,
            "msg_1",
            &[text("Summary")],
            "end_turn",
            json!({"input_tokens": input, "output_tokens": 2000,
                "cache_read_input_tokens": read, "cache_creation_input_tokens": write}),
        ));
        let messages = query(spec(HAIKU_5_5, &[]), &mock, "Summarise").await;
        let expected = haiku_request(tier, input, 2000, read, write);
        let total = result_of(&messages).total_cost_usd;
        assert!(
            (total - expected).abs() < 1e-9,
            "{prompt_tokens}: {total} vs {expected}"
        );
    }
}

#[tokio::test]
async fn ts_02098_each_request_of_a_turn_is_priced_at_its_own_tier() {
    let echo = Echo::new("echo");
    let mut spec = spec_with(std::slice::from_ref(&echo));
    spec.init.model = HAIKU_5_5.to_owned();
    let mock = MockModelClient::new();
    mock.push(reply(
        HAIKU_5_5,
        "msg_1",
        &[call("toolu_1", "echo", json!({"text": "x"}))],
        "tool_use",
        json!({"input_tokens": 50_000, "output_tokens": 100}),
    ));
    mock.push(reply(
        HAIKU_5_5,
        "msg_2",
        &[text("Answer")],
        "end_turn",
        json!({"input_tokens": 150_000, "output_tokens": 100}),
    ));
    let messages = query(spec, &mock, "Read and answer").await;
    let result = result_of(&messages);
    let expected =
        haiku_request(false, 50_000, 100, 0, 0) + haiku_request(true, 150_000, 100, 0, 0);
    assert!(
        (result.total_cost_usd - expected).abs() < 1e-9,
        "{} vs {expected}",
        result.total_cost_usd
    );
    let per_model = result.model_usage[HAIKU_5_5].cost_usd;
    assert!(
        (per_model - expected).abs() < 1e-9,
        "{per_model} vs {expected}"
    );
}
