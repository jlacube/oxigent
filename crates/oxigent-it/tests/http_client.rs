//! Extension of C001-TC-011 (C001-T-115): credential headers on every request of a tool round and
//! the base-URL option winning over an invalid variable, over HTTP (C001-REQ-0201, C001-REQ-0202,
//! C001-REQ-0204). C001-TS-02001, C001-TS-02003, C001-TS-02079.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use oxigent::ResultSubtype;
use oxigent_it::mock_api::{MockApi, Response};
use support::{echo_call, result_of, run, scrubbed, text_response, with_echo};

fn tool_round(api: &MockApi) {
    api.push(Response::sse(&echo_call("msg_1", "toolu_1", "x")));
    api.push(Response::sse(&text_response("msg_2", "Ok")));
}

#[tokio::test]
async fn ts_02001_both_requests_of_a_tool_round_carry_the_key() {
    let api = MockApi::start().await.unwrap();
    tool_round(&api);
    let options = with_echo(scrubbed("02001"))
        .api_key("sk-test-canary-1")
        .base_url(api.base_url())
        .build()
        .unwrap();
    let messages = run("Use the tool", options).await;
    assert_eq!(result_of(&messages).subtype, ResultSubtype::Success);
    let requests = api.requests();
    assert_eq!(requests.len(), 2);
    for request in &requests {
        assert_eq!(request.header("x-api-key"), Some("sk-test-canary-1"));
        assert_eq!(request.header("authorization"), None);
    }
}

#[tokio::test]
async fn ts_02003_a_gateway_bearer_token() {
    let api = MockApi::start().await.unwrap();
    tool_round(&api);
    let options = with_echo(scrubbed("02003"))
        .bearer_token("tok-canary-2")
        .base_url(api.base_url())
        .build()
        .unwrap();
    run("Use the tool", options).await;
    let requests = api.requests();
    assert_eq!(requests.len(), 2);
    for request in &requests {
        assert_eq!(request.header("authorization"), Some("Bearer tok-canary-2"));
        assert_eq!(request.header("x-api-key"), None);
    }
}

#[tokio::test]
async fn ts_02079_an_invalid_variable_is_not_read_when_the_option_is_set() {
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_1", "Ok")));
    let options = scrubbed("02079")
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .settings_json(r#"{"env": {"ANTHROPIC_BASE_URL": "not a url"}}"#)
        .build()
        .unwrap();
    let messages = run("Hi", options).await;
    assert_eq!(api.requests().len(), 1);
    assert_eq!(result_of(&messages).subtype, ResultSubtype::Success);
}
