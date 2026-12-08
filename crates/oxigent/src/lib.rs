//! Rust agent SDK with a native, in-process agent runtime (C001-COMP-014).
//!
//! The `oxigent` facade is the public entry point of the SDK (C001-IF-001). It carries the semver
//! promise together with `oxigent-protocol`; nothing from the implementation crates appears in
//! its public API (C001-CON-12).
//!
//! Stored sessions can be read without opening them: [`list_sessions`] lists those of a working
//! directory, newest first, and [`recent_exchanges`] returns the last exchanges of one session
//! ([`SessionSummary`], [`Exchange`], [`RecordedToolCall`]; C001-IF-001 §10).
//!
//! # Reference documents
//!
//! - **Diagnostics.** The runtime reports warnings and errors that are not part of the message
//!   stream through a [`DiagnosticSink`], set with the `diagnostics` option and filtered by the
//!   `diagnostics_level` option; each [`Diagnostic`] carries a [`DiagnosticLevel`] and, where one
//!   applies, a [`DiagnosticCode`]. With the `tracing` feature, `TracingSink` forwards them to
//!   `tracing`.
//! - **Session transcripts.** The record format of the stored transcripts:
//!   [`docs/transcript-format.md`](https://github.com/jlacube/oxigent/blob/main/docs/transcript-format.md)
//!   and its schema
//!   [`schemas/v1/transcript-record.schema.json`](https://github.com/jlacube/oxigent/blob/main/schemas/v1/transcript-record.schema.json).
//! - **Output formats of the CLI app.** The `json` output schema
//!   [`schemas/v1/cli-json-result.schema.json`](https://github.com/jlacube/oxigent/blob/main/schemas/v1/cli-json-result.schema.json),
//!   the JSON-lines output schema
//!   [`schemas/v1/cli-jsonl-record.schema.json`](https://github.com/jlacube/oxigent/blob/main/schemas/v1/cli-jsonl-record.schema.json)
//!   and the overview
//!   [`docs/output-formats.md`](https://github.com/jlacube/oxigent/blob/main/docs/output-formats.md).
//! - **Read tool.** The extensions it refuses as binary:
//!   [`docs/read-binary-extensions.md`](https://github.com/jlacube/oxigent/blob/main/docs/read-binary-extensions.md).
//! - **Permission engine.** The variables an allow rule tolerates in front of a Bash command:
//!   [`docs/safe-variables.md`](https://github.com/jlacube/oxigent/blob/main/docs/safe-variables.md).
//!
//! The JSON Schemas ship in `schemas/v1/` with the documentation. The `test-connector` feature of
//! the implementation crates is for testing only and outside the semver promise.

mod client;
mod diagnostics;
mod error;
mod input;
mod options;
mod permission;
mod query;
mod sessions;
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
pub use sessions::{Exchange, RecordedToolCall, SessionSummary, list_sessions, recent_exchanges};
pub use settings::{PermissionSettings, SettingSource, Settings};
pub use tool::{
    BoxFuture, BuiltinTool, FnTool, Tool, ToolCancelHandle, ToolContent, ToolContext, ToolError,
    ToolOutput, tool,
};
pub use trust::{TrustAnswer, TrustHandler, TrustRequest};
pub use values::{Effort, RetryPolicy, Secret, SystemPrompt, Thinking};
