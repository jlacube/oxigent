//! The `test-connector` override slot and recording connector (C001-T-011, C001-ADR-009 point 6):
//! the module-level part of C001-TC-009 for the `net` module.

#![cfg(feature = "test-connector")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use oxigent_model::net::connector;
use oxigent_model::net::test_connector::{self, Kind, RecordingConnector};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// The slot is process-wide; tests that install a connector run one at a time.
static SLOT_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const TEST_ROOT_PEM: &str = "-----BEGIN CERTIFICATE-----
MIIBejCCASGgAwIBAgIUQxuyT1xoq6g8ZHBQz4R7b6tXQjMwCgYIKoZIzj0EAwIw
EzERMA8GA1UEAwwIdGVzdC1yb290MB4XDTI2MDEwMTAwMDAwMFoXDTM2MDEwMTAw
MDAwMFowEzERMA8GA1UEAwwIdGVzdC1yb290MFkwEwYHKoZIzj0CAQYIKoZIzj0D
AQcDQgAE2Hx0a9ZzG4S0r5pPqG0bJ8H1o7J3xN9a6m8iT0k2y1o0Gk7m2y3VZp6H
o4p7m2gq0v0b7h8a8y5x1o2W3b4c5aNTMFEwHQYDVR0OBBYEFAAAAAAAAAAAAAAA
AAAAAAAAAAAAMB8GA1UdIwQYMBaAFAAAAAAAAAAAAAAAAAAAAAAAAAAAMA8GA1Ud
EwEB/wQFMAMBAf8wCgYIKoZIzj0EAwIDRwAwRAIgAAAAAAAAAAAAAAAAAAAAAAAA
AAAAAAAAAAAAAAACIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA==
-----END CERTIFICATE-----
";

#[tokio::test]
async fn net_recording_connector_resolves_routes_records_and_refuses() {
    let _guard = SLOT_LOCK.lock().await;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let server = listener.local_addr().expect("server address");
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.expect("accept");
        socket.write_all(b"page").await.expect("write");
    });
    let test_ip: IpAddr = "192.0.2.10".parse().expect("ip");
    let mapped = SocketAddr::new(test_ip, 443);
    let recording = Arc::new(
        RecordingConnector::new()
            .host("Docs.Example.Test", &[test_ip])
            .route(mapped, server),
    );
    test_connector::install(recording.clone());
    let active = connector();

    let addresses = active
        .resolve("docs.example.test", 443)
        .await
        .expect("in the table");
    assert_eq!(addresses, vec![mapped]);
    let mut stream = active
        .connect("docs.example.test", mapped)
        .await
        .expect("routed");
    let mut page = [0u8; 4];
    stream.read_exact(&mut page).await.expect("read");
    assert_eq!(&page, b"page");

    let unknown = active.resolve("elsewhere.example", 443).await;
    assert_eq!(
        unknown.expect_err("not in table").kind(),
        std::io::ErrorKind::NotFound
    );
    let unmapped: SocketAddr = "198.51.100.7:80".parse().expect("addr");
    let refused = active.connect("x.example", unmapped).await;
    assert_eq!(
        refused.err().expect("refused").kind(),
        std::io::ErrorKind::PermissionDenied
    );
    let literal = active
        .resolve("203.0.113.5", 8080)
        .await
        .expect("IP literal");
    assert_eq!(
        literal,
        vec!["203.0.113.5:8080".parse::<SocketAddr>().expect("addr")]
    );

    let records = recording.records();
    let summary: Vec<(Kind, &str, u16, bool)> = records
        .iter()
        .map(|r| (r.kind, r.host.as_str(), r.port, r.allowed))
        .collect();
    assert_eq!(
        summary,
        [
            (Kind::Lookup, "docs.example.test", 443, true),
            (Kind::Connect, "docs.example.test", 443, true),
            (Kind::Lookup, "elsewhere.example", 443, false),
            (Kind::Connect, "x.example", 80, false),
            (Kind::Lookup, "203.0.113.5", 8080, true),
        ]
    );
    assert_eq!(records[1].addresses, vec![mapped]);
    test_connector::uninstall();
}

#[tokio::test]
async fn net_without_an_installed_connector_the_system_connector_serves() {
    let _guard = SLOT_LOCK.lock().await;
    test_connector::uninstall();
    assert!(test_connector::installed().is_none());
    let resolved = connector()
        .resolve("127.0.0.1", 9)
        .await
        .expect("system resolver");
    assert_eq!(
        resolved,
        vec!["127.0.0.1:9".parse::<SocketAddr>().expect("addr")]
    );
}

#[test]
fn net_json_table_format() {
    let connector = RecordingConnector::from_json(
        r#"{"hosts": {"a.example.test": ["192.0.2.1", "2001:db8::1"]},
            "routes": {"192.0.2.1:443": "127.0.0.1:1"}}"#,
    )
    .expect("table");
    assert!(connector.root_certificates().is_empty());
    assert!(RecordingConnector::from_json(r#"{"hosts": {}, "extra": 1}"#).is_err());
    assert!(RecordingConnector::from_json("not json").is_err());
    let bad_pem = r#"{"root_certificate_pem": "no certificate here"}"#;
    assert!(RecordingConnector::from_json(bad_pem).is_err());
}

#[test]
fn net_json_table_reads_a_pem_root_certificate() {
    let table = serde_json::json!({"root_certificate_pem": TEST_ROOT_PEM}).to_string();
    let connector = RecordingConnector::from_json(&table).expect("PEM parses");
    assert_eq!(connector.root_certificates().len(), 1);
}
