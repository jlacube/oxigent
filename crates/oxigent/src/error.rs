//! The public error enum (C001-IF-001 §13, C001-REQ-0144; codes of `errors.md` §1).
//!
//! Every error of the public API is an [`Error`]: `#[non_exhaustive]`, `Send`, `Sync` and
//! `'static`. Error text names options, models, tools, paths and session IDs, never secret values
//! (C001-NFR-003). Turn failures that are not start errors are reported in band, as result
//! messages (C001-REQ-0145).

use std::path::PathBuf;

use oxigent_protocol::{MessageId, ProtocolError, RuleParseError, SessionId};

/// Every error of the public API (C001-REQ-0144).
///
/// # Examples
///
/// ```
/// use oxigent::Error;
///
/// let error = Error::MissingCredential;
/// assert_eq!(error.code(), "ERR-AUTH-001");
/// assert!(error.to_string().starts_with("no credential found"));
/// ```
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// An option or setting is invalid (ERR-CFG-*).
    #[error("{0}")]
    Config(ConfigError),
    /// A user message rejected before any model request; it is not added to the session
    /// (C001-REQ-0153, ERR-INP-001).
    #[error("user message {message_id} rejected: {kind}")]
    InvalidInput {
        /// The rejected message.
        message_id: MessageId,
        /// Why it was rejected.
        kind: InvalidInputKind,
    },
    /// No credential source is set (ERR-AUTH-001).
    #[error(
        "no credential found; set an API key, a bearer token or a key helper (options), \
         ANTHROPIC_AUTH_TOKEN or ANTHROPIC_API_KEY, or apiKeyHelper in settings"
    )]
    MissingCredential,
    /// `bypassPermissions` was refused (ERR-PERM-001, ERR-PERM-002).
    #[error("{reason}")]
    BypassNotAllowed {
        /// Why.
        reason: BypassRefusal,
    },
    /// The session to resume or continue does not exist (ERR-SES-001).
    #[error("{}", not_found_text(session_id))]
    SessionNotFound {
        /// The ID as given; empty for a continue that found no session.
        session_id: String,
    },
    /// The session is held open elsewhere (ERR-SES-002).
    #[error("session {session_id} is in use by another query or process; fork it instead")]
    SessionInUse {
        /// The session.
        session_id: SessionId,
    },
    /// `send` or `interrupt` on a closed `Client` (ERR-SES-003).
    #[error("the session is closed")]
    SessionClosed,
    /// The transcript of the session to resume or fork cannot be read (ERR-SES-004).
    #[error("transcript {} is unreadable: {reason}", path.display())]
    TranscriptUnreadable {
        /// The transcript file.
        path: PathBuf,
        /// What is wrong with it.
        reason: String,
    },
    /// The storage directory or a transcript cannot be created or written (ERR-STO-001).
    #[error("cannot use {}: {source}", path.display())]
    Storage {
        /// The path.
        path: PathBuf,
        /// The I/O error.
        #[source]
        source: std::io::Error,
    },
    /// The query or session was cancelled (ERR-RUN-001).
    #[error("the query was cancelled")]
    Cancelled,
    /// Polled outside a tokio runtime (ERR-RUN-002, C001-CON-15).
    #[error("oxigent needs a tokio runtime with time and I/O enabled")]
    RuntimeUnavailable,
    /// A [`ProtocolError`] converted with `From` (ERR-INP-002), so that `?` carries it in an
    /// application function returning [`Error`]; no function of `oxigent` returns it itself
    /// (C001-IF-001 §13, Q-errscope-01).
    #[error("invalid message JSON: {}", .0.reason)]
    Protocol(ProtocolError),
    /// Semver probe of the downstream-compatibility suite C001-TC-001; never in a normal build.
    #[cfg(oxigent_semver_probe)]
    #[doc(hidden)]
    #[error("semver probe")]
    SemverProbe,
}

/// The text of [`Error::SessionNotFound`]: the resumed ID, or the continue that found nothing.
fn not_found_text(session_id: &str) -> String {
    if session_id.is_empty() {
        "no session to continue in the primary working directory".to_owned()
    } else {
        format!("session {session_id} not found")
    }
}

impl Error {
    /// The code of `errors.md`, for example `"ERR-SES-002"`.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Config(e) => e.kind.code(),
            Self::InvalidInput { .. } => "ERR-INP-001",
            Self::MissingCredential => "ERR-AUTH-001",
            Self::BypassNotAllowed {
                reason: BypassRefusal::NoOptIn,
            } => "ERR-PERM-001",
            Self::BypassNotAllowed {
                reason: BypassRefusal::RunningAsRoot,
            } => "ERR-PERM-002",
            Self::SessionNotFound { .. } => "ERR-SES-001",
            Self::SessionInUse { .. } => "ERR-SES-002",
            Self::SessionClosed => "ERR-SES-003",
            Self::TranscriptUnreadable { .. } => "ERR-SES-004",
            Self::Storage { .. } => "ERR-STO-001",
            Self::Cancelled => "ERR-RUN-001",
            Self::RuntimeUnavailable => "ERR-RUN-002",
            Self::Protocol(_) => "ERR-INP-002",
            #[cfg(oxigent_semver_probe)]
            Self::SemverProbe => "ERR-PROBE",
        }
    }
}

/// `Error::Protocol` (ERR-INP-002).
impl From<ProtocolError> for Error {
    fn from(e: ProtocolError) -> Self {
        Self::Protocol(e)
    }
}

/// `Error::Config` with option "permission_rule" and [`ConfigErrorKind::InvalidRule`] holding the
/// rule and the reason (ERR-CFG-011; C001-IF-001 §13, Q-errscope-01).
impl From<RuleParseError> for Error {
    fn from(e: RuleParseError) -> Self {
        Self::Config(ConfigError::new(
            "permission_rule",
            ConfigErrorKind::InvalidRule {
                rule: e.rule,
                reason: e.reason,
            },
        ))
    }
}

/// An invalid option or setting: the option's name and what is wrong.
///
/// # Examples
///
/// ```
/// use oxigent::{ConfigError, ConfigErrorKind};
///
/// let error = ConfigError::new("max_turns", ConfigErrorKind::InvalidMaxTurns);
/// assert_eq!(error.to_string(), "max_turns must be at least 1; leave it unset for no limit");
/// ```
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct ConfigError {
    /// The option, settings key or environment variable.
    pub option: String,
    /// What is wrong.
    pub kind: ConfigErrorKind,
}

impl ConfigError {
    /// An error of `kind` for `option`.
    #[must_use]
    pub fn new(option: impl Into<String>, kind: ConfigErrorKind) -> Self {
        Self {
            option: option.into(),
            kind,
        }
    }
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use ConfigErrorKind as K;
        let option = &self.option;
        match &self.kind {
            K::InvalidMaxTurns => {
                write!(
                    f,
                    "max_turns must be at least 1; leave it unset for no limit"
                )
            }
            K::InvalidBudget { value } => write!(
                f,
                "max_budget_usd must be a finite number greater than 0, got {value}"
            ),
            K::MissingPrice { model } => write!(
                f,
                "max_budget_usd needs a price for model {model}, which the model table does not list"
            ),
            K::DirectoryNotFound { path } => write!(
                f,
                "{option}: {} does not exist or is not a directory",
                path.display()
            ),
            K::DuplicateFallback { model } => {
                write!(
                    f,
                    "fallback model {model} repeats the model or another fallback"
                )
            }
            K::InvalidToolName { name } => {
                write!(f, "tool name {name} must match ^[a-zA-Z0-9_-]{{1,64}}$")
            }
            K::DuplicateToolName { name } => write!(f, "tool name {name} is registered twice"),
            K::ReservedToolName { name } => write!(f, "tool name {name} is a built-in tool name"),
            K::InvalidInputSchema { tool, reason } => {
                write!(f, "input schema of tool {tool} is invalid: {reason}")
            }
            K::UnknownTool { name } => write!(
                f,
                "unknown built-in tool {name}; known: Read, Write, Edit, Glob, Grep, Bash, WebFetch, WebSearch"
            ),
            K::InvalidRule { rule, reason } => {
                write!(f, "invalid permission rule {rule}: {reason}")
            }
            K::InvalidSettings { reason } => write!(f, "invalid settings: {reason}"),
            K::ConflictingSessionOptions => {
                write!(f, "continue_session and resume exclude each other")
            }
            K::ForkWithoutSession => write!(f, "fork_session needs continue_session or resume"),
            K::CompactionThresholdTooLow { value } => write!(
                f,
                "compaction_threshold must be at least 100000 tokens, got {value}"
            ),
            K::InvalidBaseUrl { url } => {
                write!(f, "{option}: {url} is not an absolute http or https URL")
            }
            K::UnsupportedPermissionMode { mode } => write!(
                f,
                "permission mode {mode} is not supported; use default, acceptEdits, dontAsk or bypassPermissions"
            ),
            K::InvalidRetryPolicy { reason } => write!(f, "invalid retry policy: {reason}"),
            K::InvalidThinkingBudget { value } => write!(
                f,
                "thinking budget must be at least 1024 tokens, got {value}"
            ),
            K::InvalidEnvName { name } => write!(f, "invalid environment variable entry {name}"),
            K::UnsupportedProxyValue => {
                write!(f, "{option}: the value is not an http or https URL")
            }
        }
    }
}

impl std::error::Error for ConfigError {}

/// What is wrong with an option (`errors.md` §1, ERR-CFG-001 to ERR-CFG-021).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum ConfigErrorKind {
    /// ERR-CFG-001.
    InvalidMaxTurns,
    /// ERR-CFG-002.
    InvalidBudget {
        /// The rejected budget.
        value: f64,
    },
    /// ERR-CFG-003.
    MissingPrice {
        /// The unpriced model.
        model: String,
    },
    /// ERR-CFG-004.
    DirectoryNotFound {
        /// The missing directory.
        path: PathBuf,
    },
    /// ERR-CFG-005.
    DuplicateFallback {
        /// The repeated model.
        model: String,
    },
    /// ERR-CFG-006.
    InvalidToolName {
        /// The name.
        name: String,
    },
    /// ERR-CFG-007.
    DuplicateToolName {
        /// The name.
        name: String,
    },
    /// ERR-CFG-008.
    ReservedToolName {
        /// The name.
        name: String,
    },
    /// ERR-CFG-009.
    InvalidInputSchema {
        /// The tool.
        tool: String,
        /// Why the schema is invalid.
        reason: String,
    },
    /// ERR-CFG-010.
    UnknownTool {
        /// The name.
        name: String,
    },
    /// ERR-CFG-011.
    InvalidRule {
        /// The rule as written.
        rule: String,
        /// Why it does not parse.
        reason: String,
    },
    /// ERR-CFG-012.
    InvalidSettings {
        /// What is wrong.
        reason: String,
    },
    /// ERR-CFG-013.
    ConflictingSessionOptions,
    /// ERR-CFG-014.
    ForkWithoutSession,
    /// ERR-CFG-015.
    CompactionThresholdTooLow {
        /// The rejected threshold.
        value: u64,
    },
    /// ERR-CFG-016.
    InvalidBaseUrl {
        /// The rejected URL.
        url: String,
    },
    /// ERR-CFG-017.
    UnsupportedPermissionMode {
        /// The mode as given.
        mode: String,
    },
    /// ERR-CFG-018.
    InvalidRetryPolicy {
        /// What is inconsistent.
        reason: String,
    },
    /// ERR-CFG-019.
    InvalidThinkingBudget {
        /// The rejected budget.
        value: u32,
    },
    /// ERR-CFG-020: the value is never stored.
    InvalidEnvName {
        /// The entry's name.
        name: String,
    },
    /// ERR-CFG-021, C001-IF-014 §2: [`ConfigError::option`] holds the proxy variable's name as
    /// set (for example `https_proxy`); the value is never stored, because it can hold
    /// credentials.
    UnsupportedProxyValue,
}

impl ConfigErrorKind {
    /// The code of `errors.md`.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidMaxTurns => "ERR-CFG-001",
            Self::InvalidBudget { .. } => "ERR-CFG-002",
            Self::MissingPrice { .. } => "ERR-CFG-003",
            Self::DirectoryNotFound { .. } => "ERR-CFG-004",
            Self::DuplicateFallback { .. } => "ERR-CFG-005",
            Self::InvalidToolName { .. } => "ERR-CFG-006",
            Self::DuplicateToolName { .. } => "ERR-CFG-007",
            Self::ReservedToolName { .. } => "ERR-CFG-008",
            Self::InvalidInputSchema { .. } => "ERR-CFG-009",
            Self::UnknownTool { .. } => "ERR-CFG-010",
            Self::InvalidRule { .. } => "ERR-CFG-011",
            Self::InvalidSettings { .. } => "ERR-CFG-012",
            Self::ConflictingSessionOptions => "ERR-CFG-013",
            Self::ForkWithoutSession => "ERR-CFG-014",
            Self::CompactionThresholdTooLow { .. } => "ERR-CFG-015",
            Self::InvalidBaseUrl { .. } => "ERR-CFG-016",
            Self::UnsupportedPermissionMode { .. } => "ERR-CFG-017",
            Self::InvalidRetryPolicy { .. } => "ERR-CFG-018",
            Self::InvalidThinkingBudget { .. } => "ERR-CFG-019",
            Self::InvalidEnvName { .. } => "ERR-CFG-020",
            Self::UnsupportedProxyValue => "ERR-CFG-021",
        }
    }
}

/// Why `bypassPermissions` was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BypassRefusal {
    /// ERR-PERM-001: no explicit bypass opt-in.
    NoOptIn,
    /// ERR-PERM-002: running with effective user ID 0.
    RunningAsRoot,
}

impl std::fmt::Display for BypassRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoOptIn => f.write_str("bypassPermissions needs the explicit bypass opt-in"),
            Self::RunningAsRoot => f.write_str("bypassPermissions is refused for the root user"),
        }
    }
}

/// Why a user message was rejected (C001-REQ-0153). `block` is the 0-based index of the image
/// among the message's content blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum InvalidInputKind {
    /// The image data is empty.
    EmptyImageData {
        /// The block index.
        block: usize,
    },
    /// The image data is not valid base64.
    InvalidImageBase64 {
        /// The block index.
        block: usize,
    },
}

impl std::fmt::Display for InvalidInputKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyImageData { block } => write!(f, "image block {block} has empty data"),
            Self::InvalidImageBase64 { block } => {
                write!(f, "image block {block} is not valid base64")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_error_send_sync_static<E: std::error::Error + Send + Sync + 'static>() {}

    #[test]
    fn error_has_the_required_traits() {
        // C001-TS-01086 (compile-time check).
        is_error_send_sync_static::<Error>();
        is_error_send_sync_static::<ConfigError>();
    }

    #[test]
    fn a_protocol_error_converts_into_error_protocol() {
        // C001-IF-001 §13, ERR-INP-002 (Q-errscope-01, defect D-003).
        fn parse(value: serde_json::Value) -> Result<oxigent_protocol::Message, Error> {
            Ok(oxigent_protocol::Message::from_json(value)?)
        }
        let protocol = oxigent_protocol::Message::from_json(serde_json::json!([1, 2]))
            .expect_err("not a message");
        let error = parse(serde_json::json!([1, 2])).expect_err("not a message");
        assert!(
            matches!(&error, Error::Protocol(e) if *e == protocol),
            "{error:?}"
        );
        assert_eq!(error.code(), "ERR-INP-002");
        assert_eq!(
            error.to_string(),
            format!("invalid message JSON: {}", protocol.reason)
        );
        is_error_send_sync_static::<Error>();
    }

    #[test]
    fn error_codes_and_texts_follow_errors_md() {
        let cases: Vec<(Error, &str, &str)> = vec![
            (
                Error::MissingCredential,
                "ERR-AUTH-001",
                "no credential found; set an API key",
            ),
            (
                Error::BypassNotAllowed {
                    reason: BypassRefusal::NoOptIn,
                },
                "ERR-PERM-001",
                "bypassPermissions needs the explicit bypass opt-in",
            ),
            (
                Error::BypassNotAllowed {
                    reason: BypassRefusal::RunningAsRoot,
                },
                "ERR-PERM-002",
                "bypassPermissions is refused for the root user",
            ),
            (
                Error::SessionNotFound {
                    session_id: "abc".into(),
                },
                "ERR-SES-001",
                "session abc not found",
            ),
            (Error::SessionClosed, "ERR-SES-003", "the session is closed"),
            (
                Error::TranscriptUnreadable {
                    path: "t.jsonl".into(),
                    reason: "bad line 3".into(),
                },
                "ERR-SES-004",
                "transcript t.jsonl is unreadable: bad line 3",
            ),
            (
                Error::Storage {
                    path: "/x".into(),
                    source: std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied"),
                },
                "ERR-STO-001",
                "cannot use /x: denied",
            ),
            (Error::Cancelled, "ERR-RUN-001", "the query was cancelled"),
            (
                Error::RuntimeUnavailable,
                "ERR-RUN-002",
                "oxigent needs a tokio runtime with time and I/O enabled",
            ),
            (
                Error::InvalidInput {
                    message_id: MessageId::new_random(),
                    kind: InvalidInputKind::InvalidImageBase64 { block: 2 },
                },
                "ERR-INP-001",
                "rejected: image block 2 is not valid base64",
            ),
            (
                Error::Config(ConfigError::new(
                    "https_proxy",
                    ConfigErrorKind::UnsupportedProxyValue,
                )),
                "ERR-CFG-021",
                "https_proxy: the value is not an http or https URL",
            ),
            (
                Error::Config(ConfigError::new(
                    "base_url",
                    ConfigErrorKind::InvalidBaseUrl { url: "/v1".into() },
                )),
                "ERR-CFG-016",
                "base_url: /v1 is not an absolute http or https URL",
            ),
        ];
        for (error, code, text) in cases {
            assert_eq!(error.code(), code);
            assert!(error.to_string().contains(text), "{error}");
        }
        let storage = Error::Storage {
            path: "/x".into(),
            source: std::io::Error::other("io"),
        };
        assert!(std::error::Error::source(&storage).is_some());
    }

    #[test]
    fn error_config_kinds_have_distinct_codes() {
        let kinds = [
            ConfigErrorKind::InvalidMaxTurns,
            ConfigErrorKind::InvalidBudget { value: 0.0 },
            ConfigErrorKind::MissingPrice { model: "m".into() },
            ConfigErrorKind::DirectoryNotFound { path: "/d".into() },
            ConfigErrorKind::DuplicateFallback { model: "m".into() },
            ConfigErrorKind::InvalidToolName { name: "n".into() },
            ConfigErrorKind::DuplicateToolName { name: "n".into() },
            ConfigErrorKind::ReservedToolName { name: "n".into() },
            ConfigErrorKind::InvalidInputSchema {
                tool: "t".into(),
                reason: "r".into(),
            },
            ConfigErrorKind::UnknownTool { name: "n".into() },
            ConfigErrorKind::InvalidRule {
                rule: "r".into(),
                reason: "x".into(),
            },
            ConfigErrorKind::InvalidSettings { reason: "r".into() },
            ConfigErrorKind::ConflictingSessionOptions,
            ConfigErrorKind::ForkWithoutSession,
            ConfigErrorKind::CompactionThresholdTooLow { value: 5 },
            ConfigErrorKind::InvalidBaseUrl { url: "u".into() },
            ConfigErrorKind::UnsupportedPermissionMode {
                mode: "plan".into(),
            },
            ConfigErrorKind::InvalidRetryPolicy { reason: "r".into() },
            ConfigErrorKind::InvalidThinkingBudget { value: 5 },
            ConfigErrorKind::InvalidEnvName { name: "A=B".into() },
            ConfigErrorKind::UnsupportedProxyValue,
        ];
        let codes: std::collections::BTreeSet<&str> =
            kinds.iter().map(ConfigErrorKind::code).collect();
        assert_eq!(codes.len(), 21);
        for kind in kinds {
            let text = ConfigError::new("opt", kind).to_string();
            assert!(!text.is_empty());
        }
    }
}
