//! C001-TC-027 (C001-T-029): the max-turns limit and the budget on the session task with the
//! mocked model client (C001-REQ-0132 to C001-REQ-0134). C001-TS-01057 to C001-TS-01060,
//! C001-TS-01062 to C001-TS-01065, C001-TS-01017. The option checks C001-TS-01066 to
//! C001-TS-01069 are facade-builder checks and run in `crates/oxigent/tests/limit_options.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod common;

use std::sync::Arc;
use std::time::Duration;

use common::{Echo, collect, costing, echo_call, prompt, response, result_of, spec_with, text};
use futures_util::StreamExt;
use oxigent_core::session::limits::Limits;
use oxigent_core::session::{SessionSpec, start_client, start_query};
use oxigent_model::mock::MockModelClient;
use oxigent_protocol::{Message, ResultMessage, ResultSubtype, TerminalReason};
use serde_json::json;

fn limited(echo: &Echo, max_turns: Option<u32>, max_budget_usd: Option<f64>) -> SessionSpec {
    let mut spec = spec_with(std::slice::from_ref(echo));
    spec.limits = Limits {
        max_turns,
        max_budget_usd,
    };
    spec
}

fn echo_response(i: usize) -> oxigent_model::mock::Turn {
    response(
        &format!("msg_{i}"),
        &[echo_call(&format!("t{i}"), json!({"text": "x"}))],
        "tool_use",
    )
}

async fn run(spec: SessionSpec, mock: &MockModelClient, text: &str) -> ResultMessage {
    let messages = collect(start_query(spec, Arc::new(mock.clone()), prompt(text))).await;
    result_of(&messages).clone()
}

#[tokio::test]
async fn ts_01057_the_limit_stops_the_turn_before_the_second_rounds_calls() {
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(echo_response(1));
    mock.push(echo_response(2));
    mock.push(response("msg_3", &[text("Done")], "end_turn"));
    let result = run(limited(&echo, Some(2), None), &mock, "Echo repeatedly").await;
    assert_eq!(result.subtype, ResultSubtype::ErrorMaxTurns);
    assert_eq!(result.terminal_reason, Some(TerminalReason::MaxTurns));
    assert_eq!(mock.requests().len(), 2);
    assert_eq!(echo.calls(), 1);
}

#[tokio::test]
async fn ts_01058_ending_on_the_last_allowed_request_is_a_success() {
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(echo_response(1));
    mock.push(response("msg_2", &[text("Done")], "end_turn"));
    let result = run(limited(&echo, Some(2), None), &mock, "Echo once").await;
    assert_eq!(result.subtype, ResultSubtype::Success);
    assert_eq!(result.terminal_reason, Some(TerminalReason::Completed));
}

#[tokio::test]
async fn ts_01059_a_limit_of_1_runs_no_tool_call() {
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(echo_response(1));
    let result = run(limited(&echo, Some(1), None), &mock, "Echo").await;
    assert_eq!(result.subtype, ResultSubtype::ErrorMaxTurns);
    assert_eq!(echo.calls(), 0);
}

#[tokio::test]
async fn ts_01060_no_limit_set_lets_30_rounds_run() {
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    for i in 1..=30 {
        mock.push(echo_response(i));
    }
    mock.push(response("msg_31", &[text("Done")], "end_turn"));
    let result = run(limited(&echo, None, None), &mock, "Echo 30 times").await;
    assert_eq!(result.subtype, ResultSubtype::Success);
    assert_eq!(result.num_turns, 31);
}

#[tokio::test]
async fn ts_01062_one_response_overshoots_the_budget() {
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(costing(
        "msg_1",
        &[echo_call("t1", json!({"text": "x"}))],
        "tool_use",
        0.012,
    ));
    let result = run(limited(&echo, None, Some(0.01)), &mock, "Echo").await;
    assert_eq!(result.subtype, ResultSubtype::ErrorMaxBudgetUsd);
    assert_eq!(
        result.terminal_reason,
        Some(TerminalReason::BudgetExhausted)
    );
    assert!(
        (result.total_cost_usd - 0.012).abs() < 1e-12,
        "{}",
        result.total_cost_usd
    );
    assert_eq!(echo.calls(), 0);
    assert_eq!(mock.requests().len(), 1);
}

#[tokio::test]
async fn ts_01063_cumulative_cost_against_a_budget_of_0_01() {
    for (cost, subtype) in [
        (0.0100, ResultSubtype::ErrorMaxBudgetUsd),
        (0.0099, ResultSubtype::Success),
    ] {
        let echo = Echo::new("echo");
        let mock = MockModelClient::new();
        mock.push(costing(
            "msg_1",
            &[echo_call("t1", json!({"text": "x"}))],
            "tool_use",
            cost,
        ));
        mock.push(response("msg_2", &[text("Done")], "end_turn"));
        let result = run(limited(&echo, None, Some(0.01)), &mock, "Echo").await;
        assert_eq!(result.subtype, subtype, "cost {cost}");
    }
}

#[tokio::test]
async fn ts_01064_an_overshoot_on_an_end_turn_response_ends_with_success() {
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(costing("msg_1", &[text("Done")], "end_turn", 0.012));
    let result = run(limited(&echo, None, Some(0.01)), &mock, "Answer").await;
    assert_eq!(result.subtype, ResultSubtype::Success);
    assert!((result.total_cost_usd - 0.012).abs() < 1e-12);
}

async fn next_result(stream: &mut oxigent_core::session::MessageStream) -> ResultMessage {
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

#[tokio::test]
async fn ts_01065_turn_2_starts_with_a_cumulative_cost() {
    let rows = [
        (0.012, ResultSubtype::ErrorMaxBudgetUsd, 0),
        (0.010, ResultSubtype::ErrorMaxBudgetUsd, 0),
        (0.009, ResultSubtype::Success, 1),
    ];
    for (cost, subtype, requests) in rows {
        let echo = Echo::new("echo");
        let mock = MockModelClient::new();
        mock.push(costing("msg_1", &[text("One")], "end_turn", cost));
        mock.push(response("msg_2", &[text("Two")], "end_turn"));
        let (handle, mut stream) =
            start_client(limited(&echo, None, Some(0.01)), Arc::new(mock.clone()));
        handle.send("First").await.unwrap();
        next_result(&mut stream).await;
        handle.send("Next").await.unwrap();
        let result = next_result(&mut stream).await;
        assert_eq!(result.subtype, subtype, "cost {cost}");
        assert_eq!(mock.requests().len() - 1, requests, "cost {cost}");
    }
}

#[tokio::test]
async fn ts_01017_continuations_are_bounded_by_the_max_turns_limit() {
    let echo = Echo::new("echo");
    let mock = MockModelClient::new();
    mock.push(response("msg_1", &[text("Searching")], "pause_turn"));
    mock.push(response("msg_2", &[text("Still searching")], "pause_turn"));
    mock.push(response("msg_3", &[text("Done")], "end_turn"));
    let result = run(limited(&echo, Some(2), None), &mock, "Search the web").await;
    assert_eq!(result.subtype, ResultSubtype::ErrorMaxTurns);
    assert_eq!(mock.requests().len(), 2);
}
