//! The internal permission gate of tool dispatch (C001-T-022).
//!
//! Dispatch asks a [`PermissionGate`] before every call (C001-REQ-0305). The gate of a session is
//! the permission engine of C001-T-043 ([`super::engine::PermissionEngine`]), which replaced the
//! interim gate of C001-T-022; [`AllowAll`] serves dispatch tests.

use std::path::PathBuf;
use std::sync::Arc;

use oxigent_model::seam::BoxFuture;
use oxigent_protocol::{PermissionMode, PermissionRule, PermissionUpdate, SessionId};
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
    /// The directory a Bash command starts in: the Bash tool's session directory (C001-IF-011 §5
    /// "Directory changes" item 1; defect D-026); `None` for other tools, and then the primary
    /// working directory applies.
    pub start_dir: Option<std::path::PathBuf>,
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

    /// The mode a callback answer set since the last call, if it changed (a set-mode update,
    /// C001-REQ-0712): the session announces it with a status message.
    fn take_mode_change(&self) -> Option<PermissionMode> {
        None
    }
}

/// Why a call reached the ask outcome (C001-IF-001 §8 `DecisionReason`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AskReason {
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
    /// No step approved the call.
    NoMatchingRule,
}

/// The context the callback receives with the call (C001-REQ-0748).
#[derive(Debug, Clone, PartialEq)]
pub struct AskContext {
    /// Why the call needs approval.
    pub reason: AskReason,
    /// The same reason as text, for denial messages.
    pub message: String,
    /// The path that blocked the call, when there is one.
    pub blocked_path: Option<PathBuf>,
    /// Updates that would approve the same call (C001-REQ-0749, C001-IF-011 §9).
    pub suggestions: Vec<PermissionUpdate>,
}

/// What the permission callback is asked.
#[derive(Debug, Clone, PartialEq)]
pub struct CallbackRequest {
    /// The call.
    pub call: GateRequest,
    /// Its context.
    pub context: AskContext,
}

/// The permission callback's answer.
#[derive(Debug, Clone, PartialEq)]
pub enum CallbackDecision {
    /// Run the call, with a changed input when given, and apply `updates` (C001-T-046).
    Allow {
        /// The changed input (C001-REQ-0750, C001-REQ-0751).
        updated_input: Option<Value>,
        /// The permission updates of the answer.
        updates: Vec<PermissionUpdate>,
    },
    /// Refuse the call with this reason (C001-REQ-0752), interrupting the turn when set
    /// (C001-REQ-0753).
    Deny {
        /// The reason.
        message: String,
        /// Whether the turn is interrupted too.
        interrupt: bool,
    },
}

/// The permission callback as the engine calls it at the ask outcome; an `Err` never approves
/// (C001-REQ-0756).
pub type GateCallback = Arc<
    dyn Fn(CallbackRequest) -> BoxFuture<'static, Result<CallbackDecision, String>> + Send + Sync,
>;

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
///     start_dir: None,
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
