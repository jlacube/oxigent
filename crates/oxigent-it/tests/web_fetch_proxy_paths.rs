//! C001-TC-108 (C001-T-064): the WebFetch proxy paths as written, through `query()` with the
//! WebFetch tool selected: C001-TS-0661 (direct although the proxy variables are set, http and
//! https), C001-TS-0664 (the opt-in: the proxy of the URL's scheme carries the page request) and
//! C001-TS-0665 (direct with the full check when no proxy applies). The page server runs over
//! HTTP and over TLS with a test root generated per run; `mock-api` plays the agent loop and
//! records the secondary request. `NO_PROXY` always lists 127.0.0.1 so the model requests to
//! `mock-api` never take a proxy; the page host is what each row varies.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

mod support;

use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};

use oxigent_it::mock_api::{MockApi, RecordedRequest, Response};
use oxigent_it::recording_proxy::RecordingProxy;
use oxigent_model::net::test_connector::{self, Kind, RecordingConnector};
use serde_json::{Value, json};
use support::{result_of, run, scrubbed_with, text_response, tool_call};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// The recording connector is process-wide: the tests run one at a time.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

struct Installed(Arc<RecordingConnector>);

impl Installed {
    fn new(connector: RecordingConnector) -> Self {
        let connector = Arc::new(connector);
        test_connector::install(Arc::clone(&connector));
        Self(connector)
    }

    /// The connection attempts for `host`.
    fn connects(&self, host: &str) -> Vec<SocketAddr> {
        self.0
            .records()
            .into_iter()
            .filter(|r| r.kind == Kind::Connect && r.host == host)
            .flat_map(|r| r.addresses)
            .collect()
    }
}

impl Drop for Installed {
    fn drop(&mut self) {
        test_connector::uninstall();
    }
}

/// A test root and a server configuration for "docs.example.test" signed by it.
struct TestPki {
    root_pem: String,
    server: Arc<rustls::ServerConfig>,
}

fn pki() -> TestPki {
    use rcgen::{
        BasicConstraints, CertificateParams, DistinguishedName, DnType, IsCa, Issuer, KeyPair,
    };
    let ca_key = KeyPair::generate().unwrap();
    let mut ca_params = CertificateParams::new(Vec::<String>::new()).unwrap();
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    // Distinct subject names: with rcgen's shared default name the leaf would look self-signed.
    ca_params.distinguished_name = DistinguishedName::new();
    ca_params
        .distinguished_name
        .push(DnType::CommonName, "oxigent test root");
    let ca = ca_params.self_signed(&ca_key).unwrap();
    let issuer = Issuer::new(ca_params, ca_key);
    let leaf_key = KeyPair::generate().unwrap();
    let mut leaf_params = CertificateParams::new(vec!["docs.example.test".to_owned()]).unwrap();
    leaf_params.distinguished_name = DistinguishedName::new();
    leaf_params
        .distinguished_name
        .push(DnType::CommonName, "docs.example.test");
    let leaf = leaf_params.signed_by(&leaf_key, &issuer).unwrap();
    let key = rustls::pki_types::PrivateKeyDer::Pkcs8(leaf_key.serialize_der().into());
    let server = rustls::ServerConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .unwrap()
    .with_no_client_auth()
    .with_single_cert(vec![leaf.der().clone()], key)
    .unwrap();
    TestPki {
        root_pem: ca.pem(),
        server: Arc::new(server),
    }
}

/// What the page server sends, always as text/plain.
#[derive(Clone, Copy)]
enum Served {
    /// This text with `Content-Length`.
    Text(&'static str),
    /// This many bytes "a" in chunks of 65 536 bytes.
    Chunked(usize),
    /// The head with this `Content-Length`, then nothing until the client closes.
    Announced(u64),
}

/// A page server answering every request as `Served`; records the request heads.
struct PageServer {
    addr: SocketAddr,
    lines: Arc<Mutex<Vec<String>>>,
}

async fn page_server(tls: Option<Arc<rustls::ServerConfig>>, body: &'static str) -> PageServer {
    page_server_as(tls, Served::Text(body)).await
}

async fn page_server_as(tls: Option<Arc<rustls::ServerConfig>>, body: Served) -> PageServer {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let lines: Arc<Mutex<Vec<String>>> = Arc::default();
    let seen = Arc::clone(&lines);
    tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            let (seen, tls) = (Arc::clone(&seen), tls.clone());
            tokio::spawn(async move {
                match tls {
                    Some(config) => {
                        if let Ok(stream) =
                            tokio_rustls::TlsAcceptor::from(config).accept(socket).await
                        {
                            serve(stream, &seen, body).await;
                        }
                    }
                    None => serve(socket, &seen, body).await,
                }
            });
        }
    });
    PageServer { addr, lines }
}

async fn serve<S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin>(
    mut stream: S,
    seen: &Mutex<Vec<String>>,
    body: Served,
) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 1024];
    while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
        match stream.read(&mut chunk).await {
            Ok(0) | Err(_) => return,
            Ok(n) => buf.extend_from_slice(&chunk[..n]),
        }
    }
    seen.lock()
        .unwrap()
        .push(String::from_utf8_lossy(&buf).into_owned());
    let head = "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nConnection: close\r\n";
    match body {
        Served::Text(text) => {
            let answer = format!("{head}Content-Length: {}\r\n\r\n{text}", text.len());
            let _ = stream.write_all(answer.as_bytes()).await;
        }
        Served::Chunked(size) => {
            let _ = stream
                .write_all(format!("{head}Transfer-Encoding: chunked\r\n\r\n").as_bytes())
                .await;
            let mut left = size;
            while left > 0 {
                let n = left.min(65_536);
                let mut data = format!("{n:x}\r\n").into_bytes();
                data.extend(std::iter::repeat_n(b'a', n));
                data.extend_from_slice(b"\r\n");
                if stream.write_all(&data).await.is_err() {
                    return;
                }
                left -= n;
            }
            let _ = stream.write_all(b"0\r\n\r\n").await;
        }
        Served::Announced(length) => {
            let _ = stream
                .write_all(format!("{head}Content-Length: {length}\r\n\r\n").as_bytes())
                .await;
            let mut sink = [0u8; 64];
            while let Ok(n) = stream.read(&mut sink).await {
                if n == 0 {
                    break;
                }
            }
            return;
        }
    }
    let _ = stream.shutdown().await;
}

const DOCS: &str = "192.0.2.10";

fn ip(s: &str) -> IpAddr {
    s.parse().unwrap()
}

/// `mock-api` playing one WebFetch call of `url`, the secondary answer and the final reply.
async fn agent_loop(url: &str) -> MockApi {
    let api = MockApi::start().await.unwrap();
    api.push(Response::sse(&tool_call(
        "msg_1",
        "toolu_wf",
        "WebFetch",
        &json!({"url": url, "prompt": "Summarise"}),
    )));
    api.push(Response::sse(&text_response("msg_2", "summary")));
    api.push(Response::sse(&text_response("msg_3", "done")));
    api
}

/// The user text of the secondary request.
fn secondary(requests: &[RecordedRequest]) -> String {
    requests
        .iter()
        .find(|r| r.body["max_tokens"] == 4096 && r.body.get("tools").is_none())
        .map(|r| {
            r.body["messages"][0]["content"][0]["text"]
                .as_str()
                .unwrap_or_default()
                .to_owned()
        })
        .unwrap_or_default()
}

/// The WebFetch tool result block carried by the agent-loop request after the call.
fn tool_result(requests: &[RecordedRequest]) -> Value {
    requests
        .iter()
        .rev()
        .find_map(|r| {
            r.body["messages"].as_array()?.iter().rev().find_map(|m| {
                m["content"]
                    .as_array()?
                    .iter()
                    .find(|c| c["type"] == "tool_result" && c["tool_use_id"] == "toolu_wf")
                    .cloned()
            })
        })
        .expect("a tool result")
}

/// Runs the query with WebFetch selected and allowed, the variables `env` and the opt-in.
async fn fetch_query(
    api: &MockApi,
    name: &str,
    env: &[(&str, &str)],
    opt_in: bool,
) -> Vec<oxigent::Message> {
    let options = scrubbed_with(name, env)
        .api_key("sk-test-0001")
        .base_url(api.base_url())
        .tools(["WebFetch"])
        .allowed_tools(["WebFetch"])
        .web_fetch_via_proxy(opt_in)
        .build()
        .expect("built");
    run("Summarise the page", options).await
}

/// No ERR-CFG-021 in the stream or the tool result, no network_failure, and a successful end.
fn assert_clean(messages: &[oxigent::Message], result: &Value) {
    let stream = format!("{messages:?}");
    assert!(!stream.contains("ERR-CFG-021"), "{stream}");
    assert!(!result_of(messages).is_error, "{stream}");
    let text = result.to_string();
    assert!(
        !text.contains("ERR-CFG-021") && !text.contains("not an http or https URL"),
        "{text}"
    );
    assert_ne!(result["is_error"], true, "{text}");
}

fn loopback_route(connector: RecordingConnector, addr: SocketAddr) -> RecordingConnector {
    connector.route(addr, addr)
}

#[tokio::test]
async fn ts_0661_direct_connection_although_the_proxy_variables_are_set() {
    let _serial = SERIAL.lock().await;
    let pki = pki();
    for scheme in ["http", "https"] {
        let page = page_server(
            (scheme == "https").then(|| Arc::clone(&pki.server)),
            "direct ok",
        )
        .await;
        let proxy = RecordingProxy::start().unwrap();
        let url = format!("{scheme}://docs.example.test/page");
        let api = agent_loop(&url).await;
        let port = if scheme == "https" { 443 } else { 80 };
        let connector = RecordingConnector::new()
            .host("docs.example.test", &[ip(DOCS)])
            .route(SocketAddr::new(ip(DOCS), port), page.addr)
            .root_certificate_pem(&pki.root_pem)
            .unwrap();
        let installed = Installed::new(loopback_route(
            loopback_route(connector, api.address()),
            proxy.address(),
        ));
        let proxy_url = proxy.url();
        let env = [
            ("HTTP_PROXY", proxy_url.as_str()),
            ("HTTPS_PROXY", proxy_url.as_str()),
            ("NO_PROXY", "127.0.0.1"),
        ];
        let messages = fetch_query(&api, &format!("0661-{scheme}"), &env, false).await;
        let requests = api.requests();
        assert_eq!(
            installed.connects("docs.example.test"),
            vec![SocketAddr::new(ip(DOCS), port)],
            "{scheme}"
        );
        assert_eq!(
            page.lines.lock().unwrap().len(),
            1,
            "{scheme}: {}",
            tool_result(&requests)
        );
        assert!(
            proxy.requests().is_empty(),
            "{scheme}: {:?}",
            proxy.requests()
        );
        assert!(secondary(&requests).contains("direct ok"), "{scheme}");
        assert_clean(&messages, &tool_result(&requests));
    }
}

#[tokio::test]
async fn ts_0664_the_proxy_of_the_url_scheme_carries_the_page_request() {
    let _serial = SERIAL.lock().await;
    let pki = pki();
    for (scheme, upper) in [("http", false), ("https", false), ("http", true)] {
        let page = page_server(
            (scheme == "https").then(|| Arc::clone(&pki.server)),
            "proxied ok",
        )
        .await;
        let port = if scheme == "https" { 443 } else { 80 };
        let map = vec![(format!("docs.example.test:{port}"), page.addr)];
        let p1 = RecordingProxy::forwarding_to(map.clone()).unwrap();
        let p2 = RecordingProxy::forwarding_to(map).unwrap();
        let url = format!("{scheme}://docs.example.test/page");
        let api = agent_loop(&url).await;
        let connector = RecordingConnector::new()
            .host("docs.example.test", &[ip(DOCS)])
            .root_certificate_pem(&pki.root_pem)
            .unwrap();
        let connector = loopback_route(
            loopback_route(loopback_route(connector, api.address()), p1.address()),
            p2.address(),
        );
        let installed = Installed::new(connector);
        let form = |p: &RecordingProxy| {
            if upper {
                format!("HTTP://user:pw@{}/", p.address())
            } else {
                p.url()
            }
        };
        let (v1, v2) = (form(&p1), form(&p2));
        let env = [
            ("HTTPS_PROXY", v1.as_str()),
            ("HTTP_PROXY", v2.as_str()),
            ("NO_PROXY", "127.0.0.1"),
        ];
        let messages = fetch_query(&api, &format!("0664-{scheme}-{upper}"), &env, true).await;
        let requests = api.requests();
        let (used, other) = if scheme == "https" {
            (&p1, &p2)
        } else {
            (&p2, &p1)
        };
        let recorded = used.requests();
        assert_eq!(recorded.len(), 1, "{scheme} {upper}: {recorded:?}");
        if scheme == "https" {
            assert_eq!(
                (recorded[0].method.as_str(), recorded[0].target.as_str()),
                ("CONNECT", "docs.example.test:443")
            );
        } else {
            assert_eq!(recorded[0].target, "http://docs.example.test/page");
        }
        assert!(other.requests().is_empty(), "{scheme} {upper}");
        assert!(
            installed.connects("docs.example.test").is_empty(),
            "{scheme} {upper}"
        );
        assert!(
            !installed
                .0
                .records()
                .iter()
                .any(|r| r.addresses.iter().any(|a| a.ip() == ip(DOCS))),
            "{scheme} {upper}: no attempt to an address of docs.example.test"
        );
        assert!(
            secondary(&requests).contains("proxied ok"),
            "{scheme} {upper}"
        );
        let result = tool_result(&requests);
        assert!(!result.to_string().contains("network_failure"));
        assert_clean(&messages, &result);
    }
}

/// One row of C001-TS-0665: the case, the variables and the URL.
type Row<'a> = (&'a str, Vec<(&'a str, &'a str)>, &'a str);

#[tokio::test]
async fn ts_0665_direct_connection_with_the_full_check() {
    let _serial = SERIAL.lock().await;
    let page = page_server(None, "direct ok").await;
    let proxy = RecordingProxy::forwarding().unwrap();
    let proxy_url = proxy.url();
    let rows: [Row<'_>; 4] = [
        (
            "NO_PROXY lists the host",
            vec![
                ("HTTP_PROXY", proxy_url.as_str()),
                ("NO_PROXY", "docs.example.test,127.0.0.1"),
            ],
            "http://docs.example.test/page",
        ),
        (
            "NO_PROXY lists a host resolving to loopback",
            vec![
                ("HTTP_PROXY", proxy_url.as_str()),
                ("NO_PROXY", "loop.example.test,127.0.0.1"),
            ],
            "http://loop.example.test:8080/",
        ),
        (
            "the scheme's variable is unset",
            vec![
                ("HTTPS_PROXY", proxy_url.as_str()),
                ("NO_PROXY", "127.0.0.1"),
            ],
            "http://docs.example.test/page",
        ),
        (
            "the scheme's variable is empty",
            vec![
                ("HTTPS_PROXY", proxy_url.as_str()),
                ("HTTP_PROXY", ""),
                ("NO_PROXY", "127.0.0.1"),
            ],
            "http://docs.example.test/page",
        ),
    ];
    for (case, env, url) in rows {
        let api = agent_loop(url).await;
        let connector = RecordingConnector::new()
            .host("docs.example.test", &[ip(DOCS)])
            .host("loop.example.test", &[ip("127.0.0.1")])
            .route(SocketAddr::new(ip(DOCS), 80), page.addr);
        let installed = Installed::new(loopback_route(
            loopback_route(connector, api.address()),
            proxy.address(),
        ));
        let messages = fetch_query(&api, "0665", &env, true).await;
        let requests = api.requests();
        let result = tool_result(&requests);
        if url.contains("loop.example.test") {
            assert!(
                result.to_string().contains("url_rejected") || result["is_error"] == true,
                "{case}: {result}"
            );
            assert!(installed.connects("loop.example.test").is_empty(), "{case}");
            let stream = format!("{messages:?}");
            assert!(
                !stream.contains("ERR-CFG-021") && !result.to_string().contains("network_failure"),
                "{case}"
            );
        } else {
            assert_eq!(
                installed.connects("docs.example.test"),
                vec![SocketAddr::new(ip(DOCS), 80)],
                "{case}"
            );
            assert!(secondary(&requests).contains("direct ok"), "{case}");
            assert_clean(&messages, &result);
        }
        drop(installed);
    }
    assert!(proxy.requests().is_empty(), "{:?}", proxy.requests());
}

const CAP: usize = 10_485_760;

#[tokio::test]
async fn ts_0673_the_cap_applies_through_the_proxy() {
    let _serial = SERIAL.lock().await;
    let pki = pki();
    let rows = [
        ("http", Served::Chunked(CAP), false),
        ("http", Served::Chunked(CAP + 1), true),
        ("http", Served::Announced(20_971_520), true),
        ("https", Served::Chunked(CAP), false),
        ("https", Served::Chunked(CAP + 1), true),
    ];
    for (scheme, served, refused) in rows {
        let page =
            page_server_as((scheme == "https").then(|| Arc::clone(&pki.server)), served).await;
        let port = if scheme == "https" { 443 } else { 80 };
        let proxy =
            RecordingProxy::forwarding_to(vec![(format!("docs.example.test:{port}"), page.addr)])
                .unwrap();
        let url = format!("{scheme}://docs.example.test/big.txt");
        let api = agent_loop(&url).await;
        let connector = RecordingConnector::new()
            .host("docs.example.test", &[ip(DOCS)])
            .root_certificate_pem(&pki.root_pem)
            .unwrap();
        let _installed = Installed::new(loopback_route(
            loopback_route(connector, api.address()),
            proxy.address(),
        ));
        let variable = if scheme == "https" {
            "HTTPS_PROXY"
        } else {
            "HTTP_PROXY"
        };
        let proxy_url = proxy.url();
        let env = [(variable, proxy_url.as_str()), ("NO_PROXY", "127.0.0.1")];
        let _ = fetch_query(&api, &format!("0673-{scheme}"), &env, true).await;
        let recorded = proxy.requests();
        assert_eq!(recorded.len(), 1, "{scheme}: {recorded:?}");
        if scheme == "https" {
            assert_eq!(recorded[0].target, "docs.example.test:443");
        } else {
            assert_eq!(recorded[0].target, "http://docs.example.test/big.txt");
        }
        let requests = api.requests();
        let result = tool_result(&requests);
        if refused {
            assert_eq!(result["is_error"], true, "{scheme}: {result}");
            assert!(
                result["content"].to_string().contains("10485760 bytes"),
                "{result}"
            );
            assert!(
                secondary(&requests).is_empty(),
                "{scheme}: no secondary request"
            );
        } else {
            assert_ne!(result["is_error"], true, "{scheme}: {result}");
            assert!(
                !secondary(&requests).is_empty(),
                "{scheme}: a secondary request"
            );
        }
    }
}

#[tokio::test]
async fn ts_0686_no_accept_encoding_through_the_proxy() {
    let _serial = SERIAL.lock().await;
    // The forwarding proxy passes the request headers on unchanged (except Connection), so the
    // head the page server receives behind it is the head the proxy recorded.
    let page = page_server(None, "faq").await;
    let proxy = RecordingProxy::forwarding_to(vec![("docs.example.test:80".to_owned(), page.addr)])
        .unwrap();
    let api = agent_loop("http://docs.example.test/faq.txt").await;
    let _installed = Installed::new(loopback_route(
        loopback_route(
            RecordingConnector::new().host("docs.example.test", &[ip(DOCS)]),
            api.address(),
        ),
        proxy.address(),
    ));
    let proxy_url = proxy.url();
    let env = [
        ("HTTP_PROXY", proxy_url.as_str()),
        ("NO_PROXY", "127.0.0.1"),
    ];
    let _ = fetch_query(&api, "0686", &env, true).await;
    assert_eq!(
        proxy.requests()[0].target,
        "http://docs.example.test/faq.txt"
    );
    let heads = page.lines.lock().unwrap().clone();
    assert_eq!(heads.len(), 1);
    assert!(
        !heads[0].to_ascii_lowercase().contains("accept-encoding"),
        "{}",
        heads[0]
    );
}

// ---- C001-T-131: the proxy failure text without its credentials (Q-ratifycode-01) ------------

/// A test proxy that answers every request, `CONNECT` included, with status 407.
async fn proxy_407() -> SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut chunk = [0u8; 1024];
                while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    match socket.read(&mut chunk).await {
                        Ok(0) | Err(_) => return,
                        Ok(n) => buf.extend_from_slice(&chunk[..n]),
                    }
                }
                let _ = socket
                    .write_all(
                        b"HTTP/1.1 407 Proxy Authentication Required\r\n\
                          Proxy-Authenticate: Basic realm=\"test\"\r\n\
                          Content-Length: 0\r\nConnection: close\r\n\r\n",
                    )
                    .await;
                let _ = socket.shutdown().await;
            });
        }
    });
    addr
}

/// A loopback address where nothing listens.
async fn closed_port() -> SocketAddr {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    addr
}

#[tokio::test]
async fn ts_0693_a_failing_proxy_gives_the_proxy_text_without_its_credentials() {
    let _serial = SERIAL.lock().await;
    // The canaries are written in this test code only.
    let (user, password) = ("u-canary", "s3cret");
    let rows = [
        ("HTTP_PROXY", closed_port().await, "http"),
        ("HTTPS_PROXY", proxy_407().await, "https"),
    ];
    for (variable, proxy, scheme) in rows {
        let url = format!("{scheme}://docs.example.test/page");
        let api = MockApi::start().await.unwrap();
        api.push(Response::sse(&tool_call(
            "msg_1",
            "toolu_wf",
            "WebFetch",
            &json!({"url": url, "prompt": "Summarise"}),
        )));
        api.push(Response::sse(&text_response("msg_2", "done")));
        let connector = RecordingConnector::new().host("docs.example.test", &[ip(DOCS)]);
        let connector = loopback_route(loopback_route(connector, api.address()), proxy);
        let installed = Installed::new(connector);
        let value = format!("http://{user}:{password}@127.0.0.1:{}/", proxy.port());
        let env = [(variable, value.as_str()), ("NO_PROXY", "127.0.0.1")];
        let messages = fetch_query(&api, &format!("0693-{scheme}"), &env, true).await;
        let requests = api.requests();
        assert_eq!(requests.len(), 2, "{variable}: no secondary request");
        let result = tool_result(&requests);
        assert_eq!(result["is_error"], true, "{variable}: {result}");
        let text = match &result["content"] {
            Value::String(t) => t.clone(),
            Value::Array(items) => items.iter().filter_map(|i| i["text"].as_str()).collect(),
            other => other.to_string(),
        };
        assert!(
            text.starts_with("Fetch failed: proxy 127.0.0.1: "),
            "{variable}: {text}"
        );
        let stream = format!("{messages:?}");
        assert!(
            stream.contains("NetworkFailure"),
            "{variable}: the kind is network_failure"
        );
        let recorded = format!("{requests:?}");
        for canary in [user, password] {
            assert!(
                !text.contains(canary),
                "{variable}: tool result holds {canary}"
            );
            assert!(
                !stream.contains(canary),
                "{variable}: stream holds {canary}"
            );
            assert!(
                !recorded.contains(canary),
                "{variable}: a request holds {canary}"
            );
        }
        assert!(
            installed.connects("docs.example.test").is_empty(),
            "{variable}: the page server records no request"
        );
    }
}
