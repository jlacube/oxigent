//! C001-T-064: the WebFetch tool (C001-REQ-0601 to C001-REQ-0611, C001-REQ-0617 to
//! C001-REQ-0619; C001-IF-012 §10) at the tool level: page requests through the fetch layer with
//! the recording connector and a scripted page server, the secondary request through the mocked
//! model client, which records it. The cache runs on the paused tokio clock. The scenarios that
//! observe the query stream (C001-TS-0634's result message, C001-TS-02094, C001-TS-0661,
//! C001-TS-0664, C001-TS-0665) run through the facade in `oxigent-it/tests/web_fetch.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)] // test code (C001-T-018)

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use oxigent_core::tools::dispatch::{CallContext, CallOutput, ToolHandler};
use oxigent_model::mock::{MockModelClient, Turn};
use oxigent_model::net::test_connector::RecordingConnector;
use oxigent_model::seam::ModelFailure;
use oxigent_protocol::{SessionId, ToolErrorKind, ToolResultContent};
use oxigent_tools::web_fetch::fetch::FetchConfig;
use oxigent_tools::web_fetch::tool::WebFetchTool;
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_util::sync::CancellationToken;

/// (status, headers, body) per path.
type Routes = HashMap<String, (u16, Vec<(String, String)>, Vec<u8>)>;

struct Server {
    addr: SocketAddr,
    heads: Arc<Mutex<Vec<String>>>,
}

async fn server(routes: Routes) -> Server {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let heads: Arc<Mutex<Vec<String>>> = Arc::default();
    let seen = Arc::clone(&heads);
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
                let path = head
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or_default()
                    .to_owned();
                seen.lock().unwrap().push(head);
                let (status, headers, body) = routes.get(&path).cloned().unwrap_or((
                    200,
                    vec![("content-type".into(), "text/plain".into())],
                    b"ok".to_vec(),
                ));
                let mut out = format!(
                    "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n",
                    body.len()
                );
                for (k, v) in headers {
                    out.push_str(&format!("{k}: {v}\r\n"));
                }
                out.push_str("\r\n");
                let mut bytes = out.into_bytes();
                bytes.extend(body);
                let _ = socket.write_all(&bytes).await;
            });
        }
    });
    Server { addr, heads }
}

fn route(
    status: u16,
    content_type: Option<&str>,
    body: &[u8],
) -> (u16, Vec<(String, String)>, Vec<u8>) {
    let headers = content_type
        .map(|t| vec![("content-type".to_owned(), t.to_owned())])
        .unwrap_or_default();
    (status, headers, body.to_vec())
}

const DOCS: &str = "192.0.2.10";

struct World {
    tool: WebFetchTool,
    model: Arc<MockModelClient>,
    page: Server,
}

async fn world(routes: Routes) -> World {
    world_at(server(routes).await)
}

fn world_at(page: Server) -> World {
    let ip: IpAddr = DOCS.parse().unwrap();
    let connector = RecordingConnector::new()
        .host("docs.example.test", &[ip])
        .host("down.example.test", &["192.0.2.99".parse().unwrap()])
        .route(SocketAddr::new(ip, 80), page.addr);
    let fetch = FetchConfig::direct(
        Arc::new(connector),
        oxigent_model::tls::client_config(Vec::new()).unwrap(),
        "oxigent/9.9.9",
    );
    let model = Arc::new(MockModelClient::new());
    let tool = WebFetchTool::new(fetch, model.clone(), "claude-haiku-test");
    World { tool, model, page }
}

fn ctx() -> CallContext {
    CallContext {
        tool_use_id: "toolu_wf".into(),
        session_id: SessionId::new_random(),
        cwd: std::env::temp_dir(),
        cancel: CancellationToken::new(),
    }
}

async fn call(w: &World, url: &str, prompt: &str) -> CallOutput {
    w.tool
        .call(json!({"url": url, "prompt": prompt}), ctx())
        .await
        .unwrap()
}

fn text(out: &CallOutput) -> String {
    out.content
        .iter()
        .filter_map(|c| match c {
            ToolResultContent::Text { text } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// The user text of the secondary request number `n`.
fn secondary(w: &World, n: usize) -> String {
    let body = &w.model.requests()[n].body;
    body["messages"][0]["content"][0]["text"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn faq() -> Routes {
    HashMap::from([(
        "/faq.txt".to_owned(),
        route(200, Some("text/plain"), b"The answer is 42."),
    )])
}

#[tokio::test]
async fn web_fetch_tool_answer_a_question_and_the_model_ts_0616_ts_0617() {
    let w = world(faq()).await;
    w.model.push(Turn::text("claude-haiku-test", "42"));
    let out = call(
        &w,
        "http://docs.example.test/faq.txt",
        "What is the answer?",
    )
    .await;
    assert_eq!(text(&out), "42");
    let sent = secondary(&w, 0);
    assert!(
        sent.contains("What is the answer?") && sent.contains("The answer is 42."),
        "{sent}"
    );
    assert_eq!(w.model.requests()[0].model(), Some("claude-haiku-test"));
}

#[tokio::test]
async fn web_fetch_tool_convert_html_and_pass_markdown_ts_0618_ts_0619() {
    let html = b"<h1>Install</h1><p>Run <code>cargo add oxigent</code></p>";
    for ct in ["text/html", "text/html; charset=utf-8"] {
        let w = world(HashMap::from([(
            "/install".to_owned(),
            route(200, Some(ct), html),
        )]))
        .await;
        w.model.push(Turn::text("m", "ok"));
        call(
            &w,
            "http://docs.example.test/install",
            "How do I install it?",
        )
        .await;
        let sent = secondary(&w, 0);
        assert!(
            sent.contains("# Install")
                && sent.contains("`cargo add oxigent`")
                && !sent.contains("<h1>"),
            "{sent}"
        );
    }
    let md = b"# Title\n\n<b>kept</b>\n";
    let w = world(HashMap::from([(
        "/readme".to_owned(),
        route(200, Some("text/markdown"), md),
    )]))
    .await;
    w.model.push(Turn::text("m", "ok"));
    call(&w, "http://docs.example.test/readme", "Summarise").await;
    assert!(secondary(&w, 0).contains("# Title\n\n<b>kept</b>\n"));
}

#[tokio::test]
async fn web_fetch_tool_the_100000_character_cap_ts_0620() {
    for (length, ch, kept_z) in [
        (100_000, 'a', true),
        (100_001, 'a', false),
        (250_000, 'a', false),
        (100_000, 'é', true),
    ] {
        let mut page: String = std::iter::repeat_n(ch, length - 1).collect();
        page.push('Z');
        let w = world(HashMap::from([(
            "/big.txt".to_owned(),
            route(200, Some("text/plain; charset=utf-8"), page.as_bytes()),
        )]))
        .await;
        w.model.push(Turn::text("m", "ok"));
        call(&w, "http://docs.example.test/big.txt", "Summarise").await;
        let sent = secondary(&w, 0);
        let start = sent.find("<page>\n").unwrap() + "<page>\n".len();
        let end = sent.rfind("\n</page>").unwrap();
        let passed = &sent[start..end];
        assert_eq!(passed.chars().count(), 100_000, "{length} {ch}");
        assert_eq!(passed.contains('Z'), kept_z, "{length} {ch}");
    }
}

#[tokio::test]
async fn web_fetch_tool_accept_and_user_agent_ts_0621_ts_0622() {
    let w = world(faq()).await;
    w.model.push(Turn::text("m", "ok"));
    call(&w, "http://docs.example.test/faq.txt", "Summarise").await;
    let head = w.page.heads.lock().unwrap()[0].to_ascii_lowercase();
    let accept = head.lines().find(|l| l.starts_with("accept:")).unwrap();
    assert!(accept.find("text/markdown").unwrap() < accept.find("text/html").unwrap());
    let ua = head.lines().find(|l| l.starts_with("user-agent:")).unwrap();
    assert!(
        ua.starts_with("user-agent: oxigent/9.9.9") && !ua.contains("claude"),
        "{ua}"
    );
}

#[tokio::test]
async fn web_fetch_tool_http_errors_and_unreachable_hosts_ts_0632_ts_0633() {
    for status in [400u16, 404, 500] {
        let w = world(HashMap::from([(
            "/x".to_owned(),
            route(status, Some("text/plain"), b"no"),
        )]))
        .await;
        let out = call(&w, "http://docs.example.test/x", "Summarise").await;
        assert_eq!(out.error_kind, Some(ToolErrorKind::HttpStatus), "{status}");
        assert!(text(&out).contains(&status.to_string()));
        assert!(w.model.requests().is_empty());
    }
    let w = world(HashMap::new()).await;
    let out = call(&w, "http://down.example.test/x", "Summarise").await;
    assert_eq!(
        out.error_kind,
        Some(ToolErrorKind::NetworkFailure),
        "{}",
        text(&out)
    );
}

/// ERR-TOOL-020 (C001-T-018, Q-dod017obs-01): a URL in `<cause>` shows its user info as `***@`
/// (errors.md "URLs in texts", rule 2), for a page request and for a secondary request.
#[tokio::test]
async fn web_fetch_tool_a_url_in_the_cause_masks_its_user_info() {
    let w = world(HashMap::new()).await;
    let out = call(
        &w,
        "http://canary-user:canary-pass@down.example.test/x",
        "Summarise",
    )
    .await;
    let t = text(&out);
    assert_eq!(out.error_kind, Some(ToolErrorKind::NetworkFailure), "{t}");
    assert!(!t.contains("canary"), "{t}");

    let w = world(faq()).await;
    w.model.push(Turn::failure(ModelFailure::Connection {
        message:
            "error sending request for url (https://canary-user:canary-pass@gw.example/v1/messages)"
                .into(),
    }));
    let out = call(
        &w,
        "http://docs.example.test/faq.txt",
        "What is the answer?",
    )
    .await;
    let t = text(&out);
    assert!(out.is_error, "{t}");
    assert!(!t.contains("canary"), "{t}");
    assert!(t.contains("https://***@gw.example/v1/messages"), "{t}");
}

#[tokio::test]
async fn web_fetch_tool_a_failed_secondary_request_ts_0634() {
    let w = world(faq()).await;
    w.model.push(Turn::failure(ModelFailure::Status {
        status: 400,
        retry_after: None,
        error_type: Some("invalid_request_error".into()),
        message: "bad".into(),
    }));
    let out = call(
        &w,
        "http://docs.example.test/faq.txt",
        "What is the answer?",
    )
    .await;
    assert!(out.is_error);
    let t = text(&out);
    assert!(t.contains("secondary request") && t.contains("400"), "{t}");
}

#[tokio::test]
async fn web_fetch_tool_media_types_ts_0635_ts_0659_ts_0660() {
    for ct in [
        "application/pdf",
        "image/png",
        "application/octet-stream",
        "application/zip",
    ] {
        let w = world(HashMap::from([(
            "/file".to_owned(),
            route(200, Some(ct), b"bin"),
        )]))
        .await;
        let out = call(&w, "http://docs.example.test/file", "Summarise").await;
        assert_eq!(
            out.error_kind,
            Some(ToolErrorKind::UnsupportedMediaType),
            "{ct}"
        );
        assert!(text(&out).contains(ct) && w.model.requests().is_empty());
    }
    for ct in [
        "application/ld+json",
        "application/atom+xml",
        "application/vnd.api+JSON",
    ] {
        let w = world(HashMap::from([(
            "/file".to_owned(),
            route(200, Some(ct), b"payload-2"),
        )]))
        .await;
        w.model.push(Turn::text("m", "ok"));
        call(&w, "http://docs.example.test/file", "Summarise").await;
        assert!(secondary(&w, 0).contains("payload-2"), "{ct}");
    }
    let w = world(HashMap::from([(
        "/raw".to_owned(),
        route(200, None, "plain body ü".as_bytes()),
    )]))
    .await;
    w.model.push(Turn::text("m", "ok"));
    call(&w, "http://docs.example.test/raw", "Summarise").await;
    assert!(secondary(&w, 0).contains("plain body ü"));
    for body in [b"A\xC3(".to_vec(), b"abc\0".to_vec()] {
        let w = world(HashMap::from([(
            "/raw".to_owned(),
            route(200, None, &body),
        )]))
        .await;
        let out = call(&w, "http://docs.example.test/raw", "Summarise").await;
        assert_eq!(out.error_kind, Some(ToolErrorKind::UnsupportedMediaType));
        assert_eq!(
            text(&out),
            "No content type given and the content is not UTF-8 text."
        );
    }
}

#[tokio::test]
async fn web_fetch_tool_the_15_minute_cache_ts_0638_ts_0639() {
    let w = world(faq()).await;
    for _ in 0..3 {
        w.model.push(Turn::text("m", "ok"));
    }
    call(&w, "http://docs.example.test/faq.txt", "First?").await;
    // The clock is paused only to jump it; the page requests run on real time.
    tokio::time::pause();
    tokio::time::advance(Duration::from_secs(60)).await;
    call(&w, "http://docs.example.test/faq.txt", "Again?").await;
    assert_eq!(
        w.page.heads.lock().unwrap().len(),
        1,
        "reused after 1 minute"
    );
    assert!(secondary(&w, 1).contains("The answer is 42."));
    tokio::time::advance(Duration::from_secs(15 * 60)).await;
    tokio::time::resume();
    call(&w, "http://docs.example.test/faq.txt", "Again?").await;
    assert_eq!(
        w.page.heads.lock().unwrap().len(),
        2,
        "retrieved again after 15 minutes"
    );
}

#[tokio::test]
async fn web_fetch_tool_redirect_failures_ts_0657_ts_0658() {
    let mut routes: Routes = (0..11)
        .map(|i| {
            (
                format!("/r{i}"),
                (
                    301,
                    vec![("location".to_owned(), format!("/r{}", i + 1))],
                    Vec::new(),
                ),
            )
        })
        .collect();
    routes.insert(
        "/loop".to_owned(),
        (
            302,
            vec![("location".to_owned(), "/loop".to_owned())],
            Vec::new(),
        ),
    );
    let w = world(routes).await;
    let out = call(&w, "http://docs.example.test/r0", "Summarise").await;
    let t = text(&out);
    assert!(
        out.is_error && t.contains("redirects") && t.contains("301"),
        "{t}"
    );
    assert_eq!(w.page.heads.lock().unwrap().len(), 11);
    let out = call(&w, "http://docs.example.test/loop", "Summarise").await;
    assert!(out.is_error && text(&out).contains("redirects"));
    assert_eq!(
        w.page
            .heads
            .lock()
            .unwrap()
            .iter()
            .filter(|h| h.contains("/loop"))
            .count(),
        11
    );
    assert!(w.model.requests().is_empty());
}

// ---- C001-T-123: the body cap, the content coding and the character decoding ----------------

/// How the framed server sends its body.
#[derive(Clone)]
enum Framing {
    /// With `Content-Length`.
    Length(Vec<u8>),
    /// Chunked transfer coding in chunks of this size.
    Chunked(Vec<u8>, usize),
    /// Without `Content-Length`, ended by closing the connection.
    Close(Vec<u8>),
    /// The head with this `Content-Length`, then nothing until the client closes.
    HoldBack(u64),
    /// Up to 1 GiB of "a", chunked or close-delimited, counting the bytes written.
    Endless { chunked: bool },
}

#[derive(Default)]
struct Stats {
    written: std::sync::atomic::AtomicUsize,
    closed_by_client: std::sync::atomic::AtomicBool,
}

/// A server answering every request with `status`, `headers` and the body framed as `framing`.
async fn framed(status: u16, headers: &[(&str, &str)], framing: Framing) -> (Server, Arc<Stats>) {
    use std::sync::atomic::Ordering;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let heads: Arc<Mutex<Vec<String>>> = Arc::default();
    let stats: Arc<Stats> = Arc::default();
    let (seen, st) = (Arc::clone(&heads), Arc::clone(&stats));
    let headers: Vec<(String, String)> = headers
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let (seen, st, headers, framing) = (
                Arc::clone(&seen),
                Arc::clone(&st),
                headers.clone(),
                framing.clone(),
            );
            tokio::spawn(async move {
                let mut buf = Vec::new();
                let mut chunk = [0u8; 1024];
                while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
                    match socket.read(&mut chunk).await {
                        Ok(0) | Err(_) => return,
                        Ok(n) => buf.extend_from_slice(&chunk[..n]),
                    }
                }
                seen.lock()
                    .unwrap()
                    .push(String::from_utf8_lossy(&buf).into_owned());
                let mut head = format!("HTTP/1.1 {status} X\r\n");
                for (k, v) in &headers {
                    head.push_str(&format!("{k}: {v}\r\n"));
                }
                match &framing {
                    Framing::Length(b) => {
                        head.push_str(&format!("Content-Length: {}\r\n", b.len()))
                    }
                    Framing::HoldBack(n) => head.push_str(&format!("Content-Length: {n}\r\n")),
                    Framing::Chunked(..) | Framing::Endless { chunked: true } => {
                        head.push_str("Transfer-Encoding: chunked\r\n");
                    }
                    _ => {}
                }
                head.push_str("Connection: close\r\n\r\n");
                if socket.write_all(head.as_bytes()).await.is_err() {
                    return;
                }
                match framing {
                    Framing::Length(b) | Framing::Close(b) => {
                        let _ = send(&mut socket, &st, b).await;
                    }
                    Framing::Chunked(b, size) => {
                        for part in b.chunks(size) {
                            let mut data = format!("{:x}\r\n", part.len()).into_bytes();
                            data.extend_from_slice(part);
                            data.extend_from_slice(b"\r\n");
                            if !send(&mut socket, &st, data).await {
                                return;
                            }
                        }
                        let _ = socket.write_all(b"0\r\n\r\n").await;
                    }
                    Framing::HoldBack(_) => {
                        let mut sink = [0u8; 64];
                        loop {
                            match socket.read(&mut sink).await {
                                Ok(0) | Err(_) => break,
                                Ok(_) => {}
                            }
                        }
                        st.closed_by_client.store(true, Ordering::SeqCst);
                        return;
                    }
                    Framing::Endless { chunked } => {
                        let part = vec![b'a'; 65_536];
                        for _ in 0..(1_073_741_824 / 65_536) {
                            let data = if chunked {
                                let mut d = format!("{:x}\r\n", part.len()).into_bytes();
                                d.extend_from_slice(&part);
                                d.extend_from_slice(b"\r\n");
                                d
                            } else {
                                part.clone()
                            };
                            if !send(&mut socket, &st, data).await {
                                st.closed_by_client.store(true, Ordering::SeqCst);
                                return;
                            }
                        }
                    }
                }
                let _ = socket.shutdown().await;
            });
        }
    });
    (Server { addr, heads }, stats)
}

/// Writes `data`, counting it when the write succeeds.
async fn send(socket: &mut tokio::net::TcpStream, st: &Stats, data: Vec<u8>) -> bool {
    let ok = socket.write_all(&data).await.is_ok();
    if ok {
        st.written
            .fetch_add(data.len(), std::sync::atomic::Ordering::SeqCst);
    }
    ok
}

const CAP: usize = 10_485_760;
const TOO_LARGE: &str = "Fetch failed: the page body exceeds the 10 MiB limit (10485760 bytes).";

/// The page text passed to the secondary request number `n`.
fn passed(w: &World, n: usize) -> String {
    let sent = secondary(w, n);
    let start = sent.find("<page>\n").unwrap() + "<page>\n".len();
    let end = sent.rfind("\n</page>").unwrap();
    sent[start..end].to_owned()
}

/// Calls WebFetch within 20 s: a result that waited for a held-back body would not come.
async fn call_soon(w: &World, url: &str) -> CallOutput {
    tokio::time::timeout(Duration::from_secs(20), call(w, url, "Summarise"))
        .await
        .expect("the result comes while the body is held back")
}

#[tokio::test]
async fn web_fetch_tool_accept_text_media_types_ts_0636() {
    for ct in [
        "text/plain",
        "text/csv",
        "application/json",
        "application/json; charset=utf-8",
        "application/xml",
        "application/xhtml+xml",
        "TEXT/HTML; Charset=UTF-8",
        "text/plain; charset=windows-1252",
        "text/html; charset=Shift_JIS",
        "application/json; charset=ISO-8859-1",
        "text/plain; charset=x-unknown-label",
    ] {
        let (page, _) = framed(
            200,
            &[("Content-Type", ct)],
            Framing::Length(b"payload-1".to_vec()),
        )
        .await;
        let w = world_at(page);
        w.model.push(Turn::text("m", "ok"));
        let out = call(&w, "http://docs.example.test/file", "Summarise").await;
        assert!(!out.is_error, "{ct}: {}", text(&out));
        assert!(secondary(&w, 0).contains("payload-1"), "{ct}");
    }
}

#[tokio::test]
async fn web_fetch_tool_the_body_cap_and_its_framings_ts_0672() {
    for size in [CAP, CAP + 1] {
        let body = vec![b'a'; size];
        for framing in [
            Framing::Length(body.clone()),
            Framing::Chunked(body.clone(), 65_536),
            Framing::Close(body.clone()),
        ] {
            let label = match &framing {
                Framing::Length(_) => "length",
                Framing::Chunked(..) => "chunked",
                _ => "close",
            };
            let (page, _) = framed(200, &[("Content-Type", "text/plain")], framing).await;
            let w = world_at(page);
            w.model.push(Turn::text("m", "ok"));
            let out = call_soon(&w, "http://docs.example.test/big.txt").await;
            if size == CAP {
                assert!(!out.is_error, "{size} {label}: {}", text(&out));
                assert_eq!(passed(&w, 0).chars().count(), 100_000, "{size} {label}");
            } else {
                assert_eq!(
                    out.error_kind,
                    Some(ToolErrorKind::TooLarge),
                    "{size} {label}"
                );
                assert_eq!(text(&out), TOO_LARGE);
                assert!(w.model.requests().is_empty(), "{size} {label}");
            }
        }
    }
}

#[tokio::test]
async fn web_fetch_tool_a_content_length_above_the_cap_ts_0674() {
    use std::sync::atomic::Ordering;
    for length in [10_485_761u64, 20_971_520] {
        let (page, stats) = framed(
            200,
            &[("Content-Type", "text/html")],
            Framing::HoldBack(length),
        )
        .await;
        let w = world_at(page);
        let out = call_soon(&w, "http://docs.example.test/huge").await;
        assert_eq!(out.error_kind, Some(ToolErrorKind::TooLarge), "{length}");
        assert_eq!(text(&out), TOO_LARGE);
        for _ in 0..100 {
            if stats.closed_by_client.load(Ordering::SeqCst) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert!(
            stats.closed_by_client.load(Ordering::SeqCst),
            "{length}: closed by the client"
        );
        assert_eq!(stats.written.load(Ordering::SeqCst), 0);
        assert!(w.model.requests().is_empty());
        // Nothing was cached: a second call requests the page again.
        let _ = call_soon(&w, "http://docs.example.test/huge").await;
        assert_eq!(w.page.heads.lock().unwrap().len(), 2, "{length}");
    }
}

#[tokio::test]
async fn web_fetch_tool_the_header_check_order_ts_0675() {
    for (status, ct, coding, kind, named) in [
        (404, "text/html", None, ToolErrorKind::HttpStatus, "404"),
        (
            404,
            "text/html",
            Some("gzip"),
            ToolErrorKind::HttpStatus,
            "404",
        ),
        (
            200,
            "image/png",
            None,
            ToolErrorKind::UnsupportedMediaType,
            "image/png",
        ),
        (
            200,
            "text/html",
            Some("gzip"),
            ToolErrorKind::UnsupportedMediaType,
            "gzip",
        ),
    ] {
        let mut headers = vec![("Content-Type", ct)];
        if let Some(c) = coding {
            headers.push(("Content-Encoding", c));
        }
        let (page, _) = framed(status, &headers, Framing::HoldBack(20_971_520)).await;
        let w = world_at(page);
        let out = call_soon(&w, "http://docs.example.test/huge").await;
        assert_eq!(out.error_kind, Some(kind), "{status} {ct} {coding:?}");
        assert!(text(&out).contains(named), "{}", text(&out));
        assert!(w.model.requests().is_empty());
    }
}

#[tokio::test]
async fn web_fetch_tool_an_endless_body_stops_at_the_cap_ts_0676() {
    use std::sync::atomic::Ordering;
    for chunked in [true, false] {
        let (page, stats) = framed(
            200,
            &[("Content-Type", "text/plain")],
            Framing::Endless { chunked },
        )
        .await;
        let w = world_at(page);
        let out = tokio::time::timeout(
            Duration::from_secs(60),
            call(&w, "http://docs.example.test/endless", "Summarise"),
        )
        .await
        .unwrap();
        assert_eq!(
            out.error_kind,
            Some(ToolErrorKind::TooLarge),
            "chunked {chunked}"
        );
        assert_eq!(text(&out), TOO_LARGE);
        for _ in 0..250 {
            if stats.closed_by_client.load(Ordering::SeqCst) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert!(
            stats.closed_by_client.load(Ordering::SeqCst),
            "chunked {chunked}"
        );
        let written = stats.written.load(Ordering::SeqCst);
        assert!(
            written < 16_777_216,
            "chunked {chunked}: {written} bytes written"
        );
        assert!(w.model.requests().is_empty());
    }
}

/// The page text passed for a body of `bytes` served as `ct`.
async fn decoded(ct: Option<&str>, bytes: &[u8]) -> (CallOutput, String) {
    let headers: Vec<(&str, &str)> = ct.map(|c| vec![("Content-Type", c)]).unwrap_or_default();
    let (page, _) = framed(200, &headers, Framing::Length(bytes.to_vec())).await;
    let w = world_at(page);
    w.model.push(Turn::text("m", "ok"));
    let out = call(&w, "http://docs.example.test/enc", "Summarise").await;
    let sent = if w.model.requests().is_empty() {
        String::new()
    } else {
        passed(&w, 0)
    };
    (out, sent)
}

#[tokio::test]
async fn web_fetch_tool_declared_charsets_ts_0677() {
    for (ct, bytes, want) in [
        (
            "text/plain; charset=windows-1252",
            &b"\x63\x61\x66\xE9\x20\x80"[..],
            "café €",
        ),
        (
            "text/plain; charset=ISO-8859-1",
            b"\x63\x61\x66\xE9\x20\x80",
            "café €",
        ),
        ("text/plain; charset=Latin1", b"\x63\x61\x66\xE9", "café"),
        ("text/plain; charset=Shift_JIS", b"\x93\xFA\x96\x7B", "日本"),
        ("text/plain; charset=EUC-KR", b"\xC7\xD1\xB1\xB9", "한국"),
        ("text/plain; charset=utf-8", b"\x63\x61\x66\xC3\xA9", "café"),
        ("text/html; charset=windows-1252", b"<p>caf\xE9</p>", "café"),
    ] {
        let (out, sent) = decoded(Some(ct), bytes).await;
        assert!(!out.is_error, "{ct}: {}", text(&out));
        assert!(sent.contains(want), "{ct}: {sent:?}");
    }
}

#[tokio::test]
async fn web_fetch_tool_utf8_by_default_ts_0678() {
    for (ct, bytes, want, not) in [
        ("text/plain", &b"caf\xC3\xA9"[..], "café", None),
        ("text/plain", b"caf\xE9", "caf\u{FFFD}", Some("café")),
        (
            "text/plain; charset=x-klingon",
            b"caf\xC3\xA9",
            "café",
            None,
        ),
        (
            "text/plain; charset=iso-2022-kr",
            b"caf\xC3\xA9",
            "café",
            None,
        ),
        (
            "text/plain; charset=hz-gb-2312",
            b"caf\xC3\xA9",
            "café",
            Some("\u{FFFD}"),
        ),
    ] {
        let (out, sent) = decoded(Some(ct), bytes).await;
        assert!(!out.is_error, "{ct}");
        assert!(sent.contains(want), "{ct}: {sent:?}");
        if let Some(n) = not {
            assert!(!sent.contains(n), "{ct}: {sent:?}");
        }
    }
}

#[tokio::test]
async fn web_fetch_tool_a_byte_order_mark_wins_ts_0679() {
    for (ct, bytes, want, not) in [
        (
            "text/plain; charset=windows-1252",
            &b"\xEF\xBB\xBFcaf\xC3\xA9"[..],
            "café",
            vec!["ï»¿", "Ã©"],
        ),
        (
            "text/plain; charset=utf-8",
            b"\xFF\xFEh\x00i\x00",
            "hi",
            vec!["\u{FFFD}"],
        ),
        (
            "text/plain; charset=Shift_JIS",
            b"\xFE\xFF\x00h\x00i",
            "hi",
            vec!["\u{FFFD}"],
        ),
        ("text/plain", b"\xEF\xBB\xBFhi", "hi", vec!["\u{FFFD}"]),
    ] {
        let (_, sent) = decoded(Some(ct), bytes).await;
        assert!(
            sent.contains(want) && !sent.contains('\u{FEFF}'),
            "{ct}: {sent:?}"
        );
        for n in not {
            assert!(!sent.contains(n), "{ct}: {sent:?}");
        }
    }
}

#[tokio::test]
async fn web_fetch_tool_html_declarations_are_not_read_ts_0680() {
    let (_, sent) = decoded(
        Some("text/html"),
        b"<meta charset=\"windows-1252\"><p>caf\xE9</p>",
    )
    .await;
    assert!(
        sent.contains("caf\u{FFFD}") && !sent.contains("café"),
        "{sent:?}"
    );
    let (_, sent) = decoded(
        Some("text/html"),
        b"<meta http-equiv=\"Content-Type\" content=\"text/html; charset=Shift_JIS\"><p>\x93\xFA</p>",
    )
    .await;
    assert!(
        sent.contains("\u{FFFD}\u{FFFD}") && !sent.contains('日'),
        "{sent:?}"
    );
    let (_, sent) = decoded(
        Some("text/html; charset=windows-1252"),
        b"<meta charset=\"utf-8\"><p>caf\xE9</p>",
    )
    .await;
    assert!(sent.contains("café"), "{sent:?}");
}

#[tokio::test]
async fn web_fetch_tool_invalid_bytes_become_replacement_characters_ts_0681() {
    for (ct, bytes, want) in [
        (
            "text/plain; charset=utf-8",
            &b"a\xFF\xFEb"[..],
            "a\u{FFFD}\u{FFFD}b",
        ),
        ("text/plain; charset=utf-8", b"a\xC3(", "a\u{FFFD}("),
        ("text/plain", b"a\xE2\x82", "a\u{FFFD}"),
        ("text/plain; charset=Shift_JIS", b"a\x93", "a\u{FFFD}"),
    ] {
        let (out, sent) = decoded(Some(ct), bytes).await;
        assert!(!out.is_error, "{ct}");
        assert_eq!(sent, want, "{ct}");
    }
}

#[tokio::test]
async fn web_fetch_tool_coded_bodies_are_refused_ts_0684() {
    for coding in ["gzip", "br", "deflate", "GZIP", "gzip, br"] {
        let body = vec![0u8; 2048];
        let (page, _) = framed(
            200,
            &[("Content-Type", "text/html"), ("Content-Encoding", coding)],
            Framing::HoldBack(body.len() as u64),
        )
        .await;
        let w = world_at(page);
        let out = call_soon(&w, "http://docs.example.test/packed").await;
        assert_eq!(
            out.error_kind,
            Some(ToolErrorKind::UnsupportedMediaType),
            "{coding}"
        );
        assert_eq!(
            text(&out),
            format!("Content coding {coding} is not supported.")
        );
        assert!(w.model.requests().is_empty());
    }
}

#[tokio::test]
async fn web_fetch_tool_identity_and_empty_codings_ts_0685() {
    for coding in [Some("identity"), Some(" Identity "), Some(""), None] {
        let mut headers = vec![("Content-Type", "text/plain")];
        if let Some(c) = coding {
            headers.push(("Content-Encoding", c));
        }
        let (page, _) = framed(200, &headers, Framing::Length(b"payload-3".to_vec())).await;
        let w = world_at(page);
        w.model.push(Turn::text("m", "ok"));
        let out = call(&w, "http://docs.example.test/plain", "Summarise").await;
        assert!(!out.is_error, "{coding:?}: {}", text(&out));
        assert!(secondary(&w, 0).contains("payload-3"), "{coding:?}");
    }
}

#[tokio::test]
async fn web_fetch_tool_no_accept_encoding_on_a_direct_request_ts_0686() {
    let w = world(faq()).await;
    w.model.push(Turn::text("m", "ok"));
    call(&w, "http://docs.example.test/faq.txt", "Summarise").await;
    let head = w.page.heads.lock().unwrap()[0].to_ascii_lowercase();
    assert!(head.starts_with("get /faq.txt "), "{head}");
    assert!(!head.contains("accept-encoding"), "{head}");
}

// ---- C001-T-131: ratified rules (Q-ratifycode-01) -------------------------------------------

#[tokio::test]
async fn web_fetch_tool_media_type_text_wins_over_content_coding_ts_0687() {
    let (page, stats) = framed(
        200,
        &[("Content-Type", "image/png"), ("Content-Encoding", "gzip")],
        Framing::HoldBack(2048),
    )
    .await;
    let w = world_at(page);
    let out = call_soon(&w, "http://docs.example.test/logo").await;
    assert_eq!(out.error_kind, Some(ToolErrorKind::UnsupportedMediaType));
    assert_eq!(text(&out), "Content type image/png is not supported.");
    assert!(!text(&out).contains("Content coding"));
    assert!(w.model.requests().is_empty(), "no secondary request");
    assert_eq!(
        stats.written.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "no body byte was sent before the refusal"
    );
}

#[tokio::test]
async fn web_fetch_tool_secondary_failures_are_network_failures_ts_0688() {
    let rows = [
        (
            ModelFailure::Status {
                status: 400,
                retry_after: None,
                error_type: Some("invalid_request_error".into()),
                message: "bad request".into(),
            },
            "The secondary request for the page failed (HTTP 400):",
        ),
        (
            ModelFailure::Status {
                status: 500,
                retry_after: None,
                error_type: Some("api_error".into()),
                message: "internal".into(),
            },
            "The secondary request for the page failed (HTTP 500):",
        ),
        (
            ModelFailure::Connection {
                message: "connection reset by peer".into(),
            },
            "The secondary request for the page failed:",
        ),
    ];
    for (failure, prefix) in rows {
        let w = world(faq()).await;
        w.model.push(Turn::failure(failure));
        let out = call(
            &w,
            "http://docs.example.test/faq.txt",
            "What is the answer?",
        )
        .await;
        assert!(out.is_error, "{prefix}");
        assert_eq!(
            out.error_kind,
            Some(ToolErrorKind::NetworkFailure),
            "{prefix}"
        );
        assert_ne!(out.error_kind, Some(ToolErrorKind::HttpStatus));
        assert!(text(&out).starts_with(prefix), "{}", text(&out));
    }
}
