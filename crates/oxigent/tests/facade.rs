//! C001-TC-025 (C001-T-027): the facade against the mock Messages API server through the
//! base-URL option. C001-TS-01091 to C001-TS-01096, plus `query()` and `Client` end to end, start
//! errors before any request, and `RuntimeUnavailable` outside a tokio runtime. The option and
//! start-error scenarios of CAP-02 run in the C001-T-114 extension.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

use futures_util::{Stream, StreamExt};
use oxigent::{
    Client, ConfigErrorKind, CredentialSource, Error, Message, Options, OptionsBuilder,
    ResultSubtype, SystemMessage, query,
};
use oxigent_it::mock_api::{MockApi, Response, fixtures};

/// A fresh temporary directory.
fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("oxigent-facade-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp dir");
    dir
}

/// Options for the mock server: an API key, the base URL, and empty environment credentials so
/// the host environment does not interfere.
fn base(api: &MockApi, cwd: &Path) -> OptionsBuilder {
    Options::builder()
        .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
        .persist_session(false)
        .cwd(cwd)
        .api_key("sk-ant-test")
        .base_url(api.base_url())
        .env("ANTHROPIC_AUTH_TOKEN", "")
        .env("NO_PROXY", "*")
}

fn config_kind(error: &Error) -> &ConfigErrorKind {
    match error {
        Error::Config(c) => &c.kind,
        other => panic!("a configuration error: {other:?}"),
    }
}

#[tokio::test]
async fn ts_01091_a_missing_or_non_directory_path_is_rejected() {
    let api = MockApi::start().await.expect("mock api");
    let tmp = temp_dir("01091");
    let file = tmp.join("regular-file.txt");
    std::fs::write(&file, "x").expect("file");
    let cases: Vec<(OptionsBuilder, PathBuf)> = vec![
        (
            base(&api, &tmp.join("does-not-exist")),
            tmp.join("does-not-exist"),
        ),
        (base(&api, &file), file.clone()),
        (
            base(&api, &tmp).add_dir(tmp.join("missing-extra")),
            tmp.join("missing-extra"),
        ),
    ];
    for (builder, path) in cases {
        let error = builder.build().expect_err("rejected");
        assert_eq!(
            *config_kind(&error),
            ConfigErrorKind::DirectoryNotFound { path: path.clone() }
        );
        assert!(
            error.to_string().contains(&path.display().to_string()),
            "{error}"
        );
        assert_eq!(error.code(), "ERR-CFG-004");
    }
    assert!(api.requests().is_empty());
}

#[tokio::test]
async fn ts_01093_a_relative_additional_directory_resolves_next_to_the_working_directory() {
    let tmp = temp_dir("01093");
    let (proj, shared) = (
        tmp.join("work").join("proj"),
        tmp.join("work").join("shared"),
    );
    std::fs::create_dir_all(&proj).expect("proj");
    std::fs::create_dir_all(&shared).expect("shared");
    let options = Options::builder()
        .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
        .persist_session(false)
        .cwd(&proj)
        .add_dir("../shared")
        .build()
        .expect("built");
    assert_eq!(options.additional_directories(), [shared]);
}

#[tokio::test]
async fn ts_01094_a_missing_relative_directory_is_reported_by_its_resolved_path() {
    let tmp = temp_dir("01094");
    let proj = tmp.join("work").join("proj");
    std::fs::create_dir_all(&proj).expect("proj");
    let error = Options::builder()
        .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
        .persist_session(false)
        .cwd(&proj)
        .add_dir("../missing")
        .build()
        .expect_err("missing");
    assert_eq!(
        *config_kind(&error),
        ConfigErrorKind::DirectoryNotFound {
            path: tmp.join("work").join("missing")
        }
    );
}

#[tokio::test]
async fn ts_01095_all_core_options_set_through_the_builder() {
    let tmp = temp_dir("01095");
    let extra = tmp.join("extra");
    std::fs::create_dir_all(&extra).expect("extra");
    let options = Options::builder()
        .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
        .persist_session(false)
        .cwd(&tmp)
        .add_dir(&extra)
        .max_turns(5)
        .max_budget_usd(2.5)
        .include_partial_messages(true)
        .build()
        .expect("built");
    assert_eq!(options.cwd(), tmp.as_path());
    assert_eq!(options.additional_directories(), [extra]);
    assert_eq!(options.max_turns(), Some(5));
    assert_eq!(options.max_budget_usd(), Some(2.5));
    assert!(options.include_partial_messages());
}

#[tokio::test]
async fn facade_query_runs_a_turn_over_http() {
    let api = MockApi::start().await.expect("mock api");
    api.push(Response::sse(fixtures::TEXT));
    let tmp = temp_dir("query");
    let messages: Vec<_> = query("Say hello", base(&api, &tmp).build().expect("built"))
        .collect()
        .await;
    let messages: Vec<Message> = messages.into_iter().map(|m| m.expect("message")).collect();
    assert_eq!(messages.len(), 3);
    let Message::System(SystemMessage::Init(init)) = &messages[0] else {
        panic!("init")
    };
    assert_eq!(init.credential_source, CredentialSource::ApiKeyOption);
    let Message::Result(result) = &messages[2] else {
        panic!("result")
    };
    assert_eq!(result.subtype, ResultSubtype::Success);
    assert_eq!(result.result.as_deref(), Some("Hello, world"));
    let request = &api.requests()[0];
    assert_eq!(request.header("x-api-key"), Some("sk-ant-test"));
    assert_eq!(
        request.body["messages"][0]["content"][0]["text"],
        "Say hello"
    );
}

#[tokio::test]
async fn facade_client_runs_two_turns_and_closes() {
    let api = MockApi::start().await.expect("mock api");
    api.push(Response::sse(fixtures::TEXT));
    api.push(Response::sse(fixtures::TEXT));
    let tmp = temp_dir("client");
    let (client, mut stream) = Client::connect(base(&api, &tmp).build().expect("built"))
        .await
        .expect("connected");
    assert!(matches!(
        stream.next().await,
        Some(Ok(Message::System(SystemMessage::Init(_))))
    ));
    for question in ["one", "two"] {
        let input = oxigent::UserInput::text(question);
        let expected = input.id();
        assert_eq!(client.send(input).await.expect("sent"), expected);
        loop {
            if let Message::Result(result) = stream.next().await.expect("message").expect("ok") {
                assert_eq!(result.user_message_uuids, [expected]);
                break;
            }
        }
    }
    client.close().await.expect("closed");
    client.close().await.expect("a second close is no error");
    assert!(stream.next().await.is_none());
    assert!(matches!(
        client.send("late").await,
        Err(Error::SessionClosed)
    ));
    assert_eq!(api.requests().len(), 2);
}

#[tokio::test]
async fn facade_start_errors_are_the_first_and_only_item_and_send_nothing() {
    let api = MockApi::start().await.expect("mock api");
    let tmp = temp_dir("start");
    let no_credential = Options::builder()
        .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
        .persist_session(false)
        .cwd(&tmp)
        .base_url(api.base_url())
        .settings_json(r#"{"env": {"ANTHROPIC_API_KEY": "", "ANTHROPIC_AUTH_TOKEN": ""}}"#)
        .build()
        .expect("built");
    let items: Vec<_> = query("Hi", no_credential).collect().await;
    assert_eq!(items.len(), 1);
    assert!(matches!(items[0], Err(Error::MissingCredential)));

    let bad_proxy = base(&api, &tmp)
        .settings_json(r#"{"env": {"HTTPS_PROXY": "socks5://127.0.0.1:1080"}}"#)
        .build()
        .expect("built");
    let error = Client::connect(bad_proxy).await.expect_err("proxy value");
    assert_eq!(error.code(), "ERR-CFG-021");
    assert!(!error.to_string().contains("socks5"));

    let bad_image =
        oxigent::UserInput::text("x").with_image(oxigent::ImageMediaType::Png, "not base64!");
    let items: Vec<_> = query(bad_image, base(&api, &tmp).build().expect("built"))
        .collect()
        .await;
    assert!(matches!(items[0], Err(Error::InvalidInput { .. })));
    assert!(api.requests().is_empty(), "no request was sent");
}

#[test]
fn facade_polling_outside_a_tokio_runtime_is_runtime_unavailable() {
    let options = Options::builder()
        .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
        .persist_session(false)
        .api_key("sk-x")
        .build()
        .expect("built");
    let mut q = query("Hi", options);
    let mut cx = Context::from_waker(Waker::noop());
    match Pin::new(&mut q).poll_next(&mut cx) {
        Poll::Ready(Some(Err(Error::RuntimeUnavailable))) => {}
        other => panic!("RuntimeUnavailable expected: {other:?}"),
    }
}

#[tokio::test]
async fn facade_build_validation_of_the_option_checks() {
    let tmp = temp_dir("validation");
    let b = || {
        Options::builder()
            .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
            .persist_session(false)
            .cwd(&tmp)
    };
    let code = |result: Result<Options, Error>| result.expect_err("rejected").code();
    assert_eq!(code(b().max_turns(0).build()), "ERR-CFG-001");
    assert_eq!(code(b().max_budget_usd(f64::NAN).build()), "ERR-CFG-002");
    assert_eq!(
        code(b().model("gateway/x").max_budget_usd(1.0).build()),
        "ERR-CFG-003"
    );
    assert_eq!(
        code(
            b().model("opus")
                .fallback_models(["claude-opus-5-5"])
                .build()
        ),
        "ERR-CFG-005"
    );
    assert_eq!(code(b().tools(["Read", "Nope"]).build()), "ERR-CFG-010");
    // C001-REQ-0725 (C001-T-037): an option rule that does not parse; an ignored one builds.
    assert_eq!(
        code(b().allowed_tools(["Bash(make"]).build()),
        "ERR-CFG-011"
    );
    assert_eq!(
        code(b().disallowed_tools(["(rm *)"]).build()),
        "ERR-CFG-011"
    );
    match b().disallowed_tools(["Read(//a)(//b)"]).build() {
        Err(Error::Config(e)) => {
            assert_eq!(e.option, "disallowed_tools");
            assert!(e.to_string().contains("Read(//a)(//b)"), "{e}");
        }
        other => panic!("invalid rule: {other:?}"),
    }
    b().allowed_tools(["Web*", "Bash(make *)"])
        .disallowed_tools(["*"])
        .build()
        .expect("ignored and valid rules build");
    assert_eq!(
        code(b().continue_session(true).resume("abc").build()),
        "ERR-CFG-013"
    );
    assert_eq!(code(b().fork_session(true).build()), "ERR-CFG-014");
    assert_eq!(code(b().compaction_threshold(5).build()), "ERR-CFG-015");
    assert_eq!(code(b().base_url("127.0.0.1:8080").build()), "ERR-CFG-016");
    assert_eq!(
        code(
            b().permission_mode(oxigent::PermissionMode::Other("plan".into()))
                .build()
        ),
        "ERR-CFG-017"
    );
    assert_eq!(
        code(
            b().retry_policy(
                oxigent::RetryPolicy::default().with_header_timeout(std::time::Duration::ZERO)
            )
            .build()
        ),
        "ERR-CFG-018"
    );
    assert_eq!(
        code(
            b().thinking(oxigent::Thinking::Enabled { budget_tokens: 10 })
                .build()
        ),
        "ERR-CFG-019"
    );
    assert_eq!(code(b().env("A=B", "x").build()), "ERR-CFG-020");
    assert_eq!(
        code(
            b().permission_mode(oxigent::PermissionMode::BypassPermissions)
                .build()
        ),
        "ERR-PERM-001"
    );
    assert!(
        b().base_url("").build().is_ok(),
        "an empty base URL counts as not set"
    );
    let echo = oxigent::tool(
        "bad name",
        "x",
        serde_json::json!({"type": "object"}),
        |_, _| async { Ok(oxigent::ToolOutput::text("x")) },
    );
    assert_eq!(code(b().custom_tool(echo).build()), "ERR-CFG-006");
}

/// C001-TS-01096: the compile-fail suite (expected compiler output pinned on Linux). The output
/// matches one compiler version, so it runs only when `OXIGENT_PINNED_TOOLCHAIN` is set: in the
/// `msrv` job, on the declared `rust-version` (C001-T-095; CR-76).
#[cfg(target_os = "linux")]
#[test]
fn ts_01096_a_wrongly_typed_value_does_not_compile() {
    if std::env::var_os("OXIGENT_PINNED_TOOLCHAIN").is_none() {
        println!(
            "notice: compile-fail cases of C001-TS-01096 skipped: they run on the declared \
             rust-version with OXIGENT_PINNED_TOOLCHAIN set (the msrv job)"
        );
        return;
    }
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/*.rs");
}

// -------------------------------------------------------------------------------------------
// C001-T-114: the CAP-02 option and start-error scenarios of C001-TC-025 and the C001-TC-015
// extension. Host credential variables are emptied through the `env` option (an empty value
// counts as not set), so the host environment cannot leak in.
// -------------------------------------------------------------------------------------------

/// A builder for the mock server with no credential source at all.
fn no_credentials(api: &MockApi, cwd: &Path) -> OptionsBuilder {
    Options::builder()
        .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
        .persist_session(false)
        .cwd(cwd)
        .base_url(api.base_url())
        // Empty credential variables in the env settings key, which the runtime reads (the env
        // option does not reach it, C001-IF-001 §11): a host value cannot give a credential.
        .settings_json(
            r#"{"env": {"ANTHROPIC_API_KEY": "", "ANTHROPIC_AUTH_TOKEN": "", "NO_PROXY": "*"}}"#,
        )
}

fn option_of(error: &Error) -> &str {
    match error {
        Error::Config(c) => &c.option,
        other => panic!("a configuration error: {other:?}"),
    }
}

#[tokio::test]
async fn ts_02002_the_key_is_absent_from_debug_output_of_the_options() {
    let tmp = temp_dir("02002");
    let key = "sk-test-canary-1";
    let options = Options::builder()
        .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
        .persist_session(false)
        .cwd(&tmp)
        .api_key(key)
        .build()
        .expect("built");
    let shown = format!("{options:?}");
    for start in 0..=key.len() - 8 {
        let part = &key[start..start + 8];
        assert!(!shown.contains(part), "{part:?} found in {shown}");
    }
}

/// C001-NFR-003, C001-IF-001 §3 (C001-T-018, Q-dod017obs-01, cnd-0071): the Debug text of
/// `Options` shows the base URL's user info as `***@` (errors.md "URLs in texts", rule 2).
#[tokio::test]
async fn options_debug_masks_the_user_info_of_the_base_url() {
    let tmp = temp_dir("optdebug");
    let options = Options::builder()
        .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
        .persist_session(false)
        .cwd(&tmp)
        .base_url("https://canary-user:canary-pass@gw.example/llm")
        .build()
        .expect("built");
    let shown = format!("{options:?}");
    assert!(!shown.contains("canary"), "{shown}");
    assert!(shown.contains("https://***@gw.example/llm"), "{shown}");
}

#[tokio::test]
async fn ts_02073_retry_policies_with_a_defect_are_rejected() {
    use std::time::Duration;
    let api = MockApi::start().await.expect("mock api");
    let tmp = temp_dir("02073");
    let cases = [
        (
            Duration::from_secs(2),
            Duration::from_secs(1),
            Duration::from_secs(60),
        ),
        (
            Duration::from_millis(1000),
            Duration::from_millis(999),
            Duration::from_secs(60),
        ),
        (
            Duration::from_secs(1),
            Duration::from_secs(32),
            Duration::ZERO,
        ),
    ];
    for (initial, maximum, timeout) in cases {
        let policy = oxigent::RetryPolicy::default()
            .with_max_retries(3)
            .with_backoff(initial, maximum)
            .with_header_timeout(timeout);
        let error = base(&api, &tmp)
            .retry_policy(policy)
            .build()
            .expect_err("rejected");
        assert_eq!(error.code(), "ERR-CFG-018");
        assert_eq!(option_of(&error), "retry_policy");
    }
    assert!(api.requests().is_empty());
}

#[tokio::test]
async fn ts_02074_retry_policies_at_the_edge_are_accepted() {
    use std::time::Duration;
    let api = MockApi::start().await.expect("mock api");
    let tmp = temp_dir("02074");
    let cases = [
        (
            3,
            Duration::from_secs(1),
            Duration::from_secs(1),
            Duration::from_secs(60),
        ),
        (
            0,
            Duration::from_secs(1),
            Duration::from_secs(32),
            Duration::from_secs(60),
        ),
        (
            3,
            Duration::from_secs(1),
            Duration::from_secs(32),
            Duration::from_millis(1),
        ),
    ];
    for (retries, initial, maximum, timeout) in cases {
        let policy = oxigent::RetryPolicy::default()
            .with_max_retries(retries)
            .with_backoff(initial, maximum)
            .with_header_timeout(timeout);
        base(&api, &tmp)
            .retry_policy(policy)
            .build()
            .expect("accepted");
    }
}

/// Every `@` of `text` is part of `***@` (C001-TS-02076, C001-TS-02078; C001-NFR-003).
fn at_only_masked(text: &str) -> bool {
    text.matches('@').count() == text.matches("***@").count()
}

/// The ERR-CFG-016 checks of C001-TS-02076 and C001-TS-02078: the code, the shown value in the
/// Display text, and `@` only as `***@` in the Display and Debug texts.
fn assert_invalid_base_url(error: &oxigent::Error, shown: &str) {
    assert_eq!(error.code(), "ERR-CFG-016");
    let display = error.to_string();
    let debug = format!("{error:?}");
    assert!(display.contains(shown), "{shown}: {display}");
    assert!(at_only_masked(&display), "{display}");
    assert!(at_only_masked(&debug), "{debug}");
}

#[tokio::test]
async fn ts_02076_base_url_options_that_are_rejected() {
    let api = MockApi::start().await.expect("mock api");
    let tmp = temp_dir("02076");
    for (url, shown) in [
        ("127.0.0.1:8080", "127.0.0.1:8080"),
        ("/v1", "/v1"),
        ("ftp://gateway.local", "ftp://gateway.local"),
        ("file:///tmp/socket", "file:///tmp/socket"),
        ("http//missing-colon", "http//missing-colon"),
        ("ftp://u:p@gateway.local", "ftp://***@gateway.local"),
        ("u:p@gateway.local:8080", "***@gateway.local:8080"),
        (
            "file://user:p@ss@host/tmp/socket",
            "file://***@host/tmp/socket",
        ),
        ("http//u:p@gateway.local", "***@gateway.local"),
        ("ftp://u:p w@gateway.local", "ftp://***@gateway.local"),
        (
            "u:p@gateway.local/v1?next=https://x",
            "***@gateway.local/v1?next=https://x",
        ),
    ] {
        let error = Options::builder()
            .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
            .persist_session(false)
            .cwd(&tmp)
            .base_url(url)
            .build()
            .expect_err(url);
        assert_invalid_base_url(&error, shown);
    }
    assert!(api.requests().is_empty());
}

#[tokio::test]
async fn ts_02077_base_url_options_that_are_accepted() {
    let tmp = temp_dir("02077");
    for url in [
        "http://127.0.0.1:8080",
        "https://gateway.example.com/llm",
        "HTTPS://GATEWAY.EXAMPLE.COM",
    ] {
        Options::builder()
            .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
            .persist_session(false)
            .cwd(&tmp)
            .base_url(url)
            .build()
            .expect(url);
    }
}

#[tokio::test]
async fn ts_02078_an_invalid_anthropic_base_url_fails_the_start() {
    let api = MockApi::start().await.expect("mock api");
    let tmp = temp_dir("02078");
    let options = |url: &str| {
        Options::builder()
            .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
            .persist_session(false)
            .cwd(&tmp)
            .api_key("sk-ant-test")
            // The runtime reads ANTHROPIC_BASE_URL from the host or the env settings key, not
            // from the env option (C001-IF-001 §11).
            .settings_json(serde_json::json!({"env": {"ANTHROPIC_BASE_URL": url}}).to_string())
            .build()
            .expect("built")
    };
    for (url, shown) in [
        ("gateway.local:8080", "gateway.local:8080"),
        ("u:p@gateway.local:8080", "***@gateway.local:8080"),
    ] {
        let items: Vec<_> = query("Hi", options(url)).collect().await;
        assert_eq!(items.len(), 1);
        let error = items[0].as_ref().expect_err("start error");
        assert_eq!(option_of(error), "ANTHROPIC_BASE_URL");
        assert_invalid_base_url(error, shown);
    }
    for (url, shown) in [
        ("ftp://gateway.local", "ftp://gateway.local"),
        ("ftp://u:p@gateway.local", "ftp://***@gateway.local"),
        (
            "u:p@gateway.local/v1?next=https://x",
            "***@gateway.local/v1?next=https://x",
        ),
    ] {
        let error = Client::connect(options(url))
            .await
            .expect_err("start error");
        assert_invalid_base_url(&error, shown);
    }
    assert!(api.requests().is_empty());
}

#[tokio::test]
async fn ts_02081_thinking_budgets() {
    let tmp = temp_dir("02081");
    let build = |model: &str, budget: u32| {
        Options::builder()
            .storage_dir(std::env::temp_dir().join(format!("oxigent-store-{}", std::process::id())))
            .persist_session(false)
            .cwd(&tmp)
            .model(model)
            .thinking(oxigent::Thinking::Enabled {
                budget_tokens: budget,
            })
            .build()
    };
    for (model, budget) in [
        ("claude-opus-5-5", 1023),
        ("claude-opus-5-5", 0),
        ("claude-haiku-4-5", 512),
    ] {
        let error = build(model, budget).expect_err("rejected");
        assert_eq!(error.code(), "ERR-CFG-019");
        assert_eq!(option_of(&error), "thinking");
    }
    build("claude-opus-5-5", 1024).expect("accepted");
}

#[tokio::test]
async fn ts_02007_claude_code_credentials_are_not_a_source() {
    let api = MockApi::start().await.expect("mock api");
    let tmp = temp_dir("02007");
    let options = no_credentials(&api, &tmp)
        .settings_json(
            r#"{"env": {"ANTHROPIC_API_KEY": "", "ANTHROPIC_AUTH_TOKEN": "", "CLAUDE_CODE_OAUTH_TOKEN": "oauth-1"}}"#,
        )
        .build()
        .expect("built");
    let items: Vec<_> = query("Hi", options).collect().await;
    assert!(matches!(items.as_slice(), [Err(Error::MissingCredential)]));
    assert!(api.requests().is_empty());
}

#[tokio::test]
async fn ts_02012_query_without_any_credential() {
    let api = MockApi::start().await.expect("mock api");
    let tmp = temp_dir("02012");
    let items: Vec<_> = query("Hi", no_credentials(&api, &tmp).build().expect("built"))
        .collect()
        .await;
    assert_eq!(items.len(), 1);
    let error = items[0].as_ref().expect_err("missing credential");
    assert!(matches!(error, Error::MissingCredential));
    assert_eq!(error.code(), "ERR-AUTH-001");
    assert!(api.requests().is_empty());
}

#[tokio::test]
async fn ts_02013_client_without_any_credential() {
    let api = MockApi::start().await.expect("mock api");
    let tmp = temp_dir("02013");
    let error = Client::connect(no_credentials(&api, &tmp).build().expect("built"))
        .await
        .expect_err("missing credential");
    assert_eq!(error.code(), "ERR-AUTH-001");
    assert!(api.requests().is_empty());
}
