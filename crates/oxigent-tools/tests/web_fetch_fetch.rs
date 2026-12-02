//! C001-T-063: WebFetch redirects, the deadline and the proxy opt-in (C001-REQ-0614 to
//! C001-REQ-0617, C001-REQ-0628, C001-REQ-0629, C001-REQ-0634; C001-IF-012 §10) at the fetch layer,
//! with the recording connector, a scripted page server and a recording proxy. The deadline is
//! exercised with a short deadline; the 300 s run is an `@slow` `#[ignore]` test. C001-TS-0630
//! (a new call needs approval) and C001-TS-0683 (the query start fails) run with the WebFetch
//! tool and the facade (C001-T-064).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use oxigent_model::net::test_connector::{Kind, RecordingConnector};
use oxigent_tools::web_fetch::direct::FetchError;
use oxigent_tools::web_fetch::fetch::{DEADLINE, FetchConfig, Fetched, fetch};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[derive(Clone)]
enum Reply {
    Text(&'static str),
    Redirect(u16, String),
    Slow,
}

/// A local server answering each path with its reply; records the request targets.
struct Server {
    addr: SocketAddr,
    targets: Arc<Mutex<Vec<String>>>,
}

async fn server(routes: HashMap<String, Reply>) -> Server {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let targets: Arc<Mutex<Vec<String>>> = Arc::default();
    let seen = Arc::clone(&targets);
    let routes = Arc::new(routes);
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let (seen, routes) = (Arc::clone(&seen), Arc::clone(&routes));
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut chunk = [0u8; 1024];
                while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    let Ok(n) = socket.read(&mut chunk).await else {
                        return;
                    };
                    if n == 0 {
                        return;
                    }
                    buf.extend_from_slice(&chunk[..n]);
                }
                let head = String::from_utf8_lossy(&buf).into_owned();
                let target = head
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or_default()
                    .to_owned();
                seen.lock().unwrap().push(target.clone());
                let path = url::Url::parse(&target).map_or(target.clone(), |u| u.path().to_owned());
                match routes.get(&path).cloned().unwrap_or(Reply::Text("ok")) {
                    Reply::Text(body) => {
                        let r = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                            body.len()
                        );
                        let _ = socket.write_all(r.as_bytes()).await;
                    }
                    Reply::Redirect(status, to) => {
                        let r = format!(
                            "HTTP/1.1 {status} Moved\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        );
                        let _ = socket.write_all(r.as_bytes()).await;
                    }
                    Reply::Slow => {
                        let _ = socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 1000\r\n\r\n").await;
                        loop {
                            tokio::time::sleep(Duration::from_millis(500)).await;
                            if socket.write_all(b"x").await.is_err() {
                                return;
                            }
                        }
                    }
                }
            });
        }
    });
    Server { addr, targets }
}

const DOCS: &str = "192.0.2.10";
const WWW: &str = "192.0.2.11";
const OTHER: &str = "192.0.2.12";

fn ip(s: &str) -> IpAddr {
    s.parse().unwrap()
}

/// The connector of the scenarios: docs, www.docs and other routed to `page`.
fn connector(page: SocketAddr) -> RecordingConnector {
    RecordingConnector::new()
        .host("docs.example.test", &[ip(DOCS)])
        .host("www.docs.example.test", &[ip(WWW)])
        .host("other.example.test", &[ip(OTHER)])
        .route(SocketAddr::new(ip(DOCS), 80), page)
        .route(SocketAddr::new(ip(WWW), 80), page)
        .route(SocketAddr::new(ip(OTHER), 80), page)
}

fn cfg(c: Arc<RecordingConnector>) -> FetchConfig {
    FetchConfig::direct(
        c,
        oxigent_model::tls::client_config(Vec::new()).unwrap(),
        "oxigent/test",
    )
}

fn body(f: &Fetched) -> String {
    match f {
        Fetched::Page(p) => String::from_utf8_lossy(&p.body).into_owned(),
        other => panic!("a page: {other:?}"),
    }
}

#[tokio::test]
async fn web_fetch_fetch_follow_same_host_redirects_ts_0628() {
    for (from, to) in [
        (
            "http://docs.example.test/old",
            "http://docs.example.test/new",
        ),
        ("http://docs.example.test/old", "/new"),
        (
            "http://docs.example.test/old",
            "http://www.docs.example.test/new",
        ),
        (
            "http://www.docs.example.test/old",
            "http://docs.example.test/new",
        ),
    ] {
        let page = server(HashMap::from([
            ("/old".to_owned(), Reply::Redirect(301, to.to_owned())),
            ("/new".to_owned(), Reply::Text("moved content")),
        ]))
        .await;
        let c = Arc::new(connector(page.addr));
        let out = fetch(from, &cfg(c)).await.unwrap();
        assert_eq!(body(&out), "moved content", "{from} -> {to}");
        assert!(
            page.targets
                .lock()
                .unwrap()
                .iter()
                .any(|t| t.ends_with("/new"))
        );
    }
}

#[tokio::test]
async fn web_fetch_fetch_report_a_cross_host_redirect_ts_0629() {
    for to in [
        "http://other.example.test/new",
        "http://example.test/new",
        "http://www.www.docs.example.test/new",
        "http://localhost:8080/admin",
    ] {
        let page = server(HashMap::from([(
            "/old".to_owned(),
            Reply::Redirect(302, to.to_owned()),
        )]))
        .await;
        let c = Arc::new(connector(page.addr));
        let out = fetch("http://docs.example.test/old", &cfg(Arc::clone(&c)))
            .await
            .unwrap();
        assert_eq!(
            out,
            Fetched::Redirected(url::Url::parse(to).unwrap().to_string()),
            "{to}"
        );
        assert_eq!(
            page.targets.lock().unwrap().len(),
            1,
            "{to}: only /old was requested"
        );
    }
}

#[tokio::test]
async fn web_fetch_fetch_abort_a_page_that_never_finishes_ts_0631() {
    assert_eq!(DEADLINE, Duration::from_secs(300));
    let page = server(HashMap::from([("/slow".to_owned(), Reply::Slow)])).await;
    let mut config = cfg(Arc::new(connector(page.addr)));
    config.deadline = Duration::from_secs(2);
    let start = Instant::now();
    let err = fetch("http://docs.example.test/slow", &config)
        .await
        .unwrap_err();
    let took = start.elapsed();
    assert!(
        took >= Duration::from_secs(2) && took < Duration::from_secs(5),
        "{took:?}"
    );
    assert!(err.to_string().contains("2 s deadline"), "{err}");
}

#[tokio::test]
#[ignore = "@slow: the scheduled job runs it"]
async fn web_fetch_fetch_the_300_s_deadline_ts_0631_slow() {
    let page = server(HashMap::from([("/slow".to_owned(), Reply::Slow)])).await;
    let start = Instant::now();
    let err = fetch(
        "http://docs.example.test/slow",
        &cfg(Arc::new(connector(page.addr))),
    )
    .await
    .unwrap_err();
    let took = start.elapsed();
    assert!(
        took >= Duration::from_secs(300) && took <= Duration::from_secs(305),
        "{took:?}"
    );
    assert!(err.to_string().contains("300 s"), "{err}");
}

#[tokio::test]
async fn web_fetch_fetch_a_chain_of_ten_redirects_and_one_more_ts_0655() {
    let mut routes: HashMap<String, Reply> = (0..9)
        .map(|i| {
            (
                format!("/r{i}"),
                Reply::Redirect(301, format!("/r{}", i + 1)),
            )
        })
        .collect();
    routes.insert("/r9".to_owned(), Reply::Redirect(301, "/final".to_owned()));
    routes.insert("/final".to_owned(), Reply::Text("end of chain"));
    let page = server(routes).await;
    let out = fetch(
        "http://docs.example.test/r0",
        &cfg(Arc::new(connector(page.addr))),
    )
    .await
    .unwrap();
    assert_eq!(body(&out), "end of chain");
    assert_eq!(page.targets.lock().unwrap().len(), 11);
    // An eleventh redirect is the error.
    let mut routes: HashMap<String, Reply> = (0..11)
        .map(|i| {
            (
                format!("/r{i}"),
                Reply::Redirect(301, format!("/r{}", i + 1)),
            )
        })
        .collect();
    routes.insert("/r11".to_owned(), Reply::Text("never"));
    let page = server(routes).await;
    let err = fetch(
        "http://docs.example.test/r0",
        &cfg(Arc::new(connector(page.addr))),
    )
    .await
    .unwrap_err();
    assert_eq!(
        err,
        FetchError::Network("Fetch failed: more than 10 redirects (last HTTP 301).".to_owned())
    );
}

#[tokio::test]
async fn web_fetch_fetch_the_www_variant_is_checked_again_ts_0656() {
    let page = server(HashMap::from([(
        "/old".to_owned(),
        Reply::Redirect(301, "http://www.docs.example.test/new".to_owned()),
    )]))
    .await;
    let c = Arc::new(
        RecordingConnector::new()
            .host("docs.example.test", &[ip(DOCS)])
            .host("www.docs.example.test", &[ip("127.0.0.1")])
            .route(SocketAddr::new(ip(DOCS), 80), page.addr),
    );
    let err = fetch("http://docs.example.test/old", &cfg(Arc::clone(&c)))
        .await
        .unwrap_err();
    assert!(matches!(err, FetchError::Rejected(_)), "{err:?}");
    assert!(
        !c.records()
            .iter()
            .any(|r| r.kind == Kind::Connect && r.addresses[0].ip() == ip("127.0.0.1"))
    );
}

#[tokio::test]
async fn web_fetch_fetch_literal_hosts_are_refused_through_the_proxy_ts_0666() {
    let proxy = server(HashMap::new()).await;
    let proxy_url = format!("http://proxy.example.test:{}", proxy.addr.port());
    let c = Arc::new(
        RecordingConnector::new()
            .host("proxy.example.test", &[ip("192.0.2.50")])
            .route(
                SocketAddr::new(ip("192.0.2.50"), proxy.addr.port()),
                proxy.addr,
            ),
    );
    let config = cfg(Arc::clone(&c))
        .with_proxy_env([("HTTP_PROXY", proxy_url.as_str())])
        .unwrap();
    for url in [
        "http://localhost:8080/",
        "http://127.0.0.1:8080/",
        "http://2130706433:8080/",
        "http://[::1]:8080/",
        "http://intranet:8080/",
        "http://0.0.0.0:8080/",
        "http://169.254.169.254/latest/meta-data/",
        "http://[fd00:ec2::254]/latest/meta-data/",
        "http://100.100.100.200/latest/meta-data/",
    ] {
        assert!(
            matches!(fetch(url, &config).await, Err(FetchError::Rejected(_))),
            "{url}"
        );
    }
    assert!(proxy.targets.lock().unwrap().is_empty());
}

#[tokio::test]
async fn web_fetch_fetch_the_proxy_resolves_the_page_host_ts_0667() {
    let proxy = server(HashMap::from([(
        "/page".to_owned(),
        Reply::Text("via proxy"),
    )]))
    .await;
    let proxy_url = format!("http://proxy.example.test:{}", proxy.addr.port());
    let c = Arc::new(
        RecordingConnector::new()
            .host("proxy.example.test", &[ip("192.0.2.50")])
            .host("loop.example.test", &[ip("127.0.0.1")])
            .route(
                SocketAddr::new(ip("192.0.2.50"), proxy.addr.port()),
                proxy.addr,
            ),
    );
    let config = cfg(Arc::clone(&c))
        .with_proxy_env([("HTTP_PROXY", proxy_url.as_str())])
        .unwrap();
    let out = fetch("http://loop.example.test/page", &config)
        .await
        .unwrap();
    assert_eq!(body(&out), "via proxy");
    assert_eq!(
        *proxy.targets.lock().unwrap(),
        vec!["http://loop.example.test/page".to_owned()]
    );
    assert!(
        !c.records().iter().any(|r| r.host == "loop.example.test"),
        "no lookup of the page host"
    );
}

#[tokio::test]
async fn web_fetch_fetch_the_proxy_path_refuses_unsupported_values_ts_0682() {
    let c = Arc::new(RecordingConnector::new());
    for (variable, value, hidden) in [
        (
            "HTTPS_PROXY",
            "socks5://user:s3cret@127.0.0.1:1080",
            ["s3cret", "127.0.0.1:1080"],
        ),
        (
            "HTTP_PROXY",
            "proxy.local:3128",
            ["proxy.local", "proxy.local"],
        ),
        (
            "https_proxy",
            "ftp://proxy.local",
            ["proxy.local", "proxy.local"],
        ),
    ] {
        let err = cfg(Arc::clone(&c))
            .with_proxy_env([(variable, value)])
            .unwrap_err();
        assert_eq!(
            err.to_string(),
            format!("{variable}: the value is not an http or https URL")
        );
        for h in hidden {
            assert!(
                !err.to_string().contains(h) && !format!("{err:?}").contains(h),
                "{h}"
            );
        }
    }
    assert!(c.records().is_empty());
}

#[tokio::test]
async fn web_fetch_fetch_unset_empty_and_no_proxy_go_direct() {
    // Fetch-layer check of C001-TC-063: accepted, unset and empty values and NO_PROXY hosts select
    // the proxy or the direct path, with neither ERR-CFG-021 nor network_failure.
    let page = server(HashMap::new()).await;
    let c = Arc::new(connector(page.addr));
    for env in [
        vec![],
        vec![("HTTP_PROXY", "")],
        vec![
            ("HTTP_PROXY", "http://proxy.example.test:1"),
            ("NO_PROXY", "docs.example.test"),
        ],
    ] {
        let config = cfg(Arc::clone(&c)).with_proxy_env(env.clone()).unwrap();
        assert_eq!(
            body(
                &fetch("http://docs.example.test/page", &config)
                    .await
                    .unwrap()
            ),
            "ok",
            "{env:?}"
        );
    }
}
