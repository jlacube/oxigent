//! C001-T-062: WebFetch's URL and host checks and its direct request path (C001-REQ-0612,
//! C001-REQ-0613, C001-REQ-0628; C001-IF-012 §10) at the fetch layer, with the recording
//! connector of C001-T-011 (fixed name table, test addresses routed to a local page server,
//! every lookup and connection recorded) and a local page server. The fetch layer connects
//! directly whatever proxy variables are set (C001-TS-0662); the secondary request of C001-TS-0663
//! runs with the WebFetch tool (C001-T-064).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::io;
use std::net::{IpAddr, SocketAddr};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use oxigent_model::net::seam::{BoxStream, Connector};
use oxigent_model::net::test_connector::{Kind, RecordingConnector};
use oxigent_model::seam::BoxFuture;
use oxigent_tools::web_fetch::direct::{FetchError, get};
use oxigent_tools::web_fetch::host::check;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// A local page server answering every request with "ok"; records request lines.
struct PageServer {
    addr: SocketAddr,
    requests: Arc<Mutex<Vec<String>>>,
}

async fn page_server() -> PageServer {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let requests: Arc<Mutex<Vec<String>>> = Arc::default();
    let seen = Arc::clone(&requests);
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let seen = Arc::clone(&seen);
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
                let text = String::from_utf8_lossy(&buf).into_owned();
                seen.lock().unwrap().push(text);
                let _ = socket
                    .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok")
                    .await;
            });
        }
    });
    PageServer { addr, requests }
}

fn tls() -> Arc<rustls::ClientConfig> {
    oxigent_model::tls::client_config(Vec::new()).unwrap()
}

fn connects(c: &RecordingConnector) -> usize {
    c.records()
        .iter()
        .filter(|r| r.kind == Kind::Connect)
        .count()
}

async fn fetch(url: &str, c: &dyn Connector) -> Result<String, FetchError> {
    let checked = check(url).map_err(FetchError::Rejected)?;
    let page = get(&checked, c, tls(), "oxigent/test").await?;
    Ok(String::from_utf8_lossy(&page.body).into_owned())
}

fn rejected(r: &Result<String, FetchError>) -> bool {
    matches!(r, Err(FetchError::Rejected(_)))
}

const TEST_ADDR: &str = "192.0.2.10";

#[tokio::test]
async fn web_fetch_net_local_and_loopback_forms_are_refused_ts_0623_ts_0624() {
    let c = RecordingConnector::new();
    for url in [
        "http://localhost:8080/",
        "http://LOCALHOST:8080/",
        "http://localhost.:8080/",
        "http://127.0.0.1:8080/",
        "http://127.1.2.3:8080/",
        "http://[::1]:8080/",
        "http://intranet:8080/",
        "http://2130706433:8080/",
        "http://0x7f.1:8080/",
        "http://0177.0.0.1:8080/",
        "http://[::ffff:127.0.0.1]:8080/",
        "http://[::ffff:7f00:1]:8080/",
    ] {
        assert!(rejected(&fetch(url, &c).await), "{url}");
    }
    assert!(c.records().is_empty(), "no lookup and no connection");
}

#[tokio::test]
async fn web_fetch_net_hosts_that_pass_reach_the_page_server_ts_0625_ts_0627() {
    let server = page_server().await;
    let ip: IpAddr = TEST_ADDR.parse().unwrap();
    let c = RecordingConnector::new()
        .host("localhost.example.test", &[ip])
        .host("docs.example.test", &[ip])
        .route(SocketAddr::new(ip, 80), server.addr);
    assert_eq!(
        fetch("http://localhost.example.test/page", &c)
            .await
            .unwrap(),
        "ok"
    );
    assert_eq!(
        fetch("HTTP://docs.example.test/page", &c).await.unwrap(),
        "ok"
    );
    let seen = server.requests.lock().unwrap().clone();
    assert_eq!(seen.len(), 2);
    assert!(seen[0].starts_with("GET /page HTTP/1.1\r\n"), "{}", seen[0]);
    let lower = seen[1].to_ascii_lowercase();
    assert!(
        lower.contains("accept: text/markdown, text/html;q=0.9, */*;q=0.1"),
        "{lower}"
    );
    assert!(
        lower.contains("user-agent: oxigent/test") && !lower.contains("accept-encoding"),
        "{lower}"
    );
}

#[tokio::test]
async fn web_fetch_net_other_schemes_and_relative_urls_ts_0626() {
    let c = RecordingConnector::new();
    for url in [
        "file:///etc/passwd",
        "ftp://docs.example.test/a",
        "data:text/plain,hi",
        "javascript:alert(1)",
        "/docs/page",
        "docs.example.test/page",
    ] {
        assert!(rejected(&fetch(url, &c).await), "{url}");
    }
    assert!(c.records().is_empty());
}

#[tokio::test]
async fn web_fetch_net_unspecified_and_resolved_local_addresses_ts_0652_ts_0653() {
    let server = page_server().await;
    let test: IpAddr = TEST_ADDR.parse().unwrap();
    let c = RecordingConnector::new()
        .host("zero.example.test", &["0.0.0.0".parse().unwrap()])
        .host("loop.example.test", &["127.0.0.1".parse().unwrap()])
        .host("loop6.example.test", &["::1".parse().unwrap()])
        .host("mixed.example.test", &[test, "127.0.0.1".parse().unwrap()])
        .route(SocketAddr::new(test, 8080), server.addr);
    for url in [
        "http://0.0.0.0:8080/",
        "http://0:8080/",
        "http://[::]:8080/",
        "http://zero.example.test:8080/",
        "http://loop.example.test:8080/",
        "http://loop6.example.test:8080/",
        "http://mixed.example.test:8080/",
    ] {
        assert!(rejected(&fetch(url, &c).await), "{url}");
    }
    assert_eq!(connects(&c), 0);
    assert!(server.requests.lock().unwrap().is_empty());
}

/// Resolves to the test address on the first lookup and to 127.0.0.1 after (DNS rebinding).
struct Rebinding {
    inner: RecordingConnector,
    lookups: AtomicUsize,
}

impl Connector for Rebinding {
    fn resolve<'a>(
        &'a self,
        host: &'a str,
        port: u16,
    ) -> BoxFuture<'a, io::Result<Vec<SocketAddr>>> {
        Box::pin(async move {
            let n = self.lookups.fetch_add(1, Ordering::SeqCst);
            let ip: IpAddr = if n == 0 {
                TEST_ADDR.parse().unwrap()
            } else {
                "127.0.0.1".parse().unwrap()
            };
            let _ = host;
            Ok(vec![SocketAddr::new(ip, port)])
        })
    }

    fn connect<'a>(
        &'a self,
        host: &'a str,
        address: SocketAddr,
    ) -> BoxFuture<'a, io::Result<BoxStream>> {
        self.inner.connect(host, address)
    }
}

#[tokio::test]
async fn web_fetch_net_the_request_connects_only_to_the_checked_address_ts_0654() {
    let server = page_server().await;
    let test: IpAddr = TEST_ADDR.parse().unwrap();
    let c = Rebinding {
        inner: RecordingConnector::new().route(SocketAddr::new(test, 8080), server.addr),
        lookups: AtomicUsize::new(0),
    };
    assert_eq!(
        fetch("http://rebind.example.test:8080/page", &c)
            .await
            .unwrap(),
        "ok"
    );
    assert_eq!(c.lookups.load(Ordering::SeqCst), 1, "one lookup");
    let connected: Vec<_> = c
        .inner
        .records()
        .into_iter()
        .filter(|r| r.kind == Kind::Connect)
        .collect();
    assert_eq!(connected.len(), 1);
    assert_eq!(connected[0].addresses, vec![SocketAddr::new(test, 8080)]);
}

#[tokio::test]
async fn web_fetch_net_a_proxy_variable_does_not_switch_off_the_check_ts_0662() {
    // The fetch layer of a direct request reads no proxy variable: whatever HTTP_PROXY holds, the
    // resolved address is checked and nothing is connected.
    let c = RecordingConnector::new().host("loop.example.test", &["127.0.0.1".parse().unwrap()]);
    assert!(rejected(&fetch("http://loop.example.test:8080/", &c).await));
    assert_eq!(connects(&c), 0);
}

#[tokio::test]
async fn web_fetch_net_link_local_and_metadata_addresses_ts_0668_ts_0670_ts_0671() {
    let c = RecordingConnector::new()
        .host("meta.example.test", &["169.254.169.254".parse().unwrap()])
        .host("ll6.example.test", &["fe80::1".parse().unwrap()])
        .host("aws.example.test", &["fd00:ec2::254".parse().unwrap()])
        .host("ali.example.test", &["100.100.100.200".parse().unwrap()]);
    for url in [
        "http://169.254.169.254/latest/meta-data/",
        "http://2852039166/latest/meta-data/",
        "http://0xa9fea9fe/latest/meta-data/",
        "http://0251.0376.0251.0376/latest/meta-data/",
        "http://[::ffff:169.254.169.254]/latest/meta-data/",
        "http://[::ffff:a9fe:a9fe]/latest/meta-data/",
        "http://[fe80::1]/",
        "http://meta.example.test/latest/meta-data/",
        "http://ll6.example.test/",
        "http://[fd00:ec2::254]/latest/meta-data/iam/security-credentials/",
        "http://[FD00:EC2::254]/latest/meta-data/",
        "http://[fd00:ec2:0:0:0:0:0:254]/latest/meta-data/",
        "http://[fd00:0ec2:0000::0254]/latest/meta-data/",
        "http://100.100.100.200/latest/meta-data/",
        "http://1684301000/latest/meta-data/",
        "http://0x646464c8/latest/meta-data/",
        "http://0144.0144.0144.0310/latest/meta-data/",
        "http://[::ffff:100.100.100.200]/latest/meta-data/",
        "http://[::ffff:6464:64c8]/latest/meta-data/",
        "http://aws.example.test/latest/meta-data/",
        "http://ali.example.test/latest/meta-data/",
    ] {
        assert!(rejected(&fetch(url, &c).await), "{url}");
    }
    assert_eq!(connects(&c), 0);
}

#[tokio::test]
async fn web_fetch_net_private_and_neighbouring_addresses_stay_reachable_ts_0669() {
    let server = page_server().await;
    let mut c =
        RecordingConnector::new().host("intranet.example.test", &["10.0.0.5".parse().unwrap()]);
    let rows = [
        ("intranet.example.test", "10.0.0.5"),
        ("192.168.1.20", "192.168.1.20"),
        ("[fd00::5]", "fd00::5"),
        ("[fd00:ec2::253]", "fd00:ec2::253"),
        ("100.100.100.201", "100.100.100.201"),
        ("100.64.0.1", "100.64.0.1"),
        ("169.255.0.1", "169.255.0.1"),
        ("169.253.255.254", "169.253.255.254"),
    ];
    for (_, address) in rows {
        c = c.route(SocketAddr::new(address.parse().unwrap(), 80), server.addr);
    }
    for (host, _) in rows {
        let out = fetch(&format!("http://{host}/page"), &c).await;
        assert_eq!(out.as_deref().ok(), Some("ok"), "{host}: {out:?}");
    }
    assert_eq!(server.requests.lock().unwrap().len(), rows.len());
}
