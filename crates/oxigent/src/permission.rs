//! Permission callback (C001-IF-001 §8; C001-T-045).
//!
//! The permission engine calls the [`PermissionHandler`] at the ask outcome, never in `dontAsk`,
//! with the call and its context: the suggested updates, the blocked path and the decision reason
//! (C001-REQ-0748). It waits without a time limit (C001-REQ-0754); an error or a panic of the
//! handler denies the call with its text (C001-REQ-0756).

use std::fmt;
use std::path::PathBuf;

use oxigent_protocol::{PermissionRule, PermissionUpdate, SessionId};
use serde_json::Value;

use crate::tool::BoxFuture;

/// The permission callback (C001-REQ-0748). Called only at the ask outcome, never in `dontAsk`.
///
/// Any `Fn(PermissionRequest) -> impl Future<Output = Result<PermissionDecision, HandlerError>>`
/// closure is a handler.
pub trait PermissionHandler: Send + Sync + 'static {
    /// Decides one call.
    fn decide(
        &self,
        request: PermissionRequest,
    ) -> BoxFuture<'static, Result<PermissionDecision, HandlerError>>;
}

impl<F, Fut> PermissionHandler for F
where
    F: Fn(PermissionRequest) -> Fut + Send + Sync + 'static,
    Fut: std::future::Future<Output = Result<PermissionDecision, HandlerError>> + Send + 'static,
{
    fn decide(
        &self,
        request: PermissionRequest,
    ) -> BoxFuture<'static, Result<PermissionDecision, HandlerError>> {
        Box::pin(self(request))
    }
}

/// A call to decide, with its context (C001-REQ-0748).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct PermissionRequest {
    /// The tool.
    pub tool_name: String,
    /// The call input.
    pub input: Value,
    /// The `tool_use` block being decided.
    pub tool_use_id: String,
    /// At least one update that would approve the same call if applied (C001-REQ-0749,
    /// C001-IF-011 §9), except for the calls that requirement excludes: empty when
    /// `decision_reason` is `AskRule` or `ProtectedPath` (C001-REQ-0772), when a rule of the
    /// update has no text form that parses back to the same rule, for example because a path or
    /// Bash matching text it names holds unbalanced parentheses (C001-IF-011 §9 "Rules that
    /// cannot be written"), and for the excluded Bash calls as C001-IF-011 §9 "Excluded Bash
    /// calls" states.
    ///
    /// Each rule is the narrowest allow rule for the call's own target, destination `Session`,
    /// with a rule for each form of a path whose forms differ (C001-IF-011 §9 "Both forms"). For
    /// a Bash call the update holds a `Bash` rule for each subcommand not yet approved, which for
    /// a subcommand that keeps its leading assignments is its whole text, matched exactly
    /// (C001-IF-011 §4.3), and for an evaluating construct or subcommand (C001-IF-011 §4.2) its
    /// matching text, matched exactly; then a `Read` or `Edit` rule for each redirection or `tee`
    /// target that asked, a relative target getting one rule per directory the shell can be in
    /// (C001-IF-011 §5 "Directory changes", §9 "Bash suggestions"), so one update can name rules
    /// of several tools.
    pub suggestions: Vec<PermissionUpdate>,
    /// The path that blocked the call: a protected path or one outside the working directories.
    pub blocked_path: Option<PathBuf>,
    /// Why the call needs approval.
    pub decision_reason: DecisionReason,
    /// The session.
    pub session_id: SessionId,
}

impl PermissionRequest {
    /// A request for one call with an empty context (no suggestion, no blocked path,
    /// [`DecisionReason::NoMatchingRule`]); for handler tests.
    #[must_use]
    pub fn new(
        tool_name: impl Into<String>,
        input: Value,
        tool_use_id: impl Into<String>,
        session_id: SessionId,
    ) -> Self {
        Self {
            tool_name: tool_name.into(),
            input,
            tool_use_id: tool_use_id.into(),
            suggestions: Vec::new(),
            blocked_path: None,
            decision_reason: DecisionReason::NoMatchingRule,
            session_id,
        }
    }
}

/// Why a call reached the permission handler (C001-IF-001 §8).
///
/// # Examples
///
/// ```
/// use oxigent::DecisionReason;
///
/// let reason = DecisionReason::ProtectedPath { path: "/work/proj/.git/config".into() };
/// assert_ne!(reason, DecisionReason::NoMatchingRule);
/// ```
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum DecisionReason {
    /// An ask rule matched.
    AskRule {
        /// The rule.
        rule: PermissionRule,
    },
    /// A write to a protected path (C001-REQ-0741).
    ProtectedPath {
        /// The path.
        path: PathBuf,
    },
    /// A path outside the working directories.
    OutsideWorkingDirectories {
        /// The path.
        path: PathBuf,
    },
    /// A Bash command that does not parse (C001-REQ-0729).
    UnparseableCommand,
    /// A network call (C001-REQ-0735).
    NetworkCall,
    /// No rule, mode or built-in approval settled the call.
    NoMatchingRule,
}

/// The handler's answer (C001-REQ-0750 to C001-REQ-0753).
///
/// # Examples
///
/// ```
/// use oxigent::PermissionDecision;
///
/// assert!(matches!(PermissionDecision::allow(), PermissionDecision::Allow { .. }));
/// assert_eq!(
///     PermissionDecision::deny_and_interrupt("stop"),
///     PermissionDecision::Deny { message: "stop".to_owned(), interrupt: true }
/// );
/// ```
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum PermissionDecision {
    /// Run the call, optionally with a changed input and permission updates.
    Allow {
        /// A replacement input, validated against the tool's schema (C001-REQ-0751).
        updated_input: Option<Value>,
        /// Updates, each on the layer of its destination (C001-REQ-0769).
        updates: Vec<PermissionUpdate>,
    },
    /// Refuse the call.
    Deny {
        /// Why; sent to the model.
        message: String,
        /// Whether the turn is interrupted too.
        interrupt: bool,
    },
}

impl PermissionDecision {
    /// Allow as asked.
    #[must_use]
    pub fn allow() -> Self {
        Self::Allow {
            updated_input: None,
            updates: Vec::new(),
        }
    }

    /// Allow and apply `updates`.
    #[must_use]
    pub fn allow_with_updates(updates: Vec<PermissionUpdate>) -> Self {
        Self::Allow {
            updated_input: None,
            updates,
        }
    }

    /// Deny with a message.
    #[must_use]
    pub fn deny(message: impl Into<String>) -> Self {
        Self::Deny {
            message: message.into(),
            interrupt: false,
        }
    }

    /// Deny and interrupt the turn.
    #[must_use]
    pub fn deny_and_interrupt(message: impl Into<String>) -> Self {
        Self::Deny {
            message: message.into(),
            interrupt: true,
        }
    }
}

/// The error of a permission or trust handler; it never approves or trusts (C001-REQ-0756,
/// C001-REQ-0832).
///
/// # Examples
///
/// ```
/// use oxigent::HandlerError;
///
/// assert_eq!(HandlerError::new("service down").to_string(), "service down");
/// let from_io: HandlerError = std::io::Error::other("io").into();
/// assert_eq!(from_io.to_string(), "io");
/// ```
#[derive(Debug)]
pub struct HandlerError {
    message: String,
}

impl HandlerError {
    /// An error with this text.
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl<E: std::error::Error + Send + Sync + 'static> From<E> for HandlerError {
    fn from(e: E) -> Self {
        Self::new(e.to_string())
    }
}

impl fmt::Display for HandlerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
