//! Protocol types of the oxigent agent SDK (C001-COMP-001).
//!
//! Messages, content blocks, usage, permission values and diagnostics, with their JSON form
//! (C001-IF-002, C001-IF-003). This crate performs no file, network or process I/O
//! (C001-CON-13) and carries the semver promise together with the `oxigent` facade.
//!
//! Every public enum and every struct a consumer only reads is `#[non_exhaustive]`, so later
//! versions can add variants and fields in a minor release (C001-REQ-0122): match on the enums
//! with a wildcard arm, and build the structs through their constructors.
//!
//! # Examples
//!
//! ```
//! use oxigent_protocol::{Message, SystemMessage};
//! use serde_json::json;
//!
//! let line = r#"{"type":"system","subtype":"status","uuid":"0f8fad5b-d9cb-469f-a165-70867728950e",
//!               "session_id":"7c9e6679-7425-40de-944b-e07fc1f90ae7","status":"compacting"}"#;
//! let message: Message = serde_json::from_str(line)?;
//! assert!(matches!(message, Message::System(SystemMessage::Status(_))));
//! assert_eq!(serde_json::from_value::<Message>(serde_json::to_value(&message)?)?, message);
//! # Ok::<(), serde_json::Error>(())
//! ```

mod json;

pub mod content;
pub mod diagnostic;
pub mod ids;
pub mod message;
pub mod permission;
pub mod result;
pub mod system;
pub mod usage;

pub use content::{
    ContentBlock, ImageSource, ToolErrorKind, ToolResultBlock, ToolResultContent, UserContentBlock,
};
pub use diagnostic::{Diagnostic, DiagnosticCode, DiagnosticLevel};
pub use ids::{IdParseError, MessageId, SessionId};
pub use message::{
    ApiAssistantMessage, ApiUserMessage, AssistantMessage, Message, ProtocolError,
    StreamEventMessage, UnknownMessage, UserMessage,
};
pub use permission::{
    PermissionMode, PermissionRule, PermissionUpdate, PermissionUpdateKind, RuleBehavior,
    RuleParseError, UpdateDestination,
};
pub use result::{
    AssistantErrorCategory, PermissionDenial, ResultMessage, ResultSubtype, StopReason,
    TerminalReason,
};
pub use system::{
    ApiRetryMessage, CompactBoundaryMessage, CompactMetadata, CompactTrigger, CredentialSource,
    InfoLevel, InformationalMessage, InitMessage, PermissionDeniedMessage, Status, StatusMessage,
    SystemMessage,
};
pub use usage::{ModelUsage, Usage};

/// Version of the JSON message schema C001-IF-003 this crate reads and writes.
///
/// # Examples
///
/// ```
/// assert_eq!(oxigent_protocol::SCHEMA_VERSION, 1);
/// ```
pub const SCHEMA_VERSION: u32 = 1;

/// Version of the TypeScript Claude Agent SDK this crate ports (C001-CON-03).
///
/// # Examples
///
/// ```
/// assert_eq!(oxigent_protocol::REFERENCE_SDK_VERSION, "0.3.332");
/// ```
pub const REFERENCE_SDK_VERSION: &str = "0.3.332";
