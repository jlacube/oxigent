//! Rust agent SDK with a native, in-process agent runtime (C001-COMP-014).
//!
//! The `oxigent` facade is the public entry point of the SDK (C001-IF-001). It carries the semver
//! promise together with `oxigent-protocol`; nothing from the implementation crates appears in
//! its public API (C001-CON-12).

mod client;
mod diagnostics;
mod error;
mod input;
mod options;
mod permission;
mod query;
mod settings;
mod start;
mod tool;
mod trust;
mod values;

pub use client::{Client, MessageStream};
pub use diagnostics::DiagnosticSink;
#[cfg(feature = "tracing")]
pub use diagnostics::TracingSink;
pub use error::{BypassRefusal, ConfigError, ConfigErrorKind, Error, InvalidInputKind};
pub use input::{ImageMediaType, UserInput};
pub use options::{Options, OptionsBuilder};
pub use oxigent_protocol::{
    ApiAssistantMessage, ApiRetryMessage, ApiUserMessage, AssistantErrorCategory, AssistantMessage,
    CompactBoundaryMessage, CompactMetadata, CompactTrigger, ContentBlock, CredentialSource,
    Diagnostic, DiagnosticCode, DiagnosticLevel, IdParseError, ImageSource, InfoLevel,
    InformationalMessage, InitMessage, Message, MessageId, ModelUsage, PermissionDenial,
    PermissionDeniedMessage, PermissionMode, PermissionRule, PermissionUpdate,
    PermissionUpdateKind, ProtocolError, REFERENCE_SDK_VERSION, ResultMessage, ResultSubtype,
    RuleBehavior, RuleParseError, SCHEMA_VERSION, SessionId, Status, StatusMessage, StopReason,
    StreamEventMessage, SystemMessage, TerminalReason, ToolErrorKind, ToolResultBlock,
    ToolResultContent, UnknownMessage, UpdateDestination, Usage, UserContentBlock, UserMessage,
};
pub use permission::{
    DecisionReason, HandlerError, PermissionDecision, PermissionHandler, PermissionRequest,
};
pub use query::{CancelHandle, Query, query};
pub use settings::{PermissionSettings, SettingSource, Settings};
pub use tool::{
    BoxFuture, BuiltinTool, FnTool, Tool, ToolCancelHandle, ToolContent, ToolContext, ToolError,
    ToolOutput, tool,
};
pub use trust::{TrustAnswer, TrustHandler, TrustRequest};
pub use values::{Effort, RetryPolicy, Secret, SystemPrompt, Thinking};
