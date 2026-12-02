//! A WebFetch page request on a direct connection (C001-T-062; C001-IF-012 §10 step 4, "Page
//! request"; C001-ADR-009 points 1, 2, 3, 5).
//!
//! A domain host is resolved once through the connection seam; the call is refused when any
//! resolved address is of a refused kind, and the request connects only to the checked addresses,
//! in resolver order (pinning: no second lookup). TLS runs with the shared rustls configuration,
//! the server name from the URL host and ALPN `http/1.1`; one origin-form `GET` goes over a hyper
//! HTTP/1.1 connection with `Accept`, `User-Agent` and no `Accept-Encoding`, without a pool. The
//! connection set-up has its own timeout; dropping the call closes the socket. Proxies,
//! redirects and the deadline come with C001-T-063, the body rules with C001-T-123.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use http_body_util::Empty;
use hyper::body::Bytes;
use hyper_util::rt::TokioIo;
use oxigent_model::net::seam::{BoxStream, Connector};
use rustls::pki_types::ServerName;

use super::host::{Checked, refused};

/// The `Accept` header of a page request (C001-REQ-0610).
pub const ACCEPT: &str = "text/markdown, text/html;q=0.9, */*;q=0.1";

/// How long connecting (TCP, TLS, HTTP handshake) may take.
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);

/// A failed fetch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchError {
    /// Refused by the host checks (ERR-TOOL-023, `url_rejected`).
    Rejected(String),
    /// The network failed (ERR-TOOL-020, `network_failure`).
    Network(String),
    /// A response refused on its head or for its body size: the tool error kind and the text
    /// (`http_status`, `unsupported_media_type`, `too_large`).
    Refused(oxigent_protocol::ToolErrorKind, String),
}

impl std::fmt::Display for FetchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Rejected(t) | Self::Network(t) | Self::Refused(_, t) => f.write_str(t),
        }
    }
}

/// A page response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// The HTTP status.
    pub status: u16,
    /// The headers, names in lower case.
    pub headers: Vec<(String, String)>,
    /// The body.
    pub body: Vec<u8>,
}

impl Page {
    /// The first value of header `name`.
    #[must_use]
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// The addresses a checked URL connects to: its IP literal, or the resolved addresses, all of
/// which must pass (step 4).
///
/// # Errors
///
/// [`FetchError::Rejected`] for a refused address, [`FetchError::Network`] for a failed lookup.
pub async fn addresses(
    checked: &Checked,
    connector: &dyn Connector,
) -> Result<Vec<SocketAddr>, FetchError> {
    if let Some(ip) = checked.ip {
        return Ok(vec![SocketAddr::new(ip, checked.port)]);
    }
    let resolved = connector
        .resolve(&checked.host, checked.port)
        .await
        .map_err(|e| FetchError::Network(format!("{} could not be resolved: {e}", checked.host)))?;
    if resolved.is_empty() {
        return Err(FetchError::Network(format!(
            "{} resolved to no address",
            checked.host
        )));
    }
    if resolved.iter().any(|a| refused(a.ip())) {
        return Err(FetchError::Rejected(format!(
            "{} resolves to a local, link-local or cloud metadata address.",
            checked.url
        )));
    }
    Ok(resolved)
}

/// Fetches `checked` on a direct connection to its checked addresses.
///
/// # Errors
///
/// [`FetchError`] for a refused address or a network failure.
pub async fn get(
    checked: &Checked,
    connector: &dyn Connector,
    tls: Arc<rustls::ClientConfig>,
    user_agent: &str,
) -> Result<Page, FetchError> {
    let addrs = addresses(checked, connector).await?;
    let mut last = None;
    let mut stream = None;
    for addr in addrs {
        match tokio::time::timeout(CONNECT_TIMEOUT, connector.connect(&checked.host, addr)).await {
            Ok(Ok(s)) => {
                stream = Some(s);
                break;
            }
            Ok(Err(e)) => last = Some(e.to_string()),
            Err(_) => last = Some("the connection timed out".to_owned()),
        }
    }
    let stream = stream.ok_or_else(|| {
        FetchError::Network(format!(
            "{} could not be reached: {}",
            checked.host,
            last.unwrap_or_default()
        ))
    })?;
    let stream: BoxStream = if checked.url.scheme() == "https" {
        let name = ServerName::try_from(checked.host.clone())
            .map_err(|e| FetchError::Network(format!("invalid TLS server name: {e}")))?;
        let tls = tokio_rustls::TlsConnector::from(tls)
            .connect(name, stream)
            .await
            .map_err(|e| FetchError::Network(format!("TLS failed: {e}")))?;
        Box::new(tls)
    } else {
        stream
    };
    request(stream, checked, user_agent, false).await
}

/// Sends one `GET` over `stream` and reads the whole response: origin-form, or absolute-form
/// when `absolute` (an `http` request through a proxy).
pub async fn request(
    stream: BoxStream,
    checked: &Checked,
    user_agent: &str,
    absolute: bool,
) -> Result<Page, FetchError> {
    let net = |e: hyper::Error| FetchError::Network(e.to_string());
    let (mut sender, conn) = tokio::time::timeout(
        CONNECT_TIMEOUT,
        hyper::client::conn::http1::handshake(TokioIo::new(stream)),
    )
    .await
    .map_err(|_| FetchError::Network("the HTTP handshake timed out".to_owned()))?
    .map_err(net)?;
    let driver = tokio::spawn(conn);
    let mut target = checked.url.path().to_owned();
    if let Some(q) = checked.url.query() {
        target.push('?');
        target.push_str(q);
    }
    if absolute {
        let mut url = checked.url.clone();
        url.set_fragment(None);
        target = url.to_string();
    }
    let host = match checked.url.port() {
        Some(p) => format!("{}:{p}", checked.url.host_str().unwrap_or_default()),
        None => checked.url.host_str().unwrap_or_default().to_owned(),
    };
    let req = hyper::Request::get(target)
        .header("host", host)
        .header("accept", ACCEPT)
        .header("user-agent", user_agent)
        .body(Empty::<Bytes>::new())
        .map_err(|e| FetchError::Network(e.to_string()))?;
    let response = sender.send_request(req).await.map_err(net)?;
    let status = response.status().as_u16();
    let headers: Vec<(String, String)> = response
        .headers()
        .iter()
        .map(|(k, v)| {
            (
                k.as_str().to_owned(),
                String::from_utf8_lossy(v.as_bytes()).into_owned(),
            )
        })
        .collect();
    // A redirect needs no body; any other response passes the header checks before a body byte
    // is read, then the capped reader (C001-IF-012 §10). On a refusal the connection is closed.
    let redirect = (300..400).contains(&status) && headers.iter().any(|(k, _)| k == "location");
    let body = if redirect {
        Vec::new()
    } else if let Err((kind, text)) = super::headers::check(status, &headers) {
        driver.abort();
        return Err(FetchError::Refused(kind, text));
    } else {
        match super::body::read_capped(response.into_body()).await {
            Ok(body) => body,
            Err(cause) => {
                driver.abort();
                return Err(match cause {
                    None => FetchError::Refused(
                        oxigent_protocol::ToolErrorKind::TooLarge,
                        super::headers::too_large(),
                    ),
                    Some(cause) => FetchError::Network(cause),
                });
            }
        }
    };
    driver.abort();
    Ok(Page {
        status,
        headers,
        body,
    })
}
