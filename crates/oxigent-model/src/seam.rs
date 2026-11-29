//! Model-client seam (C001-IF-014 §1).
//!
//! One operation: send one Messages API request and return a stream of raw stream events, or a
//! classified failure, honouring a cancellation signal. The HTTPS client (C001-T-013) and the
//! mocked model client ([`crate::mock`], feature `mock`) both implement [`ModelClient`], so the
//! runtime and its tests never need a subprocess or a network (C001-REQ-0102).
//!
//! Internal: no semver promise, and no type of this module reaches the public API of the
//! `oxigent` facade (C001-CON-12).

use std::fmt;
use std::future::Future;
use std::pin::Pin;

use futures_core::Stream;
use serde_json::Value;
use tokio_util::sync::CancellationToken;

/// A boxed, sendable future.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// The raw events of one response. A failure after the response started arrives as an `Err`
/// item; the stream ends after it.
pub type EventStream = Pin<Box<dyn Stream<Item = Result<RawEvent, ModelFailure>> + Send>>;

/// A client that sends one Messages API request (C001-IF-014 §1).
pub trait ModelClient: Send + Sync {
    /// Sends `request` and returns its event stream once the response started, or the failure
    /// that ended the attempt.
    ///
    /// When `cancel` fires, a pending call returns [`ModelFailure::Cancelled`] at once and a
    /// returned stream yields [`ModelFailure::Cancelled`] and ends. One call is one attempt:
    /// retries are the caller's (C001-T-015).
    fn send(
        &self,
        request: ModelRequest,
        cancel: CancellationToken,
    ) -> BoxFuture<'_, Result<EventStream, ModelFailure>>;
}

/// One Messages API request: the JSON body of `POST /v1/messages` (C001-IF-014 §3).
///
/// # Examples
///
/// ```
/// use oxigent_model::seam::ModelRequest;
///
/// let request = ModelRequest::new(serde_json::json!({"model": "claude-opus-5-5"}));
/// assert_eq!(request.model(), Some("claude-opus-5-5"));
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct ModelRequest {
    /// The request body.
    pub body: Value,
}

impl ModelRequest {
    /// A request with this body.
    #[must_use]
    pub fn new(body: Value) -> Self {
        Self { body }
    }

    /// The `model` field of the body.
    #[must_use]
    pub fn model(&self) -> Option<&str> {
        self.body.get("model").and_then(Value::as_str)
    }
}

/// One server-sent event of the response stream (C001-IF-014 §5): the SSE event name and its
/// JSON data.
///
/// # Examples
///
/// ```
/// use oxigent_model::seam::RawEvent;
///
/// let ping = RawEvent::new("ping", serde_json::json!({"type": "ping"}));
/// assert_eq!(ping.event, "ping");
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct RawEvent {
    /// The SSE `event:` name, such as `message_start` or `content_block_delta`.
    pub event: String,
    /// The parsed `data:` payload.
    pub data: Value,
}

impl RawEvent {
    /// An event with this name and data.
    #[must_use]
    pub fn new(event: impl Into<String>, data: Value) -> Self {
        Self {
            event: event.into(),
            data,
        }
    }
}

/// Why one request attempt failed, as data (C001-IF-014 §7). [`ModelFailure::class`] gives
/// the treatment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelFailure {
    /// The API answered with a non-success HTTP status.
    Status {
        /// The HTTP status code.
        status: u16,
        /// The raw `retry-after` header value; the retry loop parses it (C001-T-015).
        retry_after: Option<String>,
        /// `error.type` of the error body, when it has one.
        error_type: Option<String>,
        /// `error.message` of the error body, or a short description.
        message: String,
    },
    /// The connection failed before response headers arrived.
    Connection {
        /// What failed.
        message: String,
    },
    /// No response headers arrived within the header timeout.
    HeaderTimeout,
    /// An SSE `error` event arrived.
    StreamError {
        /// `error.type` of the event, such as `overloaded_error`.
        error_type: String,
        /// `error.message` of the event.
        message: String,
    },
    /// The response data could not be parsed.
    Unparseable {
        /// What could not be parsed.
        message: String,
    },
    /// The proxy value check rejected a variable; no request was sent (ERR-CFG-021).
    ProxyRejected {
        /// The rejected environment variable.
        variable: String,
    },
    /// The cancellation signal fired.
    Cancelled,
}

/// The treatment of a failure (C001-IF-014 §7).
///
/// A failure after an assistant message of the response was emitted is never retried
/// (C001-REQ-0226); that depends on the caller's progress, so the retry loop applies it on top
/// of this class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FailureClass {
    /// Retried under the retry policy (C001-REQ-0221).
    Retryable,
    /// HTTP 401 or 403: with a key-helper credential the helper is rerun and the request resent
    /// (C001-REQ-0208); otherwise final.
    CredentialRejected,
    /// HTTP 400 `invalid_request_error` whose message starts with `prompt is too long`: the
    /// compaction path (C001-REQ-1011, C001-REQ-1013).
    PromptTooLong,
    /// HTTP 300 to 399: never followed (ERR-API-009).
    Redirect,
    /// Not retried (C001-REQ-0224).
    Fatal,
    /// The call was cancelled.
    Cancelled,
}

/// The HTTP status an SSE `error.type` stands for (Messages API error types).
fn status_of_error_type(error_type: &str) -> Option<u16> {
    Some(match error_type {
        "invalid_request_error" => 400,
        "authentication_error" => 401,
        "permission_error" => 403,
        "not_found_error" => 404,
        "request_too_large" => 413,
        "rate_limit_error" => 429,
        "api_error" => 500,
        "overloaded_error" => 529,
        _ => return None,
    })
}

fn retryable_status(status: u16) -> bool {
    status == 429 || (500..=599).contains(&status)
}

impl ModelFailure {
    /// The treatment of this failure (C001-IF-014 §7).
    ///
    /// An SSE `error` event is treated as the status its `error.type` stands for (for example
    /// `overloaded_error` as 529); an unknown type is not retried.
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_model::seam::{FailureClass, ModelFailure};
    ///
    /// let overloaded = ModelFailure::StreamError {
    ///     error_type: "overloaded_error".to_owned(),
    ///     message: "Overloaded".to_owned(),
    /// };
    /// assert_eq!(overloaded.class(), FailureClass::Retryable);
    /// assert_eq!(ModelFailure::HeaderTimeout.class(), FailureClass::Retryable);
    /// ```
    #[must_use]
    pub fn class(&self) -> FailureClass {
        match self {
            Self::Status {
                status,
                error_type,
                message,
                ..
            } => match *status {
                s if retryable_status(s) => FailureClass::Retryable,
                401 | 403 => FailureClass::CredentialRejected,
                400 if error_type.as_deref() == Some("invalid_request_error")
                    && message
                        .get(..18)
                        .is_some_and(|p| p.eq_ignore_ascii_case("prompt is too long")) =>
                {
                    FailureClass::PromptTooLong
                }
                300..=399 => FailureClass::Redirect,
                _ => FailureClass::Fatal,
            },
            Self::Connection { .. } | Self::HeaderTimeout => FailureClass::Retryable,
            Self::StreamError { error_type, .. } => match status_of_error_type(error_type) {
                Some(s) if retryable_status(s) => FailureClass::Retryable,
                _ => FailureClass::Fatal,
            },
            Self::Unparseable { .. } | Self::ProxyRejected { .. } => FailureClass::Fatal,
            Self::Cancelled => FailureClass::Cancelled,
        }
    }
}

impl fmt::Display for ModelFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Status {
                status,
                error_type,
                message,
                ..
            } => match error_type {
                Some(t) => write!(f, "HTTP {status} ({t}): {message}"),
                None => write!(f, "HTTP {status}: {message}"),
            },
            Self::Connection { message } => write!(f, "connection failed: {message}"),
            Self::HeaderTimeout => f.write_str("no response headers within the header timeout"),
            Self::StreamError {
                error_type,
                message,
            } => write!(f, "stream error ({error_type}): {message}"),
            Self::Unparseable { message } => write!(f, "unparseable response: {message}"),
            Self::ProxyRejected { variable } => write!(f, "proxy value of {variable} rejected"),
            Self::Cancelled => f.write_str("cancelled"),
        }
    }
}

impl std::error::Error for ModelFailure {}
