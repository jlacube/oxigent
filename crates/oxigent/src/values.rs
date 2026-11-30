//! Public value types of the options (C001-IF-001 §4 to §6): `Secret`, `Thinking`, `Effort`,
//! `RetryPolicy` and `SystemPrompt`. They are the facade's own types; the runtime crates have their
//! twins, so no implementation-crate type appears in the public API (C001-CON-12).

use std::fmt;
use std::time::Duration;

/// A secret string: `Debug` and `Display` print `[redacted]` (C001-NFR-003).
///
/// # Examples
///
/// ```
/// use oxigent::Secret;
///
/// let key = Secret::from("sk-ant-secret");
/// assert_eq!(format!("{key:?} {key}"), "[redacted] [redacted]");
/// ```
#[derive(Clone)]
pub struct Secret {
    inner: oxigent_core::secret::Secret,
}

impl Secret {
    pub(crate) fn runtime(&self) -> &oxigent_core::secret::Secret {
        &self.inner
    }
}

impl From<String> for Secret {
    fn from(s: String) -> Self {
        Self {
            inner: oxigent_core::secret::Secret::from(s),
        }
    }
}

impl From<&str> for Secret {
    fn from(s: &str) -> Self {
        Self::from(s.to_owned())
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

impl fmt::Display for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

/// The thinking mode (C001-REQ-0216). Unset: adaptive where the model table offers it
/// (C001-REQ-0217). `Enabled` needs `budget_tokens` of at least 1024, else ERR-CFG-019.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Thinking {
    /// Adaptive thinking.
    Adaptive,
    /// Thinking with a token budget.
    Enabled {
        /// The budget, at least 1024.
        budget_tokens: u32,
    },
    /// No thinking.
    Disabled,
}

impl Thinking {
    pub(crate) fn runtime(self) -> oxigent_model::request::Thinking {
        use oxigent_model::request::Thinking as T;
        match self {
            Self::Adaptive => T::Adaptive,
            Self::Enabled { budget_tokens } => T::Enabled { budget_tokens },
            Self::Disabled => T::Disabled,
        }
    }
}

/// The effort level (C001-REQ-0218).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Effort {
    /// `low`.
    Low,
    /// `medium`.
    Medium,
    /// `high`.
    High,
    /// `xhigh`.
    XHigh,
    /// `max`.
    Max,
}

impl Effort {
    pub(crate) fn runtime(self) -> oxigent_model::table::Effort {
        use oxigent_model::table::Effort as E;
        match self {
            Self::Low => E::Low,
            Self::Medium => E::Medium,
            Self::High => E::High,
            Self::XHigh => E::Xhigh,
            Self::Max => E::Max,
        }
    }
}

/// The retry policy (C001-REQ-0223). `Default` holds the Q-retry-01 values: 10 retries, backoff
/// 1 s doubling to at most 32 s, header timeout 60 s. `build()` rejects `max_backoff <
/// initial_backoff` and a zero `header_timeout` (ERR-CFG-018).
///
/// # Examples
///
/// ```
/// use std::time::Duration;
/// use oxigent::RetryPolicy;
///
/// let policy = RetryPolicy::default().with_max_retries(3);
/// assert_eq!(policy.max_retries, 3);
/// assert_eq!(policy.header_timeout, Duration::from_secs(60));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RetryPolicy {
    /// Most retries after the first attempt; 0 turns retries off.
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
        let runtime = oxigent_model::policy::RetryPolicy::default();
        Self {
            max_retries: runtime.max_retries,
            initial_backoff: runtime.initial_backoff,
            max_backoff: runtime.max_backoff,
            header_timeout: runtime.header_timeout,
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

    pub(crate) fn runtime(self) -> oxigent_model::policy::RetryPolicy {
        oxigent_model::policy::RetryPolicy::default()
            .with_max_retries(self.max_retries)
            .with_backoff(self.initial_backoff, self.max_backoff)
            .with_header_timeout(self.header_timeout)
    }
}

/// The system prompt. Unset: the base prompt (C001-REQ-1104).
///
/// # Examples
///
/// ```
/// use oxigent::SystemPrompt;
///
/// assert_eq!(SystemPrompt::preset(), SystemPrompt::Preset { append: None });
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SystemPrompt {
    /// Sent unchanged (C001-REQ-1101).
    Custom(String),
    /// The preset prompt, optional appended text, environment block last (C001-REQ-1102,
    /// C001-REQ-1103).
    Preset {
        /// Text appended to the preset.
        append: Option<String>,
    },
}

impl SystemPrompt {
    /// The preset prompt.
    #[must_use]
    pub fn preset() -> Self {
        Self::Preset { append: None }
    }

    /// The preset prompt with appended text.
    #[must_use]
    pub fn preset_with_append(text: impl Into<String>) -> Self {
        Self::Preset {
            append: Some(text.into()),
        }
    }
}
