//! Extension of C001-TC-008 (C001-T-115): model selection seen in the request over HTTP
//! (C001-REQ-0211, C001-REQ-0212). C001-TS-02023 to C001-TS-02025.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use oxigent::{Message, SystemMessage};
use oxigent_it::mock_api::{MockApi, Response};
use oxigent_model::table::ModelTable;
use support::{against, run, text_response};

/// The model field of the only request of a query run with `model` (or none).
async fn requested_model(model: Option<&str>) -> (String, Vec<Message>) {
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&text_response("msg_1", "Ok")));
    let mut builder = against(&api.base_url(), "model");
    if let Some(model) = model {
        builder = builder.model(model);
    }
    let messages = run("Hi", builder.build().unwrap()).await;
    let requests = api.requests();
    assert_eq!(requests.len(), 1);
    (
        requests[0].body["model"].as_str().unwrap().to_owned(),
        messages,
    )
}

#[tokio::test]
async fn ts_02023_every_alias_of_the_model_table_resolves() {
    let table = ModelTable::release().unwrap();
    let aliases: Vec<_> = table.aliases().collect();
    assert!(!aliases.is_empty());
    for (alias, id) in aliases {
        let (model, _) = requested_model(Some(alias)).await;
        assert_eq!(model, id, "alias {alias}");
    }
}

#[tokio::test]
async fn ts_02024_a_non_alias_value_passes_unchanged() {
    let table = ModelTable::release().unwrap();
    let full_id = table.default_model().to_owned();
    for value in [full_id.as_str(), "my-gateway/model-x"] {
        let (model, _) = requested_model(Some(value)).await;
        assert_eq!(model, value);
    }
}

#[tokio::test]
async fn ts_02025_with_no_model_set_the_default_model_is_used() {
    let default = ModelTable::release().unwrap().default_model().to_owned();
    let (model, messages) = requested_model(None).await;
    assert_eq!(model, default);
    let Some(Message::System(SystemMessage::Init(init))) = messages.first() else {
        panic!("init first")
    };
    assert_eq!(init.model, default);
}
