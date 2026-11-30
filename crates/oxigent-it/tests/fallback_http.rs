//! Extension of C001-TC-023 (C001-T-118): fallback models through the options builder and over
//! HTTP, with 529 retries on the paused clock of the mock Messages API (C001-REQ-0213 to
//! C001-REQ-0215). C001-TS-02026 to C001-TS-02028, C001-TS-02030 to C001-TS-02032.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::time::Duration;

use futures_util::StreamExt;
use oxigent::{
    Client, ConfigErrorKind, Error, Message, ResultMessage, ResultSubtype, RetryPolicy,
    SystemMessage, TerminalReason,
};
use oxigent_it::mock_api::{MockApi, RecordedRequest, Response};
use oxigent_model::table::ModelTable;
use support::{against, result_of, run, scrubbed, text_reply, virtual_time};

fn model_of(request: &RecordedRequest) -> String {
    request.body["model"].as_str().unwrap().to_owned()
}

fn busy() -> Response {
    Response::error(529, "overloaded_error", "busy")
}

fn two_retries() -> RetryPolicy {
    RetryPolicy::default().with_max_retries(2)
}

#[test]
fn ts_02026_invalid_fallback_lists_are_rejected() {
    let table = ModelTable::release().unwrap();
    let (alias, full) = table.aliases().next().unwrap();
    let rows: Vec<(&str, Vec<&str>, &str)> = vec![
        ("model-a", vec!["model-a"], "model-a"),
        (alias, vec![full], full),
        ("model-a", vec!["model-b", "model-b"], "model-b"),
    ];
    for (model, fallbacks, named) in rows {
        let error = scrubbed("02026")
            .model(model)
            .fallback_models(fallbacks.clone())
            .build()
            .expect_err("rejected");
        match error {
            Error::Config(c) => {
                assert_eq!(
                    c.kind,
                    ConfigErrorKind::DuplicateFallback {
                        model: named.to_owned()
                    }
                );
                assert!(c.to_string().contains(named), "{c}");
            }
            other => panic!("{model} {fallbacks:?}: {other:?}"),
        }
    }
}

#[test]
fn ts_02027_distinct_fallbacks_are_accepted() {
    scrubbed("02027")
        .model("model-a")
        .fallback_models(["model-b", "model-c"])
        .build()
        .unwrap();
}

async fn next_result(stream: &mut oxigent::MessageStream) -> ResultMessage {
    loop {
        let message = tokio::time::timeout(Duration::from_secs(10), stream.next())
            .await
            .expect("in time")
            .expect("open")
            .expect("ok");
        if let Message::Result(result) = message {
            return result;
        }
    }
}

#[tokio::test]
async fn ts_02028_a_refusal_on_the_primary_model() {
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_reply(
        "msg_1", "No", "model-a", "refusal",
    )));
    api.push(Response::sse(&text_reply(
        "msg_2", "Ok", "model-b", "end_turn",
    )));
    api.push(Response::sse(&text_reply(
        "msg_3", "Again", "model-b", "end_turn",
    )));
    let options = against(&api.base_url(), "02028")
        .model("model-a")
        .fallback_models(["model-b", "model-c"])
        .build()
        .unwrap();
    let (client, mut stream) = Client::connect(options).await.unwrap();
    client.send("Task").await.unwrap();
    let first = next_result(&mut stream).await;
    assert_eq!(first.subtype, ResultSubtype::Success);
    client.send("Next").await.unwrap();
    let second = next_result(&mut stream).await;
    let requests = api.requests();
    assert_eq!(requests.len(), 3);
    assert_eq!(model_of(&requests[0]), "model-a");
    assert_eq!(model_of(&requests[1]), "model-b");
    assert_eq!(requests[0].body["messages"], requests[1].body["messages"]);
    assert_eq!(
        model_of(&requests[2]),
        "model-b",
        "the next turn stays on model-b"
    );
    assert!(second.model_usage.contains_key("model-a"));
    assert!(second.model_usage.contains_key("model-b"));
}

#[tokio::test(start_paused = true)]
async fn ts_02030_a_persistent_529_on_the_primary_model_moves_to_the_fallback() {
    let api = MockApi::start().await.unwrap();
    for _ in 0..3 {
        api.push(busy());
    }
    api.push(Response::sse(&text_reply(
        "msg_b", "Ok", "model-b", "end_turn",
    )));
    let options = against(&api.base_url(), "02030")
        .model("model-a")
        .fallback_models(["model-b"])
        .retry_policy(two_retries())
        .build()
        .unwrap();
    let messages = virtual_time(run("Task", options)).await;
    let models: Vec<_> = api.requests().iter().map(model_of).collect();
    assert_eq!(models, ["model-a", "model-a", "model-a", "model-b"]);
    let retries = messages
        .iter()
        .filter(|m| matches!(m, Message::System(SystemMessage::ApiRetry(_))))
        .count();
    assert_eq!(retries, 2);
    assert_eq!(result_of(&messages).subtype, ResultSubtype::Success);
}

#[tokio::test(start_paused = true)]
async fn ts_02031_a_persistent_503_does_not_trigger_a_fallback() {
    let api = MockApi::start().await.unwrap();
    for _ in 0..3 {
        api.push(Response::error(503, "api_error", "unavailable"));
    }
    let options = against(&api.base_url(), "02031")
        .model("model-a")
        .fallback_models(["model-b"])
        .retry_policy(two_retries())
        .build()
        .unwrap();
    let messages = virtual_time(run("Task", options)).await;
    assert!(api.requests().iter().all(|r| model_of(r) != "model-b"));
    let result = result_of(&messages);
    assert_eq!(result.terminal_reason, Some(TerminalReason::ApiError));
    assert_eq!(result.api_error_status, Some(503));
}

#[tokio::test(start_paused = true)]
async fn ts_02032_a_persistent_529_without_a_fallback() {
    let api = MockApi::start().await.unwrap();
    for _ in 0..3 {
        api.push(busy());
    }
    let options = against(&api.base_url(), "02032")
        .retry_policy(two_retries())
        .build()
        .unwrap();
    let messages = virtual_time(run("Task", options)).await;
    assert_eq!(api.requests().len(), 3);
    let result = result_of(&messages);
    assert_eq!(result.terminal_reason, Some(TerminalReason::ApiError));
    assert_eq!(result.api_error_status, Some(529));
}
