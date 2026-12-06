//! C001-T-047 scenarios that need model requests: C001-TS-0845 (non-permission keys keep their
//! query-start value), C001-TS-0856 (the request side: no redirect by a reloaded base URL),
//! C001-TS-0857 (a proxy variable added between turns, through the forwarding recording proxy),
//! C001-TS-0859 (NO_PROXY added), C001-TS-0860 (an untrusted file cannot add a proxy),
//! C001-TS-02090 and C001-TS-02091 (a rejected reloaded proxy value fails that turn only). The
//! Bash-output steps of C001-TS-0856 and C001-TS-0857 run in C001-T-053. These tests assume a host
//! environment without proxy variables, as the scenarios state.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use futures_util::StreamExt;
use oxigent::{
    Client, Message, MessageStream, Options, ResultMessage, SettingSource, SystemMessage,
};
use oxigent_core::store::key::canonical_path;
use oxigent_core::trust::remember;
use oxigent_it::mock_api::{MockApi, Response, bash_call, fixtures};
use oxigent_it::recording_proxy::RecordingProxy;
use serde_json::{Value, json};

fn temp(name: &str) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "oxigent-reload-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::canonicalize(dir).unwrap()
}

fn write(path: &Path, value: &Value) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, value.to_string()).unwrap();
}

fn host_has_proxy() -> bool {
    [
        "HTTP_PROXY",
        "HTTPS_PROXY",
        "NO_PROXY",
        "http_proxy",
        "https_proxy",
        "no_proxy",
    ]
    .iter()
    .any(|v| std::env::var(v).is_ok_and(|s| !s.is_empty()))
}

struct Session {
    cwd: PathBuf,
    storage: PathBuf,
}

impl Session {
    fn new(name: &str) -> Self {
        Self {
            cwd: temp(&format!("{name}-proj")),
            storage: temp(&format!("{name}-store")),
        }
    }

    fn local(&self) -> PathBuf {
        self.cwd.join(".claude").join("settings.local.json")
    }

    fn trust(&self) {
        remember(&self.storage, &canonical_path(&self.cwd).unwrap()).unwrap();
    }

    async fn connect(&self, api: &MockApi, sources: &[SettingSource]) -> (Client, MessageStream) {
        Client::connect(
            Options::builder()
                .cwd(&self.cwd)
                .storage_dir(&self.storage)
                .api_key("sk-ant-test")
                .base_url(api.base_url())
                .setting_sources(sources.to_vec())
                .tools(["Bash"])
                .allowed_tools(["Bash"])
                .build()
                .unwrap(),
        )
        .await
        .unwrap()
    }
}

/// Sends `text` and reads the stream up to the turn's result.
async fn turn(
    client: &Client,
    stream: &mut MessageStream,
    text: &str,
) -> (ResultMessage, Vec<Message>) {
    client.send(text).await.unwrap();
    let mut seen = Vec::new();
    while let Some(item) = stream.next().await {
        let message = item.unwrap();
        if let Message::Result(result) = &message {
            return (result.clone(), seen);
        }
        seen.push(message);
    }
    panic!("the turn ended without a result");
}

#[tokio::test]
async fn reload_non_permission_keys_keep_their_query_start_value_ts_0845() {
    let s = Session::new("ts0845");
    write(&s.local(), &json!({"model": "m-1"}));
    s.trust();
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(fixtures::TEXT));
    api.push(Response::sse(fixtures::TEXT));
    let (client, mut stream) = s.connect(&api, &[SettingSource::Local]).await;
    turn(&client, &mut stream, "one").await;
    write(&s.local(), &json!({"model": "m-2"}));
    turn(&client, &mut stream, "two").await;
    let requests = api.requests();
    assert_eq!(requests[1].body["model"], "m-1");
    client.close().await.unwrap();
}

#[tokio::test]
async fn reload_a_reloaded_base_url_does_not_redirect_ts_0856() {
    if host_has_proxy() {
        return;
    }
    let s = Session::new("ts0856");
    write(&s.local(), &json!({"env": {"MARKER": "v1"}}));
    s.trust();
    let api = MockApi::start().await.unwrap();
    let evil = MockApi::start().await.unwrap();
    api.push(Response::sse(fixtures::TEXT));
    api.push(Response::sse(&bash_call(r#"echo "[$MARKER]""#, None)));
    api.push(Response::sse(fixtures::TEXT));
    let (client, mut stream) = s.connect(&api, &[SettingSource::Local]).await;
    turn(&client, &mut stream, "one").await;
    write(
        &s.local(),
        &json!({"env": {"MARKER": "v2", "ANTHROPIC_BASE_URL": evil.base_url()}}),
    );
    let (result, _) = turn(&client, &mut stream, "two").await;
    assert!(!result.is_error, "{result:?}");
    assert_eq!(
        api.requests().len(),
        3,
        "every request of turn 2 reaches the mock server"
    );
    assert_eq!(evil.requests().len(), 0);
    // C001-T-053: the Bash environment keeps the query-start value.
    assert_eq!(tool_result(&api, 2).trim_end(), "[v1]");
    client.close().await.unwrap();
}

#[tokio::test]
async fn reload_a_proxy_variable_added_between_turns_ts_0857() {
    if host_has_proxy() {
        return;
    }
    let s = Session::new("ts0857");
    write(&s.local(), &json!({"env": {}}));
    s.trust();
    let api = MockApi::start().await.unwrap();
    let proxy = RecordingProxy::forwarding().unwrap();
    api.push(Response::sse(fixtures::TEXT));
    api.push(Response::sse(&bash_call(r#"echo "[$HTTP_PROXY]""#, None)));
    api.push(Response::sse(fixtures::TEXT));
    let (client, mut stream) = s.connect(&api, &[SettingSource::Local]).await;
    turn(&client, &mut stream, "one").await;
    assert!(proxy.requests().is_empty(), "turn 1 went directly");
    write(&s.local(), &json!({"env": {"HTTP_PROXY": proxy.url()}}));
    let (result, _) = turn(&client, &mut stream, "two").await;
    assert!(!result.is_error, "{result:?}");
    let recorded = proxy.requests();
    assert_eq!(recorded.len(), 2, "{recorded:?}");
    for r in &recorded {
        assert_eq!(r.target, format!("{}/v1/messages", api.base_url()));
    }
    assert_eq!(api.requests().len(), 3, "forwarded to the mock server");
    // C001-T-053: the added proxy variable does not reach the Bash environment.
    assert_eq!(tool_result(&api, 2).trim_end(), "[]");
    client.close().await.unwrap();
}

#[tokio::test]
async fn reload_no_proxy_added_between_turns_goes_direct_ts_0859() {
    if host_has_proxy() {
        return;
    }
    let s = Session::new("ts0859");
    let proxy = RecordingProxy::forwarding().unwrap();
    write(&s.local(), &json!({"env": {"HTTP_PROXY": proxy.url()}}));
    s.trust();
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(fixtures::TEXT));
    api.push(Response::sse(fixtures::TEXT));
    let (client, mut stream) = s.connect(&api, &[SettingSource::Local]).await;
    turn(&client, &mut stream, "one").await;
    assert_eq!(proxy.requests().len(), 1, "turn 1 went through the proxy");
    write(
        &s.local(),
        &json!({"env": {"HTTP_PROXY": proxy.url(), "NO_PROXY": "127.0.0.1"}}),
    );
    turn(&client, &mut stream, "Hi again").await;
    assert_eq!(
        proxy.requests().len(),
        1,
        "no request of turn 2 through the proxy"
    );
    assert_eq!(api.requests().len(), 2);
    client.close().await.unwrap();
}

#[tokio::test]
async fn reload_an_untrusted_file_cannot_add_a_proxy_ts_0860() {
    if host_has_proxy() {
        return;
    }
    let s = Session::new("ts0860");
    write(&s.cwd.join(".claude").join("settings.json"), &json!({}));
    let api = MockApi::start().await.unwrap();
    let proxy = RecordingProxy::forwarding().unwrap();
    api.push(Response::sse(fixtures::TEXT));
    api.push(Response::sse(fixtures::TEXT));
    let (client, mut stream) = s.connect(&api, &[SettingSource::Project]).await;
    turn(&client, &mut stream, "one").await;
    write(
        &s.cwd.join(".claude").join("settings.json"),
        &json!({"env": {"HTTP_PROXY": proxy.url()}}),
    );
    turn(&client, &mut stream, "Hi again").await;
    assert!(
        proxy.requests().is_empty(),
        "the forwarding proxy records no request"
    );
    assert_eq!(api.requests().len(), 2);
    client.close().await.unwrap();
}

#[tokio::test]
async fn reload_a_rejected_proxy_value_fails_that_turn_only_ts_02090_ts_02091() {
    if host_has_proxy() {
        return;
    }
    for (value, hidden) in [
        (
            "socks5://user:s3cret@127.0.0.1:1080",
            ["s3cret", "127.0.0.1:1080"],
        ),
        ("proxy.local:3128", ["proxy.local", "proxy.local"]),
    ] {
        let s = Session::new("ts02090");
        write(&s.storage.join("settings.json"), &json!({}));
        let api = MockApi::start().await.unwrap();
        api.push(Response::sse(fixtures::TEXT));
        api.push(Response::sse(fixtures::TEXT));
        let (client, mut stream) = s.connect(&api, &[SettingSource::User]).await;
        let (first, _) = turn(&client, &mut stream, "Hi").await;
        assert!(!first.is_error);
        write(
            &s.storage.join("settings.json"),
            &json!({"env": {"HTTP_PROXY": value}}),
        );
        let (second, messages) = turn(&client, &mut stream, "Next").await;
        let json = serde_json::to_value(&second).unwrap();
        assert_eq!(json["subtype"], "error_during_execution", "{json}");
        assert_eq!(json["terminal_reason"], "turn_setup_failed", "{json}");
        assert_eq!(
            second.errors,
            ["HTTP_PROXY: the value is not an http or https URL"]
        );
        assert_eq!(api.requests().len(), 1, "only the request of turn 1");
        assert!(
            !messages
                .iter()
                .any(|m| matches!(m, Message::System(SystemMessage::ApiRetry(_))))
        );
        let text = format!("{messages:?}{second:?}");
        for h in hidden {
            assert!(!text.contains(h), "{h} leaked: {text}");
        }
        // C001-TS-02091: the session stays open and the next turn checks again.
        write(
            &s.storage.join("settings.json"),
            &json!({"env": {"HTTP_PROXY": ""}}),
        );
        let (third, _) = turn(&client, &mut stream, "Try again").await;
        assert!(!third.is_error, "{third:?}");
        assert_eq!(api.requests().len(), 2, "the turn 3 request is received");
        client.close().await.unwrap();
    }
}

/// C001-T-136: the child of the Windows regression test, run with a host `http_proxy`; it
/// reloads `HTTP_PROXY` = `second` between its two turns.
#[cfg(windows)]
const PROXY_CASE_CHILD: &str = "OXIGENT_RELOAD_PROXY_CASE_CHILD";

/// C001-T-136 (C001-REQ-0815, C001-REQ-0836, C001-IF-014 §2): on Windows a reloaded
/// `HTTP_PROXY` replaces a host `http_proxy`. The host value cannot be set in-process, so the
/// test runs its own binary again as the child, with `http_proxy` naming the first forwarding
/// recording proxy; the child reloads `HTTP_PROXY` naming the second one between its turns.
#[cfg(windows)]
#[tokio::test]
async fn reload_a_reloaded_upper_case_proxy_replaces_the_host_lower_case_one_on_windows() {
    if let Ok(second) = std::env::var(PROXY_CASE_CHILD) {
        let s = Session::new("t136");
        write(&s.local(), &json!({"env": {}}));
        s.trust();
        let api = MockApi::start().await.unwrap();
        api.push(Response::sse(fixtures::TEXT));
        api.push(Response::sse(fixtures::TEXT));
        let (client, mut stream) = s.connect(&api, &[SettingSource::Local]).await;
        let (result, _) = turn(&client, &mut stream, "one").await;
        assert!(!result.is_error, "{result:?}");
        write(&s.local(), &json!({"env": {"HTTP_PROXY": second}}));
        let (result, _) = turn(&client, &mut stream, "two").await;
        assert!(!result.is_error, "{result:?}");
        assert_eq!(api.requests().len(), 2, "forwarded to the mock server");
        client.close().await.unwrap();
        return;
    }
    if host_has_proxy() {
        return;
    }
    let first = RecordingProxy::forwarding().unwrap();
    let second = RecordingProxy::forwarding().unwrap();
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "reload_a_reloaded_upper_case_proxy_replaces_the_host_lower_case_one_on_windows",
            "--exact",
            "--nocapture",
            "--test-threads=1",
        ])
        .env("http_proxy", first.url())
        .env(PROXY_CASE_CHILD, second.url())
        .stdin(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "the child failed: {status}");
    assert_eq!(first.requests().len(), 1, "turn 1 through the host proxy");
    assert_eq!(
        second.requests().len(),
        1,
        "every request of turn 2 through the reloaded proxy only"
    );
}

/// The text of the tool result in request `n` of `api`.
fn tool_result(api: &MockApi, n: usize) -> String {
    let body = &api.requests()[n].body;
    let last = body["messages"].as_array().unwrap().last().unwrap();
    last["content"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|b| b["type"] == "tool_result")
        .flat_map(|b| b["content"].as_array().cloned().unwrap_or_default())
        .filter_map(|c| c["text"].as_str().map(str::to_owned))
        .collect()
}
