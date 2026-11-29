//! Rust agent SDK with a native, in-process agent runtime (C001-COMP-014).
//!
//! The `oxigent` facade is the public entry point of the SDK (C001-IF-001). It carries the semver
//! promise together with `oxigent-protocol`; nothing from the implementation crates appears in
//! its public API (C001-CON-12).

mod diagnostics;
mod error;
mod permission;
mod tool;
mod trust;

pub use diagnostics::DiagnosticSink;
#[cfg(feature = "tracing")]
pub use diagnostics::TracingSink;
pub use error::{BypassRefusal, ConfigError, ConfigErrorKind, Error, InvalidInputKind};
pub use oxigent_protocol::{Diagnostic, DiagnosticLevel, MessageId, SessionId};
pub use permission::{HandlerError, PermissionDecision, PermissionHandler, PermissionRequest};
pub use tool::{
    BoxFuture, BuiltinTool, FnTool, Tool, ToolCancelHandle, ToolContent, ToolContext, ToolError,
    ToolOutput, tool,
};
pub use trust::{TrustAnswer, TrustHandler, TrustRequest};
