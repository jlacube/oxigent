//! C001-T-113 extension of C001-TC-018: custom-tool calls with valid and invalid input through
//! the session task and the mocked model client. C001-TS-03002, 03007, 03009, 03045.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod common;

use std::sync::Arc;

use common::*;
use futures_util::StreamExt;
use oxigent_core::session::{start_client, start_query};
use oxigent_model::mock::MockModelClient;
use oxigent_protocol::{Message, ResultSubtype};
use serde_json::json;

#[tokio::test]
async fn ts_03002_tool_registered_on_a_client_is_listed_in_both_turns() {
    let lookup = Fixture::lookup_order(Behavior::Lookup);
    let mock = MockModelClient::new();
    mock.push(response("m1", &[text("one")], "end_turn"));
    mock.push(response("m2", &[text("two")], "end_turn"));
    let (handle, mut stream) = start_client(spec_fixtures(&[lookup]), Arc::new(mock.clone()));
    let _init = stream.next().await;
    for question in ["First", "Second"] {
        handle.send(question).await.expect("sent");
        while !matches!(stream.next().await, Some(Message::Result(_))) {}
    }
    handle.close().await;
    for request in mock.requests() {
        let tools = request.body["tools"]
            .as_array()
            .expect("tools listed")
            .clone();
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0]["name"], "lookup_order");
        assert_eq!(tools[0]["description"], "Looks up an order");
        assert_eq!(
            tools[0]["input_schema"],
            json!({"type":"object","properties":{"order_id":{"type":"string"}},"required":["order_id"]})
        );
    }
    assert_eq!(mock.requests().len(), 2);
}

#[tokio::test]
async fn ts_03007_wrong_type_for_a_custom_tool_field() {
    let lookup = Fixture::lookup_order(Behavior::Lookup);
    let mock = MockModelClient::new();
    mock.push(response(
        "m1",
        &[call("toolu_01", "lookup_order", json!({"order_id": 42}))],
        "tool_use",
    ));
    mock.push(response("m2", &[text("ok")], "end_turn"));
    let _ = collect(start_query(
        spec_fixtures(std::slice::from_ref(&lookup)),
        Arc::new(mock.clone()),
        prompt("Find order 42"),
    ))
    .await;
    let results = results_of_request(&mock, 1);
    assert_eq!(results[0]["tool_use_id"], "toolu_01");
    assert_eq!(results[0]["is_error"], true);
    assert!(
        result_text(&results[0]).contains("order_id"),
        "{}",
        result_text(&results[0])
    );
    assert_eq!(lookup.run_count(), 0);
}

#[tokio::test]
async fn ts_03009_hostile_input_is_refused_without_running_the_tool() {
    let deep = format!("{}1{}", "{\"a\":".repeat(10_000), "}".repeat(10_000));
    let cases = [
        call_raw("toolu_03", "lookup_order", "\"rm -rf /\"".to_owned()),
        call_raw("toolu_03", "lookup_order", deep),
        call("toolu_03", "lookup_order", json!({"order_id": null})),
    ];
    for block in cases {
        let lookup = Fixture::lookup_order(Behavior::Lookup);
        let mock = MockModelClient::new();
        mock.push(response("m1", &[block], "tool_use"));
        mock.push(response("m2", &[text("ok")], "end_turn"));
        let messages = collect(start_query(
            spec_fixtures(std::slice::from_ref(&lookup)),
            Arc::new(mock.clone()),
            prompt("Find the order"),
        ))
        .await;
        let results = results_of_request(&mock, 1);
        assert_eq!(results[0]["tool_use_id"], "toolu_03");
        assert_eq!(results[0]["is_error"], true);
        assert_eq!(lookup.run_count(), 0);
        assert!(matches!(messages.last(), Some(Message::Result(_))));
    }
}

#[tokio::test]
async fn ts_03045_call_input_is_validated_in_the_schemas_draft_07_dialect() {
    let tuple = Fixture::with(
        "tuple_tool",
        false,
        json!({"$schema":"http://json-schema.org/draft-07/schema#","type":"object",
               "properties":{"p":{"type":"array","items":[{"type":"string"},{"type":"number"}]}}}),
        Behavior::Lookup,
    );
    let mock = MockModelClient::new();
    mock.push(response(
        "m1",
        &[
            call("toolu_A", "tuple_tool", json!({"p": ["x", 1]})),
            call("toolu_B", "tuple_tool", json!({"p": [1, "x"]})),
        ],
        "tool_use",
    ));
    mock.push(response("m2", &[text("ok")], "end_turn"));
    let messages = collect(start_query(
        spec_fixtures(std::slice::from_ref(&tuple)),
        Arc::new(mock.clone()),
        prompt("Use the tuple tool"),
    ))
    .await;
    assert_eq!(tuple.run_count(), 1);
    assert_eq!(tuple.runs.lock().unwrap()[0].0, "toolu_A");
    let results = results_of_request(&mock, 1);
    assert_eq!(results[1]["tool_use_id"], "toolu_B");
    assert_eq!(results[1]["is_error"], true);
    assert!(result_text(&results[1]).starts_with("Invalid input for tuple_tool: "));
    assert_eq!(result_of(&messages).subtype, ResultSubtype::Success);
}
