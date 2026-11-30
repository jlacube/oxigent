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
async fn ts_01092_the_working_directory_is_captured_when_the_options_are_built() {
    let api = MockApi::start().await.expect("mock api");
    api.push(Response::sse(fixtures::TEXT));
    let tmp = temp_dir("01092");
    let (a, b) = (tmp.join("a"), tmp.join("b"));
    std::fs::create_dir_all(&a).expect("a");
    std::fs::create_dir_all(&b).expect("b");
    let original = std::env::current_dir().expect("cwd");
    std::env::set_current_dir(&a).expect("into a");
    let options = Options::builder()
        .api_key("sk-ant-test")
        .base_url(api.base_url())
        .env("NO_PROXY", "*")
        .build()
        .expect("built");
    std::env::set_current_dir(&b).expect("into b");
    let messages: Vec<_> = query("Hi", options).collect().await;
    std::env::set_current_dir(original).expect("restore");
    let Ok(Message::System(SystemMessage::Init(init))) = &messages[0] else {
        panic!("init first: {:?}", messages[0]);
    };
    assert_eq!(
        Path::new(&init.cwd).canonicalize().expect("init cwd"),
        a.canonicalize().expect("a")
    );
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
        .cwd(&tmp)
        .base_url(api.base_url())
        .env("ANTHROPIC_API_KEY", "")
        .env("ANTHROPIC_AUTH_TOKEN", "")
        .build()
        .expect("built");
    let items: Vec<_> = query("Hi", no_credential).collect().await;
    assert_eq!(items.len(), 1);
    assert!(matches!(items[0], Err(Error::MissingCredential)));

    let bad_proxy = base(&api, &tmp)
        .env("HTTPS_PROXY", "socks5://127.0.0.1:1080")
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
    let options = Options::builder().api_key("sk-x").build().expect("built");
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
    let b = || Options::builder().cwd(&tmp);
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

/// C001-TS-01096: the compile-fail suite (expected compiler output pinned on Linux).
#[cfg(target_os = "linux")]
#[test]
fn ts_01096_a_wrongly_typed_value_does_not_compile() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/*.rs");
}
