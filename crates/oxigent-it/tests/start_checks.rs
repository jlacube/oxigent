//! Extension of C001-TC-009 (C001-T-115): base-URL selection and the proxy-value check at the
//! start of `query()` and `Client::connect` (C001-REQ-0204, C001-REQ-0237, C001-REQ-0239). A
//! rejected value fails the start before any request, and the error names the variable without
//! its value. C001-TS-02008, C001-TS-02009, C001-TS-02010, C001-TS-02075, C001-TS-02085 to
//! C001-TS-02087, C001-TS-02089.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::net::TcpListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use futures_util::StreamExt;
use oxigent::{Client, Error, Options, ResultSubtype, RetryPolicy, query};
use oxigent_it::mock_api::{MockApi, Response};
use oxigent_it::recording_proxy::RecordingProxy;
use support::{against, has_retry, result_of, run, scrubbed, text_response};

/// The canary proxy URL of the CAP-02 background: scheme socks5, host 127.0.0.1, port 1080, user
/// `user`, password `s3cret`. Written out only here.
fn canary() -> String {
    format!("socks5://user:{}@127.0.0.1:1080", "s3cret")
}

fn ok() -> Response {
    Response::sse(&text_response("msg_1", "Ok"))
}

/// Asserts ERR-CFG-021 naming `variable`, with neither `value` nor the canary password in the
/// Display text or the Debug output.
fn assert_proxy_error(error: &Error, variable: &str, value: &str) {
    assert_eq!(error.code(), "ERR-CFG-021", "{error:?}");
    let (shown, debug) = (error.to_string(), format!("{error:?}"));
    assert!(shown.contains(variable), "{shown}");
    for text in [&shown, &debug] {
        assert!(!text.contains(value), "{value:?} in {text}");
        assert!(!text.contains("s3cret"), "{text}");
    }
    match error {
        Error::Config(c) => assert_eq!(c.option, variable),
        other => panic!("a configuration error: {other:?}"),
    }
}

/// The first and only item of a query that fails its start.
async fn start_error(options: Options) -> Error {
    let items: Vec<_> = query("Hi", options).collect().await;
    assert_eq!(items.len(), 1, "{items:?}");
    match items.into_iter().next() {
        Some(Err(error)) => error,
        other => panic!("a start error: {other:?}"),
    }
}

#[tokio::test]
async fn ts_02008_the_base_url_from_the_option_the_variable_or_both() {
    let (one, two) = (
        MockApi::start().await.unwrap(),
        MockApi::start().await.unwrap(),
    );
    // The option.
    one.push(ok());
    run("Hi", against(&one.base_url(), "02008a").build().unwrap()).await;
    assert_eq!((one.requests().len(), two.requests().len()), (1, 0));
    // The variable.
    two.push(ok());
    let options = scrubbed("02008b")
        .api_key("sk-test-0001")
        .env("ANTHROPIC_BASE_URL", two.base_url())
        .build()
        .unwrap();
    run("Hi", options).await;
    assert_eq!((one.requests().len(), two.requests().len()), (1, 1));
    // Both: the option wins.
    one.push(ok());
    let options = against(&one.base_url(), "02008c")
        .env("ANTHROPIC_BASE_URL", two.base_url())
        .build()
        .unwrap();
    run("Hi", options).await;
    assert_eq!((one.requests().len(), two.requests().len()), (2, 1));
}

/// A query with no base URL through a refusing proxy, with no retry so it ends at once.
async fn default_host_through(proxy: &RecordingProxy, builder: oxigent::OptionsBuilder) {
    let options = builder
        .api_key("sk-test-0001")
        .env("HTTPS_PROXY", proxy.url())
        .retry_policy(RetryPolicy::default().with_max_retries(0))
        .build()
        .unwrap();
    let messages = run("Hi", options).await;
    assert!(result_of(&messages).is_error);
    let requests = proxy.requests();
    assert!(!requests.is_empty(), "the proxy saw no request");
    assert_eq!(requests[0].method, "CONNECT");
    assert_eq!(requests[0].target, "api.anthropic.com:443");
}

#[tokio::test]
async fn ts_02009_without_a_base_url_the_default_host_is_used() {
    let proxy = RecordingProxy::start().unwrap();
    default_host_through(&proxy, scrubbed("02009")).await;
}

#[tokio::test]
async fn ts_02010_a_base_url_with_a_path_prefix_keeps_the_prefix() {
    let api = MockApi::start().await.unwrap();
    api.push(ok());
    let base = format!("{}/gateway", api.base_url());
    run("Hi", against(&base, "02010").build().unwrap()).await;
    assert_eq!(api.requests()[0].path, "/gateway/v1/messages");
}

#[tokio::test]
async fn ts_02075_an_empty_value_counts_as_not_set() {
    // An empty option: the variable is used.
    let two = MockApi::start().await.unwrap();
    two.push(ok());
    let options = scrubbed("02075a")
        .api_key("sk-test-0001")
        .base_url("")
        .env("ANTHROPIC_BASE_URL", two.base_url())
        .build()
        .unwrap();
    run("Hi", options).await;
    assert_eq!(two.requests().len(), 1);
    // An empty variable and no option: the default host, through the proxy.
    let proxy = RecordingProxy::start().unwrap();
    default_host_through(&proxy, scrubbed("02075b").env("ANTHROPIC_BASE_URL", "")).await;
}

#[tokio::test]
async fn ts_02085_a_socks5_url_in_any_proxy_variable_fails_the_start() {
    let api = MockApi::start().await.unwrap();
    // The listener on 127.0.0.1:1080 counts every connection it receives.
    let listener = TcpListener::bind("127.0.0.1:1080").expect("port 1080 free for the test");
    listener.set_nonblocking(true).unwrap();
    let connections = Arc::new(AtomicUsize::new(0));
    for variable in ["HTTPS_PROXY", "HTTP_PROXY", "https_proxy", "http_proxy"] {
        let options = against(&api.base_url(), "02085")
            .env(variable, canary())
            .build()
            .unwrap();
        let error = start_error(options).await;
        assert_proxy_error(&error, variable, &canary());
        assert_eq!(
            error.to_string(),
            format!("{variable}: the value is not an http or https URL")
        );
        while listener.accept().is_ok() {
            connections.fetch_add(1, Ordering::SeqCst);
        }
    }
    assert_eq!(connections.load(Ordering::SeqCst), 0);
    assert!(api.requests().is_empty());
}

#[tokio::test]
async fn ts_02086_an_https_proxy_value_that_is_no_http_url_fails_the_start() {
    let api = MockApi::start().await.unwrap();
    let rows = [
        ("proxy.local:3128", false),
        ("proxy.local:3128", true),
        ("127.0.0.1:3128", false),
        ("socks5h://proxy.local:1080", false),
        ("ftp://proxy.local", true),
        ("not a url", false),
    ];
    for (value, client) in rows {
        let options = against(&api.base_url(), "02086")
            .env("HTTPS_PROXY", value)
            .build()
            .unwrap();
        let error = if client {
            Client::connect(options).await.expect_err("start error")
        } else {
            start_error(options).await
        };
        assert_proxy_error(&error, "HTTPS_PROXY", value);
    }
    assert!(api.requests().is_empty());
}

#[tokio::test]
async fn ts_02087_the_error_names_the_variable_that_is_checked_first() {
    let api = MockApi::start().await.unwrap();
    let mut rows = vec![
        (
            vec![("NO_PROXY", "*"), ("HTTP_PROXY", "proxy.local:3128")],
            "HTTP_PROXY",
        ),
        (
            vec![
                ("https_proxy", "proxy.local:3128"),
                ("HTTP_PROXY", "ftp://b.local"),
            ],
            "https_proxy",
        ),
    ];
    // @unix: an upper-case and a lower-case variable of the same name.
    if cfg!(unix) {
        rows.push((
            vec![
                ("HTTPS_PROXY", "socks5://a.local:1080"),
                ("https_proxy", "http://127.0.0.1:3128"),
            ],
            "HTTPS_PROXY",
        ));
        rows.push((
            vec![
                ("HTTP_PROXY", "http://127.0.0.1:3128"),
                ("http_proxy", "socks5://c.local:1080"),
            ],
            "http_proxy",
        ));
    }
    for (set, named) in rows {
        let mut builder = against(&api.base_url(), "02087");
        for (name, value) in &set {
            builder = builder.env(*name, *value);
        }
        let error = start_error(builder.build().unwrap()).await;
        assert_eq!(error.code(), "ERR-CFG-021");
        match &error {
            Error::Config(c) => assert_eq!(c.option, named, "{set:?}"),
            other => panic!("a configuration error: {other:?}"),
        }
    }
    assert!(api.requests().is_empty());
}

#[tokio::test]
async fn ts_02089_an_http_proxy_value_passes_the_check() {
    let user_info = format!("http://user:{}@proxy.local:3128/", "pa55");
    for value in [
        "http://127.0.0.1:3128",
        "HTTPS://proxy.example.test",
        user_info.as_str(),
        "",
    ] {
        let api = MockApi::start().await.unwrap();
        api.push(ok());
        let options = against(&api.base_url(), "02089")
            .env("HTTPS_PROXY", value)
            .build()
            .unwrap();
        let messages = run("Hi", options).await;
        assert!(!has_retry(&messages));
        assert_eq!(api.requests().len(), 1, "{value}");
        assert_eq!(result_of(&messages).subtype, ResultSubtype::Success);
    }
}
