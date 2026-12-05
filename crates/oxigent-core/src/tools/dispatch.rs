//! Tool dispatch (C001-REQ-0304 to C001-REQ-0311, C001-REQ-0318 to C001-REQ-0320; C001-T-022).
//!
//! For each call of a response: validate the input against the tool's schema, ask the permission
//! gate, then run the handler on its own tokio task, so a panic becomes an error result and never
//! reaches the session task (C001-CON-18). Each call gets a child of the turn's cancellation
//! token; when it fires, the handler's future is dropped and the call reports `interrupted`.
//! Consecutive read-only calls run concurrently, mutating calls alone; results keep call order.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use oxigent_model::seam::BoxFuture;
use oxigent_protocol::{
    PermissionDenial, SessionId, ToolErrorKind, ToolResultBlock, ToolResultContent,
};
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use super::schedule::groups;
use super::schema::{CompiledSchema, invalid_input_text};
use crate::permission::gate::{GateDecision, GateRequest, PermissionGate};

/// The context of one call.
#[derive(Debug, Clone)]
pub struct CallContext {
    /// The `tool_use` block.
    pub tool_use_id: String,
    /// The session.
    pub session_id: SessionId,
    /// The working directory.
    pub cwd: PathBuf,
    /// Fires on interrupt, cancel or session drop (C001-REQ-0311).
    pub cancel: CancellationToken,
}

/// What a handler returns.
#[derive(Debug, Clone, PartialEq)]
pub struct CallOutput {
    /// The blocks, returned to the model unchanged (C001-REQ-0306).
    pub content: Vec<ToolResultContent>,
    /// Whether the handler marked the result as an error.
    pub is_error: bool,
    /// The error kind of an error result a built-in tool gives (C001-IF-002 `ToolErrorKind`).
    pub error_kind: Option<ToolErrorKind>,
}

/// The runtime's view of a tool handler; the facade adapts the public `Tool` trait to it.
pub trait ToolHandler: Send + Sync + 'static {
    /// The tool name.
    fn name(&self) -> &str;
    /// Whether calls run alongside other read-only calls (C001-REQ-0320).
    fn read_only(&self) -> bool;
    /// Runs one call. `Err` holds the handler error's text (C001-REQ-0307).
    fn call(
        &self,
        input: Value,
        ctx: CallContext,
    ) -> BoxFuture<'static, Result<CallOutput, String>>;
    /// The directory a call would start in, for its permission check (C001-IF-011 §5 "Directory
    /// changes" item 1; defect D-026): only the Bash tool answers, with its session directory as
    /// the start-directory check would leave it; `None` for every other tool.
    fn start_dir(&self) -> Option<std::path::PathBuf> {
        None
    }
}

/// A tool the dispatcher can run: its handler and its compiled input schema.
#[derive(Clone)]
pub struct DispatchTool {
    /// The handler.
    pub handler: Arc<dyn ToolHandler>,
    /// The compiled input schema.
    pub schema: Arc<CompiledSchema>,
}

/// One `tool_use` block to run.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolCall {
    /// The block ID.
    pub id: String,
    /// The tool name.
    pub name: String,
    /// The input.
    pub input: Value,
}

/// The results of one response's calls.
#[derive(Debug, Clone, PartialEq)]
pub struct Dispatched {
    /// One result per call, in call order (C001-REQ-0105).
    pub results: Vec<ToolResultBlock>,
    /// Whether a deny with interrupt ended the turn (C001-REQ-0753).
    pub interrupted: bool,
    /// The calls the gate denied, in call order (C001-REQ-0765, C001-REQ-0766).
    pub denials: Vec<PermissionDenial>,
}

fn error_result(tool_use_id: &str, kind: ToolErrorKind, text: String) -> ToolResultBlock {
    let mut block = ToolResultBlock::new(tool_use_id, vec![ToolResultContent::Text { text }], true);
    block.error_kind = Some(kind);
    block
}

/// The ERR-TOOL-005 text.
pub const INTERRUPTED_TEXT: &str = "The tool call was interrupted and did not complete.";

/// How long a cancelled handler may run on before its future is dropped (C001-T-030).
pub const CANCEL_GRACE: std::time::Duration = std::time::Duration::from_millis(50);

/// Runs a response's calls.
#[derive(Clone)]
pub struct Dispatcher {
    tools: HashMap<String, DispatchTool>,
    gate: Arc<dyn PermissionGate>,
    session_id: SessionId,
    cwd: PathBuf,
    spill: Option<Arc<crate::store::spill::SpillDir>>,
}

impl std::fmt::Debug for Dispatcher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut names: Vec<&String> = self.tools.keys().collect();
        names.sort();
        f.debug_struct("Dispatcher")
            .field("tools", &names)
            .field("session_id", &self.session_id)
            .finish_non_exhaustive()
    }
}

impl Dispatcher {
    /// A dispatcher over `tools` and `gate`.
    #[must_use]
    pub fn new(
        tools: Vec<DispatchTool>,
        gate: Arc<dyn PermissionGate>,
        session_id: SessionId,
        cwd: PathBuf,
    ) -> Self {
        let tools = tools
            .into_iter()
            .map(|t| (t.handler.name().to_owned(), t))
            .collect();
        Self {
            tools,
            gate,
            session_id,
            cwd,
            spill: None,
        }
    }

    /// The dispatcher, spilling oversized results and unsupported images into `spill`
    /// (C001-REQ-0309, C001-REQ-0321).
    #[must_use]
    pub fn with_spill(mut self, spill: Arc<crate::store::spill::SpillDir>) -> Self {
        self.spill = Some(spill);
        self
    }

    /// Runs `calls` under the turn's cancellation token.
    pub async fn dispatch(&self, calls: Vec<ToolCall>, turn: &CancellationToken) -> Dispatched {
        let read_only: Vec<bool> = calls
            .iter()
            .map(|c| {
                self.tools
                    .get(&c.name)
                    .is_some_and(|t| t.handler.read_only())
            })
            .collect();
        let mut results: Vec<Option<ToolResultBlock>> = vec![None; calls.len()];
        let mut denials: Vec<Option<PermissionDenial>> = vec![None; calls.len()];
        let mut interrupted = false;
        for group in groups(&read_only) {
            if interrupted || turn.is_cancelled() {
                // Calls left unrun after an interrupt get the interrupted result (C001-REQ-0138).
                for index in group {
                    results[index] = Some(error_result(
                        &calls[index].id,
                        ToolErrorKind::Interrupted,
                        INTERRUPTED_TEXT.to_owned(),
                    ));
                }
                continue;
            }
            let runs = group
                .iter()
                .map(|&index| self.run(calls[index].clone(), turn.child_token()));
            let outcomes = futures_util::future::join_all(runs).await;
            for (&index, (block, stop, denial)) in group.iter().zip(outcomes) {
                results[index] = Some(block);
                denials[index] = denial;
                if stop {
                    interrupted = true;
                    turn.cancel();
                }
            }
        }
        Dispatched {
            results: results.into_iter().flatten().collect(),
            interrupted,
            denials: denials.into_iter().flatten().collect(),
        }
    }

    /// One call: validate, gate, run. The bool is true for a deny with interrupt; a denial by the
    /// gate is returned for the permission-denied message and the result.
    async fn run(
        &self,
        call: ToolCall,
        cancel: CancellationToken,
    ) -> (ToolResultBlock, bool, Option<PermissionDenial>) {
        self.run_inner(call, cancel).await
    }

    async fn run_inner(
        &self,
        call: ToolCall,
        cancel: CancellationToken,
    ) -> (ToolResultBlock, bool, Option<PermissionDenial>) {
        let Some(tool) = self.tools.get(&call.name).cloned() else {
            return (
                error_result(
                    &call.id,
                    ToolErrorKind::Unavailable,
                    format!("Tool {} is not available.", call.name),
                ),
                false,
                None,
            );
        };
        if let Err(violations) = tool.schema.validate(&call.input) {
            return (
                error_result(
                    &call.id,
                    ToolErrorKind::InvalidInput,
                    invalid_input_text(&call.name, &violations),
                ),
                false,
                None,
            );
        }
        // The wait for the gate (and its callback) ends when the turn is interrupted or the query
        // cancelled; a later answer runs nothing (C001-REQ-0755).
        let check = self.gate.check(GateRequest {
            tool_name: call.name.clone(),
            input: call.input.clone(),
            tool_use_id: call.id.clone(),
            session_id: self.session_id,
            start_dir: tool.handler.start_dir(),
        });
        let decision = tokio::select! {
            biased;
            () = cancel.cancelled() => {
                return (
                    error_result(&call.id, ToolErrorKind::Interrupted, INTERRUPTED_TEXT.to_owned()),
                    false,
                    None,
                );
            }
            decision = check => decision,
        };
        let input = match decision {
            GateDecision::Deny { message, interrupt } => {
                let denial =
                    PermissionDenial::new(&call.name, &call.id, call.input.clone(), &message);
                return (
                    error_result(
                        &call.id,
                        ToolErrorKind::PermissionDenied,
                        format!("Permission denied: {message}"),
                    ),
                    interrupt,
                    Some(denial),
                );
            }
            GateDecision::Allow {
                updated_input: Some(input),
            } => {
                if let Err(violations) = tool.schema.validate(&input) {
                    return (
                        error_result(
                            &call.id,
                            ToolErrorKind::InvalidInput,
                            invalid_input_text(&call.name, &violations),
                        ),
                        false,
                        None,
                    );
                }
                input
            }
            GateDecision::Allow {
                updated_input: None,
            } => call.input.clone(),
        };
        let ctx = CallContext {
            tool_use_id: call.id.clone(),
            session_id: self.session_id,
            cwd: self.cwd.clone(),
            cancel: cancel.clone(),
        };
        let mut task = tokio::spawn(tool.handler.call(input, ctx));
        let joined = tokio::select! {
            biased;
            () = cancel.cancelled() => {
                // A short grace lets a handler that watches its cancellation see it; then its
                // future is dropped without waiting longer (C001-REQ-0311, C001-CON-18).
                let _ = tokio::time::timeout(CANCEL_GRACE, &mut task).await;
                task.abort();
                return (error_result(&call.id, ToolErrorKind::Interrupted, INTERRUPTED_TEXT.to_owned()), false, None);
            }
            joined = &mut task => joined,
        };
        let block = match joined {
            Ok(Ok(output)) => {
                let mut block = ToolResultBlock::new(&call.id, output.content, output.is_error);
                block.error_kind = output.error_kind;
                // C001-REQ-0309, C001-REQ-0321: oversized text and unsupported images.
                if let Some(spill) = &self.spill {
                    crate::tools::spill::apply(&mut block, &call.name, spill);
                }
                block
            }
            Ok(Err(text)) => error_result(&call.id, ToolErrorKind::HandlerFailed, text),
            Err(_) => error_result(
                &call.id,
                ToolErrorKind::HandlerPanicked,
                format!("Tool {} failed unexpectedly.", call.name),
            ),
        };
        (block, false, None)
    }
}
