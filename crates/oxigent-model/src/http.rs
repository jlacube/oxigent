//! HTTPS model client (C001-ADR-001 points 1, 4, 5 and 7; C001-IF-014 §2 and §5).
//!
//! One `reqwest::Client` per session, built from the C001-T-011 parts: the preconfigured rustls
//! configuration (ring, platform verifier), the session's own proxy rules (reqwest's environment
//! reading switched off with `no_proxy()`), name lookups through the connection seam, redirect
//! policy none and HTTP/1.1. It implements the model-client seam: one call is one attempt; the
//! retry loop (C001-T-015) sits above it.

use std::collections::VecDeque;
use std::fmt;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use futures_core::Stream;
use reqwest::header::HeaderMap;
use rustls::ClientConfig;
use serde_json::Value;
use tokio_util::sync::CancellationToken;
use url::Url;

use crate::auth::{self, Credential, InvalidCredential};
use crate::base_url::{self, InvalidBaseUrl};
use crate::net::redirect;
use crate::net::seam::Connector;
use crate::proxy::{ProxyRules, UnsupportedProxyValue};
use crate::seam::{BoxFuture, EventStream, ModelClient, ModelFailure, ModelRequest, RawEvent};
use crate::sse::SseParser;
use crate::tls::{self, TlsError};

/// Default header timeout (Q-retry-01, C001-IF-014 §7).
pub const DEFAULT_HEADER_TIMEOUT: Duration = Duration::from_secs(60);

/// Longest error-body excerpt kept in a failure message.
const ERROR_BODY_LIMIT: usize = 2_000;

/// Why the client of a session could not be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildError {
    /// ERR-CFG-021: a proxy variable holds an unsupported value (C001-REQ-0239).
    Proxy(UnsupportedProxyValue),
    /// ERR-CFG-016: the base URL is invalid (C001-REQ-0236, C001-REQ-0237).
    BaseUrl(InvalidBaseUrl),
    /// The credential cannot be a header value.
    Credential(InvalidCredential),
    /// The TLS configuration could not be built.
    Tls(TlsError),
    /// reqwest refused the configuration.
    Client(String),
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Proxy(e) => e.fmt(f),
            Self::BaseUrl(e) => e.fmt(f),
            Self::Credential(e) => e.fmt(f),
            Self::Tls(e) => e.fmt(f),
            Self::Client(e) => write!(f, "HTTP client: {e}"),
        }
    }
}

impl std::error::Error for BuildError {}

/// What a session's client is built from.
#[derive(Clone)]
pub struct HttpSettings {
    /// The checked base URL.
    pub base_url: Url,
    /// The selected credential.
    pub credential: Credential,
    /// The checked proxy rules of the merged environment.
    pub proxy: ProxyRules,
    /// The connection seam for name lookups.
    pub connector: Arc<dyn Connector>,
    /// The TLS configuration.
    pub tls: Arc<ClientConfig>,
    /// The header timeout.
    pub header_timeout: Duration,
}

impl fmt::Debug for HttpSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpSettings")
            .field(
                "base_url",
                &crate::url_mask::mask_urls(self.base_url.as_str()),
            )
            .field("credential", &self.credential)
            .field("proxy", &self.proxy)
            .field("header_timeout", &self.header_timeout)
            .finish_non_exhaustive()
    }
}

impl HttpSettings {
    /// The settings of a session start: the base-URL option or `ANTHROPIC_BASE_URL` of the merged
    /// environment, the proxy rules of the merged environment, the active connector and a TLS
    /// configuration with its test roots (when the `test-connector` feature supplies some).
    ///
    /// # Errors
    ///
    /// ERR-CFG-016 for the base URL, ERR-CFG-021 for a proxy value, or a TLS failure. The base URL
    /// is checked first.
    pub fn from_environment<K, V>(
        base_url_option: Option<&str>,
        merged_env: &[(K, V)],
        credential: Credential,
    ) -> Result<Self, BuildError>
    where
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let variable = merged_env
            .iter()
            .rev()
            .find(|(k, _)| k.as_ref() == base_url::VARIABLE)
            .map(|(_, v)| v.as_ref());
        let base_url = base_url::resolve(base_url_option, variable).map_err(BuildError::BaseUrl)?;
        let proxy = ProxyRules::evaluate(merged_env.iter().map(|(k, v)| (k.as_ref(), v.as_ref())))
            .map_err(BuildError::Proxy)?;
        let tls = tls::client_config(test_roots()).map_err(BuildError::Tls)?;
        Ok(Self {
            base_url,
            credential,
            proxy,
            connector: crate::net::connector(),
            tls,
            header_timeout: DEFAULT_HEADER_TIMEOUT,
        })
    }
}

/// The extra TLS roots of the installed test connector (none in release builds): the model
/// client and WebFetch page requests trust them alike (C001-ADR-009 point 6).
#[cfg(feature = "test-connector")]
#[must_use]
pub fn test_roots() -> Vec<rustls::pki_types::CertificateDer<'static>> {
    crate::net::test_connector::installed_recording()
        .map(|c| c.root_certificates())
        .unwrap_or_default()
}

/// The extra TLS roots of the installed test connector: none in a build without the
/// `test-connector` feature.
#[cfg(not(feature = "test-connector"))]
#[must_use]
pub fn test_roots() -> Vec<rustls::pki_types::CertificateDer<'static>> {
    Vec::new()
}

/// Name lookups through the connection seam (C001-ADR-001 point 7).
struct SeamResolver(Arc<dyn Connector>);

impl reqwest::dns::Resolve for SeamResolver {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let connector = Arc::clone(&self.0);
        let host = name.as_str().to_owned();
        Box::pin(async move {
            let addresses = connector
                .resolve(&host, 0)
                .await
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)?;
            Ok(Box::new(addresses.into_iter()) as reqwest::dns::Addrs)
        })
    }
}

/// The HTTPS model client of one session.
#[derive(Clone)]
pub struct HttpModelClient {
    client: reqwest::Client,
    endpoint: Url,
    headers: HeaderMap,
    settings: HttpSettings,
}

impl fmt::Debug for HttpModelClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpModelClient")
            .field("endpoint", &self.endpoint.as_str())
            .field("settings", &self.settings)
            .finish_non_exhaustive()
    }
}

impl HttpModelClient {
    /// Builds the client of a session.
    ///
    /// # Errors
    ///
    /// The credential cannot be a header value, or reqwest refuses the configuration.
    pub fn new(settings: HttpSettings) -> Result<Self, BuildError> {
        let headers = auth::headers(&settings.credential).map_err(BuildError::Credential)?;
        let rules = settings.proxy.clone();
        let client = reqwest::Client::builder()
            .no_proxy()
            .proxy(reqwest::Proxy::custom(move |url| {
                rules.proxy_for(url).cloned()
            }))
            .dns_resolver(SeamResolver(Arc::clone(&settings.connector)))
            .tls_backend_preconfigured((*settings.tls).clone())
            .redirect(redirect::policy())
            .http1_only()
            .build()
            .map_err(|e| BuildError::Client(e.to_string()))?;
        Ok(Self {
            client,
            endpoint: base_url::messages_endpoint(&settings.base_url),
            headers,
            settings,
        })
    }

    /// The client rebuilt with new proxy rules, after a turn-start reload changed the merged
    /// proxy variables and they passed the check (C001-REQ-0836, C001-ADR-001 amendment). A value
    /// that fails the check never reaches this point: [`ProxyRules::evaluate`] returns ERR-CFG-021
    /// and the turn ends (C001-REQ-0240).
    ///
    /// # Errors
    ///
    /// As [`HttpModelClient::new`].
    pub fn with_proxy(&self, proxy: ProxyRules) -> Result<Self, BuildError> {
        let mut settings = self.settings.clone();
        settings.proxy = proxy;
        Self::new(settings)
    }

    /// The Messages endpoint requests go to.
    #[must_use]
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }

    async fn attempt(
        &self,
        request: ModelRequest,
        cancel: CancellationToken,
    ) -> Result<EventStream, ModelFailure> {
        let send = self
            .client
            .post(self.endpoint.clone())
            .headers(self.headers.clone())
            .body(request.body.to_string())
            .send();
        let response = match tokio::time::timeout(self.settings.header_timeout, send).await {
            Err(_) => return Err(ModelFailure::HeaderTimeout),
            Ok(Err(e)) => {
                // The text names the request URL: its user info is masked (ERR-API-008).
                return Err(ModelFailure::Connection {
                    message: crate::url_mask::mask_urls(&e.to_string()),
                });
            }
            Ok(Ok(response)) => response,
        };
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            let retry_after = response
                .headers()
                .get(reqwest::header::RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);
            let text = response.text().await.unwrap_or_default();
            let (error_type, message) = error_body(&text, status);
            return Err(ModelFailure::Status {
                status,
                retry_after,
                error_type,
                message,
            });
        }
        Ok(event_stream(Box::pin(response.bytes_stream()), cancel))
    }
}

impl ModelClient for HttpModelClient {
    fn send(
        &self,
        request: ModelRequest,
        cancel: CancellationToken,
    ) -> BoxFuture<'_, Result<EventStream, ModelFailure>> {
        Box::pin(async move {
            if cancel.is_cancelled() {
                return Err(ModelFailure::Cancelled);
            }
            let attempt = self.attempt(request, cancel.clone());
            tokio::select! {
                biased;
                // Dropping the request future closes the connection (C001-ADR-001 point 6).
                () = cancel.cancelled() => Err(ModelFailure::Cancelled),
                result = attempt => result,
            }
        })
    }
}

/// `error.type` and `error.message` of a Messages API error body, or an excerpt of the body.
fn error_body(text: &str, status: u16) -> (Option<String>, String) {
    let parsed: Option<Value> = serde_json::from_str(text).ok();
    let error = parsed.as_ref().and_then(|v| v.get("error"));
    let error_type = error
        .and_then(|e| e.get("type"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let message = error
        .and_then(|e| e.get("message"))
        .and_then(Value::as_str)
        .map(str::to_owned)
        .unwrap_or_else(|| {
            let excerpt: String = text.chars().take(ERROR_BODY_LIMIT).collect();
            if excerpt.trim().is_empty() {
                format!("HTTP {status}")
            } else {
                excerpt
            }
        });
    (error_type, message)
}

type ByteStream = Pin<Box<dyn Stream<Item = reqwest::Result<bytes::Bytes>> + Send>>;

struct StreamState {
    bytes: ByteStream,
    parser: SseParser,
    ready: VecDeque<Result<RawEvent, ModelFailure>>,
    cancel: CancellationToken,
    done: bool,
}

/// The raw events of a response body. An SSE `error` event becomes [`ModelFailure::StreamError`]
/// and ends the stream; a body that breaks off becomes [`ModelFailure::Connection`]; a clean end
/// without `message_stop` just ends (the runtime adds the synthetic stop, C001-REQ-0125).
fn event_stream(bytes: ByteStream, cancel: CancellationToken) -> EventStream {
    let state = StreamState {
        bytes,
        parser: SseParser::new(),
        ready: VecDeque::new(),
        cancel,
        done: false,
    };
    Box::pin(futures_util::stream::unfold(
        state,
        |mut state| async move {
            loop {
                if let Some(item) = state.ready.pop_front() {
                    if item.is_err() {
                        state.ready.clear();
                        state.done = true;
                    }
                    return Some((item, state));
                }
                if state.done {
                    return None;
                }
                let next = tokio::select! {
                    biased;
                    () = state.cancel.cancelled() => {
                        state.done = true;
                        return Some((Err(ModelFailure::Cancelled), state));
                    }
                    next = std::future::poll_fn(|cx| state.bytes.as_mut().poll_next(cx)) => next,
                };
                match next {
                    Some(Ok(chunk)) => {
                        for event in state.parser.push(&chunk) {
                            state.ready.push_back(to_item(event));
                        }
                    }
                    Some(Err(e)) => {
                        state.ready.push_back(Err(ModelFailure::Connection {
                            message: crate::url_mask::mask_urls(&format!(
                                "the response stream broke off: {e}"
                            )),
                        }));
                    }
                    None => {
                        state.parser.finish();
                        state.done = true;
                    }
                }
            }
        },
    ))
}

fn to_item(event: crate::sse::SseEvent) -> Result<RawEvent, ModelFailure> {
    let raw = event.into_raw()?;
    if raw.event == "error" {
        let error = raw.data.get("error");
        let field = |k: &str| {
            error
                .and_then(|e| e.get(k))
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        return Err(ModelFailure::StreamError {
            error_type: field("type"),
            message: field("message"),
        });
    }
    Ok(raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn http_error_body_parsing() {
        let (t, m) = error_body(
            r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#,
            529,
        );
        assert_eq!(
            (t.as_deref(), m.as_str()),
            (Some("overloaded_error"), "Overloaded")
        );
        let (t, m) = error_body("<html>bad gateway</html>", 502);
        assert_eq!((t, m.as_str()), (None, "<html>bad gateway</html>"));
        let (t, m) = error_body("", 503);
        assert_eq!((t, m.as_str()), (None, "HTTP 503"));
        let long = "x".repeat(5_000);
        assert_eq!(error_body(&long, 500).1.len(), ERROR_BODY_LIMIT);
    }

    #[test]
    fn http_settings_from_environment_checks_base_url_then_proxy() {
        let key = || Credential::ApiKey("sk-test".to_owned());
        let both_bad = [
            ("ANTHROPIC_BASE_URL", "ftp://x"),
            ("HTTPS_PROXY", "socks5://p"),
        ];
        assert!(matches!(
            HttpSettings::from_environment(None, &both_bad, key()),
            Err(BuildError::BaseUrl(_))
        ));
        let proxy_bad = [("HTTPS_PROXY", "proxy.local:3128")];
        let error = HttpSettings::from_environment(None, &proxy_bad, key()).expect_err("proxy");
        assert!(matches!(&error, BuildError::Proxy(e) if e.variable() == "HTTPS_PROXY"));
        assert!(!error.to_string().contains("proxy.local"));
        let good = [("ANTHROPIC_BASE_URL", "http://127.0.0.1:9")];
        let settings = HttpSettings::from_environment(None, &good, key()).expect("valid");
        assert_eq!(settings.base_url.as_str(), "http://127.0.0.1:9/");
        assert!(!format!("{settings:?}").contains("sk-test"));
        let client = HttpModelClient::new(settings).expect("builds");
        assert_eq!(client.endpoint().as_str(), "http://127.0.0.1:9/v1/messages");
        assert!(!format!("{client:?}").contains("sk-test"));
    }
}
