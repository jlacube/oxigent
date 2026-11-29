//! Permission callback (C001-IF-001 §8).
//!
//! Stub of C001-T-021: the `PermissionHandler` trait with the `decide` method of C001-IF-001 §8,
//! over a minimal [`PermissionRequest`]. No session calls it yet; C001-T-045 completes the request
//! (suggestions, blocked path, decision reason) and wires it into the permission engine.

use std::fmt;

use oxigent_protocol::{PermissionUpdate, SessionId};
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

/// A call to decide (stub: C001-T-045 adds suggestions, blocked path and decision reason).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct PermissionRequest {
    /// The tool.
    pub tool_name: String,
    /// The call input.
    pub input: Value,
    /// The `tool_use` block being decided.
    pub tool_use_id: String,
    /// The session.
    pub session_id: SessionId,
}

impl PermissionRequest {
    /// A request for one call.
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
            session_id,
        }
    }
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
