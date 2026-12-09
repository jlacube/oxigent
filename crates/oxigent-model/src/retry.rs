//! Retry driver (C001-IF-014 §7, C001-IF-001 §4, C001-ADR-001 point 6; C001-T-015).
//!
//! Wraps the model-client seam: each attempt is bounded by the header timeout; a retryable
//! failure (C001-IF-014 §7) is retried up to `max_retries` times after a jittered exponential
//! backoff, at least `min(retry-after, 60 s)`; each scheduled retry is reported before the wait
//! (C001-REQ-0222); once a `content_block_stop` was forwarded (the point where the runtime emits
//! an assistant message, C001-REQ-0121) no failure of that response is retried (C001-REQ-0226).
//! A final failure carries the error category of `errors.md` §3 (C001-REQ-0224).

use std::collections::VecDeque;
use std::fmt;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use futures_core::Stream;
use oxigent_protocol::AssistantErrorCategory;
use tokio_util::sync::CancellationToken;

use crate::net::redirect::ApiRedirect;
use crate::policy::RetryPolicy;
use crate::seam::{EventStream, FailureClass, ModelClient, ModelFailure, ModelRequest, RawEvent};

/// Longest honoured `retry-after` (Q-retryafter-01).
pub const RETRY_AFTER_CAP: Duration = Duration::from_secs(60);

/// A scheduled retry (C001-REQ-0222).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetryNotice {
    /// Number of the retry, from 1.
    pub attempt: u32,
    /// Most retries allowed.
    pub max_retries: u32,
    /// The delay waited before the retry.
    pub delay: Duration,
    /// HTTP status of the failed attempt, when it had one.
    pub error_status: Option<u16>,
    /// Category of the failure.
    pub category: AssistantErrorCategory,
}

/// One item of a retrying stream.
#[derive(Debug, Clone, PartialEq)]
pub enum RetryItem {
    /// A raw event of the current attempt.
    Event(RawEvent),
    /// A retry is scheduled; events of the failed attempt that were already forwarded are void,
    /// and the next attempt starts again with `message_start`.
    Retrying(RetryNotice),
}

/// The failure that ended the request (C001-REQ-0224).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinalFailure {
    /// The last failure.
    pub failure: ModelFailure,
    /// Its error category (`errors.md` §3).
    pub category: AssistantErrorCategory,
    /// Retries made before it.
    pub retries: u32,
    /// Whether it was retryable and the retries ran out (rather than a final class, a failure
    /// after an emitted assistant message, or a cancellation).
    pub exhausted: bool,
}

impl FinalFailure {
    /// Whether overload persisted through the last retry: HTTP 529, or an SSE `overloaded_error`
    /// (treated as 529, C001-IF-014 §7), with the retries used up. The runtime then switches to
    /// the next fallback model (C001-REQ-0215).
    ///
    /// # Examples
    ///
    /// ```
    /// use oxigent_model::retry::FinalFailure;
    /// use oxigent_model::seam::ModelFailure;
    /// use oxigent_protocol::AssistantErrorCategory;
    ///
    /// let overloaded = FinalFailure {
    ///     failure: ModelFailure::Status {
    ///         status: 529, retry_after: None, error_type: None, message: String::new(),
    ///     },
    ///     category: AssistantErrorCategory::Overloaded,
    ///     retries: 10,
    ///     exhausted: true,
    /// };
    /// assert!(overloaded.is_overload_exhausted());
    /// ```
    #[must_use]
    pub fn is_overload_exhausted(&self) -> bool {
        self.exhausted
            && match &self.failure {
                ModelFailure::Status { status, .. } => *status == 529,
                ModelFailure::StreamError { error_type, .. } => error_type == "overloaded_error",
                _ => false,
            }
    }
}

impl fmt::Display for FinalFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let ModelFailure::Status { status, .. } = &self.failure
            && let Some(redirect) = ApiRedirect::from_status(*status)
        {
            return redirect.fmt(f);
        }
        self.failure.fmt(f)
    }
}

impl std::error::Error for FinalFailure {}

fn category_of_type(error_type: &str) -> Option<AssistantErrorCategory> {
    Some(match error_type {
        "authentication_error" | "permission_error" => AssistantErrorCategory::AuthenticationFailed,
        "billing_error" => AssistantErrorCategory::BillingError,
        "not_found_error" => AssistantErrorCategory::ModelNotFound,
        "invalid_request_error" | "request_too_large" => AssistantErrorCategory::InvalidRequest,
        "rate_limit_error" => AssistantErrorCategory::RateLimit,
        "overloaded_error" => AssistantErrorCategory::Overloaded,
        "api_error" => AssistantErrorCategory::ServerError,
        _ => return None,
    })
}

fn category_of_status(status: u16) -> AssistantErrorCategory {
    match status {
        401 | 403 => AssistantErrorCategory::AuthenticationFailed,
        402 => AssistantErrorCategory::BillingError,
        404 => AssistantErrorCategory::ModelNotFound,
        429 => AssistantErrorCategory::RateLimit,
        529 => AssistantErrorCategory::Overloaded,
        500..=599 => AssistantErrorCategory::ServerError,
        400..=499 => AssistantErrorCategory::InvalidRequest,
        _ => AssistantErrorCategory::Unknown,
    }
}

/// The error category of a failure (`errors.md` §3): the API error type decides first, the HTTP
/// status second; transport failures are `unknown`.
///
/// # Examples
///
/// ```
/// use oxigent_model::retry::category;
/// use oxigent_model::seam::ModelFailure;
/// use oxigent_protocol::AssistantErrorCategory;
///
/// let failure = ModelFailure::Status {
///     status: 500, retry_after: None,
///     error_type: Some("overloaded_error".to_owned()), message: String::new(),
/// };
/// assert_eq!(category(&failure), AssistantErrorCategory::Overloaded);
/// ```
#[must_use]
pub fn category(failure: &ModelFailure) -> AssistantErrorCategory {
    match failure {
        ModelFailure::Status {
            status, error_type, ..
        } => error_type
            .as_deref()
            .and_then(category_of_type)
            .unwrap_or_else(|| category_of_status(*status)),
        ModelFailure::StreamError { error_type, .. } => {
            category_of_type(error_type).unwrap_or(AssistantErrorCategory::Unknown)
        }
        _ => AssistantErrorCategory::Unknown,
    }
}

/// The delay a `retry-after` value asks for, capped at 60 s: delta-seconds or an HTTP date
/// (IMF-fixdate, `Sun, 06 Nov 1994 08:49:37 GMT`) relative to `now`. Any other form is ignored.
///
/// # Examples
///
/// ```
/// use std::time::{Duration, SystemTime};
/// use oxigent_model::retry::retry_after_delay;
///
/// assert_eq!(retry_after_delay("7", SystemTime::now()), Some(Duration::from_secs(7)));
/// assert_eq!(retry_after_delay("600", SystemTime::now()), Some(Duration::from_secs(60)));
/// assert_eq!(retry_after_delay("soon", SystemTime::now()), None);
/// ```
#[must_use]
pub fn retry_after_delay(value: &str, now: SystemTime) -> Option<Duration> {
    let value = value.trim();
    let delay = if !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()) {
        Duration::from_secs(value.parse::<u64>().unwrap_or(u64::MAX))
    } else {
        let at = parse_http_date(value)?;
        at.duration_since(now).unwrap_or(Duration::ZERO)
    };
    Some(delay.min(RETRY_AFTER_CAP))
}

/// Parses an IMF-fixdate (RFC 9110 §5.6.7).
fn parse_http_date(value: &str) -> Option<SystemTime> {
    // "Sun, 06 Nov 1994 08:49:37 GMT"
    let parts: Vec<&str> = value.split_whitespace().collect();
    let [weekday, day, month, year, time, "GMT"] = parts.as_slice() else {
        return None;
    };
    if !weekday.ends_with(',') {
        return None;
    }
    let day: u32 = day.parse().ok()?;
    let month = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ]
    .iter()
    .position(|m| m == month)? as u32
        + 1;
    let year: i64 = year.parse().ok()?;
    let hms: Vec<u64> = time
        .split(':')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    let [h, m, s] = hms.as_slice() else {
        return None;
    };
    if !(1..=31).contains(&day) || *h > 23 || *m > 59 || *s > 60 {
        return None;
    }
    // Days from the civil date (Howard Hinnant's algorithm).
    let (y, mo) = if month <= 2 {
        (year - 1, month + 9)
    } else {
        (year, month - 3)
    };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * i64::from(mo) + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let secs = days * 86_400 + i64::try_from(h * 3600 + m * 60 + s).ok()?;
    let secs = u64::try_from(secs).ok()?;
    UNIX_EPOCH.checked_add(Duration::from_secs(secs))
}

/// Jitter in `[0, 0.25]`, drawn per retry.
pub type Jitter = Box<dyn FnMut() -> f64 + Send>;

/// A small non-cryptographic jitter source (xorshift), seeded from the clock.
pub fn default_jitter() -> Jitter {
    let mut state = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0x9e37_79b9_7f4a_7c15, |d| d.as_nanos() as u64)
        | 1;
    Box::new(move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64 * 0.25
    })
}

struct Driver {
    client: Arc<dyn ModelClient>,
    request: ModelRequest,
    policy: RetryPolicy,
    cancel: CancellationToken,
    jitter: Jitter,
    retries: u32,
    current: Option<EventStream>,
    emitted: bool,
    wait: Option<Duration>,
    ready: VecDeque<Result<RetryItem, FinalFailure>>,
    done: bool,
}

impl Driver {
    fn finish(&mut self, failure: ModelFailure) {
        self.finish_with(failure, false);
    }

    fn finish_with(&mut self, failure: ModelFailure, exhausted: bool) {
        self.ready.push_back(Err(FinalFailure {
            category: category(&failure),
            failure,
            retries: self.retries,
            exhausted,
        }));
        self.done = true;
    }

    fn fail(&mut self, failure: ModelFailure) {
        self.current = None;
        let retryable = failure.class() == FailureClass::Retryable && !self.emitted;
        if !retryable {
            self.finish(failure);
            return;
        }
        if self.retries >= self.policy.max_retries {
            self.finish_with(failure, true);
            return;
        }
        self.retries += 1;
        let mut delay = self.policy.backoff(self.retries, (self.jitter)());
        if let ModelFailure::Status {
            retry_after: Some(value),
            ..
        } = &failure
            && let Some(floor) = retry_after_delay(value, SystemTime::now())
        {
            delay = delay.max(floor);
        }
        let error_status = match &failure {
            ModelFailure::Status { status, .. } => Some(*status),
            _ => None,
        };
        self.ready.push_back(Ok(RetryItem::Retrying(RetryNotice {
            attempt: self.retries,
            max_retries: self.policy.max_retries,
            delay,
            error_status,
            category: category(&failure),
        })));
        self.wait = Some(delay);
    }

    async fn step(&mut self) {
        if let Some(delay) = self.wait.take() {
            tokio::select! {
                biased;
                () = self.cancel.cancelled() => return self.finish(ModelFailure::Cancelled),
                () = tokio::time::sleep(delay) => {}
            }
        }
        match &mut self.current {
            None => {
                let result = {
                    let send = self.client.send(self.request.clone(), self.cancel.clone());
                    let attempt = tokio::time::timeout(self.policy.header_timeout, send);
                    tokio::pin!(attempt);
                    tokio::select! {
                        biased;
                        () = self.cancel.cancelled() => {
                            // The client sees the same token and ends on its own; the attempt is
                            // awaited, not dropped, so that a key-helper rerun inside it stops its
                            // process tree before the turn ends (C001-REQ-0243; Q-t145retry-01).
                            let _ = attempt.await;
                            Err(ModelFailure::Cancelled)
                        }
                        result = &mut attempt => result.unwrap_or(Err(ModelFailure::HeaderTimeout)),
                    }
                };
                match result {
                    Ok(stream) => self.current = Some(stream),
                    Err(failure) => self.fail(failure),
                }
            }
            Some(stream) => {
                let next = std::future::poll_fn(|cx| stream.as_mut().poll_next(cx)).await;
                match next {
                    Some(Ok(event)) => {
                        if event.event == "content_block_stop" {
                            self.emitted = true;
                        }
                        self.ready.push_back(Ok(RetryItem::Event(event)));
                    }
                    Some(Err(failure)) => self.fail(failure),
                    None => {
                        self.current = None;
                        self.done = true;
                    }
                }
            }
        }
    }
}

/// The stream of a request with retries.
pub type RetryStream =
    std::pin::Pin<Box<dyn Stream<Item = Result<RetryItem, FinalFailure>> + Send>>;

/// Sends `request` through `client` under `policy`, retrying per C001-IF-014 §7.
///
/// The stream yields the events of the attempt that succeeds, a [`RetryItem::Retrying`] notice
/// before each retry wait, and ends after the response or with one [`FinalFailure`]. Dropping it
/// drops the request in flight, which closes the connection (C001-NFR-002).
pub fn send_with_retry(
    client: Arc<dyn ModelClient>,
    request: ModelRequest,
    policy: RetryPolicy,
    cancel: CancellationToken,
    jitter: Jitter,
) -> RetryStream {
    let driver = Driver {
        client,
        request,
        policy,
        cancel,
        jitter,
        retries: 0,
        current: None,
        emitted: false,
        wait: None,
        ready: VecDeque::new(),
        done: false,
    };
    Box::pin(futures_util::stream::unfold(
        driver,
        |mut driver| async move {
            loop {
                if let Some(item) = driver.ready.pop_front() {
                    return Some((item, driver));
                }
                if driver.done {
                    return None;
                }
                driver.step().await;
            }
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_categories_follow_errors_md_section_3() {
        let status = |s: u16, t: Option<&str>| ModelFailure::Status {
            status: s,
            retry_after: None,
            error_type: t.map(str::to_owned),
            message: String::new(),
        };
        use AssistantErrorCategory as C;
        let cases = [
            (status(401, None), C::AuthenticationFailed),
            (status(403, None), C::AuthenticationFailed),
            (
                status(400, Some("permission_error")),
                C::AuthenticationFailed,
            ),
            (status(402, None), C::BillingError),
            (status(404, None), C::ModelNotFound),
            (status(400, None), C::InvalidRequest),
            (status(413, None), C::InvalidRequest),
            (status(418, None), C::InvalidRequest),
            (status(429, None), C::RateLimit),
            (status(529, None), C::Overloaded),
            (status(500, None), C::ServerError),
            (status(503, Some("overloaded_error")), C::Overloaded),
            (status(307, None), C::Unknown),
            (status(500, Some("future_error")), C::ServerError),
            (
                ModelFailure::StreamError {
                    error_type: "rate_limit_error".into(),
                    message: String::new(),
                },
                C::RateLimit,
            ),
            (
                ModelFailure::Connection {
                    message: String::new(),
                },
                C::Unknown,
            ),
            (ModelFailure::HeaderTimeout, C::Unknown),
            (
                ModelFailure::Unparseable {
                    message: String::new(),
                },
                C::Unknown,
            ),
        ];
        for (failure, expected) in cases {
            assert_eq!(category(&failure), expected, "{failure:?}");
        }
    }

    #[test]
    fn retry_after_seconds_dates_and_ignored_forms() {
        let now = UNIX_EPOCH + Duration::from_secs(784_111_747); // Sun, 06 Nov 1994 08:49:07 GMT
        assert_eq!(retry_after_delay("0", now), Some(Duration::ZERO));
        assert_eq!(
            retry_after_delay(" 12 ", now),
            Some(Duration::from_secs(12))
        );
        assert_eq!(retry_after_delay("61", now), Some(RETRY_AFTER_CAP));
        assert_eq!(
            retry_after_delay("Sun, 06 Nov 1994 08:49:37 GMT", now),
            Some(Duration::from_secs(30))
        );
        assert_eq!(
            retry_after_delay("Sun, 06 Nov 1994 09:49:37 GMT", now),
            Some(RETRY_AFTER_CAP)
        );
        assert_eq!(
            retry_after_delay("Sun, 06 Nov 1994 08:00:00 GMT", now),
            Some(Duration::ZERO),
            "a past date asks for no extra delay"
        );
        for ignored in [
            "",
            "-3",
            "1.5",
            "soon",
            "Sunday, 06-Nov-94 08:49:37 GMT",
            "06 Nov 1994",
        ] {
            assert_eq!(retry_after_delay(ignored, now), None, "{ignored:?}");
        }
    }

    #[test]
    fn retry_default_jitter_stays_in_range() {
        let mut jitter = default_jitter();
        for _ in 0..10_000 {
            let j = jitter();
            assert!((0.0..=0.25).contains(&j), "{j}");
        }
    }

    #[test]
    fn retry_final_failure_text_of_a_redirect_names_the_status() {
        let failure = FinalFailure {
            failure: ModelFailure::Status {
                status: 308,
                retry_after: None,
                error_type: None,
                message: String::new(),
            },
            category: AssistantErrorCategory::Unknown,
            retries: 0,
            exhausted: false,
        };
        assert_eq!(
            failure.to_string(),
            "Messages API answered HTTP 308 (redirect not followed); check the base URL"
        );
    }
}
