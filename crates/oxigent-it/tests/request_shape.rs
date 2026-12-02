//! Extension of C001-TC-012 (C001-T-116): the shape of every request of a query or `Client` turn
//! over HTTP. It covers thinking and effort, unsupported parameters left out with a warning, the
//! stable prefix, and the cache markers (C001-REQ-0216 to C001-REQ-0219, C001-REQ-0227 to
//! C001-REQ-0229). C001-TS-02033 to C001-TS-02037, C001-TS-02055 to C001-TS-02058, C001-TS-02082.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::StreamExt;
use oxigent::{
    Client, Diagnostic, DiagnosticLevel, Effort, Message, MessageStream, OptionsBuilder, Thinking,
};
use oxigent_it::mock_api::{MockApi, RecordedRequest, Response};
use serde_json::{Value, json};
use support::{against, echo_call, run, text_response, with_echo};

/// A model offering adaptive and enabled thinking.
const EVERY_THINKING_MODE: &str = "claude-opus-4-6";
/// A model offering every effort level and adaptive thinking.
const EVERY_EFFORT: &str = "claude-opus-5-5";
/// A model without adaptive thinking and without effort levels.
const NO_ADAPTIVE_NO_EFFORT: &str = "claude-haiku-4-5";

/// Scripts `tool_rounds` echo calls followed by a text response.
fn script(api: &MockApi, tool_rounds: usize) {
    for i in 1..=tool_rounds {
        api.push(Response::sse(&echo_call(
            &format!("msg_{i}"),
            &format!("toolu_{i}"),
            "x",
        )));
    }
    api.push(Response::sse(&text_response("msg_end", "Ok")));
}

/// The recorded requests of a query with `tool_rounds` tool rounds and the options of `builder`.
async fn requests_of(
    builder: OptionsBuilder,
    tool_rounds: usize,
    api: &MockApi,
) -> Vec<RecordedRequest> {
    script(api, tool_rounds);
    let options = with_echo(builder).build().unwrap();
    run("Use tools", options).await;
    let requests = api.requests();
    assert_eq!(requests.len(), tool_rounds + 1);
    requests
}

/// A diagnostics sink that keeps every record.
fn recording_sink() -> (
    Arc<Mutex<Vec<Diagnostic>>>,
    impl Fn(&Diagnostic) + Send + Sync + 'static,
) {
    let records = Arc::new(Mutex::new(Vec::new()));
    let sink = {
        let records = Arc::clone(&records);
        move |d: &Diagnostic| records.lock().unwrap().push(d.clone())
    };
    (records, sink)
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

/// Every `cache_control` value in a request body.
fn markers(value: &Value) -> Vec<Value> {
    let mut found = Vec::new();
    match value {
        Value::Object(map) => {
            for (key, item) in map {
                if key == "cache_control" {
                    found.push(item.clone());
                } else {
                    found.extend(markers(item));
                }
            }
        }
        Value::Array(items) => items.iter().for_each(|i| found.extend(markers(i))),
        _ => {}
    }
    found
}

/// A copy without any `cache_control` key.
fn unmarked(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .filter(|(k, _)| *k != "cache_control")
                .map(|(k, v)| (k.clone(), unmarked(v)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(unmarked).collect()),
        other => other.clone(),
    }
}

#[tokio::test]
async fn ts_02033_every_thinking_mode_is_sent_on_both_requests() {
    let rows = [
        (Thinking::Adaptive, json!({"type": "adaptive"})),
        (
            Thinking::Enabled {
                budget_tokens: 8000,
            },
            json!({"type": "enabled", "budget_tokens": 8000}),
        ),
        (Thinking::Disabled, json!({"type": "disabled"})),
    ];
    for (mode, parameter) in rows {
        let api = MockApi::start().await.unwrap();
        let builder = against(&api.base_url(), "02033")
            .model(EVERY_THINKING_MODE)
            .thinking(mode);
        for request in requests_of(builder, 1, &api).await {
            assert_eq!(request.body["thinking"], parameter);
            assert!(request.body["thinking"].get("display").is_none());
        }
    }
}

#[tokio::test]
async fn ts_02034_without_a_thinking_option_the_model_decides() {
    let rows = [
        (EVERY_EFFORT, Some(json!({"type": "adaptive"}))),
        (NO_ADAPTIVE_NO_EFFORT, None),
        ("my-gateway/model-x", None),
    ];
    for (model, expected) in rows {
        let api = MockApi::start().await.unwrap();
        api.push(Response::sse(&text_response("msg_1", "Ok")));
        run(
            "Hi",
            against(&api.base_url(), "02034")
                .model(model)
                .build()
                .unwrap(),
        )
        .await;
        let body = &api.requests()[0].body;
        assert_eq!(body.get("thinking").cloned(), expected, "{model}");
    }
}

#[tokio::test]
async fn ts_02035_every_effort_level_is_sent_on_both_requests() {
    let rows = [
        (Effort::Low, "low"),
        (Effort::Medium, "medium"),
        (Effort::High, "high"),
        (Effort::XHigh, "xhigh"),
        (Effort::Max, "max"),
    ];
    for (effort, level) in rows {
        let api = MockApi::start().await.unwrap();
        let builder = against(&api.base_url(), "02035")
            .model(EVERY_EFFORT)
            .effort(effort);
        for request in requests_of(builder, 1, &api).await {
            assert_eq!(request.body["output_config"]["effort"], level);
        }
    }
}

#[tokio::test]
async fn ts_02036_an_unsupported_parameter_is_left_out_with_a_warning() {
    for parameter in ["effort", "thinking"] {
        let api = MockApi::start().await.unwrap();
        api.push(Response::sse(&text_response("msg_1", "Ok")));
        let (records, sink) = recording_sink();
        let mut builder = against(&api.base_url(), "02036")
            .model(NO_ADAPTIVE_NO_EFFORT)
            .diagnostics(sink);
        builder = if parameter == "effort" {
            builder.effort(Effort::Max)
        } else {
            builder.thinking(Thinking::Adaptive)
        };
        run("Hi", builder.build().unwrap()).await;
        let body = &api.requests()[0].body;
        let field = if parameter == "effort" {
            "output_config"
        } else {
            "thinking"
        };
        assert!(body.get(field).is_none(), "{parameter}: {body}");
        let warned = warnings(&records);
        assert!(
            warned.iter().any(|w| w.contains(parameter)),
            "{parameter}: {warned:?}"
        );
    }
}

/// C001-TS-02095 through `query()`: each row on a release-table model with the row's
/// disabled-thinking rule and every effort level (checked 2026-12-02, C001-T-126).
#[tokio::test]
async fn ts_02095_disabled_thinking_by_the_table_rule() {
    let rows = [
        ("claude-sonnet-5", "accepted", Effort::Max, "max", true),
        ("claude-opus-4-8", "absent", Effort::Max, "max", true),
        ("claude-opus-5-5", "rejected", Effort::Low, "low", false),
        (
            "claude-haiku-5-5",
            "up_to_effort_high",
            Effort::High,
            "high",
            true,
        ),
        (
            "claude-haiku-5-5",
            "up_to_effort_high",
            Effort::XHigh,
            "xhigh",
            false,
        ),
        (
            "claude-haiku-5-5",
            "up_to_effort_high",
            Effort::Max,
            "max",
            false,
        ),
    ];
    for (model, rule, effort, effort_text, sent) in rows {
        let api = MockApi::start().await.unwrap();
        api.push(Response::sse(&text_response("msg_1", "Ok")));
        let (records, sink) = recording_sink();
        let options = against(&api.base_url(), "02095")
            .model(model)
            .thinking(Thinking::Disabled)
            .effort(effort)
            .diagnostics(sink)
            .build()
            .unwrap();
        run("Hi", options).await;
        let body = &api.requests()[0].body;
        let row = format!("{rule} {effort_text}");
        if sent {
            assert_eq!(
                body["thinking"],
                json!({"type": "disabled"}),
                "{row}: {body}"
            );
        } else {
            assert!(body.get("thinking").is_none(), "{row}: {body}");
        }
        assert_eq!(
            body["output_config"]["effort"], effort_text,
            "{row}: {body}"
        );
        let thinking_warnings = records
            .lock()
            .unwrap()
            .iter()
            .filter(|d| {
                d.code.as_deref() == Some("model.unsupported_parameter")
                    && d.message.contains("thinking")
            })
            .count();
        assert_eq!(
            thinking_warnings,
            usize::from(!sent),
            "{row}: {:?}",
            warnings(&records)
        );
    }
}

#[tokio::test]
async fn ts_02037_a_model_absent_from_the_table_gets_the_parameters_unchanged() {
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_1", "Ok")));
    let (records, sink) = recording_sink();
    let options = against(&api.base_url(), "02037")
        .model("my-gateway/model-x")
        .effort(Effort::High)
        .thinking(Thinking::Adaptive)
        .diagnostics(sink)
        .build()
        .unwrap();
    run("Hi", options).await;
    let body = &api.requests()[0].body;
    assert_eq!(body["output_config"]["effort"], "high");
    assert_eq!(body["thinking"], json!({"type": "adaptive"}));
    let warned = warnings(&records);
    assert!(
        !warned
            .iter()
            .any(|w| w.contains("effort") || w.contains("thinking")),
        "{warned:?}"
    );
}

async fn next_result(stream: &mut MessageStream) {
    loop {
        let message = tokio::time::timeout(Duration::from_secs(10), stream.next())
            .await
            .expect("in time")
            .expect("open")
            .expect("ok");
        if matches!(message, Message::Result(_)) {
            return;
        }
    }
}

#[tokio::test]
async fn ts_02055_the_prefix_holds_across_turns_of_a_client() {
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_1", "One")));
    api.push(Response::sse(&text_response("msg_2", "Two")));
    let options = with_echo(against(&api.base_url(), "02055"))
        .build()
        .unwrap();
    let (client, mut stream) = Client::connect(options).await.unwrap();
    client.send("First").await.unwrap();
    next_result(&mut stream).await;
    // 120 s of test-clock time between the turns.
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(120)).await;
    tokio::time::resume();
    client.send("Second").await.unwrap();
    next_result(&mut stream).await;
    let requests = api.requests();
    let (one, two) = (&requests[0].body, &requests[1].body);
    // The stable prefix (tools, then system with its marker) is byte-identical.
    assert_eq!(one["tools"].to_string(), two["tools"].to_string());
    assert_eq!(one["system"].to_string(), two["system"].to_string());
    // The turn 1 conversation is the start of the turn 2 conversation; only the marker on the
    // last block moved.
    let (m1, m2) = (
        one["messages"].as_array().unwrap(),
        two["messages"].as_array().unwrap(),
    );
    assert!(m2.len() > m1.len());
    for (a, b) in m1.iter().zip(m2) {
        assert_eq!(unmarked(a).to_string(), unmarked(b).to_string());
    }
}

#[tokio::test]
async fn ts_02056_and_02058_breakpoints_of_a_three_request_session() {
    let api = MockApi::start().await.unwrap();
    let requests = requests_of(against(&api.base_url(), "02056"), 2, &api).await;
    for request in &requests {
        let body = &request.body;
        let all = markers(body);
        assert!(all.len() <= 4, "{} markers", all.len());
        // One marker on the last block of the stable prefix (the system block) ...
        let system = body["system"].as_array().unwrap();
        assert!(system.last().unwrap().get("cache_control").is_some());
        // ... and one on the last content block of the last message.
        let last = body["messages"].as_array().unwrap().last().unwrap();
        let content = last["content"].as_array().unwrap();
        assert!(content.last().unwrap().get("cache_control").is_some());
        // C001-TS-02058: every marker asks for the 5-minute lifetime, none for 1 hour.
        for marker in all {
            assert_eq!(marker["type"], "ephemeral");
            assert!(
                marker.get("ttl").is_none() || marker["ttl"] == "5m",
                "{marker}"
            );
        }
    }
}

#[tokio::test]
async fn ts_02057_a_40_message_conversation_stays_within_4_markers() {
    let api = MockApi::start().await.unwrap();
    for i in 0..21 {
        api.push(Response::sse(&text_response(&format!("msg_{i}"), "Ok")));
    }
    let options = against(&api.base_url(), "02057").build().unwrap();
    let (client, mut stream) = Client::connect(options).await.unwrap();
    for i in 0..20 {
        client.send(format!("Question {i}")).await.unwrap();
        next_result(&mut stream).await;
    }
    client.send("Next").await.unwrap();
    next_result(&mut stream).await;
    let last = api.requests().pop().unwrap();
    assert_eq!(last.body["messages"].as_array().unwrap().len(), 41);
    assert!(markers(&last.body).len() <= 4);
}

#[tokio::test]
async fn ts_02082_a_rejected_budget_is_not_sent_to_the_api() {
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_1", "Ok")));
    let builder = || against(&api.base_url(), "02082").model(EVERY_THINKING_MODE);
    let error = builder()
        .thinking(Thinking::Enabled { budget_tokens: 100 })
        .build()
        .expect_err("rejected");
    assert_eq!(error.code(), "ERR-CFG-019");
    let options = builder()
        .thinking(Thinking::Enabled {
            budget_tokens: 2048,
        })
        .build()
        .unwrap();
    run("Hi", options).await;
    let requests = api.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(
        requests[0].body["thinking"],
        json!({"type": "enabled", "budget_tokens": 2048})
    );
}
