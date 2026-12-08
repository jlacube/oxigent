//! D-061 (C001-T-107; C001-REQ-0232): each request is priced by the model the session sent it
//! to, not by the model ID the answer names. Found by oracle run 48021133127, C001-TS-02070: the
//! API answered `claude-haiku-4-5` requests with the dated ID `claude-haiku-4-5-20251001`, which
//! the model table does not list, and the SDK reported a cost of 0.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use oxigent::Message;
use oxigent_it::mock_api::{MockApi, Response};
use support::{against, run, temp_dir, text_response_from};

#[tokio::test]
async fn a_dated_model_id_in_the_answer_is_priced_by_the_model_sent_d_061() {
    let w = temp_dir("d061");
    let api = MockApi::start().await.unwrap();
    // The answer names the dated snapshot ID; it reports 10 input and 5 output tokens.
    api.push(Response::sse(&text_response_from(
        "msg_d",
        "hello",
        "claude-haiku-4-5-20251001",
    )));
    let options = against(&api.base_url(), "d061")
        .cwd(&w)
        .model("claude-haiku-4-5")
        .build()
        .unwrap();
    let messages = run("Say hello", options).await;
    let Some(Message::Result(result)) = messages.last() else {
        panic!("a result last");
    };
    let json = serde_json::to_value(result).unwrap();
    // claude-haiku-4-5: 1 USD per million input tokens, 5 USD per million output tokens.
    let expected = 10.0 * 1.0 / 1e6 + 5.0 * 5.0 / 1e6;
    let cost = json["total_cost_usd"].as_f64().unwrap();
    assert!(
        (cost - expected).abs() < 1e-12,
        "cost {cost}, expected {expected}: {json}"
    );
    assert!(
        json["model_usage"].get("claude-haiku-4-5").is_some(),
        "{}",
        json["model_usage"]
    );
}
