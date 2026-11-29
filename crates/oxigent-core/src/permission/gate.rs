//! The internal permission gate of tool dispatch (C001-T-022).
//!
//! Dispatch asks a [`PermissionGate`] before every call (C001-REQ-0305). This task ships the
//! interim gate: the registered callback decides, and without one the call is denied; a callback
//! error never approves (C001-REQ-0756). C001-T-043 replaces it with the permission engine.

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

/// The callback of the interim gate.
pub type GateCallback =
    Arc<dyn Fn(GateRequest) -> BoxFuture<'static, Result<GateDecision, String>> + Send + Sync>;

/// The interim gate: the callback when one is registered, else deny.
///
/// # Examples
///
/// ```
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() {
/// use oxigent_core::permission::gate::{GateDecision, GateRequest, InterimGate, PermissionGate};
/// use oxigent_protocol::SessionId;
///
/// let gate = InterimGate::new(None);
/// let request = GateRequest {
///     tool_name: "Bash".into(),
///     input: serde_json::json!({}),
///     tool_use_id: "t1".into(),
///     session_id: SessionId::new_random(),
/// };
/// assert!(matches!(gate.check(request).await, GateDecision::Deny { .. }));
/// # }
/// ```
#[derive(Clone, Default)]
pub struct InterimGate {
    callback: Option<GateCallback>,
}

impl std::fmt::Debug for InterimGate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InterimGate")
            .field("callback", &self.callback.is_some())
            .finish()
    }
}

impl InterimGate {
    /// The interim gate over an optional callback.
    #[must_use]
    pub fn new(callback: Option<GateCallback>) -> Self {
        Self { callback }
    }
}

impl PermissionGate for InterimGate {
    fn check(&self, request: GateRequest) -> BoxFuture<'static, GateDecision> {
        let callback = self.callback.clone();
        Box::pin(async move {
            let Some(callback) = callback else {
                return GateDecision::Deny {
                    message: format!("no permission handler approves {}", request.tool_name),
                    interrupt: false,
                };
            };
            match callback(request).await {
                Ok(decision) => decision,
                Err(error) => GateDecision::Deny {
                    message: format!("the permission handler failed: {error}"),
                    interrupt: false,
                },
            }
        })
    }
}

/// A gate that allows every call; for tests of dispatch.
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

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> GateRequest {
        GateRequest {
            tool_name: "echo".into(),
            input: serde_json::json!({"x": 1}),
            tool_use_id: "t1".into(),
            session_id: SessionId::new_random(),
        }
    }

    #[tokio::test]
    async fn gate_interim_uses_the_callback_and_denies_on_its_error() {
        let allow: GateCallback = Arc::new(|_| {
            Box::pin(async {
                Ok(GateDecision::Allow {
                    updated_input: None,
                })
            })
        });
        assert_eq!(
            InterimGate::new(Some(allow)).check(request()).await,
            GateDecision::Allow {
                updated_input: None
            }
        );
        let failing: GateCallback = Arc::new(|_| Box::pin(async { Err("down".to_owned()) }));
        let decision = InterimGate::new(Some(failing)).check(request()).await;
        assert!(
            matches!(decision, GateDecision::Deny { ref message, interrupt: false } if message.contains("down"))
        );
        assert!(matches!(
            InterimGate::default().check(request()).await,
            GateDecision::Deny { .. }
        ));
    }
}
