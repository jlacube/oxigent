//! Mock Messages API server (C001-T-012, the `mock-api` fixture of `60-test-plan.md` §2).
//!
//! A local HTTP test double of `POST /v1/messages`, reached through the public base-URL option.
//! It serves one scripted [`Response`] per request: a status, headers and an SSE or JSON body,
//! with optional delays before the headers and between events, and an optional cut point that
//! drops the connection mid-stream. Every request is recorded. It runs in-process on the tokio
//! runtime, so delays use `tokio::time::sleep` and a paused clock advances them deterministically.
//! `standalone.rs` runs the same server as a process for CLI tests (C001-T-077).

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use bytes::Bytes;
use http_body_util::{BodyExt, StreamBody};
use hyper::body::{Frame, Incoming};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, StatusCode};
use hyper_util::rt::TokioIo;
use serde_json::{Value, json};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

mod bash_call;
pub use bash_call::bash_call;

/// The recorded SSE fixtures of `fixtures/sse/` (C001-IF-014 §5 event shapes).
pub mod fixtures {
    /// One text block, with a `ping`.
    pub const TEXT: &str = include_str!("../../fixtures/sse/text.sse");
    /// A text block and a `tool_use` block whose input arrives in two `input_json_delta`s.
    pub const TOOL_USE: &str = include_str!("../../fixtures/sse/tool_use.sse");
    /// A thinking block with its signature, then a text block.
    pub const THINKING: &str = include_str!("../../fixtures/sse/thinking.sse");
    /// Stop reason `refusal`.
    pub const REFUSAL: &str = include_str!("../../fixtures/sse/refusal.sse");
    /// Stop reason `max_tokens`.
    pub const MAX_TOKENS: &str = include_str!("../../fixtures/sse/max_tokens.sse");
    /// Unknown event, delta and block types (C001-REQ-0120, C001-REQ-0123).
    pub const UNKNOWN_EVENTS: &str = include_str!("../../fixtures/sse/unknown_events.sse");
    /// A stream that ends after the first text delta, without `message_stop` (C001-REQ-0125).
    pub const CUT: &str = include_str!("../../fixtures/sse/cut.sse");
    /// An SSE `error` event of type `overloaded_error` after `message_start`.
    pub const ERROR_OVERLOADED: &str = include_str!("../../fixtures/sse/error_overloaded.sse");

    /// Every fixture with its file name.
    pub const ALL: [(&str, &str); 8] = [
        ("text", TEXT),
        ("tool_use", TOOL_USE),
        ("thinking", THINKING),
        ("refusal", REFUSAL),
        ("max_tokens", MAX_TOKENS),
        ("unknown_events", UNKNOWN_EVENTS),
        ("cut", CUT),
        ("error_overloaded", ERROR_OVERLOADED),
    ];
}

/// The SSE events of a fixture text, one string per event (blank-line separated), each ending in
/// its blank line.
#[must_use]
pub fn split_events(sse: &str) -> Vec<String> {
    sse.split("\n\n")
        .filter(|e| !e.trim().is_empty())
        .map(|e| format!("{e}\n\n"))
        .collect()
}

#[derive(Debug, Clone)]
enum Body {
    Events(Vec<String>),
    Bytes(Vec<u8>),
}

/// One scripted answer.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
/// use oxigent_it::mock_api::{fixtures, Response};
///
/// let ok = Response::sse(fixtures::TEXT).event_delay(Duration::from_millis(10));
/// let busy = Response::error(529, "overloaded_error", "Overloaded").header("retry-after", "2");
/// # let _ = (ok, busy);
/// ```
#[derive(Debug, Clone)]
pub struct Response {
    status: u16,
    headers: Vec<(String, String)>,
    header_delay: Duration,
    event_delay: Duration,
    body: Body,
    cut_after: Option<usize>,
    pause_after: Option<(usize, Duration)>,
    reset: bool,
}

impl Response {
    /// No answer: the connection is closed before any response header (a reset connection).
    #[must_use]
    pub fn reset() -> Self {
        Self {
            reset: true,
            ..Self::raw(500, b"")
        }
    }

    /// HTTP 200 with `content-type: text/event-stream` and the events of `sse`.
    #[must_use]
    pub fn sse(sse: &str) -> Self {
        Self {
            status: 200,
            headers: vec![("content-type".to_owned(), "text/event-stream".to_owned())],
            header_delay: Duration::ZERO,
            event_delay: Duration::ZERO,
            body: Body::Events(split_events(sse)),
            cut_after: None,
            pause_after: None,
            reset: false,
        }
    }

    /// `status` with a JSON body.
    #[must_use]
    pub fn json(status: u16, body: &Value) -> Self {
        Self {
            status,
            headers: vec![("content-type".to_owned(), "application/json".to_owned())],
            header_delay: Duration::ZERO,
            event_delay: Duration::ZERO,
            body: Body::Bytes(body.to_string().into_bytes()),
            cut_after: None,
            pause_after: None,
            reset: false,
        }
    }

    /// `status` with the Messages API error body `{"type":"error","error":{"type","message"}}`.
    #[must_use]
    pub fn error(status: u16, error_type: &str, message: &str) -> Self {
        Self::json(
            status,
            &json!({"type": "error", "error": {"type": error_type, "message": message}}),
        )
    }

    /// `status` with a raw body and no content type.
    #[must_use]
    pub fn raw(status: u16, body: &[u8]) -> Self {
        Self {
            status,
            headers: Vec::new(),
            header_delay: Duration::ZERO,
            event_delay: Duration::ZERO,
            body: Body::Bytes(body.to_vec()),
            cut_after: None,
            pause_after: None,
            reset: false,
        }
    }

    /// Adds a response header.
    #[must_use]
    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers.push((name.to_owned(), value.to_owned()));
        self
    }

    /// Waits before sending the status and headers (slow headers, C001-IF-014 §7).
    #[must_use]
    pub fn header_delay(mut self, delay: Duration) -> Self {
        self.header_delay = delay;
        self
    }

    /// Waits before each SSE event.
    #[must_use]
    pub fn event_delay(mut self, delay: Duration) -> Self {
        self.event_delay = delay;
        self
    }

    /// Sends the first `events` events, then waits `delay` before the next one (a response that
    /// streams a little and then stalls, C001-T-030).
    #[must_use]
    pub fn pause_after(mut self, events: usize, delay: Duration) -> Self {
        self.pause_after = Some((events, delay));
        self
    }

    /// Sends the first `events` events, then drops the connection without ending the body.
    #[must_use]
    pub fn cut_after(mut self, events: usize) -> Self {
        self.cut_after = Some(events);
        self
    }
}

/// One recorded request.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordedRequest {
    /// The method.
    pub method: String,
    /// The path and query.
    pub path: String,
    /// The headers in arrival order, names in lower case. Secrets stay in test memory only.
    pub headers: Vec<(String, String)>,
    /// The body as JSON, or `Value::Null` when it is not JSON.
    pub body: Value,
}

impl RecordedRequest {
    /// The first value of header `name` (any letter case).
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        let name = name.to_ascii_lowercase();
        self.headers
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.as_str())
    }
}

#[derive(Debug, Default)]
struct State {
    script: VecDeque<Response>,
    requests: Vec<RecordedRequest>,
    /// Indexes of the requests whose response the client dropped before it ended.
    dropped: Vec<usize>,
    log: Option<std::path::PathBuf>,
    /// The answer to a Messages request after the script, when set ([`MockApi::answer_ok_after_script`]).
    after_script: Option<Response>,
}

/// An end_turn text response holding "OK", built like a scripted text response (C001-T-137).
fn ok_response() -> Response {
    let events = [
        json!({"type": "message_start", "message": {"id": "msg_ok", "type": "message",
            "role": "assistant", "model": "claude-opus-5-5", "content": [], "stop_reason": null,
            "stop_sequence": null, "usage": {"input_tokens": 10, "output_tokens": 1}}}),
        json!({"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
        json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "OK"}}),
        json!({"type": "content_block_stop", "index": 0}),
        json!({"type": "message_delta", "delta": {"stop_reason": "end_turn", "stop_sequence": null},
            "usage": {"output_tokens": 5}}),
        json!({"type": "message_stop"}),
    ];
    let sse: String = events
        .iter()
        .map(|e| {
            format!(
                "event: {}\ndata: {e}\n\n",
                e["type"].as_str().unwrap_or("x")
            )
        })
        .collect();
    Response::sse(&sse)
}

type Shared = Arc<Mutex<State>>;

fn lock(state: &Shared) -> std::sync::MutexGuard<'_, State> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The running mock server; stops when dropped.
///
/// # Examples
///
/// ```
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() {
/// use oxigent_it::mock_api::{fixtures, MockApi, Response};
///
/// let api = MockApi::start().await.expect("binds");
/// api.push(Response::sse(fixtures::TEXT));
/// assert!(api.base_url().starts_with("http://127.0.0.1:"));
/// # }
/// ```
#[derive(Debug)]
pub struct MockApi {
    address: SocketAddr,
    state: Shared,
    task: JoinHandle<()>,
}

impl MockApi {
    /// Starts the server on a free port of `127.0.0.1`.
    ///
    /// # Errors
    ///
    /// The listener cannot be bound.
    pub async fn start() -> std::io::Result<Self> {
        Self::start_logging(None).await
    }

    /// Starts the server and, when `log` is set, appends each request to that file as one JSON
    /// line (`method`, `path`, `headers`, `body`), for tests that run the server as a process.
    ///
    /// # Errors
    ///
    /// The listener cannot be bound.
    pub async fn start_logging(log: Option<std::path::PathBuf>) -> std::io::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let address = listener.local_addr()?;
        let state: Shared = Arc::new(Mutex::new(State {
            log,
            ..State::default()
        }));
        let shared = Arc::clone(&state);
        let task = tokio::spawn(async move {
            loop {
                let Ok((socket, _)) = listener.accept().await else {
                    continue;
                };
                let state = Arc::clone(&shared);
                tokio::spawn(async move {
                    let service = service_fn(move |request| handle(Arc::clone(&state), request));
                    let _ = http1::Builder::new()
                        .serve_connection(TokioIo::new(socket), service)
                        .await;
                });
            }
        });
        Ok(Self {
            address,
            state,
            task,
        })
    }

    /// The listening address.
    #[must_use]
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// The base URL for the `base_url` option or `ANTHROPIC_BASE_URL`: `http://127.0.0.1:<port>`.
    #[must_use]
    pub fn base_url(&self) -> String {
        format!("http://{}", self.address)
    }

    /// Appends a response to the script; requests take responses in order.
    pub fn push(&self, response: Response) {
        lock(&self.state).script.push_back(response);
    }

    /// Every request received so far, in order.
    #[must_use]
    pub fn requests(&self) -> Vec<RecordedRequest> {
        lock(&self.state).requests.clone()
    }

    /// Opt-in (C001-T-137, CAP-12 test setup): once the script is exhausted, each further
    /// Messages request gets an end_turn text "OK" response instead of the HTTP 500
    /// "mock api: no scripted response left".
    pub fn answer_ok_after_script(&self) {
        lock(&self.state).after_script = Some(ok_response());
    }

    /// Scripted responses not served yet.
    #[must_use]
    pub fn remaining(&self) -> usize {
        lock(&self.state).script.len()
    }

    /// The indexes (into [`MockApi::requests`]) of the requests whose response the client dropped
    /// before the response ended: during the header delay or mid-stream (C001-T-030).
    #[must_use]
    pub fn dropped(&self) -> Vec<usize> {
        lock(&self.state).dropped.clone()
    }
}

/// Records its request as dropped unless the response ended first.
struct DropWatch {
    state: Shared,
    index: usize,
    ended: bool,
}

impl Drop for DropWatch {
    fn drop(&mut self) {
        if !self.ended {
            lock(&self.state).dropped.push(self.index);
        }
    }
}

impl Drop for MockApi {
    fn drop(&mut self) {
        self.task.abort();
    }
}

type ResponseBody = http_body_util::combinators::BoxBody<Bytes, std::io::Error>;

async fn handle(
    state: Shared,
    request: Request<Incoming>,
) -> Result<hyper::Response<ResponseBody>, std::io::Error> {
    let method = request.method().to_string();
    let path = request
        .uri()
        .path_and_query()
        .map_or_else(|| "/".to_owned(), ToString::to_string);
    let headers = request
        .headers()
        .iter()
        .map(|(n, v)| {
            (
                n.as_str().to_owned(),
                String::from_utf8_lossy(v.as_bytes()).into_owned(),
            )
        })
        .collect();
    let bytes = request
        .into_body()
        .collect()
        .await
        .map(|b| b.to_bytes())
        .unwrap_or_default();
    let body = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    let (scripted, index) = {
        let mut state = lock(&state);
        let recorded = RecordedRequest {
            method: method.clone(),
            path: path.clone(),
            headers,
            body,
        };
        if let Some(log) = &state.log {
            append_log(log, &recorded);
        }
        state.requests.push(recorded);
        let index = state.requests.len() - 1;
        let scripted = if method == "POST" && path.starts_with("/v1/messages") {
            state
                .script
                .pop_front()
                .or_else(|| state.after_script.clone())
        } else {
            Some(Response::error(
                404,
                "not_found_error",
                "mock api: unknown route",
            ))
        };
        (scripted, index)
    };
    let response = scripted.unwrap_or_else(|| {
        Response::error(500, "api_error", "mock api: no scripted response left")
    });
    let watch = DropWatch {
        state: Arc::clone(&state),
        index,
        ended: false,
    };
    tokio::time::sleep(response.header_delay).await;
    if response.reset {
        // An error from the service makes hyper close the connection without a response.
        return Err(std::io::Error::new(
            std::io::ErrorKind::ConnectionReset,
            "mock api: reset",
        ));
    }
    Ok(build(response, watch))
}

/// The error that cuts a stream. The body first yields once, so hyper flushes the events already
/// written before it drops the connection.
async fn cut_error() -> Result<Frame<Bytes>, std::io::Error> {
    tokio::task::yield_now().await;
    Err(std::io::Error::new(
        std::io::ErrorKind::ConnectionAborted,
        "mock api: stream cut",
    ))
}

fn append_log(path: &std::path::Path, request: &RecordedRequest) {
    use std::io::Write as _;
    let line = json!({
        "method": request.method,
        "path": request.path,
        "headers": request.headers,
        "body": request.body,
    });
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(file, "{line}");
    }
}

fn build(response: Response, mut watch: DropWatch) -> hyper::Response<ResponseBody> {
    let mut builder = hyper::Response::builder()
        .status(StatusCode::from_u16(response.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR));
    for (name, value) in &response.headers {
        builder = builder.header(name, value);
    }
    let body: ResponseBody = match response.body {
        Body::Bytes(bytes) => {
            watch.ended = true;
            http_body_util::Full::new(Bytes::from(bytes))
                .map_err(|never| match never {})
                .boxed()
        }
        Body::Events(events) => {
            let delay = response.event_delay;
            let cut = response.cut_after;
            let pause = response.pause_after;
            let stream = futures_util::stream::unfold(
                (events.into_iter().enumerate(), cut, false, watch),
                move |(mut events, cut, done, mut watch)| async move {
                    if done {
                        return None;
                    }
                    match events.next() {
                        Some((n, _)) if cut.is_some_and(|c| n >= c) => {
                            // A cut is the server's doing, not a drop by the client.
                            watch.ended = true;
                            Some((cut_error().await, (events, cut, true, watch)))
                        }
                        Some((n, event)) => {
                            if let Some((after, stall)) = pause
                                && n == after
                            {
                                tokio::time::sleep(stall).await;
                            }
                            tokio::time::sleep(delay).await;
                            Some((
                                Ok(Frame::data(Bytes::from(event))),
                                (events, cut, false, watch),
                            ))
                        }
                        None if cut.is_some() => {
                            watch.ended = true;
                            Some((cut_error().await, (events, cut, true, watch)))
                        }
                        None => {
                            // The response ended: not a drop.
                            watch.ended = true;
                            drop(watch);
                            None
                        }
                    }
                },
            );
            BodyExt::boxed(StreamBody::new(stream))
        }
    };
    builder.body(body).unwrap_or_else(|_| {
        hyper::Response::new(
            http_body_util::Full::new(Bytes::from_static(b"mock api: invalid scripted header"))
                .map_err(|never| match never {})
                .boxed(),
        )
    })
}

#[cfg(test)]
mod tests;
