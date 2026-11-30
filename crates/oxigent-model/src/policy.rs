//! Retry policy (C001-IF-001 §4, C001-REQ-0223, C001-REQ-0235).

use std::fmt;
use std::time::Duration;

/// The retry policy of a session. `Default` holds the Q-retry-01 values: 10 retries, backoff
/// 1 s doubling to at most 32 s, header timeout 60 s.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
/// use oxigent_model::policy::RetryPolicy;
///
/// let policy = RetryPolicy::default().with_max_retries(3);
/// assert_eq!(policy.max_retries, 3);
/// assert!(policy.with_backoff(Duration::from_secs(5), Duration::from_secs(1)).validate().is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    /// Most retries after the first attempt.
    pub max_retries: u32,
    /// Backoff before the first retry.
    pub initial_backoff: Duration,
    /// Cap of the computed backoff.
    pub max_backoff: Duration,
    /// Longest wait for response headers.
    pub header_timeout: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 10,
            initial_backoff: Duration::from_secs(1),
            max_backoff: Duration::from_secs(32),
            header_timeout: Duration::from_secs(60),
        }
    }
}

impl RetryPolicy {
    /// With another retry limit.
    #[must_use]
    pub fn with_max_retries(mut self, n: u32) -> Self {
        self.max_retries = n;
        self
    }

    /// With another initial backoff and cap.
    #[must_use]
    pub fn with_backoff(mut self, initial: Duration, max: Duration) -> Self {
        self.initial_backoff = initial;
        self.max_backoff = max;
        self
    }

    /// With another header timeout.
    #[must_use]
    pub fn with_header_timeout(mut self, timeout: Duration) -> Self {
        self.header_timeout = timeout;
        self
    }

    /// Checks the policy at options validation (C001-REQ-0235).
    ///
    /// # Errors
    ///
    /// ERR-CFG-018 when `max_backoff < initial_backoff` or `header_timeout` is zero.
    pub fn validate(&self) -> Result<(), InvalidRetryPolicy> {
        if self.max_backoff < self.initial_backoff {
            return Err(InvalidRetryPolicy {
                reason: format!(
                    "maximum backoff {:?} is shorter than initial backoff {:?}",
                    self.max_backoff, self.initial_backoff
                ),
            });
        }
        if self.header_timeout.is_zero() {
            return Err(InvalidRetryPolicy {
                reason: "header timeout is 0".to_owned(),
            });
        }
        Ok(())
    }

    /// The backoff before retry `n` (from 1) with jitter `j` in `[0, 0.25]`:
    /// `min(max_backoff, initial_backoff × 2^(n−1) × (1 + j))` (C001-IF-001 §4).
    #[must_use]
    pub fn backoff(&self, n: u32, jitter: f64) -> Duration {
        let j = jitter.clamp(0.0, 0.25);
        let exponent = i32::try_from(n.saturating_sub(1).min(62)).unwrap_or(62);
        let seconds = self.initial_backoff.as_secs_f64() * 2f64.powi(exponent) * (1.0 + j);
        let cap = self.max_backoff.as_secs_f64();
        Duration::try_from_secs_f64(seconds.min(cap)).unwrap_or(self.max_backoff)
    }
}

/// ERR-CFG-018: an inconsistent retry policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidRetryPolicy {
    /// What is inconsistent.
    pub reason: String,
}

impl InvalidRetryPolicy {
    /// The stable error code.
    pub const CODE: &'static str = "ERR-CFG-018";
}

impl fmt::Display for InvalidRetryPolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid retry policy: {}", self.reason)
    }
}

impl std::error::Error for InvalidRetryPolicy {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_defaults_are_the_q_retry_01_values() {
        let p = RetryPolicy::default();
        assert_eq!(p.max_retries, 10);
        assert_eq!(p.initial_backoff, Duration::from_secs(1));
        assert_eq!(p.max_backoff, Duration::from_secs(32));
        assert_eq!(p.header_timeout, Duration::from_secs(60));
        assert!(p.validate().is_ok());
    }

    #[test]
    fn policy_validation_rejects_inconsistent_values() {
        let short_cap = RetryPolicy::default()
            .with_backoff(Duration::from_secs(2), Duration::from_secs(1))
            .validate()
            .expect_err("cap below initial");
        assert!(short_cap.to_string().starts_with("invalid retry policy: "));
        assert_eq!(InvalidRetryPolicy::CODE, "ERR-CFG-018");
        assert!(
            RetryPolicy::default()
                .with_header_timeout(Duration::ZERO)
                .validate()
                .is_err()
        );
        assert!(
            RetryPolicy::default()
                .with_backoff(Duration::from_secs(1), Duration::from_secs(1))
                .with_max_retries(0)
                .validate()
                .is_ok()
        );
    }

    #[test]
    fn policy_backoff_doubles_adds_jitter_and_stays_within_the_cap() {
        let p = RetryPolicy::default();
        assert_eq!(p.backoff(1, 0.0), Duration::from_secs(1));
        assert_eq!(p.backoff(2, 0.0), Duration::from_secs(2));
        assert_eq!(p.backoff(3, 0.25), Duration::from_secs(5));
        assert_eq!(p.backoff(6, 0.0), Duration::from_secs(32));
        assert_eq!(
            p.backoff(6, 0.25),
            Duration::from_secs(32),
            "jitter stays under the cap"
        );
        assert_eq!(p.backoff(100, 0.1), Duration::from_secs(32));
        for n in 1..=12 {
            for j in [0.0, 0.1, 0.25, 0.9, -1.0] {
                assert!(p.backoff(n, j) <= p.max_backoff);
                assert!(p.backoff(n, j) >= p.backoff(n, 0.0));
            }
        }
    }
}
