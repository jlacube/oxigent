//! C001-T-024: partial messages. C001-TS-01031, 01044 (the extension of C001-TC-010), 01045,
//! 01046, the transport-failure row of 01047, and 01048. The interrupt and cancel rows of
//! C001-TS-01047 run in C001-TC-028 (C001-T-030). C001-T-125 adds C001-TS-01112 and 01113.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

#[path = "../../oxigent-it/src/schema.rs"]
mod schema;

mod common;

use std::sync::Arc;

use common::*;
use oxigent_core::session::start_query;
use oxigent_model::mock::{MockModelClient, Turn};
use oxigent_model::seam::{ModelFailure, RawEvent};
use oxigent_protocol::{ContentBlock, Message, SystemMessage, UserContentBlock};
use serde_json::{Value, json};

fn partial(tools: &[Echo]) -> oxigent_core::session::SessionSpec {
    let mut spec = spec_with(tools);
    spec.partial_messages = true;
    spec
}

/// The payloads of the stream-event messages.
fn events(messages: &[Message]) -> Vec<Value> {
    messages
        .iter()
        .filter_map(|m| match m {
            Message::StreamEvent(e) => Some(e.event.clone()),
            _ => None,
        })
        .collect()
}

fn seven_events() -> Vec<(&'static str, Value)> {
    vec![
        (
            "message_start",
            json!({"type": "message_start", "message": {"id": "msg_1", "type": "message", "role": "assistant",
            "model": "claude-opus-5-5", "content": [], "stop_reason": null, "usage": {"input_tokens": 3, "output_tokens": 1}}}),
        ),
        (
            "content_block_start",
            json!({"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
        ),
        (
            "content_block_delta",
            json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "H"}}),
        ),
        (
            "content_block_delta",
            json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "i"}}),
        ),
        (
            "content_block_stop",
            json!({"type": "content_block_stop", "index": 0}),
        ),
        (
            "message_delta",
            json!({"type": "message_delta", "delta": {"stop_reason": "end_turn"}, "usage": {"output_tokens": 2}}),
        ),
        ("message_stop", json!({"type": "message_stop"})),
    ]
}

fn turn_of(events: &[(&str, Value)]) -> Turn {
    events.iter().fold(Turn::stream(), |t, (name, data)| {
        t.event(RawEvent::new(*name, data.clone()))
    })
}

#[tokio::test]
async fn ts_01044_a_text_response_yields_its_seven_event_kinds_in_order() {
    let mock = MockModelClient::new();
    let scripted = seven_events();
    mock.push(turn_of(&scripted));
    let messages = collect(start_query(partial(&[]), Arc::new(mock), prompt("Hi"))).await;
    let expected: Vec<Value> = scripted.into_iter().map(|(_, d)| d).collect();
    assert_eq!(
        events(&messages),
        expected,
        "exactly those 7 events, unchanged, in order"
    );
}

#[tokio::test]
async fn ts_01048_default_options_yield_no_stream_events() {
    let mock = MockModelClient::new();
    mock.push(turn_of(&seven_events()));
    let messages = collect(start_query(spec_with(&[]), Arc::new(mock), prompt("Hi"))).await;
    assert!(events(&messages).is_empty());
    assert_eq!(messages.len(), 3);
}

#[tokio::test]
async fn ts_01045_each_delta_kind_is_passed_on_unchanged() {
    let deltas = [
        json!({"type": "text_delta", "text": "abc"}),
        json!({"type": "input_json_delta", "partial_json": "{\"text\": \"x\"}"}),
        json!({"type": "thinking_delta", "thinking": "hmm"}),
    ];
    for delta in deltas {
        let block = match delta["type"].as_str().unwrap() {
            "text_delta" => json!({"type": "text", "text": ""}),
            "input_json_delta" => {
                json!({"type": "tool_use", "id": "t1", "name": "echo", "input": {}})
            }
            _ => json!({"type": "thinking", "thinking": "", "signature": ""}),
        };
        let mut scripted = seven_events();
        scripted[1].1 = json!({"type": "content_block_start", "index": 0, "content_block": block});
        scripted[2].1 = json!({"type": "content_block_delta", "index": 0, "delta": delta});
        scripted.remove(3);
        let mock = MockModelClient::new();
        mock.push(turn_of(&scripted));
        let messages = collect(start_query(partial(&[]), Arc::new(mock), prompt("Go"))).await;
        let forwarded = events(&messages);
        assert!(
            forwarded.iter().any(|e| e["delta"] == delta),
            "{delta} forwarded unchanged: {forwarded:?}"
        );
    }
}

#[tokio::test]
async fn ts_01046_each_complete_message_precedes_its_stop_event() {
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[text("Plan"), echo_call("t1", json!({"text": "x"}))],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("Done")], "end_turn"));
    let messages = collect(start_query(
        partial(&[echo]),
        Arc::new(mock),
        prompt("Plan and echo"),
    ))
    .await;
    let position =
        |pred: &dyn Fn(&Message) -> bool| messages.iter().position(pred).expect("present");
    let plan = position(
        &|m| matches!(m, Message::Assistant(a) if matches!(&a.message.content[0], ContentBlock::Text { text } if text == "Plan")),
    );
    let call = position(
        &|m| matches!(m, Message::Assistant(a) if matches!(a.message.content[0], ContentBlock::ToolUse { .. })),
    );
    let stop = |index: u64| move |m: &Message| matches!(m, Message::StreamEvent(e) if e.event["type"] == "content_block_stop" && e.event["index"] == index);
    assert!(plan < position(&stop(0)));
    assert!(call < position(&stop(1)));
}

#[tokio::test(start_paused = true)]
async fn ts_01047_a_stream_cut_by_a_transport_failure_is_closed_with_message_stop() {
    let mock = MockModelClient::new();
    let scripted = seven_events();
    mock.push(turn_of(&scripted[..3]).fail(ModelFailure::Connection {
        message: "reset by peer".into(),
    }));
    for _ in 0..10 {
        mock.push(Turn::failure(ModelFailure::Connection {
            message: "down".into(),
        }));
    }
    let messages = collect(start_query(partial(&[]), Arc::new(mock), prompt("Hi"))).await;
    let delta_at = messages
        .iter()
        .position(
            |m| matches!(m, Message::StreamEvent(e) if e.event["type"] == "content_block_delta"),
        )
        .expect("delta delivered");
    assert!(
        matches!(&messages[delta_at + 1], Message::StreamEvent(e) if e.event == json!({"type": "message_stop"})),
        "the next item closes response 1: {:?}",
        messages[delta_at + 1]
    );
    assert!(matches!(messages.last(), Some(Message::Result(_))));
}

#[tokio::test]
async fn ts_01031_a_tool_using_session_hits_the_expected_arms() {
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(response(
        "msg_1",
        &[echo_call("t1", json!({"text": "x"}))],
        "tool_use",
    ));
    mock.push(response("msg_2", &[text("Done")], "end_turn"));
    let messages = collect(start_query(partial(&[echo]), Arc::new(mock), prompt("go"))).await;
    let mut arms = std::collections::BTreeSet::new();
    for message in &messages {
        let arm = match message {
            Message::System(SystemMessage::Init(_)) => "system init",
            Message::System(_) => "system other",
            Message::StreamEvent(_) => "stream event",
            Message::Assistant(_) => "assistant",
            Message::User(u)
                if u.message
                    .content
                    .iter()
                    .any(|b| matches!(b, UserContentBlock::ToolResult(_))) =>
            {
                "user with tool result"
            }
            Message::User(_) => "user",
            Message::Result(_) => "result",
            Message::Unknown(_) => "unknown",
            _ => "unknown",
        };
        arms.insert(arm);
    }
    let expected: std::collections::BTreeSet<&str> = [
        "system init",
        "stream event",
        "assistant",
        "user with tool result",
        "result",
    ]
    .into_iter()
    .collect();
    assert_eq!(arms, expected);
}

#[tokio::test]
async fn partial_unknown_events_are_forwarded_and_pings_are_not() {
    let mock = MockModelClient::new();
    let mut scripted = seven_events();
    scripted.insert(1, ("ping", json!({"type": "ping"})));
    scripted.insert(2, ("future_event", json!({"type": "future_event", "n": 1})));
    mock.push(turn_of(&scripted));
    let messages = collect(start_query(partial(&[]), Arc::new(mock), prompt("Hi"))).await;
    let kinds: Vec<String> = events(&messages)
        .iter()
        .map(|e| e["type"].as_str().unwrap().to_owned())
        .collect();
    assert!(kinds.contains(&"future_event".to_owned()));
    assert!(!kinds.contains(&"ping".to_owned()));
    assert_eq!(kinds.len(), 8);
}

// ---- C001-T-125: later event types and ping (D-014, Q-streamevent-01) -----------------------

/// The response of C001-TS-01112 and 01113: message_start, then `extra`, then content_block_start,
/// content_block_delta "Hi", content_block_stop, message_delta and message_stop.
fn hi_events(extra: &[(&'static str, Value)]) -> Vec<(&'static str, Value)> {
    let mut scripted = seven_events();
    scripted[2].1 = json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "Hi"}});
    scripted.remove(3);
    for (i, event) in extra.iter().enumerate() {
        scripted.insert(1 + i, event.clone());
    }
    scripted
}

fn assert_success(messages: &[Message]) {
    match messages.last() {
        Some(Message::Result(r)) => {
            assert_eq!(r.subtype, oxigent_protocol::ResultSubtype::Success);
            assert!(!r.is_error);
        }
        other => panic!("the last message is the result: {other:?}"),
    }
}

#[tokio::test]
async fn ts_01112_an_event_of_a_later_type_is_emitted_unchanged_in_its_place() {
    let schemas = schema::Schemas::published().expect("schemas/v1 loads");
    let rows = [
        (
            "future_event",
            json!({"type": "future_event", "data": {"n": 1, "note": "later"}}),
        ),
        ("future_event", json!({"type": "future_event"})),
        (
            "block_annotation",
            json!({"type": "block_annotation", "index": 0, "label": "cite"}),
        ),
    ];
    for (name, event) in rows {
        let scripted = hi_events(&[(name, event.clone())]);
        let mock = MockModelClient::new();
        mock.push(turn_of(&scripted));
        let messages = collect(start_query(partial(&[]), Arc::new(mock), prompt("Hi"))).await;
        let expected: Vec<Value> = scripted.iter().map(|(_, d)| d.clone()).collect();
        assert_eq!(expected.len(), 7);
        assert_eq!(
            events(&messages),
            expected,
            "{event}: those 7 events in order"
        );
        let second = messages
            .iter()
            .filter(|m| matches!(m, Message::StreamEvent(_)))
            .nth(1)
            .expect("a second stream event");
        let written = second.to_json();
        assert_eq!(written["event"], event, "unchanged");
        schemas.assert_valid("message.schema.json", &written);
        assert_success(&messages);
    }
}

#[tokio::test]
async fn ts_01113_a_ping_event_is_not_emitted() {
    let ping = ("ping", json!({"type": "ping"}));
    let mut scripted = hi_events(std::slice::from_ref(&ping));
    // The second ping comes right after the content_block_delta "Hi".
    scripted.insert(4, ping);
    assert_eq!(scripted[3].1["delta"]["text"], "Hi");
    let mock = MockModelClient::new();
    mock.push(turn_of(&scripted));
    let messages = collect(start_query(partial(&[]), Arc::new(mock), prompt("Hi"))).await;
    let expected: Vec<Value> = hi_events(&[]).into_iter().map(|(_, d)| d).collect();
    assert_eq!(events(&messages), expected);
    assert!(events(&messages).iter().all(|e| e["type"] != "ping"));
    assert_success(&messages);
}
