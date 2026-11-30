//! The internal permission gate of tool dispatch (C001-T-022).
//!
//! Dispatch asks a [`PermissionGate`] before every call (C001-REQ-0305). The gate of a session is
//! the permission engine of C001-T-043 ([`super::engine::PermissionEngine`]), which replaced the
//! interim gate of C001-T-022; [`AllowAll`] serves dispatch tests.

use std::sync::Arc;

use oxigent_model::seam::BoxFuture;
use oxigent_protocol::SessionId;
use serde_json::Value;

/// The call a gate decides.
#[derive(Debug, Clone, PartialEq)]
pub struct GateRequest {
    /// The tool.
    pub tool_name: String,
    /// The validated input.
    pub input: Value,
    /// The `tool_use` block.
    pub tool_use_id: String,
    /// The session.
    pub session_id: SessionId,
}

/// A gate's answer.
#[derive(Debug, Clone, PartialEq)]
pub enum GateDecision {
    /// Run the call, with a replacement input when given.
    Allow {
        /// The replacement input; validated again before the call runs (C001-REQ-0751).
        updated_input: Option<Value>,
    },
    /// Refuse the call.
    Deny {
        /// The reason, shown after `Permission denied: `.
        message: String,
        /// Whether the turn is interrupted too.
        interrupt: bool,
    },
}

/// Decides each tool call.
pub trait PermissionGate: Send + Sync {
    /// Decides one call.
    fn check(&self, request: GateRequest) -> BoxFuture<'static, GateDecision>;
}

/// The permission callback as the engine calls it at the ask outcome; an `Err` never approves
/// (C001-REQ-0756).
pub type GateCallback =
    Arc<dyn Fn(GateRequest) -> BoxFuture<'static, Result<GateDecision, String>> + Send + Sync>;

/// A gate that allows every call; for tests of dispatch.
///
/// # Examples
///
/// ```
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() {
/// use oxigent_core::permission::gate::{AllowAll, GateDecision, GateRequest, PermissionGate};
/// use oxigent_protocol::SessionId;
///
/// let request = GateRequest {
///     tool_name: "Bash".into(),
///     input: serde_json::json!({}),
///     tool_use_id: "t1".into(),
///     session_id: SessionId::new_random(),
/// };
/// assert!(matches!(AllowAll.check(request).await, GateDecision::Allow { .. }));
/// # }
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct AllowAll;

impl PermissionGate for AllowAll {
    fn check(&self, _request: GateRequest) -> BoxFuture<'static, GateDecision> {
        Box::pin(async {
            GateDecision::Allow {
                updated_input: None,
            }
        })
    }
}
