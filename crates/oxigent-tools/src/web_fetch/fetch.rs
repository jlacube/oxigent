//! A WebFetch page fetch: redirects, the deadline and the proxy opt-in (C001-T-063;
//! C001-IF-012 §10 "Redirects", "Proxy use", "Page request"; C001-REQ-0614 to C001-REQ-0617,
//! C001-REQ-0628, C001-REQ-0629, C001-REQ-0634; C001-ADR-009 points 3 to 5).
//!
//! - **Redirects:** a redirect to the same host, or to one that differs only by an added or removed
//!   leading `www.`, passes the URL checks (and the resolved-address check on a direct connection)
//!   again and is followed while fewer than 10 redirects have been followed; one more is the error
//!   `Fetch failed: more than 10 redirects (last HTTP <status>).` A redirect to another host is not
//!   requested: the outcome names its target for a new WebFetch call.
//! - **Deadline:** the whole call, redirects included, ends after 300 s.
//! - **Proxy:** by default page requests connect directly and ignore the proxy variables. With the
//!   application's opt-in, the shared proxy rule function of C001-IF-014 §2 selects the proxy for
//!   each URL (an unsupported value is the configuration error ERR-CFG-021, before any
//!   connection); a request through a proxy runs the literal-host checks only (the documented
//!   weaker check: the proxy resolves the name), `CONNECT host:port` for `https` and an
//!   absolute-form `GET` for `http`. Lookups and connections, the proxy's included, go through the
//!   connection seam.

use std::sync::Arc;
use std::time::Duration;

use oxigent_model::net::seam::{BoxStream, Connector};
use oxigent_model::proxy::{ProxyRules, UnsupportedProxyValue};
use rustls::pki_types::ServerName;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use url::Url;

use super::direct::{self, FetchError, Page};
use super::host::{Checked, check};

/// The deadline of one WebFetch call (C001-REQ-0616).
pub const DEADLINE: Duration = Duration::from_secs(300);

/// The most redirects one call follows (C001-REQ-0614).
pub const MAX_REDIRECTS: usize = 10;

/// How page requests of a session are made.
#[derive(Clone)]
pub struct FetchConfig {
    /// The connection seam.
    pub connector: Arc<dyn Connector>,
    /// The shared TLS configuration.
    pub tls: Arc<rustls::ClientConfig>,
    /// The `User-Agent` value (C001-REQ-0611).
    pub user_agent: String,
    /// The proxy rules with the opt-in, none without (C001-REQ-0628).
    pub proxy: Option<ProxyRules>,
    /// The deadline of a call.
    pub deadline: Duration,
}

impl std::fmt::Debug for FetchConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FetchConfig")
            .field("user_agent", &self.user_agent)
            .field("proxy", &self.proxy)
            .field("deadline", &self.deadline)
            .finish_non_exhaustive()
    }
}

impl FetchConfig {
    /// Page requests through `connector`, direct, with the 300 s deadline.
    #[must_use]
    pub fn direct(
        connector: Arc<dyn Connector>,
        tls: Arc<rustls::ClientConfig>,
        user_agent: &str,
    ) -> Self {
        Self {
            connector,
            tls,
            user_agent: user_agent.to_owned(),
            proxy: None,
            deadline: DEADLINE,
        }
    }

    /// The opt-in: proxies chosen from the merged environment `env` by the shared rule function.
    ///
    /// # Errors
    ///
    /// [`UnsupportedProxyValue`] (ERR-CFG-021) naming the variable, never its value.
    pub fn with_proxy_env<K, V>(
        mut self,
        env: impl IntoIterator<Item = (K, V)>,
    ) -> Result<Self, UnsupportedProxyValue>
    where
        K: AsRef<str>,
        V: AsRef<str>,
    {
        self.proxy = Some(ProxyRules::evaluate(env)?);
        Ok(self)
    }
}

/// What a fetch gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fetched {
    /// The page of the final URL.
    Page(Page),
    /// A redirect to another host, not followed (C001-REQ-0615).
    Redirected(String),
}

/// Whether `a` and `b` are the same host, or differ only by a leading `www.` on one of them.
fn same_site(a: &Url, b: &Url) -> bool {
    let (Some(x), Some(y)) = (a.host_str(), b.host_str()) else {
        return false;
    };
    let (x, y) = (x.to_ascii_lowercase(), y.to_ascii_lowercase());
    x == y || format!("www.{x}") == y || format!("www.{y}") == x
}

/// Fetches `url` (redirects followed, deadline applied).
///
/// # Errors
///
/// [`FetchError`] for a refused URL, a network failure, too many redirects or the deadline.
pub async fn fetch(url: &str, cfg: &FetchConfig) -> Result<Fetched, FetchError> {
    match tokio::time::timeout(cfg.deadline, follow(url, cfg)).await {
        Ok(result) => result,
        Err(_) => Err(FetchError::Network(format!(
            "Fetch failed: the page did not finish within the {} s deadline.",
            cfg.deadline.as_secs()
        ))),
    }
}

async fn follow(url: &str, cfg: &FetchConfig) -> Result<Fetched, FetchError> {
    let mut checked = check(url).map_err(FetchError::Rejected)?;
    let mut followed = 0;
    loop {
        let page = one(&checked, cfg).await?;
        if !(300..400).contains(&page.status) {
            return Ok(Fetched::Page(page));
        }
        let Some(location) = page.header("location") else {
            return Ok(Fetched::Page(page));
        };
        let next = checked.url.join(location).map_err(|e| {
            FetchError::Network(format!("Fetch failed: invalid redirect location ({e})."))
        })?;
        if !same_site(&checked.url, &next) {
            return Ok(Fetched::Redirected(next.to_string()));
        }
        if followed >= MAX_REDIRECTS {
            return Err(FetchError::Network(format!(
                "Fetch failed: more than {MAX_REDIRECTS} redirects (last HTTP {}).",
                page.status
            )));
        }
        followed += 1;
        checked = check(next.as_str()).map_err(FetchError::Rejected)?;
    }
}

/// One request of `checked`, through the proxy the rules select or directly.
async fn one(checked: &Checked, cfg: &FetchConfig) -> Result<Page, FetchError> {
    let proxy = cfg
        .proxy
        .as_ref()
        .and_then(|rules| rules.proxy_for(&checked.url))
        .cloned();
    match proxy {
        None => {
            direct::get(
                checked,
                cfg.connector.as_ref(),
                Arc::clone(&cfg.tls),
                &cfg.user_agent,
            )
            .await
        }
        Some(proxy) => through_proxy(checked, &proxy, cfg).await,
    }
}

/// A request through `proxy`: `CONNECT` for `https`, absolute-form `GET` for `http`.
async fn through_proxy(
    checked: &Checked,
    proxy: &Url,
    cfg: &FetchConfig,
) -> Result<Page, FetchError> {
    let host = proxy.host_str().unwrap_or_default().to_owned();
    // ERR-TOOL-020: "Fetch failed: proxy <proxy host>: <cause>".
    let failure = |what: String| FetchError::Network(format!("Fetch failed: proxy {host}: {what}"));
    let port = proxy.port_or_known_default().unwrap_or(80);
    let bare = host.trim_start_matches('[').trim_end_matches(']');
    let addrs = cfg
        .connector
        .resolve(bare, port)
        .await
        .map_err(|e| failure(format!("could not be resolved ({e}).")))?;
    let mut stream: Option<BoxStream> = None;
    for addr in addrs {
        if let Ok(Ok(s)) =
            tokio::time::timeout(direct::CONNECT_TIMEOUT, cfg.connector.connect(bare, addr)).await
        {
            stream = Some(s);
            break;
        }
    }
    let mut stream = stream.ok_or_else(|| failure("could not be reached.".to_owned()))?;
    if proxy.scheme() == "https" {
        let name = ServerName::try_from(bare.to_owned())
            .map_err(|e| failure(format!("invalid name ({e}).")))?;
        let tls = tokio_rustls::TlsConnector::from(Arc::clone(&cfg.tls))
            .connect(name, stream)
            .await
            .map_err(|e| failure(format!("TLS failed ({e}).")))?;
        stream = Box::new(tls);
    }
    if checked.url.scheme() == "http" {
        return direct::request(stream, checked, &cfg.user_agent, true).await;
    }
    // https: a tunnel to the page host, then TLS to it.
    let authority = format!(
        "{}:{}",
        checked.url.host_str().unwrap_or_default(),
        checked.port
    );
    stream
        .write_all(format!("CONNECT {authority} HTTP/1.1\r\nHost: {authority}\r\n\r\n").as_bytes())
        .await
        .map_err(|e| failure(format!("the tunnel failed ({e}).")))?;
    let mut head = Vec::new();
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        let n = stream
            .read(&mut byte)
            .await
            .map_err(|e| failure(format!("the tunnel closed ({e}).")))?;
        if n == 0 || head.len() > 16_384 {
            return Err(failure("the tunnel closed.".to_owned()));
        }
        head.push(byte[0]);
    }
    let status_line = String::from_utf8_lossy(&head);
    let ok = status_line
        .split_whitespace()
        .nth(1)
        .is_some_and(|code| code.starts_with('2'));
    if !ok {
        return Err(failure(format!(
            "CONNECT answered {}.",
            status_line.lines().next().unwrap_or_default()
        )));
    }
    let name = ServerName::try_from(checked.host.clone())
        .map_err(|e| FetchError::Network(e.to_string()))?;
    let tls = tokio_rustls::TlsConnector::from(Arc::clone(&cfg.tls))
        .connect(name, stream)
        .await
        .map_err(|e| FetchError::Network(format!("TLS failed: {e}")))?;
    direct::request(Box::new(tls), checked, &cfg.user_agent, false).await
}
