//! Refusing, recording proxy of the `net` fixture (C001-T-011, `60-test-plan.md` §2).
//!
//! Listens on `127.0.0.1` on a free port, records the request line of every request it receives
//! (`CONNECT host:port` or an absolute-form `GET http://…`) and answers each one with
//! `403 Forbidden`, so nothing passes through it. Used by C001-TC-009 (self-test and the
//! C001-T-115 extension), C001-TC-062, C001-TC-063, C001-TC-108 and C001-TC-094.
//!
//! The forwarding mode (C001-T-047) records the same way and then passes each request on: an
//! absolute-form request is sent to its target in origin form with `Connection: close`, and a
//! `CONNECT` becomes a tunnel. Every request therefore opens its own connection and is recorded.

use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::Duration;

/// One request the proxy received.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProxyRequest {
    /// The request method, such as `CONNECT` or `GET`.
    pub method: String,
    /// The request target: `host:port` for `CONNECT`, the absolute URL otherwise.
    pub target: String,
}

/// A proxy that records and refuses every request.
///
/// # Examples
///
/// ```
/// use std::io::{Read, Write};
/// use oxigent_it::recording_proxy::RecordingProxy;
///
/// let proxy = RecordingProxy::start()?;
/// let mut socket = std::net::TcpStream::connect(proxy.address())?;
/// socket.write_all(b"CONNECT api.anthropic.com:443 HTTP/1.1\r\nHost: api.anthropic.com:443\r\n\r\n")?;
/// let mut answer = String::new();
/// socket.read_to_string(&mut answer)?;
/// assert!(answer.starts_with("HTTP/1.1 403"));
/// assert_eq!(proxy.requests()[0].target, "api.anthropic.com:443");
/// # Ok::<(), std::io::Error>(())
/// ```
#[derive(Debug)]
pub struct RecordingProxy {
    address: SocketAddr,
    requests: Arc<Mutex<Vec<ProxyRequest>>>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl RecordingProxy {
    /// Starts the proxy on a free port of `127.0.0.1`.
    ///
    /// # Errors
    ///
    /// The listener cannot be bound.
    pub fn start() -> std::io::Result<Self> {
        Self::start_with(false, Vec::new())
    }

    /// Starts a proxy that records and forwards every request.
    ///
    /// # Errors
    ///
    /// The listener cannot be bound.
    pub fn forwarding() -> std::io::Result<Self> {
        Self::start_with(true, Vec::new())
    }

    /// [`Self::forwarding`] with an authority table: a request for `host:port` listed in `map`
    /// is forwarded to the mapped address instead of a looked-up one, so test host names such as
    /// `docs.example.test` reach a local server without any name lookup.
    ///
    /// # Errors
    ///
    /// The listener cannot be bound.
    pub fn forwarding_to(map: Vec<(String, SocketAddr)>) -> std::io::Result<Self> {
        Self::start_with(true, map)
    }

    fn start_with(forward: bool, map: Vec<(String, SocketAddr)>) -> std::io::Result<Self> {
        let map = Arc::new(map);
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let address = listener.local_addr()?;
        let requests = Arc::new(Mutex::new(Vec::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let worker = {
            let requests = Arc::clone(&requests);
            let stop = Arc::clone(&stop);
            let map = Arc::clone(&map);
            std::thread::spawn(move || {
                for socket in listener.incoming() {
                    if stop.load(Ordering::SeqCst) {
                        break;
                    }
                    if let Ok(socket) = socket {
                        if forward {
                            let (requests, map) = (Arc::clone(&requests), Arc::clone(&map));
                            std::thread::spawn(move || relay(socket, &requests, &map));
                        } else {
                            serve(socket, &requests);
                        }
                    }
                }
            })
        };
        Ok(Self {
            address,
            requests,
            stop,
            worker: Some(worker),
        })
    }

    /// The listening address.
    #[must_use]
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// The proxy URL, `http://127.0.0.1:<port>`, for `HTTPS_PROXY` or `HTTP_PROXY`.
    #[must_use]
    pub fn url(&self) -> String {
        format!("http://{}", self.address)
    }

    /// Every request received so far, in order.
    #[must_use]
    pub fn requests(&self) -> Vec<ProxyRequest> {
        self.requests
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The target host of every request received so far, in order: the host of a `CONNECT`
    /// target or of an absolute URL, without the port and the IPv6 brackets. A request sent
    /// through the proxy counts under this host (C001-NFR-006, SW-B-09).
    #[must_use]
    pub fn target_hosts(&self) -> Vec<String> {
        self.requests()
            .iter()
            .map(ProxyRequest::target_host)
            .collect()
    }

    /// The report of one scripted session for the `network-report` artifact (C001-T-092): the
    /// session's name, the proxy URL and every request with its method, target and target host.
    #[must_use]
    pub fn session_report(&self, session: &str) -> serde_json::Value {
        let requests: Vec<serde_json::Value> = self
            .requests()
            .iter()
            .map(|r| {
                serde_json::json!({
                    "method": r.method,
                    "target": r.target,
                    "target_host": r.target_host(),
                })
            })
            .collect();
        serde_json::json!({"session": session, "proxy": self.url(), "requests": requests})
    }
}

impl ProxyRequest {
    /// The target host: the host of a `CONNECT` target (`host:port`) or of an absolute URL,
    /// without the port and the IPv6 brackets.
    #[must_use]
    pub fn target_host(&self) -> String {
        let authority = match self.target.split_once("://") {
            Some((_, rest)) => rest.split(['/', '?', '#']).next().unwrap_or_default(),
            None => self.target.as_str(),
        };
        let authority = authority.rsplit('@').next().unwrap_or_default();
        if let Some(rest) = authority.strip_prefix('[') {
            return rest.split(']').next().unwrap_or_default().to_owned();
        }
        authority.split(':').next().unwrap_or_default().to_owned()
    }
}

impl Drop for RecordingProxy {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // Wake the accept loop so it sees the stop flag.
        let _ = TcpStream::connect_timeout(&self.address, Duration::from_secs(1));
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn serve(socket: TcpStream, requests: &Mutex<Vec<ProxyRequest>>) {
    let _ = socket.set_read_timeout(Some(Duration::from_secs(5)));
    let Ok(read_half) = socket.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(read_half);
    let mut line = String::new();
    if reader.read_line(&mut line).unwrap_or(0) == 0 {
        return;
    }
    // Read the rest of the head, up to the blank line.
    let mut header = String::new();
    while reader.read_line(&mut header).unwrap_or(0) > 0 {
        if header == "\r\n" || header == "\n" {
            break;
        }
        header.clear();
    }
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or_default().to_owned();
    let target = parts.next().unwrap_or_default().to_owned();
    requests
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(ProxyRequest { method, target });
    let mut socket = socket;
    let _ = socket
        .write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    let _ = socket.flush();
}

/// Records the request line, then forwards the request (forwarding mode).
fn relay(socket: TcpStream, requests: &Mutex<Vec<ProxyRequest>>, map: &[(String, SocketAddr)]) {
    let open = |authority: &str| match map.iter().find(|(a, _)| a.eq_ignore_ascii_case(authority)) {
        Some((_, addr)) => TcpStream::connect(addr),
        None => TcpStream::connect(authority),
    };
    let _ = socket.set_read_timeout(Some(Duration::from_secs(30)));
    let Ok(read_half) = socket.try_clone() else {
        return;
    };
    let mut reader = BufReader::new(read_half);
    let mut line = String::new();
    if reader.read_line(&mut line).unwrap_or(0) == 0 {
        return;
    }
    let mut headers = Vec::new();
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header).unwrap_or(0) == 0 || header.trim().is_empty() {
            break;
        }
        headers.push(header);
    }
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or_default().to_owned();
    let target = parts.next().unwrap_or_default().to_owned();
    let version = parts.next().unwrap_or("HTTP/1.1").to_owned();
    requests
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(ProxyRequest {
            method: method.clone(),
            target: target.clone(),
        });
    let mut client = socket;
    let refuse = |client: &mut TcpStream, status: &str| {
        let _ =
            client.write_all(format!("HTTP/1.1 {status}\r\nContent-Length: 0\r\n\r\n").as_bytes());
    };
    if method == "CONNECT" {
        let Ok(upstream) = open(&target) else {
            refuse(&mut client, "502 Bad Gateway");
            return;
        };
        let _ = client.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n");
        pipe(reader, client, upstream);
        return;
    }
    // Absolute form: http://host:port/path, sent to host:port in origin form.
    let Some(rest) = target.strip_prefix("http://") else {
        refuse(&mut client, "400 Bad Request");
        return;
    };
    let (authority, path) = rest
        .split_once('/')
        .map_or((rest, "/".to_owned()), |(a, p)| (a, format!("/{p}")));
    let authority = if authority.contains(':') {
        authority.to_owned()
    } else {
        format!("{authority}:80")
    };
    let Ok(mut upstream) = open(&authority) else {
        refuse(&mut client, "502 Bad Gateway");
        return;
    };
    let mut head = format!("{method} {path} {version}\r\n");
    for header in headers {
        let lower = header.to_ascii_lowercase();
        if !lower.starts_with("connection:") && !lower.starts_with("proxy-connection:") {
            head.push_str(&header);
        }
    }
    head.push_str("Connection: close\r\n\r\n");
    if upstream.write_all(head.as_bytes()).is_err() {
        return;
    }
    pipe(reader, client, upstream);
}

/// Copies the rest of the client's bytes to the upstream and the upstream's answer back, until
/// the upstream closes.
fn pipe(mut from_client: BufReader<TcpStream>, mut client: TcpStream, upstream: TcpStream) {
    let Ok(mut to_upstream) = upstream.try_clone() else {
        return;
    };
    let uploader = std::thread::spawn(move || {
        let _ = std::io::copy(&mut from_client, &mut to_upstream);
        let _ = to_upstream.shutdown(std::net::Shutdown::Write);
    });
    let mut from_upstream = upstream;
    let _ = std::io::copy(&mut from_upstream, &mut client);
    let _ = client.shutdown(std::net::Shutdown::Both);
    let _ = uploader.join();
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use super::*;

    fn send(proxy: &RecordingProxy, head: &str) -> String {
        let mut socket = TcpStream::connect(proxy.address()).expect("connect");
        socket.write_all(head.as_bytes()).expect("write");
        let mut answer = String::new();
        socket.read_to_string(&mut answer).expect("read");
        answer
    }

    #[test]
    fn recording_proxy_records_and_refuses_connect_and_absolute_form_requests() {
        let proxy = RecordingProxy::start().expect("starts");
        assert!(proxy.url().starts_with("http://127.0.0.1:"));
        let connect = send(
            &proxy,
            "CONNECT api.anthropic.com:443 HTTP/1.1\r\nHost: api.anthropic.com:443\r\n\r\n",
        );
        let get = send(
            &proxy,
            "GET http://docs.example.test/page HTTP/1.1\r\nHost: docs.example.test\r\n\r\n",
        );
        for answer in [connect, get] {
            assert!(answer.starts_with("HTTP/1.1 403 Forbidden"), "{answer}");
        }
        assert_eq!(
            proxy.requests(),
            [
                ProxyRequest {
                    method: "CONNECT".to_owned(),
                    target: "api.anthropic.com:443".to_owned(),
                },
                ProxyRequest {
                    method: "GET".to_owned(),
                    target: "http://docs.example.test/page".to_owned(),
                },
            ]
        );
    }

    #[test]
    fn recording_proxy_reports_the_target_host_of_each_request() {
        let proxy = RecordingProxy::start().expect("starts");
        send(
            &proxy,
            "CONNECT docs.example.test:443 HTTP/1.1\r\nHost: docs.example.test:443\r\n\r\n",
        );
        send(
            &proxy,
            "GET http://docs.example.test:8080/page HTTP/1.1\r\nHost: docs.example.test\r\n\r\n",
        );
        send(
            &proxy,
            "CONNECT [2001:db8::1]:443 HTTP/1.1\r\nHost: [2001:db8::1]:443\r\n\r\n",
        );
        assert_eq!(
            proxy.target_hosts(),
            ["docs.example.test", "docs.example.test", "2001:db8::1"]
        );
        let report = proxy.session_report("web tools denied");
        assert_eq!(report["session"], "web tools denied");
        assert_eq!(report["proxy"], proxy.url());
        assert_eq!(report["requests"].as_array().unwrap().len(), 3);
        assert_eq!(report["requests"][1]["method"], "GET");
        assert_eq!(report["requests"][1]["target_host"], "docs.example.test");
    }

    #[test]
    fn recording_proxy_stops_when_dropped() {
        let proxy = RecordingProxy::start().expect("starts");
        let address = proxy.address();
        drop(proxy);
        // After the drop nothing answers: the connection is refused or closed without an answer.
        if let Ok(mut socket) = TcpStream::connect(address) {
            let _ = socket.write_all(b"GET http://x/ HTTP/1.1\r\n\r\n");
            let mut answer = String::new();
            let _ = socket.read_to_string(&mut answer);
            assert!(answer.is_empty(), "{answer}");
        }
    }
}
