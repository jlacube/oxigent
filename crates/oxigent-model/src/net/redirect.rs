//! Redirect rule (C001-REQ-0241, C001-IF-014 §2 "Redirects" and §7; Q-apiredirect-01).
//!
//! The model client follows no redirect, for every Messages API request, the summary request and
//! the secondary requests of the web tools included. C001-T-013 builds its client with
//! [`policy`]; a 300 to 399 answer becomes [`ApiRedirect`] (ERR-API-009), which is never retried
//! (C001-T-015).

use std::fmt;

/// The redirect policy of every model request: none.
#[must_use]
pub fn policy() -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::none()
}

/// ERR-API-009: the Messages API answered with a redirect status, which is not followed.
///
/// Category `unknown`; never retried; `api_error_status` stays absent, as for every status below
/// 400 (C001-REQ-0225).
///
/// # Examples
///
/// ```
/// use oxigent_model::net::redirect::ApiRedirect;
///
/// let error = ApiRedirect::from_status(307).expect("a redirect status");
/// assert_eq!(
///     error.to_string(),
///     "Messages API answered HTTP 307 (redirect not followed); check the base URL"
/// );
/// assert!(ApiRedirect::from_status(200).is_none());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApiRedirect {
    status: u16,
}

impl ApiRedirect {
    /// The stable error code.
    pub const CODE: &'static str = "ERR-API-009";
    /// The error category (`errors.md` §3).
    pub const CATEGORY: &'static str = "unknown";

    /// The error for a status from 300 to 399, `None` for any other status.
    #[must_use]
    pub fn from_status(status: u16) -> Option<Self> {
        (300..=399).contains(&status).then_some(Self { status })
    }

    /// The HTTP status of the answer.
    #[must_use]
    pub fn status(&self) -> u16 {
        self.status
    }

    /// Always false (C001-IF-014 §7).
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        false
    }
}

impl fmt::Display for ApiRedirect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Messages API answered HTTP {} (redirect not followed); check the base URL",
            self.status
        )
    }
}

impl std::error::Error for ApiRedirect {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redirect_statuses_map_to_err_api_009() {
        for status in [300, 301, 302, 303, 307, 308, 399] {
            let error = ApiRedirect::from_status(status).expect("redirect");
            assert_eq!(error.status(), status);
            assert!(!error.is_retryable());
            assert!(
                error.to_string().contains(&format!("HTTP {status} ")),
                "{error}"
            );
            assert_eq!(ApiRedirect::CODE, "ERR-API-009");
            assert_eq!(ApiRedirect::CATEGORY, "unknown");
        }
        for status in [200, 204, 299, 400, 404, 429, 500] {
            assert!(ApiRedirect::from_status(status).is_none(), "{status}");
        }
    }

    #[test]
    fn redirect_policy_is_none() {
        assert_eq!(
            format!("{:?}", policy()),
            format!("{:?}", reqwest::redirect::Policy::none())
        );
    }
}
