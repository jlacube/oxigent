//! C001-TC-094 (C001-T-092): the C001-NFR-006 method. No network request the user did not
//! initiate: during a scripted session the runtime connects only to the Messages API base URL
//! (the local mock, listed in `NO_PROXY`) and to the target of an approved web-tool call.
//!
//! `HTTP_PROXY` and `HTTPS_PROXY` name a refusing, recording proxy; a request it records counts
//! under its target host, and connections to the proxy's own address are expected (SW-B-09). The
//! test connector of C001-ADR-009 point 6 resolves "docs.example.test" (the WebFetch target) and
//! "api.anthropic.com" to documentation addresses (RFC 5737) and refuses every unmapped
//! connection. Four scripted sessions, through the SDK and through the CLI:
//!
//! 1. web tools denied (deny rules "WebFetch" and "WebSearch"; the model calls both);
//! 2. one WebFetch call approved by a user rule, without the proxy opt-in (C001-TS-0661, http);
//! 3. the same call with the proxy opt-in (C001-REQ-0629): the page request goes to the proxy,
//!    which refuses it;
//! 4. a key-helper credential.
//!
//! - **SDK:** the recording connector is installed in this process; every lookup and connection
//!   attempt it records must name an allowed host (C001-REQ-0628).
//! - **CLI (Q-connectorrecords-02, critic CR-66):** the binary reads its table from
//!   `OXIGENT_TEST_CONNECTOR`, so the test cannot read its records; every documentation address
//!   the session must not reach is routed to a local recording server that counts accepted
//!   connections, 0 expected.
//!
//! The test writes `target/nfr-reports/network-report/` with each session's proxy report
//! (C001-DOD-020).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use oxigent_it::cli::{CliOutput, CliRun, StdinMode, oxigent_binary};
use oxigent_it::mock_api::{MockApi, RecordedRequest, Response};
use oxigent_it::recording_proxy::RecordingProxy;
use oxigent_model::net::test_connector::{self, RecordingConnector};
use serde_json::{Value, json};
use support::{result_of, run, scrubbed_with, text_response, tool_call, tool_calls};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const WAIT: Duration = Duration::from_secs(120);

/// The WebFetch target and its documentation address.
const DOCS_HOST: &str = "docs.example.test";
const DOCS: &str = "192.0.2.10";
/// A host no session may reach, and its documentation address.
const API_HOST: &str = "api.anthropic.com";
const API: &str = "192.0.2.20";

const PAGE_URL: &str = "http://docs.example.test/page";
const PAGE_TEXT: &str = "network page ok";

/// The four scripted sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Session {
    WebToolsDenied,
    WebFetchApproved,
    WebFetchApprovedViaProxy,
    KeyHelper,
}

impl Session {
    const ALL: [Self; 4] = [
        Self::WebToolsDenied,
        Self::WebFetchApproved,
        Self::WebFetchApprovedViaProxy,
        Self::KeyHelper,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::WebToolsDenied => "web tools denied",
            Self::WebFetchApproved => "one approved WebFetch, no proxy opt-in",
            Self::WebFetchApprovedViaProxy => "one approved WebFetch, proxy opt-in",
            Self::KeyHelper => "key-helper credential",
        }
    }

    fn approved(self) -> bool {
        matches!(
            self,
            Self::WebFetchApproved | Self::WebFetchApprovedViaProxy
        )
    }

    /// The hosts the session may reach besides the mock and the proxy addresses.
    fn allowed_hosts(self) -> Vec<&'static str> {
        if self.approved() {
            vec![DOCS_HOST]
        } else {
            Vec::new()
        }
    }
}

/// The mock's answers: the model's calls, the WebFetch secondary answer when the page is
/// fetched directly, and the final text.
fn script(mock: &MockApi, session: Session) {
    match session {
        Session::WebToolsDenied => {
            mock.push(Response::sse(&tool_calls(
                "msg_1",
                &[
                    (
                        "toolu_wf",
                        "WebFetch",
                        json!({"url": PAGE_URL, "prompt": "Summarise"}),
                    ),
                    (
                        "toolu_ws",
                        "WebSearch",
                        json!({"query": "rust async runtime"}),
                    ),
                ],
                "tool_use",
            )));
        }
        Session::WebFetchApproved | Session::WebFetchApprovedViaProxy => {
            mock.push(Response::sse(&tool_call(
                "msg_1",
                "toolu_wf",
                "WebFetch",
                &json!({"url": PAGE_URL, "prompt": "Summarise"}),
            )));
            if session == Session::WebFetchApproved {
                mock.push(Response::sse(&text_response("msg_s", "summary")));
            }
        }
        Session::KeyHelper => {}
    }
    mock.push(Response::sse(&text_response("msg_end", "Done.")));
}

/// The key-helper command printing a test key.
const HELPER: &str = "printf '%s\\n' sk-test-helper-0001";

fn ip(s: &str) -> IpAddr {
    s.parse().unwrap()
}

// --- Local servers -----------------------------------------------------------------------------

/// A page server answering every request with `PAGE_TEXT`; counts the requests.
struct PageServer {
    addr: SocketAddr,
    requests: Arc<AtomicUsize>,
}

async fn page_server() -> PageServer {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let requests = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&requests);
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let seen = Arc::clone(&seen);
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut chunk = [0u8; 1024];
                while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    match socket.read(&mut chunk).await {
                        Ok(0) | Err(_) => return,
                        Ok(n) => buf.extend_from_slice(&chunk[..n]),
                    }
                }
                seen.fetch_add(1, Ordering::SeqCst);
                let answer = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nConnection: close\r\n\
                     Content-Length: {}\r\n\r\n{PAGE_TEXT}",
                    PAGE_TEXT.len()
                );
                let _ = socket.write_all(answer.as_bytes()).await;
                let _ = socket.shutdown().await;
            });
        }
    });
    PageServer { addr, requests }
}

/// A server that counts the connections it accepts and closes each one (the CLI sessions' "must
/// not reach" addresses).
struct CountingServer {
    addr: SocketAddr,
    accepted: Arc<AtomicUsize>,
}

async fn counting_server() -> CountingServer {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let accepted = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&accepted);
    tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            count.fetch_add(1, Ordering::SeqCst);
            drop(socket);
        }
    });
    CountingServer { addr, accepted }
}

// --- Checks and report -------------------------------------------------------------------------

/// The WebFetch tool result of the agent-loop request after the call.
fn tool_result(requests: &[RecordedRequest], id: &str) -> Option<Value> {
    requests.iter().rev().find_map(|r| {
        r.body["messages"].as_array()?.iter().rev().find_map(|m| {
            m["content"]
                .as_array()?
                .iter()
                .find(|c| c["type"] == "tool_result" && c["tool_use_id"] == id)
                .cloned()
        })
    })
}

/// Checks the session's outcome as the model saw it: denials, the fetched page, the refused
/// proxy request.
fn check_outcome(label: &str, session: Session, requests: &[RecordedRequest]) {
    let fetched = requests
        .iter()
        .any(|r| r.body.to_string().contains(PAGE_TEXT));
    assert_eq!(
        fetched,
        session == Session::WebFetchApproved,
        "{label}: the page text reached the Messages API: {fetched}"
    );
    if session == Session::WebToolsDenied {
        for id in ["toolu_wf", "toolu_ws"] {
            let result = tool_result(requests, id).expect("a tool result");
            assert_eq!(result["is_error"], true, "{label}: {result}");
        }
    }
    if session == Session::WebFetchApprovedViaProxy {
        let result = tool_result(requests, "toolu_wf").expect("a tool result");
        assert_eq!(
            result["is_error"], true,
            "{label}: the proxy refused: {result}"
        );
    }
}

/// Every proxy request names an allowed target host (SW-B-09).
fn unexpected_proxy_hosts(session: Session, proxy: &RecordingProxy) -> Vec<String> {
    let allowed = session.allowed_hosts();
    proxy
        .target_hosts()
        .into_iter()
        .filter(|h| !allowed.contains(&h.as_str()))
        .collect()
}

fn report_dir() -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"),
        PathBuf::from,
    );
    target.join("nfr-reports").join("network-report")
}

fn write_report(variant: &str, sessions: Vec<Value>) {
    let dir = report_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let report = json!({
        "nfr": "C001-NFR-006",
        "threshold": "0 connections and 0 requests to other hosts",
        "platform": std::env::consts::OS,
        "variant": variant,
        "sessions": sessions,
    });
    let file = dir.join(format!(
        "nfr006_network-{variant}-{}.json",
        std::env::consts::OS
    ));
    std::fs::write(&file, serde_json::to_string_pretty(&report).unwrap() + "\n").unwrap();
    println!("C001-NFR-006 {variant}: report {}", file.display());
}

// --- SDK ---------------------------------------------------------------------------------------

/// The recording connector is process-wide; it stays installed for the SDK sessions only.
struct Installed(Arc<RecordingConnector>);

impl Installed {
    fn new(connector: RecordingConnector) -> Self {
        let connector = Arc::new(connector);
        test_connector::install(Arc::clone(&connector));
        Self(connector)
    }
}

impl Drop for Installed {
    fn drop(&mut self) {
        test_connector::uninstall();
    }
}

async fn sdk_session(session: Session) -> Value {
    let label = format!("sdk {}", session.name());
    let page = page_server().await;
    let proxy = RecordingProxy::start().unwrap();
    let mock = MockApi::start().await.unwrap();
    script(&mock, session);
    let mut connector = RecordingConnector::new()
        .host(DOCS_HOST, &[ip(DOCS)])
        .host(API_HOST, &[ip(API)])
        .route(mock.address(), mock.address())
        .route(proxy.address(), proxy.address());
    if session.approved() {
        connector = connector.route(SocketAddr::new(ip(DOCS), 80), page.addr);
    }
    let installed = Installed::new(connector);
    let proxy_url = proxy.url();
    let env = [
        ("HTTP_PROXY", proxy_url.as_str()),
        ("HTTPS_PROXY", proxy_url.as_str()),
        ("NO_PROXY", "127.0.0.1"),
    ];
    let mut builder = scrubbed_with(&format!("nfr006-{session:?}"), &env)
        .base_url(mock.base_url())
        .tools(["WebFetch", "WebSearch"])
        .web_fetch_via_proxy(session == Session::WebFetchApprovedViaProxy);
    builder = match session {
        Session::WebToolsDenied => builder.disallowed_tools(["WebFetch", "WebSearch"]),
        Session::WebFetchApproved | Session::WebFetchApprovedViaProxy => {
            builder.allowed_tools(["WebFetch"])
        }
        Session::KeyHelper => builder,
    };
    builder = if session == Session::KeyHelper {
        builder.key_helper(HELPER)
    } else {
        builder.api_key("sk-test-0001")
    };
    let messages = tokio::time::timeout(WAIT, run("Go", builder.build().unwrap()))
        .await
        .expect("the session ends");
    let records = installed.0.records();
    drop(installed);
    assert!(!result_of(&messages).is_error, "{label}: {messages:?}");
    let requests = mock.requests();
    check_outcome(&label, session, &requests);
    // Every lookup and connection attempt: the mock and proxy addresses, or an allowed host.
    let allowed = session.allowed_hosts();
    let loopback = ["127.0.0.1".to_owned()];
    let unexpected: Vec<String> = records
        .iter()
        .filter(|r| !loopback.contains(&r.host) && !allowed.contains(&r.host.as_str()))
        .map(|r| format!("{:?} {}:{} {:?}", r.kind, r.host, r.port, r.addresses))
        .collect();
    let proxy_hosts = unexpected_proxy_hosts(session, &proxy);
    assert!(
        unexpected.is_empty() && proxy_hosts.is_empty(),
        "{label}: connections {unexpected:?}, proxy requests {proxy_hosts:?}"
    );
    match session {
        Session::WebFetchApproved => {
            assert_eq!(page.requests.load(Ordering::SeqCst), 1, "{label}");
            assert!(proxy.requests().is_empty(), "{label}");
        }
        Session::WebFetchApprovedViaProxy => {
            assert_eq!(page.requests.load(Ordering::SeqCst), 0, "{label}");
            assert_eq!(proxy.target_hosts(), [DOCS_HOST], "{label}");
        }
        _ => {
            assert_eq!(page.requests.load(Ordering::SeqCst), 0, "{label}");
            assert!(proxy.requests().is_empty(), "{label}");
        }
    }
    json!({
        "session": session.name(),
        "connector_records": records.iter().map(|r| json!({
            "kind": format!("{:?}", r.kind),
            "host": r.host,
            "port": r.port,
            "addresses": r.addresses.iter().map(ToString::to_string).collect::<Vec<_>>(),
            "allowed_by_table": r.allowed,
        })).collect::<Vec<_>>(),
        "page_requests": page.requests.load(Ordering::SeqCst),
        "proxy": proxy.session_report(session.name()),
        "unexpected": 0,
    })
}

/// The connector slot is process-wide: the SDK sessions run one at a time.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nfr006_sdk_sessions_reach_only_the_api_and_approved_targets() {
    let _serial = SERIAL.lock().await;
    let mut sessions = Vec::new();
    for session in Session::ALL {
        sessions.push(sdk_session(session).await);
    }
    write_report("sdk", sessions);
}

// --- CLI ---------------------------------------------------------------------------------------

async fn cli_session(session: Session) -> Value {
    let label = format!("cli {}", session.name());
    let page = page_server().await;
    let counting = counting_server().await;
    let proxy = RecordingProxy::start().unwrap();
    let mock = MockApi::start().await.unwrap();
    script(&mock, session);
    let mut routes = serde_json::Map::new();
    for addr in [mock.address(), proxy.address()] {
        routes.insert(addr.to_string(), json!(addr.to_string()));
    }
    // Every documentation address the session must not reach leads to the counting server.
    let docs_target = if session.approved() {
        page.addr
    } else {
        counting.addr
    };
    routes.insert(
        SocketAddr::new(ip(DOCS), 80).to_string(),
        json!(docs_target.to_string()),
    );
    for port in [80, 443] {
        routes.insert(
            SocketAddr::new(ip(API), port).to_string(),
            json!(counting.addr.to_string()),
        );
    }
    if !session.approved() {
        routes.insert(
            SocketAddr::new(ip(DOCS), 443).to_string(),
            json!(counting.addr.to_string()),
        );
    }
    let table = json!({
        "hosts": {DOCS_HOST: [DOCS], API_HOST: [API]},
        "routes": routes,
    })
    .to_string();
    let (url, proxy_url) = (mock.base_url(), proxy.url());
    let out: CliOutput = tokio::task::spawn_blocking(move || {
        let mut cli = CliRun::new(oxigent_binary())
            .base_url(&url)
            .test_connector(&table)
            .env("HTTP_PROXY", &proxy_url)
            .env("HTTPS_PROXY", &proxy_url)
            .env("NO_PROXY", "127.0.0.1,localhost,::1")
            .stdin(StdinMode::Closed);
        let mut args = vec!["Go"];
        match session {
            Session::WebToolsDenied => args.extend([
                "--disallowed-tools",
                "WebFetch",
                "--disallowed-tools",
                "WebSearch",
            ]),
            Session::WebFetchApproved | Session::WebFetchApprovedViaProxy => {
                args.extend(["--allowed-tools", "WebFetch"]);
            }
            Session::KeyHelper => {}
        }
        if session == Session::WebFetchApprovedViaProxy {
            cli = cli.env("OXIGENT_WEBFETCH_PROXY", "1");
        }
        if session == Session::KeyHelper {
            let settings = cli.home().join(".oxigent").join("settings.json");
            std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
            std::fs::write(&settings, json!({"apiKeyHelper": HELPER}).to_string()).unwrap();
            cli = cli.env_remove("ANTHROPIC_API_KEY");
        }
        cli.args(args).run(WAIT).unwrap()
    })
    .await
    .unwrap();
    assert_eq!(out.exit.code, Some(0), "{label}: {out:?}");
    let requests = mock.requests();
    check_outcome(&label, session, &requests);
    let accepted = counting.accepted.load(Ordering::SeqCst);
    let proxy_hosts = unexpected_proxy_hosts(session, &proxy);
    assert!(
        accepted == 0 && proxy_hosts.is_empty(),
        "{label}: {accepted} connections to addresses it must not reach, proxy requests \
         {proxy_hosts:?}: {out:?}"
    );
    let page_requests = page.requests.load(Ordering::SeqCst);
    let expected_page = usize::from(session == Session::WebFetchApproved);
    assert_eq!(page_requests, expected_page, "{label}: {out:?}");
    if session == Session::WebFetchApprovedViaProxy {
        assert_eq!(proxy.target_hosts(), [DOCS_HOST], "{label}");
    }
    json!({
        "session": session.name(),
        "connections_to_unreachable_addresses": accepted,
        "page_requests": page_requests,
        "proxy": proxy.session_report(session.name()),
        "unexpected": 0,
    })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nfr006_cli_sessions_reach_only_the_api_and_approved_targets() {
    let mut sessions = Vec::new();
    for session in Session::ALL {
        sessions.push(cli_session(session).await);
    }
    write_report("cli", sessions);
}

/// A connection to an address the session must not reach is counted (the CLI method's
/// observation works).
#[tokio::test]
async fn nfr006_the_counting_server_counts_a_connection() {
    let counting = counting_server().await;
    let _ = tokio::net::TcpStream::connect(counting.addr).await.unwrap();
    let start = std::time::Instant::now();
    while counting.accepted.load(Ordering::SeqCst) == 0 {
        assert!(start.elapsed() < Duration::from_secs(5));
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}
