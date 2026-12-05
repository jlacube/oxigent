//! C001-T-124 (extension of C001-TC-024): the compaction-threshold rows that need the facade's
//! options and settings layers, through `query()` against the mock Messages API server:
//! C001-TS-1049 (the `autoCompactWindow` key of the user settings file), C001-TS-1050 (an invalid
//! value skipped with a warning) and C001-TS-1051 (an option below 100 000 rejected). The other
//! threshold rows run with the mocked model client in `crates/oxigent-core/tests/compaction.rs`.
//! `test-model-200k` is not in the capability table: its threshold is 167 000 (C001-REQ-1002).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use futures_util::StreamExt;
use oxigent::{Error, OptionsBuilder, SettingSource, query};
use oxigent_it::mock_api::{MockApi, Response};
use oxigent_it::sink::RecordingSink;
use serde_json::{Value, json};
use support::{scrubbed, temp_dir, text_response, tool_calls};

const MODEL: &str = "test-model-200k";

/// A response of `MODEL` with one call of the Read tool and context size `size`.
fn sized_call(size: u64) -> String {
    let sse = tool_calls(
        "msg_t",
        &[("toolu_1", "Read", json!({"file_path": "a.txt"}))],
        "tool_use",
    );
    // The fixture's message_start reports 10 input tokens; the output tokens follow in its
    // message_delta, so the context size is at least `size`.
    assert!(sse.contains("\"input_tokens\":10"));
    sse.replacen(
        "\"input_tokens\":10",
        &format!("\"input_tokens\":{}", size - 1),
        1,
    )
}

fn builder(api: &MockApi, name: &str) -> (OptionsBuilder, std::path::PathBuf) {
    let root = temp_dir(name);
    std::fs::create_dir_all(root.join("proj")).unwrap();
    std::fs::write(root.join("proj").join("a.txt"), "a\n").unwrap();
    let builder = scrubbed(name)
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .model(MODEL)
        .cwd(root.join("proj"))
        .storage_dir(root.join("store"))
        .allowed_tools(["Read"]);
    (builder, root)
}

/// Whether the request after the tool call is a summary request.
fn summary_after_call(api: &MockApi) -> bool {
    let requests = api.requests();
    let body: &Value = &requests[1].body;
    body["messages"].to_string().contains("summary")
        && !body["messages"]
            .to_string()
            .contains("\"tool_use_id\":\"toolu_1\"")
}

async fn drain(options: oxigent::Options) {
    let mut stream = query("go".to_owned(), options);
    while let Some(item) = stream.next().await {
        item.unwrap();
    }
}

#[tokio::test]
async fn usage_fixture_carries_the_scripted_size() {
    // The fixture's usage line is the one `sized_call` rewrites.
    assert!(sized_call(120_000).contains("\"input_tokens\":119999"));
}

#[tokio::test]
async fn ts_1049_threshold_set_in_the_user_settings_file() {
    let api = MockApi::start().await.unwrap();
    let (builder, root) = builder(&api, "ct1049");
    std::fs::create_dir_all(root.join("store")).unwrap();
    std::fs::write(
        root.join("store").join("settings.json"),
        json!({"autoCompactWindow": 120_000}).to_string(),
    )
    .unwrap();
    api.push(Response::sse(&sized_call(120_000)));
    api.push(Response::sse(&text_response("msg_s", "SUMMARY-ALPHA")));
    api.push(Response::sse(&text_response("msg_c", "done")));
    drain(
        builder
            .setting_sources([SettingSource::User])
            .build()
            .unwrap(),
    )
    .await;
    assert!(
        summary_after_call(&api),
        "a summary request follows the call"
    );
    let _ = std::fs::remove_dir_all(root);
}

#[tokio::test]
async fn ts_1050_an_invalid_threshold_in_a_settings_file_is_skipped_with_a_warning() {
    let api = MockApi::start().await.unwrap();
    let (builder, root) = builder(&api, "ct1050");
    std::fs::create_dir_all(root.join("store")).unwrap();
    std::fs::write(
        root.join("store").join("settings.json"),
        json!({"autoCompactWindow": "a lot"}).to_string(),
    )
    .unwrap();
    api.push(Response::sse(&sized_call(160_000)));
    api.push(Response::sse(&text_response("msg_c", "done")));
    let sink = RecordingSink::new();
    drain(
        builder
            .setting_sources([SettingSource::User])
            .diagnostics(sink.clone())
            .build()
            .unwrap(),
    )
    .await;
    assert!(
        sink.records()
            .iter()
            .any(|d| d.message.contains("autoCompactWindow")),
        "{:?}",
        sink.messages()
    );
    assert_eq!(api.requests().len(), 2);
    assert!(!summary_after_call(&api));
    let _ = std::fs::remove_dir_all(root);
}

#[tokio::test]
async fn ts_1051_a_threshold_below_the_minimum_is_rejected() {
    for value in [99_999, 0] {
        let api = MockApi::start().await.unwrap();
        let (builder, root) = builder(&api, "ct1051");
        match builder.compaction_threshold(value).build() {
            Err(error @ Error::Config(_)) => {
                if let Error::Config(config) = &error {
                    assert_eq!(config.option, "compaction_threshold", "{value}");
                }
            }
            other => panic!("{value}: {:?}", other.err()),
        }
        assert!(api.requests().is_empty());
        let _ = std::fs::remove_dir_all(root);
    }
}
