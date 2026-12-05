//! C001-TC-103 (C001-T-028): the model client follows no redirect (C001-REQ-0241). A 3xx answer
//! is a non-retried API error naming the status; no request reaches the `Location`, so no
//! credential leaves for another host. C001-TS-02092 and C001-TS-02093.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use futures_util::StreamExt;
use oxigent::{Message, Options, SystemMessage, TerminalReason, query};
use oxigent_it::mock_api::{MockApi, Response};

fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("oxigent-redirect-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

#[tokio::test]
async fn ts_02092_a_redirect_to_another_server_is_not_followed() {
    for status in [300_u16, 301, 302, 303, 307, 308, 399] {
        let api = MockApi::start().await.expect("mock api");
        let other = MockApi::start().await.expect("server R");
        let location = format!("{}/v1/messages", other.base_url());
        api.push(Response::raw(status, b"").header("location", &location));
        // The default retry policy (10 retries).
        let options = Options::builder()
            .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
            .persist_session(false)
            .cwd(temp_dir("02092"))
            .api_key("sk-test-0001")
            .base_url(api.base_url())
            .env("ANTHROPIC_AUTH_TOKEN", "")
            .env("NO_PROXY", "*")
            .build()
            .expect("built");
        let messages: Vec<Message> = query("Hi", options)
            .map(|m| m.expect("message"))
            .collect()
            .await;
        assert!(
            !messages
                .iter()
                .any(|m| matches!(m, Message::System(SystemMessage::ApiRetry(_)))),
            "HTTP {status}: no API retry message"
        );
        let Some(Message::Result(result)) = messages.last() else {
            panic!("a result last")
        };
        assert!(result.is_error, "HTTP {status}");
        assert_eq!(result.terminal_reason, Some(TerminalReason::ApiError));
        assert_eq!(
            result.api_error_status, None,
            "HTTP {status}: no HTTP status carried"
        );
        let text = result.result.as_deref().unwrap_or_default();
        assert!(text.contains(&format!("HTTP {status}")), "{text}");
        assert!(text.contains("redirect not followed"), "{text}");
        assert_eq!(api.requests().len(), 1, "HTTP {status}");
        assert!(
            other.requests().is_empty(),
            "HTTP {status}: R received a request"
        );
    }
}

#[tokio::test]
async fn ts_02093_a_redirect_to_the_same_server_is_not_followed_either() {
    let api = MockApi::start().await.expect("mock api");
    api.push(Response::raw(307, b"").header("location", "/v1/messages?retry=1"));
    let options = Options::builder().storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id()))).persist_session(false)
        .cwd(temp_dir("02093"))
        .base_url(api.base_url())
        // The runtime reads its credential variables from the host or the env settings key, not
        // from the env option (C001-IF-001 §11).
        .settings_json(
            r#"{"env": {"ANTHROPIC_API_KEY": "", "ANTHROPIC_AUTH_TOKEN": "tok-test-0002", "NO_PROXY": "*"}}"#,
        )
        .build()
        .expect("built");
    let messages: Vec<Message> = query("Hi", options)
        .map(|m| m.expect("message"))
        .collect()
        .await;
    let requests = api.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].path, "/v1/messages");
    assert_eq!(
        requests[0].header("authorization"),
        Some("Bearer tok-test-0002")
    );
    let error = messages.iter().find_map(|m| match m {
        Message::Assistant(a) => a.error.clone(),
        _ => None,
    });
    assert_eq!(error, Some(oxigent::AssistantErrorCategory::Unknown));
    let Some(Message::Result(result)) = messages.last() else {
        panic!("a result last")
    };
    assert_eq!(result.terminal_reason, Some(TerminalReason::ApiError));
    assert!(
        result
            .result
            .as_deref()
            .unwrap_or_default()
            .contains("HTTP 307")
    );
}
