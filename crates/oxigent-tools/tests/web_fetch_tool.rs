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
    let page = server(routes).await;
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
        assert!(text(&out).contains("no media type"), "{}", text(&out));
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
