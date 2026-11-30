//! C001-T-023: the turn loop with the mocked model client: tool rounds, every stop reason,
//! thinking blocks returned unchanged, and assistant messages per content block.
//! C001-TS-01006, 01007, 01009 to 01014, 01016, 01018, 01020, 01040, 01041, 02038, 02039.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod common;

use std::sync::Arc;

use common::*;
use oxigent_core::session::start_query;
use oxigent_model::mock::MockModelClient;
use oxigent_protocol::{ContentBlock, Message, ResultSubtype, StopReason, TerminalReason};
use serde_json::{Value, json};

/// The last message of a request body.
fn last_message(body: &Value) -> Value {
    body["messages"].as_array().unwrap().last().unwrap().clone()
}

/// A value without the request's cache markers, for byte-identity checks of content.
fn without_markers(mut value: Value) -> Value {
    fn strip(v: &mut Value) {
        match v {
            Value::Object(map) => {
                map.remove("cache_control");
                map.values_mut().for_each(strip);
            }
            Value::Array(items) => items.iter_mut().for_each(strip),
            _ => {}
        }
    }
    strip(&mut value);
    value
}

fn assistants(messages: &[Message]) -> Vec<&oxigent_protocol::AssistantMessage> {
    messages
        .iter()
        .filter_map(|m| match m {
            Message::Assistant(a) => Some(a),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn ts_01006_an_echo_call_runs_and_its_result_reaches_request_2() {
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[echo_call("toolu_01", json!({"text": "ping"}))],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("Got pong")], "end_turn"));
    let messages = collect(start_query(
        spec_with(std::slice::from_ref(&echo)),
        Arc::new(mock.clone()),
        prompt("Ping the tool"),
    ))
    .await;
    assert_eq!(echo.calls(), 1);
    assert_eq!(echo.inputs.lock().unwrap()[0], json!({"text": "ping"}));
    let last = last_message(&mock.requests()[1].body);
    assert_eq!(last["role"], "user");
    assert_eq!(last["content"][0]["type"], "tool_result");
    assert_eq!(last["content"][0]["tool_use_id"], "toolu_01");
    assert_eq!(last["content"][0]["content"][0]["text"], "ping");
    let result = result_of(&messages);
    assert_eq!(result.subtype, ResultSubtype::Success);
    assert_eq!(result.num_turns, 2);
}

#[tokio::test]
async fn ts_01007_three_tool_rounds_run_before_the_model_ends_the_turn() {
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    for i in 1..=3 {
        mock.push(response(
            &format!("msg_{i}"),
            &[echo_call(&format!("t{i}"), json!({"text": "x"}))],
            "tool_use",
        ));
    }
    mock.push(response("msg_4", &[text("All done")], "end_turn"));
    let messages = collect(start_query(
        spec_with(std::slice::from_ref(&echo)),
        Arc::new(mock),
        prompt("Echo three times"),
    ))
    .await;
    assert_eq!(echo.calls(), 3);
    let result = result_of(&messages);
    assert_eq!(result.num_turns, 4);
    assert_eq!(result.result.as_deref(), Some("All done"));
}

#[tokio::test]
async fn ts_01009_three_calls_get_three_results_in_one_user_message() {
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[
            echo_call("toolu_A", json!({"text": "a"})),
            echo_call("toolu_B", json!({"text": "b"})),
            echo_call("toolu_C", json!({"text": "c"})),
        ],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("Done")], "end_turn"));
    let _ = collect(start_query(
        spec_with(&[echo]),
        Arc::new(mock.clone()),
        prompt("Echo A, B and C"),
    ))
    .await;
    let last = last_message(&mock.requests()[1].body);
    let ids: Vec<&str> = last["content"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["tool_use_id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["toolu_A", "toolu_B", "toolu_C"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ts_01010_result_order_holds_when_concurrent_calls_finish_out_of_order() {
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[
            echo_call("toolu_A", json!({"text": "a", "wait_ms": 300})),
            echo_call("toolu_B", json!({"text": "b", "wait_ms": 10})),
            echo_call("toolu_C", json!({"text": "c", "wait_ms": 100})),
        ],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("Done")], "end_turn"));
    let _ = collect(start_query(
        spec_with(&[echo]),
        Arc::new(mock.clone()),
        prompt("Echo slowly"),
    ))
    .await;
    let last = last_message(&mock.requests()[1].body);
    let ids: Vec<&str> = last["content"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["tool_use_id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["toolu_A", "toolu_B", "toolu_C"]);
}

#[tokio::test]
async fn ts_01011_a_call_with_invalid_input_still_gets_its_own_result() {
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[
            echo_call("toolu_A", json!({"text": "a"})),
            echo_call("toolu_B", json!({"text": 7})),
            echo_call("toolu_C", json!({"text": "c"})),
        ],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("Done")], "end_turn"));
    let _ = collect(start_query(
        spec_with(&[echo]),
        Arc::new(mock.clone()),
        prompt("Echo three"),
    ))
    .await;
    let results = last_message(&mock.requests()[1].body)["content"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(results.len(), 3);
    let flags: Vec<bool> = results
        .iter()
        .map(|r| r["is_error"].as_bool().unwrap())
        .collect();
    assert_eq!(flags, [false, true, false]);
}

#[tokio::test]
async fn ts_01012_stop_reasons_end_turn_and_stop_sequence_end_the_turn() {
    for stop in ["end_turn", "stop_sequence"] {
        let mock = MockModelClient::new();
        mock.push(response("msg_1", &[text("Finished")], stop));
        let messages = collect(start_query(
            spec_with(&[]),
            Arc::new(mock.clone()),
            prompt("Finish"),
        ))
        .await;
        let result = result_of(&messages);
        assert_eq!(result.subtype, ResultSubtype::Success, "{stop}");
        assert_eq!(result.terminal_reason, Some(TerminalReason::Completed));
        assert_eq!(
            serde_json::to_value(&result.stop_reason).unwrap(),
            json!(stop)
        );
        assert_eq!(mock.requests().len(), 1);
    }
}

#[tokio::test]
async fn ts_01013_an_empty_end_turn_after_tool_results_ends_without_a_resend() {
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[echo_call("t1", json!({"text": "x"}))],
        "tool_use",
    ));
    mock.push(response("msg_2", &[], "end_turn"));
    let messages = collect(start_query(
        spec_with(&[echo]),
        Arc::new(mock.clone()),
        prompt("Echo"),
    ))
    .await;
    let result = result_of(&messages);
    assert_eq!(result.subtype, ResultSubtype::Success);
    assert_eq!(result.terminal_reason, Some(TerminalReason::Completed));
    assert_eq!(mock.requests().len(), 2);
}

#[tokio::test]
async fn ts_01014_a_truncated_response_with_a_tool_call_ends_the_turn() {
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[text("Let me"), echo_call("toolu_01", json!({"text": "x"}))],
        "max_tokens",
    ));
    let messages = collect(start_query(
        spec_with(std::slice::from_ref(&echo)),
        Arc::new(mock.clone()),
        prompt("Echo"),
    ))
    .await;
    assert_eq!(echo.calls(), 0);
    let result = result_of(&messages);
    assert_eq!(result.subtype, ResultSubtype::Success);
    assert_eq!(result.terminal_reason, Some(TerminalReason::Completed));
    assert_eq!(result.stop_reason, Some(StopReason::MaxTokens));
    assert_eq!(mock.requests().len(), 1);
    // C001-REQ-0138: the unanswered call gets an error result recorded before the result message.
    let Some(Message::User(user)) = messages.iter().rev().nth(1) else {
        panic!("synthetic answer")
    };
    assert!(user.is_synthetic);
}

#[tokio::test]
async fn ts_01016_a_paused_server_tool_response_is_continued() {
    let mock = MockModelClient::new();
    let server_tool = json!({"type": "server_tool_use", "id": "srvtoolu_01", "name": "web_search", "input": {"query": "rust"}});
    mock.push(response(
        "msg_1",
        &[server_tool.clone(), text("Searching")],
        "pause_turn",
    ));
    mock.push(response("msg_2", &[text("Found it")], "end_turn"));
    let messages = collect(start_query(
        spec_with(&[]),
        Arc::new(mock.clone()),
        prompt("Search the web"),
    ))
    .await;
    let last = last_message(&mock.requests()[1].body);
    assert_eq!(last["role"], "assistant");
    assert_eq!(
        without_markers(last["content"].clone()),
        json!([server_tool, {"type": "text", "text": "Searching"}])
    );
    let result = result_of(&messages);
    assert_eq!(result.subtype, ResultSubtype::Success);
    assert_eq!(result.result.as_deref(), Some("Found it"));
}

#[tokio::test]
async fn ts_01018_refusal_with_no_fallback_model_configured() {
    let mock = MockModelClient::new();
    mock.push(response("msg_1", &[], "refusal"));
    let messages = collect(start_query(
        spec_with(&[]),
        Arc::new(mock.clone()),
        prompt("Do something refused"),
    ))
    .await;
    let result = result_of(&messages);
    assert_eq!(result.subtype, ResultSubtype::Success);
    assert_eq!(result.terminal_reason, Some(TerminalReason::Completed));
    assert_eq!(result.stop_reason, Some(StopReason::Refusal));
    assert_eq!(mock.requests().len(), 1);
}

#[tokio::test]
async fn ts_01020_an_unknown_stop_reason_ends_the_turn_with_an_error() {
    for stop in ["future_reason", "compaction_needed"] {
        let echo = Echo::new("echo");
        let mock = MockModelClient::new();
        mock.push(response(
            "msg_1",
            &[echo_call("t1", json!({"text": "x"}))],
            stop,
        ));
        let messages = collect(start_query(
            spec_with(std::slice::from_ref(&echo)),
            Arc::new(mock.clone()),
            prompt("Go"),
        ))
        .await;
        let result = result_of(&messages);
        assert_eq!(
            result.subtype,
            ResultSubtype::ErrorDuringExecution,
            "{stop}"
        );
        assert!(result.is_error);
        assert!(
            result.errors.iter().any(|e| e.contains(stop)),
            "{:?}",
            result.errors
        );
        assert_eq!(result.terminal_reason, None);
        assert_eq!(echo.calls(), 0);
        assert_eq!(mock.requests().len(), 1);
    }
}

#[tokio::test]
async fn ts_01040_a_three_block_response_gives_three_assistant_messages() {
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_01",
        &[
            thinking("think", "sig"),
            text("Plan"),
            echo_call("t1", json!({"text": "x"})),
        ],
        "tool_use",
    ));
    mock.push(response("msg_02", &[text("Done")], "end_turn"));
    let messages = collect(start_query(
        spec_with(&[echo]),
        Arc::new(mock),
        prompt("Plan and echo"),
    ))
    .await;
    let first: Vec<_> = assistants(&messages)
        .into_iter()
        .filter(|a| a.message.id == "msg_01")
        .collect();
    assert_eq!(first.len(), 3);
    assert!(matches!(
        first[0].message.content[0],
        ContentBlock::Thinking { .. }
    ));
    assert!(matches!(&first[1].message.content[0], ContentBlock::Text { text } if text == "Plan"));
    assert!(matches!(
        first[2].message.content[0],
        ContentBlock::ToolUse { .. }
    ));
}

#[tokio::test]
async fn ts_01041_a_response_without_content_blocks_gives_no_assistant_message() {
    let mock = MockModelClient::new();
    mock.push(response("msg_1", &[], "end_turn"));
    let messages = collect(start_query(
        spec_with(&[]),
        Arc::new(mock),
        prompt("Say nothing"),
    ))
    .await;
    assert!(assistants(&messages).is_empty());
    assert!(matches!(messages.last(), Some(Message::Result(_))));
}

#[tokio::test]
async fn ts_02038_thinking_block_with_signature_after_a_tool_round() {
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[
            thinking("I should echo", "sig-abc"),
            echo_call("t1", json!({"text": "x"})),
        ],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("Done")], "end_turn"));
    let _ = collect(start_query(
        spec_with(&[echo]),
        Arc::new(mock.clone()),
        prompt("Echo"),
    ))
    .await;
    let messages = mock.requests()[1].body["messages"]
        .as_array()
        .unwrap()
        .clone();
    let assistant = &messages[1];
    assert_eq!(assistant["role"], "assistant");
    assert_eq!(
        assistant["content"][0],
        json!({"type": "thinking", "thinking": "I should echo", "signature": "sig-abc"})
    );
    assert_eq!(assistant["content"][1]["type"], "tool_use");
}

#[tokio::test]
async fn ts_02039_thinking_blocks_of_two_rounds_are_both_returned() {
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[
            thinking("one", "sig-1"),
            echo_call("t1", json!({"text": "x"})),
        ],
        "tool_use",
    ));
    mock.push(response(
        "msg_2",
        &[
            thinking("two", "sig-2"),
            echo_call("t2", json!({"text": "y"})),
        ],
        "tool_use",
    ));
    mock.push(response("msg_3", &[text("Done")], "end_turn"));
    let _ = collect(start_query(
        spec_with(&[echo]),
        Arc::new(mock.clone()),
        prompt("Echo twice"),
    ))
    .await;
    let messages = mock.requests()[2].body["messages"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(
        messages[1]["content"][0],
        json!({"type": "thinking", "thinking": "one", "signature": "sig-1"})
    );
    assert_eq!(
        messages[3]["content"][0],
        json!({"type": "thinking", "thinking": "two", "signature": "sig-2"})
    );
}
